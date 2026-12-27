// Shared CPU and GPU cache fixture. Each page has a title at the
// explicit break and a locally editable second paragraph.
use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::NativeDocumentSession;

include!("raster_page_core.rs");

pub(super) fn body_point(page: u32) -> NativeTextSelection {
    let point = NativeTextPosition {
        section: 0,
        paragraph: page * 2 + 1,
        scalar_offset: 1,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    NativeTextSelection {
        anchor: point.clone(),
        focus: point,
    }
}

pub(super) fn editor(pages: u32, body: &str) -> NativeEditor {
    NativeEditor::new(
        NativeDocumentSession::from_core(core(pages, body)),
        body_point(pages / 2),
    )
    .unwrap()
}
