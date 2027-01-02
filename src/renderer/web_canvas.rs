//! Web Canvas 2D 렌더러 (WASM 전용)
//!
//! 브라우저의 Canvas 2D API를 사용하여 HWP 페이지를 렌더링한다.
//! web-sys를 통해 CanvasRenderingContext2d에 직접 그린다.

#[cfg(target_arch = "wasm32")]
mod char_overlap;
use super::contextual_text;
#[cfg(target_arch = "wasm32")]
mod cubic_reduction;
#[cfg(target_arch = "wasm32")]
mod glyph_outline;
#[cfg(target_arch = "wasm32")]
mod image_cache;
#[cfg(target_arch = "wasm32")]
mod image_coverage;
#[cfg(target_arch = "wasm32")]
mod image_reduction;
#[cfg(target_arch = "wasm32")]
mod metafile_print;
#[cfg(target_arch = "wasm32")]
mod outline_selection;
mod print_image_sampling;
#[cfg(target_arch = "wasm32")]
mod print_jpeg;
#[cfg(target_arch = "wasm32")]
mod rectangle_fill;
#[cfg(target_arch = "wasm32")]
mod text_geometry;

#[cfg(target_arch = "wasm32")]
use base64::Engine;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

use super::layer_renderer::{LayerRenderResult, LayerRenderer};
use super::partial_replay::{expanded_plain_text_replay_bounds, expanded_text_replay_bounds};
use super::pua_oldhangul::map_pua_old_hangul;
use super::render_tree::{
    BoundingBox, EllipseNode, EquationNode, FootnoteMarkerNode, FormObjectNode, ImageNode,
    LineNode, PageBackgroundNode, PageRenderTree, PathNode, PlaceholderNode, RawSvgNode,
    RectangleNode, RenderLayerInfo, RenderNode, RenderNodeType, ShapeTransform, TextRunNode,
    LEGACY_IMAGE_WATERMARK_OPACITY, REAL_PICTURE_WATERMARK_BRIGHTNESS,
    REAL_PICTURE_WATERMARK_CONTRAST, REAL_PICTURE_WATERMARK_FILL_OPACITY,
    REAL_PICTURE_WATERMARK_PAGE_OPACITY, REAL_PICTURE_WATERMARK_SATURATION,
};
use super::{
    boxed_pua_char_overlap_semantics, clamp_tab_leader_end_x, GradientFillInfo, LineStyle,
    PathCommand, PatternFillInfo, Renderer, ShapeStyle, StrokeDash, TextStyle,
};
use crate::error::HwpError;
use crate::model::style::ImageFillMode;
use crate::model::style::UnderlineType;
use crate::paint::replay_order::{layer_node_has_replay_plane, ReplayPlanes};
use crate::paint::{
    paint_op_replay_plane_with_layer, text_visual_replay_role, validate_text_variant_scope,
    GroupKind, LayerNode, LayerNodeKind, PageLayerTree, PaintOp, PaintReplayPlane,
    TextDecorationKind, TextVisualReplayRole,
};

struct ImageSmoothingScope {
    context: CanvasRenderingContext2d,
    previous: bool,
}

impl Drop for ImageSmoothingScope {
    fn drop(&mut self) {
        self.context.set_image_smoothing_enabled(self.previous);
    }
}

/// Returns a conservative replay envelope for text ops that may be culled.
/// `None` means fail closed: replay the op and let the Canvas clip decide.
fn partial_text_replay_bounds(op: &PaintOp) -> Option<BoundingBox> {
    match op {
        PaintOp::TextRun { bbox, run, .. } => expanded_text_replay_bounds(
            *bbox,
            &run.style,
            run.rotation,
            run.is_vertical,
            run.char_overlap.is_some(),
        ),
        PaintOp::FootnoteMarker { bbox, marker } => Some(expanded_plain_text_replay_bounds(
            *bbox,
            marker.base_font_size,
        )),
        _ => None,
    }
}

/// Hanyang-PUA 옛한글 코드포인트를 KS X 1026-1:2007 자모 시퀀스로 확장 (Task #528).
fn expand_pua_old_hangul_canvas(text: &str) -> String {
    if !text.chars().any(|ch| map_pua_old_hangul(ch).is_some()) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() * 2);
    for ch in text.chars() {
        if let Some(jamos) = map_pua_old_hangul(ch) {
            out.extend(jamos.iter().copied());
        } else {
            out.push(ch);
        }
    }
    out
}

use super::composer::{
    char_overlap_display_text, char_overlap_size_ratio, decode_pua_overlap_number,
    expand_pua_render_text_in_style, pua_overlap_number_border, CharOverlapInfo,
};
#[cfg(target_arch = "wasm32")]
use super::layout::split_into_clusters;

#[cfg(target_arch = "wasm32")]
mod faux_bold_outline;
#[cfg(target_arch = "wasm32")]
mod implicit_symbol;
#[cfg(target_arch = "wasm32")]
mod legacy_font_outline;
#[cfg(target_arch = "wasm32")]
mod middle_dot;
#[cfg(target_arch = "wasm32")]
mod pua_glyph;
mod text_italic;

// Decoded canvases and browser decodes have separate lifetimes. Keep the
// existing entry limit and allow one 32 MP RGBA source in each pool.
#[cfg(target_arch = "wasm32")]
const MAX_IMAGE_ENTRIES: usize = 200;
#[cfg(target_arch = "wasm32")]
const MAX_IMAGE_BYTES: usize = 4 * super::image_header::CANVASKIT_MAX_IMAGE_PIXELS as usize;

#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
struct BrowserImage {
    image: HtmlImageElement,
    url_length: usize,
    vector: bool,
    pending: bool,
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static IMAGE_CACHE: std::cell::RefCell<image_cache::ImageCache<BrowserImage>> =
        std::cell::RefCell::new(image_cache::ImageCache::new(MAX_IMAGE_ENTRIES, MAX_IMAGE_BYTES));
    static DECODED_CANVAS_CACHE: std::cell::RefCell<image_cache::ImageCache<Option<HtmlCanvasElement>>> =
        std::cell::RefCell::new(image_cache::ImageCache::new(MAX_IMAGE_ENTRIES, MAX_IMAGE_BYTES));
}

#[cfg(target_arch = "wasm32")]
fn scratch_canvas() -> Option<HtmlCanvasElement> {
    if let Some(window) = web_sys::window() {
        return window
            .document()?
            .create_element("canvas")
            .ok()?
            .dyn_into()
            .ok();
    }
    let canvas = web_sys::OffscreenCanvas::new(1, 1).ok()?;
    Some(shared_canvas_surface(&canvas).clone())
}

/// web-sys exposes separate Rust types for the same CanvasImageSource overloads.
/// The replay path uses only the shared width, height, getContext, drawImage and
/// createPattern operations. It never appends this worker surface to the DOM.
#[cfg(target_arch = "wasm32")]
pub(crate) fn shared_canvas_surface(canvas: &web_sys::OffscreenCanvas) -> &HtmlCanvasElement {
    canvas.unchecked_ref()
}

#[cfg(target_arch = "wasm32")]
fn drawing_context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, JsValue> {
    let context = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("Canvas2D is unavailable"))?;
    if context.is_instance_of::<web_sys::OffscreenCanvasRenderingContext2d>() {
        // Both WebIDL interfaces implement the Canvas2D state and drawing mixins.
        return Ok(context.unchecked_into());
    }
    context.dyn_into().map_err(JsValue::from)
}

#[cfg(target_arch = "wasm32")]
fn decode_image_to_canvas(data: &[u8]) -> Option<HtmlCanvasElement> {
    // 레이어 트리의 회색 JPEG 판정이 같은 바이트를 막 디코드했으면 그 픽셀을 쓴다.
    let rgba = match super::image_resolver::take_decoded(data) {
        Some(rgba) => rgba,
        None => image::load_from_memory(data).ok()?.to_rgba8(),
    };
    let (iw, ih) = (rgba.width(), rgba.height());
    if iw == 0 || ih == 0 {
        return None;
    }

    let buf = rgba.into_raw();
    let image_data =
        web_sys::ImageData::new_with_u8_clamped_array_and_sh(wasm_bindgen::Clamped(&buf), iw, ih)
            .ok()?;

    let canvas = scratch_canvas()?;
    canvas.set_width(iw);
    canvas.set_height(ih);

    let ctx = drawing_context(&canvas).ok()?;
    ctx.put_image_data(&image_data, 0.0, 0.0).ok()?;
    Some(canvas)
}

#[cfg(target_arch = "wasm32")]
fn browser_image_source(data: &[u8]) -> (std::borrow::Cow<'_, [u8]>, &'static str) {
    let mime_type = detect_image_mime_type(data);

    // WMF → SVG 변환 (브라우저는 WMF를 렌더링할 수 없으므로 SVG로 변환)
    // PCX/TIFF → PNG 변환 (브라우저는 native decoder를 안정적으로 제공하지 않음)
    let (render_data, render_mime): (std::borrow::Cow<[u8]>, &str) = if mime_type == "image/x-wmf" {
        match crate::renderer::svg::convert_wmf_to_svg(data) {
            Some(svg_bytes) => (std::borrow::Cow::Owned(svg_bytes), "image/svg+xml"),
            None => (std::borrow::Cow::Borrowed(data), mime_type),
        }
    } else if mime_type == "image/x-emf" {
        match crate::emf::convert_to_standalone_svg(data) {
            Some(svg_bytes) => (std::borrow::Cow::Owned(svg_bytes), "image/svg+xml"),
            None => (std::borrow::Cow::Borrowed(data), mime_type),
        }
    } else if mime_type == "image/x-pcx" {
        match crate::renderer::image_resolver::pcx_bytes_to_png_bytes(data) {
            Some(png_bytes) => (std::borrow::Cow::Owned(png_bytes), "image/png"),
            None => (std::borrow::Cow::Borrowed(data), mime_type),
        }
    } else if mime_type == "image/tiff" {
        match crate::renderer::image_resolver::tiff_bytes_to_png_bytes(data) {
            Some(png_bytes) => (std::borrow::Cow::Owned(png_bytes), "image/png"),
            None => (std::borrow::Cow::Borrowed(data), mime_type),
        }
    } else if mime_type == "application/postscript" {
        match crate::renderer::image_resolver::eps_renderable_bytes(data) {
            Some((mime, bytes)) => (std::borrow::Cow::Owned(bytes), mime),
            None => (std::borrow::Cow::Borrowed(data), mime_type),
        }
    } else {
        (std::borrow::Cow::Borrowed(data), mime_type)
    };
    if render_mime == "image/svg+xml" {
        if let std::borrow::Cow::Owned(named) =
            crate::renderer::svg_fragment::with_installed_font_aliases(&render_data)
        {
            return (std::borrow::Cow::Owned(named), render_mime);
        }
    }
    (render_data, render_mime)
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static VIEWPORT_IMAGES: std::cell::RefCell<std::collections::HashMap<u64, HtmlCanvasElement>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn supply_viewport_image(
    key: &str,
    surface: Option<web_sys::OffscreenCanvas>,
) -> Result<(), JsValue> {
    let key = u64::from_str_radix(key, 16)
        .map_err(|_| JsValue::from_str("Invalid viewport image key"))?;
    VIEWPORT_IMAGES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(surface) = surface {
            cache.insert(key, shared_canvas_surface(&surface).clone());
        } else {
            cache.remove(&key);
        }
    });
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn cached_decoded_image_canvas(data: &[u8], key: image_cache::Key) -> Option<HtmlCanvasElement> {
    if let Some(slot) = DECODED_CANVAS_CACHE.with(|cache| cache.borrow_mut().get(key)) {
        return slot;
    }
    let print_transfer = super::image_resolver::png_sampling::print_jpeg_transfer(data);
    let canvas = if print_transfer && web_sys::window().is_some() {
        print_jpeg::decode(data, key)
    } else {
        decode_image_to_canvas(data)
    };
    // Failed synchronous decode still allows the browser fallback. A print
    // JPEG may only be waiting for HTML decode and must be retried instead.
    let bytes = match &canvas {
        Some(canvas) => image_cache::rgba_bytes(canvas.width(), canvas.height()),
        None if print_transfer => None,
        None => Some(0),
    };
    if let Some(bytes) = bytes {
        DECODED_CANVAS_CACHE.with(|cache| cache.borrow_mut().insert(key, canvas.clone(), bytes));
    }
    canvas
}

#[cfg(target_arch = "wasm32")]
fn cached_image_canvas(data: &[u8]) -> Option<HtmlCanvasElement> {
    cached_decoded_image_canvas(data, image_cache::Source::new(data).key())
}

#[cfg(target_arch = "wasm32")]
fn browser_image(data: &[u8], key: image_cache::Key) -> Option<HtmlImageElement> {
    let cached = IMAGE_CACHE.with(|cache| cache.borrow_mut().get(key));
    if let Some(mut slot) = cached {
        if !slot.pending || !slot.image.complete() {
            return Some(slot.image);
        }
        let (width, height) = (slot.image.natural_width(), slot.image.natural_height());
        if width != 0 && height != 0 {
            // Charge raster pixels on the first completed draw. Even
            // if it cannot stay cached, this draw still owns a usable handle.
            slot.pending = false;
            let bytes = image_cache::browser_bytes(
                slot.url_length,
                (!slot.vector).then_some((width, height)),
                false,
                MAX_IMAGE_BYTES,
            );
            let image = slot.image.clone();
            IMAGE_CACHE.with(|cache| cache.borrow_mut().insert(key, slot, bytes));
            return Some(image);
        }
        // Complete with zero dimensions means failure, not an ongoing load.
        IMAGE_CACHE.with(|cache| cache.borrow_mut().remove(key));
    }
    let (render_data, mime) = browser_image_source(data);
    let upright = crate::renderer::image_resolver::upright_jpeg(&render_data);
    let bytes = upright.as_deref().unwrap_or(&render_data);
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let url = format!("data:{mime};base64,{encoded}");
    let image = HtmlImageElement::new().ok()?;
    image.set_src(&url);
    let pending = !image.complete();
    // SVG intrinsic dimensions describe a viewport, not an allocated
    // RGBA bitmap. The browser samples the vector at the draw destination.
    let vector = mime == "image/svg+xml";
    let dimensions = (!pending && !vector).then(|| (image.natural_width(), image.natural_height()));
    let charge = image_cache::browser_bytes(url.len(), dimensions, pending, MAX_IMAGE_BYTES);
    let slot = BrowserImage {
        image: image.clone(),
        url_length: url.len(),
        vector,
        pending,
    };
    IMAGE_CACHE.with(|cache| {
        if pending {
            cache.borrow_mut().insert_pending(key, slot, charge);
        } else {
            cache.borrow_mut().insert(key, slot, charge);
        }
    });
    Some(image)
}

/// 빠른 해시 (FNV-1a 64비트)
#[cfg(target_arch = "wasm32")]
fn hash_bytes(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// 이미지 MIME 타입 감지
#[cfg(target_arch = "wasm32")]
fn detect_image_mime_type(data: &[u8]) -> &'static str {
    if data.len() >= 8 && &data[0..8] == b"\x89PNG\r\n\x1a\n" {
        "image/png"
    } else if data.len() >= 2 && data[0] == 0xFF && data[1] == 0xD8 {
        "image/jpeg"
    } else if data.len() >= 6 && (&data[0..6] == b"GIF87a" || &data[0..6] == b"GIF89a") {
        "image/gif"
    } else if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        "image/webp"
    } else if data.len() >= 4 && &data[0..4] == b"\x00\x00\x01\x00" {
        "image/x-icon"
    } else if data.len() >= 2 && &data[0..2] == b"BM" {
        "image/bmp"
    } else if data.len() >= 4
        && (data.starts_with(&[0x49, 0x49, 0x2A, 0x00])
            || data.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]))
    {
        "image/tiff"
    } else if data.len() >= 4
        && (data.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A])
            || data.starts_with(&[0x01, 0x00, 0x09, 0x00]))
    {
        "image/x-wmf"
    } else if data.len() >= 44
        && data.starts_with(&[0x01, 0x00, 0x00, 0x00])
        && &data[40..44] == b" EMF"
    {
        // EMF: EMR_HEADER(Type=1) + offset 40 의 " EMF" 시그니처 (MS-EMF 2.3.4.2)
        "image/x-emf"
    } else if data.len() >= 4
        && (data.starts_with(&[0x49, 0x49, 0x2A, 0x00])
            || data.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]))
    {
        // TIFF: II*\0(LE)·MM\0*(BE). 브라우저 native 미지원 → PNG 변환 필요 (#4064)
        "image/tiff"
    } else if data.len() >= 3
        && data[0] == 0x0A
        && matches!(data[1], 0 | 2 | 3 | 4 | 5)
        && data[2] == 0x01
    {
        // PCX: 0A + 버전바이트(0·2·3·4·5) + 인코딩 01 (Task #514, v2.8 은 #4065)
        // 브라우저 native 미지원 → emit 시 PNG 변환 필요 (svg::pcx_bytes_to_png_bytes)
        "image/x-pcx"
    } else if data.starts_with(b"%!PS") || data.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]) {
        // PostScript: 텍스트 EPS 와 DOS EPS 바이너리 — 후자는 내장 프리뷰 변환 가능 (#4062)
        "application/postscript"
    } else if super::svg_fragment::is_svg_prefix(data) {
        // Task #275: RawSvg 래퍼 경로 — <svg 또는 <?xml + <svg
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
}

/// 그림 효과 / 밝기 / 대비를 CSS filter 문자열로 합성한다 (Task #516).
///
/// CSS filter ↔ SVG feComponentTransfer 매핑은 미세 차이 가능 (Stage 5 시각 판정 게이트).
/// 한컴 워터마크가 Rust 쪽에서 선보정되지 않은 경우에도 본 함수로 폴백 적용한다.
#[cfg(target_arch = "wasm32")]
fn compose_image_filter(
    effect: crate::model::image::ImageEffect,
    brightness: i8,
    contrast: i8,
) -> Option<String> {
    use crate::model::image::ImageEffect;
    let mut parts: Vec<String> = Vec::new();
    match effect {
        ImageEffect::GrayScale | ImageEffect::Pattern8x8 => {
            parts.push("grayscale(100%)".to_string());
        }
        ImageEffect::BlackWhite => {
            // 회색조 → 고대비로 흑백 모방. CLI SVG 의 feComponentTransfer discrete 와
            // 시각적 근접 (정확한 등가는 아님, Stage 5 시각 판정으로 점검).
            parts.push("grayscale(100%)".to_string());
            parts.push("contrast(1000%)".to_string());
        }
        ImageEffect::RealPic => {}
    }
    if brightness != 0 {
        let css_b = (100.0 + brightness as f64) / 100.0;
        parts.push(format!("brightness({:.4})", css_b));
    }
    if contrast != 0 {
        let css_c = (100.0 + contrast as f64) / 100.0;
        parts.push(format!("contrast({:.4})", css_c));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

#[cfg(target_arch = "wasm32")]
fn real_picture_watermark_tone_filter() -> String {
    format!(
        "saturate({:.6}%) contrast({:.6}%) brightness({:.6}%)",
        REAL_PICTURE_WATERMARK_SATURATION * 100.0,
        REAL_PICTURE_WATERMARK_CONTRAST * 100.0,
        REAL_PICTURE_WATERMARK_BRIGHTNESS * 100.0
    )
}

/// 이미지 데이터에서 픽셀 크기(width, height)를 파싱한다.
fn parse_image_dimensions_canvas(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 {
        return None;
    }

    // PNG
    if data.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        return Some((w, h));
    }

    // JPEG
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        let mut i = 2;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            if (marker >= 0xC0 && marker <= 0xCF)
                && marker != 0xC4
                && marker != 0xC8
                && marker != 0xCC
            {
                let h = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
                let w = u16::from_be_bytes([data[i + 7], data[i + 8]]) as u32;
                if w > 0 && h > 0 {
                    return Some((w, h));
                }
            }
            let seg_len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            i += 2 + seg_len;
        }
        return None;
    }

    // GIF
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        let w = u16::from_le_bytes([data[6], data[7]]) as u32;
        let h = u16::from_le_bytes([data[8], data[9]]) as u32;
        return Some((w, h));
    }

    // BMP
    if data.starts_with(&[0x42, 0x4D]) && data.len() >= 26 {
        let w = u32::from_le_bytes([data[18], data[19], data[20], data[21]]);
        let h = i32::from_le_bytes([data[22], data[23], data[24], data[25]]);
        return Some((w, h.unsigned_abs()));
    }

    // 변환된 WMF의 SVG도 명시된 원본 픽셀 좌표로 crop한다.
    // 크기를 추측해 natural size와 viewBox를 혼용하지 않는다.
    super::svg_fragment::svg_intrinsic_pixel_dimensions(data)
}

/// Web Canvas 2D 렌더러
///
/// 다층 레이어 렌더링 필터 (Task #516, Stage 5.2 옵션 A).
///
/// 페이지를 다중 layer 로 분리할 때 어떤 replay plane 을 렌더링할지 결정.
/// `All` 은 기존 단일 평면 동작이다. `FlowOnly` 는 본문 layer 용
/// (BehindText/InFrontOfText 제외). `WrapOnly` 는 overlay layer 용 (해당 plane 만).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerFilter {
    /// 모든 PaintOp (기본 — 기존 동작 보존)
    All,
    /// Page background layer
    BackgroundOnly,
    /// 본문 layer — BehindText / InFrontOfText plane 제외
    FlowOnly,
    /// 본문 동적 layer — flow plane 중 Image/RawSvg 를 제외
    FlowDynamic,
    /// 본문 정적 layer — page background + flow plane Image/RawSvg 만
    FlowStatic,
    /// Overlay layer — 특정 wrap plane 만 (BehindText 또는 InFrontOfText)
    WrapOnly(crate::model::shape::TextWrap),
}

impl Default for LayerFilter {
    fn default() -> Self {
        LayerFilter::All
    }
}

#[cfg(target_arch = "wasm32")]
fn replay_plane_for_wrap(target: crate::model::shape::TextWrap) -> PaintReplayPlane {
    use crate::model::shape::TextWrap;
    match target {
        TextWrap::BehindText => PaintReplayPlane::BehindText,
        TextWrap::InFrontOfText => PaintReplayPlane::InFrontOfText,
        _ => PaintReplayPlane::Flow,
    }
}

/// web-sys의 CanvasRenderingContext2d를 사용하여 실제 브라우저 Canvas에 렌더링한다.
/// WASM 환경에서만 컴파일된다.
#[cfg(target_arch = "wasm32")]
pub struct WebCanvasRenderer {
    /// Canvas 2D 컨텍스트
    ctx: CanvasRenderingContext2d,
    /// 페이지 폭 (px)
    width: f64,
    /// 페이지 높이 (px)
    height: f64,
    /// 문단부호(¶) 표시 여부
    pub show_paragraph_marks: bool,
    /// 조판부호 표시 여부
    pub show_control_codes: bool,
    /// 바탕쪽을 흐리게 그릴지(편집 화면)
    pub dim_master_pages: bool,
    /// 줌 스케일 (1.0 = 100%)
    scale: f64,
    /// 다층 레이어 필터 (Task #516, 기본 All 은 기존 동작 보존)
    pub layer_filter: LayerFilter,
    /// BehindText plane 을 별도 canvas layer 로 합성할 때 flow Canvas 의 페이지 배경을
    /// 투명하게 둘지 여부.
    transparent_page_background: bool,
    /// `LayerFilter::All` renders the layer tree in logical replay-plane order,
    /// independent of raw tree child order.
    active_replay_plane: Option<PaintReplayPlane>,
    /// Whether structural layer clips selected by the producer are active.
    layer_clip_enabled: bool,
    /// [#3137 Stage 4] 기존 Canvas의 좁은 영역만 다시 그릴 때 사용하는 page-space clip.
    ///
    /// full render는 `None`을 유지한다. partial render는 canvas 크기를 바꾸지 않고
    /// 이 영역만 clear/replay한다. text op는 layout bbox를 그대로 사용하지 않고
    /// 보수적인 ink envelope와 겹치지 않을 때만 Canvas 호출 전에 건너뛴다.
    partial_clip: Option<BoundingBox>,
    partial_context_saved: bool,
    /// [#6028] soft-wrap 줄의 마지막 텍스트 run 이 가진 줄-말미 공백 수 —
    /// svg.rs 와 같은 계약(밑줄/취소선 길이에서 제외). 문단 마지막 줄·강제
    /// 줄바꿈 줄(서명란 밑줄 공백)은 대상 아님.
    soft_wrap_decoration_trim: Option<(u32, usize)>,
    active_decoration_trim: usize,
    suppress_text_glyphs: bool,
    metric_descriptor_mismatch: std::cell::Cell<bool>,
    legacy_font_outlines: Option<super::legacy_font_outline::HftOutlineFonts>,
    hft_outline_enabled: bool,
    print_text_geometry: bool,
    high_quality_images: bool,
    render_profile: crate::paint::RenderProfile,
    bitmap_paper_grid: Option<super::bitmap_raster::PrintPaperGrid>,
    print_area_sampling: bool,
    print_stroke_adjustment: bool,
    print_device_clip: bool,
    strict_glyph_outline_replay: bool,
    outline_replay: outline_selection::OutlineReplay,
    outline_replay_failed: bool,
    /// Encoded image resources needed to complete this worker paint.
    browser_images: std::collections::BTreeMap<u64, (&'static str, Vec<u8>, String)>,
}

#[cfg(target_arch = "wasm32")]
impl WebCanvasRenderer {
    /// Only a failed worker paint yields resources. Window painting still uses its image cache.
    pub(crate) fn take_browser_images(&mut self) -> Option<JsValue> {
        if self.browser_images.is_empty() {
            return None;
        }
        let images = js_sys::Array::new();
        for (key, (mime, bytes, placement)) in std::mem::take(&mut self.browser_images) {
            images.push(&js_sys::Array::of4(
                &format!("{key:016x}").into(),
                &mime.into(),
                &js_sys::Uint8Array::from(bytes.as_slice()),
                &placement.into(),
            ));
        }
        Some(images.into())
    }

    /// HtmlCanvasElement로부터 렌더러 생성
    pub fn new(canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let ctx = drawing_context(canvas)?;

        Ok(Self {
            ctx,
            width: canvas.width() as f64,
            height: canvas.height() as f64,
            show_paragraph_marks: false,
            show_control_codes: false,
            dim_master_pages: false,
            scale: 1.0,
            layer_filter: LayerFilter::All,
            transparent_page_background: false,
            active_replay_plane: None,
            layer_clip_enabled: true,
            partial_clip: None,
            partial_context_saved: false,
            soft_wrap_decoration_trim: None,
            active_decoration_trim: 0,
            suppress_text_glyphs: false,
            metric_descriptor_mismatch: std::cell::Cell::new(false),
            legacy_font_outlines: None,
            hft_outline_enabled: false,
            print_text_geometry: false,
            high_quality_images: false,
            render_profile: crate::paint::RenderProfile::Screen,
            bitmap_paper_grid: None,
            print_area_sampling: false,
            print_stroke_adjustment: false,
            print_device_clip: false,
            strict_glyph_outline_replay: false,
            outline_replay: outline_selection::OutlineReplay::default(),
            outline_replay_failed: false,
            browser_images: Default::default(),
        })
    }

    pub(crate) fn set_hft_outline_fonts(
        &mut self,
        fonts: &super::legacy_font_outline::HftOutlineFonts,
    ) {
        self.legacy_font_outlines = Some(fonts.clone());
    }

    /// 줌 스케일 설정 (1.0 = 100%, 2.0 = 200%)
    pub fn set_scale(&mut self, scale: f64) {
        self.scale = scale;
    }

    /// Enables proven outline alternatives for an explicit development preview.
    pub fn set_strict_glyph_outline_replay(&mut self, enabled: bool) {
        self.strict_glyph_outline_replay = enabled;
    }

    pub fn get_text_variant_selection_diagnostics(
        &self,
    ) -> &[super::layer_renderer::TextVariantSelectionReport] {
        &self.outline_replay.reports
    }

    pub fn text_variant_selection_diagnostics_dropped(&self) -> usize {
        self.outline_replay.reports_dropped
    }

    /// 다층 레이어 필터 설정 (Task #516, Stage 5.2)
    pub fn set_layer_filter(&mut self, filter: LayerFilter) {
        self.layer_filter = filter;
    }

    /// 기존 Canvas를 유지한 채 page-space의 좁은 영역만 다시 그린다.
    pub fn set_partial_clip(&mut self, clip: BoundingBox) {
        self.partial_clip = Some(clip);
    }

    /// PaintOp replay plane 이 현재 layer_filter 와 일치하는지 판정.
    ///
    /// - `LayerFilter::All`: 모든 op 렌더 (기본)
    /// - `LayerFilter::BackgroundOnly`: page background plane 만
    /// - `LayerFilter::FlowOnly`: BehindText / InFrontOfText plane 제외 (본문 layer)
    /// - `LayerFilter::FlowDynamic`: flow plane 중 Image/RawSvg 제외
    /// - `LayerFilter::FlowStatic`: page background + flow plane Image/RawSvg 만
    /// - `LayerFilter::WrapOnly(w)`: 해당 wrap plane 만 (overlay layer)
    fn should_render_op(&self, op: &PaintOp, layer: Option<RenderLayerInfo>) -> bool {
        use crate::model::shape::TextWrap;
        let replay_plane = paint_op_replay_plane_with_layer(op, layer);
        let is_flow_static = matches!(op, PaintOp::Image { .. } | PaintOp::RawSvg { .. });
        if let Some(active) = self.active_replay_plane {
            return replay_plane == active;
        }
        match self.layer_filter {
            LayerFilter::All => true,
            LayerFilter::BackgroundOnly => replay_plane == PaintReplayPlane::Background,
            LayerFilter::FlowOnly => !matches!(
                replay_plane,
                PaintReplayPlane::BehindText | PaintReplayPlane::InFrontOfText
            ),
            LayerFilter::FlowDynamic => replay_plane == PaintReplayPlane::Flow && !is_flow_static,
            LayerFilter::FlowStatic => {
                replay_plane == PaintReplayPlane::Background
                    || (replay_plane == PaintReplayPlane::Flow && is_flow_static)
            }
            LayerFilter::WrapOnly(TextWrap::BehindText) => {
                replay_plane == PaintReplayPlane::BehindText
            }
            LayerFilter::WrapOnly(TextWrap::InFrontOfText) => {
                replay_plane == PaintReplayPlane::InFrontOfText
            }
            LayerFilter::WrapOnly(target) => replay_plane == replay_plane_for_wrap(target),
        }
    }

    fn should_render_page_background(&self) -> bool {
        !self.transparent_page_background
    }

    /// 렌더 트리를 Canvas에 렌더링
    pub fn render_tree(&mut self, tree: &PageRenderTree) {
        self.render_profile = crate::paint::RenderProfile::Screen;
        text_geometry::configure(&self.ctx, false);
        self.print_stroke_adjustment = false;
        self.print_text_geometry = false;
        self.print_device_clip = false;
        self.render_node(&tree.root);
    }

    /// 레이어 트리를 Canvas에 렌더링
    pub fn render_layer_tree(&mut self, tree: &PageLayerTree) {
        self.outline_replay_failed = false;
        self.outline_replay = if self.strict_glyph_outline_replay {
            outline_selection::prepare_tree(tree, self.scale)
        } else {
            outline_selection::OutlineReplay::default()
        };
        self.print_stroke_adjustment = tree.profile == crate::paint::RenderProfile::Print;
        self.print_device_clip = tree.uses_raster_clip_coverage();
        self.high_quality_images = matches!(
            tree.profile,
            crate::paint::RenderProfile::Print | crate::paint::RenderProfile::HighQuality
        );
        self.render_profile = tree.profile;
        self.print_text_geometry = tree.preserves_raster_text_geometry();
        text_geometry::configure(&self.ctx, self.print_text_geometry);
        self.hft_outline_enabled = matches!(
            tree.profile,
            crate::paint::RenderProfile::Print | crate::paint::RenderProfile::HighQuality
        );
        self.show_paragraph_marks = tree.output_options.show_paragraph_marks;
        self.show_control_codes = tree.output_options.show_control_codes;
        self.layer_clip_enabled = tree.output_options.clip_enabled;
        self.transparent_page_background = match self.layer_filter {
            LayerFilter::All => false,
            LayerFilter::BackgroundOnly => false,
            LayerFilter::FlowDynamic => true,
            LayerFilter::FlowStatic => false,
            LayerFilter::FlowOnly => {
                layer_node_has_replay_plane(&tree.root, PaintReplayPlane::BehindText)
            }
            LayerFilter::WrapOnly(_) => true,
        };
        self.begin_page(tree.page_width, tree.page_height);
        // 새 화면 패치만 페이지 좌표가 보장된다. 인쇄용 클립은 장치 좌표로 보정한다.
        let page_patch = self.partial_clip.filter(|_| {
            tree.profile == crate::paint::RenderProfile::Screen && !self.print_device_clip
        });
        if self.layer_filter == LayerFilter::All {
            let prev = self.active_replay_plane;
            let planes = ReplayPlanes::for_tree(&tree.root);
            for replay_plane in PaintReplayPlane::ORDERED {
                if !planes.contains(replay_plane) {
                    continue;
                }
                self.active_replay_plane = Some(replay_plane);
                self.render_layer_node(&tree.root, None, page_patch);
            }
            self.active_replay_plane = prev;
        } else {
            self.render_layer_node(&tree.root, None, page_patch);
        }
        if self.partial_context_saved {
            self.ctx.restore();
            self.partial_context_saved = false;
        }
        self.transparent_page_background = false;
        self.outline_replay.release_prepared();
    }

    /// 개별 노드 렌더링
    fn render_node(&mut self, node: &RenderNode) {
        if let Some(paths) = &node.paint_clip {
            let mut source = node.clone();
            source.paint_clip = None;
            self.ctx.save();
            self.apply_source_clip(paths);
            self.render_node(&source);
            self.ctx.restore();
            return;
        }

        if !node.visible {
            return;
        }

        // [#6028] soft-wrap 줄-말미 공백 트림 대상 특정 (svg.rs 와 동일 규칙).
        if matches!(&node.node_type, RenderNodeType::TextLine(_)) {
            self.soft_wrap_decoration_trim = node
                .children
                .iter()
                .rev()
                .find_map(|child| {
                    if let RenderNodeType::TextRun(run) = &child.node_type {
                        if run.text.chars().any(|ch| ch != ' ') {
                            if run.is_para_end || run.is_line_break_end {
                                return Some(None);
                            }
                            let trailing =
                                run.text.chars().rev().take_while(|ch| *ch == ' ').count();
                            if trailing > 0 {
                                return Some(Some((child.id, trailing)));
                            }
                            return Some(None);
                        }
                    }
                    None
                })
                .flatten();
        }

        match &node.node_type {
            RenderNodeType::Page(page) => {
                self.begin_page(page.width, page.height);
            }
            RenderNodeType::PageBackground(bg) => {
                self.render_page_background(&node.bbox, bg);
            }
            RenderNodeType::TextRun(run) => {
                self.active_decoration_trim = match self.soft_wrap_decoration_trim {
                    Some((id, trim)) if id == node.id => trim,
                    _ => 0,
                };
                self.render_text_run(&node.bbox, run);
                self.active_decoration_trim = 0;
            }
            RenderNodeType::Rectangle(rect) => {
                self.render_rectangle(&node.bbox, rect, false);
            }
            RenderNodeType::Line(line) => {
                self.render_line(&node.bbox, line, false);
            }
            RenderNodeType::Ellipse(ellipse) => {
                self.render_ellipse(&node.bbox, ellipse, false);
            }
            RenderNodeType::Image(img) => {
                self.render_image(&node.bbox, img, false);
            }
            RenderNodeType::Path(path) => {
                self.render_path(&node.bbox, path, false);
            }
            RenderNodeType::Body {
                clip_rect: Some(cr),
            } => {
                self.ctx.save();
                self.ctx.begin_path();
                let clip = super::render_tree::body_clip_with_editor_marks(
                    *cr,
                    self.show_paragraph_marks || self.show_control_codes,
                );
                self.ctx.rect(clip.x, clip.y, clip.width, clip.height);
                self.ctx.clip();
            }
            RenderNodeType::TableCell(ref tc) if tc.clip => {
                self.ctx.save();
                self.ctx.begin_path();
                self.ctx
                    .rect(node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height);
                self.ctx.clip();
            }
            RenderNodeType::Equation(eq) => {
                self.render_equation(&node.bbox, eq);
            }
            RenderNodeType::FormObject(form) => {
                self.render_form_object(form, &node.bbox);
            }
            RenderNodeType::FootnoteMarker(marker) => {
                self.render_footnote_marker(&node.bbox, marker);
            }
            RenderNodeType::RawSvg(raw) => {
                self.render_raw_svg(&node.bbox, raw);
            }
            RenderNodeType::Placeholder(ph) => {
                self.render_placeholder(&node.bbox, ph);
            }
            _ => {
                // 구조 노드(Header, Footer, Column 등)는 자식만 렌더링
            }
        }

        // 레이어·SVG·Native와 같은 단의 앵커 paint 순서를 소비한다.
        // 문서 순서대로만 그리면 겹친 채우기의 경계가 OS별 AA에서 달라진다.
        for child in super::paint_order::children(node) {
            self.render_node(child);
        }

        // 도형 변환 상태 복원
        self.close_shape_transform_for_node(&node.node_type);

        // 조판부호 개체 마커 (붉은색 대괄호)
        if self.show_control_codes {
            let label = node.control_code_label();
            if let Some(label) = label {
                let fs = 10.0;
                self.ctx.set_fill_style_str("#CC3333");
                self.ctx.set_font(&format!("{:.3}px sans-serif", fs));
                let _ = self.ctx.fill_text(label, node.bbox.x, node.bbox.y + fs);
            }
        }

        // 셀 클리핑 상태 복원
        if matches!(&node.node_type, RenderNodeType::TableCell(tc) if tc.clip) {
            self.ctx.restore();
        }

        // Body 클리핑 상태 복원 + 오버플로우 컨트롤 재렌더링
        if matches!(node.node_type, RenderNodeType::Body { clip_rect: Some(_) }) {
            self.ctx.restore();
            // 편집 모드: 여백을 벗어난 도형/이미지/표를 재렌더링 (좌우 넘침 허용)
            if let RenderNodeType::Body {
                clip_rect: Some(ref cr),
            } = node.node_type
            {
                self.render_overflow_controls(node, cr);
            }
        }
    }

    fn render_layer_text_visual(
        &mut self,
        bbox: &BoundingBox,
        run: &TextRunNode,
        role: TextVisualReplayRole,
        decoration_trim: usize,
    ) {
        if role == TextVisualReplayRole::SuppressedFallback {
            return;
        }
        let rotation = run.rotation;
        let mut projected = run.clone();
        projected.char_overlap = None;
        projected.style.tab_leaders.clear();
        projected.style.underline = UnderlineType::None;
        projected.style.strikethrough = false;
        projected.style.emphasis_dot = 0;
        let (suppress_glyphs, render_marks, rotate_explicit) = match role {
            TextVisualReplayRole::BaseText => (false, false, false),
            TextVisualReplayRole::CharOverlap => {
                projected.char_overlap = run.char_overlap.clone();
                (false, false, true)
            }
            TextVisualReplayRole::ControlMark => (true, true, true),
            TextVisualReplayRole::TabLeader => {
                projected
                    .style
                    .tab_leaders
                    .clone_from(&run.style.tab_leaders);
                (true, false, true)
            }
            TextVisualReplayRole::Decoration(kind) => {
                match kind {
                    TextDecorationKind::Underline => {
                        projected.style.underline = run.style.underline
                    }
                    TextDecorationKind::Strikethrough => {
                        projected.style.strikethrough = run.style.strikethrough;
                    }
                    TextDecorationKind::EmphasisDot => {
                        projected.style.emphasis_dot = run.style.emphasis_dot;
                    }
                }
                (true, false, true)
            }
            TextVisualReplayRole::SuppressedFallback | TextVisualReplayRole::Other => return,
        };
        if rotate_explicit {
            projected.rotation = 0.0;
            projected.style.shadow_type = 0;
            projected.style.shade_color = crate::model::color::NONE;
        }

        let previous_marks = (self.show_paragraph_marks, self.show_control_codes);
        if !render_marks {
            self.show_paragraph_marks = false;
            self.show_control_codes = false;
        }
        let previous_suppression = self.suppress_text_glyphs;
        self.suppress_text_glyphs = suppress_glyphs;
        let previous_trim = self.active_decoration_trim;
        self.active_decoration_trim = if matches!(role, TextVisualReplayRole::Decoration(_)) {
            decoration_trim
        } else {
            0
        };

        if rotate_explicit && rotation != 0.0 {
            let cx = bbox.x + bbox.width / 2.0;
            let cy = bbox.y + bbox.height / 2.0;
            self.ctx.save();
            let _ = self.ctx.translate(cx, cy);
            let _ = self.ctx.rotate(rotation * std::f64::consts::PI / 180.0);
            let _ = self.ctx.translate(-cx, -cy);
            self.render_text_run(bbox, &projected);
            self.ctx.restore();
        } else {
            self.render_text_run(bbox, &projected);
        }

        self.active_decoration_trim = previous_trim;
        self.suppress_text_glyphs = previous_suppression;
        self.show_paragraph_marks = previous_marks.0;
        self.show_control_codes = previous_marks.1;
    }

    fn render_paint_op(&mut self, op: &PaintOp) {
        assert!(
            op.glyph_paint_transform_is_valid(),
            "invalid glyph paint transform"
        );
        if let Some(t) = op.glyph_paint_transform() {
            self.ctx.save();
            let _ = self.ctx.transform(t.a, t.b, t.c, t.d, t.e, t.f);
            self.render_paint_op_untransformed(op);
            self.ctx.restore();
        } else {
            self.render_paint_op_untransformed(op);
        }
    }

    fn render_paint_op_untransformed(&mut self, op: &PaintOp) {
        match op {
            PaintOp::PageBackground { .. } if !self.should_render_page_background() => {}
            PaintOp::PageBackground { bbox, background } => {
                self.render_page_background(bbox, background);
            }
            PaintOp::TextRun { bbox, run, .. }
            | PaintOp::CharOverlap { bbox, run, .. }
            | PaintOp::TextControlMark { bbox, run, .. }
            | PaintOp::TabLeader { bbox, run, .. }
            | PaintOp::TextDecoration { bbox, run, .. } => {
                let decoration_replay = op.decoration_replay();
                let (bbox, run) = decoration_replay
                    .as_ref()
                    .map(|(bbox, run)| (bbox, run.as_ref()))
                    .unwrap_or((bbox, run.as_ref()));
                self.render_layer_text_visual(
                    bbox,
                    run,
                    text_visual_replay_role(op),
                    match op {
                        PaintOp::TextDecoration {
                            trim_trailing_spaces,
                            ..
                        } => *trim_trailing_spaces,
                        _ => 0,
                    },
                );
            }
            PaintOp::FootnoteMarker { bbox, marker } => {
                self.render_footnote_marker(bbox, marker);
            }
            PaintOp::Line { bbox, line } => {
                self.render_line(bbox, line, true);
            }
            PaintOp::Rectangle { bbox, rect } => {
                self.render_rectangle(bbox, rect, true);
            }
            PaintOp::Ellipse { bbox, ellipse } => {
                self.render_ellipse(bbox, ellipse, true);
            }
            PaintOp::Path { bbox, path } => {
                self.render_path(bbox, path, true);
            }
            PaintOp::Image {
                bbox,
                image,
                resolved,
            } => {
                let fallback = resolved
                    .is_none()
                    .then(|| super::image_resolver::resolve_image_payload(image))
                    .flatten();
                let resolved = resolved.as_deref().or(fallback.as_ref());
                let prepared = super::image_resolver::image_for_resolved_window(image, resolved);
                let image = prepared.as_ref();
                let previous_print_area = self.print_area_sampling;
                self.print_area_sampling =
                    super::image_resolver::print_area_sampling(image, resolved);
                // 출력 색의 중복 처리를 막으려고 carrier 표식이 지워지기 전에
                // 원래 그림 계약과 실제 장치 행렬에서 목적 영역을 확정한다.
                let bbox =
                    image_coverage::bounds(&self.ctx, *bbox, image, self.print_stroke_adjustment);
                if let Some(resolved) = resolved {
                    let image = crate::renderer::image_resolver::image_node_with_resolved_payload(
                        image,
                        Some(resolved),
                    );
                    self.render_image(&bbox, &image, true);
                } else {
                    self.render_image(&bbox, image, true);
                }
                self.print_area_sampling = previous_print_area;
            }
            PaintOp::Equation { bbox, equation } => {
                self.render_equation(bbox, equation);
            }
            PaintOp::FormObject { bbox, form } => {
                self.render_form_object(form, bbox);
            }
            PaintOp::Placeholder { bbox, placeholder } => {
                self.render_placeholder(bbox, placeholder);
            }
            PaintOp::RawSvg { bbox, raw } => {
                self.render_raw_svg(bbox, raw);
            }
            PaintOp::ControlLabel { bbox, label } => {
                self.ctx.set_fill_style_str("#CC3333");
                self.ctx.set_font("10px sans-serif");
                let _ = self.ctx.fill_text(label, bbox.x, bbox.y + 10.0);
            }
            PaintOp::GlyphOutline { .. } => {
                if let Some(prepared) = self.outline_replay.prepared(op) {
                    self.outline_replay_failed |= prepared.draw(&self.ctx).is_err();
                }
            }
            PaintOp::GlyphRun { .. } => {}
        }
    }

    fn render_page_background(&mut self, bbox: &BoundingBox, bg: &PageBackgroundNode) {
        if let Some(color) = bg.background_color {
            self.ctx.set_fill_style_str(&color_to_css(color));
            self.ctx.fill_rect(bbox.x, bbox.y, bbox.width, bbox.height);
        }
        if let Some(grad) = &bg.gradient {
            if self.apply_gradient_fill(grad, bbox.x, bbox.y, bbox.width, bbox.height) {
                self.ctx.fill_rect(bbox.x, bbox.y, bbox.width, bbox.height);
            }
        }
        if let Some(img) = &bg.image {
            let preserve_color_watermark = img.is_real_picture_watermark_tone_preset();
            let mut baked_color_watermark = false;
            let render_data: std::borrow::Cow<[u8]> = if preserve_color_watermark {
                match crate::renderer::image_resolver::real_picture_watermark_bytes_to_hancom_tone_png_bytes(
                    &img.data,
                ) {
                    Some(png) => {
                        baked_color_watermark = true;
                        std::borrow::Cow::Owned(png)
                    }
                    None => std::borrow::Cow::Borrowed(&img.data[..]),
                }
            } else {
                std::borrow::Cow::Borrowed(&img.data[..])
            };
            let (brightness, contrast) = img.display_brightness_contrast();
            let adjusted = (!preserve_color_watermark)
                .then(|| {
                    crate::renderer::image_resolver::effect_baked_picture_bytes(
                        &render_data,
                        img.effect,
                        brightness,
                        contrast,
                    )
                })
                .flatten();
            let adjustments_baked = adjusted.is_some();
            let render_data = adjusted.map_or(render_data, std::borrow::Cow::Owned);
            let filter_str = if adjustments_baked {
                None
            } else if preserve_color_watermark {
                if baked_color_watermark {
                    None
                } else {
                    Some(real_picture_watermark_tone_filter())
                }
            } else {
                let (brightness, contrast) = img.display_brightness_contrast();
                compose_image_filter(img.effect, brightness, contrast)
            };
            if let Some(ref f) = filter_str {
                self.ctx.set_filter(f);
            }
            // 일반 RealPic 쪽 배경의 밝기·대비는 색조 조정일 뿐 opacity 표식이
            // 아니다. 다만 기존 비-RealPic 워터마크는 legacy opacity 계약을 유지한다.
            let needs_watermark_opacity = preserve_color_watermark
                || (!matches!(img.effect, crate::model::image::ImageEffect::RealPic)
                    && img.is_watermark_preset());
            if needs_watermark_opacity {
                let opacity = if preserve_color_watermark {
                    REAL_PICTURE_WATERMARK_PAGE_OPACITY
                } else {
                    LEGACY_IMAGE_WATERMARK_OPACITY
                };
                self.ctx.set_global_alpha(opacity);
            }
            self.draw_image_with_fill_mode(
                render_data.as_ref(),
                bbox,
                Some(if img.fill_mode == ImageFillMode::None {
                    ImageFillMode::FitToSize
                } else {
                    img.fill_mode
                }),
                None,
                None,
                None,
            );
            if needs_watermark_opacity {
                self.ctx.set_global_alpha(1.0);
            }
            if filter_str.is_some() {
                self.ctx.set_filter("none");
            }
        }
    }

    fn render_text_run(&mut self, bbox: &BoundingBox, run: &TextRunNode) {
        if self.render_composed_overlap(bbox, run) {
            return;
        }
        if let Some(ref overlap) = run.char_overlap {
            self.draw_char_overlap(
                &run.text,
                &run.style,
                overlap,
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
            );
        } else if run.rotation != 0.0 {
            let cx = bbox.x + bbox.width / 2.0;
            let cy = bbox.y + bbox.height / 2.0;
            let font_weight = if run.style.is_visually_bold() {
                "bold "
            } else {
                ""
            };
            let font_style_str = super::text_italic::css_prefix(run.style.italic);
            let font_size = run.style.effective_font_size();
            let font_family = super::canvas_text_font::family_chain(&run.style);
            let font = format!(
                "{}{}{:.3}px {}",
                font_style_str, font_weight, font_size, font_family
            );
            self.ctx.set_font(&font);
            self.ctx.set_fill_style_str(&color_to_css(run.style.color));
            self.ctx.save();
            let _ = self.ctx.translate(cx, cy);
            let _ = self.ctx.rotate(run.rotation * std::f64::consts::PI / 180.0);
            self.ctx.set_text_align("center");
            self.ctx.set_text_baseline("middle");
            let _ = self.ctx.fill_text(run.display_or_text(), 0.0, 0.0);
            self.ctx.restore();
        } else {
            self.draw_text_positioned(
                run.metric_or_display_text(),
                bbox.x,
                bbox.y + run.baseline,
                &run.style,
                run.validated_layout_positions_for(run.display_or_text()),
            );
        }
        if self.show_paragraph_marks || self.show_control_codes {
            let is_marker = !matches!(
                run.field_marker,
                crate::renderer::render_tree::FieldMarkerType::None
            );
            let font_size = run.style.effective_font_size();
            if !run.text.is_empty() && !is_marker {
                let char_positions = run.replay_positions_for(&run.text);
                let visual = super::text_direction::VisualTextPositions::for_style(
                    &run.text,
                    &char_positions,
                    &run.style,
                );
                let origin = |i: usize| {
                    visual
                        .as_ref()
                        .and_then(|p| p.span_origin(i, i + 1))
                        .unwrap_or(char_positions[i])
                };
                let mark_font_size = font_size * 0.5;
                self.ctx.set_fill_style_str("#0066FF");
                self.ctx
                    .set_font(&format!("{:.3}px sans-serif", mark_font_size));
                for (i, c) in run.text.chars().enumerate() {
                    if c == ' ' {
                        let cx = bbox.x + origin(i);
                        let next_x = if i + 1 < char_positions.len() {
                            cx + char_positions[i + 1] - char_positions[i]
                        } else {
                            bbox.x + bbox.width
                        };
                        let mid_x = (cx + next_x) / 2.0 - mark_font_size * 0.25;
                        let _ = self.ctx.fill_text("\u{2228}", mid_x, bbox.y + run.baseline);
                    } else if c == '\t' {
                        let cx = bbox.x + origin(i);
                        let _ = self.ctx.fill_text("\u{2192}", cx, bbox.y + run.baseline);
                    }
                }
            }
            if run.is_para_end || run.is_line_break_end {
                self.ctx.set_fill_style_str("#0066FF");
                self.ctx.set_font(&format!("{:.3}px sans-serif", font_size));
                if run.is_vertical {
                    let mark_x = bbox.x + (bbox.width - font_size * 0.5) / 2.0;
                    let mark_y = bbox.y + run.baseline + font_size;
                    let cx = mark_x + font_size * 0.25;
                    let cy = mark_y - font_size * 0.5;
                    self.ctx.save();
                    let _ = self.ctx.translate(cx, cy);
                    let _ = self.ctx.rotate(90.0 * std::f64::consts::PI / 180.0);
                    let _ = self.ctx.translate(-cx, -cy);
                    let mark = if run.is_line_break_end {
                        "\u{2193}"
                    } else {
                        "\u{21B5}"
                    };
                    let _ = self.ctx.fill_text(mark, mark_x, mark_y);
                    self.ctx.restore();
                } else {
                    let mark_x = if run.text.is_empty() {
                        bbox.x
                    } else {
                        bbox.x + bbox.width
                    };
                    let mark_y = bbox.y + run.baseline;
                    let mark = if run.is_line_break_end {
                        "\u{2193}"
                    } else {
                        "\u{21B5}"
                    };
                    let _ = self.ctx.fill_text(mark, mark_x, mark_y);
                }
            }
        }
    }

    fn render_rectangle(
        &mut self,
        bbox: &BoundingBox,
        rect: &RectangleNode,
        restore_transform: bool,
    ) {
        if self.print_stroke_adjustment
            && rect.picture_border
            && !rect.transform.has_transform()
            && rectangle_fill::paint_border_band(&self.ctx, *bbox, rect)
        {
            return;
        }
        self.open_shape_transform(&rect.transform, bbox);
        let previous_join = self.ctx.line_join();
        if rect.round_stroke_join {
            self.ctx.set_line_join("round");
        }
        let fill_bounds =
            rectangle_fill::bounds(&self.ctx, *bbox, rect, self.print_stroke_adjustment);
        let mut style = std::borrow::Cow::Borrowed(&rect.style);
        if self.print_stroke_adjustment {
            let minimum = self.ctx.get_transform().ok().and_then(|matrix| {
                super::raster_stroke::minimum_width([
                    matrix.a(),
                    matrix.b(),
                    matrix.c(),
                    matrix.d(),
                ])
            });
            if let Some(width) = rect
                .print_picture_pen
                .and_then(|pen| super::print_picture_pen::raster_width(pen, minimum))
            {
                style.to_mut().stroke_width = width;
            }
        }
        self.draw_rect_with_gradient(
            fill_bounds.x,
            fill_bounds.y,
            fill_bounds.width,
            fill_bounds.height,
            rect.corner_radius,
            &style,
            rect.gradient.as_deref(),
        );
        self.ctx.set_line_join(&previous_join);
        if restore_transform {
            self.close_shape_transform_if_needed(&rect.transform);
        }
    }

    fn render_line(&mut self, bbox: &BoundingBox, line: &LineNode, restore_transform: bool) {
        self.open_shape_transform(&line.transform, bbox);
        // PageRenderTree 직결 경로도 LayerBuilder와 같은 순서·coverage를 소비한다.
        // 이미 낮춘 PaintOp는 underpaint가 없으므로 한 번만 그린다.
        for stroke in line.paint_strokes() {
            let paint_width = stroke.style.dash.canvas_width(stroke.style.width);
            let (x1, y1, x2, y2, raster_width) = self
                .ctx
                .get_transform()
                .map(|transform| {
                    super::raster_stroke::raster_line_geometry(
                        &stroke,
                        [
                            transform.a(),
                            transform.b(),
                            transform.c(),
                            transform.d(),
                            transform.e(),
                            transform.f(),
                        ],
                        self.render_profile,
                        paint_width,
                    )
                })
                .unwrap_or((stroke.x1, stroke.y1, stroke.x2, stroke.y2, paint_width));
            self.draw_line_with_resolved_width(x1, y1, x2, y2, &stroke.style, raster_width);
        }
        if restore_transform {
            self.close_shape_transform_if_needed(&line.transform);
        }
    }

    fn draw_line_with_resolved_width(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        style: &LineStyle,
        width: f64,
    ) {
        if style.alpha != 0 {
            self.ctx.save();
            self.ctx
                .set_global_alpha(self.ctx.global_alpha() * super::alpha_to_opacity(style.alpha));
        }
        let color = color_to_css(style.color);
        let (lx1, ly1, lx2, ly2) = (x1, y1, x2, y2);
        let dx = x2 - x1;
        let dy = y2 - y1;
        let line_len = dx.hypot(dy);

        // 그림자
        if let Some(ref shadow) = style.shadow {
            let opacity = if shadow.alpha > 0 {
                1.0 - (shadow.alpha as f64 / 255.0)
            } else {
                1.0
            };
            let r = shadow.color & 0xFF;
            let g = (shadow.color >> 8) & 0xFF;
            let b = (shadow.color >> 16) & 0xFF;
            self.ctx
                .set_shadow_color(&format!("rgba({},{},{},{:.2})", r, g, b, opacity));
            self.ctx.set_shadow_offset_x(shadow.offset_x);
            self.ctx.set_shadow_offset_y(shadow.offset_y);
            self.ctx.set_shadow_blur(2.0);
        }

        self.ctx.set_stroke_style_str(&color);
        self.set_line_dash(&style.dash);
        if let Some(intervals) = &style.dash_pattern {
            let pattern = js_sys::Array::new();
            for value in intervals {
                pattern.push(&JsValue::from_f64(*value));
            }
            let _ = self.ctx.set_line_dash(&pattern);
        }

        // 이중선/삼중선: SVG draw_multi_line과 동일한 오프셋 비율 방식
        // (width_ratio, offset_ratio) — offset은 선 중심으로부터의 거리 비율
        match style.line_type {
            super::LineRenderType::Double
            | super::LineRenderType::ThickThinDouble
            | super::LineRenderType::ThinThickDouble
            | super::LineRenderType::ThinThickThinTriple => {
                let lines: Vec<(f64, f64)> = match style.line_type {
                    super::LineRenderType::Double => {
                        vec![(0.30, -0.35), (0.30, 0.35)]
                    }
                    super::LineRenderType::ThickThinDouble => {
                        // 굵은선(위)-얇은선(아래)
                        vec![(0.4, -0.30), (0.2, 0.40)]
                    }
                    super::LineRenderType::ThinThickDouble => {
                        // 얇은선(위)-굵은선(아래)
                        vec![(0.2, -0.40), (0.4, 0.30)]
                    }
                    super::LineRenderType::ThinThickThinTriple => {
                        vec![(0.15, -0.425), (0.30, 0.0), (0.15, 0.425)]
                    }
                    _ => vec![],
                };

                let (nx, ny) = if line_len > 0.0 {
                    (-dy / line_len, dx / line_len)
                } else {
                    (0.0, 1.0)
                };

                for (width_ratio, offset_ratio) in &lines {
                    let lw = (width * width_ratio).max(0.3);
                    let off = width * offset_ratio;
                    let ox = nx * off;
                    let oy = ny * off;
                    self.ctx.set_line_width(lw);
                    self.floor_line_width_to_device();
                    self.ctx.begin_path();
                    self.ctx.move_to(lx1 + ox, ly1 + oy);
                    self.ctx.line_to(lx2 + ox, ly2 + oy);
                    self.ctx.stroke();
                }
            }
            _ => {
                // Single line
                self.ctx.set_line_width(width);
                self.floor_line_width_to_device();
                self.ctx.begin_path();
                self.ctx.move_to(lx1, ly1);
                self.ctx.line_to(lx2, ly2);
                self.ctx.stroke();
            }
        }

        let _ = self.ctx.set_line_dash(&js_sys::Array::new());
        self.ctx.set_line_cap("butt");

        // 그림자 해제
        if style.shadow.is_some() {
            self.ctx.set_shadow_color("transparent");
            self.ctx.set_shadow_offset_x(0.0);
            self.ctx.set_shadow_offset_y(0.0);
            self.ctx.set_shadow_blur(0.0);
        }
        draw_arrow_heads(
            &self.ctx,
            &super::arrow::line_heads((x1, y1, x2, y2), style),
            &color,
            width,
            0,
        );
        if style.alpha != 0 {
            self.ctx.restore();
        }
    }

    fn render_ellipse(
        &mut self,
        bbox: &BoundingBox,
        ellipse: &EllipseNode,
        restore_transform: bool,
    ) {
        self.open_shape_transform(&ellipse.transform, bbox);
        let cx = bbox.x + bbox.width / 2.0;
        let cy = bbox.y + bbox.height / 2.0;
        self.draw_ellipse_with_gradient(
            cx,
            cy,
            bbox.width / 2.0,
            bbox.height / 2.0,
            &ellipse.style,
            ellipse.gradient.as_deref(),
        );
        if restore_transform {
            self.close_shape_transform_if_needed(&ellipse.transform);
        }
    }

    fn render_image(&mut self, bbox: &BoundingBox, img: &ImageNode, restore_transform: bool) {
        if let Some(path) = super::pdf_stroke::project(img, *bbox) {
            self.render_path(bbox, &path, restore_transform);
            return;
        }
        let previous = self.high_quality_images;
        self.high_quality_images &= !matches!(
            img.effect,
            crate::model::image::ImageEffect::BlackWhite
                | crate::model::image::ImageEffect::Pattern8x8
        );
        self.render_image_with_sampling(bbox, img, restore_transform);
        self.high_quality_images = previous;
    }

    fn render_image_with_sampling(
        &mut self,
        bbox: &BoundingBox,
        img: &ImageNode,
        restore_transform: bool,
    ) {
        // [#7193] 그림은 틀(bbox)에서 안쪽 여백을 뺀 자리에 그린다.
        let eff_bbox = img.transformed_paint_bbox(bbox);
        let source_clip = img.source_clip_path(bbox);
        if let Some(points) = source_clip {
            self.ctx.save();
            self.ctx.begin_path();
            self.ctx.move_to(points[0][0], points[0][1]);
            for point in &points[1..] {
                self.ctx.line_to(point[0], point[1]);
            }
            self.ctx.close_path();
            self.ctx.clip();
        }
        self.open_shape_transform(&img.transform, &eff_bbox);
        if img.data.is_none() && img.external_path.is_some() {
            self.ctx.set_fill_style_str("#f0f0f0");
            self.ctx
                .fill_rect(eff_bbox.x, eff_bbox.y, eff_bbox.width, eff_bbox.height);
            self.ctx.set_stroke_style_str("#999999");
            self.ctx
                .set_line_dash(&js_sys::Array::of2(&4f64.into(), &4f64.into()))
                .ok();
            self.ctx
                .stroke_rect(eff_bbox.x, eff_bbox.y, eff_bbox.width, eff_bbox.height);
            self.ctx.set_line_dash(&js_sys::Array::new()).ok();
            if let Some(ref path) = img.external_path {
                self.ctx.set_fill_style_str("#666666");
                self.ctx.set_font("10px sans-serif");
                self.ctx.set_text_align("center");
                let cx = eff_bbox.x + eff_bbox.width / 2.0;
                let cy = eff_bbox.y + eff_bbox.height / 2.0;
                let label = format!(
                    "[외부: {}]",
                    crate::model::image::external_picture_basename(path)
                );
                let _ = self.ctx.fill_text(&label, cx, cy);
                self.ctx.set_text_align("start");
            }
        }
        // 빈 payload는 원본 그림 칸만 보존하며 decode할 이미지 자원이 아니다.
        // 비어 있지 않은 손상 데이터는 기존 decode/오류 경로를 그대로 거친다.
        if let Some(data) = img.data.as_ref().filter(|data| !data.is_empty()) {
            let direct_tone = img.uses_direct_png_tone();
            let preserve_color_watermark =
                !direct_tone && img.is_real_picture_watermark_tone_preset();
            let is_watermark_image =
                !direct_tone && crate::renderer::image_resolver::is_watermark_image(img);
            let mut baked_watermark = false;
            let render_data: std::borrow::Cow<[u8]> = if preserve_color_watermark {
                match crate::renderer::image_resolver::real_picture_watermark_fill_bytes_to_hancom_tone_png_bytes(
                    data,
                ) {
                    Some(png) => {
                        baked_watermark = true;
                        std::borrow::Cow::Owned(png)
                    }
                    None => std::borrow::Cow::Borrowed(&data[..]),
                }
            } else if is_watermark_image
                && crate::renderer::image_resolver::detect_image_mime_type(data) == "image/jpeg"
            {
                match crate::renderer::image_resolver::watermark_jpeg_bytes_to_hancom_baked_png_bytes(
                    data,
                ) {
                    Some(png) => {
                        baked_watermark = true;
                        std::borrow::Cow::Owned(png)
                    }
                    None => std::borrow::Cow::Borrowed(&data[..]),
                }
            } else {
                std::borrow::Cow::Borrowed(&data[..])
            };
            let adjusted = (!(baked_watermark || preserve_color_watermark))
                .then(|| {
                    crate::renderer::image_resolver::effect_baked_picture_bytes(
                        &render_data,
                        img.effect,
                        img.brightness,
                        img.contrast,
                    )
                })
                .flatten();
            let adjustments_baked = adjusted.is_some();
            let mut render_data = adjusted.map_or(render_data, std::borrow::Cow::Owned);
            if super::image_resolver::png_sampling::interpolation(data).is_some()
                && super::image_resolver::png_sampling::interpolation(render_data.as_ref())
                    .is_none()
            {
                super::image_resolver::png_sampling::preserve(data, render_data.to_mut());
            }
            let filter_str = if baked_watermark || adjustments_baked {
                None
            } else if preserve_color_watermark {
                Some(real_picture_watermark_tone_filter())
            } else {
                compose_image_filter(img.effect, img.brightness, img.contrast)
            };
            if let Some(ref f) = filter_str {
                self.ctx.set_filter(f);
            }
            // 밝기·대비를 조금 바꾼 그림은 필터만 적용하고 불투명하게 둔다(한컴과 같다).
            let needs_watermark_opacity = preserve_color_watermark
                || (is_watermark_image && img.is_watermark_preset() && !baked_watermark);
            let watermark_opacity = if needs_watermark_opacity {
                if preserve_color_watermark {
                    REAL_PICTURE_WATERMARK_FILL_OPACITY
                } else {
                    LEGACY_IMAGE_WATERMARK_OPACITY
                }
            } else {
                1.0
            };
            let combined_opacity =
                (img.opacity.clamp(0.0, 1.0) * watermark_opacity).clamp(0.0, 1.0);
            if combined_opacity < 1.0 {
                self.ctx.set_global_alpha(combined_opacity);
            }
            self.draw_image_with_fill_mode(
                render_data.as_ref(),
                &eff_bbox,
                img.fill_mode,
                img.original_size,
                img.crop,
                crate::renderer::image_resolver::resolved_image_crop_reference_size(img),
            );
            if combined_opacity < 1.0 {
                self.ctx.set_global_alpha(1.0);
            }
            if filter_str.is_some() {
                self.ctx.set_filter("none");
            }
        }
        if restore_transform {
            self.close_shape_transform_if_needed(&img.transform);
            if source_clip.is_some() {
                self.ctx.restore();
            }
        }
    }

    fn render_path(&mut self, bbox: &BoundingBox, path: &PathNode, restore_transform: bool) {
        self.open_shape_transform(&path.transform, bbox);
        self.draw_path_with_gradient(&path.commands, &path.style, path.gradient.as_deref());
        if let Some(style) = &path.line_style {
            draw_arrow_heads(
                &self.ctx,
                &super::arrow::connector_heads(path),
                &color_to_css(style.color),
                style.width,
                style.alpha,
            );
        }
        if restore_transform {
            self.close_shape_transform_if_needed(&path.transform);
        }
    }

    fn render_equation(&mut self, bbox: &BoundingBox, eq: &EquationNode) {
        let scale_y =
            super::equation::stored_vertical_scale(bbox.height, eq.layout_box.height, eq.font_size);
        self.ctx.save();
        let _ = self.ctx.translate(bbox.x, bbox.y);
        if (scale_y - 1.0).abs() > 0.01 {
            let _ = self.ctx.scale(1.0, scale_y);
        }
        // 등록된 실제 프로그램의 cmap으로만 원 수식 face의 글리프를 고른다. 등록이 없으면
        // 그 face를 쓸 수 없는 표면으로 보고 공개 수식 글꼴로 그린다.
        let coverage = self
            .legacy_font_outlines
            .as_ref()
            .map(|fonts| &fonts.pua_coverage);
        super::equation::canvas_render::render_equation_canvas_with_fallback(
            &self.ctx,
            &eq.layout_box,
            0.0,
            0.0,
            &eq.color_str,
            eq.font_size,
            &|family, glyph| {
                coverage.is_some_and(|fonts| fonts.covers_equation_glyph(family, glyph))
            },
        );
        self.ctx.restore();
    }

    fn render_footnote_marker(&mut self, bbox: &BoundingBox, marker: &FootnoteMarkerNode) {
        if let Some(run) = marker.source_run.as_deref() {
            self.render_text_run(bbox, run);
            return;
        }
        let style = marker.paint_style();
        let font = format!("{:.1}px {}", style.font_size, style.font_family);
        self.ctx.set_font(&font);
        self.ctx.set_fill_style_str(&color_to_css(style.color));
        let y = bbox.y + marker.baseline;
        let _ = self.ctx.fill_text(&marker.text, bbox.x, y);
    }

    fn render_raw_svg(&mut self, bbox: &BoundingBox, raw: &RawSvgNode) {
        use super::svg_fragment::{
            decode_base64_data_url, try_parse_single_image_data_url, wrap_svg_fragment,
        };
        if let Some(data_url) = try_parse_single_image_data_url(&raw.svg) {
            if let Some((_mime, bytes)) = decode_base64_data_url(data_url) {
                self.draw_image(&bytes, bbox.x, bbox.y, bbox.width, bbox.height);
            }
        } else {
            if self.render_profile == crate::paint::RenderProfile::Print {
                if let Some(window) = super::svg_fragment::chart_print_window(
                    &raw.svg,
                    bbox.x,
                    bbox.y,
                    bbox.width,
                    bbox.height,
                ) {
                    let [x, y, w, h] = window;
                    let svg_doc = super::svg_fragment::wrap_chart_print_fragment(
                        &raw.svg, bbox.x, bbox.width, window,
                    );
                    self.draw_image(svg_doc.as_bytes(), x, y, w, h);
                    return;
                }
            }
            let svg_doc = wrap_svg_fragment(&raw.svg, bbox.x, bbox.y, bbox.width, bbox.height);
            self.draw_image(svg_doc.as_bytes(), bbox.x, bbox.y, bbox.width, bbox.height);
        }
    }

    fn render_placeholder(&mut self, bbox: &BoundingBox, ph: &PlaceholderNode) {
        // [Task #2225] 그림 미지정 placeholder — 한컴 편집기식 표시:
        // 개체 영역 점선 테두리 + 중앙의 작은 그림-없음 아이콘(사선 그어진
        // 그림 픽토그램). 편집자 정보 제공용이며 인쇄 등가 profile에서는 미출력한다.
        if ph.kind == crate::renderer::render_tree::PlaceholderKind::MissingPicture {
            // 한글 편집 화면의 테두리는 굵은 파선이 아니라 잔 점선이다 — 오라클 화면
            // 실측(2px on / 2px off)에 맞춘다. 선·아이콘은 `placeholder_appearance.rs` 와 같은 값.
            self.set_line_dash(&StrokeDash::Dot);
            self.ctx.set_stroke_style_str("#999999");
            self.ctx.set_line_width(1.0);
            self.ctx
                .stroke_rect(bbox.x, bbox.y, bbox.width, bbox.height);
            let _ = self.ctx.set_line_dash(&js_sys::Array::new());
            self.ctx.set_line_cap("butt");

            // 중앙 아이콘: 작은 실선 박스 + 산/해 픽토그램 + 사선
            let icon = (bbox.width.min(bbox.height) * 0.4).clamp(14.0, 36.0);
            let ix = bbox.x + (bbox.width - icon) / 2.0;
            let iy = bbox.y + (bbox.height - icon) / 2.0;
            self.ctx.set_fill_style_str("#ffffff");
            self.ctx.fill_rect(ix, iy, icon, icon * 0.75);
            self.ctx.set_stroke_style_str("#888888");
            self.ctx.stroke_rect(ix, iy, icon, icon * 0.75);
            // 산 두 개
            self.ctx.begin_path();
            self.ctx.move_to(ix + icon * 0.08, iy + icon * 0.62);
            self.ctx.line_to(ix + icon * 0.32, iy + icon * 0.30);
            self.ctx.line_to(ix + icon * 0.52, iy + icon * 0.62);
            self.ctx.line_to(ix + icon * 0.68, iy + icon * 0.42);
            self.ctx.line_to(ix + icon * 0.92, iy + icon * 0.62);
            self.ctx.stroke();
            // 해
            self.ctx.begin_path();
            let _ = self.ctx.arc(
                ix + icon * 0.72,
                iy + icon * 0.20,
                icon * 0.07,
                0.0,
                std::f64::consts::TAU,
            );
            self.ctx.stroke();
            // 사선 (그림 없음)
            self.ctx.set_stroke_style_str("#cc4444");
            self.ctx.set_line_width(1.5);
            self.ctx.begin_path();
            self.ctx.move_to(ix, iy + icon * 0.75);
            self.ctx.line_to(ix + icon, iy);
            self.ctx.stroke();
            self.ctx.set_line_width(1.0);
            return;
        }
        self.ctx.set_fill_style_str(&color_to_css(ph.fill_color));
        self.ctx.fill_rect(bbox.x, bbox.y, bbox.width, bbox.height);
        self.set_line_dash(&StrokeDash::Dash);
        self.ctx
            .set_stroke_style_str(&color_to_css(ph.stroke_color));
        self.ctx.set_line_width(1.0);
        self.ctx
            .stroke_rect(bbox.x, bbox.y, bbox.width, bbox.height);
        let _ = self.ctx.set_line_dash(&js_sys::Array::new());
        self.ctx.set_line_cap("butt");
        let font_size = (bbox.width.min(bbox.height) * 0.06).clamp(12.0, 28.0);
        self.ctx.set_font(&format!("{:.1}px sans-serif", font_size));
        self.ctx.set_fill_style_str(&color_to_css(ph.stroke_color));
        self.ctx.set_text_align("center");
        self.ctx.set_text_baseline("middle");
        let _ = self.ctx.fill_text(
            &ph.label,
            bbox.x + bbox.width / 2.0,
            bbox.y + bbox.height / 2.0,
        );
        self.ctx.set_text_align("start");
        self.ctx.set_text_baseline("alphabetic");
    }

    fn apply_source_clip(&self, paths: &[crate::model::text_clip::TextClipPath]) {
        use crate::model::text_clip::ClipCommand;
        for path in paths {
            self.ctx.begin_path();
            for command in &path.commands {
                match *command {
                    ClipCommand::Move(x, y) => self.ctx.move_to(x, y),
                    ClipCommand::Line(x, y) => self.ctx.line_to(x, y),
                    ClipCommand::Cubic(a, b, c, d, e, f) => {
                        self.ctx.bezier_curve_to(a, b, c, d, e, f)
                    }
                    ClipCommand::Close => self.ctx.close_path(),
                }
            }
            self.ctx.clip_with_canvas_winding_rule(if path.even_odd {
                web_sys::CanvasWindingRule::Evenodd
            } else {
                web_sys::CanvasWindingRule::Nonzero
            });
        }
    }

    fn render_layer_node(
        &mut self,
        node: &LayerNode,
        inherited_layer: Option<RenderLayerInfo>,
        page_patch: Option<BoundingBox>,
    ) {
        let active_layer = node.layer.or(inherited_layer);
        match &node.kind {
            LayerNodeKind::Group {
                children,
                group_kind,
                ..
            } => {
                let transform = if let GroupKind::Group(group) = group_kind {
                    group.paint_transform
                } else {
                    None
                };
                // 한컴 12.30 편집 화면의 바탕쪽 글은 검정이 회색 148로 보인다(불투명도 0.42).
                let dim = self.dim_master_pages && matches!(group_kind, GroupKind::MasterPage);
                if transform.is_some() || dim {
                    self.ctx.save();
                }
                if let Some([a, b, c, d, e, f]) = transform {
                    let _ = self.ctx.transform(a, b, c, d, e, f);
                }
                if dim {
                    self.ctx.set_global_alpha(self.ctx.global_alpha() * 0.42);
                }
                let page_patch = page_patch.filter(|_| transform.is_none());
                for child in children {
                    self.render_layer_node(child, active_layer, page_patch);
                }
                if transform.is_some() || dim {
                    self.ctx.restore();
                }
            }
            LayerNodeKind::ClipPath { paths, child } => {
                self.ctx.save();
                self.apply_source_clip(paths);
                self.render_layer_node(child, active_layer, None);
                self.ctx.restore();
            }
            LayerNodeKind::ClipRect { clip, child, .. } => {
                if !self.layer_clip_enabled {
                    self.render_layer_node(child, active_layer, page_patch);
                    return;
                }
                if page_patch.is_some_and(|patch| {
                    super::partial_replay::outside_patch(*clip, patch, self.scale)
                }) {
                    return;
                }
                let clip = if self.print_device_clip {
                    self.ctx
                        .get_transform()
                        .ok()
                        .and_then(|matrix| {
                            crate::paint::device_clip::rectangle(
                                *clip,
                                [
                                    matrix.a(),
                                    matrix.b(),
                                    matrix.c(),
                                    matrix.d(),
                                    matrix.e(),
                                    matrix.f(),
                                ],
                            )
                        })
                        .unwrap_or(*clip)
                } else {
                    *clip
                };
                self.ctx.save();
                self.ctx.begin_path();
                self.ctx.rect(clip.x, clip.y, clip.width, clip.height);
                self.ctx.clip();
                self.render_layer_node(child, active_layer, page_patch);
                self.ctx.restore();
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if self.outline_replay.suppresses_fallback(op) {
                        continue;
                    }
                    // Task #1197: 다층 레이어 필터 — RenderNode.layer 또는 이미지 wrap 기반
                    // replay plane 에 따라 skip.
                    if !self.should_render_op(op, active_layer) {
                        continue;
                    }
                    // Layout bbox alone does not contain all glyph ink. Cull only plain text
                    // whose expanded replay envelope is outside the clip; risky effects and
                    // editor-only text marks fail closed and are always replayed.
                    if !self.show_paragraph_marks
                        && !self.show_control_codes
                        && self.partial_clip.is_some_and(|clip| {
                            partial_text_replay_bounds(op)
                                .is_some_and(|bounds| !bounds.intersects(&clip))
                        })
                    {
                        continue;
                    }
                    self.render_paint_op(op);
                }
            }
        }
    }

    /// 도형 변환(회전/대칭)이 있으면 ctx.save() + translate/rotate/scale을 적용한다.
    fn open_shape_transform(&self, transform: &ShapeTransform, bbox: &BoundingBox) {
        if !transform.has_transform() {
            return;
        }
        let cx = bbox.x + bbox.width / 2.0;
        let cy = bbox.y + bbox.height / 2.0;
        self.ctx.save();
        // [Task #1067] 한컴 정답지 시각 표준 정합 — flip 와 회전 동시 적용 시 회전 부호 반전.
        // svg.rs::open_shape_transform 와 동일 패턴.
        let _ = self.ctx.translate(cx, cy);
        let sx = if transform.horz_flip { -1.0 } else { 1.0 };
        let sy = if transform.vert_flip { -1.0 } else { 1.0 };
        let _ = self.ctx.scale(sx, sy);
        if transform.rotation != 0.0 {
            let effective_rotation = transform.reflected_rotation();
            let _ = self
                .ctx
                .rotate(effective_rotation * std::f64::consts::PI / 180.0);
        }
        let _ = self.ctx.translate(-cx, -cy);
    }

    /// RenderNode 경로에서는 기존처럼 자식 렌더 뒤 transform 을 복원한다.
    fn close_shape_transform_for_node(&self, node_type: &RenderNodeType) {
        let transform = match node_type {
            RenderNodeType::Rectangle(r) => &r.transform,
            RenderNodeType::Line(l) => &l.transform,
            RenderNodeType::Ellipse(e) => &e.transform,
            RenderNodeType::Image(i) => &i.transform,
            RenderNodeType::Path(p) => &p.transform,
            _ => return,
        };
        self.close_shape_transform_if_needed(transform);
        if matches!(node_type, RenderNodeType::Image(image) if image.source_rect.is_some()) {
            self.ctx.restore();
        }
    }

    /// PaintOp 직접 replay 경로에서는 leaf payload 렌더 직후 transform 을 복원한다.
    fn close_shape_transform_if_needed(&self, transform: &ShapeTransform) {
        if transform.has_transform() {
            self.ctx.restore();
        }
    }

    /// 본문 영역(body_area)을 좌우로 벗어나는 도형/이미지/표를 재렌더링한다.
    /// 편집 모드에서 여백 바깥 컨트롤이 보이도록 하되, 텍스트는 여백 내부로 유지한다.
    fn render_overflow_controls(&mut self, body_node: &RenderNode, body_clip: &BoundingBox) {
        let body_left = body_clip.x;
        let body_right = body_clip.x + body_clip.width;

        // 오버플로우 컨트롤 존재 여부 빠른 확인
        let has_overflow = body_node.children.iter().any(|col| {
            col.children
                .iter()
                .any(|child| Self::is_overflow_control(child, body_left, body_right))
        });
        if !has_overflow {
            return;
        }

        // 상하만 본문 영역 클리핑 (좌우 전폭)
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx
            .rect(0.0, body_clip.y, self.width, body_clip.height);
        self.ctx.clip();

        for col in &body_node.children {
            for child in &col.children {
                if Self::is_overflow_control(child, body_left, body_right) {
                    self.render_node(child);
                }
            }
        }

        self.ctx.restore();
    }

    /// 본문 영역을 좌우로 벗어나는 컨트롤(비-텍스트)인지 판별한다.
    fn is_overflow_control(node: &RenderNode, body_left: f64, body_right: f64) -> bool {
        // 텍스트 라인·구조 노드는 제외
        match node.node_type {
            RenderNodeType::TextLine(_)
            | RenderNodeType::Column(_)
            | RenderNodeType::FootnoteArea
            | RenderNodeType::Header
            | RenderNodeType::Footer
            | RenderNodeType::MasterPage
            | RenderNodeType::Page(_)
            | RenderNodeType::Body { .. } => return false,
            _ => {}
        }
        // 본문 영역 좌우 경계를 벗어나는지 확인
        node.bbox.x < body_left || node.bbox.x + node.bbox.width > body_right
    }

    /// raster canvas 의 획은 장치 한 칸보다 가늘게 그리지 않는다(Native `floor_stroke_to_device` 와
    /// 같은 PDF raster 의 얇은 선 규칙). 현재 변환의 역으로 장치 한 칸의 local 길이를 구하며,
    /// 조판 좌표·선언 굵기는 바꾸지 않는다. 점선 간격은 하한 전 굵기로 정한 뒤 호출한다.
    fn floor_line_width_to_device(&self) {
        let Ok(matrix) = self.ctx.get_transform() else {
            return;
        };
        let det = (matrix.a() * matrix.d() - matrix.b() * matrix.c()).abs();
        if !det.is_finite() || det == 0.0 {
            return;
        }
        let x_unit = matrix.d().hypot(matrix.b()) / det;
        let y_unit = matrix.c().hypot(matrix.a()) / det;
        let device_unit = x_unit.min(y_unit);
        if device_unit.is_finite() && device_unit > 0.0 && self.ctx.line_width() < device_unit {
            self.ctx.set_line_width(device_unit);
        }
    }

    /// 선 대시 패턴 설정
    fn set_line_dash(&self, dash: &StrokeDash) {
        let pattern = js_sys::Array::new();
        for value in dash.intervals(self.ctx.line_width()) {
            pattern.push(&JsValue::from_f64(value));
        }
        self.ctx.set_line_cap(if dash.uses_round_cap() {
            "round"
        } else {
            "butt"
        });
        let _ = self.ctx.set_line_dash(&pattern);
    }

    /// PatternFillInfo → Canvas createPattern으로 패턴 채우기 적용
    /// 오프스크린 캔버스에 6×6 타일 생성 후 반복 패턴으로 설정
    /// 반환값: true이면 패턴이 적용됨
    fn apply_pattern_fill(&self, info: &PatternFillInfo) -> bool {
        let Some(tile_canvas) = scratch_canvas() else {
            return false;
        };
        let sz: u32 = 8;
        tile_canvas.set_width(sz);
        tile_canvas.set_height(sz);

        let Ok(tile_ctx) = drawing_context(&tile_canvas) else {
            return false;
        };

        let bg = color_to_css(info.background_color);
        let fg = color_to_css(info.pattern_color);
        let s = sz as f64;

        // 배경 채우기
        tile_ctx.set_fill_style_str(&bg);
        tile_ctx.fill_rect(0.0, 0.0, s, s);

        // 패턴 선 그리기
        tile_ctx.set_stroke_style_str(&fg);
        tile_ctx.set_line_width(1.0);

        use crate::model::style::HatchStyle;
        match HatchStyle::from_pattern_type(info.pattern_type) {
            Some(HatchStyle::Horizontal) => {
                // 가로줄 (- - - -)
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(s, 0.0);
                tile_ctx.move_to(0.0, s);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
            }
            Some(HatchStyle::Vertical) => {
                // 세로줄 (|||||)
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(0.0, s);
                tile_ctx.move_to(s, 0.0);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
            }
            Some(HatchStyle::Rising) => {
                // 대각선 (/////)
                tile_ctx.begin_path();
                tile_ctx.move_to(s, 0.0);
                tile_ctx.line_to(0.0, s);
                tile_ctx.stroke();
            }
            Some(HatchStyle::Falling) => {
                // 역대각선 (\\\\\)
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
            }
            Some(HatchStyle::Cross) => {
                // 십자 (+++++)
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(0.0, s);
                tile_ctx.move_to(s, 0.0);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(s, 0.0);
                tile_ctx.move_to(0.0, s);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
            }
            Some(HatchStyle::DiagonalCross) => {
                // 격자 (xxxxx)
                tile_ctx.begin_path();
                tile_ctx.move_to(0.0, 0.0);
                tile_ctx.line_to(s, s);
                tile_ctx.stroke();
                tile_ctx.begin_path();
                tile_ctx.move_to(s, 0.0);
                tile_ctx.line_to(0.0, s);
                tile_ctx.stroke();
            }
            None => {
                // 무늬 없음: 배경색만 (이미 채움)
            }
        }

        // createPattern으로 반복 패턴 생성
        match self
            .ctx
            .create_pattern_with_html_canvas_element(&tile_canvas, "repeat")
        {
            Ok(Some(pattern)) => {
                // 현재 web-sys의 SVGMatrix 시그니처 대신 표준 DOMMatrix2DInit을
                // 전달해 소수 DPI에서도 물리 반복 주기를 보존한다.
                let matrix = js_sys::Object::new();
                let scale = info.tile_size / s;
                for (key, value) in [("a", scale), ("d", scale)] {
                    if js_sys::Reflect::set(
                        &matrix,
                        &JsValue::from_str(key),
                        &JsValue::from_f64(value),
                    )
                    .is_err()
                    {
                        return false;
                    }
                }
                let transform = js_sys::Reflect::get(&pattern, &JsValue::from_str("setTransform"))
                    .ok()
                    .and_then(|method| method.dyn_into::<js_sys::Function>().ok());
                if transform.is_none_or(|method| method.call1(&pattern, &matrix).is_err()) {
                    return false;
                }
                self.ctx.set_fill_style_canvas_pattern(&pattern);
                true
            }
            _ => false,
        }
    }

    /// GradientFillInfo → Canvas CanvasGradient 생성 및 fillStyle 설정
    /// 반환값: true이면 gradient가 적용됨
    fn apply_gradient_fill(&self, grad: &GradientFillInfo, x: f64, y: f64, w: f64, h: f64) -> bool {
        if grad.colors.len() < 2 {
            return false;
        }
        if grad.gradient_type == 4 {
            return self.apply_square_gradient_fill(grad, x, y, w, h);
        }

        if let Some((cx, cy)) = super::gradient_geometry::conical_center(grad, (x, y, w, h)) {
            // web-sys does not yet bind CanvasRenderingContext2D.createConicGradient.
            if let Some(canvas_grad) =
                js_sys::Reflect::get(&self.ctx, &"createConicGradient".into())
                    .ok()
                    .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
                    .and_then(|method| {
                        method
                            .call3(&self.ctx, &0.0.into(), &cx.into(), &cy.into())
                            .ok()
                    })
                    .and_then(|value| value.dyn_into::<web_sys::CanvasGradient>().ok())
            {
                let (colors, stops) = super::gradient_geometry::mirrored_sweep_stops(grad);
                for (color, stop) in colors.into_iter().zip(stops) {
                    let _ = canvas_grad.add_color_stop(stop as f32, &color_to_css(color));
                }
                self.ctx.set_fill_style_canvas_gradient(&canvas_grad);
                return true;
            }
        }

        let canvas_grad = match grad.gradient_type {
            2..=3 => {
                // Radial / Conical / Square → radialGradient
                let Some((cx, cy, r)) = super::gradient_geometry::radial_circle(
                    (x, y, w, h),
                    grad.center_x,
                    grad.center_y,
                ) else {
                    return false;
                };
                // 원뿔/사각의 기존 원형 근사는 보존하고, 원형만 공통의
                // 가장 먼 모서리 반경을 실제 Canvas gradient에 전달한다.
                let r = if grad.gradient_type == 2 {
                    r
                } else {
                    w.max(h) / 2.0
                };
                match self.ctx.create_radial_gradient(cx, cy, 0.0, cx, cy, r) {
                    Ok(g) => g,
                    Err(_) => return false,
                }
            }
            _ => {
                // Linear (1 또는 기본값)
                let (x0, y0, x1, y1) =
                    crate::renderer::linear_gradient_axis_for_fill(grad, x, y, w, h);
                self.ctx.create_linear_gradient(x0, y0, x1, y1)
            }
        };

        // 색상 스톱 추가 (positions는 이미 0.0~1.0으로 정규화됨)
        let (colors, positions) = super::linear_gradient_color_stops(grad, x, y, w, h);
        for (&color, &position) in colors.iter().zip(&positions) {
            let _ = canvas_grad.add_color_stop(position as f32, &color_to_css(color));
        }

        self.ctx.set_fill_style_canvas_gradient(&canvas_grad);
        true
    }

    /// Canvas2D에는 사각 거리 shader가 없으므로 현재 물리 해상도의 제한된
    /// 타일에 같은 max(|회전 x|, |회전 y|) 색 램프를 표집한다. 도형의 경로,
    /// clip·회전·불투명도는 기존 소비자가 그대로 적용한다.
    fn apply_square_gradient_fill(
        &self,
        grad: &GradientFillInfo,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> bool {
        let Ok(transform) = self.ctx.get_transform() else {
            return false;
        };
        let scale = transform
            .a()
            .hypot(transform.b())
            .max(transform.c().hypot(transform.d()));
        if ![x, y, w, h, scale].iter().all(|value| value.is_finite())
            || w <= 0.0
            || h <= 0.0
            || scale <= 0.0
        {
            return false;
        }
        let pw = (w * scale).ceil();
        let ph = (h * scale).ceil();
        // 한 채우기에서 최대 16Mi 픽셀. 실패를 다른 거리 함수로 바꾸지 않는다.
        if pw < 1.0 || ph < 1.0 || pw * ph > 16.0 * 1024.0 * 1024.0 {
            return false;
        }
        let (pw, ph) = (pw as u32, ph as u32);
        let (cx, cy, radius, cos, sin) = super::square_gradient_geometry(grad, x, y, w, h);
        if !radius.is_finite() || radius <= 0.0 {
            return false;
        }
        let (colors, stops) = super::linear_gradient_color_stops(grad, x, y, w, h);
        let mut bytes = Vec::with_capacity(pw as usize * ph as usize * 4);
        for row in 0..ph {
            for col in 0..pw {
                let dx = x + (f64::from(col) + 0.5) * w / f64::from(pw) - cx;
                let dy = y + (f64::from(row) + 0.5) * h / f64::from(ph) - cy;
                let distance = (dx * cos + dy * sin)
                    .abs()
                    .max((-dx * sin + dy * cos).abs())
                    / radius;
                let color = super::sample_ramp(&colors, &stops, distance.clamp(0.0, 1.0));
                bytes.extend_from_slice(&[
                    color as u8,
                    (color >> 8) as u8,
                    (color >> 16) as u8,
                    255,
                ]);
            }
        }
        let Ok(image) = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
            wasm_bindgen::Clamped(&bytes),
            pw,
            ph,
        ) else {
            return false;
        };
        let Some(tile) = scratch_canvas() else {
            return false;
        };
        tile.set_width(pw);
        tile.set_height(ph);
        let Ok(ctx) = drawing_context(&tile) else {
            return false;
        };
        if ctx.put_image_data(&image, 0.0, 0.0).is_err() {
            return false;
        }
        let Some(pattern) = self
            .ctx
            .create_pattern_with_html_canvas_element(&tile, "no-repeat")
            .ok()
            .flatten()
        else {
            return false;
        };
        let matrix = js_sys::Object::new();
        for (key, value) in [
            ("a", w / f64::from(pw)),
            ("d", h / f64::from(ph)),
            ("e", x),
            ("f", y),
        ] {
            if js_sys::Reflect::set(&matrix, &JsValue::from_str(key), &JsValue::from_f64(value))
                .is_err()
            {
                return false;
            }
        }
        let Some(set_transform) =
            js_sys::Reflect::get(&pattern, &JsValue::from_str("setTransform"))
                .ok()
                .and_then(|method| method.dyn_into::<js_sys::Function>().ok())
        else {
            return false;
        };
        if set_transform.call1(&pattern, &matrix).is_err() {
            return false;
        }
        self.ctx.set_fill_style_canvas_pattern(&pattern);
        true
    }

    /// 면과 획이 달라도 상위 레이어의 불투명도는 양쪽에 곱한다.
    fn begin_shape_fill(&self, style: &ShapeStyle) -> Option<f64> {
        if style.opacity == 1.0 && style.stroke_alpha == 0 {
            return None;
        }
        let parent = self.ctx.global_alpha();
        self.ctx.save();
        self.ctx.set_global_alpha(parent * style.opacity);
        Some(parent)
    }

    /// 그라데이션을 포함한 사각형 그리기
    fn draw_rect_with_gradient(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        corner_radius: f64,
        style: &ShapeStyle,
        gradient: Option<&GradientFillInfo>,
    ) {
        let parent_alpha = self.begin_shape_fill(style);
        // 그림자는 fill에만 적용 (stroke 전에 해제)
        self.apply_shadow(style);

        if corner_radius > 0.0 {
            self.ctx.begin_path();
            let r = corner_radius.min(w / 2.0).min(h / 2.0);
            self.ctx.move_to(x + r, y);
            self.ctx.line_to(x + w - r, y);
            self.ctx.arc_to(x + w, y, x + w, y + r, r).ok();
            self.ctx.line_to(x + w, y + h - r);
            self.ctx.arc_to(x + w, y + h, x + w - r, y + h, r).ok();
            self.ctx.line_to(x + r, y + h);
            self.ctx.arc_to(x, y + h, x, y + h - r, r).ok();
            self.ctx.line_to(x, y + r);
            self.ctx.arc_to(x, y, x + r, y, r).ok();
            self.ctx.close_path();
            if let Some(grad) = gradient {
                if !self.apply_gradient_fill(grad, x, y, w, h) {
                    if let Some(fill) = style.fill_color {
                        self.ctx.set_fill_style_str(&color_to_css(fill));
                    }
                }
                self.ctx.fill();
            } else if let Some(ref pat) = style.pattern {
                if !self.apply_pattern_fill(pat) {
                    if let Some(fill) = style.fill_color {
                        self.ctx.set_fill_style_str(&color_to_css(fill));
                    }
                }
                self.ctx.fill();
            } else if let Some(fill) = style.fill_color {
                self.ctx.set_fill_style_str(&color_to_css(fill));
                self.ctx.fill();
            } else if style.shadow.is_some() {
                // 채우기 없어도 그림자용 투명 fill
                self.ctx.set_fill_style_str("rgba(255,255,255,0.01)");
                self.ctx.fill();
            }
            self.clear_shadow(style); // stroke 전에 그림자 해제
            if let Some(stroke) = style.stroke_color {
                if let Some(parent) = parent_alpha {
                    self.ctx
                        .set_global_alpha(parent * super::alpha_to_opacity(style.stroke_alpha));
                }
                self.ctx.set_stroke_style_str(&color_to_css(stroke));
                self.ctx
                    .set_line_width(style.stroke_dash.canvas_width(style.stroke_width));
                self.set_line_dash(&style.stroke_dash);
                self.floor_line_width_to_device();
                self.ctx.stroke();
                let _ = self.ctx.set_line_dash(&js_sys::Array::new());
                self.ctx.set_line_cap("butt");
            }
        } else {
            if let Some(grad) = gradient {
                if self.apply_gradient_fill(grad, x, y, w, h) {
                    self.ctx.fill_rect(x, y, w, h);
                }
            } else if let Some(ref pat) = style.pattern {
                if self.apply_pattern_fill(pat) {
                    self.ctx.fill_rect(x, y, w, h);
                }
            } else if let Some(fill) = style.fill_color {
                self.ctx.set_fill_style_str(&color_to_css(fill));
                self.ctx.fill_rect(x, y, w, h);
            } else if style.shadow.is_some() {
                // 채우기 없어도 그림자용 투명 fill
                self.ctx.set_fill_style_str("rgba(255,255,255,0.01)");
                self.ctx.fill_rect(x, y, w, h);
            }
            self.clear_shadow(style); // stroke 전에 그림자 해제
            if let Some(stroke) = style.stroke_color {
                if let Some(parent) = parent_alpha {
                    self.ctx
                        .set_global_alpha(parent * super::alpha_to_opacity(style.stroke_alpha));
                }
                self.ctx.set_stroke_style_str(&color_to_css(stroke));
                self.ctx
                    .set_line_width(style.stroke_dash.canvas_width(style.stroke_width));
                self.set_line_dash(&style.stroke_dash);
                self.floor_line_width_to_device();
                self.ctx.stroke_rect(x, y, w, h);
                let _ = self.ctx.set_line_dash(&js_sys::Array::new());
                self.ctx.set_line_cap("butt");
            }
        }

        if parent_alpha.is_some() {
            self.ctx.restore();
        }
    }

    /// 그라데이션을 포함한 타원 그리기
    fn draw_ellipse_with_gradient(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        style: &ShapeStyle,
        gradient: Option<&GradientFillInfo>,
    ) {
        if let Some(commands) = super::ellipse::patterned_outline(cx, cy, rx, ry, style) {
            self.draw_path_with_gradient(&commands, style, gradient);
            return;
        }
        let parent_alpha = self.begin_shape_fill(style);
        self.apply_shadow(style);
        self.ctx.begin_path();
        let _ = self
            .ctx
            .ellipse(cx, cy, rx.abs(), ry.abs(), 0.0, 0.0, std::f64::consts::TAU);

        if let Some(grad) = gradient {
            let x = cx - rx;
            let y = cy - ry;
            if !self.apply_gradient_fill(grad, x, y, rx * 2.0, ry * 2.0) {
                if let Some(fill) = style.fill_color {
                    self.ctx.set_fill_style_str(&color_to_css(fill));
                }
            }
            self.ctx.fill();
        } else if let Some(ref pat) = style.pattern {
            if !self.apply_pattern_fill(pat) {
                if let Some(fill) = style.fill_color {
                    self.ctx.set_fill_style_str(&color_to_css(fill));
                }
            }
            self.ctx.fill();
        } else if let Some(fill) = style.fill_color {
            self.ctx.set_fill_style_str(&color_to_css(fill));
            self.ctx.fill();
        }

        if let Some(stroke) = style.stroke_color {
            if let Some(parent) = parent_alpha {
                self.ctx
                    .set_global_alpha(parent * super::alpha_to_opacity(style.stroke_alpha));
            }
            self.ctx.set_stroke_style_str(&color_to_css(stroke));
            self.ctx
                .set_line_width(style.stroke_dash.canvas_width(style.stroke_width));
            self.set_line_dash(&style.stroke_dash);
            self.floor_line_width_to_device();
            self.ctx.stroke();
            let _ = self.ctx.set_line_dash(&js_sys::Array::new());
            self.ctx.set_line_cap("butt");
        }
        self.clear_shadow(style);
        if parent_alpha.is_some() {
            self.ctx.restore();
        }
    }

    /// 그라데이션을 포함한 패스 그리기
    fn draw_path_with_gradient(
        &mut self,
        commands: &[PathCommand],
        style: &ShapeStyle,
        gradient: Option<&GradientFillInfo>,
    ) {
        let parent_alpha = self.begin_shape_fill(style);
        self.apply_shadow(style);
        self.ctx.begin_path();
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;
        let mut current = (0.0, 0.0);
        // 빈 Canvas 경로는 첫 lineTo의 끝점 또는 첫 Bézier의 제어점에서 시작한다.
        let mut subpath_start = None;

        for cmd in commands {
            match cmd {
                PathCommand::MoveTo(x, y) => {
                    self.ctx.move_to(*x, *y);
                    current = (*x, *y);
                    subpath_start = Some(current);
                    min_x = min_x.min(*x);
                    min_y = min_y.min(*y);
                    max_x = max_x.max(*x);
                    max_y = max_y.max(*y);
                }
                PathCommand::LineTo(x, y) => {
                    self.ctx.line_to(*x, *y);
                    current = (*x, *y);
                    subpath_start.get_or_insert(current);
                    min_x = min_x.min(*x);
                    min_y = min_y.min(*y);
                    max_x = max_x.max(*x);
                    max_y = max_y.max(*y);
                }
                PathCommand::CurveTo(cp1x, cp1y, cp2x, cp2y, x, y) => {
                    self.ctx.bezier_curve_to(*cp1x, *cp1y, *cp2x, *cp2y, *x, *y);
                    current = (*x, *y);
                    subpath_start.get_or_insert((*cp1x, *cp1y));
                    min_x = min_x.min(*x);
                    min_y = min_y.min(*y);
                    max_x = max_x.max(*x);
                    max_y = max_y.max(*y);
                }
                PathCommand::ArcTo(rx, ry, x_rot, large_arc, sweep, x, y) => {
                    // SVG arc → cubic bezier 변환
                    let beziers = super::svg_arc_to_beziers(
                        current.0, current.1, *rx, *ry, *x_rot, *large_arc, *sweep, *x, *y,
                    );
                    for bcmd in &beziers {
                        if let PathCommand::CurveTo(cp1x, cp1y, cp2x, cp2y, ex, ey) = bcmd {
                            self.ctx
                                .bezier_curve_to(*cp1x, *cp1y, *cp2x, *cp2y, *ex, *ey);
                            subpath_start.get_or_insert((*cp1x, *cp1y));
                            min_x = min_x.min(*ex);
                            min_y = min_y.min(*ey);
                            max_x = max_x.max(*ex);
                            max_y = max_y.max(*ey);
                        } else if let PathCommand::LineTo(lx, ly) = bcmd {
                            self.ctx.line_to(*lx, *ly);
                            subpath_start.get_or_insert((*lx, *ly));
                            min_x = min_x.min(*lx);
                            min_y = min_y.min(*ly);
                            max_x = max_x.max(*lx);
                            max_y = max_y.max(*ly);
                        }
                    }
                    current = (*x, *y);
                    min_x = min_x.min(*x);
                    min_y = min_y.min(*y);
                    max_x = max_x.max(*x);
                    max_y = max_y.max(*y);
                }
                PathCommand::ClosePath => {
                    self.ctx.close_path();
                    if let Some(start) = subpath_start {
                        current = start;
                    }
                }
            }
        }

        if let Some(grad) = gradient {
            let bx = if min_x.is_finite() { min_x } else { 0.0 };
            let by = if min_y.is_finite() { min_y } else { 0.0 };
            let bw = if max_x.is_finite() && min_x.is_finite() {
                max_x - min_x
            } else {
                100.0
            };
            let bh = if max_y.is_finite() && min_y.is_finite() {
                max_y - min_y
            } else {
                100.0
            };
            if !self.apply_gradient_fill(grad, bx, by, bw, bh) {
                if let Some(fill) = style.fill_color {
                    self.ctx.set_fill_style_str(&color_to_css(fill));
                }
            }
            self.ctx.fill();
        } else if let Some(ref pat) = style.pattern {
            if !self.apply_pattern_fill(pat) {
                if let Some(fill) = style.fill_color {
                    self.ctx.set_fill_style_str(&color_to_css(fill));
                }
            }
            self.ctx.fill();
        } else if let Some(fill) = style.fill_color {
            self.ctx.set_fill_style_str(&color_to_css(fill));
            self.ctx.fill();
        }

        if let Some(stroke) = style.stroke_color {
            if let Some(parent) = parent_alpha {
                self.ctx
                    .set_global_alpha(parent * super::alpha_to_opacity(style.stroke_alpha));
            }
            self.ctx.set_stroke_style_str(&color_to_css(stroke));
            self.ctx
                .set_line_width(style.stroke_dash.canvas_width(style.stroke_width));
            self.set_line_dash(&style.stroke_dash);
            self.floor_line_width_to_device();
            self.ctx.stroke();
            let _ = self.ctx.set_line_dash(&js_sys::Array::new());
            self.ctx.set_line_cap("butt");
        }

        // 그림자 해제
        if style.shadow.is_some() {
            self.ctx.set_shadow_color("transparent");
            self.ctx.set_shadow_offset_x(0.0);
            self.ctx.set_shadow_offset_y(0.0);
            self.ctx.set_shadow_blur(0.0);
        }
        if parent_alpha.is_some() {
            self.ctx.restore();
        }
    }

    /// 도형 그림자 적용
    fn apply_shadow(&self, style: &ShapeStyle) {
        if let Some(ref shadow) = style.shadow {
            let opacity = if shadow.alpha > 0 {
                1.0 - (shadow.alpha as f64 / 255.0)
            } else {
                1.0
            };
            let r = shadow.color & 0xFF;
            let g = (shadow.color >> 8) & 0xFF;
            let b = (shadow.color >> 16) & 0xFF;
            let color = format!("rgba({},{},{},{:.2})", r, g, b, opacity);
            self.ctx.set_shadow_color(&color);
            self.ctx.set_shadow_offset_x(shadow.offset_x);
            self.ctx.set_shadow_offset_y(shadow.offset_y);
            self.ctx.set_shadow_blur(2.0);
        }
    }

    /// 도형 그림자 해제
    fn clear_shadow(&self, style: &ShapeStyle) {
        if style.shadow.is_some() {
            self.ctx.set_shadow_color("transparent");
            self.ctx.set_shadow_offset_x(0.0);
            self.ctx.set_shadow_offset_y(0.0);
            self.ctx.set_shadow_blur(0.0);
        }
    }

    fn render_form_object(&self, form: &FormObjectNode, bbox: &super::render_tree::BoundingBox) {
        use super::form_appearance::{form_drawing, FormPrimitive};
        let drawing = form_drawing(form, *bbox);
        self.ctx.save();
        // 컨트롤은 자기 영역 밖을 그리지 않는다. 폭보다 긴 캡션은 영역 경계에서 잘린다.
        self.ctx.begin_path();
        self.ctx.rect(bbox.x, bbox.y, bbox.width, bbox.height);
        self.ctx.clip();
        for primitive in drawing.primitives {
            match primitive {
                FormPrimitive::Rect { bbox: b, color } => {
                    self.ctx.set_fill_style_str(&color);
                    self.ctx.fill_rect(b.x, b.y, b.width, b.height);
                }
                FormPrimitive::Circle {
                    x,
                    y,
                    radius,
                    color,
                } => {
                    self.ctx.begin_path();
                    let _ = self.ctx.arc(x, y, radius, 0.0, std::f64::consts::TAU);
                    self.ctx.set_fill_style_str(&color);
                    self.ctx.fill();
                }
                FormPrimitive::Polyline {
                    points,
                    color,
                    width,
                    closed,
                } => {
                    self.ctx.begin_path();
                    for (i, p) in points.iter().enumerate() {
                        if i == 0 {
                            self.ctx.move_to(p[0], p[1]);
                        } else {
                            self.ctx.line_to(p[0], p[1]);
                        }
                    }
                    if closed {
                        self.ctx.close_path();
                        self.ctx.set_fill_style_str(&color);
                        self.ctx.fill();
                    } else {
                        self.ctx.set_stroke_style_str(&color);
                        self.ctx.set_line_width(width);
                        self.ctx.stroke();
                    }
                }
            }
        }
        if let Some(label) = drawing.label {
            self.ctx.set_font(&format!(
                "{} {} {}px {}",
                if label.italic {
                    super::text_italic::CSS_STYLE
                } else {
                    "normal"
                },
                if label.bold { "bold" } else { "normal" },
                label.font_size,
                super::canvas_font_family_chain(&label.font_family)
            ));
            self.ctx.set_fill_style_str(&label.color);
            self.ctx.set_text_align("left");
            self.ctx.set_text_baseline("alphabetic");
            let _ = self.ctx.fill_text(&label.text, label.x, label.baseline);
        }
        self.ctx.restore();
    }
}

#[cfg(target_arch = "wasm32")]
impl LayerRenderer for WebCanvasRenderer {
    fn render_page(&mut self, tree: &PageLayerTree) -> LayerRenderResult<()> {
        self.metric_descriptor_mismatch.set(false);
        validate_text_variant_scope(tree).map_err(|error| {
            HwpError::RenderError(format!("invalid PageLayerTree text contract: {error}"))
        })?;
        self.browser_images.clear();
        self.render_layer_tree(tree);
        if !self.browser_images.is_empty() {
            return Err(HwpError::RenderError(
                "Canvas2D worker needs a browser image decoder for this page".into(),
            ));
        }
        if self.outline_replay_failed {
            return Err(HwpError::RenderError(
                "Canvas2D outline replay failed".into(),
            ));
        }
        if self.metric_descriptor_mismatch.get() {
            return Err(HwpError::RenderError(
                "Canvas metric descriptor changed; prepare font metrics again".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
impl Renderer for WebCanvasRenderer {
    fn begin_page(&mut self, width: f64, height: f64) {
        self.width = width;
        self.height = height;
        if self.partial_clip.is_some() {
            self.ctx.save();
            self.partial_context_saved = true;
            let _ = self.ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        }
        // 줌 스케일 적용: 렌더트리 좌표(문서 단위)를 캔버스 해상도에 맞게 확대
        if self.scale != 1.0 {
            let _ = self.ctx.scale(self.scale, self.scale);
        }
        self.bitmap_paper_grid = self.ctx.get_transform().ok().and_then(|matrix| {
            super::bitmap_raster::PrintPaperGrid::new(
                [width, height],
                [
                    matrix.a(),
                    matrix.b(),
                    matrix.c(),
                    matrix.d(),
                    matrix.e(),
                    matrix.f(),
                ],
            )
        });
        if let Some(clip) = self.partial_clip {
            self.ctx.begin_path();
            self.ctx.rect(clip.x, clip.y, clip.width, clip.height);
            self.ctx.clip();
            self.ctx.clear_rect(clip.x, clip.y, clip.width, clip.height);
        } else {
            self.ctx.clear_rect(0.0, 0.0, width, height);
        }
        // 캔버스 초기화 (흰색 배경). 분리된 flow/behind/front layer 는
        // HTML 합성 순서가 페이지 배경을 담당하므로 투명하게 유지한다.
        if self.should_render_page_background() {
            self.ctx.set_fill_style_str("#ffffff");
            self.ctx.fill_rect(0.0, 0.0, width, height);
        }
    }

    fn end_page(&mut self) {
        // Canvas는 특별한 종료 처리 없음
    }

    fn draw_text(&mut self, text: &str, x: f64, y: f64, style: &TextStyle) {
        self.draw_text_positioned(text, x, y, style, None);
    }

    fn draw_text_positioned(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        style: &TextStyle,
        layout_positions: Option<&[f64]>,
    ) {
        // [Task #1067] inline 컨트롤 placeholder (U+FFFC OBJECT REPLACEMENT CHARACTER) skip.
        // svg.rs::draw_text 와 동일 정합.
        let metric_source: String = text.chars().filter(|&c| c != '\u{FFFC}').collect();
        let text = metric_source.as_str();
        if text.is_empty() {
            return;
        }
        // [Task #509] 한컴은 폰트 지정과 상관없이 PUA 를 자체 처리. 지정 폰트에 글리프
        // 부재 시 한컴 내부 매핑이 발행. rhwp 도 동일 동작 모방 (PR #251 정합).
        let text = &expand_pua_render_text_in_style(&text, style);
        // [Task #528] Hanyang-PUA 옛한글 → KS X 1026-1:2007 자모 시퀀스 (KTUG 매핑).
        let text = &expand_pua_old_hangul_canvas(text);

        // Provider and paint share script size, condensed ratio and CSS rounding.
        let font_setup = super::canvas_text_font::CanvasTextFont::for_positioned_text(style, y);
        let font_size = font_setup.draw_size();
        let y = font_setup.baseline();
        let ratio = font_setup.horizontal_scale();
        let has_ratio = style.has_horizontal_ratio();
        let font = font_setup.descriptor();
        let old_hangul_font = font_setup.old_hangul_descriptor();
        self.ctx.set_font(font);

        let symbol_sources = super::implicit_symbol::sources(&metric_source, text, style);
        // 클러스터 분할
        let clusters = contextual_text::coalesce(split_into_clusters(text));

        // 레이아웃 메트릭 기준으로 글자 위치 계산 (줄바꿈 결정과 동일한 메트릭 사용)
        let metric_text = super::composer::display_projection_metric_text(
            &metric_source,
            text,
            style.literal_soft_hyphen,
        );
        let char_positions =
            super::replay_positions_or_compute(metric_text, style, layout_positions);
        let visual_positions =
            super::text_direction::VisualTextPositions::for_style(text, &char_positions, style);
        let cluster_x = |start: usize, cluster: &str| {
            visual_positions
                .as_ref()
                .and_then(|positions| positions.span_origin(start, start + cluster.chars().count()))
                .unwrap_or(char_positions[start])
        };
        // 글리프 폭은 커닝 전 advance에 맞춘다. 자리는 char_positions가 정한다.
        let fit_positions =
            super::glyph_fit_positions(metric_text, style, layout_positions, &char_positions);

        if !self.suppress_text_glyphs {
            // 형광펜 배경 (CharShape.shade_color 기반 — 편집기에서 적용한 형광펜)
            if crate::model::color::char_shade(style.shade_color).is_some() {
                let text_width = *char_positions.last().unwrap_or(&0.0);
                if text_width > 0.0 {
                    self.ctx
                        .set_fill_style_str(&color_to_css(style.shade_color));
                    let spans = visual_positions
                        .as_ref()
                        .map(|p| p.segments(text.chars().count()))
                        .unwrap_or_else(|| vec![(0.0, text_width)]);
                    for (left, right) in spans {
                        self.ctx
                            .fill_rect(x + left, y - font_size, right - left, font_size * 1.2);
                    }
                }
            }

            let has_effect =
                style.outline_type > 0 || style.shadow_type > 0 || style.emboss || style.engrave;

            // 연속 하이픈은 저장 글자 위치마다 그린다. 원 글꼴의 획이
            // 글자 간격보다 넓어 겹치는 경우만 낱글자별 짧은 획을 쓴다.

            if has_effect {
                self.draw_text_with_effects(
                    &clusters,
                    symbol_sources.as_deref(),
                    &char_positions,
                    visual_positions.as_ref(),
                    x,
                    y,
                    style,
                    font_size,
                    ratio,
                    has_ratio,
                    font,
                    old_hangul_font,
                );
                // 효과 pass에서는 raw PUA를 건너뛰고, 합성 PUA 기호는 한 번만 합성한다.
                // CanvasKit도 이 대역에 글리프가 없을 때 동일한 bounded vector fallback을 쓴다.
                for (char_idx, cluster_str) in &clusters {
                    if cluster_str.chars().count() != 1 {
                        continue;
                    }
                    let Some(glyph) = cluster_str.chars().next().and_then(super::enclosed_pua)
                    else {
                        continue;
                    };
                    self.draw_enclosed_pua(
                        glyph,
                        x + cluster_x(*char_idx, cluster_str),
                        y,
                        style,
                        font_size,
                    );
                }
            } else {
                // 기본 렌더링 (효과 없음)
                self.ctx.set_fill_style_str(&color_to_css(style.color));
                let mut run_font_selected = !style.italic;
                for (char_idx, cluster_str) in clusters.iter() {
                    let painted = visual_positions
                        .as_ref()
                        .map(|p| p.mirrored(cluster_str, *char_idx))
                        .unwrap_or(std::borrow::Cow::Borrowed(cluster_str.as_str()));
                    let cluster_str = painted.as_ref();
                    // 공백의 저장 전진폭·장식은 유지하되 글꼴의 잘못된 NBSP 윤곽선은 그리지 않는다.
                    if super::text_glyph_visibility::is_nonprinting_cluster(cluster_str) {
                        continue;
                    }
                    if implicit_symbol::paint(
                        &self.ctx,
                        symbol_sources.as_deref(),
                        *char_idx,
                        style,
                        x + cluster_x(*char_idx, cluster_str),
                        y,
                        false,
                    ) {
                        continue;
                    }
                    if let Some((cx, cy, rx, ry)) =
                        super::legacy_hft_bullet_geometry(cluster_str, style)
                    {
                        self.ctx.begin_path();
                        self.ctx
                            .ellipse(
                                x + cluster_x(*char_idx, cluster_str) + cx,
                                y + cy,
                                rx,
                                ry,
                                0.0,
                                0.0,
                                std::f64::consts::TAU,
                            )
                            .ok();
                        self.ctx.fill();
                        continue;
                    }
                    // A supplied face or old Hangul replaces the current font.
                    let was_selected = std::mem::take(&mut run_font_selected);
                    let source_glyph = self
                        .source_glyph(cluster_str, style)
                        .map(|ch| ch.to_string());
                    let glyph_text = source_glyph.as_deref().unwrap_or(cluster_str);
                    let supplied = super::measured_glyph_supplier::canvas_paint(style, glyph_text);
                    let paint_style = supplied.as_ref().map_or(style, |(paint, _)| paint);
                    if let Some((_, descriptor)) = &supplied {
                        self.ctx.set_font(descriptor);
                    } else if source_glyph.is_none() && super::contains_old_hangul_jamo(glyph_text)
                    {
                        self.ctx.set_font(old_hangul_font);
                    } else {
                        if !was_selected {
                            self.ctx.set_font(font);
                        }
                        run_font_selected = !style.italic;
                    }
                    let measured_descriptor =
                        super::supplemental_metrics::canvas_measured_descriptor(style, glyph_text);
                    if measured_descriptor.is_some_and(|descriptor| descriptor != self.ctx.font()) {
                        self.metric_descriptor_mismatch.set(true);
                    }
                    // 측정의 source face/전진을 확인한 뒤 glyph의 잉크 합성만 결정한다.
                    let synthetic_italic = !(source_glyph.is_none()
                        && super::contains_old_hangul_jamo(glyph_text))
                        && self.prepare_italic_font(glyph_text, paint_style, font_size);
                    // XML/HTML 무효 제어문자 건너뜀 (SVG의 escape_xml과 동일)
                    if cluster_str
                        .starts_with(|c: char| c < '\u{0020}' && !matches!(c, '\t' | '\n' | '\r'))
                    {
                        continue;
                    }
                    let char_x = x + cluster_x(*char_idx, cluster_str);

                    let ch = cluster_str.chars().next().unwrap_or(' ');

                    if cluster_str == "․"
                        && middle_dot::paint_onepoint(&self.ctx, style, font_size, char_x, y, false)
                    {
                        continue;
                    }
                    if cluster_str == "\u{00B7}" {
                        middle_dot::paint(
                            &self.ctx,
                            &char_positions,
                            *char_idx,
                            char_x,
                            y,
                            font_size,
                            false,
                        );
                        continue;
                    }

                    if cluster_str == "-" {
                        if let Some((start, end, y_offset, stroke)) =
                            super::overlapping_dash_leader_segment(
                                text,
                                style,
                                *char_idx,
                                &char_positions,
                                font_size,
                            )
                        {
                            self.ctx.save();
                            self.ctx.set_stroke_style_str(&color_to_css(style.color));
                            self.ctx.set_line_width(stroke);
                            self.ctx.begin_path();
                            self.ctx.move_to(char_x + start, y + y_offset);
                            self.ctx.line_to(char_x + end, y + y_offset);
                            self.ctx.stroke();
                            self.ctx.restore();
                            continue;
                        }
                    }

                    if cluster_str.chars().count() == 1 {
                        if let Some(glyph) = super::enclosed_pua(ch) {
                            self.draw_enclosed_pua(glyph, char_x, y, style, font_size);
                            continue;
                        }
                    }

                    // 통화 기호 등 글리프 미포함 문자: 폴백 폰트로 임시 전환
                    let needs_font_fallback = matches!(
                        ch,
                        '\u{20A9}' | '\u{20AC}' | '\u{00A3}' | '\u{00A5}' // ₩€£¥
                    );
                    if needs_font_fallback {
                        self.ctx.save();
                        let fallback_font = format!(
                            "{}{}{:.3}px 'Malgun Gothic','맑은 고딕',sans-serif",
                            super::text_italic::css_prefix(style.italic),
                            if style.is_visually_bold() {
                                "bold "
                            } else {
                                ""
                            },
                            font_size
                        );
                        self.ctx.set_font(&fallback_font);
                        if style.text_paint.is_some() {
                            Self::fill_positioned_text(
                                &self.ctx,
                                cluster_str,
                                char_x,
                                y,
                                paint_style,
                                font_size,
                                self.print_stroke_adjustment,
                            );
                        } else {
                            let _ = self.ctx.fill_text(cluster_str, char_x, y);
                        }
                        self.ctx.restore();
                        if !run_font_selected {
                            self.ctx.set_font(font);
                            run_font_selected = !style.italic;
                        }
                        continue;
                    }

                    // Same decision as layout: retain the compatibility paint
                    // scale only while its narrow/halfwidth overlay owns advance.
                    // Measured or verified natural glyphs must not be shrunk a
                    // second time merely because they belong to a Unicode range.
                    let needs_halfwidth_scale = !has_ratio
                        // Candidate filter only; width ownership decides scaling.
                        && matches!(ch, '\u{2018}'..='\u{2027}' | '\u{00B7}' | '\u{300C}' | '\u{300D}')
                        && matches!(
                            super::layout::char_width_decision(
                                &[ch],
                                &[1],
                                0,
                                style,
                                cluster_str.chars().count() == 1,
                            ).width_source,
                            "metricNarrowPunctuationOverlay" | "metricHalfwidthPunctuationOverlay"
                        );

                    if needs_halfwidth_scale {
                        let end = *char_idx + cluster_str.chars().count();
                        let advance = char_positions.get(end).copied().unwrap_or(0.0)
                            - char_positions[*char_idx];
                        let glyph_width = self
                            .ctx
                            .measure_text(cluster_str)
                            .map_or(0.0, |metrics| metrics.width());
                        let scale = super::halfwidth_punct_paint_scale(advance, glyph_width);
                        let stroke_space = self.ctx.get_transform().ok();
                        self.ctx.save();
                        self.ctx.translate(char_x, y).unwrap_or(());
                        self.ctx.scale(scale, 1.0).unwrap_or(());
                        self.apply_synthetic_italic(synthetic_italic);
                        let painted = stroke_space.as_ref().is_some_and(|space| {
                            self.draw_faux_bold_outline(cluster_str, paint_style, font_size, space)
                        });
                        if !painted {
                            Self::fill_positioned_text(
                                &self.ctx,
                                cluster_str,
                                0.0,
                                0.0,
                                paint_style,
                                font_size,
                                self.print_stroke_adjustment,
                            );
                        }
                        self.ctx.restore();
                    } else {
                        let cluster_advance = {
                            let end = *char_idx + cluster_str.chars().count();
                            if end < fit_positions.len() {
                                fit_positions[end] - fit_positions[*char_idx]
                            } else {
                                0.0
                            }
                        };
                        let pin_ascii_advance = cluster_str.chars().any(|ch| {
                            ch.is_ascii_alphanumeric()
                                || (style.fixed_glyph_advances && ch.is_ascii_graphic())
                        });
                        // Measured fallback advance already includes script size and
                        // document ratio exactly once. Do not fit it a second time.
                        // 문맥 shaping의 내부 전진·결합은 브라우저가 결정한다.
                        // 저장 원점은 유지하며 낱글자 폭의 합으로 다시 압축하지 않는다.
                        let contextual = contextual_text::is_contextual(cluster_str);
                        let retain_print_outline = self.print_device_clip
                            && !style.fixed_glyph_advances
                            && contextual_text::is_single_stacked_script_base(cluster_str);
                        let mut missing_font = None;
                        let fit = if measured_descriptor.is_some()
                            || contextual
                            || retain_print_outline
                        {
                            None
                        } else if cluster_advance > 0.0 || cluster_str == "\u{20DE}" {
                            // 전진 0인 단독 결합 네모도 잉크 위치 계약은 소비한다.
                            self.ctx.measure_text(glyph_text).ok().and_then(|metrics| {
                                let ink_width = metrics.actual_bounding_box_left()
                                    + metrics.actual_bounding_box_right();
                                if ink_width == 0.0
                                    && super::text_glyph_visibility::visible_missing_sign(ch)
                                    && glyph_text.len() == ch.len_utf8()
                                {
                                    missing_font = self.visible_fallback_font(glyph_text, style);
                                    if missing_font.is_some() {
                                        return None;
                                    }
                                }
                                super::canvas_cluster_fit(
                                    style,
                                    cluster_str,
                                    cluster_advance,
                                    metrics.width() * ratio,
                                    Some((
                                        -metrics.actual_bounding_box_left() * ratio,
                                        ink_width * ratio,
                                    )),
                                    pin_ascii_advance,
                                )
                            })
                        } else {
                            None
                        };
                        let (fit_scale, fit_dx) = fit.unwrap_or((1.0, 0.0));

                        // 합성 굵기의 stroke는 장평·맞춤·기울임 전 공간의 등방 선 굵기다.
                        let stroke_space = self.ctx.get_transform().ok();
                        self.ctx.save();
                        self.ctx.translate(char_x + fit_dx, y).unwrap_or(());
                        self.ctx.scale(ratio * fit_scale, 1.0).unwrap_or(());
                        self.apply_synthetic_italic(synthetic_italic);
                        if let Some(descriptor) = &missing_font {
                            self.ctx.set_font(descriptor);
                        }
                        let painted = missing_font.is_none()
                            && (self.draw_hft_outline(glyph_text, paint_style, font_size)
                                || stroke_space.as_ref().is_some_and(|space| {
                                    self.draw_faux_bold_outline(
                                        glyph_text,
                                        paint_style,
                                        font_size,
                                        space,
                                    )
                                }));
                        if !painted {
                            Self::fill_positioned_text(
                                &self.ctx,
                                glyph_text,
                                0.0,
                                0.0,
                                paint_style,
                                font_size,
                                self.print_stroke_adjustment,
                            );
                        }
                        self.ctx.restore();
                    }
                }
            }
        }

        // [#6028] soft-wrap 줄-말미 공백은 장식선 길이에서 제외 (svg.rs 동일 계약).
        let decoration_width = {
            let trailing = text.chars().rev().take_while(|ch| *ch == ' ').count();
            let trim = self.active_decoration_trim.min(trailing);
            let n = text.chars().count();
            char_positions
                .get(n - trim)
                .copied()
                .unwrap_or_else(|| *char_positions.last().unwrap_or(&0.0))
        };
        let decoration_end = text.chars().count()
            - self
                .active_decoration_trim
                .min(text.chars().rev().take_while(|ch| *ch == ' ').count());
        let segments = visual_positions
            .as_ref()
            .map(|p| p.segments(decoration_end))
            .unwrap_or_else(|| vec![(0.0, decoration_width)]);
        for (left, right) in segments {
            let x = x + left;
            let decoration_width = right - left;
            // 밑줄 처리
            if !matches!(style.underline, UnderlineType::None) {
                let text_width = decoration_width;
                let ul_color = color_to_css(style.underline_color);
                // [#5730] 아래 밑줄은 기준선 + 0.17em (한글 2022 프로브 실측, 고정
                // 2.0px 은 큰 글꼴에서 디센더 관통). 선 모양 내부 기하는 캔버스 경로
                // 현행 유지 — 오프셋만 SVG/Skia 와 같은 계약을 쓴다.
                // 이중·삼중선(shape 7~10)은 SVG/Skia 와 같은 em 비례 표(`underline_multi_lines`)를
                // 소비한다. 고정 px 기하는 큰 글꼴에서 굵은 선을 가늘게 그렸다([#9698] 2016 본예산
                // 교육자료 1쪽 제목: 가는+굵은 이중선의 굵은 선 2.53px 를 1.2px 로 그림).
                let multi =
                    crate::renderer::text_decoration::underline_multi_lines(style.underline_shape)
                        .filter(|_| style.underline != UnderlineType::Top);
                if let Some(top) =
                    crate::renderer::text_decoration::underline_geometry(style, font_size)
                {
                    self.draw_top_underline_canvas(x, y, x + text_width, &ul_color, &top, left);
                } else if let Some(lines) = multi {
                    for (dy_em, width_em) in lines {
                        let ly = y
                            + font_size * dy_em
                            + crate::renderer::text_decoration::bottom_underline_shift(
                                style, font_size,
                            );
                        self.draw_single_canvas_line(
                            x,
                            ly,
                            x + text_width,
                            ly,
                            &ul_color,
                            (font_size * width_em).max(0.3),
                            &[],
                        );
                    }
                } else {
                    let ul_y = match style.underline {
                        UnderlineType::Top => y - font_size + 1.0,
                        _ => {
                            y + crate::renderer::text_decoration::bottom_underline_offset(
                                style, font_size,
                            )
                        }
                    };
                    self.draw_line_shape_canvas(
                        x,
                        ul_y,
                        x + text_width,
                        ul_y,
                        &ul_color,
                        style.underline_shape,
                    );
                }
            }

            // 취소선 처리
            if style.strikethrough {
                let text_width = decoration_width;
                let strike_y = y - font_size * 0.3;
                let st_color = color_to_css(style.strike_color);
                self.draw_line_shape_canvas(
                    x,
                    strike_y,
                    x + text_width,
                    strike_y,
                    &st_color,
                    style.strike_shape,
                );
            }
        }
        if let Some(geometry) = super::emphasis::geometry(text, &char_positions, style, font_size) {
            self.ctx.save();
            self.ctx.set_font(&format!(
                "{} {}px \"{}\"",
                if geometry.bold { "bold" } else { "normal" },
                geometry.font_size,
                geometry.font_family
            ));
            self.ctx.set_text_align(if geometry.browser_align_end {
                "right"
            } else {
                "left"
            });
            self.ctx.set_fill_style_str(&color_to_css(style.color));
            for position in &geometry.positions {
                self.ctx.save();
                let _ = self
                    .ctx
                    .translate(x + position, y + geometry.baseline_offset);
                let _ = self.ctx.transform(
                    geometry.ratio,
                    0.0,
                    geometry.skew_x * geometry.ratio,
                    1.0,
                    0.0,
                    0.0,
                );
                let _ = self
                    .ctx
                    .fill_text(&geometry.browser_text, geometry.browser_offset, 0.0);
                self.ctx.restore();
            }
            self.ctx.restore();
        }

        // 탭 리더(채울 모양) 렌더링 — 12종
        // 0=없음, 1=실선, 2=파선, 3=점선, 4=일점쇄선, 5=이점쇄선,
        // 6=긴파선, 7=원형점선, 8=이중실선, 9=얇고굵은이중선,
        // 10=굵고얇은이중선, 11=얇고굵고얇은삼중선
        for leader in &style.tab_leaders {
            if leader.fill_type == 0 {
                continue;
            }
            let lx1 = x + leader.start_x;
            let leader_end_x = clamp_tab_leader_end_x(text, &char_positions, leader, font_size);
            let lx2 = x + leader_end_x;
            let ly = y - font_size * 0.35; // 글자 세로 중앙
            let stroke_color = color_to_css(style.color);

            let draw_line =
                |ctx: &web_sys::CanvasRenderingContext2d, y: f64, width: f64, dash: &[f64]| {
                    let arr = js_sys::Array::new();
                    for &d in dash {
                        arr.push(&JsValue::from(d));
                    }
                    let _ = ctx.set_line_dash(&arr);
                    ctx.set_line_width(width);
                    ctx.begin_path();
                    ctx.move_to(lx1, y);
                    ctx.line_to(lx2, y);
                    ctx.stroke();
                };

            self.ctx.set_stroke_style_str(&stroke_color);
            match leader.fill_type {
                1 => draw_line(&self.ctx, ly, 0.5, &[]),         // 실선
                2 => draw_line(&self.ctx, ly, 0.5, &[3.0, 3.0]), // 파선
                3 => {
                    if let Some(dots) = crate::renderer::tab_leader::dot_geometry(
                        &style.font_family,
                        font_size,
                        leader.start_x,
                        leader_end_x,
                    ) {
                        self.ctx.set_fill_style_str(&stroke_color);
                        for center in dots.centers {
                            if dots.square {
                                let size = dots.radius * 2.0;
                                self.ctx.fill_rect(
                                    x + center - dots.radius,
                                    y - dots.rise - dots.radius,
                                    size,
                                    size,
                                );
                                continue;
                            }
                            self.ctx.begin_path();
                            let _ = self.ctx.arc(
                                x + center,
                                ly,
                                dots.radius,
                                0.0,
                                std::f64::consts::TAU,
                            );
                            self.ctx.fill();
                        }
                        continue;
                    }
                    // 점선 ··· — round cap 으로 원형 점 표현 (한컴 동등).
                    // 두께·간격은 폰트 크기를 따른다 (svg.rs 와 같은 출처).
                    let (w, dash, gap) =
                        crate::renderer::render_tree::tab_dot_leader_stroke(font_size);
                    self.ctx.set_line_cap("round");
                    draw_line(&self.ctx, ly, w, &[dash, gap]);
                    self.ctx.set_line_cap("butt");
                }
                4 => draw_line(&self.ctx, ly, 0.5, &[6.0, 2.0, 1.0, 2.0]), // 일점쇄선
                5 => draw_line(&self.ctx, ly, 0.5, &[6.0, 2.0, 1.0, 2.0, 1.0, 2.0]), // 이점쇄선
                6 => draw_line(&self.ctx, ly, 0.5, &[8.0, 4.0]),           // 긴파선
                7 => {
                    // 원형점선 ●●●
                    let (w, dash, gap) = crate::renderer::render_tree::tab_circle_leader_stroke();
                    self.ctx.set_line_cap("round");
                    draw_line(&self.ctx, ly, w, &[dash, gap]);
                    self.ctx.set_line_cap("butt");
                }
                8 => {
                    // 이중실선
                    draw_line(&self.ctx, ly - 1.0, 0.3, &[]);
                    draw_line(&self.ctx, ly + 1.0, 0.3, &[]);
                }
                9 => {
                    // 얇고 굵은 이중선
                    draw_line(&self.ctx, ly - 1.2, 0.3, &[]);
                    draw_line(&self.ctx, ly + 0.8, 0.8, &[]);
                }
                10 => {
                    // 굵고 얇은 이중선
                    draw_line(&self.ctx, ly - 0.8, 0.8, &[]);
                    draw_line(&self.ctx, ly + 1.2, 0.3, &[]);
                }
                11 => {
                    // 얇고 굵고 얇은 삼중선
                    draw_line(&self.ctx, ly - 2.0, 0.3, &[]);
                    draw_line(&self.ctx, ly, 0.8, &[]);
                    draw_line(&self.ctx, ly + 2.0, 0.3, &[]);
                }
                _ => draw_line(&self.ctx, ly, 0.5, &[1.0, 2.0]), // 폴백: 점선
            }
            let _ = self.ctx.set_line_dash(&js_sys::Array::new());
            self.ctx.set_line_cap("butt");
        }
    }

    fn draw_rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        corner_radius: f64,
        style: &ShapeStyle,
    ) {
        self.draw_rect_with_gradient(x, y, w, h, corner_radius, style, None);
    }

    fn draw_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, style: &LineStyle) {
        self.draw_line_with_resolved_width(
            x1,
            y1,
            x2,
            y2,
            style,
            style.dash.canvas_width(style.width),
        );
    }

    fn draw_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, style: &ShapeStyle) {
        self.draw_ellipse_with_gradient(cx, cy, rx, ry, style, None);
    }

    fn draw_image(&mut self, data: &[u8], x: f64, y: f64, w: f64, h: f64) {
        self.draw_image_source(&image_cache::Source::new(data), x, y, w, h);
    }

    fn draw_path(&mut self, commands: &[PathCommand], style: &ShapeStyle) {
        self.draw_path_with_gradient(commands, style, None);
    }
}

#[cfg(target_arch = "wasm32")]
impl WebCanvasRenderer {
    fn draw_image_source(
        &mut self,
        source: &image_cache::Source<'_>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) {
        let data = source.bytes();
        if self.high_quality_images && metafile_print::draw(&self.ctx, data) {
            return;
        }
        let grid = if self.high_quality_images && data.starts_with(b"<svg") {
            self.ctx
                .get_transform()
                .ok()
                .filter(|m| m.b() == 0.0 && m.c() == 0.0)
                .and_then(|m| crate::paint::metafile_print::raster_grid(data, h * m.d()))
        } else {
            None
        };
        let adjusted = grid.as_deref().map(image_cache::Source::new);
        let source = adjusted.as_ref().unwrap_or(source);
        let data = source.bytes();
        let _sampling = self.image_sampling_scope(data, None, w, h);
        if self.high_quality_images
            && self.ctx.image_smoothing_enabled()
            && image_reduction::draw_metafile_surface(&self.ctx, data, (x, y, w, h))
        {
            return;
        }
        // 독립 Print의 장치 프레임이 표본을 소유하면 그 프레임을 먼저 재생한다.
        // 일반 비트맵 준비가 JPEG를 PNG로 바꾸면 프레임 선언까지 사라진다.
        // Native Skia와 같은 순서이며, 재생할 수 없는 변환은 기존 경로로 간다.
        if self.high_quality_images && self.ctx.image_smoothing_enabled() {
            if let Some(frame) = super::print_raster::PrintRasterFrame::read(data) {
                if let Some(canvas) = print_image_sampling::decoded_source(data) {
                    if cubic_reduction::draw_print_frame(&self.ctx, &canvas, frame) {
                        return;
                    }
                }
            }
        }
        if self.print_area_sampling
            && self.high_quality_images
            && print_image_sampling::draw_encoded(
                &self.ctx,
                data,
                (x, y, w, h),
                (self.width, self.height),
                self.scale,
            )
        {
            return;
        }
        let prepared = self.ctx.get_transform().ok().and_then(|matrix| {
            crate::renderer::bitmap_raster::prepare_bitmap(
                data,
                BoundingBox::new(x, y, w, h),
                [
                    matrix.a(),
                    matrix.b(),
                    matrix.c(),
                    matrix.d(),
                    matrix.e(),
                    matrix.f(),
                ],
                self.render_profile,
                self.bitmap_paper_grid,
            )
        });
        let (data, key, x, y, w, h) = match prepared.as_ref() {
            Some(prepared) => (
                prepared.bytes.as_slice(),
                image_cache::Source::new(&prepared.bytes).key(),
                prepared.bbox.x,
                prepared.bbox.y,
                prepared.bbox.width,
                prepared.bbox.height,
            ),
            None => (data, source.key(), x, y, w, h),
        };

        let decoded = cached_decoded_image_canvas(data, key);
        if let Some(canvas) = decoded {
            if self.high_quality_images
                && self.ctx.image_smoothing_enabled()
                && (super::image_resolver::png_sampling::print_bitmap_reconstruction(data)
                    || super::image_resolver::png_sampling::print_jpeg_transfer(data))
                && cubic_reduction::draw(
                    &self.ctx,
                    &canvas,
                    hash_bytes(data),
                    (x, y, w, h),
                    super::image_resolver::png_sampling::print_jpeg_transfer(data),
                    super::image_resolver::png_sampling::print_bitmap_reconstruction(data),
                )
            {
                return;
            }
            let _quality = image_reduction::ReductionQuality::for_source_window(
                &self.ctx,
                f64::from(canvas.width()),
                f64::from(canvas.height()),
                w,
                h,
            );
            let _coverage = image_coverage::DestinationCoverage::for_print(
                &self.ctx,
                (x, y, w, h),
                self.render_profile,
            );
            let _ = self
                .ctx
                .draw_image_with_html_canvas_element_and_dw_and_dh(&canvas, x, y, w, h);
            return;
        }

        if super::image_resolver::png_sampling::print_jpeg_transfer(data) {
            return;
        }

        if web_sys::window().is_none() {
            self.draw_viewport_browser_image(data, hash_bytes(data), [x, y, w, h], None);
            return;
        }

        if let Some(img) = browser_image(data, key) {
            if img.complete() && img.natural_width() > 0 {
                let _quality = image_reduction::ReductionQuality::for_source_window(
                    &self.ctx,
                    f64::from(img.natural_width()),
                    f64::from(img.natural_height()),
                    w,
                    h,
                );
                let _coverage = image_coverage::DestinationCoverage::for_print(
                    &self.ctx,
                    (x, y, w, h),
                    self.render_profile,
                );
                let _ = self
                    .ctx
                    .draw_image_with_html_image_element_and_dw_and_dh(&img, x, y, w, h);
            }
        } else {
            // Image 생성 실패 시 플레이스홀더
            self.ctx.set_fill_style_str("#eeeeee");
            self.ctx.fill_rect(x, y, w, h);
            self.ctx.set_stroke_style_str("#cccccc");
            self.ctx.stroke_rect(x, y, w, h);
        }
    }

    /// SVG is resolution independent. The browser must sample it on the actual destination
    /// grid (including the fractional translation and crop), just like drawImage(HTMLImageElement).
    fn draw_viewport_browser_image(
        &mut self,
        data: &[u8],
        source_key: u64,
        dst: [f64; 4],
        src: Option<[f64; 4]>,
    ) {
        use std::hash::{Hash, Hasher};
        let Ok(transform) = self.ctx.get_transform() else {
            return;
        };
        let [x, y, w, h] = dst;
        let matrix = [
            transform.a(),
            transform.b(),
            transform.c(),
            transform.d(),
            transform.e(),
            transform.f(),
        ];
        let Some(target) = self.ctx.canvas() else {
            return;
        };
        let xs = [x, x + w, x, x + w];
        let ys = [y, y, y + h, y + h];
        let device_x =
            std::array::from_fn::<_, 4, _>(|i| matrix[0] * xs[i] + matrix[2] * ys[i] + matrix[4]);
        let device_y =
            std::array::from_fn::<_, 4, _>(|i| matrix[1] * xs[i] + matrix[3] * ys[i] + matrix[5]);
        let bounds = |points: [f64; 4], limit: u32| {
            let start = (points.into_iter().fold(f64::INFINITY, f64::min).floor() - 1.0).max(0.0);
            let end = (points.into_iter().fold(f64::NEG_INFINITY, f64::max).ceil() + 1.0)
                .min(limit.into());
            (start, end - start)
        };
        let (left, width) = bounds(device_x, target.width());
        let (top, height) = bounds(device_y, target.height());
        if !(width > 0.0 && height > 0.0) {
            return;
        }
        let smoothing = self.ctx.image_smoothing_enabled();
        let quality_key = JsValue::from_str("imageSmoothingQuality");
        let quality = || {
            js_sys::Reflect::get(&self.ctx, &quality_key)
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| "low".to_owned())
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        source_key.hash(&mut hasher);
        for v in matrix
            .into_iter()
            .chain(dst)
            .chain(src.into_iter().flatten())
            .chain([width, height])
        {
            v.to_bits().hash(&mut hasher);
        }
        smoothing.hash(&mut hasher);
        quality().hash(&mut hasher);
        let key = hasher.finish();
        if let Some(surface) = VIEWPORT_IMAGES.with(|cache| cache.borrow().get(&key).cloned()) {
            let _coverage = image_coverage::DestinationCoverage::for_print(
                &self.ctx,
                (x, y, w, h),
                self.render_profile,
            );
            self.ctx.save();
            let _ = self.ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            let _ = self
                .ctx
                .draw_image_with_html_canvas_element(&surface, left, top);
            self.ctx.restore();
            return;
        }
        if self.browser_images.contains_key(&key) {
            return;
        }
        let (bytes, mime) = browser_image_source(data);
        let dimensions = src.map(|s| (s[2], s[3])).or_else(|| {
            super::metafile_geometry::svg_viewport(&bytes).or_else(|| {
                parse_image_dimensions_canvas(&bytes).map(|(w, h)| (w.into(), h.into()))
            })
        });
        let _quality = dimensions.map(|(sw, sh)| {
            image_reduction::ReductionQuality::for_source_window(&self.ctx, sw, sh, w, h)
        });
        let placement = serde_json::json!({
            "width": width as u32, "height": height as u32, "left": left as u32, "top": top as u32,
            "matrix": matrix, "dst": dst, "src": src, "smoothing": smoothing, "quality": quality()
        })
        .to_string();
        let bytes = crate::renderer::image_resolver::upright_jpeg(&bytes)
            .unwrap_or_else(|| bytes.into_owned());
        self.browser_images.insert(key, (mime, bytes, placement));
    }

    fn image_sampling_scope(
        &self,
        data: &[u8],
        source: Option<(f64, f64)>,
        w: f64,
        h: f64,
    ) -> Option<ImageSmoothingScope> {
        let declared = super::image_resolver::png_sampling::interpolation(data)?;
        let source = source.or_else(|| super::image_resolver::png_sampling::dimensions(data))?;
        let matrix = self.ctx.get_transform().ok()?;
        let selected = super::image_resolver::png_sampling::magnification(
            Some(declared),
            source,
            (
                w * matrix.a().hypot(matrix.b()),
                h * matrix.c().hypot(matrix.d()),
            ),
        )?;
        let previous = self.ctx.image_smoothing_enabled();
        self.ctx.set_image_smoothing_enabled(selected);
        Some(ImageSmoothingScope {
            context: self.ctx.clone(),
            previous,
        })
    }

    /// crop 영역만 표시하는 drawImage (9인자 버전)
    fn draw_image_cropped(
        &mut self,
        source: &image_cache::Source<'_>,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) {
        let data = source.bytes();
        // None/Zoom도 잘리지 않은 전체 source를 선택할 수 있다. 이 경우
        // 같은 draw_image 경로를 사용해 Native와 한 번만 축소한 결과를 공유한다.
        if let Some((width, height)) =
            crate::renderer::image_resolver::render_image_dimensions(data)
        {
            if sx == 0.0 && sy == 0.0 && sw == width && sh == height {
                self.draw_image_source(source, dx, dy, dw, dh);
                return;
            }
        }
        let _sampling = self.image_sampling_scope(data, Some((sw, sh)), dw, dh);
        // 잘린 창도 같은 Print 장치 격자에서 준비한다. 전체 그림 경로에
        // 다시 넘길 때 원본 crop을 재적용하거나 두 번 축소하지 않는다.
        if self.high_quality_images && self.ctx.image_smoothing_enabled() {
            let prepared = self.ctx.get_transform().ok().and_then(|matrix| {
                super::bitmap_raster::prepare_cropped_bitmap(
                    data,
                    BoundingBox::new(dx, dy, dw, dh),
                    [
                        matrix.a(),
                        matrix.b(),
                        matrix.c(),
                        matrix.d(),
                        matrix.e(),
                        matrix.f(),
                    ],
                    self.render_profile,
                    self.bitmap_paper_grid,
                    [sx, sy, sw, sh],
                )
            });
            if let Some(prepared) = prepared {
                let bbox = prepared.bbox;
                self.draw_image(
                    prepared.bytes.as_slice(),
                    bbox.x,
                    bbox.y,
                    bbox.width,
                    bbox.height,
                );
                return;
            }
        }
        // 선택한 원본 창을 유지한 채 전체 그림과 같은 축소 품질을 사용한다.
        let quality_context = self.ctx.clone();
        let _quality =
            image_reduction::ReductionQuality::for_source_window(&quality_context, sw, sh, dw, dh);
        let key = source.key();

        let decoded = cached_decoded_image_canvas(data, key);
        if let Some(canvas) = decoded {
            if self.print_area_sampling
                && self.high_quality_images
                && sx == 0.0
                && sy == 0.0
                && sw == f64::from(canvas.width())
                && sh == f64::from(canvas.height())
                && print_image_sampling::draw(
                    &self.ctx,
                    &canvas,
                    (dx, dy, dw, dh),
                    (self.width, self.height),
                    self.scale,
                )
            {
                return;
            }
            let _coverage = image_coverage::DestinationCoverage::for_print(
                &self.ctx,
                (dx, dy, dw, dh),
                self.render_profile,
            );
            let _ = self
                .ctx
                .draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                    &canvas, sx, sy, sw, sh, dx, dy, dw, dh,
                );
            return;
        }

        if super::image_resolver::png_sampling::print_jpeg_transfer(data) {
            return;
        }

        if web_sys::window().is_none() {
            self.draw_viewport_browser_image(
                data,
                hash_bytes(data),
                [dx, dy, dw, dh],
                Some([sx, sy, sw, sh]),
            );
            return;
        }

        if let Some(img) = browser_image(data, key) {
            if img.complete() && img.natural_width() > 0 {
                let _coverage = image_coverage::DestinationCoverage::for_print(
                    &self.ctx,
                    (dx, dy, dw, dh),
                    self.render_profile,
                );
                let _ = self
                    .ctx
                    .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                        &img, sx, sy, sw, sh, dx, dy, dw, dh,
                    );
            }
        }
    }

    // When no installed face covers a sign, Canvas may use the primary face's
    // empty .notdef even if a declared fallback has a visible missing glyph.
    fn visible_fallback_font(&self, text: &str, style: &TextStyle) -> Option<String> {
        // A mapped glyph may intentionally be empty. A verified owner keeps it.
        if self.legacy_font_outlines.as_ref().is_some_and(|fonts| {
            fonts
                .pua_coverage
                .text_faces
                .select(
                    &super::canvas_text_font::family_chain(style),
                    text,
                    style.is_visually_bold(),
                    style.italic,
                )
                .is_some_and(|face| face.predecessors_known)
        }) {
            return None;
        }
        let ctx = &self.ctx;
        let active = ctx.font();
        let (prefix, _) = active.split_once("px ")?;
        let families = super::internal_font_family_members(&style.font_family);
        ctx.save();
        let result = families
            .into_iter()
            .skip(1)
            .map(super::css_single_quoted_font_family)
            .chain(std::iter::once(String::from("sans-serif")))
            .find_map(|family| {
                let descriptor = format!("{prefix}px {family}");
                ctx.set_font(&descriptor);
                let metrics = ctx.measure_text(text).ok()?;
                (metrics.actual_bounding_box_left() + metrics.actual_bounding_box_right() > 0.0)
                    .then_some(descriptor)
            });
        ctx.restore();
        result
    }

    fn fill_positioned_text(
        ctx: &web_sys::CanvasRenderingContext2d,
        text: &str,
        x: f64,
        y: f64,
        style: &TextStyle,
        font_size: f64,
        print_stroke_adjustment: bool,
    ) {
        if let Some(explicit) = style.text_paint {
            ctx.save();
            let opacity = ctx.global_alpha();
            if explicit.paint.fill {
                ctx.set_global_alpha(opacity * f64::from(explicit.paint.fill_alpha) / 255.0);
                let _ = ctx.fill_text(text, x, y);
            }
            ctx.set_global_alpha(opacity * f64::from(explicit.paint.stroke_alpha) / 255.0);
            ctx.set_stroke_style_str(&color_to_css(explicit.paint.stroke_color));
            let width = if explicit.width == 0.0 {
                ctx.get_transform()
                    .ok()
                    .and_then(|m| super::raster_stroke::minimum_width([m.a(), m.b(), m.c(), m.d()]))
                    .unwrap_or(1.0)
            } else {
                explicit.width
            };
            ctx.set_line_width(width);
            ctx.set_line_join(match explicit.paint.line_join {
                1 => "round",
                2 => "bevel",
                _ => "miter",
            });
            ctx.set_miter_limit(f64::from(explicit.paint.miter_limit_milli) / 1000.0);
            let _ = ctx.stroke_text(text, x, y);
            ctx.restore();
            return;
        }
        let _ = ctx.fill_text(text, x, y);
        if let Some(width) = super::faux_bold_stroke_width(style, font_size) {
            let width = ctx.get_transform().ok().map_or(width, |space| {
                faux_bold_outline::width_for_profile(width, &space, print_stroke_adjustment)
            });
            ctx.save();
            ctx.set_stroke_style_str(&color_to_css(style.color));
            ctx.set_line_width(width);
            let _ = ctx.stroke_text(text, x, y);
            ctx.restore();
        }
    }

    /// 텍스트 변형 효과 렌더링 (외곽선/그림자/양각/음각)
    fn draw_text_with_effects(
        &self,
        clusters: &[(usize, String)],
        symbol_sources: Option<&[char]>,
        char_positions: &[f64],
        visual_positions: Option<&super::text_direction::VisualTextPositions<'_>>,
        x: f64,
        y: f64,
        style: &TextStyle,
        font_size: f64,
        ratio: f64,
        has_ratio: bool,
        font: &str,
        old_hangul_font: &str,
    ) {
        let text_color_css = color_to_css(style.color);

        // 클러스터 단위로 fill/stroke 하는 헬퍼 클로저
        let render_pass = |ctx: &web_sys::CanvasRenderingContext2d,
                           dx: f64,
                           dy: f64,
                           fill_color: &str,
                           stroke: bool,
                           stroke_color: &str,
                           line_width: f64| {
            ctx.set_fill_style_str(fill_color);
            let faux_width = super::faux_bold_stroke_width(style, font_size);
            let paint_stroke = stroke || faux_width.is_some();
            if paint_stroke {
                ctx.set_stroke_style_str(if stroke { stroke_color } else { fill_color });
                ctx.set_line_width(if stroke {
                    line_width
                } else {
                    let width = faux_width.unwrap_or(0.0);
                    ctx.get_transform().ok().map_or(width, |space| {
                        faux_bold_outline::width_for_profile(
                            width,
                            &space,
                            self.print_stroke_adjustment,
                        )
                    })
                });
            }
            let mut run_font_selected = false;
            for (char_idx, cluster_str) in clusters {
                let painted = visual_positions
                    .map(|p| p.mirrored(cluster_str, *char_idx))
                    .unwrap_or(std::borrow::Cow::Borrowed(cluster_str.as_str()));
                let cs = painted.as_ref();
                if super::text_glyph_visibility::is_nonprinting_cluster(cs) {
                    continue;
                }
                if cs.chars().count() == 1
                    && cs.chars().next().and_then(super::enclosed_pua).is_some()
                {
                    continue;
                }
                // A supplied face or old Hangul replaces the current font.
                let was_selected = std::mem::take(&mut run_font_selected);
                let source_glyph = self.source_glyph(cs, style).map(|ch| ch.to_string());
                let glyph_text = source_glyph.as_deref().unwrap_or(cs);
                let supplied = super::measured_glyph_supplier::canvas_paint(style, glyph_text);
                let paint_style = supplied.as_ref().map_or(style, |(paint, _)| paint);
                if let Some((_, descriptor)) = &supplied {
                    ctx.set_font(descriptor);
                } else if source_glyph.is_none() && super::contains_old_hangul_jamo(glyph_text) {
                    ctx.set_font(old_hangul_font);
                } else {
                    if !was_selected {
                        ctx.set_font(font);
                    }
                    run_font_selected = !style.italic;
                }
                if super::supplemental_metrics::canvas_measured_descriptor(style, glyph_text)
                    .is_some_and(|descriptor| descriptor != ctx.font())
                {
                    self.metric_descriptor_mismatch.set(true);
                }
                let synthetic_italic = !(source_glyph.is_none()
                    && super::contains_old_hangul_jamo(glyph_text))
                    && self.prepare_italic_font(glyph_text, paint_style, font_size);
                if cs.starts_with(|c: char| c < '\u{0020}' && !matches!(c, '\t' | '\n' | '\r')) {
                    continue;
                }
                let char_x = x
                    + visual_positions
                        .and_then(|positions| {
                            positions.span_origin(*char_idx, *char_idx + cs.chars().count())
                        })
                        .unwrap_or(char_positions[*char_idx])
                    + dx;
                let char_y = y + dy;

                if implicit_symbol::paint(
                    ctx,
                    symbol_sources,
                    *char_idx,
                    style,
                    char_x,
                    char_y,
                    stroke,
                ) {
                    continue;
                }

                if cs == "․"
                    && middle_dot::paint_onepoint(ctx, style, font_size, char_x, char_y, stroke)
                {
                    continue;
                }
                if cs == "\u{00B7}" {
                    middle_dot::paint(
                        ctx,
                        char_positions,
                        *char_idx,
                        char_x,
                        char_y,
                        font_size,
                        stroke,
                    );
                    continue;
                }

                // 외곽선 pass가 아닌 합성 굵기는 본문과 같은 윤곽 fill+stroke로 그린다(#8430).
                let stroke_space = (!stroke && faux_width.is_some())
                    .then(|| ctx.get_transform().ok())
                    .flatten();
                ctx.save();
                ctx.translate(char_x, char_y).unwrap_or(());
                if has_ratio || synthetic_italic {
                    ctx.scale(ratio, 1.0).unwrap_or(());
                    self.apply_synthetic_italic(synthetic_italic);
                }
                // 준비된 연속 그림자는 본체와 각 그림자 pass에 같은 글리프 윤곽을 쓴다.
                // 확인된 실제 공급 face가 없으면 기존 Canvas 문자 경로가 그린다.
                let continuous_outline = self.render_profile == crate::paint::RenderProfile::Print
                    && style.shadow_type == 2
                    && style.continuous_shadow.is_some()
                    && !paint_stroke
                    && self.draw_hft_outline(glyph_text, paint_style, font_size);
                let outlined = continuous_outline
                    || stroke_space.as_ref().is_some_and(|space| {
                        self.draw_faux_bold_outline_with_color(
                            glyph_text,
                            paint_style,
                            font_size,
                            space,
                            fill_color,
                        )
                    });
                if !outlined {
                    let _ = ctx.fill_text(glyph_text, 0.0, 0.0);
                    if paint_stroke {
                        let _ = ctx.stroke_text(glyph_text, 0.0, 0.0);
                    }
                }
                ctx.restore();
            }
        };

        // 양각/음각 (상호 배타적, 다른 효과보다 우선)
        if let Some(relief) =
            crate::paint::text_relief::passes(style.emboss, style.engrave, font_size)
        {
            for (offset, color) in relief {
                render_pass(
                    &self.ctx,
                    offset,
                    offset,
                    &color_to_css(color),
                    false,
                    "",
                    0.0,
                );
            }
            render_pass(&self.ctx, 0.0, 0.0, &text_color_css, false, "", 0.0);
            return;
        }

        // 그림자 (원본 아래에 그림자색으로 오프셋 렌더)
        if style.shadow_type > 0 {
            let shadow_css = color_to_css(style.shadow_color);
            for [dx, dy] in crate::paint::text_shadow::offsets(style) {
                render_pass(&self.ctx, dx, dy, &shadow_css, false, "", 0.0);
            }
        }

        // 외곽선: 채우지 않고 SVG와 같은 굵기·반복 구간으로 윤곽만 긋는다.
        if let Some((line_width, intervals)) =
            super::stroke_pattern::char_outline_stroke(style.outline_type)
        {
            let pattern = js_sys::Array::new();
            for value in intervals {
                pattern.push(&JsValue::from_f64(value));
            }
            self.ctx.save();
            let _ = self.ctx.set_line_dash(&pattern);
            self.ctx.set_line_cap("round");
            self.ctx.set_line_join("round");
            // 장치 한 칸보다 가는 pen은 다른 선과 같이 한 칸으로 올린다. 반복 구간은 그대로다.
            self.ctx.set_line_width(line_width);
            self.floor_line_width_to_device();
            let line_width = self.ctx.line_width();
            render_pass(
                &self.ctx,
                0.0,
                0.0,
                "transparent",
                true,
                &text_color_css,
                line_width,
            );
            self.ctx.restore();
        } else {
            // 일반 텍스트 (그림자 위에 원본)
            render_pass(&self.ctx, 0.0, 0.0, &text_color_css, false, "", 0.0);
        }
    }

    /// CanvasKit의 missing-glyph 경로와 같은 합성 PUA 기호 벡터 폴백.
    fn draw_enclosed_pua(
        &self,
        glyph: super::EnclosedPua,
        x: f64,
        baseline_y: f64,
        style: &TextStyle,
        font_size: f64,
    ) {
        let inner_text = glyph.inner_text();
        if let Some(g) = super::enclosed_pua_geometry::geometry(glyph, font_size) {
            let color = color_to_css(style.color);
            let family = format!(
                "{},{}",
                super::enclosed_pua_geometry::inner_faces(glyph)
                    .iter()
                    .map(|face| format!("'{face}'"))
                    .collect::<Vec<_>>()
                    .join(","),
                super::canvas_text_font::family_chain(style)
            );
            self.ctx.save();
            self.ctx.set_stroke_style_str(&color);
            self.ctx.set_fill_style_str(&color);
            self.ctx.set_line_width(g.stroke_width);
            match g.frame_shape {
                super::enclosed_pua_geometry::FrameShape::Rect => self.ctx.stroke_rect(
                    x + g.frame_x,
                    baseline_y + g.frame_y,
                    g.frame_width,
                    g.frame_height,
                ),
                super::enclosed_pua_geometry::FrameShape::Ellipse => {
                    self.ctx.begin_path();
                    let _ = self.ctx.ellipse(
                        x + g.frame_x + g.frame_width / 2.0,
                        baseline_y + g.frame_y + g.frame_height / 2.0,
                        g.frame_width / 2.0,
                        g.frame_height / 2.0,
                        0.0,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    self.ctx.stroke();
                }
            }
            let _ = self.ctx.transform(
                g.inner_scale_x,
                0.0,
                0.0,
                g.inner_scale_y,
                x + g.inner_x,
                baseline_y + g.inner_y,
            );
            self.ctx.set_font(&format!("{font_size}px {family}"));
            self.ctx.set_text_align("left");
            self.ctx.set_text_baseline("alphabetic");
            let _ = self.ctx.fill_text(&inner_text, 0.0, 0.0);
            self.ctx.restore();
            return;
        }
        let box_size = (font_size * 0.72).max(1.0);
        let box_y = baseline_y - font_size * 0.76;
        let color = color_to_css(style.color);
        let font_weight = if style.is_visually_bold() {
            "bold "
        } else {
            ""
        };
        let font_style = super::text_italic::css_prefix(style.italic);
        let font_family = super::canvas_text_font::family_chain(style);
        let number_font_size = (font_size * 0.5).max(1.0);

        self.ctx.save();
        self.ctx.set_stroke_style_str(&color);
        self.ctx.set_fill_style_str(&color);
        self.ctx.set_line_width((font_size * 0.04).max(0.6));
        self.ctx.stroke_rect(x, box_y, box_size, box_size);
        self.ctx.set_font(&format!(
            "{}{}{:.3}px {}",
            font_style, font_weight, number_font_size, font_family
        ));
        self.ctx.set_text_align("center");
        self.ctx.set_text_baseline("alphabetic");
        let _ = self
            .ctx
            .fill_text(&inner_text, x + box_size / 2.0, box_y + box_size * 0.72);
        self.ctx.restore();
    }

    /// 글자겹침(CharOverlap)을 Canvas 2D로 렌더링한다.
    fn draw_char_overlap(
        &mut self,
        text: &str,
        style: &TextStyle,
        overlap: &CharOverlapInfo,
        bbox_x: f64,
        bbox_y: f64,
        bbox_w: f64,
        bbox_h: f64,
    ) {
        if overlap.empty_ink {
            return;
        }
        let font_size = style.effective_font_size();
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            return;
        }

        // PUA 다자리 숫자 디코딩 시도
        if let Some(number_str) = decode_pua_overlap_number(&chars) {
            let mut overlap = overlap.clone();
            if overlap.border_type == 0 {
                overlap.border_type = pua_overlap_number_border(&chars);
            }
            self.draw_char_overlap_combined(
                style,
                &overlap,
                &number_str,
                bbox_x,
                bbox_y,
                bbox_w,
                bbox_h,
            );
            return;
        }

        // Canvas 상태 보존
        self.ctx.save();

        // 일반 CharOverlap 처리. 디코딩되지 않는 다중 PUA 조합도 한 컨트롤 안에서
        // 같은 중심에 겹쳐 그린다. table-vpos-01의 10/11/12 마커는
        // U+F02BA + U+F02C3/C4/C5 조합으로 저장된다.
        let box_size = font_size;
        let boxed_pua = boxed_pua_char_overlap_semantics(&chars, overlap.border_type);
        let effective_border = boxed_pua
            .map(|(_, border_type)| border_type)
            .unwrap_or(overlap.border_type);

        let is_reversed = effective_border == 2 || effective_border == 4;
        let is_circle = effective_border == 1 || effective_border == 2;
        let is_rect = effective_border == 3 || effective_border == 4;

        // charSz 는 "테두리 내부" 글자 비율이므로 테두리를 안 그리면 적용하지 않는다 (#4085).
        let size_ratio = char_overlap_size_ratio(effective_border, overlap.inner_char_size);
        let inner_font_size = font_size * size_ratio;

        // 동그라미 테두리 색 = 글자색 (한컴 정합). reversed는 기존대로 검정 채움.
        let glyph_color = color_to_css(style.color);
        let fill_color = if is_reversed { "#000000" } else { "none" };
        let stroke_color: &str = if is_reversed { "#000000" } else { &glyph_color };
        let text_color = if is_reversed {
            "#FFFFFF".to_string()
        } else {
            glyph_color.clone()
        };

        let font_family = super::canvas_text_font::family_chain(style);
        let font_weight = if style.is_visually_bold() {
            "bold "
        } else {
            ""
        };
        let font_style_str = super::text_italic::css_prefix(style.italic);
        let font = format!(
            "{}{}{:.3}px {}",
            font_style_str, font_weight, inner_font_size, font_family
        );

        if chars.len() > 1 {
            let cx = bbox_x + bbox_w / 2.0;
            let cy = bbox_y + bbox_h - box_size / 2.0;

            if is_circle {
                let ry = box_size / 2.0;
                let rx = ry * 0.85;
                self.ctx.begin_path();
                let _ = self
                    .ctx
                    .ellipse(cx, cy, rx, ry, 0.0, 0.0, std::f64::consts::TAU);
                if is_reversed {
                    self.ctx.set_fill_style_str(fill_color);
                    self.ctx.fill();
                }
                self.ctx.set_stroke_style_str(stroke_color);
                self.ctx.set_line_width(0.8);
                self.ctx.stroke();
            } else if is_rect {
                let rx = cx - box_size / 2.0;
                let ry = cy - box_size / 2.0;
                if is_reversed {
                    self.ctx.set_fill_style_str(fill_color);
                    self.ctx.fill_rect(rx, ry, box_size, box_size);
                }
                self.ctx.set_stroke_style_str(stroke_color);
                self.ctx.set_line_width(0.8);
                self.ctx.stroke_rect(rx, ry, box_size, box_size);
            }

            self.ctx.set_font(&font);
            self.ctx.set_fill_style_str(&text_color);
            self.ctx.set_text_align("center");
            self.ctx.set_text_baseline("middle");

            for ch in chars.iter() {
                let display_str = char_overlap_display_text(*ch, is_circle || is_rect);
                let _ = self.ctx.fill_text(&display_str, cx, cy);
            }

            self.ctx.restore();
            return;
        }

        for (i, ch) in chars.iter().enumerate() {
            let display_str = if let Some((number, _)) = boxed_pua {
                number.to_string()
            } else {
                char_overlap_display_text(*ch, is_circle || is_rect)
            };

            let cx = bbox_x + i as f64 * box_size + box_size / 2.0;
            let cy = bbox_y + bbox_h - box_size / 2.0;

            if is_circle {
                // 세로로 긴 타원 (한컴 정합, rx=ry*0.85)
                let ry = box_size / 2.0;
                let rx = ry * 0.85;
                self.ctx.begin_path();
                let _ = self
                    .ctx
                    .ellipse(cx, cy, rx, ry, 0.0, 0.0, std::f64::consts::TAU);
                if is_reversed {
                    self.ctx.set_fill_style_str(fill_color);
                    self.ctx.fill();
                }
                self.ctx.set_stroke_style_str(stroke_color);
                self.ctx.set_line_width(0.8);
                self.ctx.stroke();
            } else if is_rect {
                let rx = cx - box_size / 2.0;
                let ry = cy - box_size / 2.0;
                if is_reversed {
                    self.ctx.set_fill_style_str(fill_color);
                    self.ctx.fill_rect(rx, ry, box_size, box_size);
                }
                self.ctx.set_stroke_style_str(stroke_color);
                self.ctx.set_line_width(0.8);
                self.ctx.stroke_rect(rx, ry, box_size, box_size);
            }

            self.ctx.set_font(&font);
            self.ctx.set_fill_style_str(&text_color);
            self.ctx.set_text_align("center");
            self.ctx.set_text_baseline("middle");
            let _ = self.ctx.fill_text(&display_str, cx, cy);
        }

        self.ctx.restore();
    }

    /// PUA 다자리 숫자를 하나의 도형 안에 합쳐서 Canvas 렌더링
    fn draw_char_overlap_combined(
        &mut self,
        style: &TextStyle,
        overlap: &CharOverlapInfo,
        number_str: &str,
        bbox_x: f64,
        bbox_y: f64,
        bbox_w: f64,
        bbox_h: f64,
    ) {
        let font_size = style.effective_font_size();
        let box_size = font_size;

        self.ctx.save();

        let effective_border = if overlap.border_type == 0 {
            1u8
        } else {
            overlap.border_type
        };
        let is_reversed = effective_border == 2 || effective_border == 4;
        let is_circle = effective_border == 1 || effective_border == 2;
        let is_rect = effective_border == 3 || effective_border == 4;

        // draw_char_overlap와 동일 규칙. 여기서는 effective_border 가 0이 아니므로
        // (border_type=0 → 원형 승격) 축소 게이트에 걸리지 않는다 (#4085).
        let size_ratio = char_overlap_size_ratio(effective_border, overlap.inner_char_size);
        let inner_font_size = font_size * size_ratio;

        let glyph_color = color_to_css(style.color);
        let fill_color = if is_reversed { "#000000" } else { "none" };
        let stroke_color: &str = if is_reversed { "#000000" } else { &glyph_color };
        let text_color = if is_reversed {
            "#FFFFFF".to_string()
        } else {
            glyph_color.clone()
        };

        let font_family = super::canvas_text_font::family_chain(style);

        let cx = bbox_x + box_size / 2.0;
        let cy = bbox_y + bbox_h - box_size / 2.0;

        // 도형 렌더링 — 세로로 긴 타원 (한컴 정합, rx=ry*0.85)
        if is_circle {
            let ry = box_size / 2.0;
            let rx = ry * 0.85;
            self.ctx.begin_path();
            let _ = self
                .ctx
                .ellipse(cx, cy, rx, ry, 0.0, 0.0, std::f64::consts::TAU);
            if is_reversed {
                self.ctx.set_fill_style_str(fill_color);
                self.ctx.fill();
            }
            self.ctx.set_stroke_style_str(stroke_color);
            self.ctx.set_line_width(0.8);
            self.ctx.stroke();
        } else if is_rect {
            let rx = cx - box_size / 2.0;
            let ry = cy - box_size / 2.0;
            if is_reversed {
                self.ctx.set_fill_style_str(fill_color);
                self.ctx.fill_rect(rx, ry, box_size, box_size);
            }
            self.ctx.set_stroke_style_str(stroke_color);
            self.ctx.set_line_width(0.8);
            self.ctx.stroke_rect(rx, ry, box_size, box_size);
        }

        // 장평 조절: 숫자 자릿수에 따라 scaleX로 폭 압축
        let digit_count = number_str.len();
        let scale_x = if digit_count > 1 {
            0.7 / digit_count as f64 * 2.0
        } else {
            1.0
        };

        let font_weight = if style.is_visually_bold() {
            "bold "
        } else {
            ""
        };
        let font_style_str = super::text_italic::css_prefix(style.italic);
        let font = format!(
            "{}{}{:.3}px {}",
            font_style_str, font_weight, inner_font_size, font_family
        );

        self.ctx.set_font(&font);
        self.ctx.set_fill_style_str(&text_color);
        self.ctx.set_text_align("center");
        self.ctx.set_text_baseline("middle");

        // 다자리 숫자는 baseline을 살짝 올려 시각적 중앙 맞춤
        let text_y = cy - font_size * 0.08;
        if scale_x < 1.0 {
            self.ctx.save();
            let _ = self.ctx.translate(cx, text_y);
            let _ = self.ctx.scale(scale_x, 1.0);
            let _ = self.ctx.fill_text(number_str, 0.0, 0.0);
            self.ctx.restore();
        } else {
            let _ = self.ctx.fill_text(number_str, cx, text_y);
        }

        self.ctx.restore();
    }

    /// 공통 위 밑줄 기하를 그대로 그린다. 선 끝·파선의 원점도 공통 결과를 따른다.
    fn draw_top_underline_canvas(
        &self,
        x1: f64,
        baseline: f64,
        x2: f64,
        color: &str,
        geometry: &super::text_decoration::TopUnderlineGeometry,
        phase_delta: f64,
    ) {
        if x2 <= x1 {
            return;
        }
        self.ctx.save();
        self.ctx.set_line_dash_offset(geometry.phase + phase_delta);
        self.ctx.set_line_cap("butt");
        for stroke in &geometry.strokes {
            let y = baseline + stroke.offset;
            self.draw_single_canvas_line(x1, y, x2, y, color, stroke.width, &stroke.dash);
        }
        if let Some(dot) = &geometry.dots {
            self.ctx.set_line_cap("round");
            let y = baseline + dot.offset;
            self.draw_single_canvas_line(x1, y, x2, y, color, 2.0 * dot.radius, &[0.0, dot.step]);
        }
        self.ctx.restore();
    }

    /// 선 모양(shape)에 따라 Canvas 라인을 그린다.
    fn draw_line_shape_canvas(&self, x1: f64, y1: f64, x2: f64, y2: f64, color: &str, shape: u8) {
        match shape {
            7 => {
                // 이중선
                self.draw_single_canvas_line(x1, y1 - 1.0, x2, y2 - 1.0, color, 0.7, &[]);
                self.draw_single_canvas_line(x1, y1 + 1.0, x2, y2 + 1.0, color, 0.7, &[]);
            }
            8 => {
                // 가는+굵은 이중선
                self.draw_single_canvas_line(x1, y1 - 1.2, x2, y2 - 1.2, color, 0.5, &[]);
                self.draw_single_canvas_line(x1, y1 + 0.8, x2, y2 + 0.8, color, 1.2, &[]);
            }
            9 => {
                // 굵은+가는 이중선
                self.draw_single_canvas_line(x1, y1 - 0.8, x2, y2 - 0.8, color, 1.2, &[]);
                self.draw_single_canvas_line(x1, y1 + 1.2, x2, y2 + 1.2, color, 0.5, &[]);
            }
            10 => {
                // 삼중선
                self.draw_single_canvas_line(x1, y1 - 1.5, x2, y2 - 1.5, color, 0.5, &[]);
                self.draw_single_canvas_line(x1, y1, x2, y2, color, 0.5, &[]);
                self.draw_single_canvas_line(x1, y1 + 1.5, x2, y2 + 1.5, color, 0.5, &[]);
            }
            11 => {
                // 물결선
                self.draw_wave_canvas(x1, y1, x2, color, 0.7, 1.5, 6.0);
            }
            12 => {
                // 이중물결선
                self.draw_wave_canvas(x1, y1 - 1.0, x2, color, 0.5, 1.2, 6.0);
                self.draw_wave_canvas(x1, y1 + 1.0, x2, color, 0.5, 1.2, 6.0);
            }
            _ => {
                // 0=실선, 1=파선, 2=점선, 3=일점쇄선, 4=이점쇄선, 5=긴파선, 6=원형점선
                let dash: &[f64] = match shape {
                    1 => &[3.0, 3.0],
                    2 => &[1.0, 2.0],
                    3 => &[6.0, 2.0, 1.0, 2.0],
                    4 => &[6.0, 2.0, 1.0, 2.0, 1.0, 2.0],
                    5 => &[8.0, 4.0],
                    6 => &[0.1, 2.5],
                    _ => &[],
                };
                if shape == 6 {
                    self.ctx.set_line_cap("round");
                }
                self.draw_single_canvas_line(x1, y1, x2, y2, color, 1.0, dash);
                if shape == 6 {
                    self.ctx.set_line_cap("butt");
                }
            }
        }
    }

    fn draw_wave_canvas(
        &self,
        x1: f64,
        y1: f64,
        x2: f64,
        color: &str,
        width: f64,
        wave_h: f64,
        wave_w: f64,
    ) {
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx.move_to(x1, y1);
        let mut cx = x1;
        let mut up = true;
        while cx < x2 {
            let next = (cx + wave_w).min(x2);
            let cy = if up { y1 - wave_h } else { y1 + wave_h };
            self.ctx.quadratic_curve_to((cx + next) / 2.0, cy, next, y1);
            cx = next;
            up = !up;
        }
        self.ctx.set_stroke_style_str(color);
        self.ctx.set_line_width(width);
        self.ctx.stroke();
        self.ctx.restore();
    }

    fn draw_single_canvas_line(
        &self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: &str,
        width: f64,
        dash: &[f64],
    ) {
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx.move_to(x1, y1);
        self.ctx.line_to(x2, y2);
        self.ctx.set_stroke_style_str(color);
        self.ctx.set_line_width(width);
        if !dash.is_empty() {
            let arr = js_sys::Array::new();
            for &d in dash {
                arr.push(&JsValue::from(d));
            }
            self.ctx.set_line_dash(&arr).ok();
        }
        self.ctx.stroke();
        self.ctx.restore();
    }
}

#[cfg(target_arch = "wasm32")]
impl WebCanvasRenderer {
    /// 이미지를 fill_mode에 따라 렌더링한다.
    fn draw_image_with_fill_mode(
        &mut self,
        data: &[u8],
        bbox: &super::render_tree::BoundingBox,
        fill_mode: Option<ImageFillMode>,
        original_size: Option<(f64, f64)>,
        crop: Option<(i32, i32, i32, i32)>,
        original_size_hu: Option<(u32, u32)>,
    ) {
        let source = image_cache::Source::new(data);
        let mode = fill_mode.unwrap_or(ImageFillMode::FitToSize);
        let is_wmf = detect_image_mime_type(data) == "image/x-wmf";
        let image_size = if is_wmf {
            // 실제 표시되는 SVG와 동일한 viewport를 source rect에 사용한다.
            // 로드된 이미지가 있으면 변환을 반복하지 않는다.
            let cached = IMAGE_CACHE
                .with(|cache| cache.borrow_mut().get(source.key()).map(|slot| slot.image));
            cached
                .filter(|img| img.complete() && img.natural_width() > 0 && img.natural_height() > 0)
                .map(|img| {
                    (
                        f64::from(img.natural_width()),
                        f64::from(img.natural_height()),
                    )
                })
                .or_else(|| {
                    crate::renderer::svg::convert_wmf_to_svg(data)
                        .and_then(|svg| super::metafile_geometry::svg_viewport(&svg))
                })
        } else {
            parse_image_dimensions_canvas(data)
                .map(|(w, h)| (f64::from(w), f64::from(h)))
                .or_else(|| {
                    (detect_image_mime_type(data) == "image/svg+xml")
                        .then(|| super::metafile_geometry::svg_viewport(data))
                        .flatten()
                })
        };
        let original_size_hu = if is_wmf {
            super::metafile_geometry::wmf_crop_reference(original_size_hu, Some(data), crop)
        } else {
            original_size_hu
        };
        match mode {
            // [#7235] 채우기 유형 15(NONE)도 종횡비를 지켜 영역에 맞춘다.
            ImageFillMode::Zoom | ImageFillMode::None => {
                let (img_w, img_h) = match image_size {
                    Some((w, h)) if w > 0.0 && h > 0.0 => (w, h),
                    _ => {
                        self.draw_image_source(&source, bbox.x, bbox.y, bbox.width, bbox.height);
                        return;
                    }
                };
                let (sx, sy, sw, sh) = crop
                    .map(|rect| {
                        crate::renderer::svg::compute_image_crop_src(
                            rect,
                            original_size_hu,
                            img_w,
                            img_h,
                        )
                    })
                    .unwrap_or((0.0, 0.0, img_w, img_h));
                let scale = (bbox.width / sw).min(bbox.height / sh);
                let w = sw * scale;
                let h = sh * scale;
                let x = bbox.x + (bbox.width - w) / 2.0;
                let y = bbox.y + (bbox.height - h) / 2.0;
                self.ctx.save();
                self.ctx.begin_path();
                self.ctx.rect(bbox.x, bbox.y, bbox.width, bbox.height);
                self.ctx.clip();
                self.draw_image_cropped(&source, sx, sy, sw, sh, x, y, w, h);
                self.ctx.restore();
            }
            ImageFillMode::FitToSize | ImageFillMode::Total => {
                // crop이 있으면 source rect 기반 drawImage 사용
                if let Some(crop_rect) = crop {
                    if let Some((img_w, img_h)) = image_size {
                        let (src_x, src_y, src_w, src_h) =
                            crate::renderer::svg::compute_image_crop_src(
                                crop_rect,
                                original_size_hu,
                                img_w,
                                img_h,
                            );
                        let is_cropped = !crate::renderer::svg::image_source_is_full(
                            (src_x, src_y, src_w, src_h),
                            img_w,
                            img_h,
                        );
                        if is_cropped {
                            self.draw_image_cropped(
                                &source,
                                src_x,
                                src_y,
                                src_w,
                                src_h,
                                bbox.x,
                                bbox.y,
                                bbox.width,
                                bbox.height,
                            );
                            return;
                        }
                    }
                }
                self.draw_image_source(&source, bbox.x, bbox.y, bbox.width, bbox.height);
            }
            _ => {
                // 원본 크기: HWP shape_attr 기반(우선) 또는 이미지 픽셀 크기(폴백)
                let (img_width, img_height) = if let Some((ow, oh)) = original_size {
                    (ow, oh)
                } else {
                    match parse_image_dimensions_canvas(data) {
                        Some((w, h)) => (w as f64, h as f64),
                        None => {
                            // 크기 파싱 실패 시 전체 채우기로 폴백
                            self.draw_image_source(
                                &source,
                                bbox.x,
                                bbox.y,
                                bbox.width,
                                bbox.height,
                            );
                            return;
                        }
                    }
                };

                // 정렬 배치 사각형: 넘치는 축은 영역 크기로 줄인다(모든 출력 경로 공용).
                let (ix, iy, placed_width, placed_height) =
                    super::image_geometry::aligned_image_fill_rect(
                        mode,
                        (bbox.x, bbox.y, bbox.width, bbox.height),
                        (img_width, img_height),
                    );

                // Canvas에서 클리핑 적용
                self.ctx.save();
                self.ctx.begin_path();
                self.ctx.rect(bbox.x, bbox.y, bbox.width, bbox.height);
                self.ctx.clip();

                match mode {
                    ImageFillMode::TileAll => {
                        // 바둑판식으로-모두: 전체 타일링
                        let mut ty = bbox.y;
                        while ty < bbox.y + bbox.height {
                            let mut tx = bbox.x;
                            while tx < bbox.x + bbox.width {
                                self.draw_image_source(&source, tx, ty, img_width, img_height);
                                tx += img_width;
                            }
                            ty += img_height;
                        }
                    }
                    ImageFillMode::TileHorzTop | ImageFillMode::TileHorzBottom => {
                        let ty = if mode == ImageFillMode::TileHorzTop {
                            bbox.y
                        } else {
                            bbox.y + bbox.height - img_height
                        };
                        let mut tx = bbox.x;
                        while tx < bbox.x + bbox.width {
                            self.draw_image_source(&source, tx, ty, img_width, img_height);
                            tx += img_width;
                        }
                    }
                    ImageFillMode::TileVertLeft | ImageFillMode::TileVertRight => {
                        let tx = if mode == ImageFillMode::TileVertLeft {
                            bbox.x
                        } else {
                            bbox.x + bbox.width - img_width
                        };
                        let mut ty = bbox.y;
                        while ty < bbox.y + bbox.height {
                            self.draw_image_source(&source, tx, ty, img_width, img_height);
                            ty += img_height;
                        }
                    }
                    _ => {
                        // 배치 모드: 공용 배치 사각형에 그린다.
                        self.draw_image_source(&source, ix, iy, placed_width, placed_height);
                    }
                }

                self.ctx.restore();
            }
        }
    }
}

/// Replay the shared outline; no backend-local size or vertex reconstruction.
#[cfg(target_arch = "wasm32")]
fn draw_arrow_heads(
    ctx: &web_sys::CanvasRenderingContext2d,
    heads: &[super::arrow::ArrowHead],
    color: &str,
    stroke_width: f64,
    alpha: u8,
) {
    ctx.save();
    if alpha != 0 {
        ctx.set_global_alpha(ctx.global_alpha() * super::alpha_to_opacity(alpha));
    }
    let _ = ctx.set_line_dash(&js_sys::Array::new());
    for head in heads {
        ctx.begin_path();
        for command in &head.commands {
            match *command {
                PathCommand::MoveTo(x, y) => ctx.move_to(x, y),
                PathCommand::LineTo(x, y) => ctx.line_to(x, y),
                PathCommand::CurveTo(a, b, c, d, e, f) => ctx.bezier_curve_to(a, b, c, d, e, f),
                PathCommand::ClosePath => ctx.close_path(),
                PathCommand::ArcTo(..) => unreachable!("arrow outlines use cubic ellipses"),
            }
        }
        ctx.set_fill_style_str(if head.filled { color } else { "white" });
        ctx.fill();
        if !head.filled {
            ctx.set_stroke_style_str(color);
            ctx.set_line_width((stroke_width * 0.3).max(0.5));
            ctx.stroke();
        }
    }
    ctx.restore();
}

/// COLORREF (BGR) → CSS 색상 문자열 변환
///
/// HWP의 COLORREF는 BGR 순서 (0x00BBGGRR)이므로
/// CSS RGB 형식으로 변환한다.
fn color_to_css(color: u32) -> String {
    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_to_css() {
        // HWP COLORREF: 0x00BBGGRR (BGR)
        assert_eq!(color_to_css(0x000000FF), "#ff0000"); // 빨강
        assert_eq!(color_to_css(0x0000FF00), "#00ff00"); // 초록
        assert_eq!(color_to_css(0x00FF0000), "#0000ff"); // 파랑
        assert_eq!(color_to_css(0x00FFFFFF), "#ffffff"); // 흰색
        assert_eq!(color_to_css(0x00000000), "#000000"); // 검정
    }
}
