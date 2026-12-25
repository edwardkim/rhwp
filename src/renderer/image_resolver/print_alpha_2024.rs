//! 한컴 2024 Print의 색 bitmap과 별도 이진 alpha 마스크 전달.
//!
//! 원본 PNG의 straight RGB를 보존한다. 색·마스크는 각각 장치 표본을 낸 뒤
//! 합성하므로, backend의 PNG 디코딩으로 투명 픽셀 아래 색을 먼저 잃지 않는다.

use std::io::Cursor;

use super::{
    memoized,
    print_alpha_core::{bayer_rank, print_color},
    print_codec, print_tone, Conversion,
};
use crate::model::image::ImageEffect;
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::render_tree::ImageNode;

pub(super) fn eligible_picture(image: &ImageNode) -> bool {
    image.effect == ImageEffect::RealPic
        && image.brightness == 0
        && image.contrast == 0
        && image.opacity == 1.0
        && image.fill_mode.is_none()
        && !image.transform.has_transform()
        && image.crop.is_none_or(|(left, top, right, bottom)| {
            super::image_crop_reference(image).is_some_and(|(width, height)| {
                left == 0
                    && top == 0
                    && i64::from(right) == i64::from(width)
                    && i64::from(bottom) == i64::from(height)
            })
        })
        && image.data.as_deref().is_some_and(|data| {
            data.starts_with(b"\x89PNG\r\n\x1a\n") && !super::png_sampling::pdf_source(data)
        })
}

pub(super) fn eligible(image: &ImageNode) -> bool {
    image.hancom2024_print_bitmap && eligible_picture(image)
}

/// The 2024 Print driver sends a one-pixel translucent PNG at the first
/// integer source-pixel grid point inside its original clip. Keep the actual
/// image box for editing and apply this transfer only in the print layer.
pub(crate) fn single_pixel_transfer_frame(
    image: &ImageNode,
    device: crate::renderer::print_raster::PrintRasterFrame,
    dpi: f64,
) -> Option<crate::renderer::render_tree::BoundingBox> {
    if !eligible(image) || image.content_inset.is_some() || image.source_rect.is_some() {
        return None;
    }
    let data = image.data.as_deref()?;
    let header = super::canvaskit_encoded_image_header(data)?;
    if header.width != 1 || header.height != 1 || !super::print_transparent_png(image) {
        return None;
    }
    let source =
        super::decode_image_with_format_limited(data, image::ImageFormat::Png)?.into_rgba8();
    if !(1..255).contains(&source.get_pixel(0, 0)[3]) {
        return None;
    }
    transfer_grid(device, dpi, 1, 1)
}

/// 2024 인쇄에서 잘린 창의 양 끝과 길이를 따로 정수화하여 색과
/// 마스크를 분리한 경우, 확대된 원본 화소 격자에서 전송을 시작한다.
pub(crate) fn window_transfer_frame(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
    device: crate::renderer::print_raster::PrintRasterFrame,
    dpi: f64,
) -> Option<crate::renderer::render_tree::BoundingBox> {
    let payload = resolved?;
    if !image.hancom2024_print_bitmap
        || image.source_rect.is_some()
        || image.content_inset.is_some()
        || image.transform.has_transform()
        || payload.kind != ResolvedImageKind::OutputDeviceWindow
        || !super::png_sampling::print_separate_alpha(&payload.data)
        || super::png_sampling::print_alpha_device_bands(&payload.data)
    {
        return None;
    }
    let header = super::canvaskit_encoded_image_header(&payload.data)?;
    if u64::from(header.width) * u64::from(header.height)
        > (print_codec::MIN_JPEG_RGB_BYTES / 3) as u64
    {
        return None;
    }
    transfer_grid(device, dpi, header.width, header.height)
}

fn transfer_grid(
    device: crate::renderer::print_raster::PrintRasterFrame,
    dpi: f64,
    columns: u32,
    rows: u32,
) -> Option<crate::renderer::render_tree::BoundingBox> {
    let [pw, ph, left, top, width, height, right, bottom] = device.values();
    let (cols, rows) = (f64::from(columns), f64::from(rows));
    if cols == 0.0 || rows == 0.0 || width < cols || height < rows {
        return None;
    }
    let dx = (width / cols).round();
    let dy = (height / rows).round();
    let x = (left / dx).ceil() * dx;
    let y = (top / dy).ceil() * dy;
    // 반올림한 간격으로 클립의 반대쪽까지 채우지 못하면
    // 확대 격자를 적용하지 않고 원래 표본화 경로를 쓴다.
    if (columns > 1 || rows > 1.0) && (x + dx * cols < right - 0.5 || y + dy * rows < bottom - 0.5)
    {
        return None;
    }
    let sx = (pw / 100.0 + 1e-9).floor() / (pw / 12.0).round() * dpi / 72.0;
    let sy = (ph / 100.0 + 1e-9).floor() / (ph / 12.0).round() * dpi / 72.0;
    Some(crate::renderer::render_tree::BoundingBox::new(
        x * sx,
        y * sy,
        dx * cols * sx,
        dy * rows * sy,
    ))
}

pub(super) fn payload(image: &ImageNode, width_points: f64) -> Option<ResolvedImagePayload> {
    if !eligible(image) || !width_points.is_finite() || width_points <= 0.0 {
        return None;
    }
    let source = image.data.as_deref()?;
    let header = super::canvaskit_encoded_image_header(source)?;
    if !header.is_within_decode_limits() {
        return None;
    }
    let quality = print_codec::requested_quality(width_points, header.width);
    let data = memoized(Conversion::Hancom2024PrintAlpha { quality }, source, || {
        let (rgba, quantized) =
            print_tone::decode_transfer_pixels(source, image::ImageFormat::Png, None)?;
        // 팔레트 bitmap과 불투명 PNG는 기존 색 전달 계약을 유지한다.
        if !quantized || rgba.pixels().all(|pixel| pixel[3] == 255) {
            return None;
        }
        let quality = print_codec::quality_for_palette(
            quality,
            print_codec::palette_len(&image::DynamicImage::ImageRgba8(rgba.clone()).to_rgb8()),
        );
        encode_planes(rgba, quality, print_color)
    })?;
    Some(ResolvedImagePayload {
        data,
        mime: "image/png",
        kind: ResolvedImageKind::OutputDevice,
        suppress_effects: false,
    })
}

/// PNG의 부드러운 가장자리 Print는 무손실 RGB 평면과 1bit 마스크를 따로 보낸다.
/// 색은 효과 전 원 alpha의 전달색이며, 새 coverage로 다시 premultiply하지 않는다.
pub(super) fn encode_effect_planes(
    mut pixels: image::RgbaImage,
    coverage: &image::GrayImage,
) -> Option<Vec<u8>> {
    if pixels.dimensions() != coverage.dimensions() {
        return None;
    }
    for ((x, y, pixel), alpha) in pixels.enumerate_pixels_mut().zip(coverage.pixels()) {
        let opaque = alpha[0] == 255 || alpha[0] > bayer_rank(x, y);
        let source_alpha = pixel[3];
        for channel in &mut pixel.0[..3] {
            *channel = if opaque {
                print_color(*channel, source_alpha)
            } else {
                255
            };
        }
        pixel[3] = if opaque { 255 } else { 0 };
    }
    encode_masked_png(pixels)
}

/// 인쇄 시 색상과 마스크를 서로 독립적으로 표본화하도록 표시한다.
pub(super) fn encode_masked_png(pixels: image::RgbaImage) -> Option<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    pixels.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
    let mut bytes = bytes.into_inner();
    super::png_sampling::mark_print_separate_alpha(&mut bytes);
    Some(bytes)
}

/// 색과 coverage를 따로 표본화하는 공통 RGB555 payload를 생성한다.
/// 복원한 straight RGB와 원본 PArgb의 색 전달 계약은 호출자가 구분한다.
pub(super) fn encode_planes(
    mut rgba: image::RgbaImage,
    quality: u8,
    color: impl Fn(u8, u8) -> u8,
) -> Option<Vec<u8>> {
    let (width, height) = rgba.dimensions();
    let mut mask = Vec::with_capacity(rgba.as_raw().len() / 4);
    for (x, y, pixel) in rgba.enumerate_pixels_mut() {
        let alpha = pixel[3];
        let opaque = alpha == 255 || alpha > bayer_rank(x, y);
        mask.push(if opaque { 255 } else { 0 });
        for channel in &mut pixel.0[..3] {
            *channel = if opaque { color(*channel, alpha) } else { 255 };
        }
        pixel[3] = 255;
    }
    super::print_rgb555::quantize(rgba.as_mut(), width, height)?;
    let jpeg = print_codec::encode_rgb(image::DynamicImage::ImageRgba8(rgba).to_rgb8(), quality)?;
    let pixels = print_tone::decode_jpeg_fill_rgb(&jpeg)?.into_raw();
    let mut combined = Vec::with_capacity(mask.len() * 4);
    for (rgb, alpha) in pixels.chunks_exact(3).zip(mask) {
        combined.extend_from_slice(rgb);
        combined.push(alpha);
    }
    let rgba = image::RgbaImage::from_raw(width, height, combined)?;
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgba8(rgba)
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .ok()?;
    super::png_sampling::mark_print_separate_alpha(&mut bytes);
    Some(bytes)
}
