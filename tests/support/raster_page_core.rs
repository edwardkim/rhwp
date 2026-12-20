// Each page has a title after the explicit break and a second,
// locally editable body paragraph.
use rhwp::DocumentCore;

pub(super) fn core(pages: u32, body: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    for page in 0..pages as usize {
        let heading = page * 2;
        if page > 0 {
            core.insert_page_break_native(0, heading - 1, body.chars().count())
                .unwrap();
        }
        core.insert_text_native(0, heading, 0, "Title").unwrap();
        core.split_paragraph_native(0, heading, 5, None).unwrap();
        core.insert_text_native(0, heading + 1, 0, body).unwrap();
    }
    assert_eq!(core.page_count(), pages);
    core
}
