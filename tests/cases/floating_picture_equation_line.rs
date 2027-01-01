//! 관계형·고정형 검사. 떠 있는 그림 옆의 수식 줄 높이와 본문 기준선을 대조한다.
//! 주석 갱신 2026-12-23T10:29:23+09:00. 직전 파일 커밋 2026-12-23T00:37:56+09:00 (f947618525432bea6fe1b127cf1a0cf3c0354fb1).
//! 같은 원본의 2026-12-22 선행 측정. 한컴 2024 Print와 PDFium 96 DPI, 반경 2px의 보정 전 실루엣을 비교했다.
//! 7쪽 Native 99.44072%, fresh WASM 99.49955%. 전 24쪽 최저는 각각 98.04287%, 98.03191%다.
//! 입력은 `tests/fixtures/verified_exam_source_pages.tsv`의 all-11이다.
//! 인쇄 기록은 `mydocs/pr/archives/pr_7600_review_impl.md`의 input-07에 있다.
//! 한컴 Print의 435.84·449.28·464.16pt를 96 DPI로 환산해 386·387번 문단의 세 기준선을 검사한다.
//! 줄 간격에 참여하도록 그림을 바꾼 대조군에서는 원본 높이를 보존한다.

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn find(node: &RenderNode, owns: impl Fn(&RenderNodeType) -> bool + Copy) -> Option<&RenderNode> {
    if owns(&node.node_type) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, owns))
}

fn row(root: &RenderNode, paragraph: usize, index: u32) -> (f64, f64, f64) {
    let node = find(root, |kind| {
        matches!(kind, RenderNodeType::TextLine(line)
         if (line.section_index, line.para_index, line.line_index)
             == (Some(0),Some(paragraph), Some(index)))
    })
    .expect("source text line");
    let RenderNodeType::TextLine(line) = &node.node_type else {
        unreachable!()
    };
    (node.bbox.y, line.line_height, node.bbox.y + line.baseline)
}

#[test]
fn inline_math_uses_its_own_height_next_to_a_floating_picture() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/3-09월_교육_통합_2024-미주사이20.hwp"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(6).unwrap();
    let (_, previous_height, previous_baseline) = row(&tree.root, 386, 2);
    let (top, height, baseline) = row(&tree.root, 386, 3);
    let (_, _, following) = row(&tree.root, 387, 0);
    let picture = find(&tree.root, |kind| matches!(kind, RenderNodeType::Image(image)
        if (image.section_index, image.para_index, image.control_index) == (Some(0),Some(386),Some(11)))).expect("anchored picture");
    assert!((picture.bbox.y - top).abs() < 0.02);
    assert!((previous_height - height).abs() < 0.02);
    // 실제 페이지의 절대 좌표이므로 저장소가 정한 ±2px로 비교한다. 수식 줄이 그림 높이를
    // 따라 커지는 결함은 위의 줄 높이 관계와 아래 대조군이 더 좁은 오차로 막는다.
    for (actual, printed) in [
        (previous_baseline, 581.12),
        (baseline, 599.04),
        (following, 618.88),
    ] {
        assert!((actual - printed).abs() <= 2.0, "{actual} vs {printed}");
    }
    let Control::Picture(anchor) =
        &mut core.document_mut().sections[0].paragraphs[386].controls[11]
    else {
        panic!("missing source picture");
    };
    assert!(!anchor.common.treat_as_char && !anchor.common.affect_line_spacing);
    anchor.common.affect_line_spacing = true;
    let bytes = rhwp::serializer::serialize_hwp(core.document()).unwrap();
    let mut spaced = DocumentCore::from_bytes(&bytes).unwrap();
    spaced.set_hangul2024_compat(true);
    let control = spaced.build_page_render_tree(6).unwrap();
    let (control_top, control_height, _) = row(&control.root, 386, 3);
    assert!((control_top - top).abs() < 0.02);
    assert!(control_height > height + 2.0);
    assert!((control_height - 15.0).abs() < 0.02);
}
