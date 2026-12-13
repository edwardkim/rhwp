//! 검사 유형: 관계형. 수식 노드의 SVG와 배치 상자 공유 및 인쇄·편집 시 분리를 확인한다.
//! 주석 갱신 2026-12-13T23:37:04+09:00. 직전 파일 커밋 2026-12-13T18:32:57+09:00 738c710f250fd1cc6ea48b894a534c084cba8d5a.
//! 2026-12-13 KST 측정. 10월 교육 통합 HWPX 18쪽, 한컴 2024 Print, PDFium 96 DPI,
//! 색상 경계 보정 전 2px 실루엣. Native Skia 전쪽 최저 98.10%(11쪽),
//! fresh WASM 전쪽 최저 97.87%(11쪽). 쪽별 측정값과 원본·PDF 해시는
//! mydocs/pr/assets/turbobit-10268-10278/targets.tsv 및 inputs.tsv의 oct-2022-hwpx 행에 있다.
//!
//! [#10177] 미주 단을 다시 조판할 때 수식의 SVG 조각과 배치 상자는 캐시를 공유한다.
//! - 같은 쪽을 다시 조판해도 두 값은 각각 같은 할당을 가리킨다.
//! - 한 노드의 배치 상자를 고쳐도 다른 노드나 다음 조판에 영향을 주지 않는다.
//! - 인쇄 시 기준선을 조정하지 않은 수식은 두 값을 모두 공유한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{EquationNode, RenderNode, RenderNodeType};
use std::sync::Arc;

const FIXTURE: &str = "samples/3-10월_교육_통합_2022.hwpx";

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("read {FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("parse fixture")
}

fn equations(node: &RenderNode, out: &mut Vec<EquationNode>) {
    if let RenderNodeType::Equation(equation) = &node.node_type {
        out.push(equation.clone());
    }
    for child in &node.children {
        equations(child, out);
    }
}

fn page_equations(core: &DocumentCore, page: u32) -> Vec<EquationNode> {
    let tree = core.build_page_render_tree(page).expect("build page");
    let mut out = Vec::new();
    equations(&tree.root, &mut out);
    out
}

#[test]
fn equation_nodes_point_at_the_cached_paint_parts() {
    let core = load();
    let mut compared = 0;
    for page in 0..core.page_count() {
        let first = page_equations(&core, page);
        let second = page_equations(&core, page);
        assert_eq!(first.len(), second.len(), "{page}쪽: 수식 노드 수");
        for (index, (a, b)) in first.iter().zip(&second).enumerate() {
            assert_eq!(a.script, b.script, "{page}쪽 {index}번째 수식");
            assert!(
                Arc::ptr_eq(&a.svg_content, &b.svg_content),
                "{page}쪽 {index}번째 수식({}): 두 번 조판한 노드의 SVG 조각이 같은 할당을 가리켜야 한다",
                a.script
            );
            assert!(
                Arc::ptr_eq(&a.layout_box, &b.layout_box),
                "{page}쪽 {index}번째 수식({}): 두 번 조판한 노드의 배치 상자가 같은 할당을 가리켜야 한다",
                a.script
            );
            compared += 1;
        }
    }
    assert!(
        compared > 1000,
        "수식 노드가 충분히 있어야 한다: {compared}개"
    );
}

#[test]
fn editing_one_node_leaves_the_shared_parts_alone() {
    let core = load();
    let page = (0..core.page_count())
        .find(|page| !page_equations(&core, *page).is_empty())
        .expect("수식이 있는 쪽");
    let before = page_equations(&core, page);
    let mut edited = before[0].clone();
    let original_y = edited.layout_box.y;
    Arc::make_mut(&mut edited.layout_box).y += 100.0;
    assert_eq!(before[0].layout_box.y, original_y, "먼저 읽은 노드의 값");
    let after = page_equations(&core, page);
    assert_eq!(after[0].layout_box.y, original_y, "다음 조판이 보는 값");
    assert!(
        Arc::ptr_eq(&before[0].layout_box, &after[0].layout_box),
        "고치지 않은 노드는 계속 같은 할당을 가리켜야 한다"
    );
}

#[test]
fn print_keeps_the_cached_box_when_it_keeps_the_svg() {
    use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};

    fn visit(node: &LayerNode, cached: &[EquationNode], checked: &mut usize) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    visit(child, cached, checked);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                visit(child, cached, checked);
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    let PaintOp::Equation { equation, .. } = op else {
                        continue;
                    };
                    // 구형 HFT 한 줄의 기준선을 고쳤다면 SVG도 새로 발행한다.
                    // 같은 SVG를 그대로 쓰는 노드는 배치 상자도 분리할 이유가 없다.
                    if let Some(source) = cached
                        .iter()
                        .find(|source| Arc::ptr_eq(&source.svg_content, &equation.svg_content))
                    {
                        assert!(
                            Arc::ptr_eq(&source.layout_box, &equation.layout_box),
                            "인쇄용 기준선을 바꾸지 않은 수식이 상자를 복제함: {}",
                            equation.script
                        );
                        *checked += 1;
                    }
                }
            }
        }
    }

    let mut core = load();
    core.set_hangul2024_compat(true);
    let mut checked = 0;
    for page in 0..core.page_count() {
        let cached = page_equations(&core, page);
        let layer = core
            .build_page_layer_tree_with_profile(page, RenderProfile::Print)
            .expect("build print layers");
        visit(&layer.root, &cached, &mut checked);
    }
    assert!(checked > 0, "배치 상자의 공유를 검사한 수식이 없다");
}
