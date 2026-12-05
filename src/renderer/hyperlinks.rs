//! 출력 페이지의 링크 사각형과 공통 URI 표현 (#6963).
#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashSet;

use super::render_tree::BoundingBox;

/// 페이지 좌상단 기준 CSS px. PDF writer에서만 72/96 배율과 y축 반전을 적용한다.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PdfLink {
    pub uri: String,
    pub rect: BoundingBox,
}

fn valid_export_link(uri: &str) -> bool {
    if let Some(name) = uri.strip_prefix('#') {
        // 내부 링크는 등록된 책갈피 이름으로 찾는다. 이름의 끝 공백도 일치해야 한다.
        !name.trim().is_empty() && !name.chars().any(char::is_control)
    } else {
        crate::model::hyperlink::classify_destination(uri).is_some()
    }
}

/// URI/SVG serialization only. Local PDF files and internal destinations use
/// their own action writers; the model always retains the original spelling.
pub fn export_uri(uri: &str) -> Option<String> {
    if !valid_export_link(uri) {
        return None;
    }
    let mut out = String::new();
    for byte in uri.bytes() {
        if byte.is_ascii() && byte != b' ' {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    Some(out)
}

pub(crate) fn clipped_rect(rect: BoundingBox, clip: BoundingBox) -> Option<BoundingBox> {
    if [
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        clip.x,
        clip.y,
        clip.width,
        clip.height,
    ]
    .iter()
    .any(|n| !n.is_finite())
        || rect.width <= 0.0
        || rect.height <= 0.0
    {
        return None;
    }
    let x = rect.x.max(clip.x);
    let y = rect.y.max(clip.y);
    let right = (rect.x + rect.width).min(clip.x + clip.width);
    let bottom = (rect.y + rect.height).min(clip.y + clip.height);
    (right > x && bottom > y).then_some(BoundingBox {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

/// 외부 호출자가 주는 annotation도 페이지 경계와 실행 scheme을 검사한다.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn page_links(
    links: &[PdfLink],
    width: f64,
    height: f64,
    destinations: &HashSet<&str>,
    source_index: usize,
) -> Vec<PdfLink> {
    let mut omitted = 0;
    let mut first_omitted = "";
    let page = BoundingBox {
        x: 0.0,
        y: 0.0,
        width,
        height,
    };
    let page_links = links
        .iter()
        .filter_map(|link| {
            let rect = clipped_rect(link.rect, page)?;
            if !valid_export_link(&link.uri) {
                return None;
            }
            if let Some(name) = link.uri.strip_prefix('#') {
                if !destinations.contains(name) {
                    if omitted == 0 {
                        first_omitted = name;
                    }
                    omitted += 1;
                    return None;
                }
            }
            Some(PdfLink {
                uri: link.uri.clone(),
                rect,
            })
        })
        .collect();
    if omitted != 0 {
        eprintln!(
            "경고: PDF 요청 목록 {}번째 쪽에서 내부 링크 {omitted}개를 제외했습니다. 출력된 쪽에서 목적지 {:?} 등을 찾을 수 없습니다.",
            source_index + 1,
            first_omitted,
        );
    }
    page_links
}

/// 브라우저 인쇄용 SVG에도 같은 페이지 좌표를 사용한다. 잉크는 추가하지 않는다.
pub(crate) fn append_svg_links(svg: &mut String, links: &[PdfLink]) {
    use std::fmt::Write;
    fn escape(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
    if links.is_empty() {
        return;
    }
    let Some(end) = svg.rfind("</svg>") else {
        return;
    };
    let mut overlay = String::from("<g data-rhwp-hyperlinks=\"true\">\n");
    for link in links {
        let Some(uri) = export_uri(&link.uri) else {
            continue;
        };
        let b = link.rect;
        let _ = writeln!(overlay, "<a href=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"transparent\" stroke=\"none\"/></a>", escape(&uri), b.x, b.y, b.width, b.height);
    }
    overlay.push_str("</g>\n");
    svg.insert_str(end, &overlay);
}

/// Named destination in CSS px of its owning output page.
#[derive(Clone, Debug)]
pub struct PdfNamedDestination {
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// Choose the first valid occurrence of each name in the actual PDF page order.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn exported_destinations(
    destinations: &[Vec<PdfNamedDestination>],
    source_indices: impl IntoIterator<Item = usize>,
) -> (Vec<Vec<&PdfNamedDestination>>, HashSet<&str>) {
    let mut names = HashSet::new();
    let pages = source_indices
        .into_iter()
        .map(|source_index| {
            destinations
                .get(source_index)
                .into_iter()
                .flatten()
                .filter(|destination| {
                    !destination.name.is_empty()
                        && (destination.x as f32).is_finite()
                        && (destination.y as f32).is_finite()
                        && names.insert(destination.name.as_str())
                })
                .collect()
        })
        .collect();
    (pages, names)
}

/// Portable ASCII key for a PDF named destination. Unicode source names remain
/// in the document model; PDF Name/Str decoding differs between reader APIs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pdf_destination_key(name: &str) -> String {
    use std::fmt::Write;
    let mut output = String::from("rhwp-anchor-");
    for byte in name.bytes() {
        let _ = write!(output, "{byte:02x}");
    }
    output
}
