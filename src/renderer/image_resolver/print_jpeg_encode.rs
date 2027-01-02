//! 독립 한컴 Print 표본의 불투명 raster 압축 전달.
//!
//! 32색부터 JPEG 4:2:0으로 전달됐다. 32색 미만은 모서리를 완화한 결과가 32색에
//! 이르면 그 결과를 JPEG로, 아니면 무손실로 전달한다.
//! 품질은 원본 폭에 대한 96dpi 인쇄 폭의 비율로 정해지며 Y 배율과 무관하다.
//! 편집 원본을 바꾸지 않고 배치별 출력 payload만 만든다.

use std::borrow::Cow;
use std::collections::HashSet;

use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};

use super::{decode_image_with_format_limited, detect_image_mime_type, memoized, Conversion};
use crate::model::{image::ImageEffect, style::ImageFillMode};
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::print_raster::PrintRasterFrame;
use crate::renderer::render_tree::{BoundingBox, ImageNode};

/// 작은 아이콘은 완화한 색 수가 32를 넘어도 무손실이다(35×35는 무손실, 75×21은 JPEG).
const LOSSLESS_ICON_PIXELS: u32 = 35 * 35;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) enum PrintJpegTransfer {
    Direct,
    PaletteQuality,
    Rgb555,
}

struct PrintJpegPlan<'a> {
    data: &'a [u8],
    mime: &'static str,
    width: u32,
    height: u32,
    quality: u8,
    transfer: PrintJpegTransfer,
    source_window: Option<[u32; 4]>,
}

pub(super) fn is_rgb_bmp(data: &[u8], bits_per_pixel: u16) -> bool {
    data.get(14..18) == Some(&40_u32.to_le_bytes())
        && data.get(28..30) == Some(&bits_per_pixel.to_le_bytes())
        && data.get(30..34) == Some(&0_u32.to_le_bytes())
}

fn print_jpeg_plan<'a>(
    image: &'a ImageNode,
    bbox: BoundingBox,
    dpi: f64,
    print_png_rgb555: Option<bool>,
    print_bmp_full_color: bool,
    jpeg_bands: bool,
) -> Option<PrintJpegPlan<'a>> {
    if image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || !matches!(
            image.fill_mode,
            None | Some(ImageFillMode::FitToSize | ImageFillMode::Total)
        )
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let data = image.data.as_deref()?;
    if super::png_sampling::pdf_source(data) {
        return None;
    }
    let mime = detect_image_mime_type(data);
    match mime {
        "image/bmp" | "image/png" | "image/gif" => (),
        // 회전·반전 그림의 Print는 먼저 장치 표면을 그린다. 원본 RGB 래스터를
        // 축 정렬 JPEG로 다시 압축하면 회전한 장치 표면에 손실이 중복된다.
        "image/jpeg"
            if (!image.hancom2024_print_bitmap || jpeg_bands)
                // #8480 전체 영역 맞춤 JPEG 채움도 원본 RGB를 인쇄 폭에 맞춰
                // 재압축한다. 잘린 창과 반복 채움은 이 계약에 포함하지 않는다.
                && (image.fill_mode.is_none()
                    || (image.crop.is_none() && image.source_rect.is_none()))
                && !image.transform.has_transform() => {}
        _ => return None,
    }
    let header = crate::renderer::image_header::canvaskit_encoded_image_header(data)
        .filter(|header| header.is_within_decode_limits())?;
    let (width, height) = (header.width, header.height);
    let dib32 = mime == "image/bmp" && is_rgb_bmp(data, 32);
    let dib24 = mime == "image/bmp" && is_rgb_bmp(data, 24);
    let retain_rgb = print_bmp_full_color && (dib24 || dib32);
    // 안쪽 여백이 있는 24비트 BMP도 한컴 2020은 여백을 뺀 폭으로 압축한다
    // (문서 이슈 #644 13쪽: 469.7px 폭의 941px 그림이 품질 37의 JPEG다).
    let direct_dib24 = dib24 && !image.hancom2024_print_bitmap;
    if image.content_inset.is_some() && !direct_dib24 {
        return None;
    }
    let source_window = if let Some(crop) = image.crop {
        let source = crate::renderer::svg::compute_image_crop_src(
            crop,
            super::image_crop_reference(image),
            f64::from(width),
            f64::from(height),
        );
        // Hancom 2020 encodes the full JPEG when the zero-origin crop ends
        // within half a source pixel of the original raster. The subpixel
        // complete encoded raster is the Print source window. Keep the object
        // frame and editable crop; normalize only the output payload (IP
        // statistics report, p90 and p98).
        let jpeg_full_transfer = mime == "image/jpeg"
            && source.0 == 0.0
            && source.1 == 0.0
            && (-1e-8..=0.5).contains(&(f64::from(width) - source.2))
            && (-1e-8..=0.5).contains(&(f64::from(height) - source.3));
        // 24비트 BMP도 같다. 저장한 자르기 끝은 원본 크기를 60 HWPUNIT 격자로 반올림한
        // 값이라 그림 끝을 넘기도 한다(문서 이슈 #644 13쪽: 730×817의 54,780×61,260).
        let reference = super::image_crop_reference(image).unwrap_or((width * 75, height * 75));
        let dib_full_transfer = direct_dib24
            && (crop.0, crop.1) == (0, 0)
            && i64::from(crop.2).abs_diff(i64::from(reference.0)) <= 30
            && i64::from(crop.3).abs_diff(i64::from(reference.1)) <= 30;
        if source == (0.0, 0.0, f64::from(width), f64::from(height)) {
            None
        } else if jpeg_full_transfer || dib_full_transfer {
            Some([0, 0, width, height])
        } else {
            // 한컴의 불투명 BMP는 원본에 완전히 들어 있는 픽셀 창을 먼저 자른다.
            // 잘린 창도 고색수 품질과 RGB 원본을 같은 픽셀에서 구한다.
            if !retain_rgb || image.transform.has_transform() {
                return None;
            }
            let window = super::print_window::SourceWindow::for_image(image, width, height)?;
            if !window.contained || !window.is_partial() {
                return None;
            }
            Some(window.bounds)
        }
    } else {
        None
    };
    let target = if image.source_rect.is_some() || image.content_inset.is_some() {
        image.transformed_paint_bbox(&bbox)
    } else {
        image.transform.effective_image_bbox(&bbox)
    };
    let nominal_width = (target.width * crate::renderer::DEFAULT_DPI / dpi).floor();
    if !nominal_width.is_finite() || nominal_width <= 0.0 {
        return None;
    }
    let source_width = source_window.map_or(width, |[left, _, right, _]| right - left);
    // 원본 RGB를 전송하는 BMP와 JPEG는 실제 인쇄 폭(pt)과 전송 창의
    // 픽셀 폭으로 품질을 구한다. 먼저 화면 폭을 정수로 잘라 버리면
    // 1px 미만 차이로 양자화 표와 팔레트 경계까지 달라진다.
    let quality = if mime == "image/jpeg" || retain_rgb {
        super::print_codec::requested_quality(target.width * 72.0 / dpi, source_width)
    } else {
        (75.0 * nominal_width / f64::from(source_width))
            .floor()
            .clamp(35.0, 75.0) as u8
    };
    // 한컴 PDF 1-up 장치는 이 DIB의 RGB를 보존하면서 같은 팔레트별 JPEG 품질을 쓴다.
    // RGB555 장치의 Bayer 재구성과 JPEG 양자화 품질은 별도 단계다.
    let expand_rgb555 = if mime == "image/png" {
        print_png_rgb555.unwrap_or(image.hancom2024_print_bitmap)
    } else {
        dib32 || image.hancom2024_print_bitmap
    };
    let transfer = if retain_rgb {
        PrintJpegTransfer::PaletteQuality
    } else if expand_rgb555 {
        PrintJpegTransfer::Rgb555
    } else {
        PrintJpegTransfer::Direct
    };
    Some(PrintJpegPlan {
        data,
        mime,
        width,
        height,
        quality,
        transfer,
        source_window,
    })
}

pub(crate) fn print_jpeg_payload(
    image: &ImageNode,
    bbox: BoundingBox,
    dpi: f64,
    print_png_rgb555: Option<bool>,
    print_bmp_full_color: bool,
) -> Option<ResolvedImagePayload> {
    let PrintJpegPlan {
        data,
        mime,
        quality,
        transfer,
        source_window,
        ..
    } = print_jpeg_plan(
        image,
        bbox,
        dpi,
        print_png_rgb555,
        print_bmp_full_color,
        false,
    )?;
    let bytes = if mime == "image/jpeg" {
        // 한컴 2020 Print에서 원본 JPEG의 RGB를 유지하며 출력 폭으로 다시 압축한다.
        let mut bytes = super::print_fill_jpeg::recompress_original_rgb(data, quality)?;
        super::png_sampling::mark_print_jpeg(&mut bytes, false);
        bytes
    } else {
        encode_print_jpeg_window(data, quality, transfer, source_window)?
    };
    Some(ResolvedImagePayload {
        data: bytes,
        mime: "image/jpeg",
        // 품질은 배치에 종속된다. BinData 신원으로 다른 폭의 결과를 재사용하지 않는다.
        kind: if source_window.is_some() {
            ResolvedImageKind::OutputDeviceWindow
        } else {
            ResolvedImageKind::OutputDevice
        },
        suppress_effects: false,
    })
}

/// imgDim 없이 원점에서 시작한 자르기의 두 끝점이 마지막 픽셀의 번호를 가리키는지 본다.
/// 한/글은 자르지 않은 BMP의 끝점을 `(픽셀 수 - 1) × 75`로 적고 60HU 격자에 맞춘다.
/// 두 축이 모두 이 값이면 끝점은 전체 범위가 아니라 한 픽셀 앞이므로 75HU/px를 쓴다.
fn last_pixel_crop_reference(right: i32, bottom: i32, data: &[u8]) -> Option<(u32, u32)> {
    let header = crate::renderer::image_header::canvaskit_encoded_image_header(data)
        .filter(|header| header.is_within_decode_limits())?;
    let last = |end: i32, pixels: u32| {
        pixels > 1 && (i64::from(end) - (i64::from(pixels) - 1) * 75).abs() <= 30
    };
    (last(right, header.width) && last(bottom, header.height))
        .then_some((header.width * 75, header.height * 75))
}

/// 한컴 2020 Print는 아래쪽을 자른 24비트 BMP의 끝에 원본 표본 여유를 둔다.
/// JPEG 전송 창과 가시 클립은 같은 장치 원점을 사용한다.
pub(crate) fn print_bottom_cropped_bmp(
    image: &ImageNode,
    bbox: BoundingBox,
    logical: BoundingBox,
    dpi: f64,
    frame: PrintRasterFrame,
    print_bmp_full_color: bool,
) -> Option<(BoundingBox, BoundingBox, ResolvedImagePayload)> {
    let (left, top, right, bottom) = image.crop?;
    // 원본 크기가 자르기 끝점과 같으면 imgDim 이 아니라 그 끝점에서 온 값이다.
    let last_pixel_reference = image
        .original_size_hu
        .is_none_or(|(width, height)| (width as i32, height as i32) == (right, bottom))
        .then(|| last_pixel_crop_reference(right, bottom, image.data.as_deref()?))
        .flatten();
    let (reference_width, reference_height) = last_pixel_reference.or(image.original_size_hu)?;
    // #593 91·121쪽과 #360 23쪽의 두 축 자르기 끝은 60 HU 격자에 있으며
    // 원본 기준보다 31~90 HU 작다. 실제 부분 선택과 구별한다.
    let preceding_tick = |extent: u32, end: i32| {
        end > 0 && end % 60 == 0 && (31..=90).contains(&(i64::from(extent) - i64::from(end)))
    };
    let both_edges = print_bmp_full_color
        && !image.transform.has_transform()
        && preceding_tick(reference_width, right)
        && preceding_tick(reference_height, bottom);
    if image.hancom2024_print_bitmap
        || image.fill_mode.is_some()
        || image.content_inset.is_some()
        || image.source_rect.is_some()
        || image.transform.skew.is_some()
        || image.transform.image_frame_ratio.is_some()
        || image.pre_rotation_ratio.is_some()
        || left != 0
        || top != 0
        || (!both_edges
            && last_pixel_reference.is_none()
            && i64::from(right) != i64::from(reference_width))
        || bottom <= 0
        || i64::from(bottom) >= i64::from(reference_height)
    {
        return None;
    }
    let data = image.data.as_deref()?;
    if detect_image_mime_type(data) != "image/bmp" || !is_rgb_bmp(data, 24) {
        return None;
    }
    let plan = print_jpeg_plan(image, bbox, dpi, None, true, false)?;
    let (rows, draw, clip, device, quality) = if both_edges {
        // 저장 imgDim이 있으면 우선하고 없으면 노드가 보충한 75 HU/px를 쓴다.
        // 물리 밀도가 있거나 기준 크기가 다르거나 띠 전송이 필요하면 기존 경로에 맡긴다.
        if data.get(38..46) != Some(&[0; 8])
            || reference_width.abs_diff(plan.width.checked_mul(75)?) > 30
            || reference_height.abs_diff(plan.height.checked_mul(75)?) > 30
            || u64::from(plan.width) * u64::from(plan.height) > 1 << 20
        {
            return None;
        }
        // 원본 개체의 60 HU 격자로 복원한 다음 정수 HWPUNIT, 600dpi 순으로
        // 반올림한다. 그리기 크기만 늘리고 원래 그림의 네 클립 경계는 유지한다.
        let full_hu = |size: f64, extent: u32, end: i32| {
            let grid = (f64::from(extent) / 60.0).round() * 60.0;
            (size * 7200.0 / dpi * grid / f64::from(end)).round()
        };
        // 원본 HU는 종이 축을 적용하기 전의 조판 크기로 복원한다.
        let mut values = frame.values();
        values[4] = (full_hu(logical.width, reference_width, right) / 12.0).round();
        values[5] = (full_hu(logical.height, reference_height, bottom) / 12.0).round();
        let device = PrintRasterFrame::from_values(values)?;
        // 두 축을 잘라 전송한 경우 바깥 클립도 JPEG와 같은 장치 좌표를 쓴다.
        // 첫 표본을 올림한 일반 그림 틀로 다시 자르면 맨 위 가로선이 사라진다.
        let [pw, ph, l, t, w, h, r, b] = values;
        let unit = |page: f64| (page / 100.0 + 1e-9).floor() / (page / 12.0).round() * dpi / 72.0;
        let (sx, sy) = (unit(pw), unit(ph));
        if !sx.is_finite() || !sy.is_finite() || sx <= 0.0 || sy <= 0.0 {
            return None;
        }
        let draw = BoundingBox::new(l * sx, t * sy, w * sx, h * sy);
        let clip = BoundingBox::new(l * sx, t * sy, (r - l) * sx, (b - t) * sy);
        let quality = super::print_codec::requested_quality(bbox.width * 72.0 / dpi, plan.width);
        (plan.height, draw, clip, device, quality)
    } else {
        let visible_rows = f64::from(bottom) * f64::from(plan.height) / f64::from(reference_height);
        let rows = ((visible_rows.round() as u32) + 3).min(plan.height);
        let height_ratio = f64::from(rows) / visible_rows;
        let width_ratio = f64::from(reference_width) / f64::from(right);
        let draw = BoundingBox::new(
            bbox.x,
            bbox.y,
            bbox.width * width_ratio,
            bbox.height * height_ratio,
        );
        (
            rows,
            draw,
            bbox,
            frame.with_draw_size_ratio(width_ratio, height_ratio)?,
            plan.quality,
        )
    };
    let mut data = encode_print_jpeg_window(
        plan.data,
        quality,
        plan.transfer,
        Some([0, 0, plan.width, rows]),
    )?;
    device.attach(&mut data);
    Some((
        draw,
        clip,
        ResolvedImagePayload {
            data,
            mime: "image/jpeg",
            kind: ResolvedImageKind::OutputDeviceWindow,
            suppress_effects: false,
        },
    ))
}

/// 한컴 Print의 전송 방식에 따라 큰 비트맵을 JPEG 띠로 나눈다.
/// `whole`이면 같은 화소를 나누지 않고 한 장으로 압축한다. 품질은 전체 색 수로 정한다.
pub(crate) fn print_jpeg_bands(
    image: &ImageNode,
    bbox: BoundingBox,
    dpi: f64,
    print_png_rgb555: Option<bool>,
    frame: PrintRasterFrame,
    master_page: bool,
    whole: bool,
) -> Option<Vec<(BoundingBox, ResolvedImagePayload)>> {
    let source = image.data.as_deref()?;
    let format = match detect_image_mime_type(source) {
        "image/jpeg" => image::ImageFormat::Jpeg,
        "image/png" => image::ImageFormat::Png,
        "image/bmp" if is_rgb_bmp(source, 24) => image::ImageFormat::Bmp,
        _ => return None,
    };
    if image.hancom2024_print_bitmap && format == image::ImageFormat::Png && image.crop.is_some() {
        return cropped_print_png_bands(image, bbox, dpi, frame, whole);
    }
    // 한컴 2024는 큰 본문 JPEG는 띠로 보내고, 바탕쪽 JPEG는 여러 쪽에서
    // 같은 원본 한 장을 재사용한다. 잘린 PNG의 별도 처리는 위에서 마친다.
    if (image.hancom2024_print_bitmap && (master_page || format != image::ImageFormat::Jpeg))
        || image.transform.has_transform()
        || image.fill_mode.is_some()
        || image.content_inset.is_some()
        || image.source_rect.is_some()
    {
        return None;
    }
    let PrintJpegPlan {
        data,
        width,
        height,
        quality,
        transfer,
        source_window,
        ..
    } = print_jpeg_plan(image, bbox, dpi, print_png_rgb555, false, true).or_else(|| {
        (format == image::ImageFormat::Bmp)
            .then(|| print_jpeg_plan(image, bbox, dpi, None, true, false))
            .flatten()
    })?;
    let (first_column, first_source_row, end_source_row, draw, frame) =
        if let Some([left, _, right, _]) = source_window {
            if format != image::ImageFormat::Bmp || (left == 0 && right == width) {
                return None;
            }
            let (x, y, crop_width, crop_height) = crate::renderer::svg::compute_image_crop_src(
                image.crop?,
                super::image_crop_reference(image),
                f64::from(width),
                f64::from(height),
            );
            // 용지 안에서 시작하는 24비트 BMP는 원본 너비로 전송하고 그림 프레임에서 자른다.
            // #10298 독립 PDF의 두 JPEG 띠는 위아래 경계에 각각 3개 표본을 남긴다.
            let first = (y.round() as u32).saturating_sub(3);
            let end = ((y + crop_height).round() as u32)
                .saturating_add(3)
                .min(height);
            let scale_x = bbox.width / crop_width;
            let scale_y = bbox.height / crop_height;
            // 원본의 왼쪽이 인쇄 장치 밖이면 그 부분은 JPEG에 들어가지 않는다.
            // 원본 폭으로 투영한 장치 좌표에서 첫 열을 정하고 오른쪽 끝은 유지한다.
            let device = frame.values();
            let first_column = (x - device[2] * crop_width / device[4])
                .round()
                .clamp(0.0, f64::from(left)) as u32;
            let draw = BoundingBox::new(
                bbox.x - (x - f64::from(first_column)) * scale_x,
                bbox.y + (f64::from(first) - y) * scale_y,
                f64::from(width.checked_sub(first_column)?) * scale_x,
                f64::from(end.checked_sub(first)?) * scale_y,
            );
            (
                first_column,
                first,
                end,
                draw,
                frame.with_image_draw_rect(bbox, draw)?,
            )
        } else if transfer == PrintJpegTransfer::Direct || format == image::ImageFormat::Jpeg {
            (0, 0, height, bbox, frame)
        } else {
            return None;
        };
    // 독립 AIFT 9·19·25·37·40쪽에서 각각 316·270·493·595·432행씩 전송됐다.
    // 연구용역보고서 118쪽의 1297×922 BMP도 한컴 2020·2024에서 461행 두 띠로 나뉜다.
    // 전송 폭에서 각 띠가 1 Mi 픽셀 이내가 될 때까지 높이를 반으로 줄인다.
    const MAX_BAND_PIXELS: u64 = 1 << 20;
    let transfer_rows = end_source_row.checked_sub(first_source_row)?;
    let transfer_width = width.checked_sub(first_column)?;
    let jpeg = format == image::ImageFormat::Jpeg;
    // 원본 전체를 보내는 24비트 BMP도 JPEG와 같은 분할을 쓴다.
    // 원본 바깥을 잘라 전송한 창은 기존 분할을 보존한다.
    let band_rows = if jpeg || (format == image::ImageFormat::Bmp && source_window.is_none()) {
        // #8480 원본 JPEG는 전체 픽셀로 띠 수를 먼저 구해 행을 균등 분할한다.
        // 한컴 Print 1766×1293 → 431×3행, 1290×876 → 438×2행,
        // 1890×2775 → 463×5행과 마지막 460행. DIB의 이등분과 구분한다.
        let count = (u64::from(width) * u64::from(transfer_rows)).div_ceil(MAX_BAND_PIXELS);
        transfer_rows.div_ceil(u32::try_from(count).ok()?.max(1))
    } else {
        let mut rows = transfer_rows;
        while u64::from(transfer_width) * u64::from(rows) > MAX_BAND_PIXELS {
            rows = rows.div_ceil(2);
        }
        rows
    };
    if band_rows == transfer_rows {
        return None;
    }
    let band_rows = if whole { transfer_rows } else { band_rows };
    let rgb = if jpeg {
        let rgb = super::print_tone::decode_jpeg_fill_rgb(data)?;
        if super::print_codec::palette_len(&rgb) < 32 {
            return None;
        }
        rgb
    } else {
        let decoded = decode_image_with_format_limited(data, format)?.into_rgba8();
        let colors = opaque_palette(&decoded)?;
        if colors.len() < 32 {
            return None;
        }
        image::DynamicImage::ImageRgba8(decoded).into_rgb8()
    };
    let pixels = if first_column == 0 {
        let stride = usize::try_from(width).ok()?.checked_mul(3)?;
        let start = usize::try_from(first_source_row)
            .ok()?
            .checked_mul(stride)?;
        let end = usize::try_from(end_source_row).ok()?.checked_mul(stride)?;
        Cow::Borrowed(rgb.as_raw().get(start..end)?)
    } else {
        let window = image::imageops::crop_imm(
            &rgb,
            first_column,
            first_source_row,
            transfer_width,
            transfer_rows,
        );
        Cow::Owned(window.to_image().into_raw())
    };
    encode_rgb_bands(
        &pixels,
        transfer_width,
        transfer_rows,
        band_rows,
        |band| {
            // 한컴은 용지 경계에서 잘라낸 뒤 실제 전송할 띠마다 원본 색 수를 센다.
            if transfer == PrintJpegTransfer::PaletteQuality && quality > 70 {
                super::print_codec::quality_for_palette(
                    quality,
                    super::print_codec::palette_len_bytes(band),
                )
            } else {
                quality
            }
        },
        draw,
        frame,
    )
}

// #10762. 인쇄 창 안에서만 불투명인 큰 PNG는 그 창을 JPEG 띠로 전송한다.
// 원본 바깥 여백의 alpha나 그림 전체 크기로 창의 색상 정책을 고르지 않는다.
fn cropped_print_png_bands(
    image: &ImageNode,
    bbox: BoundingBox,
    dpi: f64,
    frame: PrintRasterFrame,
    whole: bool,
) -> Option<Vec<(BoundingBox, ResolvedImagePayload)>> {
    if image.transform.has_transform() || image.fill_mode.is_some() || image.source_rect.is_some() {
        return None;
    }
    let source = image.data.as_deref()?;
    if image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || image.content_inset.is_some()
        || super::png_sampling::pdf_source(source)
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let header =
        super::canvaskit_encoded_image_header(source).filter(|h| h.is_within_decode_limits())?;
    let (left, top, right, bottom) = image.crop?;
    let (ref_w, ref_h) = super::image_crop_reference(image)?;
    if ref_w == 0
        || ref_h == 0
        || left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || i64::from(right) > i64::from(ref_w)
        || i64::from(bottom) > i64::from(ref_h)
    {
        return None;
    }
    let edge = |n: i32, pixels: u32, reference: u32| {
        (i64::from(n) * i64::from(pixels) / i64::from(reference)) as u32
    };
    let x = edge(left, header.width, ref_w);
    let y = edge(top, header.height, ref_h);
    let width = edge(right, header.width, ref_w).checked_sub(x)?;
    let height = edge(bottom, header.height, ref_h).checked_sub(y)?;
    if width != edge(right - left, header.width, ref_w)
        || height != edge(bottom - top, header.height, ref_h)
    {
        return None;
    }
    let count = (u64::from(width) * u64::from(height)).div_ceil(1 << 20);
    if count <= 1 {
        return None;
    }
    let band_rows = if whole {
        height
    } else {
        height.div_ceil(u32::try_from(count).ok()?)
    };
    let rgba = decode_image_with_format_limited(source, image::ImageFormat::Png)?.into_rgba8();
    let view = image::imageops::crop_imm(&rgba, x, y, width, height).to_image();
    if opaque_palette(&view)?.len() < 32 || rgba.pixels().all(|pixel| pixel[3] == 255) {
        return None;
    }
    let quality = super::print_codec::requested_quality(bbox.width * 72.0 / dpi, width);
    let rgb = image::DynamicImage::ImageRgba8(view).into_rgb8();
    encode_rgb_bands(
        rgb.as_raw(),
        width,
        height,
        band_rows,
        |_| quality,
        bbox,
        frame,
    )
}

fn encode_rgb_bands(
    pixels: &[u8],
    width: u32,
    transfer_rows: u32,
    band_rows: u32,
    quality: impl Fn(&[u8]) -> u8,
    draw: BoundingBox,
    frame: PrintRasterFrame,
) -> Option<Vec<(BoundingBox, ResolvedImagePayload)>> {
    let row_bytes = usize::try_from(width).ok()?.checked_mul(3)?;
    let band_bytes = row_bytes.checked_mul(usize::try_from(band_rows).ok()?)?;
    let mut bands = Vec::new();
    for (band, pixels) in pixels.chunks(band_bytes).enumerate() {
        let first_row = u32::try_from(band).ok()?.checked_mul(band_rows)?;
        let rows = u32::try_from(pixels.len() / row_bytes).ok()?;
        let end_row = first_row.checked_add(rows)?;
        let mut data = encode_rgb(pixels, width, rows, quality(pixels), false)?;
        frame
            .vertical_band(first_row, end_row, transfer_rows)?
            .attach(&mut data);
        let scale = draw.height / f64::from(transfer_rows);
        bands.push((
            BoundingBox::new(
                draw.x,
                draw.y + f64::from(first_row) * scale,
                draw.width,
                f64::from(rows) * scale,
            ),
            ResolvedImagePayload {
                data,
                mime: "image/jpeg",
                kind: ResolvedImageKind::OutputDeviceWindow,
                suppress_effects: false,
            },
        ));
    }
    Some(bands)
}

/// 중첩 메타파일 자원도 동일한 팔레트·양자화·전달 마커를 소비한다.
/// 최초 사용 품질을 고르는 책임과 현재 배치의 프레임 책임은 호출자에게 있다.
pub(crate) fn encode_print_jpeg(
    data: &[u8],
    quality: u8,
    transfer: PrintJpegTransfer,
) -> Option<Vec<u8>> {
    encode_print_jpeg_window(data, quality, transfer, None)
}

fn encode_print_jpeg_window(
    data: &[u8],
    quality: u8,
    transfer: PrintJpegTransfer,
    bounds: Option<[u32; 4]>,
) -> Option<Vec<u8>> {
    if !(35..=75).contains(&quality) {
        return None;
    }
    let format = match detect_image_mime_type(data) {
        "image/bmp" => image::ImageFormat::Bmp,
        "image/png" => image::ImageFormat::Png,
        "image/gif" => image::ImageFormat::Gif,
        _ => return None,
    };
    crate::renderer::image_header::canvaskit_encoded_image_header(data)
        .filter(|header| header.is_within_decode_limits())?;
    memoized(
        Conversion::PrintJpeg {
            quality,
            transfer,
            bounds,
        },
        data,
        || {
            let decoded = decode_image_with_format_limited(data, format)?;
            let mut decoded = if let Some([left, top, right, bottom]) = bounds {
                if right > decoded.width() || bottom > decoded.height() {
                    return None;
                }
                decoded
                    .crop_imm(left, top, right - left, bottom - top)
                    .to_rgba8()
            } else {
                decoded.to_rgba8()
            };
            let (width, height) = decoded.dimensions();
            // RGB555 전달과 JPEG 품질은 서로 다른 팔레트 경계를 소비한다.
            // 변환 전 원본에서 큰 경계까지 세고 알파 검사는 모든 픽셀에서 유지한다.
            let mut colors = opaque_palette(&decoded)?;
            if colors.len() < 32 {
                // 적은 색의 그림은 모서리를 완화한 결과의 색 수로 압축 방식을 정한다.
                // 28색 742×583과 31색 557×48은 완화 뒤 32색을 넘어 JPEG로 전달됐다.
                if width * height <= LOSSLESS_ICON_PIXELS {
                    return None;
                }
                decoded = super::print_corner_smooth::smooth_corners(&decoded);
                colors = opaque_palette(&decoded)?;
                if colors.len() < 32 {
                    return None;
                }
            }
            let quality = if transfer != PrintJpegTransfer::Direct {
                super::print_codec::quality_for_palette(quality, colors.len())
            } else {
                quality
            };
            colors.extend([[0, 0, 0], [255, 255, 255]]);
            let reconstruction = transfer == PrintJpegTransfer::Rgb555 && colors.len() > 256;
            if reconstruction {
                // 257색 이상 전달은 RGB555 장치의 4×4 ordered dither를 거친다.
                // 단순 c + (c >> 5)는 평균 명도만 근사하며 저명도 타일의 실제
                // JPEG AC 성분을 잃는다. 독립 1..255 타일의 decoder pixels로 확인했다.
                const BAYER: [[u8; 4]; 4] =
                    [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
                for (x, y, pixel) in decoded.enumerate_pixels_mut() {
                    for channel in &mut pixel.0[..3] {
                        // 독립 125..129행의 원본들은 y-height 위상을 따른다.
                        // 배치 좌표가 아니라 DIB scan surface의 원본 높이가 정한다.
                        let threshold =
                            BAYER[(y as usize + 4 - height as usize % 4) % 4][x as usize % 4];
                        let value = (*channel & 0xf8)
                            .saturating_add(u8::from(2 * (*channel & 7) > threshold) * 8)
                            .min(248);
                        *channel = value.saturating_add(value >> 5);
                    }
                }
            }
            let rgb = image::DynamicImage::ImageRgba8(decoded).to_rgb8();
            encode_rgb(rgb.as_raw(), width, height, quality, reconstruction)
        },
    )
}

fn opaque_palette(decoded: &image::RgbaImage) -> Option<HashSet<[u8; 3]>> {
    let mut colors = HashSet::with_capacity(1025);
    let mut previous = None;
    for pixel in decoded.pixels() {
        if pixel[3] != 255 {
            return None;
        }
        if colors.len() <= 1024 {
            let rgb = [pixel[0], pixel[1], pixel[2]];
            if previous.replace(rgb) != Some(rgb) {
                colors.insert(rgb);
            }
        }
    }
    Some(colors)
}

pub(super) fn encode_rgb(
    bytes: &[u8],
    width: u32,
    height: u32,
    quality: u8,
    reconstruction: bool,
) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut encoder = Encoder::new(&mut output, quality);
    encoder.set_sampling_factor(SamplingFactor::F_2_2);
    encoder.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
    encoder
        .encode(
            bytes,
            width.try_into().ok()?,
            height.try_into().ok()?,
            ColorType::Rgb,
        )
        .ok()?;
    super::png_sampling::mark_print_jpeg(&mut output, reconstruction);
    Some(output)
}
