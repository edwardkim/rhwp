//! 관계형·고정형. 묶음 글상자의 줄 끝과 번호 상자의 방향·크기를 한컴 인쇄본과 대조한다.
//! 주석 갱신 2026-12-08T15:30:22+09:00.
//! 2026-12-08 한컴 2020, 96 DPI 보정 전 2px 실루엣 일치율(Native / fresh WASM).
//! 농진청 원본 3쪽 99.98% / 99.50%, 7쪽 98.22% / 98.57%, 38쪽 최저 93.27% / 89.92%.
//! 4쪽 발췌본의 2쪽 99.98% / 99.48%, 3쪽 99.96% / 99.38%, 전쪽 최저 96.65% / 97.52%.
//! 근거는 `mydocs/pr/assets/pest-scouting-manual/README.md`와 `tests/fixtures/group-text-page-hide/README.md`에 있다.
use std::path::Path;

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn text_lines(node: &RenderNode, lines: &mut Vec<String>) {
    if let RenderNodeType::TextLine(_) = &node.node_type {
        let line: String = node
            .children
            .iter()
            .filter_map(|child| {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    Some(run.display_or_text())
                } else {
                    None
                }
            })
            .collect();
        if !line.trim().is_empty() {
            lines.push(line);
        }
    } else {
        for child in &node.children {
            text_lines(child, lines);
        }
    }
}

fn assert_printed_body(doc: &DocumentCore, page: u32) {
    // 한컴 2020의 전쪽 인쇄본에서 읽은 세 문단의 줄 끝이다.
    let endings = [
        "규정된 절",
        "대응하여야 한다.",
        "심각한 상",
        "따라 융통",
        "적으로 대응한다.",
        "예찰 방법",
        "발생 및",
        "수정․보완되어야 한다.",
    ];
    let tree = doc.build_page_render_tree(page).unwrap();
    let mut lines = Vec::new();
    text_lines(&tree.root, &mut lines);
    let first = lines
        .iter()
        .position(|s| s.contains("이 매뉴얼과"))
        .unwrap();
    let body = lines.get(first..first + endings.len()).unwrap();
    for (line, ending) in body.iter().zip(endings) {
        assert!(
            line.trim_end().ends_with(ending),
            "쪽 {}, 기대한 줄 끝 {ending:?}, 실제 {line:?}",
            page + 1
        );
    }
    assert!(lines.iter().all(|s| s.trim() != "되어야 한다."));
}

#[test]
fn grouped_manual_text_matches_the_printed_line_breaks_on_both_pages() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/group-text-page-hide/grouped-manual-text.hwpx"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 4);
    for page in [1, 2] {
        assert_printed_body(&doc, page);
    }
}

#[test]
fn original_pest_scouting_manual_matches_the_printed_body_on_page_three() {
    assert_printed_body(&original_manual(), 2);
}

fn original_manual() -> DocumentCore {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/crop-protection/rda-pest-scouting-manual-2025.hwpx");
    DocumentCore::from_bytes(&std::fs::read(source).unwrap()).unwrap()
}

#[test]
fn manual_number_boxes_match_the_printed_upright_squares() {
    let doc = original_manual();
    let tree = doc.build_page_render_tree(6).unwrap();
    let mut boxes = Vec::new();
    collect_boxes(&tree.root, &mut boxes);
    boxes.sort_by_key(|(p, _, _, _)| *p);
    assert_eq!(boxes.len(), 4);
    // 한컴 2020 인쇄본 7쪽의 번호 상자는 한 변이 약 10.5 mm인 정사각형이다.
    for (para, rotation, width, height) in boxes {
        assert_eq!(rotation, 0.0, "문단 {para}");
        assert!((width - 39.68).abs() < 0.15, "문단 {para}, 너비 {width}");
        assert!((height - 39.68).abs() < 0.15, "문단 {para}, 높이 {height}");
    }
}

fn collect_boxes(node: &RenderNode, boxes: &mut Vec<(usize, f64, f64, f64)>) {
    if let RenderNodeType::Rectangle(rect) = &node.node_type {
        if let Some(para @ (37 | 41 | 47 | 51)) = rect.para_index {
            if rect.control_index == Some(0) {
                boxes.push((
                    para,
                    rect.transform.rotation,
                    node.bbox.width,
                    node.bbox.height,
                ));
            }
        }
    }
    for child in &node.children {
        collect_boxes(child, boxes);
    }
}
