//! 검사 유형: 관계형(낱 글리프 상자의 원 수식 face 사설 영역 글자와 그 대체, 원 face가 글리프를 가질 때의 불변).
//! 주석 갱신 2026-12-13T19:34:14+09:00. Linux에서 글리프 보유 조건을 재현할 때 Last Resort 18.000 일반판을 쓴다.
//! 직전 변경 2026-12-13T00:43:09+09:00, cb537c9447dd454e8cff4f65acd6bed17be57ecb.
//! 2026-12-13 메인테이너 측정(96dpi, 2px 내용 실루엣 raw). Native / fresh WASM 순서다.
//!   ① 공급·미공급 모두 전 1쪽 100.00% / 100.00%.
//!   ② 미공급 59쪽 99.30% / 99.52%, 전 66쪽 최저 93.19% / 92.22%.
//!   ② 공급 59쪽 99.83% / 99.83%, 전 66쪽 최저 98.53% / 98.53%.
//!   전쪽 측정 근거는 mydocs/pr/assets/pr10260/target.tsv에 있다. 아래는 기여자의 별도 측정이다.
//! 기여자 기록은 2026-12-13T00:39:09+09:00, 측정 수치 추가·기준 PDF 표현 정정(관계 화살표 사례는 2026-12-12 추가).
//! 2026-12-13 측정 raw(2px 이웃 내용 실루엣, 96dpi), 원 수식 글꼴 없음 기준:
//!   ① 1쪽 Native 100.00% / fresh WASM 100.00%(전 1쪽).
//!   ② 59쪽 Native 99.50% / fresh WASM 99.37%, 전 66쪽 최저 95.04% / 96.13%(26·56·62쪽, 59쪽과 무관하며 devel과 PNG 동일).
//!   원 수식 글꼴 공급: ① 100.00% / 100.00%, ② 59쪽 99.83% / 99.83%, 전쪽 최저 97.76% / 97.65%(56쪽).
//! 입력 ①은 한컴 저장본 mydocs/pr/assets/legacy_literal_operator_plane_20261025/inputs/equation-cc9-modern-percent.hwpx다.
//! 현대 수식의 %를 producer가 원 face(HYhwpEQ)의 U+E042 한 글자로 된 낱 글리프 상자로 만든다.
//! 독립 Print pdf/legacy-literal-operator-plane/equation-cc9-modern-percent-2020.pdf는 %를 그린다.
//! 입력 ②는 한컴 저장본 mydocs/pr/assets/issue7445/remaining-regressions-20261019/catalog-full-scope/
//! equation-command-catalog-generated-saved-2024.hwp다. 59쪽의 REL·BUILDREL 오른쪽 화살표를 producer가 원 face의
//! 몸통(U+E059, 가로 배율)과 오른쪽 머리(U+E05A) 조각으로 만든다. 같은 폴더의 한컴 Print는 화살표를 그린다.
//! 이 검사는 실제 producer의 상자를 공개 fixture 글꼴로 그려 글자·글꼴·원점·잉크 범위의 관계만 대조한다.
//! 화살표 조각의 기대 잉크 범위는 HYhwpEQ의 글리프 bbox(UPM 1024) 메트릭이며 윤곽은 쓰지 않는다.
//! 대체하지 않아야 할 경계(첫 family가 원 face가 아님, 두 글자, HancomEQN의 화살표 조각,
//! 의미 문자도 윤곽도 없는 PUA)는 같은 상자의 조건을 하나씩 바꾼 합성 상자로 검사한다.
//! 한컴 Print와의 시각 대조는 mydocs/pr/assets/issue_10138_font_glyph_source_fallback/(%)와
//! mydocs/pr/assets/issue_10138_relation_arrow_fallback/(화살표)의 Native·fresh WASM TSV에 있다.
//! 원 face는 독점 글꼴이라 싣지 않는다. 공개 fixture의 cmap으로 공급 조건을 만든다:
//!   Last Resort(U+E042·E058·E059·E05A·F8FF 포함) = 원 face가 글리프를 가짐, 또는 같은 코드를 다른 뜻으로 쓰는 다른 face.
//!   RHWPExactKerningSmoke(위 코드와 % 없음) = 원 face가 있지만 그 글리프가 없음.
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
const CATALOG: &str = "mydocs/pr/assets/issue7445/remaining-regressions-20261019/catalog-full-scope/equation-command-catalog-generated-saved-2024.hwp";
/// 59쪽(0부터 58).
const ARROW_PAGE: u32 = 58;
/// HYhwpEQ 화살표 조각의 글리프 bbox(UPM 1024, x0·y0·x1·y1, 글꼴 좌표는 위가 +). 전진은 모두 512다.
const ARROW_INK: [(char, [f64; 4]); 3] = [
    ('\u{e058}', [98.0, 75.4, 512.0, 441.6]),
    ('\u{e059}', [0.0, 239.0, 511.0, 279.0]),
    ('\u{e05a}', [0.0, 75.2, 414.0, 441.2]),
];

fn arrow_ink(glyph: char) -> [f64; 4] {
    ARROW_INK
        .iter()
        .find(|(code, _)| *code == glyph)
        .map(|(_, ink)| *ink)
        .unwrap()
}
const LAST_RESORT: &[u8] = include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");

fn core() -> DocumentCore {
    open(INPUT)
}

fn open(relative: &str) -> DocumentCore {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap()
}

/// 59쪽 첫 수식(REL)의 화살표 상자. 원 face 조각들의 행이다.
fn producer_arrow_box(core: &DocumentCore) -> LayoutBox {
    fn find(layout: &LayoutBox) -> Option<LayoutBox> {
        match &layout.kind {
            LayoutKind::Rel { arrow, .. } => Some((**arrow).clone()),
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
    let tree = core.build_page_render_tree(ARROW_PAGE).unwrap();
    let mut arrows = Vec::new();
    collect(&tree.root, &mut arrows);
    assert_eq!(arrows.len(), 2, "59쪽의 REL·BUILDREL 화살표 둘");
    let arrow = arrows.remove(0);
    let LayoutKind::Row(pieces) = &arrow.kind else {
        panic!("원 face 조각 행이어야 한다: {:?}", arrow.kind)
    };
    let glyphs: String = pieces
        .iter()
        .map(|piece| match &piece.kind {
            LayoutKind::FontGlyph {
                text,
                font_family,
                outline,
                ..
            } => {
                assert!(font_family.eq_ignore_ascii_case("HyhwpEQ"), "{font_family}");
                assert!(
                    outline.is_none(),
                    "글꼴로 그리는 조각이어야 대체 분기를 지난다"
                );
                text.clone()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        glyphs, "\u{e059}\u{e05a}",
        "오른쪽 화살표: 몸통과 오른쪽 머리"
    );
    arrow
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
    let screen_supplied = render(&core, RenderProfile::Screen);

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
    // #10243: 화면·인쇄 프로필에 동일한 원 face 공급 및 대체 계약을 검사한다.
    for (missing, supplied) in [(&missing, &supplied), (&screen, &screen_supplied)] {
        let missing_glyphs = percent_glyphs(missing);
        let supplied_glyphs = percent_glyphs(supplied);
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
}

#[test]
fn print_svg_relation_arrow_pieces_use_the_source_ink_frame_only_without_source_coverage() {
    let mut core = open(CATALOG);
    let render = |core: &DocumentCore, profile| {
        core.render_page_svg_layer_with_profile_native(ARROW_PAGE, profile)
            .unwrap()
    };
    let screen = render(&core, RenderProfile::Screen);
    let missing = render(&core, RenderProfile::Print);
    assert!(core
        .register_text_font_glyph_coverage_native("HYhwpEQ", LAST_RESORT, 0)
        .unwrap());
    let supplied = render(&core, RenderProfile::Print);
    let screen_supplied = render(&core, RenderProfile::Screen);

    let number = |text: &str| text.trim().parse::<f64>().unwrap();
    // "translate(a,b) scale(s,1)" → (a, b, s). 둘 중 하나라도 없으면 화살표 조각의 출력이 아니다.
    let transform = |value: &str| {
        let inner = |name: &str| {
            let start = value.find(name)? + name.len() + 1;
            let end = start + value[start..].find(')')?;
            Some(value[start..end].split(',').map(number).collect::<Vec<_>>())
        };
        let (translate, scale) = (inner("translate")?, inner("scale")?);
        Some((translate[0], translate[1], scale[0]))
    };
    #[derive(Debug)]
    struct Piece {
        glyph: char,
        x: f64,
        baseline: f64,
        scale: f64,
        fs: f64,
    }
    // #10243: 화면·인쇄 프로필에 동일한 원 face 공급 및 대체 계약을 검사한다.
    for (missing, supplied) in [(&missing, &supplied), (&screen, &screen_supplied)] {
        // 원 face를 등록한 조건: 조각은 원 코드 그대로다. 위치·배율·크기를 기대 잉크 범위의 기준으로 쓴다.
        let document = roxmltree::Document::parse(supplied).unwrap();
        let pieces: Vec<Piece> = document
            .descendants()
            .filter(|element| element.has_tag_name("text"))
            .filter_map(|element| {
                let glyph = element.text()?.chars().next()?;
                ARROW_INK.iter().any(|(code, _)| *code == glyph).then(|| {
                    let fs = number(element.attribute("font-size").unwrap());
                    let (x, baseline, scale) = match element.attribute("transform") {
                        Some(value) => transform(value).unwrap(),
                        None => (
                            number(element.attribute("x").unwrap()),
                            number(element.attribute("y").unwrap()),
                            1.0,
                        ),
                    };
                    assert!(element
                        .attribute("font-family")
                        .unwrap()
                        .eq_ignore_ascii_case("HyhwpEQ"));
                    Piece {
                        glyph,
                        x,
                        baseline,
                        scale,
                        fs,
                    }
                })
            })
            .collect();
        assert_eq!(pieces.len(), 4, "화살표 둘의 몸통·머리: {pieces:?}");

        // 원 face가 없는 조건: 원 face 코드가 하나도 남지 않는다(글리프 런 포함).
        assert!(
            !missing
                .chars()
                .any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)),
            "원 face 코드가 남음"
        );
        // 조각마다 같은 원점·배율의 윤곽이 있고, 그 잉크 범위가 HYhwpEQ 글리프 bbox와 같다.
        let document = roxmltree::Document::parse(missing).unwrap();
        let paths: Vec<((f64, f64, f64), [f64; 4])> = document
            .descendants()
            .filter(|element| element.has_tag_name("path"))
            .filter_map(|element| {
                let (tx, ty, scale) = transform(element.attribute("transform")?)?;
                let numbers: Vec<f64> = element
                    .attribute("d")?
                    .split(|c: char| c.is_ascii_alphabetic() || c == ' ' || c == ',')
                    .filter(|part| !part.is_empty())
                    .map(number)
                    .collect();
                let (xs, ys): (Vec<f64>, Vec<f64>) = numbers
                    .chunks(2)
                    .map(|pair| (tx + pair[0] * scale, ty + pair[1]))
                    .unzip();
                let min = |values: &[f64]| values.iter().copied().fold(f64::INFINITY, f64::min);
                let max = |values: &[f64]| values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                Some(((tx, ty, scale), [min(&xs), min(&ys), max(&xs), max(&ys)]))
            })
            .collect();
        for piece in &pieces {
            let unit = piece.fs / 1024.0;
            let [x0, y0, x1, y1] = arrow_ink(piece.glyph);
            let expected = [
                piece.x + x0 * unit * piece.scale,
                piece.baseline - y1 * unit,
                piece.x + x1 * unit * piece.scale,
                piece.baseline - y0 * unit,
            ];
            let found = paths.iter().find(|((tx, _, scale), _)| {
                (tx - piece.x).abs() < 0.01 && (scale - piece.scale).abs() < 1e-6
            });
            let Some((_, bbox)) = found else {
                panic!("{piece:?}의 윤곽이 없음");
            };
            assert!(
                bbox.iter()
                    .zip(expected)
                    .all(|(actual, expected)| (actual - expected).abs() < 0.02),
                "{piece:?}: 윤곽 잉크 {bbox:?} / HYhwpEQ 잉크 {expected:?}"
            );
        }
    }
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
    /// 검사용 family. 원 수식 face가 아닌 이름으로 Last Resort를 가리킨다.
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
        for code in [
            SOURCE_PERCENT,
            '\u{e058}',
            '\u{e059}',
            '\u{e05a}',
            '\u{f8ff}',
        ] {
            assert_ne!(faces.last_resort.unichar_to_glyph(code as i32), 0);
            assert_eq!(faces.without_glyph.unichar_to_glyph(code as i32), 0);
            assert_eq!(faces.public.unichar_to_glyph(code as i32), 0);
        }
        assert_ne!(faces.public.unichar_to_glyph('%' as i32), 0);
        faces
    }

    /// `source`가 원 face(HYhwpEQ) 자리에 들어간다. `other_in_producer_list`면 producer 글꼴 목록의
    /// 뒤 family(STIX Two Math)도 Last Resort를 가리켜, 같은 코드를 다른 뜻으로 쓰는 face가 목록에 있게 된다.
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
        reference_all(font, &[(text.to_owned(), origin, scale_x)])
    }

    /// 같은 글꼴로 글자들을 한 면에 차례로 그린다(원점, 가로 배율).
    fn reference_all(font: &Font, draws: &[(String, (f32, f32), f32)]) -> image::RgbaImage {
        let mut surface = surfaces::raster_n32_premul((240, 100)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_color(Color::BLACK);
        for (text, origin, scale_x) in draws {
            canvas.save();
            canvas.translate(*origin);
            canvas.scale((*scale_x, 1.0));
            canvas.draw_str(text, (0.0, 0.0), font, &paint);
            canvas.restore();
        }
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
        // 기존 경로대로 글꼴 목록에서 그 글자를 가진 face(OTHER_FAMILY = Last Resort)를 써야 한다.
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
            // 의미 문자도 대체 윤곽도 없는 원 face 사설 영역 글자. 가로로 늘인다.
            // 첫 family가 HancomEQN이다. 화살표 조각 윤곽은 HYhwpEQ 메트릭이라 대상이 아니다.
            (
                "HancomEQN 조각",
                with("\u{e059}", "HancomEQN, RHWP Box Fallback", Some(1.5)),
                "\u{e059}",
                1.5,
            ),
            (
                "대응 없는 PUA",
                with("\u{f8ff}", "HyhwpEQ, RHWP Box Fallback", Some(1.5)),
                "\u{f8ff}",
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

    /// 화살표 상자를 paint()와 같은 자리에 `scale`배로 그린다.
    fn paint_scaled(
        renderer: &SkiaLayerRenderer,
        mut layout: LayoutBox,
        profile: RenderProfile,
        scale: f64,
    ) -> image::RgbaImage {
        use rhwp::renderer::layer_renderer::RasterRenderOptions;
        layout.x = 11.0;
        layout.y = 4.0;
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
        let options = RasterRenderOptions {
            scale,
            ..RasterRenderOptions::default()
        };
        image::load_from_memory(&renderer.render_png_with_options(&tree, options).unwrap())
            .unwrap()
            .to_rgba8()
    }

    /// 조각 행에서 각 조각의 (글자, 왼쪽 x, 기준선 y, 가로 배율). paint()와 같은 자리 기준.
    fn piece_origins(arrow: &LayoutBox) -> Vec<(char, f64, f64, f64)> {
        let LayoutKind::Row(pieces) = &arrow.kind else {
            unreachable!()
        };
        pieces
            .iter()
            .map(|piece| {
                let LayoutKind::FontGlyph { text, paint, .. } = &piece.kind else {
                    unreachable!()
                };
                (
                    text.chars().next().unwrap(),
                    13.0 + 11.0 + piece.x,
                    6.0 + 4.0 + piece.y + piece.baseline,
                    paint.map_or(1.0, |paint| paint.scale_x),
                )
            })
            .collect()
    }

    #[test]
    fn relation_arrow_pieces_fill_the_source_ink_frame_only_without_the_source_glyph() {
        const SCALE: f64 = 8.0;
        let faces = faces();
        let arrow = producer_arrow_box(&open(CATALOG));
        let fs = arrow.font_size;
        let unit = fs / 1024.0;
        let origins = piece_origins(&arrow);
        // HYhwpEQ 잉크 bbox로 정한 기대 범위(배율 전 좌표, 쪽 px).
        let frame = |glyph: char, x: f64, baseline: f64, scale_x: f64| {
            let [x0, y0, x1, y1] = arrow_ink(glyph);
            [
                x + x0 * unit * scale_x,
                baseline - y1 * unit,
                x + x1 * unit * scale_x,
                baseline - y0 * unit,
            ]
        };
        let frames: Vec<[f64; 4]> = origins
            .iter()
            .map(|&(glyph, x, baseline, scale_x)| frame(glyph, x, baseline, scale_x))
            .collect();
        let union = frames.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            },
        );
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            // 원 face 자리의 글꼴에는 조각이 없다. 조각의 글꼴 목록은 원 face 하나뿐이라 수정 전에는
            // 빈 글리프가 그려졌다(시스템에 같은 코드를 다른 뜻으로 쓰는 글꼴이 있으면 그 글리프).
            let missing = renderer(&faces, &faces.without_glyph, false);
            let image = paint_scaled(&missing, arrow.clone(), profile, SCALE);
            let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
            for (x, y, pixel) in image.enumerate_pixels() {
                if pixel[3] > 32 {
                    left = left.min(x);
                    top = top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
            assert!(left <= right, "화살표가 그려지지 않음 ({profile:?})");
            // 잉크 범위가 HYhwpEQ 조각의 잉크 상자 합과 같다(8배 화소 1.5칸 안).
            let actual = [left, top, right + 1, bottom + 1].map(|v| v as f64 / SCALE);
            assert!(
                actual
                    .iter()
                    .zip(union)
                    .all(|(actual, expected)| (actual - expected).abs() <= 1.5 / SCALE),
                "화살표 잉크 {actual:?} / HYhwpEQ 잉크 {union:?} ({profile:?})"
            );
            // 화살표가 끊기지 않는다: 몸통 시작부터 화살촉까지 열마다 몸통 띠가 몸통 두께만큼 채워진다.
            // 한컴 Print의 화살표도 몸통이 화살촉까지 이어진다. 화살촉의 공개 stem은 몸통보다 가늘어
            // (두께의 약 0.7) 몸통 두께의 연결부가 없으면 이 기준에 걸린다.
            // 화살촉은 끝에서 뾰족해지므로 머리 잉크 폭의 마지막 20%는 보지 않는다.
            let shaft = frames[0];
            let head = frames[1];
            let thickness = (shaft[3] - shaft[1]) * SCALE;
            let rows =
                ((shaft[1] * SCALE).floor() as u32 - 1)..=((shaft[3] * SCALE).ceil() as u32 + 1);
            let tip_margin = 0.2 * (head[2] - head[0]);
            let columns = ((union[0] * SCALE).ceil() as u32 + 2)
                ..(((union[2] - tip_margin) * SCALE).floor() as u32);
            // HYhwpEQ 몸통 잉크는 전진 512 중 511까지라 몸통과 머리 조각 사이에 몸통 폭의 1/512 틈이 있다.
            // 원 face로 그려도 같은 틈이므로 이음매 ±1열은 보지 않는다.
            let seam = (shaft[2] * SCALE).floor() as u32 - 1..=(head[0] * SCALE).ceil() as u32 + 1;
            let gaps: Vec<u32> = columns
                .filter(|x| !seam.contains(x))
                .filter(|&x| {
                    let coverage: f64 = rows
                        .clone()
                        .map(|y| f64::from(image.get_pixel(x, y)[3]) / 255.0)
                        .sum();
                    coverage < 0.9 * thickness
                })
                .collect();
            assert!(gaps.is_empty(), "화살표가 끊김: 열 {gaps:?} ({profile:?})");
            // 원 face가 조각을 가지면 조각을 원 코드 그대로 기존 경로로 그린다.
            let supplied = renderer(&faces, &faces.last_resort, false);
            let (_, original) = paint(&supplied, arrow.clone(), profile);
            let draws: Vec<(String, (f32, f32), f32)> = origins
                .iter()
                .map(|&(glyph, x, baseline, scale_x)| {
                    (
                        glyph.to_string(),
                        (x as f32, baseline as f32),
                        scale_x as f32,
                    )
                })
                .collect();
            assert!(
                original == reference_all(&plain(&faces.last_resort, fs), &draws),
                "원 face가 가진 조각이 바뀜 ({profile:?})"
            );
        }
    }

    #[test]
    fn left_relation_arrow_head_fills_the_source_ink_frame_without_the_source_glyph() {
        // 59쪽에는 오른쪽 화살표만 있다. 왼쪽 머리는 같은 producer 상자의 글자만 U+E058로 바꾼 합성 상자다.
        const SCALE: f64 = 8.0;
        let faces = faces();
        let arrow = producer_arrow_box(&open(CATALOG));
        let LayoutKind::Row(pieces) = &arrow.kind else {
            unreachable!()
        };
        let mut head = pieces[1].clone();
        if let LayoutKind::FontGlyph { text, .. } = &mut head.kind {
            *text = "\u{e058}".into();
        }
        let fs = head.font_size;
        let unit = fs / 1024.0;
        let x = 13.0 + 11.0;
        let baseline = 6.0 + 4.0 + head.baseline;
        let [x0, y0, x1, y1] = arrow_ink('\u{e058}');
        let expected = [
            x + x0 * unit,
            baseline - y1 * unit,
            x + x1 * unit,
            baseline - y0 * unit,
        ];
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let missing = renderer(&faces, &faces.without_glyph, false);
            let image = paint_scaled(&missing, head.clone(), profile, SCALE);
            let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
            for (x, y, pixel) in image.enumerate_pixels() {
                if pixel[3] > 32 {
                    left = left.min(x);
                    top = top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
            assert!(left <= right, "왼쪽 머리가 그려지지 않음 ({profile:?})");
            let actual = [left, top, right + 1, bottom + 1].map(|v| v as f64 / SCALE);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(actual, expected)| (actual - expected).abs() <= 1.5 / SCALE),
                "왼쪽 머리 잉크 {actual:?} / HYhwpEQ 잉크 {expected:?} ({profile:?})"
            );
            // 화살촉 끝 20%를 뺀 나머지는 몸통 띠가 몸통 두께만큼 채워진다(연결부와 화살촉 몸체).
            let [_, shaft_bottom, _, shaft_top] = arrow_ink('\u{e059}');
            let rows = (((baseline - shaft_top * unit) * SCALE).floor() as u32 - 1)
                ..=(((baseline - shaft_bottom * unit) * SCALE).ceil() as u32 + 1);
            let thickness = (shaft_top - shaft_bottom) * unit * SCALE;
            let columns = (((expected[0] + 0.2 * (expected[2] - expected[0])) * SCALE).ceil()
                as u32)..((expected[2] * SCALE).floor() as u32 - 2);
            let gaps: Vec<u32> = columns
                .filter(|&x| {
                    let coverage: f64 = rows
                        .clone()
                        .map(|y| f64::from(image.get_pixel(x, y)[3]) / 255.0)
                        .sum();
                    coverage < 0.9 * thickness
                })
                .collect();
            assert!(
                gaps.is_empty(),
                "왼쪽 머리 연결부가 끊김: 열 {gaps:?} ({profile:?})"
            );
        }
    }

    #[test]
    fn relation_arrow_piece_outline_wins_over_other_faces_in_its_font_list() {
        // 글꼴 목록에 같은 코드를 가진 다른 face(OTHER_FAMILY = Last Resort)가 있어도, 원 face가
        // 조각을 갖지 않으면 윤곽을 그린다. 실제 몸통 조각의 글꼴 목록만 바꾼 합성 상자다.
        const SCALE: f64 = 8.0;
        let faces = faces();
        let arrow = producer_arrow_box(&open(CATALOG));
        let LayoutKind::Row(pieces) = &arrow.kind else {
            unreachable!()
        };
        let mut shaft = pieces[0].clone();
        let LayoutKind::FontGlyph {
            font_family, paint, ..
        } = &mut shaft.kind
        else {
            unreachable!()
        };
        *font_family = "HyhwpEQ, RHWP Box Fallback";
        let scale_x = paint.map_or(1.0, |paint| paint.scale_x);
        let fs = shaft.font_size;
        let unit = fs / 1024.0;
        let x = 13.0 + 11.0;
        let baseline = 6.0 + 4.0 + shaft.baseline;
        let [x0, y0, x1, y1] = arrow_ink('\u{e059}');
        let expected = [
            x + x0 * unit * scale_x,
            baseline - y1 * unit,
            x + x1 * unit * scale_x,
            baseline - y0 * unit,
        ];
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let missing = renderer(&faces, &faces.without_glyph, false);
            let image = paint_scaled(&missing, shaft.clone(), profile, SCALE);
            let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
            for (x, y, pixel) in image.enumerate_pixels() {
                if pixel[3] > 32 {
                    left = left.min(x);
                    top = top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
            assert!(left <= right, "몸통이 그려지지 않음 ({profile:?})");
            let actual = [left, top, right + 1, bottom + 1].map(|v| v as f64 / SCALE);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(actual, expected)| (actual - expected).abs() <= 1.5 / SCALE),
                "몸통 잉크 {actual:?} / HYhwpEQ 잉크 {expected:?} ({profile:?})"
            );
        }
    }
}
