//! 검사 유형: 관계형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 ae46f98796 2027-01-01 19:15:09 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! enter-before-table 1쪽 전쪽 최저 99.70/99.71%.
//! 1쪽 99.70/99.71%
//! 한글 2020 원본 대조군 #8652 10쪽 전쪽 최저 99.09/99.87%.
//! 5쪽 99.23/99.88% · 6쪽 99.55/99.97%
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 여러 줄 문단의 끝에서 Enter를 누르면 뒤의 자리차지 표·그림·도형과 글이 새로 생긴 줄만큼만
//! 내려가는지 편집 화면이 가진 줄 위치와 HWP·HWPX 저장본의 줄 위치로 본다.

use rhwp::model::document::Document;
use rhwp::parser::parse_document;
use rhwp::wasm_api::HwpDocument;

const LINE: i32 = 1600;

fn sample(path: &str) -> HwpDocument {
    let path = format!("{}/samples/{path}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 글이 있는 문단의 글머리와 첫 줄 위치.
fn tops(doc: &Document) -> Vec<(String, i32)> {
    doc.sections[0]
        .paragraphs
        .iter()
        .filter(|para| !para.text.is_empty())
        .map(|para| {
            let text = para.text.chars().filter(|c| *c >= ' ').take(7).collect();
            (text, para.line_segs[0].vertical_pos)
        })
        .collect()
}

/// 나누기 전의 끝이 아니라 한 줄로 줄어든 문단의 끝에서 재면, 뒤 개체가 사라진 줄만큼 더 내려간다.
#[test]
fn enter_after_wrapped_paragraphs_moves_following_objects_by_one_line_each() {
    let mut doc = sample("enter-before-table/enter-before-table-source.hwpx");
    let mut expected = tops(doc.document());
    let wrapped: Vec<usize> = (0..doc.document().sections[0].paragraphs.len())
        .filter(|&para| doc.document().sections[0].paragraphs[para].line_segs.len() > 1)
        .collect();
    assert_eq!(wrapped, [1, 5, 9], "여러 줄 문단");
    for (added, para) in wrapped.into_iter().enumerate() {
        let para = para + added;
        let host = doc.document().sections[0].paragraphs[para].line_segs[0].vertical_pos;
        let end = doc.get_paragraph_length_native(0, para).unwrap();
        doc.split_paragraph_native(0, para, end, None).unwrap();
        for (_, top) in expected.iter_mut().filter(|(_, top)| *top > host) {
            *top += LINE;
        }
        assert_eq!(tops(doc.document()), expected, "{}번째 Enter", added + 1);
    }
    let hwp = parse_document(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    assert_eq!(tops(&hwp), expected, "HWP 저장본");
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(tops(hwpx.document()), expected, "HWPX 저장본");
}

/// 한글이 저장한 문서에서도 표가 든 문단의 줄이 새 줄만큼만 내려간다.
#[test]
fn enter_moves_a_table_of_a_hancom_document_by_one_line() {
    let mut doc = sample("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    let end = doc.get_paragraph_length_native(0, 41).unwrap();
    doc.split_paragraph_native(0, 41, end, None).unwrap();
    let saved = parse_document(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    // 원본 42번째 문단(0부터)의 줄 위치는 24,560이고 한 줄은 1,920이다.
    assert_eq!(
        saved.sections[0].paragraphs[43].line_segs[0].vertical_pos,
        24_560 + 1_920
    );
}
