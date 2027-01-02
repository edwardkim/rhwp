//! 관계형: 글자처럼 놓인 표 셋이 한 문단에 있을 때, 셋째 표 앞의 글줄이 새 쪽 첫 줄로 저장돼 있으면 글줄과 셋째 표가 함께 그 쪽을 연다.
//! 주석 갱신: 2027-01-02T06:13:00+09:00.
//!
//! 입력: 문서 #789(한글 문서, 353쪽) 구역 9 문단 50의 저장 줄 넷과 표 높이를 옮긴 합성 문서다.
//! 원문에는 개인정보가 있어 저장소에 넣지 않는다.
//! 기준: 같은 원문을 한컴 2020(`11.0.0.9172`)으로 인쇄한 PDF 294·295쪽. 둘째 표가 294쪽을,
//! 빈 글줄과 셋째 표가 295쪽을 차지한다.
//! 측정 2027-01-02, 96 DPI, 색상 경계 보정 전 2px 실루엣, 원문 295쪽: Native 99.97%·fresh WASM 99.98%.
//! 근거: `mydocs/pr/assets/issue_685_group_line_spacing/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::model::style::{BorderFill, CharShape, ParaShape};
use rhwp::model::table::{Cell, Table};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::serializer::hwpx::serialize_hwpx;

const MARGIN: i16 = 283;
/// 세 표의 저장 높이. 표 줄의 높이는 여기에 위아래 바깥 여백을 더한 값이다.
const TABLES: [u32; 3] = [62_730, 66_643, 64_975];
/// 글줄 높이 1000과 줄 간격 600의 합. 첫째 표는 앞 문단, 셋째 표는 빈 글줄 아래에 있다.
const TEXT_ROW_STEP: i32 = 1_600;

fn row(text_start: u32, vertical_pos: i32, line_height: i32) -> LineSeg {
    LineSeg {
        text_start,
        vertical_pos,
        line_height,
        text_height: line_height,
        baseline_distance: line_height * 85 / 100,
        line_spacing: 600,
        segment_width: 48_188,
        tag: 0x0006_0000,
        ..Default::default()
    }
}

fn table(height: u32) -> Control {
    let mut table = Table {
        row_count: 1,
        col_count: 1,
        border_fill_id: 1,
        cells: vec![Cell {
            col_span: 1,
            row_span: 1,
            width: 48_190,
            height,
            border_fill_id: 1,
            paragraphs: vec![Paragraph::default()],
            ..Default::default()
        }],
        outer_margin_left: MARGIN,
        outer_margin_right: MARGIN,
        outer_margin_top: MARGIN,
        outer_margin_bottom: MARGIN,
        ..Default::default()
    };
    table.common.width = 48_190;
    table.common.height = height;
    table.common.treat_as_char = true;
    table.rebuild_grid();
    Control::Table(Box::new(table))
}

fn document() -> Document {
    let table_row = |index: usize| TABLES[index] as i32 + 2 * i32::from(MARGIN);
    let text = " ".repeat(66);
    let owner = Paragraph {
        char_count: 91,
        // 표는 글자 여덟 자리를 차지한다. 0, 9, 82번 자리에 표가 있다.
        char_offsets: [8].into_iter().chain(17..82).collect(),
        text,
        line_segs: vec![
            row(0, TEXT_ROW_STEP, table_row(0)),
            row(9, 0, table_row(1)),
            row(19, 0, 1_000),
            row(82, TEXT_ROW_STEP, table_row(2)),
        ],
        controls: TABLES.into_iter().map(table).collect(),
        ..Default::default()
    };
    let mut section = Section::default();
    section.section_def.page_def = PageDef {
        width: 59_528,
        height: 84_188,
        margin_left: 5_669,
        margin_right: 5_669,
        margin_top: 5_669,
        margin_bottom: 5_669,
        margin_header: 2_835,
        margin_footer: 2_835,
        ..Default::default()
    };
    section.paragraphs.push(Paragraph {
        text: "제목".into(),
        char_count: 3,
        char_offsets: vec![0, 1],
        line_segs: vec![row(0, 0, 1_000)],
        ..Default::default()
    });
    section.paragraphs.push(owner);
    let mut doc = Document::default();
    doc.doc_info.para_shapes = vec![ParaShape::default()];
    doc.doc_info.char_shapes = vec![CharShape {
        base_size: 1_000,
        ..Default::default()
    }];
    doc.doc_info.border_fills = vec![BorderFill::default()];
    doc.doc_properties.section_count = 1;
    doc.sections.push(section);
    doc
}

fn tables(node: &RenderNode, out: &mut Vec<(usize, f64)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        out.push((table.control_index.expect("표 번호"), node.bbox.y));
        return;
    }
    for child in &node.children {
        tables(child, out);
    }
}

fn body_top(node: &RenderNode) -> Option<f64> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox.y);
    }
    node.children.iter().find_map(body_top)
}

#[test]
fn docs_789_stored_text_row_opens_the_page_with_its_table() {
    let bytes = serialize_hwpx(&document()).expect("저장");
    let core = DocumentCore::from_bytes(&bytes).expect("다시 열기");
    let host = &core.document().sections[0].paragraphs[1];
    assert_eq!(host.line_segs.len(), 4, "저장 줄이 보존돼야 한다");
    assert_eq!(core.page_count(), 3);

    for page in 0..3 {
        let tree = core.build_page_render_tree(page).expect("쪽");
        let mut placed = Vec::new();
        tables(&tree.root, &mut placed);
        let [(control, y)] = placed[..] else {
            panic!("{page}: 쪽마다 표 하나여야 한다: {placed:?}");
        };
        assert_eq!(control, page as usize);
        // 둘째 표는 쪽 맨 위에서, 첫째·셋째 표는 글줄 아래에서 시작한다.
        let above = if page == 1 { 0 } else { TEXT_ROW_STEP };
        let expected =
            body_top(&tree.root).expect("본문") + f64::from(above + i32::from(MARGIN)) / 75.0;
        assert!((y - expected).abs() <= 1.0, "{page}: {y} / {expected}");
    }
}
