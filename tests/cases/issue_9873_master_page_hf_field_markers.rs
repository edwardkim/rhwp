//! 관계형: 바탕쪽 필드의 저장 전후 관계(글·컨트롤·필드 범위)를 검사한다.
//! 주석 갱신: 2026-12-04 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9873] 바탕쪽 문단에 `insert_field_in_hf_native`(applyTo 16+n)로 넣은 쪽 번호·파일 이름
//! 마커는 편집 화면에 그려지지만, 저장 변환(`lower_header_footer_field_markers`)이 머리말·
//! 꼬리말만 걸어 HWP·HWPX 저장본에서 사라졌다. 바탕쪽은 구역 정의와 문단 안 구역 정의
//! 컨트롤 사본 두 곳에 있으므로 두 곳 모두 컨트롤로 바뀌어야 한다.
//!
//! `export_hwp_native()` 는 머리말 필드부터 낮추지 않는다(#9871, PR #9872). 그 진입점은
//! #9872 가 다루므로 이 시험은 adapter HWP 저장과 HWPX 저장을 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::{AutoNumberType, Control, FieldType};
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const FILE_NAME: &str = "보고서.hwp";
const MASTER_TEXT: &str = "바탕쪽 ";

#[derive(Clone, Copy, Debug)]
enum Save {
    Hwp,
    Hwpx,
}

const SAVES: [Save; 2] = [Save::Hwp, Save::Hwpx];

fn reopen(doc: &HwpDocument, save: Save) -> HwpDocument {
    let bytes = match save {
        Save::Hwp => doc.export_hwp().expect("HWP 저장"),
        Save::Hwpx => doc.export_hwpx().expect("HWPX 저장"),
    };
    HwpDocument::from_bytes(&bytes).expect("저장본 다시 열기")
}

fn master_paragraphs(doc: &HwpDocument) -> Vec<Paragraph> {
    doc.document().sections[0]
        .section_def
        .master_pages
        .iter()
        .flat_map(|master| master.paragraphs.iter().cloned())
        .collect()
}

fn has_page_number(para: &Paragraph) -> bool {
    para.controls.iter().any(|ctrl| {
        matches!(ctrl, Control::AutoNumber(number) if number.number_type == AutoNumberType::Page)
    })
}

/// 파일 경로 필드가 감싼 글.
fn file_name_field_text(para: &Paragraph) -> Option<String> {
    let range = para.field_ranges.iter().find(|range| {
        matches!(
            para.controls.get(range.control_idx),
            Some(Control::Field(field)) if field.field_type == FieldType::Path && field.command == "$F"
        )
    })?;
    Some(
        para.text
            .chars()
            .skip(range.start_char_idx)
            .take(range.end_char_idx - range.start_char_idx)
            .collect(),
    )
}

/// 빈 문서의 바탕쪽(`options`)에 "바탕쪽 " + 쪽 번호 + 파일 이름을 넣는다.
fn doc_with_master_fields(options: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    doc.set_file_name(FILE_NAME);
    let created = doc
        .create_master_page_native(0, options)
        .expect("바탕쪽 만들기");
    let apply_to = created
        .split("\"applyTo\":")
        .nth(1)
        .and_then(|rest| rest.trim_end_matches('}').parse::<u8>().ok())
        .expect("바탕쪽 applyTo");
    doc.insert_text_in_header_footer_native(0, true, apply_to, 0, 0, MASTER_TEXT)
        .expect("바탕쪽 글");
    doc.insert_field_in_hf_native(0, true, apply_to, 0, 4, 1)
        .expect("쪽 번호 필드");
    doc.insert_field_in_hf_native(0, true, apply_to, 0, 5, 3)
        .expect("파일 이름 필드");
    doc
}

fn assert_master_fields(doc: &HwpDocument, label: &str) {
    let paras = master_paragraphs(doc);
    let para = paras
        .first()
        .unwrap_or_else(|| panic!("{label}: 바탕쪽 문단"));
    // 쪽 번호는 자동 번호 자리표 한 글자, 파일 이름은 필드가 감싼 글로 남는다.
    assert_eq!(
        para.text,
        format!("{MASTER_TEXT} {FILE_NAME}"),
        "{label}: 바탕쪽 글"
    );
    assert!(
        has_page_number(para),
        "{label}: 바탕쪽에 쪽 번호 자동 번호가 있어야 한다: {:?}",
        para.controls
    );
    assert_eq!(
        file_name_field_text(para).as_deref(),
        Some(FILE_NAME),
        "{label}: 바탕쪽 파일 이름 필드는 파일 이름을 감싸야 한다"
    );
}

#[test]
fn master_page_fields_survive_save_and_reopen() {
    let doc = doc_with_master_fields(r#"{"applyTo":0}"#);

    for save in SAVES {
        assert_master_fields(&reopen(&doc, save), &format!("{save:?}"));
    }
}

/// 저장 → 다시 열기 → 다시 저장 → 다시 열기에서도 바탕쪽 필드가 남는다.
#[test]
fn master_page_fields_survive_resave() {
    let doc = doc_with_master_fields(r#"{"applyTo":0}"#);
    for save in SAVES {
        let first = reopen(&doc, save);
        let second = reopen(&first, save);
        assert_master_fields(&second, &format!("{save:?} 다시 저장"));
        assert_eq!(
            master_paragraphs(&second)[0].controls.len(),
            master_paragraphs(&first)[0].controls.len(),
            "{save:?}: 다시 저장해도 바탕쪽 컨트롤 수가 같아야 한다"
        );
    }
}

/// 마지막 쪽 바탕쪽(확장 바탕쪽)은 HWP 에서 구역 끝 목록으로 저장된다 — 구역 정의의 사본을 쓴다.
#[test]
fn last_page_master_page_fields_survive_save_and_reopen() {
    let doc = doc_with_master_fields(r#"{"kind":"last"}"#);
    for save in SAVES {
        assert_master_fields(&reopen(&doc, save), &format!("마지막 쪽 {save:?}"));
    }
}

/// 저장은 편집 중인 바탕쪽을 바꾸지 않는다 — 마커는 그대로이고 컨트롤은 생기지 않는다.
#[test]
fn saving_leaves_the_live_master_page_unchanged() {
    let doc = doc_with_master_fields(r#"{"applyTo":0}"#);
    let before = master_paragraphs(&doc)[0].text.clone();
    for save in SAVES {
        reopen(&doc, save);
    }
    let after = &master_paragraphs(&doc)[0];
    assert_eq!(after.text, before);
    assert!(
        after.controls.is_empty(),
        "편집 문서에는 컨트롤을 넣지 않는다"
    );
}

/// 반례: 필드 없는 바탕쪽 글은 컨트롤 없이 그대로 저장된다.
#[test]
fn master_page_without_fields_keeps_plain_text() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    doc.create_master_page_native(0, r#"{"applyTo":0}"#)
        .expect("바탕쪽 만들기");
    doc.insert_text_in_header_footer_native(0, true, 16, 0, 0, MASTER_TEXT)
        .expect("바탕쪽 글");
    for save in SAVES {
        let reopened = reopen(&doc, save);
        let para = &master_paragraphs(&reopened)[0];
        assert_eq!(para.text, MASTER_TEXT, "{save:?}");
        assert!(
            para.controls.is_empty(),
            "{save:?}: 필드 컨트롤이 생기면 안 된다"
        );
    }
}
