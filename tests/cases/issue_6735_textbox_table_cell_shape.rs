//! 관계형·고정형 회귀. #6735 내장 도형의 내용 보존과 #8048 정상 저장 줄 비교.
//! 주석 갱신 2026-11-29T02:12:32+09:00. 직전 변경 2026-10-19T01:29:43+09:00 (a76bec2c58282bf6932633a27da73892133a75aa).
//! 2026-11-29 독립 한컴 Print 대조, 96dpi raw 2px 실루엣. 넓은 셀과 좁은 셀 각각 전1쪽
//! Native 100.00%, fresh WASM 100.00%. 네 비교의 전쪽 최저는 각각 100.00%.
//! 근거는 mydocs/pr/assets/issue7445/stored-nested-shapes-8048/manifest.json과 review.png.
//!
//! 글상자 안 표의 셀에서 도형 내부 텍스트의 전체 소유 경로를 확인한다.
//! #8048은 동일한 두 도형을 한컴에서 한 줄과 두 줄로 정상 저장한 대조군을 사용한다.

use std::fs;
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::model::shape::{
    CommonObjAttr, DrawingObjAttr, RectangleShape, ShapeObject, TextBox, TextWrap,
};
use rhwp::model::style::{Alignment, ParaShape};
use rhwp::model::table::{Cell, Table, VerticalAlign};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::serializer::hwpx::serialize_hwpx;

const INNER_LABEL: &str = "NESTED-CELL-SHAPE";

fn paragraph(text: &str) -> Paragraph {
    Paragraph {
        text: text.to_string(),
        char_count: text.chars().count() as u32,
        char_offsets: (0..text.chars().count() as u32).collect(),
        ..Default::default()
    }
}

fn rectangle_textbox(
    width: u32,
    height: u32,
    treat_as_char: bool,
    paragraphs: Vec<Paragraph>,
) -> ShapeObject {
    ShapeObject::Rectangle(RectangleShape {
        common: CommonObjAttr {
            width,
            height,
            treat_as_char,
            text_wrap: TextWrap::InFrontOfText,
            ..Default::default()
        },
        drawing: DrawingObjAttr {
            text_box: Some(TextBox {
                max_width: width,
                paragraphs,
                ..Default::default()
            }),
            ..Default::default()
        },
        ..Default::default()
    })
}

fn table_with_cell_shape(inner_treat_as_char: bool) -> Table {
    let inner_shape = rectangle_textbox(
        9_000,
        2_500,
        inner_treat_as_char,
        vec![paragraph(INNER_LABEL)],
    );
    let cell_para = Paragraph {
        controls: vec![Control::Shape(Box::new(inner_shape))],
        ..Default::default()
    };
    let cell = Cell {
        row_span: 1,
        col_span: 1,
        width: 24_000,
        height: 6_000,
        paragraphs: vec![cell_para],
        ..Default::default()
    };
    let mut embedded_table = Table {
        row_count: 1,
        col_count: 1,
        cells: vec![cell],
        ..Default::default()
    };
    embedded_table.common.width = 24_000;
    embedded_table.common.height = 6_000;
    embedded_table.common.treat_as_char = true;

    embedded_table
}

fn document_with_shape_inside_textbox_table_cell(inner_treat_as_char: bool) -> Document {
    let textbox_para = Paragraph {
        controls: vec![Control::Table(Box::new(table_with_cell_shape(
            inner_treat_as_char,
        )))],
        ..Default::default()
    };
    let outer_shape = rectangle_textbox(30_000, 12_000, true, vec![textbox_para]);

    let mut doc = Document::default();
    doc.doc_info.para_shapes = vec![ParaShape::default()];
    doc.sections.push(Section {
        paragraphs: vec![Paragraph {
            controls: vec![Control::Shape(Box::new(outer_shape))],
            ..Default::default()
        }],
        ..Default::default()
    });
    doc
}

fn collect_text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(run.display_or_text());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn inner_label_context(node: &RenderNode) -> Option<(bool, usize)> {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.display_or_text().contains(INNER_LABEL) {
            return run
                .cell_context
                .as_ref()
                .map(|context| (context.in_textbox, context.path.len()));
        }
    }
    node.children.iter().find_map(inner_label_context)
}

fn assert_nested_shape_content(inner_treat_as_char: bool) {
    let document = document_with_shape_inside_textbox_table_cell(inner_treat_as_char);
    if let Ok(dir) = std::env::var("RHWP_6735_EVIDENCE_DIR") {
        fs::create_dir_all(&dir).expect("합성 시각 증적 디렉터리 생성");
        let bytes = serialize_hwpx(&document).expect("합성 HWPX 직렬화");
        let mode = if inner_treat_as_char {
            "inline"
        } else {
            "floating"
        };
        let output =
            Path::new(&dir).join(format!("issue_6735_textbox_table_cell_{mode}_shape.hwpx"));
        fs::write(output, bytes).expect("합성 시각 증적 저장");
    }

    let mut core = DocumentCore::new_empty();
    core.set_document(document);

    let tree = core
        .build_page_render_tree(0)
        .expect("합성 문서 첫 페이지 render tree");
    let mut text = String::new();
    collect_text(&tree.root, &mut text);

    assert!(
        text.contains(INNER_LABEL),
        "글상자 내장 표 셀의 도형과 도형 내부 텍스트가 누락됐다: {text:?}"
    );
    assert_eq!(
        inner_label_context(&tree.root),
        Some((true, 3)),
        "바깥 글상자, 내장 표 셀, 안쪽 도형 글상자의 전체 경로를 보존해야 한다"
    );
}

#[test]
fn textbox_embedded_table_cell_inline_shape_keeps_its_textbox_content() {
    assert_nested_shape_content(true);
}

#[test]
fn textbox_embedded_table_cell_floating_shape_keeps_its_textbox_content() {
    assert_nested_shape_content(false);
}

fn find_cell(node: &RenderNode) -> Option<(BoundingBox, BoundingBox)> {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        for child in &node.children {
            if matches!(child.node_type, RenderNodeType::Rectangle(_)) {
                let mut text = String::new();
                collect_text(child, &mut text);
                if text == INNER_LABEL {
                    return Some((node.bbox, child.bbox));
                }
            }
        }
    }
    node.children.iter().find_map(find_cell)
}

fn embedded_floating_shape_boxes(
    alignment: VerticalAlign,
    restrict: bool,
    offset_hu: i32,
) -> (BoundingBox, BoundingBox) {
    let mut document = document_with_shape_inside_textbox_table_cell(false);
    let Control::Shape(outer) = &mut document.sections[0].paragraphs[0].controls[0] else {
        unreachable!();
    };
    let textbox = outer.drawing_mut().unwrap().text_box.as_mut().unwrap();
    let Control::Table(table) = &mut textbox.paragraphs[0].controls[0] else {
        unreachable!();
    };
    let cell = &mut table.cells[0];
    cell.vertical_align = alignment;
    let anchor = &mut cell.paragraphs[0];
    anchor.line_segs.push(LineSeg {
        line_height: 1000,
        text_height: 1000,
        baseline_distance: 850,
        segment_width: 24000,
        ..Default::default()
    });
    let Control::Shape(inner) = &mut anchor.controls[0] else {
        unreachable!();
    };
    let common = inner.common_mut();
    common.flow_with_text = restrict;
    common.vertical_offset = offset_hu as u32;
    common.vert_rel_to = rhwp::model::shape::VertRelTo::Para;
    common.vert_align = rhwp::model::shape::VertAlign::Top;

    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    let tree = core.build_page_render_tree(0).unwrap();
    find_cell(&tree.root).expect("embedded cell and its floating textbox")
}

#[test]
fn embedded_cell_centers_the_floating_shape_instead_of_its_empty_line() {
    let (cell, shape) = embedded_floating_shape_boxes(VerticalAlign::Center, true, 0);
    let top = shape.y - cell.y;
    let bottom = cell.y + cell.height - shape.y - shape.height;
    assert!(top > 0.0 && (top - bottom).abs() < 0.5, "{top} vs {bottom}");
}

#[test]
fn embedded_cell_restricts_negative_paragraph_overlay_offset() {
    let (_, at_anchor) = embedded_floating_shape_boxes(VerticalAlign::Top, true, 0);
    let (_, restricted) = embedded_floating_shape_boxes(VerticalAlign::Top, true, -900);
    let (_, unrestricted) = embedded_floating_shape_boxes(VerticalAlign::Top, false, -900);
    assert!((restricted.y - at_anchor.y).abs() < 0.01);
    assert!((unrestricted.y - at_anchor.y + rhwp::renderer::hwpunit_to_px(900, 96.0)).abs() < 0.01);
}

// 일반 표의 셀은 본문 글상자 안에 내장된 표와 별도의 배치 경로를 쓴다.
#[test]
fn ordinary_cell_centers_a_shape_sharing_its_stored_host_line() {
    let shape_offset = |segment_width, text| {
        let mut table = table_with_cell_shape(false);
        let cell = &mut table.cells[0];
        cell.vertical_align = VerticalAlign::Center;
        let host = &mut cell.paragraphs[0];
        *host = Paragraph {
            line_segs: vec![LineSeg {
                line_height: 1000,
                text_height: 1000,
                baseline_distance: 850,
                segment_width,
                ..Default::default()
            }],
            controls: std::mem::take(&mut host.controls),
            ..paragraph(text)
        };
        let Control::Shape(shape) = &mut host.controls[0] else {
            unreachable!()
        };
        let common = shape.common_mut();
        common.text_wrap = TextWrap::TopAndBottom;
        common.vert_rel_to = rhwp::model::shape::VertRelTo::Para;
        common.flow_with_text = true;

        let mut document = Document::default();
        document.doc_info.para_shapes.push(ParaShape::default());
        document.sections.push(Section {
            paragraphs: vec![Paragraph {
                controls: vec![Control::Table(Box::new(table))],
                ..Default::default()
            }],
            ..Default::default()
        });
        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        let tree = core.build_page_render_tree(0).unwrap();
        let (cell, shape) = find_cell(&tree.root).expect("ordinary cell and its floating textbox");
        let top = shape.y - cell.y;
        let bottom = cell.y + cell.height - shape.y - shape.height;
        bottom - top
    };

    let line = rhwp::renderer::hwpunit_to_px(1000, 96.0);
    let absorbed = shape_offset(0, "");
    assert!(
        absorbed.abs() < 0.01,
        "shared host should leave equal margins: {absorbed}"
    );
    for separate in [shape_offset(24_000, ""), shape_offset(0, "x")] {
        assert!(
            (separate - line).abs() < 0.01,
            "separate line should occupy its height: {separate} vs {line}"
        );
    }
}

fn inline_pair_positions(
    multiline: bool,
    prefix: &str,
    alignment: Alignment,
) -> Vec<(String, f64, f64)> {
    let mut doc = document_with_shape_inside_textbox_table_cell(true);
    doc.doc_info.para_shapes.push(ParaShape {
        alignment,
        ..Default::default()
    });
    let Control::Shape(outer) = &mut doc.sections[0].paragraphs[0].controls[0] else {
        unreachable!()
    };
    let ShapeObject::Rectangle(outer) = outer.as_mut() else {
        unreachable!()
    };
    let Control::Table(table) =
        &mut outer.drawing.text_box.as_mut().unwrap().paragraphs[0].controls[0]
    else {
        unreachable!()
    };
    let para = &mut table.cells[0].paragraphs[0];
    para.controls = ["FIRST", "SECOND"]
        .into_iter()
        .map(|text| {
            Control::Shape(Box::new(rectangle_textbox(
                6000,
                2500,
                true,
                vec![paragraph(text)],
            )))
        })
        .collect();
    para.para_shape_id = 1;
    para.text = prefix.into();
    para.char_offsets = (0..prefix.len() as u32).collect();
    para.char_count = prefix.len() as u32 + 17;
    if multiline {
        para.line_segs = [0, 8]
            .into_iter()
            .enumerate()
            .map(|(i, start)| LineSeg {
                text_start: start,
                vertical_pos: i as i32 * 3000,
                line_height: 2500,
                text_height: 2500,
                baseline_distance: 2000,
                segment_width: 24000,
                ..Default::default()
            })
            .collect();
    }
    let mut core = DocumentCore::new_empty();
    core.set_document(doc);
    nested_inline_pair_positions(&core)
}

fn collect_inline_pair_labels(node: &RenderNode, positions: &mut Vec<(String, f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if matches!(run.display_or_text(), "FIRST" | "SECOND") {
            assert_eq!(run.cell_context.as_ref().unwrap().path.len(), 3);
            positions.push((run.display_or_text().into(), node.bbox.x, node.bbox.y));
        }
    }
    for child in &node.children {
        collect_inline_pair_labels(child, positions);
    }
}

fn nested_inline_pair_positions(core: &DocumentCore) -> Vec<(String, f64, f64)> {
    let tree = core.build_page_render_tree(0).expect("쪽 렌더 트리");
    let mut positions = Vec::new();
    collect_inline_pair_labels(&tree.root, &mut positions);
    assert_eq!(positions.len(), 2);
    positions
}

#[test]
fn hancom_saved_nested_inline_shapes_follow_their_stored_lines() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("mydocs/pr/assets/issue7445/stored-nested-shapes-8048");
    for (file, wraps) in [("wide.hwpx", false), ("narrow.hwpx", true)] {
        let bytes = fs::read(assets.join(file)).expect("한컴 저장 대조군");
        let mut core = DocumentCore::from_bytes(&bytes).expect("대조군 열기");
        core.set_hangul2024_compat(true);
        assert_eq!(core.page_count(), 1, "{file}");
        let positions = nested_inline_pair_positions(&core);
        let (first, second) = (&positions[0], &positions[1]);
        assert_eq!((first.0.as_str(), second.0.as_str()), ("FIRST", "SECOND"));
        if wraps {
            assert!(
                second.2 > first.2 && (second.1 - first.1).abs() < 0.1,
                "{positions:?}"
            );
        } else {
            assert!(
                second.1 > first.1 && (second.2 - first.2).abs() < 0.1,
                "{positions:?}"
            );
        }
    }
}

#[test]
fn embedded_cell_inline_shapes_advance_on_same_line() {
    let positions = inline_pair_positions(false, "", Alignment::Left);
    assert!(positions[1].1 >= positions[0].1 + 79.9, "{positions:?}");
    assert!(
        (positions[1].2 - positions[0].2).abs() < 0.1,
        "{positions:?}"
    );
}

#[test]
fn embedded_cell_inline_shapes_align_as_one_group() {
    for (alignment, expected_x) in [(Alignment::Center, 80.0), (Alignment::Right, 160.0)] {
        let positions = inline_pair_positions(false, "", alignment);
        assert!((positions[0].1 - expected_x).abs() < 0.1, "{positions:?}");
        assert!(
            (positions[1].1 - positions[0].1 - 80.0).abs() < 0.1,
            "{positions:?}"
        );
    }
}

#[test]
fn embedded_cell_inline_shapes_follow_preceding_text() {
    let plain = inline_pair_positions(false, "", Alignment::Left);
    let positions = inline_pair_positions(false, "PREFIX", Alignment::Left);
    assert!(positions[0].1 > plain[0].1 + 10.0, "{positions:?}");
    assert!(positions[1].1 >= positions[0].1 + 79.9, "{positions:?}");
}
