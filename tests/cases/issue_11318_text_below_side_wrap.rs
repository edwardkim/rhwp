//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! text-below-side-wrap 4쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/text-below-side-wrap/ 참조.
//!
//! 빈 문단의 어울림 표 아래 글이 표의 바깥 상자 바로 아래에서 시작하는지, 그 사이의 빈 문단이 제 한 줄을
//! 차지하는지를 편집 화면과 저장한 뒤 다시 연 HWP·HWPX에서 본다. 기대값은 같은 문서를 한글 2024로 인쇄해 잰 글줄
//! 가운데(px, 96dpi)다.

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
        if let Some((y, _)) = lines.iter().find(|line| line.1.trim().starts_with(text)) {
            return (page + 1, *y);
        }
    }
    panic!("{text} 없음");
}

/// 편집 화면과 저장한 뒤 다시 연 두 화면을 함께 본다.
fn assert_lines(doc: &HwpDocument, pages: u32, hancom: &[(&str, u32, f64)]) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("편집 화면", doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        assert_eq!(doc.page_count(), pages, "{screen} 쪽수");
        for &(text, page, y) in hancom {
            let drawn = drawn_at(doc, text);
            assert!(
                drawn.0 == page && (drawn.1 - y).abs() < 1.0,
                "{screen} {text}: 화면 {drawn:?}, 한글 {page}쪽 {y}"
            );
        }
    }
}

/// 빈 문단의 어울림 표, 빈 문단 `blanks`개, 글 두 문단.
fn document(rows: u16, width: u32, blanks: usize) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞 글").unwrap();
    for para in 0..3 + blanks {
        let at = if para == 0 { 3 } else { 0 };
        doc.split_paragraph_native(0, para, at, None).unwrap();
    }
    let heights = vec![1000; usize::from(rows)];
    let result = doc
        .create_table_ex_native(0, 1, 0, rows, 1, false, Some(&[width]), Some(&heights))
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    let table = result["controlIdx"].as_u64().unwrap() as usize;
    let props = serde_json::json!({
        "textWrap": "Square", "vertRelTo": "Para", "horzRelTo": "Column", "treatAsChar": false,
    });
    doc.set_table_properties_native(0, 1, table, &props.to_string())
        .unwrap();
    doc.insert_text_native(0, 2 + blanks, 0, "뒤 글").unwrap();
    doc.insert_text_native(0, 3 + blanks, 0, "끝 글").unwrap();
    doc
}

/// 표에 가린 빈 줄의 줄 간격(8px)은 표 아래에 남지 않는다.
#[test]
fn text_starts_at_the_outer_bottom_of_a_full_width_side_wrapped_table() {
    for (rows, text, last) in [(1, 185.0, 206.4), (2, 202.1, 223.4), (3, 219.2, 240.5)] {
        assert_lines(
            &document(rows, 42520, 0),
            1,
            &[("앞 글", 1, 139.1), ("뒤 글", 1, text), ("끝 글", 1, last)],
        );
    }
}

/// 단을 꽉 채운 표에는 옆자리가 없으므로 표 다음 빈 문단은 표 아래에서 한 줄을 차지한다.
#[test]
fn a_blank_paragraph_below_a_full_width_side_wrapped_table_keeps_its_line() {
    assert_lines(
        &document(3, 42520, 1),
        1,
        &[("뒤 글", 1, 240.5), ("끝 글", 1, 261.9)],
    );
}

/// 좁은 표 뒤의 글과 빈 문단은 표 높이만큼 내려가지 않는다. 글줄의 세로 자리만 본다.
#[test]
fn a_narrow_side_wrapped_table_does_not_push_the_following_text_down() {
    assert_lines(
        &document(3, 20000, 0),
        1,
        &[("뒤 글", 1, 181.8), ("끝 글", 1, 203.1)],
    );
    assert_lines(
        &document(3, 20000, 1),
        1,
        &[("뒤 글", 1, 203.1), ("끝 글", 1, 224.3)],
    );
}
