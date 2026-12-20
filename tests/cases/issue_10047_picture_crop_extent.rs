//! 고정형: 공개 편집 API로 바꾼 그림의 저장 사각형과 네 변의 자르기 양을 두 번 왕복해 검사한다.
//! 주석 갱신: 2026-12-08T00:41:06+09:00 (Asia/Seoul).
//! 근거: samples/pic2.hwp 첫 그림의 원본 개체는 23400×29588 HU, 저장된 전체 이미지와 자르기 창은
//! 40800×51600 HU다. 기대값은 이 저장 좌표에서 정한다. 화면 위치나 픽셀 일치율을 검사하지 않는다.
#![cfg(all(feature = "wasm-api", not(target_arch = "wasm32")))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

const SAMPLE: &[u8] = include_bytes!("../../samples/pic2.hwp");
const CROP_KEYS: [&str; 4] = ["cropLeft", "cropTop", "cropRight", "cropBottom"];

fn crop_properties(doc: &HwpDocument) -> Value {
    let props: Value =
        serde_json::from_str(&doc.get_picture_properties_native(0, 0, 2).unwrap()).unwrap();
    Value::Object(
        CROP_KEYS
            .map(|key| (key.to_owned(), props[key].clone()))
            .into_iter()
            .collect(),
    )
}

fn crop_rectangle(doc: &HwpDocument) -> [i32; 4] {
    let Control::Picture(pic) = &doc.document().sections[0].paragraphs[0].controls[2] else {
        panic!("missing sample picture")
    };
    let crop = pic.crop;
    [crop.left, crop.top, crop.right, crop.bottom]
}

fn sample_picture_mut(doc: &mut HwpDocument) -> &mut rhwp::model::image::Picture {
    let Control::Picture(pic) = &mut doc.document_mut().sections[0].paragraphs[0].controls[2]
    else {
        panic!("missing sample picture")
    };
    pic
}

fn check_reapply(doc: &mut HwpDocument, rect: [i32; 4], amounts: [i32; 4]) {
    assert_eq!(crop_rectangle(doc), rect);
    let props = crop_properties(doc);
    assert_eq!(
        CROP_KEYS.map(|key| props[key].as_i64().unwrap()),
        amounts.map(i64::from)
    );
    doc.set_picture_properties_native(0, 0, 2, &props.to_string())
        .unwrap();
    assert_eq!(crop_rectangle(doc), rect);
}

fn check_round_trips(edit: Value, expected_rect: [i32; 4], expected_amounts: [i32; 4]) {
    for format in ["export_hwp", "export_hwp_native", "export_hwpx"] {
        let mut doc = HwpDocument::new(SAMPLE).unwrap();
        doc.set_picture_properties_native(0, 0, 2, &edit.to_string())
            .unwrap();

        for pass in 1..=2 {
            let bytes = match format {
                "export_hwp" => doc.export_hwp().unwrap(),
                "export_hwp_native" => doc.export_hwp_native().unwrap(),
                "export_hwpx" => doc.export_hwpx().unwrap(),
                _ => unreachable!(),
            };
            doc = HwpDocument::new(&bytes).unwrap();
            assert_eq!(
                crop_rectangle(&doc),
                expected_rect,
                "{format} pass {pass}: saved rectangle"
            );
            let props = crop_properties(&doc);
            assert_eq!(
                CROP_KEYS.map(|key| props[key].as_i64().unwrap()),
                expected_amounts.map(i64::from),
                "{format} pass {pass}: crop amounts"
            );
        }
    }
}

#[test]
fn setting_only_left_keeps_the_other_image_edges() {
    check_round_trips(
        json!({"cropLeft": 10}),
        [10, 0, 40800, 51600],
        [10, 0, 0, 0],
    );
}

#[test]
fn setting_four_crop_amounts_uses_the_full_image_extent() {
    check_round_trips(
        json!({"cropLeft": 10, "cropTop": 2, "cropRight": 30, "cropBottom": 40}),
        [10, 2, 40770, 51560],
        [10, 2, 30, 40],
    );
}

#[test]
fn writing_back_the_crop_properties_preserves_the_source_rectangle() {
    let doc = HwpDocument::new(SAMPLE).unwrap();
    check_round_trips(crop_properties(&doc), [0, 0, 40800, 51600], [0; 4]);
}

#[test]
fn large_image_dimensions_preserve_representable_crop_differences() {
    let mut doc = HwpDocument::new(SAMPLE).unwrap();
    let pic = sample_picture_mut(&mut doc);
    let max = i32::MAX;
    pic.img_dim = (max as u32 + 10, max as u32 + 20);
    pic.crop.right = max;
    pic.crop.bottom = max - 1;
    check_reapply(&mut doc, [0, 0, max, max - 1], [0, 0, 10, 21]);

    doc.set_picture_properties_native(0, 0, 2, r#"{"cropRight":15,"cropBottom":27}"#)
        .unwrap();
    check_reapply(&mut doc, [0, 0, max - 5, max - 7], [0, 0, 15, 27]);
}

#[test]
fn left_edit_starts_from_the_full_image_when_the_crop_width_is_zero() {
    let mut doc = HwpDocument::new(SAMPLE).unwrap();
    let pic = sample_picture_mut(&mut doc);
    pic.img_dim = (23400, 29588);
    pic.crop.right = 0;
    pic.crop.bottom = 29588;
    assert!(pic.render_crop_rect().is_none());
    doc.set_picture_properties_native(0, 0, 2, r#"{"cropLeft":1000}"#)
        .unwrap();
    check_reapply(&mut doc, [1000, 0, 23400, 29588], [1000, 0, 0, 0]);
}

#[test]
fn maximum_first_crop_amount_keeps_the_representable_remainder() {
    let mut doc = HwpDocument::new(SAMPLE).unwrap();
    let pic = sample_picture_mut(&mut doc);
    pic.img_dim = (40800, i32::MAX as u32 + 10);
    pic.crop = Default::default();
    doc.set_picture_properties_native(0, 0, 2, r#"{"cropBottom":2147483647}"#)
        .unwrap();
    let mut reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    check_reapply(&mut reopened, [0, 0, 40800, 10], [0, 0, 0, i32::MAX]);
}

#[test]
fn explicit_zero_crop_resets_the_negative_left_edge_of_a_hidden_picture() {
    let mut doc = HwpDocument::new(SAMPLE).unwrap();
    let pic = sample_picture_mut(&mut doc);
    pic.img_dim = (23400, 29588);
    pic.crop.left = -100;
    pic.crop.top = 100;
    pic.crop.right = 23400;
    pic.crop.bottom = 90;
    doc.set_picture_properties_native(
        0,
        0,
        2,
        r#"{"cropLeft":0,"cropTop":0,"cropRight":0,"cropBottom":0}"#,
    )
    .unwrap();
    assert_eq!(crop_rectangle(&doc), [0, 0, 23400, 29588]);
}

#[test]
fn a_missing_image_dimension_keeps_the_shape_extent_fallback() {
    for img_dim in [(0, 51600), (40800, 0)] {
        let mut doc = HwpDocument::new(SAMPLE).unwrap();
        sample_picture_mut(&mut doc).img_dim = img_dim;
        doc.set_picture_properties_native(
            0,
            0,
            2,
            r#"{"cropLeft":10,"cropTop":2,"cropRight":30,"cropBottom":40}"#,
        )
        .unwrap();
        check_reapply(&mut doc, [10, 2, 23370, 29548], [10, 2, 30, 40]);
    }
}
