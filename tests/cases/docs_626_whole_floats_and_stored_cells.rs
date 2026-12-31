//! 관계형. 문서 #626·#554·#680·#610·#649의 나누지 않는 표와 각주, 걸침 칸의 겹친 숫자, 칸 속 나란한 그림, 묶음 그림자, 쪽 맨 위 빈 앵커 표, 차트 미리보기 펜, 가로 중괄호 수식, 각주 줄 상자를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #626 research-progress-checklist.hwp: 전체 2쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00.
//!   전쪽 최저: Native 100.00(1쪽), fresh WASM 100.00(1쪽).
//! #554 policy-research-committee-minutes.hwp: 전체 18쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 16쪽 100.00 / 99.98, 17쪽 99.99 / 99.96.
//!   전쪽 최저: Native 99.75(1쪽), fresh WASM 99.74(1쪽).
//! #680 pigeon-management-guide.hwp: 전체 33쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 7쪽 100.00 / 100.00, 32쪽 99.91 / 99.91.
//!   전쪽 최저: Native 98.49(27쪽), fresh WASM 98.47(27쪽).
//! #610 hanja-education-survey-report.hwp: 전체 65쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.60 / 98.92.
//!   전쪽 최저: Native 99.46(48쪽), fresh WASM 98.92(1쪽).
//! #649 derivatives-supervision-midterm-report.hwp: 전체 113쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 46쪽 99.89 / 99.83, 92쪽 99.70 / 99.75, 107쪽 99.33 / 99.33.
//!   전쪽 최저: Native 99.02(91쪽), fresh WASM 99.02(91쪽).
//! 증거: mydocs/pr/assets/issue_626_whole_floats/{checklist,minutes,pigeon,hanja,derivatives}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::composer::decode_pua_overlap_number;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const CHECKLIST: &str = "samples/docs626/research-progress-checklist.hwp";
const MINUTES: &str = "samples/docs626/policy-research-committee-minutes.hwp";
const PIGEON: &str = "samples/docs626/pigeon-management-guide.hwp";
const DERIVATIVES: &str = "samples/docs626/derivatives-supervision-midterm-report.hwp";
const HANJA: &str = "samples/docs626/hanja-education-survey-report.hwp";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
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

/// 빈칸을 뺀 글.
fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
    .split_whitespace()
    .collect()
}

fn line_at(root: &RenderNode, start: &str) -> BoundingBox {
    let found = pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_)) && shown(node).starts_with(start))
            .then_some(node.bbox)
    });
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0]
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

fn tables(root: &RenderNode, para: usize) -> Vec<&RenderNode> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::Table(table) if table.para_index == Some(para) => Some(node),
        _ => None,
    })
}

/// 자기 각주까지는 한 쪽에 들어가지 않는 나누지 않는 표는 통째로 놓이고 각주만 넘어간다.
#[test]
fn docs_626_unsplit_table_stays_whole_and_sends_its_notes_forward() {
    let core = open(CHECKLIST, 2);
    let (first, second) = (page(&core, 1), page(&core, 2));
    let table = tables(&first.root, 0);
    assert_eq!(table.len(), 1);
    assert!(bottom(&table[0].bbox) <= bottom(&body(&first.root)) + 0.5);
    assert!(shown(table[0]).contains("조치사항"));
    assert!(tables(&second.root, 0).is_empty());
    for note in [
        "주요이슈:손상은",
        "새로운관심항목으로",
        "절단값으로변화량을",
    ] {
        assert!(!shown(&first.root).contains(note), "{note}");
        assert_eq!(shown(&second.root).matches(note).count(), 1, "{note}");
    }
}

/// 사용자 정의 기호로 저장한 겹침 숫자도 한 수로 읽는다.
#[test]
fn docs_554_symbol_encoded_overlap_reads_as_one_number() {
    let core = open(MINUTES, 18);
    let tree = page(&core, 17);
    let numbers = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.char_overlap.is_some() => {
            decode_pua_overlap_number(&run.text.chars().collect::<Vec<_>>())
        }
        _ => None,
    });
    assert_eq!(numbers, ["64", "65", "66", "67", "68", "69"]);
}

/// 글자 겹침이 든 걸침 칸도 저장된 높이를 지켜 이어받은 첫 행이 줄지 않는다.
#[test]
fn docs_554_span_cell_with_overlap_keeps_its_stored_row() {
    let core = open(MINUTES, 18);
    let tree = page(&core, 17);
    // 같은 크기의 두 줄이 떨어진 거리. 인쇄본의 기준선은 143.0 과 291.8 이다.
    let gap = line_at(&tree.root, "◦장해").y - line_at(&tree.root, "과제명").y;
    assert!((gap - 148.8).abs() < 2.0, "{gap}");
}

/// 나란히 놓인 그림 두 장은 서로를 밀지 않고 저마다의 오프셋에서 시작한다.
#[test]
fn docs_680_side_by_side_pictures_share_one_band() {
    let core = open(PIGEON, 33);
    let tree = page(&core, 32);
    let table = tables(&tree.root, 373);
    assert_eq!(table.len(), 1);
    let pictures = pick(table[0], |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    });
    assert_eq!(pictures.len(), 2, "{pictures:?}");
    let (left, right) = (pictures[0], pictures[1]);
    assert!(left.x + left.width <= right.x, "{pictures:?}");
    assert!(
        (left.y - right.y - px(2_228 - 1_940)).abs() < 0.5,
        "{pictures:?}"
    );
    // 표 아래 문단은 저장된 줄 자리에서 이어진다.
    let next = line_at(&tree.root, "(2)");
    let area = body(&tree.root);
    assert!((next.y - area.y - px(36_741)).abs() < 1.0, "{next:?}");
    assert!(bottom(&table[0].bbox) <= next.y, "{next:?}");
}

/// 자리차지 그림이 민 글줄은 그림 아래 저장된 자리에 그린다.
#[test]
fn docs_680_line_pushed_by_its_picture_stays_below_it() {
    let core = open(PIGEON, 33);
    let tree = page(&core, 33);
    let line = line_at(&tree.root, "www.critterridders.com");
    let above = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
    .into_iter()
    .filter(|picture| (picture.height - px(13_440)).abs() < 0.5)
    .collect::<Vec<_>>();
    assert_eq!(above.len(), 1, "{above:?}");
    assert!(
        (line.y - bottom(&above[0])).abs() < 0.5,
        "{line:?} {above:?}"
    );
}

/// 묶음 안 도형의 그림자는 모든 도형보다 먼저 그려져 흰 바탕 사각형에 덮인다.
#[test]
fn docs_680_group_paints_every_shadow_before_its_shapes() {
    let core = open(PIGEON, 33);
    let svg = core.render_page_svg_native(6).expect("svg");
    let shadows: Vec<_> = svg
        .match_indices("fill=\"#b2b2b2\"")
        .map(|(at, _)| at)
        .collect();
    assert_eq!(shadows.len(), 6);
    let frame = svg
        .match_indices("<rect ")
        .find(|(at, _)| {
            let tag = &svg[*at..*at + svg[*at..].find('>').unwrap()];
            tag.contains("width=\"574.33") && tag.contains("fill=\"#ffffff\"")
        })
        .expect("바탕 사각형")
        .0;
    assert!(shadows.iter().all(|at| *at < frame), "{shadows:?} {frame}");
}

/// 쪽 맨 위 빈 앵커 표 뒤의 문단은 저장된 줄 자리에서 시작한다.
#[test]
fn docs_610_page_top_anchor_line_is_counted_once() {
    let core = open(HANJA, 65);
    let tree = page(&core, 1);
    let area = body(&tree.root);
    let title = line_at(&tree.root, "초등학교의한자교육");
    assert!(
        (title.y - area.y - px(13_268)).abs() < 0.5,
        "{title:?} {area:?}"
    );
    let table = tables(&tree.root, 0);
    assert_eq!(table.len(), 1);
    assert!((bottom(&table[0].bbox) - area.y - px(5_036 - 283)).abs() < 0.5);
}

fn chart_svg(layer: &LayerNode) -> Option<&str> {
    match &layer.kind {
        LayerNodeKind::Group { children, .. } => children.iter().find_map(chart_svg),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            chart_svg(child)
        }
        LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
            PaintOp::RawSvg { raw, .. } if raw.emf_source.is_some() => Some(raw.svg.as_str()),
            _ => None,
        }),
    }
}

/// 46쪽 차트의 선은 바깥 WMF 창 한 칸과 세 칸이다. 인쇄본의 선 폭은 0.448pt 와 1.344pt 뿐이다.
#[test]
fn docs_649_chart_preview_pens_use_whole_units_of_the_outer_window() {
    let core = open(DERIVATIVES, 113);
    let print = core
        .build_page_layer_tree_with_profile(45, RenderProfile::Print)
        .expect("46쪽");
    let doc = roxmltree::Document::parse(chart_svg(&print.root).expect("46쪽 차트")).unwrap();
    let widths: Vec<f64> = doc
        .descendants()
        .filter(|node| node.attribute("data-rhwp-emf-device-stroke") == Some("1"))
        .filter_map(|node| node.attribute("stroke-width")?.parse::<f64>().ok())
        .map(|width| width * 0.75)
        .collect();
    for print in [0.448, 1.344] {
        assert!(
            widths.iter().any(|width| (width - print).abs() < 0.003),
            "{print}pt 선 없음: {widths:?}"
        );
    }
    assert!(
        widths
            .iter()
            .all(|width| (width - 0.448).abs() < 0.003 || (width - 1.344).abs() < 0.003),
        "{widths:?}"
    );
}

fn relations(node: &LayoutBox) -> Vec<(&LayoutBox, &LayoutBox, &LayoutBox)> {
    match &node.kind {
        LayoutKind::Rel {
            arrow,
            over,
            under: Some(under),
        } => vec![(over.as_ref(), arrow.as_ref(), under.as_ref())],
        LayoutKind::Row(children) => children.iter().flat_map(relations).collect(),
        LayoutKind::Matrix { cells, .. } => cells.iter().flatten().flat_map(relations).collect(),
        LayoutKind::EqAlign { rows } => rows
            .iter()
            .flat_map(|(left, right)| [left, right])
            .flat_map(relations)
            .collect(),
        LayoutKind::Atop { top, bottom } => [top, bottom]
            .into_iter()
            .flat_map(|part| relations(part))
            .collect(),
        LayoutKind::Paren { body, .. } => relations(body),
        _ => Vec::new(),
    }
}

/// UNDERBRACE 는 이름을 글로 찍지 않고 본문 아래에 중괄호와 설명을 차례로 둔다.
#[test]
fn docs_649_underbrace_draws_a_brace_between_its_body_and_label() {
    let core = open(DERIVATIVES, 113);
    let mut braces = 0;
    for number in [107, 108] {
        let tree = page(&core, number);
        let equations = pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::Equation(equation) => equation
                .script
                .to_uppercase()
                .contains("UNDERBRACE")
                .then_some(equation),
            _ => None,
        });
        assert!(!equations.is_empty(), "{number}쪽");
        for equation in equations {
            assert!(!equation.svg_content.to_uppercase().contains("UNDERBRACE"));
            for (body, brace, label) in relations(&equation.layout_box) {
                braces += 1;
                assert!((brace.y - body.y - body.height).abs() < 0.01);
                assert!((label.y - brace.y - brace.height).abs() < 0.01);
                assert!(brace.width >= body.width && brace.width >= label.width);
                // 설명은 본문보다 작은 첨자 크기이고 서로 가운데를 맞춘다.
                assert!(label.font_size < body.font_size);
                let center = |node: &LayoutBox| node.x + node.width / 2.0;
                assert!((center(body) - center(label)).abs() < 0.01);
            }
        }
    }
    // 인쇄본의 107·108쪽에는 가로 중괄호가 다섯 개 있다.
    assert_eq!(braces, 5);
}

/// 줄 안의 탭이 가장 큰 글자모양이면 그 줄은 수식 상자로 줄지 않고 저장된 높이를 지킨다.
#[test]
fn docs_649_note_line_keeps_the_box_of_its_larger_tab() {
    let core = open(DERIVATIVES, 113);
    let tree = page(&core, 92);
    let first = line_at(&tree.root, "6)파생상품을포함하고있는");
    let after = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_)) && node.bbox.y > first.y + 1.0)
            .then_some(node.bbox.y)
    })
    .into_iter()
    .fold(f64::MAX, f64::min);
    assert!(
        (after - first.y - px(1_692)).abs() < 0.5,
        "{first:?} {after}"
    );
}

/// `m ≡ θ` 는 등호처럼 양옆 여백을 갖고, `s.t.` 의 마침표는 글자 폭만 전진한다.
#[test]
fn docs_649_identity_sign_and_periods_take_their_print_advances() {
    let core = open(DERIVATIVES, 113);
    let tree = page(&core, 106);
    let mut found = [0; 2];
    for equation in pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Equation(equation) => Some(equation),
        _ => None,
    }) {
        for (index, sign, em) in [(0, "≡", 1.0 + 0.21), (1, ".", 283.0 / 1024.0)] {
            for (symbol, gap) in signs(&equation.layout_box, sign) {
                found[index] += 1;
                let advance = (symbol.width + gap) / symbol.font_size;
                assert!((advance - em).abs() < 0.05, "{sign} {advance} {em}");
            }
        }
    }
    // 인쇄본 106쪽에는 ≡ 한 개와 수식 마침표 세 개(`s.t.`, `u(.)`)가 있다.
    assert_eq!(found, [1, 3]);
}

/// 글자 상자와, 다음 글자가 시작하기까지 남은 오른쪽 여백.
fn signs<'a>(node: &'a LayoutBox, sign: &str) -> Vec<(&'a LayoutBox, f64)> {
    let mut leaves = Vec::new();
    collect_leaves(node, 0.0, &mut leaves);
    leaves
        .iter()
        .enumerate()
        .filter(|(_, (leaf, _))| match &leaf.kind {
            LayoutKind::Symbol(text) | LayoutKind::MathSymbol(text) => text == sign,
            _ => false,
        })
        .map(|(index, &(leaf, x))| {
            let gap = leaves
                .get(index + 1)
                .map_or(0.0, |&(_, next)| next - x - leaf.width);
            (leaf, gap)
        })
        .collect()
}

/// 여백만 가진 묶음까지 풀어 글자 상자를 수식 안의 가로 위치와 함께 모은다.
fn collect_leaves<'a>(node: &'a LayoutBox, origin: f64, out: &mut Vec<(&'a LayoutBox, f64)>) {
    let x = origin + node.x;
    match &node.kind {
        LayoutKind::Row(items) => {
            for item in items {
                collect_leaves(item, x, out);
            }
        }
        LayoutKind::Paren { body, .. } => collect_leaves(body, x, out),
        _ => out.push((node, x)),
    }
}

/// HY그래픽에 없는 한점 리더는 한컴바탕의 좁은 점으로 전진한다.
#[test]
fn docs_610_graphic_face_borrows_a_narrow_leader() {
    let core = open(HANJA, 65);
    let tree = page(&core, 59);
    let line = |start: &str| {
        let found = pick(&tree.root, |node| {
            (matches!(node.node_type, RenderNodeType::TextLine(_))
                && shown(node).starts_with(start))
            .then_some(node)
        });
        assert_eq!(found.len(), 2, "{start}");
        found
    };
    for node in line("자를혼․병용하여") {
        let points = pick(node, |child| match &child.node_type {
            RenderNodeType::TextRun(run) if run.text == "․" => {
                Some((child.bbox.width, run.style.font_size))
            }
            _ => None,
        });
        // 인쇄본의 전진은 178/1024em이다.
        assert_eq!(points.len(), 1, "{points:?}");
        assert!(points[0].0 < points[0].1 * 0.25, "{points:?}");
    }
}
