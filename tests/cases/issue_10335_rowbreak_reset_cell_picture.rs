//! 관계형 — [#10335] 저장 쪽 되감김이 있는 1×1 RowBreak 칸은 자리차지 그림을 첫 조각에 두고 되감긴 뒤 내용을 둘째 조각에 그린다.
//! 주석 갱신 2026-12-15 00:25 +0900.
//! 측정 2026-12-15, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(2px 이웃, 96 DPI),
//! 한/글 2020 Print 8쪽 대 rhwp 8쪽. 4쪽(첫 조각) Native 99.99·fresh WASM 99.99, 5쪽(둘째 조각)
//! Native 21.05 → 99.92·fresh WASM 100.00. 전쪽 최저 Native 99.88·fresh WASM 99.96(8쪽).
//! 증거: `mydocs/pr/assets/issue_10335/{native,wasm}/rowbreak_reset_cell_picture_silhouette.tsv`,
//! `mydocs/pr/assets/issue_10335/{review,overlay}/`.
//!
//! 원본 `samples/issue10335/rowbreak_reset_cell_picture.hwp` 는 공개 보고서 1191000
//! 「과학기술정책 역량」(HWP 5.0, 391쪽, 한/글 2010 저장)의 306~307쪽을 `rhwp extract-pages`
//! 로 남긴 발췌본이다. 기준 PDF `pdf/issue10335/rowbreak_reset_cell_picture-hancom2020.pdf`
//! (한/글 2020 엔진 Hwp 11.0.0.9172 Print, 8쪽). 원본 전체도 같은 엔진 Print 에서 391쪽이고
//! 307쪽이 20.31 → 99.91 로 바뀐다.
//!
//! 4쪽 문단 4 의 1×1 RowBreak 자리차지 표 칸: p0~p5(p5 는 글줄 하나 + 문단 기준 자리차지 그림
//! 오프셋 1752·높이 28132HU), p6 에서 vpos 0 으로 되감기고 p6~p14 가 둘째 조각(중첩 표
//! `환산기준표`·`평가`)이다. 한/글은 첫 조각(그림 포함)을 4쪽에, 둘째 조각을 5쪽 머리에 둔다.
//! 수정 전 rhwp 는 칸 높이 측정에서 그림을 빼 표를 나누지 않았고 둘째 조각이 사라졌다.

use std::path::Path;

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10335/rowbreak_reset_cell_picture.hwp";

/// 쪽의 모든 글자(본문·칸)를 이어 붙인다.
fn page_text(document: &DocumentCore, page: u32) -> String {
    let layout: Value =
        serde_json::from_str(&document.get_page_text_layout_native(page).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| run["text"].as_str().unwrap().to_string())
        .collect::<Vec<_>>()
        .join("")
        .split_whitespace()
        .collect()
}

/// SVG 의 `<image>` 세로 범위들.
fn image_spans(svg: &str) -> Vec<(f64, f64)> {
    let attr = |tag: &str, name: &str| -> f64 {
        let key = format!(" {name}=\"");
        let start = tag.find(&key).unwrap() + key.len();
        let end = start + tag[start..].find('"').unwrap();
        tag[start..end].parse().unwrap()
    };
    svg.match_indices("<image ")
        .map(|(at, _)| {
            let tag = &svg[at..at + svg[at..].find('>').unwrap()];
            let y = attr(tag, "y");
            (y, y + attr(tag, "height"))
        })
        .collect()
}

#[test]
fn reset_cell_keeps_picture_in_first_fragment_and_draws_the_second() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let document = DocumentCore::from_bytes(&std::fs::read(root.join(SAMPLE)).unwrap()).unwrap();
    assert_eq!(document.page_count(), 8, "독립 한컴 2020 Print 쪽수");

    let first = page_text(&document, 3);
    let second = page_text(&document, 4);
    // 첫 조각(되감김 앞 p0~p5)은 4쪽, 둘째 조각(p6~)은 5쪽에 한 번씩만 있다.
    assert!(first.contains("역량평가와진단의방법"), "{first}");
    assert!(first.contains("행동기준표(예시)"), "{first}");
    assert!(!first.contains("환산기준표를설정"), "{first}");
    for needle in ["환산기준표를설정", "환산점수", "고객지향성’의현재수준은"]
    {
        assert!(second.contains(needle), "5쪽에 {needle} 없음: {second}");
        assert!(!first.contains(needle), "4쪽에 {needle} 중복");
    }
    // 둘째 조각 뒤 본문이 같은 쪽에서 이어진다.
    let tail_at = second.find("보직자는").expect("표 뒤 본문");
    assert!(second.find("환산기준표를설정").unwrap() < tail_at);

    // 첫 조각의 그림은 4쪽에서 그 칸의 글줄 아래, 쪽 안에 그려지고 5쪽에는 없다.
    let svg = document.render_page_svg_native(3).unwrap();
    let page_height = {
        let root_tag = &svg[svg.find("<svg").unwrap()..];
        let key = " height=\"";
        let start = root_tag.find(key).unwrap() + key.len();
        root_tag[start..start + root_tag[start..].find('"').unwrap()]
            .trim_end_matches("px")
            .parse::<f64>()
            .unwrap()
    };
    let layout: Value =
        serde_json::from_str(&document.get_page_text_layout_native(3).unwrap()).unwrap();
    let heading_y = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains("가정"))
        .map(|run| run["y"].as_f64().unwrap())
        .expect("첫 조각 글줄");
    let pictures = image_spans(&svg);
    assert_eq!(pictures.len(), 1, "4쪽 그림");
    let (top, bottom) = pictures[0];
    assert!(
        heading_y < top && top < bottom && bottom < page_height,
        "그림 {top}..{bottom}"
    );
    assert!(
        image_spans(&document.render_page_svg_native(4).unwrap()).is_empty(),
        "그림이 둘째 조각으로 넘어감"
    );
}
