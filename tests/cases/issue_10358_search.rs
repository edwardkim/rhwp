//! 관계형. 합성 본문과 보호된 표 셀의 검색 범위, 리비전, 치환 작업량을 검사한다.
//! 저장·재열기와 순차 치환의 SVG를 대조하며 실물 쪽 좌표 고정값을 사용하지 않는다.
//! 갱신 2026-12-16T11:42:49+09:00. 직전 7c2e9f319a37 (2026-12-16T11:42:28+09:00).
//! 129건 치환은 요청 상한과 접근성 순회 한도를 분리하고 저장·이력을 대조한다.
//! 본문·셀의 부분 갱신 결과를 같은 문서의 접근성 순회를 다시 한 결과와 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::model::control::Control;
use rhwp::native_host::accessibility::NativeAccessibilityRange;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::search::{
    NativeSearchRequest, MAX_REPLACE_ALL_MATCHES, MAX_SEARCH_MATCHES, MAX_SEARCH_TEXT_BYTES,
};
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;

fn request(query: &str) -> NativeSearchRequest {
    NativeSearchRequest {
        query: query.into(),
        case_sensitive: false,
        include_stories: false,
        max_matches: MAX_SEARCH_MATCHES,
        range: None,
    }
}

fn body(text: &str) -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    NativeDocumentSession::from_core(core)
}

#[test]
fn paged_matches_keep_source_offsets_and_the_complete_replace_limit() {
    let session = body(&"İx".repeat(129));
    let query = request("i");
    let first = session.search_text(&query).unwrap();
    assert_eq!(first.matches.len(), 128);
    assert!(first.truncated);
    let last = session.search_text_page(&query, 128).unwrap();
    assert_eq!(last.matches.len(), 1);
    assert!(!last.truncated);
    assert_eq!(last.matches[0].selection.anchor.scalar_offset, 256);
    assert_eq!(last.matches[0].selection.focus.scalar_offset, 257);
    for offset in [129, usize::MAX] {
        let page = session.search_text_page(&query, offset).unwrap();
        assert!(page.matches.is_empty());
        assert!(!page.truncated);
    }
    let mut invalid = query.clone();
    invalid.max_matches = 129;
    assert!(matches!(
        session.search_text_page(&invalid, 128),
        Err(NativeHostError::InvalidArgument(_))
    ));
    let mut editor = NativeEditor::new(session, first.matches[0].selection.clone()).unwrap();
    assert!(matches!(
        editor.replace_all_matches(0, &query, "다"),
        Err(NativeHostError::LimitExceeded(_))
    ));
    assert_eq!(editor.session().revision(), 0);
    assert_eq!(editor.session().search_index_builds(), 1);
}

#[test]
fn extended_replace_all_is_explicit_atomic_and_roundtrips() {
    let before = "İx".repeat(129);
    let session = body(&before);
    let mut query = request("i");
    let start = session.search_text(&query).unwrap().matches[0]
        .selection
        .clone();
    let mut editor = NativeEditor::new(session, start).unwrap();
    query.max_matches = MAX_REPLACE_ALL_MATCHES + 1;
    assert!(matches!(
        editor.replace_all_matches(0, &query, "한"),
        Err(NativeHostError::InvalidArgument(_))
    ));
    query.max_matches = 129;
    assert!(editor.session().search_text(&query).is_err());
    // A long body replacement needs the sequential path. Reject before editing.
    assert!(matches!(
        editor.replace_all_matches(0, &query, "123456789"),
        Err(NativeHostError::LimitExceeded(_))
    ));
    let check = |session: &NativeDocumentSession, expected: &str| {
        assert_eq!(
            session.document().document().sections[0].paragraphs[0].text,
            expected
        );
    };
    check(editor.session(), &before);
    assert_eq!(editor.session().revision(), 0);
    let result = editor.replace_all_matches(0, &query, "한").unwrap();
    assert_eq!((result.replaced_count, result.outcome.revision), (129, 1));
    let after = "한x".repeat(129);
    check(editor.session(), &after);
    let reopen = |session: &NativeDocumentSession| {
        NativeDocumentSession::open_bytes(&session.document().export_hwp_native().unwrap(), None)
            .unwrap()
    };
    let saved = reopen(editor.session());
    check(&saved, &after);
    check(&reopen(&saved), &after);
    let undone = editor.undo(1).unwrap();
    check(editor.session(), &before);
    editor.redo(undone.revision).unwrap();
    check(editor.session(), &after);
}

#[test]
fn extended_replace_all_rejects_incomplete_traversal_before_the_first_mutation() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "hit").unwrap();
    let paragraphs = &mut core.document_mut().sections[0].paragraphs;
    let mut tail = paragraphs[0].clone();
    tail.text = "x".repeat(MAX_SEARCH_TEXT_BYTES + 1);
    paragraphs.push(tail);
    let session = NativeDocumentSession::from_core(core);
    let mut query = request("hit");
    let found = session.search_text(&query).unwrap();
    assert!(found.truncated);
    assert_eq!(found.matches.len(), 1);
    let mut editor = NativeEditor::new(session, found.matches[0].selection.clone()).unwrap();
    query.max_matches = MAX_REPLACE_ALL_MATCHES;
    assert!(matches!(
        editor.replace_all_matches(0, &query, "한"),
        Err(NativeHostError::LimitExceeded(_))
    ));
    assert_eq!(editor.session().revision(), 0);
    assert_eq!(
        editor
            .session()
            .search_text(&request("hit"))
            .unwrap()
            .matches,
        found.matches
    );
}

#[test]
fn search_reuses_one_range_and_refreshes_after_edits_history_and_pressure() {
    let session = body("blue red");
    let blue = request("blue");
    let red = request("red");
    assert_eq!(session.search_text(&blue).unwrap().matches.len(), 1);
    assert_eq!(session.search_text(&red).unwrap().matches.len(), 1);
    assert_eq!(session.search_index_builds(), 1);
    let mut scoped = blue.clone();
    scoped.range = Some(NativeAccessibilityRange {
        section: 0,
        start_paragraph: 0,
        end_paragraph: 0,
    });
    assert!(session.search_text(&scoped).unwrap().matches.is_empty());
    assert_eq!(session.search_index_builds(), 2);
    let first = session.search_text(&blue).unwrap();
    assert_eq!(session.search_index_builds(), 3);
    session.clear_caches();
    assert_eq!(session.search_text(&blue).unwrap().matches, first.matches);
    assert_eq!(session.search_index_builds(), 4);

    let mut editor = NativeEditor::new(session, first.matches[0].selection.clone()).unwrap();
    let edited = editor.replace_selection(0, "red").unwrap();
    assert!(editor
        .session()
        .search_text(&blue)
        .unwrap()
        .matches
        .is_empty());
    let matches = editor.session().search_text(&red).unwrap().matches;
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[1].selection.anchor.scalar_offset, 4);
    assert_eq!(editor.session().search_index_builds(), 5);
    let undone = editor.undo(edited.revision).unwrap();
    assert_eq!(
        editor.session().search_text(&blue).unwrap().matches,
        first.matches
    );
    editor.redo(undone.revision).unwrap();
    assert_eq!(editor.session().search_text(&red).unwrap().matches, matches);
    assert_eq!(editor.session().search_index_builds(), 7);
}

fn check_batch(
    open: impl Fn() -> NativeDocumentSession,
    query: &str,
    replaced: usize,
    protected: usize,
) {
    let query = request(query);
    let replacement = "한글";
    let session = open();
    let hits = session.search_text(&query).unwrap();
    assert!(!hits.truncated);
    assert_eq!(hits.matches.len(), replaced + protected);
    let editable = &hits.matches[protected].selection;
    let mut sequential = NativeEditor::new(open(), editable.clone()).unwrap();
    let before = WorkCounters::current();
    for hit in hits.matches.iter().rev().filter(|hit| hit.editable) {
        let rev = sequential.session().revision();
        sequential
            .set_selection(rev, hit.selection.clone())
            .unwrap();
        sequential.replace_selection(rev, replacement).unwrap();
    }
    let sequential_work = WorkCounters::current().since(before);

    let mut editor = NativeEditor::new(session, editable.clone()).unwrap();
    let before = WorkCounters::current();
    let result = editor.replace_all_matches(0, &query, replacement).unwrap();
    let work = WorkCounters::current().since(before);
    assert_eq!(result.replaced_count, replaced);
    assert_eq!(result.skipped_read_only, protected);
    assert_eq!(result.outcome.revision, 1);
    assert!(work.typeset_paragraphs < sequential_work.typeset_paragraphs);
    let expected = sequential.session().document();
    let actual = editor.session().document();
    assert_eq!(actual.page_count(), expected.page_count());
    for page in 0..actual.page_count() {
        assert_eq!(
            actual.render_page_svg_native(page).unwrap(),
            expected.render_page_svg_native(page).unwrap()
        );
    }
    let check = |session: &NativeDocumentSession| {
        assert_eq!(
            session.search_text(&query).unwrap().matches.len(),
            protected
        );
        assert_eq!(
            session
                .search_text(&request(replacement))
                .unwrap()
                .matches
                .len(),
            replaced
        );
    };
    check(editor.session());
    let reopen = |core: &DocumentCore| {
        NativeDocumentSession::open_bytes(&core.export_hwp_native().unwrap(), None).unwrap()
    };
    let reopened = reopen(actual);
    check(&reopened);
    check(&reopen(reopened.document()));
    let undone = editor.undo(1).unwrap();
    assert_eq!(
        editor.session().search_text(&query).unwrap().matches,
        hits.matches
    );
    editor.redo(undone.revision).unwrap();
    check(editor.session());
}

#[test]
fn body_batch_replaces_every_editable_match_at_the_page_limit() {
    check_batch(|| body(&"İx".repeat(128)), "i", 128, 0);
}

fn cells() -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(
        0,
        0,
        0,
        "<table><tr><td>hit</td><td>hit hit</td><td>hit</td></tr></table>",
    )
    .unwrap();
    let table = core.document_mut().sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|p| &mut p.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    table.cells[0].set_cell_protect(true);
    NativeDocumentSession::from_core(core)
}

#[test]
fn cell_pages_count_read_only_matches_and_batch_skips_protected_content() {
    let session = cells();
    let mut query = request("hit");
    let all = session.search_text(&query).unwrap();
    assert_eq!(all.matches.len(), 4);
    assert!(!all.matches[0].editable);
    query.max_matches = 1;
    for (offset, hit) in all.matches.iter().enumerate() {
        let page = session.search_text_page(&query, offset).unwrap();
        assert_eq!(page.matches, std::slice::from_ref(hit));
        assert_eq!(page.truncated, offset + 1 < all.matches.len());
    }
    assert_eq!(session.search_index_builds(), 1);
    check_batch(cells, "hit", 3, 1);
}

fn check_local_refresh(session: NativeDocumentSession) {
    let query = request("hit");
    let found = session.search_text(&query).unwrap();
    assert!(!found.truncated);
    let selected = found.matches[1].selection.clone();
    let mut editor = NativeEditor::new(session, selected).unwrap();
    let edit = editor.replace_selection(0, "한글😀").unwrap();
    let session = editor.session();
    let updated = session.search_text(&query).unwrap();
    let inserted = session.search_text(&request("한글😀")).unwrap();
    assert_eq!(updated.matches.len() + 1, found.matches.len());
    assert_eq!(inserted.matches.len(), 1);
    assert_eq!(session.search_index_builds(), 1);
    session.clear_caches();
    let rebuilt = session.search_text(&query).unwrap();
    assert_eq!(rebuilt.matches, updated.matches);
    assert_eq!(rebuilt.truncated, updated.truncated);
    assert_eq!(rebuilt.omitted_content, updated.omitted_content);
    assert_eq!(
        session.search_text(&request("한글😀")).unwrap().matches,
        inserted.matches
    );
    assert_eq!(session.search_index_builds(), 2);
    editor.undo(edit.revision).unwrap();
    assert_eq!(
        editor.session().search_text(&query).unwrap().matches,
        found.matches
    );
    assert_eq!(editor.session().search_index_builds(), 3);
}

#[test]
fn multi_paragraph_search_refreshes_only_the_edited_leaf() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "hithit hit").unwrap();
    core.split_paragraph_native(0, 0, 3, None).unwrap();
    check_local_refresh(NativeDocumentSession::from_core(core));
    check_local_refresh(cells());
}

#[test]
fn inserting_in_an_unindexed_empty_paragraph_and_joining_rebuilds_the_index() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "hithit").unwrap();
    core.split_paragraph_native(0, 0, 3, None).unwrap();
    core.split_paragraph_native(0, 1, 0, None).unwrap();
    let session = NativeDocumentSession::from_core(core);
    let query = request("hit");
    let found = session.search_text(&query).unwrap();
    assert_eq!(found.matches.len(), 2);
    let mut blank = found.matches[1].selection.clone();
    blank.anchor.paragraph = 1;
    blank.focus = blank.anchor.clone();
    let mut editor = NativeEditor::new(session, blank).unwrap();
    let inserted = editor.replace_selection(0, "hit").unwrap();
    let updated = editor.session().search_text(&query).unwrap();
    assert_eq!(updated.matches.len(), 3);
    assert_eq!(editor.session().search_index_builds(), 2);
    let mut join = updated.matches[1].selection.clone();
    join.anchor = join.focus.clone();
    join.focus = updated.matches[2].selection.anchor.clone();
    editor.set_selection(inserted.revision, join).unwrap();
    editor.replace_selection(inserted.revision, " ").unwrap();
    let merged = editor.session().search_text(&query).unwrap();
    assert_eq!(merged.matches.len(), 3);
    assert_eq!(merged.matches[2].selection.anchor.paragraph, 1);
    assert_eq!(merged.matches[2].selection.anchor.scalar_offset, 4);
    assert_eq!(editor.session().search_index_builds(), 3);
}
