//! 관계형. 본문·표 셀 편집과 전체 조판의 쪽 수, 전쪽 SVG, 캐럿과 선택 영역을 대조한다.
//! 주석 갱신 2026-12-14T14:19:23+09:00.
//! 직전 파일 변경 2026-12-13T22:30:06+09:00, 51c662633cfa508b0c0309272bbbbee62d1d0f94.
//! 2026-12-14 측정. 편집 후 HWPX와 한컴 2020 Print PDF를 PDFium 96 DPI로 비교했다.
//! Visual Sweep 2px raw 실루엣 일치율은 아래 순서대로 Native Skia / fresh WASM Canvas2D다.
//! body-short.hwpx 전 3쪽 중 편집한 2쪽 100.00% / 100.00%, 전쪽 최저 100.00% / 100.00%.
//! body-wrap.hwpx 전 3쪽 중 편집한 2쪽 100.00% / 100.00%, 전쪽 최저 100.00% / 100.00%.
//! cell-short.hwpx 전 1쪽 중 1쪽 100.00% / 100.00%, 전쪽 최저 100.00% / 100.00%.
//! cell-wrap.hwpx 전 1쪽 중 1쪽 100.00% / 100.00%, 전쪽 최저 100.00% / 100.00%.
//! 근거는 mydocs/working/task_m100_10272_stage4.md 및 mydocs/report/task_m100_10272/pages.tsv.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::native_host::{editor::NativeEditor, NativeDocumentSession};
use rhwp::wasm_api::HwpDocument;
use rhwp::DocumentCore;

mod pages {
    include!("../support/raster_page_core.rs");
}

fn compare_insert(core: DocumentCore, start: NativeTextPosition, text: &str, local: bool) {
    let mut baseline = HwpDocument::create_empty();
    baseline.set_document(core.document().clone());
    let mut candidate = DocumentCore::new_empty();
    candidate.set_document(core.document().clone());
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(candidate),
        NativeTextSelection {
            anchor: start.clone(),
            focus: start.clone(),
        },
    )
    .unwrap();
    for page in 0..baseline.page_count() {
        editor
            .session()
            .document()
            .render_page_svg_native(page)
            .unwrap();
    }

    let before = WorkCounters::current();
    if let Some(cell) = start.cell_path.first() {
        // The fixture has no inline controls, so scalar and cell-caret ranges coincide.
        let path = format!(
            r#"[{{"controlIndex":{},"cellIndex":0,"cellParaIndex":0}}]"#,
            cell.control
        );
        baseline
            .replace_text_at_cell_caret_by_path(
                0,
                start.paragraph,
                &path,
                start.scalar_offset,
                0,
                text,
            )
            .unwrap();
    } else {
        assert!(baseline
            .replace_body_text_local_native(
                0,
                start.paragraph as usize,
                start.scalar_offset as usize,
                0,
                text
            )
            .is_err());
        // 일반 본문 삽입도 안전한 경우 국소 갱신을 사용한다(#10020).
        // 배치 종료의 전체 페이지 조판을 독립 기준으로 유지한다.
        baseline.begin_batch_native().unwrap();
        baseline
            .insert_text_native(
                0,
                start.paragraph as usize,
                start.scalar_offset as usize,
                text,
            )
            .unwrap();
        baseline.end_batch_native().unwrap();
    }
    let full = WorkCounters::current().since(before).typeset_paragraphs;
    let before = WorkCounters::current();
    let outcome = editor.replace_selection(0, text).unwrap();
    let actual = WorkCounters::current().since(before).typeset_paragraphs;
    eprintln!("typeset paragraphs, full {full}, native {actual}");
    assert!(full > 0);
    assert_eq!(actual, if local { 0 } else { full });
    let edited = editor.session().document();
    let mut end = start.clone();
    end.scalar_offset += text.chars().count() as u32;
    assert_eq!(outcome.selection.anchor, end);
    assert_eq!(outcome.selection.focus, end);
    assert_eq!(
        edited.native_caret_rect(&end).unwrap(),
        baseline.native_caret_rect(&end).unwrap()
    );
    let range = NativeTextSelection {
        anchor: start,
        focus: end,
    };
    assert_eq!(
        edited.native_selection_rects(&range).unwrap(),
        baseline.native_selection_rects(&range).unwrap()
    );
    assert_eq!(edited.page_count(), baseline.page_count());
    for page in 0..baseline.page_count() {
        assert!(
            edited.render_page_svg_native(page).unwrap()
                == baseline.render_page_svg_native(page).unwrap(),
            "page {page}"
        );
    }
    assert!(edited.export_hwp_native().unwrap() == baseline.export_hwp_native().unwrap());
    assert!(edited.export_hwpx_native().unwrap() == baseline.export_hwpx_native().unwrap());
}

#[test]
fn long_native_body_insert_keeps_the_single_line_only_when_it_still_fits() {
    let start = NativeTextPosition {
        section: 0,
        paragraph: 3,
        scalar_offset: 1,
        cell_path: vec![],
        inline_affinity: 0,
    };
    compare_insert(pages::core(3, "가나다"), start.clone(), "123456789한", true);
    compare_insert(pages::core(3, "가나다"), start, &"한".repeat(120), false);
}

#[test]
fn plain_table_cell_insert_rechecks_the_row_before_reusing_pagination() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let table: serde_json::Value =
        serde_json::from_str(&core.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let paragraph = table["paraIdx"].as_u64().unwrap() as u32;
    let control = table["controlIdx"].as_u64().unwrap() as u32;
    core.insert_text_in_cell_native(0, paragraph as usize, control as usize, 0, 0, 0, "가나다")
        .unwrap();
    let start = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset: 1,
        cell_path: vec![NativeCellPathEntry {
            control,
            cell: 0,
            paragraph: 0,
        }],
        inline_affinity: 0,
    };
    let mut second = DocumentCore::new_empty();
    second.set_document(core.document().clone());
    compare_insert(core, start.clone(), "한", true);
    compare_insert(second, start, &"한".repeat(120), false);
}
