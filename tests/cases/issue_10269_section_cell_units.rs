//! 관계형. #1949 공개 표를 두 구역에 배치하고 셀 편집 전후 같은 구역의 조판 작업량을 잰다.
//! 주석 갱신 2026-12-13. 합성한 입력에서 SVG를 자체 대조하므로 실물 인쇄본 좌표는 고정하지 않는다.
use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::DocumentCore;

#[test]
fn an_edit_in_the_second_section_keeps_the_first_giant_cell_warm() {
    let bytes = std::fs::read("samples/issue1949_giant_cell_nested_tables_perf.hwpx").unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let mut doc = core.document().clone();
    assert_eq!(doc.sections.len(), 1);
    doc.sections.push(doc.sections[0].clone());
    core.set_document(doc);
    let before = WorkCounters::current();
    let original = core.render_page_svg_native(5).unwrap();
    let initial = WorkCounters::current().since(before).cell_unit_paragraphs;
    eprintln!("cold {initial}");
    assert!(initial >= 2507);
    core.insert_text_in_cell_native(1, 0, 2, 2, 5, 130, "1")
        .unwrap();
    let after = WorkCounters::current();
    assert!(original == core.render_page_svg_native(5).unwrap());
    let repeated = WorkCounters::current().since(after).cell_unit_paragraphs;
    eprintln!("repeated {repeated}");
    assert!(
        repeated < 2507,
        "unchanged giant cell was rebuilt ({repeated})"
    );
    core.delete_text_in_cell_native(1, 0, 2, 2, 5, 130, 1)
        .unwrap();
    let after_delete = WorkCounters::current();
    assert!(original == core.render_page_svg_native(5).unwrap());
    let repeated = WorkCounters::current()
        .since(after_delete)
        .cell_unit_paragraphs;
    eprintln!("after delete {repeated}");
    assert!(repeated < 2507);
    core.clear_render_caches();
    assert!(original == core.render_page_svg_native(5).unwrap());
}

#[test]
fn mixed_body_heights_require_a_fresh_cell_measurement() {
    let bytes = std::fs::read("samples/issue1949_giant_cell_nested_tables_perf.hwpx").unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let mut doc = core.document().clone();
    doc.sections.push(doc.sections[0].clone());
    doc.sections[1].section_def.page_def.height += 10_000;
    core.set_document(doc);
    let original = core.render_page_svg_native(5).unwrap();
    core.insert_text_in_cell_native(1, 0, 2, 2, 5, 130, "1")
        .unwrap();
    let after = WorkCounters::current();
    assert!(original == core.render_page_svg_native(5).unwrap());
    let measured = WorkCounters::current().since(after).cell_unit_paragraphs;
    eprintln!("different heights {measured}");
    assert!(measured >= 2507);
}
