//! 인쇄용 4색(CMYK) JPEG의 색 변환.
//!
//! 한컴 2020 Print는 파일에 든 ICC 프로필을 쓰지 않고 Windows 기본 CMYK 공간(SWOP 인쇄 잉크)으로
//! 바꾼 RGB를 다시 압축한다. 잉크 양의 단순 곱으로는 이 색이 나오지 않는다.
//! 프로필 파일은 배포하지 않으므로 그 변환을 잉크 양의 3차 다항식으로 근사한다.

/// 항마다 (C, M, Y, K 차수), (R, G, B 계수). 잉크 양은 0~1이고 종이 흰색 255에 더한다.
#[rustfmt::skip]
const SWOP_TERMS: [([u8; 4], [f32; 3]); 34] = [
    ([0, 0, 0, 1], [-229.90, -219.30, -221.38]),
    ([0, 0, 0, 2], [108.93, 79.93, 97.11]),
    ([0, 0, 0, 3], [-120.43, -99.11, -111.39]),
    ([0, 0, 1, 0], [9.82, -20.44, -239.66]),
    ([0, 0, 1, 1], [-25.76, 8.91, 168.50]),
    ([0, 0, 1, 2], [-3.32, -15.33, 11.31]),
    ([0, 0, 2, 0], [-11.19, 1.82, 72.13]),
    ([0, 0, 2, 1], [13.95, 9.78, 5.40]),
    ([0, 0, 3, 0], [5.45, 2.24, -40.89]),
    ([0, 1, 0, 0], [-16.05, -225.52, -140.78]),
    ([0, 1, 0, 1], [12.85, 172.53, 94.99]),
    ([0, 1, 0, 2], [-3.25, 43.42, 26.60]),
    ([0, 1, 1, 0], [-22.58, 24.79, 150.73]),
    ([0, 1, 1, 1], [28.32, -13.28, -97.86]),
    ([0, 1, 2, 0], [2.98, -14.71, -10.69]),
    ([0, 2, 0, 0], [-21.74, 48.49, 20.36]),
    ([0, 2, 0, 1], [11.36, -17.27, -12.33]),
    ([0, 2, 1, 0], [8.37, 10.69, -23.35]),
    ([0, 3, 0, 0], [10.19, -29.46, 0.74]),
    ([1, 0, 0, 0], [-221.53, -107.91, -43.21]),
    ([1, 0, 0, 1], [175.36, 90.73, 23.86]),
    ([1, 0, 0, 2], [73.17, 32.21, 15.46]),
    ([1, 0, 1, 0], [9.95, 9.32, 74.51]),
    ([1, 0, 1, 1], [-11.69, 0.50, -38.29]),
    ([1, 0, 2, 0], [-8.75, -6.70, -3.51]),
    ([1, 1, 0, 0], [99.39, 118.68, 25.68]),
    ([1, 1, 0, 1], [-118.25, -97.54, -3.11]),
    ([1, 1, 1, 0], [-6.27, -3.92, -38.61]),
    ([1, 2, 0, 0], [-36.49, -8.02, -6.21]),
    ([2, 0, 0, 0], [-45.93, 4.89, 3.41]),
    ([2, 0, 0, 1], [35.37, -25.89, -8.97]),
    ([2, 0, 1, 0], [12.28, 3.56, -15.14]),
    ([2, 1, 0, 0], [59.94, -18.57, -0.14]),
    ([3, 0, 0, 0], [-14.83, 7.77, 1.67]),
];

/// 잉크 양(0 = 없음, 255 = 가득)을 인쇄 RGB로 바꾼다.
pub(super) fn ink_to_rgb(ink: [u8; 4]) -> [u8; 3] {
    let powers = ink.map(|value| {
        let value = f32::from(value) / 255.0;
        [1.0, value, value * value, value * value * value]
    });
    let mut rgb = [255.0_f32; 3];
    for (degree, coefficients) in &SWOP_TERMS {
        let term: f32 = powers
            .iter()
            .zip(degree)
            .map(|(power, degree)| power[usize::from(*degree)])
            .product();
        for (channel, coefficient) in rgb.iter_mut().zip(coefficients) {
            *channel += coefficient * term;
        }
    }
    rgb.map(|value| value.round().clamp(0.0, 255.0) as u8)
}

/// Adobe 4성분 JPEG의 표본을 인쇄 RGB로 바꾼다. Adobe는 잉크 양을 뒤집어 저장한다.
/// `ycck`이면 앞 세 성분은 뒤집힌 CMY를 YCbCr로 바꾼 값이다.
pub(super) fn adobe_samples_to_rgb(samples: &[u8], ycck: bool) -> Option<Vec<u8>> {
    let mut rgb = Vec::new();
    rgb.try_reserve_exact(samples.len() / 4 * 3).ok()?;
    let mut last = ([0; 4], ink_to_rgb([255; 4]));
    for sample in samples.chunks_exact(4) {
        let sample = [sample[0], sample[1], sample[2], sample[3]];
        if sample != last.0 {
            let inverted = if ycck {
                let (y, cb, cr) = (
                    f32::from(sample[0]),
                    f32::from(sample[1]) - 128.0,
                    f32::from(sample[2]) - 128.0,
                );
                let channel = |value: f32| 255 - value.round().clamp(0.0, 255.0) as u8;
                [
                    channel(y + 1.402 * cr),
                    channel(y - 0.344_136 * cb - 0.714_136 * cr),
                    channel(y + 1.772 * cb),
                    sample[3],
                ]
            } else {
                sample
            };
            last = (sample, ink_to_rgb(inverted.map(|value| 255 - value)));
        }
        rgb.extend_from_slice(&last.1);
    }
    Some(rgb)
}

/// 첫 스캔 앞에 Adobe APP14 표지가 있는지 본다.
pub(super) fn has_adobe_marker(data: &[u8]) -> bool {
    let mut at = 2;
    while let Some(&[0xff, marker, high, low]) = data.get(at..at + 4) {
        if marker == 0xda {
            return false;
        }
        if marker == 0xee && data.get(at + 4..at + 9) == Some(b"Adobe") {
            return true;
        }
        at += 2 + usize::from(u16::from_be_bytes([high, low]));
    }
    false
}
