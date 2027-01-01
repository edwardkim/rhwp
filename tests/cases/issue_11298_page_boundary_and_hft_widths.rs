//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 공공 문서 세 건의 쪽 경계와 표·꼬리말·도형 자리, 신명 HFT 폭을 검사한다 (#11298).
//! 주석 갱신: 2027-01-01 15:50 KST (새 파일)
//! 측정: 2027-01-01, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `seoul-approval-document.hwpx`(전체 4쪽) 전쪽 최저 99.39(3쪽) / 99.29(3쪽), 수정 전 Native 95.02(4쪽)
//! - `german-legislative-system.hwp`(전체 264쪽) 전쪽 최저 98.46(47쪽) / 98.44(47쪽), 수정 전 Native 63.16(34쪽)
//! - `youth-employment-survey.hwp`(전체 291쪽) 전쪽 최저 98.79(145쪽) / 98.80(145쪽), 수정 전 Native 81.17(71쪽)
//!
//! 증거: `mydocs/pr/assets/issue_11298/`
//!
//! `youth-employment-survey.hwp`의 인쇄본은 HCI Poppy 자리를 굴림으로 그렸다. 측정도 같은
//! 글꼴을 공급한 환경(증거의 `font-environment.json`)에서 했다. 아래 검사는 이 환경이 필요 없다.
//! `hft-sinmyeong-*-probe.hwpx`는 글자 폭을 재려고 만든 견본이다. 시각 일치율은 재지 않았고,
//! 기대 폭은 `pdf/issue11298/`의 한/글 2020 Print에서 글자 원점으로 읽었다.
//! 기준 PDF는 모두 `pdf/issue11298/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, PathNode, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

/// 원본과 인쇄본의 전체 쪽수.
type Source<'a> = (&'a str, u32);
const APPROVAL: Source = ("samples/issue11298/seoul-approval-document.hwpx", 4);
const SURVEY: Source = ("samples/issue11298/youth-employment-survey.hwp", 291);
const GERMAN: Source = (
    "tests/fixtures/issue_4680/german-legislative-system.hwp",
    264,
);

fn open((path, pages): Source) -> DocumentCore {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let core = DocumentCore::from_bytes(&std::fs::read(full).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), pages, "{path}: 한/글 2020 Print 쪽수");
    core
}

fn root(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1).expect("조판").root
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// 글줄마다 빈칸을 뺀 글과 줄 상자를 그리는 순서로 모은다.
fn lines(node: &RenderNode) -> Vec<(String, BoundingBox)> {
    let mut out = Vec::new();
    walk(node, &mut |line| {
        if !matches!(line.node_type, RenderNodeType::TextLine(_)) {
            return;
        }
        let mut text = String::new();
        for run in &line.children {
            if let RenderNodeType::TextRun(run) = &run.node_type {
                text.extend(run.text.chars().filter(|c| !c.is_whitespace()));
            }
        }
        out.push((text, line.bbox));
    });
    out
}

fn line(items: &[(String, BoundingBox)], text: &str) -> BoundingBox {
    items
        .iter()
        .find(|(item, _)| item.contains(text))
        .unwrap_or_else(|| panic!("`{text}`이 없다"))
        .1
}

/// 글줄 상자의 세로 가운데. 인쇄본의 글자 상자도 글줄 가운데에 놓인다.
fn middle(area: BoundingBox) -> f64 {
    area.y + area.height / 2.0
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual:.1} (인쇄본 {printed:.1})"
    );
}

/// 쪽의 글자를 줄마다 왼쪽부터 `(글자, 원점 x)`로 모은다.
fn rows(core: &DocumentCore, number: u32) -> Vec<Vec<(char, f64)>> {
    let raw = core
        .get_page_text_layout_native(number - 1)
        .expect("글자 배치");
    let layout: serde_json::Value = serde_json::from_str(&raw).expect("글자 배치 JSON");
    let mut rows = std::collections::BTreeMap::<i64, Vec<(char, f64)>>::new();
    for run in layout["runs"].as_array().into_iter().flatten() {
        let (x, y) = (run["x"].as_f64().unwrap(), run["y"].as_f64().unwrap());
        let offsets = run["charX"].as_array().cloned().unwrap_or_default();
        for (ch, dx) in run["text"].as_str().unwrap().chars().zip(offsets) {
            if !ch.is_whitespace() {
                rows.entry(y.round() as i64)
                    .or_default()
                    .push((ch, x + dx.as_f64().unwrap()));
            }
        }
    }
    let mut rows: Vec<_> = rows.into_values().collect();
    for row in &mut rows {
        row.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    rows
}

/// 빈칸을 뺀 `before` 바로 뒤에 오는 글자의 원점 x.
fn x_after(core: &DocumentCore, number: u32, before: &str) -> f64 {
    let want: Vec<char> = before.chars().collect();
    rows(core, number)
        .iter()
        .find_map(|row| {
            let start = row
                .windows(want.len())
                .position(|window| window.iter().zip(&want).all(|(cell, ch)| cell.0 == *ch))?;
            row.get(start + want.len()).map(|cell| cell.1)
        })
        .unwrap_or_else(|| panic!("{number}쪽에 `{before}` 뒤 글자가 없다"))
}

/// 첫 줄이 앞 쪽의 좌표로 시작해도 글자처럼 놓은 표 뒤 문단은 표의 줄간격을 한 번만 더한다.
#[test]
fn issue_11298_last_line_stays_on_the_page_of_the_stored_ladder() {
    let core = open(APPROVAL);
    let items = lines(&root(&core, 4));
    let attached = line(&items, "자치구상시점검결과1부.");
    let last = line(&items, "서울시합동점검결과1부.끝.");
    near(middle(attached), 977.4, "첫째 붙임");
    near(middle(last), 1003.6, "둘째 붙임");
    assert!(attached.y + attached.height <= last.y, "붙임 두 줄의 차례");
    let all: String = (1..=4)
        .flat_map(|number| lines(&root(&core, number)))
        .map(|(text, _)| text)
        .collect();
    assert_eq!(all.matches("서울시합동점검결과1부.끝.").count(), 1);
}

/// 자리차지 표는 위 여백 안쪽에, 뒤의 글자처럼 놓은 표는 아래 여백 뒤에 온다.
#[test]
fn issue_11298_float_before_inline_tables_keeps_both_margins() {
    let root = root(&open(SURVEY), 71);
    let mut tables = Vec::new();
    walk(&root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Table(_)) {
            tables.push(node);
        }
    });
    assert_eq!(tables.len(), 2, "71쪽의 표");
    near(
        tables[0].bbox.y + tables[0].bbox.height,
        674.0,
        "첫째 표 아래",
    );
    near(tables[1].bbox.y, 701.0, "둘째 표 위");
    near(
        tables[1].bbox.y + tables[1].bbox.height,
        982.5,
        "둘째 표 아래",
    );
    for (table, printed) in tables.iter().zip([405.5, 726.3]) {
        near(middle(line(&lines(table), "사례수")), printed, "사례수");
    }
}

/// 나뉜 행은 행 걸침 칸의 선언 높이에 남은 몫까지만 늘고 본문 끝까지 늘지 않는다.
#[test]
fn issue_11298_split_row_stops_at_the_spanning_cell_share() {
    let root = root(&open(SURVEY), 64);
    let (mut table, mut body) = (None, None);
    walk(&root, &mut |node| match node.node_type {
        RenderNodeType::Table(_) => table = Some(node.bbox),
        RenderNodeType::Body { .. } => body = Some(node.bbox),
        _ => {}
    });
    let (table, body) = (table.expect("표"), body.expect("본문"));
    near(table.y + table.height, 994.2, "64쪽 표의 아래 괘선");
    assert!(table.y + table.height < body.y + body.height, "본문 안");
}

/// 전폭 줄의 여백은 한 번만 더하고, 아래 정렬 꼬리말은 문단 위 간격을 품는다.
#[test]
fn issue_11298_cell_line_margin_and_footer_gap_count_once() {
    let core = open(SURVEY);
    let root = root(&core, 270);
    let mut footer = None;
    walk(&root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Footer) {
            footer = Some(node);
        }
    });
    let footer = footer.expect("꼬리말");
    let text = line(&lines(footer), "청년구직자및미취업자");
    near(middle(text), 1059.0, "꼬리말");
    assert!(
        text.y + text.height <= footer.bbox.y + footer.bbox.height + 0.1,
        "꼬리말 글줄은 밴드 안에 있다"
    );
    near(
        x_after(&core, 270, "SQ6_1.대졸(예정)인경우:"),
        334.7,
        "전공 줄",
    );
}

/// 채우기 없는 다각형은 테두리만 그리고, 문서에 포함된 비트맵 무늬는 그림으로 채운다.
#[test]
fn issue_11298_hwp3_polygon_and_bitmap_fills() {
    let core = open(GERMAN);
    let flow = root(&core, 55);
    let fill = |text: &str| {
        let mut found: Option<&PathNode> = None;
        walk(&flow, &mut |node| {
            if let RenderNodeType::Path(path) = &node.node_type {
                if lines(node).iter().any(|(line, _)| line.contains(text)) {
                    found = Some(path);
                }
            }
        });
        found
            .unwrap_or_else(|| panic!("`{text}`이 든 다각형"))
            .style
            .fill_color
    };
    for text in ["범위설정조건", "새로운영향", "정치적요청에"] {
        assert_eq!(fill(text), None, "`{text}` 다각형은 채우지 않는다");
    }
    let mut patterns = 0;
    walk(&root(&core, 2), &mut |node| {
        if matches!(node.node_type, RenderNodeType::Rectangle(_)) {
            for child in &node.children {
                if matches!(child.node_type, RenderNodeType::Image(_)) {
                    assert!((child.bbox.width - node.bbox.width).abs() < 0.1);
                    assert!((child.bbox.height - node.bbox.height).abs() < 0.1);
                    patterns += 1;
                }
            }
        }
    });
    assert_eq!(patterns, 1, "2쪽 발행처 상자의 비트맵 채우기");
}

/// 개체만 있는 줄 뒤에서 문단 아래 간격은 한 번만 더한다.
#[test]
fn issue_11298_hwp3_object_line_leaves_the_gap_once() {
    let items = lines(&root(&open(GERMAN), 34));
    near(middle(line(&items, "②동의를요하지")), 653.2, "표 뒤 제목");
    near(
        middle(line(&items, "연방참의원은기본법")),
        688.4,
        "표 뒤 본문",
    );
}

/// 신명 중명조의 숫자·기호·따옴표 뒤 글자와, 기호 뒤 밑줄 문자 다음 글자의 자리.
#[test]
fn issue_11298_text_after_sinmyeong_latin_and_symbols() {
    let core = open(GERMAN);
    for (number, before, printed) in [
        (196, "§10", 168.3),
        (196, "1990년7월1", 313.6),
        (209, "“예”", 189.3),
        (209, "효력을()년", 357.6),
        (254, "․_____________________,", 324.6),
        (256, "․______,", 209.8),
    ] {
        near(x_after(&core, number, before), printed, before);
    }
}

/// 시험 문서의 `가?가` 줄마다 한컴 2020 Print Type3 `/Widths`(1/1000em)대로 전진한다.
#[test]
fn issue_11298_hft_probe_advances_match_the_print_widths() {
    const CHARS: &str = "\"%0AMWaimw_§ß";
    for (name, widths) in [
        (
            "jungmyeongjo",
            [
                400, 1000, 620, 821, 1057, 1084, 654, 380, 998, 878, 500, 486, 553,
            ],
        ),
        (
            "taemyeongjo",
            [
                400, 1000, 710, 725, 961, 969, 648, 372, 1027, 859, 500, 486, 553,
            ],
        ),
        (
            "segothic",
            [
                400, 1000, 650, 720, 921, 1002, 617, 264, 945, 838, 500, 643, 585,
            ],
        ),
    ] {
        let path = format!("samples/issue11298/hft-sinmyeong-{name}-probe.hwpx");
        let core = open((&path, 4));
        let rows: Vec<_> = (1..=core.page_count())
            .flat_map(|number| rows(&core, number))
            .collect();
        for (ch, want) in CHARS.chars().zip(widths) {
            let got = rows
                .iter()
                .flat_map(|row| row.windows(3))
                .find(|cells| (cells[0].0, cells[1].0, cells[2].0) == ('가', ch, '가'))
                .map(|cells| (cells[2].1 - cells[0].1) * 75.0 - 1000.0)
                .unwrap_or_else(|| panic!("{name}: `가{ch}가` 줄"));
            assert!(
                (got - f64::from(want)).abs() <= 20.0,
                "{name} {ch}: {got:.0} (인쇄본 {want})"
            );
        }
    }
}
