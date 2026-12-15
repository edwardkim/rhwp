//! Direct PDF: keep static admission independent from conversion. A positive
//! result still requires successful decoding and placement on the PDF canvas.
use crate::model::{bin_data::MAX_BIN_DATA_BYTES, image::ImageEffect, style::ImageFillMode};
use crate::renderer::{image_header, image_resolver, render_tree::ImageNode};

pub(crate) fn can_bake_binary(data: &[u8], effect: ImageEffect, b: i8, c: i8) -> bool {
    let supported = match effect {
        ImageEffect::BlackWhite => (b == 0) != (c == 0),
        ImageEffect::Pattern8x8 => b == 0 && c == 0,
        _ => false,
    };
    if !supported || data.len() > MAX_BIN_DATA_BYTES || !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    image_header::canvaskit_encoded_image_header(data).is_some_and(|header| {
        header.is_within_decode_limits()
            && u64::from(header.width) * u64::from(header.height)
                <= super::image_effect::MAX_BINARY_PIXELS
    })
}

pub(crate) fn is_realpic_fill(image: &ImageNode) -> bool {
    image.is_real_picture_watermark_tone_preset()
        && image.fill_mode == Some(ImageFillMode::FitToSize)
        && image.crop.is_none()
        && image.opacity == 1.0
        && image.data.as_deref().is_some_and(|bytes| {
            bytes.len() <= MAX_BIN_DATA_BYTES
                && image_resolver::detect_image_mime_type(bytes) == "image/jpeg"
        })
}

pub(crate) fn is_pcx_background(image: &crate::renderer::render_tree::PageBackgroundImage) -> bool {
    image.effect == ImageEffect::RealPic
        && image.brightness == 0
        && image.contrast == 0
        && image.data.len() <= MAX_BIN_DATA_BYTES
        && image_resolver::detect_image_mime_type(&image.data) == "image/x-pcx"
}
