//! Direct PDF: keep static admission independent from conversion. A positive
//! result still requires successful decoding and placement on the PDF canvas.
use crate::model::{bin_data::MAX_BIN_DATA_BYTES, image::ImageEffect, style::ImageFillMode};
use crate::renderer::{
    image_header, image_resolver,
    render_tree::{BoundingBox, ImageNode},
};
use skia_safe::{
    codec, images, Canvas, ColorSpace, Data, IRect, Image, Paint, PictureRecorder, Rect, RoundOut,
    SamplingOptions,
};

use super::cache::{byte_key, CacheKey};
use super::image_cache::{CachedImageResource, ImageResourceCache};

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
/// 무손실로 저장한다. 그래서 압축 바이트를 유지하는 JPEG는 창으로 클립한 뒤 전체를 배치한다.
/// 화소로 저장되는 그림은 색 필터를 적용한 창 화소만 싣는다. 창 경계가 화소 중간이면 가장자리
/// 화소가 밖으로 나오므로 같은 클립을 쓴다.
pub(super) fn draw(
    canvas: &Canvas,
    cache: &ImageResourceCache,
    image: &Image,
    encoded: &Data,
    src: Option<Rect>,
    dst: Rect,
    options: SamplingOptions,
    paint: &Paint,
    filter: &impl std::fmt::Debug,
) {
    let stored = stored_order_jpeg(canvas, cache, encoded, src, dst);
    let (image, encoded) = stored
        .as_ref()
        .map_or((image, encoded), |(image, encoded)| (image, encoded));
    let full = IRect::from_size(image.dimensions());
    let filtered = paint.color_filter().is_some();
    let mut window = full;
    if let Some(src) = src.filter(|_| filtered || !keeps_jpeg_bytes(encoded)) {
        let covered: IRect = src.round_out();
        let Some(visible) = IRect::intersect(&covered, &full) else {
            return;
        };
        window = visible;
    }
    let mut paint = paint.clone();
    let derived = (filtered || window != full)
        .then(|| pixels(cache, image, encoded, window, &paint, filter))
        .flatten();
    let image = if let Some(derived) = &derived {
        paint.set_color_filter(None);
        derived
    } else {
        window = full;
        image
    };
    let Some(src) = src else {
        canvas.draw_image_rect_with_sampling_options(image, None, dst, options, &paint);
        return;
    };
    let (sx, sy) = (dst.width() / src.width(), dst.height() / src.height());
    let placed = Rect::from_xywh(
        dst.left + (window.left as f32 - src.left) * sx,
        dst.top + (window.top as f32 - src.top) * sy,
        window.width() as f32 * sx,
        window.height() as f32 * sy,
    );
    canvas.save();
    canvas.clip_rect(dst, None, true);
    canvas.draw_image_rect_with_sampling_options(image, None, placed, options, &paint);
    canvas.restore();
}

/// 색 필터를 적용한 창 화소의 지연 그림. Skia는 그림의 신원으로 PDF 객체를 재사용하므로, 색 필터나
/// 원본 창을 배치마다 붙이면 같은 화소를 배치 수만큼 저장한다. 화소는 PDF에 실을 때만 만들고
/// 캐시에는 압축 원본의 참조를 남긴다. 펼친 크기로 셈하지 않으므로 큰 그림도 한 번만 싣는다.
fn pixels(
    cache: &ImageResourceCache,
    image: &Image,
    encoded: &Data,
    window: IRect,
    paint: &Paint,
    filter: &impl std::fmt::Debug,
) -> Option<Image> {
    let edges = [window.left, window.top, window.right, window.bottom];
    let key = byte_key(b"pdf-pixels", encoded, &(edges, filter));
    if let Some(CachedImageResource::Decoded { image, .. }) = cache.get(key, false) {
        return Some(image);
    }
    let mut effect = Paint::default();
    effect.set_color_filter(paint.color_filter());
    let mut recorder = PictureRecorder::new();
    recorder
        .begin_recording(Rect::from_isize(window.size()), false)
        .draw_image_with_sampling_options(
            image,
            (-window.left, -window.top),
            SamplingOptions::default(),
            Some(&effect),
        );
    let derived = images::deferred_from_picture(
        recorder.finish_recording_as_picture(None)?,
        window.size(),
        None,
        None,
        images::BitDepth::U8,
        ColorSpace::new_srgb(),
        None,
    )?;
    retain(cache, key, &derived, encoded);
    Some(derived)
}

fn retain(cache: &ImageResourceCache, key: Option<CacheKey>, image: &Image, encoded: &Data) {
    let Some(key) = key else {
        return;
    };
    cache.insert(
        key,
        CachedImageResource::Decoded {
            image: image.clone(),
            encoded: encoded.clone(),
            binary_requested: false,
            binary_preprocessed: false,
        },
        encoded.len(),
    );
}

/// Skia의 PDF 기록기가 압축 바이트를 그대로 싣는 JPEG인가. YCbCr이나 회색으로 부호화되고 EXIF
/// 방향이 없어야 한다. 나머지는 가려진 부분까지 무손실 화소로 펼친다.
fn keeps_jpeg_bytes(encoded: &Data) -> bool {
    image_resolver::detect_image_mime_type(encoded) == "image/jpeg"
        && !image_resolver::jpeg_is_four_component(encoded)
        && !jpeg_is_rgb_coded(encoded)
        && codec::Codec::from_data(encoded.clone())
            .is_some_and(|codec| codec.origin() == codec::EncodedOrigin::TopLeft)
}

/// 3성분 JPEG의 성분이 RGB인가. libjpeg와 같이 JFIF, Adobe 변환 값, 성분 번호 순으로 판정한다.
fn jpeg_is_rgb_coded(encoded: &[u8]) -> bool {
    let segment = |wanted: u8, prefix: &[u8]| {
        image_header::find_jpeg_segment(encoded, |marker, data| {
            marker == wanted && data.starts_with(prefix)
        })
        .map(|range| &encoded[range])
    };
    if segment(0xe0, b"JFIF\0").is_some() {
        return false;
    }
    if let Some(transform) = segment(0xee, b"Adobe").and_then(|adobe| adobe.get(11)) {
        return *transform == 0;
    }
    image_header::find_jpeg_segment(encoded, |marker, data| {
        // SOF: 정밀도 1, 높이 2, 너비 2, 성분 수 1, 성분마다 번호·표본비·양자화표 3바이트.
        matches!(marker, 0xc0..=0xc2)
            && data.get(5) == Some(&3)
            && [6, 9, 12].map(|at| data.get(at).copied()) == [b'R', b'G', b'B'].map(Some)
    })
    .is_some()
}

/// 래스터 쪽은 크게 줄이는 JPEG를 EXIF 방향으로 돌리지 않고 저장된 화소에서 표본화한다. 같은
/// 부분이 보이도록 그때는 방향 값만 없앤 JPEG를 쓴다. 압축 바이트도 그대로 실을 수 있다.
fn stored_order_jpeg(
    canvas: &Canvas,
    cache: &ImageResourceCache,
    encoded: &Data,
    src: Option<Rect>,
    dst: Rect,
) -> Option<(Image, Data)> {
    let upright = image_resolver::upright_jpeg(encoded)?;
    let matrix = canvas.local_to_device_as_3x3();
    if matrix.has_perspective()
        || matrix.skew_x() != 0.0
        || matrix.skew_y() != 0.0
        || matrix.scale_x() <= 0.0
        || matrix.scale_y() <= 0.0
    {
        return None;
    }
    let header = image_header::canvaskit_encoded_image_header(encoded)?;
    let edges = |rect: Rect| [rect.left, rect.top, rect.width(), rect.height()].map(f64::from);
    let [x, y, width, height] = edges(dst);
    if !crate::renderer::bitmap_raster::print_reduces(
        encoded,
        (header.width, header.height),
        BoundingBox::new(x, y, width, height),
        src.map(edges),
    ) {
        return None;
    }
    let key = byte_key(b"pdf-upright", &upright, &());
    if let Some(CachedImageResource::Decoded { image, encoded, .. }) = cache.get(key, false) {
        return Some((image, encoded));
    }
    let encoded = Data::new_copy(&upright);
    let image = Image::from_encoded(encoded.clone())?;
    retain(cache, key, &image, &encoded);
    Some((image, encoded))
}
