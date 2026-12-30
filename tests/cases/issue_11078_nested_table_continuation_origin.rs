//! [#11078] 관계형·고정형 회귀. 양쪽 칸의 자리차지 표에서 첫 조각만 문단 오프셋을 쓴다.
//! 주석 갱신 2026-12-30 09:45:54 KST. 신규 파일.
//! 한글 2020에서 재저장한 독립 합성본 samples/issue11078/continued-saved.hwpx의 각 표가 1~3쪽에서
//! 반복 머리행 아래에 놓이는 위치와 3·7행을 나눈 지점, 마지막 행의 포함 관계를 검사한다.
//! 행과 줄 번호는 0부터 센다. 분석은 mydocs/tech/investigations/oldest3_20261230/11078.md에 있다.
//! 측정일 2026-12-30. 한글 2020 Hancom PDF, 96dpi, Visual Sweep raw 실루엣(2px 이웃).
//! continued-saved.hwpx 전쪽 순서(%) Native 100.00, 99.01, 100.00 / fresh WASM 100.00, 99.01, 100.00.
//! 전쪽 최저 99.01% / 99.01%.
//! 근거 mydocs/pr/assets/oldest3_20261230/reproductions/11078/pages.tsv.
//! 기준 pdf/issue11078/continued-saved-2020.pdf. 직접 만든 재현본을 같은 버전으로 인쇄했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn outer_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(1) && t.row_count == 2 && t.col_count == 2)
    {
        return Some(node);
    }
    node.children.iter().find_map(outer_table)
}

fn cell(parent: &RenderNode, row: u16, column: u16) -> &RenderNode {
    parent.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(c) if (c.row, c.col) == (row, column))
    }).unwrap_or_else(|| panic!("r={row}, c={column} 칸 누락"))
}

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.split_whitespace().collect();
    }
    node.children.iter().map(text).collect()
}

#[test]
fn continued_side_by_side_tables_start_below_the_repeated_header_without_repeating_the_lead() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11078/continued-saved.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), 3, "중첩 표가 세 쪽으로 이어진다");
    let Control::Table(parent) = &core.document().sections[0].paragraphs[1].controls[0] else {
        panic!("반복 머리행이 있는 바깥 표");
    };
    let mut seen = [String::new(), String::new()];
    for page_index in 0..=2 {
        let page = core.build_page_render_tree(page_index).unwrap();
        let outer = outer_table(&page.root).unwrap();
        for (side, combined) in seen.iter_mut().enumerate() {
            let col = side as u16;
            let header = cell(outer, 0, col);
            assert_eq!(text(header), ["Left", "Right"][side]);
            let body = cell(outer, 1, col);
            let nested = body.children.iter().find(|node| {
                matches!(&node.node_type, RenderNodeType::Table(t) if t.row_count == 10 && t.col_count == 1)
            }).expect("양쪽 칸의 중첩 표");
            let model = parent
                .cells
                .iter()
                .find(|c| c.row == 1 && c.col == col)
                .unwrap();
            let host = &model.paragraphs[4];
            let Control::Table(child) = &host.controls[0] else {
                panic!("문단 기준 안쪽 표");
            };
            let top = i32::from(model.effective_padding(&parent.padding).top)
                + i32::from(child.outer_margin_top);
            let px = |hu: i32| f64::from(hu) * 96.0 / 7200.0;
            let prefix = ["A", "B"][side];
            combined.push_str(&text(nested));
            if page_index == 0 {
                assert!(text(cell(nested, 0, 0)).starts_with(&format!("{prefix}00-00")));
                assert_eq!(host.line_segs[0].vertical_pos, 6400);
                assert_eq!(child.common.vertical_offset, 2100);
                // 한글 재저장본은 3행의 02, 7행의 06 문단에서 쪽이 바뀐다.
                // 행 중간에서 되감긴 저장 위치를 기준으로 각 쪽의 표식을 검증한다.
                let stored_y = |row: u16| {
                    child
                        .cells
                        .iter()
                        .find(|c| c.row == row && c.col == 0)
                        .unwrap()
                        .paragraphs
                        .iter()
                        .map(|p| p.line_segs[0].vertical_pos)
                        .collect::<Vec<_>>()
                };
                assert_eq!(stored_y(3), [0, 1600, 0, 1600]);
                assert_eq!(
                    stored_y(7),
                    [0, 1600, 3200, 4800, 6400, 8000, 0, 1600, 3200]
                );
                assert!(text(cell(nested, 3, 0)).ends_with(&format!("{prefix}03-01")));
                let opening = host.line_segs[0].vertical_pos + child.common.vertical_offset as i32;
                assert!(
                    (nested.bbox.y - body.bbox.y - px(top + opening)).abs() <= 1.0,
                    "첫 조각에만 호스트 줄의 저장 위치와 문단 세로 오프셋이 필요하다"
                );
                continue;
            }
            assert!((body.bbox.y - header.bbox.y - header.bbox.height).abs() <= 1.0);
            assert!(
                (nested.bbox.y - body.bbox.y - px(top)).abs() <= 1.0,
                "이어받은 표의 위끝에는 칸과 표의 여백만 남는다"
            );
            let split = text(cell(nested, 7, 0));
            if page_index == 1 {
                let split_cell = cell(nested, 7, 0);
                let source = child
                    .cells
                    .iter()
                    .find(|c| c.row == 7 && c.col == 0)
                    .unwrap();
                let last_line = split_cell
                    .children
                    .iter()
                    .rev()
                    .find(|n| matches!(&n.node_type, RenderNodeType::TextLine(_)))
                    .unwrap();
                let line_end = last_line.bbox.y + last_line.bbox.height;
                let content_end =
                    line_end + px(i32::from(source.effective_padding(&child.padding).bottom));
                let split_end = split_cell.bbox.y + split_cell.bbox.height;
                let outer_end = body.bbox.y + body.bbox.height;
                assert!(split_end <= outer_end);
                // 양쪽의 같은 글줄에서 끊겨도 선언 높이에 따라 남겨 두는 공간이 다르다.
                let declared_end = split_cell.bbox.y + px(source.height as i32);
                if side == 0 {
                    assert!(declared_end > outer_end);
                    assert!(
                        split_end > content_end + last_line.bbox.height,
                        "왼쪽 표의 저장 상자는 마지막 글줄 아래에도 빈 공간을 남긴다"
                    );
                    let pad = i32::from(model.effective_padding(&parent.padding).bottom)
                        + i32::from(child.outer_margin_bottom);
                    assert!(outer_end - split_end <= px(pad) + 1.0);
                } else {
                    assert!(declared_end < content_end);
                    assert!(
                        (split_end - content_end).abs() <= 1.0,
                        "오른쪽 표는 남은 공간을 더 쓰지 않는다"
                    );
                }
                assert!(text(cell(nested, 3, 0)).starts_with(&format!("{prefix}03-02")));
                assert!(split.ends_with(&format!("{prefix}07-05")));
            } else {
                assert!(split.starts_with(&format!("{prefix}07-06")));
                let last = cell(nested, 9, 0);
                assert!(text(last).ends_with(&format!("{prefix}09-03")));
                assert!(last.bbox.y + last.bbox.height <= body.bbox.y + body.bbox.height + 1.0);
            }
        }
    }
    // 쪽마다 읽은 표식을 칸별로 이어 붙여 쪽 경계에서 누락 또는 중복된 문단도 검출한다.
    for (prefix, combined) in ["A", "B"].into_iter().zip(seen) {
        let mut expected = String::new();
        for row in 0..10 {
            let count = if row == 7 { 9 } else { 4 };
            for line in 0..count {
                expected.push_str(&format!("{prefix}{row:02}-{line:02}"));
            }
        }
        assert_eq!(combined, expected);
    }
}
