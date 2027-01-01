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
    CacheHint, ClipKind, GroupKind, LayerBuilder, LayerNode, LayerNodeKind, PageLayerTree, PaintOp,
    RenderProfile,
};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::pdf::{
    layer_trees_to_pdf, preflight_direct_pdf, DirectPdfPreflightReason as Reason,
};
use rhwp::renderer::render_tree::{
    BoundingBox, EllipseNode, ImageNode, PathNode, RectangleNode, RenderNode, RenderNodeType,
    TextRunNode,
};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::{GradientFillInfo, PathCommand, ShapeStyle};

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

/// 여백이 용지 높이를 넘으면 본문은 용지의 5% 여백으로 되돌리지만 머리말·꼬리말 영역의
/// 바깥 끝은 저장한 여백을 그대로 써서, 내용이 없는 묶음의 높이가 음수가 된다.
fn overlong_margins() -> DocumentCore {
    let mut page = PageDef::a4_default();
    page.height = page.margin_header + page.margin_top;
    document(page)
}

#[test]
fn header_and_footer_groups_of_negative_height_export() {
    let core = overlong_margins();
    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let tree = core.build_page_layer_tree_with_profile(0, profile).unwrap();
        let mut negative = 0;
        each_layer(&tree.root, &mut |node| {
            if is_negative(&node.bounds) {
                assert!(matches!(
                    node.kind,
                    LayerNodeKind::Group {
                        group_kind: GroupKind::Header | GroupKind::Footer,
                        ..
                    }
                ));
                negative += 1;
            }
        });
        assert_eq!(negative, 2, "전제: 머리말과 꼬리말 묶음의 높이가 음수다");
        let pdf = layer_trees_to_pdf(&[tree]).expect("묶음 상자의 방향은 내보내기를 막지 않는다");
        assert!(pdf.starts_with(b"%PDF-"));
    }
}

fn synthetic_page(root: LayerNode) -> PageLayerTree {
    PageLayerTree::with_profile(96.0, 64.0, root, RenderProfile::Print)
}

fn leaf(op: PaintOp) -> LayerNode {
    LayerNode::leaf(op.bounds(), None, vec![op])
}

fn text(text: &str, bbox: BoundingBox) -> PaintOp {
    fn first_run(node: &RenderNode) -> Option<&TextRunNode> {
        match &node.node_type {
            RenderNodeType::TextRun(run) => Some(run),
            _ => node.children.iter().find_map(first_run),
        }
    }
    let core = document(PageDef::a4_default());
    let tree = core.build_page_render_tree(0).unwrap();
    let mut run = first_run(&tree.root).expect("빈 문단의 런").clone();
    run.text = text.to_string();
    run.display_text = None;
    run.layout_positions = None;
    PaintOp::text_run(bbox, run)
}

#[test]
fn only_boxes_that_paint_nothing_may_have_negative_sides() {
    let negative = BoundingBox::new(40.0, 20.0, -8.0, 12.0);
    let reasons = |root: LayerNode| {
        let tree = synthetic_page(root);
        let report = preflight_direct_pdf(
            std::slice::from_ref(&tree),
            &Default::default(),
            Default::default(),
        );
        // 검사와 내보내기의 판정은 같아야 한다.
        assert_eq!(report.is_admitted(), layer_trees_to_pdf(&[tree]).is_ok());
        report
            .issues
            .iter()
            .map(|issue| issue.reason)
            .collect::<Vec<_>>()
    };
    let group = |bounds: BoundingBox| {
        LayerNode::group(
            bounds,
            None,
            Vec::new(),
            CacheHint::None,
            GroupKind::Generic,
        )
    };

    assert_eq!(reasons(group(negative)), []);
    for blank in ["", " ", "\u{3000}"] {
        assert_eq!(reasons(leaf(text(blank, negative))), []);
    }

    let refused = [Reason::InvalidLayerBounds, Reason::InvalidPaintBounds];
    assert_eq!(reasons(leaf(text("가", negative))), refused);
    assert_eq!(
        reasons(leaf(PaintOp::image(
            negative,
            ImageNode::new(1, Some(b"\x89PNG\r\n\x1a\n".to_vec())),
            None,
        ))),
        refused
    );
    assert_eq!(
        reasons(leaf(PaintOp::rectangle(
            negative,
            RectangleNode::new(0.0, ShapeStyle::default(), None),
        ))),
        refused
    );
    // 보이지 않는 글자가 같은 잎의 다른 연산까지 통과시키지 않는다.
    let shape = PaintOp::rectangle(
        negative,
        RectangleNode::new(0.0, ShapeStyle::default(), None),
    );
    assert_eq!(
        reasons(LayerNode::leaf(
            negative,
            None,
            vec![text("", negative), shape]
        )),
        refused
    );
    assert_eq!(
        reasons(LayerNode::clip_rect(
            BoundingBox::new(0.0, 0.0, 96.0, 64.0),
            None,
            negative,
            group(negative),
            ClipKind::Generic,
        )),
        [Reason::InvalidClipBounds]
    );
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -f64::MAX] {
        let bounds = BoundingBox::new(40.0, 20.0, invalid, 12.0);
        assert_eq!(reasons(group(bounds)), [Reason::InvalidLayerBounds]);
        assert_eq!(reasons(leaf(text("", bounds))), refused);
    }
}

fn gradient_shape(gradient_type: i16, ellipse: bool, bbox: BoundingBox) -> PageLayerTree {
    let gradient = Some(Box::new(GradientFillInfo {
        gradient_type,
        angle: 0,
        center_x: 50,
        center_y: 50,
        colors: vec![0x0000_00ff, 0x00ff_0000],
        positions: vec![0.0, 1.0],
    }));
    let op = if ellipse {
        PaintOp::ellipse(bbox, EllipseNode::new(ShapeStyle::default(), gradient))
    } else {
        let (right, bottom) = (bbox.x + bbox.width, bbox.y + bbox.height);
        PaintOp::path(
            bbox,
            PathNode::new(
                vec![
                    PathCommand::MoveTo(bbox.x, bbox.y),
                    PathCommand::LineTo(right, bbox.y),
                    PathCommand::LineTo(right, bottom),
                    PathCommand::LineTo(bbox.x, bottom),
                    PathCommand::ClosePath,
                ],
                ShapeStyle::default(),
                gradient,
            ),
        )
    };
    synthetic_page(leaf(op))
}

#[test]
fn gradients_shorter_than_a_pixel_stay_vector_shadings() {
    const LINEAR: i16 = 1;
    const RADIAL: i16 = 2;
    for (kind, ellipse, bbox, shading) in [
        // 높이가 0.07px인 가로줄 모양의 경로와 지름이 0.6px인 점.
        (LINEAR, false, BoundingBox::new(8.0, 8.0, 80.0, 0.07), 2),
        (LINEAR, true, BoundingBox::new(8.0, 8.0, 0.6, 0.6), 2),
        (RADIAL, true, BoundingBox::new(8.0, 8.0, 0.6, 0.6), 3),
        (RADIAL, false, BoundingBox::new(8.0, 8.0, 0.07, 0.07), 3),
    ] {
        let pdf = layer_trees_to_pdf(&[gradient_shape(kind, ellipse, bbox)])
            .unwrap_or_else(|error| panic!("{kind} {bbox:?}: {error}"));
        let dictionaries = String::from_utf8_lossy(&pdf);
        // 단색이나 그림으로 바꾸지 않고 원래 그라디언트를 기록한다.
        assert!(dictionaries.contains(&format!("/ShadingType {shading}")));
        assert!(!dictionaries.contains("/Subtype /Image"));
    }
    // Skia가 색 하나로 바꾸는 길이는 계속 거부한다.
    for (kind, reason) in [
        (LINEAR, Reason::InvalidGradientAxis),
        (RADIAL, Reason::InvalidRadialGradientCircle),
    ] {
        let tree = gradient_shape(kind, false, BoundingBox::new(0.0, 0.0, 1e-5, 1e-5));
        let report = preflight_direct_pdf(
            std::slice::from_ref(&tree),
            &Default::default(),
            Default::default(),
        );
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].reason, reason);
        assert!(layer_trees_to_pdf(&[tree]).is_err());
    }
}
