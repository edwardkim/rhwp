//! #9247: preview streams must follow edited body content across repeated HWP saves.
use rhwp::document_core::DocumentCore;
use std::io::{Cursor, Read};

fn stream(bytes: &[u8], path: &str) -> Option<Vec<u8>> {
    let mut file = cfb::CompoundFile::open(Cursor::new(bytes)).unwrap();
    let mut data = Vec::new();
    file.open_stream(path).ok()?.read_to_end(&mut data).unwrap();
    Some(data)
}

#[test]
fn edited_preview_replaces_text_and_drops_outdated_image() {
    let source = include_bytes!("../../samples/tac-case-001.hwp");
    let mut core = DocumentCore::from_bytes(source).unwrap();
    let unchanged = core.export_hwp_with_adapter_snapshot().unwrap();
    for path in ["/PrvText", "/PrvImage"] {
        assert_eq!(stream(source, path), stream(&unchanged, path), "{path}");
    }
    assert!(stream(source, "/PrvText").is_some());
    for prefix in ["가", "나"] {
        core.insert_text_native(0, 0, 0, prefix).unwrap();
        let saved = core.export_hwp_with_adapter_snapshot().unwrap();
        let preview = stream(&saved, "/PrvText").unwrap();
        let expected = (prefix.chars().next().unwrap() as u16).to_le_bytes();
        assert!(preview.starts_with(&expected));
        assert!(stream(&saved, "/PrvImage").is_none());
        core = DocumentCore::from_bytes(&saved).unwrap();
    }
}
