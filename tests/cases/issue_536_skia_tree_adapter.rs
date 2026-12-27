//! 관계형·고정형: 합성 레이어의 변환·클립 적용 범위와 단일 페이지 재생 계약.
//! 주석 갱신 2026-12-20T00:31:44+09:00. 신규 파일.
//! 내부 도형과 이동 행렬에서 도출한 안팎의 불투명도를 Native Skia PNG로 검사한다.
//! 2026-12-20 00:29 KST 합성 출력 2배율에서 이동 전·클립 안·밖·형제의 alpha는
//! 0·255·0·255였다. 삼각형 경로 안·밖은 255·0이었다.
//! 실물 문서의 조판 좌표와 한컴 PDF 대비 Native/fresh WASM raw 측정은 비해당이다.

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::render_backend::{replay_page, PageSize, RenderBackend, RenderBackendError, SkiaBackend};
use rhwp::renderer::render_tree::{BoundingBox, RectangleNode};
use rhwp::renderer::ShapeStyle;

fn rectangle(bounds: BoundingBox) -> PaintOp {
    let style = ShapeStyle {
        fill_color: Some(0x000000ff),
        ..Default::default()
    };
    PaintOp::rectangle(bounds, RectangleNode::new(0.0, style, None))
}

fn page(size: f64) -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, size, size);
    PageLayerTree::new(
        size,
        size,
        LayerNode::leaf(bounds, None, vec![rectangle(bounds)]),
    )
}

#[test]
fn page_replay_rejects_invalid_size_and_shares_the_single_page_limit() {
    let mut backend = SkiaBackend::new();
    assert_eq!(
        replay_page(&mut backend, &page(0.0)),
        Err(RenderBackendError::InvalidPageSize {
            width: 0.0,
            height: 0.0
        })
    );
    assert!(backend.pages().is_empty());
    replay_page(&mut backend, &page(8.0)).unwrap();
    let expected = Err(RenderBackendError::MultiplePagesUnsupported { backend: "skia" });
    assert_eq!(replay_page(&mut backend, &page(8.0)), expected);
    assert_eq!(backend.begin_page(PageSize::new(8.0, 8.0)), expected);
    assert_eq!(backend.pages().len(), 1);
    let output = backend.finish().unwrap();
    assert_eq!(output.bytes.is_empty(), !SkiaBackend::raster_available());
    assert_eq!(
        SkiaBackend::new().capabilities().clipping,
        SkiaBackend::raster_available()
    );
}

#[test]
fn rejected_replay_leaves_manual_draws_in_the_open_page() {
    let mut backend = SkiaBackend::with_profile(RenderProfile::Print);
    backend.begin_page(PageSize::new(8.0, 8.0)).unwrap();
    backend
        .draw(&rectangle(BoundingBox::new(0.0, 0.0, 8.0, 8.0)))
        .unwrap();
    assert_eq!(
        replay_page(&mut backend, &page(4.0)),
        Err(RenderBackendError::PageAlreadyOpen)
    );
    backend.end_page().unwrap();
    let output = backend.finish().unwrap();
    if SkiaBackend::raster_available() {
        assert_eq!(output.diagnostics.render_profile.as_deref(), Some("print"));
        assert_eq!(output.diagnostics.paint_ops_replayed, 1);
    } else {
        assert_eq!((output.width, output.height), (0, 0));
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
mod native {
    use super::*;
    use rhwp::model::text_clip::{ClipCommand, TextClipPath};
    use rhwp::paint::{CacheHint, ClipKind, GroupKind, LayerNodeKind};
    use rhwp::render_backend::TraceBackend;
    use rhwp::renderer::layer_renderer::{RasterRenderOptions, RasterRenderOutput};
    use rhwp::renderer::render_tree::GroupNode;

    #[test]
    fn trait_object_preserves_group_transform_and_local_clip_without_clipping_siblings() {
        let bounds = BoundingBox::new(0.0, 0.0, 32.0, 16.0);
        let square = page(12.0).root;
        let clipped = LayerNode::clip_rect(
            square.bounds,
            None,
            BoundingBox::new(2.0, 2.0, 6.0, 8.0),
            square,
            ClipKind::Generic,
        );
        let shifted = LayerNode::group(
            bounds,
            None,
            vec![clipped],
            CacheHint::None,
            GroupKind::Group(GroupNode {
                paint_transform: Some([1.0, 0.0, 0.0, 1.0, 10.0, 0.0]),
                section_index: None,
                para_index: None,
                control_index: None,
                cell_context: None,
            }),
        );
        let sibling = BoundingBox::new(24.0, 2.0, 4.0, 8.0);
        let root = LayerNode::group(
            bounds,
            None,
            vec![
                shifted,
                LayerNode::leaf(sibling, None, vec![rectangle(sibling)]),
            ],
            CacheHint::None,
            GroupKind::Generic,
        );
        let mut tree = PageLayerTree::with_profile(32.0, 16.0, root, RenderProfile::Print);
        let options = RasterRenderOptions {
            scale: 2.0,
            dpi: Some(192.0),
            ..Default::default()
        };
        let mut backend: Box<
            dyn RenderBackend<Output = RasterRenderOutput, Error = RenderBackendError>,
        > = Box::new(SkiaBackend::with_raster_options(options));
        replay_page(backend.as_mut(), &tree).unwrap();
        let output = backend.finish_boxed().unwrap();
        let pixels = image::load_from_memory(&output.bytes).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (64, 32));
        // 이동 후 사각형은 x=10..22, 클립은 x=12..18, 형제는 x=24..28이다.
        let alpha = |x: u32| pixels.get_pixel(2 * x, 10)[3];
        assert_eq!(alpha(5), 0, "untransformed position");
        assert_eq!(alpha(14), 255, "inside transformed clip");
        assert_eq!(alpha(20), 0, "outside transformed clip");
        assert_eq!(alpha(26), 255, "sibling after restoring the canvas");
        assert_eq!(output.dpi, options.dpi);
        assert_eq!(output.diagnostics.render_profile.as_deref(), Some("print"));

        tree.output_options.clip_enabled = false;
        let mut backend = SkiaBackend::with_options(RenderProfile::Screen, options);
        replay_page(&mut backend, &tree).unwrap();
        let output = backend.finish().unwrap();
        let pixels = image::load_from_memory(&output.bytes).unwrap().to_rgba8();
        assert_eq!(pixels.get_pixel(40, 10)[3], 255, "disabled clip");
        assert_eq!(output.diagnostics.render_profile.as_deref(), Some("screen"));
        assert_eq!(tree.profile, RenderProfile::Print);
    }

    #[test]
    fn path_clip_is_replayed_by_skia_and_still_rejected_by_leaf_backends() {
        let tree = page(12.0);
        let root = LayerNode {
            bounds: tree.root.bounds,
            source_node_id: None,
            layer: None,
            kind: LayerNodeKind::ClipPath {
                paths: vec![TextClipPath {
                    commands: vec![
                        ClipCommand::Move(0.0, 0.0),
                        ClipCommand::Line(12.0, 0.0),
                        ClipCommand::Line(0.0, 12.0),
                        ClipCommand::Close,
                    ],
                    even_odd: false,
                }],
                child: Box::new(tree.root),
            },
        };
        let tree = PageLayerTree::new(12.0, 12.0, root);
        assert!(matches!(
            replay_page(&mut TraceBackend::new(), &tree),
            Err(RenderBackendError::Backend(_))
        ));
        let mut backend = SkiaBackend::new();
        replay_page(&mut backend, &tree).unwrap();
        let output = backend.finish().unwrap();
        let pixels = image::load_from_memory(&output.bytes).unwrap().to_rgba8();
        assert_eq!(pixels.get_pixel(2, 2)[3], 255);
        assert_eq!(pixels.get_pixel(9, 9)[3], 0);
    }

    fn limited_backend() -> SkiaBackend {
        SkiaBackend::with_raster_options(RasterRenderOptions {
            max_dimension: 8,
            ..Default::default()
        })
    }

    #[test]
    fn raster_error_does_not_publish_a_page_or_block_a_valid_retry() {
        let mut backend = limited_backend();
        assert!(matches!(
            replay_page(&mut backend, &page(16.0)),
            Err(RenderBackendError::Backend(_))
        ));
        assert!(backend.pages().is_empty());
        replay_page(&mut backend, &page(4.0)).unwrap();
        let output = backend.finish().unwrap();
        assert_eq!((output.width, output.height), (4, 4));
    }

    #[test]
    fn failed_tree_and_manual_rasters_are_not_counted_as_completed_pages() {
        let mut backend = limited_backend();
        assert!(matches!(
            replay_page(&mut backend, &page(16.0)),
            Err(RenderBackendError::Backend(_))
        ));
        backend.begin_page(PageSize::new(16.0, 16.0)).unwrap();
        assert!(matches!(
            backend.end_page(),
            Err(RenderBackendError::Backend(_))
        ));
        backend.begin_page(PageSize::new(4.0, 4.0)).unwrap();
        assert_eq!(
            backend.finish().unwrap_err(),
            RenderBackendError::UnclosedPage { pages_completed: 0 }
        );
    }
}
