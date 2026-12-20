//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: db747cba09 2026-12-20T16:19:16+09:00.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9566, Native 2쪽 최저 99.64%, fresh WASM 2쪽 최저 99.53%.
//! Native 쪽별 점수: 99.64, 100.00%.
//! WASM 쪽별 점수: 99.53, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9566/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9566/wasm/silhouette.tsv.
//!
//! #9566: rewriting a Hancom section must not transfer its cell metrics to rhwp.
use rhwp::{
    diagnostics::render_geom_diff::diff_render_geometry,
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn collect_tables<'a>(node: &'a RenderNode, tables: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        tables.push(node);
    }
    for child in &node.children {
        collect_tables(child, tables);
    }
}

#[test]
fn organization_grid_and_budget_symbol_preserve_print_positions() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    let tree = doc.build_page_render_tree(1).unwrap();
    let mut tables = Vec::new();
    collect_tables(&tree.root, &mut tables);
    let chart = tables.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(19))
    }).expect("organization chart");
    let terminal_row = chart.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 23 && cell.col == 0)
    }).expect("terminal chart row");
    // Original 13901 HU outer height and 9400 HU prefix. The independent
    // Print terminal border starts at 274.42px and ends at 334.35px.
    assert!((chart.bbox.height - 13901.0 / 75.0).abs() <= 0.5);
    assert!((terminal_row.bbox.y - chart.bbox.y - 9400.0 / 75.0).abs() <= 0.5);

    let trace: serde_json::Value = serde_json::from_str(
        &doc.get_font_decision_trace_native(1, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let dots: Vec<_> = trace["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|record| {
            record["source"]["character"] == "⋅" && record["document"]["face"] == "맑은 고딕"
        })
        .collect();
    assert_eq!(dots.len(), 7);
    for dot in dots {
        let shape = &doc.document().doc_info.char_shapes
            [dot["source"]["charShapeId"].as_u64().unwrap() as usize];
        let width = dot["layoutMetric"]["baseAdvanceHwpunit"].as_f64().unwrap();
        assert!((width - f64::from(shape.base_size) * 970.0 / 1000.0).abs() <= 1.0);
    }
}

fn assert_same_layout(before: &DocumentCore, after: &DocumentCore, label: &str) {
    let diff = diff_render_geometry(before, after).unwrap();
    assert!(!diff.page_count_mismatch(), "{label}: page count");
    assert!(!diff.any_structure_mismatch(), "{label}: tree structure");
    assert!(diff.max_disp < 1e-6, "{label}: {}px", diff.max_disp);
}

#[test]
fn editing_body_text_keeps_unedited_cell_geometry_for_two_saves() {
    let mut edited =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    edited.insert_text_native(0, 15, 0, "가").unwrap();
    let first = DocumentCore::from_bytes(&edited.export_hwp_native().unwrap()).unwrap();
    let second = DocumentCore::from_bytes(&first.export_hwp_native().unwrap()).unwrap();
    assert_same_layout(&edited, &first, "first save");
    assert_same_layout(&first, &second, "second save");
    assert!(
        first
            .document()
            .extra_streams
            .iter()
            .any(|(name, _)| name == "/RhwpLineSegTags"),
        "tag marker remains for generated lines"
    );
    assert!(
        first
            .document()
            .extra_streams
            .iter()
            .any(|(name, _)| name == "/RhwpPreservedLineCache"),
        "source cell metrics have separate provenance"
    );
}

#[test]
fn rebuilding_section_wire_keeps_source_owned_lines() {
    for input in [
        "samples/mel-001.hwp",
        "samples/multi-table-002.hwp",
        "samples/tac-img-02.hwp",
        "samples/synam-001.hwp",
        "samples/hwp3-sample16-hwp5.hwp",
        "samples/hwp3-sample16-hwp5-2010.hwp",
    ] {
        let bytes = std::fs::read(input).unwrap();
        let original = DocumentCore::from_bytes(&bytes).unwrap();
        let mut rebuilt = original.document().clone();
        for section in &mut rebuilt.sections {
            section.raw_stream = None;
        }
        let saved = rhwp::serializer::serialize_document(&rebuilt).unwrap();
        let first = DocumentCore::from_bytes(&saved).unwrap();
        let second = DocumentCore::from_bytes(&first.export_hwp_native().unwrap()).unwrap();
        assert_same_layout(&original, &first, input);
        assert_same_layout(&first, &second, input);
    }
}
