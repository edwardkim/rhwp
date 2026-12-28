//! 인라인 복사의 원본 보존·사본 번호·자기 칸 복사·저장 계약.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    document_core::{
        inline_control::{InlineControlAddress, InlineControlCaret, InlineControlOwner},
        DocumentCore,
    },
    model::{
        control::{Control, Equation},
        paragraph::{CharShapeRef, LineSeg, Paragraph},
        shape::CommonObjAttr,
        table::{Cell, Table},
    },
};

fn body(paragraph_index: usize, cell_path: Vec<(usize, usize, usize)>) -> InlineControlOwner {
    InlineControlOwner::Body {
        section_index: 0,
        paragraph_index,
        cell_path,
    }
}
fn source(owner: InlineControlOwner, control_index: usize) -> InlineControlAddress {
    InlineControlAddress {
        owner,
        control_index,
    }
}
fn caret(owner: InlineControlOwner, char_offset: usize) -> InlineControlCaret {
    InlineControlCaret { owner, char_offset }
}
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
fn paragraph(text: &str, control: Option<(usize, Control)>, vertical_pos: i32) -> Paragraph {
    let at = control.as_ref().map(|(at, _)| *at);
    let shift = |i: usize| if at.is_some_and(|at| at <= i) { 8 } else { 0 };
    let count = text.chars().count();
    Paragraph {
        text: text.into(),
        char_offsets: (0..count).map(|i| i as u32 + shift(i)).collect(),
        char_count: count as u32 + shift(count) + 1,
        controls: control.into_iter().map(|(_, control)| control).collect(),
        char_shapes: vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }],
        line_segs: vec![LineSeg {
            vertical_pos,
            line_height: 1000,
            line_spacing: 600,
            ..Default::default()
        }],
        has_para_text: true,
        ..Default::default()
    }
}
fn table(child: Paragraph) -> Control {
    let mut table = Table {
        common: CommonObjAttr {
            treat_as_char: true,
            width: 9000,
            height: 3000,
            instance_id: 90,
            ..Default::default()
        },
        row_count: 1,
        col_count: 1,
        row_sizes: vec![1],
        cells: vec![Cell {
            row_span: 1,
            col_span: 1,
            width: 9000,
            height: 3000,
            paragraphs: vec![child],
            ..Default::default()
        }],
        ..Default::default()
    };
    table.rebuild_grid();
    Control::Table(Box::new(table))
}
fn core(paragraphs: Vec<Paragraph>) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    doc.sections[0].paragraphs = paragraphs;
    doc.sections[0].raw_stream = None;
    core.set_document(doc);
    core
}
fn para(core: &DocumentCore, index: usize) -> &Paragraph {
    &core.document().sections[0].paragraphs[index]
}
/// 문단의 첫 표. 저장했다가 열면 첫 문단에는 구역·단 정의가 표보다 앞에 붙는다.
fn first_table(para: &Paragraph) -> &Table {
    para.controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        })
        .expect("표")
}
/// 식은 글(script)로 원본을, 번호(instance_id)로 사본을 가린다.
fn equations(para: &Paragraph) -> Vec<(String, u32)> {
    para.controls
        .iter()
        .filter_map(|control| match control {
            Control::Equation(eq) => Some((eq.script.clone(), eq.common.instance_id)),
            _ => None,
        })
        .collect()
}
fn rejected(core: &mut DocumentCore, source: &InlineControlAddress, dest: &InlineControlCaret) {
    let before = format!("{:?}", core.document());
    let events = core.serialize_event_log();
    assert!(core.copy_inline_control_native(source, dest).is_err());
    assert_eq!(format!("{:?}", core.document()), before);
    assert_eq!(core.serialize_event_log(), events);
}

#[test]
fn copy_keeps_the_source_and_gives_the_new_object_its_own_number_in_both_formats() {
    let mut core = core(vec![
        paragraph("가나다", Some((1, equation(41))), 0),
        paragraph("ABC", None, 1600),
    ]);
    let original = format!("{:?}", para(&core, 0));
    let result = core
        .copy_inline_control_native(&source(body(0, vec![]), 0), &caret(body(1, vec![]), 2))
        .unwrap();
    assert!(result.changed);
    assert_eq!(result.address, source(body(1, vec![]), 0));
    assert_eq!(format!("{:?}", para(&core, 0)), original);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let (from, to) = (para(&reopened, 0), para(&reopened, 1));
        assert_eq!((from.text.as_str(), to.text.as_str()), ("가나다", "ABC"));
        // 구역·단 정의는 첫 글자 앞에 있고, 식은 그 뒤 첫 글자 다음에 있다.
        assert_eq!(from.control_text_positions().last(), Some(&1));
        assert_eq!(to.control_text_positions(), vec![2]);
        let (old, new) = (equations(from), equations(to));
        assert_eq!((old[0].0.as_str(), new[0].0.as_str()), ("41", "41"));
        assert_ne!(old[0].1, new[0].1, "사본은 자기 번호를 가진다");
    }
}

#[test]
fn copy_in_the_same_paragraph_works_before_and_after_the_source() {
    // 캐럿 자리는 글자와 개체를 한 칸씩 센다. 3 은 「가□나|다」 이므로 글자로는 둘째 뒤다.
    for (offset, positions, copied) in [(0, vec![0, 1], 0), (3, vec![1, 2], 1)] {
        let mut core = core(vec![paragraph("가나다", Some((1, equation(41))), 0)]);
        let result = core
            .copy_inline_control_native(
                &source(body(0, vec![]), 0),
                &caret(body(0, vec![]), offset),
            )
            .unwrap();
        let para = para(&core, 0);
        assert_eq!(para.text, "가나다");
        assert_eq!(para.control_text_positions(), positions);
        assert_eq!(result.address.control_index, copied);
        let ids = equations(para);
        assert_eq!(ids[1 - copied].1, 41, "원본 번호는 그대로다");
        assert_ne!(ids[copied].1, 41);
    }
}

#[test]
fn a_table_can_be_copied_into_its_own_cell_and_the_row_grows() {
    let mut core = core(vec![
        paragraph("", Some((0, table(paragraph("칸", None, 0)))), 0),
        paragraph("뒤 문단", None, 3600),
    ]);
    let own_cell = body(0, vec![(0, 0, 0)]);
    let from = source(body(0, vec![]), 0);
    // 옮기기는 자기 칸으로 갈 수 없고, 복사는 원본이 남아 갈 수 있다.
    assert!(core
        .move_inline_control_native(&from, &caret(own_cell.clone(), 1))
        .is_err());
    let result = core
        .copy_inline_control_native(&from, &caret(own_cell.clone(), 1))
        .unwrap();
    assert_eq!(result.address, source(own_cell, 0));
    for doc in [
        &core,
        &DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap(),
    ] {
        let outer = first_table(para(doc, 0));
        let cell = &outer.cells[0].paragraphs[0];
        assert_eq!(cell.text, "칸");
        let inner = first_table(cell);
        assert_eq!((inner.common.width, inner.common.height), (9000, 3000));
        assert_eq!(inner.cells[0].paragraphs[0].text, "칸");
        assert!(inner.cells[0].paragraphs[0].controls.is_empty());
        assert!(outer.common.height > 3000, "{}", outer.common.height);
        let line = &para(doc, 0).line_segs[0];
        assert_eq!(
            para(doc, 1).line_segs[0].vertical_pos,
            line.vertical_pos + line.line_height + line.line_spacing,
        );
    }
}

#[test]
fn copy_out_of_a_cell_leaves_the_cell_unchanged() {
    let mut core = core(vec![
        paragraph(
            "",
            Some((0, table(paragraph("칸", Some((1, equation(41))), 0)))),
            0,
        ),
        paragraph("뒤", None, 3600),
    ]);
    let before = format!("{:?}", para(&core, 0).controls);
    core.copy_inline_control_native(
        &source(body(0, vec![(0, 0, 0)]), 0),
        &caret(body(1, vec![]), 0),
    )
    .unwrap();
    assert_eq!(format!("{:?}", para(&core, 0).controls), before);
    assert_eq!(para(&core, 1).control_text_positions(), vec![0]);
}

#[test]
fn rejected_copies_leave_the_document_unchanged() {
    let mut core = core(vec![
        paragraph("앞뒤", Some((1, equation(41))), 0),
        paragraph("", Some((0, table(paragraph("칸", None, 0)))), 1600),
    ]);
    let from = source(body(0, vec![]), 0);
    let cell = caret(body(1, vec![(0, 0, 0)]), 0);
    let to = caret(body(1, vec![]), 0);
    rejected(&mut core, &source(body(0, vec![]), 9), &to);
    rejected(&mut core, &from, &caret(body(1, vec![]), 900));

    let edit = |core: &mut DocumentCore, change: &dyn Fn(&mut Paragraph)| {
        for paragraph in &mut core.document_mut().sections[0].paragraphs {
            change(paragraph);
        }
    };
    let protect = |on: bool| {
        move |paragraph: &mut Paragraph| {
            if let Control::Table(table) = &mut paragraph.controls[0] {
                table.cells[0].set_cell_protect(on);
            }
        }
    };
    edit(&mut core, &protect(true));
    rejected(&mut core, &from, &cell);
    edit(&mut core, &protect(false));

    let float = |tac: bool| {
        move |paragraph: &mut Paragraph| {
            if let Control::Equation(eq) = &mut paragraph.controls[0] {
                eq.common.treat_as_char = tac;
            }
        }
    };
    edit(&mut core, &float(false));
    rejected(&mut core, &from, &to);
    edit(&mut core, &float(true));

    core.document_mut().header.distribution = true;
    rejected(&mut core, &from, &to);
    core.document_mut().header.distribution = false;
    core.copy_inline_control_native(&from, &cell).unwrap();
}
