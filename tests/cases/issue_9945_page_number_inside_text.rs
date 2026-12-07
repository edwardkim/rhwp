//! 관계형: 글 가운데에 넣은 쪽 번호의 글자 위치, 문단 글, 뒤 하이퍼링크 범위를 편집 직후와 저장 뒤에 비교한다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9945: 글 가운데에 넣은 쪽 번호는 넣은 자리에 남는다.
//!
//! `insert_auto_number_at_cursor`는 자리표 공백 한 글자를 넣고 번호 컨트롤 몫 일곱 유닛을
//! `char_count`에만 더했다. 파일에서 읽은 번호는 자리표 다음 글자가 8유닛 뒤에서 시작하는데,
//! 넣은 번호는 1유닛 뒤라 번호가 문단 끝에서 읽혔다. 다시 열면 공백이 하나 늘고, 뒤 하이퍼링크의
//! 범위가 사라졌다. 문단 끝에 넣는 번호는 지금도 맞다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;

/// 문단마다 (글, 쪽 번호 글자 위치, 하이퍼링크 (시작, 끝, 글)).
type Layout = Vec<(String, Vec<usize>, Vec<(usize, usize, String)>)>;

fn layout(doc: &HwpDocument) -> Layout {
    let paragraphs = &doc.document().sections[0].paragraphs;
    paragraphs
        .iter()
        .enumerate()
        .map(|(index, para)| {
            let numbers = para
                .controls
                .iter()
                .zip(para.control_text_positions())
                .filter(|(control, _)| matches!(control, Control::AutoNumber(_)))
                .map(|(_, at)| at)
                .collect();
            let links = doc
                .hyperlinks_native(&HyperlinkTarget::body(0, index))
                .unwrap()
                .into_iter()
                .map(|link| (link.start, link.end, link.text))
                .collect();
            (para.text.clone(), numbers, links)
        })
        .collect()
}

/// 세 저장 경로(`export_hwp`, `export_hwp_native`, `export_hwpx_native`)로 두 번씩 저장해
/// 다시 연 문서.
fn saved_twice(doc: &HwpDocument) -> Vec<(String, HwpDocument)> {
    type Save = fn(&HwpDocument) -> Vec<u8>;
    let paths: [(&str, Save); 3] = [
        ("export_hwp", |d| d.export_hwp().unwrap()),
        ("export_hwp_native", |d| d.export_hwp_native().unwrap()),
        ("export_hwpx_native", |d| d.export_hwpx_native().unwrap()),
    ];
    let mut out = Vec::new();
    for (name, save) in paths {
        let once = HwpDocument::from_bytes(&save(doc)).unwrap();
        let twice = HwpDocument::from_bytes(&save(&once)).unwrap();
        out.push((format!("{name} 1회"), once));
        out.push((format!("{name} 2회"), twice));
    }
    out
}

#[test]
fn a_page_number_inside_the_text_stays_where_it_was_put() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라마바사아").unwrap();
    doc.split_paragraph_native(0, 0, 4, None).unwrap();
    doc.insert_hyperlink_native(&HyperlinkTarget::body(0, 1), 3, 4, "https://example.com")
        .unwrap();
    // 스트림 위치: 구역 첫 문단은 구역·단 정의 16유닛 뒤, 둘째 문단은 글 그대로다.
    doc.insert_auto_number_at_cursor(0, 0, 16 + 2, "page")
        .unwrap();
    doc.insert_auto_number_at_cursor(0, 1, 2, "page").unwrap();

    let expected: Layout = vec![
        ("가나 다라".to_string(), vec![2], vec![]),
        (
            "마바 사아".to_string(),
            vec![2],
            vec![(4, 5, "아".to_string())],
        ),
    ];
    assert_eq!(layout(&doc), expected, "편집 직후");
    for (name, reopened) in saved_twice(&doc) {
        assert_eq!(layout(&reopened), expected, "{name} 저장 뒤");
    }
}

#[test]
fn a_page_number_inside_the_text_takes_the_same_stream_as_a_read_one() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라").unwrap();
    doc.insert_auto_number_at_cursor(0, 0, 16 + 2, "page")
        .unwrap();
    let edited = doc.document().sections[0].paragraphs[0].clone();
    for (name, reopened) in saved_twice(&doc) {
        let read = &reopened.document().sections[0].paragraphs[0];
        assert_eq!(
            (&edited.text, &edited.char_offsets, edited.char_count),
            (&read.text, &read.char_offsets, read.char_count),
            "{name}: 넣은 번호와 읽은 번호의 글자 자리가 같다"
        );
    }
}
