//! 관계형·고정형 회귀. 다단의 앞 글줄과 이어지는 저장 앵커가 각 단의 자리차지 표 원점을 정한다.
//! 주석 갱신 2026-12-30 07:15 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 18281413 전체 3쪽 순서로 Native / fresh WASM 일치율(%)을 기록했다. 표 윗변은 독립 PDF 192dpi 확대 판독.
//! 99.79, 99.58, 99.92 / 99.86, 99.87, 99.92 (전쪽 최저 99.58 / 99.86).
//! 근거 mydocs/pr/assets/oldest3_20261230/11068/18281413/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest3_20261230/11068.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{control::Control, shape::TextWrap};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn column_table(node: &RenderNode, para: usize) -> Option<BoundingBox> {
    if matches!(&node.node_type, RenderNodeType::Table(t)
        if t.para_index == Some(para) && t.control_index == Some(0) && t.cell_context.is_none())
    {
        return Some(node.bbox);
    }
    node.children
        .iter()
        .find_map(|child| column_table(child, para))
}

#[test]
fn issue_11068_stored_column_titles_clear_their_floating_tables() {
    let bytes = std::fs::read("samples/issue11068/18281413.hwp").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 3);
    let section = &doc.document().sections[0];
    let page = &section.section_def.page_def;
    let body_top = f64::from(page.margin_top + page.margin_header);
    for (index, left, right, right_top) in [(0, 3, 8, 162.3), (1, 13, 18, 166.5)] {
        let tree = doc.build_page_render_tree(index).unwrap();
        let left_box = column_table(&tree.root, left).unwrap();
        let right_box = column_table(&tree.root, right).unwrap();
        assert!(left_box.x + left_box.width < right_box.x);
        for (pi, bbox, expected) in [(left, left_box, 162.3), (right, right_box, right_top)] {
            let host = &section.paragraphs[pi];
            let Control::Table(table) = &host.controls[0] else {
                panic!("문단 {pi}의 표 누락")
            };
            assert!(!table.common.treat_as_char);
            assert_eq!(table.common.text_wrap, TextWrap::TopAndBottom);
            let title = section.paragraphs[pi - 1].line_segs.last().unwrap();
            let title_end = title.vertical_pos + title.line_height + title.line_spacing;
            assert_eq!(title_end, host.line_segs[0].vertical_pos);
            let origin = body_top + f64::from(title_end) + f64::from(table.outer_margin_top);
            assert!(
                (bbox.y - origin * 96.0 / 7200.0).abs() < 1.0,
                "pi={pi} {bbox:?}"
            );
            assert!((bbox.y - expected).abs() <= 2.0, "pi={pi} {bbox:?}");
        }
    }
    // 마지막 쪽은 다른 구역의 한 단 표다.
    let last = doc.build_page_render_tree(2).unwrap();
    let single = column_table(&last.root, 4).unwrap();
    assert!((single.y - 183.5).abs() <= 2.0, "{single:?}");
}
