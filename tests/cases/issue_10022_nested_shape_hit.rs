//! 중첩 셀의 도형 배치 정보가 실제 속성 조회·편집 대상과 일치해야 한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::{
    CommonObjAttr, DrawingObjAttr, EllipseShape, HorzRelTo, LineShape, PolygonShape,
    RectangleShape, ShapeObject, TextBox, TextWrap, VertRelTo,
};
use rhwp::model::style::{ParaShape, ShapeBorderLine};
use rhwp::model::table::{Cell, Table};
use rhwp::model::Point;
use serde_json::{json, Value};

fn paragraph(control: Control) -> Paragraph {
    Paragraph {
        controls: vec![control],
        ..Default::default()
    }
}

fn shape_control(shape: ShapeObject) -> Control {
    Control::Shape(Box::new(shape))
}

fn primitive(column: usize) -> Control {
    let common = CommonObjAttr {
        width: 2_000 + 200 * column as u32,
        height: 1_500,
        treat_as_char: column.is_multiple_of(2),
        text_wrap: TextWrap::InFrontOfText,
        horz_rel_to: HorzRelTo::Para,
        vert_rel_to: VertRelTo::Para,
        ..Default::default()
    };
    let drawing = DrawingObjAttr {
        border_line: ShapeBorderLine {
            width: 100,
            attr: 1,
            ..Default::default()
        },
        ..Default::default()
    };
    shape_control(match column {
        0 => ShapeObject::Rectangle(RectangleShape {
            common,
            drawing,
            ..Default::default()
        }),
        1 => ShapeObject::Line(LineShape {
            common,
            drawing,
            end: Point { x: 2_200, y: 1_500 },
            ..Default::default()
        }),
        2 => ShapeObject::Ellipse(EllipseShape {
            common,
            drawing,
            ..Default::default()
        }),
        3 => ShapeObject::Polygon(PolygonShape {
            common,
            drawing,
            points: vec![
                Point { x: 0, y: 0 },
                Point { x: 2_600, y: 0 },
                Point { x: 1_300, y: 1_500 },
            ],
            ..Default::default()
        }),
        _ => unreachable!(),
    })
}

fn table(width: u32, height: u32, controls: Vec<Control>) -> Control {
    let count = controls.len() as u16;
    let cell_width = width / u32::from(count);
    let mut table = Table {
        common: CommonObjAttr {
            width,
            height,
            treat_as_char: true,
            ..Default::default()
        },
        row_count: 1,
        col_count: count,
        cells: controls
            .into_iter()
            .enumerate()
            .map(|(column, control)| Cell {
                col: column as u16,
                row_span: 1,
                col_span: 1,
                width: cell_width,
                height,
                paragraphs: vec![paragraph(control)],
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    table.rebuild_grid();
    Control::Table(Box::new(table))
}

fn textbox(width: u32, height: u32, child: Control) -> Control {
    shape_control(ShapeObject::Rectangle(RectangleShape {
        common: CommonObjAttr {
            width,
            height,
            treat_as_char: true,
            ..Default::default()
        },
        drawing: DrawingObjAttr {
            text_box: Some(TextBox {
                max_width: width,
                paragraphs: vec![paragraph(child)],
                ..Default::default()
            }),
            ..Default::default()
        },
        ..Default::default()
    }))
}

fn document(second: Control) -> DocumentCore {
    let mut document = Document::default();
    document.doc_info.para_shapes = vec![ParaShape::default()];
    document.sections.push(Section {
        paragraphs: vec![paragraph(primitive(0)), paragraph(second)],
        ..Default::default()
    });
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    core
}

fn cell_step(cell_index: usize) -> Value {
    json!({"controlIndex": 0, "cellIndex": cell_index, "cellParaIndex": 0})
}

fn props(core: &DocumentCore, hit: &Value) -> Value {
    serde_json::from_str(
        &core
            .get_cell_shape_properties_by_path_native(
                hit["secIdx"].as_u64().unwrap() as usize,
                hit["paraIdx"].as_u64().unwrap() as usize,
                &hit["cellPath"].to_string(),
                hit["controlIdx"].as_u64().unwrap() as usize,
            )
            .unwrap_or_else(|err| panic!("도형 배치 주소를 편집에 쓸 수 없다: {hit} ({err})")),
    )
    .expect("도형 속성 JSON")
}

fn controls(core: &DocumentCore) -> Vec<Value> {
    let layout: Value = serde_json::from_str(&core.get_page_control_layout_native(0).unwrap())
        .expect("첫 페이지 컨트롤 배치 JSON");
    layout["controls"].as_array().unwrap().clone()
}

fn assert_nested_shapes(mut core: DocumentCore, expected_path: impl Fn(usize) -> Value) {
    let controls = controls(&core);
    let mut hits: Vec<_> = controls
        .iter()
        .filter(|hit| {
            matches!(hit["type"].as_str(), Some("shape" | "line"))
                && hit.get("cellPath").is_some()
                && hit["w"].as_f64().is_some_and(|width| width < 50.0)
        })
        .collect();
    assert_eq!(
        hits.len(),
        4,
        "중첩된 네 셀에 도형 하나씩 보인다: {controls:?}"
    );
    hits.sort_by(|a, b| {
        a["x"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["x"].as_f64().unwrap())
    });

    for (column, hit) in hits.iter().enumerate() {
        assert_eq!(hit["cellPath"], expected_path(column));
        assert_eq!(hit["secIdx"], 0);
        assert_eq!(hit["paraIdx"], 1);
        assert_eq!(hit["controlIdx"], 0);
        assert_eq!(hit["type"], if column == 1 { "line" } else { "shape" });
        assert_eq!(props(&core, hit)["width"], 2_000 + 200 * column);
    }
    assert!(hits[1]["x2"].as_f64().unwrap() > hits[1]["x1"].as_f64().unwrap());

    // 쿼리가 준 주소 그대로 두 번째 도형만 수정한다.
    let second = hits[1];
    core.set_cell_shape_properties_by_path_native(
        second["secIdx"].as_u64().unwrap() as usize,
        second["paraIdx"].as_u64().unwrap() as usize,
        &second["cellPath"].to_string(),
        second["controlIdx"].as_u64().unwrap() as usize,
        r#"{"width":3100}"#,
    )
    .expect("클릭한 도형만 리사이즈");
    assert_eq!(props(&core, second)["width"], 3_100);
    assert_eq!(props(&core, hits[0])["width"], 2_000);
    assert_eq!(props(&core, hits[2])["width"], 2_400);
}

#[test]
fn shapes_in_separate_nested_table_cells_keep_their_source_addresses() {
    let nested = (0..4)
        .map(|column| table(6_000, 5_000, vec![primitive(column)]))
        .collect();
    assert_nested_shapes(document(table(28_000, 8_000, nested)), |column| {
        json!([cell_step(column), cell_step(0)])
    });
}

#[test]
fn shapes_in_textbox_table_cells_keep_the_textbox_step() {
    let inner = table(24_000, 5_000, (0..4).map(primitive).collect());
    assert_nested_shapes(document(textbox(30_000, 12_000, inner)), |column| {
        json!([cell_step(0), cell_step(column)])
    });
}

#[test]
fn textboxes_in_separate_nested_cells_keep_all_ancestors_in_hit_addresses() {
    let nested = (0..4)
        .map(|column| {
            let embedded = table(6_000, 5_000, vec![primitive(column)]);
            let shape = textbox(7_000, 7_000, embedded);
            table(7_500, 9_000, vec![shape])
        })
        .collect();
    assert_nested_shapes(document(table(32_000, 12_000, nested)), |column| {
        json!([cell_step(column), cell_step(0), cell_step(0), cell_step(0)])
    });
}

#[test]
fn direct_body_and_single_table_cell_shape_addresses_remain_compatible() {
    let core = document(table(8_000, 5_000, vec![primitive(0)]));
    let layout = controls(&core);
    let shapes: Vec<_> = layout.iter().filter(|hit| hit["type"] == "shape").collect();
    assert_eq!(shapes.len(), 2);

    let body = shapes
        .iter()
        .find(|hit| hit["paraIdx"] == 0)
        .expect("본문 직접 소유 도형");
    assert!(body.get("cellPath").is_none());

    let cell = shapes
        .iter()
        .find(|hit| hit["paraIdx"] == 1)
        .expect("1단계 셀 도형");
    assert_eq!(cell["cellIdx"], 0);
    assert_eq!(cell["cellParaIdx"], 0);
    assert_eq!(cell["outerTableControlIdx"], 0);
    assert_eq!(cell["cellPath"], json!([cell_step(0)]));
    assert_eq!(props(&core, cell)["width"], 2_000);
}
