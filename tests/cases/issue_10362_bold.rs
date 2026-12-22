//! 관계형. 같은 글리프의 굵기·장평·장식만 바꿔 원문이 한 번씩 추출되는지 검사한다.
//! 단일 글리프 합성 글꼴을 쓰므로 설치 글꼴이나 실제 문서의 조판 좌표에 의존하지 않는다.
#![cfg(all(
    not(target_arch = "wasm32"),
    feature = "native-skia",
    feature = "pdf-import"
))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::pdf::{layer_trees_to_pdf_with_options, DirectPdfExportOptions};
use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
use rhwp::renderer::TextStyle;

fn assert_searchable_once(text: &str, style: TextStyle) {
    // The supplied Regular face contains only 가. No bold sibling is available.
    let run = TextRunNode {
        text: text.into(),
        style: TextStyle {
            font_family: "RHWP HFT Outline Fixture".into(),
            font_size: 32.0,
            ..style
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
        baseline: 32.0,
        field_marker: Default::default(),
        layout_positions: None,
        display_text: None,
    };
    let op = PaintOp::text_run(BoundingBox::new(8.0, 4.0, 40.0, 40.0), run);
    let bounds = BoundingBox::new(0.0, 0.0, 64.0, 64.0);
    let mut page = PageLayerTree::new(64.0, 64.0, LayerNode::leaf(bounds, None, vec![op]));
    page.profile = RenderProfile::Print;
    let mut options = DirectPdfExportOptions::default();
    options.font_paths.push(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/RHWPHftOutline.otf"),
    );
    let pdf = layer_trees_to_pdf_with_options(&[page], &options).unwrap();
    let doc = pdf_oxide::PdfDocument::from_bytes_with_limits(pdf, Default::default()).unwrap();
    assert_eq!(doc.extract_text(0).unwrap().trim(), text);

    // Extraction can coalesce identical overprints. Check the single-glyph
    // page stream independently to catch duplicated shadow and relief passes.
    let stream = doc.get_page_content_data(0).unwrap();
    let commands = String::from_utf8_lossy(&stream);
    assert_eq!(
        commands.matches("Tj").count() + commands.matches("TJ").count(),
        1,
        "{commands}"
    );
}

#[test]
fn regular_face_is_searchable() {
    assert_searchable_once("가", TextStyle::default());
}

#[test]
fn synthetic_bold_keeps_its_source_text() {
    assert_searchable_once(
        "가",
        TextStyle {
            bold: true,
            ..Default::default()
        },
    );
}

#[test]
fn horizontally_compressed_bold_keeps_its_source_text() {
    assert_searchable_once(
        "가",
        TextStyle {
            bold: true,
            ratio: 0.75,
            ..Default::default()
        },
    );
}

#[test]
fn shadow_and_emboss_do_not_duplicate_bold_text() {
    assert_searchable_once(
        "가",
        TextStyle {
            bold: true,
            emboss: true,
            shadow_type: 1,
            shadow_offset_x: 0.0,
            shadow_offset_y: 0.0,
            ..Default::default()
        },
    );
}

/// #10180: U+00B7 is visibly painted as a vector circle. The primary fill
/// must also publish the original searchable character once, including shadows.
#[test]
fn vector_middle_dot_preserves_the_original_pdf_text_once() {
    assert_searchable_once(
        "·",
        TextStyle {
            bold: true,
            shadow_type: 1,
            shadow_offset_x: 10.0,
            shadow_offset_y: 10.0,
            ..Default::default()
        },
    );
}
