//! 관계형. 공개 수식 명령의 장식 방향과 예약 영역을 합성 입력으로 검사한다.
//! 한컴 인쇄본의 픽셀이나 글꼴 윤곽을 기대값으로 사용하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use resvg::{tiny_skia, usvg};
use rhwp::renderer::equation::layout::{EqLayout, LayoutBox, LayoutKind};
use rhwp::renderer::equation::{parser, svg_render};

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
