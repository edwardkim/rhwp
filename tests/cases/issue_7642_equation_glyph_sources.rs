//! 관계형: 수식 글꼴에 없는 문자를 어느 글꼴의 어떤 글자로 그리고, PDF에서 어떤 글자로 추출하는지 검사한다.
//! 주석 갱신 2027-01-01T23:42:46+09:00. 직전 파일 변경 2027-01-01T15:58:01+09:00 (f114ecc63a7dd627004d6a5bc96296918ac28bf5).
//! 입력: 글자 하나씩만 든 합성 수식 상자, 그리고 samples/equation-lim.hwp의 수식 원문만 바꾼 합성 수식.
//! 글꼴은 저장소의 공개 fixture만 쓴다. 원 수식 face가 없거나 그 글리프를 가진 조건은 fixture의 cmap과 이름으로 만든다.
//! 계약: ① 원 face가 없을 때 고른 글꼴·글자가 같은 fixture를 직접 그린 Skia 그림과 화소까지 같다.
//!   ② 글리프 런의 빼기는 U+2212, 구형 낱글자 상자는 한컴 인쇄 획이다. 공급한 글리프가 있으면 그대로 쓴다.
//!   ③ SVG 경유와 직접 PDF가 모두 그린 문자 U+2212를 추출하고 수식 원문은 '-'로 남는다.
//!   ④ SVG 경유 PDF와 글꼴을 임베드한 인쇄 SVG도 공급한 구형 face의 '-'를 그대로 쓴다.
//!   ⑤ 일반 수식의 공개 이탤릭 그리스 문자는 Skia 기본 표본화로, 글꼴을 명시한 상자와
//!      연산자·굵은 이탤릭·라틴 변수는 기존 소수점 위치로 그린 결과와 대조한다.
//!   ⑥ 구형 등호의 두 평행 획은 원 글꼴에 등호가 없는 경우에만 그린다.
//!   ⑦ 원 글꼴이 없는 구형 둥근괄호는 중앙 세로획의 폭이 한 화소 미만일 때만 본문처럼 표본화한다.
//!      원 글꼴이 있거나 획이 충분히 넓으면 수식의 소수 위치를 유지한다.
//!   ⑧ 일반 수식의 별표(*)와 글꼴을 지정한 별표, 수학 연산자(∗)의 표본화를 구분한다.
//!   ⑨ 한컴바탕 계열에 배정된 수학 프라임은 원 글리프의 소수점 위치와 획을 유지한다.
//! 시각 측정 해당 없음: 실제 문서의 쪽을 그리지 않고 쪽 좌표·쪽수·golden을 기대값으로 두지 않는다. 한컴 Print와
//! 비교할 쪽이 없어 raw 일치율을 적지 않으며, 다른 문서의 수치를 이 검사의 측정값으로 옮기지 않는다.
//! Native 검사는 정한 글꼴만 설치된 별도 프로세스에서 돈다. 표준 폴더의 글꼴이 전제를 깨면 건너뛰지 않고 실패한다.
//! 근거는 mydocs/pr/archives/pr_10962_review.md와 pr_11230_review.md의 수식 글꼴 보정을 따른다.
#![cfg(not(target_arch = "wasm32"))]

/// 원 수식 글꼴의 빼기 기호.
const SOURCE_MINUS: &str = "\u{e046}";
/// 구형 수식의 원 face. 빼기 기호를 '-'에 둔다.
const LEGACY: &str = "RHWP Hancom Legacy Equation";
/// '-'는 있고 U+2212는 없는 글꼴.
const ASCII: &[u8] = include_bytes!("../fixtures/fonts/RHWPEquationCJKRegular.ttf");

/// 수식 하나뿐인 문서의 원문을 바꾼다. `legacy`는 버전 문자열이 빈 구형 수식이다.
fn equation_document(script: &str, legacy: bool) -> rhwp::DocumentCore {
    use rhwp::model::control::Control;
    let mut core =
        rhwp::DocumentCore::from_bytes(include_bytes!("../../samples/equation-lim.hwp")).unwrap();
    let mut document = core.document().clone();
    let mut equations = 0;
    for paragraph in &mut document.sections[0].paragraphs {
        for control in &mut paragraph.controls {
            if let Control::Equation(equation) = control {
                equation.script = script.into();
                if legacy {
                    equation.version_info.clear();
                    equation.font_name = "HYhwpEQ".into();
                }
                equations += 1;
            }
        }
    }
    assert_eq!(equations, 1);
    core.set_document(document);
    core
}

/// 인쇄 SVG에서 한 글자만 든 `<text>`의 수.
fn svg_texts(core: &rhwp::DocumentCore, text: &str) -> usize {
    let svg = core
        .render_page_svg_layer_with_profile_native(0, rhwp::paint::RenderProfile::Print)
        .unwrap();
    svg.matches(&format!(">{text}</text>")).count()
}

#[test]
fn svg_minus_without_the_source_glyph_is_a_minus_sign() {
    use rhwp::model::control::Control;
    let mut core =
        rhwp::DocumentCore::from_bytes(include_bytes!("../../samples/equation-lim.hwp")).unwrap();
    // 수정 전에는 문장용 하이픈(U+002D)을 썼다.
    assert_eq!((svg_texts(&core, "−"), svg_texts(&core, "-")), (1, 0));
    // 원 글꼴에 글리프가 있으면 원 코드를 그대로 쓴다.
    let source = include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");
    assert!(core
        .register_text_font_glyph_coverage_native("HYhwpEQ", source, 0)
        .unwrap());
    assert_eq!(
        (svg_texts(&core, "−"), svg_texts(&core, SOURCE_MINUS)),
        (0, 1)
    );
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

#[test]
fn svg_legacy_minus_without_the_source_glyph_is_a_minus_sign() {
    const OTHER: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    let minuses = |core: &rhwp::DocumentCore| (svg_texts(core, "−"), svg_texts(core, "-"));
    let mut run = equation_document("x-1", true);
    assert_eq!(minuses(&run), (1, 0));
    run.register_text_font_glyph_coverage_native(LEGACY, OTHER, 0)
        .unwrap();
    assert_eq!(minuses(&run), (1, 0));
    run.clear_text_font_family_native(LEGACY);
    run.register_text_font_glyph_coverage_native(LEGACY, ASCII, 0)
        .unwrap();
    assert_eq!(minuses(&run), (0, 1));
    // 굵은 기호는 원 face가 있어도 공개 글꼴로 그린다.
    let mut core = equation_document("bold {x-1}", true);
    assert_eq!(minuses(&core), (1, 0));
    core.register_text_font_glyph_coverage_native(LEGACY, ASCII, 0)
        .unwrap();
    assert_eq!(minuses(&core), (1, 0));
}

/// 구형 등호의 두 가로획은 같은 글리프 원점을 쓰며 실제 글꼴이 있으면 경로를 만들지 않는다.
#[test]
fn legacy_equals_falls_back_to_two_parallel_strokes_only_without_a_source_glyph() {
    const NO_EQUALS: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    // LastResort는 전체 문자 범위가 paint용 cmap 수집 한도를 넘는다.
    // 등호가 실제로 없는 face와 등호를 공급하는 소형 face를 구분한다.
    for (font, supplied) in [(None, false), (Some(NO_EQUALS), false), (Some(ASCII), true)] {
        let mut core = equation_document("x=1", true);
        if let Some(source) = font {
            let face = ttf_parser::Face::parse(source, 0).unwrap();
            assert_eq!(face.glyph_index('=').is_some(), supplied);
            assert!(core
                .register_text_font_glyph_coverage_native(LEGACY, source, 0)
                .unwrap());
        }
        let svg = core
            .render_page_svg_layer_with_profile_native(0, rhwp::paint::RenderProfile::Print)
            .unwrap();
        let xml = roxmltree::Document::parse(&svg).unwrap();
        let mut paths = xml.descendants().filter(|n| n.has_tag_name("path"));
        let equals = xml
            .descendants()
            .filter(|n| n.has_tag_name("text") && n.text() == Some("="))
            .collect::<Vec<_>>();
        assert_eq!(equals.len(), usize::from(supplied));
        if supplied {
            assert_eq!(equals[0].attribute("font-family"), Some(LEGACY));
        } else {
            let em = xml
                .descendants()
                .find(|n| n.has_tag_name("text") && n.text() == Some("1"))
                .unwrap()
                .attribute("font-size")
                .unwrap()
                .parse::<f64>()
                .unwrap();
            let data = paths.next().unwrap().attribute("d").unwrap();
            assert_eq!(data.matches('Z').count(), 2);
            let coords = data
                .split(['M', 'L', 'Z', ','])
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(coords.len(), 16);
            for stroke in coords.chunks_exact(8) {
                assert!(((stroke[2] - stroke[0]) / em - 0.75).abs() < 0.001);
                assert!(((stroke[5] - stroke[1]) / em - 0.048).abs() < 0.001);
                assert_eq!(stroke[0], stroke[6]);
                assert_eq!(stroke[1], stroke[3]);
            }
            assert_eq!(coords[0], coords[8]);
            assert!(((coords[9] - coords[1]) / em - 0.19).abs() < 0.001);
        }
        assert!(paths.next().is_none());
    }
}

/// #11193 한컴 2024 인쇄의 Type3 빼기 획은 가로 149..861, 기준선 위 329..377(천분율)이다.
/// 이 분수의 낱글자 상자와 글리프 런은 대체 경로가 다르다. 글꼴이 없을 때 획 자체가 빠져도 실패시킨다.
#[test]
fn legacy_fraction_minus_uses_print_ink_only_when_unsupplied() {
    const OTHER: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    for family in [LEGACY, "HyhwpEQ"] {
        let mut core = equation_document("LEFT ( {12-3} over {4} RIGHT )", true);
        for font in [None, Some(OTHER), Some(ASCII)] {
            if let Some(bytes) = font {
                core.clear_text_font_family_native(family);
                core.register_text_font_glyph_coverage_native(family, bytes, 0)
                    .unwrap();
            }
            let svg = core
                .render_page_svg_layer_with_profile_native(0, rhwp::paint::RenderProfile::Print)
                .unwrap();
            let xml = roxmltree::Document::parse(&svg).unwrap();
            let mut paths = xml.descendants().filter(|node| node.has_tag_name("path"));
            let supplied = font == Some(ASCII);
            assert_eq!(
                svg.matches(">-</text>").count(),
                usize::from(supplied),
                "{family}"
            );
            assert!(!svg.contains(">−</text>"));
            if !supplied {
                let path = paths.next().expect("분자에 빼기 획이 없음");
                let ink = path.attribute("d").unwrap();
                // 11pt, 96dpi인 분자에서 숫자 2의 기준선과 같은 높이를 사용한다.
                let two = xml
                    .descendants()
                    .find(|n| n.has_tag_name("text") && n.text() == Some("2"))
                    .unwrap();
                let baseline: f64 = two.attribute("y").unwrap().parse().unwrap();
                let em = 11.0 * 96.0 / 72.0;
                let coords = ink
                    .split(['M', 'L', 'Z', ','])
                    .filter(|v| !v.is_empty())
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect::<Vec<_>>();
                let (l, r, t, b) = (
                    0.149 * em,
                    0.861 * em,
                    baseline - 0.377 * em,
                    baseline - 0.329 * em,
                );
                assert!(ink.ends_with('Z') && coords.len() == 8);
                for (actual, expected) in coords.into_iter().zip([l, t, r, t, r, b, l, b]) {
                    assert!((actual - expected).abs() < 0.01, "{ink}");
                }
            }
            assert!(paths.next().is_none(), "빼기 획 중복");
        }
    }
}

/// 글꼴의 `name` 표만 바꿔 `family`라는 이름의 합성 글꼴을 만든다. 윤곽과 문자 표는 원래 글꼴 그대로다.
fn renamed(font: &[u8], family: &str) -> Vec<u8> {
    let text: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let postscript: Vec<u8> = family
        .replace(' ', "")
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect();
    // format 0, Windows/Unicode BMP/en-US의 family(1)·full(4)·PostScript(6) 이름.
    let records = [(1u16, &text), (4, &text), (6, &postscript)];
    let mut name = Vec::new();
    for value in [0u16, records.len() as u16, 6 + 12 * records.len() as u16] {
        name.extend(value.to_be_bytes());
    }
    let mut offset = 0u16;
    for (id, value) in records {
        for field in [3u16, 1, 0x0409, id, value.len() as u16, offset] {
            name.extend(field.to_be_bytes());
        }
        offset += value.len() as u16;
    }
    for (_, value) in records {
        name.extend(value);
    }
    let mut out = font.to_vec();
    out.resize(out.len().next_multiple_of(4), 0);
    let at = out.len() as u32;
    out.extend(&name);
    let entry = (12..)
        .step_by(16)
        .take(usize::from(u16::from_be_bytes([font[4], font[5]])))
        .find(|&entry| &font[entry..entry + 4] == b"name")
        .unwrap();
    out[entry + 8..entry + 12].copy_from_slice(&at.to_be_bytes());
    out[entry + 12..entry + 16].copy_from_slice(&(name.len() as u32).to_be_bytes());
    out
}

/// 글꼴 하나만 든 임시 폴더.
struct FontFolder(std::path::PathBuf);
impl FontFolder {
    fn new(name: &str, font: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!("rhwp-7642-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("font.ttf"), font).unwrap();
        Self(path)
    }
}
impl Drop for FontFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn print_svg_keeps_the_minus_of_an_embedded_legacy_face() {
    use rhwp::renderer::svg::FontEmbedMode;
    let core = equation_document("x-1", true);
    let fonts = FontFolder::new("svg", &renamed(ASCII, LEGACY));
    for profile in [
        rhwp::paint::RenderProfile::Screen,
        rhwp::paint::RenderProfile::Print,
    ] {
        let minuses = |paths: &[std::path::PathBuf]| {
            let svg = core
                .render_page_svg_with_fonts_and_profile(0, FontEmbedMode::Full, paths, profile)
                .unwrap();
            (
                svg.matches(">−</text>").count(),
                svg.matches(">-</text>").count(),
            )
        };
        assert_eq!(minuses(&[]), (1, 0), "{profile:?}: 원 face 없음");
        assert_eq!(
            minuses(std::slice::from_ref(&fonts.0)),
            (0, 1),
            "{profile:?}: 원 face"
        );
    }
}

/// 추출한 글자로 어느 문자를 그렸는지 본다. 글꼴 폴더는 PDF 내보내기 옵션으로만 공급한다.
#[cfg(feature = "pdf-import")]
#[test]
fn default_pdf_keeps_the_minus_of_a_supplied_legacy_face() {
    use rhwp::renderer::pdf::{PdfExportContext, PdfExportOptions};
    const OTHER: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    const SOURCE: &[u8] = include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");
    let minuses = |pdf: Vec<u8>| {
        let text = pdf_oxide::PdfDocument::from_bytes_with_limits(pdf, Default::default())
            .unwrap()
            .extract_text(0)
            .unwrap();
        ['−', '-', '\u{e046}'].map(|ch| text.matches(ch).count())
    };
    for (case, legacy, family, font, expected) in [
        ("구형 face에 '-' 있음", true, LEGACY, ASCII, [0, 1, 0]),
        ("구형 face에 '-' 없음", true, LEGACY, OTHER, [1, 0, 0]),
        (
            "현대 face에 U+E046 있음",
            false,
            "HyhwpEQ",
            SOURCE,
            [1, 0, 0],
        ),
    ] {
        let core = equation_document("x-1", legacy);
        let fonts = FontFolder::new("pdf", &renamed(font, family));
        let options = PdfExportOptions {
            font_paths: vec![fonts.0.clone()],
            ..Default::default()
        };
        let pdf = core
            .render_pages_pdf_native_with_options(&[0], &options)
            .unwrap();
        assert_eq!(minuses(pdf), expected, "{case}");
        // 글꼴 모음을 다시 쓰는 경로도 같다.
        let context = PdfExportContext::new(options);
        let pdf = core
            .render_pages_pdf_native_with_context(&[0], &context)
            .unwrap();
        assert_eq!(minuses(pdf), expected, "{case}, 글꼴 모음 재사용");
    }
}

// Fontconfig의 설치 글꼴을 바꿔 끼울 수 있는 Linux에서만 결과가 정해진다.
#[cfg(all(feature = "native-skia", target_os = "linux"))]
mod native {
    use super::{ASCII, LEGACY, SOURCE_MINUS};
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
    /// 어느 컴퓨터에도 없는 이름. 이 이름만 적은 상자는 표준 폴더의 글꼴을 찾지 않는다.
    const PRIVATE: &str = "RHWP 7642 Test Equation";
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

    /// 준 글꼴만 공급하고 각 이름을 글꼴에 이은 화면. 원 수식 글꼴은 따로 잇지 않으면 없다.
    fn renderer(families: &[(&str, &[u8])]) -> SkiaLayerRenderer {
        let mut fonts: Vec<_> = families.iter().map(|(_, bytes)| bytes.to_vec()).collect();
        fonts.dedup();
        families.iter().fold(
            SkiaLayerRenderer::new().try_with_font_data(&fonts).unwrap(),
            |renderer, (requested, bytes)| {
                renderer
                    .with_font_family_alias(requested, &face(bytes).family_name())
                    .unwrap()
            },
        )
    }

    /// 수식 글꼴 목록의 첫 이름에 Source Sans 3만 공급한 화면.
    fn sans_renderer() -> SkiaLayerRenderer {
        renderer(&[
            ("Latin Modern Math", SANS),
            (PRIVATE, SANS),
            (PRIVATE, SANS_BOLD),
        ])
    }

    fn text(text: &str) -> LayoutKind {
        LayoutKind::Text(text.into())
    }

    /// 글꼴 목록을 직접 적은 낱 글리프 상자.
    fn boxed(text: &str, font_family: &'static str) -> LayoutKind {
        LayoutKind::FontGlyph {
            text: text.into(),
            font_family,
            outline: None,
            paint: None,
        }
    }

    fn run(glyphs: &str) -> LayoutKind {
        run_in("HyhwpEQ", glyphs)
    }

    fn run_in(font_family: &'static str, glyphs: &str) -> LayoutKind {
        LayoutKind::HancomGlyphs(GlyphRun {
            font_family,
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

    /// 요청한 이름의 글꼴은 Fontconfig 설정과 무관하게 `/usr/share/fonts`에서도 찾는다. 검사 문자는 알려진 그
    /// 글꼴들에 없는 것으로 골랐다. 그래도 가진 글꼴이 있으면 결과가 달라지므로 건너뛰지 않고 이유와 함께 실패한다.
    fn assert_not_installed<T: AsRef<str>>(families: &[T], ch: char) {
        let mut installed = usvg::fontdb::Database::new();
        for directory in rhwp::renderer::font_paths::system_font_dirs() {
            installed.load_fonts_dir(directory);
        }
        for info in installed.faces() {
            let Some((name, _)) = info.families.iter().find(|(name, _)| {
                families
                    .iter()
                    .any(|family| family.as_ref().eq_ignore_ascii_case(name))
            }) else {
                continue;
            };
            let covered = installed.with_face_data(info.id, |bytes, index| {
                FontMgr::default()
                    .new_from_data(Data::new_copy(bytes), index)
                    .is_some_and(|face| has(&face, ch))
            });
            assert_ne!(
                covered,
                Some(true),
                "이 검사는 표준 글꼴 폴더의 {name}에 {ch:?}가 없는 환경을 전제로 한다"
            );
        }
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
        scaled_reference(font, ch, 1.0)
    }

    fn scaled_reference(font: &Font, ch: char, scale_x: f32) -> image::RgbaImage {
        assert!(has(&font.typeface(), ch), "검사 글꼴에 {ch}가 없다");
        let mut surface = surfaces::raster_n32_premul((80, 80)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(Color::BLACK);
        if scale_x == 1.0 {
            canvas.draw_str(ch.to_string(), (24.25, 50.0), font, &paint);
        } else {
            canvas.translate((24.25, 50.0));
            canvas.scale((scale_x, 1.0));
            canvas.draw_str(ch.to_string(), (0.0, 0.0), font, &paint);
        }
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
                    // 수식 글꼴 목록에는 이 문자를 가진 글꼴(STIX Two 등)이 설치돼 있을 수 있다.
                    let actual = paint(&renderer, boxed(&variable.to_string(), PRIVATE), profile);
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
        // 설치한 Noto Sans Math는 수식 글꼴 목록에 없다. 문자를 가진 글꼴을 플랫폼에 물어야만 찾는다.
        // 아랍 수학 문자는 목록의 글꼴에 없고 Noto Sans Math에는 있다.
        const MISSING: char = '\u{1ee00}';
        let math = wuff::decompress_woff2(MATH).unwrap();
        with_installed(Some(&math), || {
            assert_not_installed(&svg_families(), MISSING);
            assert_not_installed(&["HyhwpEQ"], MISSING);
            let renderer = sans_renderer();
            let math = face(&math);
            assert!(!has(&face(SANS), MISSING) && !has(&face(SANS), '𝜋'));
            for (kind, ch) in [
                (text(&MISSING.to_string()), MISSING),
                (run(&MISSING.to_string()), MISSING),
                (boxed("𝜋", PRIVATE), '𝜋'),
            ] {
                for profile in [RenderProfile::Screen, RenderProfile::Print] {
                    assert!(
                        paint(&renderer, kind.clone(), profile)
                            == reference(&positioned(&math, false), ch),
                        "{kind:?} ({profile:?})"
                    );
                }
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
            assert_not_installed(&["HyhwpEQ"], '\u{e046}');
            let missing = sans_renderer();
            let supplied = renderer(&[("HyhwpEQ", SOURCE), ("Latin Modern Math", SANS)]);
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
    fn legacy_minus_is_the_minus_sign_only_without_the_source_face() {
        // 구형 분수 괄호 안의 줄이 쓰는 목록.
        const LIST: &str = "RHWP Hancom Legacy Equation, RHWP Legacy Equation, HyhwpEQ, serif";
        with_installed(None, || {
            assert_not_installed(&[LEGACY, "RHWP Legacy Equation", "HyhwpEQ"], '-');
            let missing = sans_renderer();
            let supplied = renderer(&[(LEGACY, ASCII), ("Latin Modern Math", SANS)]);
            // 목록의 다음 글꼴이 '-'를 가지면 낱 글리프 상자는 그 글꼴로 그린다.
            let next = renderer(&[("HyhwpEQ", ASCII), ("Latin Modern Math", SANS)]);
            let minus = reference(&positioned(&face(SANS), false), '−');
            let source = reference(&positioned(&face(ASCII), false), '-');
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                let paint = |renderer, kind| paint(renderer, kind, profile);
                assert!(paint(&missing, run_in(LEGACY, "-")) == minus, "{profile:?}");
                // 원 글꼴이 없는 낱글자 상자는 한컴 Type3의 잉크 사각형을 보존한다.
                use rhwp::renderer::equation::GlyphOutlineCommand::{Close, Line, Move};
                let (l, r) = (0.149 * SIZE, 0.861 * SIZE);
                let (t, b) = (40.0 - 0.377 * SIZE, 40.0 - 0.329 * SIZE);
                let ink = LayoutKind::FontGlyph {
                    text: "-".into(),
                    font_family: LIST,
                    outline: Some(vec![
                        Move((l, t)),
                        Line((r, t)),
                        Line((r, b)),
                        Line((l, b)),
                        Close,
                    ]),
                    paint: None,
                };
                let expected = paint(&missing, ink);
                assert!(expected.pixels().any(|p| p[3] > 0));
                assert_eq!(paint(&missing, boxed("-", LIST)), expected, "{profile:?}");
                assert!(
                    paint(&supplied, run_in(LEGACY, "-")) == source,
                    "{profile:?}"
                );
                assert!(paint(&supplied, boxed("-", LIST)) == source, "{profile:?}");
                assert!(paint(&next, boxed("-", LIST)) == source, "{profile:?}");
            }
        });
    }

    #[test]
    fn minus_is_a_hyphen_when_no_font_has_the_minus_sign() {
        with_installed(None, || {
            let ascii = face(ASCII);
            assert!(!has(&ascii, '−'));
            // 수식 글꼴 목록에는 빼기 기호를 가진 글꼴(Times New Roman 등)이 설치돼 있을 수 있다.
            let renderer = renderer(&[(PRIVATE, ASCII)]);
            let actual = paint(&renderer, boxed("−", PRIVATE), RenderProfile::Print);
            assert!(actual == reference(&positioned(&ascii, false), '-'));
        });
    }

    /// 검색·복사하는 글자는 두 PDF 경로에서 모두 그린 문자다. 직접 PDF가 '-'로 바꿔 적었을 때는 분수나 첨자가
    /// 뒤따르는 빼기 기호를 PDFium이 줄 끝 하이픈으로 보고 지웠다.
    #[cfg(feature = "pdf-import")]
    #[test]
    fn pdf_minus_is_extracted_as_the_drawn_minus_sign() {
        use rhwp::renderer::pdf::PdfExportOptions;
        let math = wuff::decompress_woff2(MATH).unwrap();
        with_installed(Some(&math), || {
            assert_not_installed(&["HyhwpEQ"], '\u{e046}');
            assert_not_installed(&[LEGACY], '-');
            // 자식 프로세스의 HOME은 글꼴을 설치한 임시 폴더다.
            let fonts = std::path::PathBuf::from(std::env::var_os("HOME").unwrap()).join("fonts");
            let options = PdfExportOptions {
                font_paths: vec![fonts],
                ..Default::default()
            };
            for (place, script, expected) in [
                ("한 기준선", "x-1", 1),
                ("분수 바로 앞", "-{2 sqrt {5}} over {5}", 1),
                ("윗첨자 안", "x^{-1}", 1),
                (
                    "윗첨자가 붙은 항 앞과 윗첨자 끝의 분수 앞",
                    "3-x^{2-{1} over {2}}",
                    2,
                ),
            ] {
                for legacy in [false, true] {
                    let core = super::equation_document(script, legacy);
                    for (path, pdf) in [
                        ("직접", core.render_page_pdf_direct_native(0)),
                        (
                            "SVG 경유",
                            core.render_pages_pdf_native_with_options(&[0], &options),
                        ),
                    ] {
                        let text = pdf_oxide::PdfDocument::from_bytes_with_limits(
                            pdf.unwrap(),
                            Default::default(),
                        )
                        .unwrap()
                        .extract_text(0)
                        .unwrap();
                        let count = |ch| text.matches(ch).count();
                        assert_eq!(
                            (count('−'), count('-'), count('\u{fffe}')),
                            (expected, 0, 0),
                            "{place}, 구형 {legacy}, {path} PDF: {text:?}"
                        );
                    }
                }
            }
        });
    }

    #[test]
    fn native_equations_follow_the_svg_font_order_and_its_serif() {
        const CODE: &[u8] =
            include_bytes!("../fixtures/fonts/source-code-pro/SourceCodePro-Regular.otf");
        // 두 fixture에 모양이 다르게 있고 목록의 글꼴에는 없는 문자. 설치된 Times 등이 끼어들지 않는다.
        const PROBE: char = '🤖';
        with_installed(None, || {
            let mut families = svg_families();
            assert_not_installed(&families, PROBE);
            let probe = || text(&PROBE.to_string());
            let first = renderer(&[(&families[0], SANS)]);
            assert_eq!(families.pop().as_deref(), Some("serif"));
            // generic serif는 실제 명조 이름으로 찾는다. 설치된 산세리프를 앞세우지 않는다.
            families.extend(["Liberation Serif", "DejaVu Sans"].map(str::to_owned));
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                let expected = paint(&first, probe(), profile);
                assert!(expected == reference(&positioned(&face(SANS), false), PROBE));
                let wrong: Vec<_> = families
                    .windows(2)
                    .filter(|pair| {
                        let renderer = renderer(&[(&pair[0], SANS), (&pair[1], CODE)]);
                        paint(&renderer, probe(), profile) != expected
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
    fn public_italic_greek_uses_default_sampling_only_in_ordinary_equation_text() {
        with_installed(None, || {
            const FAMILY: &str = "Latin Modern Math";
            let math = wuff::decompress_woff2(MATH).unwrap();
            let renderer = renderer(&[(FAMILY, &math)]);
            let face = face(&math);
            let mut standard = Font::new(face.clone(), SIZE as f32);
            standard.set_edging(font::Edging::AntiAlias);
            let fractional = positioned(&face, false);
            let render = |kind| paint(&renderer, kind, RenderProfile::Print);
            // 같은 글꼴과 1/4화소 원점에서 기본 표본화와 소수점 표본화를 구별한다.
            assert!(reference(&standard, '𝛽') != reference(&fractional, '𝛽'));
            for ch in ['𝛢', '𝛽', '𝜇', '𝜛'] {
                let s = ch.to_string();
                assert!(render(text(&s)) == reference(&standard, ch), "{ch}");
                assert!(
                    render(boxed(&s, FAMILY)) == reference(&fractional, ch),
                    "{ch}"
                );
            }
            // 그리스 범위 안의 ∇·∂와 범위 밖의 굵은 이탤릭 대문자·라틴 변수.
            for ch in ['𝛻', '𝜕', '𝜜', '𝑥'] {
                assert!(
                    render(text(&ch.to_string())) == reference(&fractional, ch),
                    "{ch}"
                );
            }
        });
    }

    #[test]
    fn ordinary_asterisk_preserves_text_sampling_without_changing_math_operator() {
        with_installed(None, || {
            const FAMILY: &str = "Latin Modern Math";
            let math = wuff::decompress_woff2(MATH).unwrap();
            let renderer = renderer(&[(FAMILY, &math)]);
            let face = face(&math);
            assert!(has(&face, '*') && has(&face, '∗'));
            let mut standard = Font::new(face.clone(), SIZE as f32);
            standard.set_edging(font::Edging::AntiAlias);
            let fractional = positioned(&face, false);
            let star = reference(&standard, '*');
            let precise = reference(&fractional, '*');
            assert!(star != precise);
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                let render = |kind| paint(&renderer, kind, profile);
                assert!(render(text("*")) == star);
                assert!(render(boxed("*", FAMILY)) == precise);
                assert!(render(text("∗")) == reference(&fractional, '∗'));
            }
        });
    }

    #[test]
    fn math_prime_keeps_fractional_sampling_in_the_batang_fallback() {
        with_installed(None, || {
            const FAMILY: &str = "Haansoft Batang, 한컴바탕, Batang, 바탕, serif";
            let math = wuff::decompress_woff2(MATH).unwrap();
            let renderer = renderer(&[("Haansoft Batang", &math)]);
            let face = face(&math);
            assert!(has(&face, '′'));
            let mut standard = Font::new(face.clone(), SIZE as f32);
            standard.set_edging(font::Edging::AntiAlias);
            let expected = reference(&positioned(&face, false), '′');
            assert!(reference(&standard, '′') != expected);
            for profile in [RenderProfile::Screen, RenderProfile::Print] {
                assert!(paint(&renderer, boxed("′", FAMILY), profile) == expected);
            }
        });
    }

    #[test]
    fn only_thin_missing_legacy_parentheses_use_text_sampling() {
        use rhwp::renderer::equation::layout::FontGlyphPaint;
        with_installed(None, || {
            let missing = renderer(&[("Liberation Serif", SANS)]);
            let supplied = renderer(&[(LEGACY, SANS)]);
            let face = face(SANS);
            let mut standard = Font::new(face.clone(), SIZE as f32);
            standard.set_edging(font::Edging::AntiAlias);
            let fractional = positioned(&face, false);
            for ch in ['(', ')'] {
                assert_not_installed(&[LEGACY], ch);
                // 같은 크기에서 장평만 달리해 한 화소보다 얇고 두꺼운 획을 각각 만든다.
                for (scale_x, thin) in [(0.30, true), (0.49, false)] {
                    let kind = || LayoutKind::FontGlyph {
                        text: ch.to_string(),
                        font_family: LEGACY,
                        outline: None,
                        paint: Some(FontGlyphPaint {
                            scale_x,
                            stroke_width: 0.0,
                        }),
                    };
                    let precise = scaled_reference(&fractional, ch, scale_x as f32);
                    let hinted = scaled_reference(&standard, ch, scale_x as f32);
                    assert!(precise != hinted, "{ch}, {scale_x}");
                    let expected = if thin { &hinted } else { &precise };
                    for profile in [RenderProfile::Print, RenderProfile::Screen] {
                        assert!(
                            &paint(&missing, kind(), profile) == expected,
                            "{ch}, {scale_x}"
                        );
                        assert!(
                            paint(&supplied, kind(), profile) == precise,
                            "{ch}, {scale_x}"
                        );
                    }
                }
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
