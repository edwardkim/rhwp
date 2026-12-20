//! 묶음 자식 그림의 원본 자원과 자르기 프레임을 공통 paint로 발행한다.

use crate::paint::ResolvedImagePayload;
use crate::renderer::image_resolver::{
    detect_image_mime_type, image_crop_reference, print_device_image_payload, print_jpeg_payload,
};
use crate::renderer::render_tree::{BoundingBox, ImageNode};

/// 한컴 Print에서 묶음의 그림은 전체 비트맵을 유지하고 물리 프레임으로 자른다.
/// 투영에 성공한 경우에만 paint 복사본의 자르기 좌표를 제거한다.
pub(super) fn project(
    image: &mut ImageNode,
    frame: BoundingBox,
    dpi: f64,
    print_png_rgb555: Option<bool>,
    print_bmp_full_color: bool,
) -> Option<(BoundingBox, ResolvedImagePayload)> {
    if !image.hancom2024_print_bitmap
        || image.fill_mode.is_some()
        || image.content_inset.is_some()
        || image.transform.has_transform()
        || ![frame.x, frame.y, frame.width, frame.height]
            .into_iter()
            .all(f64::is_finite)
        || frame.width <= 0.0
        || frame.height <= 0.0
    {
        return None;
    }
    let (left, top, right, bottom) = image.crop?;
    let (width, height) = image_crop_reference(image)?;
    if left < 0
        || top < 0
        || right <= left
        || bottom <= top
        || i64::from(right) > i64::from(width)
        || i64::from(bottom) > i64::from(height)
        || (left == 0
            && top == 0
            && i64::from(right) == i64::from(width)
            && i64::from(bottom) == i64::from(height))
    {
        return None;
    }
    let crop_width = f64::from(right - left);
    let crop_height = f64::from(bottom - top);
    let full = BoundingBox::new(
        frame.x - frame.width * f64::from(left) / crop_width,
        frame.y - frame.height * f64::from(top) / crop_height,
        frame.width * f64::from(width) / crop_width,
        frame.height * f64::from(height) / crop_height,
    );
    if ![full.x, full.y, full.width, full.height]
        .into_iter()
        .all(f64::is_finite)
    {
        return None;
    }
    let crop = image.crop.take();
    let size_hu = image.original_size_hu.take();
    let size = image.original_size.take();
    let payload = print_jpeg_payload(image, full, dpi, print_png_rgb555, print_bmp_full_color)
        .or_else(|| {
            if image
                .data
                .as_deref()
                .is_none_or(|data| detect_image_mime_type(data) != "image/jpeg")
            {
                return None;
            }
            let width_points = full.width * 72.0 / dpi;
            let height_points = full.height * 72.0 / dpi;
            print_device_image_payload(
                image,
                width_points,
                (width_points, height_points),
                true,
                print_png_rgb555,
            )
        });
    if let Some(payload) = payload {
        Some((full, payload))
    } else {
        image.crop = crop;
        image.original_size_hu = size_hu;
        image.original_size = size;
        None
    }
}
