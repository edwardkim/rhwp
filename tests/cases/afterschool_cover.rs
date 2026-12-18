//! 관계형(표 순서·포함 내용·간격) 및 고정형(쪽수). 문서 이슈 #1251.
//! 주석 갱신 2026-12-18T12:26:17+09:00
//! 2026-12-18 한컴 2024 Print 'pdf/afterschool/1030205-2024.pdf' 대조.
//! visual_sweep.py --silhouette-only, 96 DPI, 색상 경계 보정 전 2px 내용 실루엣
//! silhouette_raw_match_percent. 13쪽 중 1쪽 Native Skia 100.00%, fresh WASM 100.00%.
//! 전쪽 최저 Native 99.93%, fresh WASM 99.93%.
//! 근거 mydocs/verification/afterschool/native.tsv 및 mydocs/verification/afterschool/wasm.tsv.
//! 원본 1쪽의 쪽 번호 제어 줄과 제목 표 줄은 저장 원점이 700 HU 떨어진다.
//! 독립 Print에서 두 표 사이에는 바깥 여백만 남고 제어 줄은 별도로 쌓이지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn collect_tables(node: &RenderNode, tables: &mut Vec<(String, f64, f64)>) {
    if let RenderNodeType::Table(_) = &node.node_type {
        let mut text = String::new();
        let mut stack = vec![node];
        while let Some(child) = stack.pop() {
            if let RenderNodeType::TextRun(run) = &child.node_type {
                text.push_str(&run.text);
            }
            stack.extend(child.children.iter().rev());
        }
        tables.push((text, node.bbox.y, node.bbox.y + node.bbox.height));
        return;
    }
    for child in &node.children {
        collect_tables(child, tables);
    }
}

#[test]
fn reclaimed_anchor_keeps_title_and_department_in_one_flow() {
    let bytes = include_bytes!("../../samples/afterschool/1030205.hwp");
    let mut core = DocumentCore::from_bytes(bytes).expect("방과후학교 기본 계획");
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 13);
    let tree = core.build_page_render_tree(0).expect("첫 쪽");
    let mut tables = Vec::new();
    collect_tables(&tree.root, &mut tables);
    for (index, label) in [
        "2023년 방과후학교 기본 계획(개요)",
        "방과후교육과 방과후교육담당",
        "용어 정의",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(tables[index].0, *label);
        assert_eq!(tables.iter().filter(|t| t.0 == *label).count(), 1);
    }
    let gap = tables[1].1 - tables[0].2;
    // 독립 Print의 두 띠 사이 여백은 원본의 빈 제어 줄 한 줄보다 좁다.
    assert!(gap > 0.0 && gap < 700.0 * 96.0 / 7200.0, "표 간격 {gap}");
    assert!(tables[1].2 < tables[2].1);
}
