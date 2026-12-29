//! 관계형·고정형 회귀. 단 기준 어울림 그림의 양옆 배제 영역과 후속 본문 폭을 보존한다.
//! 주석 갱신 2026-12-30 07:16:17 KST. 신규 파일.
//! 2026-12-30 한컴 2020 Hancom PDF 인쇄본과 96 DPI Visual Sweep raw 실루엣(2px 이웃).
//! 각 입력의 쪽 순서로 Native / fresh WASM 일치율(%)을 기록했다.
//! hwpx_no_lineseg_square_picture.hwpx 전체 3쪽 100.00, 100.00, 100.00 / 100.00, 100.00, 100.00.
//! 전쪽 최저 100.00 / 100.00.
//! 근거 mydocs/pr/assets/oldest3_20261230/7666/hwpx_no_lineseg_square_picture/{native,wasm}/silhouette.tsv.
//! hwpx_stored_lineseg_square_picture.hwpx 전체 3쪽 100.00, 100.00, 100.00 / 100.00, 100.00, 100.00.
//! 전쪽 최저 100.00 / 100.00.
//! 근거 mydocs/pr/assets/oldest3_20261230/7666/hwpx_stored_lineseg_square_picture/{native,wasm}/silhouette.tsv.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

#[derive(Default)]
struct Body {
    pictures: Vec<(usize, BoundingBox)>,
    lines: Vec<(usize, BoundingBox)>,
}

fn collect(node: &RenderNode, body: &mut Body) {
    match &node.node_type {
        RenderNodeType::Table(_) => return,
        RenderNodeType::Image(image) => body.pictures.push((image.para_index.unwrap(), node.bbox)),
        RenderNodeType::TextLine(line)
            if node.children.iter().any(
                |c| matches!(&c.node_type, RenderNodeType::TextRun(r) if !r.text.trim().is_empty()),
            ) =>
        {
            body.lines.push((line.para_index.unwrap(), node.bbox))
        }
        _ => {}
    }
    for c in &node.children {
        collect(c, body);
    }
}

fn check(input: &[u8]) {
    let core = DocumentCore::from_bytes(input).unwrap();
    assert_eq!(core.page_count(), 3);
    let mut anchors = Vec::new();
    for page in 0..2 {
        let tree = core.build_page_render_tree(page).unwrap();
        let mut body = Body::default();
        collect(&tree.root, &mut body);
        assert_eq!(body.pictures.len(), 3);
        for (pi, pic) in &body.pictures {
            anchors.push(*pi);
            let mut adjacent = false;
            let mut restored = false;
            for (index, line) in &body.lines {
                let dx = (pic.x + pic.width).min(line.x + line.width) - pic.x.max(line.x);
                let dy = (pic.y + pic.height).min(line.y + line.height) - pic.y.max(line.y);
                assert!(
                    dx <= 0.5 || dy <= 0.5,
                    "{pi}번 그림과 {index}번 문단이 겹침 {dx}×{dy}"
                );
                if *index == pi + 1 {
                    if dy > 0.5 {
                        assert_eq!(line.x < pic.x, (pi / 3) % 2 == 1, "본문 회피 방향");
                        adjacent = true;
                    } else if line.y >= pic.y + pic.height && dx > 0.0 {
                        restored = true;
                    }
                }
            }
            assert!(
                adjacent && restored,
                "{pi}번 그림 옆과 밑으로 후속 본문이 이어져야 함"
            );
        }
    }
    assert_eq!(anchors, [3, 6, 9, 12, 15, 18]);
}

#[test]
fn missing_rows_wrap_successors_around_all_six_column_pictures() {
    check(include_bytes!(
        "../../samples/issue7666/hwpx_no_lineseg_square_picture.hwpx"
    ));
}

#[test]
fn stored_rows_keep_the_same_wrap_relationships() {
    check(include_bytes!(
        "../../samples/issue7666/hwpx_stored_lineseg_square_picture.hwpx"
    ));
}
