//! 관계형 회귀 — 농촌진흥청 문서에서 인라인 도형 제목과 후속 본문 사이의 저장 행 간격.

use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::{parse_document, DocumentCore};
use std::path::Path;

fn first_line_top(node: &RenderNode, section: usize, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::TextLine(line)
            if line.section_index == Some(section)
                && line.para_index == Some(para)
                && line.line_index == Some(0) =>
        {
            Some(node.bbox.y)
        }
        _ => node
            .children
            .iter()
            .find_map(|child| first_line_top(child, section, para)),
    }
}

fn rda_document_bytes() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/rural-administration/rda-administration-2026.hwpx");
    std::fs::read(path).unwrap()
}

#[test]
fn a_page_break_title_with_an_inline_shape_preserves_the_following_body_origin() {
    let bytes = rda_document_bytes();
    let source = parse_document(&bytes).unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();

    for (page, section, heading, body) in [
        (14, 5, 22, 24),
        (17, 5, 78, 89),
        (39, 7, 212, 214),
        (42, 7, 257, 259),
    ] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let title_y = first_line_top(&tree.root, section, heading).unwrap();
        let body_y = first_line_top(&tree.root, section, body).unwrap();
        let paras = &source.sections[section].paragraphs;
        let stored_span =
            paras[body].line_segs[0].vertical_pos - paras[heading].line_segs[0].vertical_pos;
        let expected = hwpunit_to_px(stored_span, 96.0);
        let actual = body_y - title_y;
        assert!(
            (actual - expected).abs() < 2.0,
            "{page}쪽 제목에서 {body}번 문단까지 {actual:.2}px, 저장된 간격 {expected:.2}px"
        );
    }
}

fn source_middle_dots(node: &RenderNode, advances: &mut Vec<f64>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.section_index == Some(5) && run.para_index == Some(33) && run.text == "·" {
            assert!(run.style.source_font_is_hft);
            assert!(!run.style.bold && !run.style.italic);
            assert_eq!(
                run.style
                    .original_glyph_metric_family
                    .as_deref()
                    .map(String::as_str),
                Some("한양신명조")
            );
            advances.push(node.bbox.width / run.style.font_size);
        }
    }
    for child in &node.children {
        source_middle_dots(child, advances);
    }
}

#[test]
fn a_regular_hft_middle_dot_preserves_the_print_advance() {
    let mut core = DocumentCore::from_bytes(&rda_document_bytes()).unwrap();
    let display_only_fallback = FontEnvironment::from_json(
        r#"{
            "id": "rda-hft-display-fallback",
            "preserveSourceMetrics": true,
            "substitutions": {"한양신명조": "NotoSansKR-Regular"},
            "glyphFallbacks": {"NotoSansKR-Regular": ["HCR Batang"]}
        }"#,
    )
    .unwrap();
    core.set_font_environment(Some(display_only_fallback))
        .unwrap();
    let tree = core.build_page_render_tree(13).unwrap();
    let mut advances = Vec::new();
    source_middle_dots(&tree.root, &mut advances);
    assert_eq!(advances.len(), 3);
    // 7.36px / 20px at 96 DPI from the source paragraph in the Hancom 2020 print.
    // This comparison uses each run's own em and retains the source's tracking.
    for advance in advances {
        assert!(
            (advance - 0.368).abs() < 0.01,
            "middle-dot advance: {advance:.4}em"
        );
    }
}

#[test]
fn saved_paragraph_spacing_does_not_displace_centered_gallery_pictures() {
    fn inspect(node: &RenderNode, seen: &mut Vec<(u16, u16, f64, f64)>) {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.para_index == Some(57) && table.section_index == Some(6) {
                for item in &node.children {
                    let RenderNodeType::TableCell(cell) = &item.node_type else {
                        continue;
                    };
                    let pictures: Vec<_> = item
                        .children
                        .iter()
                        .filter(|n| matches!(&n.node_type, RenderNodeType::Image(_)))
                        .collect();
                    assert_eq!(pictures.len(), 1, "각 사진 칸에 그림 한 장");
                    let picture = pictures[0].bbox;
                    seen.push((
                        cell.row,
                        cell.col,
                        picture.y - item.bbox.y,
                        item.bbox.y + item.bbox.height - picture.y - picture.height,
                    ));
                }
            }
        }
        for c in &node.children {
            inspect(c, seen);
        }
    }
    let core = DocumentCore::from_bytes(&rda_document_bytes()).unwrap();
    let mut seen = Vec::new();
    inspect(&core.build_page_render_tree(20).unwrap().root, &mut seen);
    assert_eq!(seen.len(), 5);
    for (row, col, above, below) in seen {
        // 2행 오른쪽 그림은 문단 기준으로 159 HU 내려간다. 양쪽 여백 차이에
        // 그림의 세로 오프셋이 한 번만 남는 것도 같은 한컴 Print로 확인했다.
        let expected_difference = if (row, col) == (1, 2) {
            hwpunit_to_px(159, 96.0)
        } else {
            0.0
        };
        assert!(
            above > 0.0 && below > 0.0 && (above - below - expected_difference).abs() < 0.5,
            "사진 칸 ({row},{col}) 위 {above:.2}px, 아래 {below:.2}px"
        );
    }
}
