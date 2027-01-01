//! 관계형. 한컴 인쇄용 그림의 행별 재표본 결과와 채널별 기준 계산을 비교한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:25:49+09:00 (f5c4c0b0ad46c3de0e7c95e3b2fb445cbefee18b).
//! 코드로 만든 RGBA 화소에 확대·축소·잘림과 투명도를 적용한다. 종전 print_raster.rs의 채널별 u64 누적을
//! reference에서 독립적으로 수행해 출력 위치·크기·화소 바이트와 처리 가능 여부를 대조한다.
//! 전 채널이 포화된 입력이 그대로 유지되며, 읽는 행이 적어도 전체 원본의 임시 표본 한도를 넘으면 거부해야 한다.
//! 문서 페이지를 만들지 않는 비트맵 계산 검사이므로 한컴 PDF 대비 Native·fresh WASM 전쪽 실루엣은 비해당이다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10962_review.md.

use rhwp::renderer::resample_print_frame;

/// 한컴 2020 A4 인쇄 매체의 폭과 높이(HU).
const PAGE: (f64, f64) = (59528.0, 84189.0);

struct Expected {
    rgba: Vec<u8>,
    left: i32,
    top: i32,
    width: u32,
    height: u32,
}

/// 행 단위 누적으로 바꾸기 전의 `PrintRasterFrame::rasterize`.
fn reference(
    values: [f64; 8],
    rgba: &[u8],
    source: (u32, u32),
    matrix: [f64; 4],
) -> Option<Expected> {
    let [pw, ph, l, t, mw, mh, r, b] = values;
    let (ptw, pth) = ((pw / 100.0 + 1e-9).floor(), (ph / 100.0 + 1e-9).floor());
    let (sx, sy) = (ptw / (pw / 12.0).round(), pth / (ph / 12.0).round());
    let decimal = |v: f64| ((v * 1000.0).round() / 1000.0) as f32;
    let (dx, dy) = ((matrix[0] / 0.75) as f32, (matrix[1] / 0.75) as f32);
    let page_bottom = pth as f32 * dy;
    let il = decimal(l * sx) * dx;
    let ib = page_bottom - decimal(pth - (t + mh) * sy) * dy;
    let it = ib - decimal(mh * sy) * dy;
    let ir = il + decimal(mw * sx) * dx;
    let (ox, oy) = (il.floor(), it.floor());
    let (iw, ih) = ((ir.ceil() - ox) as u32, (ib.ceil() - oy) as u32);
    let cl = (decimal(l * sx) * dx).floor().max(ox);
    let ct = (page_bottom - decimal(pth - t * sy) * dy).floor().max(oy);
    let cr = (decimal(r * sx) * dx).ceil().min(ox + iw as f32);
    let cb = (page_bottom - decimal(pth - b * sy) * dy)
        .ceil()
        .min(oy + ih as f32);
    let (width, height) = ((cr - cl) as u32, (cb - ct) as u32);
    if iw == 0
        || ih == 0
        || width == 0
        || height == 0
        || u64::from(width) * u64::from(height) > 4_194_304
        || source.1 as usize * width as usize * 4 > 64 * 1024 * 1024
    {
        return None;
    }
    let bilinear = u64::from(ih / 8) < u64::from(source.0) * u64::from(source.1) / u64::from(iw);
    let xs = weights(source.0, iw, (cl - ox) as u32, width, bilinear)?;
    let ys = weights(source.1, ih, (ct - oy) as u32, height, bilinear)?;
    let mut temp = vec![0u8; source.1 as usize * width as usize * 4];
    for sy in 0..source.1 as usize {
        for (dx, weights) in xs.iter().enumerate() {
            for c in 0..4 {
                let sum: u64 = weights
                    .iter()
                    .map(|&(sx, w)| {
                        u64::from(rgba[(sy * source.0 as usize + sx) * 4 + c]) * u64::from(w)
                    })
                    .sum();
                temp[(sy * width as usize + dx) * 4 + c] = (sum >> 16).min(255) as u8;
            }
        }
    }
    let mut out = vec![0u8; width as usize * height as usize * 4];
    for (dy, weights) in ys.iter().enumerate() {
        for x in 0..width as usize {
            for c in 0..4 {
                let sum: u64 = weights
                    .iter()
                    .map(|&(sy, w)| {
                        u64::from(temp[(sy * width as usize + x) * 4 + c]) * u64::from(w)
                    })
                    .sum();
                out[(dy * width as usize + x) * 4 + c] = (sum >> 16).min(255) as u8;
            }
        }
    }
    Some(Expected {
        rgba: out,
        left: cl as i32,
        top: ct as i32,
        width,
        height,
    })
}

fn weights(
    source: u32,
    dest: u32,
    start: u32,
    count: u32,
    bilinear: bool,
) -> Option<Vec<Vec<(usize, u32)>>> {
    let scale = f64::from(source) / f64::from(dest);
    if scale.max(1.0) * f64::from(count) > 1_048_576.0 {
        return None;
    }
    let mut out = Vec::with_capacity(count as usize);
    for i in start..start.checked_add(count)? {
        if scale < 1.0 {
            let p = (f64::from(i) + 0.5) * scale;
            if !bilinear {
                out.push(vec![((p.floor() as usize).min(source as usize - 1), 65536)]);
                continue;
            }
            let l = (p - 0.5).floor().max(0.0) as usize;
            let r = (p + 0.5).floor().min(f64::from(source) - 1.0) as usize;
            if l >= r {
                out.push(vec![(l, 65536)]);
                continue;
            }
            let b = ((p - l as f64 - 0.5) * 65536.0).round() as u32;
            out.push(vec![(l, 65536 - b), (l + 1, b)]);
        } else {
            let a = f64::from(i) * scale;
            let b = a + scale;
            let first = a.floor() as usize;
            let last = (b.floor() as usize).min(source as usize - 1);
            let mut weights = Vec::new();
            let mut remain = 65536i64;
            let mut error = 0.0;
            for j in first..last {
                let w = ((j as f64 + 1.0) / scale).min(f64::from(i) + 1.0)
                    - (j as f64 / scale).max(f64::from(i));
                let raw = ((w.max(0.0) + error) * 65536.0).round().max(0.0) as u32;
                weights.push((j, raw));
                remain -= i64::from(raw);
                error = w - f64::from(raw) / 65536.0;
            }
            if remain > 0 {
                weights.push((last, remain as u32));
            } else if let Some((_, w)) = weights.last_mut() {
                *w = (i64::from(*w) + remain).try_into().ok()?;
            }
            out.push(weights);
        }
    }
    Some(out)
}

struct Random(u32);

impl Random {
    fn next(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % end
    }
}

/// 알파를 포함한 네 채널의 값을 고르게 섞고, 넘침 경계인 255만의 행도 넣는다.
fn pixels(source: (u32, u32), random: &mut Random) -> Vec<u8> {
    let mut rgba = Vec::new();
    for y in 0..source.1 {
        for _ in 0..source.0 {
            for _ in 0..4 {
                let value = random.next(256) as u8;
                rgba.push(if y % 5 == 3 { 255 } else { value });
            }
        }
    }
    rgba
}

fn compare(label: &str, values: [f64; 8], source: (u32, u32), scale: f64, rgba: &[u8]) -> bool {
    let matrix = [scale, scale, 0.0, 0.0];
    let actual = resample_print_frame(values, rgba, source, matrix);
    let expected = reference(values, rgba, source, matrix);
    let (Some((pixels, window)), Some(expected)) = (&actual, &expected) else {
        assert_eq!(actual.is_some(), expected.is_some(), "{label}: 처리 범위");
        return false;
    };
    assert_eq!(
        *window,
        (expected.left, expected.top, expected.width, expected.height),
        "{label}: 장치 창"
    );
    assert!(*pixels == expected.rgba, "{label}: 표본 바이트");
    true
}

/// 600dpi 프레임. `clip`은 그림 오른쪽과 아래에서 잘라낼 몫(1이면 자르지 않음)이다.
fn frame(left: f64, top: f64, width: f64, height: f64, clip: (f64, f64)) -> [f64; 8] {
    [
        PAGE.0,
        PAGE.1,
        left,
        top,
        width,
        height,
        left + (width * clip.0).round(),
        top + (height * clip.1).round(),
    ]
}

#[test]
fn enlarged_reduced_and_clipped_frames_keep_every_byte() {
    let mut random = Random(0x9298);
    // 원본 화소, 600dpi 장치 폭·높이, 출력 배율.
    for (source, size, scale) in [
        ((320, 450), (3000.0, 4218.0), 1.0), // 축소와 확대가 섞이지 않는 확대
        ((1240, 877), (3000.0, 2000.0), 1.0), // 두 축 축소
        ((1240, 877), (3000.0, 2000.0), 1.5), // direct PDF의 144dpi 격자
        ((481, 641), (3006.0, 4006.0), 1.0), // 원본과 거의 같은 크기
        ((900, 40), (1200.0, 1500.0), 1.0),  // 가로 축소, 세로 확대
        ((40, 900), (1500.0, 1200.0), 2.0),  // 가로 확대, 세로 축소
        ((3, 2), (4000.0, 5000.0), 1.0),     // 이웃 표본을 고르는 큰 확대
        ((1, 1), (800.0, 800.0), 1.0),       // 1픽셀 원본
        ((1, 700), (12.0, 3000.0), 1.0),     // 1픽셀 폭
        ((700, 1), (3000.0, 12.0), 1.0),     // 1픽셀 높이
        ((600, 400), (5.0, 5.0), 1.0),       // 1픽셀 출력
    ] {
        let rgba = pixels(source, &mut random);
        for clip in [(1.0, 1.0), (0.4, 1.0), (1.0, 0.3), (0.55, 0.65)] {
            let label = format!("{source:?} -> {size:?} x{scale}, clip {clip:?}");
            assert!(
                compare(
                    &label,
                    frame(203.0, 307.0, size.0, size.1, clip),
                    source,
                    scale,
                    &rgba,
                ),
                "{label}: 재표본 대상"
            );
        }
    }
}

#[test]
fn random_frames_keep_every_byte() {
    let mut random = Random(0x536);
    let mut resampled = 0;
    for round in 0..160 {
        let source = (1 + random.next(160), 1 + random.next(160));
        let rgba = pixels(source, &mut random);
        let mut real = |end: u32| f64::from(random.next(end));
        let clip = (0.05 + real(951) / 1000.0, 0.05 + real(951) / 1000.0);
        // 쪽 위·왼쪽 바깥에서 시작하는 프레임도 포함한다.
        let values = frame(
            real(1500) - 300.0,
            real(1500) - 300.0,
            40.0 + real(2500),
            40.0 + real(2500),
            clip,
        );
        let scale = 0.5 + real(200) / 100.0;
        resampled += u32::from(compare(
            &format!("난수 {round}: {source:?} {values:?} x{scale}"),
            values,
            source,
            scale,
            &rgba,
        ));
    }
    assert!(
        resampled > 150,
        "대부분의 프레임이 실제로 표본화됐다: {resampled}"
    );
}

#[test]
fn saturated_samples_stay_saturated_and_oversized_sources_stay_rejected() {
    // 가중치 합이 65536을 넘으면 u32 누적과 8비트 변환이 255를 유지하지 못한다.
    for source in [(1234, 777), (97, 53), (2, 2)] {
        let rgba = vec![255u8; source.0 as usize * source.1 as usize * 4];
        let values = frame(11.0, 13.0, 2611.0, 1789.0, (1.0, 1.0));
        let (pixels, _) =
            resample_print_frame(values, &rgba, source, [1.0, 1.0, 0.0, 0.0]).unwrap();
        assert!(pixels.iter().all(|&value| value == 255), "{source:?}");
    }
    // 임시 표본의 한도는 읽는 행이 아니라 원본 전체 행으로 판정한다.
    let source = (2, 20_000);
    let rgba = vec![0u8; source.0 as usize * source.1 as usize * 4];
    let values = frame(0.0, 0.0, 9000.0, 9000.0, (1.0, 0.01));
    let matrix = [1.0, 1.0, 0.0, 0.0];
    assert!(reference(values, &rgba, source, matrix).is_none());
    assert!(resample_print_frame(values, &rgba, source, matrix).is_none());
}
