//! 관계형 회귀. 폭 없는 저장 줄에 문단 앞 간격만 기록한 그림 칸의 세로 정렬.

use rhwp::model::bin_data::BinDataContent;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::image::{ImageAttr, Picture};
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::model::shape::{CommonObjAttr, TextWrap, VertAlign, VertRelTo};
use rhwp::model::style::{CharShape, ParaShape};
use rhwp::model::table::{Cell, Table, VerticalAlign};
use rhwp::model::Padding;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;

const PAD: i16 = 141;
const PICTURE_HEIGHT: u32 = 6_000;
const CELL_HEIGHT: u32 = 9_064;
const SPACING_BEFORE: i32 = 300;

fn picture_table() -> Document {
    let alignments = [
        VerticalAlign::Top,
        VerticalAlign::Center,
        VerticalAlign::Bottom,
    ];
    let cells = alignments
        .into_iter()
        .enumerate()
        .map(|(col, vertical_align)| Cell {
            col: col as u16,
            row_span: 1,
            col_span: 1,
            width: 10_000,
            height: CELL_HEIGHT,
            vertical_align,
            paragraphs: vec![Paragraph {
                para_shape_id: 1,
                controls: vec![Control::Picture(Box::new(Picture {
                    common: CommonObjAttr {
                        width: 8_000,
                        height: PICTURE_HEIGHT,
                        flow_with_text: true,
                        text_wrap: TextWrap::TopAndBottom,
                        vert_rel_to: VertRelTo::Para,
                        vert_align: VertAlign::Top,
                        ..Default::default()
                    },
                    image_attr: ImageAttr {
                        bin_data_id: 1,
                        ..Default::default()
                    },
                    ..Default::default()
                }))],
                line_segs: vec![LineSeg {
                    vertical_pos: SPACING_BEFORE,
                    line_height: 1200,
                    text_height: 1200,
                    baseline_distance: 1020,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        })
        .collect();
    let table = Table {
        row_count: 1,
        col_count: 3,
        common: CommonObjAttr {
            width: 30_000,
            height: CELL_HEIGHT,
            treat_as_char: true,
            ..Default::default()
        },
        padding: Padding {
            top: PAD,
            bottom: PAD,
            ..Default::default()
        },
        cells,
        ..Default::default()
    };
    let mut doc = Document::default();
    doc.doc_info.para_shapes = vec![
        ParaShape::default(),
        ParaShape {
            spacing_before: 2 * SPACING_BEFORE,
            ..Default::default()
        },
    ];
    doc.doc_info.char_shapes = vec![CharShape::default()];
    let mut section = Section::default();
    section.section_def.page_def = PageDef {
        width: 59_528,
        height: 84_188,
        ..Default::default()
    };
    section.paragraphs.push(Paragraph {
        controls: vec![Control::Table(Box::new(table))],
        ..Default::default()
    });
    doc.sections.push(section);
    doc.doc_properties.section_count = 1;

    // 그림 내용과 무관한 위치 검사에 쓰는 1×1 회색 PNG.
    let mut png = std::io::Cursor::new(Vec::new());
    image::GrayImage::from_pixel(1, 1, image::Luma([128]))
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("합성 픽셀");
    doc.bin_data_content.push(BinDataContent {
        id: 1,
        extension: "png".to_string(),
        data: png.into_inner().into(),
    });
    doc
}

fn collect_picture_gaps(node: &RenderNode, gaps: &mut Vec<f64>) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        let image = node
            .children
            .iter()
            .find(|child| matches!(child.node_type, RenderNodeType::Image(_)))
            .expect("그림을 담은 셀");
        gaps.push(image.bbox.y - node.bbox.y - hwpunit_to_px(i32::from(PAD), 96.0));
    }
    for child in &node.children {
        collect_picture_gaps(child, gaps);
    }
}

#[test]
fn stored_picture_only_cell_respects_vertical_alignment() {
    let bytes = serialize_hwpx(&picture_table()).expect("합성 HWPX");
    let core = DocumentCore::from_bytes(&bytes).expect("저장본 읽기");
    assert!(core.document().layout_profile().hwpx_stored_layout());
    let page = core.build_page_render_tree(0).expect("그리기 트리");
    let mut gaps = Vec::new();
    collect_picture_gaps(&page.root, &mut gaps);
    let slack = (CELL_HEIGHT - PICTURE_HEIGHT) as i32 - 2 * i32::from(PAD);
    assert_eq!(gaps.len(), 3);
    for (measured, expected_hu) in gaps.into_iter().zip([0, slack / 2, slack]) {
        let expected = hwpunit_to_px(expected_hu, 96.0);
        assert!(
            (measured - expected).abs() < 0.05,
            "그림 여유 {measured:.2}px, 기대 {expected:.2}px"
        );
    }
}
