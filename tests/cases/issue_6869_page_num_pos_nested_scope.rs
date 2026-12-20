//! #6869/#6871: 중첩 문단의 쪽번호 방출 상태와 접힌 슬롯의 축을 격리한다.
//! 합성 IR와 용인시 HWPX 실물에서 쪽 번호의 저장 범위와 글자 위치를 확인한다.
//! 실물 원본과 한컴 2020 인쇄 근거는 `mydocs/pr/assets/yongin-hwpx-page-number-roundtrip/README.md`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::model::control::{Control, PageNumberPos};
use rhwp::model::document::{Document, Section};
use rhwp::model::header_footer::Header;
use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::model::provenance::SourceFormat;
use rhwp::model::table::{Cell, Table};

fn page_num() -> Control {
    Control::PageNumberPos(PageNumberPos::default())
}

fn paragraph(controls: Vec<Control>) -> Paragraph {
    Paragraph {
        char_count: controls.len() as u32 * 8 + 1,
        controls,
        ..Default::default()
    }
}

fn table(child: Paragraph) -> Control {
    Control::Table(Box::new(Table {
        col_count: 1,
        row_count: 1,
        cells: vec![Cell {
            col_span: 1,
            row_span: 1,
            width: 20000,
            paragraphs: vec![child],
            ..Default::default()
        }],
        ..Default::default()
    }))
}

fn plain_child() -> Paragraph {
    Paragraph {
        text: "cell".into(),
        char_count: 5,
        ..Default::default()
    }
}

fn document(paragraphs: Vec<Paragraph>, format: SourceFormat) -> Document {
    let mut doc = Document::default();
    doc.provenance.format = format;
    doc.doc_info.para_shapes.push(Default::default());
    doc.doc_info.char_shapes.push(Default::default());
    doc.sections.push(Section {
        paragraphs,
        ..Default::default()
    });
    doc
}

fn section_xml(doc: &Document) -> String {
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(doc).expect("HWPX 저장");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

// descendants 전체를 세면 셀/머리말의 pageNum까지 부모 소유로 오인하므로
// 가장 가까운 문단 조상으로 개수와 위치의 소유권을 한정한다.
fn owned_values(xml: &str) -> Vec<(usize, Vec<u32>)> {
    let parsed = roxmltree::Document::parse(xml).unwrap();
    parsed
        .descendants()
        .filter(|n| n.tag_name().name() == "p")
        .map(|p| {
            let owned: Vec<_> = p
                .descendants()
                .filter(|n| n.ancestors().find(|a| a.tag_name().name() == "p") == Some(p))
                .collect();
            let count = owned
                .iter()
                .filter(|n| n.tag_name().name() == "pageNum")
                .count();
            let positions = owned
                .iter()
                .filter(|n| n.tag_name().name() == "lineseg")
                .map(|n| n.attribute("textpos").unwrap().parse().unwrap())
                .collect();
            (count, positions)
        })
        .collect()
}

fn assert_counts(paragraphs: Vec<Paragraph>, expected: &[usize]) {
    for format in [SourceFormat::Hwp5, SourceFormat::Hwpx] {
        let values = owned_values(&section_xml(&document(paragraphs.clone(), format)));
        let counts: Vec<_> = values.iter().map(|v| v.0).collect();
        assert_eq!(counts, expected, "문단 소유권: {format:?}");
    }
}

#[test]
fn parent_dedup_state_survives_plain_table_child() {
    assert_counts(
        vec![paragraph(vec![
            page_num(),
            table(plain_child()),
            page_num(),
        ])],
        &[1, 0],
    );
}

#[test]
fn child_page_num_does_not_consume_parent_first_page_num() {
    assert_counts(
        vec![paragraph(vec![
            table(paragraph(vec![page_num()])),
            page_num(),
        ])],
        &[1, 1],
    );
}

#[test]
fn sibling_paragraphs_remain_independent() {
    assert_counts(
        vec![
            paragraph(vec![page_num(), page_num()]),
            paragraph(vec![page_num()]),
        ],
        &[1, 1],
    );
}

#[test]
fn empty_child_early_return_restores_parent_state() {
    assert_counts(
        vec![paragraph(vec![
            page_num(),
            table(Paragraph::default()),
            page_num(),
        ])],
        &[1, 0],
    );
}

#[test]
fn two_nested_tables_restore_each_parent_state() {
    let child = paragraph(vec![page_num(), table(plain_child()), page_num()]);
    assert_counts(
        vec![paragraph(vec![page_num(), table(child), page_num()])],
        &[1, 1, 0],
    );
}

#[test]
fn header_paragraphs_do_not_reset_body_dedup_state() {
    let header = Control::Header(Box::new(Header {
        paragraphs: vec![plain_child()],
        ..Default::default()
    }));
    assert_counts(
        vec![paragraph(vec![page_num(), header, page_num()])],
        &[1, 0],
    );
}

fn with_boundary(mut para: Paragraph, start: u32) -> Paragraph {
    para.line_segs = [0, start]
        .into_iter()
        .map(|text_start| LineSeg {
            text_start,
            line_height: 1000,
            text_height: 1000,
            baseline_distance: 800,
            segment_width: 20000,
            tag: 393216,
            ..Default::default()
        })
        .collect();
    para
}

#[test]
fn collapsed_axes_are_local_to_parent_and_child_in_both_formats() {
    // 부모: pgnp@0, table@8, pgnp@16, table@24 -> 마지막 표는16.
    // 자식: pgnp@0, pgnp@8, table@16 -> 자식 표는8. 자식의 제거를 부모에 계상하지 않는다.
    let child = with_boundary(
        paragraph(vec![page_num(), page_num(), table(plain_child())]),
        16,
    );
    let parent = with_boundary(
        paragraph(vec![
            page_num(),
            table(child),
            page_num(),
            table(plain_child()),
        ]),
        24,
    );
    for format in [SourceFormat::Hwp5, SourceFormat::Hwpx] {
        let values = owned_values(&section_xml(&document(vec![parent.clone()], format)));
        assert_eq!(values.len(), 4);
        assert_eq!(values[0], (1, vec![0, 16]), "부모 축: {format:?}");
        assert_eq!(values[1], (1, vec![0, 8]), "자식 축: {format:?}");
        assert_eq!(values[2].0, 0);
        assert_eq!(values[3].0, 0);
    }
}

const YONGIN_LOCAL_SERVICE: &str = "samples/hwpx/yongin-city/yongin-local-service-2026.hwpx";

fn yongin_document() -> Document {
    let bytes = std::fs::read(YONGIN_LOCAL_SERVICE).expect("용인시 공개 원본");
    rhwp::parser::hwpx::parse_hwpx(&bytes).expect("용인시 원본 파싱")
}

fn yongin_title_cell(doc: &mut Document) -> &mut Paragraph {
    let Control::Table(table) = &mut doc.sections[0].paragraphs[0].controls[2] else {
        panic!("첫 쪽의 서식 제목 표");
    };
    &mut table.cells[0].paragraphs[0]
}

fn page_number_positions(para: &Paragraph) -> Vec<u8> {
    para.controls
        .iter()
        .filter_map(|control| match control {
            Control::PageNumberPos(position) => Some(position.position),
            _ => None,
        })
        .collect()
}

#[test]
fn authored_inert_hwpx_positions_preserve_character_formatting_through_save() {
    let mut original = yongin_document();
    let original_cell = yongin_title_cell(&mut original);
    assert_eq!(page_number_positions(original_cell), [0, 0, 0, 0]);
    let original_offsets = original_cell.char_offsets.clone();
    let saved = rhwp::serializer::hwpx::serialize_hwpx(&original).expect("HWPX 저장");
    let mut reopened = rhwp::parser::hwpx::parse_hwpx(&saved).expect("HWPX 다시 열기");
    let reopened_cell = yongin_title_cell(&mut reopened);
    assert_eq!(page_number_positions(reopened_cell), [0, 0, 0, 0]);
    assert_eq!(reopened_cell.char_offsets, original_offsets);
    let difference = rhwp::serializer::hwpx::roundtrip::diff_documents(&original, &reopened);
    assert!(difference.is_empty(), "{:?}", difference.differences);
}

#[test]
fn visible_positions_keep_the_duplicate_protection() {
    let mut doc = yongin_document();
    for control in &mut yongin_title_cell(&mut doc).controls {
        if let Control::PageNumberPos(position) = control {
            position.position = 4;
        }
    }
    let saved = rhwp::serializer::hwpx::serialize_hwpx(&doc).expect("HWPX 저장");
    let mut reopened = rhwp::parser::hwpx::parse_hwpx(&saved).expect("HWPX 다시 열기");
    assert_eq!(page_number_positions(yongin_title_cell(&mut reopened)), [4]);
}

#[test]
fn binary_origins_keep_the_duplicate_protection() {
    let bytes = std::fs::read(YONGIN_LOCAL_SERVICE).expect("용인시 공개 원본");
    let original = rhwp::DocumentCore::from_bytes(&bytes).expect("HWPX 원본 열기");
    let binary = original.export_hwp_native().expect("실제 HWP5 저장");
    let from_binary = rhwp::DocumentCore::from_bytes(&binary).expect("HWP5 다시 열기");
    let mut binary_doc = from_binary.document().clone();
    assert_eq!(binary_doc.provenance.format, SourceFormat::Hwp5);
    assert_eq!(
        page_number_positions(yongin_title_cell(&mut binary_doc)),
        [0, 0, 0, 0],
    );

    let saved = from_binary
        .export_hwpx_native()
        .expect("HWP5에서 HWPX로 저장");
    let mut reopened = rhwp::parser::hwpx::parse_hwpx(&saved).expect("HWPX 다시 열기");
    assert_eq!(page_number_positions(yongin_title_cell(&mut reopened)), [0]);
}

#[test]
fn hwpx_leading_none_declarations_still_collapse() {
    let doc = document(
        vec![Paragraph {
            text: "본문".into(),
            char_offsets: vec![16, 17],
            char_count: 19,
            controls: vec![page_num(), page_num()],
            ..Default::default()
        }],
        SourceFormat::Hwpx,
    );
    assert_eq!(owned_values(&section_xml(&doc))[0].0, 1);
}
