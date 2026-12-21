//! 관계형: 합성 편집 API의 문단·스타일·쪽수 보존과 저장·재열기 계약. 시각 검증은 별도 수행.
//! 주석 갱신: 2026-12-21T21:30:00+09:00.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10130/analysis.md.
use rhwp::{model::control::Control, DocumentCore};

#[test]
fn issue10130_move_standalone_table_retains_other_paragraphs_and_reopens() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "first").unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    core.insert_paragraph_native(0, 2).unwrap();
    core.insert_text_native(0, 2, 0, "after").unwrap();
    core.insert_paragraph_native(0, 3).unwrap();
    core.insert_text_native(0, 3, 0, "last").unwrap();
    core.create_table_ex_native(0, 1, 0, 3, 3, true, None, None)
        .unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    let host = paragraphs
        .iter()
        .position(|p| p.controls.iter().any(|c| matches!(c, Control::Table(_))))
        .unwrap();
    let count = paragraphs.len();
    assert!(core.can_move_standalone_table_native(0, host, 0));
    let non_table = |core: &DocumentCore| {
        core.document().sections[0]
            .paragraphs
            .iter()
            .filter(|p| !p.controls.iter().any(|c| matches!(c, Control::Table(_))))
            .map(|p| {
                (
                    p.text.clone(),
                    p.para_shape_id,
                    p.style_id,
                    p.controls.len(),
                )
            })
            .collect::<Vec<_>>()
    };
    let before = non_table(&core);
    let pages = core.page_count();
    assert!(core.move_standalone_table_native(0, host, 0, 0).is_err());
    core.move_standalone_table_native(0, host, 0, count)
        .unwrap();
    assert_eq!(core.document().sections[0].paragraphs.len(), count);
    assert_eq!(non_table(&core), before);
    assert!(core.can_move_standalone_table_native(0, count - 1, 0));
    assert_eq!(core.page_count(), pages);
    let mut reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_eq!(non_table(&reopened), before);
    assert_eq!(reopened.page_count(), pages);
    reopened
        .move_standalone_table_native(0, count - 1, 0, 1)
        .unwrap();
    assert!(reopened.can_move_standalone_table_native(0, 1, 0));
    assert_eq!(non_table(&reopened), before);
}
