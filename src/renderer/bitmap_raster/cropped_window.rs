// 원본 창의 면적 기여와 전체/부분 bitmap 공용 캐시. 출력 backend에 의존하지 않는다.
use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{Hash, Hasher},
    io::Cursor,
    sync::Arc,
};
pub(super) const MAX_PIXELS: u64 = 67_108_864;
pub(super) const CACHE_BYTES: usize = 16 * 1024 * 1024;
pub(super) const CACHE_ENTRIES: usize = 64;
#[derive(Hash, PartialEq, Eq)]
pub(super) struct CacheKey {
    pub(super) source_hash: u64,
    pub(super) source_len: usize,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) print: bool,
    pub(super) device_rect: [u64; 4],
    pub(super) source_window: Option<[u64; 4]>,
}

#[derive(Default)]
pub(super) struct RasterCache {
    pub(super) entries: HashMap<CacheKey, Arc<Vec<u8>>>,
    pub(super) bytes: usize,
}

thread_local! {
    pub(super) static CACHE: RefCell<RasterCache> = RefCell::new(RasterCache::default());
}

pub(super) fn prepare(
    bytes: &[u8],
    width: u32,
    height: u32,
    source_window: [f64; 4],
) -> Option<Arc<Vec<u8>>> {
    let [sx, sy, sw, sh] = source_window;
    if width == 0
        || height == 0
        || u64::from(width) * u64::from(height) > MAX_PIXELS
        || !source_window.into_iter().all(f64::is_finite)
        || sx < 0.0
        || sy < 0.0
        || sw <= 0.0
        || sh <= 0.0
    {
        return None;
    }
    let dimensions = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    // 원본 끝까지 닿는 창은 f32 사각형과 배율 환산의 반올림만큼 끝을 넘을 수 있다.
    let beyond =
        |end: f64, limit: u32| end > f64::from(limit) * (1.0 + 2.0 * f64::from(f32::EPSILON));
    if u64::from(dimensions.0) * u64::from(dimensions.1) > MAX_PIXELS
        || beyond(sx + sw, dimensions.0)
        || beyond(sy + sh, dimensions.1)
    {
        return None;
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    let key = CacheKey {
        source_hash: hash.finish(),
        source_len: bytes.len(),
        width,
        height,
        print: true,
        // 불투명 창의 표본은 원본 구간과 칸 수만으로 정해진다.
        device_rect: [0; 4],
        source_window: Some(source_window.map(f64::to_bits)),
    };
    let cached = CACHE.with(|cache| cache.borrow().entries.get(&key).cloned());
    let png = match cached {
        Some(png) => png,
        None => {
            let mut reader = image::ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .ok()?;
            let mut limits = image::Limits::default();
            limits.max_alloc = Some(MAX_PIXELS * 4);
            reader.limits(limits);
            let source = reader.decode().ok()?;
            if source.color().has_alpha() && source.to_rgba8().pixels().any(|p| p[3] != 255) {
                return None;
            }
            let rgb = source.to_rgb8();
            let result = opaque_window_downsample(&rgb, width, height, source_window);
            let mut output = Cursor::new(Vec::new());
            image::DynamicImage::ImageRgb8(result)
                .write_to(&mut output, image::ImageFormat::Png)
                .ok()?;
            let png = Arc::new(output.into_inner());
            if png.len() <= CACHE_BYTES {
                CACHE.with(|cache| {
                    let mut cache = cache.borrow_mut();
                    if cache.entries.len() >= CACHE_ENTRIES || cache.bytes + png.len() > CACHE_BYTES
                    {
                        cache.entries.clear();
                        cache.bytes = 0;
                    }
                    cache.bytes += png.len();
                    cache.entries.insert(key, png.clone());
                });
            }
            png
        }
    };
    Some(png)
}

/// 한컴 2020 Print는 자른 24비트 BMP를 창 크기로 다시 만들지 않는다. 가로는 전체 열을,
/// 세로는 창의 앞뒤 세 행까지를 원본 표본 그대로 싣고 출력에서 창만 보인다.
/// 따라서 축소 격자는 창이 아니라 실린 그림 전체가 정한다.
pub(super) struct TransferredSpan {
    /// 실린 원본 표본의 시작과 끝.
    pub(super) samples: [f64; 2],
    /// 그 표본이 놓이는 장치 구간.
    pub(super) device: [f64; 2],
}

impl TransferredSpan {
    const MARGIN_ROWS: f64 = 3.0;

    /// 창 바깥 열의 폭은 600 DPI 장치 단위로 반올림한다. 종이 왼쪽 밖의 열은 싣지 않는다.
    pub(super) fn columns(
        [start, extent]: [f64; 2],
        [source, length]: [f64; 2],
        size: f64,
        unit: f64,
        paper: f64,
    ) -> Self {
        let scale = extent / length;
        let snap = |margin: f64| (margin.max(0.0) * scale / unit).round() * unit;
        let first = start - snap(source);
        let last = start + extent + snap(size - source - length);
        if first >= paper {
            return Self {
                samples: [0.0, size],
                device: [first, last],
            };
        }
        let hidden = ((paper - first) / scale).floor().min(source.floor());
        Self {
            samples: [hidden, size],
            device: [paper, last],
        }
    }

    /// 창 바깥 행의 높이는 위에서 내리고 아래에서 올린다.
    pub(super) fn rows(
        [start, extent]: [f64; 2],
        [source, length]: [f64; 2],
        size: f64,
        unit: f64,
    ) -> Self {
        let scale = extent / length;
        let (first, last) = (source.round(), (source + length).round());
        let top = (first - Self::MARGIN_ROWS).max(0.0);
        let bottom = (last + Self::MARGIN_ROWS).min(size);
        let above = ((first - top) * scale / unit).floor() * unit;
        let below = ((bottom - last).max(0.0) * scale / unit).ceil() * unit;
        Self {
            samples: [top, bottom],
            device: [start - above, start + extent + below],
        }
    }

    /// 실린 그림의 정수 장치 격자에서 `[first, last)` 칸이 덮는 원본 구간.
    pub(super) fn cells(&self, [first, last]: [f64; 2]) -> [f64; 2] {
        let grid = [
            self.device[0].floor().min(first),
            self.device[1].ceil().max(last),
        ];
        let step = (self.samples[1] - self.samples[0]) / (grid[1] - grid[0]);
        [
            self.samples[0] + (first - grid[0]) * step,
            (last - first) * step,
        ]
    }
}

/// 원본 창의 소수 경계를 두 축에 그대로 투영한다. 축소되는 축은 칸이 덮는 구간을
/// 평균하고 창 밖 픽셀을 넣지 않는다. 확대되는 축은 칸 중심의 앞뒤 두 표본을 잇는다.
pub(super) fn opaque_window_downsample(
    source: &image::RgbImage,
    width: u32,
    height: u32,
    window: [f64; 4],
) -> image::RgbImage {
    let [sx, sy, sw, sh] = window;
    let spans = |origin: f64, extent: f64, count: u32, limit: u32| -> Vec<Vec<(u32, f64)>> {
        let step = extent / f64::from(count);
        (0..count)
            .map(|i| {
                if step < 1.0 {
                    let center = origin + (f64::from(i) + 0.5) * step - 0.5;
                    let next = center - center.floor();
                    let tap = |at: f64| at.clamp(0.0, f64::from(limit) - 1.0) as u32;
                    return vec![
                        (tap(center.floor()), (1.0 - next) * step),
                        (tap(center.floor() + 1.0), next * step),
                    ];
                }
                let first = origin + f64::from(i) * extent / f64::from(count);
                let end = origin + f64::from(i + 1) * extent / f64::from(count);
                (first.floor().clamp(0.0, f64::from(limit)) as u32
                    ..end.ceil().clamp(0.0, f64::from(limit)) as u32)
                    .filter_map(|pixel| {
                        let overlap =
                            (end.min(f64::from(pixel + 1)) - first.max(f64::from(pixel))).max(0.0);
                        (overlap > 0.0).then_some((pixel, overlap))
                    })
                    .collect()
            })
            .collect()
    };
    let xs = spans(sx, sw, width, source.width());
    let ys = spans(sy, sh, height, source.height());
    let used_rows = || ys.iter().flatten().map(|&(row, _)| row);
    let first_y = used_rows().min().unwrap_or(0);
    let last_y = used_rows().max().map_or(0, |row| row + 1);
    let mut horizontal = image::RgbImage::new(width, last_y - first_y);
    for y in first_y..last_y {
        for (x, span) in xs.iter().enumerate() {
            let mut sum = [0.0; 3];
            for &(ix, weight) in span {
                let pixel = source.get_pixel(ix, y);
                for c in 0..3 {
                    sum[c] += f64::from(pixel[c]) * weight;
                }
            }
            horizontal.put_pixel(
                x as u32,
                y - first_y,
                image::Rgb(
                    sum.map(|v| (v * f64::from(width) / sw).round().clamp(0.0, 255.0) as u8),
                ),
            );
        }
    }
    let mut result = image::RgbImage::new(width, height);
    for (y, span) in ys.iter().enumerate() {
        for x in 0..width {
            let mut sum = [0.0; 3];
            for &(iy, weight) in span {
                let pixel = horizontal.get_pixel(x, iy - first_y);
                for c in 0..3 {
                    sum[c] += f64::from(pixel[c]) * weight;
                }
            }
            result.put_pixel(
                x,
                y as u32,
                image::Rgb(
                    sum.map(|v| (v * f64::from(height) / sh).round().clamp(0.0, 255.0) as u8),
                ),
            );
        }
    }
    result
}
