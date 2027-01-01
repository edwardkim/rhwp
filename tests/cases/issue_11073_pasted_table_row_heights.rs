//! 고정형·관계형 — 표를 붙이거나 문단 번호가 바뀐 뒤의 표 높이와 쪽수.
//! 주석 갱신 2027-01-01T02:07:50+09:00. 직전 변경 ab7387a2da 2027-01-01T01:15:28+09:00.
//! 2027-01-01 공개 비교 문서 pasted-table-heights.hwp, 한글 2024 인쇄본, 96 DPI, 2px raw.
//! 총 2쪽 중 1·2쪽 모두 Native와 fresh WASM 100.00%로 두 경로의 최저값도 100.00%다.
//! 근거는 mydocs/pr/assets/pasted-table-heights/pasted-table-heights-{native,wasm}-silhouette.tsv.
//! 아래 편집 문서의 기대 쪽수는 별도로 한글 2024에서 인쇄한 결과다(#11109).

use rhwp::wasm_api::HwpDocument;

/// 같은 자리에 표를 둘 만든다. 하나는 새로 넣고, 하나는 그 표를 복사해 붙이거나 새로 넣는다.
fn with_two_tables(name: &str, para: usize, paste: bool) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, para, 2, 2, 2).unwrap()).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    if paste {
        doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
            .unwrap();
        doc.paste_control_native(0, para, 1).unwrap();
    } else {
        doc.create_table_native(0, para, 1, 2, 2).unwrap();
    }
    doc
}

#[test]
fn pasted_table_does_not_stretch_the_tables_below() {
    for (name, para) in [
        ("kps-ai.hwp", 16),
        ("issue5699/37787_regulatory_impact.hwp", 12),
    ] {
        assert_eq!(
            with_two_tables(name, para, true).page_count(),
            with_two_tables(name, para, false).page_count(),
            "{name}"
        );
    }
}

/// 붙인 뒤의 편집 화면이 저장한 파일의 한글 인쇄와 같은 쪽수다.
#[test]
fn pasted_table_keeps_the_page_count_of_hancom() {
    let doc = with_two_tables("kps-ai.hwp", 16, true);
    assert_eq!(doc.page_count(), 78);
}

/// 아래로 갈수록 높아지거나(`growing`) 낮아지는 두 줄짜리 표 여덟 개가 있는 문서. 앞에 글이 네 문단 있다.
/// 표마다 높이가 다르므로 문단 번호가 하나라도 어긋나면 드러난다.
fn stepped_tables(growing: bool, inline: bool) -> (HwpDocument, usize) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    for (para, text) in ["처음 글", "둘째 글", "셋째 글", "넷째 글"]
        .iter()
        .enumerate()
    {
        doc.insert_text_native(0, para, 0, text).unwrap();
        doc.split_paragraph_native(0, para, 4, None).unwrap();
    }
    let first = 4;
    for table in 0..8 {
        let para = first + table;
        doc.create_table_native(0, para, 0, 2, 2).unwrap();
        let lines = if growing { table + 1 } else { 8 - table };
        for line in 0..lines {
            doc.insert_text_in_cell_native(0, para, 0, 0, line, 0, "줄")
                .unwrap();
            if line + 1 < lines {
                doc.split_paragraph_in_cell_native(0, para, 0, 0, line, 1, None)
                    .unwrap();
            }
        }
        if inline {
            doc.set_table_properties_native(0, para, 0, r#"{"treatAsChar":true}"#)
                .unwrap();
        }
    }
    let doc = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    (doc, first)
}

/// 쪽마다 그려진 표의 위치와 높이.
fn drawn_tables(doc: &HwpDocument) -> Vec<(u32, i64, i64)> {
    fn walk(node: &serde_json::Value, page: u32, out: &mut Vec<(u32, i64, i64)>) {
        if node["type"] == "Table" {
            let px = |key: &str| node["bbox"][key].as_f64().unwrap().round() as i64;
            out.push((page, px("y"), px("h")));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, page, out);
        }
    }
    let mut out = Vec::new();
    for page in 0..doc.page_count() {
        let tree = doc.get_page_render_tree(page).unwrap();
        walk(&serde_json::from_str(&tree).unwrap(), page, &mut out);
    }
    out
}

/// 문단을 늘리거나 줄이거나 옮기는 명령 뒤에도 표가 다시 연 문서와 같은 자리, 같은 높이에 그려진다.
#[test]
fn tables_keep_their_heights_when_paragraph_numbers_move() {
    type Edit = fn(&mut HwpDocument, usize);
    let edits: [(&str, bool, Edit); 7] = [
        ("붙이기", false, |doc, table| {
            doc.copy_control_native(0, table, &[], 0).unwrap();
            doc.paste_control_native(0, 1, 1).unwrap();
            doc.paste_control_native(0, 0, 0).unwrap();
        }),
        ("쪽 나누기", false, |doc, _| {
            doc.insert_page_break_native(0, 1, 2).unwrap();
        }),
        ("단 나누기", false, |doc, _| {
            doc.insert_column_break_native(0, 1, 2).unwrap();
        }),
        ("표 나누기", false, |doc, table| {
            doc.split_table_native(0, table, 0, 1).unwrap();
        }),
        ("표 붙이기", false, |doc, table| {
            doc.merge_table_with_next_native(0, table, 0).unwrap();
        }),
        ("표를 앞으로 옮기기", true, |doc, table| {
            doc.move_standalone_table_native(0, table + 3, 0, 1)
                .unwrap();
        }),
        ("표를 뒤로 옮기기", true, |doc, table| {
            doc.move_standalone_table_native(0, table + 1, 0, table + 6)
                .unwrap();
        }),
    ];
    for growing in [true, false] {
        for (name, inline, edit) in edits {
            let (mut doc, first) = stepped_tables(growing, inline);
            assert!(drawn_tables(&doc).len() >= 8);
            edit(&mut doc, first);
            let reopened = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            assert_eq!(
                drawn_tables(&doc),
                drawn_tables(&reopened),
                "{name}, 아래로 갈수록 높아짐: {growing}"
            );
        }
    }
}

/// 붙인 표의 줄은 임시값이 아니라 새로 넣은 표와 같다. 뒤 내용도 같은 자리에 온다.
#[test]
fn pasted_table_sits_where_a_new_table_would() {
    let at = |paste: bool| {
        let (mut doc, first) = stepped_tables(true, false);
        if paste {
            doc.copy_control_native(0, first, &[], 0).unwrap();
            doc.paste_control_native(0, 1, 1).unwrap();
        } else {
            doc.create_table_native(0, 1, 1, 2, 2).unwrap();
        }
        let saved = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
        (drawn_tables(&doc), drawn_tables(&saved))
    };
    assert_eq!(at(true), at(false));
}
