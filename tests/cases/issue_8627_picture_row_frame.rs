//! 관계형·고정형(전체 쪽수와 2쪽 그림 위쪽 경계 ±2px).
//! 주석 갱신 2026-12-16 14:46:36 KST (Asia/Seoul).
//! 2026-12-16, 76f8fbe3f7, 한컴 2020 Print와 Native Skia / fresh WASM,
//! visual_sweep.py --silhouette-only --compat 2022 --dpi 96, 보정 전 2px raw(%).
//! 모두 2쪽이며 각 행은 1쪽, 2쪽, 전체 최저 순서다. 각 쌍은 Native/WASM이다.
//! row461   99.98/99.96, 99.92/99.87, 최저 99.92/99.87.
//! row462   99.98/99.96, 99.93/99.88, 최저 99.93/99.88.
//! row2660  100.00/100.00, 100.00/100.00, 최저 100.00/100.00.
//! two-save 100.00/99.99, 100.00/99.96, 최저 100.00/99.96.
//! gap-save 100.00/99.99, 100.00/99.96, 최저 100.00/99.96.
//! 입력 samples/issue8627/<이름>.hwp, 기준 pdf/issue8627/<이름>-2020.pdf.
//! mydocs/pr/assets/issue_8627/{native,wasm}/<이름>.tsv와 <이름>/{review,overlay}_00{1,2}.png.
//! 입력·Print·TSV의 SHA-256과 인쇄 작업 번호는 같은 폴더의 results.json에 있다.
//!
//! #8472 합성 저장본에서 용지 높이만 줄인 row 계열은 저장 글줄과 표 속성이 같다.
//! 마지막 행의 첫 조각과 위아래 여백은 14897 + 2 × 141 = 15179 HU다.
//! row461은 84186 − 461 − (4252 × 2 + 2248 + 2835) − 54959 = 15179 HU가 남고,
//! row462는 1 HU 모자란다. 라벨이 들어간다는 사실만으로 분할하면 둘을 구분하지 못한다.
//! two-save는 라벨 두 줄, gap-save는 두 차트 표 사이에 본문이 있는 독립 저장본이다.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::path::Path;

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

fn check_row(name: &str, split: bool, repeats: usize, print_top: [f64; 2]) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("samples/issue8627/{name}.hwp"));
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), 2, "{name}");
    let first = core.build_page_render_tree(0).unwrap();
    let second = core.build_page_render_tree(1).unwrap();
    let [front, back] = [&first.root, &second.root].map(|page| {
        let mut nodes = Vec::new();
        collect(page, &mut nodes);
        nodes
            .into_iter()
            .filter(|n| {
                matches!(&n.node_type,
                    RenderNodeType::Table(t) if t.cell_context.is_none() && t.col_count == 2
                )
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(front.len(), 1 + usize::from(split), "{name} 첫 쪽 차트 표");
    assert_eq!(back.len(), 1, "{name} 둘째 쪽 차트 표");
    if split {
        assert!(front[0].bbox.y + front[0].bbox.height <= front[1].bbox.y);
    }
    let mut previous = Vec::new();
    collect(front[0], &mut previous);
    assert_eq!(
        previous
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::Image(_)))
            .count(),
        2
    );

    for (first_page, table) in [(true, front.get(1)), (false, back.first())] {
        let Some(table) = table else { continue };
        let mut nodes = Vec::new();
        collect(table, &mut nodes);
        let mut cells: Vec<_> = nodes
            .into_iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::TableCell(_)))
            .collect();
        cells.sort_by(|a, b| a.bbox.x.total_cmp(&b.bbox.x));
        assert_eq!(cells.len(), 2);
        for (col, cell) in cells.into_iter().enumerate() {
            let mut content = Vec::new();
            collect(cell, &mut content);
            let mut text = String::new();
            let mut images = Vec::new();
            let mut label_bottom = cell.bbox.y;
            for node in content {
                match &node.node_type {
                    RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
                        text.extend(run.text.chars().filter(|c| !c.is_whitespace()));
                        label_bottom = label_bottom.max(node.bbox.y + node.bbox.height);
                    }
                    RenderNodeType::Image(_) => images.push(node.bbox),
                    _ => {}
                }
            }
            let labels = if first_page == split { repeats } else { 0 };
            assert_eq!(
                text,
                ["[남성]", "[여성]"][col].repeat(labels),
                "{name} 쪽 {} 칸 {col}",
                if first_page { 1 } else { 2 }
            );
            assert_eq!(images.len(), usize::from(!first_page), "{name} 그림 소속");
            if let Some(image) = images.first() {
                // PDF 위쪽 원점에서 측정한 각 그림의 상단(pt × 96/72).
                assert!(
                    (image.y - print_top[col]).abs() <= 2.0,
                    "{name} 그림 위치 {}",
                    image.y
                );
                assert!(label_bottom <= image.y, "{name} 라벨과 그림이 겹침");
                assert!(
                    image.y + image.height <= cell.bbox.y + cell.bbox.height + 0.01,
                    "{name} 그림이 칸을 벗어남"
                );
            }
        }
    }
}

#[test]
fn exact_outer_height_keeps_labels_on_first_page() {
    check_row("row461", true, 3, [91.53, 90.41]);
}

#[test]
fn one_unit_short_moves_both_cells_with_their_pictures() {
    check_row("row462", false, 3, [156.23, 155.11]);
}

#[test]
fn smaller_page_moves_the_whole_row() {
    check_row("row2660", false, 3, [156.62, 155.50]);
}

#[test]
fn shorter_labels_alone_do_not_authorize_a_split() {
    check_row("two-save", false, 2, [137.13, 136.01]);
}

#[test]
fn intervening_paragraph_allows_picture_continuation() {
    check_row("gap-save", true, 3, [91.58, 90.46]);
}
