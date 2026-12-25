//! 관계형·고정형. 한 문단에 붙은 어울림 표 셋의 쪽 소속과 바깥 여백 (#10846, #10847).
//! 주석 갱신: 2026-12-25 23:32 KST (새 파일)
//! 측정: 2026-12-25, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 14쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 99.19 / 99.25 (수정 전 Native 15쪽, 최저 4.59)
//! - 1쪽 99.99 / 99.99, 4쪽 99.99 / 99.99
//!
//! 증거: `mydocs/pr/assets/issue_10846/{native,wasm,base}/`.
//!
//! 견본은 공개된 조례 별표(18248495)이고 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
//! 위치 기대값은 표의 저장 세로 오프셋과 바깥 위 여백 283HU에서 정했고, 인쇄본의 위 괘선과 같다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const HU: f64 = 96.0 / 7200.0;
const SAMPLE: &str = "samples/issue10846/disaster-headquarters-annex.hwp";
/// 문단 0에 어울림으로 붙은 세 표의 컨트롤 번호. 선언 순서는 큰 표, 제목 표, 뒤 표다.
const DUTIES: u64 = 3;
const TITLE: u64 = 4;
const NEXT: u64 = 5;

struct Node {
    kind: String,
    para: Option<u64>,
    control: Option<u64>,
    in_table: bool,
    text: String,
    top: f64,
    bottom: f64,
}

fn load() -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    HwpDocument::from_bytes(&std::fs::read(&path).expect("견본 읽기")).expect("견본 파싱")
}

fn nodes(doc: &HwpDocument, page: u32) -> Vec<Node> {
    fn walk(node: &Value, in_table: bool, out: &mut Vec<Node>) {
        let edge = |key: &str| node["bbox"][key].as_f64().unwrap_or_default();
        let kind = node["type"].as_str().unwrap_or_default().to_string();
        let inside = in_table || kind == "Table";
        out.push(Node {
            para: node["pi"].as_u64(),
            control: node["ci"].as_u64(),
            in_table,
            text: node["text"].as_str().unwrap_or_default().to_string(),
            top: edge("y"),
            bottom: edge("y") + edge("h"),
            kind,
        });
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, inside, out);
        }
    }
    let tree = doc.get_page_render_tree(page).expect("렌더 트리");
    let mut out = Vec::new();
    walk(&serde_json::from_str(&tree).expect("JSON"), false, &mut out);
    out
}

/// 문단 0에 붙은 표들을 그리는 순서대로 `(컨트롤, 위끝, 아래끝)`으로 모은다.
fn anchored_tables(page: &[Node]) -> Vec<(u64, f64, f64)> {
    page.iter()
        .filter(|n| n.kind == "Table" && !n.in_table && n.para == Some(0))
        .map(|n| (n.control.expect("컨트롤 번호"), n.top, n.bottom))
        .collect()
}

fn body_top(page: &[Node]) -> f64 {
    page.iter()
        .find(|n| n.kind == "Body")
        .expect("본문 영역")
        .top
}

#[test]
fn page_count_matches_hancom() {
    assert_eq!(load().page_count(), 14, "한/글 2020 Print 전체 쪽수");
}

/// 뒤에 선언된 제목 표가 큰 표 위 빈 자리에 들어가고, 큰 표는 같은 문단 원점에서 자기
/// 세로 오프셋만큼 내려온다. 큰 표는 1~3쪽, 뒤 표는 4쪽에 있다.
#[test]
fn square_tables_keep_their_own_offsets_from_the_shared_paragraph() {
    let doc = load();
    let first = nodes(&doc, 0);
    let mut tables = anchored_tables(&first);
    tables.sort_by(|a, b| a.1.total_cmp(&b.1));
    let owners: Vec<u64> = tables.iter().map(|t| t.0).collect();
    assert_eq!(owners, [TITLE, DUTIES], "1쪽의 두 표");
    assert!(tables[0].2 <= tables[1].1, "두 표는 겹치지 않는다");

    // 표의 저장 세로 오프셋과 바깥 위 여백. 둘 다 문단 위끝에서 잰다.
    for (table, offset) in tables.iter().zip([1940, 6933]) {
        let drop = table.1 - body_top(&first);
        let expected = f64::from(offset + 283) * HU;
        assert!(
            (drop - expected).abs() <= 0.5,
            "컨트롤 {} 위끝 {drop:.2}, 기대 {expected:.2}",
            table.0
        );
    }

    for (page, owner) in [(1, DUTIES), (2, DUTIES), (3, NEXT)] {
        let owners: Vec<u64> = anchored_tables(&nodes(&doc, page))
            .iter()
            .map(|t| t.0)
            .collect();
        assert_eq!(owners, [owner], "{}쪽의 표", page + 1);
    }
}

/// 반례: 뒤 표의 선언 상자는 먼저 선언된 큰 표와 겹치므로 문단 원점을 쓰지 않는다. 큰 표에
/// 밀려 새 쪽을 열면 세로 오프셋 없이 바깥 위 여백만 둔다.
#[test]
fn overlapping_table_opens_the_next_page_without_its_offset() {
    let page = nodes(&load(), 3);
    let lead = anchored_tables(&page)[0].1 - body_top(&page);
    assert!((lead - 283.0 * HU).abs() <= 0.5, "4쪽 표 위 간격 {lead:.2}");
}

/// 문단 0의 글은 문단이 열린 1쪽에 한 번만 나온다.
#[test]
fn host_text_is_drawn_once() {
    let doc = load();
    let count: Vec<usize> = (0..4)
        .map(|page| {
            nodes(&doc, page)
                .iter()
                .filter(|n| n.kind == "TextRun" && !n.in_table && n.para == Some(0))
                .filter(|n| n.text.contains("별표"))
                .count()
        })
        .collect();
    assert_eq!(count, [1, 0, 0, 0], "쪽별 「[별표 1]」 수");
}
