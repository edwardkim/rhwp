use super::{Node, NodeType};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::{BTreeMap, BTreeSet};

/// 한 장으로 이은 그림의 화소 수 한도.
const MAX_PIXELS: u64 = 16_777_216;
const PNG_URI: &str = "data:image/png;base64,";

/// 한 줄 높이 비트맵으로 나눠 적은 그림을 한 장으로 잇는다.
///
/// 도형을 주사선 띠로 적는 WMF는 띠마다 높이가 1단위다. 띠 높이가 출력 화소보다 작으면 띠를
/// 하나씩 줄여 그릴 때마다 아래 바탕이 섞여 색이 옅어진다. 실측(문서 #641 37쪽, 한/글 2020
/// Print): 지도 면이 (190, 238, 214)인데 띠 14,353개로는 (210, 244, 227)이었다.
/// 목적 크기가 원본 화소 수와 같고 줄이 이어지는 불투명한 띠만 잇는다.
pub(in crate::wmf::converter::svg) fn join_bitmap_scanlines(elements: Vec<Node>) -> Vec<Node> {
    let mut result = Vec::with_capacity(elements.len());
    let mut run: Vec<(Node, Strip)> = Vec::new();
    for element in elements {
        match Strip::of(&element) {
            Some(strip) => {
                run.push((element, strip));
            }
            None => {
                flush(&mut run, &mut result);
                result.push(element);
            }
        }
    }
    flush(&mut run, &mut result);
    result
}

#[derive(Clone, Copy)]
struct Strip {
    x: i32,
    y: i32,
    width: u32,
}

impl Strip {
    fn of(node: &Node) -> Option<Self> {
        let plain = matches!(&node.typ, NodeType::Node(name) if name == "image")
            && node.inner.is_empty()
            && node.attrs.keys().all(|name| {
                matches!(
                    name.as_str(),
                    "x" | "y" | "width" | "height" | "preserveAspectRatio" | "href" | "id"
                )
            })
            && node.attr("height") == Some("1")
            && node.attr("preserveAspectRatio") == Some("none")
            && node.attr("href")?.starts_with(PNG_URI);
        if !plain {
            return None;
        }
        Some(Self {
            x: node.attr("x")?.parse().ok()?,
            y: node.attr("y")?.parse().ok()?,
            width: node
                .attr("width")?
                .parse()
                .ok()
                .filter(|&width| width > 0)?,
        })
    }
}

/// 잇달아 적은 띠를 빈 줄 없이 이어지는 덩어리마다 한 장으로 잇는다.
///
/// 큰 그림은 몇백 줄씩 나눠 아래쪽부터 적기도 하므로 적은 차례가 아니라 줄 번호로 덩어리를
/// 가른다. 덩어리끼리는 겹치는 줄이 없어 그리는 차례가 결과를 바꾸지 않는다.
fn flush(run: &mut Vec<(Node, Strip)>, result: &mut Vec<Node>) {
    let mut blocks: BTreeMap<i32, Vec<(Node, Strip)>> = BTreeMap::new();
    let mut first_row = BTreeMap::new();
    let rows: BTreeSet<i32> = run.iter().map(|(_, strip)| strip.y).collect();
    let mut previous: Option<(i32, i32)> = None;
    for row in rows {
        let first = previous
            .filter(|(last, _)| last.checked_add(1) == Some(row))
            .map_or(row, |(_, first)| first);
        first_row.insert(row, first);
        previous = Some((row, first));
    }
    for (node, strip) in run.drain(..) {
        blocks
            .entry(first_row[&strip.y])
            .or_default()
            .push((node, strip));
    }
    for strips in blocks.into_values() {
        // 띠가 둘 이상의 줄에 걸칠 때만 줄 사이로 바탕이 비친다.
        let joined = strips
            .iter()
            .any(|(_, strip)| strip.y != strips[0].1.y)
            .then(|| join(&strips))
            .flatten();
        match joined {
            Some(image) => result.push(image),
            None => result.extend(strips.into_iter().map(|(node, _)| node)),
        }
    }
}

fn join(strips: &[(Node, Strip)]) -> Option<Node> {
    let end = |strip: &Strip| i64::from(strip.x) + i64::from(strip.width);
    let left = strips.iter().map(|(_, strip)| strip.x).min()?;
    let top = strips.iter().map(|(_, strip)| strip.y).min()?;
    let right = strips.iter().map(|(_, strip)| end(strip)).max()?;
    let bottom = strips.iter().map(|(_, strip)| strip.y).max()?;
    let width = u32::try_from(right - i64::from(left)).ok()?;
    let height = bottom.abs_diff(top).checked_add(1)?;
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let mut pixels = image::RgbaImage::new(width, height);
    for (node, strip) in strips {
        let png = STANDARD
            .decode(node.attr("href")?.strip_prefix(PNG_URI)?)
            .ok()?;
        let row = crate::renderer::image_resolver::decode_image_with_format_limited(
            &png,
            image::ImageFormat::Png,
        )?
        .to_rgba8();
        if row.dimensions() != (strip.width, 1) || row.pixels().any(|pixel| pixel[3] != 255) {
            return None;
        }
        let (x, y) = (strip.x.abs_diff(left), strip.y.abs_diff(top));
        for (offset, pixel) in row.pixels().enumerate() {
            pixels.put_pixel(x + u32::try_from(offset).ok()?, y, *pixel);
        }
    }
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(pixels)
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    Some(
        strips[0]
            .0
            .clone()
            .set("x", left)
            .set("y", top)
            .set("width", width)
            .set("height", height)
            .set(
                "href",
                format!("{PNG_URI}{}", STANDARD.encode(png.into_inner())),
            ),
    )
}
