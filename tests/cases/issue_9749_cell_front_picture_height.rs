//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9749, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9749/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9749/wasm/silhouette.tsv.
//!
//! #9749: the picture's anchor does not imply that it reserves cell height.
use rhwp::{
    model::{control::Control, shape::TextWrap},
    DocumentCore,
};

fn table(doc: &DocumentCore) -> &rhwp::model::table::Table {
    match &doc.document().sections[0].paragraphs[1].controls[0] {
        Control::Table(table) => table,
        _ => panic!("source table missing"),
    }
}

#[test]
fn picture_in_front_of_cell_text_preserves_the_saved_cell_height() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue9749/t3x3.hwpx")).unwrap();
    let source_height = table(&doc).cells[4].height;
    assert_eq!(source_height, 282);
    doc.insert_picture_in_cell_native(
        0,
        1,
        1,
        &[(0, 4, 0)],
        include_bytes!("../../samples/issue9749/sign_blue.png"),
        2835,
        1417,
        100,
        50,
        "png",
        "sign",
        None,
        None,
    )
    .unwrap();
    doc.set_cell_picture_properties_by_path_native(0, 1, r#"[{"controlIndex":0,"cellIndex":4,"cellParaIndex":0}]"#, 0, r#"{"treatAsChar":false,"textWrap":"InFrontOfText","horzRelTo":"Para","vertRelTo":"Para","horzOffset":500,"vertOffset":200}"#).unwrap();
    for _ in 0..3 {
        let cell = &table(&doc).cells[4];
        assert_eq!(cell.height, source_height);
        let Control::Picture(pic) = &cell.paragraphs[0].controls[0] else {
            panic!("picture missing")
        };
        assert_eq!(pic.common.text_wrap, TextWrap::InFrontOfText);
        assert!(!pic.common.treat_as_char);
        assert!(pic.common.flow_with_text);
        doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    }
}
