//! 관계형·고정형. 인라인 이동의 글자·서식·슬롯·소유 주소·저장 계약.
//! 주석 갱신 2026-12-30 03:51 KST. 직전 파일 변경 2026-12-25 02:11:33 KST (4b3e766fad1b6dcb47dc02f10bcbf48a1934a97b).
//! #10426 본문 표의 칸 삽입(E_body_to_cell) 선행 검증. 2026-12-25, 한컴 2024 Print,
//! 96 DPI, 2px 이웃 raw 실루엣, 전 1쪽 최저 Native Skia 100.00%, fresh WASM Canvas2D 100.00%.
//! 근거 mydocs/pr/assets/oldest-batch34-20261225/10426/analysis.md.
//! 복귀 및 재삽입은 한글의 이동 전·후 저장본과 비교한다. 시각 검증과 별도로
//! 외곽 표의 선언 높이, 표를 품은 줄의 높이, 뒤 문단 위치를 확인한다.
//! 2026-12-30 한글 2020 및 2024 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! s26-dragout-E_body_to_cell-2020 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! s26-dragout-E_body_to_cell-after 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! s26-dragout-E_body_to_cell-after-2020 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/10426/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/10426.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    document_core::{
        inline_control::{InlineControlAddress, InlineControlCaret, InlineControlOwner},
        DocumentCore,
    },
    model::{
        control::{Control, Equation, Field, FieldType},
        paragraph::{CharShapeRef, FieldRange, MarkpenMark, Paragraph, RangeTag, TitleMark},
        shape::{
            ChartShape, ChartType, CommonObjAttr, DataSeries, DrawingObjAttr, RectangleShape,
            ShapeObject, TextBox,
        },
        table::{Cell, Table},
    },
};

mod fixture_support {
    include!("../support/inline_control_move_contract.rs");
}
use fixture_support::{body, caret, chart_content, source};

fn equation(id: u32) -> Control {
    Control::Equation(Box::new(Equation {
        common: CommonObjAttr {
            treat_as_char: true,
            width: 1000,
            height: 1000,
            instance_id: id,
            ..Default::default()
        },
        script: format!("{id}"),
        font_size: 1000,
        ..Default::default()
    }))
}
fn paragraph(text: &str, items: Vec<(usize, Control)>) -> Paragraph {
    let mut offset = 0;
    let mut offsets = vec![];
    for (i, ch) in text.chars().enumerate() {
        offset += 8 * items.iter().filter(|(position, _)| *position == i).count() as u32;
        offsets.push(offset);
        offset += if ch == '\t' { 8 } else { ch.len_utf16() as u32 };
    }
    offset += 8 * items
        .iter()
        .filter(|(position, _)| *position == text.chars().count())
        .count() as u32;
    Paragraph {
        text: text.into(),
        char_offsets: offsets,
        char_count: offset + 1,
        controls: items.into_iter().map(|(_, control)| control).collect(),
        char_shapes: vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }],
        has_para_text: true,
        ..Default::default()
    }
}
fn core(paragraphs: Vec<Paragraph>) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    while doc.doc_info.char_shapes.len() < 3 {
        doc.doc_info
            .char_shapes
            .push(doc.doc_info.char_shapes[0].clone());
    }
    doc.sections[0].paragraphs = paragraphs;
    doc.sections[0].raw_stream = None;
    core.set_document(doc);
    core
}
fn object_ids(para: &Paragraph) -> Vec<u32> {
    para.controls
        .iter()
        .filter_map(|control| match control {
            Control::Equation(eq) => Some(eq.common.instance_id),
            _ => None,
        })
        .collect()
}
fn text_styles(para: &Paragraph) -> Vec<u32> {
    para.char_offsets
        .iter()
        .map(|offset| {
            para.char_shapes
                .iter()
                .rfind(|run| run.start_pos <= *offset)
                .unwrap()
                .char_shape_id
        })
        .collect()
}
fn unchanged(core: &mut DocumentCore, source: &InlineControlAddress, dest: &InlineControlCaret) {
    let before = format!("{:?}", core.document());
    let events = core.serialize_event_log();
    assert!(core.move_inline_control_native(source, dest).is_err());
    assert_eq!(format!("{:?}", core.document()), before);
    assert_eq!(core.serialize_event_log(), events);
}

#[test]
fn same_paragraph_forward_and_back_preserve_unicode_order_styles_data_and_undo() {
    let mut p = paragraph("가😀나\t다", vec![(1, equation(41)), (3, equation(42))]);
    p.ctrl_data_records = vec![Some(vec![4, 1, 7, 9]), Some(vec![4, 2, 7, 9])];
    p.char_shapes = vec![
        CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        },
        CharShapeRef {
            start_pos: 1,
            char_shape_id: 1,
        },
        CharShapeRef {
            start_pos: 9,
            char_shape_id: 2,
        },
        CharShapeRef {
            start_pos: 12,
            char_shape_id: 0,
        },
    ];
    p.range_tags = vec![RangeTag {
        start: 1,
        end: 9,
        tag: 5,
    }];
    let mut core = core(vec![p]);
    let original = core.document().sections[0].paragraphs[0].clone();
    let snapshot = core.save_snapshot_native();
    let result = core
        .move_inline_control_native(&source(body(0), 0), &caret(body(0), 7))
        .unwrap();
    assert!(result.changed);
    assert_eq!(result.address.control_index, 1);
    assert_eq!(result.char_offset, 6);
    let p = &core.document().sections[0].paragraphs[0];
    assert_eq!(p.text, original.text);
    assert_eq!(p.char_offsets, vec![0, 1, 3, 12, 20]);
    assert_eq!(object_ids(p), vec![42, 41]);
    assert_eq!(text_styles(p), text_styles(&original));
    assert_eq!(
        p.ctrl_data_records,
        vec![Some(vec![4, 2, 7, 9]), Some(vec![4, 1, 7, 9])]
    );
    assert!(p
        .range_tags
        .iter()
        .any(|tag| tag.start == 21 && tag.end == 29 && tag.tag == 5));
    core.move_inline_control_native(&result.address, &caret(body(0), 1))
        .unwrap();
    let p = &core.document().sections[0].paragraphs[0];
    assert_eq!(p.char_offsets, original.char_offsets);
    assert_eq!(object_ids(p), vec![41, 42]);
    assert_eq!(text_styles(p), text_styles(&original));
    core.restore_snapshot_native(snapshot).unwrap();
    assert_eq!(
        core.document().sections[0].paragraphs[0].char_offsets,
        original.char_offsets
    );
}

#[test]
fn adjacent_objects_have_distinct_before_after_carets_and_no_op_emits_nothing() {
    let mut core = core(vec![paragraph(
        "ab",
        vec![(1, equation(41)), (1, equation(42)), (1, equation(43))],
    )]);
    for offset in [2, 3] {
        let before = format!("{:?}", core.document());
        let events = core.serialize_event_log();
        assert!(
            !core
                .move_inline_control_native(&source(body(0), 1), &caret(body(0), offset))
                .unwrap()
                .changed
        );
        assert_eq!(format!("{:?}", core.document()), before);
        assert_eq!(core.serialize_event_log(), events);
    }
    core.move_inline_control_native(&source(body(0), 2), &caret(body(0), 2))
        .unwrap();
    assert_eq!(
        object_ids(&core.document().sections[0].paragraphs[0]),
        vec![41, 43, 42]
    );
}

#[test]
fn cross_paragraph_move_keeps_paragraphs_and_both_save_formats() {
    let mut core = core(vec![
        paragraph("앞뒤", vec![(1, equation(41))]),
        paragraph("ABC", vec![(2, equation(42))]),
    ]);
    let result = core
        .move_inline_control_native(&source(body(0), 0), &caret(body(1), 1))
        .unwrap();
    assert_eq!(result.address, source(body(1), 0));
    assert_eq!(core.document().sections[0].paragraphs.len(), 2);
    assert_eq!(
        core.document().sections[0].paragraphs[0].char_offsets,
        vec![0, 1]
    );
    assert_eq!(
        core.document().sections[0].paragraphs[1].char_offsets,
        vec![0, 9, 18]
    );
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.document().sections[0].paragraphs.len(), 2);
        let p = &reopened.document().sections[0].paragraphs;
        assert_eq!((&p[0].text, &p[1].text), (&"앞뒤".into(), &"ABC".into()));
        assert!(object_ids(&p[0]).is_empty());
        assert_eq!(object_ids(&p[1]), vec![41, 42]);
        assert_eq!(p[1].control_text_positions(), vec![1, 2]);
    }
}

#[test]
fn moving_after_a_trailing_auto_number_preserves_its_placeholder_and_both_save_formats() {
    for prefix in ["", "가나다"] {
        let mut core = core(vec![
            paragraph("앞뒤", vec![(1, equation(41))]),
            paragraph(prefix, vec![]),
        ]);
        let offset = prefix.chars().count();
        core.insert_auto_number_at_cursor(0, 1, offset, "page")
            .unwrap();
        let mut core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        let source_index = core.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .position(|control| matches!(control, Control::Equation(_)))
            .unwrap();
        let before = core.document().sections[0].paragraphs[1].clone();
        assert_eq!(before.text, format!("{prefix} "));
        let result = core
            .move_inline_control_native(&source(body(0), source_index), &caret(body(1), offset + 1))
            .unwrap();
        assert_eq!(result.address, source(body(1), before.controls.len()));
        assert_eq!(result.char_offset, offset + 1);
        for bytes in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&bytes).unwrap();
            let paragraphs = &reopened.document().sections[0].paragraphs;
            let target = &paragraphs[1];
            assert_eq!(target.text, before.text);
            assert_eq!(target.char_offsets, before.char_offsets);
            assert_eq!(target.char_count, before.char_count + 8);
            assert_eq!(object_ids(target), vec![41]);
            assert_eq!(target.controls.len(), before.controls.len() + 1);
            assert!(matches!(target.controls[0], Control::AutoNumber(_)));
            assert!(matches!(target.controls.last(), Some(Control::Equation(_))));
            assert!(object_ids(&paragraphs[0]).is_empty());
        }
    }
}

#[test]
fn zero_length_field_slot_is_removed_exactly_and_field_indices_and_marks_survive() {
    let field = Control::Field(Field {
        field_type: FieldType::ClickHere,
        field_id: 71,
        ctrl_id: rhwp::parser::tags::FIELD_CLICKHERE,
        command: Field::build_clickhere_command("안내", ""),
        properties: 1 << 15,
        ..Default::default()
    });
    let mut p = paragraph(
        "ABC",
        vec![(1, field), (1, equation(41)), (2, equation(42))],
    );
    // B 앞은 BEGIN/개체/END, C 앞은 제목 표식/두 번째 개체다.
    p.char_offsets = vec![0, 25, 42];
    p.char_count = 44;
    p.field_ranges = vec![FieldRange {
        start_char_idx: 1,
        end_char_idx: 1,
        control_idx: 0,
        inner_slot_count: 1,
        end_field_id: 91,
    }];
    p.title_marks = vec![TitleMark {
        char_idx: 2,
        ignore: false,
    }];
    p.ctrl_data_records = vec![Some(vec![1]), Some(vec![2]), Some(vec![3])];
    let mut core = core(vec![paragraph("서문", vec![]), p, paragraph("XY", vec![])]);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let baseline = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(
            baseline.document().sections[0].paragraphs[1]
                .field_ranges
                .len(),
            1
        );
    }
    core.move_inline_control_native(&source(body(1), 1), &caret(body(2), 1))
        .unwrap();
    let p = &core.document().sections[0].paragraphs[1];
    assert_eq!(p.text, "ABC");
    assert_eq!(p.char_offsets, vec![0, 17, 34]);
    assert_eq!(p.field_ranges[0].inner_slot_count, 0);
    assert_eq!(p.field_ranges[0].end_field_id, 91);
    assert_eq!(
        p.title_marks,
        vec![TitleMark {
            char_idx: 2,
            ignore: false
        }]
    );
    assert_eq!(p.ctrl_data_records, vec![Some(vec![1]), Some(vec![3])]);
    assert_eq!(object_ids(p), vec![42]);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let p = &reopened.document().sections[0].paragraphs[1];
        assert_eq!(p.text, "ABC");
        assert_eq!(p.field_ranges.len(), 1, "저장된 컨트롤: {:?}", p.controls);
        assert_eq!(p.field_ranges[0].inner_slot_count, 0);
        assert_eq!(
            object_ids(&reopened.document().sections[0].paragraphs[2]),
            vec![41]
        );
    }
}

fn table(child: Paragraph) -> Control {
    Control::Table(Box::new(Table {
        common: CommonObjAttr {
            treat_as_char: true,
            width: 5000,
            height: 3000,
            instance_id: 90,
            ..Default::default()
        },
        row_count: 1,
        col_count: 1,
        cells: vec![Cell {
            width: 5000,
            height: 3000,
            paragraphs: vec![child],
            ..Default::default()
        }],
        ..Default::default()
    }))
}

#[test]
fn moving_an_inline_table_into_a_cell_updates_height_and_following_lines() {
    let mut inner = table(paragraph("안쪽", vec![]));
    let Control::Table(nested) = &mut inner else {
        unreachable!()
    };
    nested.common.height = 6000;
    nested.cells[0].height = 6000;
    nested.cells[0].row_span = 1;
    nested.cells[0].col_span = 1;
    nested.row_sizes = vec![1];
    nested.rebuild_grid();
    let mut first = paragraph("", vec![(0, inner)]);
    first.line_segs = vec![rhwp::model::paragraph::LineSeg {
        line_height: 6000,
        line_spacing: 600,
        ..Default::default()
    }];
    let mut receiver = paragraph("", vec![(0, table(paragraph("", vec![])))]);
    let Control::Table(outer) = &mut receiver.controls[0] else {
        unreachable!()
    };
    outer.cells[0].row_span = 1;
    outer.cells[0].col_span = 1;
    outer.row_sizes = vec![1];
    outer.rebuild_grid();
    receiver.line_segs = vec![rhwp::model::paragraph::LineSeg {
        vertical_pos: 6600,
        line_height: 3000,
        line_spacing: 600,
        ..Default::default()
    }];
    let mut tail = paragraph("뒤 문단", vec![]);
    tail.line_segs = vec![rhwp::model::paragraph::LineSeg {
        vertical_pos: 10200,
        line_height: 1000,
        ..Default::default()
    }];
    let mut core = core(vec![first, receiver, tail]);
    let dest = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 1,
        cell_path: vec![(0, 0, 0)],
    };
    core.move_inline_control_native(&source(body(0), 0), &caret(dest, 0))
        .unwrap();
    let saved = core.export_hwpx_native().unwrap();
    let reopened = DocumentCore::from_bytes(&saved).unwrap();
    for doc in [&core, &reopened] {
        let paragraphs = &doc.document().sections[0].paragraphs;
        assert!(!paragraphs[0]
            .controls
            .iter()
            .any(|control| matches!(control, Control::Table(_))));
        let Control::Table(outer) = &paragraphs[1].controls[0] else {
            panic!()
        };
        assert!(outer.common.height >= 6000, "{}", outer.common.height);
        let Control::Table(moved) = &outer.cells[0].paragraphs[0].controls[0] else {
            panic!()
        };
        assert_eq!(moved.common.height, 6000);
        let end = |i: usize| {
            let row = &paragraphs[i].line_segs[0];
            row.vertical_pos + row.line_height + row.line_spacing
        };
        assert_eq!(paragraphs[1].line_segs[0].vertical_pos, end(0));
        assert_eq!(paragraphs[2].line_segs[0].vertical_pos, end(1));
    }
}

#[test]
fn moving_table_out_and_back_restores_both_saved_heights() {
    // #10426. 반대 방향 끌기는 Undo와 달리 새 편집이다. 두 한글 저장본과 직접 대조한다.
    fn geometry(doc: &DocumentCore) -> (u32, i32, i32, usize, usize) {
        let paragraphs = &doc.document().sections[0].paragraphs;
        let Control::Table(outer) = &paragraphs[2].controls[0] else {
            panic!("받는 표가 사라짐");
        };
        let tables = |p: &Paragraph| {
            p.controls
                .iter()
                .filter(|c| matches!(c, Control::Table(_)))
                .count()
        };
        let cell_para = &outer.cells[3].paragraphs[0];
        assert_eq!(cell_para.text, "이22");
        (
            outer.common.height,
            paragraphs[2].line_segs[0].line_height,
            paragraphs[3].line_segs[0].vertical_pos,
            tables(&paragraphs[0]),
            tables(cell_para),
        )
    }
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10426/s26-dragout-E_body_to_cell.hwpx"
    ))
    .unwrap();
    let inserted = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10426/s26-dragout-E_body_to_cell-after.hwpx"
    ))
    .unwrap();
    let before = geometry(&doc);
    let after = geometry(&inserted);
    assert!(after.0 > before.0);
    let cell = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 2,
        cell_path: vec![(0, 3, 0)],
    };
    let mut address = source(body(0), 2);
    for _ in 0..2 {
        for (target, expected) in [(cell.clone(), after), (body(0), before)] {
            let moved = doc
                .move_inline_control_native(&address, &caret(target.clone(), 0))
                .unwrap();
            assert!(moved.changed);
            address = moved.address;
            assert_eq!(address.owner, target);
            assert_eq!(geometry(&doc), expected);
            for hwpx in [false, true] {
                let reopen = |core: &DocumentCore| {
                    let bytes = if hwpx {
                        core.export_hwpx_native()
                    } else {
                        core.export_hwp_native()
                    }
                    .unwrap();
                    DocumentCore::from_bytes(&bytes).unwrap()
                };
                let reopened = reopen(&doc);
                assert_eq!(geometry(&reopened), expected);
                assert_eq!(geometry(&reopen(&reopened)), expected);
            }
        }
    }
}

#[test]
fn moving_a_nested_table_before_its_owner_tracks_the_shifted_outer_table() {
    fn table_size(doc: &DocumentCore, index: usize) -> (u32, u32) {
        let Control::Table(table) = &doc.document().sections[0].paragraphs[2].controls[index]
        else {
            panic!("바깥 표가 사라짐");
        };
        (table.common.width, table.common.height)
    }
    let original = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10426/s26-dragout-E_body_to_cell.hwpx"
    ))
    .unwrap();
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10426/s26-dragout-E_body_to_cell-after.hwpx"
    ))
    .unwrap();
    let inserted = table_size(&doc, 0);
    let cell = |index| InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 2,
        cell_path: vec![(index, 3, 0)],
    };
    let out = doc
        .move_inline_control_native(&source(cell(0), 0), &caret(body(2), 0))
        .unwrap();
    assert_eq!(out.address, source(body(2), 0));
    assert_eq!(table_size(&doc, 1), table_size(&original, 0));
    let back = doc
        .move_inline_control_native(&out.address, &caret(cell(1), 0))
        .unwrap();
    assert_eq!(back.address, source(cell(0), 0));
    assert_eq!(table_size(&doc, 0), inserted);
}

#[test]
fn target_sibling_path_reindexes_after_source_removal_and_own_descendant_is_rejected() {
    let mut core = core(vec![paragraph(
        "",
        vec![(0, equation(41)), (0, table(paragraph("셀", vec![])))],
    )]);
    let old_owner = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 0,
        cell_path: vec![(1, 0, 0)],
    };
    let result = core
        .move_inline_control_native(&source(body(0), 0), &caret(old_owner, 1))
        .unwrap();
    assert_eq!(
        result.address.owner,
        InlineControlOwner::Body {
            section_index: 0,
            paragraph_index: 0,
            cell_path: vec![(0, 0, 0)]
        }
    );
    let Control::Table(table) = &core.document().sections[0].paragraphs[0].controls[0] else {
        panic!()
    };
    assert_eq!(table.cells[0].paragraphs[0].text, "셀");
    assert_eq!(object_ids(&table.cells[0].paragraphs[0]), vec![41]);
    unchanged(
        &mut core,
        &source(body(0), 0),
        &caret(result.address.owner, 0),
    );
}

#[test]
fn protected_cells_distribution_invalid_control_and_invalid_caret_are_atomic() {
    let mut core = core(vec![
        paragraph("앞뒤", vec![(1, equation(41))]),
        paragraph("", vec![(0, table(paragraph("셀", vec![])))]),
    ]);
    let cell_owner = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 1,
        cell_path: vec![(0, 0, 0)],
    };
    let Control::Table(table) = &mut core.document_mut().sections[0].paragraphs[1].controls[0]
    else {
        panic!()
    };
    table.cells[0].set_cell_protect(true);
    unchanged(&mut core, &source(body(0), 0), &caret(cell_owner, 0));
    unchanged(&mut core, &source(body(0), 9), &caret(body(1), 0));
    unchanged(&mut core, &source(body(0), 0), &caret(body(1), 900));
    core.document_mut().header.distribution = true;
    unchanged(&mut core, &source(body(0), 0), &caret(body(1), 0));
}

#[test]
fn header_and_note_destinations_return_existing_owner_forms() {
    let mut core = core(vec![paragraph(
        "앞뒤",
        vec![(1, equation(41)), (1, equation(42))],
    )]);
    core.create_header_footer_native(0, true, 0).unwrap();
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머리말")
        .unwrap();
    let header = InlineControlOwner::HeaderFooter {
        section_index: 0,
        is_header: true,
        apply_to: 0,
        paragraph_index: 0,
        cell_path: vec![],
    };
    let moved = core
        .move_inline_control_native(&source(body(0), 0), &caret(header.clone(), 1))
        .unwrap();
    assert_eq!(moved.address.owner, header);
    core.move_inline_control_native(&moved.address, &caret(body(0), 0))
        .unwrap();
    core.insert_footnote_native(0, 0, 0).unwrap();
    let ci = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| matches!(c, Control::Footnote(_)))
        .unwrap();
    let note = InlineControlOwner::Note {
        section_index: 0,
        parent_paragraph_index: 0,
        note_control_index: ci,
        paragraph_index: 0,
        cell_path: vec![],
    };
    let ei = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| matches!(c, Control::Equation(_)))
        .unwrap();
    let moved = core
        .move_inline_control_native(&source(body(0), ei), &caret(note.clone(), 0))
        .unwrap();
    let InlineControlOwner::Note {
        note_control_index, ..
    } = moved.address.owner
    else {
        panic!()
    };
    assert_eq!(note_control_index, ci - usize::from(ei < ci));
    core.move_inline_control_native(&moved.address, &caret(body(0), 0))
        .unwrap();
}

#[test]
fn picture_binary_identity_and_control_metadata_survive_cross_owner_move() {
    let bytes = include_bytes!("../../assets/logo/logo-16.png");
    let mut core = core(vec![paragraph("앞뒤", vec![]), paragraph("ABC", vec![])]);
    core.insert_picture_native(
        0,
        0,
        1,
        &[],
        bytes,
        1500,
        1500,
        16,
        16,
        "png",
        "그림",
        None,
        None,
    )
    .unwrap();
    let ci = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| matches!(c, Control::Picture(_)))
        .unwrap();
    let Control::Picture(picture) = &mut core.document_mut().sections[0].paragraphs[0].controls[ci]
    else {
        panic!()
    };
    picture.common.treat_as_char = true;
    picture.common.instance_id = 771;
    picture.href = Some("https://example.org/그림".into());
    let original =
        serde_json::to_value(&core.document().sections[0].paragraphs[0].controls[ci]).unwrap();
    let id = core.document().bin_data_content[0].id;
    let baseline_hrefs: Vec<_> = [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ]
    .into_iter()
    .map(|bytes| {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        reopened.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .find_map(|control| {
                if let Control::Picture(picture) = control {
                    Some(picture.href.clone())
                } else {
                    None
                }
            })
            .unwrap()
    })
    .collect();
    let moved = core
        .move_inline_control_native(&source(body(0), ci), &caret(body(1), 1))
        .unwrap();
    assert_eq!(
        serde_json::to_value(
            &core.document().sections[0].paragraphs[1].controls[moved.address.control_index]
        )
        .unwrap(),
        original
    );
    assert_eq!(core.document().bin_data_content[0].id, id);
    assert_eq!(core.document().bin_data_content[0].data.load(), bytes);
    for (bytes, baseline_href) in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ]
    .into_iter()
    .zip(baseline_hrefs)
    {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(
            reopened.document().bin_data_content[0].data.load(),
            include_bytes!("../../assets/logo/logo-16.png")
        );
        let Control::Picture(picture) = &reopened.document().sections[0].paragraphs[1].controls[0]
        else {
            panic!()
        };
        assert_eq!(picture.image_attr.bin_data_id, id);
        assert_eq!(picture.common.instance_id, 771);
        assert_eq!(picture.href, baseline_href);
    }
}

#[test]
fn moving_out_of_a_cell_updates_its_owner_after_insertion_before_the_parent() {
    let mut core = core(vec![paragraph(
        "",
        vec![(0, table(paragraph("셀", vec![(1, equation(41))])))],
    )]);
    let owner = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 0,
        cell_path: vec![(0, 0, 0)],
    };
    let moved = core
        .move_inline_control_native(&source(owner, 0), &caret(body(0), 0))
        .unwrap();
    assert_eq!(moved.address, source(body(0), 0));
    let Control::Table(table) = &core.document().sections[0].paragraphs[0].controls[1] else {
        panic!()
    };
    assert_eq!(table.cells[0].paragraphs[0].text, "셀");
    assert!(table.cells[0].paragraphs[0].controls.is_empty());
}

#[test]
fn locked_object_and_locked_parent_reject_without_mutation() {
    let mut core = core(vec![
        paragraph("앞뒤", vec![(1, equation(41))]),
        paragraph("", vec![(0, table(paragraph("셀", vec![])))]),
    ]);
    let Control::Equation(eq) = &mut core.document_mut().sections[0].paragraphs[0].controls[0]
    else {
        panic!()
    };
    eq.common.locked = true;
    unchanged(&mut core, &source(body(0), 0), &caret(body(1), 0));
    let Control::Equation(eq) = &mut core.document_mut().sections[0].paragraphs[0].controls[0]
    else {
        panic!()
    };
    eq.common.locked = false;
    let Control::Table(table) = &mut core.document_mut().sections[0].paragraphs[1].controls[0]
    else {
        panic!()
    };
    table.common.locked = true;
    let owner = InlineControlOwner::Body {
        section_index: 0,
        paragraph_index: 1,
        cell_path: vec![(0, 0, 0)],
    };
    unchanged(&mut core, &source(body(0), 0), &caret(owner, 0));
}

#[test]
fn markpen_object_ranges_move_between_paragraphs_and_preserve_unpaired_metadata() {
    let mut p = paragraph("AB", vec![(1, equation(41))]);
    p.markpen_marks = vec![
        MarkpenMark {
            char_idx: 1,
            color: Some("#FF0000".into()),
            utf16_pos: Some(1),
        },
        MarkpenMark {
            char_idx: 1,
            color: None,
            utf16_pos: Some(9),
        },
        MarkpenMark {
            char_idx: 2,
            color: Some("unknown".into()),
            utf16_pos: Some(10),
        },
    ];
    p.range_tags.push(RangeTag {
        start: 10,
        end: 10,
        tag: 5,
    });
    let mut core = core(vec![paragraph("서문", vec![]), p, paragraph("XY", vec![])]);
    core.move_inline_control_native(&source(body(1), 0), &caret(body(2), 1))
        .unwrap();
    let p = &core.document().sections[0].paragraphs;
    assert_eq!(p[1].markpen_marks.len(), 1);
    assert_eq!(p[1].markpen_marks[0].color.as_deref(), Some("unknown"));
    assert_eq!(p[1].markpen_marks[0].utf16_pos, Some(2));
    assert!(p[1]
        .range_tags
        .iter()
        .any(|tag| tag.start == 2 && tag.end == 2 && tag.tag == 5));
    assert_eq!(p[2].markpen_marks.len(), 2);
    assert_eq!(
        p[2].markpen_marks
            .iter()
            .map(|mark| mark.utf16_pos)
            .collect::<Vec<_>>(),
        vec![Some(1), Some(9)]
    );
    assert_eq!(p[2].markpen_marks[0].color.as_deref(), Some("#FF0000"));
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let p = &reopened.document().sections[0].paragraphs[2];
        assert_eq!(p.markpen_marks.len(), 2);
        assert_eq!(p.markpen_marks[0].color.as_deref(), Some("#FF0000"));
        assert_eq!(p.markpen_marks[0].utf16_pos, Some(1));
        assert_eq!(p.markpen_marks[1].utf16_pos, Some(9));
    }
}

#[test]
fn nonempty_field_insertion_keeps_object_inside_after_text_is_deleted() {
    let field = Control::Field(Field {
        field_type: FieldType::ClickHere,
        field_id: 71,
        ctrl_id: rhwp::parser::tags::FIELD_CLICKHERE,
        command: Field::build_clickhere_command("안내", ""),
        properties: 1 << 15,
        ..Default::default()
    });
    let mut p = paragraph("AB", vec![(0, field)]);
    p.char_count += 8;
    p.field_ranges = vec![FieldRange {
        start_char_idx: 0,
        end_char_idx: 2,
        control_idx: 0,
        inner_slot_count: 0,
        end_field_id: 71,
    }];
    let mut core = core(vec![
        paragraph("서문", vec![]),
        paragraph("", vec![(0, equation(41))]),
        p,
    ]);
    core.move_inline_control_native(&source(body(1), 0), &caret(body(2), 1))
        .unwrap();
    let p = &mut core.document_mut().sections[0].paragraphs[2];
    assert_eq!(p.field_ranges[0].inner_slot_count, 1);
    p.delete_text_at(0, 2);
    assert_eq!(
        (
            p.field_ranges[0].start_char_idx,
            p.field_ranges[0].end_char_idx
        ),
        (0, 0)
    );
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let p = &reopened.document().sections[0].paragraphs[2];
        assert_eq!(p.field_ranges.len(), 1);
        assert_eq!(p.field_ranges[0].inner_slot_count, 1);
        assert_eq!(object_ids(p), vec![41]);
    }
}

#[test]
fn nested_markpen_colors_keep_outer_inner_order_when_moved() {
    let mut p = paragraph("AB", vec![(1, equation(41))]);
    p.markpen_marks = vec![
        MarkpenMark {
            char_idx: 1,
            color: Some("#FF0000".into()),
            utf16_pos: Some(1),
        },
        MarkpenMark {
            char_idx: 1,
            color: Some("#0000FF".into()),
            utf16_pos: Some(2),
        },
        MarkpenMark {
            char_idx: 1,
            color: None,
            utf16_pos: Some(8),
        },
        MarkpenMark {
            char_idx: 1,
            color: None,
            utf16_pos: Some(9),
        },
    ];
    let mut core = core(vec![p, paragraph("XY", vec![])]);
    core.move_inline_control_native(&source(body(0), 0), &caret(body(1), 1))
        .unwrap();
    let p = &core.document().sections[0].paragraphs[1];
    assert_eq!(
        p.markpen_marks
            .iter()
            .map(|mark| mark.color.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("#FF0000"), Some("#0000FF"), None, None]
    );
    assert_eq!(
        p.markpen_marks
            .iter()
            .map(|mark| mark.utf16_pos)
            .collect::<Vec<_>>(),
        vec![Some(1), Some(2), Some(8), Some(9)]
    );
}

#[test]
fn table_shape_textbox_and_chart_payloads_are_moved_without_recreation() {
    let common = |id| CommonObjAttr {
        treat_as_char: true,
        width: 3000,
        height: 2000,
        instance_id: id,
        ..Default::default()
    };
    let rect = Control::Shape(Box::new(ShapeObject::Rectangle(RectangleShape {
        common: common(101),
        x_coords: [0, 3000, 3000, 0],
        y_coords: [0, 0, 2000, 2000],
        ..Default::default()
    })));
    let textbox = Control::Shape(Box::new(ShapeObject::Rectangle(RectangleShape {
        common: common(102),
        drawing: DrawingObjAttr {
            text_box: Some(TextBox {
                paragraphs: vec![paragraph("글상자 내용", vec![])],
                ..Default::default()
            }),
            ..Default::default()
        },
        x_coords: [0, 3000, 3000, 0],
        y_coords: [0, 0, 2000, 2000],
        ..Default::default()
    })));
    let chart = Control::Shape(Box::new(ShapeObject::Chart(Box::new(ChartShape {
        common: common(103),
        chart_type: ChartType::Column,
        title: Some("차트 내용".into()),
        series: vec![DataSeries {
            name: "값".into(),
            values: vec![2., 3.],
            categories: vec!["A".into(), "B".into()],
            color: Some(0xff0000),
        }],
        raw_chart_data: vec![1, 2, 3, 4, 5],
        ..Default::default()
    }))));
    let objects = vec![table(paragraph("표 내용", vec![])), rect, textbox, chart];
    for control in objects {
        let original = serde_json::to_value(&control).unwrap();
        let mut core = core(vec![
            paragraph("AB", vec![(1, control)]),
            paragraph("XY", vec![]),
        ]);
        let result = core
            .move_inline_control_native(&source(body(0), 0), &caret(body(1), 1))
            .unwrap();
        assert_eq!(result.address, source(body(1), 0));
        assert_eq!(
            serde_json::to_value(&core.document().sections[0].paragraphs[1].controls[0]).unwrap(),
            original
        );
        assert_eq!(core.document().sections[0].paragraphs[0].text, "AB");
        assert_eq!(core.document().sections[0].paragraphs[1].text, "XY");
        core.move_inline_control_native(&result.address, &caret(body(0), 1))
            .unwrap();
        assert_eq!(
            serde_json::to_value(&core.document().sections[0].paragraphs[0].controls[0]).unwrap(),
            original
        );
    }
}

#[test]
fn actual_ooxml_chart_keeps_control_and_binary_payloads_after_move_and_save() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/chart/세로막대형/묶은세로막대형.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let (pi, ci) = core.document().sections[0].paragraphs.iter().enumerate().find_map(|(pi, p)| {
        p.controls.iter().position(|control| matches!(control, Control::Shape(shape) if matches!(shape.as_ref(), ShapeObject::Chart(_) | ShapeObject::Ole(_)))).map(|ci| (pi, ci))
    }).unwrap();
    let Control::Shape(shape) = &mut core.document_mut().sections[0].paragraphs[pi].controls[ci]
    else {
        panic!()
    };
    shape.common_mut().treat_as_char = true;
    shape.common_mut().attr |= 1;
    let original =
        serde_json::to_value(&core.document().sections[0].paragraphs[pi].controls[ci]).unwrap();
    let data: Vec<_> = core
        .document()
        .bin_data_content
        .iter()
        .map(|bin| (bin.id, bin.extension.clone(), bin.data.load()))
        .collect();
    let target = core.document().sections[0].paragraphs.len();
    core.document_mut().sections[0]
        .paragraphs
        .push(paragraph("앞뒤", vec![]));
    let saved_data: Vec<_> = [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ]
    .into_iter()
    .map(|bytes| {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        reopened
            .document()
            .bin_data_content
            .iter()
            .map(|bin| (bin.id, bin.extension.clone(), bin.data.load()))
            .collect::<Vec<_>>()
    })
    .collect();
    let moved = core
        .move_inline_control_native(&source(body(pi), ci), &caret(body(target), 1))
        .unwrap();
    assert_eq!(
        serde_json::to_value(
            &core.document().sections[0].paragraphs[target].controls[moved.address.control_index]
        )
        .unwrap(),
        original
    );
    assert_eq!(
        core.document()
            .bin_data_content
            .iter()
            .map(|bin| (bin.id, bin.extension.clone(), bin.data.load()))
            .collect::<Vec<_>>(),
        data
    );
    for (bytes, baseline_data) in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ]
    .into_iter()
    .zip(saved_data)
    {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert!(reopened.document().sections[0].paragraphs[target].controls.iter().any(|control| matches!(control, Control::Shape(shape) if matches!(shape.as_ref(), ShapeObject::Chart(_) | ShapeObject::Ole(_)))));
        assert_eq!(
            reopened
                .document()
                .bin_data_content
                .iter()
                .map(|bin| (bin.id, bin.extension.clone(), bin.data.load()))
                .collect::<Vec<_>>(),
            baseline_data
        );
    }
}

#[test]
fn public_hwp_export_preserves_inline_chart_with_and_without_move() {
    let bytes = include_bytes!("../fixtures/inline-control-move/chart-before.hwpx");
    for moved in [false, true] {
        let mut core = DocumentCore::from_bytes(bytes).unwrap();
        let source_index = core.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .position(Control::is_treat_as_char_object)
            .unwrap();
        let target = if moved { 1 } else { 0 };
        if moved {
            core.move_inline_control_native(
                &source(body(0), source_index),
                &caret(body(target), 9),
            )
            .unwrap();
        }
        let before_chart = chart_content(&core);
        let before = format!("{:?}", core.document());
        for bytes in [
            core.export_hwp_with_adapter_snapshot().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&bytes).unwrap();
            let paragraph = &reopened.document().sections[0].paragraphs[target];
            assert_eq!(
                paragraph.text,
                core.document().sections[0].paragraphs[target].text
            );
            assert_eq!(
                paragraph
                    .controls
                    .iter()
                    .filter(|c| c.is_treat_as_char_object())
                    .count(),
                1,
                "이동 여부 {moved}: 저장 후 차트를 글자처럼 취급해야 한다"
            );
            assert_eq!(chart_content(&reopened), before_chart);
            assert_eq!(format!("{:?}", core.document()), before);
        }
    }
}

#[test]
fn malformed_source_or_destination_coordinates_reject_without_changes() {
    for source_invalid in [true, false] {
        let mut core = core(vec![
            paragraph("AB", vec![(1, equation(41))]),
            paragraph("XY", vec![]),
        ]);
        let index = usize::from(!source_invalid);
        core.document_mut().sections[0].paragraphs[index].char_offsets = vec![u32::MAX, 0];
        unchanged(&mut core, &source(body(0), 0), &caret(body(1), 1));
    }
    for source_invalid in [true, false] {
        let mut core = core(vec![
            paragraph("AB", vec![(1, equation(41))]),
            paragraph("XY", vec![]),
        ]);
        let index = usize::from(!source_invalid);
        core.document_mut().sections[0].paragraphs[index].ctrl_data_records =
            vec![Some(vec![3, 7]), Some(vec![9, 2])];
        unchanged(&mut core, &source(body(0), 0), &caret(body(1), 1));
    }
}
