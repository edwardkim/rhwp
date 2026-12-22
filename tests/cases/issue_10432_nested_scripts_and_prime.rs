//! [고정형] 한컴 2024 Print의 중첩 첨자 기준선과 수식 기호/연산자 간격.
//! 근거: pdf/issue10432/equations-2024.pdf (96dpi 상대 글리프 원점).

use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;

fn origin(node: roxmltree::Node<'_, '_>) -> (f64, f64) {
    if let Some(matrix) = node.attribute("transform") {
        let components: Vec<f64> = matrix
            .strip_prefix("matrix(")
            .unwrap()
            .strip_suffix(')')
            .unwrap()
            .split_whitespace()
            .map(|value| value.parse().unwrap())
            .collect();
        (components[4], components[5])
    } else {
        (
            node.attribute("x").unwrap().parse().unwrap(),
            node.attribute("y").unwrap().parse().unwrap(),
        )
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 0.24,
        "actual {actual}, Hancom {expected}"
    );
}

#[test]
fn nested_scripts_prime_and_style_boundaries_match_printed_origins() {
    let doc = DocumentCore::from_bytes(include_bytes!("../../samples/issue10432/equations.hwpx"))
        .unwrap();
    assert_eq!(doc.page_count(), 1);
    let svg = doc
        .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
        .unwrap();
    let xml = roxmltree::Document::parse(&svg).unwrap();
    let formulas: Vec<_> = xml
        .descendants()
        .filter(|node| {
            node.has_tag_name("g")
                && node
                    .attribute("transform")
                    .is_some_and(|transform| transform.starts_with("translate("))
        })
        .map(|group| {
            group
                .descendants()
                .filter(|node| node.has_tag_name("text"))
                .collect::<Vec<_>>()
        })
        .filter(|glyphs| !glyphs.is_empty())
        .collect();
    assert_eq!(formulas.len(), 21);
    for (index, expected) in [(8, 4.63), (9, 5.12)] {
        let glyphs = &formulas[index];
        close(origin(glyphs[1]).1 - origin(glyphs[0]).1, expected);
    }
    let superscripts = &formulas[11];
    close(origin(superscripts[0]).1 - origin(superscripts[1]).1, 7.83);
    close(origin(superscripts[1]).1 - origin(superscripts[2]).1, 4.95);
    close(origin(superscripts[2]).1 - origin(superscripts[3]).1, 3.36);
    for (index, expected, paren_index, distance) in [
        (12, "″", 2, 15.04),
        (13, "″′", 3, 19.03),
        (14, "″″", 3, 20.95),
        (15, "″", 2, 15.04),
    ] {
        let glyphs = &formulas[index];
        assert_eq!(
            glyphs[1..paren_index]
                .iter()
                .map(|node| node.text().unwrap())
                .collect::<String>(),
            expected
        );
        assert_eq!(glyphs[paren_index].text(), Some("("));
        close(
            origin(glyphs[paren_index]).0 - origin(glyphs[0]).0,
            distance,
        );
    }
    // rm/it 앞의 연산자 문맥은 정체 구간에 전파하지 않는다.
    let italic = &formulas[20];
    close(origin(italic[2]).0 - origin(italic[0]).0, 14.24);
    let roman = &formulas[17];
    close(origin(roman[2]).0 - origin(roman[0]).0, 24.13);
}
