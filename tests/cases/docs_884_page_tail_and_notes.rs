//! 고정형·관계형. 문서 #884의 쪽 끝 어울림 그림, 빈 각주, 글상자 글머리표, 가로 막대 차트, 나뉜 걸침 칸을 검사한다.
//! 주석 갱신 2026-12-31T08:17:11+09:00. 직전 변경 2026-12-29T22:03:47+09:00, 7d42faac9bc141fe2035b03a5e9c1f82df244d96.
//! 관계형 추가 검사의 근거는 2026-12-30 같은 인쇄본과 96 DPI, 2px raw로 대조한 30482525559a이다.
//! 165쪽 중 117쪽 Native / fresh WASM 99.84 / 99.79, 전쪽 최저 99.41 / 98.68.
//! mydocs/pr/assets/layout5-20261229/pages/camb/final54-{native,wasm}.tsv
//! 아래는 기존 검사의 기여자 측정이다.
//! 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 쪽 소속·순서·포함·비율은 관계형이다.
//! 측정 2026-12-28, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! cambodia-civil-service-training.hwp: 전체 165쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 18쪽 99.82 / 99.82, 30쪽 100.00 / 100.00, 42쪽 99.99 / 99.99, 76쪽 100.00 / 100.00, 139쪽 100.00 / 100.00, 160쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.82(18쪽), fresh WASM 99.82(18쪽).
//! 증거: mydocs/pr/assets/issue_884_page_tail/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs884/cambodia-civil-service-training.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
}

/// `keep` 이 고른 노드를 그리는 순서로 모은다.
fn pick<'a, T>(root: &'a RenderNode, keep: impl Fn(&'a RenderNode) -> Option<T>) -> Vec<T> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        found.extend(keep(node));
        stack.extend(node.children.iter().rev());
    }
    found
}

/// 쪽의 글줄을 (상자, 글) 로 늘어놓는다.
fn text_lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| {
            let text = pick(node, |child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            });
            (node.bbox, text.concat())
        })
    })
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

/// 쪽 폭을 채우는 어울림 그림은 앞쪽 끝에 남고, 그 문단의 글은 다음 쪽 첫 줄로 간다.
#[test]
fn docs_884_page_wide_square_picture_stays_on_the_page_it_ends() {
    let core = open();
    assert_eq!(core.page_count(), 165);
    let next = page(&core, 43);
    let first = text_lines(&next.root)
        .into_iter()
        .find(|(_, text)| !text.trim().is_empty())
        .expect("43쪽 첫 줄");
    assert!(
        first.1.contains("제4차 국가행정개혁프로그램은"),
        "{first:?}"
    );
    let pictures = |number: u32| {
        pick(&page(&core, number).root, |node| {
            matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
        })
    };
    let before = pictures(42);
    assert_eq!(before.len(), 1, "42쪽 그림");
    let last = text_lines(&page(&core, 42).root)
        .into_iter()
        .filter(|(line, text)| !text.trim().is_empty() && line.y < before[0].y)
        .map(|(line, _)| line.y + line.height)
        .fold(0.0, f64::max);
    assert!(last <= before[0].y, "42쪽 글줄이 그림과 겹친다");
}

/// 각주 영역이 열린 쪽의 빈 각주는 한 줄을 차지해 앞 각주를 위로 민다.
#[test]
fn docs_884_empty_footnote_keeps_a_line_under_the_note_above() {
    let core = open();
    let tree = page(&core, 30);
    let lines = text_lines(&tree.root);
    let note = lines
        .iter()
        .find(|(_, text)| text.contains("www.mofat.go.kr"))
        .expect("30쪽 각주 6")
        .0;
    let body = body(&tree.root);
    let below = body.y + body.height - (note.y + note.height);
    assert!(
        below > note.height * 0.9,
        "각주 6 아래에 빈 각주 한 줄이 없다: {below}"
    );
}

/// 글상자 안 글머리표 문단도 글머리 기호를 그린다.
#[test]
fn docs_884_text_box_bullets_are_drawn() {
    let core = open();
    let lines = text_lines(&page(&core, 76).root);
    for item in ["관련 인사 인터뷰", "관련 기관 방문 면담", "만족도조사"] {
        let (_, text) = lines
            .iter()
            .find(|(_, text)| text.contains(item))
            .unwrap_or_else(|| panic!("76쪽 {item} 없음"));
        assert!(
            !text.trim_start().starts_with(item.chars().next().unwrap()),
            "글머리 기호가 없다: {text}"
        );
    }
}

/// 확대 후 저장된 글상자의 폭 19410 HU에서 안 여백 283 HU씩과 문단 오른쪽
/// 여백 686 HU를 빼면 저장 줄 폭 18158 HU와 같다. 한글 인쇄본의 기본교육
/// 본문 세 줄과 그 아래 교육 기간 안내는 모두 같은 높이의 글줄이다.
#[test]
fn docs_884_expanded_group_preserves_rows_already_at_paragraph_width() {
    let tree = page(&open(), 117);
    let frames = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::TextBox).then_some(node)
    });
    let rows = frames
        .into_iter()
        .map(text_lines)
        .find(|lines| lines.iter().any(|(_, text)| text.contains("신규채용자")))
        .expect("기본교육 글상자");
    let expected = [
        "승진자(후보자)에",
        "대하여 공무원",
        "및 자질 배양",
        "5급 27주",
    ];
    assert_eq!(rows.len(), expected.len(), "{rows:?}");
    for ((_, text), phrase) in rows.iter().zip(expected) {
        assert!(text.contains(phrase), "{text:?}에 {phrase:?} 없음");
    }
    for pair in rows.windows(2) {
        let (above, below) = (&pair[0].0, &pair[1].0);
        assert!(above.y + above.height <= below.y, "{rows:?}");
        assert!(
            (above.height - below.height).abs() < f64::EPSILON,
            "{rows:?}"
        );
    }
}

/// 값 축을 저장한 가로 막대 차트의 막대는 0에서 시작해 값에 비례한다.
#[test]
fn docs_884_bar_chart_follows_its_stored_axis() {
    let core = open();
    let svg = core.render_page_svg_native(138).expect("139쪽 SVG");
    let doc = roxmltree::Document::parse(&svg).expect("쪽 SVG");
    let chart = doc
        .descendants()
        .find(|node| node.attribute("data-ole-chart-presentation") == Some("legacy-bar"))
        .expect("저장 표시 정보로 그린 가로 막대 차트");
    let number = |node: &roxmltree::Node, name: &str| -> f64 {
        node.attribute(name).expect(name).parse().expect(name)
    };
    let texts: Vec<(f64, f64, String)> = chart
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .map(|node| {
            let text = node.text().unwrap_or_default().to_owned();
            (number(&node, "x"), number(&node, "y"), text)
        })
        .collect();
    let axis_row = texts.iter().map(|text| text.1).fold(0.0, f64::max);
    let (ticks, categories): (Vec<_>, Vec<_>) = texts
        .iter()
        .partition(|text| (text.1 - axis_row).abs() < 0.5);
    let labels = |set: &[&(f64, f64, String)]| -> Vec<String> {
        set.iter().map(|text| text.2.clone()).collect()
    };
    assert_eq!(labels(&ticks), ["0", "1", "2", "3", "4", "5"]);
    assert_eq!(
        labels(&categories),
        (1..=11).map(|n| n.to_string()).collect::<Vec<_>>()
    );
    let unit = (ticks[5].0 - ticks[0].0) / 5.0;
    let bars: Vec<(f64, f64)> = chart
        .descendants()
        .filter(|node| node.has_tag_name("rect") && node.attribute("stroke-width").is_some())
        .filter(|node| (number(node, "x") - ticks[0].0).abs() < 0.01)
        .map(|node| (number(&node, "y"), number(&node, "width") / unit))
        .collect();
    // 같은 쪽 표에 적힌 문항별 평균.
    let averages = [
        4.30, 4.26, 4.37, 4.33, 4.07, 3.89, 4.63, 4.52, 4.48, 4.63, 4.85,
    ];
    assert_eq!(bars.len(), averages.len());
    for ((_, value), average) in bars.iter().zip(averages) {
        assert!((value - average).abs() < 0.006, "{value} ≠ {average}");
    }
    assert!(bars.windows(2).all(|pair| pair[0].0 < pair[1].0));
}

/// 걸침 칸 가운데에서 나뉜 표의 머리 상자는 바깥 여백만 남기고 쪽 끝까지 닫는다.
#[test]
fn docs_884_split_row_span_closes_at_the_page_end() {
    let core = open();
    let tree = page(&core, 160);
    let body = body(&tree.root);
    let table = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node)
    })
    .pop()
    .expect("160쪽 마지막 표");
    let text = text_lines(table);
    assert!(text.iter().any(|(_, text)| text.contains("직장교육")));
    let gap = body.y + body.height - (table.bbox.y + table.bbox.height);
    // 바깥 아래 여백 141HU 와 테두리 여유 100HU.
    assert!((0.0..=241.0 * 96.0 / 7200.0 + 0.5).contains(&gap), "{gap}");
    assert!(text
        .iter()
        .all(|(line, _)| line.y + line.height <= table.bbox.y + table.bbox.height + 0.5));
}

/// 위 캡션이 달린 그림의 빈 호스트 줄은 그림 아래 한 줄을 차지한다. 그 줄과 빈 문단을 지나 본문이 시작한다.
#[test]
fn docs_884_captioned_picture_keeps_its_empty_host_line() {
    let core = open();
    let tree = page(&core, 18);
    let picture = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    });
    assert_eq!(picture.len(), 1);
    let bottom = picture[0].y + picture[0].height;
    let lines = text_lines(&tree.root);
    let first = lines
        .iter()
        .position(|(_, text)| text.contains("Tonle Sap분지와"))
        .expect("첫 본문 줄");
    let pitch = lines[first + 1].0.y - lines[first].0.y;
    assert!(pitch > 0.0);
    let gap = lines[first].0.y - bottom;
    assert!(
        (gap - pitch * 2.0).abs() <= 2.0,
        "그림 끝에서 본문까지 {gap:.1}px, 줄 간격 {pitch:.1}px"
    );
}
