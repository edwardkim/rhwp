//! 한컴 2024 Print의 빈 그룹·인용문과 복구 첨자 (#10122).
use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;

fn glyph_origin(node: roxmltree::Node<'_, '_>) -> (f64, f64) {
    let matrix = node.attribute("transform").unwrap();
    let values: Vec<f64> = matrix
        .trim_start_matches("matrix(")
        .trim_end_matches(')')
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    (values[4], values[5])
}

#[test]
fn restored_lower_scripts_keep_their_order_and_baselines() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue10122/controls.hwpx")).unwrap();
    let svg = doc
        .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
        .unwrap();
    let xml = roxmltree::Document::parse(&svg).unwrap();
    let formulas: Vec<Vec<_>> = xml
        .descendants()
        .filter(|n| {
            n.has_tag_name("g")
                && n.attribute("transform")
                    .is_some_and(|a| a.starts_with("translate("))
        })
        .map(|g| {
            g.descendants()
                .filter(|n| n.has_tag_name("text"))
                .collect::<Vec<_>>()
        })
        .filter(|g| !g.is_empty())
        .collect();
    assert_eq!(formulas.len(), 10);
    // controls-2024.pdf의 HYhwpEQ U+E046은 원 글꼴이 없는 SVG에서 빼기 기호(U+2212)로 표시된다.
    for (index, expected) in [
        (0, "a1+b−72c12"),
        (1, "a1+b2−72c"),
        (2, "36x12−72b"),
        (5, "36x+9y12"),
        (6, "36x1y2−72b"),
        (7, "36x−72b+3c12"),
        (8, "36x−72b15z2"),
        (9, "36x−72b+5z12"),
    ] {
        let glyphs = &formulas[index];
        assert_eq!(
            glyphs.iter().map(|n| n.text().unwrap()).collect::<String>(),
            expected
        );
    }
    let row = &formulas[8];
    let base = glyph_origin(row[2]);
    let lower = glyph_origin(row[6]);
    let original = glyph_origin(row[7]);
    let next = glyph_origin(row[8]);
    let upper = glyph_origin(row[10]);
    assert!((lower.1 - base.1 - 3.52).abs() < 0.3);
    assert!((original.1 - lower.1).abs() < 0.1);
    assert!((next.1 - lower.1 - 10.39).abs() < 0.5);
    assert!((upper.0 - next.0).abs() < 0.1);
    assert!(upper.1 < base.1);
    assert!((base.1 - 14.66).abs() < 0.3);
}
