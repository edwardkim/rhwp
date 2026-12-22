//! 관계형: Native 99.42%, fresh WASM 99.42% (Hancom 2020 Print), 원본 PDF 양쪽 100.00%.
//! 주석 갱신: 2026-12-23. 원본 resource-limit.pdf 43쪽 및 한컴 2020 단면 Print.
//! 전각 공백의 편집 문단 소유와 글자폭 보존, 화면 px 고정 없음.
//! 근거: mydocs/tech/investigations/issue10672/analysis.md.
#![cfg(feature = "pdf-import")]
use rhwp::renderer::{
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    TextStyle,
};
use rhwp::{model::control::Control, parser::pdf::PdfImportOptions, DocumentCore};

#[test]
fn missing_ideographic_space_metric_keeps_fullwidth_without_changing_other_spaces() {
    let measurer = EmbeddedTextMeasurer;
    for family in [
        "__unregistered_space_control__",
        "HCRBatang",
        "Malgun Gothic",
    ] {
        let style = TextStyle {
            font_family: family.into(),
            font_size: 20.,
            ratio: 1.,
            ..Default::default()
        };
        let advance = |text: &str| measurer.compute_char_positions(text, &style)[1];
        assert!(
            (advance("\u{3000}A") - 20.).abs() < 0.02,
            "ideographic space: {family}"
        );
        assert!(
            (advance(" A") - advance("\u{00a0}A")).abs() < 0.02,
            "ASCII/NBSP retain their shared contract"
        );
        assert!(advance(" A") < advance("\u{3000}A"));
        assert!(
            (advance("\u{2007}A") - 5.).abs() < 0.02,
            "HWP figure space remains a quarter em"
        );
    }
}

#[test]
fn type3_ideographic_space_preserves_editable_table_cell() {
    let input = include_bytes!("../../samples/issue7957/resource-limit.pdf");
    let options = PdfImportOptions {
        source_pages: Some(vec![42]),
        ..Default::default()
    };
    let core = DocumentCore::from_pdf_bytes(input, &options).unwrap();
    let contract = |core: &DocumentCore| {
        let doc = core.document();
        let owners: Vec<_> = doc
            .sections
            .iter()
            .flat_map(|s| &s.paragraphs)
            .flat_map(|p| &p.controls)
            .filter_map(|control| match control {
                Control::Table(table) => Some(table.as_ref()),
                _ => None,
            })
            .flat_map(|table| &table.cells)
            .flat_map(|cell| &cell.paragraphs)
            .filter(|p| p.text == "\u{3000}행정종합관찰관")
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "space and label share one editable cell paragraph"
        );
        let run = owners[0].char_shapes.first().unwrap();
        assert_eq!(run.start_pos, 0);
        let shape = &doc.doc_info.char_shapes[run.char_shape_id as usize];
        assert!(
            (95..=105).contains(&shape.ratios[0]),
            "source blank remains one em"
        );
        assert_eq!(core.page_count(), 1);
    };
    contract(&core);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        contract(&DocumentCore::from_bytes(&bytes).unwrap());
    }
}
