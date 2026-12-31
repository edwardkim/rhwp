//! 관계형(표 순서·포함 내용·간격) 및 고정형(쪽수). 문서 이슈 #1251.
//! 주석 갱신 2026-12-31 01:54 KST. 직전 파일 변경은 2026-12-21T15:13:53+09:00의 80adaa0cb5이다.
//! 2026-12-30~31 코드 792070911e, visual_sweep.py --silhouette-only --compat 2024, 96 DPI,
//! 보정 전 2px 실루엣(silhouette_raw_match_percent), Native / fresh WASM 순서다.
//! 기준 pdf/afterschool/1030205-2024.pdf(한글 2024 13.0.0.4225 Print).
//! 1쪽 100.00% / 100.00%, 전체 13쪽 최저 99.91%(3쪽) / 99.88%(3쪽).
//! 증거 mydocs/pr/assets/docs1251/{native,wasm}/ 의 TSV 와 PNG.
//! 원본 1쪽의 쪽 번호 제어 줄과 제목 표 줄은 저장 원점이 700 HU 떨어지고, 인쇄본도 그 간격을 둔다.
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
fn control_line_keeps_title_and_department_in_one_flow() {
    let bytes = include_bytes!("../../samples/afterschool/1030205.hwp");
    let mut core = DocumentCore::from_bytes(bytes).expect("방과후학교 기본 계획");
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 13);
    let tree = core.build_page_render_tree(0).expect("첫 쪽");
    let lines = &core.document().sections[0].paragraphs[0].line_segs;
    assert_eq!((lines[0].vertical_pos, lines[1].vertical_pos), (0, 700));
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
    // 제목 표는 쪽 번호 제어 줄(700 HU) 아래의 저장 원점에 바깥 위 여백 141 HU 를 더해 놓인다.
    // 본문 위끝은 위 여백과 머리말 영역이다. 13.0.0.4225 인쇄본의 표 위 괘선은 98.6px 다.
    let page = &core.document().sections[0].section_def.page_def;
    let body = f64::from(page.margin_top + page.margin_header) * 96.0 / 7200.0;
    let title = body + f64::from(lines[1].vertical_pos + 141) * 96.0 / 7200.0;
    assert!((tables[0].1 - title).abs() < 0.1, "{} {title}", tables[0].1);
    let gap = tables[1].1 - tables[0].2;
    // 독립 Print의 두 띠 사이 여백은 원본의 빈 제어 줄 한 줄보다 좁다.
    assert!(gap > 0.0 && gap < 700.0 * 96.0 / 7200.0, "표 간격 {gap}");
    assert!(tables[1].2 < tables[2].1);
}
