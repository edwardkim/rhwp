//! [관계형·고정형] 첨자 뒤 괄호 간격, 수식의 저장 줄과 글자 테두리의 점유.
//! 주석 갱신 2026-12-13 06:48:28 KST. 직전 파일 변경 3d3be6b3755aaf69172bb3c862d220e4f211affa (2026-12-13 05:31:39 +0900).
//! 2026-12-13 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px 내용 실루엣.
//! paren-five-none-2020.hwp 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 98.91%.
//! paren-five-none.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! paren-repeat-none-2020.hwp 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 99.90%.
//! paren-repeat-none.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! grid-border.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! grid-border-010.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! repro_sup_paren_gap.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! paren-control.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/rionhwang0-20261213/maintainer.tsv 및 같은 폴더의 print-receipts.json.
//!
//! 같은 폴더의 repeated-origins.tsv에 표시한 M00~M10의 괄호 원점 차이를 검사한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn layout_of(script: &str) -> LayoutBox {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_equation_native(0, 0, 0, script, 1100, 0)
        .unwrap();
    for control in &mut doc.document_mut().sections[0].paragraphs[0].controls {
        if let Control::Equation(equation) = control {
            equation.font_name = "HYhwpEQ".to_string();
        }
    }
    let tree = doc.build_page_render_tree(0).unwrap();
    fn find(node: &RenderNode) -> Option<LayoutBox> {
        if let RenderNodeType::Equation(equation) = &node.node_type {
            return Some((*equation.layout_box).clone());
        }
        node.children.iter().find_map(find)
    }
    find(&tree.root).expect("수식 노드")
}

/// 실제 배치 트리에서 여는 괄호 또는 닫는 괄호의 상대 원점을 pt로 읽는다.
fn parens(script: &str, closing: bool) -> Vec<f64> {
    fn collect(node: &LayoutBox, start: f64, closing: bool, out: &mut Vec<f64>) {
        let x = start + node.x;
        let symbol = match &node.kind {
            LayoutKind::Row(items) => {
                for item in items {
                    collect(item, x, closing, out);
                }
                return;
            }
            LayoutKind::HancomGlyphs(run) => run.glyphs.as_str(),
            LayoutKind::Symbol(s) | LayoutKind::MathSymbol(s) => s.as_str(),
            _ => return,
        };
        if matches!(
            (closing, symbol),
            (false, "(" | "\u{e044}") | (true, ")" | "\u{e045}")
        ) {
            out.push(x);
        }
    }
    let layout = layout_of(script);
    let mut out = Vec::new();
    collect(&layout, 0.0, closing, &mut out);
    for origin in &mut out {
        *origin *= 11.0 / layout.font_size;
    }
    out
}

/// 독립 PDF의 원점은 약 0.12pt 격자에 기록된다. 두 원점의 차이에 한 격자를 허용한다.
fn compare(script: &str, distance: f64, printed: f64) {
    assert!(
        (distance - printed).abs() <= 0.12,
        "{script}: {distance}pt, 한컴 {printed}pt"
    );
}

#[test]
fn repeated_parens_keep_printed_advances_after_each_script_kind() {
    for (script, count, printed, closing) in [
        (
            "x ^ {2} ( x ^ {2} ( x ^ {2} ( x ^ {2} ( x ^ {2} ( x - 4 ) ) ) ) )",
            5,
            69.202 - 10.794,
            111.300 - 96.308,
        ),
        (
            "x _ {i} ( x _ {i} ( x _ {i} ( x _ {i} ( x _ {i} ( x ) ) ) ) )",
            5,
            61.647 - 9.355,
            87.193 - 72.201,
        ),
        (
            "x _ {i} ^ {2} ( x _ {i} ^ {2} ( x _ {i} ^ {2} ( x - 1 ) ) )",
            3,
            39.938 - 10.794,
            74.600 - 67.044,
        ),
        (
            "x ( x ( x ( x ( x ( x - 4 ) ) ) ) )",
            5,
            48.814 - 6.716,
            90.911 - 75.919,
        ),
    ] {
        let open = parens(script, false);
        let close = parens(script, true);
        assert_eq!(open.len(), count, "{script}");
        assert_eq!(close.len(), count, "{script}");
        compare(script, open[count - 1] - open[0], printed);
        // 연속된 닫는 괄호끼리는 자동 간격을 다시 예약하지 않는다.
        assert!(close[0] > open[count - 1]);
        compare(script, close[count - 1] - close[0], closing);
    }
}

#[test]
fn closing_parens_after_scripts_share_the_printed_boundary() {
    let script = "( x ^ {2} ) + ( x ^ {2} ) + ( x ^ {2} ) + ( x ^ {2} )";
    let close = parens(script, true);
    assert_eq!(close.len(), 4);
    compare(script, close[3] - close[0], 103.504 - 14.512);
}

#[test]
fn explicit_script_spaces_keep_their_own_advance() {
    let adjacent = parens("x ^ {2} ( x - 4 )", false)[0];
    for (script, printed) in [("x ^ {2} ` ( x )", 11.874), ("x ^ {2} ~ ( x )", 15.951)] {
        let spaced = parens(script, false);
        assert_eq!(spaced.len(), 1);
        compare(script, spaced[0] - adjacent, printed - 10.794);
    }
}

#[test]
fn stored_inline_formula_rows_keep_label_order_and_vertical_advance() {
    // 본문보다 큰 수식이 섞인 한컴 저장 HWP에서 문단 표지가 이동하면
    // 글자만으로 저장 줄을 무효화했거나 조합 중 줄을 줄인 것이다.
    let hwp = include_bytes!("../../samples/issue10149/paren-repeat-none-2020.hwp");
    let doc = DocumentCore::from_bytes(hwp).unwrap();
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let labels: Vec<_> = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["text"].as_str().is_some_and(|s| s.starts_with("[M")))
        .collect();
    assert_eq!(labels.len(), 12);
    let first = labels[0]["y"].as_f64().unwrap();
    // 한컴 2020의 첫·마지막 기준선 109.321→307.104pt. 모든 이웃 줄은
    // 같은 서체·높이이며 저장 단위에서 1,800 HU씩 전진한다.
    for (index, label) in labels.iter().enumerate() {
        assert_eq!(
            label["text"].as_str().unwrap().trim(),
            format!("[M{index:02}]")
        );
        assert_eq!(label["paraIdx"], index);
        let dy = label["y"].as_f64().unwrap() - first;
        let expected = (307.104 - 109.321) * 96.0 / 72.0 * index as f64 / 11.0;
        assert!(
            (dy - expected).abs() <= 1.0,
            "문단 {index}: {dy} vs {expected}"
        );
    }
}

#[test]
fn character_border_follows_text_and_inline_equations_to_the_end_of_the_style() {
    use rhwp::model::style::BorderLineType;
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn rows<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            out.push(node);
        }
        for child in &node.children {
            rows(child, out);
        }
    }

    let core =
        rhwp::DocumentCore::from_bytes(include_bytes!("../../samples/issue10149/grid-border.hwpx"))
            .unwrap();
    let fills = &core.document().doc_info.border_fills;
    // 빈 요소 둘, 같은 내용의 시작·종료 쌍, 부분 정의, 명시 NONE, 명시 SOLID.
    assert_eq!(fills.len(), 6);
    for i in [0, 1, 2, 5] {
        assert!(fills[i].borders.iter().all(|edge| {
            edge.line_type == BorderLineType::Solid && edge.width == 1 && edge.color == 0
        }));
    }
    assert_eq!(fills[3].borders[0].line_type, BorderLineType::None);
    assert_eq!(fills[3].borders[1], fills[5].borders[1]);
    assert!(fills[4]
        .borders
        .iter()
        .all(|edge| edge.line_type == BorderLineType::None));
    let page = core.build_page_render_tree(0).unwrap();
    let mut lines = Vec::new();
    rows(&page.root, &mut lines);
    let expected = [4, 4, 4, 3, 0, 4, 4, 4, 4, 4, 4];
    assert_eq!(lines.len(), expected.len());
    for (i, (line, count)) in lines.iter().zip(expected).enumerate() {
        let edges: Vec<_> = line
            .children
            .iter()
            .filter_map(|n| match &n.node_type {
                RenderNodeType::Line(edge) => Some(edge),
                _ => None,
            })
            .collect();
        assert_eq!(edges.len(), count, "글줄 {i}");
        if count == 0 {
            continue;
        }
        let right = edges.iter().map(|edge| edge.x2).reduce(f64::max).unwrap();
        for eq in line
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::Equation(_)))
        {
            assert!(
                right > eq.bbox.x + eq.bbox.width,
                "수식 오른쪽 여백 누락, 글줄 {i}"
            );
        }
        if i == 10 {
            let tail = line.children.iter().find(|n| matches!(&n.node_type,RenderNodeType::TextRun(run) if run.text.contains('R'))).unwrap();
            assert!(
                right < tail.bbox.x + tail.bbox.width,
                "다음 글자 모양까지 테두리가 번짐"
            );
        }
    }
}

#[test]
fn bordered_text_and_equation_rows_advance_by_their_own_ink() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn origins(node: &RenderNode, out: &mut Vec<f64>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            out.push(node.bbox.y);
        }
        for child in &node.children {
            origins(child, out);
        }
    }
    // 한컴 2020 저장본 7~9행의 원점 차이다. 7행에는 글자만, 8행에는 수식만 있다.
    for (bytes, advance) in [
        (
            &include_bytes!("../../samples/issue10149/grid-border.hwpx")[..],
            [1706, 1853],
        ),
        (
            &include_bytes!("../../samples/issue10149/grid-border-010.hwpx")[..],
            [1688, 1844],
        ),
    ] {
        let core = rhwp::DocumentCore::from_bytes(bytes).unwrap();
        let page = core.build_page_render_tree(0).unwrap();
        let mut y = Vec::new();
        origins(&page.root, &mut y);
        assert_eq!(y.len(), 11);
        // 두 줄의 개별 반올림 허용 오차 안에 숨는 누적 누락도 확인한다.
        let total_hu = advance[0] + advance[1];
        assert!((y[8] - y[6] - f64::from(total_hu) * 96.0 / 7200.0).abs() < 1.0);
        for (idx, hu) in advance.into_iter().enumerate() {
            let delta = y[idx + 7] - y[idx + 6];
            assert!((delta - f64::from(hu) * 96.0 / 7200.0).abs() < 1.0);
        }
    }
}
