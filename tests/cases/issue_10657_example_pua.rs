//! #10657: 국어 시험지 예시 기호와 작은 삼각형은 다르다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::composer::{expand_pua_render_text, pua_to_text_surface};

#[test]
fn example_marker_keeps_meaning_and_one_em_without_original_font() {
    assert_eq!(expand_pua_render_text("\u{F00DA}\u{F02FB}▸"), "예▸▸");
    assert_eq!(pua_to_text_surface("\u{F00DA}\u{F02FB}▸"), "예▸▸");
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "\u{F00DA}가").unwrap();
    core.apply_char_format_native(0, 0, 0, 2, r#"{"fontSize":1200}"#)
        .unwrap();
    let x = |offset| {
        let rect: serde_json::Value =
            serde_json::from_str(&core.get_cursor_rect_native(0, 0, offset).unwrap()).unwrap();
        rect["x"].as_f64().unwrap()
    };
    assert!((x(1) - x(0) - 16.0).abs() < 0.1);
}

#[test]
fn source_example_and_triangle_survive_both_save_formats() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let text = "\u{F00DA} 단풍 철 \u{F02FB} ▸";
    core.insert_text_native(0, 0, 0, text).unwrap();
    assert!(!core.native_pua_font_requests().is_empty());
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.document().sections[0].paragraphs[0].text, text);
        let extracted = reopened.extract_page_text_native(0).unwrap();
        assert!(extracted.contains("예 단풍 철 ▸ ▸"), "{extracted}");
    }
}
