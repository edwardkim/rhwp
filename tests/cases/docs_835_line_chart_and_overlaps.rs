//! 고정형·관계형. 문서 #835의 구형 꺾은선 차트, 표와 겹쳐 저장한 글줄, 인쇄할 때 클립하지 않는 WMF 비트맵을 검사한다.
//! 주석 갱신 2026-12-29T09:04:53+09:00 (새 파일).
//! 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 순서·포함·비율은 관계형이다.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//!   대상 쪽 Native / fresh WASM: 12쪽 99.87 / 99.78, 36쪽 99.41 / 99.48, 46쪽 99.95 / 99.96, 66쪽 99.67 / 99.88, 71쪽 98.85 / 98.67.
//!   전쪽 최저: Native 98.26(107쪽), fresh WASM 98.28(107쪽).
//! 증거: mydocs/pr/assets/issue_835_line_chart/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs835/mid-sized-enterprise-traits.hwp";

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

/// 저장 줄 사다리가 표 높이 안에 둔 글줄은 표 아래로 밀지 않는다.
#[test]
fn docs_835_note_line_stays_where_it_was_saved_over_the_table() {
    let core = open();
    assert_eq!(core.page_count(), 113);
    let tree = page(&core, 46);
    let table = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })[0];
    let lines = text_lines(&tree.root);
    let line = |needle: &str| {
        lines
            .iter()
            .find(|(_, text)| text.contains(needle))
            .unwrap_or_else(|| panic!("46쪽 {needle}"))
            .0
    };
    let (note, source) = (line("파란색 표기"), line("Hidden Champion"));
    assert!(note.y < table.y + table.height, "{note:?} {table:?}");
    // 저장 줄 위치는 표 줄 13860, 「주」 48540, 「자료」 49820 이고, 표 상자는 표 줄보다
    // 바깥 위 여백 283 만큼 아래에서 시작한다.
    let px = |units: f64| units * 96.0 / 7200.0;
    assert!((note.y - table.y - px(48540.0 - 13860.0 - 283.0)).abs() <= 1.0);
    assert!((source.y - note.y - px(49820.0 - 48540.0)).abs() <= 0.1);
}

/// 원본 WMF 를 SVG 로 옮긴 그림 자료를 그리는 순서로 모은다.
fn converted_images<'a>(node: &'a LayerNode, out: &mut Vec<&'a str>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => children
            .iter()
            .for_each(|child| converted_images(child, out)),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            converted_images(child, out)
        }
        LayerNodeKind::Leaf { ops } => out.extend(ops.iter().filter_map(|op| match op {
            PaintOp::Image {
                resolved: Some(payload),
                ..
            } if payload.mime == "image/svg+xml" => std::str::from_utf8(&payload.data).ok(),
            _ => None,
        })),
    }
}

/// 인쇄 드라이버는 사각형을 여럿 뺀 클립을 비트맵에 적용하지 않고, 화살표 바탕 그러데이션을
/// 목적 사각형 전체에 찍는다. 화면 출력은 메타파일의 클립을 그대로 따른다.
#[test]
fn docs_835_print_draws_the_whole_gradient_bitmap() {
    let core = open();
    let clipped_bitmaps = |profile: RenderProfile| -> (usize, usize) {
        let tree = core
            .build_page_layer_tree_with_profile(35, profile)
            .expect("36쪽");
        let mut images = Vec::new();
        converted_images(&tree.root, &mut images);
        let doc = roxmltree::Document::parse(images.last().expect("36쪽 WMF 그림")).expect("SVG");
        let bitmaps: Vec<_> = doc
            .descendants()
            .filter(|node| node.has_tag_name("image"))
            .collect();
        let clipped = bitmaps
            .iter()
            .filter(|node| node.attribute("clip-path").is_some())
            .count();
        (bitmaps.len(), clipped)
    };
    let (screen, screen_clipped) = clipped_bitmaps(RenderProfile::Screen);
    let (print, print_clipped) = clipped_bitmaps(RenderProfile::Print);
    assert!(screen_clipped > 0, "{screen}");
    assert_eq!(print, screen);
    assert!(
        print_clipped < screen_clipped,
        "{print_clipped} {screen_clipped}"
    );
}

/// WMF 의 Wingdings 0xA7 은 작은 네모다. 기호 charset 이라도 Symbol 글꼴의 ♣ 로 읽지 않는다.
#[test]
fn docs_835_wmf_wingdings_bullets_are_small_squares() {
    let core = open();
    let tree = core
        .build_page_layer_tree_with_profile(65, RenderProfile::Print)
        .expect("66쪽");
    let mut images = Vec::new();
    converted_images(&tree.root, &mut images);
    let doc = roxmltree::Document::parse(images.last().expect("66쪽 WMF 그림")).expect("SVG");
    let texts: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .collect();
    let content = |node: &roxmltree::Node| -> String {
        node.descendants()
            .filter(|child| child.is_text())
            .filter_map(|child| child.text())
            .collect()
    };
    let bullets: Vec<_> = texts.iter().filter(|node| content(node) == "▪").collect();
    // 인쇄본의 네 묶음에 글머리표가 3·6·4·3개 있다.
    assert_eq!(bullets.len(), 16);
    assert!(bullets.iter().all(|node| node
        .attribute("font-family")
        .is_some_and(|family| family.contains("Wingdings"))));
    assert!(texts.iter().all(|node| !content(node).contains('♣')));
}

/// 구형 꺾은선 차트는 저장한 자료·축·값 레이블로 그린다.
#[test]
fn docs_835_line_chart_draws_its_stored_values() {
    let core = open();
    let svg = core.render_page_svg_native(70).expect("71쪽 SVG");
    let doc = roxmltree::Document::parse(&svg).expect("쪽 SVG");
    let charts: Vec<_> = doc
        .descendants()
        .filter(|node| node.attribute("data-ole-chart-presentation") == Some("legacy-line"))
        .collect();
    let expected = [
        [
            371.0, 422.0, 363.0, 466.0, 555.0, 548.0, 560.0, 573.0, 527.0,
        ],
        [
            297.0, 361.0, 381.0, 424.0, 473.0, 505.0, 514.0, 576.0, 503.0,
        ],
    ];
    assert_eq!(charts.len(), expected.len());
    for (chart, values) in charts.iter().zip(expected) {
        let number = |node: &roxmltree::Node, name: &str| -> f64 {
            node.attribute(name).expect(name).parse().expect(name)
        };
        let texts: Vec<(f64, f64, &str)> = chart
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .map(|node| {
                let text = node.text().unwrap_or_default();
                (number(&node, "x"), number(&node, "y"), text)
            })
            .collect();
        let find = |text: &str| *texts.iter().find(|found| found.2 == text).expect(text);
        // 축은 0~700, 범주는 2007~2015년이다.
        let (zero, top) = (find("0").1, find("700").1);
        let years: Vec<f64> = (2007..=2015)
            .map(|year| find(&year.to_string()).0)
            .collect();
        assert!(years.windows(2).all(|pair| pair[0] < pair[1]));
        // 첫 계열을 맨 나중에 그린다. 꺾은선의 점은 범주 가운데와 값 높이에 있고, 값 레이블은 그 점 바로 위에 있다.
        let line = chart
            .descendants()
            .filter(|node| node.has_tag_name("path"))
            .filter_map(|node| node.attribute("d"))
            .rfind(|d| d.matches('L').count() == values.len() - 1)
            .expect("꺾은선");
        let points: Vec<(f64, f64)> = line[1..]
            .split('L')
            .map(|point| {
                let (x, y) = point.split_once(' ').expect("점");
                (x.parse().expect("x"), y.parse().expect("y"))
            })
            .collect();
        for ((point, value), year) in points.iter().zip(values).zip(&years) {
            assert!((point.0 - year).abs() < 0.01, "{value}");
            let height = (zero - point.1) / (zero - top) * 700.0;
            assert!((height - value).abs() < 0.5, "{height} ≠ {value}");
            let label = texts
                .iter()
                .filter(|text| (text.0 - point.0).abs() < 0.01 && text.1 < point.1)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .expect("값 레이블");
            assert_eq!(label.2, value.to_string());
        }
    }
}
