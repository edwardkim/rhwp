//! 원본 좌표와 분리된 Print 장치의 공통 이미지 압축 전달.

use std::collections::HashSet;

use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};

use super::{detect_image_mime_type, memoized, Conversion};
use crate::model::image::ImageEffect;
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::render_tree::ImageNode;

pub(super) const MIN_JPEG_RGB_BYTES: usize = 4000;

/// 기본 Print 압축의 고색수 품질 판정은 원본 팔레트와 요청 품질을 소비한다.
/// 사전 RGB555 변환이나 다른 인코더 진입점이 이 판정을 대신하지 않는다.
pub(super) fn quality_for_palette(quality: u8, source_colors: usize) -> u8 {
    if source_colors > 1024 && quality > 70 {
        (f64::from(quality) * 0.7) as u8
    } else {
        quality
    }
}

pub(crate) fn requested_quality(width_points: f64, pixel_width: u32) -> u8 {
    ((width_points as f32 / pixel_width as f32 * 100.0) as i32).clamp(35, 75) as u8
}

/// 압축 형식과 출력 세대를 확인한 뒤 동일한 장치 표본 계약을 게시한다.
pub(crate) fn print_area_sampling(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> bool {
    if resolved.is_some_and(|payload| super::png_sampling::print_alpha_device_bands(&payload.data))
    {
        return true;
    }
    if (resolved.is_some_and(|payload| {
        payload.kind == ResolvedImageKind::OutputDeviceWindow
            && super::png_sampling::print_separate_alpha(&payload.data)
    })) || (super::print_alpha_2024::eligible(image)
        && resolved.is_some_and(|payload| super::png_sampling::print_separate_alpha(&payload.data)))
        || crate::paint::metafile_picture::is_device_picture(image, resolved)
        || super::print_picture_resample::is_device_picture(image, resolved)
    {
        return true;
    }
    // 영역 맞춤 채움은 이미 검증한 전체 원본·장치 사각형 계약을 재사용한다.
    // 일반 PNG Picture의 팔레트별 재구성과 반복·부분 창은 이 경로로 넓히지 않는다.
    let bitmap_fill = crate::paint::device_image::eligible(image);
    let accepts_mime = |mime| mime == "image/jpeg" || (bitmap_fill && mime == "image/png");
    image.hancom2024_print_bitmap
        && image.effect == ImageEffect::RealPic
        && image.brightness == 0
        && image.contrast == 0
        && image.opacity == 1.0
        && (image.fill_mode.is_none() || bitmap_fill)
        && !image.transform.has_transform()
        && !image
            .data
            .as_deref()
            .is_some_and(|data| super::png_sampling::pdf_source(data))
        && image.crop.is_none_or(|(left, top, right, bottom)| {
            super::image_crop_reference(image).is_some_and(|(width, height)| {
                left == 0
                    && top == 0
                    && i64::from(right) == i64::from(width)
                    && i64::from(bottom) == i64::from(height)
            })
        })
        && resolved.map_or_else(
            || {
                image
                    .data
                    .as_deref()
                    .is_some_and(|data| accepts_mime(detect_image_mime_type(data)))
            },
            |payload| accepts_mime(payload.mime),
        )
}

/// 폭은 최종 paint frame의 point 단위다. 논리 bbox에서 별도로 추정하지 않는다.
pub(crate) fn print_device_image_payload(
    image: &ImageNode,
    width_points: f64,
    logical_size_points: (f64, f64),
    in_shape_group: bool,
    print_png_rgb555: Option<bool>,
) -> Option<ResolvedImagePayload> {
    // 묶음의 원본 그림은 자식 창이 아니라 전체 자원을 Print에 싣는 독립 계약이다.
    // 묶음 재생의 clip·행렬은 기존 경로를 보존한다.
    if !in_shape_group {
        if let Some(payload) =
            super::print_bitmap_window::payload(image, width_points, print_png_rgb555)
        {
            return Some(payload);
        }
    }
    if let Some(payload) =
        super::print_picture_resample::payload(image, logical_size_points, width_points)
    {
        return Some(payload);
    }
    if let Some(payload) = super::print_alpha_2024::payload(image, width_points) {
        return Some(payload);
    }
    // 전체 JPEG 채움의 원본 RGB 계약은 Picture의 RGB555 전달과 다르다.
    // 같은 공통 진입점에서 자원을 만들고 모든 backend가 그 결과를 소비한다.
    if crate::paint::device_image::eligible(image)
        && image
            .data
            .as_deref()
            .is_some_and(|data| detect_image_mime_type(data) == "image/jpeg")
    {
        return super::print_fill_jpeg::payload(image, width_points);
    }
    if !image.hancom2024_print_bitmap
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || image.fill_mode.is_some()
        || !width_points.is_finite()
        || width_points <= 0.0
    {
        return None;
    }
    let source = image.data.as_deref()?;
    if !matches!(
        detect_image_mime_type(source),
        "image/bmp" | "image/png" | "image/jpeg"
    ) || super::png_sampling::pdf_source(source)
    {
        return None;
    }
    let header = super::canvaskit_encoded_image_header(source)?;
    if !header.is_within_decode_limits() {
        return None;
    }
    // 500dpi JFIF 원본 전체는 검증한 2024 Print에서 원본 RGB로 압축된다.
    // 96·150dpi 원본의 RGB555 전달과 잘린 창·도형 묶음의 경로는 유지한다.
    if has_print_jfif_density(source)
        && !in_shape_group
        && image.content_inset.is_none()
        && !image.transform.has_transform()
        && super::print_window::SourceWindow::for_image(image, header.width, header.height)
            .is_some_and(|window| window.contained && !window.is_partial())
    {
        let quality = requested_quality(width_points, header.width);
        if let Some(data) = super::print_fill_jpeg::recompress_original_rgb(source, quality) {
            return Some(ResolvedImagePayload {
                data,
                mime: "image/jpeg",
                kind: ResolvedImageKind::OutputDevice,
                suppress_effects: false,
            });
        }
    }
    // 색 변환과 압축이 같은 창을 소비하며, 색 전달을 다시 적용하지 않는다.
    let base = super::resolve_image_payload_for_print(image, in_shape_group).unwrap_or_else(|| {
        ResolvedImagePayload {
            data: source.to_vec(),
            mime: detect_image_mime_type(source),
            kind: ResolvedImageKind::FormatConverted,
            suppress_effects: false,
        }
    });
    if image.crop.is_some() && base.kind != ResolvedImageKind::OutputDeviceWindow {
        let (left, top, right, bottom) = image.crop?;
        let (width, height) = super::image_crop_reference(image)?;
        if left != 0
            || top != 0
            || i64::from(right) != i64::from(width)
            || i64::from(bottom) != i64::from(height)
        {
            return None;
        }
    }
    let output_header = super::canvaskit_encoded_image_header(&base.data)?;
    if !output_header.is_within_decode_limits() {
        return None;
    }
    let quality = requested_quality(width_points, output_header.width);
    // 압축 전의 같은 가시 창에서 색 수를 센다. base가 이미 RGB555 PNG면
    // 그 변환으로 줄어든 팔레트가 원본의 고색수 품질 계약을 바꾸지 않아야 한다.
    let quality = if quality > 70 {
        let format = match detect_image_mime_type(source) {
            "image/bmp" => image::ImageFormat::Bmp,
            "image/png" => image::ImageFormat::Png,
            "image/jpeg" => image::ImageFormat::Jpeg,
            _ => return None,
        };
        let window =
            super::print_window::SourceWindow::for_image(image, header.width, header.height)?;
        let (visible, _) =
            super::print_tone::decode_transfer_pixels(source, format, Some(window.bounds))?;
        let count = count_colors(visible.pixels().map(|p| [p[0], p[1], p[2]]));
        quality_for_palette(quality, count)
    } else {
        quality
    };
    let data = memoized(
        Conversion::Hancom2024PrintJpeg { quality },
        &base.data,
        || encode(&base, quality),
    )?;
    Some(ResolvedImagePayload {
        data,
        mime: "image/jpeg",
        kind: if base.kind == ResolvedImageKind::OutputDeviceWindow {
            ResolvedImageKind::OutputDeviceWindow
        } else {
            ResolvedImageKind::OutputDevice
        },
        suppress_effects: false,
    })
}

fn has_print_jfif_density(source: &[u8]) -> bool {
    // SOI 다음의 JFIF APP0에서 인치 단위와 두 축의 밀도를 확인한다.
    let [0xff, 0xd8, 0xff, 0xe0, len_hi, len_lo, b'J', b'F', b'I', b'F', 0, _, _, 1, x_hi, x_lo, y_hi, y_lo, ..] =
        source
    else {
        return false;
    };
    let segment_length = usize::from(u16::from_be_bytes([*len_hi, *len_lo]));
    segment_length >= 16
        && segment_length <= source.len() - 4
        && u16::from_be_bytes([*x_hi, *x_lo]) == 500
        && u16::from_be_bytes([*y_hi, *y_lo]) == 500
}

fn encode(payload: &ResolvedImagePayload, quality: u8) -> Option<Vec<u8>> {
    let format = match payload.mime {
        "image/png" => image::ImageFormat::Png,
        "image/bmp" => image::ImageFormat::Bmp,
        "image/jpeg" => image::ImageFormat::Jpeg,
        _ => return None,
    };
    let (rgba, _) = super::print_tone::decode_transfer_pixels(&payload.data, format, None)?;
    if rgba.as_raw().len() / 4 * 3 < MIN_JPEG_RGB_BYTES
        || rgba.pixels().any(|pixel| pixel[3] != 255)
    {
        return None;
    }
    encode_rgb(image::DynamicImage::ImageRgba8(rgba).to_rgb8(), quality)
}

pub(super) fn palette_len(rgb: &image::RgbImage) -> usize {
    palette_len_bytes(rgb.as_raw())
}

pub(super) fn palette_len_bytes(rgb: &[u8]) -> usize {
    count_colors(
        rgb.chunks_exact(3)
            .map(|pixel| [pixel[0], pixel[1], pixel[2]]),
    )
}

fn count_colors(pixels: impl Iterator<Item = [u8; 3]>) -> usize {
    let mut colors = HashSet::with_capacity(1025);
    let mut previous = None;
    for rgb in pixels {
        if previous.replace(rgb) == Some(rgb) {
            continue;
        }
        colors.insert(rgb);
        if colors.len() > 1024 {
            break;
        }
    }
    colors.len()
}

/// RGB의 압축만 공유한다. 원본 색의 디코딩·RGB555 여부는 호출 계약이 결정한다.
pub(super) fn encode_rgb(rgb: image::RgbImage, quality: u8) -> Option<Vec<u8>> {
    if rgb.as_raw().len() < MIN_JPEG_RGB_BYTES || palette_len(&rgb) < 32 {
        return None;
    }
    encode_pixels(rgb.as_raw(), rgb.dimensions(), quality, ColorType::Rgb)
}

/// JPEG 원본에서 색이나 창을 바꾼 RGBA 화소를 `recompress_original_rgb`와 같은 품질과 부호화로
/// 압축한다. 세 성분이 같은 그림은 휘도만 싣는다. 투명한 화소가 있거나 색이 적은 그림은 압축하지
/// 않으므로 호출자가 무손실로 저장한다.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn recompress_changed_pixels(
    rgba: &[u8],
    size: (u32, u32),
    quality: u8,
) -> Option<Vec<u8>> {
    let pixels = || rgba.chunks_exact(4);
    if rgba.len() / 4 * 3 < MIN_JPEG_RGB_BYTES || pixels().any(|pixel| pixel[3] != 255) {
        return None;
    }
    let colors = count_colors(pixels().map(|pixel| [pixel[0], pixel[1], pixel[2]]));
    if colors < 32 {
        return None;
    }
    let quality = quality_for_palette(quality, colors);
    if pixels().all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]) {
        let luma: Vec<u8> = pixels().map(|pixel| pixel[0]).collect();
        return encode_pixels(&luma, size, quality, ColorType::Luma);
    }
    encode_pixels(rgba, size, quality, ColorType::Rgba)
}

fn encode_pixels(
    pixels: &[u8],
    (width, height): (u32, u32),
    quality: u8,
    color: ColorType,
) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    let mut encoder = Encoder::new(&mut data, quality);
    encoder.set_sampling_factor(SamplingFactor::F_2_2);
    encoder.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
    // 컴포넌트별 순차 scan 대신 baseline interleaved JPEG를 공통 전달한다.
    // 실제 Canvas 이미지 decoder의 순차 scan 색 오류를 피하며 DCT·양자화는 유지한다.
    // 휘도만 있는 JPEG는 scan이 하나뿐이므로 표를 그림에 맞춘다. 여백이 많은 회색 쪽이 작아진다.
    encoder.set_optimized_huffman_tables(color == ColorType::Luma);
    encoder
        .encode(
            pixels,
            width.try_into().ok()?,
            height.try_into().ok()?,
            color,
        )
        .ok()?;
    Some(data)
}
