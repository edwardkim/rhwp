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
//! 주석 갱신 2026-12-23T04:42:25+09:00. 직전 파일 커밋 2026-12-22T16:35:40+00:00 07f4a5b57522e61fc7c910fde0502211353cbd0a.
//! 칸 여백을 편집한 뒤 뒤 문단의 위치와, 칸 안에 넣은 조직도의 행을 본문의 같은 표와 비교한다.
//! 칸을 편집한 조직도의 높이와 다음 표까지의 간격, 표가 놓인 줄의 높이를 편집 직후와 다시 연 저장본에서 비교한다.
//!
//! 주석 갱신 2026-12-26T22:55:57+09:00. 직전 파일 커밋 2026-12-22T19:42:25+00:00 e895c06140447516d946b08792a6e91e4f056a33.
//! 표의 기본 안 여백을 물려받는 칸만 다시 조판하는지 확인한다. 파생본의 칸 높이와 다음 표 간격은
//! 편집 전후와 HWP·HWPX로 저장하고 다시 연 결과를 비교한다. 독립 인쇄 좌표를 고정하지 않는다.
//!
//! #9566: rewriting a Hancom section must not transfer its cell metrics to rhwp.
use rhwp::{
    diagnostics::render_geom_diff::diff_render_geometry,
    model::{control::Control, document::Document, table::Table},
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

/// 안 여백을 바꾸면 칸의 모든 문단을 다시 짠다. 앞 문단의 높이가 달라지면 뒤 문단도 새 줄 끝에
/// 이어야 하고, 그대로면 떠 있는 개체 등이 벌려 둔 저장 간격을 지켜야 한다.
#[test]
fn cell_padding_edits_move_only_the_paragraphs_after_a_resized_one() {
    use rhwp::model::{paragraph::Paragraph, table::VerticalAlign};

    fn flow_end(paragraph: &Paragraph) -> i32 {
        let last = paragraph.line_segs.last().unwrap();
        last.vertical_pos + last.line_height + last.line_spacing
    }
    fn paragraphs(doc: &DocumentCore) -> &[Paragraph] {
        doc.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .find_map(|control| match control {
                rhwp::model::control::Control::Table(table) => Some(&table.cells[0].paragraphs[..]),
                _ => None,
            })
            .unwrap()
    }
    fn gap(doc: &DocumentCore) -> i32 {
        let cell = paragraphs(doc);
        cell[1].line_segs[0].vertical_pos - flow_end(&cell[0])
    }
    fn text_lines(node: &RenderNode, lines: &mut Vec<(f64, f64)>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            lines.push((node.bbox.y, node.bbox.height));
        }
        for child in &node.children {
            text_lines(child, lines);
        }
    }

    let first = "가나다라마바사아자차카타파하".repeat(3);
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 2).unwrap()).unwrap();
    let para = created["paraIdx"].as_u64().unwrap() as usize;
    let control = created["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, para, control, 0, 0, 0, &format!("{first}둘째 문단"))
        .unwrap();
    doc.split_paragraph_in_cell_native(0, para, control, 0, 0, first.chars().count(), None)
        .unwrap();
    let source = doc.document().clone();
    // 첫 문단의 저장 줄 수와 두 문단 사이에 더 벌릴 간격만 다른 원본을 연다.
    let open = |stored_lines: usize, extra_gap: i32| {
        let mut state = source.clone();
        state.sections[0].raw_stream = None;
        let rhwp::model::control::Control::Table(table) =
            &mut state.sections[0].paragraphs[para].controls[control]
        else {
            panic!("표");
        };
        let cell = &mut table.cells[0];
        cell.vertical_align = VerticalAlign::Top;
        let end = flow_end(&cell.paragraphs[0]);
        cell.paragraphs[0].line_segs.truncate(stored_lines);
        let shift = flow_end(&cell.paragraphs[0]) - end + extra_gap;
        for line in &mut cell.paragraphs[1].line_segs {
            line.vertical_pos += shift;
        }
        for paragraph in &mut cell.paragraphs {
            paragraph.layout_space_metrics.clear();
            paragraph.cell_lines_edited = false;
        }
        let mut doc = DocumentCore::new_empty();
        doc.set_document(state);
        doc
    };

    // 저장 줄 수가 모자라면 세로 여백만 바꿔도 줄이 늘고, 가로 여백은 칸을 좁혀 줄을 늘린다.
    for (stored_lines, spec) in [
        (1, r#"{"applyInnerMargin":true,"paddingTop":2400}"#),
        (
            usize::MAX,
            r#"{"applyInnerMargin":true,"paddingLeft":5000,"paddingRight":5000}"#,
        ),
    ] {
        let mut doc = open(stored_lines, 0);
        let line_count = paragraphs(&doc)[0].line_segs.len();
        let expected = gap(&doc);
        doc.set_cell_properties_native(0, para, control, 0, spec)
            .unwrap();
        let reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
        for (step, doc) in [("편집 직후", &doc), ("다시 열기", &reopened)] {
            assert!(
                paragraphs(doc)[0].line_segs.len() > line_count,
                "{step} {spec}: 줄이 늘어나는 대조군"
            );
            assert_eq!(gap(doc), expected, "{step} {spec}: 두 문단 사이");
            let tree = doc.build_page_render_tree(0).unwrap();
            let mut tables = Vec::new();
            collect_tables(&tree.root, &mut tables);
            let cell = tables[0]
                .children
                .iter()
                .find(|node| {
                    matches!(&node.node_type, RenderNodeType::TableCell(c) if (c.row, c.col) == (0, 0))
                })
                .unwrap();
            let mut lines = Vec::new();
            text_lines(cell, &mut lines);
            assert!(lines.len() > line_count);
            for pair in lines.windows(2) {
                assert!(
                    pair[0].0 + pair[0].1 <= pair[1].0 + 0.5,
                    "{step} {spec}: 글줄이 겹침 {pair:?}"
                );
            }
        }
    }

    // 줄 수가 그대로인 편집은 저장된 간격을 접지 않는다.
    let mut doc = open(usize::MAX, 3000);
    let positions = |doc: &DocumentCore| -> Vec<i32> {
        paragraphs(doc)
            .iter()
            .flat_map(|paragraph| &paragraph.line_segs)
            .map(|line| line.vertical_pos)
            .collect()
    };
    let before = positions(&doc);
    doc.set_cell_properties_native(
        0,
        para,
        control,
        0,
        r#"{"applyInnerMargin":true,"paddingTop":2400}"#,
    )
    .unwrap();
    assert!(paragraphs(&doc)[0].cell_lines_edited);
    assert_eq!(positions(&doc), before);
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

#[test]
fn editing_body_preserves_a_fitted_sparse_chart_and_its_following_gap() {
    check_fitted_chart(|_| {});
}

/// 저장 글줄과 안 여백의 합이 선언보다 큰 칸은 여백을 편집하지 않은 원본에도 있다.
/// 그 칸 하나 때문에 본문 편집 뒤 표의 높이 맞춤을 멈추면 안 된다.
#[test]
fn a_saved_cell_filled_by_its_padding_keeps_the_chart_fitted_after_a_body_edit() {
    check_fitted_chart(|chart| {
        let row_height = |chart: &Table| {
            chart
                .cells
                .iter()
                .filter(|cell| (cell.row, cell.row_span) == (0, 1))
                .map(|cell| cell.height)
                .max()
        };
        let before = row_height(chart);
        let cell = &mut chart.cells[0];
        let line = &cell.paragraphs[0].line_segs[0];
        let ink = u32::try_from(line.vertical_pos + line.line_height).unwrap();
        cell.padding.top = 141;
        cell.padding.bottom = 141;
        cell.set_apply_inner_margin(true);
        cell.height = ink + 141;
        // 같은 행의 다른 칸이 행 높이를 정하므로 원래 저장 행은 달라지지 않는다.
        assert_eq!(row_height(chart), before);
    });
}

fn check_fitted_chart(adjust: fn(&mut Table)) {
    fn spacing(doc: &DocumentCore) -> f64 {
        let page = doc.build_page_render_tree(1).unwrap();
        let (chart, next) = chart_and_following_table(&page.root);
        next.bbox.y - (chart.bbox.y + chart.bbox.height)
    }

    // 너비와 셀의 저장 줄은 그대로 두고 표의 바깥 높이만 1px 줄인 HWP를 연다.
    let mut source =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    let mut state = source.document().clone();
    state.sections[0].raw_stream = None;
    let chart = chart_mut(&mut state);
    chart.common.height -= 75;
    adjust(chart);
    source.set_document(state);
    let mut doc = DocumentCore::from_bytes(&source.export_hwp_native().unwrap()).unwrap();
    let (height, last_row) = chart_frame(&doc);
    let gap = spacing(&doc);
    assert!(gap > 0.0);
    let check = |doc: &DocumentCore| {
        let (h, last) = chart_frame(doc);
        let after = spacing(doc);
        assert!((after - gap).abs() < 1e-6, "표 사이 간격 {gap} → {after}");
        assert!((height - h).abs() < 1e-6);
        assert!((last_row - last).abs() < 1e-6);
    };

    doc.insert_text_native(0, 15, 0, "가").unwrap();
    check(&doc);
    let mut fresh = DocumentCore::new_empty();
    fresh.set_document(doc.document().clone());
    check(&fresh);
    for bytes in [
        doc.export_hwp_with_adapter_snapshot().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        check(&DocumentCore::from_bytes(&bytes).unwrap());
    }
}

/// 표 기본 안 여백을 바꾸면 그 값을 쓰는 칸만 다시 짠다. 다시 짠 기록이 없으면 자란 행이
/// 저장되지 않아, 다시 열 때 표가 예전 높이로 줄고 다음 표가 겹친다.
#[test]
fn table_padding_rewraps_only_the_cells_that_inherit_it() {
    fn chart(doc: &DocumentCore) -> &Table {
        match &doc.document().sections[0].paragraphs[19].controls[0] {
            Control::Table(table) => table,
            other => panic!("조직도가 아님: {other:?}"),
        }
    }
    fn rewrapped(doc: &DocumentCore) -> Vec<usize> {
        let cells = chart(doc).cells.iter().enumerate();
        cells
            .filter(|(_, cell)| cell.paragraphs.iter().any(|p| p.cell_lines_edited))
            .map(|(index, _)| index)
            .collect()
    }

    // 원본의 칸은 모두 자기 안 여백을 쓴다. 한 칸만 표 기본 여백을 따르게 저장한다.
    for index in [11, 88] {
        let mut source =
            DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
        let mut state = source.document().clone();
        state.sections[0].raw_stream = None;
        let table = chart_mut(&mut state);
        assert!(table.cells.iter().all(|cell| cell.apply_inner_margin));
        table.cells[index].set_apply_inner_margin(false);
        let address = (table.cells[index].row, table.cells[index].col);
        source.set_document(state);
        let source = source.export_hwp_native().unwrap();

        for side in ["paddingTop", "paddingBottom"] {
            let mut doc = DocumentCore::from_bytes(&source).unwrap();
            let geometry = |doc: &DocumentCore| {
                let page = doc.build_page_render_tree(1).unwrap();
                let (chart, next) = chart_and_following_table(&page.root);
                let target = chart.children.iter().find(|node| {
                    matches!(&node.node_type, RenderNodeType::TableCell(c) if (c.row, c.col) == address)
                }).unwrap();
                (
                    target.bbox.height,
                    next.bbox.y - (chart.bbox.y + chart.bbox.height),
                )
            };
            let (initial, _) = geometry(&doc);
            let declared = chart(&doc).common.height;

            // 대화상자는 고치지 않은 여백도 함께 보낸다. 같은 값이면 어느 칸도 다시 짜지 않는다.
            let padding = chart(&doc).padding;
            let same = serde_json::json!({
                "paddingLeft": padding.left, "paddingRight": padding.right,
                "paddingTop": padding.top, "paddingBottom": padding.bottom,
            });
            doc.set_table_properties_native(0, 19, 0, &same.to_string())
                .unwrap();
            assert_eq!(rewrapped(&doc), Vec::<usize>::new());

            let grown = serde_json::json!({ side: 2400 });
            doc.set_table_properties_native(0, 19, 0, &grown.to_string())
                .unwrap();
            assert_eq!(rewrapped(&doc), [index], "{side}");

            let mut fresh = DocumentCore::new_empty();
            fresh.set_document(doc.document().clone());
            let hwp = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            let hwpx = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
            assert!(
                chart(&hwp).common.height > declared,
                "칸 {index} {side}: 자란 표 높이를 저장한다"
            );
            for (step, doc) in [
                ("편집 직후", &doc),
                ("새 조판", &fresh),
                ("HWP", &hwp),
                ("HWPX", &hwpx),
            ] {
                let (height, gap) = geometry(doc);
                assert!(
                    height > initial,
                    "{step} 칸 {index} {side} 높이 {initial} → {height}"
                );
                assert!(gap >= -1e-6, "{step} 칸 {index} {side} 표 사이 간격 {gap}");
            }
        }
    }
}

fn check_rewrapped_chart(shorter_by: u32) {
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

/// 칸의 줄을 다시 짜도 조직도의 높이 0인 행은 그대로이고, 표가 놓인 줄도 표와 같은 높이가 된다.
/// 편집 직후, 저장본, 저장본을 이어 편집한 화면이 같은 행을 쓴다.
#[test]
fn an_edited_chart_grows_only_by_its_new_lines() {
    // 표 높이와 표가 놓인 줄 높이(HWPUNIT).
    fn saved_heights(doc: &DocumentCore) -> (i64, i64) {
        let host = &doc.document().sections[0].paragraphs[19];
        let Control::Table(table) = &host.controls[0] else {
            panic!("조직도");
        };
        (
            i64::from(table.common.height),
            i64::from(host.line_segs[0].line_height),
        )
    }
    fn edit(doc: &mut DocumentCore, index: usize, spec: &str) {
        doc.set_cell_properties_native(0, 19, 0, index, spec)
            .unwrap();
    }
    fn gap(doc: &DocumentCore) -> f64 {
        let page = doc.build_page_render_tree(1).unwrap();
        let (chart, next) = chart_and_following_table(&page.root);
        next.bbox.y - (chart.bbox.y + chart.bbox.height)
    }
    // 저장 높이는 HWPUNIT 정수라 조직도의 마지막 한 단위가 남거나 빠질 수 있다.
    let same = |a: f64, b: f64| (a - b).abs() <= 1.0 / 75.0 + 1e-6;

    // 11번 칸은 첫 행의 높이를 혼자 정하고, 88번 칸은 두 행에 걸쳐 있다.
    for index in [11, 88] {
        let mut doc =
            DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
        let original = chart_frame(&doc);
        let original_gap = gap(&doc);
        for growth in [300, 2400] {
            let expected = f64::from(growth) / 75.0;
            let check = |doc: &DocumentCore, step: &str| {
                let frame = chart_frame(doc);
                assert!(
                    same(frame.0 - original.0, expected) && same(frame.1 - original.1, expected),
                    "{step} 셀 {index}: 여백 {expected}px, 조직도 {original:?} → {frame:?}"
                );
                assert!(
                    same(gap(doc), original_gap),
                    "{step} 셀 {index}: 표 사이 간격 {original_gap} → {}px",
                    gap(doc)
                );
                let (table, line) = saved_heights(doc);
                assert_eq!(table, line, "{step} 셀 {index}: 표와 표가 놓인 줄의 높이");
                frame
            };
            edit(&mut doc, index, &format!(r#"{{"paddingTop":{growth}}}"#));
            let grown = check(&doc, "편집 직후");
            let mut saved = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            assert_eq!(check(&saved, "저장본"), grown);
            for doc in [&mut doc, &mut saved] {
                edit(doc, index, r#"{"paddingTop":0}"#);
                let restored = chart_frame(doc);
                assert!(
                    same(restored.0, original.0) && same(restored.1, original.1),
                    "셀 {index}: 여백을 되돌린 조직도 {original:?} → {restored:?}"
                );
                assert!(same(gap(doc), original_gap), "셀 {index}: {}", gap(doc));
                let (table, line) = saved_heights(doc);
                assert_eq!(table, line, "셀 {index}: 되돌린 표와 줄의 높이");
            }
        }
    }
}

/// 바깥 칸은 측정한 중첩 표의 높이만큼 자란다. 중첩 표도 같은 행으로 그려야 늘어난 글줄이 칸을
/// 벗어나거나 표 아래에 빈 띠가 남지 않는다. 같은 문서의 본문 조직도를 행 위치의 기준으로 쓴다.
#[test]
fn a_nested_chart_paints_the_rows_reserved_by_its_outer_cell() {
    use rhwp::model::{table::VerticalAlign, Padding};

    // 조직도를 본문과 같은 너비의 칸에 그대로 넣어 저장한 문서.
    fn source(narrow: bool) -> DocumentCore {
        let mut doc =
            DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
        let last = doc.document().sections[0].paragraphs.len() - 1;
        let created: serde_json::Value =
            serde_json::from_str(&doc.create_table_native(0, last, 0, 2, 1).unwrap()).unwrap();
        let para = created["paraIdx"].as_u64().unwrap() as usize;
        let control = created["controlIdx"].as_u64().unwrap() as usize;
        let mut state = doc.document().clone();
        state.sections[0].raw_stream = None;
        if narrow {
            let Control::Table(chart) = &mut state.sections[0].paragraphs[19].controls[0] else {
                panic!("조직도");
            };
            let mut padding = chart.padding;
            let cell = chart
                .cells
                .iter_mut()
                .find(|cell| cell.paragraphs.iter().any(|p| p.text == "정책보좌관"))
                .unwrap();
            let inset = cell.width.checked_sub(2000).unwrap();
            padding.left = (inset / 2).try_into().unwrap();
            padding.right = (inset - inset / 2).try_into().unwrap();
            cell.padding = padding;
            cell.set_apply_inner_margin(true);
        }
        let mut host = state.sections[0].paragraphs[19].clone();
        host.line_segs[0].vertical_pos = 0;
        let width = u32::try_from(host.line_segs[0].segment_width).unwrap();
        let Control::Table(outer) = &mut state.sections[0].paragraphs[para].controls[control]
        else {
            panic!("바깥 표");
        };
        outer.padding = Padding::default();
        outer.cells[0].paragraphs = vec![host];
        for cell in &mut outer.cells {
            let line_height = cell.paragraphs[0].line_segs[0].line_height;
            cell.width = width;
            cell.height = u32::try_from(line_height).unwrap();
            cell.padding = Padding::default();
            cell.vertical_align = VerticalAlign::Top;
        }
        outer.update_ctrl_dimensions();
        doc.set_document(state);
        DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap()
    }
    fn cells(table: &RenderNode) -> Vec<((u16, u16), &RenderNode)> {
        table
            .children
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TableCell(cell) => Some(((cell.row, cell.col), node)),
                _ => None,
            })
            .collect()
    }
    fn text_end(node: &RenderNode) -> f64 {
        let own = match &node.node_type {
            RenderNodeType::TextRun(run) if !run.text.is_empty() => node.bbox.y + node.bbox.height,
            _ => f64::MIN,
        };
        node.children.iter().map(text_end).fold(own, f64::max)
    }
    // 바깥 칸이 중첩 표보다 더 차지한 높이와 중첩 표의 높이.
    fn check(doc: &DocumentCore, step: &str) -> (f64, f64) {
        let Control::Table(chart) = &doc.document().sections[0].paragraphs[19].controls[0] else {
            panic!("조직도");
        };
        let target = chart
            .cells
            .iter()
            .find(|cell| cell.paragraphs.iter().any(|p| p.text == "정책보좌관"))
            .map(|cell| (cell.row, cell.col))
            .unwrap();
        let body_page = doc.build_page_render_tree(1).unwrap();
        let (body, _) = chart_and_following_table(&body_page.root);
        let body_cells = cells(body);
        let mut found = None;
        for page in 0..doc.page_count() {
            let tree = doc.build_page_render_tree(page).unwrap();
            let mut tables = Vec::new();
            collect_tables(&tree.root, &mut tables);
            for (_, outer_cell) in tables.iter().flat_map(|table| cells(table)) {
                let mut inner = Vec::new();
                collect_tables(outer_cell, &mut inner);
                let Some(nested) = inner.into_iter().find(|node| {
                    matches!(&node.node_type, RenderNodeType::Table(t) if (t.row_count, t.col_count) == (chart.row_count, chart.col_count))
                }) else {
                    continue;
                };
                assert!(found.is_none(), "{step}: 중첩 조직도는 하나다");
                let nested_cells = cells(nested);
                assert_eq!(nested_cells.len(), body_cells.len(), "{step}");
                for ((address, cell), (body_address, body_cell)) in
                    nested_cells.iter().zip(&body_cells)
                {
                    assert_eq!(address, body_address, "{step}");
                    let top = cell.bbox.y - nested.bbox.y;
                    let body_top = body_cell.bbox.y - body.bbox.y;
                    assert!(
                        (top - body_top).abs() < 0.5
                            && (cell.bbox.height - body_cell.bbox.height).abs() < 0.5,
                        "{step} {address:?}: 중첩 {top}+{}px, 본문 {body_top}+{}px",
                        cell.bbox.height,
                        body_cell.bbox.height
                    );
                    if *address == target {
                        let end = cell.bbox.y + cell.bbox.height;
                        assert!(
                            text_end(cell) <= end + 0.5,
                            "{step}: 칸의 아래 경계 {end}px, 글줄의 끝 {}px",
                            text_end(cell)
                        );
                    }
                }
                found = Some((
                    outer_cell.bbox.height - nested.bbox.height,
                    nested.bbox.height,
                ));
            }
        }
        found.expect("중첩 조직도")
    }

    let mut original = None;
    for narrow in [false, true] {
        let mut doc = source(narrow);
        let opened = check(&doc, "열기");
        let (slack, height) = *original.get_or_insert(opened);
        assert!(
            (opened.0 - slack).abs() < 0.5,
            "바깥 칸에 남은 높이 {slack} → {}px",
            opened.0
        );
        assert_eq!(opened.1 > height + 1.0, narrow, "좁힌 칸만 글줄이 늘어난다");
        doc.insert_text_native(0, 15, 0, "가").unwrap();
        let saved = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
        for (doc, step) in [(&doc, "본문 편집"), (&saved, "다시 열기")] {
            let after = check(doc, step);
            assert!(
                (after.0 - opened.0).abs() < 0.5 && (after.1 - opened.1).abs() < 0.5,
                "{step}: 남은 높이와 표 높이 {opened:?} → {after:?}"
            );
        }
    }
}
