//! 비트맵 패턴 마스크만 원본 격자에서 합성하고 벡터 형제는 보존한다.
//!
//! WMF 변환기의 직접 자식인 마스크 개체를 대상으로 한다. 글자를 포함하거나
//! 상위 변환의 해석이 필요한 개체는 기존 SVG 재생에 맡긴다.

use std::collections::HashSet;

use base64::Engine;
use resvg::{tiny_skia, usvg};

const MAX_PIXELS: u64 = 67_108_864;
const MAX_BYTES: usize = 32 * 1024 * 1024;

fn reference(value: &str) -> Option<&str> {
    value.trim().strip_prefix("url(#")?.strip_suffix(')')
}

pub(super) fn flatten_bitmap_masks(svg: &[u8]) -> Option<Vec<u8>> {
    flatten(svg, None)
}

/// 이어진 마스크 조각을 한 장의 그림으로 합성한다. 그라데이션을 1단위 높이의 조각 수백 개로
/// 나눠 그린 WMF를 브라우저가 줄여 그리면 조각마다 가장자리를 따로 섞어 색이 옅어진다.
/// `scale`은 원본 1단위를 나눌 표본 수다. 이웃이 없는 조각은 그대로 둔다.
#[cfg(target_arch = "wasm32")]
pub(super) fn merge_bitmap_mask_runs(svg: &[u8], scale: u8) -> Option<Vec<u8>> {
    flatten(svg, Some(scale.max(1)))
}

fn flatten(svg: &[u8], merge: Option<u8>) -> Option<Vec<u8>> {
    if svg.len() > MAX_BYTES {
        return None;
    }
    let source = std::str::from_utf8(svg).ok()?;
    let document = roxmltree::Document::parse(source).ok()?;
    let root = document.root_element();
    if !root.has_tag_name("svg")
        || root.has_attribute("transform")
        || root.has_attribute("opacity")
        || root.has_attribute("style")
    {
        return None;
    }
    let patterns = root
        .descendants()
        .filter(|n| n.has_tag_name("pattern") && n.descendants().any(|n| n.has_tag_name("image")))
        .filter_map(|n| n.attribute("id"))
        .collect::<HashSet<_>>();
    let masks = root
        .descendants()
        .filter(|n| {
            n.has_tag_name("mask")
                && n.descendants().any(|d| {
                    d.attributes()
                        .filter_map(|a| reference(a.value()))
                        .any(|id| patterns.contains(id))
                })
        })
        .filter_map(|n| n.attribute("id"))
        .collect::<HashSet<_>>();
    if masks.is_empty() {
        return None;
    }
    let definitions = root
        .children()
        .filter(|n| n.has_tag_name("defs"))
        .map(|n| &source[n.range()])
        .collect::<String>();
    let opening = &source
        [root.range().start..root.range().start + source[root.range().start..].find('>')? + 1];
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: usvg::ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let mut edits = Vec::new();
    let mut encoded_bytes = 0usize;
    let scale = f32::from(merge.unwrap_or(1));
    // 합성할 원문 구간과 그 안의 조각 수. 합치지 않으면 조각마다 구간 하나다.
    let mut runs: Vec<(std::ops::Range<usize>, usize)> = Vec::new();
    let mut adjacent = false;
    for node in root.children().filter(|n| n.is_element()) {
        let masked = node
            .attribute("mask")
            .and_then(reference)
            .is_some_and(|id| masks.contains(id))
            && !node
                .descendants()
                .any(|n| n.has_tag_name("text") || n.has_tag_name("foreignObject"));
        if masked {
            match runs.last_mut().filter(|_| adjacent && merge.is_some()) {
                Some((range, count)) => {
                    range.end = node.range().end;
                    *count += 1;
                }
                None => runs.push((node.range(), 1)),
            }
        }
        adjacent = masked;
    }
    if merge.is_some() {
        runs.retain(|(_, count)| *count > 1);
    }
    for (range, _) in runs {
        if edits.len() >= 512 {
            return None;
        }
        let fragment = format!("{opening}{definitions}{}</svg>", &source[range.clone()]);
        let tree = usvg::Tree::from_str(&fragment, &options).ok()?;
        let bounds = tree.root().abs_layer_bounding_box();
        let (left, top) = (bounds.x().floor(), bounds.y().floor());
        let (width, height) = (
            (bounds.right().ceil() - left) as u32,
            (bounds.bottom().ceil() - top) as u32,
        );
        let samples = u32::from(merge.unwrap_or(1));
        let (columns, rows) = (width.checked_mul(samples)?, height.checked_mul(samples)?);
        if columns == 0
            || rows == 0
            || u64::from(columns).checked_mul(u64::from(rows))? > MAX_PIXELS
        {
            return None;
        }
        let mut pixmap = tiny_skia::Pixmap::new(columns, rows)?;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, -left * scale, -top * scale),
            &mut pixmap.as_mut(),
        );
        let png = pixmap.encode_png().ok()?;
        encoded_bytes = encoded_bytes.checked_add(png.len())?;
        if encoded_bytes > MAX_BYTES {
            return None;
        }
        let mut image = format!("<image data-rhwp-wmf-mask-grid=\"1\" x=\"{left}\" y=\"{top}\" width=\"{width}\" height=\"{height}\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,");
        base64::engine::general_purpose::STANDARD.encode_string(&png, &mut image);
        image.push_str("\"/>");
        edits.push((range, image));
    }
    if edits.is_empty() {
        return None;
    }
    let mut output = source.to_owned();
    for (range, replacement) in edits.into_iter().rev() {
        output.replace_range(range, &replacement);
    }
    (output.len() <= MAX_BYTES).then(|| output.into_bytes())
}
