//! Worker-only opening of the complete source with a partially laid out viewer.

use super::{DocumentCore, HwpError, NativeDocumentSession, NativeHostError};

const PARAGRAPHS_PER_STEP: u32 = 16;

impl NativeDocumentSession {
    /// No session escapes to the worker until the first closed page is available.
    /// A synchronous parser or font-provider call can only be cancelled on return.
    pub(super) fn open_viewport_bytes(
        bytes: &[u8],
        password: Option<&[u8]>,
        cancelled: impl Fn() -> bool,
    ) -> Result<Option<Self>, NativeHostError> {
        Self::validate_open_input(bytes, password)?;
        if cancelled() {
            return Ok(None);
        }
        // Protected files require the standard editor. Let the standard parser
        // handle the credentials once, including its usual error reporting.
        let mut core = match DocumentCore::from_bytes_for_viewport(bytes, None) {
            Ok(core) => core,
            Err(HwpError::InvalidFile(reason))
                if reason.starts_with("VIEWPORT_STANDARD_EDITOR_REQUIRED: ") =>
            {
                if cancelled() {
                    return Ok(None);
                }
                let session = Self::open_bytes(bytes, password)?;
                return Ok((!cancelled()).then_some(session));
            }
            Err(error) => return Err(error.into()),
        };
        if cancelled() {
            return Ok(None);
        }
        // The same OTF sources as a synchronous open must be ready before any
        // measurement. Defer the font refresh's paginate_if_needed() so that it
        // cannot bypass the cancellation boundary between layout batches.
        core.batch_mode = true;
        let mut session = Self::from_core(core);
        session.core.batch_mode = false;
        session.saved_revision = Some(0);
        while !cancelled() {
            let progress = session.core.advance_viewport_layout(0, PARAGRAPHS_PER_STEP);
            if progress.complete || progress.ready_pages > 0 {
                if progress.complete {
                    session.core.viewport_layout = None;
                }
                return Ok((!cancelled()).then_some(session));
            }
        }
        Ok(None)
    }

    pub(super) fn layout_pending(&self) -> bool {
        self.core.viewport_layout.is_some()
    }

    pub(super) fn layout_generation(&self) -> u64 {
        self.layout_generation
    }

    pub(super) fn step_layout(&mut self) {
        if self.layout_pending() {
            let previous = self.core.viewport_progress().ready_pages;
            self.core
                .advance_viewport_layout(u32::MAX, PARAGRAPHS_PER_STEP);
            self.publish_layout(previous);
        }
    }

    pub(super) fn finish_layout(&mut self) {
        if self.layout_pending() {
            let previous = self.core.viewport_progress().ready_pages;
            self.core.finish_viewport_layout();
            self.publish_layout(previous);
        }
    }

    fn publish_layout(&mut self, previous: usize) {
        let progress = self.core.viewport_progress();
        if progress.complete {
            // Studio retains its checkpoints for later edits. Native editing
            // must use the same synchronous pagination as a normal open.
            self.core.viewport_layout = None;
        }
        // A growing prefix keeps its frames valid. A table reflow can retract
        // pages, and settling the total can change fields on earlier pages.
        if progress.complete || progress.ready_pages < previous {
            self.layout_generation += 1;
            self.clear_caches();
        }
    }
}
