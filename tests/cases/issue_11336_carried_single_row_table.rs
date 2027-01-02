//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! carried-single-row-table 8쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/carried-single-row-table/ 참조.
//!
//! 글줄 기록이 없는 문서에서 한 행 표가 통째로 다음 쪽으로 넘어간 뒤, 다음 문단이 표의 바깥 여백
//! 아래에서 시작하는지 본다. 기대값은 같은 문서를 한글 2024로 인쇄한 쪽과 글줄 가운데다.

use rhwp::wasm_api::HwpDocument;

/// `text`로 시작하는 글줄의 쪽과 가운데. 한 글줄이 낱말마다 나뉘어 나오므로 이어서 본다.
fn drawn_at(doc: &HwpDocument, text: &str) -> (u32, f64) {
    for page in 0..doc.page_count() {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
        let mut lines: Vec<(f64, String)> = Vec::new();
        for run in layout["runs"].as_array().unwrap() {
            let y = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
            let text = run["text"].as_str().unwrap();
            match lines.iter_mut().find(|line| (line.0 - y).abs() < 0.5) {
                Some(line) => line.1.push_str(text),
                None => lines.push((y, text.to_string())),
            }
        }
        if let Some((y, _)) = lines.iter().find(|line| line.1.starts_with(text)) {
            return (page + 1, *y);
        }
    }
    panic!("{text} 없음");
}

/// 네 표 모두 「나눔」이고 한 행이다. 1번부터 3번까지는 칸이 가운데 정렬이고 차례로 아래 캡션, 위 캡션, 세로 거리 7.9mm가
/// 있다. 4번은 칸이 위 정렬이라 다른 경로로 넘어가며, 수정 전에도 한글과 같았다.
const HANCOM: [(&str, u32, f64); 10] = [
    ("1번 표 1째 행", 2, 144.7),
    ("1번 캡션", 2, 213.9),
    ("1번 표 다음 문단", 2, 231.0),
    ("2번 캡션", 4, 142.8),
    ("2번 표 1째 행", 4, 169.3),
    ("2번 표 다음 문단", 4, 231.0),
    ("3번 표 1째 행", 6, 144.7),
    ("3번 표 다음 문단", 6, 206.4),
    ("4번 표 1째 행", 8, 144.7),
    ("4번 표 다음 문단", 8, 206.4),
];

fn assert_hancom(doc: &HwpDocument, screen: &str) {
    assert_eq!(doc.page_count(), 8, "{screen}");
    for (text, page, y) in HANCOM {
        let drawn = drawn_at(doc, text);
        assert!(
            drawn.0 == page && (drawn.1 - y).abs() < 0.6,
            "{screen} {text}: 화면 {drawn:?}, 한글 {page}쪽 {y}"
        );
    }
}

fn open() -> HwpDocument {
    let path = "samples/carried-single-row-table/carried-single-row-table.hwpx";
    let bytes = std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    HwpDocument::from_bytes(&bytes).unwrap()
}

fn assert_reopened(doc: &HwpDocument, screen: &str) {
    let hwp = doc.export_hwp_with_adapter_snapshot().unwrap();
    let hwpx = doc.export_hwpx_native().unwrap();
    for (format, bytes) in [("HWP", hwp), ("HWPX", hwpx)] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_hancom(&reopened, &format!("{screen} {format}로 다시 열기"));
    }
}

#[test]
fn text_after_a_carried_single_row_table_clears_its_outer_margins() {
    let doc = open();
    assert_hancom(&doc, "처음 화면");
    assert_reopened(&doc, "처음 화면");
}

/// 앞 쪽에 글자를 넣어 다시 조판해도 같은 자리다.
#[test]
fn editing_an_earlier_paragraph_keeps_the_same_place() {
    let mut doc = open();
    doc.insert_text_native(0, 1, 0, "가").unwrap();
    assert_hancom(&doc, "편집 화면");
    assert_reopened(&doc, "편집 화면");
}
