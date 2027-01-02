//! 그림의 외접 프레임과 회전 전 출력 크기를 구분한다.
use super::render_tree::{BoundingBox, ImageNode, ShapeTransform};
use crate::model::image::Picture;
use crate::model::style::ImageFillMode;

/// 정렬 배치 채우기(가운데·모서리·변 가운데)의 그림 사각형 `(x, y, width, height)`.
///
/// 한/글은 채울 영역보다 큰 그림을 잘라 내지 않는다. 넘치는 축만 영역 크기로 줄여 그림 전체를
/// 그리고(다른 축은 원래 크기 그대로), 남는 축은 채우기 유형의 정렬에 따라 놓는다. 모든 출력
/// 경로가 이 사각형을 쓴다.
pub(crate) fn aligned_image_fill_rect(
    mode: ImageFillMode,
    area: (f64, f64, f64, f64),
    image_size: (f64, f64),
) -> (f64, f64, f64, f64) {
    let (x, y, area_width, area_height) = area;
    let width = image_size.0.min(area_width.max(0.0));
    let height = image_size.1.min(area_height.max(0.0));
    let (left, center, right) = (x, x + (area_width - width) / 2.0, x + area_width - width);
    let (top, middle, bottom) = (
        y,
        y + (area_height - height) / 2.0,
        y + area_height - height,
    );
    let (image_x, image_y) = match mode {
        ImageFillMode::CenterTop => (center, top),
        ImageFillMode::RightTop => (right, top),
        ImageFillMode::LeftCenter => (left, middle),
        ImageFillMode::Center => (center, middle),
        ImageFillMode::RightCenter => (right, middle),
        ImageFillMode::LeftBottom => (left, bottom),
        ImageFillMode::CenterBottom => (center, bottom),
        ImageFillMode::RightBottom => (right, bottom),
        _ => (left, top),
    };
    (image_x, image_y, width, height)
}

/// 오른쪽과 아래쪽을 함께 자른 JPEG 의 자르기 좌표가 픽셀당 75 HWPUNIT 축임을 확인한다.
///
/// 원점에서 시작한 끝점은 그림 전체의 끝일 수도 자른 경계일 수도 있다. 파일에 적힌 해상도의
/// 단위로는 창이 그림 밖으로 나가고, 두 축의 배율도 서로 달라 한 축도 전체 끝이 아니며,
/// 75 HWPUNIT 으로는 창이 그림 안에 들면 그 단위만 남는다(한/글 2020: 상장 리츠 육성 보도자료
/// 4쪽 1600×1101px·150dpi JPEG, 끝점 100035×62019 — 폭 0.834배·높이 0.751배만 인쇄된다).
fn pixel_unit_crop_extent(data: &[u8], crop: (i32, i32, i32, i32)) -> Option<(u32, u32)> {
    const PIXEL_UNIT: f64 = 75.0;
    let (left, top, right, bottom) = crop;
    if left != 0 || top != 0 {
        return None;
    }
    let (density_x, density_y) = jfif_density_dpi(data)?;
    let (width, height) = super::svg::parse_image_dimensions(data)?;
    let (right, bottom) = (f64::from(right), f64::from(bottom));
    let (width_px, height_px) = (f64::from(width), f64::from(height));
    // 파일 해상도 단위로 읽은 끝점(px). 1px 는 저장 반올림이다.
    let outside_at_density = right * density_x / 7200.0 > width_px + 1.0
        || bottom * density_y / 7200.0 > height_px + 1.0;
    // 전체 끝이면 두 축의 HWPUNIT/px 배율이 같다. 짧은 쪽 끝점을 1px 넘게 옮겨야 같아지면
    // 적어도 한 축은 자른 경계다.
    let shared_unit = (right / width_px).max(bottom / height_px);
    let unequal_axes =
        width_px - right / shared_unit > 1.0 || height_px - bottom / shared_unit > 1.0;
    let inside_at_pixel_unit = right / PIXEL_UNIT <= width_px && bottom / PIXEL_UNIT <= height_px;
    (outside_at_density && unequal_axes && inside_at_pixel_unit)
        .then(|| width.checked_mul(75).zip(height.checked_mul(75)))
        .flatten()
}

/// JFIF APP0 이 물리 단위로 적은 가로·세로 해상도(dpi).
fn jfif_density_dpi(data: &[u8]) -> Option<(f64, f64)> {
    let header = data.get(..18)?;
    if !header.starts_with(&[0xFF, 0xD8, 0xFF, 0xE0]) || &header[6..11] != b"JFIF\0" {
        return None;
    }
    let per_inch = match header[13] {
        1 => 1.0,
        2 => 2.54,
        _ => return None,
    };
    let axis = |at: usize| f64::from(u16::from_be_bytes([header[at], header[at + 1]])) * per_inch;
    Some((axis(14), axis(16))).filter(|(x, y)| *x > 0.0 && *y > 0.0)
}

/// BMP 가 96dpi 를 적는 값(96 / 0.0254 = 3779.5 를 올린 미터당 픽셀 수).
const BMP_PIXELS_PER_METER_96_DPI: i32 = 3780;

/// 전체 크기가 저장되지 않은 비트맵의 자르기 좌표계를 확정한다.
/// GIF와 밀도 정보가 없거나 96dpi 로 적힌 BMP의 실제 픽셀 좌표는 픽셀당 75 HWPUNIT을 쓴다
/// (96dpi 는 7200 / 96 = 75 HWPUNIT 이라 두 경우의 단위가 같다).
/// 명시된 원본 크기와 별도 물리 해상도는 우선한다.
pub(crate) fn normalize_bitmap_crop(image: &mut ImageNode) {
    if image
        .original_size_hu
        .is_some_and(|(width, height)| width > 0 && height > 0)
    {
        return;
    }
    let Some((left, top, right, bottom)) = image.crop else {
        return;
    };
    if right <= left || bottom <= top {
        return;
    }
    let Some(data) = image.data.as_deref() else {
        return;
    };
    if let Some((width, height)) = pixel_unit_crop_extent(data, (left, top, right, bottom)) {
        image.original_size_hu = Some((width, height));
        return;
    }
    let is_gif = data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a");
    let has_default_bmp_density = data.starts_with(b"BM")
        && data
            .get(14..18)
            .and_then(|bytes| bytes.try_into().ok())
            .is_some_and(|bytes| u32::from_le_bytes(bytes) >= 40)
        && data.get(38..46).is_some_and(|density| {
            density == [0; 8]
                || density
                    .chunks_exact(4)
                    .all(|axis| axis == BMP_PIXELS_PER_METER_96_DPI.to_le_bytes())
        });
    if !is_gif && !has_default_bmp_density {
        return;
    }
    let Some((width, height)) = super::svg::parse_image_dimensions(data) else {
        return;
    };
    let Some((width, height)) = width
        .checked_mul(75)
        .zip(height.checked_mul(75))
        .filter(|&(w, h)| w > 0 && h > 0 && w <= i32::MAX as u32 && h <= i32::MAX as u32)
    else {
        return;
    };
    let width_i = width as i32;
    let height_i = height as i32;
    // BMP의 창이 기본 픽셀 영역에 담길 때만 해당 좌표계를 확정한다.
    // 범위를 벗어난 BMP는 저장 단위가 다를 수 있으므로 기존 추론을 사용한다.
    if has_default_bmp_density && (left < 0 || top < 0 || right > width_i || bottom > height_i) {
        return;
    }
    image.crop = Some((
        left.clamp(0, width_i),
        top.clamp(0, height_i),
        right.clamp(0, width_i),
        bottom.clamp(0, height_i),
    ));
    image.original_size_hu = Some((width, height));
}

/// 그림 좌표계의 viewport와 그 안에서 시작하는 bitmap 원점. 둘은 다른 값이다.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct PictureSourceRect {
    min_x: f64,
    min_y: f64,
    width: f64,
    height: f64,
    origin_x: f64,
    origin_y: f64,
}

pub(crate) fn picture_source_rect(picture: &Picture) -> Option<PictureSourceRect> {
    let shape = &picture.shape_attr;
    if shape.group_level != 0
        || shape.original_width == 0
        || shape.original_height == 0
        || picture
            .border_x
            .iter()
            .chain(&picture.border_y)
            .all(|x| *x == 0)
    {
        return None;
    }
    let [x0, y0, x1, y1] = picture.border_x.map(f64::from);
    let [x2, y2, x3, y3] = picture.border_y.map(f64::from);
    let w = f64::from(shape.original_width);
    let h = f64::from(shape.original_height);
    let min_x = x0.min(x1).min(x2).min(x3);
    let min_y = y0.min(y1).min(y2).min(y3);
    let width = x0.max(x1).max(x2).max(x3) - min_x;
    let height = y0.max(y1).max(y2).max(y3) - min_y;
    if x0 == 0.0 && y0 == 0.0 && min_x == 0.0 && min_y == 0.0 && width == w && height == h {
        return None;
    }
    Some(PictureSourceRect {
        min_x: min_x / w,
        min_y: min_y / h,
        width: width / w,
        height: height / h,
        origin_x: x0 / w,
        origin_y: y0 / h,
    })
}

pub(crate) struct PicturePaintGeometry {
    pub bitmap: BoundingBox,
    pub viewport: BoundingBox,
    pub clip: Option<[[f64; 2]; 4]>,
}

/// 이미 여백과 회전 전 크기를 해소한 사각형에서 실제 그리기와 viewport를 구한다.
/// 논리 개체 틀은 수정하지 않으며, viewport의 원점과 bitmap의 자체 원점을 각각 소비한다.
pub(crate) fn source_geometry(
    base: BoundingBox,
    transform: ShapeTransform,
    source: Option<PictureSourceRect>,
) -> PicturePaintGeometry {
    let Some(s) = source else {
        return PicturePaintGeometry {
            bitmap: base,
            viewport: base,
            clip: None,
        };
    };
    let (sin, cos) = transform.rotation.to_radians().sin_cos();
    let offset = |x: f64, y: f64| {
        let x = x * base.width * if transform.horz_flip { -1.0 } else { 1.0 };
        let y = y * base.height * if transform.vert_flip { -1.0 } else { 1.0 };
        [cos * x - sin * y, sin * x + cos * y]
    };
    let w = base.width * s.width;
    let h = base.height * s.height;
    let [dx, dy] = offset(
        s.min_x + s.origin_x + (s.width - 1.0) / 2.0,
        s.min_y + s.origin_y + (s.height - 1.0) / 2.0,
    );
    let bitmap = BoundingBox::new(
        base.x + (base.width - w) / 2.0 + dx,
        base.y + (base.height - h) / 2.0 + dy,
        w,
        h,
    );
    let [vx, vy] = offset(
        s.min_x + (s.width - 1.0) / 2.0,
        s.min_y + (s.height - 1.0) / 2.0,
    );
    let cx = base.x + base.width / 2.0 + vx;
    let cy = base.y + base.height / 2.0 + vy;
    let viewport = BoundingBox::new(cx - w / 2.0, cy - h / 2.0, w, h);
    // Print의 clip은 회전 영역의 계단형 스캔 변환이다. 외접 AABB로 대체하면
    // viewport 모서리 바깥의 bitmap까지 보이므로 실제 네 꼭짓점을 전달한다.
    let clip = [
        [-w / 2.0, -h / 2.0],
        [w / 2.0, -h / 2.0],
        [w / 2.0, h / 2.0],
        [-w / 2.0, h / 2.0],
    ]
    .map(|[x, y]| [cx + cos * x - sin * y, cy + sin * x + cos * y]);
    PicturePaintGeometry {
        bitmap,
        viewport,
        clip: Some(clip),
    }
}

/// 저장본은 실제 합성 행렬이 그림의 방향을 정한다.
/// 편집 중에는 아직 저장 행렬이 없으므로 편집 플래그를 사용한다.
pub(crate) fn picture_transform(picture: &Picture) -> ShapeTransform {
    let shape = &picture.shape_attr;
    let mut transform = crate::renderer::layout::extract_picture_transform(picture);
    if shape.raw_rendering.is_empty() || shape.group_level != 0 {
        return transform;
    }
    // imgRect는 그림의 저장 경계다. 꼭짓점 순서를 뒤집은 입력을 이미지
    // 반전으로 추정하지 않고, 실제 행렬이 변환한 두 기저축을 사용한다.
    let u = [shape.render_sx, shape.render_c];
    let v = [shape.render_b, shape.render_sy];
    let (sin, cos) = transform.rotation.to_radians().sin_cos();
    // 직교·축 정렬 계약이 성립하는 사각형만 분해한다. 전단·묶음 행렬을
    // 두 개의 flip 플래그로 근사하지 않으며 기존 별도 경로를 유지한다.
    // 물리 bbox는 양수 길이다. 저장 current size의 음수 축을 행렬에서 함께
    // 정규화해야 프레임의 방향을 그림 자체의 반전으로 두 번 해석하지 않는다.
    let frame_x = if (shape.current_width as i32) < 0 {
        -1.0
    } else {
        1.0
    };
    let frame_y = if (shape.current_height as i32) < 0 {
        -1.0
    } else {
        1.0
    };
    let along_u = (u[0] * cos + u[1] * sin) * frame_x;
    let across_u = -u[0] * sin + u[1] * cos;
    let along_v = (-v[0] * sin + v[1] * cos) * frame_y;
    let across_v = v[0] * cos + v[1] * sin;
    if ![along_u, across_u, along_v, across_v]
        .iter()
        .all(|x| x.is_finite())
        || along_u == 0.0
        || along_v == 0.0
        || across_u.abs() > along_u.abs() * 1e-6
        || across_v.abs() > along_v.abs() * 1e-6
    {
        return transform;
    }
    transform.horz_flip = along_u < 0.0;
    transform.vert_flip = along_v < 0.0;
    transform
}

/// 저장·편집 경로가 기록한 회전 전 크기와 회전 후 외접 크기의 비율.
/// 묶음의 독립 행렬이나 다른 크기 계약에는 이 비율을 추정하지 않는다.
pub(crate) fn picture_pre_rotation_ratio(picture: &Picture) -> Option<[f64; 2]> {
    let shape = &picture.shape_attr;
    let angle = shape.rotation_angle.rem_euclid(360);
    let (w, h) = (
        (shape.current_width as i32).unsigned_abs() as f64,
        (shape.current_height as i32).unsigned_abs() as f64,
    );
    let (fw, fh) = (picture.common.width as f64, picture.common.height as f64);
    if angle == 0 || w <= 0.0 || h <= 0.0 || fw <= 0.0 || fh <= 0.0 {
        return None;
    }
    let (sin, cos) = (angle as f64).to_radians().sin_cos();
    let expected_w = w * cos.abs() + h * sin.abs();
    let expected_h = w * sin.abs() + h * cos.abs();
    // 저장 크기는 정수 HWPUNIT이다. 저장 시 반올림 한 단위까지의 차이만 허용한다.
    if (expected_w - fw).abs() > 1.0 || (expected_h - fh).abs() > 1.0 {
        return None;
    }
    Some([w / fw, h / fh])
}

pub(crate) fn pre_rotation_bbox(
    frame: &BoundingBox,
    transform: ShapeTransform,
    ratio: Option<[f64; 2]>,
) -> BoundingBox {
    let Some([rx, ry]) = ratio else {
        // 이전 생산자와 묶음 개체의 기존 계약은 유지한다.
        return transform.effective_image_bbox(frame);
    };
    let width = frame.width * rx;
    let height = frame.height * ry;
    BoundingBox::new(
        frame.x + (frame.width - width) / 2.0,
        frame.y + (frame.height - height) / 2.0,
        width,
        height,
    )
}
