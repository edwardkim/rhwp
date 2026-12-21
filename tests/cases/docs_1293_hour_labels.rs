//! 관계형(셀 소유·포함·순서)과 고정형(쪽수·표지·출현 횟수)
//! 주석 갱신 2026-12-22T04:23:56+09:00
//! 2026-12-22 한글 2020 Print 대비 96 DPI, 경계 보정 전 2px 실루엣 일치율.
//! hours.hwp와 hours.hwpx 각각 1쪽 중 1쪽 Native/fresh WASM 100.00%/100.00% (전쪽 최저도 동일).
//! insurance.hwp와 insurance.hwpx 각각 3쪽 중 2쪽 Native/fresh WASM 100.00%/100.00%.
//! 두 보험 문서 모두 1~3쪽 최저도 Native/fresh WASM 100.00%/100.00%.
//! 근거는 mydocs/pr/assets/issue_1293_hours/ 아래 각 형식과 출력 경로의 전쪽 TSV와 확대 PNG 참조.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn through_export(name: &str, check: impl Fn(&DocumentCore)) {
    let bytes = std::fs::read(format!(
        "{}/samples/docs1293/{name}.hwp",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let source = DocumentCore::from_bytes(&bytes).unwrap();
    check(&source);
    let export = source.export_hwpx_native().unwrap();
    let reopened = DocumentCore::from_bytes(&export).unwrap();
    check(&reopened);
    let saved = std::fs::read(format!(
        "{}/samples/docs1293/{name}.hwpx",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    check(&DocumentCore::from_bytes(&saved).unwrap());
}

fn find_cells<'a>(node: &'a RenderNode, cells: &mut Vec<(u16, u16, &'a RenderNode)>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        cells.push((cell.row, cell.col, node));
    }
    for child in &node.children {
        find_cells(child, cells);
    }
}

fn labels<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, &'a BoundingBox)>) {
    match &node.node_type {
        RenderNodeType::TableCell(_) => return,
        RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
            out.push((&run.text, &node.bbox))
        }
        _ => {}
    }
    for child in &node.children {
        labels(child, out);
    }
}

fn label(cell: &RenderNode) -> String {
    let mut runs = Vec::new();
    for child in &cell.children {
        labels(child, &mut runs);
    }
    let mut content = String::new();
    for (text, bounds) in runs {
        assert!(
            bounds.x >= cell.bbox.x && bounds.x + bounds.width <= cell.bbox.x + cell.bbox.width,
            "칸의 가로 경계를 벗어난 표지 {text}"
        );
        assert!(
            bounds.y >= cell.bbox.y && bounds.y + bounds.height <= cell.bbox.y + cell.bbox.height,
            "칸의 세로 경계를 벗어난 표지 {text}"
        );
        content.push_str(text);
    }
    content
}

#[test]
fn exported_hours_stay_in_their_own_cells_and_svg() {
    through_export("hours", |core| {
        assert_eq!(core.page_count(), 1);
        let page = core.build_page_render_tree(0).unwrap();
        let mut cells = Vec::new();
        find_cells(&page.root, &mut cells);
        let mut hours = Vec::new();
        for &(row, col, cell) in &cells {
            if row != 0 || col == 0 {
                continue;
            }
            let mut runs = Vec::new();
            for child in &cell.children {
                labels(child, &mut runs);
            }
            if !runs.is_empty()
                && runs
                    .iter()
                    .all(|(s, _)| s.chars().all(|ch| ch.is_ascii_digit()))
            {
                hours.push((cell, label(cell)));
            }
        }
        assert_eq!(hours.len(), 24);
        for (i, (_, text)) in hours.iter().enumerate() {
            assert_eq!(*text, (i + 1).to_string());
        }
        for pair in hours.windows(2) {
            let (a, b) = (&pair[0].0.bbox, &pair[1].0.bbox);
            assert!(a.x < b.x && a.y < b.y + b.height && b.y < a.y + a.height);
        }
        let svg = core.render_page_svg_native(0).unwrap();
        let svg = roxmltree::Document::parse(&svg).unwrap();
        let text: String = svg
            .descendants()
            .filter(|n| n.has_tag_name("text"))
            .filter_map(|n| n.text())
            .collect();
        let sequence: String = (1..=24).map(|n| n.to_string()).collect();
        assert_eq!(text.matches(&sequence).count(), 1);
    });
}

#[test]
fn notice_arrow_is_between_the_recipient_and_the_label_only_on_page_two() {
    through_export("insurance", |core| {
        assert_eq!(core.page_count(), 3);
        for page in 0..3 {
            let svg = core.render_page_svg_native(page).unwrap();
            assert_eq!(svg.matches('◀').count(), usize::from(page == 1));
        }
        let page = core.build_page_render_tree(1).unwrap();
        let mut cells = Vec::new();
        find_cells(&page.root, &mut cells);
        let mut flow = Vec::new();
        for &(row, col, cell) in &cells {
            if row == 24 && matches!(col, 1 | 2 | 4 | 7) {
                flow.push((cell.bbox.x, label(cell)));
            }
        }
        assert_eq!(
            flow.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(),
            ["소속기관(신청인)에 통지", "◀", "통지", "전산입력"]
        );
        assert!(flow.windows(2).all(|pair| pair[0].0 < pair[1].0));
    });
}
