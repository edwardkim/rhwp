//! 관계형 검사. 합성 WMF의 창과 비트맵 배치·반복 자원 직렬화를 대조한다.
//! 주석 갱신 2026-12-31T11:11:52+09:00. 직전 파일 변경 2026-12-30T20:22:31+09:00 560eb2d73d66dc62b52ce0e779619bb8b088d1f4.
//! 글꼴·문서 좌표에 의존하지 않는 합성 레코드 검사다. 문서 시각 일치는 별도 Print로 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

fn record(function: u16, parameters: &[u8], output: &mut Vec<u8>) {
    output.extend_from_slice(&(3 + parameters.len() as u32 / 2).to_le_bytes());
    output.extend_from_slice(&function.to_le_bytes());
    output.extend_from_slice(parameters);
}

fn header() -> Vec<u8> {
    // WMF placeable header와 표준 메타파일 헤더. 좌표는 화면 핀이 아닌 생성 입력의 계약이다.
    let mut bytes = 0x9AC6_CDD7u32.to_le_bytes().to_vec();
    bytes.extend_from_slice(&0u16.to_le_bytes());
    for value in [0i16, 0, 100, 100] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&96u16.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    for value in [1u16, 9, 0x0300] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes
}

fn diagram(items: &[(i16, i16, [u8; 3])]) -> String {
    let mut bytes = header();
    let pair = [100i16.to_le_bytes(), 100i16.to_le_bytes()].concat();
    record(0x020C, &pair, &mut bytes);
    // 같은 clip을 가진 두 그림도 각각의 표시 위치와 순서를 보존한다.
    // 실제 SVG clip을 발행하는 CreateRegion → SelectClipRegion 경로를 사용한다.
    // IntersectClipRect의 DC 기록만으로 출력 clip까지 구현됐다고 추정하지 않는다.
    let mut region = vec![];
    for value in [0u16, 6] {
        region.extend_from_slice(&value.to_le_bytes());
    }
    region.extend_from_slice(&1u32.to_le_bytes());
    for value in [34i16, 1, 2, 0, 0, 90, 90, 2, 0, 90, 0, 90, 2] {
        region.extend_from_slice(&value.to_le_bytes());
    }
    record(0x06FF, &region, &mut bytes);
    record(0x012C, &0u16.to_le_bytes(), &mut bytes);
    for &(x, width, bgr) in items {
        let mut parameters = 0x00CC_0020u32.to_le_bytes().to_vec(); // SRCCOPY
        for value in [2i16, 2, 0, 0, 30, width, 7, x] {
            parameters.extend_from_slice(&value.to_le_bytes());
        }
        parameters.extend_from_slice(&40u32.to_le_bytes());
        parameters.extend_from_slice(&2i32.to_le_bytes());
        parameters.extend_from_slice(&2i32.to_le_bytes());
        parameters.extend_from_slice(&1u16.to_le_bytes());
        parameters.extend_from_slice(&24u16.to_le_bytes());
        parameters.extend_from_slice(&[0; 24]);
        for _ in 0..2 {
            parameters.extend_from_slice(&bgr);
            parameters.extend_from_slice(&bgr);
            parameters.extend_from_slice(&[0; 2]);
        }
        record(0x0B41, &parameters, &mut bytes);
    }
    record(0, &[], &mut bytes);
    String::from_utf8(
        WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
            .run()
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn wmf_repeated_png_serialization_keeps_placement_order_clip_and_ids() {
    let svg = diagram(&[(11, 20, [20, 40, 80]), (31, 20, [20, 40, 80])]);
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let images: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("image"))
        .collect();
    let uses: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("use"))
        .collect();
    assert_eq!(images.len(), 1, "동일 PNG는 한 번만 직렬화한다");
    assert_eq!(uses.len(), 2, "각 원래 그림의 소유·순서는 보존한다");
    let source = images[0];
    assert!(source.parent().unwrap().has_tag_name("defs"));
    assert_eq!(source.attribute("width"), Some("20"));
    assert_eq!(source.attribute("height"), Some("30"));
    assert_eq!(uses[0].attribute("x"), Some("11"));
    assert_eq!(uses[1].attribute("x"), Some("31"));
    assert_ne!(
        uses[0].parent().unwrap().attribute("id"),
        uses[1].parent().unwrap().attribute("id")
    );
    for item in uses {
        assert_eq!(
            item.attribute("href").unwrap().strip_prefix('#'),
            source.attribute("id")
        );
        assert!(item.parent().unwrap().attribute("clip-path").is_some());
        assert!(item.attribute("clip-path").is_none());
        assert_eq!(item.attribute("y"), Some("7"));
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn wmf_shared_png_stays_inside_the_original_device_clip() {
    // 90이라는 값은 위 생성 WMF의 clip 우단이다. 실물 문서 화면 좌표를 고정하지 않는다.
    let svg = diagram(&[(80, 20, [20, 40, 80]), (85, 20, [20, 40, 80])]);
    let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).unwrap();
    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height()).unwrap();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    let mut painted = 0;
    for (index, pixel) in pixmap.pixels().iter().enumerate() {
        if pixel.alpha() != 0 {
            painted += 1;
            let x = index % size.width() as usize;
            assert!(
                x < 90,
                "그림 이동이 원래 clip 우단을 이동시키면 안 된다: {x}"
            );
        }
    }
    assert!(painted > 0, "전부 지워서 클립 관계를 통과시키면 안 된다");
}

#[test]
fn wmf_png_serialization_keeps_distinct_size_and_bitmap_payloads() {
    let svg = diagram(&[
        (1, 20, [20, 40, 80]),
        (2, 40, [20, 40, 80]),
        (3, 20, [90, 60, 30]),
    ]);
    let doc = roxmltree::Document::parse(&svg).unwrap();
    assert_eq!(
        doc.descendants()
            .filter(|n| n.has_tag_name("image"))
            .count(),
        3
    );
    assert!(!doc.descendants().any(|n| n.has_tag_name("use")));
}

fn font_diagram(face: &[u8], charset: u8) -> String {
    font_diagram_with_family(face, charset, 0)
}

/// `pitch_and_family`: LOGFONT 상위 니블이 FamilyFont(0x10 ROMAN, 0x20 SWISS, 0x30 MODERN).
fn font_diagram_with_family(face: &[u8], charset: u8, pitch_and_family: u8) -> String {
    font_diagram_with_player(face, charset, pitch_and_family, SVGPlayer::new())
}

fn font_diagram_with_player(
    face: &[u8],
    charset: u8,
    pitch_and_family: u8,
    player: SVGPlayer,
) -> String {
    let mut bytes = header();
    let mut font = Vec::new();
    for value in [-12i16, 0, 0, 0, 400] {
        font.extend_from_slice(&value.to_le_bytes());
    }
    font.extend_from_slice(&[0, 0, 0, charset, 0, 0, 0, pitch_and_family]);
    let mut name = [0; 32];
    name[..face.len()].copy_from_slice(face);
    font.extend_from_slice(&name);
    record(0x02FB, &font, &mut bytes);
    record(0x012D, &0u16.to_le_bytes(), &mut bytes);
    let mut text = 3u16.to_le_bytes().to_vec();
    text.extend_from_slice(b"ABC\0");
    for value in [20i16, 10] {
        text.extend_from_slice(&value.to_le_bytes());
    }
    record(0x0521, &text, &mut bytes);
    record(0, &[], &mut bytes);
    String::from_utf8(WMFConverter::new(bytes.as_slice(), player).run().unwrap()).unwrap()
}

#[test]
fn wmf_only_explicit_fixed_pitch_reaches_the_print_contract() {
    let marked = |pitch, print| {
        let player = if print {
            SVGPlayer::new().with_source_contract()
        } else {
            SVGPlayer::new()
        };
        let svg = font_diagram_with_player(b"Test", 0, pitch, player);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let text = doc.descendants().find(|n| n.has_tag_name("text")).unwrap();
        text.attribute("data-rhwp-wmf-fixed-pitch") == Some("1")
    };
    assert!(marked(0x31, true));
    assert!(!marked(0x31, false)); // 일반 SVG
    assert!(!marked(0x30, true)); // DEFAULT_PITCH
    assert!(!marked(0x32, true)); // VARIABLE_PITCH
    assert!(!marked(0x33, true)); // 미정의 값은 DEFAULT_PITCH로 처리
}

#[test]
fn wmf_korean_font_keeps_installed_family_before_generic_fallback() {
    // 굴림체의 CP949 이름과 설치 글꼴의 영문 family는 같은 face의 이름이다.
    let svg = font_diagram(&[0xB1, 0xBC, 0xB8, 0xB2, 0xC3, 0xBC], 129);
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let text = doc.descendants().find(|n| n.has_tag_name("text")).unwrap();
    let families: Vec<_> = text.attribute("font-family").unwrap().split(',').collect();
    let original = families.iter().position(|f| *f == "'굴림체'").unwrap();
    let installed = families.iter().position(|f| *f == "'GulimChe'").unwrap();
    let fallback = families
        .iter()
        .position(|f| *f == "'Malgun Gothic'")
        .unwrap();
    assert!(original < installed && installed < fallback);
    assert_eq!(text.text(), Some("ABC"));
    assert_eq!(text.attribute("font-size"), Some("12"));
    assert_eq!(text.attribute("font-weight"), Some("400"));
}

#[test]
fn wmf_font_without_alias_keeps_its_original_family_and_text() {
    let svg = font_diagram(b"Arial", 0);
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let text = doc.descendants().find(|n| n.has_tag_name("text")).unwrap();
    // 별칭은 넣지 않는다: 원래 이름이 맨 앞에 한 번, 그 뒤는 계열 대체 사슬뿐이다.
    let families: Vec<_> = text.attribute("font-family").unwrap().split(',').collect();
    assert_eq!(families.first(), Some(&"'Arial'"));
    assert_eq!(families.iter().filter(|f| **f == "'Arial'").count(), 1);
    assert_eq!(families.last(), Some(&"'sans-serif'"));
    assert_eq!(text.text(), Some("ABC"));
}

#[test]
fn wmf_latin_only_face_falls_back_by_logfont_family() {
    // 차트 WMF 의 "Calibri" 만 지정된 글자(1790387 35쪽 "2018년")는 미설치 환경에서 renderer
    // 기본 명조로 떨어지면 안 된다 — 한/글 PDF 는 고딕. SWISS 는 고딕 사슬, ROMAN 은 명조 사슬.
    let families_of = |svg: String| -> Vec<String> {
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let text = doc.descendants().find(|n| n.has_tag_name("text")).unwrap();
        text.attribute("font-family")
            .unwrap()
            .split(',')
            .map(str::to_owned)
            .collect()
    };
    let swiss = families_of(font_diagram_with_family(b"Calibri", 0, 0x22));
    assert_eq!(swiss.first().map(String::as_str), Some("'Calibri'"));
    assert!(swiss.iter().any(|f| f == "'Malgun Gothic'"));
    assert_eq!(swiss.last().map(String::as_str), Some("'sans-serif'"));

    let roman = families_of(font_diagram_with_family(b"Cambria", 0, 0x12));
    assert_eq!(roman.first().map(String::as_str), Some("'Cambria'"));
    assert_eq!(roman.last().map(String::as_str), Some("'serif'"));
}

// SaveDC 안에서 명시한 단일 DIB 창은 복원하지 않고 끝낸 같은 그림의 창과 같다.
// 바깥 창을 명시한 경우에는 바깥 창이 그림보다 넓어도 그대로 두어야 한다.
#[test]
fn wmf_saved_full_bitmap_keeps_its_window_unless_an_outer_window_is_explicit() {
    fn frame(save: bool, outer: bool, contract: bool, extent: (i16, i16)) -> Vec<String> {
        let mut bytes = header()[22..].to_vec(); // Placeable 경계가 없는 표준 WMF.
        let outer_extent = [88i16.to_le_bytes(), 301i16.to_le_bytes()].concat();
        let (width, height) = (149i16, 41i16);
        if outer {
            record(0x020C, &outer_extent, &mut bytes);
        }
        if save {
            record(0x001E, &[], &mut bytes);
        }
        record(0x020B, &[0; 4], &mut bytes);
        record(
            0x020C,
            &[extent.1.to_le_bytes(), extent.0.to_le_bytes()].concat(),
            &mut bytes,
        );
        let mut dib = 0x00CC_0020u32.to_le_bytes().to_vec();
        for value in [0i16, 2, 2, 0, 0, height, width, 0, 0] {
            dib.extend_from_slice(&value.to_le_bytes());
        }
        for value in [40u32, 2, 2] {
            dib.extend_from_slice(&value.to_le_bytes());
        }
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&24u16.to_le_bytes());
        dib.extend_from_slice(&[0; 24]);
        dib.extend_from_slice(&[80; 16]);
        record(0x0f43, &dib, &mut bytes); // StretchDIB, SRCCOPY
        if save {
            record(0x0127, &(-1i16).to_le_bytes(), &mut bytes);
        } else if outer {
            record(0x020C, &outer_extent, &mut bytes);
        }
        record(0, &[], &mut bytes);
        let words = (bytes.len() / 2) as u32;
        bytes[6..10].copy_from_slice(&words.to_le_bytes());
        bytes[12..16].copy_from_slice(&(3 + dib.len() as u32 / 2).to_le_bytes());

        let player = if contract {
            SVGPlayer::new().with_source_contract()
        } else {
            SVGPlayer::new()
        };
        let svg = WMFConverter::new(bytes.as_slice(), player).run().unwrap();
        let doc = roxmltree::Document::parse(std::str::from_utf8(&svg).unwrap()).unwrap();
        let root = doc.root_element();
        let bitmap = root
            .children()
            .find(|node| node.has_tag_name("image"))
            .unwrap();
        let mut result: Vec<String> = ["width", "height", "viewBox"]
            .map(|key| root.attribute(key).unwrap().to_owned())
            .into();
        // #11169 명시한 바깥 창 안에서만 안쪽 논리 좌표가 장치 좌표로 바뀐다.
        // 마지막 화소 번호는 전폭이고 두 화소 차이는 장치 경계에서 잘린다.
        let expected = if outer && save {
            if width - extent.0 <= 1 && height - extent.1 <= 1 {
                (301, 88)
            } else {
                (
                    149 * 301 / i32::from(extent.0),
                    41 * 88 / i32::from(extent.1),
                )
            }
        } else {
            (149, 41)
        };
        let size = |key: &str| bitmap.attribute(key).unwrap().parse::<i32>().unwrap();
        assert_eq!(
            (size("width"), size("height")),
            expected,
            "창 범위 {extent:?}"
        );
        if outer {
            assert_eq!(result[2], "0 0 301 88");
        }
        // 마지막 화소 번호로 적은 창이 끝까지 남으면 창이 그림 틀이고 넘친 한 칸은 잘린다.
        let last_pixel_window = !save && extent == (width - 1, height - 1);
        if !outer && !last_pixel_window && (!save || extent == (width, height)) {
            for key in ["width", "height"] {
                assert_eq!(root.attribute(key), bitmap.attribute(key));
            }
        }
        if contract {
            result.push(root.attribute("data-rhwp-wmf-window").unwrap().to_owned());
        }
        result
    }
    for contract in [false, true] {
        // #11056 창 범위를 화소 수 또는 0부터 센 마지막 화소 번호로 기록한다.
        for extent in [(149, 41), (148, 41), (149, 40), (148, 40)] {
            let inner = frame(false, false, contract, extent);
            let saved = frame(true, false, contract, extent);
            if extent == (148, 40) {
                // RestoreDC 로 창이 사라지면 비트맵 전체를, 창이 파일 끝까지 남으면 그 창을 담는다.
                // 뒤 규칙은 문서 #593 115쪽(창 522×228, 비트맵 523×229)의 한/글 2020 Print 에서 쟀다.
                assert_eq!(saved[2], "0 0 149 41");
                assert_eq!(inner[2], "0 0 148 40");
            } else {
                assert_eq!(saved, inner);
            }
            let outer = frame(false, true, contract, extent);
            assert_ne!(outer, inner);
            assert_eq!(frame(true, true, contract, extent), outer);
        }
        // 두 화소 넘친 그림은 창을 가득 채운 비트맵으로 간주하지 않는다.
        for partial in [(147, 41), (149, 39), (147, 39)] {
            let saved = frame(true, false, contract, partial);
            let inner = frame(false, false, contract, partial);
            assert_ne!(saved[..3], inner[..3], "창 범위 {partial:?}");
            assert_eq!(
                frame(true, true, contract, partial),
                frame(false, true, contract, partial)
            );
        }
    }
}

fn standard_polygon_wmf(pen: Option<(i16, i16)>) -> Vec<u8> {
    let mut bytes = header()[22..].to_vec();
    let words = |values: &[i16]| {
        values
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    record(0x020C, &words(&[240, 320]), &mut bytes);
    if let Some((style, width)) = pen {
        record(0x02FA, &words(&[style, width, 0, 0, 0]), &mut bytes); // CreatePenIndirect
        record(0x012D, &words(&[0]), &mut bytes);
    }
    record(0x0324, &words(&[3, 10, 50, 200, 100, 30, 220]), &mut bytes);
    record(0, &[], &mut bytes);
    let length = (bytes.len() / 2) as u32;
    bytes[6..10].copy_from_slice(&length.to_le_bytes());
    bytes[12..16].copy_from_slice(&10u32.to_le_bytes());
    bytes
}

#[test]
fn wmf_stock_and_zero_width_inked_polygon_need_a_device_pixel_in_print_replay() {
    let marked = |pen, contract: bool| {
        let bytes = standard_polygon_wmf(pen);
        let player = if contract {
            SVGPlayer::new().with_source_contract()
        } else {
            SVGPlayer::new()
        };
        let svg = WMFConverter::new(bytes.as_slice(), player).run().unwrap();
        let doc = roxmltree::Document::parse(std::str::from_utf8(&svg).unwrap()).unwrap();
        let polygon = doc
            .descendants()
            .find(|n| n.has_tag_name("polygon"))
            .unwrap();
        polygon.attribute("data-rhwp-wmf-cosmetic") == Some("1")
    };
    assert!(marked(None, true)); // 기본 BLACK_PEN
    assert!(!marked(None, false));
    assert!(marked(Some((0, 0)), true));
    assert!(!marked(Some((0, 0)), false)); // 일반 SVG
    assert!(!marked(Some((0, 1)), true)); // 폭 1과 폭 0은 장치 의미가 다르다.
    assert!(!marked(Some((5, 0)), true)); // PS_NULL
}

#[test]
fn wmf_partial_crop_selects_the_corresponding_declared_window() {
    use rhwp::renderer::{
        render_tree::{BoundingBox, ImageNode, PageRenderTree, RenderNode, RenderNodeType},
        svg::SvgRenderer,
    };
    let crop_window = |crop, declared| {
        let mut img = ImageNode::new(1, Some(standard_polygon_wmf(Some((0, 1)))));
        img.crop = Some(crop);
        img.original_size_hu = declared;
        let mut page = PageRenderTree::new(0, 640., 480.);
        page.root.children.push(RenderNode::new(
            1,
            RenderNodeType::Image(img),
            BoundingBox::new(30., 30., 160., 120.),
        ));
        let mut renderer = SvgRenderer::new();
        renderer.render_tree(&page);
        let doc = roxmltree::Document::parse(renderer.output()).unwrap();
        let image = doc.descendants().find(|n| n.has_tag_name("image")).unwrap();
        image
            .parent()
            .unwrap()
            .attribute("viewBox")
            .unwrap()
            .to_owned()
    };
    // 320×240 WMF 창을 96 dpi에서 HWPUNIT으로 환산한다.
    let natural = Some((320 * 75, 240 * 75));
    let normalized = Some((15000, 15000));
    let inside = (300, 450, 21000, 17000);
    let ordinary = (300, 450, 14000, 13000);
    let outside = (300, 450, 24500, 17000);
    // 명시 크기는 항상 우선하며 미지정 추론은 두 모델이 구분되는 경우에만 허용한다.
    assert_ne!(
        crop_window(inside, natural),
        crop_window(inside, normalized)
    );
    assert_eq!(crop_window(inside, None), crop_window(inside, natural));
    assert_eq!(
        crop_window(ordinary, None),
        crop_window(ordinary, normalized)
    );
    assert_eq!(crop_window(outside, None), crop_window(outside, normalized));
}
