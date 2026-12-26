//! 관계형 — 호환 PDF의 글자층은 원문의 낱말 사이 공백을 잃지 않는다.
//! 주석 갱신: 2026-12-25 12:20 KST (새 파일)
//!
//! 호환 PDF는 쪽 SVG를 바꿔 만든다. SVG 작성기가 잉크 없는 공백을 내보내지 않아 PDF에 공백
//! 문자가 하나도 없었고, 복사·검색·낭독 도구가 글자 간격으로 띄어쓰기를 추측했다.
//! 같은 문서의 한컴 Print PDF `pdf/issue9213/labor-survey-2022h1-caption-ladder-2020.pdf`는
//! 1~3쪽에 공백 문자 260개를 가진다. 수정 전 0개, 수정 후 251개이며 다른 글자는 셋 다 1,081개다.
//! 잉크가 없는 글자층의 계약이라 쪽 모양의 실루엣 측정은 해당하지 않는다.
//!
//! - PDF가 가진 문자를 읽는다. 추출기의 간격 추정에 기대지 않는다.
//! - SVG를 산출하는 경로는 공백을 내보내지 않는 기존 계약을 유지한다.
#![cfg(all(not(target_arch = "wasm32"), feature = "pdf-import"))]

use pdf_oxide::document::PdfDocument;
use pdf_oxide::import_limits::PdfImportLimits;
use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx";

#[test]
fn pdf_text_layer_keeps_word_spaces_and_svg_does_not() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("시험 문서")).expect("열기");
    let pdf = core
        .render_pages_pdf_native_with_options(&[0], &Default::default())
        .expect("1쪽 PDF");
    let characters: String = PdfDocument::from_bytes_with_limits(pdf, PdfImportLimits::default())
        .expect("PDF 열기")
        .extract_chars(0)
        .expect("PDF 글자")
        .into_iter()
        .map(|character| character.char)
        .collect();
    for phrase in ["보 도 자 료", "2022. 6. 29.(수) 12:00"] {
        assert!(characters.contains(phrase), "`{phrase}` 없음: {characters}");
    }

    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let svg = core
            .render_page_svg_layer_with_profile_native(0, profile)
            .expect("1쪽 SVG");
        assert!(
            !svg.contains(" </text>") && !svg.contains("xml:space"),
            "{profile:?} SVG에 공백이 생겼다"
        );
    }
}
