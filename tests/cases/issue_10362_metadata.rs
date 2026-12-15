//! 관계형. 같은 합성 페이지로 날짜와 보존용 메타데이터의 선택 여부만 바꾼다.
//! PDF 사전과 XMP의 필드를 확인하며 PDF/A 적합성 검사나 시각 측정은 하지 않는다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use chrono::{TimeZone, Timelike, Utc};
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::pdf::{
    layer_trees_to_pdf_with_options, layer_trees_to_pdf_with_source_pages, preflight_direct_pdf,
    DirectPdfExportOptions, DirectPdfFailureStage, DirectPdfPreflightLimits,
    DirectPdfPreflightReason as Reason,
};
use rhwp::renderer::render_tree::{BoundingBox, RectangleNode};
use rhwp::renderer::ShapeStyle;

fn page() -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, 96.0, 96.0);
    let style = ShapeStyle {
        fill_color: Some(0x0000_00ff),
        ..Default::default()
    };
    let op = PaintOp::rectangle(
        BoundingBox::new(8.0, 8.0, 80.0, 80.0),
        RectangleNode::new(0.0, style, None),
    );
    PageLayerTree::with_profile(
        96.0,
        96.0,
        LayerNode::leaf(bounds, None, vec![op]),
        RenderProfile::Print,
    )
}

fn export(options: &DirectPdfExportOptions, name: &str) -> Vec<u8> {
    let pages = [page()];
    assert!(preflight_direct_pdf(&pages, options, Default::default()).is_admitted());
    let pdf = layer_trees_to_pdf_with_options(&pages, options).unwrap();
    if let Some(dir) = std::env::var_os("RHWP_10362_OUTPUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::PathBuf::from(dir).join(name), &pdf).unwrap();
    }
    pdf
}

#[test]
fn defaults_omit_dates_ids_and_archival_metadata() {
    let options = DirectPdfExportOptions::default();
    let pdf = export(&options, "metadata-default.pdf");
    assert_eq!(
        pdf,
        layer_trees_to_pdf_with_options(&[page()], &options).unwrap()
    );
    let text = String::from_utf8_lossy(&pdf);
    for key in [
        "/CreationDate",
        "/ModDate",
        "/Metadata",
        "/OutputIntents",
        "/ID ",
    ] {
        assert!(!text.contains(key), "{key}");
    }
}

#[test]
fn caller_dates_are_independent_and_reproducible() {
    let mut options = DirectPdfExportOptions::default();
    options.created_at = Some(Utc.with_ymd_and_hms(2024, 2, 29, 8, 9, 10).unwrap());
    let first = layer_trees_to_pdf_with_options(&[page()], &options).unwrap();
    let first = String::from_utf8_lossy(&first);
    assert!(first.contains("/CreationDate (D:20240229080910+00'00')"));
    assert!(!first.contains("/ModDate"));
    options.modified_at = Some(Utc.with_ymd_and_hms(2026, 12, 15, 12, 34, 56).unwrap());
    let pdf = export(&options, "metadata-dates.pdf");
    assert_eq!(
        pdf,
        layer_trees_to_pdf_with_options(&[page()], &options).unwrap()
    );
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.contains("/CreationDate (D:20240229080910+00'00')"));
    assert!(text.contains("/ModDate (D:20261215123456+00'00')"));
    assert!(!text.contains("/Metadata"));
}

#[test]
fn invalid_dates_have_document_level_reasons_before_recording() {
    let mut options = DirectPdfExportOptions::default();
    let at = |year| Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 59).unwrap();
    let pages = [page()];
    for bad_date in [
        at(0),
        at(10_000),
        at(2026).with_nanosecond(1).unwrap(),
        at(2026).with_nanosecond(1_000_000_000).unwrap(),
    ] {
        options.created_at = Some(bad_date);
        options.modified_at = Some(bad_date);
        let report = preflight_direct_pdf(&pages, &options, Default::default());
        assert_eq!(report.issues.len(), 2);
        assert_eq!(report.issues[0].reason, Reason::InvalidCreationDate);
        assert_eq!(report.issues[1].reason, Reason::InvalidModificationDate);
        let limits = DirectPdfPreflightLimits {
            max_issues: 1,
            ..Default::default()
        };
        let limited = preflight_direct_pdf(&pages, &options, limits);
        assert!(limited.truncated);
        assert_eq!(limited.work_items_checked, 0);
        for issue in report.issues {
            assert_eq!(issue.location, Default::default());
            let failure =
                layer_trees_to_pdf_with_source_pages(&pages, &[vec![]], &[vec![]], &[8], &options)
                    .unwrap_err();
            assert_eq!(failure.stage, DirectPdfFailureStage::Preflight);
            assert_eq!(failure.reason, Some(issue.reason));
            assert_eq!(failure.message, issue.message);
            assert_eq!((failure.source_page, failure.selection_index), (None, None));
            options.created_at = None;
        }
    }
}

#[test]
fn skia_archival_metadata_includes_xmp_uuid_and_srgb_output_intent() {
    let mut options = DirectPdfExportOptions::default();
    options.pdf_a_metadata = true;
    options.created_at = Some(Utc.with_ymd_and_hms(1, 1, 1, 0, 0, 0).unwrap());
    options.modified_at = Some(Utc.with_ymd_and_hms(9999, 12, 31, 23, 59, 59).unwrap());
    let pdf = export(&options, "metadata-pdfa.pdf");
    let text = String::from_utf8_lossy(&pdf);
    for field in [
        "/Metadata ",
        "/Subtype /XML",
        "<pdfaid:part>2</pdfaid:part>",
        "<pdfaid:conformance>B</pdfaid:conformance>",
        "<xmp:CreateDate>0001-01-01T00:00:00+00:00</xmp:CreateDate>",
        "<xmp:ModifyDate>9999-12-31T23:59:59+00:00</xmp:ModifyDate>",
        "<xmpMM:DocumentID>uuid:",
        "<xmpMM:InstanceID>uuid:",
        "/OutputIntents",
        "/DestOutputProfile ",
        "sRGB IEC61966-2.1",
    ] {
        assert!(text.contains(field), "{field}");
    }
}
