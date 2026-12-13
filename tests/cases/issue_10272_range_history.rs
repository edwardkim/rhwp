//! 관계형. 공개 HWP·HWPX의 셀 편집 이력과 저장 결과를 문서 스냅샷 방식과 대조한다.
//! 주석 갱신 2026-12-13. 조판 기대 좌표와 시간 임계값을 사용하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

fn selection(paragraph: u32, path: &[(u32, u32, u32)]) -> NativeTextSelection {
    let anchor = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset: 0,
        cell_path: path
            .iter()
            .map(|&(control, cell, paragraph)| NativeCellPathEntry {
                control,
                cell,
                paragraph,
            })
            .collect(),
    };
    NativeTextSelection {
        focus: anchor.clone(),
        anchor,
    }
}

fn editor(mut core: DocumentCore, selected: &NativeTextSelection, reserve: bool) -> NativeEditor {
    if reserve {
        core.save_snapshot_native();
    }
    NativeEditor::new(NativeDocumentSession::from_core(core), selected.clone()).unwrap()
}

fn save(editor: &mut NativeEditor, format: NativeSaveFormat) -> Vec<u8> {
    let file = editor.prepare_save(format).unwrap();
    editor.cancel_save(file.token()).unwrap();
    file.into_parts().0
}

fn check_equal_save(a: &mut NativeEditor, b: &mut NativeEditor, format: NativeSaveFormat) {
    let saved = save(a, format);
    let reference = save(b, format);
    assert!(
        saved == reference,
        "saved bytes differ for {format:?} ({} and {})",
        saved.len(),
        reference.len()
    );
}

fn check_reopened(
    data: &[u8],
    selection: &NativeTextSelection,
    format: NativeSaveFormat,
    expected: &str,
) {
    let open = |bytes: &[u8]| editor(DocumentCore::from_bytes(bytes).unwrap(), selection, false);
    let mut reopened = open(data);
    assert!(reopened
        .ime_edit_context(0)
        .unwrap()
        .context
        .text
        .starts_with(expected));
    let saved = save(&mut reopened, format);
    let again = open(&saved);
    assert!(again
        .ime_edit_context(0)
        .unwrap()
        .context
        .text
        .starts_with(expected));
}

fn compare_input(bytes: &[u8], selected: NativeTextSelection, format: NativeSaveFormat) {
    let open = |reserved| {
        editor(
            DocumentCore::from_bytes(bytes).unwrap(),
            &selected,
            reserved,
        )
    };
    let mut live = open(false);
    let mut reference = open(true);
    let original = live.ime_edit_context(0).unwrap().context.text;
    let mut counts = Vec::new();
    for ed in [&mut live, &mut reference] {
        let start = WorkCounters::current();
        let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
        let mut rev = 0;
        for text in ["ㅎ", "하", "한"] {
            rev = ed.update_composition(rev, id, text).unwrap().revision;
        }
        ed.cancel_composition(rev, id).unwrap();
        assert_eq!(ed.selection(), &selected);
        rev = ed.session().revision();
        assert_eq!(ed.ime_edit_context(rev).unwrap().context.text, original);
        let id = ed.begin_composition(rev).unwrap().composition_id.unwrap();
        for text in ["ㅎ", "하", "한"] {
            rev = ed.update_composition(rev, id, text).unwrap().revision;
        }
        ed.commit_composition(rev, id).unwrap();
        counts.push(WorkCounters::current().since(start).document_snapshots);
    }
    eprintln!("{format:?} IME cancel and commit snapshots {counts:?}");
    assert!(counts[1] > 0);
    check_equal_save(&mut live, &mut reference, format);
    for ed in [&mut live, &mut reference] {
        let undone = ed.undo(ed.session().revision()).unwrap();
        assert_eq!(undone.selection, selected);
        assert_eq!(
            ed.ime_edit_context(undone.revision).unwrap().context.text,
            original
        );
    }
    check_equal_save(&mut live, &mut reference, format);
    for ed in [&mut live, &mut reference] {
        let redone = ed.redo(ed.session().revision()).unwrap();
        assert!(ed
            .ime_edit_context(redone.revision)
            .unwrap()
            .context
            .text
            .starts_with("한"));
    }
    check_equal_save(&mut live, &mut reference, format);
    check_reopened(&save(&mut live, format), &selected, format, "한");
}

#[test]
fn hwp_cell_composition_matches_full_history() {
    let bytes = std::fs::read("samples/basic/issue2007_nested_cell_pagination_42065.hwp").unwrap();
    compare_input(&bytes, selection(0, &[(4, 0, 0)]), NativeSaveFormat::Hwp);
}

#[test]
fn nested_hwpx_cell_composition_matches_full_history() {
    let bytes = std::fs::read("samples/issue5599_oracle/3191107_leave_request_form.hwpx").unwrap();
    compare_input(
        &bytes,
        selection(1, &[(0, 1, 1), (0, 4, 0)]),
        NativeSaveFormat::Hwpx,
    );
}
