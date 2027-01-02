use std::cell::RefCell;
use std::io::Cursor;

mod print_alpha;
mod print_alpha_2024;
pub(crate) use print_alpha_2024::{single_pixel_transfer_frame, window_transfer_frame};
mod print_alpha_core;
mod print_alpha_device;
mod print_crop;
mod print_source_codec;
pub(crate) use print_source_codec::unsupported_picture as nonprinting_source_picture;
mod print_jpeg_encode;
mod print_rgb555;
mod print_tone;
pub(crate) use print_alpha::{print_alpha_payload, print_alpha_visible_frame};
pub(crate) use print_alpha_device::{print_transparent_png, PrintAlphaDeviceGrid};
pub(crate) use print_crop::{
    intersect_print_bitmap_crop, publish_print_jpeg_crop, resolve_print_jpeg_window,
};
pub(crate) use print_jpeg_encode::{
    encode_print_jpeg, print_bottom_cropped_bmp, print_jpeg_bands, print_jpeg_payload,
    PrintJpegTransfer,
};
mod print_window;
#[cfg(target_arch = "wasm32")]
pub(crate) use print_tone::decode_print_jpeg_replay;
pub(crate) use print_tone::print_bitmap_payload;
mod print_bitmap_window;
pub(crate) use print_bitmap_window::payload as print_resampled_bitmap_window;
mod print_codec;
mod print_corner_smooth;
mod print_fill_jpeg;
mod print_picture_resample;
mod print_prefilter;
pub(crate) use print_codec::{print_area_sampling, print_device_image_payload};
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) use print_codec::{recompress_changed_pixels, requested_quality};

use crate::model::image::ImageEffect;
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
#[path = "png_sampling.rs"]
pub(crate) mod png_sampling;
use crate::renderer::image_header::{
    canvaskit_encoded_image_header, CANVASKIT_MAX_IMAGE_DIMENSION, CANVASKIT_MAX_IMAGE_PIXELS,
};
use crate::renderer::render_tree::{
    BoundingBox, ImageNode, REAL_PICTURE_WATERMARK_BRIGHTNESS, REAL_PICTURE_WATERMARK_CHROMA_GAIN,
    REAL_PICTURE_WATERMARK_CONTRAST, REAL_PICTURE_WATERMARK_CORRECTION_BIAS,
    REAL_PICTURE_WATERMARK_CORRECTION_MATRIX, REAL_PICTURE_WATERMARK_FILL_CHROMA_GAIN,
    REAL_PICTURE_WATERMARK_FILL_WHITE_BLEND, REAL_PICTURE_WATERMARK_SATURATION,
    REAL_PICTURE_WATERMARK_WHITE_BLEND,
};

mod jpeg_orientation;
mod picture_adjustments;
mod picture_shadow;
mod picture_soft_edge;
pub use jpeg_orientation::upright_jpeg;
pub use picture_adjustments::effect_baked_picture_bytes;
pub(crate) use picture_adjustments::{
    adjusted_picture_bytes, picture_tone_parameters, resolve_page_background_tone,
};
pub(crate) use picture_shadow::prepare_picture_shadow;
pub(crate) use picture_soft_edge::prepare_picture_soft_edge;
mod wmf_picture;
pub(crate) use wmf_picture::adjust_pixels as adjust_wmf_device_pixels;
/// 명시된 crop 좌표 범위는 보존한다. 원본 WMF의 범위가 없으면 한컴의
/// 메타파일 자르기 좌표계(축마다 15000)를 사용한다. SVG/PNG 변환 뒤의 픽셀
/// 크기는 이 범위의 단위가 아니므로 원본 데이터에서 한 번 판정한다.
pub(crate) fn resolved_image_crop_reference_size(image: &ImageNode) -> Option<(u32, u32)> {
    image.original_size_hu.or_else(|| {
        let data = image.data.as_deref()?;
        (image.crop.is_some()
            && crate::renderer::svg::detect_image_mime_type(data) == "image/x-wmf")
            .then(|| image_crop_reference(image))
            .flatten()
    })
}

/// 그림 source rect의 내재 크기. 비트맵 헤더와 변환 SVG의 논리 크기를 구분한다.
/// SVG는 첫 요소의 숫자 치수 또는 viewBox만 읽고 본문의 path를 다시 파싱하지 않는다.
pub(crate) fn render_image_dimensions(data: &[u8]) -> Option<(f64, f64)> {
    if let Some((width, height)) = crate::renderer::svg::parse_image_dimensions(data) {
        return Some((f64::from(width), f64::from(height)));
    }
    if !data.starts_with(b"<svg") {
        return None;
    }
    let end = data.iter().position(|b| *b == b'>')?;
    let header = std::str::from_utf8(&data[..=end]).ok()?;
    let mut reader = quick_xml::Reader::from_str(header);
    let element = match reader.read_event().ok()? {
        quick_xml::events::Event::Start(element) | quick_xml::events::Event::Empty(element) => {
            element
        }
        _ => return None,
    };
    let mut width = None;
    let mut height = None;
    let mut view_box = None;
    for attr in element.attributes().flatten() {
        let value = attr.value.as_ref();
        match attr.key.as_ref() {
            "width" => width = value.parse::<f64>().ok(),
            "height" => height = value.parse::<f64>().ok(),
            "viewBox" => {
                let values = value
                    .split(|c: char| c.is_ascii_whitespace() || c == ',')
                    .filter(|v| !v.is_empty())
                    .map(str::parse::<f64>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                if values.len() == 4 && values.iter().all(|v| v.is_finite()) {
                    view_box = Some((values[2], values[3]));
                }
            }
            _ => {}
        }
    }
    width
        .zip(height)
        .or(view_box)
        .filter(|(w, h)| w.is_finite() && h.is_finite() && *w > 0.0 && *h > 0.0)
}

// ── 변환 결과 메모 ──
//
// 편집 한 번에 레이어 트리가 여러 벌 만들어지고(본문 캔버스 / overlay / JSON),
// 그때마다 같은 그림이 다시 변환된다. JPEG 은 회색인지 알아내려고 **전체를 디코드**
// 하므로, 2MB 사진 한 장이 키 입력마다 수백 ms 를 먹었다 (#2520).
//
// 변환은 입력 바이트만으로 결과가 정해지는 순수 함수다. 그래서 내용 지문을 키로 쓰면
// 문서 쪽에서 무효화를 알려 줄 필요가 없다 — 바이트가 바뀌면 키가 바뀐다.
//
// 세 경로(paint/builder.rs, paint/json.rs, renderer/skia/image_conv.rs)와 svg·web_canvas·
// emf 경로는 모두 `&[u8]` 만 넘긴다. `bin_data_id` 로 키를 잡으려면 그 전부에 신원을
// 실어 날라야 하고, EMF 안에 박힌 BMP 처럼 애초에 BinData 가 아닌 그림도 있다.

/// 메모 상한(byte). 회색 JPEG 은 PNG 로 재인코딩한 결과를 들고 있어야 하므로 바이트로
/// 제한한다.
const MAX_MEMO_BYTES: usize = 16 * 1024 * 1024;

/// 항목 수 상한. 변환하지 않는 색 사진은 결과가 `None` 이라 바이트를 전혀 차지하지 않아
/// 바이트 예산만으로는 영영 밀려나지 않는다. 조회가 선형 탐색이라 항목 수도 묶는다.
const MAX_MEMO_ENTRIES: usize = 64;

/// 변환 종류. 같은 바이트라도 어떤 변환을 거쳤느냐에 따라 결과가 다르다.
#[derive(Clone, Copy, Hash)]
enum Conversion {
    PictureShadow {
        /// 안쪽 그림자가 밀린 거리(작업 픽셀).
        inside: Option<[i32; 2]>,
        radius: u64,
        dimensions: [u32; 4],
        crop: [u64; 4],
        rgb: [u8; 3],
        opacity: u64,
    },
    PictureSoftEdge {
        radius: u64,
        width: u32,
        height: u32,
        color_width: u32,
        color_height: u32,
        print_planes: bool,
        crop: [u64; 4],
    },
    Bmp,
    CmykJpeg,
    Pcx,
    Tiff,
    GrayscaleJpeg,
    WatermarkJpeg,
    RealPictureTone,
    RealPictureFillTone,
    BlackWhite,
    PictureAdjustment {
        effect: u8,
        brightness: i8,
        contrast: i8,
    },
    WmfSvg,
    WmfPrintSvg,
    OleWmfSvg {
        width: u64,
        height: u64,
    },
    WmfPictureTone {
        brightness: i8,
        contrast: i8,
        grayscale: bool,
    },
    Hancom2024Bitmap {
        group: bool,
    },
    PrintJpeg {
        quality: u8,
        transfer: PrintJpegTransfer,
        bounds: Option<[u32; 4]>,
    },
    PrintJpegWindow {
        bounds: [u32; 4],
    },
    PrintAlpha {
        frame: [u64; 8],
    },
    Hancom2024BitmapPalette {
        bounds: [u32; 4],
    },
    Hancom2024BitmapWindow {
        bounds: [u32; 4],
        group: bool,
    },
    Hancom2024PrintJpeg {
        quality: u8,
    },
    PrintTransparentPng,
    PrintContinuousAlpha,
    PrintAlphaDevice {
        grid: PrintAlphaDeviceGrid,
    },
    Hancom2024PrintAlpha {
        quality: u8,
    },
    Hancom2024PrintResampled {
        width: u32,
        height: u32,
        quality: u8,
    },
    PrintResampledBitmapWindow {
        bounds: [u32; 4],
        width: u32,
        height: u32,
        quality: u8,
        print_2024: bool,
        rgb555: bool,
    },
    PrintOriginalRgbJpeg {
        quality: u8,
    },
}

#[derive(Default)]
struct ConversionMemo {
    /// (키, 결과) — 접근 순서대로, 최근 것이 뒤.
    entries: Vec<(u64, Option<Vec<u8>>)>,
    /// 지금 들고 있는 결과 바이트 합.
    bytes: usize,
}

impl ConversionMemo {
    fn get(&mut self, key: u64) -> Option<Option<Vec<u8>>> {
        let idx = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(idx);
        let hit = entry.1.clone();
        self.entries.push(entry);
        Some(hit)
    }

    fn insert(&mut self, key: u64, value: Option<Vec<u8>>) {
        let size = value.as_ref().map_or(0, Vec::len);
        if size > MAX_MEMO_BYTES {
            return;
        }
        while self.bytes + size > MAX_MEMO_BYTES || self.entries.len() >= MAX_MEMO_ENTRIES {
            let (_, evicted) = self.entries.remove(0);
            self.bytes -= evicted.as_ref().map_or(0, Vec::len);
        }
        self.bytes += size;
        self.entries.push((key, value));
    }
}

thread_local! {
    /// WASM 은 단일 스레드라 `thread_local` + `RefCell` 로 충분하다
    /// (`layout::text_measurement` 의 측정 캐시와 같은 방식).
    static CONVERSION_MEMO: RefCell<ConversionMemo> = RefCell::new(ConversionMemo::default());
}

// 실제로 변환을 수행한 횟수 — 메모가 듣는지 보는 테스트용.
#[cfg(test)]
thread_local! {
    static CONVERSIONS_RUN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn memoized(
    conversion: Conversion,
    data: &[u8],
    convert: impl FnOnce() -> Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    let key = conversion_key(conversion, data);
    if let Some(hit) = CONVERSION_MEMO.with(|memo| memo.borrow_mut().get(key)) {
        return hit;
    }

    let converted = convert();
    #[cfg(test)]
    CONVERSIONS_RUN.with(|runs| runs.set(runs.get() + 1));
    CONVERSION_MEMO.with(|memo| memo.borrow_mut().insert(key, converted.clone()));
    converted
}

/// WMFC의 EMF 원문에서 독립된 U+200B의 장치 경계를 읽는다. 비트맵은
/// 디코딩하지 않고 텍스트 레코드 순번만 보존한다. 불완전한 스트림은 쓰지 않는다.
fn emf_zero_width_spaces(emf: &[u8]) -> Option<std::collections::VecDeque<Option<[i32; 3]>>> {
    use crate::emf::parser::{constants::RecordType, records, Cursor, Header};

    let mut cursor = Cursor::new(emf);
    let first = cursor.peek_record_header().ok()?;
    if first.record_type != RecordType::EmrHeader as u32 || first.size < 88 {
        return None;
    }
    let header = Header::read(&mut cursor).ok()?;
    if header.bytes as usize != emf.len() {
        return None;
    }
    let mut spaces = std::collections::VecDeque::new();
    for index in 1..header.records {
        let h = cursor.peek_record_header().ok()?;
        let record = cursor.take(h.size as usize).ok()?;
        if h.record_type == RecordType::EmrEof as u32 {
            return (index + 1 == header.records && cursor.is_empty()).then_some(spaces);
        }
        let wide = h.record_type == RecordType::EmrExtTextOutW as u32;
        if !wide && h.record_type != RecordType::EmrExtTextOutA as u32 {
            continue;
        }
        // MS-EMF 2.3.5.7의 고정부(76바이트) 뒤에 단독 공백을 저장한 경우만 쓴다.
        if record.len() < 76 {
            return None;
        }
        let mut bounds = None;
        if wide && record[44..48] == 1u32.to_le_bytes() {
            let string_offset = u32::from_le_bytes(record[48..52].try_into().ok()?);
            if string_offset < 76 {
                return None;
            }
            let text = records::text::parse(&record[8..]).ok()?;
            let b = text.bounds;
            if text.options == 0 && text.text == "\u{200b}" && b.left == b.right {
                bounds = Some([b.left, b.top, b.bottom]);
            }
        }
        spaces.push_back(bounds);
    }
    None
}

/// WMFC의 EMF 원문에서 그리기 레코드 순서와 그 앞의 클립 해제를 읽는다.
/// 클립을 푼 적이 없거나 스트림이 불완전하면 쓰지 않는다.
fn emf_enhanced_draws(
    emf: &[u8],
) -> Option<std::collections::VecDeque<crate::wmf::converter::EnhancedDraw>> {
    use crate::emf::parser::{constants::RecordType, Cursor, Header};
    use crate::wmf::converter::{DrawRecord, EnhancedDraw};
    // MS-EMF 2.3.2.2: 영역 크기 0 + RGN_COPY(5)는 클립을 기본 영역으로 되돌린다.
    const EMR_EXTSELECTCLIPRGN: u32 = 75;
    const RGN_COPY: u32 = 5;
    const EMR_BEGINPATH: u32 = 59;
    const EMR_ENDPATH: u32 = 60;

    let mut cursor = Cursor::new(emf);
    let first = cursor.peek_record_header().ok()?;
    if first.record_type != RecordType::EmrHeader as u32 || first.size < 88 {
        return None;
    }
    let header = Header::read(&mut cursor).ok()?;
    if header.bytes as usize != emf.len() {
        return None;
    }
    let mut draws = std::collections::VecDeque::new();
    let mut clip_released = false;
    let mut any_released = false;
    let mut in_path = false;
    for index in 1..header.records {
        let h = cursor.peek_record_header().ok()?;
        let body = cursor.take(h.size as usize).ok()?;
        let kind = h.record_type;
        if kind == RecordType::EmrEof as u32 {
            let complete = index + 1 == header.records && cursor.is_empty();
            return (complete && any_released).then_some(draws);
        }
        // BEGINPATH 과 ENDPATH 사이의 도형은 경로만 만들고 그리지 않으므로 WMF에도 없다.
        if matches!(kind, EMR_BEGINPATH | EMR_ENDPATH) {
            in_path = kind == EMR_BEGINPATH;
            continue;
        }
        if in_path {
            continue;
        }
        if kind == EMR_EXTSELECTCLIPRGN {
            clip_released = body.len() == 16
                && body[8..12] == 0u32.to_le_bytes()
                && body[12..16] == RGN_COPY.to_le_bytes();
            continue;
        }
        // 해제 뒤 그리기 전에 다시 좁히거나 복원한 클립은 WMF의 상태를 따른다:
        // OFFSETCLIPRGN, EXCLUDECLIPRECT, INTERSECTCLIPRECT, RESTOREDC, SELECTCLIPPATH.
        if matches!(kind, 26 | 29 | 30 | 34 | 67) {
            clip_released = false;
            continue;
        }
        let record = match kind {
            k if k == RecordType::EmrMoveToEx as u32 => DrawRecord::MoveTo,
            k if k == RecordType::EmrLineTo as u32 => DrawRecord::LineTo,
            k if k == RecordType::EmrPolyline as u32 || k == RecordType::EmrPolyline16 as u32 => {
                DrawRecord::Polyline
            }
            k if k == RecordType::EmrPolygon as u32 || k == RecordType::EmrPolygon16 as u32 => {
                DrawRecord::Polygon
            }
            k if k == RecordType::EmrRectangle as u32 => DrawRecord::Rectangle,
            k if k == RecordType::EmrExtTextOutA as u32
                || k == RecordType::EmrExtTextOutW as u32 =>
            {
                DrawRecord::Text
            }
            _ => continue,
        };
        any_released |= clip_released;
        draws.push_back(EnhancedDraw {
            record,
            clip_released,
        });
        clip_released = false;
    }
    None
}

/// WMFC의 EMF 원문에서 글자 레코드의 순서와, 좌표 변환이 글줄을 돌린 각도를 읽는다.
/// 돌린 글줄이 없거나 스트림이 불완전하면 쓰지 않는다.
fn emf_enhanced_texts(
    emf: &[u8],
) -> Option<std::collections::VecDeque<crate::wmf::converter::EnhancedText>> {
    use crate::emf::parser::{constants::RecordType, records, Cursor, Header};
    use crate::wmf::converter::EnhancedText;
    // MS-EMF 2.1.24: 단위 행렬, 왼쪽 곱, 오른쪽 곱, 대체.
    const MWT_IDENTITY: u32 = 1;
    const MWT_LEFTMULTIPLY: u32 = 2;
    const MWT_RIGHTMULTIPLY: u32 = 3;
    const MWT_SET: u32 = 4;
    /// 회전은 이동과 무관하므로 2×2 부분만 좇는다.
    type Linear = [f64; 4];
    const IDENTITY: Linear = [1.0, 0.0, 0.0, 1.0];

    fn linear(body: &[u8]) -> Option<Linear> {
        let mut values = [0.0; 4];
        for (value, bytes) in values.iter_mut().zip(body.get(8..24)?.chunks_exact(4)) {
            *value = f64::from(f32::from_le_bytes(bytes.try_into().ok()?));
        }
        values
            .iter()
            .all(|value| value.is_finite())
            .then_some(values)
    }
    fn product(a: Linear, b: Linear) -> Linear {
        [
            a[0] * b[0] + a[1] * b[2],
            a[0] * b[1] + a[1] * b[3],
            a[2] * b[0] + a[3] * b[2],
            a[2] * b[1] + a[3] * b[3],
        ]
    }
    /// 배율과 회전만 있는 행렬의 반시계 방향 각도(0.1도). 뒤집거나 기울이면 0이다.
    fn escapement(m: Linear) -> i16 {
        let (along, across) = (m[0].hypot(m[1]), m[2].hypot(m[3]));
        let skew = (m[0] * m[2] + m[1] * m[3]).abs();
        if m[0] * m[3] - m[1] * m[2] <= 0.0 || skew > along * across * 1e-3 {
            return 0;
        }
        // 장치 좌표의 세로는 아래로 자란다.
        ((-m[1]).atan2(m[0]).to_degrees() * 10.0).round() as i16
    }

    let mut cursor = Cursor::new(emf);
    let first = cursor.peek_record_header().ok()?;
    if first.record_type != RecordType::EmrHeader as u32 || first.size < 88 {
        return None;
    }
    let header = Header::read(&mut cursor).ok()?;
    if header.bytes as usize != emf.len() {
        return None;
    }
    let mut texts = std::collections::VecDeque::new();
    let mut any_rotated = false;
    let mut world = IDENTITY;
    let mut saved: Vec<Linear> = Vec::new();
    for index in 1..header.records {
        let h = cursor.peek_record_header().ok()?;
        let body = cursor.take(h.size as usize).ok()?;
        match h.record_type {
            k if k == RecordType::EmrEof as u32 => {
                let complete = index + 1 == header.records && cursor.is_empty();
                return (complete && any_rotated).then_some(texts);
            }
            k if k == RecordType::EmrSaveDC as u32 => saved.push(world),
            k if k == RecordType::EmrRestoreDC as u32 => {
                // 음수는 되돌아갈 단계 수, 양수는 저장 순번이다.
                let level = i32::from_le_bytes(body.get(8..12)?.try_into().ok()?);
                let keep = if level < 0 {
                    saved.len().checked_sub(level.unsigned_abs() as usize)?
                } else {
                    (level as usize).checked_sub(1)?
                };
                world = *saved.get(keep)?;
                saved.truncate(keep);
            }
            k if k == RecordType::EmrSetWorldTransform as u32 => world = linear(body)?,
            k if k == RecordType::EmrModifyWorldTransform as u32 => {
                let mode = u32::from_le_bytes(body.get(32..36)?.try_into().ok()?);
                world = match mode {
                    MWT_IDENTITY => IDENTITY,
                    MWT_LEFTMULTIPLY => product(linear(body)?, world),
                    MWT_RIGHTMULTIPLY => product(world, linear(body)?),
                    MWT_SET => linear(body)?,
                    _ => return None,
                };
            }
            k if k == RecordType::EmrExtTextOutA as u32 => return None,
            k if k == RecordType::EmrExtTextOutW as u32 => {
                let text = records::text::parse(body.get(8..)?).ok()?.text;
                if !text.is_empty() {
                    let escapement = escapement(world);
                    any_rotated |= escapement != 0;
                    texts.push_back(EnhancedText { text, escapement });
                }
            }
            _ => {}
        }
    }
    None
}

/// 화면과 인쇄용 WMF가 같은 내장 원문 증거를 사용한다.
pub(crate) fn wmf_svg_player(enhanced: Option<&[u8]>) -> crate::wmf::converter::SVGPlayer {
    crate::wmf::converter::SVGPlayer::new()
        .with_zero_width_spaces(enhanced.and_then(emf_zero_width_spaces).unwrap_or_default())
        .with_enhanced_draws(enhanced.and_then(emf_enhanced_draws).unwrap_or_default())
        .with_enhanced_texts(enhanced.and_then(emf_enhanced_texts).unwrap_or_default())
}

/// WMF 바이트를 SVG로 변환한다. 실패 시 None 반환.
pub(crate) fn convert_wmf_to_svg(data: &[u8]) -> Option<Vec<u8>> {
    convert_wmf(data, false, None, false)
}

/// 인쇄 드라이버의 비트맵 클립 처리를 따르는 WMF SVG를 만든다.
pub(crate) fn convert_wmf_to_print_svg(data: &[u8]) -> Option<Vec<u8>> {
    convert_wmf(data, false, None, true)
}

/// 한컴 2020 Print가 비트맵 하나로 된 WMFC 그림 아래에 남기는 띠까지 그린다.
/// 그림의 원점과 배율은 그대로 두고 그리기 높이만 늘린다.
pub(crate) fn print_metafile_band_tail(
    image: &ImageNode,
    bbox: BoundingBox,
    dpi: f64,
) -> Option<(BoundingBox, ResolvedImagePayload)> {
    const PRINT_DEVICE_DPI: f64 = 600.0;
    if image.hancom2024_print_bitmap
        || image.fill_mode.is_some()
        || image.content_inset.is_some()
        || image.source_rect.is_some()
        || image.transform.has_transform()
        || image.transform.skew.is_some()
        || image.pre_rotation_ratio.is_some()
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
    {
        return None;
    }
    let data = image.data.as_deref()?;
    if detect_image_mime_type(data) != "image/x-wmf" {
        return None;
    }
    let emf = crate::parser::ole_container::emf_from_wmf_comment_chunks(data)?;
    let viewport = super::metafile_geometry::svg_viewport(&convert_wmf_to_print_svg(data)?)?;
    // 잘린 그림의 남는 줄은 자르기 영역 밖이라 나오지 않는다.
    if let Some(crop) = image.crop {
        let (left, top, width, height) = crate::renderer::svg::compute_image_crop_src(
            crop,
            image.original_size_hu,
            viewport.0,
            viewport.1,
        );
        let whole = [left, top, width - viewport.0, height - viewport.1]
            .iter()
            .all(|difference| difference.abs() < 0.5);
        if !whole {
            return None;
        }
    }
    let device = (
        bbox.width * PRINT_DEVICE_DPI / dpi,
        bbox.height * PRINT_DEVICE_DPI / dpi,
    );
    let (data, height) = crate::emf::emfplus::convert_with_band_tail(&emf, viewport, device)?;
    Some((
        BoundingBox::new(
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height * height / viewport.1,
        ),
        ResolvedImagePayload {
            data,
            mime: "image/svg+xml",
            kind: ResolvedImageKind::OutputDeviceWindow,
            suppress_effects: false,
        },
    ))
}

/// Placeable OLE의 목적 extent는 WMF 창을 투영한다. 글자 셀이나 외곽선이
/// 그 창보다 조금 크다는 이유로 전체 본체를 축소하지 않는다.
pub(crate) fn convert_ole_wmf_to_svg(data: &[u8], width: f64, height: f64) -> Option<Vec<u8>> {
    convert_wmf(
        data,
        data.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]),
        Some((width, height)),
        false,
    )
}

fn convert_wmf(
    data: &[u8],
    fixed_window: bool,
    extent: Option<(f64, f64)>,
    print: bool,
) -> Option<Vec<u8>> {
    use crate::wmf::converter::WMFConverter;
    let conversion = match extent {
        Some((width, height)) => Conversion::OleWmfSvg {
            width: width.to_bits(),
            height: height.to_bits(),
        },
        None if print => Conversion::WmfPrintSvg,
        None => Conversion::WmfSvg,
    };
    memoized(conversion, data, || {
        let enhanced = crate::parser::ole_container::emf_from_wmf_comment_chunks(data);
        let mut player = wmf_svg_player(enhanced.as_deref());
        if fixed_window {
            player = player.with_fixed_window();
        }
        if print {
            player = player.with_print_bitmap_clipping();
        }
        if let Some((width, height)) = extent {
            player = player.with_destination_extent(width, height);
        }
        let converter = WMFConverter::new(data, player);
        let fallback = converter.run().ok()?;
        // 표준 WMFC만 복원한다. 알 수 없는 escape나 불완전한 EMF+를 부분 표시하지 않는다.
        if let Some(emf) = enhanced {
            if let Some(viewport) = super::metafile_geometry::svg_viewport(&fallback) {
                if let Some(svg) = crate::emf::emfplus::convert_supported(&emf, viewport) {
                    return Some(svg);
                }
            }
        }
        Some(fallback)
    })
}

/// 내용 지문 — 바이트 전체를 해싱한다.
///
/// 앞뒤 일부만 뽑는 표본 키는 쓰지 않는다. 무압축 BMP 는 같은 치수면 길이가 정확히
/// 같고 고정 헤더 뒤에 원시 픽셀이 이어지므로, 위아래 여백이 균일한 두 그림이 길이·앞·뒤
/// 표본까지 전부 같아진다 — 가운데만 다른 그림이 남의 변환 결과를 받는다.
///
/// 해싱은 바이트 수에 비례하지만 상수가 작다. 3.7MB 기준 1.35ms(릴리스)로, 이 메모가
/// 없앤 285ms 짜리 JPEG 전체 디코드에 비하면 무시할 만하다. `blake3`(2.90ms)도 재 봤지만
/// 이 키는 세션 안에서만 쓰고 밖으로 나가지 않으므로 싼 쪽을 쓴다.
fn conversion_key(conversion: Conversion, data: &[u8]) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    conversion.hash(&mut hasher);
    data.hash(&mut hasher);
    hasher.finish()
}

// ── 회색 판정이 디코드한 픽셀 넘겨주기 ──
//
// 레이어 트리를 만들 때 회색 JPEG 판정이 그림 전체를 디코드한다. 바로 뒤의 캔버스
// 그리기는 같은 바이트를 Rust 로 다시 디코드했다 — 32Mpix 사진이 첫 그리기마다 두 번
// 풀렸다. 판정이 얻은 RGBA 를 캔버스가 그릴 바이트(색 사진은 원본 JPEG, 회색은 PNG)의
// 지문으로 맡기고, 캔버스가 그 바이트를 디코드할 때 꺼낸다.
//
// 맡긴 픽셀은 한 장만 들고, 캔버스 한 쪽 그리기가 끝나면 버린다(`with_decoded_handoff`).
// 그 사이 다른 그림을 디코드할 때(엔진의 `decode_image_with_format_limited`, 다른 바이트를
// 디코드하는 캔버스)는 그 그림이 맡긴 그림의 4분의 1 이하일 때만 들고 있다. 판정 디코드는
// RGB 와 RGBA(1.75배)를 함께 들었으므로, 맡긴 RGBA 옆에서 작은 그림을 풀어도(최대 0.5배)
// 그 최고치를 넘지 않는다. 큰 그림이 여럿이면 수정 전처럼 디코드 버퍼가 한 번에 하나다.
// 캔버스 그리기 밖(SVG·JSON)에서는 맡기지 않는다.
#[cfg(any(target_arch = "wasm32", test))]
thread_local! {
    /// `None` 이면 캔버스 그리기 밖이라 맡기지 않는다. `Some(None)` 은 그리기 중이지만 빈 자리.
    static DECODED_HANDOFF: RefCell<Option<Option<(u64, image::RgbaImage)>>> =
        const { RefCell::new(None) };
}

#[cfg(any(target_arch = "wasm32", test))]
fn handoff_key(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// 캔버스 한 쪽을 그리는 동안만 회색 판정의 픽셀을 맡기고, 끝나면 남은 픽셀을 버린다.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn with_decoded_handoff<R>(draw: impl FnOnce() -> R) -> R {
    DECODED_HANDOFF.with(|handoff| *handoff.borrow_mut() = Some(None));
    let drawn = draw();
    DECODED_HANDOFF.with(|handoff| *handoff.borrow_mut() = None);
    drawn
}

/// `bytes` 를 디코드하기 전에 부른다. 맡긴 픽셀 옆에서 풀기에 크면 맡긴 픽셀을 버린다.
#[allow(unused_variables)]
fn make_room_for_decode(bytes: &[u8]) {
    #[cfg(any(target_arch = "wasm32", test))]
    DECODED_HANDOFF.with(|handoff| {
        if let Some(slot) = handoff.borrow_mut().as_mut() {
            if !slot
                .as_ref()
                .is_some_and(|(_, held)| fits_beside(held, bytes))
            {
                *slot = None;
            }
        }
    });
}

#[cfg(any(target_arch = "wasm32", test))]
fn fits_beside(held: &image::RgbaImage, bytes: &[u8]) -> bool {
    canvaskit_encoded_image_header(bytes).is_some_and(|header| {
        u128::from(header.width) * u128::from(header.height) * 16 <= held.as_raw().len() as u128
    })
}

/// `bytes` 를 `image::load_from_memory(bytes)?.to_rgba8()` 로 디코드한 것과 같은 픽셀을 맡긴다.
/// 캔버스는 형식을 추측해 디코드하므로 추측이 `format` 과 다르면 맡기지 않는다.
#[allow(unused_variables)]
fn hand_off_decoded(
    bytes: &[u8],
    format: image::ImageFormat,
    pixels: impl FnOnce() -> image::RgbaImage,
) {
    #[cfg(any(target_arch = "wasm32", test))]
    DECODED_HANDOFF.with(|handoff| {
        if let Some(slot) = handoff.borrow_mut().as_mut() {
            // 들고 있는 그림이 남아 있으면 이 그림은 그 옆에서 푼 작은 그림이다.
            if slot.is_none() && image::guess_format(bytes).ok() == Some(format) {
                *slot = Some((handoff_key(bytes), pixels()));
            }
        }
    });
}

/// 회색 판정이 맡긴 `bytes` 의 디코드 픽셀을 꺼낸다. 다른 바이트면 그 디코드에 자리를 낸다.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn take_decoded(bytes: &[u8]) -> Option<image::RgbaImage> {
    let taken = DECODED_HANDOFF.with(|handoff| {
        let mut handoff = handoff.borrow_mut();
        let slot = handoff.as_mut()?;
        if slot.as_ref()?.0 != handoff_key(bytes) {
            return None;
        }
        slot.take().map(|(_, pixels)| pixels)
    });
    if taken.is_none() {
        make_room_for_decode(bytes);
    }
    taken
}

/// 원본 해상도에서 흑백을 확정할 수 있는 무보정 raster 그림이다.
pub(crate) fn is_baked_blackwhite_image(image: &ImageNode) -> bool {
    image.effect == ImageEffect::BlackWhite
        && image.brightness == 0
        && image.contrast == 0
        && image.data.as_deref().is_some_and(|data| {
            matches!(
                detect_image_mime_type(data),
                "image/bmp" | "image/png" | "image/jpeg" | "image/tiff"
            )
        })
}

fn blackwhite_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::BlackWhite, data, || {
        let format = match detect_image_mime_type(data) {
            "image/bmp" => image::ImageFormat::Bmp,
            "image/png" => image::ImageFormat::Png,
            "image/jpeg" => image::ImageFormat::Jpeg,
            "image/tiff" => image::ImageFormat::Tiff,
            _ => return None,
        };
        let mut image = decode_image_with_format_limited(data, format)?.to_rgba8();
        for pixel in image.pixels_mut() {
            let luma =
                (299 * u32::from(pixel[0]) + 587 * u32::from(pixel[1]) + 114 * u32::from(pixel[2]))
                    / 1000;
            let value = if luma <= 128 { 0 } else { 255 };
            pixel[0] = value;
            pixel[1] = value;
            pixel[2] = value;
        }
        let mut output = Vec::new();
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut Cursor::new(&mut output), image::ImageFormat::Png)
            .ok()?;
        Some(output)
    })
}

/// 신원 key로 조회한 바이트도 실제 paint와 같은 원본 효과 변환을 사용한다.
pub(crate) fn emitted_source_image_bytes(
    data: &[u8],
    variant: crate::paint::SourceImageVariant,
) -> (&'static str, std::borrow::Cow<'_, [u8]>) {
    if let crate::paint::SourceImageVariant::PictureTone {
        brightness,
        contrast,
        effect,
    } = variant
    {
        // 원본 포맷 변환도 inline과 같은 순서다. TIFF/PCX 등의 원본을 CSS에
        // 넘기거나, 이미 bake한 RGB에 frontend가 다시 효과를 적용하지 않는다.
        let (mime, converted) = emitted_image_bytes(data, false);
        if let Some(bytes) = picture_adjustments::picture_tone_effect(effect)
            .and_then(|effect| adjusted_picture_bytes(&converted, effect, brightness, contrast))
        {
            return ("image/png", std::borrow::Cow::Owned(bytes));
        }
        return (mime, converted);
    }
    if let crate::paint::SourceImageVariant::WmfPictureTone {
        brightness,
        contrast,
        grayscale,
    } = variant
    {
        if let Some(bytes) =
            wmf_picture::adjusted_wmf_picture_svg(data, brightness, contrast, grayscale)
        {
            return ("image/svg+xml", std::borrow::Cow::Owned(bytes));
        }
    }
    if variant == crate::paint::SourceImageVariant::CroppedRgbBitmap {
        if let Some(bytes) = cropped_rgb_bitmap_png(data) {
            return ("image/png", std::borrow::Cow::Owned(bytes));
        }
    }
    if variant == crate::paint::SourceImageVariant::Hancom2024Bitmap {
        if let Some(bytes) = print_tone::bitmap_bytes_to_png(data, false) {
            return ("image/png", std::borrow::Cow::Owned(bytes));
        }
    }
    if variant == crate::paint::SourceImageVariant::BakedBlackWhitePng {
        if let Some(bytes) = blackwhite_bytes_to_png_bytes(data) {
            return ("image/png", std::borrow::Cow::Owned(bytes));
        }
    }
    emitted_image_bytes(data, variant.bakes_watermark())
}

/// 이미지 신원과 inline 바이트가 같은 출력 변형을 선택한다.
pub(crate) fn source_image_variant(image: &ImageNode) -> crate::paint::SourceImageVariant {
    use crate::paint::SourceImageVariant;
    if is_baked_blackwhite_image(image) {
        SourceImageVariant::BakedBlackWhitePng
    } else if print_tone::requires_print_bitmap_transfer(image) {
        SourceImageVariant::Hancom2024Bitmap
    } else if image.data.as_deref().is_some_and(|data| {
        detect_image_mime_type(data) == "image/jpeg" && is_watermark_image(image)
    }) {
        SourceImageVariant::BakedWatermarkPng
    } else if let Some((brightness, contrast, grayscale)) = wmf_picture_parameters(image) {
        SourceImageVariant::WmfPictureTone {
            brightness,
            contrast,
            grayscale,
        }
    } else if let Some((brightness, contrast, effect)) = picture_tone_parameters(image) {
        SourceImageVariant::PictureTone {
            brightness,
            contrast,
            effect,
        }
    } else if image
        .data
        .as_deref()
        .is_some_and(|data| cropped_rgb_bitmap(image, data))
    {
        SourceImageVariant::CroppedRgbBitmap
    } else {
        SourceImageVariant::Source
    }
}

pub(crate) fn emitted_image_node_bytes<'a>(
    image: &ImageNode,
    data: &'a [u8],
) -> (&'static str, std::borrow::Cow<'a, [u8]>) {
    let variant = source_image_variant(image);
    if matches!(
        variant,
        crate::paint::SourceImageVariant::Hancom2024Bitmap
            | crate::paint::SourceImageVariant::CroppedRgbBitmap
    ) {
        emitted_source_image_bytes(data, variant)
    } else {
        emitted_image_bytes(data, is_watermark_image(image))
    }
}

/// 이미 바이트에 적용한 효과는 출력 필터에서 다시 적용하지 않는다.
pub(crate) fn resolved_image_effects(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> (ImageEffect, i8, i8) {
    if resolved.is_some_and(|payload| payload.suppress_effects) {
        (ImageEffect::RealPic, 0, 0)
    } else {
        (image.effect, image.brightness, image.contrast)
    }
}

pub(crate) fn resolve_image_payload(image: &ImageNode) -> Option<ResolvedImagePayload> {
    resolve_image_payload_for_print(image, false)
}

/// 묶음 그림의 원본 JPEG 디코딩과 단독 그림의 디코딩을 같은 자원 경로에서 구분한다.
pub(crate) fn resolve_image_payload_for_print(
    image: &ImageNode,
    in_shape_group: bool,
) -> Option<ResolvedImagePayload> {
    let base = resolve_unadjusted_image_payload(image, in_shape_group);
    let mut resolved = picture_adjustments::resolve_picture_tone(image, base);
    if let (Some(source), Some(payload)) = (image.data.as_deref(), resolved.as_mut()) {
        png_sampling::preserve(source, &mut payload.data);
    }
    resolved
}

fn supports_rgb_bitmap_marker(data: &[u8]) -> bool {
    data.starts_with(b"BM")
        && png_sampling::plain_rgb_bitmap(data)
        && canvaskit_encoded_image_header(data)
            .is_some_and(|header| header.is_within_decode_limits())
}

fn cropped_rgb_bitmap(image: &ImageNode, data: &[u8]) -> bool {
    // 한컴 2020 Print는 원본 크기 좌표가 명시된 창의 표본을 다시 만든다.
    // 크기 좌표가 없으면 원본 표본을 유지한 채 출력에서만 자른다.
    image.crop.is_some()
        && image.original_size_hu.is_some()
        && image.effect == ImageEffect::RealPic
        && image.brightness == 0
        && image.contrast == 0
        && supports_rgb_bitmap_marker(data)
}

fn cropped_rgb_bitmap_png(data: &[u8]) -> Option<Vec<u8>> {
    if !supports_rgb_bitmap_marker(data) {
        return None;
    }
    let mut png = bmp_bytes_to_png_bytes(data)?;
    png_sampling::mark_plain_rgb_bitmap(&mut png);
    Some(png)
}

fn resolve_unadjusted_image_payload(
    image: &ImageNode,
    in_shape_group: bool,
) -> Option<ResolvedImagePayload> {
    if let Some(payload) = print_bitmap_payload(image, in_shape_group) {
        return Some(payload);
    }
    let data = image.data.as_deref()?;
    let mime = detect_image_mime_type(data);

    if is_baked_blackwhite_image(image) {
        if let Some(data) = blackwhite_bytes_to_png_bytes(data) {
            return Some(ResolvedImagePayload {
                data,
                mime: "image/png",
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: true,
            });
        }
    }
    match mime {
        "image/bmp" => {
            let png = if cropped_rgb_bitmap(image, data) {
                cropped_rgb_bitmap_png(data)
            } else {
                bmp_bytes_to_png_bytes(data)
            };
            png.map(|data| ResolvedImagePayload {
                data,
                mime: "image/png",
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: false,
            })
        }
        "image/x-pcx" => pcx_bytes_to_png_bytes(data).map(|data| ResolvedImagePayload {
            data,
            mime: "image/png",
            kind: ResolvedImageKind::FormatConverted,
            suppress_effects: false,
        }),
        "image/tiff" => tiff_bytes_to_png_bytes(data).map(|data| ResolvedImagePayload {
            data,
            mime: "image/png",
            kind: ResolvedImageKind::FormatConverted,
            suppress_effects: false,
        }),
        // 브라우저는 WMF 를 디코드하지 못한다 — `<img>` 로 내보내면 naturalWidth=0 인 깨진
        // 그림이 된다. `svg.rs`·`web_canvas.rs` 는 각자 내보내기 직전에 변환하지만, DOM
        // `<img>` 경로(`getSourceImageBytes`·layer tree base64)는 여기를 지나므로 변환이
        // 여기에도 있어야 한다.
        "image/x-wmf" => {
            if let Some((brightness, contrast, grayscale)) = wmf_picture_parameters(image) {
                if let Some(data) =
                    wmf_picture::adjusted_wmf_picture_svg(data, brightness, contrast, grayscale)
                {
                    return Some(ResolvedImagePayload {
                        data,
                        mime: "image/svg+xml",
                        kind: ResolvedImageKind::FormatConverted,
                        suppress_effects: true,
                    });
                }
            }
            crate::renderer::svg::convert_wmf_to_svg(data).map(|data| ResolvedImagePayload {
                data,
                mime: "image/svg+xml",
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: false,
            })
        }
        // EMF 도 WMF 와 같은 처지다 — 브라우저가 디코드하지 못하고, 변환기
        // (`emf::convert_to_standalone_svg`)는 있는데 OLE 프리뷰 경로에서만 쓰이고
        // 있었다. 10k 스윕에서 직접 삽입 EMF 그림 16문서가 octet-stream 으로 새어
        // 나가는 것이 확인됐다.
        "image/x-emf" => {
            crate::emf::convert_to_standalone_svg(data).map(|data| ResolvedImagePayload {
                data,
                mime: "image/svg+xml",
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: false,
            })
        }
        "application/postscript" => {
            eps_renderable_bytes(data).map(|(mime, data)| ResolvedImagePayload {
                data,
                mime,
                kind: ResolvedImageKind::FormatConverted,
                suppress_effects: false,
            })
        }
        "image/jpeg" if is_watermark_image(image) => {
            watermark_jpeg_bytes_to_hancom_baked_png_bytes(data).map(|data| ResolvedImagePayload {
                data,
                mime: "image/png",
                kind: ResolvedImageKind::BakedWatermark,
                suppress_effects: true,
            })
        }
        "image/jpeg" => grayscale_jpeg_bytes_to_png_bytes(data).map(|data| ResolvedImagePayload {
            data,
            mime: "image/png",
            kind: ResolvedImageKind::FormatConverted,
            suppress_effects: false,
        }),
        _ => None,
    }
}

/// 그림 op 이 실제로 내보내는 바이트와 mime 을 결정한다 (Task #3315).
///
/// `resolve_image_payload` 는 변환에 **성공한** 경우만 payload 를 주고, 실패하면 `None` 이라
/// 호출부가 원본 바이트로 되돌아간다. 그래서 "JSON 에 실린 바이트"는 두 분기의 합이었고,
/// `paint/json.rs` 가 그 되돌림 사슬을 사본으로 들고 있었다. base64 를 생략한 뒤 키로 같은
/// 바이트를 되돌려주려면 **최종 결과가 한 곳에서만 정해져야** 한다 — 두 곳에 두면 갈라진다.
///
/// `bakes_watermark` 는 `paint::source_image_key` 의 variant 판정과 같은 값이다. 키가 이미
/// variant 를 담고 있으므로 키로 조회할 때는 `ImageNode` 없이도 같은 바이트를 재현한다.
/// 워터마크 bake 가 실패하면 회색 JPEG 경로로 내려가는데, 이는 `resolved == None` 일 때
/// json 쪽 되돌림이 하던 것과 같은 순서다.
pub(crate) fn emitted_image_bytes(
    data: &[u8],
    bakes_watermark: bool,
) -> (&'static str, std::borrow::Cow<'_, [u8]>) {
    let mime = detect_image_mime_type(data);
    if let Some((converted_mime, bytes)) = converted_image_bytes(data, mime, bakes_watermark) {
        return (converted_mime, std::borrow::Cow::Owned(bytes));
    }
    // Studio의 신원 키·inline 웹 그림도 SVG와 같은 방향으로 디코드해야 한다.
    let upright = if mime == "image/jpeg" {
        upright_jpeg(data)
    } else {
        None
    };
    (
        mime,
        upright.map_or(std::borrow::Cow::Borrowed(data), std::borrow::Cow::Owned),
    )
}

/// MIME만 조회할 때는 방향 태그를 편집할 사본을 만들 필요가 없다.
fn converted_image_bytes(
    data: &[u8],
    mime: &str,
    bakes_watermark: bool,
) -> Option<(&'static str, Vec<u8>)> {
    // 변환 결과 mime 을 바이트와 함께 나른다 — WMF 는 PNG 가 아니라 SVG 로 나가므로
    // "변환에 성공하면 PNG" 로 접으면 mime 이 바이트와 어긋난다.
    match mime {
        "image/bmp" => bmp_bytes_to_png_bytes(data).map(|png| ("image/png", png)),
        "image/x-pcx" => pcx_bytes_to_png_bytes(data).map(|png| ("image/png", png)),
        "image/tiff" => tiff_bytes_to_png_bytes(data).map(|png| ("image/png", png)),
        // `resolve_image_payload` 와 같은 분기 — 두 함수가 갈라지면 mime 만 아는 소비자
        // (`emitted_image_mime`)와 바이트를 받는 소비자가 다른 그림을 보게 된다.
        "image/x-wmf" => {
            crate::renderer::svg::convert_wmf_to_svg(data).map(|svg| ("image/svg+xml", svg))
        }
        "image/x-emf" => {
            crate::emf::convert_to_standalone_svg(data).map(|svg| ("image/svg+xml", svg))
        }
        "application/postscript" => eps_renderable_bytes(data),
        "image/jpeg" if bakes_watermark => watermark_jpeg_bytes_to_hancom_baked_png_bytes(data)
            .or_else(|| grayscale_jpeg_bytes_to_png_bytes(data))
            .map(|png| ("image/png", png)),
        "image/jpeg" => grayscale_jpeg_bytes_to_png_bytes(data).map(|png| ("image/png", png)),
        _ => None,
    }
}

/// 그림 op 이 내보내는 mime 만 (Task #3315).
///
/// 바이트가 필요 없는 소비자 — 배치 정보만 주는 좁은 질의 — 를 위한 것이다. `resolved` 가
/// 붙어 있으면 그 mime 이 최종값이므로 변환을 다시 돌지 않는다. 큰 JPEG 은 메모 키 해싱만으로
/// 3.7MB 당 1.35 ms 라, 매 편집에 도는 경로에서는 이 절약이 그대로 이득이다.
///
/// `resolved` 가 없을 때 "그러면 변환이 실패했다는 뜻이니 원본 mime 이다" 로 단축하지 않고
/// 실제 바이트와 같은 형식 변환을 확인한다. 그 전제는 `paint/builder.rs` 가 트리를 만들 때만
/// 성립하고, 직접 조립한 `PaintOp::Image { resolved: None }` 에는 성립하지 않는다 — 구조가
/// 보장하지 않는 불변식에 기대면 조용히 갈라진다.
pub(crate) fn emitted_image_mime(
    data: &[u8],
    resolved: Option<&ResolvedImagePayload>,
    bakes_watermark: bool,
) -> &'static str {
    match resolved {
        Some(payload) => payload.mime,
        None => {
            let mime = detect_image_mime_type(data);
            converted_image_bytes(data, mime, bakes_watermark).map_or(mime, |(mime, _)| mime)
        }
    }
}

pub(crate) fn image_node_with_resolved_payload(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> ImageNode {
    let mut output = image.with_data(None);
    output.original_size_hu = image_crop_reference(image);
    if let Some(payload) = resolved.cloned().or_else(|| resolve_image_payload(image)) {
        normalize_resolved_image_window(&mut output, &payload);
        output.data = Some(payload.data);
        // payload는 이미 출력 색을 가진다. 내부 재생에서 다시 확장하지 않는다.
        output.hancom2024_print_bitmap = false;
        if payload.suppress_effects {
            output.effect = ImageEffect::RealPic;
            output.brightness = 0;
            output.contrast = 0;
        }
    } else {
        output.data = image.data.clone();
    }
    output
}

/// 이미 원본 창을 담은 바이트는 모든 painter에서 한 번만 자른다.
pub(crate) fn normalize_resolved_image_window(
    image: &mut ImageNode,
    payload: &ResolvedImagePayload,
) {
    if payload.kind == ResolvedImageKind::OutputDeviceWindow {
        image.crop = None;
        image.original_size_hu = None;
        image.original_size = None;
    }
}

/// 직접 조립한 paint op의 지연 payload도 같은 창 정규화를 소비한다.
pub(crate) fn image_for_resolved_window<'a>(
    image: &'a ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> std::borrow::Cow<'a, ImageNode> {
    if let Some(payload) = resolved.filter(|p| p.kind == ResolvedImageKind::OutputDeviceWindow) {
        if image.crop.is_some() || image.original_size.is_some() || image.original_size_hu.is_some()
        {
            let mut image = image.clone();
            normalize_resolved_image_window(&mut image, payload);
            return std::borrow::Cow::Owned(image);
        }
    }
    std::borrow::Cow::Borrowed(image)
}

/// 공통 producer와 지연 로딩 키가 같은 WMF 실사 효과를 선택하는 단일 판정.
pub(crate) fn wmf_picture_parameters(image: &ImageNode) -> Option<(i8, i8, bool)> {
    (matches!(image.effect, ImageEffect::RealPic | ImageEffect::GrayScale)
        && detect_image_mime_type(image.data.as_deref()?) == "image/x-wmf")
        .then_some((
            image.brightness,
            image.contrast,
            image.effect == ImageEffect::GrayScale,
        ))
}

/// 형식 변환 전에 원본 메타파일의 자르기 좌표 범위를 확정한다.
/// 변환된 SVG 바이트만 받는 paint·DOM 소비자도 같은 범위를 받는다.
pub(crate) fn image_crop_reference(image: &ImageNode) -> Option<(u32, u32)> {
    match image.data.as_deref().map(detect_image_mime_type) {
        Some("image/x-wmf") => super::metafile_geometry::wmf_crop_reference(
            image.original_size_hu,
            image.data.as_deref(),
            image.crop,
        ),
        Some("image/x-emf") => super::metafile_geometry::emf_crop_reference(
            image.original_size_hu,
            image.data.as_deref(),
            image.crop,
        ),
        _ => image.original_size_hu,
    }
}

/// 워터마크 bake 대상 판정. `paint::source_image_key` 의 variant 결정과 같은 술어를 써야
/// 키가 가리키는 바이트와 실제로 내보내는 바이트가 어긋나지 않는다 (Task #3315).
///
/// mime 검사는 포함하지 않는다 — 호출부가 JPEG 분기 안에서 쓴다.
pub(crate) fn is_watermark_image(image: &ImageNode) -> bool {
    !matches!(image.effect, ImageEffect::RealPic) && image.is_watermark()
}

/// BMP 바이트를 PNG 바이트로 재인코딩한다. 실패 시 None 반환.
///
/// 브라우저는 SVG `<image>` 내부의 `data:image/bmp` URI를 표준 지원하지 않으므로,
/// SVG 임베딩 전에 PNG로 변환해 호환성을 확보한다.
/// [#6310] 4성분(CMYK/YCCK) JPEG 인가 — SOF 성분 수로 판정한다.
///
/// PDF `DCTDecode` 는 성분 수를 스트림이 아니라 `/ColorSpace` 선언에서 가져가므로,
/// 4성분 JPEG 을 `/DeviceRGB` 로 박으면 3성분으로 읽혀 행 보폭이 어긋난다 —
/// 같은 그림이 가로로 반복되고 색이 번진다(156745900 1쪽 로고).
pub fn jpeg_is_four_component(data: &[u8]) -> bool {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return false;
    }

    let mut i = 2usize;
    while i < data.len() {
        // JPEG은 marker 앞에 fill byte(0xFF)를 하나 이상 둘 수 있다. 첫 0xFF를
        // marker로 해석하면 뒤의 SOF를 건너뛰어 유효한 CMYK JPEG을 놓친다.
        while data.get(i) == Some(&0xFF) {
            i += 1;
        }
        let Some(&marker) = data.get(i) else {
            break;
        };
        i += 1;

        // 독립 마커(SOI/EOI/TEM/RSTn)는 길이 필드가 없다.
        if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let Some(len_bytes) = data.get(i..i + 2) else {
            return false;
        };
        let len = u16::from_be_bytes([len_bytes[0], len_bytes[1]]) as usize;
        if len < 2 || i + len > data.len() {
            return false;
        }

        // SOF0/1/2 = baseline / extended / progressive. 성분 수는 length field 뒤
        // 여섯 번째 바이트다(precision, height, width 다음).
        if matches!(marker, 0xC0..=0xC2) {
            return data.get(i + 7).copied() == Some(4);
        }
        if marker == 0xDA {
            break;
        }
        i += len;
    }
    false
}

/// [#6310] 4성분 JPEG 을 PNG(RGB)로 정규화한다.
///
/// 한컴은 같은 그림을 3성분 RGB 로 다시 인코딩해 내보낸다(원본 616KB → 14KB).
/// rhwp 는 원본 바이트를 그대로 실어 왔으므로 여기서 한 번 정규화한다.
pub fn cmyk_jpeg_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::CmykJpeg, data, || {
        use image::ImageFormat;
        let img = decode_image_with_format_limited(data, ImageFormat::Jpeg)?;
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img.to_rgb8())
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .ok()?;
        Some(out)
    })
}

pub(crate) fn bmp_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::Bmp, data, || {
        use image::ImageFormat;

        if let Some(img) = decode_image_with_format_limited(data, ImageFormat::Bmp) {
            let mut out = Vec::new();
            img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
                .ok()?;
            return Some(out);
        }
        oversized_bmp_to_downscaled_png_bytes(data)
    })
}

/// CanvasKit 디코드 한도(8192px·32Mpix)를 넘는 초대형 BMP 폴백 (#4064).
///
/// 실문서의 A4 전면 스캔 BMP(34~61Mpix)가 한도 거부로 원본 그대로 방출되면
/// SVG `<image>` 는 data URI BMP 를 표준 지원하지 않아 빈 그림이 된다.
/// 한도 안으로 다운스케일해 PNG 로 낸다 — 상한(경성 한도)을 넘거나 헤더가
/// 깨진 바이트는 여기서도 None 이다.
fn oversized_bmp_to_downscaled_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    use image::ImageFormat;

    // 시추 깊이: 한도의 8배(≈65k px · 256Mpix). 그 위는 손상 헤더로 간주한다
    // (실측: 깨진 BMP 헤더가 w=16,318,939 같은 값을 담아 온다).
    const HARD_MAX_DIMENSION: u32 = CANVASKIT_MAX_IMAGE_DIMENSION * 8;
    const HARD_MAX_PIXELS: u64 = CANVASKIT_MAX_IMAGE_PIXELS * 8;

    let header = canvaskit_encoded_image_header(data)?;
    if header.format != crate::renderer::image_header::CanvasKitEncodedImageFormat::Bmp {
        return None;
    }
    let (w, h) = (header.width, header.height);
    let pixels = u64::from(w).checked_mul(u64::from(h))?;
    if w == 0 || h == 0 || w > HARD_MAX_DIMENSION || h > HARD_MAX_DIMENSION {
        return None;
    }
    if pixels > HARD_MAX_PIXELS {
        return None;
    }

    let mut reader = image::ImageReader::with_format(Cursor::new(data), ImageFormat::Bmp);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(HARD_MAX_DIMENSION);
    limits.max_image_height = Some(HARD_MAX_DIMENSION);
    limits.max_alloc = Some(HARD_MAX_PIXELS.saturating_mul(4));
    reader.limits(limits);
    let img = reader.decode().ok()?;

    let ratio = f64::min(
        f64::from(CANVASKIT_MAX_IMAGE_DIMENSION) / f64::from(w.max(h)),
        (CANVASKIT_MAX_IMAGE_PIXELS as f64 / pixels as f64).sqrt(),
    )
    .min(1.0);
    let tw = ((f64::from(w) * ratio) as u32).max(1);
    let th = ((f64::from(h) * ratio) as u32).max(1);
    let img = img.thumbnail(tw, th);

    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// DOS EPS 바이너리(preamble `C5 D0 D3 C6`)의 내장 프리뷰를 꺼내 변환한다 (#4062).
///
/// 텍스트 PostScript 는 자체 인터프리터가 없어 변환 불가지만, DOS EPS 헤더는
/// WMF/TIFF 프리뷰의 오프셋·길이를 담는다 (Adobe EPSF 3.0 §5.2). 프리뷰가
/// 있으면 기존 변환기(WMF→SVG, TIFF→PNG)로 잇는다. 프리뷰가 없거나 손상이면
/// None — 호출부가 원본으로 되돌아간다.
/// EPS 를 화면에 그릴 수 있는 바이트로 바꾼다 — 두 갈래의 **단일 진입점**.
///
/// 1. DOS EPS 바이너리 프리뷰(WMF/TIFF, #4062) — 원본 그림 그대로의 축소판이라 우선한다.
/// 2. Adobe Illustrator 아트워크 → SVG (`crate::eps`, #5513) — 프리뷰가 없는 텍스트 EPS 는
///    이쪽으로만 살아난다.
///
/// 변환 사슬은 `resolve_image_payload`·`emitted_image_bytes`·`svg.rs`·`html.rs`·`web_canvas.rs`
/// 다섯 곳에서 쓴다. 갈래 선택을 여기 한 곳에 두지 않으면 백엔드마다 다른 그림이 나온다.
pub fn eps_renderable_bytes(data: &[u8]) -> Option<(&'static str, Vec<u8>)> {
    if let Some(preview) = dos_eps_preview_bytes(data) {
        return Some(preview);
    }
    crate::eps::convert_ai_artwork_to_svg(data).map(|svg| ("image/svg+xml", svg))
}

pub(crate) fn dos_eps_preview_bytes(data: &[u8]) -> Option<(&'static str, Vec<u8>)> {
    if data.len() < 30 || !data.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]) {
        return None;
    }
    let le_u32 = |off: usize| -> Option<usize> {
        let b: [u8; 4] = data.get(off..off + 4)?.try_into().ok()?;
        Some(u32::from_le_bytes(b) as usize)
    };
    let section = |off_at: usize, len_at: usize| -> Option<&[u8]> {
        let off = le_u32(off_at)?;
        let len = le_u32(len_at)?;
        if len == 0 {
            return None;
        }
        data.get(off..off.checked_add(len)?)
    };
    // 헤더 배치: [4..8) PS off, [8..12) PS len, [12..16) WMF off, [16..20) WMF len,
    // [20..24) TIFF off, [24..28) TIFF len.
    if let Some(wmf) = section(12, 16) {
        if let Some(svg) = crate::renderer::svg::convert_wmf_to_svg(wmf) {
            return Some(("image/svg+xml", svg));
        }
    }
    if let Some(tiff) = section(20, 24) {
        if let Some(png) = tiff_bytes_to_png_bytes(tiff) {
            return Some(("image/png", png));
        }
    }
    None
}

/// TIFF 바이트를 PNG 바이트로 재인코딩한다. 실패 시 None 반환.
///
/// 브라우저와 rsvg는 SVG `<image>` 내부의 `data:image/tiff` URI를 안정적으로
/// 렌더링하지 못하므로, SVG/Canvas/HTML 임베딩 전에 PNG로 변환한다.
pub(crate) fn tiff_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::Tiff, data, || {
        use image::ImageFormat;

        if let Some(img) = decode_image_with_format_limited(data, ImageFormat::Tiff) {
            let mut out = Vec::new();
            img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
                .ok()?;
            return Some(out);
        }
        uncompressed_palette_tiff_to_png_bytes(data)
    })
}

/// image 크레이트의 tiff 디코더가 지원하지 않는 8-bit 팔레트
/// (PhotometricInterpretation=3) TIFF 폴백 (#4064).
///
/// 10k 스윕에서 걸린 실문서 스캔본이 전부 이 형태(비압축·8bps·단일 plane)라
/// 그 범위만 좁게 디코드한다 — 압축·다중 plane 팔레트는 여기서도 None 이다.
fn uncompressed_palette_tiff_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    use image::{ImageFormat, RgbaImage};

    let le = match data.get(..4)? {
        [0x49, 0x49, 0x2A, 0x00] => true,
        [0x4D, 0x4D, 0x00, 0x2A] => false,
        _ => return None,
    };
    let u16_at = |off: usize| -> Option<u16> {
        let b: [u8; 2] = data.get(off..off + 2)?.try_into().ok()?;
        Some(if le {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    };
    let u32_at = |off: usize| -> Option<u32> {
        let b: [u8; 4] = data.get(off..off + 4)?.try_into().ok()?;
        Some(if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    };

    let ifd = u32_at(4)? as usize;
    let entry_count = u16_at(ifd)? as usize;
    // (tag, type, count, value-field offset). SHORT/LONG 단일값은 값 필드에
    // 좌측 정렬로 인라인, 배열은 값 필드가 데이터 오프셋이다 (TIFF 6.0 §2).
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bits_per_sample = 0u32;
    let mut compression = 0u32;
    let mut photometric = u32::MAX;
    let mut strip_offsets: Vec<u32> = Vec::new();
    let mut strip_byte_counts: Vec<u32> = Vec::new();
    let mut color_map_off = 0usize;
    let mut color_map_len = 0usize;
    for i in 0..entry_count {
        let e = ifd + 2 + i * 12;
        let tag = u16_at(e)?;
        let typ = u16_at(e + 2)?;
        let count = u32_at(e + 4)? as usize;
        let inline_scalar = || -> Option<u32> {
            match typ {
                3 => u16_at(e + 8).map(u32::from),
                4 => u32_at(e + 8),
                _ => None,
            }
        };
        let array = |out: &mut Vec<u32>| -> Option<()> {
            let elem = match typ {
                3 => 2usize,
                4 => 4usize,
                _ => return None,
            };
            let base = if count * elem <= 4 {
                e + 8
            } else {
                u32_at(e + 8)? as usize
            };
            for j in 0..count {
                out.push(match typ {
                    3 => u32::from(u16_at(base + j * elem)?),
                    _ => u32_at(base + j * elem)?,
                });
            }
            Some(())
        };
        match tag {
            256 => width = inline_scalar()?,
            257 => height = inline_scalar()?,
            258 if count == 1 => bits_per_sample = inline_scalar()?,
            258 => return None, // 다중 plane 팔레트는 관측 밖
            259 => compression = inline_scalar()?,
            262 => photometric = inline_scalar()?,
            273 => array(&mut strip_offsets)?,
            279 => array(&mut strip_byte_counts)?,
            320 => {
                if typ != 3 {
                    return None;
                }
                color_map_off = u32_at(e + 8)? as usize;
                color_map_len = count;
            }
            _ => {}
        }
    }

    if photometric != 3 || compression != 1 || bits_per_sample != 8 {
        return None;
    }
    let pixels = u64::from(width).checked_mul(u64::from(height))?;
    if width == 0
        || height == 0
        || width > CANVASKIT_MAX_IMAGE_DIMENSION
        || height > CANVASKIT_MAX_IMAGE_DIMENSION
        || pixels > CANVASKIT_MAX_IMAGE_PIXELS
    {
        return None;
    }
    // 8bps 팔레트의 ColorMap 은 R·G·B 각 256개, 16-bit 값 (TIFF 6.0 §5).
    if color_map_len != 3 * 256 || strip_offsets.len() != strip_byte_counts.len() {
        return None;
    }
    let palette_component =
        |i: usize| -> Option<u8> { Some((u16_at(color_map_off + i * 2)? >> 8) as u8) };

    let pixel_count = usize::try_from(pixels).ok()?;
    let mut indices = Vec::with_capacity(pixel_count);
    for (off, len) in strip_offsets.iter().zip(strip_byte_counts.iter()) {
        let strip = data.get(*off as usize..(*off as usize).checked_add(*len as usize)?)?;
        indices.extend_from_slice(strip);
        if indices.len() >= pixel_count {
            break;
        }
    }
    if indices.len() < pixel_count {
        return None;
    }

    let mut rgba = vec![0u8; pixel_count.checked_mul(4)?];
    for (dst, &idx) in rgba.chunks_exact_mut(4).zip(indices.iter()) {
        dst[0] = palette_component(idx as usize)?;
        dst[1] = palette_component(256 + idx as usize)?;
        dst[2] = palette_component(512 + idx as usize)?;
        dst[3] = 255;
    }
    let img = RgbaImage::from_raw(width, height, rgba)?;
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// Browser SVG/Canvas decoders can expose stale color planes in old Photoshop
/// grayscale JPEGs. Re-encode only visually gray JPEGs to PNG so color photos
/// keep the compact JPEG path.
pub(crate) fn grayscale_jpeg_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::GrayscaleJpeg, data, || {
        grayscale_jpeg_bytes_to_png_bytes_uncached(data)
    })
}

/// 휘도 평면만 담은 옛 Photoshop 회색 JPEG일 수 있는 표식이 있는가.
pub(crate) fn has_photoshop_mark(data: &[u8]) -> bool {
    data.windows(b"Adobe Photoshop".len())
        .any(|chunk| chunk == b"Adobe Photoshop")
        || data
            .windows(b"Adobe_CM".len())
            .any(|chunk| chunk == b"Adobe_CM")
}

fn grayscale_jpeg_bytes_to_png_bytes_uncached(data: &[u8]) -> Option<Vec<u8>> {
    use image::ImageFormat;

    if detect_image_mime_type(data) != "image/jpeg" {
        return None;
    }

    let img = decode_image_with_format_limited(data, ImageFormat::Jpeg)?;
    if img.width() == 0 || img.height() == 0 {
        return None;
    }

    // RGB8 사진의 회색 판정은 알파가 필요 없다. 다른 형식은 기존과 같이
    // RGBA8로 정규화하여 채널 순서와 8비트 판정 기준을 유지한다.
    let img = if img.as_rgb8().is_some() {
        img
    } else {
        image::DynamicImage::ImageRgba8(img.into_rgba8())
    };
    let mut is_gray = true;
    let mut possible_luma = true;
    let stride = usize::from(img.color().bytes_per_pixel());
    for pixel in img.as_bytes().chunks_exact(stride) {
        let (r, g, b) = (pixel[0], pixel[1], pixel[2]);
        is_gray &= r.max(g).max(b) - r.min(g).min(b) <= 2;
        possible_luma &= g.abs_diff(128) <= 2 && b.abs_diff(128) <= 2;
        if !is_gray && !possible_luma {
            break;
        }
    }
    // 모든 픽셀이 휘도 평면 조건을 만족한 경우에만 Photoshop 표식을 찾는다.
    let is_luma_plane_gray = possible_luma && has_photoshop_mark(data);
    if !is_gray && !is_luma_plane_gray {
        // 캔버스가 실제로 픽셀을 넘겨받을 때만 RGB 사진을 RGBA로 확장한다.
        hand_off_decoded(data, ImageFormat::Jpeg, || img.into_rgba8());
        return None;
    }

    let mut img = img.into_rgba8();
    if is_luma_plane_gray {
        for px in img.pixels_mut() {
            let gray = px.0[0];
            px.0 = [gray, gray, gray, px.0[3]];
        }
    }

    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    hand_off_decoded(&out, ImageFormat::Png, || img);
    Some(out)
}

/// PCX 바이트를 PNG 바이트로 재인코딩한다. 실패 시 None 반환.
///
/// 브라우저는 PCX 포맷을 native 렌더링하지 못하므로 (구형 ZSoft Paintbrush 포맷),
/// SVG 임베딩 전에 PNG로 변환해 호환성을 확보한다.
/// paletted PCX (8bpp) 와 RGB PCX (24bpp) 모두 지원.
///
/// **투명 처리**: PCX 자체는 알파 채널을 지원하지 않지만, HWP 의 PCX 임베드는
/// 보통 BehindText (글뒤로) 배경/로고 용도로 흰색 (255,255,255) 영역을 투명으로
/// 보여야 한다 (한컴 호환). 변환 시 흰색 픽셀을 투명 알파로 매핑한 RGBA PNG 를
/// 출력한다.
pub(crate) fn pcx_bytes_to_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::Pcx, data, || {
        pcx_bytes_to_png_bytes_uncached(data)
    })
}

fn pcx_bytes_to_png_bytes_uncached(data: &[u8]) -> Option<Vec<u8>> {
    use image::{ImageFormat, RgbaImage};

    let mut reader = pcx::Reader::new(Cursor::new(data)).ok()?;
    let width = reader.width() as u32;
    let height = reader.height() as u32;
    let pixels = u64::from(width).checked_mul(u64::from(height))?;
    if width == 0
        || height == 0
        || width > CANVASKIT_MAX_IMAGE_DIMENSION
        || height > CANVASKIT_MAX_IMAGE_DIMENSION
        || pixels > CANVASKIT_MAX_IMAGE_PIXELS
    {
        return None;
    }
    let pixel_count = usize::try_from(pixels).ok()?;
    let mut rgba = vec![0u8; pixel_count.checked_mul(4)?];
    if reader.is_paletted() {
        let row_bytes = width as usize;
        let mut indices = vec![0u8; row_bytes * height as usize];
        for y in 0..height as usize {
            reader
                .next_row_paletted(&mut indices[y * row_bytes..(y + 1) * row_bytes])
                .ok()?;
        }
        let mut palette = vec![0u8; 256 * 3];
        reader.read_palette(&mut palette).ok()?;
        for (dst, &idx) in rgba.chunks_exact_mut(4).zip(indices.iter()) {
            let p = idx as usize * 3;
            let r = palette[p];
            let g = palette[p + 1];
            let b = palette[p + 2];
            dst[0] = r;
            dst[1] = g;
            dst[2] = b;
            dst[3] = if r == 255 && g == 255 && b == 255 {
                0
            } else {
                255
            };
        }
    } else {
        let row_bytes_rgb = width as usize * 3;
        let mut rgb_row = vec![0u8; row_bytes_rgb];
        for y in 0..height as usize {
            reader.next_row_rgb(&mut rgb_row).ok()?;
            for (x, src) in rgb_row.chunks_exact(3).enumerate() {
                let dst = &mut rgba[(y * width as usize + x) * 4..(y * width as usize + x) * 4 + 4];
                dst[0] = src[0];
                dst[1] = src[1];
                dst[2] = src[2];
                dst[3] = if src[0] == 255 && src[1] == 255 && src[2] == 255 {
                    0
                } else {
                    255
                };
            }
        }
    }
    let img = RgbaImage::from_raw(width, height, rgba)?;
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    Some(out)
}

fn apply_real_picture_watermark_tone_rgb(r: u8, g: u8, b: u8) -> [u8; 3] {
    let mut rgb = [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0];

    let saturation = REAL_PICTURE_WATERMARK_SATURATION;
    rgb = [
        (0.213 + 0.787 * saturation) * rgb[0]
            + (0.715 - 0.715 * saturation) * rgb[1]
            + (0.072 - 0.072 * saturation) * rgb[2],
        (0.213 - 0.213 * saturation) * rgb[0]
            + (0.715 + 0.285 * saturation) * rgb[1]
            + (0.072 - 0.072 * saturation) * rgb[2],
        (0.213 - 0.213 * saturation) * rgb[0]
            + (0.715 - 0.715 * saturation) * rgb[1]
            + (0.072 + 0.928 * saturation) * rgb[2],
    ];

    let contrast = REAL_PICTURE_WATERMARK_CONTRAST;
    let contrast_intercept = 0.5 - 0.5 * contrast;
    let brightness = REAL_PICTURE_WATERMARK_BRIGHTNESS;
    for channel in &mut rgb {
        *channel = (*channel * contrast + contrast_intercept) * brightness;
    }

    let corrected = [
        REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[0][0] * rgb[0]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[0][1] * rgb[1]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[0][2] * rgb[2]
            + REAL_PICTURE_WATERMARK_CORRECTION_BIAS[0],
        REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[1][0] * rgb[0]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[1][1] * rgb[1]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[1][2] * rgb[2]
            + REAL_PICTURE_WATERMARK_CORRECTION_BIAS[1],
        REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[2][0] * rgb[0]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[2][1] * rgb[1]
            + REAL_PICTURE_WATERMARK_CORRECTION_MATRIX[2][2] * rgb[2]
            + REAL_PICTURE_WATERMARK_CORRECTION_BIAS[2],
    ];

    let luma = 0.2126 * corrected[0] + 0.7152 * corrected[1] + 0.0722 * corrected[2];
    let chroma_corrected =
        corrected.map(|channel| luma + (channel - luma) * REAL_PICTURE_WATERMARK_CHROMA_GAIN);

    chroma_corrected.map(|channel| {
        let channel = channel.clamp(0.0, 1.0);
        let channel = channel + (1.0 - channel) * REAL_PICTURE_WATERMARK_WHITE_BLEND;
        (channel.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

fn apply_real_picture_watermark_fill_tone_rgb(r: u8, g: u8, b: u8) -> [u8; 3] {
    let [r, g, b] = apply_real_picture_watermark_tone_rgb(r, g, b);
    let rgb = [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0];
    let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
    let adjusted =
        rgb.map(|channel| luma + (channel - luma) * REAL_PICTURE_WATERMARK_FILL_CHROMA_GAIN);

    adjusted.map(|channel| {
        let channel = 0.78 + (channel - 0.78) * 1.89;
        let highlight = ((luma - 0.68) / 0.32).clamp(0.0, 1.0);
        let highlight_desat = highlight.powf(1.2) * 0.38;
        let channel = channel + (luma - channel) * highlight_desat;
        let white_blend = REAL_PICTURE_WATERMARK_FILL_WHITE_BLEND
            * (luma.powf(1.25) * 2.45 + highlight.powf(1.25) * 0.75);
        let channel = channel + (1.0 - channel) * white_blend;
        (channel.clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

/// RealPic 색상 워터마크 preset을 한컴 뷰어에 가까운 색상 PNG로 변환한다.
pub(crate) fn real_picture_watermark_bytes_to_hancom_tone_png_bytes(
    data: &[u8],
) -> Option<Vec<u8>> {
    memoized(Conversion::RealPictureTone, data, || {
        real_picture_watermark_bytes_to_tone_png_bytes(data, apply_real_picture_watermark_tone_rgb)
    })
}

pub(crate) fn real_picture_watermark_fill_bytes_to_hancom_tone_png_bytes(
    data: &[u8],
) -> Option<Vec<u8>> {
    memoized(Conversion::RealPictureFillTone, data, || {
        real_picture_watermark_bytes_to_tone_png_bytes(
            data,
            apply_real_picture_watermark_fill_tone_rgb,
        )
    })
}

fn real_picture_watermark_bytes_to_tone_png_bytes(
    data: &[u8],
    tone: fn(u8, u8, u8) -> [u8; 3],
) -> Option<Vec<u8>> {
    use image::ImageFormat;

    let format = image::guess_format(data).ok()?;
    let mut img = decode_image_with_format_limited(data, format)?.to_rgba8();
    for px in img.pixels_mut() {
        let [r, g, b] = tone(px.0[0], px.0[1], px.0[2]);
        px.0 = [r, g, b, px.0[3]];
    }

    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// 워터마크 JPEG 를 한컴 PDF 정답지에 가까운 회색 톤 PNG 로 변환한다.
pub(crate) fn watermark_jpeg_bytes_to_hancom_baked_png_bytes(data: &[u8]) -> Option<Vec<u8>> {
    memoized(Conversion::WatermarkJpeg, data, || {
        watermark_jpeg_bytes_to_hancom_baked_png_bytes_uncached(data)
    })
}

fn watermark_jpeg_bytes_to_hancom_baked_png_bytes_uncached(data: &[u8]) -> Option<Vec<u8>> {
    use image::ImageFormat;

    let mut img = decode_image_with_format_limited(data, ImageFormat::Jpeg)?.to_rgba8();
    let width = img.width();
    let height = img.height();
    if width == 0 || height == 0 {
        return None;
    }

    fn is_near_white(px: [u8; 4]) -> bool {
        px[0] >= 245 && px[1] >= 245 && px[2] >= 245
    }

    let mut border_total = 0u64;
    let mut border_near_white = 0u64;
    for x in 0..width {
        for y in [0, height - 1] {
            border_total += 1;
            if is_near_white(img.get_pixel(x, y).0) {
                border_near_white += 1;
            }
        }
    }
    if height > 2 {
        for y in 1..height - 1 {
            for x in [0, width - 1] {
                border_total += 1;
                if is_near_white(img.get_pixel(x, y).0) {
                    border_near_white += 1;
                }
            }
        }
    }

    let mut all_near_white = 0u64;
    for px in img.pixels() {
        if is_near_white(px.0) {
            all_near_white += 1;
        }
    }

    let pixel_total = (width as u64) * (height as u64);
    if (border_near_white as f64 / border_total as f64) < 0.85
        || (all_near_white as f64 / pixel_total as f64) < 0.20
    {
        return None;
    }

    fn map_watermark_gray(gray: f64) -> u8 {
        let value = if gray < 50.0 {
            198.0 + 0.46 * gray
        } else if gray < 80.0 {
            221.0 + 0.47 * (gray - 50.0)
        } else if gray < 100.0 {
            235.1 + 0.14 * (gray - 80.0)
        } else if gray < 120.0 {
            237.9 + 0.385 * (gray - 100.0)
        } else if gray < 160.0 {
            245.6 + 0.1625 * (gray - 120.0)
        } else {
            252.1 + 0.032 * (gray - 160.0)
        };
        value.clamp(0.0, 255.0).round() as u8
    }

    for px in img.pixels_mut() {
        if is_near_white(px.0) {
            px.0 = [255, 255, 255, 255];
        } else {
            let gray = 0.299 * px.0[0] as f64 + 0.587 * px.0[1] as f64 + 0.114 * px.0[2] as f64;
            let mapped = map_watermark_gray(gray);
            px.0 = [mapped, mapped, mapped, 255];
        }
    }

    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .ok()?;
    Some(out)
}

/// 이미지 데이터에서 MIME 타입 감지
pub(crate) fn detect_image_mime_type(data: &[u8]) -> &'static str {
    if data.len() >= 8 {
        if data.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
            return "image/png";
        }
        if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return "image/jpeg";
        }
        if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
            return "image/gif";
        }
        if data.starts_with(&[0x42, 0x4D]) {
            return "image/bmp";
        }
        if data.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A])
            || data.starts_with(&[0x01, 0x00, 0x09, 0x00])
        {
            return "image/x-wmf";
        }
        // EMF: EMR_HEADER(Type=1) + offset 40 의 " EMF" 시그니처 (MS-EMF 2.3.4.2)
        if data.len() >= 44
            && data.starts_with(&[0x01, 0x00, 0x00, 0x00])
            && &data[40..44] == b" EMF"
        {
            return "image/x-emf";
        }
        if data.starts_with(&[0x49, 0x49, 0x2A, 0x00])
            || data.starts_with(&[0x4D, 0x4D, 0x00, 0x2A])
        {
            return "image/tiff";
        }
    }
    if data.len() >= 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WEBP" {
        return "image/webp";
    }
    // PCX 버전바이트는 0(2.5)·2(2.8 팔레트)·3(2.8 무팔레트)·4·5 가 유효하다.
    // v5 만 잡으면 v2.8 이 octet-stream 으로 새어 변환 분기에 걸리지 못한다.
    // 인코딩바이트 0x01(RLE)까지 봐야 0x0A 로 시작하는 다른 바이트와 안 섞인다.
    if data.len() >= 3 && data[0] == 0x0A && matches!(data[1], 0 | 2 | 3 | 4 | 5) && data[2] == 0x01
    {
        return "image/x-pcx";
    }
    // PostScript: 텍스트 EPS(`%!PS`)와 DOS EPS 바이너리(`C5 D0 D3 C6` preamble).
    // 후자는 내장 WMF/TIFF 프리뷰로 변환 가능하다 (#4062).
    if data.starts_with(b"%!PS") || data.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]) {
        return "application/postscript";
    }
    // [#3460] HWPX BinData 는 SVG 를 그대로 담을 수 있다(`<hc:img>` → `Format="svg"`).
    // 여기서 놓치면 data URI 가 application/octet-stream 으로 나가 브라우저·rsvg 가
    // 그리지 않고 빈 공간이 된다. WASM 판별기(web_canvas)는 이미 같은 분기를 갖고 있다.
    if crate::renderer::svg_fragment::is_svg_prefix(data) {
        return "image/svg+xml";
    }
    "application/octet-stream"
}

/// 이 바이트를 백엔드가 실제로 **그릴 수 있는가**.
///
/// 변환 사슬(`resolve_image_payload`)을 태워도 남는 형식 — 프리뷰 없는 텍스트 EPS/AI,
/// 정체불명 바이트 — 은 브라우저도 resvg 도 skia 도 디코드하지 못해 그 자리가 그냥
/// **빈 공간**이 된다. 한글은 그럴 때 "그림 미지정" 과 똑같이 편집 화면에서 점선 테두리 +
/// 그림-없음 아이콘을 그린다(인쇄 등가 출력에서는 미출력). 레이아웃이 그 판정을 내리려면
/// 술어가 mime 판정 옆 한 곳에 있어야 한다 — 사본을 두면 "그리는 쪽"과 "없다고 보는 쪽"이
/// 조용히 갈라진다.
///
/// WMF·EMF·TIFF·PCX 는 변환기가 있으므로 **형식만 보고** 그릴 수 있다고 본다. 변환이
/// 실패하는 개별 파손 바이트까지 잡으려면 여기서 변환을 한 번 더 돌려야 하는데, 그 비용은
/// 매 페이지 조판마다 붙는다. 지금 동작(변환 실패 시 원본 그대로 → 빈 공간)은 그대로 두고
/// 판정만 넓히지 않는다.
pub fn is_displayable_image_data(data: &[u8]) -> bool {
    match detect_image_mime_type(data) {
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/bmp" | "image/svg+xml"
        | "image/tiff" | "image/x-pcx" | "image/x-wmf" | "image/x-emf" => true,
        // EPS/AI 는 DOS EPS 바이너리 프리뷰(WMF/TIFF)를 품고 있을 때만 그릴 수 있다 (#4062).
        // 순수 텍스트 PostScript 는 해석기가 없다.
        "application/postscript" => eps_renderable_bytes(data).is_some(),
        _ => false,
    }
}

pub(crate) fn decode_image_with_format_limited(
    data: &[u8],
    format: image::ImageFormat,
) -> Option<image::DynamicImage> {
    // 한도를 넘어 거절된 BMP 도 호출부가 줄여 디코드하므로 검사보다 먼저 자리를 낸다.
    make_room_for_decode(data);
    if data.len() > crate::model::bin_data::MAX_BIN_DATA_BYTES {
        return None;
    }
    if matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Bmp
    ) && !canvaskit_encoded_image_header(data).is_some_and(|header| {
        header.is_within_decode_limits()
            && matches!(
                (format, header.format),
                (
                    image::ImageFormat::Png,
                    crate::renderer::image_header::CanvasKitEncodedImageFormat::Png
                ) | (
                    image::ImageFormat::Jpeg,
                    crate::renderer::image_header::CanvasKitEncodedImageFormat::Jpeg
                ) | (
                    image::ImageFormat::Bmp,
                    crate::renderer::image_header::CanvasKitEncodedImageFormat::Bmp
                )
            )
    }) {
        return None;
    }

    let mut reader = image::ImageReader::with_format(Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(CANVASKIT_MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(CANVASKIT_MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(CANVASKIT_MAX_IMAGE_PIXELS.saturating_mul(4));
    // The output-allocation budget alone does not bound source pixels for
    // RGB/gray TIFF: a successful decode can fit that budget, then exceed it
    // when a tone/mask conversion expands the image to RGBA. Check dimensions
    // before full decode, including formats without our fast header parser.
    if !matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Bmp
    ) {
        let mut header = image::ImageReader::with_format(Cursor::new(data), format);
        header.limits(limits.clone());
        let (width, height) = header.into_dimensions().ok()?;
        if width == 0
            || height == 0
            || u64::from(width) * u64::from(height) > CANVASKIT_MAX_IMAGE_PIXELS
        {
            return None;
        }
    }
    reader.limits(limits);
    reader.decode().ok()
}

#[cfg(test)]
mod tests {
    use super::{
        bmp_bytes_to_png_bytes, emitted_image_bytes, grayscale_jpeg_bytes_to_png_bytes,
        is_watermark_image, resolve_image_payload, take_decoded,
        watermark_jpeg_bytes_to_hancom_baked_png_bytes, with_decoded_handoff, ConversionMemo,
        CANVASKIT_MAX_IMAGE_DIMENSION, CONVERSIONS_RUN, MAX_MEMO_BYTES, MAX_MEMO_ENTRIES,
    };
    use crate::model::image::ImageEffect;
    use crate::paint::ResolvedImageKind;
    use crate::renderer::render_tree::ImageNode;
    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    fn jpeg_from_pixels(width: u32, height: u32, pixels: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
        let mut img = RgbImage::new(width, height);
        for y in 0..height {
            for x in 0..width {
                img.put_pixel(x, y, Rgb(pixels(x, y)));
            }
        }

        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Jpeg)
            .expect("encode jpeg");
        out
    }

    /// 지금까지 실제로 수행된 변환 횟수.
    fn conversions_run() -> usize {
        CONVERSIONS_RUN.with(|runs| runs.get())
    }

    fn bmp_with_middle_band(mid: [u8; 3]) -> Vec<u8> {
        let mut img = RgbImage::new(64, 64);
        for y in 0..64u32 {
            for x in 0..64u32 {
                let px = if (24..40).contains(&y) {
                    Rgb(mid)
                } else {
                    Rgb([255, 255, 255])
                };
                img.put_pixel(x, y, px);
            }
        }

        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Bmp)
            .expect("encode bmp");
        out
    }

    /// 앞뒤 일부만 뽑는 표본 키는 다른 그림을 한 항목으로 묶는다.
    ///
    /// 무압축 BMP 는 같은 치수면 길이가 정확히 같고, 고정 헤더 뒤에 원시 픽셀이 아래에서
    /// 위로 이어진다. 위아래 여백이 같으면 길이·앞 4KiB·뒤 4KiB 가 전부 일치해, 가운데만
    /// 다른 두 그림이 남의 변환 결과를 받는다.
    #[test]
    fn images_sharing_length_and_edges_do_not_share_a_result() {
        let red = bmp_with_middle_band([200, 30, 30]);
        let blue = bmp_with_middle_band([30, 30, 200]);

        assert_ne!(red, blue);
        assert_eq!(red.len(), blue.len(), "같은 치수 무압축 BMP 는 길이가 같다");
        assert_eq!(&red[..4096], &blue[..4096], "앞 4KiB 가 같다");
        assert_eq!(
            &red[red.len() - 4096..],
            &blue[blue.len() - 4096..],
            "뒤 4KiB 가 같다"
        );

        let red_png = bmp_bytes_to_png_bytes(&red).expect("red bmp converts");
        let blue_png = bmp_bytes_to_png_bytes(&blue).expect("blue bmp converts");
        let decoded = image::load_from_memory(&blue_png)
            .expect("decode converted blue")
            .to_rgb8();

        assert_ne!(red_png, blue_png);
        assert_eq!(
            decoded.get_pixel(32, 32),
            &Rgb([30, 30, 200]),
            "파란 그림 자리에 빨간 그림이 나오면 안 된다"
        );
    }

    /// 같은 그림을 여러 번 해석해도 변환은 한 번만 한다 (#2520).
    ///
    /// 편집 한 번에 레이어 트리가 여러 벌 만들어져 같은 그림이 여러 번 들어온다.
    /// 색 사진은 결과가 `None` 이라 종전에는 **전체 디코드 결과를 매번 버렸다** —
    /// 2MB 사진 한 장에 키 입력당 수백 ms 가 들던 자리다.
    #[test]
    fn repeated_resolve_of_same_image_converts_once() {
        let jpeg = jpeg_from_pixels(24, 24, |x, y| [(x * 7) as u8, 40, (y * 9) as u8]);
        let image = ImageNode::new(1, Some(jpeg));

        let before = conversions_run();
        for _ in 0..3 {
            assert!(resolve_image_payload(&image).is_none());
        }
        assert_eq!(
            conversions_run() - before,
            1,
            "같은 그림은 한 번만 변환해야 한다"
        );
    }

    fn canvas_decode(bytes: &[u8]) -> Option<image::RgbaImage> {
        Some(image::load_from_memory(bytes).unwrap().to_rgba8())
    }

    /// 실제 사진(1701x2552 색 JPEG)에서 회색 판정이 맡긴 픽셀은 캔버스가 디코드할 픽셀과
    /// 버퍼 전체가 같고, 한 번만 꺼낸다.
    #[test]
    fn grayscale_probe_hands_off_the_pixels_canvas_would_decode() {
        let photo = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/samples/images/tiger01.jpg"
        ))
        .expect("samples/images/tiger01.jpg");
        super::hand_off_decoded(&photo, ImageFormat::Jpeg, || {
            panic!("캔버스 그리기 밖에서는 사진을 RGBA로 확장하지 않는다")
        });
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&photo).is_none());
            let taken = take_decoded(&photo).expect("색 사진은 원본 JPEG 의 픽셀을 맡긴다");
            assert!(taken == canvas_decode(&photo).unwrap(), "픽셀이 다르다");
            assert_eq!(take_decoded(&photo), None, "꺼낸 픽셀은 남지 않는다");
        });

        let gray = jpeg_from_pixels(8, 8, |x, y| {
            let g = 60 + (x * 8 + y) as u8;
            [g, g, g]
        });
        with_decoded_handoff(|| {
            let png = grayscale_jpeg_bytes_to_png_bytes(&gray).expect("gray jpeg converts");
            assert_eq!(
                take_decoded(&png),
                canvas_decode(&png),
                "회색은 PNG 의 픽셀을 맡긴다"
            );
        });
    }

    /// Photoshop 휘도 평면 JPEG 은 R 을 세 채널에 펴서 PNG 로 쓴다. 맡긴 픽셀은 바꾼 뒤의
    /// 것이라 그 PNG 를 디코드한 픽셀과 같다.
    #[test]
    fn luma_plane_probe_hands_off_the_rewritten_pixels() {
        let plain = jpeg_from_pixels(16, 16, |x, y| [(96 + (x + y) / 8) as u8, 128, 128]);
        let mut photoshop = plain[..2].to_vec();
        let comment = b"Adobe Photoshop";
        photoshop.extend_from_slice(&[0xFF, 0xFE, 0, comment.len() as u8 + 2]);
        photoshop.extend_from_slice(comment);
        photoshop.extend_from_slice(&plain[2..]);

        with_decoded_handoff(|| {
            let png =
                grayscale_jpeg_bytes_to_png_bytes(&photoshop).expect("휘도 평면은 PNG 로 쓴다");
            let taken = take_decoded(&png).expect("PNG 의 픽셀을 맡긴다");
            assert!(
                taken.pixels().any(|px| px.0[1] != 128),
                "G 를 휘도로 바꾼 픽셀이다"
            );
            assert_eq!(Some(taken), canvas_decode(&png));
        });
    }

    /// 밝기를 바꾼 그림은 캔버스가 보정한 바이트를 그린다. 보정 디코드가 시작될 때 원본
    /// JPEG 의 맡긴 픽셀을 버리므로, 두 디코드 버퍼가 함께 살지 않고 남는 픽셀도 없다.
    #[test]
    fn adjusted_picture_leaves_no_handed_off_pixels() {
        let color = jpeg_from_pixels(16, 8, |x, y| [(x * 13) as u8, 90, (y * 29) as u8]);
        let mut image = ImageNode::new(1, Some(color.clone()));
        image.effect = ImageEffect::RealPic;
        image.brightness = 20;
        with_decoded_handoff(|| {
            let payload = resolve_image_payload(&image).expect("보정한 바이트");
            assert_ne!(payload.data, color);
            assert_eq!(take_decoded(&color), None);
        });
    }

    /// 맡긴 그림의 4분의 1 이하인 그림은 엔진이나 캔버스가 그 옆에서 디코드해도 맡긴 픽셀이
    /// 남는다. 그보다 큰 그림을 캔버스가 디코드하면 맡긴 픽셀을 먼저 버린다.
    #[test]
    fn small_decodes_keep_the_handed_off_pixels_and_large_ones_drop_them() {
        let photo =
            |seed: u8| jpeg_from_pixels(64, 64, move |x, y| [(x * 3) as u8, seed, (y * 3) as u8]);
        let icon =
            |seed: u8| jpeg_from_pixels(32, 32, move |x, y| [(y * 5) as u8, seed, (x * 5) as u8]);

        let kept = photo(90);
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&kept).is_none());
            assert!(grayscale_jpeg_bytes_to_png_bytes(&icon(40)).is_none());
            assert_eq!(take_decoded(&icon(41)), None);
            assert_eq!(
                take_decoded(&kept),
                canvas_decode(&kept),
                "작은 그림은 옆에서 풀었다"
            );
        });

        let dropped = photo(91);
        let wide = jpeg_from_pixels(64, 33, |x, y| [(x * 2) as u8, 70, (y * 6) as u8]);
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&dropped).is_none());
            assert_eq!(take_decoded(&wide), None);
            assert_eq!(take_decoded(&dropped), None, "큰 그림의 디코드가 버렸다");
        });

        // 헤더만 있는 거대 PNG도 다음 decode 전에 자리를 낸다. 2^31 × 2^31의
        // RGBA 예산은 u64 곱셈으로 wrap할 수 있으므로 큰 값이 작은 그림으로 보이면 안 된다.
        let huge_source = photo(92);
        let mut huge_header = vec![0; 33];
        huge_header[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
        huge_header[8..12].copy_from_slice(&13u32.to_be_bytes());
        huge_header[12..16].copy_from_slice(b"IHDR");
        huge_header[16..20].copy_from_slice(&(1u32 << 31).to_be_bytes());
        huge_header[20..24].copy_from_slice(&(1u32 << 31).to_be_bytes());
        huge_header[24] = 8;
        huge_header[25] = 6;
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&huge_source).is_none());
            assert_eq!(take_decoded(&huge_header), None);
            assert_eq!(
                take_decoded(&huge_source),
                None,
                "거대 헤더 전에 보관 픽셀을 버린다"
            );
        });
    }

    /// 다음 그림의 디코드가 시작되면 앞 그림의 맡긴 픽셀을 버린다. 캔버스 그리기가 끝나면
    /// 남은 픽셀도 버리고, 그리기 밖(SVG·JSON)의 판정은 맡기지 않는다.
    #[test]
    fn handed_off_pixels_never_outlive_the_next_decode_or_the_draw() {
        let first = jpeg_from_pixels(16, 8, |x, y| [(x * 13) as u8, 90, (y * 29) as u8]);
        let second = jpeg_from_pixels(16, 8, |x, y| [(y * 13) as u8, 40, (x * 29) as u8]);
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&first).is_none());
            assert!(grayscale_jpeg_bytes_to_png_bytes(&second).is_none());
            assert_eq!(take_decoded(&first), None, "다음 디코드가 버렸다");
        });

        let third = jpeg_from_pixels(16, 8, |x, y| [(x * 7) as u8, 200, (y * 3) as u8]);
        with_decoded_handoff(|| {
            assert!(grayscale_jpeg_bytes_to_png_bytes(&third).is_none());
        });
        with_decoded_handoff(|| assert_eq!(take_decoded(&third), None, "그리기 끝에 버렸다"));

        let svg_only = jpeg_from_pixels(16, 8, |x, y| [(x * 5) as u8, 10, (y * 9) as u8]);
        assert!(grayscale_jpeg_bytes_to_png_bytes(&svg_only).is_none());
        with_decoded_handoff(|| {
            assert_eq!(take_decoded(&svg_only), None, "그리기 밖은 맡기지 않는다")
        });
    }

    /// 같은 바이트라도 변환 종류가 다르면 결과가 다르므로 따로 센다.
    #[test]
    fn same_bytes_under_different_conversions_do_not_share_an_entry() {
        let jpeg = jpeg_from_pixels(12, 12, |x, y| {
            let g = 200 + ((x + y) % 8) as u8;
            [g, g, g]
        });

        let before = conversions_run();
        let _ = grayscale_jpeg_bytes_to_png_bytes(&jpeg);
        let _ = watermark_jpeg_bytes_to_hancom_baked_png_bytes(&jpeg);
        assert_eq!(
            conversions_run() - before,
            2,
            "변환 종류가 다르면 메모 항목도 달라야 한다"
        );
    }

    /// 메모는 상한 안에서만 자란다 — 오래된 것부터 밀려난다.
    #[test]
    fn memo_stays_within_its_byte_budget() {
        let mut memo = ConversionMemo::default();
        let chunk = MAX_MEMO_BYTES / 4 + 1;
        for key in 0..8u64 {
            memo.insert(key, Some(vec![0u8; chunk]));
        }

        assert!(memo.bytes <= MAX_MEMO_BYTES);
        assert!(memo.get(0).is_none(), "가장 오래된 항목은 밀려나 있다");
        assert!(memo.get(7).is_some(), "가장 최근 항목은 남아 있다");
    }

    /// 결과가 `None` 인 항목은 바이트를 차지하지 않으므로 항목 수로 묶는다.
    #[test]
    fn memo_bounds_entry_count_even_when_results_are_empty() {
        let mut memo = ConversionMemo::default();
        for key in 0..(MAX_MEMO_ENTRIES as u64 * 2) {
            memo.insert(key, None);
        }

        assert_eq!(memo.bytes, 0);
        assert!(memo.entries.len() <= MAX_MEMO_ENTRIES);
        assert!(memo.get(0).is_none(), "가장 오래된 항목은 밀려나 있다");
    }

    /// 변환에 성공하는 최소 PCX v2.8 (버전바이트 0x03, 1bpp 모노크롬 8×1).
    ///
    /// 10k 스윕에서 걸린 실문서의 헤더 선두(`0A 03 01 01`)와 같은 배치다. 128B 헤더 뒤에
    /// RLE 행 데이터가 온다 — bytes_per_line=2 이므로 한 행은 데이터 1B + 패딩 1B.
    fn minimal_pcx_v28() -> Vec<u8> {
        let mut out = vec![0u8; 128];
        out[0] = 0x0A; // Identifier
        out[1] = 0x03; // Version 2.8 without palette
        out[2] = 0x01; // RLE encoding
        out[3] = 0x01; // bits per pixel
        out[8..10].copy_from_slice(&7u16.to_le_bytes()); // xmax → width 8
        out[12..14].copy_from_slice(&300u16.to_le_bytes()); // hdpi
        out[14..16].copy_from_slice(&300u16.to_le_bytes()); // vdpi
        out[65] = 1; // color planes
        out[66..68].copy_from_slice(&2u16.to_le_bytes()); // bytes per line (짝수 패딩)
        out[68..70].copy_from_slice(&1u16.to_le_bytes()); // palette info
        out.extend_from_slice(&[0xAA, 0x00]); // RLE 리터럴: 행 데이터 + 패딩
        out
    }

    /// PCX v2.8 도 v5 와 같은 계약이다 — 판별돼 PNG 로 변환돼 나가야 한다 (#4065).
    ///
    /// 판별기가 v5(`0A 05`)만 인식하면 v2.8 은 octet-stream 으로 새어
    /// `pcx_bytes_to_png_bytes` 분기에 걸리지 못하고, 소비자가 디코드할 수 없는
    /// 원본 바이트가 그대로 나간다 (10k 스윕 실문서 1건).
    #[test]
    fn pcx_v28_is_detected_and_emitted_as_png() {
        let pcx = minimal_pcx_v28();
        assert_eq!(
            super::detect_image_mime_type(&pcx),
            "image/x-pcx",
            "합성 바이트가 PCX 로 판별되지 않으면 이 테스트는 아무것도 검증하지 않는다"
        );

        let (mime, bytes) = emitted_image_bytes(&pcx, false);
        assert_eq!(mime, "image/png", "PCX 는 PNG 로 변환돼 나가야 한다");
        assert!(
            bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            "mime 만 바꾸고 바이트가 원본 PCX 면 소비자는 여전히 못 그린다"
        );

        let resolved = resolve_image_payload(&ImageNode::new(9, Some(pcx)))
            .expect("v2.8 도 resolve 경로에서 변환돼야 한다");
        assert_eq!(resolved.mime, "image/png");
        assert_eq!(resolved.kind, ResolvedImageKind::FormatConverted);
    }

    /// image 크레이트가 거부하는 8-bit 팔레트 TIFF (photometric=3) — 10k 스윕
    /// 실문서 스캔본(비압축·8bps)과 같은 배치의 합성 바이트 (#4064).
    fn minimal_palette_tiff() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&[0x49, 0x49, 0x2A, 0x00]); // II*\0 (LE)
        out.extend_from_slice(&8u32.to_le_bytes()); // IFD offset
        let entry = |out: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: u32| {
            out.extend_from_slice(&tag.to_le_bytes());
            out.extend_from_slice(&typ.to_le_bytes());
            out.extend_from_slice(&count.to_le_bytes());
            out.extend_from_slice(&value.to_le_bytes());
        };
        // IFD: 8 entries × 12B + count(2) + next(4) = 102B → 데이터는 110부터.
        let strip_off = 110u32;
        let color_map_off = strip_off + 4; // 2×2 인덱스 4B 뒤
        out.extend_from_slice(&8u16.to_le_bytes());
        entry(&mut out, 256, 3, 1, 2); // ImageWidth = 2
        entry(&mut out, 257, 3, 1, 2); // ImageLength = 2
        entry(&mut out, 258, 3, 1, 8); // BitsPerSample = 8
        entry(&mut out, 259, 3, 1, 1); // Compression = none
        entry(&mut out, 262, 3, 1, 3); // Photometric = palette
        entry(&mut out, 273, 4, 1, strip_off); // StripOffsets
        entry(&mut out, 279, 4, 1, 4); // StripByteCounts
        entry(&mut out, 320, 3, 3 * 256, color_map_off); // ColorMap
        out.extend_from_slice(&0u32.to_le_bytes()); // next IFD 없음
        assert_eq!(out.len(), strip_off as usize);
        out.extend_from_slice(&[0, 1, 1, 0]); // 인덱스 2×2
                                              // ColorMap: R[256]·G[256]·B[256], 16-bit. 색 0=빨강, 1=파랑.
        let mut plane = |c0: u16, c1: u16| {
            let mut v = vec![0u16; 256];
            v[0] = c0;
            v[1] = c1;
            for e in v {
                out.extend_from_slice(&e.to_le_bytes());
            }
        };
        plane(0xFF00, 0x0000); // R
        plane(0x0000, 0x0000); // G
        out.extend_from_slice(
            &{
                let mut v = vec![0u16; 256];
                v[1] = 0xFF00;
                v.iter().flat_map(|e| e.to_le_bytes()).collect::<Vec<_>>()
            }[..],
        ); // B
        out
    }

    /// 팔레트 TIFF 도 PNG 로 변환돼 나가야 한다 (#4064). image 크레이트 tiff
    /// 디코더가 photometric=RGBPalette 를 지원하지 않아 실문서 스캔본 6op 가
    /// 원본 TIFF 그대로 새던 부류를 폴백 디코더로 고정한다.
    #[test]
    fn palette_tiff_is_emitted_as_png_via_fallback_decoder() {
        let tiff = minimal_palette_tiff();
        assert_eq!(super::detect_image_mime_type(&tiff), "image/tiff");
        // 전제 고정: image 크레이트가 이 형태를 못 읽어야 폴백이 검증된다.
        assert!(
            super::decode_image_with_format_limited(&tiff, image::ImageFormat::Tiff).is_none(),
            "image 크레이트가 팔레트 TIFF 를 읽게 되면 이 폴백은 접어도 된다"
        );

        let (mime, bytes) = emitted_image_bytes(&tiff, false);
        assert_eq!(mime, "image/png");
        let png = image::load_from_memory(&bytes)
            .expect("PNG 디코드")
            .to_rgba8();
        assert_eq!((png.width(), png.height()), (2, 2));
        assert_eq!(
            png.get_pixel(0, 0).0,
            [255, 0, 0, 255],
            "색 0 = 팔레트 빨강"
        );
        assert_eq!(
            png.get_pixel(1, 0).0,
            [0, 0, 255, 255],
            "색 1 = 팔레트 파랑"
        );
    }

    /// CanvasKit 한도(8192px·32Mpix)를 넘는 BMP 는 거부 대신 한도 안으로
    /// 다운스케일해 PNG 로 낸다 (#4064). SVG `<image>` 는 data URI BMP 를 표준
    /// 지원하지 않아 거부하면 빈 그림이 된다 — A4 전면 스캔 실문서 4건.
    #[test]
    fn oversized_bmp_is_downscaled_to_png_instead_of_rejected() {
        use image::{DynamicImage, ImageFormat, RgbImage};
        let wide = RgbImage::from_fn(8400, 2, |x, _| image::Rgb([(x % 251) as u8, 90, 200]));
        let mut bmp = Vec::new();
        DynamicImage::ImageRgb8(wide)
            .write_to(&mut Cursor::new(&mut bmp), ImageFormat::Bmp)
            .expect("encode bmp");

        let png = bmp_bytes_to_png_bytes(&bmp).expect("한도 초과 BMP 는 다운스케일로 살린다");
        let decoded = image::load_from_memory(&png).expect("PNG 디코드");
        assert!(
            decoded.width() <= CANVASKIT_MAX_IMAGE_DIMENSION,
            "다운스케일 결과가 한도 안이어야 한다 (실측 {})",
            decoded.width()
        );
        assert!(decoded.width() > 0 && decoded.height() > 0);
    }

    /// DOS EPS 바이너리는 내장 TIFF/WMF 프리뷰로 변환돼 나가야 한다 (#4062).
    /// 텍스트 PostScript 는 변환기가 없어 여전히 원본 그대로다 — 그 경계도
    /// 함께 고정한다.
    #[test]
    fn dos_eps_with_tiff_preview_is_emitted_as_png() {
        use image::{DynamicImage, ImageFormat, RgbImage};
        let mut tiff = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::from_pixel(2, 2, image::Rgb([10, 200, 30])))
            .write_to(&mut Cursor::new(&mut tiff), ImageFormat::Tiff)
            .expect("encode tiff");

        let mut eps = Vec::new();
        eps.extend_from_slice(&[0xC5, 0xD0, 0xD3, 0xC6]); // preamble
        let header_len = 30u32;
        eps.extend_from_slice(&header_len.to_le_bytes()); // PS offset (더미)
        eps.extend_from_slice(&0u32.to_le_bytes()); // PS length
        eps.extend_from_slice(&0u32.to_le_bytes()); // WMF offset
        eps.extend_from_slice(&0u32.to_le_bytes()); // WMF length
        eps.extend_from_slice(&header_len.to_le_bytes()); // TIFF offset
        eps.extend_from_slice(&(tiff.len() as u32).to_le_bytes()); // TIFF length
        eps.extend_from_slice(&[0, 0]); // checksum 자리
        assert_eq!(eps.len(), header_len as usize);
        eps.extend_from_slice(&tiff);

        assert_eq!(
            super::detect_image_mime_type(&eps),
            "application/postscript"
        );
        let (mime, bytes) = emitted_image_bytes(&eps, false);
        assert_eq!(mime, "image/png", "TIFF 프리뷰가 PNG 로 나가야 한다");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let text_ps = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 10 10\n".to_vec();
        assert_eq!(
            super::detect_image_mime_type(&text_ps),
            "application/postscript"
        );
        let (mime, bytes) = emitted_image_bytes(&text_ps, false);
        assert_eq!(mime, "application/postscript", "텍스트 PS 는 변환기가 없다");
        assert_eq!(bytes.as_ref(), text_ps.as_slice());
    }
}

#[cfg(test)]
mod emitted_bytes_key_agreement_tests {
    //! Task #3315: 신원 키의 variant 가 JSON 경로와 **같은 바이트**를 가리키는지 고정한다.
    //!
    //! `getPageLayerTree` 가 base64 를 생략하면 소비자는 `getSourceImageBytes(key)` 로 바이트를
    //! 받는다. 두 경로는 `emitted_image_bytes` 를 함께 쓰므로 변환 사슬 자체는 갈라질 수 없지만,
    //! **넘기는 술어가 다르다** —
    //!
    //! - JSON 경로: `is_watermark_image(image)` (ImageNode 를 직접 본다)
    //! - 키 조회 경로: `parse_source_image_key(key)` 로 되읽은 variant
    //!
    //! 그 둘이 어긋나면 워터마크 그림에 원본 JPEG 을 돌려주고도 성공한 것처럼 보인다. 여기서
    //! 고정하는 것은 "키만으로 같은 바이트를 재현할 수 있다"는 계약이고, 이 테스트가 만드는
    //! 변환 분기(BMP·TIFF·회색 JPEG·워터마크 JPEG·변환 실패 되돌림)마다 확인한다.

    use super::{
        detect_image_mime_type, emitted_image_bytes, emitted_image_mime, is_watermark_image,
        resolve_image_payload,
    };
    use crate::model::image::ImageEffect;
    use crate::paint::{parse_source_image_key, source_image_key};
    use crate::renderer::render_tree::ImageNode;
    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    const EPOCH: u32 = 5;

    fn encoded(
        width: u32,
        height: u32,
        format: ImageFormat,
        pixel: impl Fn(u32, u32) -> [u8; 3],
    ) -> Vec<u8> {
        let mut img = RgbImage::new(width, height);
        for y in 0..height {
            for x in 0..width {
                img.put_pixel(x, y, Rgb(pixel(x, y)));
            }
        }
        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), format)
            .expect("encode");
        out
    }

    fn gray_jpeg() -> Vec<u8> {
        encoded(8, 8, ImageFormat::Jpeg, |x, y| {
            let g = 150 + ((x + y) % 32) as u8;
            [g, g, g]
        })
    }

    fn color_jpeg() -> Vec<u8> {
        encoded(8, 8, ImageFormat::Jpeg, |x, y| {
            if (x + y) % 2 == 0 {
                [220, 64, 64]
            } else {
                [64, 120, 220]
            }
        })
    }

    /// 워터마크 bake 가 **실제로 성공하는** JPEG.
    ///
    /// `watermark_jpeg_bytes_to_hancom_baked_png_bytes` 는 테두리의 85% 이상과 전체의 20% 이상이
    /// 흰색에 가까워야 bake 한다. 단색·격자 같은 합성 이미지는 그 조건을 못 맞춰 `None` 이
    /// 되고, 그러면 `wmpng` 와 `src` 두 분기가 같은 되돌림 결과로 수렴해 **variant 가 갈렸는지
    /// 확인할 수 없다**. 그래서 흰 바탕에 작은 어두운 얼룩을 둔 모양으로 만든다.
    fn watermark_shaped_jpeg() -> Vec<u8> {
        encoded(48, 48, ImageFormat::Jpeg, |x, y| {
            let center = (20..28).contains(&x) && (20..28).contains(&y);
            if center {
                [40, 40, 40]
            } else {
                [255, 255, 255]
            }
        })
    }

    /// 그림 하나에 대해 두 경로의 (mime, bytes) 가 같은지 확인한다.
    fn assert_paths_agree(label: &str, image: &ImageNode) {
        let data = image.data.as_deref().expect("바이트가 있어야 한다");

        // JSON 경로가 쓰는 술어.
        let (json_mime, json_bytes) = emitted_image_bytes(data, is_watermark_image(image));

        // 키 조회 경로 — 키를 문자열로 내보내고 되읽어 variant 만으로 재현한다.
        let key = source_image_key(EPOCH, image).expect("bin_data_id != 0 이면 키가 나온다");
        let (epoch, bin_data_id, variant) =
            parse_source_image_key(&key).expect("발급한 키는 되읽을 수 있어야 한다");
        assert_eq!(epoch, EPOCH, "{label}: 키의 세대가 어긋난다");
        assert_eq!(
            bin_data_id, image.bin_data_id,
            "{label}: 키의 id 가 어긋난다"
        );
        let (key_mime, key_bytes) = emitted_image_bytes(data, variant.bakes_watermark());

        assert_eq!(
            json_mime, key_mime,
            "{label}: mime 이 갈렸다 — 소비자가 Blob 타입을 잘못 정한다 (key={key})"
        );
        assert_eq!(
            json_bytes.as_ref(),
            key_bytes.as_ref(),
            "{label}: 바이트가 갈렸다 — 키로 받은 그림이 인라인 base64 와 다르다 (key={key})"
        );
    }

    fn watermarked(mut image: ImageNode) -> ImageNode {
        // 일반 색조와 구분되는 두 비영 값의 워터마크 대조군.
        image.effect = ImageEffect::GrayScale;
        image.brightness = 20;
        image.contrast = -50;
        image
    }

    #[test]
    fn issue_3315_key_variant_reproduces_json_bytes_for_covered_conversion_branches() {
        let png = encoded(4, 4, ImageFormat::Png, |_, _| [10, 20, 30]);
        let bmp = encoded(16, 16, ImageFormat::Bmp, |x, _| [x as u8 * 4, 90, 200]);
        let tiff = encoded(4, 4, ImageFormat::Tiff, |x, y| {
            [32 + x as u8, 96 + y as u8, 160]
        });

        let cases: Vec<(&str, ImageNode)> = vec![
            // 변환 없음 — 원본 mime 그대로.
            ("PNG", ImageNode::new(1, Some(png.clone()))),
            // 브라우저가 못 읽는 포맷 → PNG 변환.
            ("BMP", ImageNode::new(2, Some(bmp))),
            ("TIFF", ImageNode::new(3, Some(tiff))),
            // 회색 JPEG → PNG 정규화.
            ("회색 JPEG", ImageNode::new(4, Some(gray_jpeg()))),
            // 색 JPEG → 변환 없음(정규화 대상이 아니다).
            ("색 JPEG", ImageNode::new(5, Some(color_jpeg()))),
            // 워터마크 bake — variant 가 `wmpng` 로 갈리는 유일한 축. bake 가 실제로 성공하는
            // 모양이어야 두 분기의 결과가 달라지고, 그래야 갈라짐을 잡을 수 있다.
            (
                "워터마크 JPEG(bake 성공)",
                watermarked(ImageNode::new(6, Some(watermark_shaped_jpeg()))),
            ),
            // bake 술어는 참인데 bake 가 실패하는 모양 — 두 분기가 같은 되돌림으로 수렴한다.
            (
                "워터마크 술어 + bake 실패",
                watermarked(ImageNode::new(7, Some(gray_jpeg()))),
            ),
            // JPEG 이 아니면 효과가 붙어도 bake 대상이 아니다 — variant 는 `src` 로 남아야 한다.
            ("효과 붙은 PNG", watermarked(ImageNode::new(8, Some(png)))),
        ];

        for (label, image) in &cases {
            assert_paths_agree(label, image);
        }
    }

    /// WMF 는 SVG 로 나가야 한다 — 원본 WMF 를 그대로 내보내면 브라우저가 못 그린다.
    ///
    /// `svg.rs`·`web_canvas.rs` 는 각자 내보내기 직전에 `convert_wmf_to_svg` 를 부르므로
    /// export-svg 와 canvas 백엔드는 멀쩡했다. 그런데 DOM `<img>` 경로(`getSourceImageBytes`
    /// 로 바이트를 받아 `Blob` 을 만드는 studio, layer tree 의 인라인 base64)는 이 함수를
    /// 지나는데 여기에 WMF 분기가 없어서, 표 안 차트 같은 WMF 그림이 `image/x-wmf` Blob 으로
    /// 나가 `naturalWidth === 0` 인 깨진 그림이 됐다(관세청 월간 수출입 현황 1쪽).
    ///
    /// 변환기 자체는 멀쩡했으므로, 이 테스트가 고정하는 것은 **변환이 이 경로에도 걸려 있는가**다.
    #[test]
    fn wmf_is_emitted_as_svg_not_raw_wmf() {
        let wmf = minimal_wmf();
        assert_eq!(
            detect_image_mime_type(&wmf),
            "image/x-wmf",
            "합성 바이트가 WMF 로 판별되지 않으면 이 테스트는 아무것도 검증하지 않는다"
        );

        let (mime, bytes) = emitted_image_bytes(&wmf, false);
        // Subsequent consumers include page font discovery and Canvas2D replay.
        let first_conversion = super::CONVERSIONS_RUN.get();
        assert_eq!(
            super::convert_wmf_to_svg(&wmf).as_deref(),
            Some(bytes.as_ref())
        );
        assert_eq!(super::CONVERSIONS_RUN.get(), first_conversion);
        assert_eq!(
            mime, "image/svg+xml",
            "WMF 는 SVG 로 변환돼 나가야 한다 — 브라우저는 WMF 를 디코드하지 못한다"
        );
        assert!(
            crate::renderer::svg_fragment::is_svg_prefix(&bytes),
            "mime 만 바꾸고 바이트가 원본 WMF 면 소비자는 여전히 못 그린다"
        );

        // 바이트를 안 받는 소비자(좁은 질의의 mime 필드)도 같은 답을 내야 한다.
        let image = ImageNode::new(9, Some(wmf.clone()));
        let resolved = resolve_image_payload(&image);
        assert_eq!(
            emitted_image_mime(&wmf, resolved.as_ref(), false),
            "image/svg+xml",
            "mime 만 아는 경로가 갈리면 Blob 타입이 바이트와 어긋난다"
        );

        // 두 경로(JSON 인라인 · 키 조회)가 같은 바이트를 준다.
        assert_paths_agree("WMF", &image);
    }

    /// 변환에 성공하는 최소 WMF.
    ///
    /// `tests/wmf_poly_negative_point_count_no_panic.rs` 의 합성 방식과 같다 —
    /// `META_HEADER`(type=1, headersize=9 words) 뒤에 창 좌표를 세우는 레코드와 사각형
    /// 하나를 넣고 `META_EOF` 로 닫는다. 빈 메타파일이 아니라 **그릴 것이 있는** 모양이어야
    /// 변환 결과가 실제 SVG 도형을 담는다.
    fn minimal_wmf() -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        let push_u16 = |v: u16, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());
        let push_i16 = |v: i16, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());
        let push_u32 = |v: u32, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());

        // ── META_HEADER ──
        push_u16(1, &mut out); // Type: memory metafile
        push_u16(9, &mut out); // HeaderSize: 9 words
        push_u16(0x0300, &mut out); // Version 3.0
        push_u32(0, &mut out); // SizeLow
        push_u32(0, &mut out); // SizeHigh 자리
        push_u16(0, &mut out); // NumberOfObjects
        push_u32(0, &mut out); // MaxRecord
        push_u16(0, &mut out); // NumberOfMembers

        // ── META_SETWINDOWEXT (0x020C): size 5 words ──
        push_u32(5, &mut out);
        push_u16(0x020C, &mut out);
        push_i16(100, &mut out); // Height
        push_i16(100, &mut out); // Width

        // ── META_RECTANGLE (0x041B): size 7 words, (bottom, right, top, left) ──
        push_u32(7, &mut out);
        push_u16(0x041B, &mut out);
        push_i16(80, &mut out);
        push_i16(80, &mut out);
        push_i16(20, &mut out);
        push_i16(20, &mut out);

        // ── META_EOF ──
        push_u32(3, &mut out);
        push_u16(0x0000, &mut out);

        out
    }

    /// EMF 도 WMF 와 같은 계약이다 — SVG 로 변환돼 나가야 한다.
    ///
    /// 저장소에 `emf` 변환기가 있었지만 OLE 프리뷰 경로에서만 쓰였고, 판별기에 EMF
    /// 매직이 없어 직접 삽입 EMF 그림은 `application/octet-stream` 으로 새어 나갔다
    /// (10k 스윕에서 16문서·109op 확인). 이 테스트는 ① 판별이 `image/x-emf` 인지
    /// 먼저 못박고 ② 변환이 이 경로에 걸려 있는지 ③ mime 만 아는 소비자와 바이트를
    /// 받는 소비자가 같은 답을 내는지 확인한다.
    #[test]
    fn emf_is_emitted_as_svg_not_raw_emf() {
        let emf = minimal_emf();
        assert_eq!(
            detect_image_mime_type(&emf),
            "image/x-emf",
            "합성 바이트가 EMF 로 판별되지 않으면 이 테스트는 아무것도 검증하지 않는다"
        );

        let (mime, bytes) = emitted_image_bytes(&emf, false);
        assert_eq!(
            mime, "image/svg+xml",
            "EMF 는 SVG 로 변환돼 나가야 한다 — 브라우저는 EMF 를 디코드하지 못한다"
        );
        assert!(
            crate::renderer::svg_fragment::is_svg_prefix(&bytes),
            "mime 만 바꾸고 바이트가 원본 EMF 면 소비자는 여전히 못 그린다"
        );

        let image = ImageNode::new(11, Some(emf.clone()));
        let resolved = resolve_image_payload(&image);
        assert_eq!(
            emitted_image_mime(&emf, resolved.as_ref(), false),
            "image/svg+xml",
            "mime 만 아는 경로가 갈리면 Blob 타입이 바이트와 어긋난다"
        );

        assert_paths_agree("EMF", &image);
    }

    /// 변환에 성공하는 최소 EMF.
    ///
    /// `src/emf/tests.rs` 의 `fixture_minimal_header_eof` 와 같은 헤더 배치다 —
    /// EMR_HEADER(88B, frame 100×50 ×0.01mm) 뒤에 EMR_RECTANGLE 하나를 넣고
    /// EMR_EOF 로 닫는다. **그릴 것이 있는** 모양이어야 변환 결과가 실제 SVG
    /// 도형을 담는다.
    fn minimal_emf() -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        let push_u16 = |v: u16, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());
        let push_u32 = |v: u32, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());
        let push_i32 = |v: i32, buf: &mut Vec<u8>| buf.extend_from_slice(&v.to_le_bytes());

        // ── EMR_HEADER (88B) ──
        push_u32(1, &mut out); // Type=1
        push_u32(88, &mut out); // Size=88
        for v in [0, 0, 1000, 500] {
            push_i32(v, &mut out); // Bounds RECTL (장치 좌표)
        }
        for v in [0, 0, 10000, 5000] {
            push_i32(v, &mut out); // Frame RECTL (0.01mm)
        }
        push_u32(0x464D_4520, &mut out); // Signature " EMF"
        push_u32(0x0001_0000, &mut out); // Version
        push_u32(88 + 24 + 20, &mut out); // Bytes: header + rectangle + eof
        push_u32(3, &mut out); // Records
        push_u16(1, &mut out); // Handles
        push_u16(0, &mut out); // Reserved
        push_u32(0, &mut out); // nDescription
        push_u32(0, &mut out); // offDescription
        push_u32(0, &mut out); // nPalEntries
        push_i32(1920, &mut out); // Device SIZEL
        push_i32(1080, &mut out);
        push_i32(508, &mut out); // Millimeters SIZEL
        push_i32(286, &mut out);
        assert_eq!(out.len(), 88);

        // ── EMR_RECTANGLE (0x2B): RectL 16B ──
        push_u32(0x2B, &mut out);
        push_u32(24, &mut out);
        for v in [10, 20, 110, 120] {
            push_i32(v, &mut out);
        }

        // ── EMR_EOF (0x0E): 20B ──
        push_u32(0x0E, &mut out);
        push_u32(20, &mut out);
        push_u32(0, &mut out); // nPalEntries
        push_u32(0, &mut out); // offPalEntries
        push_u32(20, &mut out); // SizeLast

        out
    }

    /// bake 가 성공하는 모양에서 두 variant 의 바이트가 **실제로 다름**을 먼저 못박는다.
    ///
    /// 이 단언이 없으면 위 등가성 테스트가 "두 경로가 같다"를 확인하는 게 아니라 "두 분기가
    /// 애초에 구분되지 않는다"를 확인하는 것일 수 있다.
    #[test]
    fn issue_3315_watermark_variant_actually_changes_the_bytes() {
        let jpeg = watermark_shaped_jpeg();
        let (baked_mime, baked) = emitted_image_bytes(&jpeg, true);
        let (plain_mime, plain) = emitted_image_bytes(&jpeg, false);

        assert_eq!(baked_mime, "image/png", "bake 결과는 PNG 다");
        assert_ne!(
            baked.as_ref(),
            plain.as_ref(),
            "이 모양에서 bake 가 돌지 않으면 variant 갈라짐을 검증할 수 없다"
        );
        // mime 은 갈리지 않는다 — 흰 바탕 그림은 비-워터마크 경로에서도 회색 JPEG 으로 판정돼
        // PNG 로 정규화된다. 즉 이 축의 차이는 **바이트에만** 나타나므로, mime 만 비교하는
        // 검증은 워터마크 갈라짐을 놓친다.
        assert_eq!(plain_mime, "image/png");
    }

    #[test]
    fn issue_3315_variant_marks_watermark_bake_only_for_jpeg() {
        let png = encoded(4, 4, ImageFormat::Png, |_, _| [1, 2, 3]);
        let jpeg = color_jpeg();

        // JPEG + 효과 → wmpng
        let key = source_image_key(EPOCH, &watermarked(ImageNode::new(1, Some(jpeg.clone()))))
            .expect("키");
        assert!(
            key.ends_with(":wmpng"),
            "JPEG 워터마크는 wmpng 여야 한다: {key}"
        );

        // JPEG + 효과 없음 → src
        let key = source_image_key(EPOCH, &ImageNode::new(1, Some(jpeg))).expect("키");
        assert!(
            key.ends_with(":src"),
            "효과 없는 JPEG 은 src 여야 한다: {key}"
        );

        // PNG + 효과 → src (bake 는 JPEG 경로에만 있다)
        let key = source_image_key(EPOCH, &watermarked(ImageNode::new(1, Some(png)))).expect("키");
        assert!(
            key.ends_with(":src"),
            "PNG 은 효과가 붙어도 bake 하지 않으므로 src 여야 한다: {key}"
        );
    }

    /// 변환이 **실패**하면 두 경로가 함께 원본으로 되돌아가야 한다.
    ///
    /// 되돌림이 한쪽에만 있으면 키로 받은 바이트가 인라인과 달라진다. 헤더만 그럴듯한 손상
    /// BMP 로 그 경로를 태운다 — `resolve_image_payload` 는 `None` 을 주고, 두 경로 모두
    /// `emitted_image_bytes` 안에서 같은 되돌림을 밟는다.
    #[test]
    fn issue_3315_failed_conversion_falls_back_identically_on_both_paths() {
        let mut broken_bmp = vec![0u8; 64];
        broken_bmp[..2].copy_from_slice(b"BM");
        let image = ImageNode::new(9, Some(broken_bmp.clone()));

        let (mime, bytes) = emitted_image_bytes(&broken_bmp, is_watermark_image(&image));
        assert_eq!(mime, "image/bmp", "변환 실패 시 감지한 원본 mime 을 쓴다");
        assert_eq!(
            bytes.as_ref(),
            &broken_bmp[..],
            "변환 실패 시 원본 바이트를 쓴다"
        );

        assert_paths_agree("손상 BMP", &image);
    }

    /// 신원 키를 낼 수 없는 그림은 키 조회로 되찾을 수 없다 — 그래서 생략 대상이 아니다.
    #[test]
    fn issue_3315_synthetic_images_have_no_key() {
        let png = encoded(2, 2, ImageFormat::Png, |_, _| [0, 0, 0]);
        // bin_data_id == 0 — 문서 BinData 에 대응하지 않는 합성 그림.
        assert!(source_image_key(EPOCH, &ImageNode::new(0, Some(png))).is_none());
        // 바이트를 내보내지 않는 op 도 키가 없다.
        assert!(source_image_key(EPOCH, &ImageNode::new(1, None)).is_none());
    }
}
