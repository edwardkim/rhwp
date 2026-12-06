//! 관계형: 표 붙이기 앞뒤의 문서를 비교한다. 앞 표와 같은 문단에서 표 뒤에 글이나
//! 컨트롤이 있으면 붙이기를 거부하고 문서를 그대로 둔다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9933: 앞 표와 같은 문단에서 표 뒤에 글이나 컨트롤이 있으면 표 붙이기를 거부한다.
//!
//! `merge_table_with_next_native`는 두 표 사이에 빈 문단만 허용하고, 뒤 표 문단에 표 밖
//! 내용이 있으면 거부한다. 그런데 사이 내용은 앞 표 다음 문단부터만 봤다. 앞 표가 글자처럼
//! 놓인 문단에서 표 뒤의 글과 컨트롤을 지나쳐 두 표를 붙였다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

/// 0번 문단에 `text`를 쓰고 글자 `at` 자리에 글자처럼 취급하는 2×2 표를, 다음 문단에
/// 2×2 표를 둔다. 앞 표의 (문단, 컨트롤) 좌표를 돌려준다.
fn two_tables(text: &str, at: usize) -> (DocumentCore, usize, usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core.split_paragraph_native(0, 0, text.chars().count(), None)
        .unwrap();
    core.create_table_native(0, 1, 0, 2, 2).unwrap();
    let created = core
        .create_table_ex_native(0, 0, at, 2, 2, true, None, None)
        .unwrap();
    let created: Value = serde_json::from_str(&created).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    (core, index("paraIdx"), index("controlIdx"))
}

/// 문단마다 (글, 그 문단 표들의 행 수)
fn snapshot(core: &DocumentCore) -> Vec<(String, Vec<u16>)> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .map(|p| {
            let rows = p
                .controls
                .iter()
                .filter_map(|c| match c {
                    Control::Table(t) => Some(t.row_count),
                    _ => None,
                })
                .collect();
            (p.text.clone(), rows)
        })
        .collect()
}

#[test]
fn text_after_the_front_table_rejects_the_merge() {
    let (mut core, para, ctrl) = two_tables("가나다라", 2);
    let before = snapshot(&core);
    let result = core.merge_table_with_next_native(0, para, ctrl);
    assert!(result.is_err(), "앞 표 뒤에 \"다라\"가 있다: {result:?}");
    assert_eq!(snapshot(&core), before, "거부하면 문서는 그대로다");
}

#[test]
fn text_only_before_the_front_table_still_merges() {
    let (mut core, para, ctrl) = two_tables("가나", 2);
    core.merge_table_with_next_native(0, para, ctrl).unwrap();
    let tables: Vec<_> = snapshot(&core)
        .into_iter()
        .filter(|(_, rows)| !rows.is_empty())
        .collect();
    assert_eq!(tables, [("가나".to_string(), vec![4])]);
}

#[test]
fn a_control_after_the_front_table_rejects_the_merge() {
    let (mut core, para, _) = two_tables("가나", 2);
    core.create_table_ex_native(0, para, 2, 2, 2, true, None, None)
        .unwrap();
    let host = &core.document().sections[0].paragraphs[para];
    let ctrl = host
        .controls
        .iter()
        .position(|c| matches!(c, Control::Table(_)))
        .expect("앞 표");
    let at = host.control_text_positions()[ctrl];
    assert!(
        host.text.chars().skip(at).all(char::is_whitespace),
        "앞 표 뒤에 글은 없다"
    );
    assert!(
        host.controls.len() > ctrl + 1,
        "앞 표 뒤에 표가 하나 더 있다"
    );
    let before = snapshot(&core);
    let result = core.merge_table_with_next_native(0, para, ctrl);
    assert!(result.is_err(), "앞 표 뒤에 표가 있다: {result:?}");
    assert_eq!(snapshot(&core), before, "거부하면 문서는 그대로다");
}
