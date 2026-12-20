//! Encode the same premultiplied sRGB page for each native output format.

use image::codecs::webp::WebPEncoder;
use skia_safe::{jpeg_encoder, png_encoder, AlphaType, ColorType, ImageInfo, Pixmap};

use crate::document_core::queries::rendering::inject_png_phys;
use crate::error::HwpError;
use crate::renderer::layer_renderer::{LayerRenderResult, RasterOutputFormat, RasterRenderOutput};
use crate::renderer::raster_pixels::RasterPixels;

pub(super) fn encode(
    pixels: &RasterPixels,
    format: RasterOutputFormat,
) -> LayerRenderResult<RasterRenderOutput> {
    pixels.validate()?;
    if pixels.dpi.is_some_and(|dpi| !dpi.is_finite() || dpi <= 0.0) {
        return Err(HwpError::RenderError("invalid raster dpi".into()));
    }
    let bytes = match format {
        RasterOutputFormat::Png => png(pixels, 1)?,
        RasterOutputFormat::PngWithCompression { level } => png(pixels, level)?,
        RasterOutputFormat::Jpeg => jpeg(pixels)?,
        RasterOutputFormat::WebP => webp(pixels)?,
    };
    Ok(RasterRenderOutput {
        bytes,
        format,
        width: pixels.width,
        height: pixels.height,
        dpi: pixels.dpi,
        color_space: pixels.color_space,
        diagnostics: Default::default(),
    })
}

// Pixmap borrows the packed buffer. Both Skia encoders write directly to the
// returned Vec, avoiding a second copy of the encoded file through SkData.
fn pixmap<'a>(
    pixels: &RasterPixels,
    rgba: &'a mut [u8],
    alpha: AlphaType,
) -> LayerRenderResult<Pixmap<'a>> {
    let info = ImageInfo::new(
        (pixels.width, pixels.height),
        ColorType::RGBA8888,
        alpha,
        None,
    );
    Pixmap::new(&info, rgba, info.min_row_bytes())
        .ok_or_else(|| HwpError::RenderError("invalid Skia RGBA pixmap".into()))
}

fn png(pixels: &RasterPixels, level: u8) -> LayerRenderResult<Vec<u8>> {
    if level > 9 {
        return Err(HwpError::RenderError(
            "PNG compression level must be in 0..=9".into(),
        ));
    }
    if pixels
        .dpi
        .is_some_and(|dpi| !(1.0..=f64::from(u32::MAX)).contains(&(dpi / 0.0254).round()))
    {
        return Err(HwpError::RenderError(
            "PNG dpi exceeds the pHYs range".into(),
        ));
    }
    let mut options = png_encoder::Options::default();
    options.z_lib_level = i32::from(level);
    let mut bytes = Vec::new();
    {
        let mut rgba = packed_rgba(pixels);
        let source = pixmap(pixels, &mut rgba, AlphaType::Premul)?;
        if !png_encoder::encode(&source, &mut bytes, &options) {
            return Err(HwpError::RenderError("Skia PNG 인코딩 실패".into()));
        }
    }
    Ok(match pixels.dpi {
        Some(dpi) => inject_png_phys(bytes, dpi),
        None => bytes,
    })
}

fn jpeg(pixels: &RasterPixels) -> LayerRenderResult<Vec<u8>> {
    let mut rgba = pixels.opaque_rgba_on_white()?;
    let source = pixmap(pixels, &mut rgba, AlphaType::Opaque)?;
    let options = jpeg_encoder::Options {
        quality: 90,
        // Keep chroma resolution for colored text and thin lines.
        downsample: jpeg_encoder::Downsample::No,
        ..Default::default()
    };
    let mut bytes = Vec::new();
    if !jpeg_encoder::encode(&source, &mut bytes, &options) {
        return Err(HwpError::RenderError("Skia JPEG 인코딩 실패".into()));
    }
    Ok(bytes)
}

fn packed_rgba(pixels: &RasterPixels) -> Vec<u8> {
    let row_bytes = pixels.width as usize * 4;
    if pixels.stride == row_bytes {
        return pixels.bytes.clone();
    }
    // validate() checked stride * height and row_bytes <= stride.
    let mut rgba = Vec::with_capacity(row_bytes * pixels.height as usize);
    for row in pixels.bytes.chunks_exact(pixels.stride) {
        rgba.extend_from_slice(&row[..row_bytes]);
    }
    rgba
}

fn webp(pixels: &RasterPixels) -> LayerRenderResult<Vec<u8>> {
    // VP8L stores each dimension minus one in 14 bits.
    if pixels.width > 16_384 || pixels.height > 16_384 {
        return Err(HwpError::RenderError("WebP dimensions exceed 16384".into()));
    }
    let mut straight;
    let rgba = if pixels.stride == pixels.width as usize * 4
        && pixels.bytes.chunks_exact(4).all(|pixel| pixel[3] == 255)
    {
        pixels.bytes.as_slice()
    } else {
        straight = packed_rgba(pixels);
        for pixel in straight.chunks_exact_mut(4) {
            let alpha = pixel[3];
            if alpha == 255 {
                continue;
            }
            if pixel[..3].iter().any(|&channel| channel > alpha) {
                return Err(HwpError::RenderError(
                    "invalid premultiplied RGBA channel".into(),
                ));
            }
            // Transparent premultiplied pixels are already transparent black.
            // Round to the nearest straight channel before lossless encoding.
            if alpha != 0 {
                let a = u16::from(alpha);
                for channel in &mut pixel[..3] {
                    *channel = ((u16::from(*channel) * 255 + a / 2) / a) as u8;
                }
            }
        }
        straight.as_slice()
    };
    let mut bytes = Vec::new();
    WebPEncoder::new_lossless(&mut bytes)
        .encode(
            rgba,
            pixels.width as u32,
            pixels.height as u32,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|error| HwpError::RenderError(format!("WebP 인코딩 실패: {error}")))?;
    Ok(bytes)
}
