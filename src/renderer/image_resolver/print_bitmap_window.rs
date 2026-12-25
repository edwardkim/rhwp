//! 잘린 불투명 비트맵의 Print 원본 창과 공통 재표본화.

use super::{
    detect_image_mime_type, memoized, print_alpha_2024 as print_alpha, print_codec,
    print_prefilter, print_tone, Conversion,
};
use crate::model::image::ImageEffect;
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::render_tree::ImageNode;

/// 창의 정수 경계와 출력 크기는 각각 원본 좌표와 창의 길이에서 구한다.
/// 재표본화 필터는 실제 원본 안에 있는 창 바깥 픽셀도 소비한다.
pub(crate) fn payload(
    image: &ImageNode,
    width_points: f64,
    print_png_rgb555: Option<bool>,
) -> Option<ResolvedImagePayload> {
    if image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || image.fill_mode.is_some()
        || image.content_inset.is_some()
        || image.transform.has_transform()
        || !width_points.is_finite()
        || width_points <= 0.0
    {
        return None;
    }
    let source = image.data.as_deref()?;
    if super::png_sampling::pdf_source(source) {
        return None;
    }
    let print_2024 = image.hancom2024_print_bitmap;
    // #8480 2024 조판에서도 불투명 PNG를 원래 RGB로 인쇄할 수 있다.
    // 창을 자르는 단계에서 명시한 색상 정책을 조판 세대로 덮어쓰지 않는다.
    let format = match detect_image_mime_type(source) {
        "image/bmp" if print_2024 => image::ImageFormat::Bmp,
        "image/gif" if print_2024 => image::ImageFormat::Gif,
        "image/png" => image::ImageFormat::Png,
        _ => return None,
    };
    // GIF의 색인 팔레트는 이미 256색 이하다. 자른 뒤 보간한 RGB에
    // 다시 RGB555 디더링을 적용하면 원본에 없는 무늬를 만든다.
    let rgb555 = match format {
        image::ImageFormat::Gif => false,
        image::ImageFormat::Png => print_png_rgb555.unwrap_or(true),
        _ => true,
    };
    let header = super::canvaskit_encoded_image_header(source)?;
    if !header.is_within_decode_limits() {
        return None;
    }
    let (bounds, width, height, resample) = if let Some((bounds, width, height)) =
        resampled_window(image, header.width, header.height)
    {
        (bounds, width, height, true)
    } else {
        // 원색 PNG의 장치 창도 공통 crop 경계를 쓴다. 기준 크기가 없는
        // HWP는 SourceWindow가 원본 화소 크기에서 경계를 복원한다.
        if !print_2024 || format != image::ImageFormat::Png || rgb555 || image.crop.is_none() {
            return None;
        }
        let window =
            super::print_window::SourceWindow::for_image(image, header.width, header.height)?;
        if !window.contained || !window.is_partial() {
            return None;
        }
        let [x, y, r, b] = window.bounds;
        (window.bounds, r - x, b - y, false)
    };
    // #8480 32비트 DIB의 색·마스크 전송은 정수 양 끝 사이의 표본을 보존한다.
    // 부분 창의 길이를 별도로 내림하면 경계 열을 잃고 그림 전체를 다시 축소한다.
    let dib_bands = print_2024
        && format == image::ImageFormat::Bmp
        && super::print_jpeg_encode::is_rgb_bmp(source, 32);
    let (width, height) = if dib_bands {
        (bounds[2] - bounds[0], bounds[3] - bounds[1])
    } else {
        (width, height)
    };
    let requested = print_codec::requested_quality(width_points, width);
    let quality = if requested > 70 {
        let (visible, _) = print_tone::decode_transfer_pixels(source, format, Some(bounds))?;
        print_codec::quality_for_palette(
            requested,
            print_codec::palette_len(&image::DynamicImage::ImageRgba8(visible).to_rgb8()),
        )
    } else {
        requested
    };
    let data = memoized(
        Conversion::PrintResampledBitmapWindow {
            bounds,
            width,
            height,
            quality,
            print_2024,
            rgb555,
        },
        source,
        || {
            let rgba = super::decode_image_with_format_limited(source, format)?.to_rgba8();
            if dib_bands {
                let window = image::imageops::crop_imm(&rgba, bounds[0], bounds[1], width, height)
                    .to_image();
                return encode_dib_bands(window, quality);
            }
            let mut resized = if resample {
                print_prefilter::resize_opaque_window(&rgba, bounds, (width, height))?
            } else {
                let visible = image::imageops::crop_imm(&rgba, bounds[0], bounds[1], width, height)
                    .to_image();
                if visible.pixels().any(|pixel| pixel[3] != 255) {
                    return None;
                }
                visible
            };
            if print_2024 && rgb555 {
                // 작은 PNG는 JPEG 압축 대상에서 빠져도 재표본화로 생긴
                // coverage와 별도 마스크를 잃지 않는다. 정수 창은 제외한다.
                if resample
                    && format == image::ImageFormat::Png
                    && resized.as_raw().len() / 4 * 3 < print_codec::MIN_JPEG_RGB_BYTES
                {
                    let coverage = image::GrayImage::from_fn(width, height, |x, y| {
                        image::Luma([resized.get_pixel(x, y)[3]])
                    });
                    return print_alpha::encode_effect_planes(resized, &coverage);
                }
                return print_alpha::encode_planes(resized, quality, |channel, _| channel);
            }
            // 불투명 그림은 선택한 색상 정책을 적용한 장치 창을 JPEG로 보낸다.
            if rgb555 {
                super::print_rgb555::quantize(resized.as_mut(), width, height)?;
            }
            let mut data = print_codec::encode_rgb(
                image::DynamicImage::ImageRgba8(resized).into_rgb8(),
                quality,
            )?;
            super::png_sampling::mark_print_jpeg(&mut data, rgb555);
            Some(data)
        },
    )?;
    Some(ResolvedImagePayload {
        mime: detect_image_mime_type(&data),
        data,
        kind: ResolvedImageKind::OutputDeviceWindow,
        suppress_effects: false,
    })
}

/// 원본 양 끝의 정수 차이와 장치 창 길이가 다를 때만 재표본화한다.
fn resampled_window(
    image: &ImageNode,
    source_width: u32,
    source_height: u32,
) -> Option<([u32; 4], u32, u32)> {
    let (left, top, right, bottom) = image.crop?;
    let (ref_width, ref_height) = super::image_crop_reference(image)?;
    if ref_width == 0
        || ref_height == 0
        || left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || i64::from(right) > i64::from(ref_width)
        || i64::from(bottom) > i64::from(ref_height)
    {
        return None;
    }
    let edge = |value: i32, pixels: u32, reference: u32| {
        (i64::from(value) * i64::from(pixels) / i64::from(reference)) as u32
    };
    let bounds = [
        edge(left, source_width, ref_width),
        edge(top, source_height, ref_height),
        edge(right, source_width, ref_width),
        edge(bottom, source_height, ref_height),
    ];
    let width = edge(right - left, source_width, ref_width);
    let height = edge(bottom - top, source_height, ref_height);
    let resample = bounds[2].saturating_sub(bounds[0]) != width
        || bounds[3].saturating_sub(bounds[1]) != height;
    if width == 0 || height == 0 || bounds[0] >= bounds[2] || bounds[1] >= bounds[3] || !resample {
        return None;
    }
    Some((bounds, width, height))
}

/// 한컴 2024의 불투명 DIB 창도 색과 마스크를 나눠 전송한다. JPEG 블록은 띠마다 다시 시작한다.
fn encode_dib_bands(mut window: image::RgbaImage, quality: u8) -> Option<Vec<u8>> {
    let (width, height) = window.dimensions();
    if window.pixels().any(|p| p[3] != 255) {
        return None;
    }
    let rows = crate::renderer::print_image_sampling::device_band_height(width, height);
    super::print_rgb555::quantize(window.as_mut(), width, height)?;
    let rgb = image::DynamicImage::ImageRgba8(window).into_rgb8();
    let stride = (width as usize).checked_mul(3)?;
    let mut combined = Vec::new();
    for band in rgb.as_raw().chunks(stride.checked_mul(rows as usize)?) {
        let count = u32::try_from(band.len() / stride).ok()?;
        let jpeg = super::print_jpeg_encode::encode_rgb(band, width, count, quality, false)?;
        let decoded = print_tone::decode_jpeg_fill_rgb(&jpeg)?;
        for pixel in decoded.pixels() {
            combined.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
    }
    let rgba = image::RgbaImage::from_raw(width, height, combined)?;
    let mut bytes = std::io::Cursor::new(Vec::new());
    rgba.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
    let mut data = bytes.into_inner();
    super::png_sampling::mark_print_alpha_device_bands(&mut data);
    Some(data)
}
