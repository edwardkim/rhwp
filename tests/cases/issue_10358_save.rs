//! 관계형. 합성 편집 문서의 저장 시점, 직렬화 결과, 완료 예산과 체크포인트를 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCancelOutcome, NativeRuntimeCommand as Cmd,
    NativeRuntimeCompletion, NativeRuntimeConfig, NativeRuntimeError, NativeRuntimeOutput as Out,
    NativeRuntimeTarget,
};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::NativeDocumentSession;
use std::time::Duration;

fn receive(runtime: &mut NativeRuntime) -> NativeRuntimeCompletion {
    runtime
        .recv_timeout(Duration::from_secs(60))
        .unwrap()
        .expect("worker completion")
}

fn run(runtime: &mut NativeRuntime, cmd: Cmd) -> Out {
    let id = runtime.try_submit(cmd).unwrap();
    let result = receive(runtime);
    assert_eq!(result.request_id, id);
    result.result.unwrap()
}

fn editor() -> (NativeRuntime, NativeRuntimeTarget) {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig::default()).unwrap();
    let Out::Info(blank) = run(&mut runtime, Cmd::New { replace: None }) else {
        panic!()
    };
    let p = NativeTextPosition {
        section: 0,
        paragraph: 0,
        scalar_offset: 0,
        cell_path: vec![],
        inline_affinity: 0,
    };
    let target = blank.target();
    run(
        &mut runtime,
        Cmd::BeginEdit {
            target,
            selection: NativeTextSelection {
                anchor: p.clone(),
                focus: p,
            },
        },
    );
    run(
        &mut runtime,
        Cmd::Replace {
            target,
            text: "기준😀".into(),
        },
    );
    let Out::Info(info) = run(&mut runtime, Cmd::Info {}) else {
        panic!()
    };
    (runtime, info.target())
}

fn prepare(target: NativeRuntimeTarget, format: NativeSaveFormat, max_output_bytes: usize) -> Cmd {
    Cmd::PrepareSaveBackground {
        target,
        format,
        max_output_bytes,
    }
}

#[test]
fn later_input_does_not_enter_a_background_save_or_become_clean() {
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let (mut runtime, target) = editor();
        let Out::PreparedSave {
            prepared: expected, ..
        } = run(&mut runtime, Cmd::PrepareSave { target, format })
        else {
            panic!()
        };
        let id = runtime
            .try_submit(prepare(target, format, 4 << 20))
            .unwrap();
        let progress = runtime.export_progress(id).unwrap();
        assert!(matches!(
            runtime
                .try_submit(prepare(target, format, 4 << 20))
                .unwrap_err()
                .error,
            NativeRuntimeError::QueueFull
        ));
        let ime = runtime.try_submit(Cmd::ImeEditContext { target }).unwrap();
        let edit = runtime
            .try_submit(Cmd::Replace {
                target,
                text: "추가".into(),
            })
            .unwrap();
        let mut saved = None;
        for _ in 0..3 {
            let receipt = receive(&mut runtime);
            let result = receipt.result.unwrap();
            if receipt.request_id == id {
                let Out::PreparedSave { prepared, .. } = result else {
                    panic!()
                };
                assert_eq!(prepared.revision, target.revision);
                assert_eq!(prepared.caret_policy, expected.caret_policy);
                assert!(prepared.bytes == expected.bytes, "{format:?} bytes");
                saved = Some(prepared);
            } else if receipt.request_id == ime {
                assert!(matches!(result, Out::ImeEditContext(_)));
            } else {
                assert_eq!(receipt.request_id, edit);
                assert!(matches!(result, Out::Edited(_)));
            }
        }
        assert_eq!(progress.units(), Some((2, 2)));
        assert!(runtime.export_progress(id).is_none());
        let saved = saved.unwrap();
        let Out::SaveStatus { status, .. } = run(
            &mut runtime,
            Cmd::AcknowledgeSave {
                document_id: target.document_id,
                token: saved.token,
            },
        ) else {
            panic!()
        };
        assert!(status.dirty);
        assert_eq!(status.saved_revision, Some(target.revision));
        assert!(status.revision > target.revision);
        let mut bytes = saved.bytes.to_vec();
        for _ in 0..2 {
            let mut reopened = NativeDocumentSession::open_bytes(&bytes, None).unwrap();
            assert_eq!(
                reopened.document().document().sections[0].paragraphs[0].text,
                "기준😀"
            );
            bytes = reopened.prepare_save(format).unwrap().bytes().to_vec();
        }
    }
}

#[test]
fn failed_save_keeps_the_previous_checkpoint_and_returns_the_credit() {
    let (mut runtime, target) = editor();
    let format = NativeSaveFormat::Hwp;
    let Out::PreparedSave { prepared, .. } = run(&mut runtime, Cmd::PrepareSave { target, format })
    else {
        panic!()
    };
    for limit in [0, (128 << 20) + 1] {
        assert!(matches!(
            runtime
                .try_submit(prepare(target, format, limit))
                .unwrap_err()
                .error,
            NativeRuntimeError::InvalidArgument
        ));
    }
    let id = runtime.try_submit(prepare(target, format, 1)).unwrap();
    let fail = receive(&mut runtime);
    assert_eq!(fail.request_id, id);
    assert_eq!(fail.result.unwrap_err().code, "limitExceeded");
    let Out::SaveStatus { status, .. } = run(
        &mut runtime,
        Cmd::AcknowledgeSave {
            document_id: target.document_id,
            token: prepared.token,
        },
    ) else {
        panic!()
    };
    assert!(!status.dirty);
    let id = runtime
        .try_submit(prepare(target, format, 128 << 20))
        .unwrap();
    assert!(matches!(
        runtime
            .try_submit(Cmd::ImeEditContext { target })
            .unwrap_err()
            .error,
        NativeRuntimeError::ByteCapacity
    ));
    let outcome = runtime.cancel(id);
    let receipt = receive(&mut runtime);
    assert_eq!(receipt.request_id, id);
    assert!(matches!(
        (outcome, receipt.result.unwrap()),
        (NativeRuntimeCancelOutcome::Cancelled, Out::Cancelled)
            | (
                NativeRuntimeCancelOutcome::TooLate,
                Out::PreparedSave { .. }
            )
    ));
    assert!(matches!(
        run(&mut runtime, Cmd::ImeEditContext { target }),
        Out::ImeEditContext(_)
    ));
}

#[test]
fn recovery_export_preserves_edit_history_and_the_pending_user_save() {
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let (mut runtime, target) = editor();
        let Out::PreparedSave { prepared, .. } =
            run(&mut runtime, prepare(target, format, 4 << 20))
        else {
            panic!()
        };
        run(
            &mut runtime,
            Cmd::Replace {
                target,
                text: "추가".into(),
            },
        );
        let Out::Info(before) = run(&mut runtime, Cmd::Info {}) else {
            panic!()
        };
        let stale = runtime
            .try_submit(Cmd::ExportRecoverySnapshot { target, format })
            .unwrap();
        let rejected = receive(&mut runtime);
        assert_eq!(rejected.request_id, stale);
        assert_eq!(rejected.result.unwrap_err().code, "staleRevision");

        let Out::RecoverySnapshot {
            target: captured,
            format: actual,
            bytes,
            content_loss,
        } = run(
            &mut runtime,
            Cmd::ExportRecoverySnapshot {
                target: before.target(),
                format,
            },
        )
        else {
            panic!()
        };
        assert_eq!(captured, before.target());
        assert_eq!(actual, format);
        assert!(content_loss.is_empty());
        let recovered = NativeDocumentSession::open_recovery_bytes(&bytes).unwrap();
        assert!(recovered.is_dirty());
        assert_eq!(
            recovered.document().document().sections[0].paragraphs[0].text,
            "기준😀추가"
        );
        let Out::Info(after) = run(&mut runtime, Cmd::Info {}) else {
            panic!()
        };
        assert_eq!(before, after);
        let Out::SaveStatus { status, .. } = run(
            &mut runtime,
            Cmd::AcknowledgeSave {
                document_id: target.document_id,
                token: prepared.token,
            },
        ) else {
            panic!()
        };
        assert_eq!(status.saved_revision, Some(target.revision));
        assert!(status.dirty);
        assert!(matches!(
            run(&mut runtime, Cmd::Undo { target: captured }),
            Out::Edited(_)
        ));
    }
}

#[test]
fn recovery_export_releases_its_reservation_and_rejects_ime_preview() {
    let (mut runtime, target) = editor();
    let export = |target| Cmd::ExportRecoverySnapshot {
        target,
        format: NativeSaveFormat::Hwpx,
    };
    let id = runtime.try_submit(export(target)).unwrap();
    assert!(matches!(
        runtime
            .try_submit(Cmd::ImeEditContext { target })
            .unwrap_err()
            .error,
        NativeRuntimeError::ByteCapacity
    ));
    let outcome = runtime.cancel(id);
    let receipt = receive(&mut runtime);
    assert_eq!(receipt.request_id, id);
    assert!(matches!(
        (outcome, receipt.result.unwrap()),
        (NativeRuntimeCancelOutcome::Cancelled, Out::Cancelled)
            | (
                NativeRuntimeCancelOutcome::TooLate,
                Out::RecoverySnapshot { .. }
            )
    ));

    run(&mut runtime, Cmd::BeginComposition { target });
    let Out::Info(preview) = run(&mut runtime, Cmd::Info {}) else {
        panic!()
    };
    let id = runtime.try_submit(export(preview.target())).unwrap();
    let rejected = receive(&mut runtime);
    assert_eq!(rejected.request_id, id);
    assert_eq!(rejected.result.unwrap_err().code, "invalidArgument");
    let Out::Info(after) = run(&mut runtime, Cmd::Info {}) else {
        panic!()
    };
    assert!(preview.composition_id.is_some());
    assert_eq!(preview, after);
}
