//! 검사 유형: 고정형. 들여쓴 빈 문단에 표를 넣었을 때 다음 문단의 위 간격이 남는지 본다.
//! 주석 갱신 2026-12-31T11:00:00+09:00. 새 파일.
//! 고정한 자리는 한글 2024로 인쇄한 `pdf/table-in-indented-blank-line/table-in-indented-blank-line-2024.pdf`에서 잰
//! 값이고, 1px 안에서 맞아야 한다. 이 파일에는 저장된 줄 위치가 없어 한글이 스스로 줄을 놓았다.

use rhwp::wasm_api::HwpDocument;

const NAME: &str = "table-in-indented-blank-line/table-in-indented-blank-line.hwpx";

/// 표 아홉 개의 다음 문단이 시작하는 쪽과 위쪽 자리(px). 앞 문단의 들여쓰기와 두 문단의 위 간격만 다르다.
const AFTER_TABLE: [(u32, f64); 9] = [
    (1, 222.0), // 들여쓰기 없음
    (1, 388.9),
    (1, 535.7),
    (1, 702.6),
    (1, 829.5),
    (1, 961.8), // 내어쓰기
    (2, 283.2),
    (2, 422.1), // 왼쪽 여백만
    (2, 628.9),
];

fn open() -> HwpDocument {
    let path = format!("{}/samples/{NAME}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 표 다음 문단마다 첫 줄이 놓인 쪽과 위쪽 자리.
fn lines_after_tables(doc: &HwpDocument) -> Vec<(u32, f64)> {
    let mut found = Vec::new();
    for page in 0..doc.page_count() {
        let layout = doc.get_page_text_layout_native(page).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        for run in layout["runs"].as_array().unwrap() {
            if run["text"].as_str().unwrap().starts_with("표 다음") {
                found.push((page + 1, run["y"].as_f64().unwrap()));
            }
        }
    }
    found
}

#[track_caller]
fn assert_same_as_hancom(doc: &HwpDocument, screen: &str) {
    let found = lines_after_tables(doc);
    assert_eq!(found.len(), AFTER_TABLE.len(), "{screen}: {found:?}");
    for (index, (found, expected)) in found.iter().zip(AFTER_TABLE).enumerate() {
        assert!(
            found.0 == expected.0 && (found.1 - expected.1).abs() < 1.0,
            "{screen} {}번: {found:?}, 한글 {expected:?}",
            index + 1
        );
    }
}

/// 한글은 들여쓴 빈 줄을 표 아래에 두고, 다음 문단은 그 줄 뒤에서 자기 위 간격을 두고 시작한다. 들여쓰지 않은 빈 줄은
/// 표 옆에 서므로 다음 문단이 표 바로 아래에 붙는다. 편집한 뒤와 저장해 다시 연 뒤에도 같다.
#[test]
fn paragraph_after_an_indented_blank_line_with_a_table_keeps_its_spacing() {
    let mut doc = open();
    assert_same_as_hancom(&doc, "연 화면");
    doc.insert_text_native(0, 0, 0, "가").unwrap();
    doc.delete_text_native(0, 0, 0, 1).unwrap();
    assert_same_as_hancom(&doc, "편집 화면");
    let hwp = doc.export_hwp_with_adapter_snapshot().unwrap();
    let hwpx = doc.export_hwpx_native().unwrap();
    for (format, bytes) in [("HWP", hwp), ("HWPX", hwpx)] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_same_as_hancom(&reopened, &format!("{format}로 저장해 다시 연 화면"));
        let again = reopened.export_hwp_with_adapter_snapshot().unwrap();
        let again = HwpDocument::from_bytes(&again).unwrap();
        assert_same_as_hancom(&again, &format!("{format}에 이어 다시 저장한 화면"));
    }
}

/// 표를 넣은 바로 뒤에도 같은 자리에 놓인다.
#[test]
fn inserting_a_table_into_an_indented_blank_line_keeps_the_next_spacing() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞").unwrap();
    doc.split_paragraph_native(0, 0, 1, None).unwrap();
    doc.apply_para_format_native(0, 1, r#"{"spacingBefore":2000,"indent":2000}"#)
        .unwrap();
    doc.create_table_native(0, 1, 0, 2, 2).unwrap();
    doc.insert_text_native(0, 2, 0, "표 다음").unwrap();
    let edited = lines_after_tables(&doc);
    let reopened = doc.export_hwp_with_adapter_snapshot().unwrap();
    let reopened = lines_after_tables(&HwpDocument::from_bytes(&reopened).unwrap());
    for (screen, found) in [("편집 화면", edited), ("다시 연 화면", reopened)] {
        // 표 아래끝 218.3px, 들여쓴 빈 줄 21.3px, 위 간격 13.3px 뒤에 온다.
        assert!((found[0].1 - 256.7).abs() < 1.0, "{screen}: {found:?}");
    }
}
