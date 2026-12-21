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
