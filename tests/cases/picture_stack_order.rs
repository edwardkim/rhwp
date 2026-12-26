//! 관계형 계약: 그림이 도형과 한 줄로 서서 앞뒤 순서를 바꾸는지 검사한다.
//! 입력·기준: 이 파일의 합성 그림·도형과 순서 명령의 관계. 화면 일치율은 재지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

const LOGO: &[u8] = include_bytes!("../../assets/logo/logo-16.png");

/// 개체 이름. 삽입하면 앞 개체의 컨트롤 번호가 밀리므로 폭으로 찾는다.
const PICTURE_A: u32 = 4000;
const SHAPE: u32 = 5000;
const PICTURE_B: u32 = 6000;

fn add_picture(doc: &mut HwpDocument, width: u32, wrap: &str) {
    let inserted: Value = serde_json::from_str(
        &doc.insert_picture_native(
            0,
            0,
            0,
            &[],
            LOGO,
            width,
            width,
            16,
            16,
            "png",
            "",
            None,
            None,
        )
        .expect("그림 삽입"),
    )
    .unwrap();
    let para = inserted["paraIdx"].as_u64().unwrap() as usize;
    let control = inserted["controlIdx"].as_u64().unwrap() as usize;
    doc.set_picture_properties_native(
        0,
        para,
        control,
        &json!({"treatAsChar": false, "textWrap": wrap}).to_string(),
    )
    .expect("그림 속성");
}

fn add_shape(doc: &mut HwpDocument, width: u32, wrap: &str) {
    doc.create_shape_control_native(
        0,
        0,
        0,
        width,
        width,
        0,
        0,
        false,
        wrap,
        "rectangle",
        false,
        false,
        &[],
    )
    .expect("도형 삽입");
}

/// (폭, 문단, 컨트롤, 순위)
fn objects(doc: &HwpDocument) -> Vec<(u32, usize, usize, i32)> {
    let mut found = Vec::new();
    for (pi, para) in doc.document().sections[0].paragraphs.iter().enumerate() {
        for (ci, control) in para.controls.iter().enumerate() {
            let common = match control {
                Control::Shape(shape) => shape.common(),
                Control::Picture(picture) => &picture.common,
                _ => continue,
            };
            found.push((common.width, pi, ci, common.z_order));
        }
    }
    found
}

fn find(doc: &HwpDocument, width: u32) -> (usize, usize) {
    objects(doc)
        .into_iter()
        .find(|entry| entry.0 == width)
        .map(|(_, pi, ci, _)| (pi, ci))
        .expect("개체")
}

/// 뒤에서 앞으로 놓인 개체의 폭.
fn stack(doc: &HwpDocument) -> Vec<u32> {
    let mut entries = objects(doc);
    entries.sort_by_key(|&(_, pi, ci, z)| (z, pi, ci));
    entries.into_iter().map(|entry| entry.0).collect()
}

fn pairs(response: &str, side: &str) -> String {
    let response: Value = serde_json::from_str(response).unwrap();
    let pairs: Vec<Value> = response["moves"]
        .as_array()
        .expect("moves")
        .iter()
        .map(|item| json!({"ppi": item["ppi"], "ci": item["ci"], "z": item[side]}))
        .collect();
    Value::from(pairs).to_string()
}

/// 뒤에서부터 그림 A, 도형, 그림 B 순서인 문서.
fn sample() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    add_picture(&mut doc, PICTURE_A, "InFrontOfText");
    add_shape(&mut doc, SHAPE, "InFrontOfText");
    add_picture(&mut doc, PICTURE_B, "InFrontOfText");
    let mut document = doc.document().clone();
    for control in document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|para| para.controls.iter_mut())
    {
        let common = match control {
            Control::Shape(shape) => shape.common_mut(),
            Control::Picture(picture) => &mut picture.common,
            _ => continue,
        };
        common.z_order = [PICTURE_A, SHAPE, PICTURE_B]
            .iter()
            .position(|&width| width == common.width)
            .expect("개체 폭") as i32
            + 1;
    }
    document.sections[0].raw_stream = None;
    doc.set_document(document);
    assert_eq!(stack(&doc), [PICTURE_A, SHAPE, PICTURE_B]);
    doc
}

#[test]
fn picture_moves_through_shapes_and_pictures() {
    for (target, operation, expected) in [
        (PICTURE_A, "front", [SHAPE, PICTURE_B, PICTURE_A]),
        (PICTURE_A, "forward", [SHAPE, PICTURE_A, PICTURE_B]),
        (PICTURE_B, "back", [PICTURE_B, PICTURE_A, SHAPE]),
        (PICTURE_B, "backward", [PICTURE_A, PICTURE_B, SHAPE]),
    ] {
        let mut doc = sample();
        let (pi, ci) = find(&doc, target);
        doc.change_shape_z_order_native(0, pi, ci, operation)
            .unwrap_or_else(|err| panic!("{operation}: {err:?}"));
        assert_eq!(stack(&doc), expected, "{operation}");

        for bytes in [
            doc.export_hwp().expect("HWP"),
            doc.export_hwpx_native().expect("HWPX"),
        ] {
            let reopened = HwpDocument::from_bytes(&bytes).expect("다시 열기");
            assert_eq!(stack(&reopened), expected, "{operation}: 다시 연 문서");
        }
    }
}

#[test]
fn shape_moves_past_a_picture_by_one_step() {
    let mut doc = sample();
    let (pi, ci) = find(&doc, SHAPE);
    doc.change_shape_z_order_native(0, pi, ci, "forward")
        .expect("도형 앞으로");
    assert_eq!(stack(&doc), [PICTURE_A, PICTURE_B, SHAPE]);
}

#[test]
fn undoing_a_picture_move_restores_the_saved_bytes() {
    let mut doc = sample();
    let before = doc.export_hwp().expect("이동 전");
    let (pi, ci) = find(&doc, PICTURE_A);
    let raw = doc.capture_section_raw_native(0).expect("캡처");
    let response = doc
        .change_shape_z_order_native(0, pi, ci, "forward")
        .expect("앞으로");
    assert_ne!(doc.export_hwp().expect("이동 후"), before);
    doc.apply_shape_z_order_pairs_native(0, &pairs(&response, "before"))
        .expect("되돌리기");
    doc.restore_section_raw_native(raw).expect("원본 복원");
    assert_eq!(doc.export_hwp().expect("되돌린 뒤"), before);
    doc.apply_shape_z_order_pairs_native(0, &pairs(&response, "after"))
        .expect("다시 하기");
    assert_eq!(stack(&doc), [SHAPE, PICTURE_A, PICTURE_B]);
}

#[test]
fn picture_already_in_front_is_left_alone() {
    let mut doc = sample();
    let before = doc.export_hwp().expect("이동 전");
    let (pi, ci) = find(&doc, PICTURE_B);
    let response: Value = serde_json::from_str(
        &doc.change_shape_z_order_native(0, pi, ci, "front")
            .expect("이미 맨 앞"),
    )
    .unwrap();
    assert!(response.get("moves").is_none(), "{response}");
    assert_eq!(doc.export_hwp().expect("이동 후"), before);
}

#[test]
fn tables_still_cannot_change_their_order() {
    let mut doc = sample();
    doc.create_table_native(0, 0, 0, 1, 1).expect("표 삽입");
    let (pi, ci) = doc.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(pi, para)| {
            para.controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))
                .map(|ci| (pi, ci))
        })
        .expect("표");
    assert!(doc.change_shape_z_order_native(0, pi, ci, "front").is_err());
    assert!(doc
        .apply_shape_z_order_pairs_native(0, &json!([{"ppi": pi, "ci": ci, "z": 9}]).to_string())
        .is_err());
}
