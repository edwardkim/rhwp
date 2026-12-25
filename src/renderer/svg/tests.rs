use super::*;

#[test]
fn test_svg_begin_end_page() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.end_page();
    let output = renderer.output();
    assert!(output.starts_with("<svg"));
    assert!(output.contains("width=\"800\""));
    assert!(output.ends_with("</svg>\n"));
}

#[test]
fn test_svg_draw_text() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_text(
        "안녕하세요",
        10.0,
        20.0,
        &TextStyle {
            font_size: 16.0,
            bold: true,
            ..Default::default()
        },
    );
    let output = renderer.output();
    assert!(output.contains("<text"));
    assert!(output.contains("font-weight=\"bold\""));
}

#[test]
fn test_svg_draw_text_medium_weight() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_text(
        "중고딕",
        10.0,
        20.0,
        &TextStyle {
            font_size: 16.0,
            font_family: "HY중고딕".to_string(),
            bold: false,
            ..Default::default()
        },
    );
    let output = renderer.output();
    assert!(
        output.contains("font-weight=\"500\""),
        "중고딕 계열은 font-weight 500이어야 함"
    );
    assert!(!output.contains("font-weight=\"bold\""));
}

#[test]
fn legacy_hanyang_faces_have_portable_local_aliases() {
    // 원본 outline을 먼저 찾고 실제로 없는 경우에만 대체한다.
    // 한컴 버전만으로 원본 프로그램을 HCR로 덮어쓰지 않는다.
    assert_eq!(
        font_local_aliases("한양중고딕"),
        vec!["한양중고딕", "HY Junggothic"]
    );
    assert_eq!(
        font_local_aliases("휴먼명조"),
        vec![
            "HCR Batang",
            "함초롬바탕",
            "Batang",
            "바탕",
            "AppleMyungjo",
            "Noto Serif CJK KR",
            "휴먼명조",
            "HumanMyeongJo",
        ],
        "Chrome에서 bitmap HMKMM을 먼저 고르면 한글이 두부가 되므로 outline 대체가 우선이어야 함"
    );
    assert_eq!(
        font_local_aliases("휴먼고딕"),
        vec![
            "Malgun Gothic",
            "맑은 고딕",
            "Apple SD Gothic Neo",
            "Noto Sans KR ExtraLight",
            "Noto Sans KR",
            "Pretendard",
            "휴먼고딕",
        ],
        "Chrome에서 HMKMG를 먼저 고르면 한글이 두부가 되므로 outline 대체가 우선이어야 함"
    );
    assert_eq!(
        font_local_aliases("한양신명조"),
        vec!["한양신명조", "HY Sinmyeongjo"],
        "한양신명조 원본과 별도 HY신명조를 local 별칭으로 합치지 않는다"
    );
    assert_eq!(
        known_font_filenames("한양중고딕").first(),
        Some(&"HJJGT.otf"),
        "Full embed도 같은 원본 outline 프로그램을 먼저 찾아야 함"
    );
    assert_eq!(
        known_font_filenames("휴먼명조").first(),
        Some(&"HMKMM.TTF"),
        "Windows 한컴 PDF의 원 휴먼명조를 먼저 찾고 비트맵 strike는 임베드 사본에서 제거해야 함"
    );
    assert_eq!(
        known_font_filenames("한양신명조").first(),
        Some(&"HGSMJ.otf"),
        "한양신명조에 해당하는 OTF를 먼저 찾는다"
    );
    // 한양 HFT 원본과 Windows의 별도 HY 계열 H2* TTF를 구분한다.
    assert_eq!(
        known_font_filenames("한양견고딕").first(),
        Some(&"HGGGT.otf"),
        "한양견고딕과 HY견고딕의 글꼴 파일을 구분한다"
    );
    assert_eq!(
        known_font_filenames("한양견명조").first(),
        Some(&"HGGMJ.otf"),
        "한양견명조와 HY견명조의 글꼴 파일을 구분한다"
    );
    assert_eq!(
        font_local_aliases("한양견고딕"),
        vec!["한양견고딕", "HY Gyeongothic"],
        "한양견고딕의 실제 SFNT 이름만 local 별칭으로 연결한다"
    );
    assert_eq!(
        font_local_bold_aliases("휴먼명조").first(),
        Some(&"HCR Batang Bold"),
        "휴먼명조의 Bold는 browser synthetic bold가 아니라 한컴 HCR Bold face여야 함"
    );
    assert!(
        known_bold_font_filenames("한양중고딕").is_empty(),
        "한양 원본의 합성 굵기를 별도 HCR Bold 프로그램으로 재등록하지 않는다"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn font_file_candidates_are_single_path_components() {
    assert!(FontFileName::from_document_candidate("NotoSansKR-Regular.ttf".to_string()).is_some());
    assert!(FontFileName::from_document_candidate("Noto Sans KR.otf".to_string()).is_some());

    let nested = std::path::Path::new("fonts").join("NotoSansKR-Regular.ttf");
    assert!(FontFileName::from_document_candidate(
        nested.to_str().expect("UTF-8 test path").to_string()
    )
    .is_none());

    let parent = std::path::Path::new("..").join("NotoSansKR-Regular.ttf");
    assert!(FontFileName::from_document_candidate(
        parent.to_str().expect("UTF-8 test path").to_string()
    )
    .is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn planned_font_lookup_does_not_descend_below_search_roots() {
    let root = std::env::temp_dir().join(format!("rhwp-svg-font-candidate-{}", std::process::id()));
    let nested = root.join("nested");
    std::fs::create_dir_all(&nested).expect("temporary nested font directory");
    std::fs::write(nested.join("DocumentFont.ttf"), b"font").expect("nested test font");

    let font_name = std::path::Path::new("nested").join("DocumentFont");
    let lookup = plan_svg_font_file_lookup(
        font_name.to_str().expect("UTF-8 test path"),
        std::slice::from_ref(&root),
        false,
    );
    assert!(
        find_font_file(&lookup).is_none(),
        "font lookup must consider direct file names only"
    );

    // 실제 설치 파일이 있으면 같은 루트의 대체 파일보다 먼저 선택한다.
    let installed = root.join("HANYGO230.ttf");
    std::fs::write(&installed, b"installed face").expect("설치 파일 후보");
    std::fs::write(root.join("NotoSansKR-ExtraLight.ttf"), b"substitute").expect("대체 파일 후보");
    for face in ["한컴 윤고딕 230", "Haan YGodic 230"] {
        let lookup = plan_svg_font_file_lookup(face, std::slice::from_ref(&root), false);
        assert_eq!(
            find_font_file(&lookup),
            Some(installed.clone()),
            "원 face 파일 우선: {face}"
        );
    }
    // 서로 다른 원 face가 같은 루트에 있어도 이름에 대응하는 파일을 선택한다.
    for (face, filename) in [
        ("HCR Batang", "HANBatang.ttf"),
        ("HCR Dotum", "HANDotum.ttf"),
        ("Haansoft Batang", "HBATANG.TTF"),
        ("Haansoft Dotum", "HDOTUM.TTF"),
    ] {
        let installed = root.join(filename);
        std::fs::write(&installed, b"installed face").expect("원 face 설치 후보");
        let lookup = plan_svg_font_file_lookup(face, std::slice::from_ref(&root), false);
        assert_eq!(
            find_font_file(&lookup),
            Some(installed),
            "원 face 파일: {face}"
        );
    }
    // 앞 루트의 대체 face가 뒤 루트의 원 face를 가리지 않아야 한다.
    let later = root.join("later");
    std::fs::create_dir_all(&later).expect("뒤쪽 글꼴 공급 루트");
    let original = later.join("HMKMM.TTF");
    std::fs::write(&original, b"original face").expect("원 휴먼명조 후보");
    let roots = [root.clone(), later];
    for face in ["휴먼명조", "HumanMyeongJo"] {
        let mut lookup = plan_svg_font_file_lookup(face, &roots, false);
        lookup.search_dirs = roots.to_vec();
        assert_eq!(find_font_file(&lookup), Some(original.clone()));
    }
    // 같은 원 face가 두 루트에 있으면 호출자가 먼저 지정한 루트를 사용한다.
    let first_original = root.join("HMKMM.TTF");
    std::fs::write(&first_original, b"caller face").expect("앞쪽 원 face 후보");
    let mut lookup = plan_svg_font_file_lookup("휴먼명조", &roots, false);
    lookup.search_dirs = roots.to_vec();
    assert_eq!(find_font_file(&lookup), Some(first_original.clone()));
    // 원 face가 없을 때만 기존 대체 face를 사용한다.
    std::fs::remove_file(first_original).expect("앞쪽 원 face 제거");
    std::fs::remove_file(original).expect("뒤쪽 원 face 제거");
    assert_eq!(find_font_file(&lookup), Some(root.join("HANBatang.ttf")));
    std::fs::remove_dir_all(root).expect("remove temporary font directory");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn style_font_face_css_orders_broken_bitmap_faces_after_outline_fallbacks() {
    let mut renderer = SvgRenderer::new();
    renderer.font_embed_mode = FontEmbedMode::Style;
    for family in ["휴먼명조", "휴먼고딕", "한양중고딕", "한양신명조"] {
        renderer
            .font_codepoints
            .entry(family.to_string())
            .or_default()
            .extend("한글".chars());
    }
    renderer.font_bold_families.insert("휴먼명조".to_string());
    renderer.font_bold_families.insert("한양중고딕".to_string());

    let css = generate_font_style(
        &renderer,
        &[],
        &std::collections::HashMap::<String, Vec<u8>>::new(),
    );
    let human_myeongjo = css
        .lines()
        .find(|line| line.contains("font-family: \"휴먼명조\""))
        .expect("휴먼명조 style rule");
    assert!(
        human_myeongjo
            .find("local(\"HCR Batang\")")
            .expect("HCR Batang local")
            < human_myeongjo
                .find("local(\"휴먼명조\")")
                .expect("휴먼명조 local"),
        "실제 CSS에서도 한컴 PDF 대체 명조가 깨진 HMKMM local보다 앞서야 함"
    );
    let hanyang_jung = css
        .lines()
        .find(|line| line.contains("font-family: \"한양중고딕\""))
        .expect("한양중고딕 style rule");
    assert!(
        hanyang_jung.contains("local(\"한양중고딕\"), local(\"HY Junggothic\")")
            && !hanyang_jung.contains("local(\"HY중고딕\")")
            && !hanyang_jung.contains("local(\"HCR Dotum\")"),
        "한양 원본 CSS에는 같은 파일의 이름만 등록한다"
    );
    let human_gothic = css
        .lines()
        .find(|line| line.contains("font-family: \"휴먼고딕\""))
        .expect("휴먼고딕 style rule");
    assert!(
        human_gothic
            .find("local(\"Malgun Gothic\")")
            .expect("Malgun Gothic local")
            < human_gothic
                .find("local(\"휴먼고딕\")")
                .expect("휴먼고딕 local"),
        "실제 CSS에서도 outline 고딕이 깨진 HMKMG local보다 앞서야 함"
    );
    let hanyang = css
        .lines()
        .find(|line| line.contains("font-family: \"한양신명조\""))
        .expect("한양신명조 style rule");
    assert!(
        hanyang.contains("local(\"한양신명조\"), local(\"HY Sinmyeongjo\")")
            && !hanyang.contains("local(\"HY신명조\")"),
        "한양신명조도 다른 HY 원본을 local 별칭으로 등록하지 않는다"
    );
    let human_myeongjo_bold = css
        .lines()
        .find(|line| {
            line.contains("font-family: \"휴먼명조\"") && line.contains("font-weight: bold")
        })
        .expect("휴먼명조 bold style rule");
    assert!(
        human_myeongjo_bold.contains("local(\"HCR Batang Bold\")"),
        "휴먼명조 bold는 HCR Batang Bold를 명시해 synthetic bold를 피해야 함"
    );
    assert!(
        !css.lines()
            .any(|line| line.contains("font-family: \"한양중고딕\"")
                && line.contains("font-weight: bold")),
        "한양 원본의 합성 굵기를 HCR Bold 프로그램으로 덮어쓰지 않는다"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn full_font_embed_uses_real_bold_face_when_document_uses_bold() {
    // 기존 임베드 검사에서 종료 비문자만 보정하고 정상 문자 매핑은 보존하는지 확인한다.
    let mut terminal = vec![0, 0, 0, 1, 0, 3, 0, 1, 0, 0, 0, 12];
    for word in [
        4u16,
        32,
        0,
        4,
        4,
        1,
        0,
        65,
        u16::MAX,
        0,
        65,
        u16::MAX,
        (-64i16) as u16,
        0,
        0,
        0,
    ] {
        terminal.extend_from_slice(&word.to_be_bytes());
    }
    let repaired = svg_cmap_terminal_missing_glyph(&terminal, 2).into_owned();
    let mut expected = terminal.clone();
    expected[38..40].copy_from_slice(&1u16.to_be_bytes());
    assert_eq!(
        repaired, expected,
        "U+FFFF 종료 델타 외의 원본 매핑은 보존한다"
    );
    assert!(matches!(
        svg_cmap_terminal_missing_glyph(&repaired, 2),
        std::borrow::Cow::Borrowed(_)
    ));
    expected[38..40].copy_from_slice(&2u16.to_be_bytes());
    assert_eq!(
        svg_cmap_terminal_missing_glyph(&expected, 2).as_ref(),
        expected
    );
    assert_eq!(
        svg_cmap_terminal_missing_glyph(&terminal[..43], 2).as_ref(),
        &terminal[..43]
    );

    let chars = std::collections::HashSet::from(['가']);
    let regular = include_bytes!("../../../tests/fixtures/fonts/RHWPHostFixture-Regular.ttf");
    let bitmap_only = include_bytes!("../../../tests/fixtures/fonts/RHWPBitmapSvgGlyphSmoke.ttf");
    let collection = include_bytes!("../../../tests/fixtures/fonts/RHWPHostFixture.ttc");
    // 비혼합 윤곽선, 비트맵 전용 및 collection은 입력 bytes를 그대로 보존한다.
    assert_eq!(svg_outline_font_data(regular, &chars).as_ref(), regular);
    assert_eq!(
        svg_outline_font_data(bitmap_only, &chars).as_ref(),
        bitmap_only
    );
    assert_eq!(
        svg_outline_font_data(collection, &chars).as_ref(),
        collection
    );
    assert_eq!(
        svg_outline_font_data(b"regular", &chars).as_ref(),
        b"regular"
    );

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("output/pr-review/regression-temp")
        .join(format!("rhwp-svg-bold-font-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary font directory");
    std::fs::write(dir.join("HANBatang.ttf"), b"regular").expect("regular test font");
    std::fs::write(dir.join("HANBatangB.ttf"), b"bold").expect("bold test font");

    let mut renderer = SvgRenderer::new();
    renderer.font_embed_mode = FontEmbedMode::Full;
    renderer
        .font_codepoints
        .entry("휴먼명조".to_string())
        .or_default()
        .extend("한글".chars());
    renderer.font_bold_families.insert("휴먼명조".to_string());

    let css = generate_font_style(
        &renderer,
        std::slice::from_ref(&dir),
        &std::collections::HashMap::<String, Vec<u8>>::new(),
    );
    std::fs::remove_dir_all(&dir).expect("temporary font directory cleanup");

    assert!(
        css.contains("font-family: \"휴먼명조\"; src: url(\"data:font/opentype;base64,Ym9sZA==\") format(\"opentype\"); font-weight: bold;"),
        "full embed는 별도 Bold TTF를 font-weight: bold face로 선언해야 함"
    );
}

#[test]
fn test_svg_draw_text_superscript_adjusts_baseline_and_size() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_text(
        "1",
        10.0,
        100.0,
        &TextStyle {
            font_size: 20.0,
            superscript: true,
            ..Default::default()
        },
    );
    let output = renderer.output();
    assert!(output.contains("font-size=\"14\""));
    assert!(output.contains("y=\"94\""));
}

/// 주어진 글리프를 담은 `<text>` 줄에서 `textLength` 값을 뽑아낸다.
fn text_length_of(output: &str, glyph: &str) -> f64 {
    let needle = format!(">{glyph}</text>");
    let line = output
        .lines()
        .find(|line| line.contains(needle.as_str()))
        .unwrap_or_else(|| panic!("SVG 에 `{glyph}` <text> 가 있어야 함"));
    let value = line
        .split("textLength=\"")
        .nth(1)
        .unwrap_or_else(|| panic!("`{glyph}` 는 textLength 를 가져야 함: {line}"))
        .split('"')
        .next()
        .unwrap_or_else(|| panic!("textLength 값이 닫히지 않음: {line}"));
    value
        .parse()
        .unwrap_or_else(|_| panic!("textLength 는 수치여야 함: {line}"))
}

fn text_x_of(output: &str, glyph: &str) -> f64 {
    let needle = format!(">{glyph}</text>");
    let line = output
        .lines()
        .find(|line| line.contains(needle.as_str()))
        .unwrap_or_else(|| panic!("SVG 에 `{glyph}` <text> 가 있어야 함"));
    let value = line
        .split(" x=\"")
        .nth(1)
        .unwrap_or_else(|| panic!("`{glyph}` 는 x 좌표를 가져야 함: {line}"))
        .split('"')
        .next()
        .unwrap_or_else(|| panic!("x 값이 닫히지 않음: {line}"));
    value
        .parse()
        .unwrap_or_else(|_| panic!("x 좌표는 수치여야 함: {line}"))
}

#[test]
fn test_svg_draw_text_script_scales_text_length_by_glyph_size() {
    // [#2771] 첨자 글리프는 본문의 0.7 배 크기로 그려진다. 그런데 폭 맞춤에 쓰는
    // textLength 가 본문(base) advance 그대로면 lengthAdjust="spacingAndGlyphs"
    // 가 0.7 배 글리프를 본문 폭까지 되늘려 1/0.7 ≈ 1.43 배 가로 확대가 난다.
    // → textLength 도 0.7 배여야 한다.
    let base_style = TextStyle {
        font_size: 20.0,
        font_family: "돋움".to_string(),
        ..Default::default()
    };
    let mut base_renderer = SvgRenderer::new();
    base_renderer.begin_page(800.0, 600.0);
    base_renderer.draw_text("1", 10.0, 100.0, &base_style);
    let base_length = text_length_of(base_renderer.output(), "1");
    assert!(base_length > 0.0, "본문 숫자는 textLength 를 가져야 함");

    for style in [
        TextStyle {
            superscript: true,
            ..base_style.clone()
        },
        TextStyle {
            subscript: true,
            ..base_style.clone()
        },
    ] {
        let mut renderer = SvgRenderer::new();
        renderer.begin_page(800.0, 600.0);
        renderer.draw_text("1", 10.0, 100.0, &style);
        let script_length = text_length_of(renderer.output(), "1");
        // [#5756] 이후 첨자 advance 는 측정 단계에서 0.7 배 글꼴로 계산된다 —
        // 글자 폭이 픽셀 반올림을 거치므로 정확 0.7 배 대신 반올림 오차(≤0.05px)를
        // 허용한다.
        assert!(
            (script_length - base_length * 0.7).abs() < 0.05,
            "첨자 textLength 는 본문의 0.7 배여야 함: base={base_length}, script={script_length}"
        );
    }
}

#[test]
fn test_svg_draw_text_non_script_text_length_is_unchanged() {
    // [#2771] 배율 인자는 비첨자에서 **정확히 1.0** 이라 기존 golden textLength
    // 값이 비트 단위로 보존된다. 레이아웃 advance 자체는 첨자에서도 본문 기준을
    // 유지하므로(그리기 크기만 축소) 두 run 의 char_positions 는 동일하다.
    let style = TextStyle {
        font_size: 20.0,
        font_family: "돋움".to_string(),
        ..Default::default()
    };
    assert_eq!(style.script_advance_scale(), 1.0);

    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_text("1", 10.0, 100.0, &style);
    let length = text_length_of(renderer.output(), "1");
    // `x * 1.0` 은 IEEE-754 상 반올림 없는 항등 연산이다.
    assert_eq!(length * style.script_advance_scale(), length);
}

#[test]
fn extra_char_spacing_does_not_expand_ascii_glyph_width() {
    let base_style = TextStyle {
        font_size: 20.0,
        font_family: "돋움".to_string(),
        ..Default::default()
    };

    let mut base_renderer = SvgRenderer::new();
    base_renderer.begin_page(800.0, 600.0);
    base_renderer.draw_text("A1", 10.0, 100.0, &base_style);
    let base_output = base_renderer.output();

    let mut spaced_renderer = SvgRenderer::new();
    spaced_renderer.begin_page(800.0, 600.0);
    spaced_renderer.draw_text(
        "A1",
        10.0,
        100.0,
        &TextStyle {
            extra_char_spacing: 20.0,
            ..base_style
        },
    );
    let spaced_output = spaced_renderer.output();

    for glyph in ["A", "1"] {
        let base_length = text_length_of(base_output, glyph);
        let spaced_length = text_length_of(spaced_output, glyph);
        assert!(
            (spaced_length - base_length).abs() < 0.001,
            "배분 자간은 영문·숫자 glyph 폭을 늘리면 안 됨: \
             glyph={glyph}, base={base_length}, spaced={spaced_length}"
        );
    }

    let base_second_x = text_x_of(base_output, "1");
    let spaced_second_x = text_x_of(spaced_output, "1");
    assert!(
        (spaced_second_x - base_second_x - 20.0).abs() < 0.001,
        "glyph 폭은 고정해도 배분 간격은 다음 글자의 위치에 유지되어야 함: \
         base_x={base_second_x}, spaced_x={spaced_second_x}"
    );
}

#[test]
fn negative_extra_char_spacing_moves_origins_without_compressing_svg_glyphs() {
    let base_style = TextStyle {
        font_size: 20.0,
        font_family: "돋움".to_string(),
        ..Default::default()
    };
    let mut base_renderer = SvgRenderer::new();
    base_renderer.begin_page(800.0, 600.0);
    base_renderer.draw_text("A1", 10.0, 100.0, &base_style);
    let base_output = base_renderer.output();

    let mut spaced_renderer = SvgRenderer::new();
    spaced_renderer.begin_page(800.0, 600.0);
    spaced_renderer.draw_text(
        "A1",
        10.0,
        100.0,
        &TextStyle {
            extra_char_spacing: -2.0,
            ..base_style
        },
    );
    let spaced_output = spaced_renderer.output();

    for glyph in ["A", "1"] {
        let base_length = text_length_of(base_output, glyph);
        let spaced_length = text_length_of(spaced_output, glyph);
        assert!(
            (spaced_length - base_length).abs() < 0.001,
            "음수 배분 간격은 글리프의 자연 폭을 유지해야 함: \
             glyph={glyph}, base={base_length}, spaced={spaced_length}"
        );
    }

    let base_second_x = text_x_of(base_output, "1");
    let spaced_second_x = text_x_of(spaced_output, "1");
    assert!(
        (spaced_second_x - base_second_x + 2.0).abs() < 0.001,
        "음수 배분 간격은 다음 글자의 위치에는 유지되어야 함: \
         base_x={base_second_x}, spaced_x={spaced_second_x}"
    );
}

#[test]
fn test_svg_draw_text_corner_quote_uses_halfwidth_text_length() {
    let render = |extra_char_spacing| {
        let mut renderer = SvgRenderer::new();
        renderer.begin_page(800.0, 600.0);
        renderer.draw_text(
            "「여",
            10.0,
            100.0,
            &TextStyle {
                font_size: 13.333,
                font_family: "돋움체".to_string(),
                extra_char_spacing,
                ..Default::default()
            },
        );
        renderer.output().to_string()
    };
    let base_output = render(0.0);
    let negative_output = render(-2.0);

    for output in [&base_output, &negative_output] {
        let quote_line = output
            .lines()
            .find(|line| line.contains(">「</text>"))
            .expect("SVG must emit the opening corner quote");
        let hangul_line = output
            .lines()
            .find(|line| line.contains(">여</text>"))
            .expect("SVG must emit the following Hangul character");
        assert!(
            quote_line.contains("textLength="),
            "`「` glyph 는 음수 셀 보정에서도 textLength 를 가져야 함: {quote_line}"
        );
        assert!(
            !hangul_line.contains("textLength="),
            "일반 한글 glyph 는 낫표 보정의 영향을 받으면 안 됨: {hangul_line}"
        );
    }

    let base_quote_length = text_length_of(&base_output, "「");
    let negative_quote_length = text_length_of(&negative_output, "「");
    assert!(
        (negative_quote_length - base_quote_length).abs() < 0.001,
        "음수 배분 간격은 낫표의 자연 glyph-fit 폭을 줄이면 안 됨: \
         base={base_quote_length}, negative={negative_quote_length}"
    );
    assert!(
        (text_x_of(&negative_output, "여") - text_x_of(&base_output, "여") + 2.0).abs() < 0.001,
        "음수 배분 간격은 낫표 다음 글자의 위치에는 유지되어야 함"
    );
}

#[test]
fn test_svg_draw_rect() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_rect(
        10.0,
        20.0,
        100.0,
        50.0,
        0.0,
        &ShapeStyle {
            fill_color: Some(0x00FF0000),
            stroke_color: Some(0x00000000),
            stroke_width: 2.0,
            ..Default::default()
        },
    );
    let output = renderer.output();
    assert!(output.contains("<rect"));
    assert!(output.contains("fill=\"#0000ff\"")); // BGR → RGB
}

#[test]
fn test_svg_draw_path() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    let commands = vec![
        PathCommand::MoveTo(0.0, 0.0),
        PathCommand::LineTo(100.0, 0.0),
        PathCommand::ClosePath,
    ];
    renderer.draw_path(&commands, &ShapeStyle::default());
    let output = renderer.output();
    assert!(output.contains("<path"));
    assert!(output.contains("M0 0"));
    assert!(output.contains("L100 0"));
    assert!(output.contains("Z"));
}

#[test]
fn test_svg_text_decoration() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_text(
        "밑줄",
        10.0,
        20.0,
        &TextStyle {
            font_size: 16.0,
            underline: UnderlineType::Bottom,
            ..Default::default()
        },
    );
    renderer.draw_text(
        "취소",
        10.0,
        40.0,
        &TextStyle {
            font_size: 16.0,
            strikethrough: true,
            ..Default::default()
        },
    );
    let output = renderer.output();
    // 밑줄: <line> 요소로 출력
    // [#5730] 밑줄은 기준선 + 0.17em (한글 2022 실측) — 16px 글꼴이면 20 + 2.72 = 22.72.
    // (부동소수 표기 꼬리가 붙을 수 있어 닫는 따옴표 없이 접두 일치로 확인한다.)
    let underline_count = output.matches("y1=\"22.72").count();
    assert!(underline_count > 0, "밑줄 <line> 요소가 있어야 함");
    // 취소선: <line> 요소로 출력
    let strike_count = output
        .matches("stroke=\"#000000\" stroke-width=\"1\"")
        .count();
    assert!(strike_count >= 2, "취소선과 밑줄 <line> 요소가 있어야 함");
}

#[test]
fn svg_condensed_ratio_preserves_declared_height_and_horizontal_scale() {
    // #5821의 독립 Print Tf·CTM·Tz와 전쪽 Native/fresh WASM이 근거다.
    // 추출 span의 기하평균 size를 세로 글리프 크기로 사용하지 않는다.
    for (font_size, ratio) in [(16.0, 0.8), (24.0, 0.95)] {
        let style = TextStyle {
            font_size,
            ratio,
            ..Default::default()
        };
        let mut renderer = SvgRenderer::new();
        renderer.begin_page(800.0, 600.0);
        renderer.draw_text("장평", 50.0, 100.0, &style);
        renderer.end_page();
        let xml = roxmltree::Document::parse(renderer.output()).expect("완전한 SVG");
        let glyphs: Vec<_> = xml
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .collect();
        assert_eq!(glyphs.len(), 2, "원본의 두 글자 보존");
        for glyph in glyphs {
            let actual_size: f64 = glyph.attribute("font-size").unwrap().parse().unwrap();
            assert!((actual_size / style.font_size - 1.0).abs() < 1e-6);
            let transform = glyph.attribute("transform").expect("장평 변환");
            let scale = transform.split("scale(").nth(1).unwrap();
            let values: Vec<f64> = scale
                .trim_end_matches(')')
                .split(',')
                .map(|value| value.parse().unwrap())
                .collect();
            assert_eq!(values.len(), 2);
            assert!((values[0] - style.ratio).abs() < 1e-6);
            assert_eq!(values[1], 1.0, "장평은 세로 축을 바꾸지 않는다");
        }
    }
}

#[test]
fn test_svg_text_ratio_default() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    // ratio 100%: transform 미적용, 문자별 x좌표
    renderer.draw_text(
        "기본",
        50.0,
        100.0,
        &TextStyle {
            font_size: 16.0,
            ratio: 1.0,
            ..Default::default()
        },
    );
    let output = renderer.output();
    assert!(!output.contains("transform="));
    // 첫 문자는 x=50
    assert!(output.contains("x=\"50\""));
    // 두 번째 문자는 x > 50 (font_size=16 기준)
    let text_count = output.matches("<text ").count();
    assert_eq!(text_count, 2, "2개 문자 = 2개 <text> 요소");
}

#[test]
fn test_svg_text_char_positions() {
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    // 자간이 있는 경우 문자별 위치가 정확한지 확인
    let style = TextStyle {
        font_size: 16.0,
        letter_spacing: 2.0,
        ..Default::default()
    };
    renderer.draw_text("AB", 10.0, 20.0, &style);
    let output = renderer.output();
    // letter-spacing SVG 속성은 없어야 함 (좌표에 반영됨)
    assert!(!output.contains("letter-spacing="));
    // 2개 문자 = 2개 <text> 요소
    let text_count = output.matches("<text ").count();
    assert_eq!(text_count, 2);
}

#[test]
fn test_xml_escape() {
    assert_eq!(escape_xml("<test>&\"'"), "&lt;test&gt;&amp;&quot;&apos;");
}

#[test]
fn test_color_to_svg() {
    assert_eq!(color_to_svg(0x000000FF), "#ff0000");
    assert_eq!(color_to_svg(0x00FFFFFF), "#ffffff");
}

/// 최소 2x2 BI_RGB 32-bit BMP를 생성한다 (테스트용).
fn make_minimal_bmp_2x2() -> Vec<u8> {
    // BMP 파일 헤더 (14B): "BM" + file_size + 0 + data_offset(54)
    // DIB 헤더 (BITMAPINFOHEADER 40B): w=2, h=2, planes=1, bpp=32, BI_RGB, size=16
    // 픽셀 데이터: 2*2*4 = 16B (BGRA)
    let pixels: [u8; 16] = [
        0xFF, 0x00, 0x00, 0xFF, 0x00, 0xFF, 0x00, 0xFF, // row 0 (아래→위 저장)
        0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // row 1
    ];
    let file_size: u32 = 14 + 40 + 16;
    let mut v = Vec::new();
    v.extend_from_slice(b"BM");
    v.extend_from_slice(&file_size.to_le_bytes());
    v.extend_from_slice(&[0, 0, 0, 0]);
    v.extend_from_slice(&54u32.to_le_bytes());
    v.extend_from_slice(&40u32.to_le_bytes()); // DIB size
    v.extend_from_slice(&2i32.to_le_bytes()); // width
    v.extend_from_slice(&2i32.to_le_bytes()); // height
    v.extend_from_slice(&1u16.to_le_bytes()); // planes
    v.extend_from_slice(&32u16.to_le_bytes()); // bpp
    v.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    v.extend_from_slice(&16u32.to_le_bytes()); // image size
    v.extend_from_slice(&[0, 0, 0, 0]); // x ppm
    v.extend_from_slice(&[0, 0, 0, 0]); // y ppm
    v.extend_from_slice(&[0, 0, 0, 0]); // colors used
    v.extend_from_slice(&[0, 0, 0, 0]); // important colors
    v.extend_from_slice(&pixels);
    v
}

fn first_embedded_png(svg: &str) -> image::RgbaImage {
    use base64::Engine as _;
    let prefix = "data:image/png;base64,";
    let start = svg.find(prefix).expect("실제 PNG payload") + prefix.len();
    let end = start + svg[start..].find('"').expect("data URL 끝");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&svg[start..end])
        .expect("PNG base64");
    image::load_from_memory(&bytes)
        .expect("PNG decode")
        .to_rgba8()
}

/// 최소 2x2 RGB TIFF를 생성한다 (브라우저가 data URI를 직접 decode하지 못하는 회귀용).
fn make_minimal_tiff_2x2() -> Vec<u8> {
    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    let mut image = RgbImage::new(2, 2);
    for y in 0..2 {
        for x in 0..2 {
            image.put_pixel(x, y, Rgb([32 + x as u8, 96 + y as u8, 160]));
        }
    }
    let mut tiff = Vec::new();
    DynamicImage::ImageRgb8(image)
        .write_to(&mut Cursor::new(&mut tiff), ImageFormat::Tiff)
        .expect("TIFF fixture encode");
    tiff
}

#[test]
fn test_bmp_to_png_success() {
    let bmp = make_minimal_bmp_2x2();
    let png = bmp_bytes_to_png_bytes(&bmp).expect("BMP->PNG 변환 실패");
    // PNG 시그니처: 89 50 4E 47 0D 0A 1A 0A
    assert!(png.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]));
}

#[test]
fn test_bmp_to_png_invalid_returns_none() {
    let junk = vec![0u8; 32];
    assert!(bmp_bytes_to_png_bytes(&junk).is_none());
}

/// 최소 2x1 8-bit paletted PCX를 생성한다 (테스트용).
fn make_minimal_pcx_2x1() -> Vec<u8> {
    let mut header = [0u8; 128];
    header[0] = 0x0A; // PCX manufacturer
    header[1] = 0x05; // version 3.0+
    header[2] = 0x01; // RLE
    header[3] = 0x08; // bits per pixel per plane
    header[4..6].copy_from_slice(&0u16.to_le_bytes()); // xmin
    header[6..8].copy_from_slice(&0u16.to_le_bytes()); // ymin
    header[8..10].copy_from_slice(&1u16.to_le_bytes()); // xmax = width - 1
    header[10..12].copy_from_slice(&0u16.to_le_bytes()); // ymax = height - 1
    header[65] = 1; // color planes
    header[66..68].copy_from_slice(&2u16.to_le_bytes()); // bytes per line
    header[68..70].copy_from_slice(&1u16.to_le_bytes()); // color palette type

    let mut pcx = Vec::from(header);
    pcx.extend_from_slice(&[0, 1]); // white pixel, black pixel
    pcx.push(0x0C); // 256-color palette marker
    let mut palette = vec![0u8; 256 * 3];
    palette[0..3].copy_from_slice(&[255, 255, 255]);
    palette[3..6].copy_from_slice(&[0, 0, 0]);
    pcx.extend_from_slice(&palette);
    pcx
}

#[test]
fn test_pcx_to_png_maps_white_to_transparent() {
    let pcx = make_minimal_pcx_2x1();
    let png = pcx_bytes_to_png_bytes(&pcx).expect("PCX->PNG 변환 실패");
    let img = image::load_from_memory(&png)
        .expect("PNG decode")
        .to_rgba8();

    assert_eq!(img.dimensions(), (2, 1));
    assert_eq!(img.get_pixel(0, 0).0, [255, 255, 255, 0]);
    assert_eq!(img.get_pixel(1, 0).0, [0, 0, 0, 255]);
}

#[test]
fn test_page_background_image_pcx_converts_to_png() {
    let image = PageBackgroundImage {
        data: make_minimal_pcx_2x1(),
        fill_mode: ImageFillMode::FitToSize,
        brightness: 0,
        contrast: 0,
        effect: crate::model::image::ImageEffect::RealPic,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(output.contains("data:image/png;base64,iVBORw0KGgo"));
    assert!(!output.contains("data:image/x-pcx"));
}

#[test]
fn test_image_node_tiff_converts_to_png_for_svg() {
    let image = ImageNode::new(1, Some(make_minimal_tiff_2x2()));
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_image_node(&image, &bbox);

    let output = renderer.output();
    assert!(
        output.contains("data:image/png;base64,iVBORw0KGgo"),
        "SVG picture TIFF must be browser-compatible PNG: {output}"
    );
    assert!(!output.contains("data:image/tiff"));
}

#[test]
fn test_page_background_image_fit_to_size_preserves_bbox_output() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::FitToSize,
        brightness: 0,
        contrast: 0,
        effect: crate::model::image::ImageEffect::RealPic,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(
        output.contains(
            "<image x=\"10\" y=\"20\" width=\"100\" height=\"50\" preserveAspectRatio=\"none\""
        ),
        "FitToSize PageBackground image should keep bbox output: {output}"
    );
}

#[test]
fn test_page_background_image_center_uses_original_image_size() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::Center,
        brightness: 0,
        contrast: 0,
        effect: crate::model::image::ImageEffect::RealPic,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(
        output.contains(
            "<g clip-path=\"url(#fill-clip-1)\"><image x=\"59\" y=\"44\" width=\"2\" height=\"2\" preserveAspectRatio=\"none\""
        ),
        "Center PageBackground image should render at original size in bbox center: {output}"
    );
    assert!(
        !output.contains(
            "<image x=\"10\" y=\"20\" width=\"100\" height=\"50\" preserveAspectRatio=\"none\""
        ),
        "Center PageBackground image must not stretch to the full bbox: {output}"
    );
}

#[test]
fn test_page_background_image_realpic_watermark_preserves_color_with_opacity() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::Center,
        brightness: -50,
        contrast: 70,
        effect: crate::model::image::ImageEffect::RealPic,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(
        !output.contains("rhwp-img-bc-b-50c70"),
        "RealPic PageBackground watermark should preserve source color without brightness/contrast filter: {output}"
    );
    assert!(
        !output.contains("rhwp-realpic-watermark-tone"),
        "RealPic PageBackground watermark should bake the shared tone transform into image pixels: {output}"
    );
    assert!(
        output.contains("data:image/png;base64,"),
        "RealPic PageBackground watermark should render as a tone-baked PNG: {output}"
    );
    assert!(
        output.contains(&format!(
            "<g opacity=\"{}\">",
            REAL_PICTURE_WATERMARK_PAGE_OPACITY
        )),
        "PageBackground watermark preset should apply page watermark opacity: {output}"
    );
    assert!(
        output.contains(
            "<g clip-path=\"url(#fill-clip-1)\"><image x=\"59\" y=\"44\" width=\"2\" height=\"2\" preserveAspectRatio=\"none\""
        ),
        "PageBackground watermark should still preserve Center placement: {output}"
    );
}

#[test]
fn test_page_background_image_non_realpic_watermark_uses_legacy_opacity() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::FitToSize,
        brightness: -50,
        contrast: 70,
        effect: crate::model::image::ImageEffect::GrayScale,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(
        output.contains(&format!(
            "<g opacity=\"{}\">",
            LEGACY_IMAGE_WATERMARK_OPACITY
        )),
        "non-RealPic PageBackground watermark should apply legacy watermark opacity: {output}"
    );
    let png = first_embedded_png(output);
    assert_eq!(png.dimensions(), (2, 2));
    // 원본 빨강/파랑의 byte 회색조를 먼저 확정한 뒤 화면 B70/C-50을 적용한다.
    // 독립 Print 대조로 정한 encoded RGB 계약이며 필터 ID 존재로 대신하지 않는다.
    assert_eq!(png.get_pixel(0, 0).0, [235, 235, 235, 255]);
    assert_eq!(png.get_pixel(0, 1).0, [212, 212, 212, 255]);
    assert!(png
        .pixels()
        .all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255));
    assert!(
        !output.contains("rhwp-img-bc-"),
        "bake한 색조를 다시 적용하지 않는다"
    );
}

#[test]
fn test_page_background_image_uses_display_brightness_contrast_order() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::Center,
        // HWP5 공통 IR의 raw storage order. 화면에서는 bright=50, contrast=-15다.
        brightness: -15,
        contrast: 50,
        effect: crate::model::image::ImageEffect::RealPic,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    let png = first_embedded_png(output);
    assert_eq!(png.dimensions(), (2, 2));
    // 화면 B50/C-15: 빨강 원색의 비활성 채널은137이다. raw 순서로 조정하면 다르다.
    assert_eq!(png.get_pixel(0, 0).0, [255, 137, 137, 255]);
    assert_eq!(png.get_pixel(0, 1).0, [137, 137, 255, 255]);
    assert!(
        !output.contains("rhwp-img-bc-"),
        "픽셀에 적용한 색조를 중복 적용하지 않는다"
    );
}

#[test]
fn test_background_image_realpic_watermark_fill_preserves_color_with_opacity() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let mut image = ImageNode::new(1, Some(png));
    image.fill_mode = Some(ImageFillMode::FitToSize);
    // [#6895] `ImageNode` 의 두 필드는 **화면 순서**다 — 한컴 워터마크 프리셋은
    // 밝기 70 · 대비 −50 이다. 종전 값 `(-50, 70)` 은 이진 저장 순서였는데, 채움
    // 그림이 `ImageNode` 로 갈 때 이진 순서가 그대로 새던 시절의 흔적이다.
    image.brightness = 70;
    image.contrast = -50;
    image.effect = crate::model::image::ImageEffect::RealPic;
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_image_node(&image, &bbox);

    let output = renderer.output();
    assert!(
        !output.contains("rhwp-img-bc-b70c-50"),
        "RealPic background watermark fill should preserve source color without brightness/contrast filter: {output}"
    );
    assert!(
        !output.contains("rhwp-img-bc-b-50c70"),
        "이진 저장 순서를 화면 필터에 직접 넘기면 안 된다: {output}"
    );
    assert!(
        !output.contains("rhwp-realpic-watermark-tone"),
        "RealPic background watermark fill should bake the shared tone transform into image pixels: {output}"
    );
    assert!(
        output.contains(&format!(
            "<g opacity=\"{}\">",
            REAL_PICTURE_WATERMARK_FILL_OPACITY
        )),
        "RealPic background watermark fill should apply fill watermark opacity: {output}"
    );
}

/// 회색조 칸 배경 그림의 밝기·대비를 조금 바꾼 것(밝기 −4 · 대비 −25)은 워터마크가
/// 아니다. 한컴 한글 2024 는 밝기·대비만 적용해 불투명하게 그린다 — 반투명 합성이
/// 얹히면 머리말 장식 막대가 거의 보이지 않는다.
#[test]
fn test_image_node_mild_brightness_contrast_stays_opaque() {
    let mut image = ImageNode::new(1, Some(make_minimal_tiff_2x2()));
    image.fill_mode = Some(ImageFillMode::FitToSize);
    image.effect = crate::model::image::ImageEffect::GrayScale;
    image.brightness = -4;
    image.contrast = -25;
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 5.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_image_node(&image, &bbox);

    let output = renderer.output();
    // 회색조·밝기·대비는 픽셀에 적용된 그림으로 나온다(필터든 픽셀 적용이든 같은 값).
    assert!(output.contains("<image"), "그림은 그린다: {output}");
    assert!(
        !output.contains("<g opacity="),
        "워터마크 값이 아닌 밝기·대비에 반투명 합성을 얹으면 안 된다: {output}"
    );
}

/// 한컴 워터마크 값(밝기 70 · 대비 −50)은 종전대로 반투명 합성한다. `.hwp` 그림
/// 레코드는 두 값을 대비·밝기 순으로 담아 `(-50, 70)` 으로 오므로 그 순서도 같다.
#[test]
fn test_image_node_watermark_preset_keeps_legacy_opacity_in_both_orders() {
    for (brightness, contrast) in [(70, -50), (-50, 70)] {
        let mut image = ImageNode::new(1, Some(make_minimal_tiff_2x2()));
        image.fill_mode = Some(ImageFillMode::FitToSize);
        image.effect = crate::model::image::ImageEffect::GrayScale;
        image.brightness = brightness;
        image.contrast = contrast;
        let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
        let mut renderer = SvgRenderer::new();
        renderer.begin_page(200.0, 100.0);

        renderer.render_image_node(&image, &bbox);

        let output = renderer.output();
        assert!(
            output.contains(&format!(
                "<g opacity=\"{}\">",
                LEGACY_IMAGE_WATERMARK_OPACITY
            )),
            "워터마크 값 ({brightness}, {contrast}) 은 반투명 합성을 유지한다: {output}"
        );
    }
}

/// 쪽 배경도 같다. `PageBackgroundImage` 는 이진 저장 순서(대비, 밝기)를 담는다.
#[test]
fn test_page_background_mild_brightness_contrast_stays_opaque() {
    let png = bmp_bytes_to_png_bytes(&make_minimal_bmp_2x2()).expect("BMP->PNG 변환 실패");
    let image = PageBackgroundImage {
        data: png,
        fill_mode: ImageFillMode::FitToSize,
        brightness: -25,
        contrast: -4,
        effect: crate::model::image::ImageEffect::GrayScale,
    };
    let bbox = BoundingBox::new(10.0, 20.0, 100.0, 50.0);
    let mut renderer = SvgRenderer::new();
    renderer.begin_page(200.0, 100.0);

    renderer.render_page_background_image(&image, &bbox);

    let output = renderer.output();
    assert!(output.contains("<image"), "{output}");
    assert!(
        !output.contains("<g opacity="),
        "워터마크 값이 아닌 쪽 배경에 반투명 합성을 얹으면 안 된다: {output}"
    );
}

#[test]
fn test_brightness_contrast_filter_zero_returns_none() {
    let mut renderer = SvgRenderer::new();
    assert!(renderer.ensure_brightness_contrast_filter(0, 0).is_none());
    assert!(renderer.defs.is_empty());
}

#[test]
fn test_brightness_contrast_filter_nonzero_adds_defs() {
    let mut renderer = SvgRenderer::new();
    let id = renderer.ensure_brightness_contrast_filter(30, -20);
    assert!(id.is_some());
    let id = id.unwrap();
    assert_eq!(id, "rhwp-img-bc-b30c-20");
    assert_eq!(renderer.defs.len(), 1);
    let def = &renderer.defs[0];
    assert!(def.contains(&format!("id=\"{}\"", id)));
    assert!(def.contains("<feComponentTransfer>"));
    assert!(def.contains("feFuncR"));
    // 한컴의 밝기·대비는 sRGB 값에 거는 선형식과 같다(기본 linearRGB 면 옅어진다).
    assert!(
        def.contains("color-interpolation-filters=\"sRGB\""),
        "{def}"
    );
}

#[test]
fn test_brightness_contrast_filter_dedup() {
    let mut renderer = SvgRenderer::new();
    renderer.ensure_brightness_contrast_filter(50, 50);
    renderer.ensure_brightness_contrast_filter(50, 50);
    assert_eq!(renderer.defs.len(), 1);
}

/// 순수 밝기 (b=50, c=0) → slope=1.0, intercept=0.5
#[test]
fn test_brightness_contrast_filter_pure_brightness() {
    let mut renderer = SvgRenderer::new();
    renderer.ensure_brightness_contrast_filter(50, 0);
    let def = &renderer.defs[0];
    assert!(
        def.contains("slope=\"1.0000\""),
        "slope expected 1.0000: {def}"
    );
    assert!(
        def.contains("intercept=\"0.5000\""),
        "intercept expected 0.5000: {def}"
    );
}

/// 순수 대비 (b=0, c=50) → slope=1.5, intercept=-0.25
#[test]
fn test_brightness_contrast_filter_pure_contrast() {
    let mut renderer = SvgRenderer::new();
    renderer.ensure_brightness_contrast_filter(0, 50);
    let def = &renderer.defs[0];
    assert!(
        def.contains("slope=\"1.5000\""),
        "slope expected 1.5000: {def}"
    );
    assert!(
        def.contains("intercept=\"-0.2500\""),
        "intercept expected -0.2500: {def}"
    );
}

/// HWP 범위 외 입력은 -100..=100 으로 clamp — i8 max/min → 100/-100
#[test]
fn test_brightness_contrast_filter_clamp_out_of_range() {
    let mut renderer = SvgRenderer::new();
    let id = renderer
        .ensure_brightness_contrast_filter(127, -128)
        .expect("clamp 후 nonzero");
    assert_eq!(id, "rhwp-img-bc-b100c-100");
    assert_eq!(renderer.defs.len(), 1);
}

#[test]
fn test_compute_image_crop_src_no_crop_full_image() {
    // crop이 원본 전체를 가리키면 src도 이미지 전체와 일치
    let (sx, sy, sw, sh) =
        compute_image_crop_src((0, 0, 174000, 26580), Some((174000, 26580)), 2320.0, 354.0);
    assert!((sx - 0.0).abs() < 0.01);
    assert!((sy - 0.0).abs() < 0.01);
    // 174000 / 75 = 2320 (= image width)
    assert!((sw - 2320.0).abs() < 0.01);
    assert!((sh - 354.0).abs() < 0.01);
}

#[test]
fn test_compute_image_crop_src_offset_top_left() {
    // [#7015] 좌·상단을 **둘 다** 잘라낸 케이스. 적응 폴백(#3239)은 `right`/`bottom`
    // 이 전체 좌표 범위라는 가정 위에 서는데, `left > 0` · `top > 0` 이면 두 값 다
    // 자르기 경계일 뿐이라 그 가정이 성립하지 않는다. 전체 범위를 확인할 축이 하나도
    // 없으므로 [Task #477] 표준 75 HU/px 로 떨어진다.
    let (sx, sy, sw, sh) = compute_image_crop_src((1000, 500, 4000, 2500), None, 400.0, 250.0);
    // src_x = 1000/75 = 13.33, src_y = 500/75 = 6.67
    // src_w = 3000/75 = 40.0,  src_h = 2000/75 = 26.67
    assert!((sx - 13.333).abs() < 0.01);
    assert!((sy - 6.667).abs() < 0.01);
    assert!((sw - 40.0).abs() < 0.01);
    assert!((sh - 26.667).abs() < 0.01);

    // #7015 실물 입력의 축을 바꿔, 가로만 자를 때도 확인된 세로 배율을 사용한다.
    // 기준 크기의 한 축이 0이면 유효한 imgDim으로 취급하지 않고 같은 폴백을 탄다.
    for reference in [None, Some((0, 88560)), Some((45453, 0))] {
        let (x, y, width, height) =
            compute_image_crop_src((20745, 0, 45453, 88560), reference, 945.0, 1181.0);
        assert!((x - 276.64685).abs() < 0.001, "reference={reference:?}");
        assert!(y.abs() < 0.001, "reference={reference:?}");
        assert!((width - 329.49580).abs() < 0.001, "reference={reference:?}");
        assert!((height - 1181.0).abs() < 0.001, "reference={reference:?}");
    }
}

#[test]
fn test_compute_image_crop_src_kwater_pi31() {
    // [Task #477] k-water-rfp.hwp pi=31 케이스 (회귀 정정 검증):
    // PNG (169 × 93 px) 가 이미 crop 적용 후 image — viewBox 가 image 전체와
    // 매칭해야 (좌측 일부만 보이는 결함 정정).
    // crop=(0, 0, 12660, 6960), imgDim=12660×6960.
    let (sx, sy, sw, sh) =
        compute_image_crop_src((0, 0, 12660, 6960), Some((12660, 6960)), 169.0, 93.0);
    assert!((sx - 0.0).abs() < 0.01);
    assert!((sy - 0.0).abs() < 0.01);
    assert!((sw - 169.0).abs() < 0.01);
    assert!((sh - 93.0).abs() < 0.01);
}

#[test]
fn test_compute_image_crop_src_issue2817_img_dim_scale() {
    // issue2817 image2.png: 192×108 px, imgDim/crop 전체 범위 144000×81000.
    // 고정 75 HU/px를 적용하면 1920×1080으로 계산되어 그림이 1/10만 표시된다.
    let (sx, sy, sw, sh) =
        compute_image_crop_src((0, 0, 144000, 81000), Some((144000, 81000)), 192.0, 108.0);
    assert!((sx - 0.0).abs() < 0.01);
    assert!((sy - 0.0).abs() < 0.01);
    assert!((sw - 192.0).abs() < 0.01);
    assert!((sh - 108.0).abs() < 0.01);
}

#[test]
fn test_compute_image_crop_src_fallback_when_original_size_missing() {
    // 전체 기준 크기가 없는 crop 끝점은 원본 전체라는 증거가 아니다.
    // HWPUNIT의 x/y 길이 단위는 동일하므로 source 창의 종횡비를 보존한다.
    // 두 축에 서로 다른 배율을 적용해 잘린 영역을 전체로 늘리지 않는다.
    let (sx, sy, sw, sh) = compute_image_crop_src((0, 0, 102366, 26580), None, 2320.0, 354.0);
    assert!((sx - 0.0).abs() < 0.01);
    assert!((sy - 0.0).abs() < 0.01);
    assert!(sw > 0.0 && sw < 2320.0);
    assert!((sw / sh - 102366.0 / 26580.0).abs() < 1e-9);
    assert!((sh - 354.0).abs() < 0.01);
}

#[test]
fn test_compute_image_crop_src_issue3239_non_96dpi_scan_fallback() {
    // #3239 r22 회귀 재현 실측값: samples/issue3239 평가결과서 BIN0001.TIF —
    // 200dpi 스캔(36 HU/px), 디코딩 1654×2340px, crop=(0,0,59520,84240),
    // raw_picture_extra 9바이트로 imgDim 부재.
    // 고정 75 룰이면 src=793.6×1123.2 로 과소 계산되어 좌상단만 2.08배
    // 확대·절단 렌더된다. 독립 200dpi 원본의 단위는 두 축 모두 36 HU/px다.
    let (sx, sy, sw, sh) = compute_image_crop_src((0, 0, 59520, 84240), None, 1654.0, 2340.0);
    assert!((sx - 0.0).abs() < 0.01);
    assert!((sy - 0.0).abs() < 0.01);
    assert!((sw - 59520.0 / 36.0).abs() < 0.01);
    assert!((sh - 2340.0).abs() < 0.01);
}

#[test]
fn test_compute_image_crop_src_last_resort_hu_rule() {
    // crop right/bottom 이 무효(≤0)이고 imgDim 도 없으면 최후 폴백으로
    // [Task #477] 75 HU/px 룰을 유지한다.
    let (sx, sy, sw, sh) = compute_image_crop_src((-300, -150, 0, 0), None, 400.0, 250.0);
    assert!((sx - -4.0).abs() < 0.01);
    assert!((sy - -2.0).abs() < 0.01);
    assert!((sw - 4.0).abs() < 0.01);
    assert!((sh - 2.0).abs() < 0.01);
}

/// [#4085] 테두리 없는 글자겹침(`border_type=0`)은 `charSz` 축소를 받지 않고
/// 본문과 같은 글자 크기로 나가야 한다.
///
/// 관세청 월간 수출입 현황 p1 의 절 제목 번호(`charSz=-4`)가
/// 한컴 PDF 에서 본문과 같은 `101 Tf`, 같은 baseline 으로 나온다. 축소를 걸면
/// 본문 대비 60% 로 렌더돼 다른 폰트처럼 보인다.
#[test]
fn char_overlap_without_border_keeps_body_font_size() {
    let style = TextStyle {
        font_size: 22.67,
        ..Default::default()
    };
    let overlap = CharOverlapInfo {
        border_type: 0,
        inner_char_size: -4,
        composition: None,
        empty_ink: false,
    };

    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_char_overlap("1", &style, &overlap, 10.0, 20.0, 22.67, 22.67);
    let output = renderer.output();

    assert!(
        output.contains("font-size=\"22.67\""),
        "테두리 없는 글자겹침은 본문 크기 유지: {output}"
    );
    assert!(
        !output.contains("<ellipse"),
        "border_type=0 은 테두리를 그리지 않는다: {output}"
    );
}

/// [#4158] 실제 CharOverlap의 U+F02B1은 raw border가 0이어도 문자 자체의 의미에 따라
/// 사각형과 숫자 1로 합성해야 한다. raw PUA를 폰트에 맡기면 backend별 tofu가 생긴다.
#[test]
fn boxed_pua_char_overlap_draws_square_and_number() {
    let style = TextStyle {
        font_size: 22.67,
        ..Default::default()
    };
    let overlap = CharOverlapInfo {
        border_type: 0,
        inner_char_size: 0,
        composition: None,
        empty_ink: false,
    };

    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_char_overlap("\u{F02B1}", &style, &overlap, 10.0, 20.0, 22.67, 22.67);
    let output = renderer.output();

    assert!(output.contains("<rect"), "사각 테두리 필요: {output}");
    assert!(output.contains(">1</text>"), "숫자 1 합성 필요: {output}");
    assert!(
        !output.contains('\u{F02B1}'),
        "raw PUA를 렌더 출력에 남기지 않음: {output}"
    );
}

/// [#4085] 회귀 금지 — 테두리가 있으면 PR #1101 의 실측 축소 규칙을 유지한다.
/// `samples/hwpx/k-water-rfp.hwpx` p13 의 반전 사각형(`charSz=-2`) 이 근거다.
#[test]
fn char_overlap_with_border_keeps_charsz_reduction() {
    let style = TextStyle {
        font_size: 22.66,
        ..Default::default()
    };
    let overlap = CharOverlapInfo {
        border_type: 4,
        inner_char_size: -2,
        composition: None,
        empty_ink: false,
    };

    let mut renderer = SvgRenderer::new();
    renderer.begin_page(800.0, 600.0);
    renderer.draw_char_overlap("3", &style, &overlap, 10.0, 20.0, 22.66, 22.66);
    let output = renderer.output();

    // 22.66 × 0.80 = 18.128 → "18.13"
    assert!(
        output.contains("font-size=\"18.13\""),
        "반전 사각형은 charSz 축소 유지: {output}"
    );
    assert!(
        output.contains("<rect"),
        "border_type=4 는 사각 테두리를 그린다: {output}"
    );
}
