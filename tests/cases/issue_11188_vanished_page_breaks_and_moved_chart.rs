//! 관계형·고정형(전체 쪽수). 제목이 줄어 사라진 쪽 나눔 뒤의 글줄·표, 각주 첫 줄, 링크 표식 문단,
//! 자리를 옮긴 꺾은선 차트를 검사한다(#11188, #11189, #11191).
//! 주석 갱신: 2026-12-31 15:14 KST (직전 042b762ffb, 2026-12-31 13:29 KST)
//! #11191 두 꺾은선 차트로 인한 화면 전환을 막기 위해 기본·호환 모드의 전쪽 사전 검사도 확인한다.
//! 측정: 2026-12-30, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `title-shrinks-to-one-line.hwp`(#11188, 전체 17쪽) 전쪽 최저 98.90 / 98.62(13쪽),
//!   대표 16쪽 100.00 / 100.00 (수정 전 Native 38.41, 전체 18쪽)
//! - `footnote-first-line-spacing.hwp`(#11189, 전체 7쪽) 전쪽 최저 98.53 / 98.41(5쪽),
//!   대표 4쪽 98.98 / 98.88 (수정 전 Native 80.94)
//! - `link-mark-paragraph.hwp`(#11189, 전체 4쪽) 전쪽 최저 99.99 / 99.95,
//!   대표 3쪽 99.99 / 99.95 (수정 전 Native 85.10)
//! - `moved-log-line-chart.hwp`(#11191, 전체 3쪽) 전쪽 최저 99.76 / 99.88,
//!   대표 2쪽 99.76 / 99.88 (수정 전 Native 83.95)
//!
//! 증거: `mydocs/pr/assets/issue_11188/`
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. `title-shrinks-to-one-line.hwp`는 배포할 수 없는 글꼴 이름을
//! 함초롬바탕으로 바꾸고, 제목이 한 줄로 줄어드는 조건을 지키려고 제목 글자모양의 자간만 좁혔다.
//! 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn open(name: &str, pages: u32) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11188")
        .join(name);
    let doc = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    assert_eq!(
        doc.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    doc
}

fn page(doc: &HwpDocument, page: u32) -> Value {
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    serde_json::from_str(&tree).expect("JSON")
}

fn top(node: &Value) -> f64 {
    node["bbox"]["y"].as_f64().expect("위끝")
}

fn bottom(node: &Value) -> f64 {
    top(node) + node["bbox"]["h"].as_f64().expect("높이")
}

/// `kind` 자손. 표 안으로는 들어가지 않는다.
fn within<'a>(node: &'a Value, kind: &str) -> Vec<&'a Value> {
    let children = node["children"].as_array().into_iter().flatten();
    children
        .flat_map(|child| {
            if child["type"] == kind {
                vec![child]
            } else if child["type"] == "Table" {
                Vec::new()
            } else {
                within(child, kind)
            }
        })
        .collect()
}

fn body(tree: &Value) -> &Value {
    within(tree, "Body")[0]
}

/// 본문 문단 `para`의 글줄 위끝.
fn line_tops(tree: &Value, para: usize) -> Vec<f64> {
    within(body(tree), "TextLine")
        .into_iter()
        .filter(|line| line["pi"] == para)
        .map(top)
        .collect()
}

fn table(tree: &Value, para: usize) -> Option<&Value> {
    within(body(tree), "Table")
        .into_iter()
        .find(|table| table["pi"] == para)
}

/// 본문 문단의 첫 줄 저장 위치.
fn stored(doc: &HwpDocument, para: usize) -> f64 {
    f64::from(doc.document().sections[0].paragraphs[para].line_segs[0].vertical_pos) / 75.0
}

const TITLE: &str = "title-shrinks-to-one-line.hwp";

#[test]
fn pages_fill_past_breaks_that_no_longer_overflow() {
    let doc = open(TITLE, 17);
    // 인쇄본의 각 쪽 첫 문단과 그 쪽에 남은 줄 수. 제목이 줄어 앞쪽이 한 줄 이상 더 받았다.
    for (number, para, lines) in [
        (6, 24, 4),
        (7, 32, 12),
        (9, 43, 4),
        (11, 56, 6),
        (12, 66, 6),
        (14, 76, 1),
        (15, 82, 4),
    ] {
        let tree = page(&doc, number);
        let first = within(body(&tree), "TextLine")[0];
        assert_eq!(first["pi"], para, "{number}쪽 첫 문단");
        assert_eq!(
            line_tops(&tree, para).len(),
            lines,
            "{number}쪽 첫 문단의 줄"
        );
        assert_eq!(
            line_tops(&page(&doc, number - 1), para).len() + lines,
            doc.document().sections[0].paragraphs[para].line_segs.len(),
            "{para}번 문단의 줄이 빠지거나 겹치지 않는다"
        );
    }
}

#[test]
fn table_origin_is_measured_from_the_continued_line() {
    let doc = open(TITLE, 17);
    let tree = page(&doc, 7);
    // 표 제목 바로 아래에서 시작한다. 쪽 처음에서 재면 이어진 글줄의 저장 자리만큼 내려간다.
    let title = line_tops(&tree, 36)[0];
    let table = table(&tree, 37).expect("7쪽 표 첫 조각");
    let gap = top(table) - title;
    let advance = stored(&doc, 37) - stored(&doc, 36);
    assert!(gap > 0.0 && gap < advance + 2.0, "제목과 표 사이: {gap}");
    assert!(bottom(table) <= bottom(body(&tree)) + 1.0);
}

#[test]
fn table_past_the_stored_page_break_opens_the_next_page() {
    let doc = open(TITLE, 17);
    let before = page(&doc, 15);
    // 저장 쪽 나눔 뒤의 제목은 15쪽 끝에 들어가고, 표는 본문 위로 올라오지 않는다.
    assert_eq!(line_tops(&before, 89).len(), 1, "표 제목은 15쪽");
    assert!(table(&before, 90).is_none(), "표는 15쪽에 없다");
    let after = page(&doc, 16);
    let table = table(&after, 90).expect("16쪽 표");
    assert!(
        (top(table) - top(body(&after))).abs() < 2.0,
        "표는 쪽 위끝에서 시작한다"
    );
    assert!(
        line_tops(&after, 91)[0] >= bottom(table) - 1.0,
        "뒤 문단은 표 아래"
    );
}

#[test]
fn blank_line_before_spacing_is_counted_once() {
    let doc = open(TITLE, 17);
    let tree = page(&doc, 10);
    // 50번 빈 줄 뒤 51번 문단의 저장 간격은 줄 높이·줄 간격과 51번의 앞 간격을 이미 더한 값이다.
    let step = line_tops(&tree, 51)[0] - line_tops(&tree, 50)[0];
    let saved = stored(&doc, 51) - stored(&doc, 50);
    assert!((step - saved).abs() < 1.0, "{step} / {saved}");
}

#[test]
fn footnote_first_line_keeps_its_spacing_when_split() {
    let doc = open("footnote-first-line-spacing.hwp", 7);
    let notes = |number: u32| {
        let tree = page(&doc, number);
        let area = within(&tree, "FootnoteArea");
        area.iter()
            .flat_map(|area| within(area, "TextLine"))
            .map(top)
            .collect::<Vec<_>>()
    };
    // 인쇄본: 번호는 4쪽 마지막 글줄에 있지만 위 간격을 더한 첫 줄이 들어가지 않아 각주는 5쪽에 있다.
    assert_eq!(line_tops(&page(&doc, 4), 44).len(), 2);
    assert_eq!(notes(4).len(), 4, "4쪽 각주 줄(표 밖)");
    assert_eq!(notes(5).len(), 3, "5쪽 각주 줄");
}

#[test]
fn link_mark_paragraph_does_not_move_the_flow() {
    let doc = open("link-mark-paragraph.hwp", 4);
    let tree = page(&doc, 3);
    let origin = top(body(&tree));
    // 링크 표식만 든 23번 문단 뒤에서도 글줄은 저장 자리에 있다.
    for para in 24..=33 {
        let drawn = line_tops(&tree, para)[0] - origin;
        let saved = stored(&doc, para);
        assert!(
            (drawn - saved).abs() < 1.0,
            "문단 {para}: {drawn} / {saved}"
        );
    }
}

/// 차트 한 개의 `(글자, x, y)`와 두 점을 잇는 계열 선 `(색, 첫 점 y, 둘째 점 y)`.
#[allow(clippy::type_complexity)]
fn chart(svg: &str) -> (Vec<(String, f64, f64)>, Vec<(String, f64, f64)>) {
    let document = roxmltree::Document::parse(svg).expect("SVG 구조");
    let group = document
        .descendants()
        .find(|node| node.attribute("data-ole-chart-presentation") == Some("legacy-line"))
        .expect("꺾은선 차트");
    let number = |node: roxmltree::Node, name| node.attribute(name).unwrap().parse().unwrap();
    let texts = group
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .map(|node| {
            let text = node.text().unwrap_or_default().trim().to_owned();
            (text, number(node, "x"), number(node, "y"))
        })
        .collect();
    let lines = group
        .descendants()
        .filter(|node| node.has_tag_name("path") && node.attribute("fill") == Some("none"))
        .filter_map(|node| {
            let data = node.attribute("d")?;
            let points: Vec<f64> = data
                .split(['M', 'L', ' '])
                .filter(|part| !part.is_empty())
                .map(|part| part.parse().ok())
                .collect::<Option<_>>()?;
            // 축과 눈금은 가로나 세로로만 간다.
            (points.len() == 4 && points[0] != points[2] && points[1] != points[3]).then(|| {
                (
                    node.attribute("stroke").unwrap().to_owned(),
                    points[1],
                    points[3],
                )
            })
        })
        .collect();
    (texts, lines)
}

#[test]
fn moved_line_chart_uses_log_axes_and_its_saved_legend() {
    let doc = open("moved-log-line-chart.hwp", 3);
    for mode in ["default", "compat"] {
        let pre: Value = serde_json::from_str(
            &doc.get_canvaskit_document_preflight_native(mode, rhwp::paint::RenderProfile::Screen)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(pre["scannedPages"], 3);
        assert_eq!(pre["complete"], true);
        assert_eq!(pre["eligible"], true, "{mode}: {}", pre["blockers"]);
    }
    let svg = doc.render_page_svg(1).expect("2쪽 SVG");
    let (texts, lines) = chart(&svg);
    let find = |text: &str| {
        texts
            .iter()
            .find(|(found, ..)| found == text)
            .unwrap_or_else(|| panic!("차트 글자 {text}"))
    };
    // 왼쪽 축 30·100·1000, 오른쪽 축 10·100·500. 눈금 간격은 값의 로그에 비례한다.
    let axis = |x: f64, value: &str| {
        texts
            .iter()
            .find(|(text, at, _)| text == value && (at - x).abs() < 0.1)
            .map(|(.., y)| *y)
            .unwrap_or_else(|| panic!("축 {x}의 눈금 {value}"))
    };
    let (left, right) = (find("30").1, find("10").1);
    assert!(left < right, "보조 축은 오른쪽");
    let place = |x: f64, low: (&str, f64), high: (&str, f64), value: f64| {
        let (bottom, top) = (axis(x, low.0), axis(x, high.0));
        bottom - (bottom - top) * (value / low.1).log10() / (high.1 / low.1).log10()
    };
    let primary = |value| place(left, ("30", 30.0), ("1000", 1000.0), value);
    let secondary = |value| place(right, ("10", 10.0), ("500", 500.0), value);
    assert!((axis(left, "100") - primary(100.0)).abs() < 0.5);
    assert!((axis(right, "100") - secondary(100.0)).abs() < 0.5);

    // 계열의 두 점도 같은 로그 축에 있다: 매출 540→750(왼쪽), 고용 48→55, 근로시간 72→46.
    assert_eq!(lines.len(), 3, "계열 선: {lines:?}");
    let on = |from: f64, to: f64| {
        lines
            .iter()
            .any(|(_, a, b)| (a - from).abs() < 0.5 && (b - to).abs() < 0.5)
    };
    assert!(on(primary(540.0), primary(750.0)), "매출: {lines:?}");
    assert!(on(secondary(48.0), secondary(55.0)), "고용: {lines:?}");
    assert!(on(primary(72.0), primary(46.0)), "근로시간: {lines:?}");

    // 범례는 저장된 자리대로 그림 영역의 왼쪽 축 바깥에 세로로 놓인다.
    let legend = ["매출(억원)", "고용(명)", "주당 근로시간"].map(|text| find(text).clone());
    assert!(legend.windows(2).all(|pair| pair[0].2 < pair[1].2));
    assert!(
        legend.iter().all(|(_, x, _)| *x < find("540").1),
        "{legend:?}"
    );
}
