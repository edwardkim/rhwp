//! 검사 유형: 고정형. 여러 쪽에 걸친 표가 앞에서 편집한 내용에 밀렸을 때, 쪽 끝에 글이 들어가는 행을 한글처럼
//! 그 쪽에서 자르는지 본다. 기대값은 편집한 문서를 한글 2024로 인쇄해 잰 글줄 가운데다.
//! 주석 갱신 2027-01-01T04:25:00+09:00. 새 파일.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str = "samples/issue9060/m2-full-t2tall-para-offset-next-page.hwp";

fn open() -> HwpDocument {
    let path = format!("{}/{SAMPLE}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 편집한 문서와 그것을 HWP·HWPX로 저장해 다시 연 문서.
fn screens(doc: HwpDocument) -> [(&'static str, HwpDocument); 3] {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    [
        ("편집 화면", doc),
        ("HWP로 다시 열기", hwp),
        ("HWPX로 다시 열기", hwpx),
    ]
}

/// 그 쪽에서 `text`로 시작하는 첫 글줄의 가운데.
fn middle_of(doc: &HwpDocument, page: u32, text: &str) -> Option<f64> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page - 1).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().trim().starts_with(text))
        .map(|run| run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0)
}

fn assert_matches_hancom(doc: HwpDocument, expected: &[(&str, u32, f64)]) {
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 4, "{screen}");
        for &(text, page, hancom) in expected {
            let found = middle_of(&doc, page, text);
            assert!(
                found.is_some_and(|middle| (middle - hancom).abs() < 1.0),
                "{screen} {page}쪽 {text}: {found:?}, 한글 {hancom}"
            );
        }
    }
}

#[test]
fn row_is_cut_at_the_page_end_after_the_table_moves_down() {
    let mut doc = open();
    doc.create_table_ex_native(0, 0, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    assert_matches_hancom(
        doc,
        &[
            ("T1R0C0", 1, 194.9),
            ("T1R1C0", 1, 618.0),
            ("T1R2C0", 2, 166.5),
            ("T1R3C0", 2, 589.5),
            ("R0C0", 3, 173.2),
            ("R1C0", 3, 591.3),
            ("AFTER", 4, 139.1),
        ],
    );
}

/// 표는 제자리에 있고 뒤에만 문단을 더했으면 저장된 첫 조각대로 나뉜다.
#[test]
fn editing_after_the_table_keeps_its_stored_split() {
    let mut doc = open();
    let end = doc.get_paragraph_length_native(0, 1).unwrap();
    doc.split_paragraph_native(0, 1, end, None).unwrap();
    assert_matches_hancom(
        doc,
        &[
            ("T1R0C0", 1, 183.6),
            ("T1R1C0", 1, 606.6),
            ("T1R2C0", 2, 141.1),
            ("T1R3C0", 2, 564.1),
        ],
    );
}
