//! 검사 유형: 관계형·고정형. 쪽 끝에서 나뉘는 행의 두 문단이 어느 쪽에 놓이는지(관계형)와 전체 쪽수(고정형)를 본다.
//! 주석 갱신 2027-01-02 15:45 KST. 새 파일.
//!
//! 측정: 2027-01-02, 96 DPI, `silhouette_raw_match_percent`. 검증한 코드 `2407e02685`.
//!
//! 원본: `samples/issue11358/2012-eco-city-report-p38-42.hwp`, 5쪽(275쪽 보고서의 38~42쪽 발췌).
//! 기준: `pdf/issue11358/2012-eco-city-report-p38-42-2020.pdf`(한/글 2020 Print, 5쪽).
//!
//! | 쪽 | Native | fresh WASM |
//! | --- | --- | --- |
//! | 1 | 99.37 | 99.39 |
//! | 2 | 99.93 | 99.93 |
//! | 3 | 99.92 | 99.93 |
//! | 4 | 99.71 | 99.72 |
//! | 5 | 99.69 | 99.71 |
//!
//! 전쪽 최저는 Native 99.37, fresh WASM 99.39이다.
//! 전쪽 TSV와 비교 그림은 `mydocs/pr/assets/issue_11358/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue11358/2012-eco-city-report-p38-42.hwp";

fn text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
    }
    node.children.iter().for_each(|child| text(child, out));
}

fn row_text(node: &RenderNode, para: usize, row: u16, out: &mut String) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(para) {
            for child in &node.children {
                if matches!(&child.node_type, RenderNodeType::TableCell(cell) if cell.row == row) {
                    text(child, out);
                }
            }
        }
        return;
    }
    node.children
        .iter()
        .for_each(|child| row_text(child, para, row, out));
}

/// 첫 줄 뒤에 이을 문단이 남은 행은 첫 줄이 드는 쪽에서 열리고, 다음 쪽에서 이어진다.
#[test]
fn issue_11358_row_with_more_lines_opens_where_its_first_line_fits() {
    let core = DocumentCore::from_bytes(&std::fs::read(SAMPLE).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), 5, "한/글 2020 Print 쪽수");
    let row = |number: u32, para, row| {
        let mut out = String::new();
        let tree = core.build_page_render_tree(number - 1).expect("조판");
        row_text(&tree.root, para, row, &mut out);
        out
    };
    let (first, second) = ("정책", "(Wastereductionandpolicies)");
    let (head, tail) = (row(2, 18, 21), row(3, 18, 21));
    assert!(head.contains(first) && !head.contains(second), "2쪽 {head}");
    assert!(tail.contains(second) && !tail.contains(first), "3쪽 {tail}");
    // 뒤 표의 나눔 위치도 기준 PDF와 같다: 행 14는 3쪽에서 끝나고 4쪽은 행 15부터다.
    assert!(!row(3, 22, 14).is_empty() && row(4, 22, 14).is_empty());
    assert!(!row(4, 22, 15).is_empty());
}
