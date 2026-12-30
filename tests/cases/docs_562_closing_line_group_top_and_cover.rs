//! 관계형. 문서 #562·#598·#531·#94의 이어받은 표 조각 끝 행, 본문 위로 올린 묶음 개체, 쪽 기준 결재 표지, 쪽 첫 표 뒤 문단·표의 간격을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 2026-12-30 21:50 KST, 직전 78f68576fe. 취업 보도 자료 9쪽의 WMF 변환 PNG와 두 CanvasKit 모드의 관계도 확인한다.
//! 주석 갱신 2026-12-30T05:22:50+09:00 (새 파일).
//! 측정 2026-12-30, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #562 training-survey-proposal.hwp: 전체 28쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 9쪽 99.91 / 99.90, 10쪽 99.95 / 99.94.
//!   전쪽 최저: Native 99.63(24쪽), fresh WASM 99.66(24쪽).
//! #598 postal-elderly-care-review.hwp: 전체 86쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 65쪽 99.98 / 99.98.
//!   전쪽 최저: Native 98.45(62쪽), fresh WASM 98.65(62쪽).
//! #531 ansan-health-plan-report.hwp: 전체 7쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.99 / 99.94.
//!   전쪽 최저: Native 99.48(4쪽), fresh WASM 99.47(4쪽).
//! #94 graduate-employment-press-release.hwp: 전체 11쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 9쪽 99.83 / 100.00.
//!   전쪽 최저: Native 99.26(2쪽), fresh WASM 99.29(2쪽).
//! 증거: mydocs/pr/assets/{issue_562_closing_line,issue_598_group_top,issue_531_approval_cover,issue_94_page_lead}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const PROPOSAL: &str = "samples/docs562/training-survey-proposal.hwp";
const REVIEW: &str = "samples/docs562/postal-elderly-care-review.hwp";
const COVER: &str = "samples/docs562/ansan-health-plan-report.hwp";
const GRADUATES: &str = "samples/docs562/graduate-employment-press-release.hwp";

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

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn line_at(lines: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = lines
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

/// `text` 를 담은 가장 안쪽 표.
fn table_with<'a>(root: &'a RenderNode, text: &str) -> &'a RenderNode {
    pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_)) && shown(node).contains(text))
            .then_some(node)
    })
    .into_iter()
    .last()
    .unwrap_or_else(|| panic!("{text} 표"))
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

/// 닫는 선까지 첫 줄도 들지 않는 행은 통째로 다음 쪽에서 시작하고, 앞 행이 닫는 선까지 늘어난다.
#[test]
fn docs_562_row_past_the_closing_line_starts_on_the_next_page() {
    let core = open(PROPOSAL, 28);
    let ninth = page(&core, 9);
    let tenth = page(&core, 10);
    assert!(!shown(&ninth.root).contains("일자리 창출 정"));
    let table = table_with(&tenth.root, "일자리 창출 정");
    let rows = lines(table);
    let first = rows
        .iter()
        .find(|(_, text)| !text.trim().is_empty())
        .expect("10쪽 첫 글줄");
    let moved = pick(table, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_))
            && shown(node).contains("일자리 창출 정"))
        .then_some(node.bbox)
    })[0];
    assert!(
        first.0.y >= moved.y && first.0.y < bottom(&moved),
        "{first:?} {moved:?}"
    );
    // 본문 아래 − 바깥 아래 여백 138HU − 나뉜 조각의 안쪽 거리 100HU.
    let closing = bottom(&body(&ninth.root)) - px(138) - px(100);
    let last = pick(&ninth.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })
    .into_iter()
    .map(|bbox| bottom(&bbox))
    .fold(0.0, f64::max);
    assert!((last - closing).abs() < 0.5, "{last} {closing}");
}

/// 문단 위로 오프셋을 준 자리차지 묶음도 본문 위끝보다 위로 올라가지 않는다.
#[test]
fn docs_598_group_above_the_paragraph_stops_at_the_body_top() {
    let core = open(REVIEW, 86);
    let tree = page(&core, 65);
    let area = body(&tree.root);
    let group = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Group(_)).then_some(node.bbox)
    })[0];
    assert!((group.y - area.y).abs() < 0.5, "{group:?} {area:?}");
    let source = line_at(&lines(&tree.root), "출처: 1)");
    assert!(source.y >= bottom(&group), "{group:?} {source:?}");
}

/// 쪽 기준 결재 표와 부서명 표는 바깥 여백만큼 본문 안쪽에 놓이고, 뒤 글줄은 표 띠 바로 아래에서 시작한다.
#[test]
fn docs_531_page_anchored_cover_tables_keep_their_outer_margins() {
    let core = open(COVER, 7);
    let tree = page(&core, 1);
    let area = body(&tree.root);
    let approval = table_with(&tree.root, "등록번호").bbox;
    let office_node = table_with(&tree.root, "단원보건소");
    let office = office_node.bbox;
    assert!((approval.x - area.x - px(141)).abs() < 0.5, "{approval:?}");
    assert!(
        (bottom(&area) - bottom(&office) - px(141)).abs() < 0.5,
        "{office:?} {area:?}"
    );
    let below = lines(&tree.root)
        .into_iter()
        .filter(|(line, _)| line.y > bottom(&approval) - 0.5 && line.y < office.y)
        .map(|(line, _)| line.y)
        .fold(f64::MAX, f64::min);
    assert!(
        (below - bottom(&approval) - px(141)).abs() < 0.5,
        "{below} {approval:?}"
    );
    // 개요 상자는 host 줄 아래 빈 문단 셋 다음의 저장 줄에서 시작한다(문단 0·3 의 저장 원점).
    let summary = table_with(&tree.root, "보고회 개요").bbox;
    assert!(
        (summary.y - below - px(38_451 - 33_171 + 140)).abs() < 0.5,
        "{below} {summary:?}"
    );
    // 어울림 로고는 바깥 여백 852HU 를 사이에 두고 글줄 왼쪽에 놓인다.
    let logo = pick(office_node, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })[0];
    let name = pick(office_node, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then_some(node.bbox)
    })[0];
    assert!(
        (name.x - (logo.x + logo.width) - px(852)).abs() < 0.5,
        "{logo:?} {name:?}"
    );
}

/// `text` 를 담은 글줄 하나.
fn line_holding(root: &RenderNode, text: &str) -> BoundingBox {
    let found: Vec<_> = lines(root)
        .into_iter()
        .filter(|(_, line)| line.contains(text))
        .collect();
    assert_eq!(found.len(), 1, "{text}: {found:?}");
    found[0].0
}

/// 쪽 첫 글자처럼 표가 내려간 만큼 뒤 문단·표가 함께 내려가 저장 줄 간격을 그대로 지킨다.
#[test]
fn docs_94_table_after_text_keeps_the_stored_line_distance() {
    let core = open(GRADUATES, 11);
    let tree = page(&core, 9);
    let before = line_holding(&tree.root, "(계열별)");
    let after = line_holding(&tree.root, "(2018년 졸업자 3년 내 이동률)");
    let table = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_))
            && node.bbox.y > before.y
            && node.bbox.y < after.y)
            .then_some(node.bbox)
    })[0];
    // 문단 60·62 의 저장 첫 줄 원점.
    assert!(
        (after.y - before.y - px(57_866 - 35_982)).abs() < 0.5,
        "{before:?} {after:?}"
    );
    // 문단 60 끝줄의 원점 + 글자 높이가 문장의 끝이고, 표는 문단 61 의 저장 줄 안에 놓인다.
    let (line_top, line_bottom) = (
        before.y + px(41_386 - 35_982),
        before.y + px(41_386 + 14_628 - 35_982),
    );
    assert!(
        table.y >= line_top - 0.5 && table.y + table.height <= line_bottom + 0.5,
        "{table:?} {line_top} {line_bottom}"
    );
}

#[test]
fn graduate_charts_replay_clipped_wmf_bitmaps_in_both_modes() {
    use rhwp::paint::RenderProfile;
    let core = open(GRADUATES, 11);
    let page = core
        .get_page_layer_tree_with_profile_native(8, RenderProfile::Screen)
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&page).unwrap();
    fn chart_count(node: &serde_json::Value) -> usize {
        use base64::Engine;
        use serde_json::Value;
        match node {
            Value::Object(_) if node["type"] == "image" && node["mime"] == "image/svg+xml" => {
                assert!(node["crop"].is_object());
                let svg = base64::engine::general_purpose::STANDARD
                    .decode(node["base64"].as_str().unwrap())
                    .unwrap();
                assert_eq!(
                    std::str::from_utf8(&svg)
                        .unwrap()
                        .matches("data:image/png;base64,")
                        .count(),
                    2
                );
                1
            }
            Value::Object(map) => map.values().map(chart_count).sum(),
            Value::Array(items) => items.iter().map(chart_count).sum(),
            _ => 0,
        }
    }
    assert_eq!(chart_count(&tree), 3);
    for mode in ["default", "compat"] {
        let report: serde_json::Value = serde_json::from_str(
            &core
                .get_canvaskit_document_preflight_native(mode, RenderProfile::Screen)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(report["complete"], true);
        assert_eq!(report["scannedPages"], core.page_count());
        assert_eq!(report["eligible"], true, "{mode}: {}", report["blockers"]);
    }
}

#[test]
fn canvaskit_requires_fonts_for_display_text_and_spaces_but_not_empty_runs() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::canvaskit_policy::{analyze_canvaskit_replay_plan, CanvasKitReplayMode};
    use rhwp::renderer::render_tree::TextRunNode;
    use rhwp::renderer::TextStyle;
    let bounds = BoundingBox::new(0.0, 0.0, 60.0, 30.0);
    let make = |family: &str, text: &str, display: Option<&str>| {
        let run = TextRunNode {
            text: text.into(),
            style: TextStyle {
                font_family: family.into(),
                font_size: 14.0,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 14.0,
            field_marker: Default::default(),
            layout_positions: None,
            display_text: display.map(str::to_owned),
        };
        PaintOp::text_run(bounds, run)
    };
    let ops = vec![
        make("Empty", "", None),
        make("Hidden", "글", Some("")),
        make("Display", "", Some("글")),
        make("Space", " ", None),
        make("Mixed", "", None),
        make("Mixed", "글", None),
    ];
    let tree = PageLayerTree::new(60.0, 30.0, LayerNode::leaf(bounds, None, ops));
    for mode in [CanvasKitReplayMode::Default, CanvasKitReplayMode::Compat] {
        let plan = analyze_canvaskit_replay_plan(&tree, mode);
        assert!(plan.required_font_families_complete);
        assert_eq!(plan.required_font_families, ["Display", "Mixed", "Space"]);
    }
}
