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

// 표·그림·주석을 같은 문서에서 바꾸고 뒤쪽 구역의 노트 번호까지 대조한다.
fn object_seed() -> (DocumentCore, usize, usize, usize, usize) {
    use base64::Engine;
    let png = base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC")
        .unwrap();
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    for paragraph in 0..24 {
        if paragraph != 0 {
            doc.insert_paragraph_native(0, paragraph).unwrap();
        }
        doc.insert_text_native(
            0,
            paragraph,
            0,
            &format!("본문 {paragraph} notes and objects"),
        )
        .unwrap();
    }
    doc.split_section_native(0, 18, 0).unwrap();
    doc.insert_footnote_native(0, 15, 1).unwrap();
    doc.insert_footnote_native(1, 2, 1).unwrap();
    doc.insert_endnote_native(0, 16, 1).unwrap();
    doc.insert_endnote_native(1, 3, 1).unwrap();
    let table: Value =
        serde_json::from_str(&doc.create_table_native(0, 13, 0, 2, 2).unwrap()).unwrap();
    let table_para = table["paraIdx"].as_u64().unwrap() as usize;
    let table_ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    let picture: Value = serde_json::from_str(
        &doc.insert_picture_native(
            0,
            1,
            1,
            &[],
            &png,
            1134,
            567,
            1,
            1,
            "png",
            "body",
            Some(2000),
            Some(3000),
        )
        .unwrap(),
    )
    .unwrap();
    let picture_ctrl = picture["controlIdx"].as_u64().unwrap() as usize;
    let cell_picture: Value = serde_json::from_str(
        &doc.insert_picture_in_cell_native(
            0,
            table_para,
            0,
            &[(table_ctrl, 0, 0)],
            &png,
            1134,
            567,
            1,
            1,
            "png",
            "cell",
            Some(0),
            Some(0),
        )
        .unwrap(),
    )
    .unwrap();
    let cell_picture_ctrl = cell_picture["controlIdx"].as_u64().unwrap() as usize;
    (doc, table_para, table_ctrl, picture_ctrl, cell_picture_ctrl)
}

#[test]
fn object_and_note_batches_match_immediate_composition_and_saved_layout() {
    use base64::Engine;
    let png = base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC")
        .unwrap();
    let (source, table_para, table_ctrl, picture_ctrl, cell_picture_ctrl) = object_seed();
    let bytes = source.export_hwpx_native().unwrap();
    let mut eager = DocumentCore::from_bytes(&bytes).unwrap();
    let mut batch = DocumentCore::from_bytes(&bytes).unwrap();
    let pages_before = batch.page_count();
    batch.begin_batch_native().unwrap();
    let cell_path = format!(r#"[{{"controlIndex":{table_ctrl},"cellIndex":0,"cellParaIndex":0}}]"#);
    for doc in [&mut eager, &mut batch] {
        doc.set_cell_properties_native(0, table_para, table_ctrl, 0, r#"{"height":1450}"#)
            .unwrap();
        doc.set_table_properties_native(0, table_para, table_ctrl, r#"{"paddingLeft":170}"#)
            .unwrap();
        doc.set_picture_properties_native(0, 1, picture_ctrl, r#"{"width":1250}"#)
            .unwrap();
        doc.insert_picture_in_cell_native(
            0,
            table_para,
            0,
            &[(table_ctrl, 0, 0)],
            &png,
            1134,
            567,
            1,
            1,
            "png",
            "other cell",
            Some(0),
            Some(0),
        )
        .unwrap();
        doc.set_cell_picture_properties_by_path_native(
            0,
            table_para,
            &cell_path,
            cell_picture_ctrl,
            r#"{"width":1200}"#,
        )
        .unwrap();
        for paragraph in [2, 3] {
            doc.insert_footnote_native(0, paragraph, 1).unwrap();
        }
        for paragraph in [4, 5] {
            doc.insert_endnote_native(0, paragraph, 1).unwrap();
        }
        // 캡션의 번호 전파는 전체 재조합 경로를 유지한다.
        doc.set_table_properties_native(0, table_para, table_ctrl, r#"{"hasCaption":true}"#)
            .unwrap();
        doc.set_picture_properties_native(0, 1, picture_ctrl, r#"{"hasCaption":true}"#)
            .unwrap();
    }
    assert_eq!(batch.page_count(), pages_before);
    batch.end_batch_native().unwrap();
    assert_eq!(layout(&batch), layout(&eager));
    for export in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let eager_saved = DocumentCore::from_bytes(&export(&eager).unwrap()).unwrap();
        let batch_saved = DocumentCore::from_bytes(&export(&batch).unwrap()).unwrap();
        assert_eq!(layout(&batch_saved), layout(&eager_saved));
    }
}
