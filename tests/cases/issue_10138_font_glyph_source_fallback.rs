//! 검사 유형: 관계형(낱 글리프 상자의 원 수식 face 사설 영역 글자와 의미 문자 대체, 원 face가 글리프를 가질 때의 불변).
//! 주석 갱신: 2026-12-10T00:48:33+09:00, 새 파일.
//! 입력은 한컴 저장본 mydocs/pr/assets/legacy_literal_operator_plane_20261025/inputs/equation-cc9-modern-percent.hwpx다.
//! 현대 수식의 %를 producer가 원 face(HYhwpEQ)의 U+E042 한 글자로 된 낱 글리프 상자로 만든다.
//! 독립 Print pdf/legacy-literal-operator-plane/equation-cc9-modern-percent-2020.pdf는 %를 그린다.
//! 이 검사는 실제 producer의 상자를 공개 fixture 글꼴로 그려 글자·글꼴·원점의 관계만 대조한다.
//! 대체하지 않아야 할 경계(첫 family가 원 face가 아님, 두 글자, 의미 대응 없는 화살표 조각)는 같은 상자의
//! 조건을 하나씩 바꾼 합성 상자로 검사한다.
//! 한컴 Print와의 시각 대조는 mydocs/pr/assets/issue_10138_font_glyph_source_fallback/의 Native·fresh WASM TSV에 있다.
//! 원 face는 독점 글꼴이라 싣지 않는다. 공개 fixture의 cmap으로 공급 조건을 만든다:
//!   LastResortHE(U+E042·U+E059 포함) = 원 face가 글리프를 가짐, 또는 같은 코드를 다른 뜻으로 쓰는 다른 face.
//!   RHWPExactKerningSmoke(U+E042·U+E059·% 없음) = 원 face가 있지만 그 글리프가 없음.
//!   RHWPEquationCJKRegular(% 포함, U+E042 없음) = 공개 수식 글꼴.
//! Native 검사는 HyhwpEQ가 시스템에 설치되지 않은 환경을 전제로 하고, 설치돼 있으면 그 사실로 실패한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const INPUT: &str =
    "mydocs/pr/assets/legacy_literal_operator_plane_20261025/inputs/equation-cc9-modern-percent.hwpx";
const SOURCE_PERCENT: char = '\u{e042}';
const LAST_RESORT: &[u8] = include_bytes!("../fixtures/fonts/last-resort/LastResortHE-Regular.ttf");

fn core() -> DocumentCore {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(INPUT);
    DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap()
}

/// 실제 producer가 만든 `%`의 낱 글리프 상자.
fn producer_percent_box(core: &DocumentCore) -> LayoutBox {
    fn find(layout: &LayoutBox) -> Option<LayoutBox> {
        match &layout.kind {
            LayoutKind::FontGlyph { text, .. } if text.contains(SOURCE_PERCENT) => {
                Some(layout.clone())
            }
            LayoutKind::Row(children) => children.iter().find_map(find),
            LayoutKind::FontStyle { body, .. } | LayoutKind::Color { body, .. } => find(body),
            _ => None,
        }
    }
    fn collect(node: &RenderNode, out: &mut Vec<LayoutBox>) {
        if let RenderNodeType::Equation(equation) = &node.node_type {
            out.extend(find(&equation.layout_box));
        }
        for child in &node.children {
            collect(child, out);
        }
    }
    let tree = core.build_page_render_tree(0).unwrap();
    let mut boxes = Vec::new();
    collect(&tree.root, &mut boxes);
    assert_eq!(boxes.len(), 1, "현대 수식의 % 상자 하나, 누락·중복 없음");
    let percent = boxes.remove(0);
    let LayoutKind::FontGlyph {
        text,
        font_family,
        outline,
        ..
    } = &percent.kind
    else {
        unreachable!()
    };
    assert_eq!(text, &SOURCE_PERCENT.to_string(), "원 face 코드 한 글자");
    assert!(font_family.starts_with("HYhwpEQ,"), "{font_family}");
    assert!(
        outline.is_none(),
        "글꼴로 그리는 상자여야 대체 분기를 지난다"
    );
    percent
}

#[test]
fn print_svg_percent_falls_back_only_without_source_coverage() {
    let mut core = core();
    let render = |core: &DocumentCore, profile| {
        core.render_page_svg_layer_with_profile_native(0, profile)
            .unwrap()
    };
    let screen = render(&core, RenderProfile::Screen);
    let missing = render(&core, RenderProfile::Print);
    // 공개 fixture의 실제 cmap으로 원 face 공급 분기를 만든다.
    assert!(core
        .register_text_font_glyph_coverage_native("HYhwpEQ", LAST_RESORT, 0)
        .unwrap());
    let supplied = render(&core, RenderProfile::Print);
    assert_eq!(
        render(&core, RenderProfile::Screen),
        screen,
        "화면 프로필은 커버리지와 무관"
    );

    #[derive(Debug, PartialEq)]
    struct Glyph {
        text: String,
        family: String,
        italic: bool,
        geometry: [Option<String>; 4],
    }
    let percent_glyphs = |svg: &str| {
        let document = roxmltree::Document::parse(svg).unwrap();
        document
            .descendants()
            .filter(|element| element.has_tag_name("text"))
            .filter(|element| matches!(element.text(), Some("%") | Some("\u{e042}")))
            .map(|element| Glyph {
                text: element.text().unwrap().to_owned(),
                family: element
                    .attribute("font-family")
                    .unwrap_or_default()
                    .to_owned(),
                italic: element.attribute("font-style") == Some("italic"),
                geometry: ["x", "y", "font-size", "transform"]
                    .map(|name| element.attribute(name).map(str::to_owned)),
            })
            .collect::<Vec<_>>()
    };
    let missing_glyphs = percent_glyphs(&missing);
    let supplied_glyphs = percent_glyphs(&supplied);
    assert_eq!(missing_glyphs.len(), 1, "{missing_glyphs:?}");
    assert_eq!(supplied_glyphs.len(), 1, "{supplied_glyphs:?}");
    // 커버리지 없음: 한컴 Print와 같은 문자를 공개 수식 글꼴 사슬로 그린다.
    assert_eq!(missing_glyphs[0].text, "%");
    assert!(
        missing_glyphs[0].family.starts_with("'Latin Modern Math',"),
        "{:?}",
        missing_glyphs[0]
    );
    assert!(!missing_glyphs[0].italic);
    // 커버리지 있음: 원 face 코드와 producer의 글꼴 목록을 그대로 쓴다.
    assert_eq!(supplied_glyphs[0].text, "\u{e042}");
    assert!(
        supplied_glyphs[0].family.starts_with("HYhwpEQ,"),
        "{:?}",
        supplied_glyphs[0]
    );
    // 어느 face로 그리든 원점·기준선·크기는 producer 값 그대로다.
    assert_eq!(missing_glyphs[0].geometry, supplied_glyphs[0].geometry);
    // 커버리지가 없는 인쇄 SVG에는 원 face 코드가 남지 않는다(글리프 런 포함).
    assert!(
        !missing
            .chars()
            .any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)),
        "원 face 코드가 남음"
    );
}

#[cfg(feature = "native-skia")]
mod native {
    use super::*;
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::equation::layout::FontGlyphPaint;
    use rhwp::renderer::layer_renderer::LayerRasterRenderer;
    use rhwp::renderer::render_tree::{BoundingBox, EquationNode};
    use rhwp::renderer::skia::SkiaLayerRenderer;
    use skia_safe::{
        font, surfaces, AlphaType, Color, ColorType, Data, Font, FontMgr, FontStyle, ImageInfo,
        Paint, Typeface,
    };

    const SOURCE_WITHOUT_GLYPH: &[u8] =
        include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    const PUBLIC_EQUATION: &[u8] = include_bytes!("../fixtures/fonts/RHWPEquationCJKRegular.ttf");
    /// 검사용 family. 원 수식 face가 아닌 이름으로 LastResortHE를 가리킨다.
    const OTHER_FAMILY: &str = "RHWP Box Fallback";

    struct Faces {
        last_resort: Typeface,
        without_glyph: Typeface,
        public: Typeface,
    }

    fn faces() -> Faces {
        let manager = FontMgr::default();
        // 원 face를 fixture에 연결해도 시스템에 설치된 HyhwpEQ는 원 face 후보에 함께 들어간다.
        // 그 환경에서는 원 face가 글리프를 가져 대체 분기를 지나지 않으므로 조건을 먼저 확인한다.
        let installed = manager
            .match_family_style("HyhwpEQ", FontStyle::normal())
            .is_some_and(|face| face.family_name().eq_ignore_ascii_case("HyhwpEQ"));
        assert!(
            !installed,
            "이 검사는 HyhwpEQ가 시스템에 설치되지 않은 환경을 전제로 한다"
        );
        let face = |bytes: &[u8]| {
            manager
                .new_from_data(Data::new_copy(bytes), Some(0))
                .unwrap()
        };
        let faces = Faces {
            last_resort: face(LAST_RESORT),
            without_glyph: face(SOURCE_WITHOUT_GLYPH),
            public: face(PUBLIC_EQUATION),
        };
        for code in [SOURCE_PERCENT, '\u{e059}'] {
            assert_ne!(faces.last_resort.unichar_to_glyph(code as i32), 0);
            assert_eq!(faces.without_glyph.unichar_to_glyph(code as i32), 0);
            assert_eq!(faces.public.unichar_to_glyph(code as i32), 0);
        }
        assert_ne!(faces.public.unichar_to_glyph('%' as i32), 0);
        faces
    }

    /// `source`가 원 face(HYhwpEQ) 자리에 들어간다. `other_in_producer_list`면 producer 글꼴 목록의
    /// 뒤 family(STIX Two Math)도 LastResortHE를 가리켜, 같은 코드를 다른 뜻으로 쓰는 face가 목록에 있게 된다.
    fn renderer(
        faces: &Faces,
        source: &Typeface,
        other_in_producer_list: bool,
    ) -> SkiaLayerRenderer {
        let mut renderer = SkiaLayerRenderer::new()
            .try_with_font_data(&[
                LAST_RESORT.to_vec(),
                SOURCE_WITHOUT_GLYPH.to_vec(),
                PUBLIC_EQUATION.to_vec(),
            ])
            .unwrap()
            .with_font_family_alias("HYhwpEQ", &source.family_name())
            .unwrap()
            .with_font_family_alias("Latin Modern Math", &faces.public.family_name())
            .unwrap()
            .with_font_family_alias(OTHER_FAMILY, &faces.last_resort.family_name())
            .unwrap();
        if other_in_producer_list {
            renderer = renderer
                .with_font_family_alias("STIX Two Math", &faces.last_resort.family_name())
                .unwrap();
        }
        renderer
    }

    /// 수식 상자를 (13, 6) 틀 안의 (11, 4)에 놓고 그린다. 반환값은 글자 원점(x, 기준선)과 화소.
    fn paint(
        renderer: &SkiaLayerRenderer,
        mut layout: LayoutBox,
        profile: RenderProfile,
    ) -> ((f32, f32), image::RgbaImage) {
        layout.x = 11.0;
        layout.y = 4.0;
        let origin = (
            (13.0 + layout.x) as f32,
            (6.0 + layout.y + layout.baseline) as f32,
        );
        let fs = layout.font_size;
        let equation = EquationNode {
            svg_content: "".into(),
            layout_box: std::sync::Arc::new(layout),
            color_str: "#000000".into(),
            color: 0,
            font_size: fs,
            script: String::new(),
            section_index: None,
            para_index: None,
            control_index: None,
            cell_index: None,
            cell_para_index: None,
            note_ref: None,
        };
        let tree = PageLayerTree::with_profile(
            240.0,
            100.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 240.0, 100.0),
                None,
                vec![PaintOp::equation(
                    BoundingBox::new(13.0, 6.0, 210.0, 80.0),
                    equation,
                )],
            ),
            profile,
        );
        let image = image::load_from_memory(&renderer.render_png(&tree).unwrap())
            .unwrap()
            .to_rgba8();
        (origin, image)
    }

    /// 글리프 런의 대체(#8337)가 쓰는 글꼴 설정.
    fn positioned(face: &Typeface, fs: f64) -> Font {
        let mut font = Font::new(face.clone(), fs as f32);
        font.set_size(fs as f32);
        font.set_edging(font::Edging::AntiAlias);
        font.set_hinting(skia_safe::FontHinting::None);
        font.set_subpixel(true);
        font.set_skew_x(0.0);
        font
    }

    /// 낱 글리프 상자의 기존 경로가 쓰는 글꼴 설정.
    fn plain(face: &Typeface, fs: f64) -> Font {
        let mut font = Font::new(face.clone(), fs as f32);
        font.set_size(fs as f32);
        font.set_edging(font::Edging::AntiAlias);
        font
    }

    fn reference(font: &Font, text: &str, origin: (f32, f32), scale_x: f32) -> image::RgbaImage {
        let mut surface = surfaces::raster_n32_premul((240, 100)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(Color::BLACK);
        canvas.save();
        canvas.translate(origin);
        canvas.scale((scale_x, 1.0));
        canvas.draw_str(text, (0.0, 0.0), font, &paint);
        canvas.restore();
        let image = surface.image_snapshot();
        let info = ImageInfo::new((240, 100), ColorType::RGBA8888, AlphaType::Unpremul, None);
        let mut pixels = vec![0u8; 240 * 100 * 4];
        assert!(image.read_pixels(
            &info,
            &mut pixels,
            240 * 4,
            (0, 0),
            skia_safe::image::CachingHint::Disallow
        ));
        image::RgbaImage::from_raw(240, 100, pixels).unwrap()
    }

    #[test]
    fn percent_falls_back_like_a_glyph_run_only_without_the_source_glyph() {
        let faces = faces();
        let percent = producer_percent_box(&core());
        let fs = percent.font_size;
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let missing = renderer(&faces, &faces.without_glyph, true);
            let (origin, fallback) = paint(&missing, percent.clone(), profile);
            assert!(fallback.pixels().any(|pixel| pixel[3] > 0), "{profile:?}");
            // 원 face가 글리프를 갖지 않으면 글리프 런처럼 의미 문자 %를 공개 수식 글꼴로 그린다.
            // 수정 전에는 producer 글꼴 목록에서 같은 코드를 가진 다른 face(STIX Two Math 자리)를 골랐다.
            assert!(
                fallback == reference(&positioned(&faces.public, fs), "%", origin, 1.0),
                "원 face에 없는 %가 의미 문자·원점으로 대체되지 않음 ({profile:?})"
            );
            assert!(
                fallback != reference(&plain(&faces.last_resort, fs), "\u{e042}", origin, 1.0),
                "같은 코드를 다른 뜻으로 쓰는 face의 글리프를 그림 ({profile:?})"
            );
            // 원 face가 글리프를 가지면 원 코드를 기존 경로 그대로 그린다.
            let supplied = renderer(&faces, &faces.last_resort, true);
            let (origin, original) = paint(&supplied, percent.clone(), profile);
            assert!(
                original == reference(&plain(&faces.last_resort, fs), "\u{e042}", origin, 1.0),
                "원 face가 가진 글리프는 바뀌지 않아야 함 ({profile:?})"
            );
        }
    }

    #[test]
    fn boxes_outside_the_source_fallback_keep_the_face_of_their_font_list() {
        // 원 face(HYhwpEQ 자리)는 세 사례 모두 그 글자를 갖지 않는다. 대체 조건 중 하나라도 빠지면
        // 기존 경로대로 글꼴 목록에서 그 글자를 가진 face(OTHER_FAMILY = LastResortHE)를 써야 한다.
        // 합성 상자다. producer의 상자 모양(글자·글꼴 목록·가로 배율)을 조건 하나씩만 바꿔 만든다.
        let faces = faces();
        let percent = producer_percent_box(&core());
        let fs = percent.font_size;
        let with = |text: &str, font_family: &'static str, scale_x: Option<f64>| {
            let mut layout = percent.clone();
            layout.kind = LayoutKind::FontGlyph {
                text: text.to_owned(),
                font_family,
                outline: None,
                paint: scale_x.map(|scale_x| FontGlyphPaint {
                    stroke_width: 0.0,
                    scale_x,
                }),
            };
            layout
        };
        let cases = [
            // 첫 family가 원 수식 face가 아니다.
            (
                "첫 family",
                with("\u{e042}", "RHWP Box Fallback, HYhwpEQ", None),
                "\u{e042}",
                1.0,
            ),
            // 한 상자에 글자가 둘이다.
            (
                "두 글자",
                with("\u{e042}\u{e042}", "HYhwpEQ, RHWP Box Fallback", None),
                "\u{e042}\u{e042}",
                1.0,
            ),
            // 관계 화살표 몸통 조각: 의미 대응이 없고 가로로 늘인다.
            (
                "화살표 조각",
                with("\u{e059}", "HyhwpEQ, RHWP Box Fallback", Some(1.5)),
                "\u{e059}",
                1.5,
            ),
        ];
        let renderer = renderer(&faces, &faces.without_glyph, false);
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            for (name, layout, text, scale_x) in &cases {
                let (origin, actual) = paint(&renderer, layout.clone(), profile);
                assert!(
                    actual
                        == reference(
                            &plain(&faces.last_resort, fs),
                            text,
                            origin,
                            *scale_x as f32
                        ),
                    "{name}: 대체 대상이 아닌 상자의 글꼴 선택이 바뀜 ({profile:?})"
                );
            }
        }
    }
}
