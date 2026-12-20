//! 검사 유형: 관계형. 본문 문단 서식을 일괄 처리로 적용한 결과를 하나씩 적용한 결과와 견준다.
//! 주석 갱신 2026-12-16T17:00:00+09:00. 새 파일이라 직전 커밋은 없다.
//! 입력은 테스트가 만드는 합성 문서다. 쪽 나누기는 일괄 처리 끝까지 미루며, 끝낸 뒤의 쪽
//! 정보·개체 배치·SVG 와 저장 후 다시 연 배치가 같아야 한다. 걸린 시간은 검사하지 않는다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn seed() -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    for (paragraph, text) in ["First", "Second", "Third"].into_iter().enumerate() {
        if paragraph != 0 {
            doc.insert_paragraph_native(0, paragraph).unwrap();
        }
        doc.insert_text_native(0, paragraph, 0, text).unwrap();
    }
    let created = doc.create_table_native(0, 2, 5, 1, 1).unwrap();
    let table: Value = serde_json::from_str(&created).unwrap();
    let paragraph = table["paraIdx"].as_u64().unwrap() as usize;
    let control = table["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, paragraph, control, 0, 0, 0, "Table")
        .unwrap();
    doc
}

fn apply(doc: &mut DocumentCore) {
    doc.apply_para_format_native(
        0,
        1,
        r#"{"alignment":"center","lineSpacing":160,"lineSpacingType":"Percent","pageBreakBefore":true}"#,
    )
    .unwrap();
    doc.apply_para_format_native(0, 0, r#"{"spacingAfter":1000}"#)
        .unwrap();
}

fn layout(doc: &DocumentCore) -> Vec<(String, String, String)> {
    (0..doc.page_count())
        .map(|page| {
            (
                doc.get_page_info_native(page).unwrap(),
                doc.get_page_control_layout_native(page).unwrap(),
                doc.render_page_svg_native(page).unwrap(),
            )
        })
        .collect()
}

#[test]
fn body_paragraph_layout_waits_for_batch_and_matches_saved_eager_layout() {
    let source = seed();
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let bytes = save(&source).unwrap();
        let mut eager = DocumentCore::from_bytes(&bytes).unwrap();
        let mut batched = DocumentCore::from_bytes(&bytes).unwrap();
        let before = batched.page_count();
        batched.begin_batch_native().unwrap();
        apply(&mut batched);
        assert_eq!(batched.page_count(), before);
        apply(&mut eager);
        assert!(eager.page_count() > before);
        let events = batched.end_batch_native().unwrap();
        let events: Value = serde_json::from_str(&events).unwrap();
        assert_eq!(events["events"].as_array().unwrap().len(), 2);
        assert_eq!(layout(&batched), layout(&eager));
        for export in [
            DocumentCore::export_hwp_with_adapter_snapshot,
            DocumentCore::export_hwpx_native,
        ] {
            let original = DocumentCore::from_bytes(&export(&eager).unwrap()).unwrap();
            let saved = DocumentCore::from_bytes(&export(&batched).unwrap()).unwrap();
            assert_eq!(layout(&saved), layout(&original));
            let eager_again = DocumentCore::from_bytes(&export(&original).unwrap()).unwrap();
            let batched_again = DocumentCore::from_bytes(&export(&saved).unwrap()).unwrap();
            assert_eq!(layout(&batched_again), layout(&eager_again));
        }
    }
}

#[test]
fn body_paragraph_batches_keep_layout_consistent_across_sections() {
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    for (index, text) in ["One A", "One B", "Two A", "Two B"].into_iter().enumerate() {
        if index > 0 {
            source.insert_paragraph_native(0, index).unwrap();
        }
        source.insert_text_native(0, index, 0, text).unwrap();
    }
    source.split_section_native(0, 2, 0).unwrap();
    for input in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let bytes = input(&source).unwrap();
        let mut eager = DocumentCore::from_bytes(&bytes).unwrap();
        let mut batched = DocumentCore::from_bytes(&bytes).unwrap();
        for section in [1, 0] {
            let before = batched.page_count();
            batched.begin_batch_native().unwrap();
            for doc in [&mut eager, &mut batched] {
                doc.apply_para_format_native(
                    section,
                    1,
                    r#"{"alignment":"right","pageBreakBefore":true,"spacingAfter":150}"#,
                )
                .unwrap();
                doc.apply_para_format_native(
                    section,
                    0,
                    r#"{"alignment":"center","spacingAfter":1000}"#,
                )
                .unwrap();
            }
            assert_eq!(batched.page_count(), before);
            assert_eq!(eager.page_count(), before + 1);
            let events: Value = serde_json::from_str(&batched.end_batch_native().unwrap()).unwrap();
            assert_eq!(events["events"].as_array().unwrap().len(), 2);
            assert_eq!(layout(&batched), layout(&eager));
            for export in [
                DocumentCore::export_hwp_with_adapter_snapshot,
                DocumentCore::export_hwpx_native,
            ] {
                let reference = DocumentCore::from_bytes(&export(&eager).unwrap()).unwrap();
                let saved = DocumentCore::from_bytes(&export(&batched).unwrap()).unwrap();
                assert_eq!(layout(&saved), layout(&reference));
            }
        }
    }
}

#[test]
fn paragraph_shape_and_style_batches_match_one_by_one_calls() {
    let mut source = seed();
    // 간격이 큰 문단 모양과 그 모양을 쓰는 스타일을 준비한다.
    source
        .apply_para_format_native(0, 2, r#"{"spacingAfter":3000,"lineSpacing":250}"#)
        .unwrap();
    let wide = source.document().sections[0].paragraphs[2].para_shape_id;
    let mut style = source.document().doc_info.styles[0].clone();
    style.para_shape_id = wide;
    style.raw_data = None;
    source.document_mut().doc_info.styles.push(style);
    let style_id = source.document().doc_info.styles.len() - 1;

    let bytes = source.export_hwp_with_adapter_snapshot().unwrap();
    let mut eager = DocumentCore::from_bytes(&bytes).unwrap();
    let mut batched = DocumentCore::from_bytes(&bytes).unwrap();
    let untouched = layout(&batched);
    batched.begin_batch_native().unwrap();
    for doc in [&mut eager, &mut batched] {
        doc.set_para_shape_id_native(0, 0, wide).unwrap();
        doc.apply_style_native(0, 1, style_id).unwrap();
    }
    batched.end_batch_native().unwrap();
    assert_ne!(layout(&eager), untouched, "두 호출이 배치를 바꾼다");
    assert_eq!(layout(&batched), layout(&eager));
    let reopen = |doc: &DocumentCore| {
        DocumentCore::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap()
    };
    assert_eq!(layout(&reopen(&batched)), layout(&reopen(&eager)));
}

#[test]
fn header_footer_format_batches_match_one_by_one_calls() {
    let mut source = seed();
    for is_header in [true, false] {
        source.create_header_footer_native(0, is_header, 0).unwrap();
        source
            .insert_text_in_header_footer_native(0, is_header, 0, 0, 0, "Running title")
            .unwrap();
    }
    let bytes = source.export_hwp_with_adapter_snapshot().unwrap();
    let mut eager = DocumentCore::from_bytes(&bytes).unwrap();
    let mut batched = DocumentCore::from_bytes(&bytes).unwrap();
    let untouched = layout(&batched);
    batched.begin_batch_native().unwrap();
    for doc in [&mut eager, &mut batched] {
        for is_header in [true, false] {
            doc.apply_char_format_in_header_footer_native(
                0,
                is_header,
                0,
                0,
                0,
                0,
                7,
                r#"{"fontSize":2000,"bold":true}"#,
            )
            .unwrap();
            doc.apply_para_format_in_hf_native(0, is_header, 0, 0, r#"{"alignment":"right"}"#)
                .unwrap();
        }
    }
    batched.end_batch_native().unwrap();
    assert_ne!(layout(&eager), untouched, "머리말 서식이 배치를 바꾼다");
    assert_eq!(layout(&batched), layout(&eager));
    let reopen = |doc: &DocumentCore| {
        DocumentCore::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap()
    };
    assert_eq!(layout(&reopen(&batched)), layout(&reopen(&eager)));
}
