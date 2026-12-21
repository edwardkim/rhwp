//! #10020 공개 API에서 같은 폭의 글자를 교체한 뒤 멀리 있는 페이지의 소속을 유지한다.
use rhwp::document_core::DocumentCore;
use std::path::Path;

fn page_texts(core: &DocumentCore) -> Vec<Vec<String>> {
    (0..core.page_count())
        .map(|page| {
            let layout: serde_json::Value =
                serde_json::from_str(&core.get_page_text_layout_native(page).unwrap()).unwrap();
            layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|run| run["text"].as_str().unwrap().to_owned())
                .collect()
        })
        .collect()
}

#[test]
fn same_width_body_edit_preserves_unrelated_pages_and_reopen() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/synam-001.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let before = page_texts(&core);
    assert_eq!(before.len(), 35);
    core.delete_text_native(0, 7, 2, 2).unwrap();
    core.insert_text_native(0, 7, 2, "검증").unwrap();
    let edited = page_texts(&core);
    assert_eq!(edited.len(), before.len());
    assert_ne!(edited[0], before[0]);
    let changed: Vec<_> = before
        .iter()
        .zip(&edited)
        .enumerate()
        .filter_map(|(page, (original, candidate))| (original != candidate).then_some(page + 1))
        .collect();
    assert_eq!(changed, vec![1]);
    let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(page_texts(&reopened), edited);
}
