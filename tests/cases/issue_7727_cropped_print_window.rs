//! 창의 면적 기여·평행 이동·캐시 신원·범위 검증과 한컴 2020이 자른 BMP에 싣는 표본 범위.
//! 주석 갱신: 2027-01-01 02:51 KST (직전 변경 2026-12-07 22:30:49 KST a2969211f9).
//! 선행 동일 연산 출력: CBTA48쪽 Native 99.92121% / fresh WASM 99.92877%.
//! 원본 전204쪽 최저는 Native 96.23471% / WASM 96.23239%; 문서98% 완료 아님.
//! 생성 RGB의 원본 면적을 비교한다. runtime leaf를 직접 포함하며 복제 구현이나 원문 fixture를 만들지 않는다.
//! 근거: mydocs/pr/assets/issue7727/cropped-print-window-20261107/README.md.
#![cfg(not(target_arch = "wasm32"))]
// 절대 저장소 경로로 실제 연산을 포함하므로 자동 suite 재배정에도 상대 경로가 깨지지 않는다.
mod shared_crop {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/renderer/bitmap_raster/cropped_window.rs"
    ));
}
use shared_crop::{opaque_window_downsample, prepare, TransferredSpan};
use std::io::Cursor;
#[test]
fn issue_7727_fractional_source_window_keeps_the_independent_area_contribution() {
    let mut source = image::RgbImage::from_pixel(3, 2, image::Rgb([255; 3]));
    for y in 0..2 {
        source.put_pixel(0, y, image::Rgb([0; 3]));
    }
    let result = opaque_window_downsample(&source, 1, 1, [0.5, 0.0, 1.0, 2.0]);
    let expected = ((f64::from(source.get_pixel(0, 0)[0]) + f64::from(source.get_pixel(1, 0)[0]))
        / 2.0)
        .round() as u8;
    assert_eq!(result.get_pixel(0, 0).0, [expected; 3]);
}
#[test]
fn issue_7727_moving_the_same_source_window_preserves_its_samples() {
    let source = image::RgbImage::from_fn(12, 12, |x, y| {
        image::Rgb([(x * 17) as u8, (y * 19) as u8, ((x + y) * 9) as u8])
    });
    let mut shifted = image::RgbImage::from_pixel(15, 14, image::Rgb([255, 0, 255]));
    image::imageops::replace(&mut shifted, &source, 3, 2);
    assert_eq!(
        opaque_window_downsample(&source, 2, 2, [2.25, 1.5, 4.0, 4.0]),
        opaque_window_downsample(&shifted, 2, 2, [5.25, 3.5, 4.0, 4.0])
    );
}
fn encoded_halves() -> Vec<u8> {
    let source = image::RgbImage::from_fn(16, 16, |x, _| {
        image::Rgb(if x < 8 { [0; 3] } else { [255; 3] })
    });
    let mut output = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(source)
        .write_to(&mut output, image::ImageFormat::Png)
        .unwrap();
    output.into_inner()
}
#[test]
fn issue_7727_cache_keeps_different_windows_of_one_bitmap_distinct() {
    let bytes = encoded_halves();
    let left = prepare(&bytes, 2, 2, [2.0, 2.0, 4.0, 4.0]).unwrap();
    let right = prepare(&bytes, 2, 2, [10.0, 2.0, 4.0, 4.0]).unwrap();
    assert_ne!(left, right);
    assert!(image::load_from_memory(left.as_slice())
        .unwrap()
        .to_rgb8()
        .pixels()
        .all(|p| p.0 == [0; 3]));
    assert!(image::load_from_memory(right.as_slice())
        .unwrap()
        .to_rgb8()
        .pixels()
        .all(|p| p.0 == [255; 3]));
}
/// 원본 끝까지 닿는 창은 좌표 환산의 반올림으로 끝을 조금 넘을 수 있다. 실제로 밖을
/// 가리키는 창과 구분한다(#11275 79쪽: 28.92 + 511.08 > 540).
#[test]
fn issue_11275_window_ending_at_the_bitmap_edge_is_prepared() {
    let bytes = encoded_halves();
    let rounded = f64::from(15.92_f32) - 8.0;
    assert!(8.08 + rounded > 16.0);
    assert!(prepare(&bytes, 2, 2, [2.0, 8.08, 4.0, rounded]).is_some());
    assert!(prepare(&bytes, 2, 2, [2.0, 8.08, 4.0, 7.93]).is_none());
}
/// 독립 한컴 2020 Print가 자른 24비트 BMP를 실은 자리와 표본 수를 그대로 구한다.
/// 단위는 600 DPI 장치 좌표다. 창은 PDF 의 자르기 경로, 결과는 그림 개체의 행렬과 크기다.
#[test]
fn issue_11275_transferred_samples_match_the_hancom_pictures() {
    // (창 시작, 창 길이, 원본 시작, 원본 길이, 원본 크기) → (표본 시작·끝, 장치 시작·끝)
    let rows = [
        // 산림과학기술동향 66쪽, 79쪽 그림 셋
        (
            [3774., 2035.],
            [0., 564.8],
            565.,
            [0., 565.],
            [3774., 5809.],
        ),
        (
            [1069., 1684.],
            [378.133, 293.16],
            976.,
            [375., 674.],
            [1052., 2771.],
        ),
        (
            [4436., 1497.],
            [28.92, 511.08],
            540.,
            [26., 540.],
            [4428., 5933.],
        ),
        (
            [4453., 1494.],
            [27.307, 512.693],
            540.,
            [24., 540.],
            [4445., 5947.],
        ),
        // 농업직업교육 보고서 576쪽 그림 둘
        (
            [1181., 2022.],
            [417.787, 396.973],
            1080.,
            [415., 818.],
            [1166., 3219.],
        ),
        (
            [3574., 1973.],
            [406.907, 437.693],
            1080.,
            [404., 848.],
            [3561., 5561.],
        ),
        // 우편 노인돌봄 보고서 59쪽
        (
            [4871., 1124.],
            [16.835, 149.317],
            183.,
            [14., 169.],
            [4849., 6018.],
        ),
    ];
    for (window, crop, size, samples, device) in rows {
        let span = TransferredSpan::rows(window, crop, size, 1.0);
        assert_eq!((span.samples, span.device), (samples, device), "{crop:?}");
    }
    let columns = [
        (
            [1027., 3078.],
            [24.173, 619.827],
            644.,
            [0., 644.],
            [907., 4105.],
        ),
        (
            [777., 1685.],
            [25.987, 609.987],
            644.,
            [0., 644.],
            [705., 2484.],
        ),
        (
            [2599., 1633.],
            [35.707, 599.667],
            644.,
            [0., 644.],
            [2502., 4255.],
        ),
        (
            [714., 3532.],
            [31.52, 592.48],
            624.,
            [0., 624.],
            [526., 4246.],
        ),
        // 종이 왼쪽 밖의 14열은 싣지 않는다.
        (
            [1028., 2905.],
            [201.36, 528.413],
            865.,
            [14., 865.],
            [0., 4676.],
        ),
    ];
    for (window, crop, size, samples, device) in columns {
        let span = TransferredSpan::columns(window, crop, size, 1.0, 0.0);
        assert_eq!((span.samples, span.device), (samples, device), "{crop:?}");
    }
}
/// 축소 격자는 창이 아니라 실린 그림 전체가 정한다.
#[test]
fn issue_11275_visible_cells_use_the_grid_of_the_transferred_picture() {
    let span = TransferredSpan {
        samples: [4.0, 24.0],
        device: [2.4, 12.2],
    };
    // 3번째 칸부터 12번째 칸까지의 11칸이 표본 20개를 나눈다.
    let [start, length] = span.cells([5.0, 9.0]);
    assert!((start - (4.0 + 3.0 * 20.0 / 11.0)).abs() < 1e-9);
    assert!((length - 4.0 * 20.0 / 11.0).abs() < 1e-9);
}
/// 한 축만 확대되는 그림은 그 축에서 칸 중심의 앞뒤 두 표본을 거리로 잇는다.
/// 창 밖의 실린 표본도 창 가장자리 칸에 이어진다.
#[test]
fn issue_11275_enlarged_axis_joins_the_neighbouring_samples() {
    let source = image::RgbImage::from_fn(2, 3, |_, y| image::Rgb([(y * 100) as u8; 3]));
    let column = |window| {
        let result = opaque_window_downsample(&source, 1, 4, window);
        (0..4)
            .map(|y| result.get_pixel(0, y)[0])
            .collect::<Vec<_>>()
    };
    assert_eq!(column([0.0, 0.0, 2.0, 2.0]), [0, 25, 75, 125]);
    assert_eq!(column([0.0, 1.0, 2.0, 2.0]), [75, 125, 175, 200]);
}
#[test]
fn issue_7727_invalid_source_windows_are_not_prepared() {
    let bytes = encoded_halves();
    for window in [
        [-1.0, 2.0, 4.0, 4.0],
        [14.0, 2.0, 4.0, 4.0],
        [f64::NAN, 2.0, 4.0, 4.0],
    ] {
        assert!(prepare(&bytes, 2, 2, window).is_none());
    }
    assert!(prepare(&bytes, 0, 2, [2.0, 2.0, 4.0, 4.0]).is_none());
}
