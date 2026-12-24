//! 관계형: 수식 글꼴에 없는 문자를 어느 글꼴의 어떤 글자로 그리는지 공개 글꼴만으로 검사한다.
//! Native 검사는 정한 글꼴만 설치된 별도 프로세스에서 돌고, 기대 그림은 같은 글꼴의 독립 Skia paint다.
//! 실물 페이지 좌표에 의존하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

/// 원 수식 글꼴의 빼기 기호.
const SOURCE_MINUS: &str = "\u{e046}";

#[test]
fn svg_minus_without_the_source_glyph_is_a_minus_sign() {
    use rhwp::model::control::Control;
    use rhwp::{paint::RenderProfile, DocumentCore};
    let mut core =
        DocumentCore::from_bytes(include_bytes!("../../samples/equation-lim.hwp")).unwrap();
    let texts = |core: &DocumentCore, text: &str| {
        let svg = core
            .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
            .unwrap();
        svg.matches(&format!(">{text}</text>")).count()
    };
    // 수정 전에는 문장용 하이픈(U+002D)을 썼다.
    assert_eq!((texts(&core, "−"), texts(&core, "-")), (1, 0));
    // 원 글꼴에 글리프가 있으면 원 코드를 그대로 쓴다.
    let source = include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");
    assert!(core
        .register_text_font_glyph_coverage_native("HYhwpEQ", source, 0)
        .unwrap());
    assert_eq!((texts(&core, "−"), texts(&core, SOURCE_MINUS)), (0, 1));
    // 표시만 바꾼다. 검색·복사가 읽는 수식 원문은 그대로다.
    let paragraphs = &core.document().sections[0].paragraphs;
    let script = paragraphs.iter().flat_map(|p| &p.controls).find_map(|c| {
        let Control::Equation(equation) = c else {
            return None;
        };
        Some(&equation.script)
    });
    let script = script.unwrap();
    assert!(script.contains('-') && !script.contains('−'), "{script}");
}

// Fontconfig의 설치 글꼴을 바꿔 끼울 수 있는 Linux에서만 결과가 정해진다.
#[cfg(all(feature = "native-skia", target_os = "linux"))]
mod native {
    use super::SOURCE_MINUS;
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
    use rhwp::renderer::equation::hancom_glyphs::GlyphRun;
    use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
    use rhwp::renderer::layer_renderer::LayerRasterRenderer;
    use rhwp::renderer::render_tree::{BoundingBox, EquationNode};
    use rhwp::renderer::skia::SkiaLayerRenderer;
    use skia_safe::{
        font, surfaces, AlphaType, Color, ColorType, Data, Font, FontMgr, ImageInfo, Paint,
        Typeface,
    };

    const SANS: &[u8] =
        include_bytes!("../fixtures/fonts/source-sans-3/SourceSans3-3.052-Regular.otf");
    const SANS_BOLD: &[u8] =
        include_bytes!("../fixtures/fonts/source-sans-3/SourceSans3-3.052-Bold.otf");
    const MATH: &[u8] = include_bytes!("../../assets/fonts/NotoSansMath-Regular.woff2");
    const SIZE: f64 = 32.0;
    /// 본문과 같은 합성 기울기.
    const ITALIC_SKEW: f32 = -0.333;
    const CHILD: &str = "RHWP_7642_EQUATION_GLYPH_CHILD";
    const DONE: &str = "RHWP_7642_EQUATION_GLYPH_DONE";

    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Fontconfig는 프로세스마다 한 번 초기화된다. 부른 검사 한 건만 `installed`만 설치된 자식에서 돌린다.
    fn with_installed(installed: Option<&[u8]>, check: impl FnOnce()) {
        if std::env::var_os(CHILD).is_some() {
            check();
            println!("{DONE}");
            return;
        }
        let name = std::thread::current().name().unwrap().to_owned();
        let directory = Directory(std::env::temp_dir().join(format!(
            "rhwp-7642-{}-{}",
            std::process::id(),
            name.replace(':', "-")
        )));
        let path = &directory.0;
        std::fs::create_dir_all(path.join("fonts")).unwrap();
        if let Some(bytes) = installed {
            std::fs::write(path.join("fonts/installed.ttf"), bytes).unwrap();
        }
        let config = path.join("fonts.conf");
        std::fs::write(
            &config,
            format!(
                "<?xml version=\"1.0\"?><fontconfig><dir>{0}/fonts</dir><cachedir>{0}/cache</cachedir></fontconfig>",
                path.display()
            ),
        )
        .unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name, "--nocapture"])
            .env(CHILD, "1")
            .env("FONTCONFIG_FILE", config)
            .env("HOME", path)
            .env_remove("XDG_DATA_HOME")
            .env_remove("FONTCONFIG_PATH")
            .env_remove("RHWP_FONT_PATH")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains(DONE),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn face(bytes: &[u8]) -> Typeface {
        FontMgr::default()
            .new_from_data(Data::new_copy(bytes), Some(0))
            .unwrap()
    }

    fn has(face: &Typeface, ch: char) -> bool {
        face.unichar_to_glyph(ch as i32) != 0
    }

    /// 원 수식 글꼴은 없고 수식 글꼴 목록의 첫 이름에 Source Sans 3만 공급한 화면.
    fn sans_renderer() -> SkiaLayerRenderer {
        SkiaLayerRenderer::new()
            .try_with_font_data(&[SANS.to_vec(), SANS_BOLD.to_vec()])
            .unwrap()
            .with_font_family_alias("Latin Modern Math", &face(SANS).family_name())
            .unwrap()
    }

    fn text(text: &str) -> LayoutKind {
        LayoutKind::Text(text.into())
    }

    fn run(glyphs: &str) -> LayoutKind {
        LayoutKind::HancomGlyphs(GlyphRun {
            font_family: "HyhwpEQ",
            glyphs: glyphs.into(),
            positions: (0..glyphs.chars().count())
                .map(|i| i as f64 * 20.0)
                .collect(),
            shears: vec![0.0; glyphs.chars().count()],
            width: 40.0,
            baseline_shift: 0.0,
        })
    }

    fn equation_box(kind: LayoutKind) -> LayoutBox {
        LayoutBox {
            font_size: SIZE,
            x: 11.25,
            y: 4.0,
            width: 40.0,
            height: 60.0,
            baseline: 40.0,
            kind,
        }
    }

    /// SVG 수식이 실제로 내보낸 글꼴 순서.
    fn svg_families() -> Vec<String> {
        let svg = rhwp::renderer::equation::svg_render::render_equation_svg(
            &equation_box(text("x")),
            "#000000",
            SIZE,
        );
        let list = svg.split("font-family=\"").nth(1).unwrap();
        let list = list.split('"').next().unwrap();
        list.split(',')
            .map(|name| name.trim().trim_matches('\'').to_owned())
            .collect()
    }

    /// 목록에 적힌 글꼴은 Fontconfig 설정과 무관하게 `/usr/share/fonts`에서도 찾는다.
    /// 거기에 수학 글꼴이나 Times가 있는 컴퓨터에서는 "없는 글꼴"이라는 전제가 서지 않는다.
    fn listed_fonts_are_missing() -> bool {
        let mut installed = usvg::fontdb::Database::new();
        for directory in rhwp::renderer::font_paths::system_font_dirs() {
            installed.load_fonts_dir(directory);
        }
        let listed = svg_families();
        let missing = !installed
            .faces()
            .flat_map(|face| &face.families)
            .any(|(name, _)| listed.contains(name));
        if !missing {
            println!("수식 글꼴이 표준 폴더에 있음 — 건너뜀");
        }
        missing
    }

    fn page(kind: LayoutKind, profile: RenderProfile) -> PageLayerTree {
        let equation = EquationNode {
            svg_content: "".into(),
            layout_box: std::sync::Arc::new(equation_box(kind)),
            color_str: "#000000".into(),
            color: 0,
            font_size: SIZE,
            script: String::new(),
            section_index: None,
            para_index: None,
            control_index: None,
            cell_index: None,
            cell_para_index: None,
            note_ref: None,
        };
        let op = PaintOp::equation(BoundingBox::new(13.0, 6.0, 60.0, 60.0), equation);
        let bounds = BoundingBox::new(0.0, 0.0, 80.0, 80.0);
        PageLayerTree::with_profile(80.0, 80.0, LayerNode::leaf(bounds, None, vec![op]), profile)
    }

    fn paint(
        renderer: &SkiaLayerRenderer,
        kind: LayoutKind,
        profile: RenderProfile,
    ) -> image::RgbaImage {
        let png = renderer.render_png(&page(kind, profile)).unwrap();
        image::load_from_memory(&png).unwrap().to_rgba8()
    }

    /// 수식 글자의 글꼴 설정. 전진과 윤곽을 화소에 맞추지 않는다.
    fn positioned(face: &Typeface, slanted: bool) -> Font {
        let mut font = Font::new(face.clone(), SIZE as f32);
        font.set_edging(font::Edging::AntiAlias);
        font.set_hinting(skia_safe::FontHinting::None);
        font.set_subpixel(true);
        if slanted {
            font.set_skew_x(ITALIC_SKEW);
        }
        font
    }

    /// `page()`의 원점에 한 글자를 직접 그린 그림.
    fn reference(font: &Font, ch: char) -> image::RgbaImage {
        assert!(has(&font.typeface(), ch), "검사 글꼴에 {ch}가 없다");
        let mut surface = surfaces::raster_n32_premul((80, 80)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(Color::BLACK);
        canvas.draw_str(ch.to_string(), (24.25, 50.0), font, &paint);
        let info = ImageInfo::new((80, 80), ColorType::RGBA8888, AlphaType::Unpremul, None);
        let mut pixels = vec![0u8; 80 * 80 * 4];
        assert!(surface.image_snapshot().read_pixels(
            &info,
            &mut pixels,
            80 * 4,
            (0, 0),
            skia_safe::image::CachingHint::Disallow
        ));
        image::RgbaImage::from_raw(80, 80, pixels).unwrap()
    }

    #[test]
    fn math_italic_variables_without_any_glyph_are_plain_letters_in_italics() {
        with_installed(None, || {
            if !listed_fonts_are_missing() {
                return;
            }
            let renderer = sans_renderer();
            let (regular, bold) = (face(SANS), face(SANS_BOLD));
            for (variable, letter, face) in [
                ('𝜋', 'π', &regular),
                ('𝛼', 'α', &regular),
                ('𝛺', 'Ω', &regular),
                ('ℎ', 'h', &regular),
                ('𝑥', 'x', &regular),
                ('𝝅', 'π', &bold),
                ('𝑨', 'A', &bold),
            ] {
                assert!(!has(face, variable));
                for profile in [RenderProfile::Screen, RenderProfile::Print] {
                    let actual = paint(&renderer, text(&variable.to_string()), profile);
                    // 수정 전에는 첫 글꼴의 빈 글리프 상자가 나왔다.
                    assert!(
                        actual == reference(&positioned(face, true), letter),
                        "{variable}: {letter}의 기울임체가 아니다 ({profile:?})"
                    );
                }
            }
        });
    }

    #[test]
    fn missing_equation_characters_use_the_installed_font_that_has_them() {
        // 설치 글꼴의 이름은 수식 글꼴 목록에 없다. 문자를 가진 글꼴을 플랫폼에 물어야만 찾는다.
        let math = wuff::decompress_woff2(MATH).unwrap();
        with_installed(Some(&math), || {
            if !listed_fonts_are_missing() {
                return;
            }
            let renderer = sans_renderer();
            let math = face(&math);
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                assert!(!has(&face(SANS), '𝜋') && !has(&face(SANS), '⫽'));
                assert!(
                    paint(&renderer, text("𝜋"), profile)
                        == reference(&positioned(&math, false), '𝜋'),
                    "보통 수식 글자 ({profile:?})"
                );
                assert!(
                    paint(&renderer, run("⫽"), profile)
                        == reference(&positioned(&math, false), '⫽'),
                    "글리프 런 ({profile:?})"
                );
            }
        });
    }

    fn ink_width(image: &image::RgbaImage) -> u32 {
        let columns = || image.enumerate_pixels().filter(|(_, _, p)| p[3] > 127);
        let left = columns().map(|(x, _, _)| x).min().unwrap();
        columns().map(|(x, _, _)| x).max().unwrap() - left + 1
    }

    #[test]
    fn minus_is_the_minus_sign_of_the_fallback_font() {
        const SOURCE: &[u8] =
            include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");
        with_installed(None, || {
            let missing = sans_renderer();
            let supplied = SkiaLayerRenderer::new()
                .try_with_font_data(&[SOURCE.to_vec(), SANS.to_vec()])
                .unwrap()
                .with_font_family_alias("HyhwpEQ", &face(SOURCE).family_name())
                .unwrap()
                .with_font_family_alias("Latin Modern Math", &face(SANS).family_name())
                .unwrap();
            let sans = positioned(&face(SANS), false);
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                let minus = paint(&missing, run(SOURCE_MINUS), profile);
                assert!(minus == reference(&sans, '−'), "{profile:?}");
                assert!(ink_width(&minus) > ink_width(&reference(&sans, '-')));
                // 원 글꼴에 글리프가 있으면 그대로 그린다.
                assert!(
                    paint(&supplied, run(SOURCE_MINUS), profile)
                        == reference(&positioned(&face(SOURCE), false), '\u{e046}'),
                    "{profile:?}"
                );
            }
        });
    }

    #[test]
    fn minus_is_a_hyphen_when_no_font_has_the_minus_sign() {
        const ASCII: &[u8] = include_bytes!("../fixtures/fonts/RHWPEquationCJKRegular.ttf");
        with_installed(None, || {
            if !listed_fonts_are_missing() {
                return;
            }
            let ascii = face(ASCII);
            assert!(!has(&ascii, '−'));
            let renderer = SkiaLayerRenderer::new()
                .try_with_font_data(&[ASCII.to_vec()])
                .unwrap()
                .with_font_family_alias("Latin Modern Math", &ascii.family_name())
                .unwrap();
            let actual = paint(&renderer, run(SOURCE_MINUS), RenderProfile::Print);
            assert!(actual == reference(&positioned(&ascii, false), '-'));
        });
    }

    /// 표시 글리프를 바꿔도 검색·복사하는 글자는 수식 원문과 같아야 한다.
    #[cfg(feature = "pdf-import")]
    #[test]
    fn pdf_minus_is_extracted_as_the_source_hyphen() {
        use rhwp::renderer::pdf::{layer_trees_to_pdf_with_options, DirectPdfExportOptions};
        let math = wuff::decompress_woff2(MATH).unwrap();
        with_installed(Some(&math), || {
            // 원 글꼴 코드의 x-1.
            let page = page(run("\u{e0fc}\u{e046}\u{e034}"), RenderProfile::Print);
            let pdf = layer_trees_to_pdf_with_options(&[page], &DirectPdfExportOptions::default())
                .unwrap();
            let document =
                pdf_oxide::PdfDocument::from_bytes_with_limits(pdf, Default::default()).unwrap();
            let text = document.extract_text(0).unwrap();
            assert_eq!(text.split_whitespace().collect::<String>(), "x-1");
        });
    }

    #[test]
    fn native_equations_follow_the_svg_font_order_and_its_serif() {
        const CODE: &[u8] =
            include_bytes!("../fixtures/fonts/source-code-pro/SourceCodePro-Regular.otf");
        with_installed(None, || {
            if !listed_fonts_are_missing() {
                return;
            }
            let supply = |families: &[(&str, &[u8])]| {
                families.iter().fold(
                    SkiaLayerRenderer::new()
                        .try_with_font_data(&[SANS.to_vec(), CODE.to_vec()])
                        .unwrap(),
                    |renderer, (requested, bytes)| {
                        renderer
                            .with_font_family_alias(requested, &face(bytes).family_name())
                            .unwrap()
                    },
                )
            };
            let mut families = svg_families();
            let expected = supply(&[(&families[0], SANS)]);
            assert_eq!(families.pop().as_deref(), Some("serif"));
            // generic serif는 실제 명조 이름으로 찾는다. 설치된 산세리프를 앞세우지 않는다.
            families.extend(["Liberation Serif", "DejaVu Sans"].map(str::to_owned));
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                let expected = paint(&expected, text("x"), profile);
                let wrong: Vec<_> = families
                    .windows(2)
                    .filter(|pair| {
                        let renderer = supply(&[(&pair[0], SANS), (&pair[1], CODE)]);
                        paint(&renderer, text("x"), profile) != expected
                    })
                    .collect();
                assert!(
                    wrong.is_empty(),
                    "앞 글꼴을 쓰지 않는다: {wrong:?} ({profile:?})"
                );
            }
        });
    }

    #[test]
    fn equation_letters_are_not_fitted_to_the_pixel_grid() {
        with_installed(None, || {
            let renderer = sans_renderer();
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                // 원점이 1/4 화소라, 힌팅하거나 정수 화소로 옮긴 글자는 여기서 드러난다.
                assert!(
                    paint(&renderer, text("x"), profile)
                        == reference(&positioned(&face(SANS), false), 'x'),
                    "{profile:?}"
                );
            }
        });
    }
}
