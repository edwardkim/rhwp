//! 검사 유형: 관계형. 같은 수식을 놓은 노드들이 한 번 만든 paint 조각을 나눠 쓰는지 검사한다.
//! 주석 갱신 2026-12-13T17:22:05+09:00. 직전 파일 커밋 없음(새 파일).
//!
//! [#10177] 수식 노드는 SVG 조각과 배치 상자를 든다. 수식이 많은 문서에서 미주 단 재생이
//! 남겨 두는 조판 상태의 복제는 절반쯤이 이 두 값의 복제였다. 두 값은 수식과 dpi 로 정해지고
//! 배치는 고치지 않으므로, 노드는 캐시가 만든 값을 복제하지 않고 가리킨다.
//!
//! 여기서는 두 가지를 고정한다.
//! - 같은 쪽을 두 번 조판하면 수식 노드의 SVG 조각과 배치 상자가 같은 할당을 가리킨다.
//! - 노드 하나의 배치 상자를 고쳐도 다른 노드와 다음 조판이 보는 값은 그대로다.
//!
//! 한컴 Print 대비 수치는 적지 않는다. 이 파일은 조판 결과가 아니라 노드가 값을 든 방식을 본다.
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
