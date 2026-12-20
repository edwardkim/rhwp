//! #9361: namespace URI, rather than the author-chosen prefix, identifies memo replies.
use rhwp::{document_core::DocumentCore, model::memo_extended};
use std::io::{Cursor, Read, Write};

#[test]
fn memo_relationship_prefix_change_survives_repeated_save() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "Synthetic memo anchor text.")
        .unwrap();
    let root: serde_json::Value = serde_json::from_str(
        &core
            .insert_memo_json_native(0, 0, 0, 9, r#"{"author":"A","text":"Root"}"#)
            .unwrap(),
    )
    .unwrap();
    let reply: serde_json::Value = serde_json::from_str(
        &core
            .insert_memo_reply_json_native(
                root["id"].as_u64().unwrap() as u32,
                r#"{"author":"B","text":"Reply"}"#,
            )
            .unwrap(),
    )
    .unwrap();
    let original = core.export_hwpx_native().unwrap();
    let mut input = zip::ZipArchive::new(Cursor::new(original)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut changed = false;
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().unwrap().to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == memo_extended::HWPX_ENTRY {
            let xml = String::from_utf8(data).unwrap();
            data = xml
                .replace("xmlns:he=", "xmlns:m=")
                .replace("<he:", "<m:")
                .replace("</he:", "</m:")
                .into_bytes();
            changed = true;
        }
        output
            .start_file(
                name,
                zip::write::SimpleFileOptions::default().compression_method(entry.compression()),
            )
            .unwrap();
        output.write_all(&data).unwrap();
    }
    assert!(changed);
    let mut bytes = output.finish().unwrap().into_inner();
    for _ in 0..3 {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let list: serde_json::Value = serde_json::from_str(&reopened.get_memo_list_json()).unwrap();
        let item = list
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == reply["id"])
            .unwrap();
        assert_eq!(item["parentId"], root["id"]);
        bytes = reopened.export_hwpx_native().unwrap();
    }
    // A similar prefix or local name in an unrelated namespace is not a reply.
    assert!(memo_extended::decode_hwpx(
        r#"<he:memosEx xmlns:he="urn:unrelated"><he:memo id="2" parentId="1"/></he:memosEx>"#
    )
    .is_empty());
}
