//! 관계형·고정형: 정적 그림 키가 그림 바이트를 글로 늘어놓지 않으면서 바이트와 나머지 필드를 모두 구분하는지 검사한다.
//! 주석 갱신: 2026-12-23 03:55 KST (+0900). 이전 변경: 새 파일.
//! 합성 머리말을 캐시를 끈 렌더러나 빈 렌더러의 결과와 비교한다. 실물 조판을 바꾸지 않으므로 한컴 PDF 시각 측정은 비해당이다.
//! 고정형은 키 글의 길이 상한 8 MiB 하나다. 상한을 넘은 머리말은 캐시하지 않고 그대로 그린다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::diagnostics::perf_counters::thread_skia_key_text_bytes;
use rhwp::model::style::ImageFillMode;
use rhwp::paint::{
    CacheHint, ClipKind, GroupKind, LayerNode, PageLayerTree, PaintOp, ResolvedImageKind,
    ResolvedImagePayload,
};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageBackgroundImage, PageBackgroundNode, RectangleNode,
};
use rhwp::renderer::skia::{NativeSkiaCacheUsage, SkiaLayerRenderer};
use rhwp::renderer::ShapeStyle;

const MAX_KEY_TEXT_BYTES: usize = 8 * 1024 * 1024;

fn png(color: [u8; 3]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(8, 8, image::Rgb(color))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

/// 쪽 배경, 원본만 있는 그림, 변환 결과가 따로 있는 그림을 하나씩 둔다.
#[derive(Clone)]
struct Header {
    background: PageBackgroundImage,
    logo: ImageNode,
    source: ImageNode,
    resolved: ResolvedImagePayload,
}

impl Header {
    fn new() -> Self {
        Self {
            background: PageBackgroundImage {
                data: png([250, 240, 200]),
                fill_mode: ImageFillMode::FitToSize,
                brightness: 0,
                contrast: 0,
                effect: Default::default(),
            },
            logo: ImageNode::new(1, Some(png([200, 20, 20]))),
            source: ImageNode::new(2, Some(png([20, 200, 20]))),
            resolved: ResolvedImagePayload {
                data: png([20, 20, 200]),
                mime: "image/png",
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: false,
            },
        }
    }

    fn node(&self) -> LayerNode {
        let bounds = BoundingBox::new(0.0, 0.0, 64.0, 32.0);
        let picture =
            |x, image: &ImageNode, resolved: Option<&ResolvedImagePayload>| PaintOp::Image {
                bbox: BoundingBox::new(x, 4.0, 24.0, 24.0),
                image: Box::new(image.clone()),
                resolved: resolved.cloned().map(Box::new),
            };
        let background = PaintOp::page_background(
            bounds,
            PageBackgroundNode {
                background_color: None,
                border_color: None,
                border_width: 0.0,
                gradient: None,
                image: Some(self.background.clone()),
            },
        );
        let pictures = LayerNode::leaf(
            bounds,
            None,
            vec![
                picture(4.0, &self.logo, None),
                picture(36.0, &self.source, Some(&self.resolved)),
            ],
        );
        LayerNode::group(
            bounds,
            None,
            vec![
                LayerNode::leaf(bounds, None, vec![background]),
                LayerNode::clip_rect(bounds, None, bounds, pictures, ClipKind::Generic),
            ],
            CacheHint::StaticSubtree,
            GroupKind::Header,
        )
    }

    fn page(&self, body_color: u32) -> PageLayerTree {
        let bounds = BoundingBox::new(0.0, 0.0, 64.0, 64.0);
        let body = BoundingBox::new(8.0, 40.0, 16.0, 16.0);
        let style = ShapeStyle {
            fill_color: Some(body_color),
            ..Default::default()
        };
        let body = LayerNode::leaf(
            body,
            None,
            vec![PaintOp::rectangle(
                body,
                RectangleNode::new(0.0, style, None),
            )],
        );
        PageLayerTree::new(
            bounds.width,
            bounds.height,
            LayerNode::group(
                bounds,
                None,
                vec![self.node(), body],
                CacheHint::None,
                GroupKind::Generic,
            ),
        )
    }
}

fn pixels(renderer: &SkiaLayerRenderer, tree: &PageLayerTree) -> Vec<u8> {
    renderer
        .render_pixels_with_options(tree, RasterRenderOptions::default())
        .unwrap()
        .bytes
}

fn uncached(tree: &PageLayerTree) -> Vec<u8> {
    pixels(&SkiaLayerRenderer::new().with_cache_limits(0, 0), tree)
}

fn pictures(renderer: &SkiaLayerRenderer) -> NativeSkiaCacheUsage {
    renderer.cache_stats().pictures
}

#[test]
fn key_text_does_not_grow_with_picture_bytes() {
    let key_text = |header: &Header| {
        let tree = header.page(0);
        let before = thread_skia_key_text_bytes();
        pixels(&SkiaLayerRenderer::new(), &tree);
        thread_skia_key_text_bytes() - before
    };
    let header = Header::new();
    let plain = key_text(&header);
    assert!(plain > 0);

    // PNG 끝표시 뒤의 바이트는 그림을 바꾸지 않고 길이만 늘린다.
    let padding = [7; 4096];
    let mut background = header.clone();
    background.background.data.extend(padding);
    let mut logo = header.clone();
    logo.logo.data.as_mut().unwrap().extend(padding);
    let mut resolved = header.clone();
    resolved.resolved.data.extend(padding);
    for (name, padded) in [
        ("background", background),
        ("logo", logo),
        ("resolved", resolved),
    ] {
        assert_eq!(key_text(&padded), plain, "{name}");
    }
}

#[test]
fn same_header_hits_on_later_pages_and_any_changed_field_misses() {
    let renderer = SkiaLayerRenderer::new();
    let header = Header::new();
    let first = header.page(0x0000ff);
    let first_pixels = pixels(&renderer, &first);
    assert_eq!(first_pixels, uncached(&first));
    let first_misses = pictures(&renderer).misses;
    assert!(first_misses > 0);
    for (page, color) in [(1, 0x00ff00), (2, 0xff0000)] {
        let tree = header.page(color);
        let actual = pixels(&renderer, &tree);
        assert_eq!(actual, uncached(&tree), "page {page}");
        assert_ne!(actual, first_pixels, "page {page}");
        assert_eq!(pictures(&renderer).misses, first_misses, "page {page}");
        assert_eq!(pictures(&renderer).hits, first_misses * page, "page {page}");
    }

    // 둘째 값은 화면도 달라지는 변경인지를 뜻한다.
    let changes: [(&str, bool, fn(&mut Header)); 13] = [
        ("background byte", false, |h| h.background.data.push(0)),
        ("background color", true, |h| {
            h.background.data = png([1, 2, 3])
        }),
        ("background brightness", true, |h| {
            h.background.brightness = -40
        }),
        ("logo byte", false, |h| {
            h.logo.data.as_mut().unwrap().push(0)
        }),
        ("logo other byte", false, |h| {
            h.logo.data.as_mut().unwrap().push(1)
        }),
        ("logo missing", true, |h| h.logo.data = None),
        ("logo opacity", true, |h| h.logo.opacity = 0.5),
        ("logo brightness", true, |h| h.logo.brightness = 40),
        ("source byte", false, |h| {
            h.source.data.as_mut().unwrap().push(0)
        }),
        ("resolved byte", false, |h| h.resolved.data.push(0)),
        ("resolved effects", false, |h| {
            h.resolved.suppress_effects = true
        }),
        ("swapped pictures", true, |h| {
            std::mem::swap(h.logo.data.as_mut().unwrap(), &mut h.resolved.data)
        }),
        // 이어 붙인 바이트는 그대로이고 두 그림의 경계만 옮긴다.
        ("joined pictures", false, |h| {
            let source = std::mem::take(h.source.data.as_mut().unwrap());
            h.logo.data.as_mut().unwrap().extend(source)
        }),
    ];
    for (name, visible, change) in changes {
        let mut changed = header.clone();
        change(&mut changed);
        let tree = changed.page(0x0000ff);
        let before = pictures(&renderer);
        let actual = pixels(&renderer, &tree);
        let after = pictures(&renderer);
        assert_eq!(after.hits, before.hits, "{name}");
        assert_eq!(after.misses - before.misses, first_misses, "{name}");
        // 앞선 그림을 잘못 재사용하면 빈 렌더러의 결과와 달라진다.
        let cold = pixels(&SkiaLayerRenderer::new(), &tree);
        assert!(actual == cold, "{name}");
        assert_eq!(actual != first_pixels, visible, "{name}");
    }
}

/// 상한은 그림 바이트를 모두 적은 Debug 글의 길이로 잰다. 상한 바로 아래의 여유는
/// 배율·행렬 같은 재생 조건을 적는 자리다.
#[test]
fn oversized_header_is_replayed_without_a_key() {
    let text_bytes = |header: &Header| format!("{:?}", header.node()).len();
    let filled = |limit: usize| {
        let mut header = Header::new();
        let data = header.logo.data.as_mut().unwrap();
        // 한·두·세 자리 바이트를 고루 넣고 남은 자리는 `, 0`으로 채운다.
        while data.len() < MAX_KEY_TEXT_BYTES / 8 {
            data.extend(0..=u8::MAX);
        }
        let rest = limit - text_bytes(&header);
        let data = header.logo.data.as_mut().unwrap();
        data.resize(data.len() + rest / ", 0".len(), 0);
        header
    };
    let replay_conditions = 4096;
    let below = filled(MAX_KEY_TEXT_BYTES - replay_conditions);
    let above = filled(MAX_KEY_TEXT_BYTES + ", 0".len());
    assert!(text_bytes(&below) <= MAX_KEY_TEXT_BYTES - replay_conditions);
    assert!(text_bytes(&above) > MAX_KEY_TEXT_BYTES);
    for (header, cacheable) in [(below, true), (above, false)] {
        let renderer = SkiaLayerRenderer::new();
        let tree = header.page(0);
        let expected = uncached(&tree);
        assert_eq!(pixels(&renderer, &tree), expected);
        assert_eq!(pixels(&renderer, &tree), expected);
        let usage = pictures(&renderer);
        assert_eq!(usage.misses > 0, cacheable, "{usage:?}");
        assert_eq!(usage.hits, usage.misses);
    }
}
