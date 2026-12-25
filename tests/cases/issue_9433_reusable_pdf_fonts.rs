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

mod pages {
    include!("../support/raster_page_core.rs");
}

#[test]
fn long_pdf_export_releases_completed_trees_without_changing_repeated_exports() {
    use rhwp::paint::RenderProfile;
    use std::sync::Arc;

    let core = pages::core(64, "ABC");
    let context = PdfExportContext::new(PdfExportOptions::default());
    let export = |pages: &[u32]| {
        core.render_pages_pdf_native_with_context(pages, &context)
            .unwrap()
    };
    let first = || {
        core.build_page_layer_tree_shared_with_profile(0, RenderProfile::Print)
            .unwrap()
    };
    let generation = core.page_generation(0);
    let original = first();
    let repeated = export(&[0, 1, 0]);
    assert!(Arc::ptr_eq(&original, &first()));

    let all = export(&(0..core.page_count()).collect::<Vec<_>>());
    assert!(all.starts_with(b"%PDF-"));
    assert!(!Arc::ptr_eq(&original, &first()));
    assert_eq!(generation, core.page_generation(0));
    assert_eq!(export(&[0, 1, 0]), repeated);
}
