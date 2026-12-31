//! 관계형. 문서 #1230의 칸 안 수식이 앞 글과 같은 줄에 놓이는지, 표지 JPEG가 원본 색 조건을 따르는지 검사한다. 전체 쪽수만 한글 2024 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-29T05:12:45+09:00 (새 파일).
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2024 인쇄본.
//! arts-foundation-evaluation-manual.hwp: 전체 78쪽(한글 2024 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 100.00 / 100.00, 42쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.98(52쪽), fresh WASM 99.16(52쪽).
//! 증거: mydocs/pr/assets/issue_1230_equation_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const MANUAL: &str = "samples/docs1230/arts-foundation-evaluation-manual.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MANUAL);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(true);
    core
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

fn text(line: &RenderNode) -> String {
    pick(line, |node| match &node.node_type {
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    })
    .concat()
}

fn bottom(area: &BoundingBox) -> f64 {
    area.y + area.height
}

/// 저장 줄 나눔이 수식 크기를 고치기 전 것이면 `- ` 와 수식을 한 줄에 다시 놓는다.
#[test]
fn docs_1230_equation_joins_the_dash_before_it() {
    let core = open();
    assert_eq!(core.page_count(), 78);
    let tree = core.build_page_render_tree(41).expect("42쪽");
    let lines = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then_some(node)
    });
    let is_equation = |node: &RenderNode| {
        matches!(node.node_type, RenderNodeType::Equation(_)).then_some(node.bbox)
    };
    let (at, equation) = lines
        .iter()
        .enumerate()
        .find_map(|(at, line)| Some((at, *pick(line, is_equation).first()?)))
        .expect("42쪽 수식");
    let line = lines[at];
    assert!(text(line).starts_with("- "), "{}", text(line));
    assert!(equation.x > line.bbox.x, "수식은 `- ` 뒤에 온다");
    assert!(equation.x + equation.width <= line.bbox.x + line.bbox.width + 0.5);
    // 앞 문단 「③ 총 평점」 바로 아래 줄이고, 수식은 이 쪽에 한 번만 나온다.
    let before = lines[at - 1];
    assert!(text(before).contains("총 평점"), "{}", text(before));
    assert!(line.bbox.y >= bottom(&before.bbox));
    assert_eq!(pick(&tree.root, is_equation).len(), 1);
}

fn images<'a>(node: &'a LayerNode, out: &mut Vec<&'a PaintOp>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|child| images(child, out))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            images(child, out)
        }
        LayerNodeKind::Leaf { ops } => {
            out.extend(ops.iter().filter(|op| matches!(op, PaintOp::Image { .. })))
        }
    }
}

/// 원본 색 조건을 켠 2024 인쇄의 표지 JPEG는 2020 인쇄와 같은 원본 RGB를 쓴다.
#[test]
fn docs_1230_full_color_jpeg_keeps_the_original_rgb() {
    let mut core = open();
    let cover = |core: &DocumentCore, profile| {
        let tree = core
            .build_page_layer_tree_with_profile(0, profile)
            .expect("표지");
        let mut found = Vec::new();
        images(&tree.root, &mut found);
        assert!(!found.is_empty(), "표지 그림");
        found
            .into_iter()
            .map(|op| {
                let PaintOp::Image {
                    resolved, image, ..
                } = op
                else {
                    unreachable!()
                };
                let data = resolved
                    .as_ref()
                    .map(|payload| payload.data.to_vec())
                    .or_else(|| image.data.as_ref().map(|data| data.to_vec()));
                // 인쇄 자료에는 장치 좌표 표식도 붙으므로 풀어낸 색만 견준다.
                image::load_from_memory(&data.expect("그림 바이트"))
                    .expect("그림 디코드")
                    .to_rgb8()
            })
            .collect::<Vec<_>>()
    };
    let screen = cover(&core, RenderProfile::Screen);
    let reduced = cover(&core, RenderProfile::Print);
    core.set_print_jpeg_full_color(true);
    let full = cover(&core, RenderProfile::Print);
    assert_ne!(reduced, full, "RGB555 전달과 다른 색");
    assert_eq!(cover(&core, RenderProfile::Screen), screen, "화면은 그대로");
    core.set_hangul2024_compat(false);
    assert_eq!(cover(&core, RenderProfile::Print), full);
    core.set_hangul2024_compat(true);
    core.set_print_jpeg_full_color(false);
    assert_eq!(
        cover(&core, RenderProfile::Print),
        reduced,
        "기본값은 그대로"
    );
}
