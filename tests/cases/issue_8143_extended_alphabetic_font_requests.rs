//! The declared Arial program supplies missing extended-alphabetic widths.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::DocumentCore;

#[test]
fn known_face_with_missing_letters_requests_original_truetype() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8143/extended-alphabetic.hwpx"
    ))
    .unwrap();
    let requests = core.native_otf_font_requests();
    assert!(
        requests.iter().any(|request| request.source_ttf
            && request
                .family
                .split(',')
                .any(|family| family.trim() == "Arial")),
        "{requests:?}"
    );
}
