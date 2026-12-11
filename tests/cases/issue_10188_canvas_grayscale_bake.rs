//! 고정형 — canvas 출력이 밝기·대비 없는 회색조·흑백 그림을 한컴 가중치(0.299/0.587/0.114)로 픽셀 확정하는지 독립 계산값과 대조한다.
//! 주석 갱신: 2026-12-11 10:20 KST
//!
//! 원본: `samples/issue10185/split_picture_continuation.hwp` 2쪽의 회색조 BMP 그림(밝기·대비 0).
//! 수정 전 WASM canvas 는 이 그림을 CSS `grayscale(100%)`(BT.709 가중치 0.2126/0.7152/0.0722)로
//! 그려 SVG·Skia·한컴보다 밝았다(그림 영역 평균 203.9, 한컴 PDF 195.8). 수정 후 canvas 는
//! `effect_baked_picture_bytes` 가 확정한 픽셀을 그린다.
//!
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --dpi 96`, 엔진 2020 Print PDF
//! `pdf/issue10185/split_picture_continuation-hancom2020.pdf`(2쪽) 대비 `silhouette_raw_match_percent`.
//! - 2쪽: Native 99.99 / fresh WASM 수정 전 95.07 → 수정 후 99.99
//! - 전체 2쪽 = 한컴 2쪽, 전쪽 최저 Native 99.99 · fresh WASM 99.99
//! - 증거: `mydocs/pr/assets/issue_10185/{native,wasm}/split_picture_continuation_silhouette.tsv`
//!
//! 기대값은 구현과 독립적으로 ITU-R BT.601 가중 합(정수 내림)과 128 문턱값으로 계산한다.

use rhwp::model::image::ImageEffect;
use rhwp::renderer::image_resolver::effect_baked_picture_bytes;
use std::io::Cursor;

fn png(pixels: &[[u8; 3]]) -> Vec<u8> {
    let mut image = image::RgbaImage::new(pixels.len() as u32, 1);
    for (x, rgb) in pixels.iter().enumerate() {
        image.put_pixel(x as u32, 0, image::Rgba([rgb[0], rgb[1], rgb[2], 255]));
    }
    let mut out = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

fn decoded(data: &[u8]) -> Vec<[u8; 3]> {
    image::load_from_memory(data)
        .unwrap()
        .to_rgba8()
        .pixels()
        .map(|p| [p[0], p[1], p[2]])
        .collect()
}

#[test]
fn plain_grayscale_uses_hancom_weights_for_canvas() {
    // CSS grayscale() 의 BT.709 가중치였다면 청록 계열이 더 밝아진다.
    let pixels = [[180u8, 220, 230], [255, 0, 0], [0, 0, 255]];
    let baked = effect_baked_picture_bytes(&png(&pixels), ImageEffect::GrayScale, 0, 0)
        .expect("밝기·대비 없는 회색조도 픽셀로 확정");
    let expected: Vec<[u8; 3]> = pixels
        .iter()
        .map(|&[r, g, b]| {
            let gray =
                ((299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)) / 1000) as u8;
            [gray; 3]
        })
        .collect();
    assert_eq!(decoded(&baked), expected);
}

#[test]
fn plain_black_white_thresholds_the_hancom_gray() {
    let source = png(&[[129, 129, 129], [128, 128, 128], [0, 255, 0]]);
    let baked = effect_baked_picture_bytes(&source, ImageEffect::BlackWhite, 0, 0)
        .expect("밝기·대비 없는 흑백도 픽셀로 확정");
    assert_eq!(decoded(&baked), vec![[255; 3], [0; 3], [255; 3]]);
}

#[test]
fn real_picture_without_adjustment_keeps_the_original_bytes() {
    let source = png(&[[10, 20, 30]]);
    assert!(effect_baked_picture_bytes(&source, ImageEffect::RealPic, 0, 0).is_none());
}
