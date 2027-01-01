//! 검사 유형: 고정형. Enter로 뒤를 밀어 표만 다음 쪽으로 넘어갔을 때, 표 뒤의 글이 편집 화면과 다시 연 문서에서
//! 한글과 같은 자리에 놓이는지 본다. 기대값은 같은 편집을 저장해 한글 2024로 인쇄한 글줄 가운데다.
//! 주석 갱신 2027-01-01T11:55:00+09:00. 새 파일.

use rhwp::wasm_api::HwpDocument;

/// `page`쪽에서 `text`가 든 글줄의 가운데.
fn drawn_at(doc: &HwpDocument, page: u32, text: &str) -> f64 {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page - 1).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains(text))
        .map(|run| run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0)
        .unwrap_or_else(|| panic!("{page}쪽에 {text} 없음"))
}

/// 42번째 문단 끝에서 Enter를 `count`번 친 문서.
fn with_enters(count: usize) -> HwpDocument {
    let path = format!(
        "{}/samples/issue8742/36483048_approval_body.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let end = doc.get_paragraph_length_native(0, 41).unwrap();
    for _ in 0..count {
        doc.split_paragraph_native(0, 41, end, None).unwrap();
    }
    doc
}

fn assert_lines(screen: &str, doc: &HwpDocument, pages: u32, lines: &[(u32, &str, f64)]) {
    assert_eq!(doc.page_count(), pages, "{screen}");
    for &(page, text, hancom) in lines {
        let y = drawn_at(doc, page, text);
        assert!(
            (y - hancom).abs() < 1.5,
            "{screen} {page}쪽 {text}: {y:.1}, 한글 {hancom}"
        );
    }
}

/// 표가 떠난 앞 쪽에 표 높이가 남으면 뒤 글이 한 쪽씩 더 밀려 7쪽이 된다.
#[test]
fn text_after_a_carried_table_follows_the_table() {
    let doc = with_enters(16);
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("편집 화면", &doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        let lines = [
            (5, "이수방법", 347.6),
            (5, "제출기한", 491.6),
            (6, "제출양식", 208.4),
            (6, "증빙자료", 565.8),
        ];
        assert_lines(screen, doc, 6, &lines);
    }
}

/// 표와 글줄이 다시 한 쪽에 모이면 뒤 글을 표 아래로 되돌린다. 표의 세로 오프셋은 문단 위 간격 앞에서 재므로
/// 글줄에서 재면 6.7px 낮아진다.
#[test]
fn text_returns_below_the_table_when_both_share_a_page_again() {
    let doc = with_enters(24);
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [("HWP로 다시 열기", &hwp), ("HWPX로 다시 열기", &hwpx)] {
        let lines = [
            (5, "이수방법", 650.8),
            (5, "제출기한", 794.7),
            (6, "비상상황", 270.9),
        ];
        assert_lines(screen, doc, 7, &lines);
    }
}

/// 글자처럼 취급한 표가 자기 글줄과 함께 쪽을 열면, 표 뒤 문단은 위 간격 13.3px을 그대로 둔다.
#[test]
fn text_after_an_inline_table_keeps_its_spacing() {
    let path = format!(
        "{}/samples/issue5701/1530000-200800002_slice_p139_tac_reset_tail.hwp",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    doc.create_table_ex_native(0, 50, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    for (screen, doc) in [("편집 화면", &doc), ("HWP로 다시 열기", &hwp)] {
        assert_lines(screen, doc, 12, &[(10, "〔Appendix 1〕", 417.9)]);
    }
}
