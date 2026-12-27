//! 고정형·관계형. 문서 #873의 그림 틀(OLE 비트맵, 바깥 여백, 안쪽 여백 캡션)을 검사한다.
//! 주석 갱신 2026-12-27T16:18:51+09:00 (통합 보정 후 재측정).
//! 고정형은 46·47쪽 그림 위끝의 한글 2020 인쇄본 좌표(±2px)이고, 45쪽 채움과 52쪽 캡션은 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! road-hierarchy.hwp: 전체 96쪽(한글 2020 인쇄본과 같음).
//!   통합본 Native / fresh WASM: 15쪽 99.74 / 99.82, 21쪽 99.17 / 99.20.
//!   45·46쪽 각각 99.99 / 99.99, 47·52쪽 각각 99.97 / 99.97.
//!   전쪽 최저: Native 98.71(51쪽), fresh WASM 98.70(51쪽).
//! 원 PR의 15쪽은 Native 92.65, WASM 92.78이었다. 글머리표 전진과 본문 위치를 함께 검증한다.
//! 증거: mydocs/pr/assets/integration_10920_10946_20261227/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

const ROAD: &str = "samples/docs873/road-hierarchy.hwp";

fn page_svg(page: u32) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROAD);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes)
        .expect("open")
        .render_page_svg_native(page)
        .expect("render")
}

fn attribute(tag: &str, name: &str) -> Option<f64> {
    let value = tag.split_once(&format!(" {name}=\""))?.1;
    value.split_once('"')?.0.parse().ok()
}

/// 좌표를 가진 그림 태그(자른 그림은 감싼 `<svg>`)의 여는 부분.
fn pictures(svg: &str) -> Vec<&str> {
    svg.match_indices('<')
        .map(|(at, _)| &svg[at..])
        .filter(|tag| tag.starts_with("<image ") || tag.starts_with("<svg x="))
        .filter(|tag| attribute(&tag[..tag.len().min(200)], "x").is_some())
        .collect()
}

/// 비트맵만 가진 OLE도 저장된 개체 틀 전체를 채운다. 비율을 지키면 틀 안에 빈 띠가 남는다.
#[test]
fn docs_873_ole_bitmap_fills_its_frame() {
    let svg = page_svg(44);
    let pictures = pictures(&svg);
    assert_eq!(pictures.len(), 2);
    for tag in pictures {
        let open = &tag[..tag.find("href").expect("href")];
        assert!(open.contains("preserveAspectRatio=\"none\""), "{open}");
    }
}

/// 저장 줄 높이가 그림과 위아래 바깥 여백의 합이면 그림은 위 여백만큼 내려온다.
#[test]
fn docs_873_cell_picture_keeps_its_stored_top_margin() {
    for (page, hancom) in [(45, 208.89), (46, 584.96)] {
        let svg = page_svg(page);
        let top = attribute(pictures(&svg)[0], "y").unwrap();
        assert!(
            (top - hancom).abs() <= 2.0,
            "{}쪽: {top:.2}, 한글 {hancom:.2}",
            page + 1
        );
    }
}

/// 위 캡션은 안쪽 여백을 뺀 그림의 왼쪽에서 시작한다.
#[test]
fn docs_873_caption_starts_at_the_picture_inside_its_padding() {
    let svg = page_svg(51);
    let pictures = pictures(&svg);
    assert_eq!(pictures.len(), 2);
    for picture in pictures {
        let (x, y) = (
            attribute(picture, "x").unwrap(),
            attribute(picture, "y").unwrap(),
        );
        // 그림 바로 위 글줄의 가장 왼쪽 글자.
        let caption = svg
            .match_indices("<text x=\"")
            .map(|(at, _)| &svg[at..])
            .filter(|tag| {
                let baseline = attribute(tag, "y").unwrap();
                (y - 30.0..y).contains(&baseline)
            })
            .map(|tag| attribute(tag, "x").unwrap())
            .fold(f64::INFINITY, f64::min);
        assert!((caption - x).abs() <= 1.0, "캡션 {caption:.2}, 그림 {x:.2}");
    }
}

/// 관계형. 한컴 2020 인쇄본에서 첫 글머리표와 다음 글자의 간격은
/// 11pt 한 칸의 절반보다 작다. 대체 글꼴의 폭에 원본 장평과 자간도 적용해야 한다.
#[test]
fn docs_873_bullet_uses_batang_advance_before_the_body() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text == "•" {
                let json = serde_json::to_value(&run.style).unwrap();
                assert!(json.get("early_batang_bullet").is_none());
            }
            out.push((&run.text, node.bbox.x, node.bbox.y));
        }
        for child in &node.children {
            runs(child, out);
        }
    }
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(ROAD)).unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let tree = core.build_page_render_tree(14).unwrap();
    let mut text = Vec::new();
    runs(&tree.root, &mut text);
    let pair = text
        .windows(2)
        .find(|pair| pair[0].0 == "•" && pair[1].0.starts_with("고속도로에"))
        .expect("첫 글머리표 바로 뒤의 본문");
    let advance = pair[1].1 - pair[0].1;
    let em = 11.0 * 96.0 / 72.0;
    assert!((pair[0].2 - pair[1].2).abs() < 0.1);
    assert!(
        (0.44..0.49).contains(&(advance / em)),
        "본문 전진 {advance}"
    );
}
