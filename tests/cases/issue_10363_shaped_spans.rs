//! 관계형 합성 입력 계약 검사. 저장소의 DejaVu Sans로 같은 음절을 같은 원점에서 그려
//! Native RGBA를 대조한다. 독립 한컴 문서나 Print PDF의 일치율은 측정하지 않는다.
//! U+0410 + U+0486은 이 글꼴의 cyrl GPOS에서 기본 전진 뒤 x −212, y +373
//! (2048 units/em)만큼 결합 부호가 이동한다. 비교 기준은 두 글자를 함께 넘긴 SkShaper다.
//! #10363 수정 전 112×112 대조에서 라오어 세 입력은 각각 1,356픽셀, 키릴 입력은
//! 981픽셀이 달랐다. 수정 후 네 입력 모두 차이가 0픽셀이다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::TextStyle;
use skia_safe::{
    font, surfaces, AlphaType, ColorType, Data, Font, FontMgr, ImageInfo, Paint, Shaper,
};

const FACE: &[u8] =
    include_bytes!("../../vendor/rhwp-pdf-import-backend/src/fonts/assets/DejaVuSans.ttf");
const LAO: &str = "ປິ່";
const SIZE: i32 = 112;
const X: f32 = 16.0;
const BASELINE: f32 = 88.0;
const EM: f32 = 64.0;

fn render(prefix: &str, syllable: &str, suffix: &str) -> Vec<u8> {
    let text = format!("{prefix}{syllable}{suffix}");
    let style = TextStyle {
        font_family: "DejaVu Sans".into(),
        font_size: EM.into(),
        // 이웃 음절의 잉크는 관측 영역 밖에 둔다.
        extra_char_spacing: SIZE.into(),
        ..Default::default()
    };
    // 긴 줄에서는 layout_positions가 무시된다. 실제 조판과 같은 폭으로 원점을 맞춘다.
    let positions = EmbeddedTextMeasurer.compute_char_positions(&text, &style);
    let left = f64::from(X) - positions[prefix.chars().count()];
    let width = f64::from(SIZE);
    let bounds = BoundingBox::new(left, 0.0, width - left, width);
    let run = TextRunNode {
        text,
        style,
        baseline: BASELINE.into(),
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
        field_marker: Default::default(),
        layout_positions: None,
        display_text: None,
    };
    let root = LayerNode::leaf(bounds, None, vec![PaintOp::text_run(bounds, run)]);
    let page = PageLayerTree::new(width, width, root);
    SkiaLayerRenderer::new()
        .try_with_font_data(&[FACE.to_vec()])
        .unwrap()
        .render_pixels_with_options(&page, Default::default())
        .unwrap()
        .bytes
}

fn assert_same_ink(expected: &[u8], actual: &[u8]) {
    assert!(expected.chunks_exact(4).any(|pixel| pixel[3] > 128));
    assert_eq!(expected.len(), actual.len());
    let different = expected
        .chunks_exact(4)
        .zip(actual.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(different, 0, "같은 음절에서 다른 RGBA 픽셀 수");
}

#[test]
fn long_padding_does_not_disable_shaping() {
    let short = render("", LAO, "");
    let spaces = " ".repeat(4096);
    assert_same_ink(&short, &render("", LAO, &spaces));
    assert_same_ink(&short, &render(&spaces, LAO, ""));
}

#[test]
fn syllable_crossing_the_span_limit_keeps_both_marks() {
    // 자음이 4096번째이고 모음과 성조는 그다음에 온다.
    let prefix = LAO.repeat(1365);
    assert_eq!(prefix.chars().count(), 4095);
    assert_same_ink(&render("", LAO, ""), &render(&prefix, LAO, ""));
}

#[test]
fn oversized_grapheme_does_not_disable_its_neighbors() {
    let oversized = format!("ປ{}", "\u{0eb4}".repeat(4096));
    let short = render("", LAO, "");
    assert_same_ink(&short, &render(&oversized, LAO, ""));
    assert_same_ink(&short, &render("", LAO, &oversized));
}

#[test]
fn cyrillic_mark_follows_the_font_anchor() {
    let text = "\u{0410}\u{0486}";
    let manager = FontMgr::default();
    let face = manager
        .new_from_data(Data::new_copy(FACE), Some(0))
        .unwrap();
    let mut font = Font::new(face, EM);
    font.set_edging(font::Edging::AntiAlias);
    font.set_subpixel(true);
    let shaper = Shaper::new_shape_then_wrap(manager).unwrap();
    let (blob, _) = shaper
        .shape_text_blob(text, &font, true, SIZE as f32, (0.0, 0.0))
        .unwrap();
    let size = (SIZE, SIZE);
    let mut surface = surfaces::raster_n32_premul(size).unwrap();
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    surface
        .canvas()
        .draw_text_blob(&blob, (X, BASELINE + font.metrics().1.ascent), &paint);
    let info = ImageInfo::new(size, ColorType::RGBA8888, AlphaType::Premul, None);
    let mut expected = vec![0; info.compute_min_byte_size()];
    assert!(surface.read_pixels(&info, &mut expected, info.min_row_bytes(), (0, 0)));
    assert_same_ink(&expected, &render("", text, ""));
}
