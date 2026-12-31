//! 관계형·고정형. 문서 #820의 병합 칸이 걸친 행을 쪽 끝에서 닫는 자리와 줄을 밀지 않은 가로 막대의 자리를 검사한다.
//! 주석 갱신 2026-12-31T19:38:39+09:00
//! 관계형은 표 행의 쪽 소속·빠짐·겹침이고, 고정형은 한글 2020 인쇄본의 표 끝 선과 막대 위끝(±2px)이다.
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs820/regional-welfare-plan-2-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 370쪽(원본과 같음).
//!   Native / fresh WASM: 3쪽 100.00 / 100.00, 357쪽 99.72 / 99.74, 358쪽 99.76 / 99.78, 359쪽 99.70 / 99.74.
//!   전쪽 최저 Native 98.40(176쪽), fresh WASM 98.41(176쪽).
//! 증거: mydocs/pr/assets/issue_820_spanned_row_page_end/
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn open() -> DocumentCore {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/docs820/regional-welfare-plan-2.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    node.children.iter().for_each(|child| walk(child, out));
}

/// 사업 계획 표(157행)의 조각에서 행 번호와 표 아래 끝.
fn plan_fragment(core: &DocumentCore, page: u32) -> (BTreeSet<u16>, f64) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table = nodes
        .into_iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Table(t) if t.row_count == 157))
        .expect("157행 표");
    let bottom = table.bbox.y + table.bbox.height;
    let rows = table
        .children
        .iter()
        .filter_map(|cell| match &cell.node_type {
            // 마지막 열은 병합이 없어 행마다 한 칸이다.
            RenderNodeType::TableCell(c) if c.col == 7 => {
                assert!(
                    cell.bbox.y + cell.bbox.height <= bottom + 0.5,
                    "행 {}이 표 밖으로 나감",
                    c.row
                );
                Some(c.row)
            }
            _ => None,
        })
        .collect();
    (rows, bottom)
}

/// 357쪽의 마지막 행은 선언 높이 35.32px보다 남은 높이가 적지만 글은 다 들어간다. 한글은 이 행을
/// 쪽 끝 선에서 닫고, 358쪽은 다음 행부터 잇는다.
#[test]
fn docs_820_spanned_row_closes_on_the_page_that_holds_its_text() {
    let core = open();
    let (before, bottom) = plan_fragment(&core, 356);
    let (after, _) = plan_fragment(&core, 357);
    assert_eq!(before.last(), Some(&118), "357쪽 마지막 행");
    assert!(
        (bottom - 968.38).abs() <= 2.0,
        "357쪽 표 끝 {bottom:.2}, 한글 968.38"
    );
    // 반복 제목 행을 뺀 358쪽의 첫 행.
    let body: Vec<u16> = after.into_iter().filter(|row| *row > 1).collect();
    assert_eq!(body.first(), Some(&119), "358쪽 첫 행");
    assert!(before.iter().all(|row| !body.contains(row)), "겹친 행");
}

/// 막대의 앵커 줄은 앞 줄의 높이와 줄간격 바로 다음에 있다. 앞 줄과의 틈은 줄간격이므로
/// 막대는 그 틈이 아니라 앵커 줄의 위끝에서 시작한다.
#[test]
fn docs_820_bar_starts_at_its_line_when_it_did_not_push_the_line() {
    let core = open();
    let tree = core.build_page_render_tree(2).expect("render tree");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let mut tops: Vec<f64> = nodes
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Rectangle(_)))
        .filter(|n| n.bbox.width > 500.0 && n.bbox.height < 5.0)
        .map(|n| n.bbox.y)
        .collect();
    tops.sort_by(f64::total_cmp);
    assert_eq!(tops.len(), 2, "가로 막대 {tops:?}");
    for (top, hancom) in tops.iter().zip([236.22, 763.64]) {
        assert!((top - hancom).abs() <= 2.0, "막대 {top:.2}, 한글 {hancom}");
    }
}
