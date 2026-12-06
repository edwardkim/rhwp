//! 관계형: 쪽 감추기 표식을 넣고 뺀 문단에서 컨트롤의 글자 위치와 글을 편집 직후와 저장 뒤에 비교한다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9944: 새 쪽 감추기 표식은 문단 맨 앞(글자 위치 0)에 놓인다.
//!
//! `set_page_hide_native`는 새 표식을 컨트롤 0번에 넣으면서 그 8유닛 자리를 잡지 않았다.
//! 그래서 표식이 첫 글 덩어리 끝에서 읽혔고, 구역 첫 문단에서는 구역·단 정의보다 앞에 놓여
//! 정의가 글 뒤로 밀렸다. 표식을 모두 끌 때도 자리를 거두지 않았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 구역 첫 문단 "가나다라"와 둘째 문단 "마바사아".
fn two_paragraphs() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라마바사아").unwrap();
    doc.split_paragraph_native(0, 0, 4, None).unwrap();
    doc
}

/// 문단마다 (글, [(컨트롤, 글자 위치)], 감추기 상태).
type Layout = Vec<(String, Vec<(&'static str, usize)>, Value)>;

fn layout(doc: &HwpDocument) -> Layout {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .map(|(index, para)| {
            let controls = para
                .controls
                .iter()
                .zip(para.control_text_positions())
                .map(|(control, at)| {
                    let kind = match control {
                        Control::SectionDef(_) => "구역 정의",
                        Control::ColumnDef(_) => "단 정의",
                        Control::PageHide(_) => "감추기",
                        _ => "기타",
                    };
                    (kind, at)
                })
                .collect();
            let hide: Value =
                serde_json::from_str(&doc.get_page_hide_native(0, index).unwrap()).unwrap();
            (para.text.clone(), controls, hide)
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

fn assert_everywhere(doc: &HwpDocument, expected: &Layout) {
    assert_eq!(&layout(doc), expected, "편집 직후");
    for (name, reopened) in saved_twice(doc) {
        assert_eq!(&layout(&reopened), expected, "{name} 저장 뒤");
    }
}

fn hide_state(on: &[&str]) -> Value {
    let mut state = serde_json::json!({
        "ok": true,
        "exists": true,
        "hideHeader": false,
        "hideFooter": false,
        "hideMasterPage": false,
        "hideBorder": false,
        "hideFill": false,
        "hidePageNum": false,
    });
    for key in on {
        state[*key] = Value::Bool(true);
    }
    state
}

#[test]
fn a_new_page_hide_marker_sits_at_the_paragraph_start() {
    let mut doc = two_paragraphs();
    doc.set_page_hide_native(0, 0, true, false, false, false, false, true)
        .unwrap();
    doc.set_page_hide_native(0, 1, true, true, true, true, true, true)
        .unwrap();
    let all = [
        "hideHeader",
        "hideFooter",
        "hideMasterPage",
        "hideBorder",
        "hideFill",
        "hidePageNum",
    ];
    let expected = vec![
        (
            "가나다라".to_string(),
            vec![("구역 정의", 0), ("단 정의", 0), ("감추기", 0)],
            hide_state(&["hideHeader", "hidePageNum"]),
        ),
        (
            "마바사아".to_string(),
            vec![("감추기", 0)],
            hide_state(&all),
        ),
    ];
    assert_everywhere(&doc, &expected);
}

#[test]
fn turning_every_page_hide_off_restores_the_paragraphs() {
    let mut doc = two_paragraphs();
    let before = layout(&doc);
    let offsets_before: Vec<Vec<u32>> = doc.document().sections[0]
        .paragraphs
        .iter()
        .map(|para| para.char_offsets.clone())
        .collect();
    for para in 0..2 {
        doc.set_page_hide_native(0, para, true, false, false, false, false, false)
            .unwrap();
        doc.set_page_hide_native(0, para, false, false, false, false, false, false)
            .unwrap();
    }
    let offsets_after: Vec<Vec<u32>> = doc.document().sections[0]
        .paragraphs
        .iter()
        .map(|para| para.char_offsets.clone())
        .collect();
    assert_eq!(offsets_after, offsets_before, "글자 자리가 처음과 같다");
    assert_everywhere(&doc, &before);
}

/// 쪽마다 감추기를 지닌 문단 번호.
fn hide_paragraphs_by_page(doc: &HwpDocument) -> Vec<Vec<u64>> {
    (0..doc.page_count())
        .map(|page| {
            let hides: Value =
                serde_json::from_str(&doc.get_page_hides_on_page_native(page).unwrap()).unwrap();
            hides["hides"]
                .as_array()
                .unwrap()
                .iter()
                .map(|hide| hide["para"].as_u64().unwrap())
                .collect()
        })
        .collect()
}

#[test]
fn a_new_marker_hides_the_page_where_its_paragraph_starts() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "첫 문단").unwrap();
    doc.split_paragraph_native(0, 0, 4, None).unwrap();
    doc.insert_text_native(0, 1, 0, &"가나다라마바사아자차".repeat(300))
        .unwrap();
    assert!(doc.page_count() >= 2, "둘째 문단이 다음 쪽으로 이어진다");
    doc.set_page_hide_native(0, 1, true, false, false, false, false, false)
        .unwrap();
    let mut expected = vec![Vec::new(); doc.page_count() as usize];
    expected[0] = vec![1];
    assert_eq!(hide_paragraphs_by_page(&doc), expected, "편집 직후");
    for (name, reopened) in saved_twice(&doc) {
        assert_eq!(
            hide_paragraphs_by_page(&reopened),
            expected,
            "{name} 저장 뒤"
        );
    }
}
