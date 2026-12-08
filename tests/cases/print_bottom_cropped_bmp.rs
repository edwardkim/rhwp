//! 관계형·고정형 회귀 — 자른 BMP의 Print 전송 창과 가시 clip.

use rhwp::paint::{ClipKind, LayerNode, LayerNodeKind, PaintOp, RenderProfile, ResolvedImageKind};
use rhwp::renderer::render_tree::{BoundingBox, ImageNode, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const ORIGINAL: &[u8] =
    include_bytes!("../../samples/hwpx/rural-administration/rda-administration-2026.hwpx");

fn source_picture(node: &RenderNode, bin_data_id: Option<u16>) -> Option<&ImageNode> {
    if let RenderNodeType::Image(image) = &node.node_type {
        if bin_data_id.is_none_or(|id| image.bin_data_id == id) {
            return Some(image);
        }
    }
    node.children
        .iter()
        .find_map(|child| source_picture(child, bin_data_id))
}

fn painted_picture(
    node: &LayerNode,
    bin_data_id: u16,
    clip: Option<BoundingBox>,
) -> Option<(&PaintOp, Option<BoundingBox>)> {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => children
            .iter()
            .find_map(|child| painted_picture(child, bin_data_id, clip)),
        LayerNodeKind::Leaf { ops } => ops
            .iter()
            .find(
                |op| matches!(op, PaintOp::Image { image, .. } if image.bin_data_id == bin_data_id),
            )
            .map(|op| (op, clip)),
        LayerNodeKind::ClipPath { child, .. } => painted_picture(child, bin_data_id, clip),
        LayerNodeKind::ClipRect {
            clip: bounds,
            child,
            clip_kind,
        } => {
            let clip = if *clip_kind == ClipKind::PrintBitmapFill {
                Some(*bounds)
            } else {
                clip
            };
            painted_picture(child, bin_data_id, clip)
        }
    }
}

#[test]
fn print_keeps_the_crop_while_transferring_the_source_rows_needed_at_its_edge() {
    let core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let page = 6;
    let chart = 5;
    let source = core.build_page_render_tree(page).unwrap();
    let source = source_picture(&source.root, Some(chart)).unwrap();
    let (left, top, right, bottom) = source.crop.unwrap();
    let (_, reference_height) = source.original_size_hu.unwrap();
    assert_eq!((left, top), (0, 0));
    assert!(right > left && bottom > top);

    let tree = core
        .build_page_layer_tree_with_profile(page, RenderProfile::Print)
        .unwrap();
    let (op, clip) = painted_picture(&tree.root, chart, None).unwrap();
    let PaintOp::Image {
        bbox: draw,
        image,
        resolved: Some(payload),
    } = op
    else {
        panic!("원본 차트의 JPEG 전송 자원이 필요하다");
    };
    let clip = clip.unwrap();
    assert_eq!(payload.kind, ResolvedImageKind::OutputDeviceWindow);
    assert_eq!(payload.mime, "image/jpeg");
    assert!(image.crop.is_none());
    assert_eq!((draw.x, draw.y, draw.width), (clip.x, clip.y, clip.width));
    assert!(draw.height > clip.height);
    // The independent 2020 PDF delivers these rows and clips the surplus.
    let bitmap = image::load_from_memory(&payload.data).unwrap();
    assert_eq!((bitmap.width(), bitmap.height()), (895, 321));
    let rows_visible_in_source = 347.0 * f64::from(bottom) / f64::from(reference_height);
    let rows_visible_in_print = f64::from(bitmap.height()) * clip.height / draw.height;
    assert!((rows_visible_in_print - rows_visible_in_source).abs() < 1e-6);

    let screen = core
        .build_page_layer_tree_with_profile(page, RenderProfile::Screen)
        .unwrap();
    let (op, clip) = painted_picture(&screen.root, chart, None).unwrap();
    assert!(clip.is_none());
    assert!(
        matches!(op, PaintOp::Image { image, .. } if image.crop == Some((left, top, right, bottom)))
    );
}

#[test]
fn print_does_not_add_a_clip_to_the_complete_cover_bitmap() {
    let core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let tree = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    let (_, clip) = painted_picture(&tree.root, 3, None).unwrap();
    assert!(clip.is_none());
}

const CROP_WINDOW_PROBE: &[u8] =
    include_bytes!("../fixtures/rda-2026-cropped-bmp-print-window.hwpx");

#[test]
fn saved_bottom_crop_transfers_the_same_number_of_rows_as_hancom_print() {
    let core = DocumentCore::from_bytes(CROP_WINDOW_PROBE).unwrap();

    // Independent Hancom 2020 Print used the cropped image's original pixel
    // pitch for all six bottom edges, including edges on each side of a
    // half-row and a window that reaches the end of the source bitmap.
    for (page, expected_rows) in (0_u32..).zip([321, 303, 303, 303, 304, 347]) {
        let source_page = core.build_page_render_tree(page).unwrap();
        let source = source_picture(&source_page.root, None).unwrap();
        let (_, top, _, bottom) = source.crop.unwrap();
        let (_, reference_height) = source.original_size_hu.unwrap();
        assert_eq!(top, 0);

        let printed = core
            .build_page_layer_tree_with_profile(page, RenderProfile::Print)
            .unwrap();
        let (op, clip) = painted_picture(&printed.root, source.bin_data_id, None).unwrap();
        let PaintOp::Image {
            bbox: draw,
            resolved: Some(payload),
            ..
        } = op
        else {
            panic!("{}쪽에서 원본의 인쇄 전송 창이 필요하다", page + 1);
        };
        let clip = clip.unwrap();
        assert_eq!(payload.kind, ResolvedImageKind::OutputDeviceWindow);
        let bitmap = image::load_from_memory(&payload.data).unwrap();
        assert_eq!((bitmap.width(), bitmap.height()), (895, expected_rows));

        let source_edge = 347.0 * f64::from(bottom) / f64::from(reference_height);
        let transferred_edge = f64::from(expected_rows) * clip.height / draw.height;
        assert!((transferred_edge - source_edge).abs() < 1e-6);
    }

    // A full picture and a window with a nonzero top retain their existing
    // transfer paths. The measured bottom-edge rule does not cover them.
    for page in [6, 7] {
        let source_page = core.build_page_render_tree(page).unwrap();
        let source = source_picture(&source_page.root, None).unwrap();
        let printed = core
            .build_page_layer_tree_with_profile(page, RenderProfile::Print)
            .unwrap();
        let (_, clip) = painted_picture(&printed.root, source.bin_data_id, None).unwrap();
        assert!(clip.is_none());
    }
}
