//! 행/열 바꿈 복사 버퍼를 둘째 자리와 맞바꾼다. 자동화가 그 앞뒤로 감싸 복사·붙이기하면
//! 사용자의 버퍼는 그대로 남고, 자동화의 복사는 둘째 자리에 남아 다음에 다시 맞바꿔 쓴다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;

/// 2×2 표의 각 칸에 글을 넣고 (문단, 컨트롤) 자리를 돌려준다.
fn table(doc: &mut HwpDocument, texts: [&str; 4]) -> (usize, usize) {
    let t: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 2, 2).unwrap()).unwrap();
    let (p, c) = (
        t["paraIdx"].as_u64().unwrap() as usize,
        t["controlIdx"].as_u64().unwrap() as usize,
    );
    for (cell, text) in texts.iter().enumerate() {
        doc.insert_text_in_cell_native(0, p, c, cell, 0, 0, text)
            .unwrap();
    }
    (p, c)
}

fn cells(doc: &HwpDocument, (p, c): (usize, usize)) -> Vec<String> {
    (0..4)
        .map(|cell| {
            doc.get_text_in_cell_native(0, p, c, cell, 0, 0, 10)
                .unwrap()
        })
        .collect()
}

#[test]
fn swapped_transpose_buffer_keeps_the_user_copy() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let at = table(&mut doc, ["A", "B", "C", "D"]);
    // 사용자는 첫 줄만, 자동화는 첫 칸만 행/열 바꿈 복사한다.
    doc.copy_table_cells_transposed_native(0, at.0, at.1, 0, 0, 0, 1)
        .unwrap();
    doc.swap_table_transpose_clipboard_native();
    assert!(
        !doc.has_table_transpose_clipboard_native(),
        "둘째 자리는 처음에 비어 있다"
    );
    doc.copy_table_cells_transposed_native(0, at.0, at.1, 1, 1, 1, 1)
        .unwrap();
    doc.swap_table_transpose_clipboard_native();

    // 사용자의 붙이기는 사용자의 복사(A·B를 세로로)를 붙인다.
    doc.paste_table_cells_transposed_native(0, at.0, at.1, 0, 1)
        .unwrap();
    assert_eq!(cells(&doc, at), ["A", "A", "C", "B"]);

    // 다시 맞바꾸면 자동화의 복사(D)가 남아 있다.
    doc.swap_table_transpose_clipboard_native();
    doc.paste_table_cells_transposed_native(0, at.0, at.1, 0, 0)
        .unwrap();
    assert_eq!(cells(&doc, at), ["D", "A", "C", "B"]);
    doc.swap_table_transpose_clipboard_native();
    assert!(doc.has_table_transpose_clipboard_native());
}
