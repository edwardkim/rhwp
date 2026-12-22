//! 관계형 회귀 — 나뉜 표의 캐럿은 요청한 문단과 같은 쪽과 단에 놓인다.
//! 주석 갱신 2026-12-22T12:57:39+09:00. 직전 파일 커밋 2026-11-28T07:42:08+09:00 b45dfda9a3de46438d2dd14ea473bd96ec6e6c81.
//! 아래는 원본을 준비할 때 기록한 이전 검증 결과다. 이 검사는 쪽과 셀의 소속을 비교한다.
//! 한컴 Print PDF와 96dpi PDFium, 2px 보정 전 실루엣 raw. 수치 순서는 Native/fresh WASM이다.
//! partial-nested-wrapper.hwpx · partial-nested-wrapper-print-2024.pdf (2026-12-21 KST).
//! 전 2쪽 최저 100.00000/100.00000%.
//! 1쪽 100.00000/100.00000%, 2쪽 100.00000/100.00000%.
//! tac_37.hwpx · tac_37-2024.pdf (2026-12-21 KST).
//! 전 2쪽 최저 99.99033/99.99481%.
//! 1쪽 99.99033/99.99481%, 2쪽 100.00000/100.00000%.
//! flow_37.hwpx · flow_37-2024.pdf (2026-12-21 KST).
//! 전 2쪽 최저 99.98922/99.93587%.
//! 1쪽 99.98922/99.93587%, 2쪽 100.00000/100.00000%.
//! 원본 및 실행 파일 해시와 쪽별 수치는 `mydocs/pr/assets/issue_7870_continuation_caret/`의 inputs.tsv와 silhouette.tsv에 있다.
//! 두 단 검사는 같은 본문 폭으로 단을 나눠 글줄과 셀의 소속을 비교한다. 위 수치는 원본 기준이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

// 바깥 2칸 표가 쪽을 넘고, 둘째 칸(cell 1)은 다음 쪽에만 있으며 그 첫 문단은 중첩 표 하나뿐이다.
const SAMPLE: &str = "tests/fixtures/issue7419-boundaries/partial-nested-wrapper.hwpx";

fn caret(doc: &HwpDocument, cell: usize) -> Value {
    let rect = doc
        .get_cursor_rect_in_cell_native(0, 4, 0, cell, 0, 0)
        .unwrap_or_else(|e| panic!("cell {cell} 캐럿: {e}"));
    serde_json::from_str(&rect).unwrap()
}

#[test]
fn continuation_cell_with_only_a_nested_table_has_a_caret() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let first = caret(&doc, 0);
    let second = caret(&doc, 1);
    // 둘째 칸 캐럿은 그 칸이 놓인 뒤쪽에 선다.
    assert!(
        second["pageIndex"].as_u64() > first["pageIndex"].as_u64(),
        "첫 칸 {first} / 둘째 칸 {second}"
    );
}

// 앞뒤 문단이 한 셀에 있고 서로 다른 쪽 또는 단에 놓인다.
// 글자처럼 취급한 표는 뒤로 통째로 넘어가고, 나뉘는 표의 시작은 앞에 남는다.
fn assert_host_caret(sample: &str, inline: bool, two_columns: bool) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    if two_columns {
        // 원본 본문 폭(59528 - 2×5669)을 두 단에 각각 유지하고 단 사이를 1134 HU로 둔다.
        doc.set_page_def(0, r#"{"width":108852}"#).unwrap();
        doc.set_column_def(0, 2, 0, 1, 1134).unwrap();
    }
    let cell_rect = |para| -> Value {
        serde_json::from_str(
            &doc.get_cursor_rect_in_cell_native(0, 38, 0, 0, para, 0)
                .unwrap(),
        )
        .unwrap()
    };
    let path_rect = |para: usize| -> Value {
        let path = serde_json::json!([{"controlIndex":0, "cellIndex":0, "cellParaIndex":para}]);
        serde_json::from_str(
            &doc.get_cursor_rect_by_path(0, 38, &path.to_string(), 0)
                .unwrap(),
        )
        .unwrap()
    };
    let before = cell_rect(0);
    let host = cell_rect(1);
    let after = cell_rect(2);
    if two_columns {
        assert_eq!(before["pageIndex"], after["pageIndex"], "{sample}");
        assert!(
            before["cellBounds"]["x"].as_f64().unwrap()
                < after["cellBounds"]["x"].as_f64().unwrap(),
            "{sample} {before} {after}"
        );
    } else {
        assert!(
            before["pageIndex"].as_u64().unwrap() < after["pageIndex"].as_u64().unwrap(),
            "{sample}"
        );
    }
    assert_eq!(after["cellOverflowed"], false, "{sample}");
    assert_eq!(after["cellBounds"], path_rect(2)["cellBounds"], "{sample}");
    let neighbor = if inline { &after } else { &before };
    assert_eq!(host["pageIndex"], neighbor["pageIndex"], "{sample}");
    assert_eq!(host["cellBounds"], neighbor["cellBounds"], "{sample}");
    assert_eq!(host, path_rect(1), "{sample}");
}

const INLINE: &str = "samples/issue7870/tac_37.hwpx";
const FLOW: &str = "samples/issue7870/flow_37.hwpx";

#[test]
fn inline_table_host_caret_follows_the_table_to_the_next_page() {
    assert_host_caret(INLINE, true, false);
}

#[test]
fn split_nested_table_host_caret_stays_on_the_first_page() {
    assert_host_caret(FLOW, false, false);
}

#[test]
fn inline_table_and_following_text_use_the_second_column() {
    assert_host_caret(INLINE, true, true);
}

#[test]
fn split_nested_table_starts_in_the_first_column_and_text_follows_in_the_second() {
    assert_host_caret(FLOW, false, true);
}

/// 일괄 편집은 쪽 나누기와 쪽 캐시 정리를 끝까지 미루므로 그 사이의 캐시에는 편집 전 쪽이 있다.
/// 이때의 캐럿도 고친 셀에서 읽어, 일괄 편집을 마친 뒤와 같은 글자 경계에 선다.
#[test]
fn cell_caret_inside_a_batch_follows_the_edited_text() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let created: Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let host = created["paraIdx"].as_u64().unwrap() as usize;
    let control = created["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, host, control, 0, 0, 0, "가나다라")
        .unwrap();
    let caret_x = |doc: &HwpDocument| {
        let rect = doc
            .get_cursor_rect_in_cell_native(0, host, control, 0, 0, 2)
            .unwrap();
        let rect: Value = serde_json::from_str(&rect).unwrap();
        rect["x"].as_f64().unwrap()
    };

    doc.get_page_render_tree(0).unwrap();
    perf_counters::reset_thread_page_tree_builds();
    let painted = caret_x(&doc);
    assert_eq!(
        perf_counters::thread_page_tree_builds(),
        0,
        "편집 전 캐럿은 이미 그린 쪽에서 읽는다"
    );

    doc.begin_batch_native().unwrap();
    doc.apply_char_format_in_cell_native(0, host, control, 0, 0, 0, 1, r#"{"fontSize":4000}"#)
        .unwrap();
    let pending = caret_x(&doc);
    doc.end_batch_native().unwrap();
    assert!(
        pending > painted,
        "앞 글자를 키우면 뒤 글자 경계가 밀린다: {painted} -> {pending}"
    );
    assert_eq!(pending, caret_x(&doc));
}
