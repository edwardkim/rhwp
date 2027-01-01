//! 관계형. 바깥 표와 중첩 표의 높이 순서가 바뀌어도 중첩 표의 선언 폭을 유지한다.
//! 주석 갱신 2026-12-22T09:06:24+09:00. 이관 전 render_normalization.rs의 마지막 변경 2026-12-22T02:17:31+09:00 (d39b5076541942ba292a1b178eaf909e365ce210).
//! 합성 문서의 입력 폭과 정규화 결과를 대조한다. 대응하는 인쇄 원본은 없다.

use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::{TextWrap, VertRelTo};
use rhwp::model::table::{Cell, Table, TablePageBreak};
use rhwp::renderer::render_normalization::{
    RenderNormalizationOverlay, RenderPath, RenderPathEntry,
};

#[test]
fn parent_and_child_height_order_does_not_expand_absolute_child_width() {
    let document = short_rowbreak_document(1_912, 2_000, 1_000, 2_000);
    let overlay = RenderNormalizationOverlay::from_document(&document);
    let nested = nested_table_at_final_row(&document);
    assert!(overlay
        .projection_for_path(&short_rowbreak_nested_path())
        .is_none());
    assert_eq!(nested.common.width, 1_912, "원본 절대 폭 보존");
    assert_eq!(overlay.nested_table_width_scale(nested), 1.0);
    assert!(!overlay.uses_owner_content_box(nested));

    // 높이의 대소관계를 뒤집어도 자식의 절대 폭 계약은 같다.
    let long_owner = short_rowbreak_document(1_912, 2_000, 5_000, 1_000);
    let overlay = RenderNormalizationOverlay::from_document(&long_owner);
    let nested = nested_table_at_final_row(&long_owner);
    assert!(overlay
        .projection_for_path(&short_rowbreak_nested_path())
        .is_none());
    assert!(!overlay.uses_owner_content_box(nested));
}

fn short_rowbreak_document(
    source_width: u32,
    parent_width: u32,
    parent_height: u32,
    child_height: u32,
) -> Document {
    let mut nested = Table::default();
    nested.row_count = 1;
    nested.col_count = 1;
    nested.common.width = source_width;
    nested.common.height = child_height;
    nested.cells.push(Cell {
        col_span: 1,
        row_span: 1,
        width: source_width,
        paragraphs: vec![Paragraph::default()],
        ..Cell::default()
    });

    let mut host = Paragraph::default();
    host.controls.push(Control::Table(Box::new(nested)));

    let mut owner = Table::default();
    owner.row_count = 2;
    owner.col_count = 1;
    owner.page_break = TablePageBreak::RowBreak;
    owner.common.width = parent_width;
    owner.common.height = parent_height;
    owner.common.text_wrap = TextWrap::TopAndBottom;
    owner.common.vert_rel_to = VertRelTo::Para;
    owner.cells.push(Cell {
        row: 0,
        col_span: 1,
        row_span: 1,
        width: parent_width,
        paragraphs: vec![Paragraph::default()],
        ..Cell::default()
    });
    owner.cells.push(Cell {
        row: 1,
        col_span: 1,
        row_span: 1,
        width: parent_width,
        paragraphs: vec![host, Paragraph::default()],
        ..Cell::default()
    });

    let mut parent = Paragraph::default();
    parent.controls.push(Control::Table(Box::new(owner)));
    let mut section = Section::default();
    section.paragraphs.push(parent);
    let mut document = Document::default();
    document.sections.push(section);
    document
}

fn nested_table_at_final_row(document: &Document) -> &Table {
    let Control::Table(owner) = &document.sections[0].paragraphs[0].controls[0] else {
        panic!("owner table");
    };
    let Control::Table(nested) = &owner.cells[1].paragraphs[0].controls[0] else {
        panic!("nested table");
    };
    nested
}

fn short_rowbreak_nested_path() -> RenderPath {
    RenderPath {
        section_index: 0,
        parent_paragraph_index: 0,
        entries: vec![RenderPathEntry::TableCell {
            control_index: 0,
            cell_index: 1,
            paragraph_index: 0,
        }],
        target_control_index: Some(0),
    }
}
