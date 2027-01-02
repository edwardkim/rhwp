//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-02T02:42:59+09:00. 직전 변경 38cb176866 2027-01-02 02:07:35 +0900.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! moved-split-table-opening 4쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 한글 2020 원본 대조군 #9060 4쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 여러 쪽에 걸친 표가 앞에서 편집한 내용에 밀렸을 때, 쪽 끝에 글이 들어가는 행을 한글처럼
//! 그 쪽에서 자르는지 본다. 기대값은 편집한 문서를 한글 2024로 인쇄해 잰 글줄 가운데다.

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

/// 앞 표의 끝 조각 아래에서 다음 표가 시작하거나 표만 통째로 넘어간다.
/// 뒤 문단을 저장할 때 앞 조각에 속한 줄까지 옮기면 둘째 표가 한 쪽 더 밀린다.
#[test]
fn consecutive_tables_keep_their_own_pages_across_two_saves() {
    // 둘째 표의 위 캡션은 행과 별도로 공간을 쓴다. 한 줄을 남기고 빈
    // 높이만 넘기는 경계와, 표 전체가 다음 쪽을 여는 경우를 함께 검사한다.
    for (para, enters, height) in [
        (0, 2, None),
        (1, 2, None),
        (0, 3, None),
        (1, 3, None),
        (0, 0, Some(3000)),
        (0, 0, Some(4000)),
        (0, 0, Some(5000)),
    ] {
        let mut doc = open();
        if let Some(height) = height {
            doc.create_table_ex_native(0, para, 1, 1, 1, true, Some(&[3000]), Some(&[height]))
                .unwrap();
        } else {
            for _ in 0..enters {
                doc.split_paragraph_native(0, para, 0, None).unwrap();
            }
        }
        let positions = |d: &HwpDocument| {
            assert_eq!(d.page_count(), 4);
            let mut found = Vec::new();
            for page in 0..d.page_count() {
                let layout: serde_json::Value =
                    serde_json::from_str(&d.get_page_text_layout_native(page).unwrap()).unwrap();
                for run in layout["runs"].as_array().unwrap() {
                    let text = run["text"].as_str().unwrap().trim();
                    if let Some(label) = [
                        "T1R0C0", "T1R1C0", "T1R2C0", "T1R3C0", "R0C0", "R1C0", "AFTER",
                    ]
                    .into_iter()
                    .find(|label| text.starts_with(label))
                    {
                        found.push((page + 1, label, run["y"].as_f64().unwrap()));
                    }
                }
            }
            let owners: Vec<_> = found
                .iter()
                .map(|&(page, label, _)| (page, label))
                .collect();
            assert_eq!(
                owners,
                [
                    (1, "T1R0C0"),
                    (1, "T1R1C0"),
                    (2, "T1R2C0"),
                    (2, "T1R3C0"),
                    (3, "R0C0"),
                    (3, "R1C0"),
                    (4, "AFTER")
                ]
            );
            assert!(found
                .windows(2)
                .all(|pair| pair[0].0 != pair[1].0 || pair[0].2 < pair[1].2));
            found
        };
        let expected = positions(&doc);
        for format in ["Studio", "HWP", "HWPX"] {
            let mut current = &doc;
            let mut opened;
            for round in 1..=2 {
                let bytes = match format {
                    "Studio" => current.export_hwp_with_adapter_snapshot(),
                    "HWP" => current.export_hwp_native(),
                    _ => current.export_hwpx_native(),
                }
                .unwrap();
                opened = HwpDocument::from_bytes(&bytes).unwrap();
                for (actual, original) in positions(&opened).iter().zip(&expected) {
                    assert!(
                        (actual.2 - original.2).abs() < 1.0,
                        "{format} {round}회, {para} {enters} {height:?}: {actual:?} / {original:?}"
                    );
                }
                current = &opened;
            }
        }
    }
}
