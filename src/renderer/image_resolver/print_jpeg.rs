//! Print 전용의 제한된 JPEG 표본 변환. 화면·PDF import의 기본 decoder는 바꾸지 않는다.

use std::cell::Cell;

use zune_print::allocation::AllocationBudget;
use zune_print::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
use zune_print::JpegDecoder;

#[path = "print_cmyk.rs"]
mod cmyk;
#[path = "print_jpeg_idct.rs"]
mod idct;

/// 띠로 나눠 보내는 원본 사진의 한도. 한컴 2020은 6083×8858 사진도 띠로 다시 압축한다
/// (문서 이슈 #1119 3쪽). 결과는 작은 띠이므로 화면 디코드 한도와 따로 둔다.
const MAX_SOURCE_DIMENSION: u32 = 16_384;
const MAX_SOURCE_PIXELS: u64 = 64 * 1024 * 1024;

pub(super) fn is_within_source_limits(width: u32, height: u32) -> bool {
    width <= MAX_SOURCE_DIMENSION
        && height <= MAX_SOURCE_DIMENSION
        && u64::from(width) * u64::from(height) <= MAX_SOURCE_PIXELS
}

fn is_within_screen_limits(data: &[u8]) -> bool {
    super::super::canvaskit_encoded_image_header(data)
        .is_some_and(|header| header.is_within_decode_limits())
}

struct Budget(Cell<usize>);

impl AllocationBudget for Budget {
    fn reserve(&self, bytes: usize, _kind: &'static str) -> bool {
        let Some(remaining) = self.0.get().checked_sub(bytes) else {
            return false;
        };
        self.0.set(remaining);
        true
    }

    fn reject(&self) {}
}

pub(crate) fn decode(data: &[u8], format: image::ImageFormat) -> Option<image::DynamicImage> {
    if format != image::ImageFormat::Jpeg {
        return super::super::decode_image_with_format_limited(data, format);
    }
    if !is_within_screen_limits(data) {
        return None;
    }
    decode_jpeg(data, false)
}

/// 최종 Print JPEG 재생. 원본 사진의 Intel IDCT·RGB555 변환과 구분한다.
#[cfg(target_arch = "wasm32")]
pub(crate) fn decode_replay(data: &[u8]) -> Option<image::DynamicImage> {
    if !data.starts_with(&[0xff, 0xd8]) || !is_within_screen_limits(data) {
        return None;
    }
    decode_jpeg(data, true)
}

pub(super) fn decode_jpeg(data: &[u8], ijg_rgb: bool) -> Option<image::DynamicImage> {
    let header = super::super::canvaskit_encoded_image_header(data)?;
    if !is_within_source_limits(header.width, header.height) {
        return None;
    }
    let budget_pixels = if header.is_within_decode_limits() {
        crate::renderer::image_header::CANVASKIT_MAX_IMAGE_PIXELS
    } else {
        MAX_SOURCE_PIXELS
    };
    let budget = Budget(Cell::new(
        usize::try_from(budget_pixels.checked_mul(4)?).ok()?,
    ));
    let options = DecoderOptions::default()
        .set_max_width(MAX_SOURCE_DIMENSION as usize)
        .set_max_height(MAX_SOURCE_DIMENSION as usize)
        .set_use_unsafe(false)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(data), options);
    decoder.set_allocation_budget(&budget).ok()?;
    decoder
        .set_transforms(
            if ijg_rgb {
                zune_print::transforms::ijg_replay_idct
            } else {
                idct::transform
            },
            zune_print::transforms::ijg_fancy_upsampling,
        )
        .ok()?;
    decoder.decode_headers().ok()?;
    let input = decoder.input_colorspace()?;
    let adobe_ink =
        matches!(input, ColorSpace::CMYK | ColorSpace::YCCK) && cmyk::has_adobe_marker(data);
    if adobe_ink {
        decoder.set_options(options.jpeg_set_out_colorspace(input));
    } else if !matches!(
        input,
        ColorSpace::RGB | ColorSpace::YCbCr | ColorSpace::Luma
    ) {
        drop(decoder);
        return super::super::decode_image_with_format_limited(data, image::ImageFormat::Jpeg);
    }
    let ycbcr = ijg_rgb && input == ColorSpace::YCbCr;
    if ycbcr {
        decoder.set_options(options.jpeg_set_out_colorspace(ColorSpace::YCbCr));
    }
    let (width, height) = decoder.dimensions()?;
    if width != header.width as usize || height != header.height as usize {
        return None;
    }
    let length = decoder.output_buffer_size()?;
    let channels = if adobe_ink { 4 } else { 3 };
    if length != width.checked_mul(height)?.checked_mul(channels)?
        || !budget.reserve(length, "Print RGB output")
    {
        return None;
    }
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(length).ok()?;
    pixels.resize(length, 0);
    decoder.decode_into(&mut pixels).ok()?;
    if adobe_ink {
        pixels = cmyk::adobe_samples_to_rgb(&pixels, input == ColorSpace::YCCK)?;
    }
    if ycbcr {
        zune_print::transforms::ijg_replay_ycbcr_to_rgb(&mut pixels);
    }
    Some(image::DynamicImage::ImageRgb8(image::RgbImage::from_raw(
        header.width,
        header.height,
        pixels,
    )?))
}
