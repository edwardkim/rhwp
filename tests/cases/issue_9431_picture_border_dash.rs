//! 고정형 회귀(#9431): 그림 테두리 파선(선 종류 3)의 Print 반복 구간.
//! 주석 갱신: 2026-12-24 21:34 KST (+0900). 새 파일이라 직전 커밋이 없다.
//! 측정일 2026-12-24. Native/fresh WASM Visual Sweep은 실행하지 않아 raw 일치율이 없다. 쪽의 절대
//! 좌표나 쪽수는 고정하지 않고, 아래 인쇄본의 벡터 연산에서 읽은 반복 구간만 기대값으로 둔다.
//!
//! 한컴 Print는 1/600 inch로 반올림한 pen 굵기의 3배를 긋고 1배를 띄운다. 벡터 연산 실측:
//! - `pdf/hwpx/korean-public-institutions/mogef-family-announcement-2026-hwpx-2020.pdf` 4쪽:
//!   28 HWPUNIT, pen 2, 6 잉크·2 공백.
//! - `pdf/issue3239/evaluation_form_200dpi_scan-2020.pdf` 1쪽: 34 HWPUNIT, pen 3, 9 잉크·3 공백.
//!
//! 다른 굵기는 같은 비율로 늘린 값이며 인쇄로 확인하지 않았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RectangleNode, RenderNode, RenderNodeType};
use rhwp::renderer::StrokeDash;

fn borders(node: &RenderNode, out: &mut Vec<RectangleNode>) {
    if let RenderNodeType::Rectangle(rect) = &node.node_type {
        if rect.picture_border {
            out.push(rect.clone());
        }
    }
    for child in &node.children {
        borders(child, out);
    }
}

#[test]
fn dashed_picture_border_repeats_three_pens_on_and_one_off() {
    let unit = 96.0 / 600.0;
    for (name, page, width, pattern) in [
        (
            "hwpx/korean-public-institutions/mogef-family-announcement-2026.hwpx",
            3,
            28,
            [6.0, 2.0],
        ),
        (
            "issue3239/evaluation_form_200dpi_scan.hwp",
            0,
            34,
            [9.0, 3.0],
        ),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples")
            .join(name);
        let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let tree = core.build_page_render_tree(page).unwrap();
        let mut found = Vec::new();
        borders(&tree.root, &mut found);
        let dashed: Vec<_> = found
            .iter()
            .filter(|rect| rect.picture_border_width_hu == Some(width))
            .collect();
        assert!(!dashed.is_empty(), "{name} 그림 테두리");
        for rect in dashed {
            let StrokeDash::Explicit(values) = rect.style.stroke_dash else {
                panic!("{name} {:?}", rect.style.stroke_dash);
            };
            for (value, expected) in values.iter().zip(pattern) {
                assert!((value / unit - expected).abs() < 1e-9, "{name} {values:?}");
            }
            assert_eq!(values[2..], [0.0; 4]);
        }
        // SVG는 확정한 px 구간을 그대로 쓴다.
        let svg = core.render_page_svg_native(page).unwrap();
        let px: Vec<f64> = pattern.iter().map(|value| value * unit).collect();
        let written = svg
            .split("stroke-dasharray=\"")
            .skip(1)
            .filter_map(|rest| {
                rest[..rest.find('"')?]
                    .split(' ')
                    .map(|value| value.parse::<f64>().ok())
                    .collect::<Option<Vec<_>>>()
            })
            .any(|values| {
                values.len() == 2 && values.iter().zip(&px).all(|(a, b)| (a - b).abs() < 1e-9)
            });
        assert!(written, "{name} SVG 파선 구간 {px:?}");
    }
}
