//! 관계형: `export_hwp_native()` 저장본과 adapter 저장본(`export_hwp()`)의 머리말 관계를 검사한다.
//! 주석 갱신: 2026-12-04 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9871] `export_hwp_native()` 는 머리말/꼬리말 필드 마커(U+0015~U+0017)를 컨트롤로 낮추지
//! 않고 그대로 HWP 에 썼다. #7528 의 결함이 adapter 경로(`export_hwp()`)에서만 고쳐지고 이
//! 진입점에는 남아 있었다. 저장본을 다시 열면 쪽 번호·파일 이름과 마커 뒤 글자가 사라진다.
//! 고친 뒤에는 두 진입점이 같은 머리말 컨트롤을 저장한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::{AutoNumberType, Control, FieldType};
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const FILE_NAME: &str = "보고서.hwp";

fn reopen_native(doc: &HwpDocument) -> HwpDocument {
    let bytes = doc.export_hwp_native().expect("native HWP 저장");
    HwpDocument::from_bytes(&bytes).expect("native 저장본 다시 열기")
}

fn reopen_adapter(doc: &HwpDocument) -> HwpDocument {
    let bytes = doc.export_hwp().expect("adapter HWP 저장");
    HwpDocument::from_bytes(&bytes).expect("adapter 저장본 다시 열기")
}

fn header_paragraphs(doc: &HwpDocument) -> Vec<Paragraph> {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| para.controls.iter())
        .find_map(|ctrl| match ctrl {
            Control::Header(header) => Some(header.paragraphs.clone()),
            _ => None,
        })
        .expect("머리말")
}

fn header_controls(doc: &HwpDocument) -> Vec<Control> {
    header_paragraphs(doc)
        .into_iter()
        .flat_map(|para| para.controls)
        .collect()
}

fn page_text(doc: &HwpDocument, page: u32) -> String {
    doc.extract_page_text_native(page).expect("쪽 텍스트")
}

fn doc_with_template(template: u8) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    doc.set_file_name(FILE_NAME);
    doc.apply_hf_template_native(0, true, 0, template)
        .expect("머리말 마당");
    doc
}

/// 마당 2(쪽 번호)·4(쪽 번호+파일 이름)·5·10(파일 이름+쪽 번호)을 native 로 저장해도
/// adapter 저장과 같은 바이트가 나오고, 다시 연 머리말이 저장 전과 같다.
#[test]
fn native_hwp_save_writes_header_fields_like_adapter_save() {
    for template in [2u8, 4, 5, 10] {
        let doc = doc_with_template(template);
        let before = page_text(&doc, 0);
        assert!(
            before.contains('1'),
            "마당 {template} 저장 전 머리말: {before:?}"
        );

        let native = doc.export_hwp_native().expect("native HWP 저장");
        let adapter = doc.export_hwp().expect("adapter HWP 저장");
        assert!(
            native == adapter,
            "마당 {template}: HWP 출처 문서의 native 저장은 adapter 저장과 같아야 한다"
        );

        let reopened = HwpDocument::from_bytes(&native).expect("native 저장본 다시 열기");
        assert_eq!(
            page_text(&reopened, 0),
            before,
            "마당 {template} native 저장본도 같은 머리말을 그려야 한다"
        );
        let controls = header_controls(&reopened);
        assert!(
            controls.iter().any(|ctrl| matches!(
                ctrl,
                Control::AutoNumber(number) if number.number_type == AutoNumberType::Page
            )),
            "마당 {template} native 저장본 머리말에 쪽 번호 자동 번호가 있어야 한다: {controls:?}"
        );
        if template != 2 {
            assert!(
                controls.iter().any(|ctrl| matches!(
                    ctrl,
                    Control::Field(field)
                        if field.field_type == FieldType::Path && field.command == "$F"
                )),
                "마당 {template} native 저장본 머리말에 파일 이름 필드가 있어야 한다: {controls:?}"
            );
        }
    }
}

/// 저장 → 다시 열기 → 다시 저장 → 다시 열기에서도 머리말이 그대로다.
#[test]
fn native_hwp_resave_keeps_header_fields() {
    let doc = doc_with_template(4);
    let before = page_text(&doc, 0);

    let first = reopen_native(&doc);
    assert_eq!(page_text(&first, 0), before, "첫 저장본");
    let second = reopen_native(&first);
    assert_eq!(page_text(&second, 0), before, "다시 저장한 저장본");
    assert_eq!(
        header_controls(&second).len(),
        header_controls(&first).len(),
        "다시 저장해도 머리말 컨트롤 수가 같아야 한다"
    );
}

/// 필드 넣기로 넣은 쪽 번호·전체 쪽수도 native 저장본의 둘째 쪽에서 같은 수로 그려진다.
#[test]
fn inserted_page_fields_survive_native_save() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    doc.insert_text_native(0, 0, 0, &"가나다라마바사 ".repeat(1_500))
        .expect("여러 쪽 본문");
    assert!(doc.page_count() >= 2, "여러 쪽 전제");
    doc.create_header_footer_native(0, true, 0)
        .expect("머리말 생성");
    doc.insert_text_in_header_footer_native(0, true, 0, 0, 0, "/")
        .expect("머리말 입력");
    doc.insert_field_in_hf_native(0, true, 0, 0, 0, 1)
        .expect("쪽 번호 필드");
    doc.insert_field_in_hf_native(0, true, 0, 0, 2, 2)
        .expect("전체 쪽수 필드");
    let total = doc.page_count();
    let header_line = |text: String| text.lines().next().unwrap_or_default().to_string();
    assert_eq!(
        header_line(page_text(&doc, 1)),
        format!("2/{total}"),
        "저장 전"
    );

    let reopened = reopen_native(&doc);
    assert_eq!(reopened.page_count(), total, "쪽 수");
    assert_eq!(
        header_line(page_text(&reopened, 1)),
        format!("2/{total}"),
        "native 저장본도 쪽 번호와 전체 쪽수를 그려야 한다"
    );
}

/// native 저장도 편집 중인 문서를 바꾸지 않는다 — 마커는 그대로이고 컨트롤은 생기지 않는다.
#[test]
fn native_hwp_save_leaves_the_live_header_unchanged() {
    let doc = doc_with_template(4);
    let before: Vec<String> = header_paragraphs(&doc)
        .into_iter()
        .map(|p| p.text)
        .collect();

    doc.export_hwp_native().expect("native HWP 저장");

    let after: Vec<String> = header_paragraphs(&doc)
        .into_iter()
        .map(|p| p.text)
        .collect();
    assert_eq!(after, before);
    assert!(
        header_controls(&doc).is_empty(),
        "편집 문서에는 컨트롤을 넣지 않는다"
    );
}

/// 반례: 필드가 없는 머리말은 종전처럼 복제 없이 live IR 을 그대로 직렬화한다.
#[test]
fn header_without_fields_keeps_the_live_ir_path() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    doc.create_header_footer_native(0, true, 0)
        .expect("머리말 생성");
    doc.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머리말")
        .expect("머리말 입력");

    let native = doc.export_hwp_native().expect("native HWP 저장");
    let live = rhwp::serialize_document(doc.document()).expect("live IR 직렬화");
    assert!(
        native == live,
        "필드가 없으면 저장 바이트가 live IR 직렬화와 같아야 한다"
    );

    let reopened = HwpDocument::from_bytes(&native).expect("다시 열기");
    assert_eq!(page_text(&reopened, 0), page_text(&doc, 0));
    assert!(
        header_controls(&reopened).is_empty(),
        "필드 컨트롤이 생기면 안 된다"
    );
}
