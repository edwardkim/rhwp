//! 관계형(띠의 이어짐·그림 짝의 합성) — WMF 의 XOR 그러데이션 띠와 투명 그림 짝(#11083).
//! 주석 갱신: 2026-12-29 14:45 KST
//!
//! 측정일 2026-12-29, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 PR #11117 의 0c94890e67 Native 다. 전체 12쪽으로 한컴과 같다.
//!
//! - `samples/issue11083/task_order.hwp`(공개 과업지시서)
//!   ↔ `pdf/issue11083/task_order-2020.pdf`:
//!   8쪽 수정 전 96.17, 수정 후 Native 99.20, fresh WASM 99.21
//! - 전쪽 최저는 Native 98.95, fresh WASM 99.05 다(둘 다 5쪽이고 수정 전에도 98.95 였다).
//!
//! 증거: `mydocs/pr/assets/issue_11083/{devel,native,wasm}/task_order_silhouette.tsv`
use base64::Engine;
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};
use std::collections::BTreeSet;

fn to_svg(bytes: &[u8]) -> String {
    let bytes = WMFConverter::new(bytes, SVGPlayer::new())
        .run()
        .expect("WMF 변환은 성공해야 한다");
    String::from_utf8(bytes).expect("SVG 는 UTF-8 이다")
}

/// `XOR` 관용구를 도형으로 자른 묶음마다 (도형 수, 띠의 모양과 색)을 준다.
fn clipped_gradients(svg: &str) -> Vec<(usize, Vec<String>)> {
    let xml = roxmltree::Document::parse(svg).expect("변환 SVG");
    xml.descendants()
        .filter(|node| {
            node.has_tag_name("clipPath")
                && node
                    .attribute("id")
                    .is_some_and(|id| id.starts_with("rop_xor_clip"))
        })
        .map(|clip| {
            let url = format!("url(#{})", clip.attribute("id").unwrap());
            let bands = xml
                .descendants()
                .filter(|node| node.attribute("clip-path") == Some(url.as_str()))
                .map(|node| {
                    ["points", "x", "y", "width", "height", "fill"]
                        .map(|name| node.attribute(name).unwrap_or_default())
                        .join("|")
                })
                .collect();
            let shapes = clip.children().filter(|node| node.is_element()).count();
            (shapes, bands)
        })
        .collect()
}

/// 원본 WMF 레코드를 직접 센 값과 대조한다. `BIN0001`은 `PATINVERT` 사각형 56개 묶음이 12번,
/// `BIN0002`는 `R2_XORPEN` 다각형 6,948개가 여는 묶음과 닫는 묶음 30쌍으로 적혀 있다.
/// 짝마다 띠 한 벌만 도형 모양으로 잘려 남아야 한다.
#[test]
fn issue_11083_document_gradients_are_clipped_to_their_shapes() {
    let input = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue11083/task_order.hwp"),
    )
    .expect("원본 HWP");
    let document = rhwp::parser::parse_hwp(&input).expect("원본 파싱");
    for (id, gradients, bands) in [(1, 6, 336), (2, 30, 3474)] {
        let image = document
            .bin_data_content
            .iter()
            .find(|data| data.id == id && data.extension.eq_ignore_ascii_case("wmf"))
            .expect("원본 WMF 그림");
        let found = clipped_gradients(&to_svg(&image.data.load()));
        assert_eq!(found.len(), gradients, "BIN{id:04}: 그라데이션 묶음 수");
        assert_eq!(
            found.iter().map(|(_, bands)| bands.len()).sum::<usize>(),
            bands,
            "BIN{id:04}: 닫는 묶음을 뺀 띠 수"
        );
        for (shapes, bands) in &found {
            assert!(*shapes > 0, "BIN{id:04}: 자르는 도형 보존");
            assert_eq!(
                bands.iter().collect::<BTreeSet<_>>().len(),
                bands.len(),
                "BIN{id:04}: 같은 띠를 두 번 칠하지 않는다"
            );
        }
    }
}

/// `BIN0002`에는 `META_STRETCHDIB`로 같은 자리에 이어 찍는 `SRCPAINT`·`SRCAND` 그림 짝이 13개,
/// `SRCCOPY` 그림이 12개 있다. 짝은 모두 바탕이 비치는 그림 하나로 남아야 한다. 둘을 불투명하게
/// 겹치면 그림 둘레에 사각 테두리가 보인다.
#[test]
fn issue_11083_stretchdib_mask_pairs_become_one_transparent_picture() {
    let input = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue11083/task_order.hwp"),
    )
    .expect("원본 HWP");
    let document = rhwp::parser::parse_hwp(&input).expect("원본 파싱");
    let image = document
        .bin_data_content
        .iter()
        .find(|data| data.id == 2)
        .expect("원본 WMF 그림");
    let svg = to_svg(&image.data.load());
    let xml = roxmltree::Document::parse(&svg).expect("변환 SVG");
    let placed = xml
        .descendants()
        .filter(|node| {
            (node.has_tag_name("image") || node.has_tag_name("use"))
                && node.attribute("x").is_some()
        })
        .collect::<Vec<_>>();
    assert_eq!(placed.len(), 13 + 12, "짝마다 그림 하나");
    let transparent = placed
        .iter()
        .filter(|node| {
            let source = node.attribute("href").expect("그림 자료");
            let source = source.strip_prefix('#').map_or(source, |id| {
                xml.descendants()
                    .find(|node| node.attribute("id") == Some(id))
                    .and_then(|node| node.attribute("href"))
                    .expect("함께 쓰는 그림")
            });
            let png = base64::engine::general_purpose::STANDARD
                .decode(source.strip_prefix("data:image/png;base64,").expect("PNG"))
                .expect("base64");
            let pixels = image::load_from_memory(&png).expect("PNG").to_rgba8();
            pixels.get_pixel(0, 0)[3] == 0
        })
        .count();
    assert_eq!(transparent, 13, "짝을 합친 그림의 모서리는 바탕이 비친다");
}

const PATINVERT: u32 = 0x005A_0049;

fn record(func: u16, params: &[i16]) -> Vec<u8> {
    let mut bytes = (3 + params.len() as u32).to_le_bytes().to_vec();
    bytes.extend(func.to_le_bytes());
    bytes.extend(params.iter().flat_map(|value| value.to_le_bytes()));
    bytes
}

/// 단색 브러시를 골라 `[왼쪽, 위, 너비, 높이]` 사각형을 `PATINVERT`로 칠한다.
fn invert_band(brush: i16, [x, y, width, height]: [i16; 4]) -> Vec<u8> {
    let rop = [PATINVERT as u16 as i16, (PATINVERT >> 16) as i16];
    [
        record(0x012D, &[brush]),
        record(0x0940, &[rop[0], rop[1], 0, 0, 0, height, width, y, x]),
    ]
    .concat()
}

/// 여는 띠 묶음, 검은 삼각형, 닫는 띠 묶음을 차례로 적은 그림이다.
fn masked_picture(open: &[u8], close: &[u8]) -> String {
    let mut bytes = 0x9AC6_CDD7_u32.to_le_bytes().to_vec();
    for value in [0i16, 0, 0, 100, 100, 96, 0, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [1i16, 9, 0x0300, 0, 0, 8, 0, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    // 색이 다른 브러시 둘, 검정 브러시, 빈 펜이다.
    bytes.extend(record(0x02FC, &[0, 0x2010, 0x0030, 0]));
    bytes.extend(record(0x02FC, &[0, 0x5040, 0x0060, 0]));
    bytes.extend(record(0x02FC, &[0, 0, 0, 0]));
    bytes.extend(record(0x02FA, &[5, 0, 0, 0, 0]));
    bytes.extend(record(0x012D, &[3]));
    bytes.extend(open);
    bytes.extend(record(0x012D, &[2]));
    bytes.extend(record(0x0324, &[3, 10, 10, 50, 10, 10, 50]));
    bytes.extend(close);
    bytes.extend(record(0, &[]));
    to_svg(&bytes)
}

fn picture(open: &[[i16; 4]], close: &[[i16; 4]]) -> String {
    let encode = |bands: &[[i16; 4]]| {
        bands
            .iter()
            .enumerate()
            .flat_map(|(i, b)| invert_band(i as i16 % 2, *b))
            .collect::<Vec<_>>()
    };
    masked_picture(&encode(open), &encode(close))
}

/// 빗금 방향의 XOR 띠를 그린 뒤 검정 마스크용 COPYPEN으로 되돌린다.
fn slanted_bands(bands: &[[i16; 8]]) -> Vec<u8> {
    let mut bytes = record(0x0104, &[7]);
    for (i, points) in bands.iter().enumerate() {
        bytes.extend(record(0x012D, &[i as i16 % 2]));
        bytes.extend(record(0x0324, &[&[4][..], points].concat()));
    }
    bytes.extend(record(0x0104, &[13]));
    bytes
}

#[test]
fn issue_11083_slanted_xor_bands_share_edges_but_not_painted_area() {
    // 평행사변형의 외접 사각형은 겹치지만 실제 띠는 맞닿는다. 마지막 띠의 높이는 0이다.
    let bands = [
        [10, 20, 60, 10, 60, 30, 10, 40],
        [10, 40, 60, 30, 60, 50, 10, 60],
        [10, 60, 60, 50, 60, 50, 10, 60],
    ];
    let open = slanted_bands(&bands);
    let svg = masked_picture(&open, &open);
    let found = clipped_gradients(&svg);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].0, found[0].1.len()), (1, bands.len()));
    // 첫 띠 위로 나온 삼각형 꼭짓점은 XOR 색이 닿지 않으므로 원래 검정이 남는다.
    let xml = roxmltree::Document::parse(&svg).unwrap();
    assert!(xml
        .root_element()
        .children()
        .any(|node| node.has_tag_name("polygon") && node.attribute("fill") == Some("#000000")));

    // 직전 그림자의 마지막 XOR 사각형은 이 마스크의 띠가 아니다.
    let shadow = slanted_bands(&[[12, 12, 72, 12, 72, 48, 12, 48]]);
    let adjacent = [shadow, open.clone()].concat();
    let svg = masked_picture(&adjacent, &open);
    assert_eq!(clipped_gradients(&svg), found);
    let xml = roxmltree::Document::parse(&svg).unwrap();
    let shadows = xml.root_element().children().filter(|node| {
        node.attribute("points") == Some("12,12 72,12 72,48 12,48")
            && node.attribute("clip-path").is_none()
    });
    assert_eq!(shadows.count(), 1);

    for invalid in [
        [10, 39, 60, 29, 60, 50, 10, 60], // 한 단위 겹침
        [10, 41, 60, 31, 60, 50, 10, 60], // 한 단위 틈
        [10, 40, 60, 30, 60, 51, 10, 60], // 기울기가 달라짐
        [10, 40, 60, 30, 60, 20, 10, 30], // 역방향 겹침
    ] {
        let other = slanted_bands(&[bands[0], invalid]);
        assert!(clipped_gradients(&masked_picture(&other, &other)).is_empty());
    }
    let empty = slanted_bands(&[bands[2], bands[2]]);
    assert!(clipped_gradients(&masked_picture(&empty, &empty)).is_empty());
    let short = slanted_bands(&bands[..2]);
    assert!(clipped_gradients(&masked_picture(&open, &short)).is_empty());
    assert!(clipped_gradients(&masked_picture(&adjacent, &short)).is_empty());
}

/// 네 변의 띠와 가운데 사각형이 겹치지 않고 외곽을 채우는 틀이다.
const FRAME: [[i16; 4]; 5] = [
    [10, 10, 10, 40],
    [40, 10, 10, 40],
    [20, 10, 20, 10],
    [20, 40, 20, 10],
    [20, 20, 20, 20],
];

#[test]
fn issue_11083_frame_bands_are_clipped_and_the_next_opening_run_stays() {
    let svg = picture(&FRAME, &FRAME);
    let found = clipped_gradients(&svg);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].0, found[0].1.len()), (1, FRAME.len()));
    // 맞닿은 띠의 경계를 흐리면 축소 출력에서 띠 사이로 아래 색이 비친다.
    let xml = roxmltree::Document::parse(&svg).unwrap();
    assert!(xml
        .descendants()
        .filter(|node| node.attribute("clip-path").is_some())
        .all(|node| node.attribute("shape-rendering") == Some("crispEdges")));

    // 닫는 묶음 뒤에 이어진 다른 띠는 앞 그라데이션에 들어가지 않는다.
    let mut close = FRAME.to_vec();
    close.push([60, 60, 5, 5]);
    let svg = picture(&FRAME, &close);
    let found = clipped_gradients(&svg);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1.len(), FRAME.len());
    let xml = roxmltree::Document::parse(&svg).unwrap();
    assert!(
        xml.descendants()
            .any(|node| node.attribute("x") == Some("60") && node.attribute("clip-path").is_none()),
        "이어진 띠는 자르지 않고 그대로 남는다"
    );
}

/// **음성 대조** 겹친 띠의 색은 서로 XOR된 값이고, 짝이 다른 묶음은 상쇄되지 않는다.
#[test]
fn issue_11083_overlapping_or_unmatched_bands_are_not_clipped() {
    let overlapping = [[10, 10, 30, 30], [20, 20, 30, 30]];
    assert!(clipped_gradients(&picture(&overlapping, &overlapping)).is_empty());

    let mut moved = FRAME;
    moved[4][0] += 1;
    assert!(clipped_gradients(&picture(&FRAME, &moved)).is_empty());
    assert!(clipped_gradients(&picture(&FRAME, &FRAME[..4])).is_empty());
}
