//! Print 비트맵의 source 창. 팔레트 색 수를 세는 완전 내포 창과 구분한다.

use crate::renderer::render_tree::ImageNode;

// source를 CPU에서 잘라 실제 출력 자원을 만들 때만 쓰는 제한이다.
// 최종 PNG 창은 기존8192px·32Mpix 검사도 별도로 통과해야 한다.
// Native의 source raster 준비와 같은64Mpix 안에서만 디코드한다.
const MAX_SOURCE_PIXELS: u64 = crate::renderer::image_header::CANVASKIT_MAX_IMAGE_PIXELS * 2;

fn source_header(
    bytes: &[u8],
) -> Option<crate::renderer::image_header::CanvasKitEncodedImageHeader> {
    crate::renderer::image_header::canvaskit_encoded_image_header(bytes).filter(|header| {
        header.width <= crate::renderer::image_header::CANVASKIT_MAX_IMAGE_DIMENSION
            && header.height <= crate::renderer::image_header::CANVASKIT_MAX_IMAGE_DIMENSION
            && u64::from(header.width) * u64::from(header.height) <= MAX_SOURCE_PIXELS
    })
}

/// 2020 Print에서 그림 바이트를 교체한 뒤 예전 자르기 범위가 남은 경우다.
/// imgDim이나 물리 해상도가 없고 두 끝점이 기본 픽셀 범위를 벗어나더라도,
/// 한 축이 정하는 등방 배율로 다른 축까지 담을 수 있으면 그 배율을 보존한다.
pub(crate) fn intersect_print_bitmap_crop(image: &mut ImageNode) {
    let Some((left, top, right, bottom)) = image.crop else {
        return;
    };
    if image.original_size_hu.is_some()
        || image.fill_mode.is_some()
        || image.source_rect.is_some()
        || image.content_inset.is_some()
        || image.external_path.is_some()
        || image.effect != crate::model::image::ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || (left == 0) == (top == 0)
    {
        return;
    }
    let Some(bytes) = image
        .data
        .as_deref()
        .filter(|b| b.len() <= crate::model::bin_data::MAX_BIN_DATA_BYTES)
    else {
        return;
    };
    if !matches!(
        super::detect_image_mime_type(bytes),
        "image/jpeg" | "image/png"
    ) {
        return;
    }
    let Some(header) =
        super::canvaskit_encoded_image_header(bytes).filter(|h| h.is_within_decode_limits())
    else {
        return;
    };
    // 헤더 한도를 확인했으므로 75 HWPUNIT/px 변환은 i32 범위 안이다.
    let (width, height) = (header.width as i32 * 75, header.height as i32 * 75);
    if right <= width || bottom <= height {
        return;
    }
    let x_extent = i64::from(right) * i64::from(height);
    let y_extent = i64::from(bottom) * i64::from(width);
    if (left == 0 && y_extent <= x_extent) || (top == 0 && x_extent <= y_extent) {
        return;
    }
    // 물리 단위가 없는 정사각 픽셀 JFIF와 IHDR·IDAT·IEND만 있는 RGB
    // PNG에만 적용한다. pHYs나 EXIF가 있으면 해상도를 추측하지 않는다.
    use crate::renderer::image_header::{find_jpeg_segment, CanvasKitEncodedImageFormat};
    let plain = match header.format {
        CanvasKitEncodedImageFormat::Png => {
            let Some([a, b, c, d, rest @ ..]) = bytes.get(33..) else {
                return;
            };
            let size = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
            bytes.get(24..26) == Some(&[8, 2])
                && rest.starts_with(b"IDAT")
                && rest.len().checked_sub(4 + 4 + 12) == Some(size)
                && rest.ends_with(b"\0\0\0\0IEND\xae\x42\x60\x82")
        }
        CanvasKitEncodedImageFormat::Jpeg => {
            bytes.starts_with(b"\xff\xd8\xff\xe0\x00\x10JFIF\0")
                && bytes.get(13) == Some(&0)
                && bytes.get(14..16) == bytes.get(16..18)
                && bytes.get(14..16) != Some(&[0, 0])
                && bytes.ends_with(b"\xff\xd9")
                && find_jpeg_segment(bytes, |marker, payload| {
                    matches!(marker, 0xe1..=0xef)
                        || (marker == 0xe0 && bytes.get(6..20) != Some(payload))
                })
                .is_none()
        }
        _ => false,
    };
    if !plain {
        return;
    }
    // 원본 밖에서 시작하면 빈 선택을 유지해야 전체 그림이 다시 나타나지 않는다.
    image.original_size_hu = Some((width as u32, height as u32));
    image.crop = Some((left.min(width), top.min(height), width, height));
}

/// 독립 한컴 2024 Print의 JPEG 자원은 원점과 길이를 각각 정수화한다.
/// 끝점 ceil/floor로 완전히 포함된 픽셀만 고르면 원점이 한 픽셀 밀리고,
/// 원점의 소수부에 따라 길이도 줄어든다. source IR과 BinData를 유지하고
/// 복제된 Print paint에만 픽셀 좌표 창을 발행한다.
pub(crate) fn publish_print_jpeg_crop(image: &mut ImageNode) {
    if !image.hancom2024_print_bitmap {
        return;
    }
    let Some((left, top, right, bottom)) = image.crop else {
        return;
    };
    let Some((ref_width, ref_height)) = image.original_size_hu.filter(|&(w, h)| w > 0 && h > 0)
    else {
        return;
    };
    if left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || i64::from(right) > i64::from(ref_width)
        || i64::from(bottom) > i64::from(ref_height)
    {
        return;
    }
    let Some(data) = image
        .data
        .as_deref()
        .filter(|bytes| super::detect_image_mime_type(bytes) == "image/jpeg")
    else {
        return;
    };
    let Some(header) = source_header(data) else {
        return;
    };
    let quantize = |value: i32, pixels: u32, reference: u32| {
        (i64::from(value) * i64::from(pixels) / i64::from(reference)) as i32
    };
    let x = quantize(left, header.width, ref_width);
    let y = quantize(top, header.height, ref_height);
    let width = quantize(right - left, header.width, ref_width);
    let height = quantize(bottom - top, header.height, ref_height);
    if width == 0 || height == 0 {
        return;
    }
    image.crop = Some((x, y, x + width, y + height));
    image.original_size_hu = Some((header.width, header.height));
}

/// 같은 정수 source 창은 실제 crop 여부에 따라 축소 필터가 갈라지면 안 된다.
/// 창을 한 번 발행하고 Native·Canvas·SVG는 일반 source raster로 재생한다.
/// 최종 장치 표본(OutputDevice)이 아니므로 기존 저역 통과는 유지한다.
pub(crate) fn resolve_print_jpeg_window(
    image: &mut ImageNode,
    resolved: Option<&crate::paint::ResolvedImagePayload>,
) -> Option<crate::paint::ResolvedImagePayload> {
    use crate::model::style::ImageFillMode;
    use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
    if !image.hancom2024_print_bitmap
        || !matches!(
            image.fill_mode,
            None | Some(ImageFillMode::FitToSize | ImageFillMode::Total)
        )
        || resolved.is_some_and(|p| {
            matches!(
                p.kind,
                ResolvedImageKind::OutputDevice | ResolvedImageKind::BakedWatermark
            )
        })
    {
        return None;
    }
    let original = image.data.as_deref()?;
    if super::detect_image_mime_type(original) != "image/jpeg" {
        return None;
    }
    let data = resolved.map_or(original, |payload| payload.data.as_slice());
    let header = source_header(data)?;
    if image.original_size_hu != Some((header.width, header.height)) {
        return None;
    }
    let (left, top, right, bottom) = image.crop?;
    if left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || i64::from(right) > i64::from(header.width)
        || i64::from(bottom) > i64::from(header.height)
    {
        return None;
    }
    let window_header = crate::renderer::image_header::CanvasKitEncodedImageHeader {
        width: (right - left) as u32,
        height: (bottom - top) as u32,
        ..header
    };
    if !window_header.is_within_decode_limits() {
        return None;
    }
    let bounds = [left as u32, top as u32, right as u32, bottom as u32];
    let bytes = super::memoized(super::Conversion::PrintJpegWindow { bounds }, data, || {
        let format = image::ImageFormat::from_mime_type(super::detect_image_mime_type(data))?;
        let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(crate::renderer::image_header::CANVASKIT_MAX_IMAGE_DIMENSION);
        limits.max_image_height =
            Some(crate::renderer::image_header::CANVASKIT_MAX_IMAGE_DIMENSION);
        limits.max_alloc = Some(MAX_SOURCE_PIXELS.saturating_mul(4));
        reader.limits(limits);
        let decoded = reader.decode().ok()?;
        let window = decoded.crop_imm(
            bounds[0],
            bounds[1],
            bounds[2] - bounds[0],
            bounds[3] - bounds[1],
        );
        let mut output = std::io::Cursor::new(Vec::new());
        window.write_to(&mut output, image::ImageFormat::Png).ok()?;
        Some(output.into_inner())
    })?;
    let suppress_effects = resolved.is_some_and(|payload| payload.suppress_effects);
    image.crop = None;
    image.original_size_hu = None;
    Some(ResolvedImagePayload {
        data: bytes,
        mime: "image/png",
        kind: ResolvedImageKind::SourceWindow,
        suppress_effects,
    })
}
