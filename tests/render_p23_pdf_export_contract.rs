//! 고정형: 검사 대상 — PDF 내보내기 응답 형식과 오류 처리.
//! 주석 갱신: 2026-11-01T06:05:18+09:00; 직전 파일 커밋: 2026-06-11T23:34:29+09:00 (`99fadab8c49f43c3906bdf1d1130e70fcd8df5ff`).
//! 입력·기준: `samples/re-03-latin-only-hancom.hwp`와 PDF 내보내기 API.
//! 출력 API 계약을 검사하며 화면 시각 일치율은 측정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::error::HwpError;
use rhwp::wasm_api::HwpDocument;
use std::path::Path;

fn sample_doc() -> HwpDocument {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/re-03-latin-only-hancom.hwp");
    let bytes =
        std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    HwpDocument::from_bytes(&bytes).expect("load PDF export fixture")
}

fn assert_pdf_bytes(bytes: &[u8]) {
    let end = bytes
        .iter()
        .rposition(|byte| !byte.is_ascii_whitespace())
        .map(|idx| idx + 1)
        .unwrap_or(0);
    let trimmed = &bytes[..end];

    assert!(
        bytes.starts_with(b"%PDF-"),
        "PDF export should return a PDF header"
    );
    assert!(
        trimmed.ends_with(b"%%EOF"),
        "PDF export should return a complete PDF file"
    );
}

#[test]
fn document_core_exports_single_page_pdf() {
    let doc = sample_doc();

    let pdf = doc
        .render_page_pdf_native(0)
        .expect("single page PDF export should succeed");

    assert_pdf_bytes(&pdf);
}

#[test]
fn document_core_exports_explicit_page_selection_pdf() {
    let doc = sample_doc();

    let pdf = doc
        .render_pages_pdf_native(&[0])
        .expect("page selection PDF export should succeed");

    assert_pdf_bytes(&pdf);
}

#[test]
fn document_core_exports_full_document_pdf() {
    let doc = sample_doc();

    let pdf = doc
        .render_document_pdf_native()
        .expect("full document PDF export should succeed");

    assert_pdf_bytes(&pdf);
}

#[test]
fn document_core_pdf_export_rejects_empty_page_selection() {
    let doc = sample_doc();

    let err = doc
        .render_pages_pdf_native(&[])
        .expect_err("empty page selection should be rejected");

    assert!(
        matches!(err, HwpError::RenderError(ref message) if message.contains("at least one page")),
        "unexpected error: {err:?}"
    );
}

#[test]
fn document_core_pdf_export_preserves_page_range_errors() {
    let doc = sample_doc();

    let err = doc
        .render_pages_pdf_native(&[0, 99])
        .expect_err("out-of-range pages should be rejected");

    assert!(
        matches!(err, HwpError::PageOutOfRange(99)),
        "unexpected error: {err:?}"
    );
}

#[cfg(feature = "pdf-import")]
#[test]
fn svg_pdf_outline_keeps_document_order_but_targets_selected_output_pages() {
    use pdf_oxide::outline::Destination;

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/pr4093/outline_navigation_panel_demo.hwpx");
    let doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let bytes = doc.render_pages_pdf_native(&[1, 0]).unwrap();
    let pdf = pdf_oxide::PdfDocument::from_bytes_with_limits(bytes, Default::default()).unwrap();
    let items = pdf.get_outline().unwrap().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "1. 총칙");
    assert!(matches!(items[0].dest, Some(Destination::PageIndex(1))));
    assert_eq!(items[0].children[0].title, "가. 목적");
    assert_eq!(items[0].children[0].children[0].title, "1) 배경");
    assert_eq!(items[1].title, "2. 본문 규정");
    assert!(matches!(items[1].dest, Some(Destination::PageIndex(0))));
}

#[cfg(feature = "pdf-import")]
#[test]
fn svg_pdf_without_outline_paragraphs_has_no_outline_dictionary() {
    let bytes = sample_doc().render_document_pdf_native().unwrap();
    let pdf = pdf_oxide::PdfDocument::from_bytes_with_limits(bytes, Default::default()).unwrap();
    assert!(pdf.get_outline().unwrap().is_none());
}
