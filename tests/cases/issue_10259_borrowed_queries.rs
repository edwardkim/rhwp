//! 관계형·고정형. 같은 문서의 반복 조회 결과와 쪽 트리 생성·복사 횟수를 함께 검사한다.
//! 주석 갱신 2026-12-13T11:11:02+09:00.
//! 빈 문서에 본문·표·꼬리말을 삽입해 편집 좌표 조회의 작업량만 검사한다.
//! 실물 쪽의 절대 좌표나 인쇄 출력을 고정하지 않아 Native·fresh WASM raw 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::{thread_page_tree_builds, WorkCounters};
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

fn blank() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc
}

fn assert_warm_query(read: impl FnOnce()) {
    let builds = thread_page_tree_builds();
    let before = WorkCounters::current();
    read();
    assert_eq!(thread_page_tree_builds(), builds);
    assert_eq!(WorkCounters::current().since(before).page_tree_copies, 0);
}

#[test]
fn body_queries_share_the_page_used_by_the_caret() {
    let mut doc = blank();
    doc.insert_text_native(0, 0, 0, "가나다").unwrap();
    let caret = doc.get_cursor_rect_native(0, 0, 1).unwrap();
    let point: Value = serde_json::from_str(&caret).unwrap();
    let x = point["x"].as_f64().unwrap();
    let y = point["y"].as_f64().unwrap() + point["height"].as_f64().unwrap() / 2.0;
    let selection = doc.get_selection_rects(0, 0, 1, 0, 3).unwrap();
    assert_ne!(selection, "[]");
    let page = doc.get_page_render_tree(0).unwrap();
    assert!(doc
        .get_form_object_at_native(doc.page_count(), x, y)
        .is_err());

    assert_warm_query(|| {
        assert_eq!(doc.get_cursor_rect_native(0, 0, 1).unwrap(), caret);
        assert_eq!(doc.get_selection_rects(0, 0, 1, 0, 3).unwrap(), selection);
        assert_eq!(doc.get_page_render_tree(0).unwrap(), page);
        assert_eq!(
            doc.get_form_object_at_native(0, x, y).unwrap(),
            r#"{"found":false}"#
        );
        assert_eq!(
            doc.hit_test_body_footnote_marker_native(0, x, y).unwrap(),
            r#"{"hit":false}"#
        );
        assert_eq!(
            doc.hit_test_header_footer_native(0, x, y).unwrap(),
            r#"{"hit":false}"#
        );
    });
}

#[test]
fn cell_bboxes_and_selections_reuse_a_warm_page_with_or_without_hints() {
    let mut doc = blank();
    let created: Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 2).unwrap()).unwrap();
    let para = created["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = created["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, para, ctrl, 0, 0, 0, "가나다")
        .unwrap();
    let path = json!([{"controlIndex":ctrl}]).to_string();
    let options = json!({
        "sectionIdx":0, "parentParaIdx":para, "controlIdx":ctrl, "cellIdx":0,
        "startCellParaIdx":0, "startCharOffset":0, "endCellParaIdx":0, "endCharOffset":2,
        "startPageHint":0, "endPageHint":0
    })
    .to_string();
    let selection = doc
        .get_selection_rects_in_cell(0, para as u32, ctrl as u32, 0, 0, 0, 0, 2)
        .unwrap();
    assert_ne!(selection, "[]");
    let cells = doc
        .get_table_cell_bboxes_by_path_native(0, para, &path)
        .unwrap();
    let page = doc.get_page_render_tree(0).unwrap();
    assert_warm_query(|| {
        assert_eq!(
            doc.get_selection_rects_in_cell_ex(&options).unwrap(),
            selection
        );
        assert_eq!(
            doc.get_selection_rects_in_cell(0, para as u32, ctrl as u32, 0, 0, 0, 0, 2)
                .unwrap(),
            selection
        );
        assert_eq!(
            doc.get_table_cell_bboxes_by_path_native(0, para, &path)
                .unwrap(),
            cells
        );
        assert_eq!(doc.get_page_render_tree(0).unwrap(), page);
    });
}

#[test]
fn active_and_preview_footer_selections_keep_distinct_cached_trees() {
    let mut doc = blank();
    for (apply, text) in [(1, "AB"), (2, "CD")] {
        doc.create_header_footer_native(0, false, apply).unwrap();
        doc.insert_text_in_header_footer_native(0, false, apply, 0, 0, text)
            .unwrap();
    }
    let select = |apply| {
        doc.get_selection_rects_in_header_footer_native(0, false, apply, 0, 0, 0, 0, 2)
            .unwrap()
    };
    let odd = select(1);
    let even = select(2);
    assert_ne!(odd, "[]");
    assert_ne!(even, "[]");
    assert_warm_query(|| {
        assert_eq!(select(1), odd);
        assert_eq!(select(2), even);
    });
}
