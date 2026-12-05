//! 공개 개체 이동에서 음수 오프셋의 조판·저장 보존을 확인한다.

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

fn floating_rectangle() -> (DocumentCore, usize) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Sample").unwrap();
    let created = doc
        .create_shape_control_native(
            0,
            0,
            0,
            3000,
            2800,
            0,
            0,
            false,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
    let control = serde_json::from_str::<Value>(&created).unwrap()["controlIdx"]
        .as_u64()
        .unwrap() as usize;
    doc.set_shape_properties_native(
        0,
        0,
        control,
        &json!({
            "horzRelTo": "Column", "horzAlign": "Left", "vertRelTo": "Para", "vertAlign": "Top",
            "horzOffset": -20i32 as u32, "vertOffset": 20,
        })
        .to_string(),
    )
    .unwrap();
    (doc, control)
}

fn offsets(doc: &DocumentCore, control: usize) -> [i32; 2] {
    let json = doc.get_shape_properties_native(0, 0, control).unwrap();
    let properties: Value = serde_json::from_str(&json).unwrap();
    ["horzOffset", "vertOffset"].map(|key| properties[key].as_u64().unwrap() as u32 as i32)
}

fn layout(doc: &DocumentCore, control: usize) -> [f64; 2] {
    let json = doc.get_page_control_layout_native(0).unwrap();
    let page: Value = serde_json::from_str(&json).unwrap();
    let shape = page["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|object| object["controlIdx"].as_u64() == Some(control as u64))
        .unwrap();
    ["x", "y"].map(|key| shape[key].as_f64().unwrap())
}

#[test]
fn moving_past_zero_updates_preview_and_retains_signed_offsets_after_reopen() {
    let (original, control) = floating_rectangle();
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let mut doc = DocumentCore::from_bytes(&save(&original).unwrap()).unwrap();
        assert_eq!(offsets(&doc, control), [-20, 20]);
        let before = layout(&doc, control);
        doc.move_control_at(0, control, -56, -56).unwrap();
        assert_eq!(offsets(&doc, control), [-76, -36]);
        let moved = layout(&doc, control);
        assert!(moved[0] < before[0] && moved[1] < before[1]);

        let saved = DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap();
        let resaved = DocumentCore::from_bytes(&save(&saved).unwrap()).unwrap();
        for reopened in [saved, resaved] {
            assert_eq!(offsets(&reopened, control), [-76, -36]);
            assert_eq!(layout(&reopened, control), moved);
        }
    }
}

#[test]
fn offset_overflow_keeps_both_axes_and_the_saved_document() {
    let (source, control) = floating_rectangle();
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let mut doc = DocumentCore::from_bytes(&save(&source).unwrap()).unwrap();
        let before = save(&doc).unwrap();
        let position = layout(&doc, control);
        for (dx, dy) in [(56, i32::MAX), (i32::MIN, 56)] {
            assert!(doc.move_control_at(0, control, dx, dy).is_err());
            assert_eq!(offsets(&doc, control), [-20, 20]);
            assert_eq!(layout(&doc, control), position);
            assert_eq!(save(&doc).unwrap(), before);
        }
    }
}
