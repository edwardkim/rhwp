//! 관계형. 공개 수식 명령의 장식 방향과 예약 영역을 합성 입력으로 검사한다.
//! 한컴 인쇄본의 픽셀이나 글꼴 윤곽을 기대값으로 사용하지 않는다.
//! 2026-12-16T11:21:13+09:00. 직전 ee7365a3806 (2026-12-16T02:13:41+09:00).
//! tests/fixtures/issue10357의 HWPX와 독립 Print PDF는 task_m100_10357_stage5.md에 연결했다.
//! e4980b42eef3에서 네 입력의 전쪽 96dpi 2px 실루엣 raw 최저는 Native와 fresh WASM
//! 모두 arch 1쪽 99.98%였다. 아래 검사는 글꼴 공급에 따른 문자 보존 관계를 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use resvg::{tiny_skia, usvg};
use rhwp::renderer::equation::layout::{EqLayout, LayoutBox, LayoutKind};
use rhwp::renderer::equation::{parser, svg_render};

#[test]
fn print_svg_keeps_selectable_variable_text_with_and_without_the_source_face() {
    use rhwp::paint::RenderProfile;
    use rhwp::DocumentCore;
    let mut core =
        DocumentCore::from_bytes(include_bytes!("../fixtures/issue10357/check.hwpx")).unwrap();
    let render = |core: &DocumentCore| {
        core.render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
            .unwrap()
    };
    let missing = render(&core);
    let font = include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf");
    assert!(core
        .register_text_font_glyph_coverage_native("HYhwpEQ", font, 0)
        .unwrap());
    let supplied = render(&core);
    assert!(missing.contains(">x</text>"));
    assert!(!missing.contains('\u{e0fc}'));
    assert!(supplied.contains(">\u{e0fc}</text>"));
}

#[test]
fn accents_keep_the_body_origin_and_the_reserved_quarter_em() {
    for fs in [12.0, 32.0] {
        let layout = EqLayout::new(fs);
        let bare = layout.layout(&parser::parse("x"));
        for script in ["check x", "acute x", "grave x", "arch x"] {
            let marked = layout.layout(&parser::parse(script));
            let LayoutKind::Decoration { body, outline, .. } = marked.kind else {
                panic!("{script}");
            };
            assert!(outline.is_some(), "{script}");
            assert_eq!((body.x, body.y), (0.0, fs * 0.25));
            assert_eq!(marked.width, bare.width);
            assert_eq!(marked.height, bare.height + fs * 0.25);
            assert_eq!(marked.baseline, bare.baseline + fs * 0.25);
        }
    }
}

// 윗장식의 왼쪽·가운데·오른쪽에서 잉크의 세로 무게중심을 구한다.
// 화면의 y는 아래로 증가하므로 ˇ는 가운데가 가장 크고 ⌢는 가장 작다.
fn check_ink(script: &str, width: u32, band: u32, alpha: impl Fn(u32, u32) -> u8) {
    let columns: Vec<_> = (0..width)
        .filter_map(|x| {
            let mut weight = 0.0;
            let mut moment = 0.0;
            for y in 0..band {
                let a = f64::from(alpha(x, y));
                weight += a;
                moment += a * f64::from(y);
            }
            if weight > 0.0 {
                Some(moment / weight)
            } else {
                None
            }
        })
        .collect();
    let third = columns.len() / 3;
    assert!(third > 0, "{script} 장식 누락");
    let mean = |slice: &[f64]| slice.iter().sum::<f64>() / slice.len() as f64;
    let left = mean(&columns[..third]);
    let middle = mean(&columns[third..columns.len() - third]);
    let right = mean(&columns[columns.len() - third..]);
    let gap = f64::from(band) * 0.08;
    let correct = match script {
        "check x" => middle > left.max(right) + gap,
        "acute x" => left > middle + gap && middle > right + gap,
        "grave x" => left + gap < middle && middle + gap < right,
        "arch {AB}" => middle + gap < left.min(right),
        _ => unreachable!(),
    };
    assert!(correct, "{script} 잉크 중심 {left}, {middle}, {right}");
}

const SCRIPTS: [&str; 4] = ["check x", "acute x", "grave x", "arch {AB}"];

fn accent(script: &str) -> (LayoutBox, u32, u32) {
    let layout = EqLayout::new(128.0).layout(&parser::parse(script));
    let width = layout.width.ceil() as u32;
    let band = (layout.font_size * 0.25) as u32;
    (layout, width, band)
}

#[test]
fn svg_accents_paint_distinct_directions() {
    for script in SCRIPTS {
        let (layout, width, band) = accent(script);
        let mark = svg_render::render_equation_svg(&layout, "#000000", layout.font_size);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{band}">{mark}</svg>"#
        );
        let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
        let mut image = tiny_skia::Pixmap::new(width, band).unwrap();
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut image.as_mut());
        check_ink(script, width, band, |x, y| {
            image.pixel(x, y).unwrap().alpha()
        });
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn skia_accents_paint_distinct_directions() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::layer_renderer::LayerRasterRenderer;
    use rhwp::renderer::render_tree::{BoundingBox, EquationNode};
    use rhwp::renderer::skia::SkiaLayerRenderer;

    let renderer = SkiaLayerRenderer::new();
    for script in SCRIPTS {
        let (layout, width, band) = accent(script);
        let bounds = BoundingBox::new(0.0, 0.0, f64::from(width), layout.height);
        let equation = EquationNode {
            svg_content: "".into(),
            color_str: "#000000".into(),
            color: 0,
            font_size: layout.font_size,
            layout_box: layout.into(),
            script: script.into(),
            section_index: None,
            para_index: None,
            control_index: None,
            cell_index: None,
            cell_para_index: None,
            note_ref: None,
        };
        let tree = PageLayerTree::new(
            bounds.width,
            bounds.height,
            LayerNode::leaf(bounds, None, vec![PaintOp::equation(bounds, equation)]),
        );
        let image = image::load_from_memory(&renderer.render_png(&tree).unwrap())
            .unwrap()
            .to_rgba8();
        check_ink(script, width, band, |x, y| image.get_pixel(x, y)[3]);
    }
}
