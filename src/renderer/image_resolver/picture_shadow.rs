//! The picture and its shadow share the cropped source coverage. The shadow
//! expands only the paint extent, so it does not move text or resize the image.

use std::io::Cursor;

use super::{decode_image_with_format_limited, image_crop_reference, memoized, Conversion};
use crate::paint::{PaintOp, ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::render_tree::{BoundingBox, ImageNode};

pub(crate) fn prepare_picture_shadow(
    image: &ImageNode,
    frame: BoundingBox,
    dpi: f64,
) -> Option<PaintOp> {
    let shadow = image.outer_shadow?;
    if image.transform.has_transform()
        || image.content_inset.is_some()
        || image.source_rect.is_some()
        || image.fill_mode.is_some()
        || !dpi.is_finite()
        || dpi <= 0.0
        || ![frame.x, frame.y, frame.width, frame.height]
            .into_iter()
            .all(f64::is_finite)
        || frame.width <= 0.0
        || frame.height <= 0.0
    {
        return None;
    }

    let source = image.data.as_deref()?;
    let format = image::guess_format(source).ok()?;
    let header =
        super::canvaskit_encoded_image_header(source).filter(|h| h.is_within_decode_limits())?;
    let source_size = (f64::from(header.width), f64::from(header.height));
    let crop = match image.crop {
        Some(crop) => crate::renderer::svg::compute_image_crop_src(
            crop,
            image_crop_reference(image),
            source_size.0,
            source_size.1,
        ),
        None => (0.0, 0.0, source_size.0, source_size.1),
    };
    if ![crop.0, crop.1, crop.2, crop.3]
        .into_iter()
        .all(f64::is_finite)
        || crop.0 < 0.0
        || crop.1 < 0.0
        || crop.2 <= 0.0
        || crop.3 <= 0.0
        || crop.0 + crop.2 > source_size.0
        || crop.1 + crop.3 > source_size.1
    {
        return None;
    }

    // Work in a DPI-independent coverage surface. The 400 HU radius in
    // independent HWP Print output has a roughly 2.7 px Gaussian sigma at 96 dpi.
    let base_radius = shadow.radius_hu / 75.0;
    let sample_scale = (255.0 / base_radius).min(1.0);
    let work_dpi = 96.0 * sample_scale;
    let radius = base_radius * sample_scale;
    let ring = (shadow.border_outset_hu / 75.0 * sample_scale).round() as u32;
    let blur_pad = radius.ceil() as u32;
    let pad = blur_pad.checked_add(ring)?;
    let width = (frame.width * work_dpi / dpi).round().max(1.0) as u32;
    let height = (frame.height * work_dpi / dpi).round().max(1.0) as u32;
    let padded = [width.checked_add(2 * pad)?, height.checked_add(2 * pad)?];
    if padded
        .iter()
        .any(|v| *v > super::CANVASKIT_MAX_IMAGE_DIMENSION)
        || u64::from(padded[0]) * u64::from(padded[1]) > super::CANVASKIT_MAX_IMAGE_PIXELS
    {
        return None;
    }
    let opacity = shadow.opacity * image.opacity;
    if !opacity.is_finite() || opacity <= 0.0 || opacity > 1.0 {
        return None;
    }
    // 안쪽 그림자는 그림과 같은 모양의 빛이 그림자 방향의 반대로 밀려나 비우는 자리다.
    // 한글 2020 Print: 방향 90°·거리 600·반경 600 이면 아래 변에서 8px 안쪽이 절반 농도다.
    let inside = shadow.inside.then(|| {
        let shift = |hu: f64| (hu / 75.0 * sample_scale).round() as i32;
        [shift(shadow.offset_hu.0), shift(shadow.offset_hu.1)]
    });
    let key = Conversion::PictureShadow {
        inside,
        radius: radius.to_bits(),
        dimensions: [width, height, pad, ring],
        crop: [crop.0, crop.1, crop.2, crop.3].map(f64::to_bits),
        rgb: shadow.rgb,
        opacity: opacity.to_bits(),
    };
    let bytes = memoized(key, source, || {
        let source = decode_image_with_format_limited(source, format)?.to_rgba8();
        let window = super::picture_soft_edge::sample_window(&source, crop, width, height);
        let mut coverage = image::GrayImage::new(padded[0], padded[1]);
        for (x, y, rgba) in window.enumerate_pixels() {
            coverage.put_pixel(x + pad, y + pad, image::Luma([rgba[3]]));
        }
        // 틀 밖으로 자란 외곽선도 그림과 한 덩어리로 그림자를 드리운다.
        if ring > 0 {
            let inside = |v: u32, size: u32| (pad..pad + size).contains(&v);
            for y in blur_pad..padded[1] - blur_pad {
                for x in blur_pad..padded[0] - blur_pad {
                    if !inside(x, width) || !inside(y, height) {
                        coverage.put_pixel(x, y, image::Luma([255]));
                    }
                }
            }
        }
        let alpha = if radius > 0.0 {
            image::imageops::blur(&coverage, (radius / 2.0) as f32)
        } else {
            coverage
        };
        let [r, g, b] = shadow.rgb;
        if let Some([dx, dy]) = inside {
            let lit = |x: u32, y: u32| {
                let x = u32::try_from(i64::from(x + pad) + i64::from(dx)).ok()?;
                let y = u32::try_from(i64::from(y + pad) + i64::from(dy)).ok()?;
                alpha.get_pixel_checked(x, y).map(|value| value[0])
            };
            let rgba = image::RgbaImage::from_fn(width, height, |x, y| {
                let shade = f64::from(255 - lit(x, y).unwrap_or(0)) / 255.0;
                let picture = f64::from(window.get_pixel(x, y)[3]);
                image::Rgba([r, g, b, (picture * shade * opacity).round() as u8])
            });
            let mut out = Cursor::new(Vec::new());
            rgba.write_to(&mut out, image::ImageFormat::Png).ok()?;
            return Some(out.into_inner());
        }
        let rgba = image::RgbaImage::from_fn(padded[0], padded[1], |x, y| {
            image::Rgba([
                r,
                g,
                b,
                (f64::from(alpha.get_pixel(x, y)[0]) * opacity).round() as u8,
            ])
        });
        let mut out = Cursor::new(Vec::new());
        rgba.write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(out.into_inner())
    })?;

    let pad_x = f64::from(pad) * frame.width / f64::from(width);
    let pad_y = f64::from(pad) * frame.height / f64::from(height);
    let bounds = if shadow.inside {
        frame
    } else {
        BoundingBox::new(
            frame.x + shadow.offset_hu.0 * dpi / 7200.0 - pad_x,
            frame.y + shadow.offset_hu.1 * dpi / 7200.0 - pad_y,
            frame.width + 2.0 * pad_x,
            frame.height + 2.0 * pad_y,
        )
    };
    Some(PaintOp::image(
        bounds,
        ImageNode::new(0, None),
        Some(ResolvedImagePayload {
            data: bytes,
            mime: "image/png",
            kind: ResolvedImageKind::SourceWindow,
            suppress_effects: true,
        }),
    ))
}
