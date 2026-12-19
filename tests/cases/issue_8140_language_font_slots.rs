//! A language-specific font change preserves each run's unrelated font slots.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

fn families(core: &DocumentCore, offset: usize) -> Value {
    serde_json::from_str::<Value>(&core.get_char_properties_at_native(0, 0, offset).unwrap())
        .unwrap()["fontFamilies"]
        .clone()
}

#[test]
fn partial_font_slots_preserve_mixed_runs_after_hwp_and_hwpx_save() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "가A나B").unwrap();
    core.apply_char_format_native(0, 0, 0, 2, r#"{"fontName":"First Face"}"#)
        .unwrap();
    core.apply_char_format_native(0, 0, 2, 4, r#"{"fontName":"Second Face"}"#)
        .unwrap();
    let english = core.find_or_create_font_id_for_lang(1, "English Face");
    assert!(english >= 0);
    let mods = json!({"fontSlotIds":[null,english,null,null,null,null,null]}).to_string();
    core.apply_char_format_native(0, 0, 0, 4, &mods).unwrap();
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        for (offset, original) in [(0, "First Face"), (2, "Second Face")] {
            let actual = families(&reopened, offset);
            for slot in 0..7 {
                assert_eq!(
                    actual[slot],
                    if slot == 1 { "English Face" } else { original }
                );
            }
        }
    }
}
