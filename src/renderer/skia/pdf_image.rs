//! Direct PDF: keep static admission independent from conversion. A positive
//! result still requires successful decoding and placement on the PDF canvas.
use crate::model::{bin_data::MAX_BIN_DATA_BYTES, image::ImageEffect, style::ImageFillMode};
use crate::renderer::{image_header, image_resolver, render_tree::ImageNode};
use skia_safe::{canvas::SrcRectConstraint, Canvas, Image, Paint, Rect, SamplingOptions};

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

/// 그림의 원본 표본을 그대로 기록한다. 출력 장치에 맞춘 표본화는 PDF 뷰어와 프린터가 맡으므로
/// `raster_dpi` 격자로 미리 줄이거나 늘리지 않는다. 한컴 Print PDF도 전송한 표본을 그대로 싣는다.
///
/// Skia는 JPEG 전체를 색 필터 없이 그릴 때만 압축 바이트를 그대로 싣고, 일부만 그리면 디코드해
/// 무손실로 저장한다. 그래서 자른 JPEG는 창으로 클립한 뒤 전체를 배치한다. 어차피 화소로
/// 저장되는 그림(PNG, 색 필터, 4성분 JPEG)은 창에 걸치는 화소만 싣는다. 그 경우에도 창 경계가
/// 화소 중간이면 가장자리 화소가 밖으로 나오므로 같은 클립을 쓴다.
pub(super) fn draw(
    canvas: &Canvas,
    image: &Image,
    encoded: &[u8],
    src: Option<Rect>,
    dst: Rect,
    options: SamplingOptions,
    paint: &Paint,
) {
    let Some(src) = src else {
        canvas.draw_image_rect_with_sampling_options(image, None, dst, options, paint);
        return;
    };
    canvas.save();
    canvas.clip_rect(dst, None, true);
    if paint.color_filter().is_none()
        && image_resolver::detect_image_mime_type(encoded) == "image/jpeg"
        && !image_resolver::jpeg_is_four_component(encoded)
    {
        let (sx, sy) = (dst.width() / src.width(), dst.height() / src.height());
        let whole = Rect::from_xywh(
            dst.left - src.left * sx,
            dst.top - src.top * sy,
            image.width() as f32 * sx,
            image.height() as f32 * sy,
        );
        canvas.draw_image_rect_with_sampling_options(image, None, whole, options, paint);
    } else {
        canvas.draw_image_rect_with_sampling_options(
            image,
            Some((&src, SrcRectConstraint::Strict)),
            dst,
            options,
            paint,
        );
    }
    canvas.restore();
}
