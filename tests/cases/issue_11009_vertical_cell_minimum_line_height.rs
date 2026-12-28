//! 고정형(행 높이, 한컴 Print 값 ±0.5px)·관계형(다음 행이 바로 아래에서 시작) — 세로쓰기 칸은 글자 한 자
//! 높이만 요구한다(#11009).
//! 주석 갱신: 2026-12-28 09:10 KST
//!
//! 측정일 2026-12-28, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 모두 1/1쪽이라 아래 값이 전쪽 최저다. 수정 전은 devel ccfe60f756 의 Native 다.
//!
//! - `samples/issue11009/dispute_mediation_notice.hwp`(공개 서식)
//!   ↔ `pdf/issue11009/dispute_mediation_notice-2020.pdf`:
//!   수정 전 58.61, 수정 후 Native 100.00, fresh WASM 100.00
//! - `samples/issue11009/dispute_mediation_notice_vertical_text.hwpx`(3행에 10pt 네 글자, 6행에 같은 글과
//!   선언 높이 3000HU 를 준 변형) ↔ `pdf/issue11009/dispute_mediation_notice_vertical_text-2020.pdf`:
//!   수정 전 33.07, 수정 후 Native 99.66, fresh WASM 99.65
//! - `samples/issue11009/dispute_mediation_notice_vertical_empty.hwpx`(3행에 10pt 한 글자, 6행에 10pt 빈 문단을
//!   둔 변형) ↔ `pdf/issue11009/dispute_mediation_notice_vertical_empty-2020.pdf`:
//!   수정 전 31.80, 수정 후 Native 99.99, fresh WASM 99.98
//! - 증거: `mydocs/pr/assets/issue_11009/` 의 Native·fresh WASM TSV 와 PNG.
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

/// 바깥 표의 칸 상자를 행·열과 함께 모은다. 안쪽 표로는 내려가지 않는다.
fn outer_cells(node: &RenderNode, cells: &mut Vec<(u16, u16, BoundingBox)>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        cells.push((cell.row, cell.col, node.bbox));
        return;
    }
    for child in &node.children {
        outer_cells(child, cells);
    }
}

#[test]
fn vertical_cell_asks_for_one_character_not_the_minimum_line_length() {
    // (문서, 세로쓰기 칸의 행, 한컴 Print 의 행 높이 HU)
    for (name, expected) in [
        (
            "issue11009/dispute_mediation_notice.hwp",
            [(3, 270), (6, 270)],
        ),
        (
            "issue11009/dispute_mediation_notice_vertical_text.hwpx",
            [(3, 1170), (6, 3000)],
        ),
        (
            "issue11009/dispute_mediation_notice_vertical_empty.hwpx",
            [(3, 1170), (6, 1170)],
        ),
    ] {
        let core = open(name);
        assert_eq!(core.page_count(), 1, "{name}: 한컴 2020 Print 는 1쪽이다");
        let table = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|para| &para.controls)
            .find_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .expect("바깥 표");
        let vertical: Vec<u16> = table
            .cells
            .iter()
            .filter(|cell| cell.text_direction != 0)
            .map(|cell| cell.row)
            .collect();
        assert_eq!(
            vertical,
            expected.map(|(row, _)| row),
            "{name}: 세로쓰기 행"
        );

        let tree = core.build_page_render_tree(0).expect("렌더 트리");
        let mut cells = Vec::new();
        outer_cells(&tree.root, &mut cells);
        let first_cell = |row: u16| {
            cells
                .iter()
                .find(|(r, c, _)| *r == row && *c == 0)
                .unwrap_or_else(|| panic!("{name}: {row}행 첫 칸"))
                .2
        };
        for (row, height) in expected {
            let (cell, next) = (first_cell(row), first_cell(row + 1));
            let height = hwpunit_to_px(height, DPI);
            assert!(
                (cell.height - height).abs() < 0.5,
                "{name}: {row}행 높이 {:.1}px 은 한컴의 {height:.1}px 이다",
                cell.height
            );
            assert!(
                (next.y - (cell.y + cell.height)).abs() < 0.5,
                "{name}: 다음 행은 {row}행 바로 아래에서 시작한다"
            );
        }
    }
}
