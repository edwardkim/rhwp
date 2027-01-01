//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 a5589848cc 2027-01-01 19:15:48 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! spacing-after-split-table 16쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 한글 2020 원본 대조군 #9062 2쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 쪽 끝에서 나뉜 자리차지 표가 든 문단의 「문단 아래 간격」이 마지막 조각 뒤 글을 밀지 않는지, 연 화면과
//! 간격을 바꾼 화면, 다시 저장해 연 HWP·HWPX에서 본다. 기대값은 같은 파일을 한글 2024로 인쇄해 잰 「표 뒤의 글」 줄의
//! 가운데(px, 96dpi)다.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &[u8] =
    include_bytes!("../../samples/spacing-after-split-table/spacing-after-split-table.hwp");

/// 표가 끝나는 쪽과 한글 2024의 줄 위치. 차례로
/// 글 없는 문단의 아래 간격 0, 33, 133px, 글 있는 문단의 33px,
/// 뒤 문단의 위 간격만 33px, 아래·위 간격 모두 33px, 글이 세 줄인 문단의 33px, 거기에 위 간격 33px이다.
const HANCOM: [(u32, f64); 8] = [
    (1, 202.1),
    (3, 202.1),
    (5, 202.1),
    (7, 223.4),
    (9, 235.4),
    (11, 235.4),
    (13, 266.0),
    (15, 299.3),
];

/// 한글이 저장한 공개 문서에서 나뉜 표 뒤 첫 글줄. (파일, 쪽, 글, 한글 2024의 줄 위치)
///
/// 위 간격만 있는 문단 둘, 표 뒤에 host 글줄이 남은 문단, 아래·위 간격이 모두 있고 저장 줄이 표 바로 아래에 이어진
/// 문단이다. 수정 전에도 한글과 같던 자리라 아래 간격을 빼면서 다른 간격까지 빼거나 더하지 않는지 본다.
const STORED: [(&[u8], u32, &str, f64); 4] = [
    (
        include_bytes!("../../samples/docs354/theater_safety_rule_analysis.hwp"),
        5,
        "규제 대안 검토",
        779.0,
    ),
    (
        include_bytes!("../../samples/issue9062/ws-host-tac-above-offset-float.hwpx"),
        1,
        "끝.",
        1022.3,
    ),
    (
        include_bytes!("../../samples/issue8891/1480000-201900510_facility_pollution_study.hwp"),
        28,
        "제지산업은",
        323.0,
    ),
    (
        include_bytes!("../../samples/issue8759/6500000-201700118_jeju_tourism_education_plan.hwp"),
        27,
        "제주관광의 과제",
        533.5,
    ),
];

fn json(text: String) -> serde_json::Value {
    serde_json::from_str(&text).unwrap()
}

/// 글이 든 줄의 가운데(px).
fn line_center(doc: &HwpDocument, page: u32, text: &str) -> f64 {
    json(doc.get_page_text_layout_native(page).unwrap())["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains(text))
        .map(|run| run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0)
        .unwrap_or_else(|| panic!("{}쪽에 「{text}」이 없다", page + 1))
}

fn assert_like_hancom(screen: &str, doc: &HwpDocument) {
    assert_eq!(doc.page_count(), 16, "{screen}: 쪽 수");
    for (page, hancom) in HANCOM {
        let center = line_center(doc, page, "표 뒤의");
        assert!(
            (center - hancom).abs() < 1.0,
            "{screen}, {}쪽: rhwp {center:.1}, 한글 {hancom:.1}",
            page + 1
        );
    }
}

/// 첫 표가 든 문단.
fn first_table_host(doc: &HwpDocument) -> usize {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .position(|para| {
            para.controls
                .iter()
                .any(|control| matches!(control, rhwp::model::control::Control::Table(_)))
        })
        .unwrap()
}

#[test]
fn spacing_after_a_split_table_is_dropped() {
    assert_like_hancom("연 화면", &HwpDocument::from_bytes(SAMPLE).unwrap());
}

/// 간격을 새로 주어도, 그 문서를 저장해 다시 열어도 같다.
#[test]
fn spacing_set_while_editing_is_dropped_too() {
    let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
    let host = first_table_host(&doc);
    doc.apply_para_format_native(0, host, r#"{"spacingAfter":10000}"#)
        .unwrap();
    assert_like_hancom("간격을 바꾼 화면", &doc);
    let hwp = doc.export_hwp_with_adapter_snapshot().unwrap();
    assert_like_hancom("HWP로 다시 열기", &HwpDocument::from_bytes(&hwp).unwrap());
    let hwpx = doc.export_hwpx_native().unwrap();
    assert_like_hancom("HWPX로 다시 열기", &HwpDocument::from_bytes(&hwpx).unwrap());
}

/// 한글이 저장한 문서에서 다음 문단의 위 간격과 표 아래에 남은 host 글줄은 그대로다.
#[test]
fn only_the_spacing_after_is_dropped_in_stored_documents() {
    for (bytes, page, text, hancom) in STORED {
        let center = line_center(&HwpDocument::from_bytes(bytes).unwrap(), page, text);
        assert!(
            (center - hancom).abs() < 1.5,
            "「{text}」: rhwp {center:.1}, 한글 {hancom:.1}"
        );
    }
}
