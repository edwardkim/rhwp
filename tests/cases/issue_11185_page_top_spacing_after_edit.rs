//! 검사 유형: 관계형과 고정형. 편집한 문서에서도 쪽 맨 위 문단의 위 간격이 남는지 본다.
//! 주석 갱신 2026-12-31T10:40:00+09:00. 새 파일.
//! 고정한 자리는 편집해 저장한 파일을 한글 2024로 인쇄한 값이고, 1px 안에서 맞아야 한다.

use rhwp::wasm_api::HwpDocument;

fn open(name: &str) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 쪽마다 놓인 글과 그 위쪽 자리(px). 보이지 않는 빈 글은 뺀다.
fn text_positions(doc: &HwpDocument) -> Vec<(u32, String, f64)> {
    (0..doc.page_count())
        .flat_map(|page| {
            let layout = doc.get_page_text_layout_native(page).unwrap();
            let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
            let runs = layout["runs"].as_array().unwrap().clone();
            runs.into_iter().map(move |run| {
                (
                    page,
                    run["text"].as_str().unwrap().to_string(),
                    run["y"].as_f64().unwrap(),
                )
            })
        })
        .filter(|(_, text, _)| !text.trim().is_empty())
        .collect()
}

/// `page`쪽(1부터)에서 공백을 뺀 글에 `word`가 든 첫 줄의 위쪽 자리.
fn line_top(doc: &HwpDocument, page: u32, word: &str) -> f64 {
    let mut lines: Vec<(f64, String)> = Vec::new();
    for (_, text, top) in text_positions(doc)
        .into_iter()
        .filter(|(at, ..)| *at + 1 == page)
    {
        let text: String = text.split_whitespace().collect();
        match lines.iter_mut().find(|line| (line.0 - top).abs() < 1.0) {
            Some(line) => line.1.push_str(&text),
            None => lines.push((top, text)),
        }
    }
    lines
        .iter()
        .find(|line| line.1.contains(word))
        .unwrap_or_else(|| panic!("{page}쪽에 {word:?} 줄이 없음: {lines:?}"))
        .0
}

/// 글자를 넣었다 바로 지우면 문서는 그대로이므로 모든 글이 연 화면과 같은 자리에 있다. 글 문단, 표, 글자처럼 취급한
/// 표가 쪽을 여는 구역을 하나씩 넣었다.
#[test]
fn typing_and_deleting_a_letter_keeps_every_line() {
    let mut wrong = Vec::new();
    let spacing = "issue8474/section_top_spacing-2020.hwp";
    let sections = (0..open(spacing).document().sections.len()).map(|section| (spacing, section));
    let others = [
        "issue8518/table_host_top.hwp",
        "table-vpos-01.hwp",
        "issue8482/germany_law_ch3_resaved2020.hwp",
        "issue5701/1530000-200800002_slice_p139_tac_reset_tail.hwp",
        "docs1095/10607.hwp",
        "footnote-01.hwp",
    ];
    for (name, section) in sections.chain(others.map(|name| (name, 0))) {
        let mut doc = open(name);
        let opened = text_positions(&doc);
        let para = (0..doc.document().sections[section].paragraphs.len())
            .find(|&para| doc.get_paragraph_length_native(section, para).unwrap() > 0)
            .unwrap();
        doc.insert_text_native(section, para, 0, "가").unwrap();
        doc.delete_text_native(section, para, 0, 1).unwrap();
        let edited = text_positions(&doc);
        let moved = opened.iter().zip(&edited).find(|(opened, edited)| {
            (opened.0, &opened.1) != (edited.0, &edited.1) || (opened.2 - edited.2).abs() > 0.5
        });
        if opened.len() != edited.len() || moved.is_some() {
            wrong.push(format!(
                "{name} 구역 {section}: 글 {}개 → {}개, 처음 다른 글 {moved:?}",
                opened.len(),
                edited.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 편집으로 밀려 쪽을 새로 여는 문단도 위 간격을 남긴다. 저장 위치로는 그 간격을 알 수 없다.
#[test]
fn a_moved_paragraph_keeps_its_spacing_at_the_page_top() {
    type Edit = fn(&mut HwpDocument);
    fn enter(doc: &mut HwpDocument, para: usize, times: usize) {
        for _ in 0..times {
            let end = doc.get_paragraph_length_native(0, para).unwrap();
            doc.split_paragraph_native(0, para, end, None).unwrap();
        }
    }
    let child = "issue6718/27469-child-allowance-retroactive-support.hwp";
    // 저장본과 인쇄본은 samples/page-top-spacing-after-edit, pdf/page-top-spacing-after-edit 에 있다.
    let spacing = "issue8474/section_top_spacing-2020.hwp";
    let cases: [(&str, Edit, u32, &str, f64); 11] = [
        (spacing, |doc| enter(doc, 4, 1), 2, "쪽나누기", 145.8),
        (spacing, |doc| enter(doc, 4, 1), 3, "위간격200024", 145.8),
        (spacing, |doc| enter(doc, 4, 1), 4, "위간격200049", 145.8),
        (
            "issue5701/1270000-202200012_slice_p76_rewound_host.hwp",
            |doc| enter(doc, 6, 8),
            1,
            "강남지역",
            230.0,
        ),
        (
            "issue9009/1430000-column-break-after-table-continuation.hwp",
            |doc| enter(doc, 8, 1),
            2,
            "제2조(정의)",
            444.8,
        ),
        // 앞 내용이 다음 쪽까지 밀려도, 저장된 다음 쪽을 여는 나뉜 표가 그 위에 겹치지 않는다.
        (
            "issue9009/1430000-column-break-after-table-continuation.hwp",
            |doc| enter(doc, 8, 16),
            3,
            "이관여부",
            253.3,
        ),
        (
            "issue8770/4680000-202100038_research_review_request.hwp",
            |doc| enter(doc, 0, 1),
            7,
            "(단위:원)",
            159.2,
        ),
        (child, |doc| enter(doc, 42, 1), 9, "복지부령으로", 206.2),
        (
            child,
            |doc| {
                doc.apply_para_format_native(0, 22, r#"{"spacingAfter":30000}"#)
                    .unwrap();
            },
            5,
            "바.신청인이",
            177.6,
        ),
        (
            "issue9040/1371000-policy-research-application.hwp",
            |doc| {
                doc.apply_para_format_native(0, 106, r#"{"spacingAfter":30000}"#)
                    .unwrap();
            },
            1,
            "정책연구용역과제",
            184.6,
        ),
        // HWPX는 편집한 문단만 저장 위치를 믿지 않는다. 밀린 문단이 쪽을 열면 똑같이 간격을 남긴다.
        (
            "docs1269/99274.hwpx",
            |doc| enter(doc, 4, 1),
            3,
            "대출금리",
            107.4,
        ),
    ];
    let mut wrong = Vec::new();
    for (name, edit, page, word, hancom) in cases {
        let mut doc = open(name);
        edit(&mut doc);
        let top = line_top(&doc, page, word);
        if (top - hancom).abs() > 1.0 {
            wrong.push(format!(
                "{name} {page}쪽 {word}: {top:.1}, 한글 {hancom:.1}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 셀에서 줄을 늘려 표가 다음 쪽으로 가면 아래 글도 표를 따라가고, 다음 표는 그 쪽 아래에서 나뉜다. 다음 쪽을
/// 열던 간격을 되살려도 표가 쪽 밖으로 나가지 않아야 한다. 자리는 한글 2024로 인쇄한 값이다.
#[test]
fn text_below_a_table_grown_onto_the_next_page_follows_the_table() {
    let mut doc = open("issue6882/synth_cell_enter_table_growth.hwp");
    for _ in 0..8 {
        let last = doc.get_cell_paragraph_count_native(0, 1, 0, 31).unwrap() - 1;
        let end = doc
            .get_cell_paragraph_length_native(0, 1, 0, 31, last)
            .unwrap();
        doc.split_paragraph_in_cell_native(0, 1, 0, 31, last, end, None)
            .unwrap();
    }
    assert_eq!(doc.page_count(), 3);
    for (page, word, hancom) in [
        (2, "*렵뢾륇말멙", 869.0),
        (2, "쫰쭹찂", 948.0),
        (3, "8됫88뒴딽", 418.0),
    ] {
        let top = line_top(&doc, page, word);
        assert!(
            (top - hancom).abs() < 3.0,
            "{word}: {top:.1}, 한글 {hancom:.1}"
        );
    }
}
