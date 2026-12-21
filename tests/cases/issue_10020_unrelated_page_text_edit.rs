//! 관계형·고정형. 본문을 고친 뒤 다른 쪽의 글자와 위치를 대조하고 원본 35쪽을 확인한다.
//! 주석 갱신 2026-12-22T13:11:03+09:00. 직전 파일 변경 2026-12-21T13:05:37+09:00 (19bfdc969df9eca535a9d80b37a1fadb9cb13c18).
//! 2026-12-21 원본 35쪽을 96 DPI, 2px 허용 범위의 raw 실루엣으로 대조했다.
//! Native / fresh WASM 순서로 1쪽 99.74282% / 99.69043%, 3쪽 99.97223% / 99.98945%,
//! 13쪽 100.00000% / 99.94022%, 14쪽 100.00000% / 99.94818%, 15쪽 99.98427% / 99.88499%.
//! 전쪽 최저는 99.13533% / 98.90309%다. 편집 후에는 위치 관계를 확인한다.
//! 근거는 mydocs/pr/assets/issue10020/20261221-split-rows/README.md에 있다.
use rhwp::document_core::DocumentCore;
use std::path::Path;

#[derive(Debug, PartialEq)]
struct Run {
    text: String,
    bounds: [f64; 4],
}

fn page_runs(core: &DocumentCore) -> Vec<Vec<Run>> {
    (0..core.page_count())
        .map(|page| {
            let layout: serde_json::Value =
                serde_json::from_str(&core.get_page_text_layout_native(page).unwrap()).unwrap();
            layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|run| Run {
                    text: run["text"].as_str().unwrap().to_owned(),
                    bounds: ["x", "y", "w", "h"].map(|key| run[key].as_f64().unwrap()),
                })
                .collect()
        })
        .collect()
}

#[test]
fn same_width_body_edit_preserves_unrelated_pages_and_reopen() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/synam-001.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let before = page_runs(&core);
    assert_eq!(before.len(), 35);
    core.delete_text_native(0, 7, 2, 2).unwrap();
    core.insert_text_native(0, 7, 2, "검증").unwrap();
    let edited = page_runs(&core);
    assert_eq!(edited.len(), before.len());
    assert!(!edited[0]
        .iter()
        .map(|run| &run.text)
        .eq(before[0].iter().map(|run| &run.text)));
    let changed: Vec<_> = before
        .iter()
        .zip(&edited)
        .enumerate()
        .filter_map(|(page, (original, candidate))| (original != candidate).then_some(page + 1))
        .collect();
    assert_eq!(changed, vec![1]);
    let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    let saved = page_runs(&reopened);
    assert_eq!(saved.len(), edited.len());
    for (page, (left, right)) in saved.iter().zip(&edited).enumerate() {
        assert!(
            left.iter()
                .map(|run| &run.text)
                .eq(right.iter().map(|run| &run.text)),
            "{}쪽 글자",
            page + 1
        );
        if page != 0 {
            assert!(left == right, "{}쪽 글줄 위치", page + 1);
        }
    }
}
