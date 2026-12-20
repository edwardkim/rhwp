//! #9433: repeated exports may share the font inventory without sharing document state.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::{
    native_webfonts::{self, NativeWebfontInventory},
    pdf::{PdfExportContext, PdfExportOptions},
};
use rhwp::DocumentCore;

#[test]
fn reusable_pdf_context_matches_independent_exports_of_different_documents() {
    let options = PdfExportOptions::default();
    let context = PdfExportContext::new(options.clone());
    assert_eq!(context.options(), &options);
    for bytes in [
        include_bytes!("../fixtures/issue_7076/ship-collision-analysis-form.hwp").as_slice(),
        include_bytes!("../fixtures/issue9615/valid.hwpx").as_slice(),
    ] {
        let core = DocumentCore::from_bytes(bytes).unwrap();
        let independent = core
            .render_pages_pdf_native_with_options(&[0], &options)
            .unwrap();
        let reused = core
            .render_pages_pdf_native_with_context(&[0], &context)
            .unwrap();
        assert!(reused.starts_with(b"%PDF-"));
        assert_eq!(reused, independent);
    }
}

#[test]
fn reusable_webfont_inventory_matches_independent_preparation() {
    let options = PdfExportOptions::default();
    let inventory = NativeWebfontInventory::new(&options.font_paths);
    let document = rhwp::model::document::DocInfo::default();
    let fresh = native_webfonts::prepare(&document, &options.font_paths).unwrap();
    let reused = inventory.prepare(&document).unwrap();
    assert_eq!(
        serde_json::to_value(fresh).unwrap(),
        serde_json::to_value(reused).unwrap()
    );
}
