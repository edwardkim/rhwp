//! 고정형·관계형. 한 구역 안의 용지 정의와 편집 후 저장된 설정을 확인한다.
//! 주석 갱신 2026-12-28T15:31:59+09:00. 직전 파일 변경 2026-12-27T20:18:54+09:00 94af954942cd66f2e0bd216c138c1b5d521de201.
//! 2026-12-28 KST 45e187f43f6, 96 dpi, 반경 2px 실루엣 raw. 독립 한컴 2020 Print.
//! issue-505-equations.hwp에서 만든 HWPX 4종은 각 4쪽이다. 전쪽 최저 Native / fresh WASM은
//! 110-varied, 110-notes, 110-master가 각각 45.82004% / 46.72131%, 110-landscape는
//! 45.92164% / 46.52339%다. 3쪽 수식 높이 차이가 남아 시각 기준에 미달한다.
//! 저장값 비교로 실제 배치의 일치 여부를 판정할 수 없다. 전쪽 수치는 measurements.tsv를 참조한다.
//! https://github.com/seo-rii/rhwp/tree/9cef117da4cffe64c9e9c0b91c00ab56416c556c/mydocs/pr/assets/issue_536/review-20261228-followup/print12
//! 용지 정의 분석은 mydocs/pr/assets/issues-oldest-batch11-20261220/9661/analysis.md에 있다.
//!
//! #9661: a section-level page definition edit applies to all its source secd controls.
use rhwp::{model::control::Control, DocumentCore};

fn assert_page_settings(doc: &DocumentCore) {
    let section = &doc.document().sections[0];
    assert!(section.section_def.page_def.landscape);
    assert_eq!(section.section_def.page_def.margin_left, 7087);
    let definitions: Vec<_> = section
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter_map(|ctrl| {
            if let Control::SectionDef(def) = ctrl {
                Some(&def.page_def)
            } else {
                None
            }
        })
        .collect();
    assert!(!definitions.is_empty());
    for page in definitions {
        assert!(page.landscape);
        assert_eq!(page.margin_left, 7087);
    }
}

#[test]
fn all_source_section_definitions_keep_page_edits_after_reopening() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue-505-equations.hwp")).unwrap();
    let source_defs = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter(|ctrl| matches!(ctrl, Control::SectionDef(_)))
        .count();
    assert_eq!(source_defs, 4);
    doc.set_page_def_native(0, r#"{"landscape":true,"marginLeft":7087}"#)
        .unwrap();
    assert_page_settings(&doc);
    for hwp in [true, false] {
        let mut bytes = if hwp {
            doc.export_hwp_native()
        } else {
            doc.export_hwpx_native()
        }
        .unwrap();
        for _ in 0..2 {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            assert_page_settings(&saved);
            if hwp {
                assert_eq!(
                    saved.document().sections[0]
                        .paragraphs
                        .iter()
                        .flat_map(|p| &p.controls)
                        .filter(|ctrl| matches!(ctrl, Control::SectionDef(_)))
                        .count(),
                    source_defs
                );
            }
            bytes = if hwp {
                saved.export_hwp_native()
            } else {
                saved.export_hwpx_native()
            }
            .unwrap();
        }
    }
}

fn varied_margins() -> DocumentCore {
    let source =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue-505-equations.hwp")).unwrap();
    let mut doc = DocumentCore::from_bytes(&source.export_hwpx_native().unwrap()).unwrap();
    let section = &mut doc.document_mut().sections[0];
    let mut margins = [8600, 8700, 8800, 8900].into_iter();
    for control in section.paragraphs.iter_mut().flat_map(|p| &mut p.controls) {
        if let Control::SectionDef(def) = control {
            def.page_def.margin_right = margins.next().unwrap();
        }
    }
    assert_eq!(margins.next(), None);
    // 본문에 구역 정의가 여러 개면 파서는 마지막 정의를 유효값으로 둔다.
    section.section_def.page_def.margin_right = 8900;
    doc
}

fn check_saved_margins<const M: usize>(doc: &DocumentCore, expected: [u32; M], edited: bool) {
    for hwp in [true, false] {
        let save = |d: &DocumentCore| {
            if hwp {
                // Studio의 exportHwp와 같은 HWPX 변환 경로를 거친다.
                d.export_hwp_with_adapter_snapshot()
            } else {
                d.export_hwpx_native()
            }
            .unwrap()
        };
        let mut bytes = save(doc);
        for pass in 1..=2 {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            let pages: Vec<_> = saved
                .document()
                .sections
                .iter()
                .flat_map(|section| &section.paragraphs)
                .flat_map(|p| &p.controls)
                .filter_map(|control| match control {
                    Control::SectionDef(def) => Some(&def.page_def),
                    _ => None,
                })
                .collect();
            assert_eq!(
                pages.iter().map(|p| p.margin_right).collect::<Vec<_>>(),
                expected,
                "hwp={hwp}, pass={pass}"
            );
            if edited {
                assert!(pages.iter().all(|p| p.landscape && p.margin_left == 7087));
            }
            if pass == 1 {
                bytes = save(&saved);
            }
        }
    }
}

#[test]
fn saving_without_an_edit_keeps_distinct_page_margins() {
    check_saved_margins(&varied_margins(), [8600, 8700, 8800, 8900], false);
}

#[test]
fn partial_page_edit_only_changes_requested_settings() {
    let mut doc = varied_margins();
    doc.set_page_def_native(0, r#"{"landscape":true,"marginLeft":7087}"#)
        .unwrap();
    check_saved_margins(&doc, [8600, 8700, 8800, 8900], true);
    doc.set_page_def_native(0, r#"{"marginRight":9200}"#)
        .unwrap();
    check_saved_margins(&doc, [9200; 4], true);
}

#[test]
fn section_only_change_still_updates_the_leading_definition() {
    let mut doc = varied_margins();
    doc.document_mut().sections[0]
        .section_def
        .page_def
        .margin_right = 9200;
    check_saved_margins(&doc, [9200, 8700, 8800, 8900], false);
}

#[test]
fn section_only_edit_matching_a_middle_page_updates_the_leading_definition() {
    let mut doc = varied_margins();
    doc.document_mut().sections[0]
        .section_def
        .page_def
        .margin_right = 8700;
    check_saved_margins(&doc, [8700, 8700, 8800, 8900], false);
}

#[test]
fn duplicate_definitions_in_a_later_paragraph_keep_the_effective_value() {
    let mut doc = varied_margins();
    let section = &mut doc.document_mut().sections[0];
    let paragraph = section
        .paragraphs
        .iter_mut()
        .rfind(|p| {
            p.controls
                .iter()
                .any(|c| matches!(c, Control::SectionDef(_)))
        })
        .unwrap();
    let mut last = section.section_def.clone();
    last.page_def.margin_right = 9100;
    section.section_def.page_def.margin_right = 9100;
    paragraph.controls.push(Control::SectionDef(Box::new(last)));

    // HWPX는 문단마다 첫 secPr만 내보낸다. 모호한 입력에서는 기존처럼
    // 첫 문단에 유효값을 기록해야 마지막 정의가 완전히 사라지지 않는다.
    let bytes = doc.export_hwpx_native().unwrap();
    let saved = DocumentCore::from_bytes(&bytes).unwrap();
    let leading = saved.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .find_map(|c| match c {
            Control::SectionDef(sd) => Some(sd.page_def.margin_right),
            _ => None,
        });
    assert_eq!(leading, Some(9100));
}

#[test]
fn editing_note_shapes_keeps_each_page_definition() {
    let mut doc = varied_margins();
    doc.apply_footnote_shape_native(0, r#"{"prefixChar":"["}"#)
        .unwrap();
    doc.apply_endnote_shape_native(0, r#"{"startNumber":5}"#)
        .unwrap();
    check_saved_margins(&doc, [8600, 8700, 8800, 8900], false);
    for bytes in [
        doc.export_hwp_with_adapter_snapshot().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let saved = DocumentCore::from_bytes(&bytes).unwrap();
        let def = &saved.document().sections[0].section_def;
        assert_eq!(def.footnote_shape.prefix_char, '[');
        assert_eq!(def.endnote_shape.start_number, 5);
    }
}

#[test]
fn creating_a_master_page_preserves_different_middle_margins() {
    let mut doc = varied_margins();
    let section = &mut doc.document_mut().sections[0];
    for c in &mut section.paragraphs[0].controls {
        if let Control::SectionDef(sd) = c {
            sd.page_def.margin_right = 8900;
        }
    }
    assert!(section.section_def.master_pages.is_empty());
    doc.create_master_page_native(0, r#"{"applyTo":0}"#)
        .unwrap();
    check_saved_margins(&doc, [8900, 8700, 8800, 8900], false);
    assert_eq!(doc.document().sections[0].section_def.master_pages.len(), 1);
}

#[test]
fn note_edit_keeps_distinct_page_margins_after_splitting_sections() {
    let mut doc = varied_margins();
    doc.split_section_native(0, 2, 0).unwrap();
    assert_eq!(doc.document().sections.len(), 2);
    check_saved_margins(&doc, [8600, 8700, 8800, 8900], false);
    for section in 0..2 {
        doc.apply_footnote_shape_native(section, r#"{"prefixChar":"["}"#)
            .unwrap();
    }
    check_saved_margins(&doc, [8600, 8700, 8800, 8900], false);
}

#[test]
fn combined_sections_keep_the_page_of_each_remaining_definition() {
    let mut doc = varied_margins();
    doc.split_section_native(0, 2, 0).unwrap();
    let mut doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    doc.merge_section_native(1).unwrap();
    check_saved_margins(&doc, [8600, 8700, 8900], false);
    doc.apply_footnote_shape_native(0, r#"{"prefixChar":"["}"#)
        .unwrap();
    check_saved_margins(&doc, [8600, 8700, 8900], false);
}

/// 구역 정의가 없는 본문 문단을 넣고 글을 쓴다.
fn insert_body_text(doc: &mut DocumentCore, para: usize, text: &str) {
    doc.insert_paragraph_native(0, para).unwrap();
    doc.insert_text_native(0, para, 0, text).unwrap();
}

/// 마지막 정의가 문단과 함께 사라지면 남은 마지막 정의의 용지가 유효값이 된다.
/// 지운 구역의 용지를 첫 문단이나 다른 정의에 적지 않는다.
#[test]
fn deleting_the_last_definition_keeps_the_remaining_page_margins() {
    let mut doc = varied_margins();
    doc.delete_paragraph_native(0, 3).unwrap();
    check_saved_margins(&doc, [8600, 8700, 8800], false);
    doc.apply_footnote_shape_native(0, r#"{"prefixChar":"["}"#)
        .unwrap();
    check_saved_margins(&doc, [8600, 8700, 8800], false);

    // 유효값을 주지 않는 정의를 지우면 유효 용지는 그대로다.
    doc.delete_paragraph_native(0, 1).unwrap();
    check_saved_margins(&doc, [8600, 8800], false);
    doc.delete_paragraph_native(0, 1).unwrap();
    check_saved_margins(&doc, [8600], false);
}

/// 쪽 추출은 범위 밖 문단을 하나씩 지우므로 남긴 쪽의 용지가 그대로여야 한다.
#[test]
fn extracted_pages_keep_their_own_page_margins() {
    let mut doc = varied_margins();
    let report = doc.extract_page_range(1, 2).unwrap();
    assert_eq!((report.kept, report.removed), (2, 2));
    check_saved_margins(&doc, [8600, 8700], false);
}

/// 범위 삭제로 마지막 정의가 사라지면 그 용지로 접은 뒤 글도 남은 용지의 폭을 따르고,
/// 되돌리면 용지와 줄이 함께 돌아온다.
#[test]
fn range_delete_moves_following_text_to_the_remaining_page_and_undo_restores_it() {
    let mut doc = varied_margins();
    // 0..=2는 앞 세 정의, 3은 세 번째 용지의 글, 4는 마지막 정의, 5와 6은 마지막 용지의 글이다.
    insert_body_text(&mut doc, 3, "앞 용지의 글");
    insert_body_text(&mut doc, 5, "지울 글");
    insert_body_text(&mut doc, 6, &"마지막 용지에 이어 쓴 글 ".repeat(20));
    let lines = doc.document().sections[0].paragraphs[6].line_segs.clone();

    let fragment = doc.capture_delete_range_native(0, 3, 5).unwrap();
    doc.delete_range_native(0, 3, 1, 5, 1, None).unwrap();
    check_saved_margins(&doc, [8600, 8700, 8800], false);
    let section = &doc.document().sections[0];
    assert_eq!(section.section_def.page_def.margin_right, 8800);
    let width = |para: usize| section.paragraphs[para].line_segs[0].segment_width;
    assert_eq!(width(4), width(3), "뒤 글도 남은 용지의 폭으로 접는다");
    assert!(width(4) > lines[0].segment_width);

    doc.restore_delete_fragment_native(fragment).unwrap();
    let section = &doc.document().sections[0];
    assert_eq!(section.section_def.page_def.margin_right, 8900);
    assert_eq!(section.paragraphs[6].line_segs, lines);
    check_saved_margins(&doc, [8600, 8700, 8800, 8900], false);
}

/// 두 정의 사이에서 나눈 새 구역은 뒤 정의가 아니라 나눈 자리까지 이어진 앞 정의의 용지로 시작한다.
#[test]
fn splitting_between_definitions_continues_the_page_in_force() {
    let mut doc = varied_margins();
    insert_body_text(&mut doc, 1, "앞 구역에 남는 글");
    insert_body_text(&mut doc, 2, "새 구역으로 옮기는 글");
    doc.split_section_native(0, 2, 0).unwrap();
    assert_eq!(doc.document().sections.len(), 2);
    check_saved_margins(&doc, [8600, 8600, 8700, 8800, 8900], false);
}

/// 정의가 하나인 구역은 첫 문단의 원본 값이 아니라 바꾼 구역 용지를 잇는다.
#[test]
fn splitting_a_single_definition_section_continues_the_edited_page() {
    let mut doc = varied_margins();
    for para in (1..=3).rev() {
        doc.delete_paragraph_native(0, para).unwrap();
    }
    insert_body_text(&mut doc, 1, "앞 구역에 남는 글");
    insert_body_text(&mut doc, 2, "새 구역으로 옮기는 글");
    doc.document_mut().sections[0]
        .section_def
        .page_def
        .margin_right = 9200;
    doc.split_section_native(0, 2, 0).unwrap();
    check_saved_margins(&doc, [9200, 9200], false);
}

/// #10833. 한컴 2020 인쇄본은 18쪽이다. 원본 section0.xml의 열 개 secPr는
/// 쪽 나누기 문단에 있으며, 같은 여백으로 이어지는 쪽을 합쳐서 비교한다.
#[test]
fn floating_forms_use_their_own_page_margins_in_layout_and_in_the_ruler() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/hwpx/issue2019_floating_form_74312.hwpx"
    ))
    .unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    let pages: Vec<serde_json::Value> =
        serde_json::from_str(&doc.get_all_page_info_native()).unwrap();
    assert_eq!(pages.len(), 18);
    // 첫 쪽은 6750 HU × 96 dpi / 7200 = 90 px, 마지막 쪽은 7600 HU.
    assert_eq!(pages[0]["columns"][0]["x"], 90.0);
    assert_eq!(pages[0]["bodyLeft"], 90.0);
    // 인쇄본 7~8쪽은 같은 별지다. 처리절차 아래의 부동 꼬리가 놓이는
    // 8쪽까지 별지 여백을 유지하고 9쪽의 신·구조문대비표에서 바꾼다.
    for page in &pages[6..8] {
        assert_eq!(page["marginLeft"], 73.5);
        assert_eq!(page["marginBottom"], 0.0);
    }
    assert_eq!(pages[8]["marginLeft"], 101.3);
    assert_eq!(pages[8]["marginBottom"], 39.1);
    let mut actual: Vec<_> = pages
        .iter()
        .map(|page| {
            assert_eq!(page["bodyLeft"], page["marginLeft"]);
            page["marginLeft"].as_f64().unwrap()
        })
        .collect();
    actual.dedup();
    // getPageInfo는 0.1 px로 반올림하므로 7595·7600 HU가 둘 다 101.3 px다.
    assert_eq!(actual, [90.0, 90.5, 90.0, 73.5, 101.3, 101.1, 101.3]);
}

#[test]
fn wrapped_body_text_keeps_the_width_at_its_own_definition() {
    let mut doc = varied_margins();
    insert_body_text(&mut doc, 1, "첫 용지에서 입력");
    insert_body_text(&mut doc, 3, "둘째 용지에서 입력");
    let width = |doc: &DocumentCore, index: usize| {
        doc.document().sections[0].paragraphs[index].line_segs[0].segment_width
    };
    assert!(width(&doc, 1) > width(&doc, 3));
    // 마지막 정의의 폭은 그대로여도 앞 세 용지는 새 본문 폭으로 접어야 한다.
    doc.set_page_def_native(0, r#"{"marginRight":8900}"#)
        .unwrap();
    assert_eq!(width(&doc, 1), width(&doc, 3));
}

#[test]
fn changing_paper_orientation_on_one_page_does_not_rotate_other_pages() {
    let mut doc = varied_margins();
    let second = &mut doc.document_mut().sections[0].paragraphs[1];
    for control in &mut second.controls {
        if let Control::SectionDef(def) = control {
            def.page_def.landscape = true;
            def.page_def.attr |= 1;
        }
    }
    let saved = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    let pages: Vec<serde_json::Value> =
        serde_json::from_str(&saved.get_all_page_info_native()).unwrap();
    assert_eq!(pages.len(), 4);
    assert_eq!(pages[1]["width"], pages[0]["height"]);
    assert_eq!(pages[1]["height"], pages[0]["width"]);
    assert_eq!(pages[2]["width"], pages[0]["width"]);
    assert_eq!(pages[3]["height"], pages[0]["height"]);
    let margins: Vec<_> = pages
        .iter()
        .map(|page| page["marginRight"].as_f64().unwrap())
        .collect();
    assert_eq!(margins, [114.7, 116.0, 117.3, 118.7]);
}

fn form_textbox_positions(
    doc: &DocumentCore,
    page: u32,
) -> std::collections::BTreeMap<usize, (f64, f64)> {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn collect(node: &RenderNode, positions: &mut std::collections::BTreeMap<usize, (f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if let Some(ctx) = run.cell_context.as_ref().filter(|ctx| ctx.in_textbox) {
                if !run.text.trim().is_empty() {
                    positions
                        .entry(ctx.parent_para_index)
                        .and_modify(|(left, top)| {
                            *left = left.min(node.bbox.x);
                            *top = top.min(node.bbox.y);
                        })
                        .or_insert((node.bbox.x, node.bbox.y));
                }
            }
        }
        for child in &node.children {
            collect(child, positions);
        }
    }
    let tree = doc.build_page_render_tree(page).unwrap();
    let mut positions = std::collections::BTreeMap::new();
    collect(&tree.root, &mut positions);
    positions
}

#[test]
fn floating_form_through_tables_use_paper_offsets_without_covering_body_lines() {
    use rhwp::renderer::{
        hwpunit_to_px,
        render_tree::{BoundingBox, RenderNode, RenderNodeType},
        DEFAULT_DPI,
    };
    use std::collections::BTreeMap;

    fn collect(
        node: &RenderNode,
        host: usize,
        tables: &mut BTreeMap<usize, BoundingBox>,
        lines: &mut BTreeMap<usize, BoundingBox>,
    ) {
        match &node.node_type {
            RenderNodeType::Table(t) => {
                if t.para_index == Some(host) && t.cell_context.is_none() {
                    assert!(tables.insert(t.control_index.unwrap(), node.bbox).is_none());
                }
                return;
            }
            RenderNodeType::TextLine(line) => {
                if let Some(pi) = line.para_index {
                    lines.insert(pi, node.bbox);
                }
            }
            _ => {}
        }
        for child in &node.children {
            collect(child, host, tables, lines);
        }
    }

    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    assert_eq!(doc.page_count(), 18);
    // 5·6쪽의 단독 표, 7쪽 같은 문단에 속한 세 표는 각각 독립적인 용지 기준이다.
    for (page, host, count) in [(4, 73, 1), (5, 81, 1), (6, 96, 3)] {
        let tree = doc.build_page_render_tree(page).unwrap();
        let mut tables = BTreeMap::new();
        let mut lines = BTreeMap::new();
        collect(&tree.root, host, &mut tables, &mut lines);
        assert_eq!(tables.len(), count);
        for ci in 0..count {
            let Control::Table(source) = &doc.document().sections[0].paragraphs[host].controls[ci]
            else {
                panic!("문단 {host}의 {ci}번 개체는 표여야 한다");
            };
            let y = tables[&ci].y;
            let expected = hwpunit_to_px(source.common.vertical_offset as i32, DEFAULT_DPI);
            assert!(
                (y - expected).abs() < 0.1,
                "표 {host}/{ci} y={y}, 기대값 {expected}"
            );
        }
        if page == 4 {
            // 한컴 인쇄본 5쪽에서 본문 네 줄과 용지 규격 사이에만 표가 보인다.
            let table = tables[&0];
            for pi in 75..=78 {
                assert!(lines[&pi].y + lines[&pi].height <= table.y);
            }
            assert!(table.y + table.height <= lines[&79].y);
        }
    }
}

#[test]
fn floating_form_draws_paper_line_origins_only_once() {
    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    let mut positions = form_textbox_positions(&doc, 6);
    positions.extend(form_textbox_positions(&doc, 7));
    // pdf/issue2019/issue2019_floating_form_74312-2020.pdf 8쪽의 첫 글자 x(pt).
    // 처리절차, 신청서 작성, 첫 화살표, 통보, 용지 규격 순으로 대조한다.
    for (index, expected_pt) in [
        (117, 278.54),
        (119, 73.68),
        (120, 145.81),
        (127, 489.15),
        (136, 426.03),
    ] {
        let (x, _) = positions[&index];
        assert!(
            (x * 0.75 - expected_pt).abs() < 0.5,
            "문단 {index}의 글상자 x={x}px, 한컴 인쇄 {expected_pt}pt"
        );
    }
}

#[test]
fn floating_form_keeps_paper_origins_when_indented_segments_overhang() {
    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    let saved = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    // 2쪽 '타'와 7쪽 '월'. 들여쓴 다음 줄의 저장 폭이 각각 365HU, 5HU 넘친다.
    for document in [&doc, &saved] {
        for (page, index, left) in [(2, 36, 13720.0), (7, 112, 47710.0)] {
            let (x, _) = form_textbox_positions(document, page - 1)[&index];
            assert!((x * 75.0 - left).abs() < 1.0, "{page}쪽 문단 {index} x={x}");
        }
    }
}

#[test]
fn floating_form_keeps_the_process_heading_and_all_columns_on_one_page() {
    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    assert_eq!(doc.page_count(), 18);
    let form = form_textbox_positions(&doc, 6);
    let process = form_textbox_positions(&doc, 7);
    // 두 한컴 인쇄본 모두 본문의 '중소벤처기업부장관 귀하'는 7쪽,
    // '처리절차'와 두 단 구분자 뒤의 화살표·처리기관·용지 규격은 8쪽이다.
    for index in [115, 116] {
        assert!(form.contains_key(&index) && !process.contains_key(&index));
    }
    for index in [117].into_iter().chain(119..=127).chain(129..=137) {
        assert!(
            !form.contains_key(&index) && process.contains_key(&index),
            "문단 {index}는 8쪽 별지 꼬리에 한 번만 배치해야 한다"
        );
    }
}

#[test]
fn floating_form_keeps_both_columns_inside_tall_paper_boxes() {
    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    let saved = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    // section0.xml의 두 글상자는 왼쪽 9335·31740HU, 위 8770HU다.
    // 14쪽은 들여쓴 첫 줄 뒤에 왼쪽 끝에서 시작하는 줄이 있다.
    for document in [&doc, &saved] {
        for (page, left, right) in [
            (13, 264, 265),
            (14, 281, 284),
            (17, 356, 357),
            (18, 394, 395),
        ] {
            let positions = form_textbox_positions(document, page - 1);
            for (index, expected_x) in [(left, 9335.0), (right, 31740.0)] {
                let (x, y) = positions[&index];
                assert!(
                    (x * 75.0 - expected_x).abs() < 1.0 && (y * 75.0 - 8770.0).abs() < 1.0,
                    "{page}쪽 문단 {index}의 글상자 텍스트 시작점 ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn floating_form_uses_font_baselines_inside_taller_paper_rows() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    use std::collections::BTreeSet;

    fn check(node: &RenderNode, rows: &mut BTreeSet<(usize, usize)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if let Some(ctx) = run
                .cell_context
                .as_ref()
                .filter(|ctx| ctx.in_textbox && matches!(ctx.parent_para_index, 394 | 395))
            {
                // 인쇄본 18쪽 두 열은 모두 글꼴보다 큰 줄을 유지하되 하강부가
                // 글자 높이 안에 있다. 원본 줄 높이로 어센트를 구하면 이를 넘는다.
                assert!(node.bbox.height > run.style.font_size);
                assert!(run.baseline > 0.0 && run.baseline < run.style.font_size);
                rows.insert((
                    ctx.parent_para_index,
                    ctx.path.last().unwrap().cell_para_index,
                ));
            }
        }
        for child in &node.children {
            check(child, rows);
        }
    }

    let bytes = include_bytes!("../../samples/hwpx/issue2019_floating_form_74312.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    let saved = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for document in [&doc, &saved] {
        let tree = document.build_page_render_tree(17).unwrap();
        let mut rows = BTreeSet::new();
        check(&tree.root, &mut rows);
        for host in [394, 395] {
            let Control::Shape(shape) =
                &document.document().sections[0].paragraphs[host].controls[0]
            else {
                panic!("양쪽 열의 원본 글상자");
            };
            let text_box = shape.drawing().unwrap().text_box.as_ref().unwrap();
            assert_eq!(text_box.paragraphs.len(), 5);
            for (index, para) in text_box.paragraphs.iter().enumerate() {
                assert!(rows.remove(&(host, index)));
                assert_eq!(para.line_segs.len(), 1);
                let line = &para.line_segs[0];
                assert_eq!(line.baseline_distance, line.text_height);
                assert_eq!(line.text_height, line.line_height);
            }
        }
        assert!(rows.is_empty());
    }
}
