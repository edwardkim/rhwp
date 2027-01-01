//! 관계형. #8701 합성 문서의 본문·구역·중첩 표 경계에서 공개 편집 명령을 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:27:44+09:00 (aca921f773fb94b5c8690807f9980bc16d195eb6).
//! 중첩 셀의 수식 높이를 바꾸면 같은 조각의 뒤 줄만 움직이는지, 단 구분 변경 시 저장 비트와 간격이 맞는지 본다.
//! 구역을 가로지르는 필드 안에서는 양방향 이동을 거부해야 한다. 문단 교환 후 저장 위치와 표시 위치의 관계,
//! 각주와 미주의 종류별 읽기 순서를 비교한다. 수치는 합성 입력의 시작 위치와 속성에서 정해진다.
//! 원 PR #10922의 검사를 공개 API로 이관했다. 실제 문서 인쇄본의 절대 쪽 좌표나 쪽수를 고정하지 않는다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10922_review.md.
use rhwp::model::control::{Control, Equation, Field};
use rhwp::model::document::Section;
use rhwp::model::paragraph::{ColumnBreakType, OrphanFieldEnd, Paragraph};
use rhwp::DocumentCore;

fn nested_paragraphs(core: &mut DocumentCore, parent: usize, table: usize) -> &mut Vec<Paragraph> {
    let Control::Table(outer) =
        &mut core.document_mut().sections[0].paragraphs[parent].controls[table]
    else {
        panic!("바깥 표")
    };
    let Control::Table(inner) = &mut outer.cells[0].paragraphs[0].controls[0] else {
        panic!("안쪽 표")
    };
    &mut inner.cells[0].paragraphs
}

#[test]
fn nested_cell_equation_repositions_only_the_following_lines_of_its_fragment() {
    use rhwp::model::shape::CommonObjAttr;

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_table_native(0, 0, 0, 1, 1).unwrap();
    let (parent, table) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, para)| {
            para.controls
                .iter()
                .position(|c| matches!(c, Control::Table(_)))
                .map(|idx| (p, idx))
        })
        .unwrap();
    core.create_table_in_cell_by_path_native(
        0,
        parent,
        &[(table, 0, 0)],
        0,
        1,
        1,
        None,
        None,
        true,
    )
    .unwrap();
    let path = [(table, 0, 0), (0, 0, 0)];
    let paragraphs = nested_paragraphs(&mut core, parent, table);
    let equation = Equation {
        script: "a".into(),
        font_size: 1000,
        common: CommonObjAttr {
            treat_as_char: true,
            affect_line_spacing: true,
            width: 1000,
            height: 1000,
            ..Default::default()
        },
        ..Default::default()
    };
    paragraphs[0]
        .controls
        .push(Control::Equation(Box::new(equation)));
    paragraphs[0].char_count += 8;
    let mut after = Paragraph::new_empty();
    after.line_segs[0].vertical_pos = 1600;
    paragraphs.push(after);
    let mut next_fragment = Paragraph::new_empty();
    next_fragment.cell_vpos_reset = Some(true);
    paragraphs.push(next_fragment);
    core.set_cell_equation_properties_by_path_native(
        0,
        parent,
        &path,
        0,
        r#"{"fontSize":4800,"script":"a over b","height":7600}"#,
    )
    .unwrap();
    let paragraphs = nested_paragraphs(&mut core, parent, table);
    let line = paragraphs[0].line_segs.last().unwrap();
    let after = &paragraphs[1].line_segs[0];
    assert!(after.vertical_pos > 1600);
    assert!(after.vertical_pos >= line.vertical_pos + line.line_height);
    assert_eq!(paragraphs[2].line_segs[0].vertical_pos, 0);
}

#[test]
fn changing_only_spacing_replaces_an_existing_column_break() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "앞뒤").unwrap();
    core.start_column_region_native(0, 0, 0, 2, 500).unwrap();
    core.insert_column_break_native(0, 0, 1).unwrap();
    let p = &core.document().sections[0].paragraphs[1];
    assert_eq!(p.column_type, ColumnBreakType::Column);
    core.start_column_region_native(0, 1, 0, 2, 1300).unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    assert_eq!(paragraphs[1].column_type, ColumnBreakType::MultiColumn);
    // 다단 비트가 단 나누기 비트와 함께 저장되면 재열기 때 단 나누기가 우선한다.
    assert_eq!(paragraphs[1].raw_break_type & 0x0f, 0x02);
    let spacing = |p: &Paragraph| {
        p.controls.iter().find_map(|control| match control {
            Control::ColumnDef(def) => Some(def.spacing),
            _ => None,
        })
    };
    assert_eq!(spacing(&paragraphs[0]), Some(500));
    assert_eq!(spacing(&paragraphs[1]), Some(1300));
}

#[test]
fn reject_both_directions_of_a_move_inside_a_cross_section_field() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut begin = Paragraph::new_empty();
    begin.controls.push(Control::Field(Field {
        field_id: 23,
        ..Default::default()
    }));
    let mut close = Paragraph::new_empty();
    close.orphan_field_ends.push(OrphanFieldEnd {
        begin_id_ref: 23,
        ..Default::default()
    });
    let next = Section {
        paragraphs: vec![Paragraph::new_empty(), close, Paragraph::new_empty()],
        ..Default::default()
    };
    core.document_mut().sections[0].paragraphs = vec![Paragraph::new_empty(), begin];
    core.document_mut().sections.push(next);
    for (from, to, before) in [(0, 1, 0), (0, 1, 1), (1, 0, 0)] {
        let err = core
            .move_paragraphs_between_sections_native(from, 0, 1, to, before)
            .unwrap_err();
        assert!(err.to_string().contains("필드 범위"), "{err}");
    }
    assert_eq!(core.document().sections[0].paragraphs.len(), 2);
    assert_eq!(core.document().sections[1].paragraphs.len(), 3);
    // 닫힘 표식 뒤에 넣으면 필드 내부가 아니다.
    core.move_paragraphs_between_sections_native(0, 0, 1, 1, 2)
        .unwrap();
    assert_eq!(core.document().sections[1].paragraphs.len(), 4);
}

#[test]
fn swapping_paragraphs_relinks_saved_and_display_coordinates_separately() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "앞뒤").unwrap();
    core.split_paragraph_native(0, 0, 1, None).unwrap();
    for (index, p) in core.document_mut().sections[0]
        .paragraphs
        .iter_mut()
        .enumerate()
    {
        let mut seg = p.line_segs[0].clone();
        seg.vertical_pos = 10000 + index as i32 * 1600;
        p.line_segs = vec![seg];
        p.source_line_seg_vertical_pos = Some(vec![index as i32 * 1600]);
    }

    core.swap_paragraph_ranges_native(0, 0, 1, 2).unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    assert_eq!(paragraphs[0].text, "뒤");
    assert_eq!(paragraphs[0].line_segs[0].vertical_pos, 10000);
    assert_eq!(
        paragraphs[0].source_line_seg_vertical_pos.as_ref().unwrap()[0],
        0
    );
    assert!(paragraphs[1].line_segs[0].vertical_pos > 10000);
    let saved = paragraphs[1].source_line_seg_vertical_pos.as_ref().unwrap()[0];
    assert!(saved > 0);
    assert_eq!(paragraphs[1].line_segs[0].vertical_pos - saved, 10000);
}

#[test]
fn swapping_notes_renumbers_each_kind_in_reading_order() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "첫줄끝줄").unwrap();
    core.split_paragraph_native(0, 0, 2, None).unwrap();
    for i in 0..2 {
        core.insert_endnote_native(0, i, 2).unwrap();
        core.insert_footnote_native(0, i, 1).unwrap();
    }
    core.swap_paragraph_ranges_native(0, 0, 1, 2).unwrap();
    for (i, p) in core.document().sections[0].paragraphs.iter().enumerate() {
        let expected = (i + 1) as u16;
        assert!(p
            .controls
            .iter()
            .any(|c| matches!(c, Control::Footnote(n) if n.number == expected)));
        assert!(p
            .controls
            .iter()
            .any(|c| matches!(c, Control::Endnote(n) if n.number == expected)));
    }
}
