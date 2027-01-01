//! #10346 관계형 회귀. 공개 HWPX로 유휴 조판, 요청당 응답 수, 확정 경계와
//! 프레임 수명을 검사한다. 쪽 수 비교 기준은 같은 입력의 동기 열기다.

#![cfg(not(target_arch = "wasm32"))]

use std::time::{Duration, Instant};

use rhwp::native_host::accessibility::NativeAccessibilityRequest;
use rhwp::native_host::runtime::{
    NativeRequestId, NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeConfig,
    NativeRuntimeError, NativeRuntimeInfo, NativeRuntimeLayoutProgress,
    NativeRuntimeOutput as Output, NativeRuntimeTarget,
};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::search::NativeSearchRequest;
use rhwp::paint::RenderProfile;

fn sample() -> Vec<u8> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwp3-sample14-hwp5.hwpx");
    std::fs::read(path).unwrap()
}

fn open_viewport(runtime: &mut NativeRuntime) -> NativeRuntimeTarget {
    let document_id = runtime
        .try_submit(Command::OpenViewport {
            replace: None,
            bytes: sample(),
            password: None,
        })
        .unwrap();
    NativeRuntimeTarget {
        document_id,
        revision: 0,
    }
}

fn receive(runtime: &mut NativeRuntime, id: NativeRequestId) -> Output {
    let (completion, timings) = runtime
        .recv_timeout_with_open_timings(Duration::from_secs(60))
        .unwrap()
        .expect("worker did not complete the request");
    assert_eq!(completion.request_id, id);
    let output = completion.result.unwrap();
    assert_eq!(
        timings.is_some(),
        matches!(&output, Output::Info(info) if info.document_id == id)
    );
    output
}

fn info(output: Output) -> NativeRuntimeInfo {
    let Output::Info(info) = output else {
        panic!("expected runtime info, got {output:?}");
    };
    info
}

fn wait_for_layout(
    runtime: &NativeRuntime,
    target: NativeRuntimeTarget,
) -> NativeRuntimeLayoutProgress {
    let observer = runtime.observer();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(progress) = observer.layout_progress(target) {
            if progress.page_count_complete {
                return progress;
            }
        }
        assert!(
            Instant::now() < deadline,
            "worker did not finish idle layout"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn viewport_open_charges_the_password_and_rejects_inline_json() {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig {
        max_pending_bytes: 8,
        ..Default::default()
    })
    .unwrap();
    let rejected = runtime
        .try_submit(Command::OpenViewport {
            replace: None,
            bytes: vec![0; 8],
            password: Some(vec![1]),
        })
        .unwrap_err();
    assert_eq!(rejected.error, NativeRuntimeError::ByteCapacity);
    assert!(serde_json::from_str::<Command>(r#"{"op":"openViewport","bytes":[1]}"#).is_err());
}

#[test]
fn idle_layout_publishes_progress_even_with_the_only_completion_credit_in_use() {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig {
        max_outstanding: 1,
        ..Default::default()
    })
    .unwrap();
    let target = open_viewport(&mut runtime);
    let observer = runtime.observer();
    let settled = wait_for_layout(&runtime, target);
    assert_eq!(
        runtime.try_submit(Command::Info {}).unwrap_err().error,
        NativeRuntimeError::QueueFull
    );
    let first = info(receive(&mut runtime, target.document_id));
    assert_eq!(first.target(), target);
    assert!(!first.page_count_complete);
    assert!(first.page_count > 0 && first.page_count < settled.page_count);
    assert!(first.layout_generation < settled.layout_generation);
    assert!(observer.is_current(target, first.font_generation));
    assert!(runtime.try_recv().unwrap().is_none());

    let query = runtime.try_submit(Command::Info {}).unwrap();
    let current = info(receive(&mut runtime, query));
    assert!(current.page_count_complete && !current.dirty);
    assert_eq!(current.target(), target);
    assert_eq!(current.layout_generation, settled.layout_generation);
    assert_eq!(current.page_count, settled.page_count);

    let replacement = runtime
        .try_submit(Command::Open {
            replace: Some(target),
            bytes: sample(),
            password: None,
            pdf_layout: None,
        })
        .unwrap();
    let synchronous = info(receive(&mut runtime, replacement));
    assert!(synchronous.page_count_complete);
    assert_eq!(synchronous.page_count, settled.page_count);
    assert_eq!(observer.layout_progress(target), None);
    runtime.close();
    assert_eq!(observer.layout_progress(synchronous.target()), None);
}

#[test]
fn final_page_accessibility_and_print_snapshots_finish_the_unpublished_tail() {
    let last = rhwp::DocumentCore::from_bytes(&sample())
        .unwrap()
        .page_count()
        - 1;
    for print in [false, true] {
        let mut runtime = NativeRuntime::spawn(Default::default()).unwrap();
        let target = open_viewport(&mut runtime);
        let sizes = runtime
            .try_submit(Command::PageSizes {
                target,
                first_page: 0,
                page_count: 1,
            })
            .unwrap();
        let query = runtime
            .try_submit(if print {
                Command::ExportRenderSnapshot {
                    target,
                    font_generation: 0,
                    page: last,
                    profile: RenderProfile::Print,
                    limits: Default::default(),
                }
            } else {
                Command::Accessibility {
                    target,
                    request: NativeAccessibilityRequest {
                        page: Some(last),
                        ..Default::default()
                    },
                }
            })
            .unwrap();
        let first = info(receive(&mut runtime, target.document_id));
        assert!(!first.page_count_complete && first.page_count <= last);
        assert!(
            matches!(receive(&mut runtime, sizes), Output::PageSizes { sizes, .. } if sizes.len() == 1)
        );
        match receive(&mut runtime, query) {
            Output::RenderSnapshot { snapshot, .. } if print => assert_eq!(snapshot.page(), last),
            Output::Accessibility { snapshot, .. } if !print => {
                assert_eq!(snapshot.page, Some(last))
            }
            other => panic!("unexpected whole document response {other:?}"),
        }
        let progress = runtime.observer().layout_progress(target).unwrap();
        assert!(progress.page_count_complete);
        assert_eq!(progress.page_count, last + 1);
    }
}

#[test]
fn searching_and_saving_finish_layout_without_changing_the_revision() {
    for save in [false, true] {
        let mut runtime = NativeRuntime::spawn(Default::default()).unwrap();
        let target = open_viewport(&mut runtime);
        // PrepareSave reserves the full byte budget. Release the input first.
        let first = info(receive(&mut runtime, target.document_id));
        let request = runtime
            .try_submit(if save {
                Command::PrepareSave {
                    target,
                    format: NativeSaveFormat::Hwpx,
                }
            } else {
                Command::SearchText {
                    target,
                    request: NativeSearchRequest {
                        query: "한".into(),
                        case_sensitive: true,
                        include_stories: false,
                        max_matches: 1,
                        range: None,
                    },
                }
            })
            .unwrap();
        match receive(&mut runtime, request) {
            Output::PreparedSave { prepared, .. } if save => {
                assert_eq!(prepared.revision, target.revision);
                let cancel = runtime
                    .try_submit(Command::CancelSave {
                        document_id: target.document_id,
                        token: prepared.token,
                    })
                    .unwrap();
                assert!(matches!(
                    receive(&mut runtime, cancel),
                    Output::SaveStatus { .. }
                ));
            }
            Output::SearchText { target: found, .. } if !save => assert_eq!(found, target),
            other => panic!("unexpected whole document response {other:?}"),
        }
        let progress = runtime.observer().layout_progress(target).unwrap();
        assert!(progress.page_count_complete);
        assert!(progress.layout_generation > first.layout_generation);
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn settled_layout_suppresses_unread_provisional_frames_only() {
    use rhwp::native_host::runtime::{NativeRuntimeRegion, NativeRuntimeSkipReason};
    let mut runtime = NativeRuntime::spawn(Default::default()).unwrap();
    let target = open_viewport(&mut runtime);
    let tile = || Command::RenderTiledRegion {
        target,
        page: 0,
        font_generation: 0,
        scale: 1.0,
        region: NativeRuntimeRegion {
            x: 0.0,
            y: 0.0,
            width: 32.0,
            height: 32.0,
        },
    };
    let unread = runtime.try_submit(tile()).unwrap();
    let settled = wait_for_layout(&runtime, target);
    let first = info(receive(&mut runtime, target.document_id));
    assert!(first.layout_generation < settled.layout_generation);
    match receive(&mut runtime, unread) {
        Output::Skipped(NativeRuntimeSkipReason::StaleFrame) => (),
        // The host can be descheduled before submitting the first tile.
        Output::Frame {
            layout_generation, ..
        } => assert_eq!(layout_generation, settled.layout_generation),
        other => panic!("unexpected tile response {other:?}"),
    }
    let fresh = runtime.try_submit(tile()).unwrap();
    assert!(matches!(
        receive(&mut runtime, fresh),
        Output::Frame { layout_generation, .. } if layout_generation == settled.layout_generation
    ));
}
