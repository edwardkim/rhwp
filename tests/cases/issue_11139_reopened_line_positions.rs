//! 검사 유형: 고정형. 아래로 뻗은 표를 비켜 문단의 둘째 줄이 표 아래로 내려간 문서에 표를 넣었을 때, 넘친 줄이
//! 편집 화면과 다시 연 문서에서 한글과 같은 쪽에 놓이는지 본다. 기대값은 한글 2024 인쇄에서 잰 글줄 가운데다.
//! 주석 갱신 2026-12-31T11:04:00+09:00. 새 파일.

use rhwp::wasm_api::HwpDocument;

/// 글이 그려진 쪽과 줄 가운데.
fn drawn_at(doc: &HwpDocument, text: &str) -> (u32, f64) {
    (0..doc.page_count())
        .find_map(|page| {
            let layout: serde_json::Value =
                serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
            layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|run| run["text"].as_str().unwrap().contains(text))
                .map(|run| {
                    let middle = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
                    (page, middle)
                })
        })
        .unwrap_or_else(|| panic!("{text} 없음"))
}

/// 표를 비켜 간 높이를 세지 않으면 둘째 줄과 그 뒤의 `붙임`이 1쪽에 남아 용지 밖(1,145px)에 그려진다.
#[test]
fn line_pushed_past_the_page_by_a_table_opens_the_next_page() {
    // 둘째 쪽 `붙임`의 자리는 표를 하나 넣었을 때만 견준다. 둘을 넣으면 한글은 큰 표를 두 쪽에 나눠 `붙임`이 그
    // 나머지 아래에 놓인다(#11211).
    for (tables, number, attachment) in [
        (&[0usize, 2][..], 376.9, None),
        (&[0][..], 335.2, Some(103.3)),
    ] {
        let path = format!(
            "{}/samples/issue4599/36374873_night_guard_log.hwpx",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        for &para in tables {
            doc.create_table_native(0, para, 0, 2, 2).unwrap();
        }
        let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap());
        let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap());
        for (screen, doc) in [
            ("편집 화면", &doc),
            ("HWP로 다시 열기", &hwp.unwrap()),
            ("HWPX로 다시 열기", &hwpx.unwrap()),
        ] {
            assert_eq!(doc.page_count(), 2, "{tables:?} {screen}");
            for (text, expected_page, expected) in
                [("문서번호", 0, Some(number)), ("붙임", 1, attachment)]
            {
                let (page, middle) = drawn_at(doc, text);
                assert!(
                    page == expected_page
                        && expected.is_none_or(|expected| (middle - expected).abs() < 1.0),
                    "{tables:?} {screen} {text}: {page} {middle}, 한글 {expected_page} {expected:?}"
                );
            }
        }
    }
}

/// 자기 도형이 이미 민 줄에 그 거리를 또 더하면 저장된 쪽 시작을 잃어 3쪽 첫 표가 2쪽으로 올라온다.
#[test]
fn line_pushed_by_its_own_shape_keeps_the_stored_page_start() {
    let path = format!(
        "{}/samples/docs144/bio_aviation_fuel.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    // 한글 2020 인쇄에서 이 표는 3쪽을 연다.
    assert_eq!(drawn_at(&doc, "시범운항 개요").0, 2);
}
