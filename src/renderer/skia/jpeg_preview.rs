//! Screen JPEG previews use a native decoder size with room for the final filter.

use skia_safe::{
    codec, images, AlphaType, Canvas, Codec, ColorType, Data, EncodedImageFormat, EncodedOrigin,
    Image, ImageInfo,
};

use crate::renderer::image_header::{
    canvaskit_encoded_image_header, find_jpeg_segment, CanvasKitEncodedImageFormat,
    CanvasKitEncodedImageHeader, CANVASKIT_MAX_IMAGE_PIXELS,
};

// Only ordinary 8-bit three-component baseline/progressive JPEGs. Preserve the
// existing color handling for APP2 (ICC), APP13 (Photoshop) and APP14 (Adobe).
fn source_header(bytes: &[u8]) -> Option<CanvasKitEncodedImageHeader> {
    if bytes.len() > crate::model::bin_data::MAX_BIN_DATA_BYTES || !bytes.ends_with(b"\xff\xd9") {
        return None;
    }
    let header = canvaskit_encoded_image_header(bytes)?;
    if header.format != CanvasKitEncodedImageFormat::Jpeg || !header.is_within_decode_limits() {
        return None;
    }
    find_jpeg_segment(bytes, |marker, frame| {
        matches!(marker, 0xc0 | 0xc2) && matches!(frame, [8, _, _, _, _, 3, ..])
    })?;
    if find_jpeg_segment(bytes, |marker, payload| {
        matches!(marker, 0xe2 | 0xed | 0xee)
            || payload.starts_with(b"Adobe Photoshop")
            || payload.starts_with(b"Adobe_CM")
    })
    .is_some()
    {
        return None;
    }
    Some(header)
}

/// The denominator is part of the decoded-image cache key. Do not bake a
/// destination-specific size into a recording that may be replayed elsewhere.
pub(super) fn reduction(canvas: &Canvas, bytes: &[u8], width: f32, height: f32) -> Option<u8> {
    let matrix = canvas.local_to_device_as_3x3();
    if !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || !matrix.is_finite()
        || matrix.has_perspective()
        || matrix.skew_x() != 0.0
        || matrix.skew_y() != 0.0
        || matrix.scale_x() <= 0.0
        || matrix.scale_y() <= 0.0
        || canvas.image_info().color_type() == ColorType::Unknown
    {
        return None;
    }
    let source = source_header(bytes)?;
    let target_width = (f64::from(width) * f64::from(matrix.scale_x())).ceil();
    let target_height = (f64::from(height) * f64::from(matrix.scale_y())).ceil();
    [8, 4, 2].into_iter().find(|&denominator| {
        let factor = 2.0 * f64::from(denominator);
        target_width * factor <= f64::from(source.width)
            && target_height * factor <= f64::from(source.height)
    })
}

/// Called on a cache miss after grayscale normalization has declined the JPEG.
/// A codec that cannot deliver the exact requested bucket uses normal replay.
pub(super) fn decode(encoded: &Data, denominator: u8) -> Option<Image> {
    if !matches!(denominator, 2 | 4 | 8) {
        return None;
    }
    let header = source_header(encoded.as_bytes())?;
    let mut codec = Codec::from_data(encoded.clone())?;
    let source = codec.info();
    if codec.encoded_format() != EncodedImageFormat::JPEG
        || codec.origin() != EncodedOrigin::TopLeft
        || source.width() != header.width as i32
        || source.height() != header.height as i32
        || source.color_space().is_some_and(|space| !space.is_srgb())
    {
        return None;
    }
    let size = codec.get_scaled_dimensions(1.0 / f32::from(denominator));
    let divisor = u32::from(denominator);
    if size.width != header.width.div_ceil(divisor) as i32
        || size.height != header.height.div_ceil(divisor) as i32
    {
        return None;
    }
    let info = ImageInfo::new(
        size,
        ColorType::RGBA8888,
        AlphaType::Opaque,
        source.color_space(),
    );
    let stride = info.min_row_bytes();
    let len = stride.checked_mul(size.height as usize)?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(len).ok()?;
    rgba.resize(len, 0);
    let options = codec::Options {
        zero_initialized: codec::ZeroInitialized::Yes,
        max_decode_memory: Some((CANVASKIT_MAX_IMAGE_PIXELS * 4) as usize),
        ..Default::default()
    };
    if codec.get_pixels_with_options(&info, &mut rgba, stride, Some(&options))
        != codec::Result::Success
    {
        return None;
    }
    images::raster_from_data(&info, Data::new_with_owner(rgba), stride)
}
