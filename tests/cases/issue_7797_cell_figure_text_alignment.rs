//! 관계형: 자리차지 그림과 다음 설명 문단이 세로 정렬에 따라 함께 이동하며 같은 셀 안에 남는지 검사한다.
//! 주석 갱신: 2026-11-29T23:38:25+09:00 (Asia/Seoul). 직전 변경 2dc4e559887e385733eb2456bddbf9a9dbe3a285 2026-11-29T23:06:43+09:00.
//! 한컴 2024 Print(13.0.0.4225, 한 장씩 인쇄)와 96 DPI·2px raw 실루엣으로 세 입력의 전쪽을 측정했다.
//! samples/issue7797/figure-{top,center,bottom}.hwpx 각각 1쪽. 위·가운데·아래 Native 99.97%, fresh WASM 99.97%(양쪽 전쪽 최저 99.97%).
//! 독립 Print PDF: pdf/issue7797/figure-{top,center,bottom}-2024.pdf. 전쪽 수치와 확대 판독: mydocs/pr/assets/issue7794-7797/.
//! 위 캡션과 저장 출처 줄 사례는 figure-stored-top-caption.hwpx 1쪽(양쪽 쪽수 일치)이다. Native 99.97%, fresh WASM 99.97%. 기준은 같은 디렉터리의 figure-stored-top-caption-2024.pdf.
//! 수정 전에는 그림과 출처 줄이 32.4px 겹쳤고 수정 후에는 29.8px 분리됐다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn collect<'a>(node: &'a RenderNode, all: &mut Vec<&'a RenderNode>) {
    if node.visible && !node.editor_only {
        all.push(node);
        for child in &node.children {
            collect(child, all);
        }
    }
}

fn positions(input: &[u8]) -> (f64, f64) {
    let mut core = DocumentCore::from_bytes(input).expect("그림과 후속 설명이 있는 표 열기");
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).expect("첫 쪽 조판");
    let mut all = Vec::new();
    collect(&tree.root, &mut all);
    let images: Vec<_> = all
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Image(_)))
        .collect();
    assert_eq!(images.len(), 1, "그림은 한 번만 배치된다");
    let image = images[0];
    let owner = all
        .iter()
        .find(|node| {
            matches!(node.node_type, RenderNodeType::TableCell(_))
                && node.bbox.x <= image.bbox.x
                && image.bbox.x + image.bbox.width <= node.bbox.x + node.bbox.width
        })
        .expect("그림을 소유한 셀");
    let mut cell = Vec::new();
    collect(owner, &mut cell);
    let captions: Vec<_> = cell.iter().filter(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "Figure 1")).collect();
    assert_eq!(captions.len(), 1, "후속 설명은 같은 셀에 한 번만 배치된다");
    let caption = captions[0];
    assert!(
        (image.bbox.y + image.bbox.height) <= caption.bbox.y,
        "그림과 후속 설명 사이에 겹침이 없다"
    );
    assert!(
        (caption.bbox.y + caption.bbox.height) <= (owner.bbox.y + owner.bbox.height),
        "설명까지 셀에 들어간다"
    );
    let successor = all.iter().find(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "AfterFigureTable")).expect("표 뒤 본문");
    assert!((owner.bbox.y + owner.bbox.height) <= successor.bbox.y + f64::EPSILON);
    (image.bbox.y, caption.bbox.y)
}

#[test]
fn cell_alignment_moves_the_figure_and_following_text_together() {
    let top = positions(include_bytes!("../../samples/issue7797/figure-top.hwpx"));
    let center = positions(include_bytes!("../../samples/issue7797/figure-center.hwpx"));
    let bottom = positions(include_bytes!("../../samples/issue7797/figure-bottom.hwpx"));
    for (earlier, later) in [(top, center), (center, bottom)] {
        let picture_shift = later.0 - earlier.0;
        let caption_shift = later.1 - earlier.1;
        assert!(picture_shift > 0.0);
        assert!((picture_shift - caption_shift).abs() < 0.02);
    }
}

#[test]
fn stored_top_caption_and_source_note_stay_on_opposite_sides_of_picture() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue7797/figure-stored-top-caption.hwpx"
    ))
    .expect("위 캡션과 뒤 출처 줄이 저장된 셀 열기");
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).expect("첫 쪽 조판");
    let mut all = Vec::new();
    collect(&tree.root, &mut all);
    let owner = all
        .iter()
        .find(|node| {
            matches!(node.node_type, RenderNodeType::TableCell(_))
                && node
                    .children
                    .iter()
                    .any(|child| matches!(child.node_type, RenderNodeType::Image(_)))
        })
        .expect("그림을 소유한 셀");
    let mut contents = Vec::new();
    collect(owner, &mut contents);
    let pictures: Vec<_> = contents
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Image(_)))
        .collect();
    assert_eq!(pictures.len(), 1, "자리차지 그림이 한 번만 배치된다");
    let picture = pictures[0];
    let text = |value: &str| {
        let hits: Vec<_> = contents
            .iter()
            .filter(
                |node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == value),
            )
            .collect();
        assert_eq!(hits.len(), 1, "{value}는 그림과 같은 셀에 한 번 배치된다");
        hits[0].bbox
    };
    let title = text("Chart title");
    let note = text("Source note");
    assert!(title.y + title.height <= picture.bbox.y);
    assert!(
        picture.bbox.y + picture.bbox.height <= note.y,
        "그림 밑에 저장된 출처 줄과 그림이 겹치지 않는다"
    );
    assert!(note.y + note.height <= owner.bbox.y + owner.bbox.height);
    let after = all.iter().find(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "AfterFigureTable")).expect("표 뒤 본문");
    assert!(owner.bbox.y + owner.bbox.height <= after.bbox.y);
}
