//! 관계형·고정형.
//! 주석 갱신: 2026-12-01T20:08:44+09:00 (신규 파일).
//! 2026-12-01 측정 raw(96dpi, `scripts/visual_sweep.py --silhouette-only --compat 2024`, PDF 래스터 pypdfium2):
//! 1쪽 Native 100.00% / fresh WASM 100.00%, 2쪽 Native 99.62% / fresh WASM 99.55%;
//! 전2쪽 최저 Native 99.62% / fresh WASM 99.55% (수정 전 devel `a85b3941fb` Native 0.46% / 0.00%).
//! 기준: pdf/issue8651/policy_research_review_application-hwp2024.pdf (한/글 2024 13.0.0.4225 Print, 2쪽).
//! 근거: mydocs/pr/assets/issue_8651/native·wasm·base-native/policy_research_review_application_silhouette.tsv.
//!
//! Issue #8651: 쪽보다 큰 쪽나눔 없음 비-TAC 자리차지 표(선언 946.7px > 본문 933.6px, 문단 기준
//! 세로 offset 1450HU)가 보이는 글자 「<서식1>」를 가진 호스트 글줄과 같은 1쪽에 남았다.
//! 저장 사다리는 뒤 빈 문단을 호스트 줄 바로 다음(vpos 0 → 1760 → 3680 → 5280)에 이어 두므로
//! 표는 이 쪽 흐름을 밀지 않고 다음 쪽으로 이월된다. 한/글 2024 Print 도 1쪽에 「<서식1>」 줄만,
//! 2쪽 맨 위에 표만 그린다(2쪽 괘선 149~1003px, rhwp 수정 후 같은 값).
//!
//! 관계 검사: 호스트 글줄과 뒤 빈 문단은 표보다 앞쪽에 남고, 표는 정확히 한 번 그 다음 쪽에만
//! 놓이며, 표가 놓인 쪽에는 글줄 아이템이 없다. 고정 검사: 전체 쪽수 = 독립 PDF 쪽수(2).

#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

const SAMPLE: &str = "samples/issue8651/policy_research_review_application.hwp";
/// 독립 한/글 2024 Print PDF(`pdf/issue8651/…-hwp2024.pdf`)의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
enum Item {
    Table { para: usize },
    Text { para: usize },
}

fn load_doc() -> rhwp::wasm_api::HwpDocument {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("read {SAMPLE}: {e}"));
    rhwp::wasm_api::HwpDocument::from_bytes(&bytes)
        .unwrap_or_else(|e| panic!("parse {SAMPLE}: {e}"))
}

fn para_index(line: &str) -> usize {
    line.split_whitespace()
        .find_map(|token| token.strip_prefix("pi="))
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| panic!("pi= 가 없는 쪽 아이템: {line}"))
}

fn page_items(doc: &rhwp::wasm_api::HwpDocument, page: u32) -> Vec<Item> {
    doc.dump_page_items(Some(page))
        .lines()
        .filter_map(|line| {
            let kind = line.split_whitespace().next()?;
            match kind {
                "Table" | "PartialTable" => Some(Item::Table {
                    para: para_index(line),
                }),
                "FullParagraph" | "PartialParagraph" => Some(Item::Text {
                    para: para_index(line),
                }),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn oversized_none_table_moves_alone_to_the_next_page() {
    let doc = load_doc();
    assert_eq!(
        doc.page_count(),
        PRINT_PAGE_COUNT,
        "전체 쪽수는 독립 한/글 2024 Print 와 같아야 한다"
    );

    let pages: Vec<Vec<Item>> = (0..doc.page_count()).map(|p| page_items(&doc, p)).collect();
    let table_pages: Vec<usize> = pages
        .iter()
        .enumerate()
        .flat_map(|(page, items)| {
            items
                .iter()
                .filter(|item| matches!(item, Item::Table { para: 0 }))
                .map(move |_| page)
        })
        .collect();
    assert_eq!(
        table_pages.len(),
        1,
        "호스트 문단 0 의 표는 누락·중복·분할 없이 한 번만 놓인다: {pages:?}"
    );
    let table_page = table_pages[0];

    let host_page = pages
        .iter()
        .position(|items| items.contains(&Item::Text { para: 0 }))
        .unwrap_or_else(|| panic!("호스트 글줄 「<서식1>」이 어느 쪽에도 없다: {pages:?}"));
    assert!(
        host_page < table_page,
        "표는 호스트 글줄 다음 쪽으로 이월되어야 한다(수정 전에는 같은 1쪽): \
         host={host_page} table={table_page} {pages:?}"
    );

    for para in 1..=3 {
        let page = pages
            .iter()
            .position(|items| items.contains(&Item::Text { para }))
            .unwrap_or_else(|| panic!("빈 문단 {para} 누락: {pages:?}"));
        assert_eq!(
            page, host_page,
            "저장 사다리상 호스트 줄 뒤에 이어지는 빈 문단 {para} 은 호스트와 같은 쪽에 남는다: {pages:?}"
        );
    }

    assert!(
        pages[table_page]
            .iter()
            .all(|item| matches!(item, Item::Table { .. })),
        "이월된 표의 쪽에는 글줄 아이템이 없다(한/글 Print 2쪽은 표만): {pages:?}"
    );
}
