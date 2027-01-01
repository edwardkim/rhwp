//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-02T02:42:59+09:00. 직전 변경 38cb176866 2027-01-02 02:07:35 +0900.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! float-host-spacing 3쪽 전쪽 최저 98.10/98.94%.
//! 1쪽 99.29/99.46% · 2쪽 98.10/98.94% · 3쪽 99.33/99.20%
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 문단 위 간격이 있는 글 아래에 자리차지 표가 달린 문서를 열거나 저장해 다시 열었을 때, 그
//! 글과 표 아래 글이 한글과 같은 자리에 놓이는지 본다. 기대값은 같은 파일을 한글 2024로 인쇄해 잰 글줄 가운데다.

use rhwp::wasm_api::HwpDocument;

const APPROVAL: &str = "float-host-spacing/float-host-spacing.hwpx";
/// 편집하지 않은 문서의 추진기간·제출양식·추진대상·제출기한 줄 가운데.
const OPENED: [f64; 4] = [384.6, 425.2, 661.1, 845.7];

fn open(sample: &str) -> HwpDocument {
    let path = format!("{}/samples/{sample}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 지금 화면과 HWP·HWPX로 저장해 다시 연 화면.
fn screens(doc: HwpDocument) -> [(&'static str, HwpDocument); 3] {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    [
        ("지금 화면", doc),
        ("HWP로 다시 열기", hwp),
        ("HWPX로 다시 열기", hwpx),
    ]
}

/// 쪽(0부터)에 그려진 글과 줄 가운데.
fn runs_on(doc: &HwpDocument, page: u32) -> Vec<(String, f64)> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let middle = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
            (run["text"].as_str().unwrap().trim().to_owned(), middle)
        })
        .filter(|(text, _)| !text.is_empty())
        .collect()
}

/// 표를 단 글(추진기간)과 그 아래 글이 모두 한글과 같은 자리에 있는지 본다.
fn assert_approval_matches_hancom(doc: HwpDocument, hancom: [f64; 4]) {
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 3, "{screen}");
        let runs = runs_on(&doc, 0);
        for (text, expected) in ["추진기간", "제출양식", "추진대상", "제출기한"]
            .into_iter()
            .zip(hancom)
        {
            let found = runs
                .iter()
                .find(|(run, _)| run.starts_with(text))
                .map(|&(_, middle)| middle);
            assert!(
                found.is_some_and(|middle| (middle - expected).abs() < 1.5),
                "{screen} {text}: {found:?}, 한글 {expected}"
            );
        }
    }
}

/// 자리차지 표는 첫 글줄 아래에 놓이므로 글 위 간격을 없애지 않는다.
#[test]
fn text_above_its_floating_table_keeps_the_spacing_before() {
    assert_approval_matches_hancom(open(APPROVAL), OPENED);
}

/// 같은 문단에 책갈피가 있어도 글과 표의 자리는 같다.
#[test]
fn bookmark_beside_the_floating_table_does_not_change_the_spacing() {
    let mut doc = open(APPROVAL);
    doc.add_bookmark_native(0, 7, 1, "점검표지").unwrap();
    assert_approval_matches_hancom(doc, OPENED);
}

/// 표를 단 글 바로 앞에 빈 문단을 더해도 표 자리는 글 위 간격 앞에서 잰다.
#[test]
fn blank_line_typed_before_the_host_keeps_the_table_position() {
    let mut doc = open(APPROVAL);
    let end = doc.get_paragraph_length_native(0, 6).unwrap();
    doc.split_paragraph_native(0, 6, end, None).unwrap();
    assert_approval_matches_hancom(doc, [421.2, 461.8, 697.7, 882.3]);
}

/// 표를 단 글이 쪽을 새로 열어도, 저장해 다시 연 화면은 표 자리를 글 위 간격 앞에서 잰다.
#[test]
fn host_that_opens_a_page_reopens_with_the_table_in_place() {
    let mut doc = open(APPROVAL);
    for _ in 0..18 {
        let end = doc.get_paragraph_length_native(0, 6).unwrap();
        doc.split_paragraph_native(0, 6, end, None).unwrap();
    }
    let [_, hwp, hwpx] = screens(doc);
    for (screen, doc) in [hwp, hwpx] {
        assert_eq!(doc.page_count(), 3, "{screen}");
        let runs = runs_on(&doc, 1);
        for (text, expected) in [
            ("추진기간", 113.7),
            ("추진대상", 390.1),
            ("제출기한", 574.7),
        ] {
            let found = runs
                .iter()
                .find(|(run, _)| run.starts_with(text))
                .map(|&(_, middle)| middle);
            assert!(
                found.is_some_and(|middle| (middle - expected).abs() < 1.5),
                "{screen} {text}: {found:?}, 한글 {expected}"
            );
        }
    }
}

/// 표를 단 글줄이 편집으로 높아져도 저장해 다시 열면 뒤 글이 편집 화면과 같은 자리에 있다.
#[test]
fn text_below_the_table_reopens_where_it_was_edited() {
    for sample in [
        "issue5584/float_host_title_above_table.hwpx",
        "issue5584/3232693_employment_support_criteria.hwpx",
    ] {
        let mut doc = open(sample);
        doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
        let [(_, edited), hwp, hwpx] = screens(doc);
        for (screen, reopened) in [hwp, hwpx] {
            assert_eq!(
                reopened.page_count(),
                edited.page_count(),
                "{sample} {screen}"
            );
            for page in 0..edited.page_count() {
                let (before, after) = (runs_on(&edited, page), runs_on(&reopened, page));
                let moved = before.iter().zip(&after).find(|(before, after)| {
                    before.0 != after.0 || (before.1 - after.1).abs() > 0.2
                });
                assert!(
                    before.len() == after.len() && moved.is_none(),
                    "{sample} {screen} {}쪽: {moved:?}",
                    page + 1
                );
            }
        }
    }
}

/// 쪽 아래로 밀린 자리차지 표는 첫 행이 들어갈 자리가 있으면 통째로 넘어가지 않고 그 행을 앞 쪽에 남긴다.
#[test]
fn table_pushed_to_the_page_end_leaves_its_first_row_above() {
    let mut doc = open(APPROVAL);
    // 독립 인쇄본과 짝인 발췌본은 원본의 4쪽부터 시작한다.
    // 표 앞에 본문의 한 줄을 더해도 표 머리글이 전부 다음 쪽으로 밀리지 않는다.
    let end = doc.get_paragraph_length_native(0, 6).unwrap();
    doc.split_paragraph_native(0, 6, end, None).unwrap();
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 3, "{screen}");
        let lines = runs_on(&doc, 0);
        let find = |text: &str| {
            lines
                .iter()
                .find(|(run, _)| run.contains(text))
                .unwrap_or_else(|| panic!("{screen} 첫 쪽에서 {text} 누락"))
                .1
        };
        assert!(find("제출기한") < find("교육 이수여부"), "{screen}");
        assert_eq!(
            (0..doc.page_count())
                .flat_map(|page| runs_on(&doc, page))
                .filter(|(run, _)| run == "교육 이수여부")
                .count(),
            1,
            "{screen}"
        );
    }
}
