use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use crate::ConversionError::InvalidImage;
use image::{ColorType, DynamicImage, ImageFormat, Luma, Rgb, Rgba};
use miniz_oxide::deflate::{compress_to_vec_zlib, CompressionLevel};
use pdf_writer::{Chunk, Content, Filter, Finish};
use usvg::{ImageKind, Rect, Size, Transform, Tree};

use crate::render::tree_to_xobject;
use crate::util::context::Context;
use crate::util::helper::{ContentExt, NameExt, TransformExt};
use crate::util::resources::ResourceContainer;
use crate::Result;

type RasterKey = (ImageFormat, Arc<Vec<u8>>);

#[derive(Default)]
struct RasterCacheEntries {
    bytes: usize,
    seen: HashSet<u64>,
    images: HashMap<RasterKey, Arc<RasterImage>>,
}

/// An export-scoped cache of validated image metadata and compressed PDF samples.
pub struct RasterImageCache {
    max_bytes: usize,
    entries: Mutex<RasterCacheEntries>,
}

impl RasterImageCache {
    /// Limits the retained source and compressed samples by allocated byte capacity.
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            entries: Mutex::new(RasterCacheEntries::default()),
        }
    }

    fn prepare(&self, bytes: &Arc<Vec<u8>>, format: ImageFormat) -> Result<Arc<RasterImage>> {
        if bytes.capacity() > self.max_bytes {
            return RasterImage::prepare(bytes, format).map(Arc::new);
        }
        // Use a fingerprint only for admission. Cache hits always compare the
        // format and the complete source bytes, even on a fingerprint collision.
        let key = (format, Arc::clone(bytes));
        let mut hash = DefaultHasher::new();
        key.hash(&mut hash);
        let fingerprint = Hasher::finish(&hash);
        let repeated = if let Ok(mut entries) = self.entries.lock() {
            if !entries.seen.contains(&fingerprint) {
                if entries.seen.len() < 4096 {
                    entries.seen.insert(fingerprint);
                }
                false
            } else if let Some(image) = entries.images.get(&key) {
                return Ok(Arc::clone(image));
            } else {
                true
            }
        } else {
            false
        };

        let image = Arc::new(RasterImage::prepare(bytes, format)?);
        if !repeated {
            return Ok(image);
        }
        let size = bytes
            .capacity()
            .saturating_add(image.samples.capacity())
            .saturating_add(image.mask.as_ref().map_or(0, Vec::capacity));
        if let Ok(mut entries) = self.entries.lock() {
            // Parallel pages may have filled the same key while we decoded it.
            if let Some(cached) = entries.images.get(&key) {
                return Ok(Arc::clone(cached));
            }
            if entries.images.len() < 256 && size <= self.max_bytes.saturating_sub(entries.bytes) {
                entries.bytes += size;
                entries.images.insert(key, Arc::clone(&image));
            }
        }
        Ok(image)
    }
}

struct RasterImage {
    width: u32,
    height: u32,
    color: ColorType,
    samples: Vec<u8>,
    mask: Option<Vec<u8>>,
}

impl RasterImage {
    fn prepare(bytes: &[u8], format: ImageFormat) -> Result<Self> {
        // Keep the existing integrity checks on every cache miss, including JPEGs.
        let image = image::load_from_memory_with_format(bytes, format).map_err(|_| InvalidImage)?;
        let (samples, mask) = if format == ImageFormat::Jpeg {
            (Vec::new(), None)
        } else {
            encode_transparent_image(&image)
        };
        Ok(Self {
            width: image.width(),
            height: image.height(),
            color: image.color(),
            samples,
            mask,
        })
    }
}

/// Render an image into a content stream.
pub fn render(
    is_visible: bool,
    kind: &ImageKind,
    view_box: Option<Rect>,
    chunk: &mut Chunk,
    content: &mut Content,
    ctx: &mut Context,
    rc: &mut ResourceContainer,
) -> Result<()> {
    if !is_visible {
        return Ok(());
    }

    let (image_name, image_size) = match kind {
        ImageKind::JPEG(content) => {
            render_raster_image(content, ImageFormat::Jpeg, chunk, ctx, rc)?
        }
        ImageKind::PNG(content) => render_raster_image(content, ImageFormat::Png, chunk, ctx, rc)?,
        ImageKind::GIF(content) => render_raster_image(content, ImageFormat::Gif, chunk, ctx, rc)?,
        ImageKind::WEBP(content) => {
            render_raster_image(content, ImageFormat::WebP, chunk, ctx, rc)?
        }
        ImageKind::SVG(tree) => create_svg_image(tree, chunk, ctx, rc)?,
    };

    let view_box = view_box
        .unwrap_or(Rect::from_xywh(0.0, 0.0, image_size.width(), image_size.height()).unwrap());

    content.save_state_checked()?;

    // Account for the x/y of the viewbox.
    content.transform(Transform::from_translate(view_box.x(), view_box.y()).to_pdf_transform());

    // Scale the image from 1x1 to the actual dimensions.
    content.transform(
        Transform::from_row(
            view_box.width(),
            0.0,
            0.0,
            -view_box.height(),
            0.0,
            view_box.height(),
        )
        .to_pdf_transform(),
    );
    content.x_object(image_name.to_pdf_name());
    content.restore_state();

    Ok(())
}

fn render_raster_image(
    bytes: &Arc<Vec<u8>>,
    format: ImageFormat,
    chunk: &mut Chunk,
    ctx: &mut Context,
    rc: &mut ResourceContainer,
) -> Result<(Rc<String>, Size)> {
    let image = match &ctx.raster_image_cache {
        Some(cache) => cache.prepare(bytes, format)?,
        None => Arc::new(RasterImage::prepare(bytes, format)?),
    };
    // Each page still writes its own image objects and allocates refs in the original order.
    let (samples, filter) = if format == ImageFormat::Jpeg {
        (bytes.as_slice(), Filter::DctDecode)
    } else {
        (image.samples.as_slice(), Filter::FlateDecode)
    };
    Ok(create_raster_image(chunk, ctx, samples, filter, &image, rc))
}

fn encode_transparent_image(image: &DynamicImage) -> (Vec<u8>, Option<Vec<u8>>) {
    let color = image.color();
    let bits = color.bits_per_pixel();
    let channels = color.channel_count() as u16;

    let encoded_image: Vec<u8> = match (channels, bits / channels > 8) {
        (1 | 2, false) => image.to_luma8().pixels().flat_map(|&Luma(c)| c).collect(),
        (1 | 2, true) => image
            .to_luma16()
            .pixels()
            .flat_map(|&Luma(x)| x)
            .flat_map(|x| x.to_be_bytes())
            .collect(),
        (3 | 4, false) => image.to_rgb8().pixels().flat_map(|&Rgb(c)| c).collect(),
        (3 | 4, true) => image
            .to_rgb16()
            .pixels()
            .flat_map(|&Rgb(c)| c)
            .flat_map(|x| x.to_be_bytes())
            .collect(),
        _ => panic!("unknown number of channels={channels}"),
    };

    let encoded_mask: Option<Vec<u8>> = if color.has_alpha() {
        if bits / channels > 8 {
            let image = image.to_rgba16();

            if image.pixels().any(|&Rgba([.., a])| a != u16::MAX) {
                Some(
                    image
                        .pixels()
                        .flat_map(|&Rgba([.., a])| a.to_be_bytes())
                        .collect(),
                )
            } else {
                None
            }
        } else {
            let image = image.to_rgba8();

            if image.pixels().any(|&Rgba([.., a])| a != u8::MAX) {
                Some(image.pixels().map(|&Rgba([.., a])| a).collect())
            } else {
                None
            }
        }
    } else {
        None
    };

    let compression_level = CompressionLevel::DefaultLevel as u8;
    let compressed_image = compress_to_vec_zlib(&encoded_image, compression_level);
    let compressed_mask = encoded_mask.map(|m| compress_to_vec_zlib(&m, compression_level));

    (compressed_image, compressed_mask)
}

fn create_raster_image(
    chunk: &mut Chunk,
    ctx: &mut Context,
    samples: &[u8],
    filter: Filter,
    image: &RasterImage,
    rc: &mut ResourceContainer,
) -> (Rc<String>, Size) {
    let color = image.color;

    let alpha_mask = image.mask.as_deref().map(|mask_bytes| {
        let soft_mask_id = ctx.alloc_ref();
        let mut s_mask = chunk.image_xobject(soft_mask_id, mask_bytes);
        s_mask.filter(filter);
        s_mask.width(image.width as i32);
        s_mask.height(image.height as i32);
        s_mask.color_space().device_gray();
        s_mask.bits_per_component(calculate_bits_per_component(color));
        soft_mask_id
    });

    let image_size = Size::from_wh(image.width as f32, image.height as f32).unwrap();
    let image_ref = ctx.alloc_ref();
    let image_name = rc.add_x_object(image_ref);

    let mut image_x_object = chunk.image_xobject(image_ref, samples);
    image_x_object.filter(filter);
    image_x_object.width(image.width as i32);
    image_x_object.height(image.height as i32);

    let color_space = image_x_object.color_space();
    if color.has_color() {
        color_space.device_rgb();
    } else {
        color_space.device_gray();
    }

    image_x_object.bits_per_component(calculate_bits_per_component(color));
    if let Some(soft_mask_id) = alpha_mask {
        image_x_object.s_mask(soft_mask_id);
    }
    image_x_object.finish();
    (image_name, image_size)
}

fn calculate_bits_per_component(color_type: ColorType) -> i32 {
    (color_type.bits_per_pixel() / color_type.channel_count() as u16) as i32
}

fn create_svg_image(
    tree: &Tree,
    chunk: &mut Chunk,
    ctx: &mut Context,
    rc: &mut ResourceContainer,
) -> Result<(Rc<String>, Size)> {
    let image_ref = tree_to_xobject(tree, chunk, ctx)?;
    let image_name = rc.add_x_object(image_ref);
    Ok((image_name, tree.size()))
}

#[cfg(test)]
mod raster_cache_tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn cache_admits_repeated_content_and_accounts_for_the_mask() {
        let mut buf = Cursor::new(Vec::new());
        DynamicImage::new_rgba8(4, 4)
            .write_to(&mut buf, ImageFormat::Png)
            .unwrap();
        let png = Arc::new(buf.into_inner());
        let cache = RasterImageCache::new(4096);
        cache.prepare(&png, ImageFormat::Png).unwrap();
        assert_eq!(cache.entries.lock().unwrap().bytes, 0);
        let saved = cache.prepare(&png, ImageFormat::Png).unwrap();
        let same = cache
            .prepare(&Arc::new(png.as_ref().clone()), ImageFormat::Png)
            .unwrap();
        assert!(Arc::ptr_eq(&saved, &same));
        let bytes =
            png.capacity() + saved.samples.capacity() + saved.mask.as_ref().unwrap().capacity();
        assert_eq!(cache.entries.lock().unwrap().bytes, bytes);
        let small = RasterImageCache::new(bytes - 1);
        for _ in 0..3 {
            small.prepare(&png, ImageFormat::Png).unwrap();
        }
        assert_eq!(small.entries.lock().unwrap().bytes, 0);
        assert!(cache.prepare(&png, ImageFormat::Jpeg).is_err());
    }
}
