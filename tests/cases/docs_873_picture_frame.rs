//! 고정형·관계형. 문서 #873의 그림 틀(OLE 비트맵, 바깥 여백, 안쪽 여백 캡션)을 검사한다.
//! 주석 갱신 2026-12-27T12:46:12+09:00 (새 파일).
//! 고정형은 46·47쪽 그림 위끝의 한글 2020 인쇄본 좌표(±2px)이고, 45쪽 채움과 52쪽 캡션은 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! road-hierarchy.hwp: 전체 96쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 45쪽 100.00 / 100.00, 46쪽 100.00 / 100.00, 47쪽 99.98 / 99.98, 52쪽 99.98 / 100.00.
//!   전쪽 최저: Native 92.65(15쪽), fresh WASM 92.78(15쪽).
//! 증거: mydocs/pr/assets/issue_873_picture_frame/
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
