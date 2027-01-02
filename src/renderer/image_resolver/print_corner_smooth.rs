//! 한컴 Print가 적은 색의 비트맵을 전달하기 전에 적용하는 모서리 완화.
//!
//! 무손실로 전달된 독립 인쇄본의 픽셀과 원본을 대조해 얻은 정수 계산이다. 밝은 픽셀의
//! 이웃한 가로·세로 픽셀이 서로 같은 어두운 색이고 그 사이 대각 픽셀이 자신과 같으면
//! 계단 모서리로 보고 두 방향의 거리 1·2 픽셀을 각각 1/16만큼 섞는다. 두 줄에 걸친
//! 네 칸짜리 바둑판 무늬는 가운데 네 픽셀을 두 색의 평균으로 바꾼다.
//! 압축 방식은 이 결과의 색 수로 정해지므로 원본의 색 수만 세면 무손실로 오판한다.

type Rgb = [u8; 3];

/// 적용 순서. 뒤 방향은 앞 방향의 결과에 이어서 섞는다.
const CORNERS: [(i64, i64); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

struct Source<'a> {
    pixels: &'a image::RgbaImage,
    width: i64,
    height: i64,
}

impl Source<'_> {
    /// 영상 밖의 표본은 가장 가까운 가장자리 픽셀이다.
    fn at(&self, x: i64, y: i64) -> Rgb {
        let x = x.clamp(0, self.width - 1) as u32;
        let y = y.clamp(0, self.height - 1) as u32;
        let [r, g, b, _] = self.pixels.get_pixel(x, y).0;
        [r, g, b]
    }

    /// `(x, y)`가 바둑판 무늬 가운데 2×2의 왼쪽 위이면 두 색의 평균을 준다.
    fn checker(&self, x: i64, y: i64) -> Option<Rgb> {
        if x < 1 || y < 0 || x + 2 >= self.width || y + 1 >= self.height {
            return None;
        }
        let (even, odd) = (self.at(x, y), self.at(x + 1, y));
        let alternating = even != odd
            && self.at(x - 1, y) == odd
            && self.at(x + 2, y) == even
            && self.at(x, y + 1) == odd
            && self.at(x + 1, y + 1) == even
            && self.at(x - 1, y + 1) == even
            && self.at(x + 2, y + 1) == odd;
        alternating.then(|| {
            std::array::from_fn(|c| (u16::from(even[c]) + u16::from(odd[c])).div_ceil(2) as u8)
        })
    }

    fn smoothed(&self, x: i64, y: i64) -> Rgb {
        if let Some(mean) = self.checker(x, y).or_else(|| self.checker(x, y - 1)) {
            return mean;
        }
        let own = self.at(x, y);
        let sum = |rgb: Rgb| rgb.iter().map(|&c| u16::from(c)).sum::<u16>();
        let mut value = self
            .checker(x - 1, y)
            .or_else(|| self.checker(x - 1, y - 1))
            .unwrap_or(own);
        for (dy, dx) in CORNERS {
            let side = self.at(x + dx, y);
            if side != self.at(x, y + dy) || sum(own) <= sum(side) || self.at(x + dx, y + dy) != own
            {
                continue;
            }
            let (far_side, far_down) = (self.at(x + 2 * dx, y), self.at(x, y + 2 * dy));
            value = std::array::from_fn(|c| {
                let mixed = 12 * u16::from(value[c])
                    + 2 * u16::from(side[c])
                    + u16::from(far_side[c])
                    + u16::from(far_down[c]);
                ((mixed + 8) / 16) as u8
            });
        }
        value
    }
}

/// 불투명한 원본의 모서리를 완화한 사본. 알파는 그대로 둔다.
pub(super) fn smooth_corners(source: &image::RgbaImage) -> image::RgbaImage {
    let (width, height) = source.dimensions();
    let view = Source {
        pixels: source,
        width: i64::from(width),
        height: i64::from(height),
    };
    image::RgbaImage::from_fn(width, height, |x, y| {
        let [r, g, b] = view.smoothed(i64::from(x), i64::from(y));
        image::Rgba([r, g, b, source.get_pixel(x, y)[3]])
    })
}
