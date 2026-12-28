//! 화면용 WMF·EMF 변환본 중 단일 PNG 포장만 풀어 CanvasKit에 넘긴다.
//! 벡터·외부 자원은 해석하지 않고, 원래 그림의 자르기와 색상 효과는 painter가 한 번 적용한다.

use super::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::image_header::{canvaskit_encoded_image_header, CanvasKitEncodedImageFormat};
use crate::renderer::render_tree::ImageNode;
use base64::Engine;
use resvg::{tiny_skia, usvg};

pub(super) fn prepare(image: &ImageNode, payload: &mut ResolvedImagePayload) {
    if payload.kind != ResolvedImageKind::FormatConverted
        || payload.mime != "image/svg+xml"
        || !image.data.as_deref().is_some_and(|data| {
            matches!(
                crate::renderer::image_resolver::detect_image_mime_type(data),
                "image/x-wmf" | "image/x-emf"
            )
        })
    {
        return;
    }
    if let Some(png) = single_bitmap(&payload.data) {
        payload.data = png;
        payload.mime = "image/png";
        // 원본 bin 키를 재조회하면 변환 전 SVG가 돌아오므로 화면용 바이트를 직접 보낸다.
        payload.kind = ResolvedImageKind::OutputDevice;
    }
}

fn single_bitmap(svg: &[u8]) -> Option<Vec<u8>> {
    if svg.len() > 24 * 1024 * 1024 || !svg.windows(6).any(|w| w == b"<image") {
        return None;
    }
    let source = std::str::from_utf8(svg).ok()?;
    let doc = roxmltree::Document::parse_with_options(
        source,
        roxmltree::ParsingOptions {
            nodes_limit: 12,
            ..Default::default()
        },
    )
    .ok()?;
    let root = doc.root_element();
    let mut nodes = root.descendants().filter(|n| n.is_element()).skip(1);
    let child = nodes.next()?;
    let grouped = child.has_tag_name("g");
    let bitmap = if grouped { nodes.next()? } else { child };
    if !root.has_tag_name("svg")
        || !bitmap.has_tag_name("image")
        || nodes.next().is_some()
        || bitmap.attribute("preserveAspectRatio") != Some("none")
        || !bitmap
            .attribute("href")?
            .starts_with("data:image/png;base64,")
    {
        return None;
    }
    // 두 변환기가 생성하는 도형 속성만 허용한다. clip, mask, 투명도 등은 버리지 않는다.
    for n in root.descendants().filter(|n| n.is_element()) {
        for a in n.attributes() {
            let allowed = match n.tag_name().name() {
                "svg" => matches!(a.name(), "width" | "height" | "viewBox"),
                "g" => a.name() == "transform",
                "image" => matches!(
                    a.name(),
                    "id" | "x" | "y" | "width" | "height" | "preserveAspectRatio" | "href"
                ),
                _ => false,
            };
            if !allowed || a.namespace().is_some() {
                return None;
            }
        }
    }
    let width = root.attribute("width")?;
    let height = root.attribute("height")?;
    let w = width.parse::<f32>().ok()?;
    let h = height.parse::<f32>().ok()?;
    if !(0.0..=8192.0).contains(&w)
        || !(0.0..=8192.0).contains(&h)
        || w < 1.0
        || h < 1.0
        || w.ceil() * h.ceil() > 16_777_216.0
        || root.attribute("viewBox")? != format!("0 0 {width} {height}")
    {
        return None;
    }
    let png = base64::engine::general_purpose::STANDARD
        .decode(
            bitmap
                .attribute("href")?
                .strip_prefix("data:image/png;base64,")?,
        )
        .ok()?;
    let header = canvaskit_encoded_image_header(&png)?;
    if header.format != CanvasKitEncodedImageFormat::Png || !header.is_within_decode_limits() {
        return None;
    }
    if !grouped
        && bitmap.attribute("x")? == "0"
        && bitmap.attribute("y")? == "0"
        && bitmap.attribute("width")? == width
        && bitmap.attribute("height")? == height
    {
        return Some(png);
    }

    // EMF의 변환 행렬과 뷰포트 경계가 그림 범위와 다를 때 원본 PNG만 꺼내면 잘린 부분이 살아난다.
    let mut options = usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    options.image_href_resolver.resolve_data = Box::new(move |mime, data, _| {
        (mime == "image/png" && *data == png).then_some(usvg::ImageKind::PNG(data))
    });
    let tree = usvg::Tree::from_str(source, &options).ok()?;
    if tree.root().children().is_empty() {
        return None;
    }
    let mut pixels = tiny_skia::Pixmap::new(w.ceil() as u32, h.ceil() as u32)?;
    let scale = tiny_skia::Transform::from_scale(w.ceil() / w, h.ceil() / h);
    resvg::render(&tree, scale, &mut pixels.as_mut());
    pixels.encode_png().ok()
}
