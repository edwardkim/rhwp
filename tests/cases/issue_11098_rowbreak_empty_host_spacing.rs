//! 고정형·관계형 — 빈 문단에 놓인 표의 행 소속과 뒤 그림의 쪽, 저장 후 쪽수.
//! 주석 갱신 2027-01-01T02:07:50+09:00. 직전 변경 179541a67c 2027-01-01T01:15:35+09:00.
//! 2027-01-01 공개 비교 문서 rowbreak-empty-host.hwp, 한글 2024 인쇄본, 96 DPI, 2px raw.
//! 총 2쪽 중 1·2쪽 모두 Native와 fresh WASM 100.00%로 두 경로의 최저값도 100.00%다.
//! 근거는 mydocs/pr/assets/rowbreak-empty-host/rowbreak-empty-host-{native,wasm}-silhouette.tsv.
//! 아래 편집 문서의 기대 쪽수는 별도로 한글 2024에서 인쇄한 결과다(#11114).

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
            // 2행이면 표 다음의 그림이 이어받기 쪽에 들어간다. 3·4행이면
            // 그림 문단의 위 간격까지 들어가지 않아 다음 쪽을 연다.
            let mut picture_pages = Vec::new();
            for page in 0..3 {
                let items = doc.dump_page_items(Some(page));
                for line in items.lines() {
                    if line.trim_start().starts_with("Shape ") && line.contains("pi=5 ") {
                        picture_pages.push(page + 1);
                    }
                }
            }
            let picture_page = if row_count == 2 { 2 } else { 3 };
            assert_eq!(picture_pages, [picture_page], "{row_count}행 {state}");
            assert_eq!(doc.page_count(), hangul_pages, "{row_count}행 {state}");
        }
    }
}
