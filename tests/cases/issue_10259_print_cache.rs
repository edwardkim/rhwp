//! 관계형·고정형. #10259 화면 표시 옵션과 인쇄 쪽 트리의 격리·재사용을 검사한다.
//! 주석 갱신 2026-12-13T11:22:00+09:00.
//! 빈 문서에 그림·문단·표를 삽입하고 같은 내용의 SVG와 쪽 트리 작업량을 비교한다.
//! 실물 문서의 인쇄 좌표나 픽셀을 판정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::{thread_page_tree_builds, WorkCounters};
use rhwp::paint::RenderProfile;
use rhwp::wasm_api::HwpDocument;

fn blank() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc
}

fn print_svg(doc: &HwpDocument, page: u32) -> String {
    doc.render_page_svg_layer_with_profile_native(page, RenderProfile::Print)
        .unwrap()
}

#[test]
fn print_and_high_quality_share_pictures_hidden_on_screen() {
    let mut doc = blank();
    doc.insert_picture_native(
        0,
        0,
        0,
        &[],
        include_bytes!("../../assets/logo/logo-16.png"),
        4000,
        4000,
        16,
        16,
        "png",
        "그림",
        None,
        None,
    )
    .unwrap();
    let print = print_svg(&doc, 0);
    assert!(print.contains("<image"));
    doc.set_show_pictures(false);
    let hidden = doc.render_page_svg_native(0).unwrap();
    assert!(!hidden.contains("<image"));

    let builds = thread_page_tree_builds();
    let work = WorkCounters::current();
    let fonts = doc.get_page_paint_font_requests_native(0).unwrap();
    assert_eq!(thread_page_tree_builds() - builds, 1);
    assert_eq!(print_svg(&doc, 0), print);
    doc.build_page_layer_tree_shared_with_profile(0, RenderProfile::HighQuality)
        .unwrap();
    assert_eq!(doc.get_page_paint_font_requests_native(0).unwrap(), fonts);
    assert_eq!(doc.render_page_svg_native(0).unwrap(), hidden);
    assert_eq!(thread_page_tree_builds() - builds, 1);
    assert_eq!(WorkCounters::current().since(work).page_tree_copies, 0);

    doc.set_show_pictures(true);
    let builds = thread_page_tree_builds();
    assert!(doc.render_page_svg_native(0).unwrap().contains("<image"));
    assert_eq!(print_svg(&doc, 0), print);
    assert_eq!(thread_page_tree_builds() - builds, 1);
}

#[test]
fn prefix_scan_keeps_the_requested_page_and_a_failed_lookup_does_not_replace_it() {
    let mut doc = blank();
    doc.insert_page_break_native(0, 0, 0).unwrap();
    doc.insert_page_break_native(0, 1, 0).unwrap();
    doc.insert_text_native(0, 2, 0, "X").unwrap();
    assert_eq!(doc.page_count(), 3);
    let print = print_svg(&doc, 2);

    doc.set_show_control_codes(true);
    let builds = thread_page_tree_builds();
    let fonts = doc.get_page_paint_font_requests_native(2).unwrap();
    assert_eq!(print_svg(&doc, 2), print);
    assert_eq!(doc.get_page_paint_font_requests_native(2).unwrap(), fonts);
    // 글꼴 조회로 만든 마지막 쪽에 선행 채움 검사 두 쪽만 더한다.
    assert_eq!(thread_page_tree_builds() - builds, 3);
    assert!(doc.get_page_paint_font_requests_native(3).is_err());
    assert!(doc.get_show_control_codes());
    let builds = thread_page_tree_builds();
    assert_eq!(doc.get_page_paint_font_requests_native(2).unwrap(), fonts);
    assert_eq!(thread_page_tree_builds(), builds);

    // 다른 쪽을 직접 요청하면 최근 한 쪽만 남긴다.
    doc.get_page_paint_font_requests_native(0).unwrap();
    assert_eq!(doc.get_page_paint_font_requests_native(2).unwrap(), fonts);
    assert_eq!(thread_page_tree_builds() - builds, 2);
    doc.insert_text_native(0, 2, 1, "Y").unwrap();
    let updated = print_svg(&doc, 2);
    assert_ne!(updated, print);
    doc.set_show_control_codes(false);
    assert_eq!(print_svg(&doc, 2), updated);
}

#[test]
fn focused_cell_screen_patch_rebuilds_the_separate_print_tree() {
    let mut doc = blank();
    let table: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, para, ctrl, 0, 0, 0, "A")
        .unwrap();
    doc.set_show_pictures(false);
    doc.render_page_svg_native(0).unwrap();
    let initial = print_svg(&doc, 0);

    let edit = doc
        .insert_text_in_cell_native_deferred_pagination(0, para, ctrl, 0, 0, 1, "V")
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&edit).unwrap();
    assert_eq!(result["focusedPageTreePatched"], true, "{edit}");
    let builds = thread_page_tree_builds();
    let updated = print_svg(&doc, 0);
    assert_ne!(updated, initial);
    doc.get_page_paint_font_requests_native(0).unwrap();
    assert_eq!(thread_page_tree_builds() - builds, 1);
    doc.set_show_pictures(true);
    assert_eq!(print_svg(&doc, 0), updated);
}
