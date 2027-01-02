//! 한컴 2020 Print에서 1비트 DIB 브러시를 출력 장치 크기로 배치한다.

use super::xml;
use crate::model::{image::ImageEffect, style::ImageFillMode};
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::{
    image_resolver, metafile_geometry,
    render_tree::{BoundingBox, ImageNode},
};

const BRUSH_DEVICE_DPI: f64 = 100.0;
/// 96dpi 1픽셀을 나누는 합성 표본 수(384dpi).
#[cfg(target_arch = "wasm32")]
const PRINT_SAMPLES: f64 = 4.0;
const MONOCHROME_TILE: &str = "data-rhwp-wmf-pattern-bpp";
/// 빗금 브러시의 타일은 원본 그림 배율과 관계없이 종이에서 8pt다(문서 이슈 #785 428쪽:
/// 한/글 2020 Print PDF 의 pattern 은 8×8pt, 선 두께 1pt).
const HATCH_TILE: &str = "data-rhwp-wmf-hatch";

pub(super) fn has_tiles(svg: &str) -> bool {
    svg.contains(MONOCHROME_TILE) || has_hatch(svg)
}

pub(super) fn has_hatch(svg: &str) -> bool {
    svg.contains(HATCH_TILE)
}

pub(in crate::paint) fn place_monochrome_tiles(
    image: &ImageNode,
    frame: BoundingBox,
    dpi: f64,
    payload: &mut ResolvedImagePayload,
) {
    if payload.mime != "image/svg+xml"
        || payload.kind != ResolvedImageKind::FormatConverted
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.transform.has_transform()
        || !matches!(image.fill_mode, None | Some(ImageFillMode::FitToSize))
    {
        return;
    }
    let Some(source) = image.data.as_deref() else {
        return;
    };
    if image_resolver::detect_image_mime_type(source) != "image/x-wmf" {
        return;
    }
    if let Some(svg) = scaled_tiles(image, frame, dpi, &payload.data) {
        payload.data = svg.into_bytes();
        payload.kind = ResolvedImageKind::OutputDevice;
        // Native 재생기는 조각 전체를 장치 표본으로 합성하지만 브라우저는 조각마다
        // 가장자리를 섞는다. 같은 합성 결과를 넘겨 두 출력의 색을 맞춘다.
        #[cfg(target_arch = "wasm32")]
        if let Some(merged) = metafile_geometry::svg_viewport(&payload.data)
            .map(|(width, _)| (frame.width * PRINT_SAMPLES / width).ceil().clamp(1.0, 8.0) as u8)
            .and_then(|scale| super::masks::merge_bitmap_mask_runs(&payload.data, scale))
        {
            payload.data = merged;
        }
    }
}

pub(super) fn scaled_tiles(
    image: &ImageNode,
    frame: BoundingBox,
    dpi: f64,
    data: &[u8],
) -> Option<String> {
    let svg = std::str::from_utf8(data).ok()?;
    if !has_tiles(svg) || data.len() > xml::MAX_SVG_BYTES {
        return None;
    }
    let (width, height) = metafile_geometry::svg_viewport(data)?;
    if image.crop.is_some_and(|crop| {
        crate::renderer::svg::compute_image_crop_src(
            crop,
            metafile_geometry::wmf_crop_reference(
                image.original_size_hu,
                image.data.as_deref(),
                image.crop,
            ),
            width,
            height,
        ) != (0.0, 0.0, width, height)
    }) {
        return None;
    }
    let scale = |unit: f64| {
        let scale = [width / frame.width * unit, height / frame.height * unit];
        scale
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
            .then_some(scale)
    };
    let (pixel, point) = (scale(dpi / BRUSH_DEVICE_DPI)?, scale(dpi / 72.0)?);
    let parsed = roxmltree::Document::parse(svg).ok()?;
    let mut edits = Vec::new();
    for tile in parsed.descendants().filter(|node| {
        node.has_tag_name("pattern")
            && (node.attribute(MONOCHROME_TILE) == Some("1")
                || node.attribute(HATCH_TILE) == Some("1"))
            && node.attribute("width") == Some("8")
            && node.attribute("height") == Some("8")
            && node.attribute("patternTransform").is_none()
    }) {
        // 펜과 도형은 WMF 논리 창을 사용한다. 단색 DIB 브러시의 원본 픽셀은
        // 장치 격자를 사용하므로 타일 자체에만 역배율을 적용한다.
        let scale = if tile.attribute(HATCH_TILE).is_some() {
            point
        } else {
            pixel
        };
        let transform = format!("scale({} {})", scale[0], scale[1]);
        edits.extend(xml::attributes(
            svg,
            tile,
            &[("patternTransform", transform)],
        )?);
    }
    if edits.is_empty() {
        return None;
    }
    xml::apply(svg, edits)
}
