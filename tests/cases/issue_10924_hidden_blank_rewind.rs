//! 관계형·고정형. 빈 줄 감추기로 감춘 문단 뒤 문단의 쪽 소속(#10924).
//! 주석 갱신: 2026-12-27 14:53 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 3쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 100.00 / 99.99 (수정 전 Native 0.28)
//! - 1쪽 100.00 / 100.00, 2쪽 100.00 / 99.99, 3쪽 100.00 / 99.99
//!
//! 증거: `mydocs/pr/assets/issue_10924/{native,wasm,base}/`.
//!
//! 견본은 공공 설문 보고서(1051000-201200058)의 첫 문단과 문단 81~111만 남기고 글을 중립
//! 문자로, 그림을 단색으로 바꾼 것이다. 저장 줄과 문단 속성은 그대로다. 기준 PDF는
//! 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::document::Document;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10924/hidden-blank-lines-page-end.hwp";
/// 2쪽 끝에서 감춘 빈 문단 두 개(15, 16) 뒤의 수식 줄과 3쪽 첫 문단.
const FORMULA: usize = 17;
const NEXT_HEADING: usize = 18;

fn edited(change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

/// 쪽(1부터) 본문에서 이 문단의 글줄 위끝과 아래끝.
fn line(doc: &HwpDocument, page: u32, para: usize) -> Option<(f64, f64)> {
    fn find(node: &Value, para: usize) -> Option<(f64, f64)> {
        if node["type"] == "TextLine" && node["pi"] == para {
            let top = node["bbox"]["y"].as_f64()?;
            return Some((top, top + node["bbox"]["h"].as_f64()?));
        }
        let skip = ["Table", "Header", "Footer"];
        let children = node["children"].as_array().into_iter().flatten();
        children
            .filter(|child| !skip.iter().any(|kind| child["type"] == *kind))
            .find_map(|child| find(child, para))
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    find(&serde_json::from_str(&tree).expect("JSON"), para)
}

/// 감춘 빈 문단 뒤의 수식 줄은 저장 위치대로 같은 쪽 끝에 남고 다음 제목이 새 쪽을 연다.
#[test]
fn line_after_hidden_blanks_stays_on_the_page() {
    let doc = edited(|_| {});
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    let body_bottom = 1122.5 - 7087.0 / 75.0;
    let (_, bottom) = line(&doc, 2, FORMULA).expect("2쪽의 수식 줄");
    assert!(bottom <= body_bottom, "{bottom:.1} / {body_bottom:.1}");
    assert!(line(&doc, 2, NEXT_HEADING).is_none());
    assert!(line(&doc, 3, NEXT_HEADING).is_some());
}

/// 반례: 감춘 문단 뒤에서 저장 위치가 쪽 위로 돌아가면 그 문단은 새 쪽을 연다.
#[test]
fn line_rewound_to_the_page_top_after_hidden_blanks_opens_a_page() {
    let doc = edited(|document| {
        document.sections[0].paragraphs[FORMULA].line_segs[0].vertical_pos = 0;
    });
    assert!(line(&doc, 2, FORMULA).is_none());
    assert!(line(&doc, 3, FORMULA).is_some());
}

/// 반례: 빈 줄 감추기가 꺼지면 빈 문단이 제 높이를 차지해 수식 줄이 다음 쪽으로 간다.
#[test]
fn shown_blanks_push_the_line_to_the_next_page() {
    let doc = edited(|document| {
        document.sections[0].section_def.hide_empty_line = false;
    });
    assert!(line(&doc, 2, FORMULA).is_none());
}
