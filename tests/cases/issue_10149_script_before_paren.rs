//! [관계형·고정형] 첨자 뒤의 괄호 간격과 한컴 저장본의 글줄 전진.
//! 주석 갱신 2026-12-13 05:26:25 KST. 직전 파일 변경 291464082f1a1e2f9b64534ff3c5f34dc92f8af6 (2026-12-12 21:51:11 +0900).
//! 2026-12-13 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px 내용 실루엣.
//! paren-five-none HWP 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 98.91%.
//! paren-five-none HWPX 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! paren-repeat-none HWP 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 99.90%.
//! paren-repeat-none HWPX 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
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
            return Some(equation.layout_box.clone());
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
