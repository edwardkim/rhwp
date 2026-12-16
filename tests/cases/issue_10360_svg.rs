//! 관계형. SVG 그림의 실제 data URI와 연속 재생 시 인코딩 결과의 공유를 검사한다.
//! 근거 mydocs/working/task_m100_10360_stage3.md. 주석 갱신 2026-12-16T19:07:33+09:00.
//! 직전 파일 커밋 2026-12-16T11:01:40+09:00 (`bff0c5e2481`).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rhwp::renderer::{svg::SvgRenderer, Renderer};
use std::fmt::Write as _;
use std::sync::Arc;

mod image_uri {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/renderer/svg/image_uri.rs"
    ));
}

#[test]
fn repeated_images_share_one_encoding_until_the_final_bytes_or_mime_change() {
    let mut cache = image_uri::ImageUris::default();
    let mut data = vec![0, 1, 2, 3, 4];
    let first = cache.encode("image/png", &data);
    assert_eq!(first.as_str(), "data:image/png;base64,AAECAwQ=");
    for _ in 0..8 {
        let copy = data.clone();
        assert!(Arc::ptr_eq(&first, &cache.encode("image/png", &copy)));
    }
    data[4] = 5;
    let edited = cache.encode("image/png", &data);
    assert_eq!(edited.as_str(), "data:image/png;base64,AAECAwU=");
    let renamed = cache.encode("image/jpeg", &data);
    assert_eq!(renamed.as_str(), "data:image/jpeg;base64,AAECAwU=");
    cache.clear();
    assert!(!Arc::ptr_eq(&renamed, &cache.encode("image/jpeg", &data)));
}

#[test]
fn retained_bytes_include_the_source_and_reserved_exports_keep_no_entry() {
    let mut cache = image_uri::ImageUris::default();
    // 원본 2 MiB와 인코딩 결과는 각각 4 MiB 미만이나 합계는 상한을 넘는다.
    let large = vec![3; 2 * 1024 * 1024];
    let first = cache.encode("image/png", &large);
    assert!(!Arc::ptr_eq(&first, &cache.encode("image/png", &large)));
    let small = cache.encode("image/png", &[3]);
    cache.disable();
    cache.clear();
    let next = cache.encode("image/png", &[3]);
    assert!(!Arc::ptr_eq(&small, &next));
    assert!(!Arc::ptr_eq(&next, &cache.encode("image/png", &[3])));
}

#[test]
fn image_reuse_preserves_every_inline_href_and_placement_byte() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(30.0, 10.0);
    let mut expected = renderer.output().to_owned();
    let mut gif = STANDARD
        .decode("R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==")
        .unwrap();
    for x in [0, 10, 20] {
        if x == 20 {
            gif[13] = 255; // 같은 버퍼의 첫 팔레트 항목만 바꾼다.
        }
        renderer.draw_image(&gif, f64::from(x), 0.0, 10.0, 10.0);
        writeln!(
            expected,
            "<image x=\"{x}\" y=\"0\" width=\"10\" height=\"10\" preserveAspectRatio=\"none\" href=\"data:image/gif;base64,{}\"/>",
            STANDARD.encode(&gif)
        )
        .unwrap();
    }
    renderer.end_page();
    expected.push_str("</svg>\n");
    assert_eq!(renderer.output(), expected);
}
