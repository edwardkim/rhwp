//! 관계형·고정형. 문서 #599의 앞 줄 표 아래 둘째 줄에서 시작해 세 쪽에 걸쳐 나뉘는 표를 검사한다.
//! 주석 갱신 2027-01-01T07:17:45+09:00
//! 관계형은 두 표의 순서, 안쪽 표 행의 쪽 소속·중복 없음, 표 뒤 빈 두 줄이고, 고정형은 한글 2020 인쇄본의
//! 표 괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs599/airport-cctv-rfp-split-table-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 4쪽(원본과 같음).
//!   Native / fresh WASM: 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00, 4쪽 100.00 / 100.00.
//!   전쪽 최저 Native 100.00, fresh WASM 100.00(네 쪽 모두 같음).
//! 입력은 40쪽 관세행정 연구보고서 37~40쪽의 문단을 잘라 한글 2020으로 저장한 HWP다.
//! 증거: mydocs/pr/assets/issue_599_split_table_second_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn tables<'a>(node: &'a RenderNode, out: &mut Vec<(&'a RenderNode, (u16, u16))>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        out.push((node, (table.row_count, table.col_count)));
    }
    node.children.iter().for_each(|child| tables(child, out));
}

/// 표에 직접 속한 칸의 행 번호(겹치는 값 없이, 그린 순서).
fn rows(table: &RenderNode) -> Vec<u16> {
    let mut rows: Vec<u16> = table
        .children
        .iter()
        .filter_map(|child| match &child.node_type {
            RenderNodeType::TableCell(cell) => Some(cell.row),
            _ => None,
        })
        .collect();
    rows.dedup();
    rows
}

fn text_top(node: &RenderNode, needle: &str) -> Option<f64> {
    if let RenderNodeType::TextLine(_) = &node.node_type {
        let text: String = node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect();
        if text.contains(needle) {
            return Some(node.bbox.y);
        }
    }
    node.children
        .iter()
        .find_map(|child| text_top(child, needle))
}

fn near(name: &str, actual: f64, print: f64) {
    assert!(
        (actual - print).abs() <= 2.0,
        "{name} {actual:.2}, 한글 {print:.2}"
    );
}

#[test]
fn docs_599_table_on_the_second_line_splits_like_hancom() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs599/airport-cctv-rfp-split-table.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 4, "한글 2020 인쇄본의 쪽수");
    let trees: Vec<_> = (1..4)
        .map(|page| core.build_page_render_tree(page).expect("render tree"))
        .collect();
    let find = |page: usize, shape: (u16, u16)| -> &RenderNode {
        let mut found = Vec::new();
        tables(&trees[page].root, &mut found);
        found
            .iter()
            .find(|(_, size)| *size == shape)
            .unwrap_or_else(|| panic!("{}쪽에 {shape:?} 표가 없다", page + 2))
            .0
    };
    let bottom = |node: &RenderNode| node.bbox.y + node.bbox.height;
    const TITLE: (u16, u16) = (1, 3);
    const FORM: (u16, u16) = (11, 8);
    const GOALS: (u16, u16) = (9, 6);

    // 둘째 줄에 앵커된 표는 첫 줄의 제목 표 아래에서 시작한다.
    let (title, form) = (find(0, TITLE), find(0, FORM));
    assert!(
        form.bbox.y >= bottom(title),
        "표 {:.2}이 앞 줄 표 끝 {:.2}보다 위에 있다",
        form.bbox.y,
        bottom(title)
    );
    near("2쪽 표 위끝", form.bbox.y, 189.7);

    // 칸 안 표의 아홉 행은 두 쪽에 빠짐과 겹침 없이 나뉜다.
    let (first, rest) = (find(1, GOALS), find(2, GOALS));
    assert_eq!(rows(first), [0, 1, 2, 3, 4, 5], "3쪽의 행");
    assert_eq!(rows(rest), [6, 7, 8], "4쪽의 행");
    near("3쪽 안쪽 표 끝", bottom(first), 992.4);
    near("3쪽 바깥 표 끝", bottom(find(1, FORM)), 1004.3);
    near("4쪽 안쪽 표 위끝", rest.bbox.y, 127.1);
    near("4쪽 바깥 표 끝", bottom(find(2, FORM)), 557.0);

    // 표 뒤에 저장된 빈 두 줄(3520HU)이 다음 글 앞에 남는다.
    let after = text_top(&trees[2].root, "[최종성과물]").expect("표 뒤 글");
    assert!(
        after - bottom(rest) >= 3520.0 / 75.0,
        "표 끝 {:.2}과 다음 글 {after:.2} 사이에 빈 두 줄이 없다",
        bottom(rest)
    );
}
