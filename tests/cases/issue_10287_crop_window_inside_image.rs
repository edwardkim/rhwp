//! 관계형: imgDim 없는 그림(HWP5·HWPX)의 자르기 창은 디코딩 그림 안에 있어야 한다 (#10287).
//! 고정형: 쪽수(한컴 2020 Print 와 같은 3쪽·1쪽).
//! 주석 갱신 2026-12-17 16:21 KST(새 파일).
//!
//! 측정 2026-12-17, 96 DPI 전쪽 `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣).
//! 한컴·Windows 글꼴을 Native·fresh WASM, 수정 전·후에 똑같이 공급했다.
//!
//! - `unmunsan-ch5-p17.hwp`(원본 17쪽 발췌, 3쪽): 대상 3쪽 Native 99.57, fresh WASM 99.58.
//!   수정 전 Native 92.82. 전쪽 최저는 1쪽 Native 96.63, fresh WASM 96.66 이며 수정 전과
//!   같다. 머리말 「05」의 Arial Black 을 공급하지 못한 글꼴 차이다(그 숫자를 가리면 99.83).
//! - `service-badge-2959703.hwpx`(1쪽): Native 99.98, fresh WASM 99.98. 수정 전 Native 92.68.
//!
//! 증거: `mydocs/pr/assets/issue_10287/{native,wasm,base-native}`, 기준 PDF `pdf/issue10287/`
//! (한컴 2020 11.0.0.9172 Print).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|value| value.parse().expect("number"))
        .collect()
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let start = tag.find(&format!(" {name}=\"")).expect("attribute") + name.len() + 3;
    &tag[start..start + tag[start..].find('"').expect("quote")]
}

/// 자르기 있는 그림의 (그려진 x, 자르기 창 x·y·폭·높이, 디코딩 그림 폭·높이).
fn cropped_pictures(svg: &str) -> Vec<(f64, [f64; 4], [f64; 2])> {
    svg.split("<svg ")
        .skip(1)
        .filter_map(|part| {
            let nested = format!(" {}", &part[..part.find('>')?]);
            let image = &part[part.find("<image ")?..];
            let image = &image[..image.len().min(200)];
            if !nested.contains(" viewBox=") || !nested.contains(" preserveAspectRatio=\"none\"") {
                return None;
            }
            let view = numbers(attribute(&nested, "viewBox"));
            let size = |name| attribute(image, name).parse::<f64>().expect("size");
            Some((
                attribute(&nested, "x").parse().expect("x"),
                [view[0], view[1], view[2], view[3]],
                [size("width"), size("height")],
            ))
        })
        .collect()
}

/// `page` 쪽에서 자르기 있는 그림을 모두 꺼내고, 창이 그림 안에 있는지 먼저 확인한다.
fn pictures_inside_image(sample: &str, pages: u32, page: u32) -> Vec<(f64, [f64; 4], [f64; 2])> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("open");
    assert_eq!(core.page_count(), pages, "한컴 2020 Print 와 같은 쪽수");
    let pictures = cropped_pictures(&core.render_page_svg_native(page).expect("svg"));
    for (x, [left, top, width, height], [image_width, image_height]) in &pictures {
        assert!(
            *left >= 0.0
                && *top >= 0.0
                && left + width <= image_width + 1.0
                && top + height <= image_height + 1.0,
            "x={x} 그림의 자르기 창 ({left}, {top}, {width}, {height}) 이 \
             {image_width}x{image_height} 그림 안에 있어야 한다"
        );
    }
    pictures
}

/// 위만 0 에서 시작하고 좌우·아래가 잘린 그림. 저장 자르기의 가로세로비를 지킨다.
fn assert_left_right_bottom_crop(
    pictures: &[(f64, [f64; 4], [f64; 2])],
    image_size: [f64; 2],
    crop: (f64, f64, f64, f64),
) {
    let (_, [left, top, width, height], image) = pictures
        .iter()
        .find(|(_, _, image)| *image == image_size)
        .expect("자르기 있는 그림");
    assert_eq!(*top, 0.0);
    assert!(*left > 0.0 && left + width < image[0], "좌우가 잘린다");
    assert!(*height < image[1], "아래도 잘린다");
    let stored = (crop.2 - crop.0) / (crop.3 - crop.1);
    assert!((width / height - stored).abs() < 1e-6);
}

#[test]
fn labelling_diagram_crop_stays_inside_the_image() {
    let pictures = pictures_inside_image("samples/issue10287/unmunsan-ch5-p17.hwp", 3, 2);
    assert_left_right_bottom_crop(
        &pictures,
        [1550.0, 1632.0],
        (2400.0, 0.0, 115_155.0, 116_537.0),
    );
}

#[test]
fn flag_badge_crop_stays_inside_the_image() {
    let pictures = pictures_inside_image("samples/issue10287/service-badge-2959703.hwpx", 1, 0);
    assert_left_right_bottom_crop(&pictures, [598.0, 720.0], (647.0, 0.0, 31_057.0, 20_462.0));
}
