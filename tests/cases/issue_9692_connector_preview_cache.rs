//! 연결선 계산 직후 미리보기와 두 저장 형식의 끝점이 일치하는지 확인한다.
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{ConnectorData, LinkLineType, ShapeObject};
use serde_json::{json, Value};

fn connected_rectangles() -> (DocumentCore, usize) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Connector sample").unwrap();
    let controls = [
        ("rectangle", 5000, 5000),
        ("rectangle", 11000, 8000),
        ("line", 6000, 6000),
    ]
    .map(|(kind, x, y)| {
        let result = doc
            .create_shape_control_native(
                0,
                0,
                0,
                2000,
                2000,
                0,
                0,
                false,
                "InFrontOfText",
                kind,
                false,
                false,
                &[],
            )
            .unwrap();
        let index = serde_json::from_str::<Value>(&result).unwrap()["controlIdx"]
            .as_u64()
            .unwrap() as usize;
        doc.set_shape_properties_native(
            0,
            0,
            index,
            &json!({
                "horzOffset": x, "vertOffset": y, "horzRelTo": "Paper", "vertRelTo": "Paper",
                "horzAlign": "Left", "vertAlign": "Top"
            })
            .to_string(),
        )
        .unwrap();
        index
    });
    let [first, second, connector] = controls;
    let paragraph = &mut doc.document_mut().sections[0].paragraphs[0];
    let drawing_id = |index: usize| {
        let Control::Shape(shape) = &paragraph.controls[index] else {
            panic!("rectangle");
        };
        shape.drawing().unwrap().inst_id
    };
    let start_subject_id = drawing_id(first);
    let end_subject_id = drawing_id(second);
    let Control::Shape(shape) = &mut paragraph.controls[connector] else {
        panic!("connector");
    };
    let ShapeObject::Line(line) = shape.as_mut() else {
        panic!("line");
    };
    line.connector = Some(ConnectorData {
        link_type: LinkLineType::StraightOneWay,
        start_subject_id,
        start_subject_index: 1,
        end_subject_id,
        end_subject_index: 3,
        ..Default::default()
    });
    let bytes = doc.export_hwpx_native().unwrap();
    (DocumentCore::from_bytes(&bytes).unwrap(), connector)
}

fn endpoints(doc: &DocumentCore, index: usize) -> [f64; 4] {
    let result = doc.get_page_control_layout_native(0).unwrap();
    let layout: Value = serde_json::from_str(&result).unwrap();
    let line = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|control| control["controlIdx"].as_u64() == Some(index as u64))
        .unwrap();
    ["x1", "y1", "x2", "y2"].map(|field| line[field].as_f64().unwrap())
}

fn control_points(doc: &DocumentCore, index: usize) -> Vec<(i32, i32, u16)> {
    let Control::Shape(shape) = &doc.document().sections[0].paragraphs[0].controls[index] else {
        panic!("연결선이 아니다");
    };
    let ShapeObject::Line(line) = shape.as_ref() else {
        panic!("연결선이 아니다");
    };
    line.connector
        .as_ref()
        .unwrap()
        .control_points
        .iter()
        .map(|point| (point.x, point.y, point.point_type))
        .collect()
}

#[test]
fn connected_line_preview_matches_the_saved_endpoints() {
    let (mut doc, connector) = connected_rectangles();
    let before = endpoints(&doc, connector);
    let before_svg = doc.render_page_svg_native(0).unwrap();
    assert_eq!(before, [80.0, 80.0, 106.7, 106.7]);

    doc.update_connectors_in_section(0);
    let current = endpoints(&doc, connector);
    let expected = [93.3, 80.0, 146.7, 120.0];
    for bytes in [
        doc.export_hwp_with_adapter_snapshot().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(endpoints(&reopened, connector), expected);
    }
    assert_eq!(current, expected);
    let updated_svg = doc.render_page_svg_native(0).unwrap();
    assert_ne!(updated_svg, before_svg);

    doc.update_connectors_in_section(0);
    assert_eq!(endpoints(&doc, connector), current);
    assert_eq!(doc.render_page_svg_native(0).unwrap(), updated_svg);
}

#[test]
fn stroke_and_arc_previews_return_to_the_public_reference_endpoints() {
    const PUBLIC: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/semanticist21-20261124-rework"
    );
    const SHIFTED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/issue_9692");

    for name in ["connector-stroke.hwpx", "connector-arc.hwpx"] {
        let load = |directory| {
            let bytes = std::fs::read(std::path::Path::new(directory).join(name)).unwrap();
            DocumentCore::from_bytes(&bytes).unwrap()
        };
        let reference = load(PUBLIC);
        let mut edited = load(SHIFTED);
        let connector = 3;
        let expected = endpoints(&reference, connector);
        let original_route = control_points(&reference, connector);
        assert_eq!(control_points(&edited, connector), original_route, "{name}");
        assert_ne!(endpoints(&edited, connector), expected, "{name}");
        let stale_svg = edited.render_page_svg_native(0).unwrap();

        edited.update_connectors_in_section(0);
        assert_eq!(endpoints(&edited, connector), expected, "{name}");
        assert_eq!(control_points(&edited, connector), original_route, "{name}");
        let corrected_svg = edited.render_page_svg_native(0).unwrap();
        assert_ne!(corrected_svg, stale_svg, "{name}");
        edited.update_connectors_in_section(0);
        assert_eq!(edited.render_page_svg_native(0).unwrap(), corrected_svg);

        for save in [
            DocumentCore::export_hwp_with_adapter_snapshot,
            DocumentCore::export_hwpx_native,
        ] {
            let reopened = DocumentCore::from_bytes(&save(&edited).unwrap()).unwrap();
            assert_eq!(endpoints(&reopened, connector), expected, "{name}");
            assert_eq!(
                control_points(&reopened, connector),
                original_route,
                "{name}"
            );
            let reopened_again = DocumentCore::from_bytes(&save(&reopened).unwrap()).unwrap();
            assert_eq!(endpoints(&reopened_again, connector), expected, "{name}");
            assert_eq!(
                control_points(&reopened_again, connector),
                original_route,
                "{name}"
            );
        }
    }
}

#[test]
fn a_stationary_connector_repairs_stale_explicit_anchors() {
    let original =
        include_bytes!("../../samples/semanticist21-20261124-rework/connector-stroke.hwpx");
    let pristine = DocumentCore::from_bytes(original).unwrap();
    let expected = endpoints(&pristine, 3);
    for stale_index in [0, 3] {
        let mut doc = DocumentCore::from_bytes(original).unwrap();
        let Control::Shape(shape) = &mut doc.document_mut().sections[0].paragraphs[0].controls[3]
        else {
            panic!("연결선이 아니다");
        };
        let ShapeObject::Line(line) = shape.as_mut() else {
            panic!("연결선이 아니다");
        };
        line.connector.as_mut().unwrap().control_points[stale_index].x += 1200;
        let stale_svg = doc.render_page_svg_native(0).unwrap();
        assert_ne!(endpoints(&doc, 3), expected);
        doc.update_connectors_in_section(0);
        assert_eq!(endpoints(&doc, 3), expected);
        assert_ne!(doc.render_page_svg_native(0).unwrap(), stale_svg);
        let route = control_points(&doc, 3);
        doc.update_connectors_in_section(0);
        assert_eq!(control_points(&doc, 3), route);
        for bytes in [
            doc.export_hwp_with_adapter_snapshot().unwrap(),
            doc.export_hwpx_native().unwrap(),
        ] {
            let loaded = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(control_points(&loaded, 3), route);
            assert_eq!(endpoints(&loaded, 3), expected);
        }
    }
}

#[test]
fn a_stationary_arc_keeps_implicit_or_marker_only_endpoints() {
    let original = include_bytes!("../../samples/semanticist21-20261124-rework/connector-arc.hwpx");
    for marker_only in [true, false] {
        let mut doc = DocumentCore::from_bytes(original).unwrap();
        let Control::Shape(shape) = &mut doc.document_mut().sections[0].paragraphs[0].controls[3]
        else {
            panic!("연결선이 아니다");
        };
        let ShapeObject::Line(line) = shape.as_mut() else {
            panic!("연결선이 아니다");
        };
        line.connector
            .as_mut()
            .unwrap()
            .control_points
            .retain(|p| (p.point_type != 2) == marker_only);
        let route = control_points(&doc, 3);
        assert_eq!(route.len(), 2);
        let before = doc.render_page_svg_native(0).unwrap();
        doc.update_connectors_in_section(0);
        assert_eq!(control_points(&doc, 3), route);
        assert_eq!(doc.render_page_svg_native(0).unwrap(), before);
    }
}
