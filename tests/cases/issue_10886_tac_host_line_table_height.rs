//! 관계형·고정형 — 표만 든 host 줄의 저장 높이가 낡은 개체 높이보다 큰 TAC 표를 그 줄 높이로 그린다(#10886). 칸 내용·선언과 표 높이의 관계는 관계형, 전체 쪽수와 2쪽 표 높이(±1px)는 고정형.
//! 주석 갱신: 2026-12-27 02:34 KST
//!
//! 측정일 2026-12-27, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10886/goods_inspection_record.hwpx`
//! (서울시 정보소통광장 공개 결재문서 「물품검사(수) 조서」, 한컴 2020 저장, 2쪽), 기준
//! `pdf/issue10886/goods_inspection_record-2020.pdf`(MCP 한컴 2020 11.0.0.9172 Print, 2쪽).
//!
//! - 수정 전 Native(stream/devel 55b98d26fb): 1쪽 99.98, 2쪽 53.91, 2/2쪽.
//! - 수정 후 Native: 1쪽 99.98, 2쪽 100.00, 2/2쪽(전쪽 최저 99.98).
//! - 수정 후 fresh WASM: 1쪽 99.98, 2쪽 100.00, 2/2쪽(전쪽 최저 99.98).
//! - 증거: `mydocs/pr/assets/issue_10886/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 2쪽 문단 7 은 9행×8열 TAC 표 하나만 든 한 줄 문단이다. 개체 높이(`hp:sz`)는 25080HU 인데
//! 첫 열 3·4행, 5·6행 칸의 세 줄 내용(+안 여백 4246HU)이 칸 선언(3944·3692HU)보다 커서
//! 한/글은 행을 키워 그리고 host 줄에 `lh=26214` 를 저장했다. 26214 − 바깥 위·아래 여백
//! 282 = 25932HU(345.8px)가 한컴 Print 의 표 높이(345px)다. 2쪽이 양쪽 100.00 이라 이
//! 높이를 ±1px 로 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10886/goods_inspection_record.hwpx";

fn px(hu: f64) -> f64 {
    hu * 96.0 / 7200.0
}

/// 문단 7 표의 상자와 그 안 칸 상자 `(row, col, row_span, y, height)`.
fn para7_table(node: &RenderNode) -> Option<(&RenderNode, Vec<(u16, u16, u16, f64, f64)>)> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(7) {
            let mut cells = Vec::new();
            collect_cells(node, &mut cells);
            return Some((node, cells));
        }
    }
    node.children.iter().find_map(para7_table)
}

fn collect_cells(node: &RenderNode, out: &mut Vec<(u16, u16, u16, f64, f64)>) {
    for child in &node.children {
        if let RenderNodeType::TableCell(cell) = &child.node_type {
            out.push((
                cell.row,
                cell.col,
                cell.row_span,
                child.bbox.y,
                child.bbox.height,
            ));
        } else {
            collect_cells(child, out);
        }
    }
}

#[test]
fn tac_table_takes_the_height_its_stored_host_line_records() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).expect("원본 읽기");
    let doc = DocumentCore::from_bytes(&bytes).expect("문서 열기");
    assert_eq!(doc.page_count(), 2, "한컴 2020 Print 는 2쪽이다");
    let tree = doc.build_page_render_tree(1).expect("2쪽 render tree");
    let (table, cells) = para7_table(&tree.root).expect("2쪽 문단 7 의 9×8 TAC 표");

    let witnessed = px(26214.0 - 282.0);
    assert!(
        (table.bbox.height - witnessed).abs() <= 1.0,
        "표 높이 {:.1} 은 host 줄 저장 높이 − 바깥 여백 {:.1} 이다",
        table.bbox.height,
        witnessed
    );
    assert!(
        table.bbox.height > px(25080.0) + 5.0,
        "낡은 개체 높이 {:.1} 로 행을 누르지 않는다(표 {:.1})",
        px(25080.0),
        table.bbox.height
    );

    // 첫 열의 세 줄 칸(3·4행, 5·6행 병합)은 내용 + 안 여백(4246HU)을 담는다.
    let content = px(4246.0);
    for row in [3u16, 5] {
        let cell = cells
            .iter()
            .find(|(r, c, span, ..)| *r == row && *c == 0 && *span == 2)
            .unwrap_or_else(|| panic!("{row}행 첫 열 병합 칸"));
        assert!(
            cell.4 + 0.5 >= content,
            "{row}·{}행 첫 열 칸 {:.1} 은 내용 {:.1} 을 담는다",
            row + 1,
            cell.4,
            content
        );
    }

    // 내용이 넘치지 않는 제목 행(0행)은 칸 선언 7412HU 를 지킨다.
    let title = cells
        .iter()
        .find(|(r, c, ..)| *r == 0 && *c == 0)
        .expect("제목 행");
    assert!(
        (title.4 - px(7412.0)).abs() <= 1.0,
        "제목 행 {:.1} 은 칸 선언 {:.1} 이다",
        title.4,
        px(7412.0)
    );
}
