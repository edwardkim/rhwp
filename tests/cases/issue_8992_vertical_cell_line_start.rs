//! #8992: 줄 첫 글자에서 세로 이동하면 이웃 줄의 첫 자리로 가고 같은 줄에 캐럿을 그린다.
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

#[test]
fn vertical_cell_line_starts_own_their_physical_caret() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let table: Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 2).unwrap()).unwrap();
    let parent = table["paraIdx"].as_u64().unwrap() as u32;
    let control = table["controlIdx"].as_u64().unwrap() as usize;
    let text = "가나다라마바사아자차카타파하".repeat(9);
    doc.insert_text_in_cell_native(0, parent as usize, control, 0, 0, 0, &text)
        .unwrap();
    let path =
        serde_json::json!([{"controlIndex":control,"cellIndex":0,"cellParaIndex":0}]).to_string();
    let parse = |raw: String| serde_json::from_str::<Value>(&raw).unwrap();
    let starts: Vec<u32> = (0..text.chars().count() as u32)
        .filter(|&offset| {
            let info = parse(
                doc.get_line_info_in_cell_by_path(0, parent, &path, offset)
                    .unwrap(),
            );
            info["charStart"].as_u64() == Some(offset as u64)
        })
        .collect();
    assert!(starts.len() >= 3, "실제 줄바꿈이 있는 좁은 셀을 검사한다");
    for index in 1..starts.len() - 1 {
        let start = parse(
            doc.get_cursor_rect_on_line_by_path(0, parent, &path, index as u32, false)
                .unwrap(),
        );
        for delta in [-1i32, 1] {
            let target = (index as i32 + delta) as usize;
            let expected = parse(
                doc.get_cursor_rect_on_line_by_path(0, parent, &path, target as u32, false)
                    .unwrap(),
            );
            for x in [-1.0, start["x"].as_f64().unwrap()] {
                let moved = parse(
                    doc.move_vertical_by_path(0, parent, &path, starts[index], delta, x)
                        .unwrap(),
                );
                assert_eq!(
                    moved["charOffset"].as_u64(),
                    Some(starts[target] as u64),
                    "{moved}"
                );
                for axis in ["x", "y"] {
                    assert!(
                        (moved[axis].as_f64().unwrap() - expected[axis].as_f64().unwrap()).abs()
                            < 0.2,
                        "{axis}: {moved} / {expected}"
                    );
                }
            }
        }
    }
}
