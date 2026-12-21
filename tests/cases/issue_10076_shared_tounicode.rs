//! Distinct Type0 fonts may refer to the same indirect ToUnicode stream.
#![cfg(feature = "pdf-import")]

use pdf_oxide::document::PdfDocument;
use pdf_oxide::import_limits::PdfImportLimits;
use rhwp::parser::pdf::{parse_pdf_with_policy, PdfImportPolicy};
use std::io::Write;

fn pdf_stream(data: &[u8]) -> Vec<u8> {
    let mut stream = format!("<< /Length {} >>\nstream\n", data.len()).into_bytes();
    stream.extend_from_slice(data);
    stream.extend_from_slice(b"\nendstream");
    stream
}

fn cmap() -> Vec<u8> {
    let mut cmap = String::from("1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
    // 35,000 entries, enough for three independent streams to exceed the
    // ordinary 100,000-entry request limit.
    for start in (0..35_000).step_by(256) {
        let end = (start + 255).min(34_999);
        cmap.push_str(&format!(
            "1 beginbfrange\n<{start:04X}> <{end:04X}> <0041>\nendbfrange\n"
        ));
    }
    pdf_stream(cmap.as_bytes())
}

fn pdf(font_count: usize, shared: bool) -> Vec<u8> {
    let map_count = if shared { 1 } else { font_count };
    let font_start = 6 + map_count;
    let font_resources: String = (0..font_count)
        .map(|i| format!("/F{i} {} 0 R ", font_start + i))
        .collect();
    let content: String = (0..font_count)
        .map(|i| format!("BT /F{i} 12 Tf 72 {} Td <00000001> Tj ET\n", 720 - 20 * i))
        .collect();
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << {font_resources} >> >> /Contents 4 0 R >>").into_bytes(),
        pdf_stream(content.as_bytes()),
        b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /TestCJK /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /DW 1000 >>".to_vec(),
    ];
    objects.extend((0..map_count).map(|_| cmap()));
    objects.extend((0..font_count).map(|i| {
        let map_ref = 6 + if shared { 0 } else { i };
        format!("<< /Type /Font /Subtype /Type0 /BaseFont /TestCJK{i} /Encoding /Identity-H /DescendantFonts [5 0 R] /ToUnicode {map_ref} 0 R >>").into_bytes()
    }));
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj", i + 1).unwrap();
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    let count = objects.len() + 1;
    writeln!(pdf, "xref\n0 {count}\n0000000000 65535 f ").unwrap();
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    pdf
}

#[test]
fn shared_indirect_tounicode_is_parsed_once_within_import() {
    let bytes = pdf(3, true);
    let doc =
        PdfDocument::from_bytes_with_limits(bytes.clone(), PdfImportLimits::default()).unwrap();
    let extracted = doc.extract_text(0).unwrap();
    assert_eq!(
        extracted.split_whitespace().collect::<Vec<_>>(),
        ["AB", "AB", "AB"]
    );
    let imported = parse_pdf_with_policy(&bytes, &Default::default(), PdfImportPolicy::default())
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(imported.metadata.source_page_count, 1);
}

#[test]
fn separate_indirect_cmaps_and_lower_limits_still_charge_the_request() {
    let control = pdf(2, false);
    assert!(
        parse_pdf_with_policy(&control, &Default::default(), PdfImportPolicy::default()).is_ok()
    );
    for (bytes, limit) in [(pdf(3, false), 100_000), (pdf(3, true), 34_999)] {
        let mut policy = PdfImportPolicy::default();
        policy.backend.cmap_entries = limit;
        let error = parse_pdf_with_policy(&bytes, &Default::default(), policy)
            .err()
            .expect("CMap limit must reject excess entries");
        assert!(error.to_string().contains("CMap entries"), "{error:?}");
    }
}
