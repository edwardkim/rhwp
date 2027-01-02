//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 1ea11e5b06 2027-01-01 19:16:15 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! page-break-after-carried-picture 7쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 같다.
//! 한글 2020 원본 대조군 #10404 7쪽 전쪽 최저 95.44/99.99%.
//! 3쪽 99.81/100.00% · 4쪽 99.85/100.00% · 5쪽 99.75/100.00% · 6쪽 100.00/100.00% · 7쪽 100.00/100.00%
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 쪽 끝에 들어가지 않아 다음 쪽으로 넘어간 자리차지 그림·글상자·사각형 뒤에 쪽 나눔 문단이
//! 오는 배치를 본다. 기대값은 같은 문서를 저장해 한글 2024로 인쇄한 쪽수와 글줄 가운데다.

use rhwp::wasm_api::HwpDocument;

fn reopen(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).unwrap()
}

fn read(path: &str) -> HwpDocument {
    reopen(&std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap())
}

/// `prefix`로 시작하는 글줄의 쪽과 가운데.
fn lines(doc: &HwpDocument, prefix: &str) -> Vec<(u32, f64)> {
    let mut found = Vec::new();
    for page in 0..doc.page_count() {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
        // 한 글줄이 글꼴마다 나뉘어 나온다.
        let mut drawn: Vec<(f64, String)> = Vec::new();
        for run in layout["runs"].as_array().unwrap() {
            let y = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
            let text = run["text"].as_str().unwrap();
            match drawn.iter_mut().find(|line| (line.0 - y).abs() < 0.5) {
                Some(line) => line.1.push_str(text),
                None => drawn.push((y, text.to_string())),
            }
        }
        drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (y, text) in drawn {
            if text.trim_start().starts_with(prefix) {
                found.push((page + 1, y));
            }
        }
    }
    found
}

fn assert_lines(doc: &mut HwpDocument, prefix: &str, pages: u32, hancom: &[(u32, f64)]) {
    let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let hwpx = reopen(&doc.export_hwpx_native().unwrap());
    for (screen, doc) in [
        ("처음 화면", &*doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        assert_eq!(doc.page_count(), pages, "{screen}");
        let drawn = lines(doc, prefix);
        assert_eq!(drawn.len(), hancom.len(), "{screen}: {drawn:?}");
        for (drawn, hancom) in drawn.iter().zip(hancom) {
            assert!(
                drawn.0 == hancom.0 && (drawn.1 - hancom.1).abs() < 1.6,
                "{screen}: 화면 {drawn:?}, 한글 {hancom:?}"
            );
        }
    }
}

/// 넘어간 그림은 그 쪽에 혼자 놓이고, 쪽 나눔 문단은 그다음 쪽 맨 위에서 시작한다.
#[test]
fn page_break_after_a_carried_picture_starts_on_the_following_page() {
    let mut doc = read("samples/issue10404/donghae-report-p17-22.hwp");
    doc.insert_page_break_native(0, 29, 0).unwrap();
    assert_lines(
        &mut doc,
        "<그림 ",
        8,
        &[(3, 816.0), (4, 774.0), (5, 837.0), (7, 101.0), (8, 101.0)],
    );
}

/// 그림, 글상자, 사각형이 차례로 쪽 끝에서 넘어간다. 셋 모두 같은 규칙을 따른다.
#[test]
fn page_break_after_each_kind_of_carried_object_starts_on_the_following_page() {
    assert_lines(
        &mut read("samples/page-break-after-carried-picture/page-break-after-carried-picture.hwp"),
        "쪽 나눔",
        7,
        &[(3, 139.0), (5, 139.0), (7, 139.0)],
    );
}
