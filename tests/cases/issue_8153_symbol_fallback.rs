//! 관계형: 빈 cmap 기호와 실제 fallback의 잉크를 최종 Native paint에서 확인한다.
//! 주석 갱신: 2026-11-06 04:45:01 KST; 직전 파일 커밋: c417310cab 2026-10-30T19:50:11+09:00.
//! 편람 실측 Native 2026-10-28 / fresh WASM 2026-10-29: 96dpi, 한컴 2024 Print PDFium, 2px raw 실루엣.
//! 공개 글꼴 원본의 윤곽을 사용하며 아래 수치는 관련 편람의 별도 시각 검증이다.
//! HWP 200쪽 Native 100.00% / fresh WASM 100.00%.
//! HWP 전 383쪽 최저 Native 99.96% / fresh WASM 99.96%.
//! HWPX 200쪽 Native 100.00% / fresh WASM 100.00%.
//! HWPX 전 383쪽 최저 Native 99.96% / fresh WASM 99.96%.
//! 근거: mydocs/pr/assets/issue_8153/handbook-validation-20261028/README.md.
//! #11112 주석 갱신 2026-12-29 21:24 +0900. 직전 파일 변경 5e0e5819da5b (2026-11-25T00:14:53+09:00).
//! 충북 보육 일정 HWPX의 한컴 2020 Print PDF와 2026-12-29 96 DPI·2px raw 실루엣을 대조했다.
//! 1쪽 Native 99.56% / fresh WASM 99.83%, 전 6쪽 최저 Native 99.56% / fresh WASM 99.82%.
//! 실제 문서의 근거는 mydocs/pr/assets/issue_11112/comparison.json에 있다. 아래 합성 paint는
//! 세 기호의 내장 공급을 같은 원본 글꼴의 명시 공급과 비교한다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::paint::RenderProfile;
use rhwp::renderer::{layer_renderer::LayerRasterRenderer, skia::SkiaLayerRenderer};
use rhwp::{model::style::SubstFont, DocumentCore};

#[test]
fn empty_symbol_uses_real_fallback_without_changing_source_or_positions() {
    use rhwp::renderer::{font_symbol_coverage::empty_symbol_codepoints, native_webfonts};
    const SYMBOL: char = '¢';
    const PRIMARY_REQUEST: &str = "RHWP Empty Cent Fixture";
    const FALLBACK_REQUEST: &str = "RHWP Cent Fallback Fixture";
    let primary = native_webfonts::decode_font(include_bytes!(
        "../../assets/fonts/SpoqaHanSans-Regular.woff2"
    ))
    .expect("배포 WOFF2의 압축을 해제해 실제 Native 프로그램을 읽는다");
    let fallback = include_bytes!("../fixtures/fonts/source-sans-3/SourceSans3-3.052-Regular.otf");
    let face = ttf_parser::Face::parse(&primary, 0).unwrap();
    let empty = face.glyph_index(SYMBOL).expect("원본 cmap의 센트 기호");
    assert!(face.glyph_bounding_box(empty).is_none());
    assert!(empty_symbol_codepoints(&primary, 0).contains(&u32::from(SYMBOL)));
    let face = ttf_parser::Face::parse(fallback, 0).unwrap();
    let visible = face.glyph_index(SYMBOL).expect("대체 원본의 센트 기호");
    assert!(face.glyph_bounding_box(visible).is_some());

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "¢").unwrap();
    let mut document = core.document().clone();
    for language in &mut document.doc_info.font_faces {
        for font in language {
            font.name = PRIMARY_REQUEST.into();
            font.subst_font = Some(SubstFont {
                face: FALLBACK_REQUEST.into(),
                font_type: 1,
                ..Default::default()
            });
        }
    }
    core.set_document(document);
    let source = core.export_hwp_native().unwrap();
    let tree = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    // 같은 이름의 설치본은 cmap·윤곽이 다를 수 있다. 두 시험 입력을 명시 별칭에만 연결한다.
    let with_empty = SkiaLayerRenderer::new()
        .try_with_font_data(&[primary, fallback.to_vec()])
        .unwrap()
        .with_font_family_alias(PRIMARY_REQUEST, "SpoqaHanSans")
        .unwrap()
        .with_font_family_alias(FALLBACK_REQUEST, "Source Sans 3")
        .unwrap();
    let reference = SkiaLayerRenderer::new()
        .try_with_font_data(&[fallback.to_vec()])
        .unwrap()
        .with_font_family_alias(FALLBACK_REQUEST, "Source Sans 3")
        .unwrap();
    let expected = reference.render_png(&tree).unwrap();
    let actual = with_empty.render_png(&tree).unwrap();
    assert!(
        actual == expected,
        "앞 face의 빈 기호가 같은 fallback의 실제 잉크를 가리지 않는다"
    );
    let trace: serde_json::Value = serde_json::from_str(
        &with_empty
            .get_font_decision_trace(&core, 0, r#"{"maxCharacters":16}"#)
            .unwrap(),
    )
    .unwrap();
    let record = trace["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["source"]["character"] == SYMBOL.to_string())
        .unwrap();
    assert_eq!(record["paint"]["native"]["resolved"], "Source Sans 3");
    assert_eq!(record["paint"]["native"]["source"], "custom");
    assert_eq!(
        core.export_hwp_native().unwrap(),
        source,
        "공급 정책은 원문/글꼴 선언/저장본을 바꾸지 않는다"
    );
}

// 관계형: 같은 주 프로그램의 결측 기호는 파일의 유형 선언 유무와 무관하게 같은 반각 칸에 그린다.
// 주석 갱신: 2026-11-09T01:08:28+09:00. 실물 좌표를 고정하지 않는 합성 Native paint 검사다.
// 관련 편람 HWP 198쪽 보정 전 raw: Native 99.71%, fresh WASM 99.68%. 독립 Print와 직접 판독 후 추가.
// MIT 합성 TTF·CFF를 메모리에서만 공급하며 한컴·개인 글꼴이나 OS 설치에 의존하지 않는다.
#[test]
fn missing_primary_symbol_keeps_the_same_slot_with_unclassified_font_type() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::native_pua_fonts::NativePuaFonts;
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
    use rhwp::renderer::TextStyle;

    let primary = include_bytes!("../fixtures/fonts/RHWPEquationLatinOnly.ttf").to_vec();
    let fallback =
        include_bytes!("../fixtures/fonts/source-sans-3/SourceSans3-3.052-Regular.otf").to_vec();
    let glyph = '∙';
    assert!(ttf_parser::Face::parse(&primary, 0)
        .unwrap()
        .glyph_index(glyph)
        .is_none());
    assert!(ttf_parser::Face::parse(&fallback, 0)
        .unwrap()
        .glyph_index(glyph)
        .is_some());
    let renderer = SkiaLayerRenderer::new()
        .try_with_font_data(&[primary.clone(), fallback.clone()])
        .unwrap();
    let family = "RHWP Equation Contract,Source Sans 3";
    let mut fonts = NativePuaFonts::default();
    for declared_ttf in [false, true] {
        fonts
            .register_otf_for_source(family, false, false, declared_ttf, &primary, 0)
            .unwrap();
    }
    // 유형 미상 공급은 실제 표시 후보도 적재한다. 뒤 CFF의 coverage는 주 TTF의 coverage가 아니다.
    fonts
        .register_otf_for_source(family, false, false, false, &fallback, 0)
        .unwrap();
    let render = |declared_ttf| {
        let run = TextRunNode {
            text: glyph.to_string(),
            style: TextStyle {
                font_family: family.into(),
                font_size: 12.0,
                color: 0,
                letter_spacing: -0.4,
                source_font_is_ttf: declared_ttf,
                native_otf_metrics: fonts.get_otf_for_source(family, false, false, declared_ttf),
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 12.0,
            field_marker: Default::default(),
            layout_positions: Some(vec![0.0, 6.0]),
            display_text: None,
        };
        let tree = PageLayerTree::new(
            48.0,
            32.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 48.0, 32.0),
                None,
                vec![PaintOp::text_run(
                    BoundingBox::new(20.0, 4.0, 6.0, 12.0),
                    run,
                )],
            ),
        );
        renderer.render_png(&tree).unwrap()
    };
    let explicit = render(true);
    let unclassified = render(false);
    assert!(
        unclassified == explicit,
        "같은 실제 TTF 결측과 같은 fallback 잉크는 유형 선언만으로 원점이 달라지지 않는다"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn packaged_mapped_symbols_render_without_system_or_path_fonts() {
    const CHILD: &str = "RHWP_PACKAGED_MAPPED_SYMBOL_TEST_CHILD";
    const DONE: &str = "RHWP packaged mapped symbols verified";
    if std::env::var_os(CHILD).is_some() {
        assert_packaged_mapped_symbol_ink();
        println!("{DONE}");
        return;
    }

    // Fontconfig와 Skia의 초기화가 다른 검사의 글꼴 캐시를 물려받지 않게 한다.
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir(directory.path().join("fonts")).unwrap();
    std::fs::create_dir(directory.path().join("cache")).unwrap();
    let config = directory.path().join("fonts.conf");
    let location = directory
        .path()
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    std::fs::write(
        &config,
        format!(
            r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig><dir>{location}/fonts</dir><cachedir>{location}/cache</cachedir></fontconfig>"#
        ),
    )
    .unwrap();
    let thread = std::thread::current();
    let name = thread
        .name()
        .expect("libtest runs this case on a named thread");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, "1")
        .env("FONTCONFIG_FILE", &config)
        .env("RHWP_WEBFONT_OFFLINE", "1")
        .env_remove("FONTCONFIG_PATH")
        .env_remove("RHWP_FONT_PATH")
        .current_dir(directory.path())
        .output()
        .expect("run the exact case in an empty Fontconfig environment");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains(DONE),
        "isolated glyph case failed with {}\n{stdout}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(target_os = "linux")]
fn assert_packaged_mapped_symbol_ink() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
    use rhwp::renderer::TextStyle;

    const FAMILY: &str = "Noto Sans Symbols2";
    assert_eq!(
        skia_safe::FontMgr::default().count_families(),
        0,
        "the isolated process must have no system fonts"
    );
    let explicit = SkiaLayerRenderer::new()
        .try_with_font_data(&[
            include_bytes!("../../assets/fonts/NotoSansSymbols2-Regular.ttf").to_vec(),
        ])
        .unwrap();
    let options = RasterRenderOptions {
        transparent: false,
        background_color: Some(0x00ff_ffff),
        ..Default::default()
    };
    for character in ['\u{1f53e}', '\u{1f878}', '\u{1f8ad}'] {
        let bounds = BoundingBox::new(8.0, 8.0, 48.0, 48.0);
        let run = TextRunNode {
            text: character.to_string(),
            style: TextStyle {
                font_family: FAMILY.into(),
                font_size: 32.0,
                color: 0,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 40.0,
            field_marker: Default::default(),
            layout_positions: Some(vec![0.0, 32.0]),
            display_text: None,
        };
        let tree = PageLayerTree::new(
            64.0,
            64.0,
            LayerNode::leaf(bounds, None, vec![PaintOp::text_run(bounds, run)]),
        );
        let supplied = explicit.render_pixels_with_options(&tree, options).unwrap();
        assert!(
            supplied.bytes.chunks_exact(4).any(|pixel| pixel[0] < 255),
            "the explicitly supplied glyph {character:?} must paint ink"
        );
        let renderer = SkiaLayerRenderer::new().with_font_fallback_reporting(true);
        let packaged = renderer.render_pixels_with_options(&tree, options).unwrap();
        assert!(
            packaged == supplied,
            "packaged and explicitly supplied paint must match for {character:?}, got {:?}",
            renderer.font_fallback_report()
        );
    }
}
