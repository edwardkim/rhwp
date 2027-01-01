//! 관계형. Direct PDF는 배치한 그림의 원본 표본을 그대로 싣고 `raster_dpi`로 다시 표본화하지 않는다.
//! 주석 갱신 2027-01-01T09:19:43+09:00. 직전 파일 변경 2027-01-01T07:51:52+09:00 (d726da6ad8c780cd4dc954d932379546e9041f8c).
//!
//! 한컴 Print PDF는 전송한 그림을 원래 화소 수로 싣는다. 두 공개 문서는 그 PDF에서 읽은 그림
//! 크기와 비교한다. 합성 그림은 PDF 안의 화소 수·압축 형식·바이트를 원본과 비교한다. 색조·효과·
//! 4성분처럼 화소가 바뀌는 JPEG는 바뀐 화소를 다시 압축해 한 번만 싣는지 확인한다.
//! 큰 그림의 띠와 투명 PNG의 600dpi 마스크는 인쇄 전송의 계약이다. 같은 문서의 PDF가 그것 대신
//! 그림 한 장과 원본 알파를 싣는지는 저장소 샘플로 확인한다.
//! 실물 문서의 배치 좌표나 한컴 시각 일치율은 고정하지 않는다.
//! 합성 EXIF JPEG는 방향 값만 1로 고친 압축 바이트, 표시 창과 사분면의 색을 대조한다.
//! 그림 검사는 종전 태그 없는 Direct PDF를 사용한다. 접근성 태그는 issue_10643_tagged_pdf가 다룬다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use std::{
    collections::BTreeSet,
    io::{Cursor, Read},
};

use image::{Rgb, RgbImage, Rgba, RgbaImage};
use rhwp::{
    model::image::ImageEffect,
    native_host::runtime::{
        NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeConfig,
        NativeRuntimeOutput as Output, MAX_LIVE_PDF_BYTES,
    },
    paint::{LayerNode, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile},
    renderer::{
        layer_renderer::RasterRenderOptions,
        pdf::layer_trees_to_pdf,
        render_tree::{BoundingBox, ImageNode},
        skia::SkiaLayerRenderer,
    },
};

/// 회색 JPEG 정규화에 걸리지 않는 색상 경사.
fn color(x: u32, y: u32, width: u32, height: u32) -> [u8; 3] {
    [
        (x * 255 / width) as u8,
        (y * 255 / height) as u8,
        if (x / 7 + y / 5) % 2 == 0 { 40 } else { 200 },
    ]
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let pixels = RgbImage::from_fn(width, height, |x, y| Rgb(color(x, y, width, height)));
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 85)
        .encode_image(&pixels)
        .unwrap();
    bytes
}

/// 휘도 한 성분만 있는 JPEG.
fn gray_jpeg(width: u32, height: u32) -> Vec<u8> {
    let pixels = image::GrayImage::from_fn(width, height, |x, y| {
        image::Luma([(x * 200 / width + y * 55 / height) as u8])
    });
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 85)
        .encode_image(&pixels)
        .unwrap();
    bytes
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let pixels = RgbaImage::from_fn(width, height, |x, y| {
        let [r, g, b] = color(x, y, width, height);
        Rgba([r, g, b, 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    pixels
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn page(bounds: BoundingBox, image: ImageNode) -> PageLayerTree {
    PageLayerTree::with_profile(
        200.0,
        200.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 200.0, 200.0),
            None,
            vec![PaintOp::image(bounds, image, None)],
        ),
        RenderProfile::Print,
    )
}

fn picture(data: Vec<u8>) -> ImageNode {
    ImageNode::new(1, Some(data))
}

struct Stream<'a> {
    dictionary: String,
    data: &'a [u8],
}

impl Stream<'_> {
    fn number(&self, key: &str) -> Option<u32> {
        let (_, rest) = self.dictionary.split_once(&format!("{key} "))?;
        rest.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    }

    fn size(&self) -> (u32, u32) {
        (
            self.number("/Width").unwrap(),
            self.number("/Height").unwrap(),
        )
    }

    fn is_jpeg(&self) -> bool {
        self.dictionary.contains("/DCTDecode")
    }

    fn inflated(&self) -> Vec<u8> {
        if !self.dictionary.contains("/FlateDecode") {
            return self.data.to_vec();
        }
        let mut output = Vec::new();
        flate2::read::ZlibDecoder::new(self.data)
            .read_to_end(&mut output)
            .unwrap();
        output
    }
}

fn find(bytes: &[u8], pattern: &[u8]) -> Option<usize> {
    bytes.windows(pattern.len()).position(|w| w == pattern)
}

/// 이 테스트가 만든 PDF의 스트림을 사전의 길이만큼 순서대로 읽는다.
fn streams(pdf: &[u8]) -> Vec<Stream<'_>> {
    let mut output = Vec::new();
    let mut rest = pdf;
    while let Some(start) = find(rest, b" 0 obj\n") {
        let object = &rest[start + 7..];
        let end = find(object, b"endobj").unwrap();
        rest = &object[end + 6..];
        let Some(header) = find(object, b">> stream\n").filter(|&header| header < end) else {
            continue;
        };
        let mut stream = Stream {
            dictionary: String::from_utf8_lossy(&object[..header]).into_owned(),
            data: &[],
        };
        let length = stream.number("/Length").unwrap() as usize;
        let data = &object[header + 10..];
        stream.data = &data[..length];
        // 압축 바이트 안의 우연한 "endobj"는 건너뛴다.
        rest = &data[length..];
        output.push(stream);
    }
    output
}

fn export(pages: &[PageLayerTree]) -> Vec<u8> {
    layer_trees_to_pdf(pages).unwrap()
}

/// 그림 객체. 알파 마스크도 회색 그림이지만 JPEG로 압축하지 않는다.
fn is_picture(stream: &Stream) -> bool {
    stream.dictionary.contains("/Subtype /Image")
        && (stream.is_jpeg() || !stream.dictionary.contains("/DeviceGray"))
}

/// PDF에 실린 유일한 그림.
fn only_picture(pdf: &[u8]) -> Stream<'_> {
    let mut pictures: Vec<_> = streams(pdf).into_iter().filter(is_picture).collect();
    assert_eq!(pictures.len(), 1, "그림 하나를 한 번만 싣는다");
    pictures.remove(0)
}

/// 쪽 내용 스트림. ICC 프로파일과 글꼴 자료, 비트맵 글리프를 놓는 Type3 절차(`d0`)는 제외한다.
fn content(pdf: &[u8]) -> String {
    streams(pdf)
        .into_iter()
        .filter(|stream| !stream.dictionary.contains("/Subtype"))
        .map(|stream| stream.inflated())
        .filter(|data| data.is_ascii())
        .map(|data| String::from_utf8(data).unwrap())
        .filter(|content| content.contains(" re\n") || content.contains(" Do\n"))
        .filter(|content| !content.contains(" d0\n"))
        .collect()
}

/// 쪽 내용 스트림의 클립 사각형(px). Skia는 `x y w h re`와 `W n`을 이어 쓰며,
/// 좌표 단위는 기본 `raster_dpi` 144의 장치 화소다.
fn clips(pdf: &[u8]) -> Vec<[f64; 4]> {
    let content = content(pdf);
    let words: Vec<_> = content.split_whitespace().collect();
    words
        .windows(6)
        .filter(|w| w[4] == "re" && w[5].starts_with('W'))
        .map(|w| std::array::from_fn(|i| w[i].parse::<f64>().unwrap() * 96.0 / 144.0))
        .collect()
}

/// 쪽 내용 스트림에서 그림을 놓은 사각형(px)을 그린 순서대로 읽는다. Skia는 회전하지 않은 그림마다
/// `w 0 0 -h x y+h cm`과 `/Xn Do`를 쓴다.
fn placements(pdf: &[u8]) -> Vec<[f64; 4]> {
    let content = content(pdf);
    let words: Vec<_> = content.split_whitespace().collect();
    let mut matrix = None;
    let mut output = Vec::new();
    for (at, word) in words.iter().enumerate() {
        match *word {
            "cm" => {
                matrix = Some(std::array::from_fn::<f64, 6, _>(|i| {
                    words[at - 6 + i].parse::<f64>().unwrap() * 96.0 / 144.0
                }))
            }
            "Do" => {
                let [width, _, _, height, x, bottom] = matrix.unwrap();
                output.push([x, bottom + height, width, -height]);
            }
            _ => {}
        }
    }
    output
}

/// 유일한 그림이 쪽의 `(x, y)` px에 보여 주는 화소.
fn shown_pixel(pdf: &[u8], x: f64, y: f64) -> [u8; 3] {
    let stored = only_picture(pdf);
    let (width, height) = stored.size();
    let pixels = if stored.is_jpeg() {
        image::load_from_memory(stored.data)
            .unwrap()
            .into_rgb8()
            .into_raw()
    } else {
        stored.inflated()
    };
    let [left, top, w, h] = placements(pdf)[0];
    let column = ((x - left) / w * f64::from(width)) as usize;
    let row = ((y - top) / h * f64::from(height)) as usize;
    let at = (row * width as usize + column) * 3;
    pixels[at..at + 3].try_into().unwrap()
}

/// 배율 1의 인쇄 래스터 쪽이 `(x, y)` px에 그린 화소.
fn raster_pixel(tree: &PageLayerTree, x: usize, y: usize) -> [u8; 3] {
    let raster = SkiaLayerRenderer::new()
        .render_pixels_with_options(tree, RasterRenderOptions::default())
        .unwrap();
    let at = y * raster.stride + x * 4;
    raster.bytes[at..at + 3].try_into().unwrap()
}

fn close(left: [u8; 3], right: [u8; 3]) -> bool {
    left.iter().zip(right).all(|(a, b)| a.abs_diff(b) <= 24)
}

/// JPEG의 SOI 뒤에 APPn 구획을 넣는다.
fn with_segment(mut data: Vec<u8>, marker: u8, payload: &[u8]) -> Vec<u8> {
    let length = u16::try_from(payload.len() + 2).unwrap().to_be_bytes();
    let segment = [&[0xff, marker], &length[..], payload].concat();
    data.splice(2..2, segment);
    data
}

/// EXIF 방향을 넣은 JPEG. 1은 그대로, 3은 180도, 6은 시계 방향 90도다.
fn with_exif_orientation(data: Vec<u8>, orientation: u8) -> Vec<u8> {
    with_padded_exif(data, orientation, 0)
}

/// 식별자 `Exif\0` 뒤의 채움 바이트까지 정한 JPEG. 디코더는 이 값을 보지 않고 방향을 읽는다.
fn with_padded_exif(data: Vec<u8>, orientation: u8, pad: u8) -> Vec<u8> {
    let mut exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01".to_vec();
    exif[5] = pad;
    exif.extend_from_slice(&[0, orientation, 0, 0, 0, 0, 0, 0]);
    with_segment(data, 0xe1, &exif)
}

/// JFIF 표시를 Adobe 변환 0으로 바꿔 같은 성분을 RGB로 읽게 한 JPEG.
fn rgb_coded(mut data: Vec<u8>) -> Vec<u8> {
    assert_eq!(&data[2..11], b"\xff\xe0\x00\x10JFIF\0");
    data.splice(2..20, *b"\xff\xee\x00\x0eAdobe\x00\x64\0\0\0\0\0");
    data
}

/// 네 사분면의 색이 다른 480×480 JPEG. 방향을 잘못 읽으면 다른 색이 온다. 사진처럼 다시 압축하도록
/// 사분면마다 옅은 경사를 둔다.
fn quadrants(gray: bool) -> Vec<u8> {
    let pixels = RgbImage::from_fn(480, 480, |x, y| {
        let quadrant = usize::from(x >= 240) + usize::from(y >= 240) * 2;
        let (dx, dy) = ((x % 240 / 10) as u8, (y % 240 / 10) as u8);
        if gray {
            return Rgb([[10, 70, 130, 190][quadrant] + dx / 2 + dy; 3]);
        }
        let [r, g, b] = [[220, 30, 30], [30, 200, 30], [30, 60, 220], [220, 210, 40]][quadrant];
        Rgb([r + dx, g + dy, b])
    });
    let mut data = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 95)
        .encode_image(&pixels)
        .unwrap();
    data
}

/// 창의 네 경계가 화소 경계에 놓이도록 가운데 절반을 자른다.
fn cropped_to_middle(data: Vec<u8>) -> ImageNode {
    let mut image = picture(data);
    image.original_size_hu = Some((6000, 4000));
    image.crop = Some((1500, 1000, 4500, 3000));
    image
}

#[test]
fn placed_jpegs_keep_their_compressed_bytes_at_low_and_high_resolution() {
    // 배치 크기 기준 96ppi와 800ppi. 종전에는 800ppi 그림을 144ppi로 줄여 무손실로 저장했다.
    // 래스터 쪽이 PNG로 정규화하는 회색 JPEG도 화소가 같으므로 원본 바이트를 싣는다.
    for (source, size) in [((150, 90), (150.0, 90.0)), ((1200, 720), (144.0, 86.4))] {
        for data in [jpeg(source.0, source.1), gray_jpeg(source.0, source.1)] {
            let bounds = BoundingBox::new(20.3, 30.7, size.0, size.1);
            let tree = page(bounds, picture(data.clone()));
            let pdf = export(std::slice::from_ref(&tree));
            let stored = only_picture(&pdf);
            assert_eq!(stored.size(), source);
            assert!(stored.is_jpeg(), "{}", stored.dictionary);
            assert!(stored.data == data, "원본 JPEG 바이트");
        }
    }
}

/// 배치 그림의 화소 수. 한컴과 Skia의 PDF 모두 `/Width N`과 `/Height N`을 이어 쓴다.
/// 두 문서의 그림은 불투명하다. 마스크가 있는 그림은 글꼴의 비트맵 글리프이므로 제외한다.
fn picture_sizes(pdf: &[u8]) -> BTreeSet<(u32, u32)> {
    let text = String::from_utf8_lossy(pdf);
    text.split("/Subtype /Image\n")
        .skip(1)
        .filter_map(|rest| rest.split_once(">>"))
        .filter(|(dictionary, _)| {
            !dictionary.contains("/SMask") && !dictionary.contains("/DeviceGray")
        })
        .map(|(dictionary, _)| {
            let number = |key| {
                let (_, rest) = dictionary.split_once(key).unwrap();
                rest.split_whitespace().next().unwrap().parse().unwrap()
            };
            (number("/Width "), number("/Height "))
        })
        .collect()
}

fn read(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn documents_store_the_same_picture_sizes_as_the_hancom_print() {
    for name in ["math-001", "hy-001"] {
        let core =
            rhwp::DocumentCore::from_bytes(&read(&format!("samples/hwpx/{name}.hwpx"))).unwrap();
        let pages: Vec<_> = (0..core.page_count()).collect();
        let pdf = core.render_pages_pdf_direct_native(&pages).unwrap();
        let print = picture_sizes(&read(&format!("pdf/hwpx/{name}.pdf")));
        assert!(!print.is_empty(), "{name}: 한컴 Print의 그림");
        assert_eq!(picture_sizes(&pdf), print, "{name}");
    }
}

#[test]
fn same_picture_at_different_places_is_stored_once() {
    // 8쪽과 9쪽은 `image1.jpg`(52×85) 하나를 서로 다른 자리에 일곱 번씩 놓는다.
    // 인쇄 배치 프레임이 그림 바이트에 남으면 자리마다 다른 그림으로 취급한다.
    let core = rhwp::DocumentCore::from_bytes(&read("samples/hwpx_sample2.hwpx")).unwrap();
    let pdf = core.render_pages_pdf_direct_native(&[7, 8]).unwrap();
    let copies = streams(&pdf)
        .iter()
        .filter(|stream| is_picture(stream) && stream.size() == (52, 85))
        .count();
    assert_eq!(copies, 1);
}

/// 실행 중인 편집기의 PDF 내보내기. 저장하지 않은 문서를 worker가 기록한다.
fn live_export(data: Vec<u8>, page: u32) -> Vec<u8> {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig::default()).unwrap();
    let mut complete = |command| {
        let request = runtime.try_submit(command).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        loop {
            if let Some(completion) = runtime.try_recv().unwrap() {
                assert_eq!(completion.request_id, request);
                return completion.result.unwrap();
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    let Output::Info(info) = complete(Command::Open {
        replace: None,
        bytes: data,
        password: None,
        pdf_layout: None,
    }) else {
        panic!("문서 정보");
    };
    let Output::ExportedPdf { bytes, .. } = complete(Command::ExportPdf {
        target: info.target(),
        font_generation: 0,
        first_page: page,
        page_count: 1,
        max_output_bytes: MAX_LIVE_PDF_BYTES,
        tagged: false,
    }) else {
        panic!("PDF");
    };
    bytes.to_vec()
}

#[test]
fn large_picture_is_drawn_as_one_object_without_inner_edges() {
    fn images(node: &LayerNode) -> usize {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children.iter().map(images).sum(),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                images(child)
            }
            LayerNodeKind::Leaf { ops } => ops
                .iter()
                .filter(|op| matches!(op, PaintOp::Image { .. }))
                .count(),
        }
    }
    // 인쇄 전송은 1 Mi 화소가 넘는 그림을 나눈다. 띠를 소수 위치에 이어 놓으면 PDF 뷰어가 띠마다
    // 가장자리를 다듬어 경계에 바탕이 비친다. 앞 문서의 원본은 JPEG, 뒤 문서의 원본은 PNG다.
    for (path, page) in [
        (
            "samples/semanticist21-20261123/jpeg-exif-original-photo.hwpx",
            0,
        ),
        ("samples/nars-mediation-conference/notice.hwp", 1),
    ] {
        let data = read(path);
        let core = rhwp::DocumentCore::from_bytes(&data).unwrap();
        let print = core
            .build_page_layer_tree_shared_with_profile(page, RenderProfile::Print)
            .unwrap();
        let exported = core.render_pages_pdf_direct_native(&[page]).unwrap();
        for (name, pdf) in [
            ("문서", exported),
            ("실행 중인 편집기", live_export(data, page)),
        ] {
            let placed = placements(&pdf);
            assert!(
                placed.len() < images(&print.root),
                "{path} {name}: 인쇄 tree의 띠를 그대로 놓았다 {placed:?}"
            );
            for (at, upper) in placed.iter().enumerate() {
                assert!(
                    placed.iter().skip(at + 1).all(|lower| {
                        (upper[0] - lower[0]).abs() > 0.01
                            || (upper[2] - lower[2]).abs() > 0.01
                            || (upper[1] + upper[3] - lower[1]).abs() > 0.01
                    }),
                    "{path} {name}: 이어 놓은 그림 조각 {placed:?}"
                );
            }
            let stored = streams(&pdf)
                .iter()
                .filter(|stream| is_picture(stream))
                .map(|stream| u64::from(stream.size().0) * u64::from(stream.size().1))
                .max()
                .unwrap();
            assert!(stored > 1 << 20, "{path} {name}: 나누지 않은 화소 수");
        }
    }
}

#[test]
fn soft_transparency_keeps_the_original_pixels_and_alpha_once() {
    // 첫 쪽의 로고는 자른 투명 PNG, 다섯 쪽의 같은 자리에 있는 로고는 자르지 않은 투명 PNG다. 인쇄
    // 전송은 뒤의 로고를 쪽마다 600dpi로 키우고 이진 마스크를 새로 만든다.
    let core = rhwp::DocumentCore::from_bytes(&read(
        "samples/issue9026/press_release_repeated_hidden_end.hwpx",
    ))
    .unwrap();
    let logos: Vec<_> = (0..)
        .map_while(|index| core.get_bin_data(index))
        .filter(|data| data.starts_with(b"\x89PNG"))
        .map(|data| image::load_from_memory(&data).unwrap().into_rgba8())
        .filter(|pixels| pixels.pixels().any(|pixel| (1..255).contains(&pixel[3])))
        .collect();
    assert_eq!(logos.len(), 2, "연속 알파 PNG");
    let pages: Vec<_> = (0..core.page_count()).collect();
    let pdf = core.render_pages_pdf_direct_native(&pages).unwrap();
    let streams = streams(&pdf);
    let whole: Vec<_> = logos
        .iter()
        .filter(|logo| {
            streams.iter().any(|stream| {
                stream.dictionary.contains("/SMask") && stream.size() == logo.dimensions()
            })
        })
        .collect();
    assert_eq!(whole.len(), 1, "자르지 않은 로고의 원본 화소");
    let (pictures, masks): (Vec<_>, Vec<_>) = streams
        .iter()
        .filter(|stream| {
            stream.dictionary.contains("/Subtype /Image") && stream.size() == whole[0].dimensions()
        })
        .partition(|stream| is_picture(stream));
    assert_eq!(pictures.len(), 1, "그림은 한 번만 싣는다");
    assert_eq!(masks.len(), 1);
    let alpha: Vec<u8> = whole[0].pixels().map(|pixel| pixel[3]).collect();
    assert!(masks[0].inflated() == alpha, "원본 알파");
}

#[test]
fn translucent_picture_shows_the_same_part_as_the_print_page() {
    // 1×1 반투명 PNG를 크게 펼친 문서. 한컴 Print는 원본 픽셀 간격의 쪽 격자에서 그리기 시작해 그림 틀의
    // 왼쪽과 위를 비운다(`pdf/issue7535/g3_0927-2024.pdf`). 원본 화소를 틀 전체에 놓으면 그만큼 커진다.
    let core = rhwp::DocumentCore::from_bytes(&read("samples/issue7535/g3_0927.hwpx")).unwrap();
    let print = core
        .build_page_layer_tree_shared_with_profile(0, RenderProfile::Print)
        .unwrap();
    let raster = SkiaLayerRenderer::new()
        .render_pixels_with_options(&print, RasterRenderOptions::default())
        .unwrap();
    let yellow = |x: usize, y: usize| {
        let at = y * raster.stride + x * 4;
        close(
            raster.bytes[at..at + 3].try_into().unwrap(),
            [255, 255, 128],
        )
    };
    let (width, height) = (raster.width as usize, raster.height as usize);
    let shown = |inside: &dyn Fn(usize) -> bool, count: usize| {
        let first = (0..count).find(|&at| inside(at)).unwrap();
        let last = (0..count).rfind(|&at| inside(at)).unwrap();
        (first as f64, last as f64 + 1.0)
    };
    let (left, right) = shown(&|x| (0..height).any(|y| yellow(x, y)), width);
    let (top, bottom) = shown(&|y| (0..width).any(|x| yellow(x, y)), height);

    let pdf = core.render_pages_pdf_direct_native(&[0]).unwrap();
    assert_eq!(only_picture(&pdf).size(), (1, 1));
    let [x, y, ..] = placements(&pdf)[0];
    assert!(left > x + 1.0 && top > y + 1.0, "틀의 왼쪽과 위는 빈다");
    let clips = clips(&pdf);
    assert!(
        clips.iter().any(|&[x, y, width, height]| {
            [
                (x, left),
                (y, top),
                (x + width, right),
                (y + height, bottom),
            ]
            .iter()
            .all(|(clip, edge)| (clip - edge).abs() <= 1.0)
        }),
        "{clips:?} {left} {top} {right} {bottom}"
    );
}

#[test]
fn colour_filters_are_stored_once_for_every_placement() {
    // 색 필터를 배치마다 붙이면 Skia가 배치마다 새 화소를 만들어 쪽 수만큼 싣는다.
    for (format, data) in [("JPEG", jpeg(600, 400)), ("PNG", png(600, 400))] {
        for effect in [ImageEffect::GrayScale, ImageEffect::BlackWhite] {
            for (image, size) in [
                (picture(data.clone()), (600, 400)),
                (cropped_to_middle(data.clone()), (300, 200)),
            ] {
                let pages: Vec<_> = (0..3)
                    .map(|page_index| {
                        let mut image = image.clone();
                        image.effect = effect;
                        let y = 10.3 + f64::from(page_index) * 20.0;
                        page(BoundingBox::new(20.0, y, 150.0, 100.0), image)
                    })
                    .collect();
                let pdf = export(&pages);
                assert_eq!(only_picture(&pdf).size(), size, "{format} {effect:?}");
                // 이진화한 화소는 축소 방식에 따라 갈리므로 회색조만 래스터 쪽과 비교한다.
                if effect == ImageEffect::GrayScale {
                    let shown = shown_pixel(&pdf, 95.0, 60.3);
                    let expected = raster_pixel(&pages[0], 95, 60);
                    assert!(close(shown, expected), "{format}: {shown:?} {expected:?}");
                }
            }
        }
    }
}

#[test]
fn cropped_pictures_stored_as_pixels_keep_only_the_window_once() {
    // Skia는 RGB로 부호화한 JPEG의 압축 바이트를 싣지 않으므로 전체를 놓고 클립하면 가려진 화소까지
    // 무손실로 남는다.
    for (name, data) in [
        ("RGB JPEG", rgb_coded(jpeg(600, 400))),
        ("PNG", png(600, 400)),
    ] {
        // 같은 창을 다른 자리에 놓은 두 쪽. 원본 300×200을 180×120 px에 놓는다.
        let pages = [10.0, 30.0].map(|y| {
            page(
                BoundingBox::new(10.0, y, 180.0, 120.0),
                cropped_to_middle(data.clone()),
            )
        });
        let pdf = export(&pages);
        let stored = only_picture(&pdf);
        assert_eq!(stored.is_jpeg(), name != "PNG", "{name}");
        assert_eq!(stored.size(), (300, 200), "{name}: 보이는 화소만 싣는다");
        // 창의 왼쪽 위와 오른쪽 아래에서 무늬 칸의 안쪽을 비교한다.
        for (x, y) in [(22, 20), (177, 119)] {
            let shown = shown_pixel(&pdf, x as f64 + 0.5, y as f64 + 0.5);
            let expected = raster_pixel(&pages[0], x, y);
            assert!(
                close(shown, expected),
                "{name} ({x}, {y}): {shown:?} {expected:?}"
            );
        }
    }
}

#[test]
fn cropped_exif_jpeg_shows_the_part_on_the_raster_page() {
    // 한/글과 Skia는 배치 크기와 무관하게 저장된 화소 순서를 따른다.
    // 왼쪽 위 사분면 안쪽을 두 가지 축소율로 보여 주고, 원본 보존과 표시 영역을 따로 확인한다.
    for (gray, orientation, pad) in [
        (false, 3, 0),
        (false, 6, 0),
        (true, 3, 0),
        (true, 6, 0),
        (false, 6, 0xff),
        (true, 6, 0xff),
    ] {
        let data = quadrants(gray);
        let source = image::load_from_memory(&data).unwrap().into_rgb8();
        let upright = with_padded_exif(data.clone(), 1, pad);
        let mut image = picture(with_padded_exif(data, orientation, pad));
        image.original_size_hu = Some((6000, 6000));
        image.crop = Some((500, 500, 2500, 2500));
        for size in [60.0, 120.0] {
            let tree = page(BoundingBox::new(20.0, 20.0, size, size), image.clone());
            let pdf = export(std::slice::from_ref(&tree));
            let stored = only_picture(&pdf);
            assert!(stored.is_jpeg(), "{}", stored.dictionary);
            assert_eq!(stored.size(), source.dimensions());
            assert!(
                stored.data == upright,
                "회색 {gray} 방향 {orientation} 채움 {pad} 크기 {size}: 방향 외 JPEG 변경"
            );
            // 6000 HU 중 500..2500 HU는 원본 480화소 중 40..200이다.
            // 전체 그림의 폭은 창의 세 배이고 창 왼쪽과 위로 각각 창의 1/4만큼 더 그린다.
            let edge = 20.0 - size / 4.0;
            let span = size * 3.0;
            assert_eq!(placements(&pdf), [[edge, edge, span, span]]);
            assert!(clips(&pdf).contains(&[20.0, 20.0, size, size]));
            let center = 20.0 + size / 2.0;
            let shown = shown_pixel(&pdf, center, center);
            assert!(close(shown, source.get_pixel(120, 120).0));
            let expected = raster_pixel(&tree, center as usize, center as usize);
            assert!(
                close(shown, expected),
                "회색 {gray} {orientation} {pad} {size}: {shown:?} {expected:?}"
            );
        }
    }
}

#[test]
fn cut_off_gray_jpegs_are_stored_from_the_pixels_of_the_raster_page() {
    // 회색 정규화는 끝 표시가 없거나 뒤가 잘린 JPEG도 읽는다. PDF의 원본 검사는 그 바이트를 거부하므로
    // 원본 대신 정규화한 화소를 실어야 문서 전체의 내보내기가 실패하지 않는다.
    let data = quadrants(true);
    for (name, length) in [("끝 표시 없음", data.len() - 2), ("절반", data.len() / 2)] {
        let cut = picture(data[..length].to_vec());
        let mut cropped = cut.clone();
        cropped.original_size_hu = Some((6000, 6000));
        cropped.crop = Some((1500, 1500, 4500, 4500));
        let mut rotated = cut.clone();
        rotated.transform.rotation = 90.0;
        for (placement, image, size) in [
            ("전체", cut, 480),
            ("자름", cropped, 240),
            ("회전", rotated, 480),
        ] {
            let tree = page(BoundingBox::new(20.0, 20.0, 160.0, 160.0), image);
            let pdf = export(std::slice::from_ref(&tree));
            assert_eq!(
                only_picture(&pdf).size(),
                (size, size),
                "{name} {placement}"
            );
            if placement == "회전" {
                continue;
            }
            for (x, y) in [(60, 60), (140, 60), (60, 140), (140, 140)] {
                let shown = shown_pixel(&pdf, x as f64 + 0.5, y as f64 + 0.5);
                let expected = raster_pixel(&tree, x, y);
                assert!(
                    close(shown, expected),
                    "{name} {placement} ({x}, {y}): {shown:?} {expected:?}"
                );
            }
        }
    }
}

#[test]
fn gray_jpeg_keeps_its_bytes_whatever_was_placed_before_it() {
    // 그림 캐시의 키에는 배치할 때 붙는 회색조 필터가 없다. 필터를 쓴 배치가 먼저 와도 효과가 없는
    // 배치는 원본 바이트를 싣는다.
    let data = gray_jpeg(600, 400);
    for image in [picture(data.clone()), cropped_to_middle(data.clone())] {
        let mut filtered = image.clone();
        filtered.effect = ImageEffect::GrayScale;
        for images in [
            [image.clone(), filtered.clone()],
            [filtered.clone(), image.clone()],
        ] {
            let bounds = BoundingBox::new(40.0, 60.0, 90.0, 60.0);
            let pdf = export(&images.map(|image| page(bounds, image)));
            let pictures: Vec<_> = streams(&pdf).into_iter().filter(is_picture).collect();
            assert_eq!(pictures.len(), 2, "원본과 필터를 쓴 화소");
            assert!(
                pictures.iter().any(|stored| stored.data == data),
                "효과가 없는 배치의 원본 바이트"
            );
        }
    }
}

#[test]
fn repeated_large_jpeg_is_stored_once() {
    // 디코드한 화소(3000×2900×4)가 기본 그림 캐시 32MiB보다 커도 압축 원본은 보관한다.
    // 보관하지 못하면 쪽마다 다시 디코드해 확인하고 같은 바이트를 쪽 수만큼 싣는다.
    let data = jpeg(3000, 2900);
    let bounds = BoundingBox::new(0.0, 0.0, 200.0, 193.0);
    let pages: Vec<_> = (0..3)
        .map(|_| page(bounds, picture(data.clone())))
        .collect();
    let pdf = export(&pages);
    assert!(only_picture(&pdf).data == data);
}

#[test]
fn cropped_jpeg_keeps_its_bytes_inside_the_frame() {
    for data in [jpeg(600, 400), gray_jpeg(600, 400)] {
        let mut image = picture(data.clone());
        // 원본 6000×4000 HU 가운데 창. 창의 네 경계가 모두 화소 중간에 놓인다.
        image.original_size_hu = Some((6000, 4000));
        image.crop = Some((1505, 1005, 4495, 2995));
        let bounds = BoundingBox::new(40.0, 60.0, 90.0, 60.0);
        let pdf = export(&[page(bounds, image)]);
        let stored = only_picture(&pdf);
        assert_eq!(stored.size(), (600, 400));
        assert!(stored.data == data);
        assert!(
            clips(&pdf).contains(&[40.0, 60.0, 90.0, 60.0]),
            "가려진 부분은 그림 틀로 클립한다: {:?}",
            clips(&pdf)
        );
    }
}

#[test]
fn high_resolution_png_keeps_every_sample() {
    let bounds = BoundingBox::new(12.4, 8.6, 90.0, 60.0);
    let pdf = export(&[page(bounds, picture(png(900, 600)))]);
    let stored = only_picture(&pdf);
    assert_eq!(stored.size(), (900, 600));
    let expected: Vec<u8> = (0..600)
        .flat_map(|y| (0..900).flat_map(move |x| color(x, y, 900, 600)))
        .collect();
    assert!(stored.inflated() == expected, "원본 화소");

    let mut image = picture(png(900, 600));
    image.original_size_hu = Some((9000, 6000));
    image.crop = Some((1005, 2005, 3995, 3995));
    let bounds = BoundingBox::new(40.0, 60.0, 90.0, 60.0);
    let pdf = export(&[page(bounds, image)]);
    // 자른 비트맵은 창에 걸친 화소만 싣고, 경계의 반쪽 화소는 틀에서 자른다.
    assert_eq!(only_picture(&pdf).size(), (300, 200));
    assert!(clips(&pdf).contains(&[40.0, 60.0, 90.0, 60.0]));
}

/// 쪽의 사각형(px)에 보이는 성분별 평균. JPEG의 양자화 잡음은 칸마다 다르므로 넓은 칸을 비교한다.
fn mean(pixels: impl Iterator<Item = [u8; 3]>) -> [f64; 3] {
    let mut sums = [0u64; 3];
    let mut count = 0u64;
    for pixel in pixels {
        for (sum, value) in sums.iter_mut().zip(pixel) {
            *sum += u64::from(value);
        }
        count += 1;
    }
    sums.map(|sum| sum as f64 / count as f64)
}

#[test]
fn photographs_with_changed_pixels_are_compressed_again_and_stored_once() {
    // 사진의 화소를 무손실로 펼치면 원본 JPEG의 수십 배가 된다. 색조·회색조·부호화 때문에 원본
    // 바이트를 쓰지 못해도 같은 화소 수의 JPEG 하나로 싣는다. 가운데 절반을 자르면 그 창만 남는다.
    let gray = |image: &mut ImageNode| image.effect = ImageEffect::GrayScale;
    let bright = |image: &mut ImageNode| image.brightness = 20;
    let same = |_: &mut ImageNode| {};
    type Change<'a> = &'a dyn Fn(&mut ImageNode);
    // 회색 정규화가 색을 고칠 수 있는 표식이다. 표식이 없는 회색 JPEG는 원본 바이트를 싣는다.
    let photoshop = with_segment(gray_jpeg(300, 200), 0xed, b"Photoshop 3.0\0Adobe Photoshop");
    let profiled = with_segment(gray_jpeg(300, 200), 0xe2, b"ICC_PROFILE\0\x01\x01");
    let cases: [(&str, Vec<u8>, Change, bool); 8] = [
        ("회색조", jpeg(300, 200), &gray, true),
        ("밝기", jpeg(300, 200), &bright, false),
        ("회색조 RGB", rgb_coded(jpeg(300, 200)), &gray, true),
        ("RGB", rgb_coded(jpeg(300, 200)), &same, false),
        ("회색 JPEG", gray_jpeg(300, 200), &gray, true),
        ("회색 JPEG 밝기", gray_jpeg(300, 200), &bright, true),
        ("Photoshop 회색", photoshop, &same, true),
        ("ICC 회색", profiled, &same, true),
    ];
    for (name, data, change, is_gray) in cases {
        for (mut image, size) in [
            (picture(data.clone()), (300, 200)),
            (cropped_to_middle(data.clone()), (150, 100)),
        ] {
            change(&mut image);
            let pages = [20.0, 50.5, 80.3]
                .map(|y| page(BoundingBox::new(20.0, y, 150.0, 100.0), image.clone()));
            let pdf = export(&pages);
            let stored = only_picture(&pdf);
            assert!(stored.is_jpeg(), "{name}: {}", stored.dictionary);
            assert_eq!(stored.size(), size, "{name}: 화소 수");
            let decoded = image::load_from_memory(stored.data).unwrap();
            assert_eq!(
                decoded.color() == image::ColorType::L8,
                is_gray,
                "{name}: 회색 결과는 휘도만 싣는다"
            );
            assert_eq!(
                stored.dictionary.contains("/DeviceGray"),
                is_gray,
                "{name}: {}",
                stored.dictionary
            );

            // 첫 쪽의 가로세로를 5×5로 나눈 칸의 평균 색이 래스터 쪽과 4단계 안에서 같다. 경사 위에서
            // 래스터 쪽의 축소 표본 위치가 어긋난 몫까지 든 값이다.
            let decoded = decoded.into_rgb8();
            let raster = SkiaLayerRenderer::new()
                .render_pixels_with_options(&pages[0], RasterRenderOptions::default())
                .unwrap();
            for cell in 0..25u32 {
                let (column, row) = (cell % 5, cell / 5);
                let shown = mean((0..size.0 * size.1 / 25).map(|at| {
                    let width = size.0 / 5;
                    let (x, y) = (column * width + at % width, row * size.1 / 5 + at / width);
                    decoded.get_pixel(x, y).0
                }));
                let expected = mean((0..600usize).map(|at| {
                    let x = 20 + column as usize * 30 + at % 30;
                    let y = 20 + row as usize * 20 + at / 30;
                    let at = y * raster.stride + x * 4;
                    raster.bytes[at..at + 3].try_into().unwrap()
                }));
                assert!(
                    shown
                        .iter()
                        .zip(expected)
                        .all(|(a, b)| (a - b).abs() <= 4.0),
                    "{name} {size:?} ({column}, {row}): {shown:?} {expected:?}"
                );
            }
        }
    }
}

#[test]
fn lossless_and_binary_sources_are_not_compressed_as_jpeg() {
    // PNG 원본과 두 색뿐인 이진 효과는 무손실로 남는다.
    let bounds = BoundingBox::new(40.0, 60.0, 90.0, 60.0);
    for (data, effect) in [
        (png(600, 400), ImageEffect::GrayScale),
        (jpeg(600, 400), ImageEffect::BlackWhite),
        (png(600, 400), ImageEffect::Pattern8x8),
    ] {
        for mut image in [picture(data.clone()), cropped_to_middle(data.clone())] {
            image.effect = effect;
            let pdf = export(&[page(bounds, image)]);
            let stored = only_picture(&pdf);
            assert!(!stored.is_jpeg(), "{effect:?}: {}", stored.dictionary);
        }
    }
}

#[test]
fn four_component_jpeg_is_stored_as_rgb() {
    // PDF 뷰어마다 4성분 JPEG의 해석이 갈리므로 RGB로 바꾼 화소를 싣는다. 사진은 3성분 JPEG로, 색이
    // 하나뿐인 그림은 압축 잡음 없이 무손실로 싣는다.
    let cmyk = |pixels: Vec<u8>| {
        let mut data = Vec::new();
        jpeg_encoder::Encoder::new(&mut data, 85)
            .encode(&pixels, 600, 400, jpeg_encoder::ColorType::Cmyk)
            .unwrap();
        data
    };
    let photo = (0..400)
        .flat_map(|y| (0..600).map(move |x| color(x, y, 600, 400)))
        .flat_map(|[r, g, b]| [r, g, b, 10])
        .collect();
    let flat = [30, 90, 160, 10].repeat(600 * 400);
    let bounds = BoundingBox::new(40.0, 60.0, 90.0, 60.0);
    for (name, data, is_photo) in [("사진", cmyk(photo), true), ("단색", cmyk(flat), false)] {
        for (image, size) in [
            (picture(data.clone()), (600, 400)),
            (cropped_to_middle(data.clone()), (300, 200)),
        ] {
            let pdf = export(&[page(bounds, image)]);
            let stored = only_picture(&pdf);
            assert_eq!(stored.size(), size, "{name}");
            assert_eq!(stored.is_jpeg(), is_photo, "{name}: {}", stored.dictionary);
            if is_photo {
                let decoded = image::load_from_memory(stored.data).unwrap();
                assert_eq!(decoded.color(), image::ColorType::Rgb8, "{name}");
            } else {
                let length = (size.0 * size.1 * 3) as usize;
                assert_eq!(stored.inflated().len(), length, "{name}: RGB");
            }
        }
    }
}

#[test]
fn jpeg_orientation_agrees_with_the_raster_page() {
    // 두 배치 크기 모두 EXIF 방향을 해제한 PDF와 래스터 쪽의 모서리 색을 비교한다.
    let mut data = Vec::new();
    let pixels = RgbImage::from_fn(240, 120, |x, _| {
        Rgb(if x < 60 { [220, 30, 30] } else { [30, 60, 220] })
    });
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 95)
        .encode_image(&pixels)
        .unwrap();
    let data = with_exif_orientation(data, 6);
    for size in [120.0, 60.0] {
        let tree = page(
            BoundingBox::new(20.0, 20.0, size, size),
            picture(data.clone()),
        );
        let pdf = export(std::slice::from_ref(&tree));
        let (near, far) = (24, 15 + size as usize);
        for (corner, x, y) in [("오른쪽 위", far, near), ("왼쪽 아래", near, far)] {
            let expected = raster_pixel(&tree, x, y);
            let shown = shown_pixel(&pdf, x as f64 + 0.5, y as f64 + 0.5);
            assert!(
                close(shown, expected),
                "{size} {corner}: {shown:?} {expected:?}"
            );
        }
    }
}
