//! 관계형. 합성 입력으로 인쇄용 4색·대형 JPEG 전달과 WMF 안 EMF+ 재생을 검사한다 (#11263, #11287).
//! 주석 갱신: 2027-01-01 09:17 KST (직전 변경 2027-01-01 03:37 KST, `bd979b1c5a`)
//! 측정: 2027-01-01, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다. 합성 입력에는 실문서 일치율을
//! 적용하지 않으며, 아래는 같은 레코드와 사진이 든 공공 문서의 측정이다.
//! - `코로나19 관련 홍보자료 15종`(전체 23쪽) 전쪽 최저 99.63(21쪽) / 99.63(21쪽)
//! - `건설근로자 전자카드제 보도자료`(전체 4쪽) 전쪽 최저 99.54(3쪽) / 99.54(3쪽)
//! - `초강력레이저 연구과제 기획보고서`(전체 55쪽) 전쪽 최저 99.55(22쪽) / 99.53(22쪽)
//! - `vaccination-press-release.hwp`(전체 40쪽, #11287) 전쪽 최저 92.90(27쪽) / 94.11(27쪽),
//!   수정 전 Native 88.84(27쪽). 14쪽은 96.00 / 95.44이고 나머지 쪽은 모두 99.3 이상이다.
//!   두 쪽의 차이는 폭 1px 미만인 연한 회색 눈금선의 번짐이며 배치는 확대 판독으로 확인했다.
//!
//! 증거: `mydocs/pr/assets/issue_11262/`, `mydocs/pr/assets/issue_11287/`
//!
//! `tests/fixtures/issue11263/adobe-cmyk.jpg`는 잉크 양이 다른 36칸을 Pillow로 저장한 파일이다.
//! 기대 색은 Windows 기본 CMYK 프로필(RSWOP)을 LittleCMS로 적용한 값이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::paint::{LayerBuilder, LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageRenderTree, RenderNode, RenderNodeType,
};

/// 그림 하나를 인쇄 문맥에서 놓았을 때의 (놓인 자리, 전달한 바이트).
fn printed(image: ImageNode, bounds: BoundingBox) -> Vec<(BoundingBox, Vec<u8>)> {
    fn collect(node: &LayerNode, out: &mut Vec<(BoundingBox, Vec<u8>)>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                children.iter().for_each(|child| collect(child, out))
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out)
            }
            LayerNodeKind::Leaf { ops } => out.extend(ops.iter().filter_map(|op| {
                match op {
                    PaintOp::Image {
                        bbox,
                        image,
                        resolved,
                    } => Some((
                        *bbox,
                        resolved
                            .as_deref()
                            .map_or_else(
                                || image.data.clone(),
                                |payload| Some(payload.data.clone()),
                            )
                            .expect("그림 바이트"),
                    )),
                    _ => None,
                }
            })),
        }
    }
    let mut page = PageRenderTree::new(0, 595.28 / 0.75, 841.89 / 0.75);
    page.root
        .children
        .push(RenderNode::new(1, RenderNodeType::Image(image), bounds));
    let mut out = Vec::new();
    collect(
        &LayerBuilder::new(RenderProfile::Print).build(&page).root,
        &mut out,
    );
    out
}

/// 칸마다 RSWOP 프로필의 지각적 변환 결과(왼쪽 위부터 여섯 칸씩).
const SWOP: [[u8; 3]; 36] = [
    [255, 255, 255],
    [0, 159, 215],
    [232, 39, 131],
    [255, 241, 20],
    [67, 41, 116],
    [0, 150, 66],
    [229, 51, 44],
    [134, 203, 234],
    [244, 151, 188],
    [255, 247, 149],
    [144, 124, 174],
    [138, 195, 144],
    [243, 145, 115],
    [144, 121, 112],
    [86, 144, 158],
    [189, 97, 125],
    [196, 171, 94],
    [196, 177, 168],
    [178, 178, 178],
    [0, 113, 150],
    [157, 40, 96],
    [176, 166, 39],
    [48, 32, 82],
    [0, 106, 51],
    [151, 41, 36],
    [95, 141, 162],
    [166, 107, 132],
    [176, 171, 105],
    [103, 91, 123],
    [98, 137, 102],
    [164, 104, 84],
    [101, 88, 80],
    [66, 103, 111],
    [130, 73, 90],
    [135, 121, 70],
    [137, 127, 119],
];

#[test]
fn issue_11263_cmyk_jpeg_uses_press_inks_instead_of_a_product() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/issue11263/adobe-cmyk.jpg"),
    )
    .expect("견본");
    let images = printed(
        ImageNode::new(1, Some(bytes)),
        BoundingBox::new(50.0, 50.0, 96.0, 96.0),
    );
    assert_eq!(images.len(), 1);
    let pixels = image::load_from_memory(&images[0].1)
        .expect("인쇄 그림")
        .to_rgb8();
    assert_eq!(pixels.dimensions(), (96, 96));
    let mut total = 0;
    for (index, expected) in SWOP.iter().enumerate() {
        let (x, y) = (index as u32 % 6 * 16 + 8, index as u32 / 6 * 16 + 8);
        let actual = pixels.get_pixel(x, y).0;
        let error = (0..3)
            .map(|c| actual[c].abs_diff(expected[c]))
            .max()
            .unwrap();
        assert!(error <= 32, "{index}칸: {actual:?} (프로필 {expected:?})");
        total += u32::from(error);
    }
    assert!(total <= 36 * 8, "평균 오차 {}", f64::from(total) / 36.0);
}

fn photo(width: u32, height: u32) -> Vec<u8> {
    let pixels = image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([
            (x / 8 % 256) as u8,
            (y % 256) as u8,
            ((x / 32 + y) % 256) as u8,
        ])
    });
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 60)
        .encode_image(&pixels)
        .expect("JPEG");
    out
}

/// 인쇄 장치(600dpi)의 한 칸.
const DOT: f64 = 96.0 / 600.0 + 1e-6;

/// 띠의 행 수. 띠는 위에서 아래로 틈 없이 전체 자리를 덮는다.
fn band_rows(image: ImageNode, width: u32) -> Vec<u32> {
    let bounds = BoundingBox::new(40.0, 40.0, 600.0, 300.0);
    let bands = printed(image, bounds);
    let mut top = bounds.y;
    let mut rows = Vec::new();
    for (area, bytes) in &bands {
        assert!(
            (area.y - top).abs() <= DOT,
            "띠 사이의 틈·겹침: {bands:?}",
            bands = bands.iter().map(|(area, _)| *area).collect::<Vec<_>>()
        );
        assert!(
            (area.x - bounds.x).abs() <= DOT && (area.width - bounds.width).abs() <= 3.0 * DOT,
            "띠의 좌우: {area:?}"
        );
        top = area.y + area.height;
        let band = image::load_from_memory(bytes).expect("띠");
        assert_eq!(band.width(), width, "원본 폭을 유지한다");
        rows.push(band.height());
    }
    assert!(
        (top - bounds.y - bounds.height).abs() <= 3.0 * DOT,
        "전체 자리"
    );
    rows
}

/// 화면 디코드 한도(8192)보다 넓은 사진도 1 Mi 화소 이내의 띠로 나눠 보낸다.
#[test]
fn issue_11263_oversized_photo_is_sent_in_bands() {
    let image = ImageNode::new(1, Some(photo(8200, 256)));
    assert_eq!(band_rows(image, 8200), [86, 86, 84]);
}

/// 원본 전체를 가리키는 자르기가 있어도 같은 띠로 나눈다.
#[test]
fn issue_11263_full_window_crop_keeps_the_bands() {
    let bytes = photo(1400, 1000);
    let mut cropped = ImageNode::new(1, Some(bytes.clone()));
    // 끝이 원본보다 0.4표본 모자란 자르기.
    cropped.crop = Some((0, 0, 1400 * 75 - 30, 1000 * 75 - 30));
    cropped.original_size_hu = Some((1400 * 75, 1000 * 75));
    let whole = band_rows(ImageNode::new(1, Some(bytes)), 1400);
    assert_eq!(whole, [500, 500]);
    assert_eq!(band_rows(cropped, 1400), whole);
}

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn floats(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// EMF+ 레코드 하나.
fn plus(kind: u16, flags: u16, data: &[u8]) -> Vec<u8> {
    assert!(data.len().is_multiple_of(4));
    let mut out = [kind.to_le_bytes(), flags.to_le_bytes()].concat();
    out.extend(words(&[12 + data.len() as u32, data.len() as u32]));
    out.extend(data);
    out
}

/// EMF 레코드 하나.
fn gdi(kind: u32, data: &[u8]) -> Vec<u8> {
    let mut out = words(&[kind, 8 + data.len() as u32]);
    out.extend(data);
    out
}

fn comment(records: &[Vec<u8>]) -> Vec<u8> {
    let body = records.concat();
    let mut data = words(&[4 + body.len() as u32]);
    data.extend(b"EMF+");
    data.extend(body);
    gdi(70, &data)
}

fn text_out(x: u32, y: u32, text: &str) -> Vec<u8> {
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut data = words(&[0, 0, 200, 100, 1]);
    data.extend(floats(&[1.0, 1.0]));
    data.extend(words(&[x, y, text.len() as u32, 76, 0, 0, 0, 0, 0, 0]));
    data.extend(text.iter().flat_map(|unit| unit.to_le_bytes()));
    data.resize(data.len().next_multiple_of(4), 0);
    gdi(84, &data)
}

/// EMF를 `WMFC` 주석에 담은 200×100 WMF. `frame`은 EMF 머리의 0.01mm 크기다.
fn wmf(frame: [u32; 2], records: &[Vec<u8>]) -> Vec<u8> {
    let body = records.concat();
    let total = 108 + body.len() + 20;
    let mut header = words(&[0, 0, 200, 100, 0, 0, frame[0], frame[1]]);
    header.extend(b" EMF");
    header.extend(words(&[0x10000, total as u32, records.len() as u32 + 2, 0]));
    header.extend(words(&[0, 0, 0, 1920, 1080, 508, 286, 0, 0, 0]));
    header.resize(100, 0);
    let emf = [gdi(1, &header), body, gdi(14, &words(&[0, 16, 20]))].concat();
    assert_eq!(emf.len(), total);

    let half = |values: &[u16]| -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    };
    let mut out = words(&[0x9AC6_CDD7]);
    out.extend(half(&[0, 0, 0, 200, 100, 96, 0, 0]));
    let checksum = out
        .chunks_exact(2)
        .fold(0, |sum, pair| sum ^ u16::from_le_bytes([pair[0], pair[1]]));
    out.extend(half(&[checksum]));
    let start = out.len();
    out.extend(half(&[1, 9, 0x300, 0, 0, 0, 0, 0, 0]));
    out.extend(half(&[5, 0, 0x020B, 0, 0])); // SetWindowOrg
    out.extend(half(&[5, 0, 0x020C, 100, 200])); // SetWindowExt
    let count = 34 + emf.len();
    out.extend(words(&[(10 + count) as u32 / 2]));
    out.extend(half(&[0x0626, 0x000F, count as u16]));
    out.extend(b"WMFC");
    out.extend(words(&[1, 0x10000]));
    out.extend(half(&[0]));
    out.extend(words(&[0, 1, emf.len() as u32, 0, emf.len() as u32]));
    out.extend(emf);
    out.extend(half(&[3, 0, 0]));
    let size = ((out.len() - start) / 2) as u32;
    out[start + 6..start + 10].copy_from_slice(&size.to_le_bytes());
    out
}

const RECT: u32 = 0x1000_0000;
const RED: u32 = 0xFFFF_0000;

/// 표준 EMF+ 머리와 끝 사이에 `drawing`을 넣은 그림의 인쇄 SVG.
fn svg(drawing: &[Vec<u8>]) -> String {
    framed_svg([5000, 2500], drawing)
}

fn framed_svg(frame: [u32; 2], drawing: &[Vec<u8>]) -> String {
    let mut records = vec![comment(&[plus(
        0x4001,
        1,
        &words(&[0xDBC0_1002, 1, 96, 96]),
    )])];
    records.extend_from_slice(drawing);
    records.push(comment(&[plus(0x4002, 0, &[])]));
    let images = printed(
        ImageNode::new(1, Some(wmf(frame, &records))),
        BoundingBox::new(50.0, 50.0, 200.0, 100.0),
    );
    assert_eq!(images.len(), 1);
    String::from_utf8(images[0].1.clone()).expect("SVG")
}

fn fill_rect(area: [f32; 4]) -> Vec<u8> {
    plus(0x400A, 0x8000, &[words(&[RED, 1]), floats(&area)].concat())
}

fn region(parts: &[Vec<u8>]) -> Vec<u8> {
    [
        words(&[0xDBC0_1002, parts.len() as u32 - 1]),
        parts.concat(),
    ]
    .concat()
}

fn number(node: roxmltree::Node<'_, '_>, name: &str) -> f64 {
    node.attribute(name)
        .unwrap_or_else(|| panic!("{name}"))
        .parse()
        .expect("숫자")
}

/// 교집합 영역은 사각형마다 클립 하나로, 나눠 적은 객체는 이어 붙여 읽는다.
#[test]
fn issue_11263_emf_plus_reads_intersected_and_continued_regions() {
    let object = region(&[
        words(&[1]),
        [words(&[RECT]), floats(&[10.0, 10.0, 80.0, 60.0])].concat(),
        [words(&[RECT]), floats(&[30.0, 20.0, 100.0, 70.0])].concat(),
    ]);
    let whole = vec![plus(0x4008, 0x0401, &object)];
    let total = words(&[object.len() as u32]);
    let split = object
        .chunks(20)
        .map(|part| plus(0x4008, 0x8401, &[total.clone(), part.to_vec()].concat()))
        .collect::<Vec<_>>();
    assert!(split.len() > 1, "두 조각 이상");
    let draw = |object: Vec<Vec<u8>>| {
        let mut records = object;
        records.push(plus(0x4034, 1, &[]));
        records.push(fill_rect([0.0, 0.0, 200.0, 100.0]));
        svg(&[comment(&records)])
    };
    let (whole, split) = (draw(whole), draw(split));
    assert_eq!(whole, split, "조각의 수와 관계없는 같은 그림");
    let doc = roxmltree::Document::parse(&whole).expect("SVG");
    let clips: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("clipPath"))
        .collect();
    assert_eq!(clips.len(), 2, "사각형마다 클립 하나");
    let filled = doc
        .descendants()
        .filter(|node| node.attribute("fill") == Some("#ff0000"))
        .collect::<Vec<_>>();
    assert_eq!(filled.len(), 1);
    let applied = filled[0]
        .ancestors()
        .filter_map(|node| node.attribute("clip-path"))
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(applied.len(), 2, "두 사각형이 모두 걸린다");
}

/// GetDC 뒤의 GDI 글자는 EMF+ 도형 위에 순서대로 그린다.
#[test]
fn issue_11263_device_text_after_get_dc_is_kept_with_the_shapes() {
    let out = svg(&[
        comment(&[fill_rect([20.0, 10.0, 40.0, 30.0]), plus(0x4004, 0, &[])]),
        gdi(24, &words(&[0x0000_FF00])),
        text_out(25, 30, "비율 12%"),
        comment(&[fill_rect([90.0, 10.0, 40.0, 30.0])]),
    ]);
    let doc = roxmltree::Document::parse(&out).expect("SVG");
    let drawn: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text") || node.attribute("fill") == Some("#ff0000"))
        .map(|node| node.has_tag_name("text"))
        .collect();
    assert_eq!(drawn, [false, true, false], "도형·글자·도형의 순서");
    let text = doc
        .descendants()
        .find(|node| node.has_tag_name("text"))
        .unwrap();
    let words: String = text
        .descendants()
        .filter(|node| node.is_text())
        .filter_map(|node| node.text())
        .collect();
    assert_eq!(words, "비율 12%");
    assert_eq!(text.attribute("fill"), Some("rgb(0,255,0)"));
    assert_eq!(number(text, "x"), 25.0);
}

/// GetDC 구간에 글자가 아닌 GDI 그림이 있으면 EMF+만 그려 내용을 잃지 않는다.
#[test]
fn issue_11263_other_device_drawing_returns_to_the_whole_picture() {
    let out = svg(&[
        comment(&[fill_rect([20.0, 10.0, 40.0, 30.0]), plus(0x4004, 0, &[])]),
        gdi(43, &words(&[90, 10, 130, 40])),
    ]);
    assert!(
        !out.contains("#ff0000"),
        "일부만 그린 EMF+를 쓰지 않는다: {out}"
    );
}

/// Half·HighQuality 화소 이동은 그 뒤의 도형만 반 픽셀 옮긴다.
#[test]
fn issue_11263_pixel_offset_moves_following_shapes_by_half_a_pixel() {
    let out = svg(&[comment(&[
        fill_rect([20.0, 10.0, 40.0, 30.0]),
        plus(0x4022, 4, &[]),
        fill_rect([20.0, 10.0, 40.0, 30.0]),
        plus(0x4022, 3, &[]),
        fill_rect([20.0, 10.0, 40.0, 30.0]),
    ])]);
    let doc = roxmltree::Document::parse(&out).expect("SVG");
    let moved: Vec<_> = doc
        .descendants()
        .filter(|node| node.attribute("fill") == Some("#ff0000"))
        .map(|node| {
            let transform = node
                .parent_element()
                .unwrap()
                .attribute("transform")
                .unwrap();
            let values: Vec<f64> = transform
                .trim_start_matches("matrix(")
                .trim_end_matches(')')
                .split([' ', ','])
                .filter(|part| !part.is_empty())
                .map(|part| part.parse().expect("행렬"))
                .collect();
            (values[4], values[5])
        })
        .collect();
    assert_eq!(moved, [(0.0, 0.0), (-0.5, -0.5), (0.0, 0.0)]);
}

/// 폭 8인 펜으로 (20, 50)에서 (120, 50)까지 그은 선의 인쇄 경로들.
fn stroked(flags: u32, options: &[u32]) -> Vec<(String, f64, String, Vec<f64>)> {
    let path = [
        words(&[0xDBC0_1002, 2, 0]),
        floats(&[20.0, 50.0, 120.0, 50.0]),
        vec![0, 1, 0, 0],
    ]
    .concat();
    let pen = [
        words(&[0xDBC0_1002, 0, flags, 0]),
        floats(&[8.0]),
        words(options),
        words(&[0xDBC0_1002, 0, RED]),
    ]
    .concat();
    let out = svg(&[comment(&[
        plus(0x4008, 0x0300, &path),
        plus(0x4008, 0x0201, &pen),
        plus(0x4015, 0, &words(&[1])),
    ])]);
    let doc = roxmltree::Document::parse(&out).expect("SVG");
    doc.descendants()
        .filter(|node| node.attribute("stroke") == Some("#ff0000"))
        .map(|node| {
            (
                node.attribute("d").unwrap().trim().to_owned(),
                number(node, "stroke-width"),
                node.attribute("stroke-linecap").unwrap().to_owned(),
                node.attribute("stroke-dasharray")
                    .unwrap_or_default()
                    .split_whitespace()
                    .map(|part| part.parse().expect("토막"))
                    .collect(),
            )
        })
        .collect()
}

/// 겹선 펜은 폭을 나눈 띠마다 선 하나로 그린다. 가운데는 비어 있다.
#[test]
fn issue_11287_compound_pen_draws_each_band() {
    let [low, high] = [1.0f32 / 3.0, 2.0 / 3.0].map(f32::to_bits);
    let lines = stroked(
        0x0400 | 0x40,
        &[2, 4, 0.0f32.to_bits(), low, high, 1.0f32.to_bits()],
    );
    assert_eq!(lines.len(), 2);
    let mut edges = Vec::new();
    for (path, width, _, dash) in &lines {
        assert!(dash.is_empty());
        let points: Vec<Vec<f64>> = path
            .trim_start_matches('M')
            .split('L')
            .map(|point| {
                point
                    .split_whitespace()
                    .map(|part| part.parse().expect("좌표"))
                    .collect()
            })
            .collect();
        assert_eq!((points[0][0], points[1][0]), (20.0, 120.0));
        assert_eq!(points[0][1], points[1][1]);
        edges.extend([points[0][1] - width / 2.0, points[0][1] + width / 2.0]);
    }
    edges.sort_by(f64::total_cmp);
    for (edge, expected) in edges
        .iter()
        .zip([46.0, 46.0 + 8.0 / 3.0, 54.0 - 8.0 / 3.0, 54.0])
    {
        assert!((edge - expected).abs() < 1e-3, "{edges:?}");
    }
}

/// 둥근 토막 끝은 EMF+의 토막 길이 안에 든다. 평평한 토막은 길이를 그대로 쓴다.
#[test]
fn issue_11287_round_dash_caps_stay_inside_the_dash() {
    for length in [1.0f32, 3.0] {
        let pattern = [2, length.to_bits(), 1.0f32.to_bits()];
        let round = stroked(0x0100 | 0x40, &[&[2][..], &pattern].concat());
        let (_, width, cap, dash) = &round[0];
        assert_eq!((round.len(), cap.as_str(), dash.len()), (1, "round", 2));
        let painted = dash[0] + width;
        assert!((painted - 8.0 * f64::from(length)).abs() < 0.1, "{dash:?}");
        assert!((dash[1] - width - 8.0).abs() < 0.1, "{dash:?}");

        let flat = stroked(0x0100, &pattern);
        assert_eq!(flat[0].2, "butt");
        assert_eq!(flat[0].3, [8.0 * f64::from(length), 8.0]);
    }
}

/// 그림 상자에는 EMF Frame의 장치 픽셀을 올림한 크기가 맞는다.
#[test]
fn issue_11287_frame_is_rounded_up_to_device_pixels() {
    // 1920px/508mm, 1080px/286mm 장치에서 200px·100px는 52.917mm·26.481mm다.
    for (frame, expected) in [
        ([5291, 2648], "0 0 200 100"),
        ([5292, 2649], "0 0 201 101"),
        ([5000, 2500], "0 0 200 100"),
    ] {
        let out = framed_svg(frame, &[comment(&[fill_rect([0.0, 0.0, 9.0, 9.0])])]);
        let doc = roxmltree::Document::parse(&out).expect("SVG");
        assert_eq!(
            doc.root_element().attribute("viewBox"),
            Some(expected),
            "{frame:?}"
        );
    }
}
