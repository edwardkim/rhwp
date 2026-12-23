//! 관계형·고정형: 원문 공백·본문, 한 줄, 실제 도형 크기, 최소 글줄 폭의 경계를 보존한다.
//! 주석 갱신: 2026-12-23T11:53:03+09:00.
//! 측정일 2026-12-23 KST, 한컴 2020 Hancom PDF Print, 96 DPI, compat 2022, raw 2px 실루엣.
//! leading-space-box.hwpx 1/1쪽: Native 100.00%, fresh WASM 100.00%.
//! textbox-single-line-boundaries.hwpx 1/1쪽: Native 100.00%, fresh WASM 100.00%.
//! grouped-leading-space-box.hwpx 1/1쪽: Native 100.00%, fresh WASM 100.00%.
//! 각 문서의 두 경로 전쪽 최저값 100.00%, 독립 PDF 확대 판독 확인.
//! 근거: mydocs/tech/investigations/issue10678/issue10678.md 및 원본별 base/candidate TSV·PNG.
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn textboxes<'a>(node: &'a RenderNode, boxes: &mut Vec<(&'a RenderNode, &'a RenderNode)>) {
    for child in &node.children {
        if matches!(child.node_type, RenderNodeType::TextBox) {
            boxes.push((node, child));
        }
        textboxes(child, boxes);
    }
}

fn check_fixture(path: &str, expected: &[(&str, i32, i32)]) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut boxes = Vec::new();
    textboxes(&tree.root, &mut boxes);
    assert_eq!(boxes.len(), expected.len());
    for ((shape, textbox), (text, physical_width, content_width)) in boxes.iter().zip(expected) {
        let lines: Vec<_> = textbox
            .children
            .iter()
            .filter(|child| matches!(child.node_type, RenderNodeType::TextLine(_)))
            .collect();
        assert_eq!(lines.len(), 1, "원본 '{text}' 한 줄 유지");
        let actual = lines[0]
            .children
            .iter()
            .filter_map(|node| {
                if let RenderNodeType::TextRun(run) = &node.node_type {
                    Some(run.text.as_str())
                } else {
                    None
                }
            })
            .collect::<String>();
        assert_eq!(&actual, text, "공백 및 본문 보존");
        assert!((shape.bbox.width - f64::from(*physical_width) / 75.0).abs() < 0.1);
        assert!((shape.bbox.height - 1356.0 / 75.0).abs() < 0.1);
        assert!((textbox.bbox.width - f64::from((*content_width).max(1440)) / 75.0).abs() < 0.1);
        assert!(
            lines[0].bbox.y >= shape.bbox.y
                && lines[0].bbox.y + lines[0].bbox.height <= shape.bbox.y + shape.bbox.height + 0.1
        );
    }
}

#[test]
fn leading_space_and_letter_stay_within_the_inline_box() {
    check_fixture(
        "samples/issue10678/leading-space-box.hwpx",
        &[
            ("X", 1356, 790),
            (" X", 1356, 790),
            (" o", 1356, 790),
            (" i", 1356, 790),
            (" y", 1356, 790),
        ],
    );
}

#[test]
fn minimum_line_width_keeps_shape_width_and_boundary_alignment() {
    check_fixture(
        "samples/issue10678/textbox-single-line-boundaries.hwpx",
        &[
            (" X", 1356, 790),
            (" X", 1356, 790),
            (" X", 1356, 790),
            (" X", 1166, 600),
            (" X", 2005, 1439),
            (" X", 2006, 1440),
            (" X", 2007, 1441),
            (" y", 1356, 790),
            (" XYZ", 3566, 3000),
        ],
    );
}

#[test]
fn grouped_inline_boxes_keep_the_leading_space_and_character_on_one_line() {
    check_fixture(
        "samples/issue10678/grouped-leading-space-box.hwpx",
        &[("X", 1356, 790), (" X", 1356, 790), (" o", 1356, 790)],
    );
}
