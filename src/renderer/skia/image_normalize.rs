//! Normalize tagged source pixels before tone and binary effects. The document
//! retains its original bytes. HWP applies rotation to the object, not EXIF.

use std::io::Cursor;

use image::{
    codecs::png::{PngDecoder, PngEncoder},
    codecs::webp::WebPDecoder,
    ImageDecoder, ImageEncoder,
};
use skia_safe::{codec, AlphaType, Codec, ColorSpace, ColorType, ImageInfo, Pixmap};

use crate::model::bin_data::MAX_BIN_DATA_BYTES;
use crate::renderer::image_header::{
    canvaskit_encoded_image_header, find_jpeg_segment, CanvasKitEncodedImageFormat as Format,
    CanvasKitEncodedImageHeader as Header, CANVASKIT_MAX_IMAGE_DIMENSION,
    CANVASKIT_MAX_IMAGE_PIXELS,
};
use crate::renderer::image_resolver::png_sampling;

const MAX_DECODE_BYTES: usize = (CANVASKIT_MAX_IMAGE_PIXELS * 4) as usize;

pub(super) fn normalize(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() > MAX_BIN_DATA_BYTES {
        return None;
    }
    // Do not instantiate a codec or scan compressed pixels for ordinary images.
    let source_format = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        if !has_png_profile(bytes)? {
            return None;
        }
        Format::Png
    } else if bytes.starts_with(b"\xff\xd8") && !png_sampling::print_jpeg_transfer(bytes) {
        find_jpeg_segment(bytes, |marker, data| {
            marker == 0xe2 && data.starts_with(b"ICC_PROFILE\0")
        })?;
        Format::Jpeg
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Format::WebP
    } else {
        return None;
    };
    let header = canvaskit_encoded_image_header(bytes)?;
    if header.format != source_format || !header.is_within_decode_limits() {
        return None;
    }
    let pixels = if source_format == Format::Png {
        // Some valid iCCP profiles are reported as sRGB by SkPngCodec. Read
        // the embedded profile and the unconverted samples together.
        let mut decoder = PngDecoder::with_limits(Cursor::new(bytes), decode_limits()).ok()?;
        if decoder.dimensions() != (header.width, header.height)
            || decoder.total_bytes() > MAX_DECODE_BYTES as u64
        {
            return None;
        }
        let space = ColorSpace::new_icc(&decoder.icc_profile().ok()??)?;
        if space.is_srgb() {
            return None;
        }
        let pixels = image::DynamicImage::from_decoder(decoder)
            .ok()?
            .into_rgba8()
            .into_raw();
        into_srgb(pixels, header, space)?
    } else if source_format == Format::Jpeg {
        let decoder = codec::jpeg_decoder::decoder();
        let mut stream = Cursor::new(bytes);
        let mut codec = Codec::from_stream(&mut stream, &[decoder], None).ok()?;
        let source = codec.info();
        if source.color_space()?.is_srgb()
            || source.width() != header.width as i32
            || source.height() != header.height as i32
        {
            return None;
        }
        let info = ImageInfo::new(
            source.dimensions(),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            ColorSpace::new_srgb(),
        );
        let mut pixels = rgba_buffer(header)?;
        let options = codec::Options {
            zero_initialized: codec::ZeroInitialized::Yes,
            max_decode_memory: Some(MAX_DECODE_BYTES),
            ..Default::default()
        };
        if codec.get_pixels_with_options(&info, &mut pixels, info.min_row_bytes(), Some(&options))
            != codec::Result::Success
        {
            return None;
        }
        pixels
    } else {
        decode_webp(bytes, header)?
    };
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            &pixels,
            header.width,
            header.height,
            image::ExtendedColorType::Rgba8,
        )
        .ok()?;
    (png.len() <= MAX_BIN_DATA_BYTES).then_some(png)
}

fn decode_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(CANVASKIT_MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(CANVASKIT_MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_BYTES as u64);
    limits
}

fn rgba_buffer(header: Header) -> Option<Vec<u8>> {
    let len = (header.width as usize)
        .checked_mul(header.height as usize)?
        .checked_mul(4)?;
    if len > MAX_DECODE_BYTES {
        return None;
    }
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(len).ok()?;
    pixels.resize(len, 0);
    Some(pixels)
}

fn has_png_profile(bytes: &[u8]) -> Option<bool> {
    let mut chunks = bytes.get(33..)?; // signature and IHDR
    let mut tagged = false;
    loop {
        match chunks.get(4..8)? {
            // PDF import and prepared Print resources carry their own sampling
            // and color contracts. Re-encoding would discard the private chunk.
            b"rhWP" | b"sRGB" | b"acTL" | b"IEND" => return Some(false),
            b"IDAT" => return Some(tagged),
            b"iCCP" => tagged = true,
            _ => {}
        }
        let length = u32::from_be_bytes(chunks.get(..4)?.try_into().ok()?) as usize;
        chunks = chunks.get(length.checked_add(12)?..)?;
    }
}

// The native Skia build has no WebP decoder. For extended WebP, validate
// the nested lossy frame before the decoder can allocate its YUV planes.
// Lossless decoding checks the frame dimensions before allocating transforms.
fn webp_space(bytes: &[u8], header: Header) -> Option<ColorSpace> {
    let mut space = ColorSpace::new_srgb();
    if bytes.get(12..16)? != b"VP8X" {
        return Some(space);
    }
    let mut chunks = bytes.get(12..)?;
    while !chunks.is_empty() {
        let length = u32::from_le_bytes(chunks.get(4..8)?.try_into().ok()?) as usize;
        let payload = chunks.get(8..)?.get(..length)?;
        match chunks.get(..4)? {
            b"ANIM" | b"ANMF" => return None,
            b"ICCP" => space = ColorSpace::new_icc(payload)?,
            b"VP8 " => {
                let width = u16::from_le_bytes(payload.get(6..8)?.try_into().ok()?) & 0x3fff;
                let height = u16::from_le_bytes(payload.get(8..10)?.try_into().ok()?) & 0x3fff;
                if u32::from(width) != header.width || u32::from(height) != header.height {
                    return None;
                }
            }
            _ => {}
        }
        chunks = chunks.get(8..)?.get(length.checked_add(length & 1)?..)?;
    }
    Some(space)
}

fn decode_webp(bytes: &[u8], header: Header) -> Option<Vec<u8>> {
    let end = (u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize).checked_add(8)?;
    let bytes = bytes.get(..end)?;
    let space = webp_space(bytes, header)?;
    let mut decoder = WebPDecoder::new(Cursor::new(bytes)).ok()?;
    if decoder.has_animation() || decoder.dimensions() != (header.width, header.height) {
        return None;
    }
    decoder.set_limits(decode_limits()).ok()?;
    let mut pixels = rgba_buffer(header)?;
    let len = usize::try_from(decoder.total_bytes()).ok()?;
    if len != pixels.len() && len != pixels.len() / 4 * 3 {
        return None;
    }
    decoder.read_image(pixels.get_mut(..len)?).ok()?;
    if len != pixels.len() {
        // Expand opaque RGB in place, backwards to avoid another full image.
        for i in (0..len / 3).rev() {
            pixels.copy_within(i * 3..i * 3 + 3, i * 4);
            pixels[i * 4 + 3] = 255;
        }
    }
    into_srgb(pixels, header, space)
}

fn into_srgb(mut pixels: Vec<u8>, header: Header, space: ColorSpace) -> Option<Vec<u8>> {
    if !space.is_srgb() {
        let source = ImageInfo::new(
            (header.width as i32, 1),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            space,
        );
        let target = source.with_color_space(ColorSpace::new_srgb());
        let stride = source.min_row_bytes();
        let mut converted = vec![0u8; stride];
        for row in pixels.chunks_exact_mut(stride) {
            if !Pixmap::new(&source, row, stride)?.read_pixels(
                &target,
                &mut converted,
                stride,
                (0, 0),
            ) {
                return None;
            }
            row.copy_from_slice(&converted);
        }
    }
    Some(pixels)
}
