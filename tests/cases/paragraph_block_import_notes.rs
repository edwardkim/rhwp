//! 한컴 문서 끼워 넣기는 원본의 각주·미주를 함께 넣고 번호를 문서 차례로 다시 매긴다
//! (한글 Mac 12.30, 2026-12-15 실측). 문단 블록 가져오기는 주석을 막지 않고 옮긴다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::{DocumentCore, ImportParagraphBlockLimits, ImportParagraphBlockRequest};
use rhwp::model::control::Control;

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

/// 본문 문단 차례대로 (각주 번호, 각주 글), 미주 번호
fn notes(core: &DocumentCore) -> (Vec<(u16, String)>, Vec<u16>) {
    let mut footnotes = vec![];
    let mut endnotes = vec![];
    for paragraph in &core.document().sections[0].paragraphs {
        for control in &paragraph.controls {
            match control {
                Control::Footnote(n) => footnotes.push((
                    n.number,
                    n.paragraphs.iter().map(|p| p.text.trim()).collect(),
                )),
                Control::Endnote(n) => endnotes.push(n.number),
                _ => {}
            }
        }
    }
    (footnotes, endnotes)
}

#[test]
fn imported_notes_join_the_document_numbering() {
    check_imported_notes_numbering(1);
}

#[test]
fn imported_notes_follow_the_target_section_start_number() {
    check_imported_notes_numbering(5);
}

fn check_imported_notes_numbering(start_number: u16) {
    // 원본: 첫 문단(구역 정의) 뒤 둘째 문단에 각주와 미주
    let mut source = blank("머리");
    source.split_paragraph_native(0, 0, 2, None).unwrap();
    source.insert_text_native(0, 1, 0, "원본").unwrap();
    source.insert_footnote_native(0, 1, 2).unwrap();
    source
        .insert_text_in_footnote_native(0, 1, 0, 0, 0, "옮긴 각주")
        .unwrap();
    source.insert_endnote_native(0, 1, 1).unwrap();
    for origin in [
        source.export_hwp_native().unwrap(),
        source.export_hwpx_native().unwrap(),
    ] {
        let source = DocumentCore::from_bytes(&origin).unwrap();
        // 대상: 둘째 문단에 이 구역의 시작 번호를 쓰는 각주가 있다.
        let mut target = blank("앞");
        target
            .apply_footnote_shape_native(
                0,
                &format!(r#"{{"numbering":"restartSection","startNumber":{start_number}}}"#),
            )
            .unwrap();
        target.split_paragraph_native(0, 0, 1, None).unwrap();
        target.insert_text_native(0, 1, 0, "뒤").unwrap();
        target.insert_footnote_native(0, 1, 1).unwrap();
        target
            .insert_text_in_footnote_native(0, 1, 0, 0, 0, "원래 각주")
            .unwrap();
        target
            .import_paragraph_block_native(
                source.document(),
                &ImportParagraphBlockRequest {
                    source_section: 0,
                    source_start: 1,
                    source_end: 2,
                    target_section: 0,
                    insert_before: 1,
                    count: 1,
                    limits: ImportParagraphBlockLimits::default(),
                },
            )
            .unwrap();
        let expected = (
            vec![
                (start_number, "옮긴 각주".to_string()),
                (start_number + 1, "원래 각주".to_string()),
            ],
            vec![1],
        );
        assert_eq!(notes(&target), expected);
        for saved in [
            target.export_hwp_native().unwrap(),
            target.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&saved).unwrap();
            assert_eq!(notes(&reopened), expected);
            for resaved in [
                reopened.export_hwp_native().unwrap(),
                reopened.export_hwpx_native().unwrap(),
            ] {
                assert_eq!(
                    notes(&DocumentCore::from_bytes(&resaved).unwrap()),
                    expected
                );
            }
        }
    }
}
