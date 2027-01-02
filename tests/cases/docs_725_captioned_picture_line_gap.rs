//! 관계형. 문서 #725 183쪽: '글꼴에 어울리는 줄 높이'인 문단에 글자처럼 놓인 캡션 그림은 뒤 문단까지의 간격이 글자 높이의 1.2배에서 나온다.
//! 주석 갱신 2027-01-01 17:32 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #725 원문서(저장소 밖) 294쪽: 전쪽 최저 Native 96.26%(269쪽)·fresh WASM 98.09%(16쪽); 12쪽 98.89·98.88, 13쪽 98.73·98.73, 14쪽 98.86·98.87, 15쪽 98.14·98.17, 16쪽 98.07·98.09, 17쪽 99.35·99.35, 183쪽 100.00·100.00, 269쪽 96.26·99.65, 270쪽 100.00·100.00, 286쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_710_moved_pictures/
//! 원문서는 50MB가 넘어 저장소에 넣지 않고, 183쪽 그림 문단의 저장 값으로 작은 문서를 만든다.
//! 독립 근거: 같은 문서에서 이 문단 모양의 속성만 끄고 한글 2020으로 다시 인쇄하면 뒤 문단이 4.32px(324HU) 올라간다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::image::Picture;
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
use rhwp::model::provenance::SourceFormat;
use rhwp::model::shape::{Caption, CommonObjAttr, HorzRelTo, TextWrap, VertRelTo};
use rhwp::model::style::{CharShape, LineSpacingType, ParaShape};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FONT_LINE_HEIGHT: u32 = 1 << 22;

fn paragraph(text: &str, count: u32, vertical_pos: i32, line_height: i32) -> Paragraph {
    Paragraph {
        text: text.to_string(),
        char_count: count,
        char_offsets: (0..text.encode_utf16().count() as u32).collect(),
        char_shapes: vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }],
        line_segs: vec![LineSeg {
            vertical_pos,
            line_height,
            text_height: line_height,
            baseline_distance: line_height * 85 / 100,
            line_spacing: 1652,
            segment_width: 48_188,
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// 183쪽처럼 그림 10155HU + 간격 850HU + 캡션 1200HU 줄 뒤에 글 문단이 온다.
fn gap_after_picture(attr1: u32, captioned: bool) -> f64 {
    let mut doc = Document::default();
    doc.provenance.format = SourceFormat::Hwp5;
    doc.provenance.hancom_save_major = Some(8);
    doc.doc_info.para_shapes = vec![ParaShape {
        attr1,
        line_spacing: 250,
        line_spacing_type: LineSpacingType::Percent,
        ..Default::default()
    }];
    doc.doc_info.char_shapes = vec![CharShape {
        base_size: 1100,
        ratios: [100; 7],
        relative_sizes: [100; 7],
        ..Default::default()
    }];
    let picture = Picture {
        common: CommonObjAttr {
            width: 15_606,
            height: 10_155,
            treat_as_char: true,
            vert_rel_to: VertRelTo::Para,
            horz_rel_to: HorzRelTo::Para,
            text_wrap: TextWrap::TopAndBottom,
            ..Default::default()
        },
        caption: captioned.then(|| Caption {
            width: 8504,
            spacing: 850,
            max_width: 15_606,
            paragraphs: vec![paragraph("그림", 3, 0, 1200)],
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut host = paragraph(" ", 10, 0, 12_205);
    host.char_offsets = vec![8];
    host.controls = vec![Control::Picture(Box::new(picture))];

    let mut section = Section::default();
    section.section_def.page_def = PageDef {
        width: 59_528,
        height: 84_188,
        margin_left: 5_669,
        margin_right: 5_669,
        margin_top: 4_535,
        margin_bottom: 3_685,
        ..Default::default()
    };
    section.paragraphs = vec![host, paragraph("뒤 문단", 5, 13_857, 1100)];
    doc.sections.push(section);

    let mut core = DocumentCore::new_empty();
    core.set_document(doc);
    let tree = core.build_page_render_tree(0).unwrap();
    line_top(&tree.root, 1) - line_top(&tree.root, 0)
}

fn line_top(node: &RenderNode, para: usize) -> f64 {
    fn find(node: &RenderNode, para: usize) -> Option<f64> {
        if let RenderNodeType::TextLine(line) = &node.node_type {
            if line.para_index == Some(para) && line.caption_owner.is_none() {
                return Some(node.bbox.y);
            }
        }
        node.children.iter().find_map(|child| find(child, para))
    }
    find(node, para).unwrap_or_else(|| panic!("문단 {para}의 줄이 없다"))
}

#[test]
fn docs_725_captioned_picture_line_uses_the_font_height_gap() {
    let plain = gap_after_picture(0, true);
    let font_height = gap_after_picture(FONT_LINE_HEIGHT, true);
    // 1100HU의 150%에 0.2배가 더 붙는다: 330HU = 4.4px.
    assert!(
        (font_height - plain - 4.4).abs() < 0.1,
        "뒤 문단 간격 차이 {}",
        font_height - plain
    );
}

/// 캡션이 없는 그림 줄은 저장 간격을 그대로 쓴다.
#[test]
fn docs_725_uncaptioned_picture_line_keeps_the_stored_gap() {
    let plain = gap_after_picture(0, false);
    let font_height = gap_after_picture(FONT_LINE_HEIGHT, false);
    assert!((font_height - plain).abs() < 0.01);
}
