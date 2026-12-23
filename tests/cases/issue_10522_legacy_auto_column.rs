//! 관계형: 원본 OLE의 계열·수치·범례·각주를 실제 페이지의 차트 조각이 소비한다.
//! 2026-12-23 Native/fresh WASM 전쪽 98% 이상. 시험 대상 203·206·207쪽은 양쪽 99.67% 이상.
//! 독립 Print와 TSV: mydocs/tech/investigations/issue10522/legacy-auto-column.md.
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn chart_fragments<'a>(node: &'a RenderNode, output: &mut Vec<&'a str>) {
    if let RenderNodeType::RawSvg(raw) = &node.node_type {
        if raw
            .svg
            .contains("data-rhwp-ole-chart-renderer=\"rust-svg\"")
        {
            output.push(&raw.svg);
        }
    }
    for child in &node.children {
        chart_fragments(child, output);
    }
}

fn texts(fragment: &str) -> Vec<String> {
    let xml = roxmltree::Document::parse(fragment).expect("valid chart fragment");
    xml.descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| node.text().map(str::to_owned))
        .collect()
}

#[test]
fn stored_automatic_column_charts_preserve_data_and_print_labels() {
    let bytes =
        std::fs::read("samples/issue10520/1312000-201400067_restriction_overseas_study.hwp")
            .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    for (page, count) in [(203, 1), (206, 1), (207, 2)] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut charts = Vec::new();
        chart_fragments(&tree.root, &mut charts);
        assert_eq!(charts.len(), count, "{page}쪽 차트 수");
        for chart in &charts {
            assert!(!chart.contains(">차트 제목</text>"));
            assert!(chart.contains("font-family=\"휴먼명조\""));
        }
        let visible = texts(charts[0]);
        match page {
            203 => {
                assert_eq!(charts[0].matches("fill=\"#73b1d1\"").count(), 4);
                assert_eq!(visible.iter().filter(|text| *text == "5").count(), 2);
                for label in ["100", "25", "16", "74", "구속적이지", "아니다, 규제가 없다"]
                {
                    assert!(visible.iter().any(|text| text == label), "{label}");
                }
            }
            206 => {
                for label in ["60", "12", "47", "입법자", "로비스트"] {
                    assert!(visible.iter().any(|text| text == label), "{label}");
                }
                assert_eq!(charts[0].matches("fill=\"#73b1d1\"").count(), 6);
                assert_eq!(charts[0].matches("fill=\"#cd6565\"").count(), 6);
            }
            207 => {
                assert!(visible.iter().any(|text| text == "80"));
                let hidden_axis = texts(charts[1]);
                for label in [
                    "74",
                    "61",
                    "70",
                    "26",
                    "15",
                    "13",
                    "20",
                    "17",
                    "입법자(2013)",
                    "로비스트(2009)",
                    "로비스트(2013)",
                ] {
                    assert!(hidden_axis.iter().any(|text| text == label), "{label}");
                }
                assert_eq!(hidden_axis.iter().filter(|text| *text == "0").count(), 4);
                assert!(!hidden_axis.iter().any(|text| text == "80" || text == "%"));
            }
            _ => unreachable!(),
        }
    }
}
