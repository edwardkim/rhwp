//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신 2026-12-22T11:52:22+09:00. 직전 파일 커밋 2026-12-22T11:46:36+09:00 3d4260ecf30352dced9e61c14b5a1fc20303e96a.
//! 위 또는 아래 안 여백만 키운 편집본은 실제 대상 셀의 높이와 다음 표까지의 간격을 비교한다.
//! 독립 인쇄 결과가 없는 편집본의 절대 위치는 고정하지 않는다.
//!
//! 주석 갱신 2026-12-21T15:09:45+09:00. 직전 파일 커밋 2026-12-21T04:50:53+09:00 69604b1408d2ba01fb7b45e74d67055624ed8fc6.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9566, Native 2쪽 최저 99.64%, fresh WASM 2쪽 최저 99.53%.
//! Native 쪽별 점수: 99.64, 100.00%.
//! WASM 쪽별 점수: 99.53, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9566/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9566/wasm/silhouette.tsv.
//!
//! 본문 15번 문단 편집 직후와 측정 캐시를 비운 직후에도 원본 19번 문단의
//! 조직도 높이와 마지막 행의 상대 위치를 편집 전과 비교한다. 편집본의 고정 좌표는 쓰지 않는다.
//!
//! 편집 중 병합 셀의 가로 여백만 바꾼 대조군에서 글자가 셀 안에 남고 다음 표도 함께 내려가는지 확인한다.
//!
//! 표의 선언과 행 합이 맞지 않아 저장 격자를 쓸 수 없는 경우에도 같은 선언을 가진
//! 너비 대조군과 비교하고, 저장 후 다시 연 문서에서 뒤 표가 겹치지 않는지 확인한다.
//!
//! 셀 속성으로 좁힌 표를 HWP로 다시 연 뒤 원래 너비로 복원한다. 후속 입력, 복원,
//! 재저장 후 다음 표와의 간격과 마지막 행의 상대 높이를 비교한다.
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

fn chart_frame(doc: &DocumentCore) -> (f64, f64) {
    let tree = doc.build_page_render_tree(1).unwrap();
    let mut tables = Vec::new();
    collect_tables(&tree.root, &mut tables);
    let chart = tables.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(19))
    }).expect("organization chart");
    let terminal_row = chart.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 23 && cell.col == 0)
    }).expect("terminal chart row");
    (chart.bbox.height, terminal_row.bbox.y - chart.bbox.y)
}

#[test]
fn organization_grid_and_budget_symbol_preserve_print_positions() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    let (height, last_row_offset) = chart_frame(&doc);
    // Original 13901 HU outer height and 9400 HU prefix. The independent
    // Print terminal border starts at 274.42px and ends at 334.35px.
    assert!((height - 13901.0 / 75.0).abs() <= 0.5);
    assert!((last_row_offset - 9400.0 / 75.0).abs() <= 0.5);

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
fn body_edit_keeps_sparse_chart_rows_even_after_full_remeasurement() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    let (original_height, original_offset) = chart_frame(&doc);
    let check = |doc: &DocumentCore| {
        let (height, offset) = chart_frame(doc);
        assert!(
            (height - original_height).abs() < 1e-6,
            "{height} vs {original_height}"
        );
        assert!(
            (offset - original_offset).abs() < 1e-6,
            "{offset} vs {original_offset}"
        );
    };
    doc.insert_text_native(0, 15, 0, "가").unwrap();
    check(&doc);

    // Rebuild without inheriting the unedited chart's measured rows.
    doc.set_document(doc.document().clone());
    check(&doc);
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

#[test]
fn an_edited_chart_expands_and_aligns_a_rewrapped_merged_cell() {
    // 1 HU의 반올림 차이로 표가 저장 줄보다 약간 작은 경우도 같은 경로다.
    check_rewrapped_chart(0);
    check_rewrapped_chart(1);
}

#[test]
fn rewrapped_chart_reserves_its_height_when_the_stored_grid_does_not_close() {
    // 같은 원본에서 표 선언만 줄여 행 높이 합보다 1 HU 작게 만든다.
    check_rewrapped_chart(2);
}

fn chart_and_following_table(root: &RenderNode) -> (&RenderNode, &RenderNode) {
    let mut tables = Vec::new();
    collect_tables(root, &mut tables);
    let table_at = |para| {
        tables
            .iter()
            .copied()
            .find(|node| matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(para)))
            .unwrap()
    };
    (table_at(19), table_at(20))
}

#[test]
fn vertical_padding_keeps_the_following_table_outside_the_grown_chart() {
    for (index, row, col) in [(11, 0, 11), (88, 2, 8)] {
        for spec in [r#"{"paddingTop":2400}"#, r#"{"paddingBottom":2400}"#] {
            let mut doc =
                DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp"))
                    .unwrap();
            let geometry = |doc: &DocumentCore| {
                let page = doc.build_page_render_tree(1).unwrap();
                let (chart, next) = chart_and_following_table(&page.root);
                let target = chart.children.iter().find(|node| {
                    matches!(&node.node_type, RenderNodeType::TableCell(c) if c.row == row && c.col == col)
                }).unwrap();
                (
                    target.bbox.height,
                    next.bbox.y - (chart.bbox.y + chart.bbox.height),
                )
            };
            let (initial, gap) = geometry(&doc);
            assert!(gap > 0.0);
            let check = |doc: &DocumentCore, step: &str| {
                let (height, gap) = geometry(doc);
                assert!(
                    height > initial,
                    "{step} 셀 {index} {spec} 높이 {initial} → {height}"
                );
                assert!(gap >= -1e-6, "{step} 셀 {index} {spec} 표 사이 간격 {gap}");
            };

            doc.set_cell_properties_native(0, 19, 0, index, spec)
                .unwrap();
            check(&doc, "편집 직후");
            let mut fresh = DocumentCore::new_empty();
            fresh.set_document(doc.document().clone());
            check(&fresh, "새 조판");
            for (step, bytes) in [
                ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
                ("HWPX", doc.export_hwpx_native().unwrap()),
            ] {
                check(&DocumentCore::from_bytes(&bytes).unwrap(), step);
            }
        }
    }
}

fn check_rewrapped_chart(shorter_by: u32) {
    use rhwp::model::{control::Control, document::Document, table::Table};
    fn chart_mut(state: &mut Document) -> &mut Table {
        state.sections[0].paragraphs[19]
            .controls
            .iter_mut()
            .find_map(|c| match c {
                Control::Table(t) => Some(t.as_mut()),
                _ => None,
            })
            .unwrap()
    }
    fn collect_runs<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        if matches!(&node.node_type, RenderNodeType::TextRun(run) if !run.text.is_empty()) {
            out.push(node);
        }
        for child in &node.children {
            collect_runs(child, out);
        }
    }

    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    doc.insert_text_native(0, 15, 0, "가").unwrap();
    if shorter_by != 0 {
        let mut state = doc.document().clone();
        chart_mut(&mut state).common.height -= shorter_by;
        doc.set_document(state);
    }
    let (original_height, original_last_row) = chart_frame(&doc);
    // 같은 세로 치수와 한 줄짜리 글줄 기록을 둔 채 안쪽 너비만 줄인다.
    let mut state = doc.document().clone();
    let table = chart_mut(&mut state);
    let cell = table
        .cells
        .iter_mut()
        .find(|cell| cell.paragraphs.iter().any(|p| p.text == "정책보좌관"))
        .unwrap();
    assert!(cell.row_span > 1);
    assert_eq!(cell.paragraphs[0].line_segs.len(), 1);
    let original_line = f64::from(cell.paragraphs[0].line_segs[0].line_height) / 75.0;
    let mut padding = cell.effective_padding(&table.padding);
    let inset = cell.width.checked_sub(2000).unwrap();
    padding.left = (inset / 2).try_into().unwrap();
    padding.right = (inset - inset / 2).try_into().unwrap();
    cell.padding = padding;
    cell.set_apply_inner_margin(true);
    let position = (cell.row, cell.col);
    doc.set_document(state);

    let check = |doc: &DocumentCore| {
        let tree = doc.build_page_render_tree(1).unwrap();
        let (chart, next) = chart_and_following_table(&tree.root);
        let end = chart.bbox.y + chart.bbox.height;
        assert!(
            next.bbox.y + 0.5 >= end,
            "조직도의 아래 경계 {end}px, 다음 표의 시작 {}px",
            next.bbox.y
        );
        let cell = chart
            .children
            .iter()
            .find(|node| matches!(&node.node_type, RenderNodeType::TableCell(c) if (c.row, c.col) == position))
            .unwrap();
        let mut runs = Vec::new();
        collect_runs(cell, &mut runs);
        let text: String = runs
            .iter()
            .filter_map(|n| match &n.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(text, "정책보좌관");
        let first = runs.first().unwrap().bbox.y;
        let last = &runs.last().unwrap().bbox;
        assert!(last.y > first, "줄이 바뀌는 대조군");
        assert!(
            cell.bbox.height + 0.5 >= last.y + last.height - first,
            "세로 병합 셀의 높이 {}px, 글줄의 높이 {}px",
            cell.bbox.height,
            last.y + last.height - first
        );
        assert!(
            first >= cell.bbox.y - 0.5
                && last.y + last.height <= cell.bbox.y + cell.bbox.height + 0.5,
            "셀의 아래 경계 {}px, 마지막 글줄의 끝 {}px",
            cell.bbox.y + cell.bbox.height,
            last.y + last.height
        );
        // 이 표는 셀의 위아래 여백이 없다. 늘어난 글줄 외에 뒤쪽의
        // 가늘거나 비어 있는 행까지 키우지 않는다.
        let growth = last.y + last.height - first - original_line;
        let (height, last_row) = chart_frame(doc);
        assert!(
            (height - original_height - growth).abs() < 0.5,
            "글줄 증가 {growth}px, 표 증가 {}px",
            height - original_height
        );
        assert!(
            (last_row - original_last_row - growth).abs() < 0.5,
            "글줄 증가 {growth}px, 마지막 행 이동 {}px",
            last_row - original_last_row
        );
    };
    check(&doc);
    let mut reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    check(&reopened);
    reopened.insert_text_native(0, 15, 1, "나").unwrap();
    check(&reopened);
    let twice = DocumentCore::from_bytes(&reopened.export_hwp_native().unwrap()).unwrap();
    check(&twice);
}

#[test]
fn widening_a_reopened_merged_cell_releases_the_old_line_heights() {
    use rhwp::model::control::Control;

    for inner in [2000, 1100] {
        let mut doc =
            DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
        let Control::Table(table) = &doc.document().sections[0].paragraphs[19].controls[0] else {
            panic!("조직도");
        };
        let (index, cell) = table
            .cells
            .iter()
            .enumerate()
            .find(|(_, cell)| cell.paragraphs.iter().any(|p| p.text == "정책보좌관"))
            .unwrap();
        assert!(cell.row_span > 1);
        let pad = cell.effective_padding(&table.padding);
        let original = serde_json::json!({
            "paddingLeft":pad.left, "paddingRight":pad.right, "applyInnerMargin":true,
        });
        let inset = cell.width.checked_sub(inner).unwrap();
        let narrow = serde_json::json!({
            "paddingLeft":inset/2, "paddingRight":inset-inset/2, "applyInnerMargin":true,
        });
        let resize = |doc: &mut DocumentCore, value: &serde_json::Value| {
            doc.set_cell_properties_native(0, 19, 0, index, &value.to_string())
                .unwrap();
        };
        resize(&mut doc, &narrow);
        doc.insert_text_native(0, 15, 0, "가").unwrap();
        let mut reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
        let narrow_frame = chart_frame(&reopened);
        let before = reopened.save_snapshot_native();
        resize(&mut reopened, &original);

        let check = |doc: &DocumentCore| {
            let tree = doc.build_page_render_tree(1).unwrap();
            let (chart, next) = chart_and_following_table(&tree.root);
            let end = chart.bbox.y + chart.bbox.height;
            assert!(
                end <= next.bbox.y + 0.5,
                "너비를 복원한 조직도 끝 {end}px, 다음 표의 시작 {}px",
                next.bbox.y
            );
            let frame = chart_frame(doc);
            assert!(frame.0 < narrow_frame.0);
            assert!((frame.0 - frame.1 - (narrow_frame.0 - narrow_frame.1)).abs() < 1e-6);
            frame
        };
        let wide_frame = check(&reopened);
        let after = reopened.save_snapshot_native();
        // 이어 편집해도 줄어든 행을 로드 시점의 높이로 되돌리지 않는다.
        reopened.insert_text_native(0, 15, 1, "나").unwrap();
        assert_eq!(check(&reopened), wide_frame);
        reopened.restore_snapshot_native(before).unwrap();
        assert_eq!(chart_frame(&reopened), narrow_frame);
        reopened.restore_snapshot_native(after).unwrap();
        assert_eq!(check(&reopened), wide_frame);
        let saved = DocumentCore::from_bytes(&reopened.export_hwp_native().unwrap()).unwrap();
        assert_eq!(check(&saved), wide_frame);
    }
}
