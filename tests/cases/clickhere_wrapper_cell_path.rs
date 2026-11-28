//! 관계형 검사 — 중첩 표 안 누름틀의 실제 주소·내용 순서·활성화.
//! 주석 갱신 2026-11-29T04:42:14+09:00.
//! 직전 파일 변경 2026-10-27 12:59:26 +0900, f0fdddd053ba1a5830084dfe17e5cbab76f5c666.
//! 독립 한컴 Print PDF와 96 DPI·2px raw 실루엣을 비교했다.
//! 전 2쪽 Native 100.00% / fresh WASM 100.00%가 전쪽 최저값이다.
//! 대표 쪽의 Native/WASM 값은 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%다.
//! 전쪽 TSV와 대표 PNG는 mydocs/pr/assets/issue7445/subissue-completion/8230/에 보존한다.
//! 렌더링 소스 5e1a5bfb713306d2bbc0ff1a9d0ee167e5bd1ec9.

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

type CellPath = Vec<(usize, usize, usize)>;

fn table(core: &mut DocumentCore, rows: u16, columns: u16) -> usize {
    let last = core.document().sections[0].paragraphs.len() - 1;
    core.insert_text_native(0, last, 0, "표 앞").unwrap();
    let result: Value =
        serde_json::from_str(&core.create_table_native(0, last, 3, rows, columns).unwrap())
            .unwrap();
    result["paraIdx"].as_u64().unwrap() as usize
}

/// 바깥 표마다 `rows`행 안쪽 표를 붙이고 그 마지막 칸에 누름틀을 넣는다.
fn nested_fields(rows: u16, columns: u16, guides: &[&str]) -> (DocumentCore, Vec<usize>, CellPath) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let source = table(&mut core, rows, 1);
    let hosts: Vec<usize> = guides
        .iter()
        .map(|_| table(&mut core, 1, columns))
        .collect();
    core.copy_control_native(0, source, &[], 0).unwrap();
    let path = vec![(0, 0, 0), (0, usize::from(rows) - 1, 0)];
    for (&host, &guide) in hosts.iter().zip(guides) {
        core.paste_internal_in_cell_native(0, host, 0, 0, 0, 0)
            .unwrap();
        core.insert_text_in_cell_by_path(0, host, &path, 0, "앞  뒤")
            .unwrap();
        core.insert_click_here_field_at_by_path(0, host, &path, 2, guide, "", guide, true)
            .unwrap();
    }
    (core, hosts, path)
}

/// 모든 쪽의 글자 run을 쪽 번호와 함께 모은다.
fn runs(core: &DocumentCore) -> Vec<(u32, Value)> {
    (0..core.page_count())
        .flat_map(|page| {
            let layout: Value =
                serde_json::from_str(&core.get_page_text_layout_native(page).unwrap()).unwrap();
            let runs = layout["runs"].as_array().unwrap().clone();
            runs.into_iter().map(move |run| (page, run))
        })
        .collect()
}

fn guide_runs(core: &DocumentCore) -> Vec<(u32, Value)> {
    runs(core)
        .into_iter()
        .filter(|(_, run)| run["text"].as_str().unwrap().ends_with("GUIDE"))
        .collect()
}

fn path_json(path: &[(usize, usize, usize)]) -> Value {
    path.iter()
        .map(|&(control, cell, para)| {
            json!({"controlIndex": control, "cellIndex": cell, "cellParaIndex": para})
        })
        .collect()
}

fn assert_nested_paths(columns: u16) {
    let (core, hosts, path) = nested_fields(1, columns, &["FIRSTGUIDE", "SECONDGUIDE"]);
    let runs = guide_runs(&core);
    assert_eq!(runs.len(), 2);
    for ((_, run), host) in runs.iter().zip(hosts) {
        assert_eq!(run["parentParaIdx"], host);
        assert_eq!(run["cellPath"], path_json(&path));
    }
}

#[test]
fn nontransparent_nested_table_preserves_full_cell_path() {
    // 두 열인 표는 1×1 펼침을 거치지 않는 대조군이다.
    assert_nested_paths(2);
}

#[test]
fn transparent_wrapper_preserves_full_cell_path() {
    assert_nested_paths(1);
}

#[test]
fn transparent_wrapper_activation_hides_its_guide() {
    let (mut core, hosts, path) = nested_fields(1, 1, &["FIRSTGUIDE", "SECONDGUIDE"]);
    let original = core.render_page_svg_native(0).unwrap();
    assert!(core.set_active_field_by_path(0, hosts[0], &path, 2));
    // 같은 셀 주소를 쓰는 다른 바깥 표의 안내문은 남는다.
    let remaining = guide_runs(&core);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].1["text"], "SECONDGUIDE");
    core.clear_active_field();
    assert_eq!(core.render_page_svg_native(0).unwrap(), original);
}

/// 행 분할 뒤에도 마지막 셀의 누름틀은 같은 제어 주소로 동작한다.
#[test]
fn split_wrapper_preserves_tail_cell_and_field_activation() {
    let original = include_bytes!(
        "../../mydocs/pr/assets/issue7445/subissue-completion/8230/clickhere-split-wrapper-cell-break-saved.hwpx"
    );
    let mut core = DocumentCore::from_bytes(original).unwrap();
    core.set_hangul2024_compat(true);

    let all_runs = runs(&core);
    let start_cell = all_runs
        .iter()
        .find(|(_, run)| run["text"] == "첫 칸")
        .expect("첫 셀의 내용이 남아 있어야 한다");
    let guide = guide_runs(&core);
    let [(tail_page, guide)] = guide.as_slice() else {
        panic!("마지막 셀에 누름틀 하나가 있어야 한다");
    };
    assert!(start_cell.0 < *tail_page);
    let host = guide["parentParaIdx"].as_u64().unwrap() as usize;
    assert_eq!(start_cell.1["parentParaIdx"], host);
    assert_eq!(start_cell.1["cellPath"], path_json(&[(0, 0, 0), (0, 0, 0)]));

    let tail = vec![(0, 0, 0), (0, 79, 0)];
    let tail_address = path_json(&tail);
    assert_eq!(guide["cellPath"], tail_address);
    let tail_text: Vec<_> = all_runs
        .iter()
        .filter(|(_, run)| run["parentParaIdx"] == host && run["cellPath"] == tail_address)
        .filter(|(_, run)| run["charStart"].is_number())
        .filter(|(_, run)| {
            run["text"]
                .as_str()
                .is_some_and(|content| !content.is_empty())
        })
        .map(|(page, run)| (*page, run["text"].as_str().unwrap()))
        .collect();
    assert_eq!(tail_text, [(*tail_page, "앞 "), (*tail_page, " 뒤")]);

    assert!(core.set_active_field_by_path(0, host, &tail, 2));
    assert!(guide_runs(&core).is_empty());
    core.clear_active_field();
    assert_eq!(guide_runs(&core), [(*tail_page, guide.clone())]);
}
