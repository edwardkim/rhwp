//! 문단 위 간격이 큰 빈 문단의 표가, 첫 행이 들어갈 자리가 있는데도 통째로 다음 쪽으로 넘어갔다.
//!
//! 한글 2024는 표를 앞 줄 바로 아래에 놓고 행 사이에서 나눈다. 쪽수는 저장한 파일을 한글 2024로
//! 인쇄한 값이다.

use rhwp::wasm_api::HwpDocument;

const GUIDE: &str = "samples/issue10204/special_education_statistics_guide_2026.hwpx";

fn open(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).unwrap()
}

/// 넣은 표(2번 문단)가 `page`쪽에 싣는 행.
fn table_rows(doc: &HwpDocument, page: u32) -> Option<String> {
    let items = doc.dump_page_items(Some(page));
    let line = items
        .lines()
        .find(|line| line.contains("Table ") && line.contains("pi=2 "))?;
    let rows = line
        .split_whitespace()
        .find_map(|word| word.strip_prefix("rows="));
    Some(rows.unwrap_or("whole").to_owned())
}

#[test]
fn table_in_a_spaced_empty_paragraph_splits_between_rows() {
    let path = format!("{}/{GUIDE}", env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read(path).unwrap();
    for (row_count, hangul_pages) in [(2u16, 92), (3, 93), (4, 93)] {
        let mut edited = open(&source);
        edited.create_table_native(0, 1, 2, row_count, 2).unwrap();
        let hwpx = open(&edited.export_hwpx_native().unwrap());
        let hwp = open(&edited.export_hwp_native().unwrap());
        let adapter = open(&edited.export_hwp_with_adapter_snapshot().unwrap());
        for (state, doc) in [
            ("편집", &edited),
            ("HWPX 재열기", &hwpx),
            ("HWP 재열기", &hwp),
            ("HWP 어댑터 재열기", &adapter),
        ] {
            assert_eq!(
                (table_rows(doc, 0), table_rows(doc, 1)),
                (Some("0..1".to_owned()), Some(format!("1..{row_count}"))),
                "{row_count}행 {state}"
            );
            assert_eq!(doc.page_count(), hangul_pages, "{row_count}행 {state}");
        }
    }
}
