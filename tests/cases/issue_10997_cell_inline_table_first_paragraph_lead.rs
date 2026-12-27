//! 관계형 — 칸 첫 문단의 글줄 뒤에 놓인 글자처럼 취급한 표는 배치된 자기 줄에서 시작한다(#10997).
//! 주석 갱신: 2026-12-28 03:43 KST
//!
//! 측정일 2026-12-28, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//!
//! - `samples/issue10997/petition_review_resolution.hwp`(공개 규정 별지 서식, 1쪽, 칸 세로 가운데)
//!   ↔ `pdf/issue10997/petition_review_resolution-2020.pdf`(1쪽)
//! - `samples/issue10997/petition_review_resolution_top_aligned.hwpx`(위 문서를 한컴 2020 으로 HWPX 로
//!   저장하고 표가 든 칸의 세로 정렬만 위로 바꾼 변형, 1쪽)
//!   ↔ `pdf/issue10997/petition_review_resolution_top_aligned-2020.pdf`(1쪽)
//! - 두 문서 모두 수정 전 Native(devel dd9e1410c2) 53.17, 수정 후 Native 100.00,
//!   fresh WASM 100.00, 1/1쪽(전쪽 최저 100.00).
//! - 증거: `mydocs/pr/assets/issue_10997/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 칸 첫 문단의 저장 줄은 제목(vpos 2000)·공백(4340)·표(6680)다. 문단 앞 간격 2000HU 만큼 내려간
//! 제목 줄에서 표 줄까지 저장 거리 그대로 떨어지며, 한컴 Print 도 이 자리에 표를 둔다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const DPI: f64 = 96.0;

fn open(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(&path).expect("원본 읽기")).expect("문서 열기")
}

/// 안쪽 표를 직접 가진 칸의 상자, 그 칸의 글줄 상자, 안쪽 표 상자를 찾는다.
fn host_cells(node: &RenderNode, found: &mut Vec<(BoundingBox, Vec<BoundingBox>, BoundingBox)>) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        let (mut lines, mut tables) = (Vec::new(), Vec::new());
        cell_content(node, &mut lines, &mut tables);
        for table in tables {
            found.push((node.bbox, lines.clone(), table));
        }
    }
    for child in &node.children {
        host_cells(child, found);
    }
}

fn cell_content(node: &RenderNode, lines: &mut Vec<BoundingBox>, tables: &mut Vec<BoundingBox>) {
    for child in &node.children {
        match child.node_type {
            RenderNodeType::Table(_) => tables.push(child.bbox),
            RenderNodeType::TextLine(_) => {
                lines.push(child.bbox);
                cell_content(child, lines, tables);
            }
            _ => cell_content(child, lines, tables),
        }
    }
}

#[test]
fn inline_table_follows_the_first_line_of_its_cell_paragraph() {
    for name in [
        "issue10997/petition_review_resolution.hwp",
        "issue10997/petition_review_resolution_top_aligned.hwpx",
    ] {
        let core = open(name);
        assert_eq!(core.page_count(), 1, "{name}: 한컴 2020 Print 는 1쪽이다");

        // 칸 첫 문단이 제목 줄·공백 줄·표 줄을 가지고 첫 줄이 앞 간격만큼 내려가 있다.
        let (para, table) = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|para| &para.controls)
            .filter_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .flat_map(|table| &table.cells)
            .filter_map(|cell| cell.paragraphs.first())
            .find_map(|para| {
                para.controls.iter().find_map(|control| match control {
                    Control::Table(table) if table.common.treat_as_char => Some((para, table)),
                    _ => None,
                })
            })
            .expect("칸 첫 문단의 글자처럼 취급한 표");
        let [title, _, table_line] = para.line_segs.as_slice() else {
            panic!("{name}: 제목·공백·표의 세 줄이다");
        };
        assert!(title.vertical_pos > 0, "{name}: 첫 줄에 앞 간격이 있다");

        let tree = core.build_page_render_tree(0).expect("렌더 트리");
        let mut found = Vec::new();
        host_cells(&tree.root, &mut found);
        let [(cell, lines, nested)] = found.as_slice() else {
            panic!("{name}: 안쪽 표는 한 번만 그린다 ({}개)", found.len());
        };
        let first = lines
            .iter()
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .expect("제목 줄");

        // 표는 배치된 제목 줄에서 저장 줄 간격과 자기 위 여백만큼 아래에 있다.
        let expected = hwpunit_to_px(
            table_line.vertical_pos - title.vertical_pos + i32::from(table.outer_margin_top),
            DPI,
        );
        let actual = nested.y - first.y;
        assert!(
            (actual - expected).abs() < 1.0,
            "{name}: 제목 줄과 안쪽 표의 거리 {actual:.1}px 은 저장 줄 거리 {expected:.1}px 이다"
        );
        assert!(
            nested.y >= cell.y && nested.y + nested.height <= cell.y + cell.height + 0.5,
            "{name}: 안쪽 표는 칸 안에 있다"
        );
    }
}
