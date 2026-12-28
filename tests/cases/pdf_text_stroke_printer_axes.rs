//! 관계형·고정형. 인쇄 드라이버의 두 축 반올림 차이와 가져온 문서의 쪽수.
//! 주석 갱신 2026-12-28T15:17:45+09:00. 직전 파일 변경 2026-12-27T01:54:23+09:00 d8f7ceb73c5ce7435369e4cffc694388cac59f2b.
//! 2026-12-28 KST 한컴 Print 대조. 96 dpi, 반경 2px, 실루엣 raw. 측정 코드 f25b2d1a3c7e79cbfd01bd6ef90e5d6c369f788a.
//! issue2164 의견제출서 한컴 PDF를 Fidelity 및 Editable로 가져와 각각 HWPX로 저장하고 재개봉했다.
//! 101-fidelity.hwpx와 101-editable.hwpx는 각각 1쪽. 각 1쪽 및 전쪽 최저는
//! Native 98.30623%, fresh WASM 98.31492%. 합성 경곗값은 원본의 획 연산자와 별도로 검사한다.
//! 전쪽 수치와 입력·인쇄본 및 빌드 식별자는 measurements.tsv, inputs.tsv, builds.tsv 참조.
//! https://github.com/seo-rii/rhwp/tree/9cef117da4cffe64c9e9c0b91c00ab56416c556c/mydocs/pr/assets/issue_536/review-20261228-followup/print12
//!
//! 한컴 PDF 프린터는 `[0.119935 0 0 -0.119869]`처럼 두 축을 따로 반올림한 배율을 쓴다.
//! 획 폭의 축 간 차이가 저장 단위(1/1000pt) 하나를 넘지 않으면 표현할 수 있다.
//! 독립 기대값: 원본 PDF의 연산자(`w`, `cm`, `Tr`)로 계산한 획 폭과 PDF 판독기가 추출한 본문.

#![cfg(feature = "pdf-import")]

use rhwp::parser::pdf::{PdfImportLayout, PdfImportOptions};
use rhwp::DocumentCore;

/// 한컴 PDF 1.3.0.550 출력. `4 w`, `2 Tr`, CTM 0.119935 × 0.119869.
const PRINTED: &[u8] = include_bytes!("../../pdf/issue2164/의견제출서(양식)-hwp-2020.pdf");

fn open(bytes: &[u8], layout: PdfImportLayout) -> Result<DocumentCore, String> {
    let options = PdfImportOptions {
        layout,
        ..Default::default()
    };
    DocumentCore::from_pdf_bytes(bytes, &options).map_err(|error| error.to_string())
}

fn stroke_widths(core: &DocumentCore) -> Vec<u32> {
    let mut widths: Vec<_> = core
        .document()
        .doc_info
        .char_shapes
        .iter()
        .filter_map(|shape| shape.text_paint)
        .map(|paint| paint.width_mpt)
        .collect();
    widths.sort_unstable();
    widths.dedup();
    widths
}

fn page_text(core: &DocumentCore, page: u32) -> String {
    let svg = core.render_page_svg_native(page).unwrap();
    let xml = roxmltree::Document::parse(&svg).unwrap();
    xml.descendants()
        .filter(|n| n.is_text() && n.ancestors().any(|a| a.has_tag_name("text")))
        .filter_map(|n| n.text())
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// 배율 `x`×`y`, 획 폭 `width`로 채움+획 문장 하나를 그리는 A4 한 쪽 PDF.
fn stroked_pdf(x: f64, y: f64, width: f64) -> Vec<u8> {
    let content = format!(
        "q {x} 0 0 {y} 0 0 cm {width} w 2 Tr 0 0 0 RG 0 0 0 rg\n\
         BT /F1 {size} Tf {left} {top} Td (Stroke) Tj ET\nQ\n",
        size = 24.0 / y,
        left = 72.0 / x,
        top = 700.0 / y,
    );
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
         /Resources << /Font << /F1 3 0 R >> >> /Contents 5 0 R >>"
            .to_string(),
        format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ),
    ];
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (index, object) in objects.iter().enumerate() {
        xref.push_str(&format!("{:010} 00000 n \n", pdf.len()));
        pdf.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", index + 1).as_bytes());
    }
    let start = pdf.len();
    pdf.extend_from_slice(
        format!(
            "{xref}trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[test]
fn hancom_printed_text_stroke_opens_in_both_layouts_and_keeps_its_width() {
    for layout in [PdfImportLayout::Fidelity, PdfImportLayout::Editable] {
        let core = open(PRINTED, layout).unwrap();
        assert_eq!(core.page_count(), 1);
        // 4 × 0.119935 = 0.47974pt. 다른 축은 0.479476pt.
        assert!(
            stroke_widths(&core).contains(&480),
            "{:?}",
            stroke_widths(&core)
        );
        let text = page_text(&core, 0);
        assert!(text.contains("질서위반행위규제법"), "{text}");

        let saved = core.export_hwpx_native().unwrap();
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        assert_eq!(stroke_widths(&reopened), stroke_widths(&core));
        assert_eq!(page_text(&reopened, 0), text);
    }
}

#[test]
fn hancom_subset_gothic_extra_keeps_its_family_on_import_and_reopen() {
    // 의견제출서 PDF의 12번 글꼴 INPILL+H2gtrE는 제목과 수신처에만 쓰인다.
    // H2GTRE.TTF의 PostScript 이름을 그대로 쓰면 일반 굵기 대체 글꼴이 선택된다.
    for layout in [PdfImportLayout::Fidelity, PdfImportLayout::Editable] {
        let core = open(PRINTED, layout).unwrap();
        let saved = core.export_hwpx_native().unwrap();
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        for doc in [&core, &reopened] {
            let svg = doc.render_page_svg_native(0).unwrap();
            let xml = roxmltree::Document::parse(&svg).unwrap();
            let extra: String = xml
                .descendants()
                .filter(|n| n.has_tag_name("text"))
                .filter(|n| {
                    n.attribute("font-family")
                        .is_some_and(|family| family.contains("HY견고딕"))
                })
                .filter_map(|n| n.text())
                .flat_map(str::chars)
                .filter(|c| !c.is_whitespace())
                .collect();
            assert_eq!(extra, "의견제출서관악구청장귀하");
        }
    }
}

#[test]
fn stroke_axes_within_one_stored_unit_are_accepted_across_a_rounding_boundary() {
    for (x, y, width) in [
        // 0.28065 / 0.28049pt: 차이는 0.15단위지만 281과 280으로 갈린다.
        (0.119935, 0.119869, 2.34),
        (0.119869, 0.119935, 2.34),
        // 이미 받아들이던 같은 반올림 값.
        (1.0, 1.00001, 1.715),
        // 0.9단위.
        (1.0, 1.0009, 1.0),
        // 한 단위와 같은 경계는 큰 축의 방향과 관계없이 포함한다.
        (1.0, 1.001, 1.0),
        (1.001, 1.0, 1.0),
        (0.999, 1.0, 1.0),
        (1.0, 0.999, 1.0),
    ] {
        let core = open(&stroked_pdf(x, y, width), PdfImportLayout::Editable)
            .unwrap_or_else(|error| panic!("{x} {y} {width}: {error}"));
        assert_eq!(
            stroke_widths(&core),
            [(x * width * 1000.0).round() as u32],
            "{x} {y} {width}"
        );
        assert!(page_text(&core, 0).contains("Stroke"));
    }
}

#[test]
fn stroke_axes_more_than_one_stored_unit_apart_are_still_refused() {
    for (x, y, width) in [
        (1.0, 1.00101, 1.0),
        (1.00101, 1.0, 1.0),
        (1.0, 1.0011, 1.0),
        (0.119935, 0.119869, 20.0),
        (2.0, 1.0, 1.715),
    ] {
        let error = open(&stroked_pdf(x, y, width), PdfImportLayout::Editable)
            .err()
            .unwrap_or_else(|| panic!("{x} {y} {width} accepted"));
        assert!(error.contains("PDF_TEXT_UNSUPPORTED"), "{error}");
    }
}
