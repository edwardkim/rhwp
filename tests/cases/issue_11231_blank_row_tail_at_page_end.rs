//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 8bf750013c 2027-01-01 19:15:22 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! table-blank-tail-at-page-end 10쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 글은 쪽 끝에 다 들어가고 빈 아랫부분만 넘치는 자리차지 표가 한글처럼 쪽 끝에서 잘리는지, 연 화면과
//! 글을 고친 화면, 다시 저장해 연 HWP·HWPX에서 본다. 기대값은 같은 파일을 한글 2024로 인쇄해 잰 표의 위·아래 테두리와
//! 「표 뒤의 글」 줄의 가운데(px, 96dpi)다.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &[u8] =
    include_bytes!("../../samples/table-blank-tail-at-page-end/table-blank-tail-at-page-end.hwp");

/// 쪽마다 표 조각의 위·아래와 「표 뒤의 글」 줄의 가운데.
type Page = (Option<(f64, f64)>, Option<f64>);

/// 한글 2024 인쇄본. 표가 시작하는 홀수 쪽의 위·아래는 다섯 표가 모두 같다.
const HANCOM: [Page; 10] = [
    (Some((796.5, 1003.0)), None),
    (None, Some(139.1)), // 8px만 넘친 빈 아랫부분은 이어지지 않는다.
    (Some((796.5, 1003.0)), None),
    (Some((136.0, 170.8)), Some(181.3)),
    (Some((796.5, 1003.0)), None),
    (Some((136.0, 197.2)), Some(208.0)),
    (Some((796.5, 1003.0)), None),
    (Some((136.0, 170.8)), Some(181.3)),
    (Some((796.5, 1003.0)), None), // 글이 없는 칸도 같다.
    (Some((136.0, 170.8)), Some(181.3)),
];

fn json(text: String) -> serde_json::Value {
    serde_json::from_str(&text).unwrap()
}

fn page(doc: &HwpDocument, index: u32) -> Page {
    let controls = json(doc.get_page_control_layout_native(index).unwrap());
    let table = controls["controls"]
        .as_array()
        .unwrap()
        .first()
        .map(|control| {
            let top = control["y"].as_f64().unwrap();
            (top, top + control["h"].as_f64().unwrap())
        });
    let layout = json(doc.get_page_text_layout_native(index).unwrap());
    let line = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains("표 뒤의"))
        .map(|run| run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0);
    (table, line)
}

fn assert_like_hancom(screen: &str, doc: &HwpDocument) {
    assert_eq!(doc.page_count(), HANCOM.len() as u32, "{screen}: 쪽 수");
    let near = |a: f64, b: f64| (a - b).abs() < 1.5;
    for (index, (table, line)) in HANCOM.iter().enumerate() {
        let actual = page(doc, index as u32);
        let table_matches = match (table, actual.0) {
            (Some(a), Some(b)) => near(a.0, b.0) && near(a.1, b.1),
            (None, None) => true,
            _ => false,
        };
        let line_matches = match (line, actual.1) {
            (Some(a), Some(b)) => near(*a, b),
            (None, None) => true,
            _ => false,
        };
        assert!(
            table_matches && line_matches,
            "{screen}, {}쪽: rhwp {actual:.1?}, 한글 {:.1?}",
            index + 1,
            (table, line)
        );
    }
}

#[test]
fn a_blank_tail_is_cut_at_the_page_end() {
    assert_like_hancom("연 화면", &HwpDocument::from_bytes(SAMPLE).unwrap());
}

/// 글을 고친 뒤에도, 그 문서를 저장해 다시 열어도 같다.
#[test]
fn the_cut_survives_editing_and_reopening() {
    let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
    doc.insert_text_native(0, 1, 0, "고친 ").unwrap();
    assert_like_hancom("글을 고친 화면", &doc);
    let hwp = doc.export_hwp_with_adapter_snapshot().unwrap();
    assert_like_hancom("HWP로 다시 열기", &HwpDocument::from_bytes(&hwp).unwrap());
    let hwpx = doc.export_hwpx_native().unwrap();
    assert_like_hancom("HWPX로 다시 열기", &HwpDocument::from_bytes(&hwpx).unwrap());
}
