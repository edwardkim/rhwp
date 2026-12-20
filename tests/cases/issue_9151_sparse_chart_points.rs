//! #9151: absent chart cache points retain their logical category and edit address.
use rhwp::document_core::{
    queries::{
        chart_csv::{from_csv, to_csv},
        chart_extract::{collect_charts, zip_chart_xml},
    },
    DocumentCore,
};
use rhwp::ooxml_chart::{parser::parse_chart_xml, renderer::render_chart_svg};
use serde_json::{json, Value};

const SOURCE: &[u8] = include_bytes!("../fixtures/issue9151/sparse-column.hwpx");

fn chart_data(core: &DocumentCore) -> Value {
    let value: Value =
        serde_json::from_str(&core.get_chart_data_by_index_native(0).unwrap()).unwrap();
    assert_eq!(value["ok"], true, "{value}");
    value
}

fn render_chart(core: &DocumentCore) -> rhwp::ooxml_chart::OoxmlChart {
    let chart = collect_charts(core.document()).remove(0);
    let xml = zip_chart_xml(core.document(), &chart).unwrap();
    parse_chart_xml(&xml).unwrap()
}

#[test]
fn sparse_cache_reads_exports_and_fills_the_correct_logical_point() {
    let mut core = DocumentCore::from_bytes(SOURCE).unwrap();
    let initial = chart_data(&core);
    assert_eq!(
        initial["series"][0]["values"],
        json!(["-42.5", "0", "", "4.5"])
    );
    assert_eq!(
        initial["labels"],
        json!(["항목 1", "항목 2", "항목 3", "항목 4"])
    );
    let modeled = render_chart(&core);
    assert_eq!(modeled.series[0].values, [-42.5, 0.0, 0.0, 4.5]);
    assert_eq!(modeled.series[0].missing_values, [2]);

    let labels: Vec<String> = serde_json::from_value(initial["labels"].clone()).unwrap();
    let series = initial["series"].as_array().unwrap();
    let names: Vec<String> = series
        .iter()
        .map(|s| s["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let values: Vec<Vec<String>> = series
        .iter()
        .map(|s| serde_json::from_value(s["values"].clone()).unwrap())
        .collect();
    let csv = from_csv(&to_csv(&labels, &names, &values, false)).unwrap();
    assert_eq!(csv.labels, labels);
    assert_eq!(csv.values, values);

    let mut wanted = initial["series"].clone();
    wanted[0]["values"][2] = json!("7.25");
    let result: Value = serde_json::from_str(
        &core
            .set_chart_data_by_index_native(0, &json!({"series": wanted}).to_string())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let saved = core.export_hwpx_native().unwrap();
    let reopened = DocumentCore::from_bytes(&saved).unwrap();
    assert_eq!(
        chart_data(&reopened)["series"][0]["values"],
        json!(["-42.5", "0", "7.25", "4.5"])
    );
    assert!(render_chart(&reopened).series[0].missing_values.is_empty());
}

#[test]
fn sparse_cache_structure_truncation_keeps_the_remaining_blank() {
    let mut core = DocumentCore::from_bytes(SOURCE).unwrap();
    let initial = chart_data(&core);
    let mut wanted = initial["series"].clone();
    for series in wanted.as_array_mut().unwrap() {
        series["values"].as_array_mut().unwrap().truncate(3);
    }
    let result: Value = serde_json::from_str(
        &core.set_chart_data_by_index_native(
            0,
            &json!({"structure": true, "labels": ["항목 1", "항목 2", "항목 3"], "series": wanted}).to_string(),
        ).unwrap(),
    ).unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(
        chart_data(&reopened)["series"][0]["values"],
        json!(["-42.5", "0", ""])
    );
    assert_eq!(render_chart(&reopened).series[0].missing_values, [2]);
}

#[test]
fn title_references_and_spaces_survive_rendering() {
    let xml = br#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><c:chart><c:title><c:tx><c:rich><a:p><a:r><a:t>column web </a:t></a:r><a:r><a:t>&lt;value &amp; range&gt;</a:t></a:r></a:p></c:rich></c:tx></c:title><c:plotArea><c:lineChart><c:ser><c:val><c:numLit><c:ptCount val="4"/><c:pt idx="0"><c:v>-42.5</c:v></c:pt><c:pt idx="1"><c:v>0</c:v></c:pt><c:pt idx="3"><c:v>4.5</c:v></c:pt></c:numLit></c:val></c:ser><c:marker val="1"/></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let chart = parse_chart_xml(xml).unwrap();
    assert_eq!(chart.title.as_deref(), Some("column web <value & range>"));
    assert_eq!(chart.series[0].missing_values, [2]);
    let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
    assert!(svg.contains("column web &lt;value &amp; range&gt;"));
    assert!(!svg.contains("NaN"));
    assert_eq!(svg.matches("class=\"hwp-chart-marker\"").count(), 3);
}

#[test]
fn masc_generated_charts_preserve_sparse_data_and_explicit_point_colors() {
    let sources: &[(&[u8], &str, &str)] = &[
        (
            include_bytes!("../fixtures/issue9151/masc/column.hwpx"),
            "column",
            "-42.5",
        ),
        (
            include_bytes!("../fixtures/issue9151/masc/bar.hwpx"),
            "bar",
            "-42.5",
        ),
        (
            include_bytes!("../fixtures/issue9151/masc/line.hwpx"),
            "line",
            "-42.5",
        ),
        (
            include_bytes!("../fixtures/issue9151/masc/pie.hwpx"),
            "pie",
            "42.5",
        ),
    ];
    for (bytes, kind, first) in sources {
        let core = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(
            chart_data(&core)["series"][0]["values"],
            json!([first, "0", "", "4.5"])
        );
        let chart = render_chart(&core);
        assert_eq!(
            chart.title.as_deref(),
            Some(format!("{kind} 웹 검증 <값 & 범위>").as_str())
        );
        assert_eq!(chart.series[0].missing_values, [2]);
        assert_eq!(chart.title_color, Some(0x595959));
        assert!(chart.uses_theme_fonts);
        assert_eq!(chart.title_font_family.as_deref(), Some("HCR Dotum"));
        assert_eq!(chart.title_bold, Some(true));
        let svg = render_chart_svg(&chart, 0.0, 0.0, 600.0, 320.0);
        assert!(svg.contains("#6183d7"));
        if *kind == "pie" {
            assert_eq!(chart.series[0].point_colors.get(&0), Some(&0x6183d7));
            assert_eq!(chart.series[0].point_colors.get(&3), Some(&0xfcd801));
            assert!(svg.contains("#fcd801"));
            assert_eq!(chart.series[0].point_lines.len(), 4);
            assert!(matches!(
                chart.series[0].point_lines.get(&0),
                Some(rhwp::ooxml_chart::LineSpec::Solid {
                    rgb: 0xffffff,
                    width_emu: Some(19050)
                })
            ));
        } else {
            assert_eq!(chart.axes.len(), 2);
            assert!(chart
                .axes
                .iter()
                .all(|axis| axis.label_size_pt == Some(9.0) && axis.label_color == Some(0x595959)));
            // At zero, the category axis and the same value-grid stroke share
            // one drawing operation. The source-declared line is still present.
            assert!(!svg.contains("class=\"hwp-chart-cat-axis\""));
        }
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn print_chart_frame_survives_body_clip_and_horizontal_band_mapping() {
    use rhwp::document_core::queries::rendering::PngExportOptions;
    use rhwp::paint::RenderProfile;

    let core = DocumentCore::from_bytes(include_bytes!("../fixtures/issue9151/masc/bar.hwpx"))
        .expect("MASC generated chart");
    let png = core
        .render_page_png_native_with_profile_and_export_options(
            0,
            RenderProfile::Print,
            &PngExportOptions {
                dpi: Some(96.0),
                scale: Some(1.0),
                ..Default::default()
            },
        )
        .unwrap();
    let pixels = image::load_from_memory(&png).unwrap().to_rgb8();
    // The independent 2024 Print frame runs at x≈95 and x≈698; its vertical
    // range is y≈119..440. The inner chart fills the complete body width, so
    // the frame must still have continuous ink within two CSS pixels of each
    // edge even when the raster band is mapped to an integer device window.
    for (edge, xs) in [("left", 93..=97), ("right", 696..=700)] {
        let ink_rows = (125..435)
            .filter(|&y| {
                xs.clone().any(|x| {
                    let rgb = pixels.get_pixel(x, y).0;
                    rgb.iter().all(|&channel| channel < 232)
                })
            })
            .count();
        assert!(
            ink_rows >= 300,
            "{edge} frame contains only {ink_rows} ink rows"
        );
    }
}
