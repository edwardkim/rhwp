//! 고정형·관계형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신 2026-12-22T09:24:39+09:00. 직전 파일 커밋 2026-12-21T04:50:53+09:00 69604b1408d2ba01fb7b45e74d67055624ed8fc6.
//! 시각 측정: 비해당(문서 편집·반복 저장의 구조 계약). 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9661/analysis.md.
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
