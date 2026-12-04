//! 관계형·고정형: 글자처럼 취급한 표의 쪽 소유와 한컴 기준의 표 높이를 확인한다.
//! 주석 갱신 2026-12-05T01:15:42+09:00, 직전 파일 커밋 2026-12-04T23:09:52+09:00 (c77fc3b368bd8de955f3963394148403d1d59e90).
//! 2026-12-04~05 측정, 96 DPI 색상 경계 보정 전 2px 실루엣, compat 2022, 코드 bf6d89816e13.
//! 중첩 fit·over·page-end와 평면 page-end는 각각 2쪽이다. Native 전쪽 100.00%.
//! fresh WASM은 중첩 page-end와 평면 page-end의 1쪽 99.99%, 나머지 6쪽 100.00%다.
//! 데스크톱 한컴 2020 Print는 pdf/issue9699/, 전쪽 TSV는 mydocs/pr/assets/issue_9699/integration/.
//! 확대 대조는 mydocs/pr/assets/issue_9763/integration/controls-review.png에 있다.
//!
//! # 무엇이 깨져 있었나
//!
//! 저장 줄 없는 문단은 format 이 표 줄을 다시 만든다. host 에 글자(공백 포함)가 있으면 조성 줄
//! 높이가 이미 `표 높이 + 바깥 여백(위+아래)` 이다. 쪽 넣기 판정(`tac_fit`)은 여기에 바깥 여백을
//! 한 번 더 더해, 남은 자리에 들어가는 표를 통째로 다음 쪽으로 보냈다. 칸에 중첩 표가 없으면
//! 다른 경로(표·글줄 재조판)가 받아 같은 모양의 표가 제자리에 남으므로, 중첩 표 유무만으로 쪽이 갈렸다.
//!
//! # 기대값의 출처
//!
//! - 재현물 `samples/issue9699/*.hwp` 는 한/글 2022 저장본 `samples/issue8493/table_tail.hwp`
//!   를 레코드만 고친 것이다(생성기 같은 폴더). 문서 전체에 저장 줄이 없다. 표는 글자처럼 취급,
//!   글 앞으로, 바깥 여백 1mm, host 는 표 뒤 공백 3자다.
//! - `cold-tac-nested-page-end.hwp`: 표 66000HU(880.0px) + 여백 7.6px = 887.6px 가 남은 자리
//!   890.9px 에 들어간다. 여백을 두 번 세면 895.2px 로 넘친다.
//! - `cold-tac-flat-page-end.hwp`: 같은 문서에서 칸의 중첩 표만 뺀 대조군. 수정 전에도 1쪽에 남는다.
//! - 데스크톱 한/글 2020 Print(`pdf/issue9699/*-2020.pdf`): nested-fit·nested-page-end 는 표가 1쪽,
//!   nested-over(표 + 여백 894.2px)는 표가 2쪽이다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const NESTED: &str = "samples/issue9699/cold-tac-nested-page-end.hwp";
const FLAT: &str = "samples/issue9699/cold-tac-flat-page-end.hwp";

fn load(sample: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("재현물 {sample} 읽기: {e}"));
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

/// 쪽에 그려진 가장 큰 표의 높이(px). 중첩 표는 바깥 표보다 작다.
fn largest_table_height(node: &RenderNode) -> f64 {
    let own = match node.node_type {
        RenderNodeType::Table(_) => node.bbox.height,
        _ => 0.0,
    };
    node.children
        .iter()
        .map(largest_table_height)
        .fold(own, f64::max)
}

fn has_text(node: &RenderNode, text: &str) -> bool {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.text.contains(text) {
            return true;
        }
    }
    node.children.iter().any(|child| has_text(child, text))
}

fn first_page_table_height(sample: &str) -> f64 {
    let doc = load(sample);
    let tree = doc.build_page_render_tree(0).expect("1쪽 렌더 트리");
    largest_table_height(&tree.root)
}

#[test]
fn cold_tac_table_with_nested_table_stays_on_page_when_it_fits() {
    let height = first_page_table_height(NESTED);
    assert!(
        (height - 880.0).abs() <= 1.0,
        "표 880px + 여백 7.6px 는 남은 890.9px 에 들어가므로 1쪽에 있어야 한다 (1쪽 표 높이 {height:.1})"
    );
    let doc = load(NESTED);
    let first = doc.build_page_render_tree(0).expect("1쪽 렌더 트리");
    assert!(has_text(&first.root, "NESTED"), "중첩 표가 1쪽에 없다");
}

#[test]
fn nested_table_in_cell_does_not_change_tac_table_page() {
    let nested = first_page_table_height(NESTED);
    let flat = first_page_table_height(FLAT);
    assert!(
        (nested - flat).abs() <= 1.0,
        "칸 속 중첩 표 유무로 표의 쪽이 달라졌다 (중첩 {nested:.1} / 대조군 {flat:.1})"
    );
}

#[test]
fn cold_tac_table_moves_when_table_and_margin_overflow() {
    const OVER: &str = "samples/issue9699/cold-tac-nested-over.hwp";
    let height = first_page_table_height(OVER);
    assert!(
        height < 100.0,
        "표 + 여백 894.2px 는 남은 890.9px 를 넘으므로 데스크톱처럼 2쪽으로 가야 한다 (1쪽 표 높이 {height:.1})"
    );
}
