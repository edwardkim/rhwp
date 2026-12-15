//! 한컴 2020 Print의 WMFC 반투명 회색 사각형. EMF+에는 단색 알파가,
//! 같은 그림의 GDI 레코드에는 1비트 DIB와 두 PATINVERT 사이의 마스크가 있다.
//! 두 표현이 일치할 때만 출력 장치에서 원래 마스크를 한 번 재생한다.

use super::{frame, xml};
use crate::model::{image::ImageEffect, style::ImageFillMode};
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::{
    image_resolver,
    render_tree::{BoundingBox, ImageNode},
};

const ATTRIBUTE: &str = "data-rhwp-wmf-gray-mask";
// 2020 Print PDF는 300 dpi의 16×16 stencil을 600 dpi 장치로 보낸다.
const STEP: f64 = 32.0;
const MAX_TILES: u32 = 4096;

pub(in crate::paint) fn prepare(
    image: &ImageNode,
    bbox: BoundingBox,
    page: (f64, f64),
    origin: (f64, f64),
    dpi: f64,
    payload: &mut ResolvedImagePayload,
) {
    if payload.mime != "image/svg+xml"
        || payload.kind != ResolvedImageKind::FormatConverted
        || payload.data.len() > xml::MAX_SVG_BYTES
        || payload.suppress_effects
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || image.content_inset.is_some()
        || image.source_rect.is_some()
        || image.transform.has_transform()
        || !matches!(image.fill_mode, None | Some(ImageFillMode::FitToSize))
    {
        return;
    }
    if let Some(svg) = frame::Frame::new(page, origin, bbox, dpi)
        .and_then(|frame| marked(image, frame, &payload.data))
    {
        payload.data = svg.into_bytes();
        payload.kind = ResolvedImageKind::OutputDeviceWindow;
    }
}

fn marked(image: &ImageNode, frame: frame::Frame, bytes: &[u8]) -> Option<String> {
    let data = image.data.as_deref()?;
    if image_resolver::detect_image_mime_type(data) != "image/x-wmf" {
        return None;
    }
    let svg = std::str::from_utf8(bytes).ok()?;
    if !svg.contains("fill-opacity=\"0.") {
        return None;
    }
    let doc = roxmltree::Document::parse(svg).ok()?;
    let root = doc.root_element();
    let (w, h) = (xml::number(root, "width")?, xml::number(root, "height")?);
    let (x, y, width, height) = image.crop.map_or((0.0, 0.0, w, h), |crop| {
        crate::renderer::svg::compute_image_crop_src(
            crop,
            image_resolver::image_crop_reference(image),
            w,
            h,
        )
    });
    if x != 0.0
        || y != 0.0
        || width <= 0.0
        || height <= 0.0
        || width > w
        || height > h
        || xml::numbers::<4>(root.attribute("viewBox")?)? != [0.0, 0.0, w, h]
    {
        return None;
    }
    let mut fills = root.descendants().filter(|n| {
        n.has_tag_name("g")
            && n.attribute("stroke") == Some("none")
            && xml::number(*n, "fill-opacity") == Some(128.0 / 255.0)
            && n.first_element_child()
                .is_some_and(|r| r.has_tag_name("rect"))
    });
    let fill = fills.next()?;
    let rect = fill.first_element_child()?;
    let group = fill.parent_element()?;
    if fills.next().is_some()
        || fill.children().filter(|n| n.is_element()).count() != 1
        || group.children().filter(|n| n.is_element()).count() != 1
        || group
            .ancestors()
            .skip(1)
            .any(|n| n.has_attribute("transform") || n.has_tag_name("defs"))
    {
        return None;
    }
    let rgb = u32::from_str_radix(fill.attribute("fill")?.strip_prefix('#')?, 16).ok()?;
    let gray = rgb as u8;
    let matrix = group
        .attribute("transform")?
        .strip_prefix("matrix(")?
        .strip_suffix(')')?;
    let [a, b, c, d, tx, ty] = xml::numbers::<6>(matrix)?;
    if rgb != u32::from(gray) * 0x010101 || a <= 0.0 || d <= 0.0 || b != 0.0 || c != 0.0 {
        return None;
    }
    let panel = [
        tx + a * xml::number(rect, "x")?,
        ty + d * xml::number(rect, "y")?,
        a * xml::number(rect, "width")?,
        d * xml::number(rect, "height")?,
    ];
    let emf = crate::parser::ole_container::emf_from_wmf_comment_chunks(data)?;
    let row = mask_row(&emf, gray, panel)?;
    let [_, _, left, top, dw, dh, _, _] = frame
        .nested_raster([0.0, 0.0, width, height], (width, height))?
        .values();
    // DIB 원점은 논리 픽셀의 중심에서 반 픽셀 앞이다. 상대 위치를 장치
    // 정수로 바꾼 뒤 물리 원점을 더하고 마지막 타일도 통째로 보낸다.
    let left = left + ((panel[0] - 0.5) * dw / width).trunc();
    let top = top + ((panel[1] - 0.5) * dh / height).trunc();
    let cols = (panel[2] * dw / width / STEP).ceil() as u32;
    let rows = (panel[3] * dh / height / STEP).ceil() as u32;
    if cols == 0 || rows == 0 || cols.checked_mul(rows)? > MAX_TILES {
        return None;
    }
    let mut edits = xml::attributes(
        svg,
        root,
        &[
            (frame::ATTRIBUTE, frame.encode()),
            ("width", width.to_string()),
            ("height", height.to_string()),
            ("viewBox", format!("0 0 {width} {height}")),
        ],
    )?;
    edits.extend(xml::attributes(
        svg,
        group,
        &[(
            ATTRIBUTE,
            format!("{left} {top} {cols} {rows} {gray} {row}"),
        )],
    )?);
    xml::apply(svg, edits)
}

// EMR_CREATEDIBPATTERNBRUSHPT의 고정 헤더·팔레트·bottom-up 행을 확인한다.
fn checker(dib: &[u8]) -> Option<u8> {
    if dib.len() != 116
        || &dib[12..36] != [0, 36, 48, 84, 32, 0].map(u32::to_le_bytes).as_flattened()
        || &dib[36..60]
            != [40, 8, 8, 0x10001, 0, 32]
                .map(u32::to_le_bytes)
                .as_flattened()
        || dib[76..84] != [0, 0, 0, 0, 255, 255, 255, 0]
    {
        return None;
    }
    let first = dib[112];
    (matches!(first, 0x55 | 0xaa)
        && dib[84..]
            .rchunks_exact(4)
            .enumerate()
            .all(|(i, line)| line[0] == if i % 2 == 0 { first } else { !first }))
    .then_some(first)
}

fn mask_row(emf: &[u8], gray: u8, panel: [f64; 4]) -> Option<u8> {
    use crate::emf::parser::{constants::RecordType, Cursor};
    let mut cursor = Cursor::new(emf);
    let mut brush = false;
    let mut row = None;
    let mut ops = Vec::new();
    while !cursor.is_empty() {
        let header = cursor.peek_record_header().ok()?;
        let record = cursor.take(header.size as usize).ok()?;
        if header.record_type == RecordType::EmrCreateBrushIndirect as u32 {
            brush |= record.get(12..20)? == [0, 0, 0, 0, gray, gray, gray, 0];
        } else if header.record_type == 94 {
            if row.is_some() || !brush || ops.len() != 1 {
                return None;
            }
            row = Some(checker(record)?);
        } else if header.record_type == RecordType::EmrBitBlt as u32 {
            let op = u32::from_le_bytes(record.get(40..44)?.try_into().ok()?);
            if matches!(op, 0x005a0049 | 0x00a000c9) {
                if ops.len() >= 3 {
                    return None;
                }
                ops.push((op, record.get(24..40)?));
            }
        }
    }
    let [(0x005a0049, first), (0x00a000c9, mask), (0x005a0049, last)] = ops.as_slice() else {
        return None;
    };
    // GDI의 마스크 좌표계는 1/16 논리 픽셀이다. 무관한 무늬 브러시나
    // 다른 위치의 반투명 채움은 이 경로로 옮기지 않는다.
    let [x, y, w, h] = panel;
    let expected = [x - 0.5, y - 0.5, w, h].map(|v| ((v * 16.0).round() as i32).to_le_bytes());
    (first == last && *mask == expected.as_flattened()).then_some(row?)
}

#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(super) fn sampled(
    document: &roxmltree::Document<'_>,
    frame: frame::Frame,
    matrix: [f64; 4],
    root: [f64; 4],
    edits: &mut Vec<xml::Edit>,
) -> Option<()> {
    use crate::renderer::print_raster::PrintRasterFrame;
    let mut masks = document
        .descendants()
        .filter(|n| n.has_attribute(ATTRIBUTE));
    let Some(node) = masks.next() else {
        return Some(());
    };
    let [left, top, cols, rows, gray, row] = xml::numbers::<6>(node.attribute(ATTRIBUTE)?)?;
    if masks.next().is_some()
        || !node.has_tag_name("g")
        || cols < 1.0
        || rows < 1.0
        || cols * rows > f64::from(MAX_TILES)
        || !(0.0..=255.0).contains(&gray)
        || !matches!(row, 85.0 | 170.0)
        || [cols, rows, gray].iter().any(|v| v.fract() != 0.0)
    {
        return None;
    }
    let (cols, rows, gray, row) = (cols as u32, rows as u32, gray as u8, row as u8);
    let [pw, ph, ..] = frame
        .nested_raster([0.0, 0.0, 1.0, 1.0], (1.0, 1.0))?
        .values();
    let mut pixels = [0; 16 * 16 * 4];
    for (i, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        let bits = if i & 16 == 0 { row } else { !row };
        let alpha = if bits & (0x80 >> (i % 8)) == 0 {
            255
        } else {
            0
        };
        pixel.copy_from_slice(&[gray, gray, gray, alpha]);
    }
    let tile =
        |col, line| {
            let l = left + STEP * f64::from(col);
            let t = top + STEP * f64::from(line);
            PrintRasterFrame::from_values([pw, ph, l, t, STEP, STEP, l + STEP, t + STEP])?
                .rasterize(&pixels, (16, 16), frame.raster_matrix(matrix))
        };
    let first = tile(0, 0)?;
    let last = tile(cols - 1, rows - 1)?;
    let w = u32::try_from(last.left.checked_sub(first.left)?)
        .ok()?
        .checked_add(last.width)?;
    let h = u32::try_from(last.top.checked_sub(first.top)?)
        .ok()?
        .checked_add(last.height)?;
    if u64::from(w) * u64::from(h) > 4_194_304 {
        return None;
    }
    let mut image = image::RgbaImage::new(w, h);
    for line in 0..rows {
        for col in 0..cols {
            let raster = tile(col, line)?;
            let x = u32::try_from(raster.left.checked_sub(first.left)?).ok()?;
            let y = u32::try_from(raster.top.checked_sub(first.top)?).ok()?;
            if x.checked_add(raster.width)? > w || y.checked_add(raster.height)? > h {
                return None;
            }
            // 양쪽 경계를 타일마다 독립적으로 반올림하므로 가장자리 픽셀은
            // 여러 stencil을 받을 수 있다. 같은 회색의 알파만 source-over한다.
            for (i, sample) in raster.rgba.chunks_exact(4).enumerate() {
                let dst =
                    image.get_pixel_mut(x + i as u32 % raster.width, y + i as u32 / raster.width);
                let a = u16::from(sample[3]);
                let alpha = a + (u16::from(dst[3]) * (255 - a) + 127) / 255;
                *dst = image::Rgba([gray, gray, gray, alpha as u8]);
            }
        }
    }
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    let uri = xml::uri("image/png", png.get_ref())?;
    let x = (f64::from(first.left) + matrix[2] - root[2]) / root[0];
    let y = (f64::from(first.top) + matrix[3] - root[3]) / root[1];
    let (w, h) = (f64::from(w) / root[0], f64::from(h) / root[1]);
    edits.push((node.range(), format!(r#"<image x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="none" image-rendering="optimizeSpeed" href="{uri}"/>"#)));
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brush_is_bottom_up_and_rejects_different_patterns() {
        let mut dib = [0; 116];
        let header = [0, 36, 48, 84, 32, 0, 40, 8, 8, 0x10001, 0, 32].map(u32::to_le_bytes);
        dib[12..60].copy_from_slice(header.as_flattened());
        dib[80..83].fill(255);
        for (i, line) in dib[84..].chunks_exact_mut(4).enumerate() {
            line[0] = if i % 2 == 0 { 0xaa } else { 0x55 };
        }
        assert_eq!(checker(&dib), Some(0x55));
        dib[84] ^= 1;
        assert_eq!(checker(&dib), None);
        assert_eq!(checker(&dib[..115]), None);
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn independent_stencils_overlap_only_on_their_shared_device_edge() {
        let frame = frame::Frame::new(
            (595.28 / 0.75, 841.89 / 0.75),
            (0.0, 0.0),
            BoundingBox::new(0.0, 0.0, 66.0, 34.0),
            96.0,
        )
        .unwrap();
        let matrix = [1.0, 1.0, 0.0, 0.0];
        let svg = format!(r#"<svg><g {ATTRIBUTE}="0 0 2 1 200 85"/></svg>"#);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let mut edits = Vec::new();
        sampled(&doc, frame, matrix, matrix, &mut edits).unwrap();
        let image = roxmltree::Document::parse(&edits[0].1).unwrap();
        let (_, png) = xml::image_bytes(xml::href(image.root_element()).unwrap()).unwrap();
        let rgba = image::load_from_memory(&png).unwrap().to_rgba8();
        // 32 * 96 / 600 = 5.12. 두 타일이 모두 덮는 열은 5 하나뿐이다.
        assert_eq!(rgba.width(), 11);
        for (x, _, pixel) in rgba.enumerate_pixels() {
            assert_eq!(pixel[0], 200);
            assert_eq!(pixel[3] > 160, x == 5);
        }
    }
}
