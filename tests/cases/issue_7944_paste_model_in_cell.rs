//! [#7944] 한글 클립보드의 문서모델을 표 셀 안에 서식째 붙인다.
//!
//! 분류: 관계형(붙인 뒤 문단·글자 모양·정렬·커서 자리). 갱신: 2026-12-27.
//!
//! 입력 JSON 은 한/글 2022(12.0.0.535)에서 복사한 클립보드의 `[data-hwpjson]` 그대로다.
//! 기대값은 같은 내용을 한/글 2022에서 `앞|뒤` 가 든 셀의 `|` 자리에 붙이고 저장한 문서에서
//! 읽었다. 본문 표의 셀과 표 안의 표의 셀에서 결과가 같았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::style::Alignment;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

const TWO_PARAGRAPHS: &str = include_str!("../fixtures/issue_7944/two-paragraphs.json");
const TRAILING_BREAK: &str = include_str!("../fixtures/issue_7944/trailing-break.json");
const TEXT_AND_TABLES: &str = include_str!("../fixtures/issue_7944/text-and-tables.json");
const TABLE_ONLY: &str = include_str!("../fixtures/issue_7944/table-only.json");

fn table_of(controls: &[Control], index: usize) -> &Table {
    match &controls[index] {
        Control::Table(table) => table,
        _ => panic!("컨트롤 {index} 는 표여야 한다"),
    }
}

/// 본문 2×2 표와 그 첫 셀 안의 2×2 표를 만들고, 본문 표 마지막 셀과 안쪽 표 마지막 셀에
/// `앞뒤` 를 넣는다. (문서, 본문 표 셀 경로, 안쪽 표 셀 경로)
fn document() -> (HwpDocument, [Path; 2]) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().expect("빈 문서");
    doc.create_table_ex_native(0, 0, 0, 2, 2, true, None, None)
        .expect("본문 표");
    let outer = doc.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(_)))
        .expect("본문 표 컨트롤");
    doc.create_table_in_cell_by_path_native(0, 0, &[(outer, 0, 0)], 0, 2, 2, None, None, true)
        .expect("셀 안 표");
    let paths = [vec![(outer, 3, 0)], vec![(outer, 0, 0), (0, 3, 0)]];
    for path in &paths {
        doc.insert_text_in_cell_by_path(0, 0, path, 0, "앞뒤")
            .expect("셀 글");
    }
    (doc, paths)
}

fn cell<'a>(doc: &'a HwpDocument, path: &Path) -> &'a [Paragraph] {
    let mut paragraphs = &doc.document().sections[0].paragraphs[..];
    let mut para = 0;
    for &(control, cell, next) in path {
        paragraphs = &table_of(&paragraphs[para].controls, control).cells[cell].paragraphs;
        para = next;
    }
    paragraphs
}

/// 글자마다 (글자 크기, 굵게)를 묶어 `글자들:크기[굵게]` 로 적는다.
fn styled(doc: &HwpDocument, para: &Paragraph) -> Vec<String> {
    let shapes = &doc.document().doc_info.char_shapes;
    let mut runs: Vec<(String, String)> = Vec::new();
    for (index, ch) in para.text.chars().enumerate() {
        let shape = &shapes[para.char_shape_id_at(index).expect("글자 모양") as usize];
        let style = format!(
            "{}{}",
            shape.base_size,
            if shape.bold { "굵게" } else { "" }
        );
        match runs.last_mut() {
            Some((text, last)) if *last == style => text.push(ch),
            _ => runs.push((ch.to_string(), style)),
        }
    }
    runs.into_iter()
        .map(|(text, style)| format!("{text}:{style}"))
        .collect()
}

fn alignment(doc: &HwpDocument, para: &Paragraph) -> Alignment {
    doc.document().doc_info.para_shapes[para.para_shape_id as usize].alignment
}

fn paste(doc: &mut HwpDocument, path: &Path, json: &str) -> Value {
    serde_json::from_str(
        &doc.paste_hwp_json_in_cell_by_path_native(0, 0, path, 1, json)
            .expect("붙이기"),
    )
    .expect("결과 JSON")
}

fn assert_caret(result: &Value, para: u64, offset: u64) {
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(result["cellParaIdx"].as_u64(), Some(para), "{result}");
    assert_eq!(result["charOffset"].as_u64(), Some(offset), "{result}");
}

#[test]
fn styled_paragraphs_keep_their_format_in_body_and_nested_cells() {
    for target in 0..2 {
        let (mut doc, paths) = document();
        let result = paste(&mut doc, &paths[target], TWO_PARAGRAPHS);
        assert_caret(&result, 1, 3);
        let paras = cell(&doc, &paths[target]);
        assert_eq!(paras.len(), 2);
        assert_eq!(
            styled(&doc, &paras[0]),
            ["앞가:1000", "나다:1500굵게", "라:1000"]
        );
        assert_eq!(styled(&doc, &paras[1]), ["둘째줄뒤:1000"]);
        // 첫 문단은 셀의 정렬을, 마지막 문단은 붙인 글의 정렬을 따른다.
        assert_eq!(alignment(&doc, &paras[0]), Alignment::Justify);
        assert_eq!(alignment(&doc, &paras[1]), Alignment::Right);
        // 다른 셀과 본문은 그대로다.
        assert_eq!(cell(&doc, &paths[1 - target])[0].text, "앞뒤");
        assert_eq!(doc.document().sections[0].paragraphs.len(), 1);
    }
}

#[test]
fn trailing_paragraph_break_splits_the_cell_paragraph() {
    for target in 0..2 {
        let (mut doc, paths) = document();
        let result = paste(&mut doc, &paths[target], TRAILING_BREAK);
        assert_caret(&result, 1, 0);
        let texts: Vec<_> = cell(&doc, &paths[target])
            .iter()
            .map(|para| para.text.clone())
            .collect();
        assert_eq!(texts, ["앞가나다라", "뒤"]);
    }
}

#[test]
fn text_and_tables_land_in_the_same_cell_and_survive_saving() {
    for target in 0..2 {
        let (mut doc, paths) = document();
        let result = paste(&mut doc, &paths[target], TEXT_AND_TABLES);
        assert_caret(&result, 4, 0);
        let check = |doc: &HwpDocument| {
            let paras = cell(doc, &paths[target]);
            let texts: Vec<_> = paras.iter().map(|para| para.text.as_str()).collect();
            assert_eq!(texts, ["앞원본 표", "", "대상 표", "", "뒤"]);
            let sizes: Vec<_> = [1, 3]
                .map(|index| table_of(&paras[index].controls, 0))
                .iter()
                .map(|table| (table.row_count, table.col_count))
                .collect();
            assert_eq!(sizes, [(2, 2), (3, 3)]);
            let first = table_of(&paras[1].controls, 0);
            assert_eq!(
                styled(doc, &first.cells[0].paragraphs[0]),
                ["A1굵게:1000굵게"]
            );
            assert_eq!(
                styled(doc, &first.cells[3].paragraphs[0]),
                ["B2큰글자:1500"]
            );
        };
        check(&doc);
        for bytes in [
            doc.export_hwp_native().expect("HWP 저장"),
            doc.export_hwpx_native().expect("HWPX 저장"),
        ] {
            check(&HwpDocument::from_bytes(&bytes).expect("다시 열기"));
        }
    }
}

#[test]
fn table_only_model_is_refused_without_touching_the_document() {
    let (mut doc, paths) = document();
    let before = doc.document().doc_info.char_shapes.len();
    let result = paste(&mut doc, &paths[0], TABLE_ONLY);
    assert_eq!(result["ok"], false, "{result}");
    assert_eq!(result["error"], "table only");
    assert_eq!(cell(&doc, &paths[0])[0].text, "앞뒤");
    assert_eq!(doc.document().doc_info.char_shapes.len(), before);
}

#[test]
fn missing_cell_is_an_error_and_leaves_the_document_alone() {
    let (mut doc, paths) = document();
    let before = doc.document().doc_info.char_shapes.len();
    let mut missing = paths[0].clone();
    missing[0].2 = 9;
    assert!(doc
        .paste_hwp_json_in_cell_by_path_native(0, 0, &missing, 0, TWO_PARAGRAPHS)
        .is_err());
    assert_eq!(doc.document().doc_info.char_shapes.len(), before);
}

#[test]
fn invalid_logical_caret_does_not_import_foreign_formats() {
    for target in 0..2 {
        let (mut doc, paths) = document();
        let path = &paths[target];
        let info = &doc.document().doc_info;
        let before = (
            info.char_shapes.len(),
            info.para_shapes.len(),
            info.raw_stream_dirty,
        );

        // '앞뒤'의 끝은 2다. 범위 밖을 거절하면서 문서 서식도 바꾸지 않아야 한다.
        assert!(doc
            .paste_hwp_json_in_cell_by_path_native(0, 0, path, 3, TWO_PARAGRAPHS)
            .is_err());
        let info = &doc.document().doc_info;
        assert_eq!(
            (
                info.char_shapes.len(),
                info.para_shapes.len(),
                info.raw_stream_dirty
            ),
            before
        );
        assert_eq!(cell(&doc, path).len(), 1);
        assert_eq!(cell(&doc, path)[0].text, "앞뒤");
    }
}
