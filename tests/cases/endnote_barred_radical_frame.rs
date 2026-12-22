//! 관계형 검사. 미주에서 두 근호의 위첨자와 앞뒤 글줄 간격을 비교한다.
//! 주석 갱신 2026-12-22T10:26:43+09:00.
//! 같은 원본의 2026-12-22 선행 측정. 한컴 2024 Print와 PDFium 96 DPI, 반경 2px의 보정 전 실루엣을 비교했다.
//! 21쪽 Native 98.92499%, fresh WASM 99.06949%. 전 24쪽 최저는 각각 98.04287%, 98.03191%다.
//! 입력은 `tests/fixtures/verified_exam_source_pages.tsv`의 all-11이다.
//! 인쇄 기록은 `mydocs/pr/archives/pr_7600_review_impl.md`의 input-07에 있다.
//! 한컴 Print의 9pt 본문에서 앞뒤 기준선 간격은 31.68pt다.
//! 윗줄 항의 프라임과 지수 간격은 5.76pt이고 숫자와 지수 간격은 3.96pt다.
//! 크기별 보조 대조는 `pdf/pr7600-equation-font-frame-diagnostic/radical-font-frame-roles-hcr-print-2020.pdf`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn lines<'a>(node: &'a RenderNode, out: &mut Vec<(&'a RenderNode, f64)>) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        out.push((node, node.bbox.y + line.baseline));
    }
    for child in &node.children {
        lines(child, out);
    }
}

fn rises(value: &LayoutBox, out: &mut Vec<f64>) {
    match &value.kind {
        LayoutKind::Row(items) => {
            for item in items {
                rises(item, out);
            }
        }
        LayoutKind::FontStyle { body, .. } | LayoutKind::Sqrt { body, .. } => rises(body, out),
        LayoutKind::Superscript { base, sup } => {
            rises(base, out);
            out.push(base.y + base.baseline - (sup.y + sup.baseline));
        }
        _ => {}
    }
}

#[test]
fn barred_powers_share_one_radical_frame_without_moving_plain_powers() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/3-09월_교육_통합_2024-미주사이20.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    let page = core.build_page_render_tree(20).unwrap();
    let mut rows = Vec::new();
    lines(&page.root, &mut rows);
    // 두 번째 지수는 앞의 전체 그룹에 결합한다. 원본 스크립트와 각 항의
    // 소유 관계를 유지한 채 같은 높이의 두 윗줄 위에 표시되어야 한다.
    let script = "=sqrt { rm {bar { AF prime}}^2 -{bar { AF}}}^2 }";
    let target = rows
        .windows(3)
        .find(|rows| {
            rows[1].0.children.iter().any(|child|
            matches!(&child.node_type, RenderNodeType::Equation(eq) if eq.script.trim() == script))
        })
        .expect("미주 25의 두 번째 풀이 줄");
    let equations: Vec<_> = target[1]
        .0
        .children
        .iter()
        .filter_map(|child| match &child.node_type {
            RenderNodeType::Equation(eq) => Some(eq),
            _ => None,
        })
        .collect();
    assert_eq!(equations.len(), 4);
    assert_eq!(equations[1].script.trim(), script);
    assert_eq!(equations[2].script.trim(), "=sqrt {  5^2 - 3^2}");
    let size = equations[1].font_size;
    assert_eq!(size, equations[2].font_size);
    // 정본 0.12pt 격자에서 양쪽 기준선에 걸리는 반올림 오차를 허용한다.
    let check_interval = |px: f64, pt: f64| {
        let relative = px / size;
        assert!(
            (relative - pt / 9.0).abs() < 0.24 / 9.0,
            "9pt 환산 간격이 {}pt, 정본 {pt}pt",
            relative * 9.0
        );
    };
    for (eq, expected) in [(equations[1], 5.76), (equations[2], 3.96)] {
        let mut shifts = Vec::new();
        rises(&eq.layout_box, &mut shifts);
        assert_eq!(shifts.len(), 2);
        assert!((shifts[0] - shifts[1]).abs() < 0.01);
        check_interval(shifts[0], expected);
    }
    check_interval(target[2].1 - target[0].1, 31.68);
}
