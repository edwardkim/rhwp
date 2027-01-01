//! 관계형. 문서 #583 166쪽: 글 한 줄과 자리차지 표를 가진 문단이 이어질 때 다음 줄은 앞 표 바깥 아래끝에서 시작하고, 표는 문단 윗변(줄 − 앞 간격)에서 세로 오프셋만큼 아래에 놓인다.
//! 주석 갱신 2027-01-01 17:32 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #583 원문서(저장소 밖) 176쪽: 전쪽 최저 Native 99.34%(144쪽)·fresh WASM 99.75%(57쪽); 165쪽 100.00·100.00, 166쪽 99.97·99.97, 167쪽 99.99·100.00.
//! 증거: mydocs/pr/assets/issue_710_moved_pictures/
//! 원문서는 비공개로 표시된 파일이라 저장소에 넣지 않고, 166쪽 문단 77~79의 저장 값으로 작은 문서를 만든다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
use rhwp::model::provenance::SourceFormat;
use rhwp::model::shape::{CommonObjAttr, HorzRelTo, TextWrap, VertRelTo};
use rhwp::model::style::{CharShape, LineSpacingType, ParaShape};
use rhwp::model::table::{Cell, Table};
use rhwp::model::Padding;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const TABLE_HEIGHT: i32 = 3300;
const MARGIN: i16 = 141;

fn paragraph(text: &str, vertical_pos: i32) -> Paragraph {
    let units = text.encode_utf16().count() as u32;
    Paragraph {
        text: text.to_string(),
        char_count: units + 1,
        char_offsets: (0..units).collect(),
        char_shapes: vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }],
        line_segs: vec![LineSeg {
            vertical_pos,
            line_height: 1000,
            text_height: 1000,
            baseline_distance: 850,
            line_spacing: 600,
            segment_width: 48_188,
            tag: 0x0006_0000,
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn host(text: &str, vertical_pos: i32, offset: i32) -> Paragraph {
    let mut para = paragraph(text, vertical_pos);
    para.char_count += 8;
    para.controls = vec![Control::Table(Box::new(Table {
        row_count: 1,
        col_count: 1,
        row_sizes: vec![1],
        outer_margin_top: MARGIN,
        outer_margin_bottom: MARGIN,
        common: CommonObjAttr {
            width: 40_000,
            height: TABLE_HEIGHT as u32,
            vertical_offset: offset as u32,
            vert_rel_to: VertRelTo::Para,
            horz_rel_to: HorzRelTo::Column,
            text_wrap: TextWrap::TopAndBottom,
            margin: Padding {
                top: MARGIN,
                bottom: MARGIN,
                ..Default::default()
            },
            ..Default::default()
        },
        cells: vec![Cell {
            row_span: 1,
            col_span: 1,
            width: 40_000,
            height: TABLE_HEIGHT as u32,
            paragraphs: vec![paragraph("칸", 0)],
            ..Default::default()
        }],
        ..Default::default()
    }))];
    para
}

fn tree() -> RenderNode {
    let mut doc = Document::default();
    doc.provenance.format = SourceFormat::Hwp5;
    doc.provenance.hancom_save_major = Some(8);
    // 앞 간격 350HU, 뒤 간격 250HU(저장 값은 두 배).
    doc.doc_info.para_shapes = vec![ParaShape {
        spacing_before: 700,
        spacing_after: 500,
        line_spacing: 160,
        line_spacing_type: LineSpacingType::Percent,
        ..Default::default()
    }];
    doc.doc_info.char_shapes = vec![CharShape {
        base_size: 1000,
        ratios: [100; 7],
        relative_sizes: [100; 7],
        ..Default::default()
    }];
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
    // 문단 77~79의 줄 47763·52420·57526, 표 오프셋 1425·1874를 첫 줄 350 기준으로 옮긴 값.
    section.paragraphs = vec![
        host("1.", 350, 1425),
        host("2.", 5007, 1874),
        paragraph("3.", 10_113),
    ];
    doc.sections.push(section);
    let mut core = DocumentCore::new_empty();
    core.set_document(doc);
    core.build_page_render_tree(0).unwrap().root
}

fn collect(node: &RenderNode, lines: &mut Vec<(usize, f64)>, tables: &mut Vec<f64>) {
    match &node.node_type {
        RenderNodeType::Table(_) => {
            tables.push(node.bbox.y);
            return;
        }
        RenderNodeType::TextLine(line) => {
            if let Some(para) = line.para_index {
                lines.push((para, node.bbox.y));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, lines, tables);
    }
}

#[test]
fn docs_583_line_after_own_text_table_starts_at_the_table_box_end() {
    let (mut lines, mut tables) = (Vec::new(), Vec::new());
    collect(&tree(), &mut lines, &mut tables);
    let line = |para| lines.iter().find(|(at, _)| *at == para).unwrap().1;
    let px = |hu: i32| f64::from(hu) / 75.0;
    assert_eq!(tables.len(), 2, "{lines:?} {tables:?}");
    let bottom = px(TABLE_HEIGHT + i32::from(MARGIN));
    for para in 0..2 {
        assert!(
            (line(para + 1) - tables[para] - bottom).abs() < 0.1,
            "문단 {}의 줄이 앞 표 상자 끝과 다르다: {lines:?} {tables:?}",
            para + 1
        );
    }
    // 표 위끝 = 줄 − 앞 간격 + 세로 오프셋 + 바깥 위 여백
    let offset = tables[1] - line(1);
    assert!(
        (offset - px(1874 - 350 + i32::from(MARGIN))).abs() < 0.1,
        "표가 문단 윗변에서 재지 않았다: {offset}"
    );
}
