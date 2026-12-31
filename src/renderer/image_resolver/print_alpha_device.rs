//! Print 장치의 색 표본과 알파 마스크를 공통 격자로 전달한다.

use std::io::Cursor;

use super::{memoized, print_alpha_core::bayer_rank, Conversion};
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::render_tree::{BoundingBox, ImageNode};

const MAX_DEVICE_PIXELS: u64 = 4_194_304;

/// 불투명 그림은 순번을 소비하지 않으며, 이진 투명 PNG도 순번에 포함된다.
pub(crate) fn print_transparent_png(image: &ImageNode) -> bool {
    let Some(data) = image.data.as_deref().filter(|data| {
        data.starts_with(b"\x89PNG\r\n\x1a\n") && !super::png_sampling::pdf_source(data)
    }) else {
        return false;
    };
    png_may_have_alpha(data)
        && memoized(Conversion::PrintTransparentPng, data, || {
            let rgba = super::decode_image_with_format_limited(data, image::ImageFormat::Png)?
                .into_rgba8();
            rgba.pixels().any(|pixel| pixel[3] != 255).then(Vec::new)
        })
        .is_some()
}

fn png_may_have_alpha(data: &[u8]) -> bool {
    if matches!(data.get(25), Some(4 | 6)) {
        return true;
    }
    let mut chunks = data.get(33..).unwrap_or_default();
    while let Some(header) = chunks.get(..8) {
        match &header[4..] {
            b"tRNS" => return true,
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        let len = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let Some(remaining) = len.checked_add(12).and_then(|n| chunks.get(n..)) else {
            break;
        };
        chunks = remaining;
    }
    false
}

/// 마스크는 600dpi 장치 기준이며, 색 표본 하나는 마스크 한 칸 또는 2×2칸을 덮는다.
#[derive(Clone, Copy, Hash)]
pub(crate) struct PrintAlphaDeviceGrid {
    size: (u32, u32),
    phase: (u32, u32),
    half_pitch: bool,
}

impl PrintAlphaDeviceGrid {
    pub(crate) fn new(
        frame: BoundingBox,
        device_unit: (f64, f64),
        image: &ImageNode,
    ) -> Option<(BoundingBox, Self)> {
        let (sx, sy) = device_unit;
        let [x, y, width, height] = [
            frame.x / sx,
            frame.y / sy,
            frame.width / sx,
            frame.height / sy,
        ]
        .map(f64::round);
        let limit = crate::renderer::image_header::CANVASKIT_MAX_IMAGE_DIMENSION;
        if ![x, y, width, height].into_iter().all(f64::is_finite)
            || !(1.0..=f64::from(limit)).contains(&width)
            || !(1.0..=f64::from(limit)).contains(&height)
            || width * height > 4.0 * MAX_DEVICE_PIXELS as f64
        {
            return None;
        }
        let mut size = (width as u32, height as u32);
        let mut phase = (x.rem_euclid(16.0) as u32, y.rem_euclid(16.0) as u32);
        let mut paint = frame;
        // 색인 PNG의 한 표본을 양 축에서 장치 두 칸으로 전송할 때
        // 색상 띠의 원점과 크기도 같은 정수 격자에서 계산한다.
        let source = image.data.as_deref()?;
        let header = super::canvaskit_encoded_image_header(source)?;
        if !header.is_within_decode_limits() {
            return None;
        }
        let step_two = |src: u32, dst: u32| {
            let (src, dst) = (u64::from(src), u64::from(dst));
            3 * src <= 2 * dst && 2 * dst < 5 * src
        };
        let half_pitch = !image.hancom2024_print_bitmap
            && source.get(25) == Some(&3)
            && step_two(header.width, size.0)
            && step_two(header.height, size.1);
        if half_pitch {
            size = (size.0.div_ceil(2), size.1 / 2);
            let x = (x / 2.0).floor() * 2.0;
            let y = (y / 2.0).ceil() * 2.0;
            paint = BoundingBox::new(
                x * sx,
                y * sy,
                2.0 * f64::from(size.0) * sx,
                2.0 * f64::from(size.1) * sy,
            );
            phase = (x.rem_euclid(16.0) as u32, y.rem_euclid(16.0) as u32);
        } else {
            let unit_step = |src: u32, dst: u32| {
                let (src, dst) = (u64::from(src), u64::from(dst));
                src < dst && 2 * dst < 3 * src && 6 * src <= 5 * dst
            };
            if !unit_step(header.width, size.0) || !unit_step(header.height, size.1) {
                return None;
            }
        }
        if size.1 == 0 || u64::from(size.0) * u64::from(size.1) > MAX_DEVICE_PIXELS {
            return None;
        }
        Some((
            paint,
            Self {
                size,
                phase,
                half_pitch,
            },
        ))
    }
}

impl PrintAlphaDeviceGrid {
    pub(crate) fn payload(
        mut self,
        image: &ImageNode,
        alpha_order: u8,
    ) -> Option<ResolvedImagePayload> {
        if !super::print_alpha_2024::eligible_picture(image)
            || image.content_inset.is_some()
            || image.source_rect.is_some()
        {
            return None;
        }
        let source = image.data.as_deref()?;
        self.phase.1 = (self.phase.1 + u32::from(alpha_order)) % 16;
        let data = memoized(Conversion::PrintAlphaDevice { grid: self }, source, || {
            let rgba = super::decode_image_with_format_limited(source, image::ImageFormat::Png)?
                .into_rgba8();
            if !rgba.pixels().any(|pixel| (1..255).contains(&pixel[3])) {
                return None;
            }
            let mut scaled = super::print_prefilter::resize_alpha(rgba, self.size)?;
            for (x, y, pixel) in scaled.enumerate_pixels_mut() {
                let alpha = pixel[3];
                if alpha == 0 || alpha == 255 {
                    continue;
                }
                pixel[3] = if self.half_pitch {
                    // 색 한 칸에 대응하는 600dpi 마스크 네 칸의 피복률을 보존한다.
                    // 짝수 좌표 한 점만 고르면 순번에 따라 Bayer 순위의 3/4이 빠진다.
                    let x = x * 2 + self.phase.0;
                    let y = y * 2 + self.phase.1;
                    let covered = u16::from(alpha > bayer_rank(x, y))
                        + u16::from(alpha > bayer_rank(x + 1, y))
                        + u16::from(alpha > bayer_rank(x, y + 1))
                        + u16::from(alpha > bayer_rank(x + 1, y + 1));
                    ((covered * 255 + 2) / 4) as u8
                } else if alpha > bayer_rank(x + self.phase.0, y + self.phase.1) {
                    255
                } else {
                    0
                };
            }
            if self.half_pitch {
                let (w, h) = self.size;
                let rows = crate::renderer::print_image_sampling::device_band_height(w, h);
                let quality = super::print_codec::requested_quality(f64::from(w) * 72.0 / 300.0, w);
                for pixels in scaled.as_mut().chunks_mut((rows * w * 4) as usize) {
                    let rgb = pixels
                        .chunks_exact(4)
                        .flat_map(|p| [p[0], p[1], p[2]])
                        .collect::<Vec<_>>();
                    if super::print_codec::palette_len_bytes(&rgb) < 32 {
                        continue;
                    }
                    let encoded = super::print_jpeg_encode::encode_rgb(
                        &rgb,
                        w,
                        (rgb.len() / 3) as u32 / w,
                        quality,
                        false,
                    )?;
                    let decoded = super::print_tone::decode_jpeg_fill_rgb(&encoded)?;
                    for (pixel, color) in pixels.chunks_exact_mut(4).zip(decoded.pixels()) {
                        pixel[..3].copy_from_slice(&color.0);
                    }
                }
            }
            let mut bytes = Cursor::new(Vec::new());
            scaled.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
            let mut bytes = bytes.into_inner();
            super::png_sampling::mark_print_alpha_device_bands(&mut bytes);
            Some(bytes)
        })?;
        Some(ResolvedImagePayload {
            data,
            mime: "image/png",
            kind: ResolvedImageKind::OutputDevice,
            suppress_effects: false,
        })
    }
}
