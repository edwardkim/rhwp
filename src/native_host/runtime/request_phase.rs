use std::sync::atomic::{AtomicU8, Ordering};

const QUEUED: u8 = 0;
const CLAIMED: u8 = 1;
const CANCELLED: u8 = 2;
const COMPLETED: u8 = 3;
const PUBLISHING: u8 = 4;

/// Coordinates cancellation with the worker's claim, publication and completion.
pub(super) struct RequestPhase(AtomicU8);

impl Default for RequestPhase {
    fn default() -> Self {
        Self(AtomicU8::new(QUEUED))
    }
}

impl RequestPhase {
    pub(super) fn try_claim(&self) -> bool {
        self.transition(QUEUED, CLAIMED).is_ok()
    }

    pub(super) fn cancel(&self, can_cancel_claimed: bool) -> bool {
        match self.transition(QUEUED, CANCELLED) {
            Ok(_) | Err(CANCELLED) => true,
            Err(CLAIMED) if can_cancel_claimed => {
                matches!(self.transition(CLAIMED, CANCELLED), Ok(_) | Err(CANCELLED))
            }
            Err(_) => false,
        }
    }

    /// Exclude cancellation before replacing the current document.
    pub(super) fn try_publish(&self) -> bool {
        self.transition(CLAIMED, PUBLISHING).is_ok()
    }

    pub(super) fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire) == CANCELLED
    }

    /// Complete the request and report whether cancellation won.
    pub(super) fn complete(&self) -> bool {
        self.0.swap(COMPLETED, Ordering::AcqRel) == CANCELLED
    }

    fn transition(&self, from: u8, to: u8) -> Result<u8, u8> {
        self.0
            .compare_exchange(from, to, Ordering::AcqRel, Ordering::Acquire)
    }
}
