//! 검사 유형: 관계형. 글자처럼 취급한 표와 다른 것이 한 줄에 있을 때 줄 높이를 본다.
//! 주석 갱신 2026-12-28T04:20:26+09:00. 직전 파일 변경 2026-12-28T02:01:03+09:00 (5b1a7b849ce53c48647ed9a46801c344af1c31a4).
//! 2026-12-28 독립 한컴 Print 대조. 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율, Native / fresh WASM 순.
//! table-line-heights 1쪽(전쪽 최저) 99.15/99.21%.
//! 원본별 수치와 인쇄본 경로는 mydocs/pr/assets/layout9-20261228/{source-pages,inputs}.tsv 참조.
//! 인쇄 대조는 저장된 실물로 수행했다. 편집 조합은 아래 동작 검사로 별도 확인한다.
//! 줄에서 가장 높은 것이 표이면 뒤 문단의 자리는 표만 있을 때와 같다. 편집 직후와 저장해 다시
//! 연 문서에서 모두 확인한다. 수정 전에는 그림·수식·각주가 있으면 표 높이가 줄에서 빠졌고,
//! 줄 기록 없이 저장되는 누름틀·책갈피 문단은 다시 열 때 뒤 문단이 표에 붙었다.

use rhwp::wasm_api::HwpDocument;

const PNG: &[u8] = include_bytes!("../../assets/logo/logo-16.png");
const TEXT: &str = "가나다라마바사아자차카타파하 거너더러머버서어저처커터퍼허";
const OBJECT: usize = 20;
const TABLE: usize = 5;
type Edit = (&'static str, fn(&mut HwpDocument));

const OBJECTS: [Edit; 7] = [
    ("그림", |doc| {
        let result = doc
            .insert_picture_native(
                0,
                1,
                OBJECT,
                &[],
                PNG,
                3000,
                1500,
                16,
                16,
                "png",
                "",
                None,
                None,
            )
            .unwrap();
        let result: serde_json::Value = serde_json::from_str(&result).unwrap();
        let index = result["controlIdx"].as_u64().unwrap() as usize;
        doc.set_picture_properties_native(0, 1, index, r#"{"treatAsChar":true}"#)
            .unwrap();
    }),
    ("도형", |doc| {
        doc.create_shape_control_native(
            0,
            1,
            OBJECT,
            3000,
            1500,
            0,
            0,
            true,
            "TopAndBottom",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
    }),
    ("수식", |doc| {
        doc.insert_equation_native(0, 1, OBJECT, "a over b", 1000, 0)
            .unwrap();
    }),
    ("각주", |doc| {
        doc.insert_footnote_native(0, 1, OBJECT).unwrap();
    }),
    ("미주", |doc| {
        doc.insert_endnote_native(0, 1, OBJECT).unwrap();
    }),
    ("책갈피", |doc| {
        doc.add_bookmark_native(0, 1, OBJECT, "표지").unwrap();
    }),
    ("누름틀 값", |doc| {
        doc.insert_click_here_field_at(0, 1, OBJECT, "안내", "", "이름", true)
            .unwrap();
        doc.set_field_value_by_name("이름", "홍길동").unwrap();
    }),
];

fn insert_table(doc: &mut HwpDocument) {
    doc.create_table_ex_native(0, 1, TABLE, 1, 1, true, Some(&[3000]), Some(&[4000]))
        .unwrap();
}

/// 개체를 넣을 문단 앞뒤로 한 문단씩 둔 문서.
fn document() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞").unwrap();
    doc.split_paragraph_native(0, 0, 1, None).unwrap();
    doc.insert_text_native(0, 1, 0, TEXT).unwrap();
    doc.split_paragraph_native(0, 1, TEXT.chars().count(), None)
        .unwrap();
    doc.insert_text_native(0, 2, 0, "뒤").unwrap();
    doc
}

/// 뒤 문단의 세로 자리(px).
fn next_top(doc: &HwpDocument) -> f64 {
    let layout = doc.get_page_text_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    let run = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"] == "뒤")
        .unwrap();
    run["y"].as_f64().unwrap()
}

fn saved(doc: &HwpDocument) -> [(&'static str, HwpDocument); 2] {
    [
        ("HWP", doc.export_hwp_native().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ]
    .map(|(name, bytes)| (name, HwpDocument::from_bytes(&bytes).unwrap()))
}

#[test]
fn a_line_is_as_tall_as_its_table_whatever_else_is_on_it() {
    let mut table_only = document();
    insert_table(&mut table_only);
    let expected = next_top(&table_only);
    for (name, insert) in OBJECTS {
        for table_first in [false, true] {
            let mut doc = document();
            if table_first {
                insert_table(&mut doc);
                insert(&mut doc);
            } else {
                insert(&mut doc);
                insert_table(&mut doc);
            }
            let context = format!("{name}, 표 먼저 {table_first}");
            let top = next_top(&doc);
            assert!(
                (top - expected).abs() < 0.1,
                "{context}: {top} / {expected}"
            );
            for (format, reopened) in saved(&doc) {
                let top = next_top(&reopened);
                assert!(
                    (top - expected).abs() < 0.1,
                    "{context} {format}: {top} / {expected}"
                );
            }
        }
    }
}

/// 표 칸의 빈 문단은 파일을 연 뒤에 줄이 생겨 표가 선언보다 커진다. 본문 줄은 커진 표를 담는다.
/// 이 문서의 글꼴은 줄 높이가 글자 크기보다 커서 선언 높이로 잰 줄은 표보다 낮다.
/// 수정 전에도 통과한다. 줄에 표 높이를 실은 뒤에도 이 경우가 유지되는지 지킨다.
#[test]
fn a_reopened_line_holds_a_table_that_grew_with_its_cell() {
    let bytes = std::fs::read("samples/issue10153/theta-probes.hwpx").unwrap();
    // 첫 문단에는 수식이 있고 둘째 문단의 글은 "P01"로 시작한다.
    let next = |doc: &HwpDocument| -> f64 {
        let layout = doc.get_page_text_layout_native(0).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        let run = layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|run| run["text"].as_str().unwrap().starts_with("P01"))
            .unwrap();
        run["y"].as_f64().unwrap()
    };
    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    doc.create_table_ex_native(0, 0, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    let expected = next(&doc);
    for (format, reopened) in saved(&doc) {
        let top = next(&reopened);
        assert!((top - expected).abs() < 0.1, "{format}: {top} / {expected}");
    }
}

/// 여러 줄 문단의 가운데 줄에 표가 있을 때 줄 기록 없이 저장된 문단을 다시 열어도 줄 자리가 같다.
#[test]
fn a_reopened_paragraph_keeps_its_rows_around_the_table() {
    let mut doc = document();
    doc.insert_text_native(0, 1, 0, &TEXT.repeat(2)).unwrap();
    doc.create_table_ex_native(0, 1, 45, 1, 1, true, Some(&[3000]), Some(&[4000]))
        .unwrap();
    doc.add_bookmark_native(0, 1, 48, "표지").unwrap();
    let rows = |doc: &HwpDocument| -> Vec<(String, f64, f64)> {
        let layout = doc.get_page_text_layout_native(0).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|run| {
                (
                    run["text"].as_str().unwrap().to_string(),
                    run["x"].as_f64().unwrap(),
                    run["y"].as_f64().unwrap(),
                )
            })
            .collect()
    };
    let expected = rows(&doc);
    assert!(expected.len() > 4);
    for (format, reopened) in saved(&doc) {
        let actual = rows(&reopened);
        assert_eq!(actual.len(), expected.len(), "{format}: {actual:?}");
        for (a, e) in actual.iter().zip(&expected) {
            assert!(
                a.0 == e.0 && (a.1 - e.1).abs() < 0.1 && (a.2 - e.2).abs() < 0.1,
                "{format}: {a:?} / {e:?}"
            );
        }
    }
}
