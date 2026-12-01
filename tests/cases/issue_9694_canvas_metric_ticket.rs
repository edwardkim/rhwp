//! 공개 측정 세션에서 재사용한 문서/글꼴 세대가 이전 요청을 되살리지 않는지 확인한다.
use rhwp::document_core::{CanvasMetricBatch, CanvasMetricReply};
use rhwp::renderer::supplemental_metrics::{MetricBackend, MetricContext, MetricError};
use rhwp::DocumentCore;

fn context(fonts: u64) -> MetricContext {
    MetricContext {
        document_generation: 7,
        font_generation: fonts,
        backend: MetricBackend::Canvas2d,
    }
}

fn replies(batch: &CanvasMetricBatch, advance: f64) -> Vec<CanvasMetricReply> {
    batch
        .requests
        .iter()
        .map(|request| CanvasMetricReply {
            key: request.key.clone(),
            cluster: request.cluster.clone(),
            font: request.font.clone(),
            resolved_font: request.font.clone(),
            measured_advance_px: advance,
        })
        .collect()
}

#[test]
fn same_document_object_never_reuses_canvas_reply_tickets() {
    let mut core = DocumentCore::new_empty();
    let fill_blank = |core: &mut DocumentCore| {
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "가😀🫠").unwrap();
    };
    fill_blank(&mut core);
    let source = core.export_hwpx_native().unwrap();
    let expected = context(9);
    for reset in ["fonts", "blank", "load"] {
        if reset == "load" {
            core.load_bytes(&source, None).unwrap();
        } else {
            fill_blank(&mut core);
        }
        let old = core.collect_canvas_metric_requests(expected).unwrap();
        assert_eq!(old.requests.len(), 2);
        match reset {
            "fonts" => {
                core.collect_canvas_metric_requests(context(10)).unwrap();
            }
            "blank" => fill_blank(&mut core),
            "load" => core.load_bytes(&source, None).unwrap(),
            _ => unreachable!(),
        }
        let current = core.collect_canvas_metric_requests(expected).unwrap();
        assert_eq!(current.requests.len(), old.requests.len());
        for (previous, latest) in old.requests.iter().zip(&current.requests) {
            assert_eq!(previous.key, latest.key);
            assert_eq!(previous.cluster, latest.cluster);
            assert_eq!(previous.font, latest.font);
        }
        assert_eq!(
            core.register_canvas_metric_replies(expected, old.revision, replies(&old, 37.0)),
            Err(MetricError::ContextMismatch),
            "{reset}: an old batch must not consume its replacement"
        );
        assert!(current.revision > old.revision, "{reset}: newer ticket");
        assert!(core
            .register_canvas_metric_replies(expected, current.revision, replies(&current, 24.0))
            .unwrap());
    }
}
