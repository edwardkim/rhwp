//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! side-wrap-following-table 18쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/side-wrap-following-table/ 참조.
//!
//! 어울림 표가 있는 문단에 글자처럼 취급한 표를 넣었을 때, 뒤 표와 글이 편집 화면과 저장한 뒤
//! 다시 연 HWP·HWPX에서 한글과 같은 자리에 놓이는지 본다. 기대값은 같은 문서를 한글 2024로 인쇄해 잰 글줄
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

fn insert_table(
    doc: &mut HwpDocument,
    para: usize,
    at: usize,
    inline: bool,
    width: u32,
    rows: u16,
) -> usize {
    let heights = vec![1000; usize::from(rows)];
    let result = doc
        .create_table_ex_native(0, para, at, rows, 1, inline, Some(&[width]), Some(&heights))
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    result["controlIdx"].as_u64().unwrap() as usize
}

fn wrap(doc: &mut HwpDocument, para: usize, index: usize, text_wrap: &str, text: &str) {
    let props = serde_json::json!({
        "textWrap": text_wrap, "vertRelTo": "Para", "horzRelTo": "Column", "treatAsChar": false,
    });
    doc.set_table_properties_native(0, para, index, &props.to_string())
        .unwrap();
    doc.insert_text_in_cell_native(0, para, index, 0, 0, 0, text)
        .unwrap();
}

/// 빈 문단의 어울림 표, 다음 문단의 자리차지 표, 그 뒤 글.
fn blank_host_document(rows: u16) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞 글").unwrap();
    for para in 0..4 {
        let at = if para == 0 { 3 } else { 0 };
        doc.split_paragraph_native(0, para, at, None).unwrap();
    }
    let side = insert_table(&mut doc, 1, 0, false, 42520, rows);
    wrap(&mut doc, 1, side, "Square", "어울림 표");
    let below = insert_table(&mut doc, 2, 0, false, 42520, 1);
    wrap(&mut doc, 2, below, "TopAndBottom", "뒤 표");
    doc.insert_text_native(0, 3, 0, "뒤 글").unwrap();
    doc
}

/// 글자처럼 취급한 표는 어울림 표 아래 줄에 놓이고 뒤 내용은 그 줄 아래에 이어진다.
#[test]
fn a_table_inserted_beside_a_side_wrapped_table_moves_the_following_table_down() {
    for (rows, table, text) in [(1, 223.4, 242.2), (2, 240.3, 259.3), (3, 257.4, 276.4)] {
        let mut doc = blank_host_document(rows);
        insert_table(&mut doc, 1, 1, true, 3000, 1);
        assert_lines(
            &doc,
            1,
            &[
                ("앞 글", 1, 139.1),
                ("어울림 표", 1, 166.2),
                ("뒤 표", 1, table),
                ("뒤 글", 1, text),
            ],
        );
    }
}

/// 넣기 전에도 뒤 표는 어울림 표의 바깥 여백 바로 아래에 놓인다. 위 바깥 여백을 두 번 세지 않는다.
#[test]
fn the_table_after_a_side_wrapped_table_starts_at_its_outer_bottom() {
    let doc = blank_host_document(1);
    assert_lines(&doc, 1, &[("뒤 표", 1, 190.8), ("뒤 글", 1, 209.6)]);
}

/// 단을 꽉 채우는 어울림 표(1쪽부터 4쪽)와 좁은 어울림 표(5쪽부터 8쪽)가 있는 문단마다 글자처럼 취급한 표를 넣는다. 홀수 쪽은
/// 뒤 표에 글이 있는 문단이고 짝수 쪽은 빈 문단이다. 어울림 표의 바깥 여백은 1·2·5·6쪽이 283, 나머지가 0이다.
#[test]
fn following_tables_stay_below_full_width_and_narrow_side_wrapped_tables() {
    let bytes = std::fs::read(format!(
        "{}/samples/side-wrap-following-table/before-insert.hwpx",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    for para in [4, 11, 18, 25, 32, 39, 46, 53] {
        insert_table(&mut doc, para, 1, true, 3000, 1);
    }
    assert_lines(
        &doc,
        8,
        &[
            ("1번 글 문단", 1, 316.9),
            ("1번 표 다음 문단", 1, 338.1),
            ("2번 표 첫째 행", 2, 327.1),
            ("2번 표 다음 문단", 2, 350.6),
            ("3번 글 문단", 3, 309.4),
            ("3번 표 다음 문단", 3, 330.6),
            ("4번 표 첫째 행", 4, 319.4),
            ("4번 표 다음 문단", 4, 343.1),
            ("5번 표 다음 문단", 5, 278.4),
            ("6번 표 첫째 행", 6, 294.5),
            ("6번 표 다음 문단", 6, 318.0),
            ("7번 표 다음 문단", 7, 278.4),
            ("8번 표 첫째 행", 8, 286.8),
            ("8번 표 다음 문단", 8, 310.5),
        ],
    );
}
