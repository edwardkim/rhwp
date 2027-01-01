//! 관계형. 글자처럼 취급하는 도형을 묶거나 풀면 그 도형이 있던 줄의 높이가 실제 개체를 따르고,
//! 앞 문단의 글과 겹치지 않는지 검사한다. 저장하고 다시 열어도 같다.
//! 주석 갱신 2026-12-24T05:29:27+09:00.
//! 편집 API로 만든 합성 문서에서 줄과 개체의 앞뒤·포함 관계만 본다. 절대 좌표·쪽수를 고정하지
//! 않으므로 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use serde_json::Value;

const HEIGHT: u32 = 3600;

fn target(reply: &str) -> (usize, usize) {
    let reply: Value = serde_json::from_str(reply).unwrap();
    let index = |name: &str| reply[name].as_u64().unwrap() as usize;
    (index("paraIdx"), index("controlIdx"))
}

fn document() -> (DocumentCore, Vec<(usize, usize)>) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "앞 글").unwrap();
    core.split_paragraph_native(0, 0, 3, None).unwrap();
    core.split_paragraph_native(0, 1, 0, None).unwrap();
    for (paragraph, kind) in [(2, "ellipse"), (1, "rectangle")] {
        core.create_shape_control_native(
            0,
            paragraph,
            0,
            7200,
            HEIGHT,
            0,
            0,
            true,
            "InFrontOfText",
            kind,
            false,
            false,
            &[],
        )
        .unwrap();
    }
    let paragraphs = core.document().sections[0].paragraphs.iter().enumerate();
    let targets = paragraphs
        .flat_map(|(paragraph, para)| {
            let controls = para.controls.iter().enumerate();
            controls
                .filter(|(_, control)| matches!(control, Control::Shape(_)))
                .map(move |(control, _)| (paragraph, control))
        })
        .collect();
    (core, targets)
}

fn collect(node: &RenderNode, shapes: &mut Vec<BoundingBox>, text: &mut Vec<BoundingBox>) {
    match &node.node_type {
        RenderNodeType::Rectangle(_) | RenderNodeType::Ellipse(_) | RenderNodeType::Path(_) => {
            shapes.push(node.bbox)
        }
        RenderNodeType::TextRun(run) if run.text.contains("앞 글") => text.push(node.bbox),
        _ => {}
    }
    for child in &node.children {
        collect(child, shapes, text);
    }
}

/// 그린 도형의 위 끝들과 앞 문단 글의 아래 끝.
fn drawn(core: &DocumentCore) -> (Vec<f64>, f64) {
    let (mut shapes, mut text) = (Vec::new(), Vec::new());
    let tree = core.build_page_render_tree(0).unwrap();
    collect(&tree.root, &mut shapes, &mut text);
    assert_eq!(text.len(), 1);
    let tops = shapes.iter().map(|shape| shape.y).collect();
    (tops, text[0].y + text[0].height)
}

fn line_height(core: &DocumentCore, paragraph: usize) -> i32 {
    let lines = &core.document().sections[0].paragraphs[paragraph].line_segs;
    lines.iter().map(|line| line.line_height).max().unwrap()
}

fn assert_below_the_text(core: &DocumentCore, stage: &str) {
    let (tops, text_bottom) = drawn(core);
    assert_eq!(tops.len(), 2, "{stage}");
    for top in tops {
        assert!(top >= text_bottom - 1.0, "{stage}: {top} < {text_bottom}");
    }
}

/// 저장하고 다시 열기를 두 번 되풀이한 문서.
fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 2] {
    let hwp = |core: &DocumentCore| core.export_hwp_native().unwrap();
    let hwpx = |core: &DocumentCore| core.export_hwpx_native().unwrap();
    let open = |bytes: Vec<u8>| DocumentCore::from_bytes(&bytes).unwrap();
    [
        ("HWP", open(hwp(&open(hwp(core))))),
        ("HWPX", open(hwpx(&open(hwpx(core))))),
    ]
}

#[test]
fn inline_shapes_keep_their_lines_when_grouped_and_ungrouped() {
    let (mut core, targets) = document();
    assert_below_the_text(&core, "묶기 전");
    let (first, second) = (targets[0].0, targets[1].0);
    assert!(first < second);
    let empty_line = line_height(&core, 0);

    let group = target(&core.group_shapes_native(0, &targets).unwrap());
    let Control::Shape(shape) = &core.document().sections[0].paragraphs[group.0].controls[group.1]
    else {
        panic!("묶은 개체가 아니다");
    };
    let grouped_height = shape.common().height as i32;
    assert!(grouped_height > HEIGHT as i32);
    assert_below_the_text(&core, "묶은 뒤");
    // 묶음이 놓인 줄은 묶음을 담고, 도형이 빠진 줄은 글자 높이로 돌아간다.
    let left = if group.0 == first { second } else { first };
    assert!(line_height(&core, group.0) >= grouped_height);
    assert!(line_height(&core, left) <= empty_line);
    for (format, saved) in reopened(&core) {
        assert_below_the_text(&saved, format);
        assert!(line_height(&saved, group.0) >= grouped_height, "{format}");
    }

    core.ungroup_shape_native(0, group.0, group.1).unwrap();
    assert_below_the_text(&core, "푼 뒤");
    let height = line_height(&core, group.0);
    assert!(
        (HEIGHT as i32..grouped_height).contains(&height),
        "{height}"
    );
    for (format, saved) in reopened(&core) {
        assert_below_the_text(&saved, format);
    }
}
