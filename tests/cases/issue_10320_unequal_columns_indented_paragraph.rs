//! 관계형: 폭이 다른 2단 영역에서 여백 있는 문단의 줄 소유·단 안 포함·여백만큼의 들여쓰기를 검사한다.
//! 주석 갱신: 2026-12-15 07:30 KST (새 파일, 측정 2026-12-15).
//! 고정형: 전체 쪽수 1(한컴 2024 Print 1쪽).
//! 합성 입력 tests/fixtures/issue10320/unequal_columns_indented.hwpx(단 너비 14862/16965HU,
//! 문단 왼쪽·오른쪽 여백 2320HU), 독립 기준 pdf/issue10320/unequal_columns_indented-2024.pdf
//! (Hwp 2024 13.0.0.4225, Hancom PDF 1.3.0.550). 한컴은 네 문단을 모두 인쇄하고 왼쪽 여백 문단의
//! 줄 원점이 같은 단의 여백 없는 문단보다 30.86px 오른쪽이다.
//! 측정: scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96, 색상 경계 보정 전 2px raw.
//! Native 1쪽 100.00(수정 전 25.54), fresh WASM 1쪽 100.00. 두 경로 전 1쪽 최저도 100.00.
//! 증적: mydocs/pr/assets/issue_10320/.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const FIXTURE: &str = "tests/fixtures/issue10320/unequal_columns_indented.hwpx";
const MARGIN_PX: f64 = 2320.0 / 75.0;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("재현 입력")).expect("HWPX 읽기");
    assert_eq!(core.page_count(), 1, "독립 Print 전체 쪽수");
    core
}

fn text(node: &RenderNode) -> String {
    let mut out = String::new();
    fn go(node: &RenderNode, out: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.push_str(&run.text);
        }
        for child in &node.children {
            go(child, out);
        }
    }
    go(node, &mut out);
    out.chars().filter(|c| !c.is_whitespace()).collect()
}

/// (단 노드, 그 단의 줄들)
fn columns(root: &RenderNode) -> Vec<(&RenderNode, Vec<&RenderNode>)> {
    fn find<'a>(node: &'a RenderNode, cols: &mut Vec<&'a RenderNode>) {
        if matches!(node.node_type, RenderNodeType::Column(_)) {
            cols.push(node);
        }
        for child in &node.children {
            find(child, cols);
        }
    }
    let mut nodes = Vec::new();
    find(root, &mut nodes);
    nodes
        .into_iter()
        .map(|col| {
            let mut lines = Vec::new();
            fn lines_of<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
                if matches!(node.node_type, RenderNodeType::TextLine(_)) {
                    out.push(node);
                }
                for child in &node.children {
                    lines_of(child, out);
                }
            }
            lines_of(col, &mut lines);
            (col, lines)
        })
        .collect()
}

fn first_line<'a>(lines: &[&'a RenderNode], prefix: &str) -> &'a RenderNode {
    let found: Vec<_> = lines
        .iter()
        .copied()
        .filter(|line| text(line).starts_with(prefix))
        .collect();
    assert_eq!(found.len(), 1, "「{prefix}」 문단 첫 줄의 단일 소유");
    found[0]
}

#[test]
fn indented_paragraphs_stay_in_their_unequal_columns() {
    let core = load();
    let tree = core.build_page_render_tree(0).unwrap();
    let cols = columns(&tree.root);
    let multi: Vec<_> = cols.iter().filter(|(_, lines)| !lines.is_empty()).collect();
    // 한 단 영역(TOP) + 다단 영역 두 단.
    let left = multi
        .iter()
        .find(|(_, lines)| lines.iter().any(|l| text(l).starts_with("LEFT")))
        .expect("왼쪽 단");
    let right = multi
        .iter()
        .find(|(_, lines)| lines.iter().any(|l| text(l).starts_with("RIGHT")))
        .expect("오른쪽 단");

    let whole = |lines: &[&RenderNode]| lines.iter().map(|l| text(l)).collect::<String>();
    let left_text = whole(&left.1);
    let right_text = whole(&right.1);
    for (column, marker) in [
        (&left_text, "LEFT왼쪽여백"),
        (&left_text, "LEFT여백없음"),
        (&right_text, "RIGHT오른쪽여백"),
        (&right_text, "RIGHT왼쪽여백"),
    ] {
        assert_eq!(
            column.matches(marker).count(),
            1,
            "「{marker}」 문단이 자기 단에 한 번"
        );
        let start = column.find(marker).unwrap();
        assert!(
            column[start..].contains("그려져야합니다."),
            "「{marker}」 문단의 끝까지 보존"
        );
    }

    // 여백만큼 안쪽에서 시작하고 자기 단 안에 들어간다.
    for (col, lines, indented, plain) in [
        (left.0, &left.1, "LEFT왼쪽여백", "LEFT여백없음"),
        (right.0, &right.1, "RIGHT왼쪽여백", "RIGHT오른쪽여백"),
    ] {
        let a = first_line(lines, indented);
        let b = first_line(lines, plain);
        assert!(
            (a.bbox.x - b.bbox.x - MARGIN_PX).abs() <= 0.5,
            "왼쪽 여백 {MARGIN_PX:.2}px: {indented} x={}, {plain} x={}",
            a.bbox.x,
            b.bbox.x
        );
        for line in lines.iter() {
            assert!(
                line.bbox.x >= col.bbox.x - 0.5
                    && line.bbox.x + line.bbox.width <= col.bbox.x + col.bbox.width + 0.5,
                "줄이 단 밖: 줄 {:?}, 단 {:?}",
                line.bbox,
                col.bbox
            );
        }
    }
    assert!(
        left.0.bbox.x + left.0.bbox.width <= right.0.bbox.x,
        "두 단은 겹치지 않는다"
    );
}
