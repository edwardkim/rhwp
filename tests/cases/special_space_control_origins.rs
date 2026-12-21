//! 관계형.
//! 주석 갱신: 2026-12-22T01:15:00+09:00.
//! 합성 문서 입력에 대한 API·직렬화·왕복 계약 검사이며 실제 문서의 페이지 렌더링·시각 출력을
//! 검증하지 않으므로 쪽별 Native/fresh WASM silhouette raw 일치율 측정 대상에 해당하지 않는다.
//! 계약 근거: #4675(고정폭 빈칸 `<hp:fwSpace/>` vs 리터럴 U+2007), #5174(묶음 빈칸 `<hp:nbSpace/>` vs
//! 리터럴 U+00A0), `src/model/paragraph.rs`, `src/serializer/hwpx/section.rs`,
//! `src/document_core/commands/html_import/inline_content.rs`, `src/document_core/commands/document.rs`.
//!
//! 고정폭 빈칸(0x001F / `<hp:fwSpace/>`)·묶음 빈칸(0x001E / `<hp:nbSpace/>`)의
//! 제어 출처 삽입·분할·병합·삭제·클립보드·외부 HTML(단일/다문단) 붙여넣기·첫 문단 앞 삽입·
//! HWPX 재열기 후 복사·머리말/각주 Undo 복원 및 HWP/HWPX 반복 저장 회귀 검사.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::model::paragraph::Paragraph;
use rhwp::DocumentCore;
use serde_json::Value;

fn read_section0_xml(hwpx: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(hwpx)).unwrap();
    let mut file = archive.by_name("Contents/section0.xml").unwrap();
    let mut xml = String::new();
    file.read_to_string(&mut xml).unwrap();
    xml
}

fn extract_tag_subtree<'a>(xml: &'a str, tag: &str) -> &'a str {
    let open_space = format!("<{tag} ");
    let open_gt = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = [xml.find(&open_space), xml.find(&open_gt)]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or_else(|| panic!("missing <{tag}>"));
    let end = xml[start..]
        .find(&close)
        .unwrap_or_else(|| panic!("missing {close}"));
    &xml[start..start + end + close.len()]
}

#[test]
fn paragraph_special_space_controls_stay_distinct_from_literals_across_edits() {
    let mut para = Paragraph {
        text: "가나".to_string(),
        char_offsets: vec![0, 1],
        char_count: 3,
        ..Default::default()
    };

    // HWP5 제어 코드 31(\u{001F}) → IR U+2007 정규화 + control_mask 비트 설정 + literal 미등록
    para.insert_text_at(1, "\u{001F}");
    assert_eq!(para.text, "가\u{2007}나");
    assert!(para.literal_figure_spaces.is_empty());
    assert_ne!(para.control_mask & (1u32 << 0x001F), 0);

    // 리터럴 U+2007 직접 삽입은 기존 계약대로 literal_figure_spaces에 기록한다.
    para.insert_text_at(3, "\u{2007}");
    assert_eq!(para.text, "가\u{2007}나\u{2007}");
    assert_eq!(para.literal_figure_spaces, vec![3]);

    // split_at(2): 앞 문단에는 제어 고정폭 빈칸만, 뒷 문단에는 리터럴만 남는다.
    let tail = para.split_at(2);
    assert_eq!(para.text, "가\u{2007}");
    assert_ne!(para.control_mask & (1u32 << 0x001F), 0);
    assert_eq!(tail.text, "나\u{2007}");
    assert_eq!(tail.literal_figure_spaces, vec![1]);
    assert_eq!(tail.control_mask & (1u32 << 0x001F), 0);

    // merge_from으로 다시 합치면 제어 비트와 리터럴 인덱스가 모두 복원된다.
    para.merge_from(&tail);
    assert_eq!(para.text, "가\u{2007}나\u{2007}");
    assert_eq!(para.literal_figure_spaces, vec![3]);
    assert_ne!(para.control_mask & (1u32 << 0x001F), 0);

    // 제어 고정폭 빈칸 삭제 시 리터럴 U+2007은 시프트되어 남고 control_mask 비트는 해제된다.
    para.delete_text_at(1, 1);
    assert_eq!(para.text, "가나\u{2007}");
    assert_eq!(para.literal_figure_spaces, vec![2]);
    assert_eq!(para.control_mask & (1u32 << 0x001F), 0);

    // HWP5 제어 코드 30(\u{001E}) vs 리터럴 U+00A0 분리 검증
    para.insert_text_at(1, "\u{001E}");
    para.insert_text_at(3, "\u{00A0}");
    assert_eq!(para.text, "가\u{00A0}나\u{00A0}\u{2007}");
    assert!(para.nb_space_is_control_at(1));
    assert!(!para.nb_space_is_control_at(3));
    assert_ne!(para.control_mask & (1u32 << 0x001E), 0);

    para.delete_text_at(1, 1);
    assert_eq!(para.text, "가나\u{00A0}\u{2007}");
    assert!(!para.nb_space_is_control_at(2));
    assert_eq!(para.control_mask & (1u32 << 0x001E), 0);
}

#[test]
fn clipboard_html_paste_and_double_roundtrip_preserve_special_space_origins() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();

    // 제어 fwSpace(1) · 리터럴 U+2007(3) · 제어 nbSpace(4) · 리터럴 U+00A0(5)
    core.insert_text_native(0, 0, 0, "가\u{001F}나\u{2007}\u{001E}\u{00A0}다")
        .unwrap();

    // 내부 클립보드 복사/붙여넣기에서 제어 출처와 리터럴이 그대로 승계된다.
    core.copy_selection_native(0, 0, 0, 0, 7).unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    core.paste_internal_native(0, 1, 0).unwrap();

    // 첫 문단 앞에 새 문단을 끼워 넣어도(take_section_start_from) 밀려난 문단의 비트 31이 유지된다.
    core.insert_paragraph_native(0, 0).unwrap();
    for para_idx in [1usize, 2usize] {
        let p = &core.document().sections[0].paragraphs[para_idx];
        assert_eq!(p.text, "가\u{2007}나\u{2007}\u{00A0}\u{00A0}다");
        assert_eq!(p.literal_figure_spaces, vec![3]);
        assert_ne!(p.control_mask & (1u32 << 0x001F), 0);
        assert!(p.nb_space_is_control_at(4));
        assert!(!p.nb_space_is_control_at(5));
        assert_ne!(p.control_mask & (1u32 << 0x001E), 0);
    }

    // HWPX: 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기
    let hwpx_1 = core.export_hwpx_native().unwrap();
    let xml_1 = read_section0_xml(&hwpx_1);
    assert_eq!(xml_1.matches("<hp:fwSpace/>").count(), 2);
    assert_eq!(xml_1.matches('\u{2007}').count(), 2);
    assert_eq!(xml_1.matches("<hp:nbSpace/>").count(), 2);
    assert_eq!(xml_1.matches('\u{00A0}').count(), 2);

    let reopened_hwpx_1 = DocumentCore::from_bytes(&hwpx_1).unwrap();
    let hwpx_2 = reopened_hwpx_1.export_hwpx_native().unwrap();
    let xml_2 = read_section0_xml(&hwpx_2);
    assert_eq!(xml_2.matches("<hp:fwSpace/>").count(), 2);
    assert_eq!(xml_2.matches('\u{2007}').count(), 2);
    assert_eq!(xml_2.matches("<hp:nbSpace/>").count(), 2);
    assert_eq!(xml_2.matches('\u{00A0}').count(), 2);
    let reopened_hwpx_2 = DocumentCore::from_bytes(&hwpx_2).unwrap();
    for para_idx in [1usize, 2usize] {
        let p = &reopened_hwpx_2.document().sections[0].paragraphs[para_idx];
        assert_eq!(p.text, "가\u{2007}나\u{2007}\u{00A0}\u{00A0}다");
        assert_eq!(p.literal_figure_spaces, vec![3]);
        assert!(p.nb_space_is_control_at(4));
        assert!(!p.nb_space_is_control_at(5));
    }

    // HWP5: 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기 (앞 문단 삽입 뒤에도 0x001F 보존)
    let hwp_1 = core.export_hwp_native().unwrap();
    let reopened_hwp_1 = DocumentCore::from_bytes(&hwp_1).unwrap();
    let hwp_2 = reopened_hwp_1.export_hwp_native().unwrap();
    let reopened_hwp_2 = DocumentCore::from_bytes(&hwp_2).unwrap();
    for para_idx in [1usize, 2usize] {
        let p = &reopened_hwp_2.document().sections[0].paragraphs[para_idx];
        assert_eq!(p.text, "가\u{2007}나\u{2007}\u{00A0}\u{00A0}다");
        assert_eq!(p.literal_figure_spaces, vec![3]);
        assert_ne!(p.control_mask & (1u32 << 0x001F), 0);
        assert!(p.nb_space_is_control_at(4));
        assert!(!p.nb_space_is_control_at(5));
        assert_ne!(p.control_mask & (1u32 << 0x001E), 0);
    }
    let cross_hwpx = reopened_hwp_2.export_hwpx_native().unwrap();
    let cross_xml = read_section0_xml(&cross_hwpx);
    assert_eq!(cross_xml.matches("<hp:fwSpace/>").count(), 2);
    assert_eq!(cross_xml.matches('\u{2007}').count(), 2);
    assert_eq!(cross_xml.matches("<hp:nbSpace/>").count(), 2);
    assert_eq!(cross_xml.matches('\u{00A0}').count(), 2);

    // HWPX 재열기 후 기존 <hp:fwSpace/>·<hp:nbSpace/> 문단을 내부 복사·붙여넣기해도 제어 출처가 리터럴로 강등되지 않는다.
    let mut reopened_for_copy = DocumentCore::from_bytes(&hwpx_1).unwrap();
    reopened_for_copy
        .copy_selection_native(0, 1, 0, 1, 7)
        .unwrap();
    reopened_for_copy.insert_paragraph_native(0, 3).unwrap();
    reopened_for_copy.paste_internal_native(0, 3, 0).unwrap();
    let copied_after_reopen_xml =
        read_section0_xml(&reopened_for_copy.export_hwpx_native().unwrap());
    assert_eq!(copied_after_reopen_xml.matches("<hp:fwSpace/>").count(), 3);
    assert_eq!(copied_after_reopen_xml.matches('\u{2007}').count(), 3);
    assert_eq!(copied_after_reopen_xml.matches("<hp:nbSpace/>").count(), 3);
    assert_eq!(copied_after_reopen_xml.matches('\u{00A0}').count(), 3);

    // 외부 HTML 표 셀 붙여넣기(단일 문단 & 다문단)의 리터럴 U+2007은 제어 고정폭 빈칸(<hp:fwSpace/>)으로 승격되지 않는다.
    let mut html_core = DocumentCore::new_empty();
    html_core.create_blank_document_native().unwrap();
    let created: Value =
        serde_json::from_str(&html_core.create_table_native(0, 0, 0, 2, 2).unwrap()).unwrap();
    let t_para = created["paraIdx"].as_u64().unwrap() as usize;
    let t_ctrl = created["controlIdx"].as_u64().unwrap() as usize;
    html_core
        .paste_html_in_cell_native(0, t_para, t_ctrl, 0, 0, 0, "<p>표\u{2007}셀</p>")
        .unwrap();
    let html_hwpx = html_core.export_hwpx_native().unwrap();
    let html_xml = read_section0_xml(&html_hwpx);
    assert_eq!(html_xml.matches("<hp:fwSpace/>").count(), 0);
    assert_eq!(html_xml.matches('\u{2007}').count(), 1);

    // 다문단 HTML 붙여넣기(<p>A\u2007B</p><p>C</p>)에서도 리터럴 U+2007이 유지되어야 한다.
    html_core
        .paste_html_in_cell_native(0, t_para, t_ctrl, 1, 0, 0, "<p>A\u{2007}B</p><p>C</p>")
        .unwrap();
    let multi_xml = read_section0_xml(&html_core.export_hwpx_native().unwrap());
    assert_eq!(multi_xml.matches("<hp:fwSpace/>").count(), 0);
    assert_eq!(multi_xml.matches('\u{2007}').count(), 2);

    // 기존 제어 fwSpace 뒤에 다양한 다문단 HTML(<p>, <br>, <div>, <ul><li>) 리터럴 U+2007을 붙여넣어도
    // 본문·셀 모두에서 제어 1·리터럴 1이 유지되어야 한다(HWPX·HWP 왕복 포함).
    for html in [
        "<p>A\u{2007}B</p><p>C</p>",
        "A\u{2007}B<br>C",
        "<div>A\u{2007}B</div><div>C</div>",
        "<ul><li>A\u{2007}B</li><li>C</li></ul>",
    ] {
        // 본문 붙여넣기
        let mut body_core = DocumentCore::new_empty();
        body_core.create_blank_document_native().unwrap();
        body_core.insert_text_native(0, 0, 0, "X\u{001F}").unwrap();
        body_core.paste_html_native(0, 0, 2, html).unwrap();
        let body_xml = read_section0_xml(&body_core.export_hwpx_native().unwrap());
        assert_eq!(
            body_xml.matches("<hp:fwSpace/>").count(),
            1,
            "body HWPX fwSpace for {html}"
        );
        assert_eq!(
            body_xml.matches('\u{2007}').count(),
            1,
            "body HWPX literal for {html}"
        );
        let body_hwp = body_core.export_hwp_native().unwrap();
        let body_hwp_reopened = DocumentCore::from_bytes(&body_hwp).unwrap();
        let body_hwp_xml = read_section0_xml(&body_hwp_reopened.export_hwpx_native().unwrap());
        assert_eq!(
            body_hwp_xml.matches("<hp:fwSpace/>").count(),
            1,
            "body HWP fwSpace for {html}"
        );
        assert_eq!(
            body_hwp_xml.matches('\u{2007}').count(),
            1,
            "body HWP literal for {html}"
        );

        // 표 셀 붙여넣기
        let mut cell_core = DocumentCore::new_empty();
        cell_core.create_blank_document_native().unwrap();
        let tbl: Value =
            serde_json::from_str(&cell_core.create_table_native(0, 0, 0, 2, 2).unwrap()).unwrap();
        let tp = tbl["paraIdx"].as_u64().unwrap() as usize;
        let tc = tbl["controlIdx"].as_u64().unwrap() as usize;
        cell_core
            .insert_text_in_cell_native(0, tp, tc, 0, 0, 0, "X\u{001F}")
            .unwrap();
        cell_core
            .paste_html_in_cell_native(0, tp, tc, 0, 0, 2, html)
            .unwrap();
        let cell_xml = read_section0_xml(&cell_core.export_hwpx_native().unwrap());
        assert_eq!(
            cell_xml.matches("<hp:fwSpace/>").count(),
            1,
            "cell HWPX fwSpace for {html}"
        );
        assert_eq!(
            cell_xml.matches('\u{2007}').count(),
            1,
            "cell HWPX literal for {html}"
        );
        let cell_hwp = cell_core.export_hwp_native().unwrap();
        let cell_hwp_reopened = DocumentCore::from_bytes(&cell_hwp).unwrap();
        let cell_hwp_xml = read_section0_xml(&cell_hwp_reopened.export_hwpx_native().unwrap());
        assert_eq!(
            cell_hwp_xml.matches("<hp:fwSpace/>").count(),
            1,
            "cell HWP fwSpace for {html}"
        );
        assert_eq!(
            cell_hwp_xml.matches('\u{2007}').count(),
            1,
            "cell HWP literal for {html}"
        );
    }
}

#[test]
fn header_footer_and_footnote_delete_returns_restore_text_for_special_space_undo() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();

    // 머리말: 제어 반띄움 + 리터럴 + 제어 묶음 빈칸 삭제 시 restoreText로 제어 출처 복원
    core.create_header_footer_native(0, true, 0).unwrap();
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머\u{001F}\u{2007}\u{001E}리")
        .unwrap();
    let hf_del: Value = serde_json::from_str(
        &core
            .delete_text_in_header_footer_native(0, true, 0, 0, 1, 3)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        hf_del["deletedText"].as_str(),
        Some("\u{2007}\u{2007}\u{00A0}")
    );
    assert_eq!(
        hf_del["restoreText"].as_str(),
        Some("\u{001F}\u{2007}\u{001E}")
    );
    core.insert_text_in_header_footer_native(
        0,
        true,
        0,
        0,
        1,
        hf_del["restoreText"].as_str().unwrap(),
    )
    .unwrap();

    // 각주: 자동 번호 자리표 뒤 실제 Studio 편집 오프셋(2)에 리터럴 U+2007 + 제어 fwSpace + 제어 nbSpace 혼용 입력
    let fn_created: Value =
        serde_json::from_str(&core.insert_footnote_native(0, 0, 0).unwrap()).unwrap();
    let ctrl_idx = fn_created["controlIdx"].as_u64().unwrap() as usize;
    core.insert_text_in_footnote_native(0, 0, ctrl_idx, 0, 2, "각\u{2007}\u{001F}\u{001E}주")
        .unwrap();
    let fn_del: Value = serde_json::from_str(
        &core
            .delete_text_in_footnote_native(0, 0, ctrl_idx, 0, 3, 3)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        fn_del["deletedText"].as_str(),
        Some("\u{2007}\u{2007}\u{00A0}")
    );
    assert_eq!(
        fn_del["restoreText"].as_str(),
        Some("\u{2007}\u{001F}\u{001E}")
    );
    core.insert_text_in_footnote_native(
        0,
        0,
        ctrl_idx,
        0,
        3,
        fn_del["restoreText"].as_str().unwrap(),
    )
    .unwrap();

    // 복원 후 HWPX 직렬화에서 머리말·각주 각 하위 트리가 리터럴/제어 출처와 순서를 정확히 보존하는지 검증
    let hwpx = core.export_hwpx_native().unwrap();
    let xml = read_section0_xml(&hwpx);

    let header_xml = extract_tag_subtree(&xml, "hp:header");
    assert_eq!(header_xml.matches("<hp:fwSpace/>").count(), 1);
    assert_eq!(header_xml.matches('\u{2007}').count(), 1);
    assert_eq!(header_xml.matches("<hp:nbSpace/>").count(), 1);
    assert!(
        header_xml.find("<hp:fwSpace/>").unwrap() < header_xml.find('\u{2007}').unwrap(),
        "머리말: 제어 fwSpace 뒤 리터럴 U+2007 순서 유지: {header_xml}"
    );

    let footnote_xml = extract_tag_subtree(&xml, "hp:footNote");
    assert_eq!(footnote_xml.matches("<hp:fwSpace/>").count(), 1);
    assert_eq!(footnote_xml.matches('\u{2007}').count(), 1);
    assert_eq!(footnote_xml.matches("<hp:nbSpace/>").count(), 1);
    assert!(
        footnote_xml.find('\u{2007}').unwrap() < footnote_xml.find("<hp:fwSpace/>").unwrap(),
        "각주(자동 번호 자리표 뒤 오프셋): 리터럴 U+2007 뒤 제어 fwSpace 순서 유지: {footnote_xml}"
    );

    // 재열기 후 재저장해도 각주 혼용 순서가 뒤바뀌지 않는다.
    let reopened = DocumentCore::from_bytes(&hwpx).unwrap();
    let hwpx_2 = reopened.export_hwpx_native().unwrap();
    let xml_2 = read_section0_xml(&hwpx_2);
    let footnote_xml_2 = extract_tag_subtree(&xml_2, "hp:footNote");
    assert_eq!(footnote_xml_2.matches("<hp:fwSpace/>").count(), 1);
    assert_eq!(footnote_xml_2.matches('\u{2007}').count(), 1);
    assert!(
        footnote_xml_2.find('\u{2007}').unwrap() < footnote_xml_2.find("<hp:fwSpace/>").unwrap(),
        "각주 2차 저장 왕복 후 리터럴/제어 순서 유지: {footnote_xml_2}"
    );
}
