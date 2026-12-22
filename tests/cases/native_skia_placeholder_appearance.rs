//! 관계형·고정형: Native Skia의 차트·OLE 대체 상자와 「그림 없음」 표시를 같은 layer tree의 SVG와 대조한다.
//! 주석 갱신: 2026-12-23 02:07 KST(+09:00), 새 파일.
//! 합성 렌더 트리와 저장소의 Noto Sans KR만 쓰며 실물 문서의 시각 측정이나 쪽 좌표 핀이 아니다.
//! 관계형은 SVG가 쓴 색·점선 구간·좌표를 PNG 화소와 비교하고, 고정형은 SVG 직렬화 문자열을 검사한다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::paint::{LayerBuilder, LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::layer_renderer::{LayerRasterRenderer, LayerRenderer};
use rhwp::renderer::render_tree::{
    BoundingBox, PageNode, PageRenderTree, PlaceholderNode, RawSvgNode, RenderNode, RenderNodeType,
};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::svg_layer::SvgLayerRenderer;
use roxmltree::{Document, Node};

const PAGE: (f64, f64) = (341.0, 261.0);
const CHART: (u32, u32) = (0xFFE8F0FE, 0xFF4A90E2);
const CHART_ERROR: (u32, u32) = (0xFFFFF4E5, 0xFFB45F06);

/// 1px 획이 화소 한 줄을 정확히 덮도록 반 화소에서 시작하는 상자.
fn chart_box() -> BoundingBox {
    BoundingBox::new(10.5, 10.5, 320.0, 240.0)
}

fn picture_box() -> BoundingBox {
    BoundingBox::new(10.5, 10.5, 80.0, 80.0)
}

fn chart((fill, stroke): (u32, u32), label: &str) -> PlaceholderNode {
    PlaceholderNode::new(fill, stroke, label.into())
}

fn missing_picture() -> PlaceholderNode {
    PlaceholderNode::missing_picture(None, None, None, None)
}

fn layer_tree(node: PlaceholderNode, bbox: BoundingBox, profile: RenderProfile) -> PageLayerTree {
    let mut tree = PageRenderTree::new(0, PAGE.0, PAGE.1);
    tree.root.node_type = RenderNodeType::Page(PageNode {
        page_index: 0,
        width: PAGE.0,
        height: PAGE.1,
        section_index: 0,
    });
    tree.root
        .children
        .push(RenderNode::new(1, RenderNodeType::Placeholder(node), bbox));
    LayerBuilder::new(profile).build(&tree)
}

fn font_bytes() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ttfs/opensource/NotoSansKR-Regular.ttf");
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn svg(tree: &PageLayerTree) -> String {
    let mut renderer = SvgLayerRenderer::new();
    renderer.render_page(tree).unwrap();
    renderer.output().to_owned()
}

fn png(tree: &PageLayerTree) -> image::RgbaImage {
    let bytes = SkiaLayerRenderer::new()
        .try_with_font_data(&[font_bytes()])
        .unwrap()
        .with_font_family_alias("sans-serif", "Noto Sans KR")
        .unwrap()
        .render_png(tree)
        .unwrap();
    image::load_from_memory(&bytes).unwrap().to_rgba8()
}

fn elements<'a>(document: &'a Document, tag: &'static str) -> Vec<Node<'a, 'a>> {
    document
        .descendants()
        .filter(|node| node.has_tag_name(tag))
        .collect()
}

fn number(node: Node, name: &str) -> f64 {
    node.attribute(name).unwrap().parse().unwrap()
}

fn numbers(text: &str) -> Vec<f64> {
    text.split([' ', ','])
        .map(|value| value.parse().unwrap())
        .collect()
}

fn color(node: Node, name: &str) -> [u8; 3] {
    let hex = node.attribute(name).unwrap().trim_start_matches('#');
    let value = u32::from_str_radix(hex, 16).unwrap();
    [(value >> 16) as u8, (value >> 8) as u8, value as u8]
}

fn distance(pixel: image::Rgba<u8>, rgb: [u8; 3]) -> u32 {
    (0..3)
        .map(|channel| u32::from(pixel[channel].abs_diff(rgb[channel])))
        .sum()
}

#[track_caller]
fn assert_painted(image: &image::RgbaImage, x: f64, y: f64, rgb: [u8; 3]) {
    let pixel = *image.get_pixel(x as u32, y as u32);
    assert!(
        pixel[3] > 250 && distance(pixel, rgb) <= 9,
        "({x}, {y}) {pixel:?} expected {rgb:?}"
    );
}

/// 위쪽 테두리 화소가 SVG `stroke-dasharray`의 획 구간에서만 획 색을 갖는다.
#[track_caller]
fn assert_dashed_top(image: &image::RgbaImage, rect: Node) {
    let (x, y, width) = (number(rect, "x"), number(rect, "y"), number(rect, "width"));
    let dash = numbers(rect.attribute("stroke-dasharray").unwrap());
    let [on, off] = dash[..] else {
        panic!("dash {dash:?}");
    };
    let (mut dashes, mut gaps) = (0, 0);
    for column in x as u32 + 2..(x + width) as u32 - 1 {
        // 구간 경계에 걸친 화소는 두 색이 섞이므로 온전히 안쪽인 화소만 본다.
        let start = (f64::from(column) - x).rem_euclid(on + off);
        if start + 1.0 <= on {
            assert_painted(image, f64::from(column), y, color(rect, "stroke"));
            dashes += 1;
        } else if start >= on && start + 1.0 <= on + off {
            let pixel = image.get_pixel(column, y as u32);
            assert!(pixel[3] < 200, "gap at column {column}: {pixel:?}");
            gaps += 1;
        }
    }
    assert!(dashes > 0 && gaps > 0, "dashes={dashes} gaps={gaps}");
}

#[test]
fn chart_placeholder_uses_the_svg_colors_dashes_and_centered_label() {
    for (colors, label) in [
        (CHART, "차트 (Chart)"),
        (CHART_ERROR, "차트 데이터를 읽지 못했습니다"),
    ] {
        let tree = layer_tree(chart(colors, label), chart_box(), RenderProfile::Screen);
        let svg = svg(&tree);
        let document = Document::parse(&svg).unwrap();
        let rect = elements(&document, "rect")
            .into_iter()
            .find(|rect| rect.attribute("stroke-dasharray").is_some())
            .unwrap();
        let text = elements(&document, "text")[0];
        let image = png(&tree);

        assert_dashed_top(&image, rect);
        let (left, top) = (number(rect, "x"), number(rect, "y"));
        let (width, height) = (number(rect, "width"), number(rect, "height"));
        let (fill, ink) = (color(rect, "fill"), color(text, "fill"));
        assert_painted(&image, left + 20.0, top + 20.0, fill);

        // 테두리 안쪽에서 바탕보다 라벨 색에 가까운 화소의 외접 상자.
        let mut bounds: Option<[f64; 4]> = None;
        for y in top as u32 + 3..(top + height) as u32 - 3 {
            for x in left as u32 + 3..(left + width) as u32 - 3 {
                let pixel = *image.get_pixel(x, y);
                if distance(pixel, ink) < distance(pixel, fill) {
                    let (x, y) = (f64::from(x), f64::from(y));
                    let b = bounds.get_or_insert([x, y, x + 1.0, y + 1.0]);
                    *b = [
                        b[0].min(x),
                        b[1].min(y),
                        b[2].max(x + 1.0),
                        b[3].max(y + 1.0),
                    ];
                }
            }
        }
        let [x0, y0, x1, y1] = bounds.expect("라벨 잉크");

        // 폭의 독립 기준은 글꼴 파일의 전진 폭이다. 잉크와는 글자 좌우 여백만큼만 다르다.
        let bytes = font_bytes();
        let face = ttf_parser::Face::parse(&bytes, 0).unwrap();
        let size = number(text, "font-size");
        let advance: f64 = label
            .chars()
            .map(|ch| {
                let glyph = face.glyph_index(ch).unwrap();
                f64::from(face.glyph_hor_advance(glyph).unwrap())
            })
            .sum::<f64>()
            * size
            / f64::from(face.units_per_em());
        assert!(
            (x1 - x0 - advance).abs() < size / 2.0,
            "{label}: ink {x0}..{x1}, advance {advance}"
        );
        for (start, end, center) in [(x0, x1, number(text, "x")), (y0, y1, number(text, "y"))] {
            assert!(
                ((start + end) / 2.0 - center).abs() < size / 4.0,
                "{label}: ink {start}..{end}, center {center}, size {size}"
            );
        }
    }
}

#[test]
fn placeholder_label_text_changes_the_pixels() {
    let render = |label| {
        png(&layer_tree(
            chart(CHART, label),
            chart_box(),
            RenderProfile::Screen,
        ))
    };
    assert!(render("차트 가") != render("차트 나"));
}

#[test]
fn missing_picture_draws_the_svg_frame_icon_and_slash_only_on_screen() {
    let tree = layer_tree(missing_picture(), picture_box(), RenderProfile::Screen);
    let svg = svg(&tree);
    let document = Document::parse(&svg).unwrap();
    let rects: Vec<_> = elements(&document, "rect")
        .into_iter()
        .filter(|rect| rect.attribute("stroke").is_some())
        .collect();
    let [frame, plate] = rects[..] else {
        panic!("테두리와 아이콘 판: {}", rects.len());
    };
    let image = png(&tree);

    assert_dashed_top(&image, frame);
    // 테두리와 아이콘 사이는 비어 있다.
    let (x, y) = (number(frame, "x") + 8.0, number(frame, "y") + 8.0);
    assert_eq!(image.get_pixel(x as u32, y as u32)[3], 0);

    let (x, y) = (number(plate, "x"), number(plate, "y"));
    let (width, height) = (number(plate, "width"), number(plate, "height"));
    assert_painted(&image, x, y + height / 4.0, color(plate, "stroke"));
    assert_painted(
        &image,
        x + width * 0.15,
        y + height / 4.0,
        color(plate, "fill"),
    );

    let slash = elements(&document, "line")[0];
    assert_painted(
        &image,
        (number(slash, "x1") + number(slash, "x2")) / 2.0,
        (number(slash, "y1") + number(slash, "y2")) / 2.0,
        color(slash, "stroke"),
    );

    // 산의 꼭짓점과 해의 위쪽에는 판보다 어두운 회색 윤곽이 지난다.
    let ridge = elements(&document, "polyline")[0];
    let sun = elements(&document, "circle")[0];
    let mut outline: Vec<_> = numbers(ridge.attribute("points").unwrap())
        .chunks(2)
        .map(|point| (point[0], point[1]))
        .collect();
    outline.push((number(sun, "cx"), number(sun, "cy") - number(sun, "r")));
    for (x, y) in outline {
        let grey = (y as u32 - 1..=y as u32 + 1)
            .flat_map(|py| (x as u32 - 1..=x as u32 + 1).map(move |px| (px, py)))
            .any(|(px, py)| {
                let pixel = image.get_pixel(px, py).0;
                pixel[0] < 0xD0 && pixel[0].abs_diff(pixel[1]) <= 6 && pixel[3] > 250
            });
        assert!(grey, "outline near ({x}, {y})");
    }

    let print = png(&layer_tree(
        missing_picture(),
        picture_box(),
        RenderProfile::Print,
    ));
    assert!(print.pixels().all(|pixel| pixel[3] == 0));
}

#[test]
fn unpaintable_svg_resource_keeps_the_grey_box() {
    let bbox = picture_box();
    let tree = PageLayerTree::new(
        PAGE.0,
        PAGE.1,
        LayerNode::leaf(
            bbox,
            None,
            vec![PaintOp::raw_svg(bbox, RawSvgNode::new("<invalid".into()))],
        ),
    );
    assert_eq!(png(&tree).get_pixel(80, 80).0, [96, 96, 96, 48]);
}

#[test]
fn placeholder_svg_markup_is_fixed() {
    let chart = svg(&layer_tree(
        chart(CHART, "차트 <Chart>"),
        chart_box(),
        RenderProfile::Screen,
    ));
    let expected = concat!(
        "<rect x=\"10.50\" y=\"10.50\" width=\"320.00\" height=\"240.00\" fill=\"#fef0e8\" ",
        "stroke=\"#e2904a\" stroke-width=\"1\" stroke-dasharray=\"6 3\"/>\n",
        "<text x=\"170.50\" y=\"130.50\" font-family=\"sans-serif\" font-size=\"14.4\" ",
        "fill=\"#e2904a\" text-anchor=\"middle\" dominant-baseline=\"central\">",
        "차트 &lt;Chart&gt;</text>\n",
    );
    assert!(chart.contains(expected), "{chart}");

    let missing = svg(&layer_tree(
        missing_picture(),
        picture_box(),
        RenderProfile::Screen,
    ));
    let expected = concat!(
        "<rect x=\"10.50\" y=\"10.50\" width=\"80.00\" height=\"80.00\" fill=\"none\" ",
        "stroke=\"#999999\" stroke-width=\"1\" stroke-dasharray=\"2 2\"/>\n",
        "<rect x=\"34.50\" y=\"34.50\" width=\"32.00\" height=\"24.00\" fill=\"#ffffff\" ",
        "stroke=\"#888888\" stroke-width=\"1\"/>\n",
        "<polyline points=\"37.06,54.34 44.74,44.10 51.14,54.34 56.26,47.94 63.94,54.34\" ",
        "fill=\"none\" stroke=\"#888888\" stroke-width=\"1\"/>\n",
        "<circle cx=\"57.54\" cy=\"40.90\" r=\"2.24\" fill=\"none\" stroke=\"#888888\" ",
        "stroke-width=\"1\"/>\n",
        "<line x1=\"34.50\" y1=\"58.50\" x2=\"66.50\" y2=\"34.50\" stroke=\"#cc4444\" ",
        "stroke-width=\"1.5\"/>\n",
    );
    assert!(missing.contains(expected), "{missing}");
}
