//! 고정형(글줄 기준선·행 괘선, 한컴 Print 값 ±2px) — 줄 격자를 쓰는 구역은 한 줄이 격자 배수 높이를
//! 차지하고 글줄은 그 가운데에 놓인다(#11016).
//! 주석 갱신: 2026-12-28 14:23 KST
//!
//! 측정일 2026-12-28, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel ccfe60f756 의 Native 다. 쪽수는 모두 한컴과 같다.
//! 고정한 다섯 쪽은 왼쪽 400px 영역을 192DPI 로 확대해 PDF·Native·fresh WASM 을 나란히 판독했다.
//!
//! - `samples/issue11016/subsidy_application.hwp`(공개 조례 서식, 격자 1600, 전체 1쪽)
//!   ↔ `pdf/issue11016/subsidy_application-2020.pdf`:
//!   수정 전 26.23, 수정 후 Native 100.00, fresh WASM 100.00
//! - `samples/issue11016/subsidy_application_grid1000.hwp`(격자 1000 과 격자를 끈 문단을 둔 변형, 전체 2쪽)
//!   ↔ `pdf/issue11016/subsidy_application_grid1000-2020.pdf`:
//!   수정 전 24.10·46.12, 수정 후 Native·fresh WASM 두 쪽 모두 100.00
//! - `samples/issue11016/subsidy_application_paragraph_gaps.hwp`(문단 앞뒤 간격과 쪽 나누기를 둔 변형, 전체 3쪽)
//!   ↔ `pdf/issue11016/subsidy_application_paragraph_gaps-2020.pdf`:
//!   수정 전 100.00·27.00·50.00, 수정 후 Native·fresh WASM 세 쪽 모두 100.00
//! - 증거: `mydocs/pr/assets/issue_11016/` 의 Native·fresh WASM TSV 와 PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn open(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11016")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(&path).expect("원본 읽기")).expect("문서 열기")
}

/// 보이는 글자의 기준선(px)을 모은다.
fn baselines(node: &RenderNode, found: &mut Vec<f64>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if !run.text.trim().is_empty() {
            found.push(node.bbox.y + run.baseline);
        }
    }
    for child in &node.children {
        baselines(child, found);
    }
}

/// 첫 열 칸의 위·아래 끝을 행 차례로 모은다.
fn rows(node: &RenderNode, found: &mut Vec<(u16, f64, f64)>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        if cell.col == 0 {
            found.push((cell.row, node.bbox.y, node.bbox.y + node.bbox.height));
        }
    }
    for child in &node.children {
        rows(child, found);
    }
}

/// (문서, 쪽, 한컴 Print 의 글줄 기준선, 첫 열 칸의 행 차례와 위쪽 괘선, 표 아래쪽 괘선)
type Page = (
    &'static str,
    u32,
    &'static [f64],
    &'static [(u16, f64)],
    f64,
);

const PAGES: &[Page] = &[
    (
        "subsidy_application.hwp",
        0,
        &[
            138.4, 206.8, 264.4, 308.1, 352.1, 398.4, 426.1, 482.7, 542.1, 584.8, 670.0, 712.7,
            798.3, 865.6, 900.9, 922.2, 943.6, 964.9,
        ],
        &[
            (0, 164.3),
            (1, 230.8),
            (4, 362.5),
            (5, 445.3),
            (6, 496.7),
            (7, 841.5),
        ],
        994.4,
    ),
    (
        "subsidy_application_grid1000.hwp",
        0,
        &[
            130.4, 189.6, 242.9, 286.9, 330.8, 378.5, 407.4, 461.4, 528.9, 568.8, 648.7, 688.7,
            762.4, 838.9, 875.7, 902.2, 928.9, 955.6,
        ],
        &[
            (0, 147.0),
            (1, 213.5),
            (4, 345.2),
            (5, 428.0),
            (6, 479.5),
            (7, 816.2),
        ],
        993.0,
    ),
    // 격자를 쓰는 두 줄, 격자를 끈 두 줄, 다시 쓰는 두 줄
    (
        "subsidy_application_grid1000.hwp",
        1,
        &[134.1, 174.0, 207.9, 235.6, 280.7, 320.6],
        &[],
        0.0,
    ),
    // 쪽 맨 앞의 표, 문단 앞뒤 간격이 섞인 칸과 본문
    (
        "subsidy_application_paragraph_gaps.hwp",
        1,
        &[
            162.9, 216.4, 260.2, 304.1, 351.8, 380.9, 434.7, 502.2, 542.1, 572.5, 625.7, 665.7,
            705.6, 759.0, 800.1, 853.3, 893.3, 933.2, 986.6,
        ],
        &[
            (0, 120.3),
            (1, 186.8),
            (4, 318.5),
            (5, 401.3),
            (6, 452.8),
            (7, 549.8),
        ],
        766.7,
    ),
    (
        "subsidy_application_paragraph_gaps.hwp",
        2,
        &[134.1, 200.7, 240.7, 274.6, 333.9, 373.8],
        &[],
        0.0,
    ),
];

#[test]
fn lines_take_line_grid_slots_like_the_print() {
    for &(name, page, text, row_tops, bottom) in PAGES {
        let core = open(name);
        let tree = core.build_page_render_tree(page).expect("렌더 트리");
        let at = format!("{name} {}쪽", page + 1);

        let mut found = Vec::new();
        baselines(&tree.root, &mut found);
        found.sort_by(f64::total_cmp);
        found.dedup_by(|a, b| (*a - *b).abs() < 3.0);
        assert_eq!(found.len(), text.len(), "{at}: 글줄 수 {found:.1?}");
        for (ours, print) in found.iter().zip(text) {
            assert!(
                (ours - print).abs() <= 2.0,
                "{at}: 기준선 {ours:.1}px 은 한컴의 {print:.1}px 이다"
            );
        }

        let mut cells = Vec::new();
        rows(&tree.root, &mut cells);
        assert_eq!(
            cells.iter().map(|cell| cell.0).collect::<Vec<_>>(),
            row_tops.iter().map(|row| row.0).collect::<Vec<_>>(),
            "{at}: 첫 열 칸의 행"
        );
        for (cell, (row, print)) in cells.iter().zip(row_tops) {
            assert!(
                (cell.1 - print).abs() <= 2.0,
                "{at}: {row}행 위쪽 {:.1}px 은 한컴의 {print:.1}px 이다",
                cell.1
            );
        }
        if let Some(last) = cells.last() {
            assert!(
                (last.2 - bottom).abs() <= 2.0,
                "{at}: 표 아래쪽 {:.1}px 은 한컴의 {bottom:.1}px 이다",
                last.2
            );
        }
    }
}
