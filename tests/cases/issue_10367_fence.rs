//! D3D12 producer wait policy with simulated device state and monotonic clock.

// Exercise the producer's private policy without loading D3D12 or Skia.
mod fence_wait {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/native_host/gpu_d3d/fence_wait.rs"
    ));
}

use self::fence_wait::{await_fence_completion, WaitOutcome};
use std::cell::Cell;
use std::time::Duration;

const UNKNOWN: &str = "D3D producer completion unknown; target must be quarantined";

#[test]
fn issue_10367_ready_or_lost_device_never_registers_an_event() {
    for (sample, expected) in [
        ((7, true), Ok(())),
        ((u64::MAX, true), Err(UNKNOWN)),
        ((7, false), Err(UNKNOWN)),
    ] {
        let result = await_fence_completion(
            7,
            || Duration::ZERO,
            || sample,
            || panic!("unexpected registration"),
            |_| panic!("unexpected wait"),
        );
        assert_eq!(result, expected);
    }
}

#[test]
fn issue_10367_wake_requires_timely_completion_and_a_live_device() {
    for (after, wake_ms, expected) in [
        ((7, true), 4999, Ok(())),
        ((7, true), 5000, Err(UNKNOWN)),
        (
            (6, true),
            100,
            Err("D3D producer fence completion not confirmed"),
        ),
        ((u64::MAX, true), 100, Err(UNKNOWN)),
        ((7, false), 100, Err(UNKNOWN)),
    ] {
        let elapsed = Cell::new(Duration::ZERO);
        let mut samples = [(6, true), after].into_iter();
        let result = await_fence_completion(
            7,
            || elapsed.get(),
            || samples.next().unwrap(),
            || {
                elapsed.set(Duration::from_micros(12_500));
                true
            },
            |timeout_ms| {
                assert_eq!(timeout_ms, 4988);
                elapsed.set(Duration::from_millis(wake_ms));
                WaitOutcome::Signaled
            },
        );
        assert_eq!(result, expected);
        assert_eq!(samples.len(), 0);
    }
}

#[test]
fn issue_10367_registration_and_wait_errors_never_publish_or_retry() {
    let result = await_fence_completion(
        7,
        || Duration::ZERO,
        || (6, true),
        || false,
        |_| panic!("unregistered event"),
    );
    assert_eq!(result, Err("D3D producer fence event registration failed"));

    for (outcome, diagnostic) in [
        (WaitOutcome::Timeout, "D3D producer fence wait timed out"),
        (WaitOutcome::Failed, "D3D producer fence wait failed"),
        (
            WaitOutcome::Unexpected,
            "D3D producer fence completion not confirmed",
        ),
    ] {
        let mut samples = [(6, true), (7, true)].into_iter();
        let result = await_fence_completion(
            7,
            || Duration::ZERO,
            || samples.next().unwrap(),
            || true,
            |_| outcome,
        );
        assert_eq!(result, Err(diagnostic));
        assert_eq!(samples.len(), 1);
    }
}
