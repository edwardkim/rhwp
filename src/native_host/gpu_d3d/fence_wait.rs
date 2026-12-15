use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);

pub(super) enum WaitOutcome {
    Signaled,
    Timeout,
    Failed,
    Unexpected,
}

// A signaled event alone does not prove that a frame can be published.
// Device removal can advance the fence to UINT64_MAX and wake the waiter.
pub(super) fn await_fence_completion(
    value: u64,
    elapsed: impl Fn() -> Duration,
    mut sample: impl FnMut() -> (u64, bool),
    register: impl FnOnce() -> bool,
    wait: impl FnOnce(u32) -> WaitOutcome,
) -> Result<(), &'static str> {
    let mut complete = || {
        let (completed, device_live) = sample();
        if completed == u64::MAX || !device_live || elapsed() >= TIMEOUT {
            return Err("D3D producer completion unknown; target must be quarantined");
        }
        Ok(completed >= value)
    };
    if complete()? {
        return Ok(());
    }
    if !register() {
        return Err("D3D producer fence event registration failed");
    }
    // Charge registration against the existing deadline. Round up only the
    // Win32 millisecond argument, then recheck the deadline after waking.
    let remaining = TIMEOUT.saturating_sub(elapsed());
    let timeout_ms = remaining.as_nanos().div_ceil(1_000_000) as u32;
    match wait(timeout_ms) {
        WaitOutcome::Signaled if complete()? => Ok(()),
        WaitOutcome::Timeout => Err("D3D producer fence wait timed out"),
        WaitOutcome::Failed => Err("D3D producer fence wait failed"),
        _ => Err("D3D producer fence completion not confirmed"),
    }
}
