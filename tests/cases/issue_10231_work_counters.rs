//! 관계형·고정형. 쪽 트리 복사, 레이어 재사용, 문단 재조판과 편집 스냅샷의 작업량을 검사한다.
//! 주석 갱신 2026-12-14T03:23:34+09:00.
//! 합성 트리와 새 빈 문서에서 호출 횟수와 편집 내용을 검증한다. 실물 페이지의 좌표나 픽셀을
//! 판정하지 않으므로 독립 인쇄본 대비 Native·fresh WASM raw 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::paint::RenderProfile;
use rhwp::renderer::render_tree::PageRenderTree;
use rhwp::DocumentCore;
use std::sync::Arc;

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core
}

#[test]
fn page_tree_copy_counts_owned_clones_only_on_the_calling_thread() {
    let mut page = PageRenderTree::new(0, 20.0, 20.0);
    page.set_inline_shape_position(0, 0, 0, None, 1.0, 2.0);
    let before = WorkCounters::current();
    let copy = page.clone();
    assert_eq!(copy.root.bbox.width, page.root.bbox.width);
    assert_eq!(copy.inline_shape_positions(), page.inline_shape_positions());
    assert_eq!(WorkCounters::current().since(before).page_tree_copies, 1);

    let other = std::thread::spawn(|| {
        let before = WorkCounters::current();
        let _copy = PageRenderTree::new(0, 1.0, 1.0).clone();
        WorkCounters::current().since(before)
    })
    .join()
    .unwrap();
    assert_eq!(other.page_tree_copies, 1);
    assert_eq!(WorkCounters::current().since(before).page_tree_copies, 1);
}

#[test]
fn shared_layer_tree_borrows_the_page_and_builds_once_per_profile() {
    let core = blank();
    let layer = |profile| {
        core.build_page_layer_tree_shared_with_profile(0, profile)
            .unwrap()
    };
    let before = WorkCounters::current();
    let screen = layer(RenderProfile::Screen);
    let cold = WorkCounters::current();
    assert_eq!(cold.since(before).layer_tree_builds, 1);

    assert!(Arc::ptr_eq(&screen, &layer(RenderProfile::Screen)));
    assert_eq!(WorkCounters::current().since(cold).layer_tree_builds, 0);
    assert!(!Arc::ptr_eq(&screen, &layer(RenderProfile::Print)));
    assert_eq!(WorkCounters::current().since(cold).layer_tree_builds, 1);
    assert_eq!(WorkCounters::current().since(before).page_tree_copies, 0);
}

#[test]
fn body_edit_typesets_the_section_once_and_clean_queries_do_no_work() {
    let mut core = blank();
    core.split_paragraph_native(0, 0, 0, None).unwrap();
    let paragraphs = core.document().sections[0].paragraphs.len() as u64;
    assert!(paragraphs >= 2);
    let before = WorkCounters::current();
    core.insert_text_native(0, 0, 0, "가").unwrap();
    let edited = WorkCounters::current();
    assert_eq!(edited.since(before).typeset_paragraphs, paragraphs);

    core.repaginate_if_needed();
    assert!(core.page_count() > 0);
    assert_eq!(WorkCounters::current().since(edited).typeset_paragraphs, 0);
}

#[test]
fn consecutive_edits_reuse_the_baseline_and_stale_edits_save_nothing() {
    // A snapshot owned by the caller requires full-document history.
    // Count only editor operations, not the caller's initial snapshot.
    let mut core = blank();
    core.save_snapshot_native();
    let [before, after_first, after_second] =
        consecutive_edits(NativeDocumentSession::from_core(core));
    assert_eq!(after_first.since(before).document_snapshots, 2);
    assert_eq!(after_second.since(after_first).document_snapshots, 1);
}

#[test]
fn consecutive_paragraph_edits_need_no_document_snapshots() {
    let [before, after_first, after_second] =
        consecutive_edits(NativeDocumentSession::new_blank().unwrap());
    assert_eq!(after_first.since(before).document_snapshots, 0);
    assert_eq!(after_second.since(after_first).document_snapshots, 0);
}

fn consecutive_edits(session: NativeDocumentSession) -> [WorkCounters; 3] {
    let point = NativeTextPosition {
        section: 0,
        paragraph: 0,
        scalar_offset: 0,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    let selection = NativeTextSelection {
        anchor: point.clone(),
        focus: point,
    };
    let mut editor = NativeEditor::new(session, selection).unwrap();
    let before = WorkCounters::current();
    let first = editor.replace_selection(0, "가").unwrap();
    let after_first = WorkCounters::current();

    assert!(matches!(
        editor.replace_selection(0, "다"),
        Err(NativeHostError::StaleRevision { .. })
    ));
    assert_eq!(
        WorkCounters::current()
            .since(after_first)
            .document_snapshots,
        0
    );
    let second = editor.replace_selection(first.revision, "나").unwrap();
    let after_second = WorkCounters::current();

    let undo = editor.undo(second.revision).unwrap();
    assert_eq!(
        editor.session().document().document().sections[0].paragraphs[0].text,
        "가"
    );
    editor.redo(undo.revision).unwrap();
    assert_eq!(
        editor.session().document().document().sections[0].paragraphs[0].text,
        "가나"
    );
    assert_eq!(
        WorkCounters::current()
            .since(after_second)
            .document_snapshots,
        0
    );
    [before, after_first, after_second]
}
