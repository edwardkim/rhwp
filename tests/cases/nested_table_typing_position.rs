//! A compact empty paragraph before an inline table keeps its saved advance after cell input.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::{ColumnBreakType, LineSeg, Paragraph};
use rhwp::model::shape::{CommonObjAttr, HorzRelTo, VertRelTo};
use rhwp::model::style::{BorderFill, BorderLine, LineSpacingType, ParaShapeMods};
use rhwp::model::table::{Cell, Table};
use rhwp::model::Padding;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::serializer::serialize_hwp;
use serde_json::Value;

const PREVIOUS_TABLE: usize = 1;
const COMPACT_BREAK: usize = 2;
const OUTER_TABLE: usize = 3;
const INNER_TEXT: &str = "Seed";
const VISIBLE_PREFIX: &str = "Heading";

fn paragraph(text: &str, height: i32, spacing: i32, width: u32, y: i32) -> Paragraph {
    let mut para = Paragraph::new_empty();
    para.has_para_text = true;
    para.insert_text_at(0, text);
    para.line_segs = vec![LineSeg {
        vertical_pos: y,
        line_height: height,
        text_height: height,
        baseline_distance: height * 85 / 100,
        line_spacing: spacing,
        segment_width: width as i32,
        tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
        ..Default::default()
    }];
    para
}

fn inline_table(
    instance_id: u32,
    width: u32,
    height: u32,
    y: i32,
    cell: Paragraph,
    border_fill_id: u16,
) -> Paragraph {
    let mut table = Table {
        row_count: 1,
        col_count: 1,
        row_sizes: vec![1],
        border_fill_id,
        padding: Padding {
            left: 300,
            top: 200,
            ..Default::default()
        },
        common: CommonObjAttr {
            instance_id,
            width,
            height,
            treat_as_char: true,
            affect_line_spacing: true,
            horz_rel_to: HorzRelTo::Column,
            vert_rel_to: VertRelTo::Para,
            ..Default::default()
        },
        cells: vec![Cell {
            col_span: 1,
            row_span: 1,
            width,
            height,
            border_fill_id,
            paragraphs: vec![cell],
            ..Default::default()
        }],
        ..Default::default()
    };
    table.rebuild_grid();
    let mut host = paragraph("", height as i32, 0, width, y);
    host.char_count = 9; // inline control (eight UTF-16 units) and the paragraph terminator
    host.control_mask = 0x0800;
    host.controls.push(Control::Table(Box::new(table)));
    host
}

fn synthetic_hwp(break_text: &str) -> Vec<u8> {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "First page").unwrap();
    let source = core.document_mut();
    let compact_shape = ParaShapeMods {
        line_spacing: Some(25),
        line_spacing_type: Some(LineSpacingType::Percent),
        keep_with_next: Some(true),
        page_break_before: Some(true),
        ..Default::default()
    }
    .apply_to(&source.doc_info.para_shapes[0]);
    let compact_shape_id = source.doc_info.para_shapes.len() as u16;
    source.doc_info.para_shapes.push(compact_shape);
    source.doc_info.border_fills.push(BorderFill {
        borders: [BorderLine {
            width: 1,
            ..Default::default()
        }; 4],
        ..Default::default()
    });
    let border_fill_id = source.doc_info.border_fills.len() as u16;
    source.doc_info.raw_stream = None;

    let section = &mut source.sections[0];
    section.raw_stream = None;
    let page = &section.section_def.page_def;
    let body_width = page.width - page.margin_left - page.margin_right;
    let first = &mut section.paragraphs[0];
    first.char_count_msb = false;
    first.line_segs = paragraph("", 1000, 600, body_width, 0).line_segs;

    let previous = inline_table(
        101,
        7000,
        3000,
        1600,
        paragraph("Other", 1000, 600, 7000, 0),
        border_fill_id,
    );
    let mut page_start = Paragraph::new_empty();
    // Hancom rejects a PARA_TEXT containing only the paragraph terminator here.
    if !break_text.is_empty() {
        page_start.insert_text_at(0, break_text);
    }
    page_start.para_shape_id = compact_shape_id;
    page_start.column_type = ColumnBreakType::Page;
    page_start.raw_break_type = 0x04;
    // Let the 25% paragraph style and the table's own frame determine their advance.
    page_start.line_segs.clear();
    let inner = inline_table(
        102,
        7000,
        3000,
        0,
        paragraph(INNER_TEXT, 1000, 600, 7000, 0),
        border_fill_id,
    );
    let mut outer = inline_table(103, 12000, 6000, 0, inner, border_fill_id);
    // Keep both frames visible. The second cell labels the row containing the inner table.
    let Control::Table(table) = &mut outer.controls[0] else {
        unreachable!();
    };
    table.common.width += 7000;
    table.col_count = 2;
    table.row_sizes = vec![2];
    table.cells.push(Cell {
        col: 1,
        col_span: 1,
        row_span: 1,
        width: 7000,
        height: 6000,
        border_fill_id,
        paragraphs: vec![paragraph("Note", 1000, 600, 7000, 0)],
        ..Default::default()
    });
    table.rebuild_grid();
    outer.char_count_msb = true;
    outer.line_segs.clear();
    section.paragraphs.extend([previous, page_start, outer]);

    serialize_hwp(source).expect("serialize synthetic document")
}

/// Open a real HWP so editing exercises the loaded-file path.
fn reopened_with_nested_table(break_text: &str) -> DocumentCore {
    let loaded =
        DocumentCore::from_bytes(&synthetic_hwp(break_text)).expect("open synthetic document");
    let break_para = &loaded.document().sections[0].paragraphs[COMPACT_BREAK];
    assert_eq!(break_para.column_type, ColumnBreakType::Page);
    assert_eq!(break_para.text, break_text);
    assert!(break_para.controls.is_empty());
    assert_eq!(break_para.has_para_text, !break_text.is_empty());
    loaded
}

fn find_node(node: &RenderNode, predicate: fn(&RenderNodeType) -> bool) -> Option<&RenderNode> {
    if predicate(&node.node_type) {
        Some(node)
    } else {
        node.children
            .iter()
            .find_map(|child| find_node(child, predicate))
    }
}

fn frames(core: &DocumentCore) -> (BoundingBox, BoundingBox) {
    assert_eq!(core.page_count(), 2);
    let page = core.build_page_render_tree(1).expect("second page");
    // The first cell spans the row height and owns the inner table.
    let outer = find_node(&page.root, |kind| {
        matches!(kind, RenderNodeType::TableCell(_))
    })
    .expect("outer table cell");
    let inner =
        find_node(outer, |kind| matches!(kind, RenderNodeType::Table(_))).expect("nested table");
    (outer.bbox, inner.bbox)
}

fn cell_paragraph(para: &Paragraph) -> &Paragraph {
    let [Control::Table(table)] = para.controls.as_slice() else {
        panic!("one table control");
    };
    &table.cells[0].paragraphs[0]
}

fn assert_same_position(before: (BoundingBox, BoundingBox), after: (BoundingBox, BoundingBox)) {
    let ((outer, inner), (edited_outer, edited_inner)) = (before, after);
    assert!(
        (outer.y - edited_outer.y).abs() <= 0.5,
        "the outer table must not move when one character fits the existing line: {before:?} -> {after:?}"
    );
    assert!(
        ((inner.y - outer.y) - (edited_inner.y - edited_outer.y)).abs() <= 0.5,
        "the inner table must keep its position within the outer table: {before:?} -> {after:?}"
    );
    assert!((outer.height - edited_outer.height).abs() <= 0.5);
    assert!((inner.height - edited_inner.height).abs() <= 0.5);
}

fn empty_break_caret(core: &DocumentCore) -> f64 {
    let caret: Value =
        serde_json::from_str(&core.get_cursor_rect_native(0, COMPACT_BREAK, 0).unwrap()).unwrap();
    assert_eq!(caret["pageIndex"], 1, "caret stays on the opened page");
    caret["y"].as_f64().unwrap()
}

fn insert_in_nested_cell(core: &mut DocumentCore) {
    core.insert_text_in_cell_by_path(0, OUTER_TABLE, &[(0, 0, 0), (0, 0, 0)], 4, "X")
        .unwrap();
}

#[test]
fn typing_inside_nested_table_keeps_its_position_after_the_compact_break() {
    let mut core = reopened_with_nested_table("");
    let before = frames(&core);
    let caret_y = empty_break_caret(&core);
    insert_in_nested_cell(&mut core);
    let body = &core.document().sections[0].paragraphs;
    let edited = cell_paragraph(cell_paragraph(&body[OUTER_TABLE]));
    assert_eq!(edited.text, "SeedX");
    assert_eq!(edited.line_segs.len(), 1, "input did not wrap");
    assert_same_position(before, frames(&core));
    assert!((empty_break_caret(&core) - caret_y).abs() <= 0.5);
}

#[test]
fn typing_in_a_different_page_cell_does_not_move_the_nested_table() {
    let mut core = reopened_with_nested_table("");
    let before = frames(&core);
    core.insert_text_in_cell_native(0, PREVIOUS_TABLE, 0, 0, 0, 5, "X")
        .unwrap();
    let body = &core.document().sections[0].paragraphs;
    let edited = cell_paragraph(&body[PREVIOUS_TABLE]);
    assert_eq!(edited.text, "OtherX");
    assert_eq!(edited.line_segs.len(), 1, "input did not wrap");
    assert_same_position(before, frames(&core));
}

#[test]
fn edited_table_does_not_cover_the_visible_short_spaced_line() {
    fn text_bottom(node: &RenderNode) -> Option<f64> {
        if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == VISIBLE_PREFIX) {
            return Some(node.bbox.y + node.bbox.height);
        }
        node.children.iter().find_map(text_bottom)
    }

    let mut core = reopened_with_nested_table(VISIBLE_PREFIX);
    insert_in_nested_cell(&mut core);
    let page = core.build_page_render_tree(1).unwrap();
    let text_bottom = text_bottom(&page.root).expect("visible text preceding the table");
    let (outer, _) = frames(&core);
    assert!(
        outer.y >= text_bottom - 0.5,
        "the preceding text remains unobscured"
    );
}

#[test]
fn edited_nested_table_keeps_its_position_across_hwp_and_hwpx_saves() {
    for save_hwpx in [false, true] {
        let mut core = reopened_with_nested_table("");
        let before = frames(&core);
        // HWP enables the original-format editing paint branch. Exercise both
        // save formats without requiring HWPX to use that same live branch.
        for (offset, insertion, text) in [(4, "X", "SeedX"), (5, "Y", "SeedXY")] {
            core.insert_text_in_cell_by_path(
                0,
                OUTER_TABLE,
                &[(0, 0, 0), (0, 0, 0)],
                offset,
                insertion,
            )
            .unwrap();
            let saved = if save_hwpx {
                core.export_hwpx_native()
            } else {
                core.export_hwp_native()
            }
            .expect("save edited synthetic document");
            core = DocumentCore::from_bytes(&saved).expect("reopen after editing");
            let body = &core.document().sections[0].paragraphs;
            let edited = cell_paragraph(cell_paragraph(&body[OUTER_TABLE]));
            assert_eq!(edited.text, text);
            assert_eq!(edited.line_segs.len(), 1, "input did not wrap");
            assert_same_position(before, frames(&core));
        }
    }
}

#[test]
#[ignore = "writes synthetic HWP and render outputs to RHWP_NESTED_TABLE_TYPING_OUTPUT"]
fn write_synthetic_reproduction() {
    let output = std::path::PathBuf::from(
        std::env::var_os("RHWP_NESTED_TABLE_TYPING_OUTPUT").expect("output directory"),
    );
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("nested-table-typing.hwp"), synthetic_hwp("")).unwrap();
    let mut core = reopened_with_nested_table("");
    std::fs::write(
        output.join("before-page-2.svg"),
        core.render_page_svg_native(1).unwrap(),
    )
    .unwrap();
    insert_in_nested_cell(&mut core);
    std::fs::write(
        output.join("after-page-2.svg"),
        core.render_page_svg_native(1).unwrap(),
    )
    .unwrap();
    std::fs::write(
        output.join("nested-table-typing-edited.hwp"),
        core.export_hwp_native().unwrap(),
    )
    .unwrap();
}
