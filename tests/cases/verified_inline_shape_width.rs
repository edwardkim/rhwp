//! 관계형·고정형 회귀 — 두 한컴 엔진의 H2hdrM 프로그램과 본문 인라인 개체 줄 맞춤의 회귀 계약.
//! 2026-12-09 독립 한컴 2020 Print와 96 DPI 색상 경계 보정 전 2px raw 실루엣을 비교했다.
//! Native와 최적화 fresh WASM 모두 2쪽이다.
//! Native Skia 전쪽 최저 99.78975%.
//! 1쪽 99.83941%, 2쪽 99.78975%.
//! Fresh WASM Canvas 전쪽 최저 99.73667%.
//! 1쪽 99.73667%, 2쪽 99.73910%.
//! 정식 증거는 `mydocs/pr/assets/rda-inline-fit/README.md`와 원본·재현본 실루엣 TSV다.

use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::renderer::TextStyle;
use rhwp::DocumentCore;

#[test]
fn declared_headline_truetype_uses_verified_latin_advances() {
    let font_size = 20.0;
    let style = TextStyle {
        font_family: "HY헤드라인M".to_owned(),
        font_size,
        font_metric_trusted: true,
        source_font_is_ttf: true,
        ..Default::default()
    };
    // Two independent Print versions contain the same sfnt hmtx entries.
    for (glyph, units) in [("F", 498.0), ("I", 297.0), ("N", 629.0), ("O", 636.0)] {
        let advance = EmbeddedTextMeasurer.compute_char_positions(glyph, &style)[1];
        assert!(
            (advance - font_size * units / 1024.0).abs() < 0.06,
            "{glyph}: {advance}"
        );
    }
}

fn run_box(node: &RenderNode, matches: impl Fn(&str) -> bool + Copy) -> Option<(f64, f64)> {
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if matches(&run.text)) {
        return Some((node.bbox.y, node.bbox.height));
    }
    node.children
        .iter()
        .find_map(|child| run_box(child, matches))
}

#[test]
fn a_terminal_shape_stays_inline_until_it_exceeds_the_stored_body_row() {
    // Two sections from the independently printed width ladder. The 2020
    // original keeps the 5020-HU shape inline and wraps the 5022-HU shape.
    let bytes = include_bytes!("../fixtures/rda-inline-heading-width-boundary.hwpx");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    assert_eq!(core.page_count(), 2);
    let paragraphs = &core.document().sections;
    let inline = &paragraphs[0].paragraphs[2];
    let wrapped = &paragraphs[1].paragraphs[2];
    assert_eq!(inline.line_segs.len(), 1);
    assert_eq!(wrapped.line_segs.len(), 2);
    let text_end = wrapped.char_offsets.last().unwrap()
        + wrapped.text.chars().next_back().unwrap().len_utf16() as u32;
    assert_eq!(wrapped.line_seg_text_start(1), text_end);

    let mut body_gaps = [0.0; 2];
    for (page, body_gap) in (0..2_u32).zip(&mut body_gaps) {
        let tree = core.build_page_render_tree(page).unwrap();
        let (title_y, title_height) = run_box(&tree.root, |text| text.contains("ON)")).unwrap();
        let (shape_y, _) = run_box(&tree.root, |text| text == "기관특성").unwrap();
        assert_eq!(shape_y > title_y + title_height, page == 1);
        let (body_y, _) = run_box(&tree.root, |text| text.contains("추진배경")).unwrap();
        *body_gap = body_y - title_y;
    }
    // The following saved body paragraph moves down by the new row's advance.
    let row_advance = wrapped.line_segs[1].vertical_pos - wrapped.line_segs[0].vertical_pos;
    let expected = rhwp::renderer::hwpunit_to_px(row_advance, 96.0);
    assert!(
        (body_gaps[1] - body_gaps[0] - expected).abs() < 0.5,
        "{body_gaps:?}"
    );
}
