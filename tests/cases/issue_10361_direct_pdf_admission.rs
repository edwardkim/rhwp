//! 관계형: 남은 폭이 음수인 상자가 direct PDF 문서 전체를 거부하지 않게 한다.
//! 주석 갱신: 2026-12-24 22:05 KST (+0900). 새 파일이라 직전 커밋이 없다.
//! 근거는 src/paint의 레이어 상자 계약과 mydocs/tech/direct_pdf_preflight.md다.
//! 합성 표와 합성 레이어로 상자·그라디언트의 허용 경계만 검사하므로 한컴 인쇄본과의
//! 일치율은 해당하지 않는다. 절대 조판 좌표도 고정하지 않는다.

#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Section;
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::Paragraph;
use rhwp::paint::{
    GroupKind, LayerBuilder, LayerNode, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile,
};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::pdf::layer_trees_to_pdf;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::renderer::skia::SkiaLayerRenderer;

fn document(page_def: PageDef) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut section = Section::default();
    section.section_def.page_def = page_def;
    section.paragraphs.push(Paragraph::new_empty());
    let mut document = core.document().clone();
    document.sections = vec![section];
    core.set_document(document);
    core
}

fn each_layer<'a>(node: &'a LayerNode, visit: &mut impl FnMut(&'a LayerNode)) {
    visit(node);
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|child| each_layer(child, visit))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            each_layer(child, visit)
        }
        LayerNodeKind::Leaf { .. } => {}
    }
}

fn is_negative(bbox: &BoundingBox) -> bool {
    bbox.width < 0.0 || bbox.height < 0.0
}

fn pixels(tree: &PageLayerTree) -> Vec<u8> {
    SkiaLayerRenderer::new()
        .render_pixels_with_options(tree, RasterRenderOptions::default())
        .unwrap()
        .bytes
}

/// 두 칸 모두 문단의 오른쪽 여백이 칸 폭보다 크다. 첫 칸에는 글자가 있고 둘째 칸은 비어 있다.
fn narrow_cells() -> DocumentCore {
    let mut core = document(PageDef::a4_default());
    core.create_table_native(0, 0, 0, 1, 2).unwrap();
    core.insert_text_in_cell_native(0, 0, 0, 0, 0, 0, "ID")
        .unwrap();
    let mut document = core.document().clone();
    let Some(Control::Table(table)) = document.sections[0].paragraphs[0].controls.first_mut()
    else {
        panic!("표를 찾지 못했다");
    };
    let mut shape = document.doc_info.para_shapes[0].clone();
    shape.raw_data = None;
    shape.margin_right = 2 * table.cells[0].width as i32;
    let shape_id = document.doc_info.para_shapes.len() as u16;
    document.doc_info.para_shapes.push(shape);
    for cell in &mut table.cells {
        cell.paragraphs[0].para_shape_id = shape_id;
    }
    core.set_document(document);
    core
}

#[test]
fn cells_narrower_than_their_paragraph_margins_export_with_boxes_around_their_text() {
    let core = narrow_cells();
    let layout = core.build_page_render_tree(0).unwrap();
    let mut lines = Vec::new();
    fn collect<'a>(node: &'a RenderNode, lines: &mut Vec<&'a RenderNode>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) && is_negative(&node.bbox) {
            lines.push(node);
        }
        node.children.iter().for_each(|child| collect(child, lines));
    }
    collect(&layout.root, &mut lines);
    assert_eq!(lines.len(), 2, "전제: 두 칸의 줄 폭이 모두 음수다");

    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let tree = core.build_page_layer_tree_with_profile(0, profile).unwrap();
        let mut painted = Vec::new();
        each_layer(&tree.root, &mut |node| {
            assert!(!is_negative(&node.bounds), "{:?}", node.bounds);
            if let LayerNodeKind::Leaf { ops } = &node.kind {
                assert!(ops.iter().all(|op| !is_negative(&op.bounds())));
            }
            if matches!(
                node.kind,
                LayerNodeKind::Group {
                    group_kind: GroupKind::TextLine(_),
                    ..
                }
            ) {
                painted.push(node);
            }
        });
        for line in &lines {
            let layer = painted
                .iter()
                .find(|layer| layer.source_node_id == Some(line.id))
                .expect("줄은 버리지 않고 레이어에 남는다");
            // 조판의 원점을 옮기지 않고, 그려지는 글자의 상자를 끝까지 감싼다.
            assert_eq!((layer.bounds.x, layer.bounds.y), (line.bbox.x, line.bbox.y));
            for run in &line.children {
                assert!(
                    layer.bounds.x + layer.bounds.width >= run.bbox.x + run.bbox.width,
                    "{:?} {:?}",
                    layer.bounds,
                    run.bbox
                );
            }
        }
        assert!(
            painted.iter().any(|layer| layer.bounds.width > 0.0),
            "글자가 있는 칸의 줄은 빈 상자가 아니다"
        );

        // 줄과 빈 런의 상자는 그림을 바꾸지 않는다. 조판이 준 음수 폭으로 되돌려도 화소가 같다.
        let mut stored = tree.clone();
        fn restore(node: &mut LayerNode) {
            match &mut node.kind {
                LayerNodeKind::Group {
                    children,
                    group_kind,
                    ..
                } => {
                    if matches!(group_kind, GroupKind::TextLine(_)) {
                        node.bounds.width = -8.0;
                    }
                    children.iter_mut().for_each(restore);
                }
                LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                    restore(child)
                }
                LayerNodeKind::Leaf { ops } => {
                    for op in ops {
                        if let PaintOp::TextRun { bbox, run, .. } = op {
                            if run.text.is_empty() {
                                bbox.width = -8.0;
                            }
                        }
                    }
                }
            }
        }
        restore(&mut stored.root);
        let expected = pixels(&stored);
        assert!(expected == pixels(&tree), "화소가 달라졌다");
        assert!(expected.chunks_exact(4).any(|pixel| pixel != [255; 4]));

        let pdf = layer_trees_to_pdf(&[tree]).expect("좁은 칸이 있는 쪽도 내보낸다");
        assert!(pdf.starts_with(b"%PDF-"));
    }
}

/// 좁은 단에서는 보이는 글자의 런도 폭이 음수일 수 있다. 재생은 글자를 원점부터 놓으므로
/// 레이어를 만들 때 폭을 0으로 올려도 그림이 같고, 그 쪽도 PDF로 내보낸다.
#[test]
fn visible_runs_of_negative_width_keep_their_glyphs() {
    fn narrow(node: &mut RenderNode, count: &mut usize) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if !run.text.trim().is_empty() {
                node.bbox.width = -8.0;
                *count += 1;
            }
        }
        node.children
            .iter_mut()
            .for_each(|child| narrow(child, count));
    }
    let core = narrow_cells();
    let layout = core.build_page_render_tree(0).unwrap();
    let mut narrowed = layout.clone();
    let mut count = 0;
    narrow(&mut narrowed.root, &mut count);
    assert_eq!(count, 1, "전제: 보이는 런이 하나 있다");

    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let tree = LayerBuilder::new(profile).build(&narrowed);
        let mut widths = Vec::new();
        each_layer(&tree.root, &mut |node| {
            assert!(!is_negative(&node.bounds), "{:?}", node.bounds);
            if let LayerNodeKind::Leaf { ops } = &node.kind {
                widths.extend(ops.iter().filter_map(|op| match op {
                    PaintOp::TextRun { bbox, run, .. } if !run.text.trim().is_empty() => {
                        Some(bbox.width)
                    }
                    _ => None,
                }));
            }
        });
        assert_eq!(widths, [0.0]);
        assert!(
            pixels(&tree) == pixels(&LayerBuilder::new(profile).build(&layout)),
            "글자의 자리가 달라졌다"
        );
        assert!(layer_trees_to_pdf(&[tree]).unwrap().starts_with(b"%PDF-"));
    }
}
