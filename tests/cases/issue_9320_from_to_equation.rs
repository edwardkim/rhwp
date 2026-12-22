//! 한컴 2020에서 재저장하고 독립 인쇄한 FROM/TO 문법 8행의 표시를 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

#[test]
fn from_to_are_operator_limits_or_end_of_expression() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9320/from-to-hancom2020.hwp");
    let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.page_count(), 1);
    let svg = doc.render_page_svg_native(0).unwrap();
    let xml = roxmltree::Document::parse(&svg).unwrap();
    let text: String = xml
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| node.text())
        .collect();
    assert_eq!(text, "(1)a(2)a(3)x+1(4)(5)ab(6)a(7)∑bc(8)∑ni=1x");
}
