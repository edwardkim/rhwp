//! 고정형·관계형. 표 붙이기를 거절하면 글꼴과 서식의 개수 및 변경 상태를 보존한다.
//! 주석 갱신 2026-12-30T11:55:04+09:00. 직전 파일 커밋 2026-12-30T11:40:06+09:00 (d180b2e0bc878c8e33f7f966ff6fd28a1a1106db).
//! 문자·자원 또는 선택 결과를 검사하며 쪽 일치율을 판정하지 않는다. 근거는 mydocs/tech/investigations/oldest4_20261230/7944.md에 있다.
//!
//! #7944 고정형·관계형. 한컴 2022 실측의 2×2 HTML 표를 3×3 표의 A1 또는 C3에 붙인다.
//! 주석 갱신: 2026-12-25T07:54:00+09:00.
//! 근거: https://github.com/edwardkim/rhwp/issues/7944#issuecomment-7329985401
//! 첨부된 한컴 저장본 c_cont_00 및 c_over_22의 글 순서와 대상 칸 경계를 검사한다.

use rhwp::{model::control::Control, DocumentCore};

const HTML: &str = "<table><tr><td>A1굵게</td><td>B1노랑</td></tr><tr><td>A2빨강테두리</td><td>B2큰글자</td></tr></table>";

fn values(core: &DocumentCore, para: usize, ctrl: usize) -> Vec<String> {
    let Control::Table(table) = &core.document().sections[0].paragraphs[para].controls[ctrl] else {
        panic!("표가 없다");
    };
    assert_eq!((table.row_count, table.col_count), (3, 3));
    table
        .cells
        .iter()
        .map(|cell| cell.paragraphs[0].text.clone())
        .collect()
}

#[test]
fn html_cells_overwrite_only_the_rectangle_inside_the_target() {
    for start in [0, 8] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        let created: serde_json::Value = serde_json::from_str(
            &core
                .create_table_ex_native(0, 0, 0, 3, 3, true, Some(&[10000; 3]), Some(&[1500; 3]))
                .unwrap(),
        )
        .unwrap();
        let para = created["paraIdx"].as_u64().unwrap() as usize;
        let ctrl = created["controlIdx"].as_u64().unwrap() as usize;
        for index in 0..9 {
            let original = format!("t{}{}", index / 3 + 1, index % 3 + 1);
            core.insert_text_in_cell_native(0, para, ctrl, index, 0, 0, &original)
                .unwrap();
        }
        let mut expected = values(&core, para, ctrl);
        let mut inside = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        inside
            .paste_html_in_cell_native(0, para, ctrl, start, 0, 1, HTML)
            .unwrap();
        let inserted = values(&inside, para, ctrl);
        assert!(
            inserted[start].starts_with('t') && inserted[start].ends_with(&expected[start][1..])
        );
        for index in 0..9 {
            if index != start {
                assert_eq!(inserted[index], expected[index]);
            }
        }
        expected[start] = "A1굵게".into();
        if start == 0 {
            expected[1] = "B1노랑".into();
            expected[3] = "A2빨강테두리".into();
            expected[4] = "B2큰글자".into();
            core.paste_html_in_cell_native(0, para, ctrl, start, 0, 0, HTML)
                .unwrap();
        } else {
            core.paste_html_in_cell_by_path_logical_native(0, para, &[(ctrl, start, 0)], 0, HTML)
                .unwrap();
        }
        assert_eq!(values(&core, para, ctrl), expected);
        for bytes in [
            core.export_hwpx_native().unwrap(),
            core.export_hwp_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(values(&reopened, para, ctrl), expected);
        }
    }
}

// #7944. 보호된 B2나 존재하지 않는 A1 주소에서 중단되면 파서가 만든
// 글꼴·서식 참조가 저장본에 남아서는 안 된다.
#[test]
fn rejected_cell_html_preserves_document_resources() {
    let mut original = DocumentCore::new_empty();
    original.create_blank_document_native().unwrap();
    let made: serde_json::Value =
        serde_json::from_str(&original.create_table_native(0, 0, 0, 3, 3).unwrap()).unwrap();
    let p = made["paraIdx"].as_u64().unwrap() as usize;
    let c = made["controlIdx"].as_u64().unwrap() as usize;
    original
        .set_cell_properties_native(0, p, c, 4, r#"{"cellProtect":true}"#)
        .unwrap();
    let bytes = original.export_hwp_native().unwrap();
    let resources = |doc: &DocumentCore| {
        let info = &doc.document().doc_info;
        (
            info.font_faces.iter().map(Vec::len).collect::<Vec<_>>(),
            info.char_shapes.len(),
            info.para_shapes.len(),
            info.border_fills.len(),
            info.raw_stream_dirty,
            doc.document().sections[0].raw_stream.is_some(),
        )
    };
    let html = r#"<table><tr><td><span style="font-family:PasteOnly;font-size:21pt">A</span></td><td>B</td></tr><tr><td>C</td><td style="background-color:#ee5512">D</td></tr></table>"#;
    for cell in [0, 9] {
        for api in 0..3 {
            let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
            let before = resources(&doc);
            let texts = values(&doc, p, c);
            let path = [(c, cell, 0)];
            let error = match api {
                0 => doc.paste_html_in_cell_native(0, p, c, cell, 0, 0, html),
                1 => doc.paste_html_in_cell_by_path_native(0, p, &path, 0, html),
                _ => doc.paste_html_in_cell_by_path_logical_native(0, p, &path, 0, html),
            }
            .unwrap_err();
            if cell == 0 {
                assert!(error.to_string().contains("보호"), "{error}");
            }
            assert_eq!(resources(&doc), before, "api={api} cell={cell}");
            assert_eq!(values(&doc, p, c), texts);
            let reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            assert_eq!(resources(&reopened), before);
        }
    }
}
