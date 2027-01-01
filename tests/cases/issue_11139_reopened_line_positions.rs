//! 관계형·고정형. 표와 뒤 글줄의 쪽 소속, 겹침, 누락, 중복과 독립 인쇄본의 글줄 중심을 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:45:26+09:00 (bca07839f033a21d862f236caf15f752a297a54f).
//! samples/issue4599/36374873_night_guard_log.hwpx에 표를 1·2회 삽입한 편집 화면과 두 형식의 재열기를 확인한다.
//! 야간방호일지 네 편집본은 한글 2020 인쇄와 비교했다. 원 PR의 한글 2024 대조군은 별도다.
//! 한글 2020의 1쪽 문서번호·2쪽 붙임 글줄 중심은 1회 335.19·103.28px, 2회 376.90·148.03px다.
//! 채움 17의 중심 546.9px는 기여자의 2024 인쇄에서 왔다. 재인쇄한 2020 값과 구분한다.
//! 자기 도형 대조군은 3쪽 첫 표의 소속을 확인한다.
//! 2027-01-01 측정. 코드 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131.
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 한컴 Print, PDFium 96 dpi, 2px 이웃 raw 실루엣. Native / WASM 순이다.
//! reopened-line-positions 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 11139-1-Hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 11139-1-Hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 11139-2-Hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 11139-2-Hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! issue3751-double-block 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! bio_aviation_fuel 전 3쪽 최저 99.98%(3쪽) / 99.99%(3쪽). 3쪽 99.98% / 99.99%.
//! 원본과 인쇄본, 측정 근거는 mydocs/pr/assets/open_20261231/measurements21.md에 기록했다.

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

/// 야간방호일지에 표를 두 번 넣으면 한글 인쇄본에서 큰 표의 마지막 행만
/// 다음 쪽으로 이어진다. '붙임'이 2쪽에 있어도 큰 표를 위로 당겨 한 쪽에
/// 담거나, 다음 쪽에 마지막 행의 글자를 다시 그리면 잘못된 결과다.
fn check_log_table_flow(doc: &HwpDocument, split: bool, stage: &str) {
    use serde_json::Value;

    fn nodes<'a>(node: &'a Value, kind: &str) -> Vec<&'a Value> {
        let mut found = Vec::new();
        if node["type"] == kind {
            found.push(node);
        }
        if let Some(children) = node["children"].as_array() {
            for child in children {
                found.extend(nodes(child, kind));
            }
        }
        found
    }
    fn text(node: &Value) -> String {
        nodes(node, "TextRun")
            .into_iter()
            .map(|run| run["text"].as_str().unwrap())
            .collect()
    }
    let page = |index| -> Value {
        serde_json::from_str(&doc.get_page_render_tree(index).unwrap()).unwrap()
    };
    let (first, second) = (page(0), page(1));
    let tables = nodes(&first, "Table");
    let number = tables
        .iter()
        .find(|t| text(t).contains("문서번호"))
        .unwrap();
    let log = tables
        .iter()
        .find(|t| text(t).contains("근무형태"))
        .unwrap();
    let top = |node: &Value| node["bbox"]["y"].as_f64().unwrap();
    let bottom = |node: &Value| top(node) + node["bbox"]["h"].as_f64().unwrap();
    assert!(bottom(number) <= top(log), "{stage} 문서번호와 큰 표 겹침");
    let last: Vec<_> = nodes(log, "Cell")
        .into_iter()
        .filter(|cell| cell["row"] == 12)
        .collect();
    assert_eq!(last.len(), 2, "{stage} 마지막 행");
    assert_eq!(text(last[0]).trim(), "특이사항", "{stage}");
    assert_eq!(text(last[1]).trim(), "**", "{stage}");

    let tails = nodes(&second, "Table");
    assert_eq!(tails.len(), usize::from(split), "{stage} 2쪽 표 조각 수");
    if split {
        let tail = tails[0];
        let owner = |table: &Value| (table["pi"].as_u64().unwrap(), table["ci"].as_u64().unwrap());
        assert_eq!(
            owner(tail),
            owner(log),
            "{stage} 이어지는 표의 문단과 컨트롤"
        );
        assert!(
            text(tail).trim().is_empty(),
            "{stage} 마지막 행의 글자 중복"
        );
        let cells = nodes(tail, "Cell");
        assert_eq!(cells.len(), last.len(), "{stage} 이어지는 두 칸");
        for (start, end) in last.iter().zip(cells) {
            assert_eq!(start["row"], end["row"], "{stage}");
            assert_eq!(start["col"], end["col"], "{stage}");
            assert!(bottom(end) > top(end), "{stage} 높이 없는 칸");
        }
        // 빈 두 칸에 필요한 가로선과 세로선이 빠지지 않았는지 개수를 확인한다.
        let lines = nodes(tail, "Line");
        let horizontal = lines
            .iter()
            .filter(|line| {
                line["bbox"]["w"].as_f64().unwrap() > line["bbox"]["h"].as_f64().unwrap()
            })
            .count();
        assert!(
            horizontal >= 2 && lines.len() - horizontal >= 3,
            "{stage} 마지막 행 테두리"
        );
        let attachment = nodes(&second, "TextRun")
            .into_iter()
            .find(|run| run["text"].as_str().unwrap().contains("붙임"))
            .unwrap();
        assert!(bottom(tail) <= top(attachment), "{stage} 붙임과 표 겹침");
    }
}

/// 표를 피해 내려간 글줄은 다음 쪽을 연다. 표를 하나만 넣으면 큰 표가 1쪽에
/// 들어가고, 두 번 넣으면 큰 표의 마지막 행이 두 쪽에 걸쳐야 한다.
#[test]
fn line_pushed_past_the_page_by_a_table_opens_the_next_page() {
    // 기대값은 각 편집본의 한글 2020 줄 중심과 해당 쪽의 허용 오차(px)다.
    for (tables, number, attachment) in [
        (&[0usize, 2][..], (376.90, 1.0), (148.03, 1.0)),
        (&[0][..], (335.19, 1.0), (103.28, 1.0)),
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
            check_log_table_flow(doc, tables.len() == 2, screen);
            for (text, expected_page, (expected, tolerance)) in
                [("문서번호", 0, number), ("붙임", 1, attachment)]
            {
                let (page, middle) = drawn_at(doc, text);
                assert!(
                    page == expected_page
                        && (middle - expected).abs() < tolerance,
                    "{tables:?} {screen} {text}: {page} {middle}px, 한글 {expected_page} {expected}±{tolerance}px"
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

/// #11139의 두 표 뒤에서 옛 12pt 줄 높이가 쌓이면 ‘채움 03’은 맞지만
/// ‘채움 17’은 한글 2024 인쇄의 줄 중심 546.9px보다 약 140px 내려간다.
#[test]
fn inserted_tables_keep_later_fill_lines_at_the_reopened_position() {
    let path = format!(
        "{}/samples/issue3751/vpos_reset_midparagraph_fit.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    for para in [0, 2] {
        doc.create_table_native(0, para, 0, 2, 2).unwrap();
    }
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    let middle = |view: &HwpDocument| {
        let layout: serde_json::Value =
            serde_json::from_str(&view.get_page_text_layout_native(0).unwrap()).unwrap();
        // 한글과 숫자가 별도 run으로 나올 수 있으므로 같은 본문 문단의 글을 잇는다.
        let runs: Vec<_> = layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|run| run.get("parentParaIdx").is_none() && run["paraIdx"] == 19)
            .collect();
        let text: String = runs
            .iter()
            .map(|run| run["text"].as_str().unwrap())
            .collect();
        assert_eq!(text.trim(), "채움 17");
        runs[0]["y"].as_f64().unwrap() + runs[0]["h"].as_f64().unwrap() / 2.0
    };
    let edited = middle(&doc);
    for (stage, view) in [("편집", &doc), ("HWP", &hwp), ("HWPX", &hwpx)] {
        assert_eq!(view.page_count(), 2, "{stage}");
        let actual = middle(view);
        assert!((actual - 546.9).abs() < 1.0, "{stage} 채움 17 {actual}px");
        assert!(
            (actual - edited).abs() < 1.0,
            "{stage} {actual}px, 편집 {edited}px"
        );
    }
}
