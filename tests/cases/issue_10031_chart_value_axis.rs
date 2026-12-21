//! #10031: stored and automatic vertical bar chart ticks compared with Hancom 2020 Print.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;

#[test]
fn stored_vertical_axis_step_matches_hancom_print_ticks() {
    for input in [
        include_bytes!("../../samples/issue10031/10031-axis.hwpx").as_slice(),
        include_bytes!("../../samples/issue10031/10031-max-only.hwpx").as_slice(),
        include_bytes!("../../samples/issue10031/10031-auto.hwpx").as_slice(),
    ] {
        let core = DocumentCore::from_bytes(input).unwrap();
        let svg = core.render_page_svg_native(0).unwrap();
        let xml = roxmltree::Document::parse(&svg).unwrap();
        let chart = xml
            .descendants()
            .find(|node| node.attribute("class") == Some("hwp-ooxml-chart"))
            .unwrap();
        let ticks: Vec<_> = chart
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .filter_map(|node| node.text()?.parse::<f64>().ok())
            .collect();
        assert_eq!(ticks, [0., 100., 200., 300., 400., 500.]);
    }
}

#[test]
fn single_series_point_colors_keep_category_legend_and_automatic_range() {
    let core =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue10031/10031-color.hwpx"))
            .unwrap();
    let svg = core.render_page_svg_native(0).unwrap();
    let xml = roxmltree::Document::parse(&svg).unwrap();
    let chart = xml
        .descendants()
        .find(|node| node.attribute("class") == Some("hwp-ooxml-chart"))
        .unwrap();
    let ticks: Vec<_> = chart
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| node.text()?.parse::<f64>().ok())
        .collect();
    assert_eq!(ticks, [2400., 2600., 2800., 3000.]);
    let keys: Vec<_> = chart
        .descendants()
        .filter(|node| node.attribute("class") == Some("hwp-chart-legend-key"))
        .map(|node| node.attribute("fill").unwrap())
        .collect();
    assert_eq!(keys.len(), 5);
    assert!(keys[..4].iter().all(|key| *key == keys[0]));
    assert_ne!(keys[0], "#b1b8be");
    assert_eq!(keys[4], "#063a74");
}
