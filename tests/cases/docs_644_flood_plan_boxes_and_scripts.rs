//! 관계형. 문서 #644의 병합 칸이 많은 표 높이, 다줄 수식의 저장 상자, 아래첨자가 달린 위첨자, 그림 캡션 간격, 굵은 HY중고딕 쪽 번호를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-30T19:34:02+09:00 (새 파일).
//! 측정 2026-12-30, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #644 flood-control-plan-chapter3.hwp: 전체 88쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 4쪽 99.86 / 99.82, 6쪽 99.99 / 99.99, 13쪽 98.05 / 98.05, 15쪽 98.95 / 98.98.
//!   전쪽 최저: Native 98.05(13쪽), fresh WASM 98.05(13쪽).
//! 증거: mydocs/pr/assets/issue_644_flood_plan/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const PLAN: &str = "samples/docs644/flood-control-plan-chapter3.hwp";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PLAN);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 88);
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
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn body(root: &RenderNode) -> &RenderNode {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node)
    })[0]
}

fn tables(root: &RenderNode) -> Vec<&RenderNode> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node)
    })
}

fn images(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn line(rows: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = rows
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

/// 병합 칸의 글이 선언보다 조금 넘쳐도, 모든 칸을 담는 행 높이가 선언 안에 있으면 표는 선언대로 닫힌다.
#[test]
fn docs_644_spanned_rows_close_at_the_declared_table_height() {
    let core = open();
    let tree = page(&core, 6);
    let table = tables(&tree.root)[0];
    assert!(
        (table.bbox.height - px(41_694)).abs() < 1.0,
        "{:?}",
        table.bbox
    );
    // 모든 글줄이 표 안에 있고 다음 문단은 표 아래에서 시작한다.
    for (bbox, text) in lines(table) {
        assert!(bottom(&bbox) <= bottom(&table.bbox) + 0.5, "{text}");
    }
    let next = line(&lines(&tree.root), "3.1.2");
    assert!(next.y > bottom(&table.bbox));
}

/// 다줄 수식은 저장된 폭과 높이로 글줄에 놓인다.
#[test]
fn docs_644_multiline_equation_keeps_its_stored_box() {
    let core = open();
    let tree = page(&core, 15);
    let found = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Equation(_)).then_some(node.bbox)
    });
    assert_eq!(found.len(), 1);
    let equation = found[0];
    assert!((equation.width - px(27_276)).abs() < 0.1, "{equation:?}");
    assert!((equation.height - px(8_035)).abs() < 0.1, "{equation:?}");
    // 수식 줄과 다음 빈 줄은 저장된 줄 간격 1,100HU 로 이어진다.
    let after = lines(&tree.root)
        .into_iter()
        .map(|(bbox, _)| bbox.y)
        .filter(|&y| y > equation.y + 1.0)
        .fold(f64::MAX, f64::min);
    assert!(
        (after - bottom(&equation) - px(1_100)).abs() < 0.5,
        "{equation:?} {after}"
    );
}

/// 아래첨자가 달린 위첨자는 단일 위첨자보다 높이 놓여 아래첨자가 본체의 첨자와 겹치지 않는다.
#[test]
fn docs_644_subscripted_superscripts_rise_above_their_subscripts() {
    fn walk(node: &LayoutBox, found: &mut Vec<(f64, f64, f64, f64)>) {
        match &node.kind {
            LayoutKind::Row(items) => items.iter().for_each(|item| walk(item, found)),
            LayoutKind::SubSup { base, sub, sup } => {
                let line = |part: &LayoutBox| part.y + part.baseline;
                let rise = (line(base) - line(sup)) / base.font_size;
                found.push((line(base), line(sub), sup.y + sup.height, rise));
                walk(base, found);
            }
            LayoutKind::Superscript { base, sup } => {
                let line = base.y + base.baseline;
                let rise = (line - sup.y - sup.baseline) / base.font_size;
                found.push((line, line, sup.y + sup.height, rise));
                walk(base, found);
            }
            LayoutKind::Paren { body, .. } => walk(body, found),
            LayoutKind::EqAlign { rows } => rows.iter().for_each(|(left, right)| {
                walk(left, found);
                walk(right, found);
            }),
            _ => {}
        }
    }
    let core = open();
    let tree = page(&core, 15);
    let mut found = Vec::new();
    for equation in pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Equation(equation) => Some(equation),
        _ => None,
    }) {
        walk(&equation.layout_box, &mut found);
    }
    // F_PO^α1, F_RI^α2 와 두 대괄호의 α1, α2.
    assert_eq!(found.len(), 4, "{found:?}");
    for (base, sub, sup_end, rise) in found {
        assert!(sup_end < base && sup_end < sub, "{base} {sub} {sup_end}");
        // 인쇄본의 위첨자 기준선은 본체보다 글자 크기의 0.587배 위다(단일 위첨자는 0.449배).
        assert!((rise - 0.587).abs() < 0.02, "{rise}");
    }
}

/// 아래 캡션의 간격은 틀이 아니라 안쪽 여백을 뺀 그림의 아래끝에서 잰다.
#[test]
fn docs_644_caption_gap_starts_at_the_picture_inside_its_frame() {
    let core = open();
    for (number, name) in [(4, "<그림 3-1>"), (13, "<그림 3-5>"), (13, "<그림 3-6>")] {
        let tree = page(&core, number);
        let caption = line(&lines(&tree.root), name);
        let frame = images(&tree.root)
            .into_iter()
            .filter(|bbox| bottom(bbox) <= caption.y + 0.5)
            .map(|bbox| bottom(&bbox))
            .fold(0.0, f64::max);
        // 캡션 간격 850HU 에서 틀의 아래 안쪽 여백 283HU 를 뺀 만큼만 떨어진다.
        assert!(
            (caption.y - frame - px(850 - 283)).abs() < 0.5,
            "{name} {caption:?} {frame}"
        );
    }
}

/// 굵은 HY중고딕 쪽 번호는 글꼴 하강만큼 아래쪽 여백 선 위에 놓인다.
#[test]
fn docs_644_bold_page_number_sits_on_its_font_descent() {
    let core = open();
    let tree = page(&core, 6);
    let found = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.contains("156") => {
            Some((node.bbox.y + run.baseline, run.style.font_size))
        }
        _ => None,
    });
    assert_eq!(found.len(), 1);
    let (baseline, size) = found[0];
    // 용지 84,188HU, 아래쪽 여백 4,252HU, Win 하강 145/1024em.
    let edge = px(84_188 - 4_252);
    assert!(
        (edge - baseline - size * 145.0 / 1024.0).abs() < 0.1,
        "{baseline} {edge}"
    );
}

/// 끝이 반 화소 안에서 잘린 24비트 BMP는 원본 전체가 인쇄용 JPEG로 나간다.
#[test]
fn docs_644_nearly_whole_bitmaps_are_sent_as_full_jpegs() {
    fn collect(node: &LayerNode, out: &mut Vec<(String, (u32, u32))>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                children.iter().for_each(|child| collect(child, out));
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out);
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::Image {
                        resolved: Some(payload),
                        ..
                    } = op
                    {
                        let size = image::ImageReader::new(std::io::Cursor::new(&payload.data))
                            .with_guessed_format()
                            .unwrap()
                            .into_dimensions()
                            .unwrap();
                        out.push((payload.mime.to_string(), size));
                    }
                }
            }
        }
    }
    let core = open();
    let tree = core
        .build_page_layer_tree_with_profile(12, RenderProfile::Print)
        .unwrap();
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    // 인쇄본 13쪽의 두 그림 자원과 같은 크기다.
    assert_eq!(
        found,
        [
            ("image/jpeg".to_string(), (730, 817)),
            ("image/jpeg".to_string(), (941, 637))
        ]
    );
}
