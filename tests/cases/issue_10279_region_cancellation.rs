//! 관계형. 합성 빈 문서에서 일반 영역과 패치의 중단·재시도·최신 요청 우선순위를 검사한다.
//! 주석 갱신 2026-12-13T21:28:09+09:00.
//! 같은 API의 픽셀과 완료 상태를 대조하므로 독립 한컴 PDF 대비 Native·fresh WASM 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCancelOutcome as Cancel, NativeRuntimeCommand as Command,
    NativeRuntimeConfig, NativeRuntimeError, NativeRuntimeOutput as Output, NativeRuntimeRegion,
    NativeRuntimeSkipReason,
};
use std::time::Duration;

const REGION: NativeRuntimeRegion = NativeRuntimeRegion {
    x: -0.25,
    y: 0.5,
    width: 128.75,
    height: 127.25,
};
const SCALE: f64 = 1.25;

#[test]
fn region_and_patch_supersede_each_other_only_after_acceptance() {
    // The fractional window encloses [-1, 161) x [0, 160) on the pixel grid.
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig {
        max_outstanding: 3,
        max_pending_bytes: 2 * 162 * 160 * 4,
    })
    .unwrap();
    let next = |runtime: &mut NativeRuntime| {
        runtime
            .recv_timeout(Duration::from_secs(30))
            .unwrap()
            .unwrap()
    };
    runtime.try_submit(Command::New { replace: None }).unwrap();
    let Output::Info(info) = next(&mut runtime).result.unwrap() else {
        panic!("missing document");
    };
    let target = info.target();
    let font_generation = info.font_generation;
    let exact = || Command::RenderRegion {
        target,
        font_generation,
        page: 0,
        region: REGION,
        scale: SCALE,
    };
    let patch = |region| Command::RenderPatch {
        target,
        font_generation,
        page: 0,
        region,
        scale: SCALE,
    };
    for (older, newer, cancel) in [
        (exact(), patch(REGION), false),
        (patch(REGION), exact(), false),
        (exact(), patch(REGION), true),
        (patch(REGION), exact(), true),
    ] {
        let older = runtime.try_submit(older).unwrap();
        let outcome = cancel.then(|| runtime.cancel(older));
        let newer = runtime.try_submit(newer).unwrap();
        // Even a successful cancellation keeps its reservation until receipt.
        assert_eq!(
            runtime.try_submit(exact()).unwrap_err().error,
            NativeRuntimeError::ByteCapacity
        );
        let oversized = patch(NativeRuntimeRegion {
            width: 2048.0,
            height: 2048.0,
            ..REGION
        });
        assert_eq!(
            runtime.try_submit(oversized).unwrap_err().error,
            NativeRuntimeError::InvalidArgument
        );
        let first = next(&mut runtime);
        assert_eq!(first.request_id, older);
        match outcome {
            Some(Cancel::Cancelled) => assert!(matches!(first.result, Ok(Output::Cancelled))),
            Some(Cancel::TooLate) | None => assert!(matches!(
                first.result,
                Ok(Output::Skipped(NativeRuntimeSkipReason::SupersededRender))
            )),
            Some(Cancel::Unknown) => panic!("unread render disappeared"),
        }
        assert_eq!(runtime.cancel(older), Cancel::Unknown);
        let latest = next(&mut runtime);
        assert_eq!(latest.request_id, newer);
        #[cfg(feature = "native-skia")]
        assert!(matches!(latest.result, Ok(Output::Frame { .. })));
        #[cfg(not(feature = "native-skia"))]
        assert_eq!(latest.result.unwrap_err().code, "featureDisabled");
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn cancellation_at_each_stage_discards_the_frame_and_allows_retry() {
    use rhwp::native_host::NativeDocumentSession;
    let session = NativeDocumentSession::new_blank().unwrap();
    let region = REGION.into();
    for patch in [false, true] {
        let render = || {
            if patch {
                session.render_patch(0, region, SCALE)
            } else {
                session.render_region(0, region, SCALE)
            }
            .unwrap()
        };
        let cancellable = |callback: &mut dyn FnMut() -> bool| {
            if patch {
                session.render_patch_cancellable(0, region, SCALE, callback)
            } else {
                session.render_region_cancellable(0, region, SCALE, callback)
            }
            .unwrap()
        };
        for warm in [false, true] {
            let reset = || {
                session.clear_caches();
                if warm {
                    session.render_region(0, region, SCALE).unwrap();
                    assert_eq!(session.region_cache_stats().entries, 1);
                }
            };
            reset();
            let expected = render();
            reset();
            let mut stages = 0;
            let frame = cancellable(&mut || {
                stages += 1;
                true
            })
            .unwrap();
            assert!(
                stages
                    >= if warm {
                        2
                    } else if patch {
                        3
                    } else {
                        4
                    },
                "missing cancellation boundary"
            );
            assert_eq!(
                (frame.origin_x, frame.origin_y),
                (expected.origin_x, expected.origin_y)
            );
            assert_eq!(frame.revision, expected.revision);
            assert_eq!(frame.font_generation, expected.font_generation);
            assert!(frame.pixels == expected.pixels);

            for stop in 1..=stages {
                reset();
                let before = session.region_cache_stats();
                let mut calls = 0;
                let cancelled = cancellable(&mut || {
                    calls += 1;
                    calls < stop
                });
                assert!(
                    cancelled.is_none(),
                    "patch={patch}, warm={warm}, stop={stop}"
                );
                assert_eq!(calls, stop);
                let after = session.region_cache_stats();
                if stop == 1 {
                    assert_eq!(after.hits, before.hits);
                    assert_eq!(after.replays, before.replays);
                }
                assert!(render().pixels == expected.pixels);
                if !warm && !patch && stop >= stages - 1 {
                    // A complete snapshot survives cancellation before or
                    // after readback. Retrying only needs a cache read.
                    assert_eq!(after.replays, before.replays + 1);
                    assert_eq!(after.entries, 1);
                    let retried = session.region_cache_stats();
                    assert_eq!(retried.replays, after.replays);
                    assert_eq!(retried.hits, after.hits + 1);
                }
            }
        }
    }
}
