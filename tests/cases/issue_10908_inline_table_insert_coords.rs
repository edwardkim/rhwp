//! 검사 유형: 관계형. 글자처럼 취급한 표를 문단 안에 넣은 뒤 다른 글과 개체가 제자리에 있는지 본다.
//! 주석 갱신 2026-12-28T04:20:26+09:00. 직전 파일 변경 2026-12-28T02:00:57+09:00 (69fe87d883c859ae55811957676990dbf1f06d48).
//! 2026-12-28 독립 한컴 Print 대조. 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율, Native / fresh WASM 순.
//! inline-table-insert 1쪽(전쪽 최저) 100.00/100.00%.
//! 원본별 수치와 인쇄본 경로는 mydocs/pr/assets/layout9-20261228/{source-pages,inputs}.tsv 참조.
//! 인쇄 대조는 저장된 실물로 수행했다. 편집 조합은 아래 동작 검사로 별도 확인한다.
//! 기대값은 표를 넣기 전 상태다. 표를 넣어도 글자마다의 글자 모양, 개체가 붙은 글자 위치,
//! 누름틀 값은 그대로여야 한다. 편집 직후와 HWP·HWPX로 저장해 다시 연 문서에서 모두 확인한다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const TEXT: &str = "가나다라마바사아자차카타파하 가나다라마바사아자차카타파하";
const PNG: &[u8] = include_bytes!("../../assets/logo/logo-16.png");
/// 표를 넣는 자리와 그 뒤 개체의 자리.
const TABLE_AT: usize = 5;
const OBJECT_AT: usize = 20;

fn document() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, TEXT).unwrap();
    doc
}

fn insert_table(doc: &mut HwpDocument, at: usize) -> serde_json::Value {
    let result = doc
        .create_table_ex_native(0, 0, at, 1, 1, true, Some(&[5000]), Some(&[1500]))
        .unwrap();
    serde_json::from_str(&result).unwrap()
}

/// 편집한 문서와, HWP·HWPX로 저장해 다시 연 문서.
fn each_state(doc: HwpDocument) -> Vec<(&'static str, HwpDocument)> {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    vec![("편집", doc), ("HWP", hwp), ("HWPX", hwpx)]
}

fn host(doc: &HwpDocument) -> &Paragraph {
    &doc.document().sections[0].paragraphs[0]
}

/// 굵은 글자만 이어 붙인다.
fn bold_text(doc: &HwpDocument) -> String {
    let shapes = &doc.document().doc_info.char_shapes;
    host(doc)
        .text
        .chars()
        .enumerate()
        .filter(|&(index, _)| {
            let id = host(doc).char_shape_id_at(index).unwrap();
            shapes[id as usize].bold
        })
        .map(|(_, ch)| ch)
        .collect()
}

/// 문단의 표와 다른 개체를 문서 순서대로, 붙은 글자 위치와 함께 돌려준다.
fn objects(doc: &HwpDocument) -> Vec<(&'static str, usize)> {
    let para = host(doc);
    para.controls
        .iter()
        .zip(para.control_text_positions())
        .filter_map(|(control, at)| {
            let name = match control {
                Control::Table(_) => "표",
                Control::Picture(_) => "그림",
                Control::Shape(_) => "도형",
                Control::Equation(_) => "수식",
                Control::Footnote(_) => "각주",
                _ => return None,
            };
            Some((name, at))
        })
        .collect()
}

#[test]
fn later_character_formatting_stays_on_its_text() {
    let mut doc = document();
    doc.apply_char_format_native(0, 0, 6, 10, r#"{"bold":true}"#)
        .unwrap();
    assert_eq!(bold_text(&doc), "사아자차");
    for at in [2, 4, 5] {
        insert_table(&mut doc, at);
    }
    for (state, doc) in each_state(doc) {
        assert_eq!(bold_text(&doc), "사아자차", "{state}");
    }
}

#[test]
fn a_table_before_another_object_stays_before_it() {
    for name in ["그림", "도형", "수식", "각주"] {
        let mut doc = document();
        match name {
            "그림" => doc.insert_picture_native(
                0,
                0,
                OBJECT_AT,
                &[],
                PNG,
                5000,
                1500,
                16,
                16,
                "png",
                "",
                Some(9000),
                Some(30000),
            ),
            "도형" => doc.create_shape_control_native(
                0,
                0,
                OBJECT_AT,
                5000,
                1500,
                0,
                0,
                true,
                "TopAndBottom",
                "rectangle",
                false,
                false,
                &[],
            ),
            "수식" => doc.insert_equation_native(0, 0, OBJECT_AT, "a over b", 1000, 0),
            _ => doc.insert_footnote_native(0, 0, OBJECT_AT),
        }
        .unwrap();
        insert_table(&mut doc, TABLE_AT);
        for (state, doc) in each_state(doc) {
            assert_eq!(
                objects(&doc),
                [("표", TABLE_AT), (name, OBJECT_AT)],
                "{name}, {state}"
            );
        }
    }
}

#[test]
fn a_later_field_keeps_its_value() {
    let mut doc = document();
    doc.insert_click_here_field_at(0, 0, OBJECT_AT, "안내", "", "이름", true)
        .unwrap();
    doc.set_field_value_by_name("이름", "홍길동").unwrap();
    insert_table(&mut doc, TABLE_AT);
    for (state, doc) in each_state(doc) {
        let fields: serde_json::Value = serde_json::from_str(&doc.get_field_list_json()).unwrap();
        assert_eq!(fields[0]["value"], "홍길동", "{state}");
    }
}

/// 같은 자리의 표 뒤, 뒤쪽 개체 앞, 문단 끝에 넣어도 돌려주는 번호와 위치가 넣은 표를 가리킨다.
#[test]
fn the_result_points_at_the_inserted_table() {
    let mut doc = document();
    doc.insert_equation_native(0, 0, OBJECT_AT, "a over b", 1000, 0)
        .unwrap();
    let end = TEXT.chars().count();
    for at in [TABLE_AT, TABLE_AT, end] {
        let before = objects(&doc).len();
        let result = insert_table(&mut doc, at);
        let index = result["controlIdx"].as_u64().unwrap() as usize;
        let para = host(&doc);
        assert_eq!(objects(&doc).len(), before + 1);
        assert!(matches!(para.controls[index], Control::Table(_)));
        assert_eq!(para.control_text_positions()[index], at);
        assert_eq!(para.ctrl_data_records.len(), para.controls.len());
        assert_eq!(
            result["logicalOffset"].as_u64().unwrap() as usize,
            para.logical_control_positions()[index] + 1
        );
    }
    assert_eq!(
        objects(&doc),
        [
            ("표", TABLE_AT),
            ("표", TABLE_AT),
            ("수식", OBJECT_AT),
            ("표", end)
        ]
    );
}
