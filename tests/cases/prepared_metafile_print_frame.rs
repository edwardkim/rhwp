//! 관계형·고정형 회귀. 준비된 메타파일의 프레임과 #8047 WMF·EMF 원본 도형을 확인한다.
//! 주석 갱신 2026-11-29T02:15:27+09:00. 직전 변경 2026-11-09T21:28:39+09:00 (19f08478296ea50a40e1a89f3d7dac2573ad0cb3).
//! 2026-11-29 독립 한컴 2020 Print 대조, 96dpi raw 2px 실루엣. 전1쪽 및 9개 영역
//! 각각 Native 100.00%, fresh WASM 100.00%. 양쪽 전쪽 최저 100.00%.
//! 근거는 mydocs/pr/assets/issue7445/metafile-primitives-8047/manifest.json과 review.png.
//! 기존 프레임 대조군에는 동일 배치의 PNG를 사용하며 모든 검사는 글꼴 설치에 의존하지 않는다.
use rhwp::{
    paint::{LayerBuilder, LayerNode, LayerNodeKind, PaintOp, RenderProfile, ResolvedImageKind},
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};
fn visit_painted_images(node: &LayerNode, visit: &mut impl FnMut(u32, &PaintOp)) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            for child in children {
                visit_painted_images(child, visit);
            }
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            visit_painted_images(child, visit);
        }
        LayerNodeKind::Leaf { ops } => {
            for op in ops {
                if matches!(op, PaintOp::Image { .. }) {
                    visit(node.source_node_id.unwrap(), op);
                }
            }
        }
    }
}

fn collect(node: &LayerNode, out: &mut Vec<(u32, BoundingBox, bool)>) {
    visit_painted_images(node, &mut |source, op| {
        if let PaintOp::Image { bbox, resolved, .. } = op {
            let prepared = resolved.as_ref().is_some_and(|p| {
                p.kind == ResolvedImageKind::OutputDevice && p.mime == "image/png"
            });
            out.push((source, *bbox, prepared));
        }
    });
}
fn replace(node: &mut RenderNode, ids: &mut Vec<u32>) {
    if let RenderNodeType::Image(image) = &mut node.node_type {
        ids.push(node.id);
        image.data = Some(
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/issue8183/scan-source-gray-200.png"
            ))
            .to_vec(),
        );
        image.crop = None;
    }
    for c in &mut node.children {
        replace(c, ids)
    }
}
#[test]
fn prepared_metafile_surface_and_raster_share_the_print_frame() {
    for fixture in [
        "metafile-aspect-explicit-pen",
        "metafile-equal-axis-controls",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("pdf/issue7642-metafile-palette-visibility-20261017")
            .join(format!("{fixture}.hwpx"));
        let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        core.set_hangul2024_compat(true);
        let source = core.build_page_render_tree(0).unwrap();
        let mut control = source.clone();
        let mut ids = vec![];
        replace(&mut control.root, &mut ids);
        assert!(!ids.is_empty());
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let mut actual = vec![];
            let mut expected = vec![];
            let mut a = LayerBuilder::new(profile)
                .with_hancom2024_print_bitmap(true)
                .with_metafile_device_pixel_width(Some(0.16));
            let mut b = LayerBuilder::new(profile)
                .with_hancom2024_print_bitmap(true)
                .with_metafile_device_pixel_width(Some(0.16));
            collect(&a.build(&source).root, &mut actual);
            collect(&b.build(&control).root, &mut expected);
            actual.sort_by_key(|v| v.0);
            expected.sort_by_key(|v| v.0);
            assert_eq!(actual.len(), ids.len());
            assert_eq!(actual.len(), expected.len());
            for (a, b) in actual.iter().zip(&expected) {
                assert_eq!(a.0, b.0);
                if profile == RenderProfile::Print {
                    assert!(a.2, "WMF를 실제 출력 장치 PNG로 준비해야 한다");
                }
                for (x, y) in [a.1.x, a.1.y, a.1.width, a.1.height]
                    .into_iter()
                    .zip([b.1.x, b.1.y, b.1.width, b.1.height])
                {
                    assert!(
                        (x - y).abs() < 1e-9,
                        "{fixture} {profile:?} owner={} WMF={:?} PNG={:?}",
                        a.0,
                        a.1,
                        b.1
                    );
                }
            }
        }
    }
}

fn ink_corners(svg: &[u8]) -> Option<[bool; 4]> {
    const SIZE: u32 = 128;
    let tree = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default())
        .expect("인쇄 파이프라인의 메타파일 SVG");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(SIZE, SIZE).unwrap();
    let scale = resvg::tiny_skia::Transform::from_scale(
        SIZE as f32 / tree.size().width(),
        SIZE as f32 / tree.size().height(),
    );
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    let ink: Vec<_> = pixmap
        .pixels()
        .iter()
        .enumerate()
        .filter(|(_, color)| {
            color
                .alpha()
                .saturating_sub(color.red().max(color.green()).max(color.blue()))
                >= 64
        })
        .map(|(index, _)| (index % SIZE as usize, index / SIZE as usize))
        .collect();
    let min_x = ink.iter().map(|&(x, _)| x).min()?;
    let max_x = ink.iter().map(|&(x, _)| x).max()?;
    let min_y = ink.iter().map(|&(_, y)| y).min()?;
    let max_y = ink.iter().map(|&(_, y)| y).max()?;
    let dx = (max_x - min_x) / 8;
    let dy = (max_y - min_y) / 8;
    let corner = |cx: usize, cy: usize| {
        ink.iter()
            .any(|&(x, y)| x.abs_diff(cx) <= dx && y.abs_diff(cy) <= dy)
    };
    Some([
        corner(min_x, min_y),
        corner(max_x, min_y),
        corner(min_x, max_y),
        corner(max_x, max_y),
    ])
}

#[test]
fn print_metafile_primitives_keep_ink_geometry_for_wmf_and_emf() {
    let src = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/mydocs/pr/assets/issue7445/metafile-primitives-8047/controls.hwpx"
    ));
    let core = DocumentCore::from_bytes(src).expect("WMF·EMF 그림 대조군");
    assert_eq!(core.page_count(), 1);
    let tree = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    let mut geometry = Vec::new();
    visit_painted_images(&tree.root, &mut |_, op| {
        if let PaintOp::Image { resolved, .. } = op {
            let payload = resolved.as_ref().expect("메타파일 재생 결과");
            assert_eq!(payload.mime, "image/svg+xml");
            geometry.push(ink_corners(&payload.data));
        }
    });
    // 사각형, 타원, 대각선은 같은 그림 순서를 가지며 EOF 대조군은 빈 프레임이다.
    let rectangle = Some([true; 4]);
    let ellipse = Some([false; 4]);
    let diagonal = Some([true, false, false, true]);
    assert_eq!(
        geometry,
        [None, rectangle, ellipse, diagonal, None, None, rectangle, ellipse, diagonal],
    );
}
