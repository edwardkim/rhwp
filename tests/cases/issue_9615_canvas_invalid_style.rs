//! #9615: an invalid style cannot abort other Canvas metric requests.
use rhwp::{
    renderer::supplemental_metrics::{MetricBackend, MetricContext},
    DocumentCore,
};

#[test]
fn zero_height_run_keeps_the_valid_neighbour_request() {
    let context = MetricContext {
        document_generation: 1,
        font_generation: 1,
        backend: MetricBackend::Canvas2d,
    };
    let mut valid =
        DocumentCore::from_bytes(include_bytes!("../fixtures/issue9615/valid.hwpx")).unwrap();
    let mut mixed =
        DocumentCore::from_bytes(include_bytes!("../fixtures/issue9615/mixed.hwpx")).unwrap();
    for doc in [&mut valid, &mut mixed] {
        doc.set_hangul2024_compat(false);
        assert_eq!(doc.page_count(), 1);
    }
    let valid = valid.collect_canvas_metric_requests(context).unwrap();
    assert_eq!(valid.requests.len(), 2);
    assert!(valid.requests.iter().any(|request| request.cluster == "😀"));
    let neighbour = valid
        .requests
        .iter()
        .find(|request| request.cluster == "😁")
        .unwrap();
    let actual = mixed.collect_canvas_metric_requests(context).unwrap();
    assert_eq!(actual.requests.len(), 1);
    assert_eq!(actual.requests[0].key, neighbour.key);
    assert_eq!(actual.requests[0].cluster, "😁");
    assert_eq!(actual.requests[0].font, neighbour.font);
    assert!(mixed.build_page_render_tree(0).is_ok());
}
