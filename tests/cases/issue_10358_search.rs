//! 관계형. 합성 본문과 보호된 표 셀의 검색 범위, 리비전, 치환 작업량을 검사한다.
//! 저장·재열기와 순차 치환의 SVG를 대조하며 실물 쪽 좌표 고정값을 사용하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::model::control::Control;
use rhwp::native_host::accessibility::NativeAccessibilityRange;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::search::{NativeSearchRequest, MAX_SEARCH_MATCHES};
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;

fn request(query: &str) -> NativeSearchRequest {
    NativeSearchRequest {
        query: query.into(),
        case_sensitive: false,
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
