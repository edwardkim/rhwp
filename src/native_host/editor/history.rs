//! Retained editor state. Text checkpoints own one paragraph and its dependent
//! layout records. Structural changes keep the core's snapshot identity.
use super::{DocumentCore, NativeEditor, NativeHostError, NativeTextSelection};
use crate::document_core::range_history::TextCheckpoint;
use std::sync::Arc;

pub(super) const DEFAULT_HISTORY_BYTES: usize = 128 * 1024 * 1024;

#[derive(Clone)]
pub(super) enum Checkpoint {
    Document {
        id: u32,
        bytes: usize,
        // A paragraph separator committed during preedit changes the structure.
        // Restore the original document shape before removing the old preview.
        undo_preview: Option<Arc<TextCheckpoint>>,
    },
    Text(Arc<TextCheckpoint>),
}

impl Checkpoint {
    pub(super) fn document(core: &DocumentCore, id: u32) -> Self {
        Self::Document {
            id,
            bytes: core.snapshot_retained_bytes(id),
            undo_preview: None,
        }
    }

    pub(super) fn capture(core: &mut DocumentCore, range: Option<&NativeTextSelection>) -> Self {
        if let Some(point) = range.and_then(|r| TextCheckpoint::capture(core, r)) {
            return Self::Text(Arc::new(point));
        }
        let id = core.save_snapshot_native();
        Self::document(core, id)
    }

    pub(super) fn before_break(mut self, prior: Self) -> Self {
        if let (
            Self::Document {
                undo_preview,
                bytes,
                ..
            },
            Self::Text(text),
        ) = (&mut self, prior)
        {
            *bytes = bytes.saturating_add(text.bytes());
            *undo_preview = Some(text);
        }
        self
    }

    pub(super) fn recapture(&self, core: &mut DocumentCore) -> Result<Self, NativeHostError> {
        match self {
            Self::Text(point) => Ok(Self::Text(Arc::new(point.recapture(core)?))),
            Self::Document { .. } => Ok(Self::capture(core, None)),
        }
    }

    /// Cancelling an ordinary body preedit has the same scope as undoing
    /// its commit, even when this restores the first HWP5 edit's raw stream.
    /// Keep the original fallback for cells and whole-document checkpoints.
    pub(super) fn restore_preedit(&self, core: &mut DocumentCore) -> Result<(), NativeHostError> {
        let section = match self {
            Self::Text(point) => point.body_section(),
            Self::Document { .. } => None,
        };
        self.restore(core, section)
    }

    pub(super) fn restore(
        &self,
        core: &mut DocumentCore,
        section: Option<usize>,
    ) -> Result<(), NativeHostError> {
        match self {
            Self::Text(point) => point.restore(core, section)?,
            Self::Document {
                id, undo_preview, ..
            } => {
                match section {
                    Some(index) => core.restore_snapshot_sections_native(*id, &[index])?,
                    None => {
                        core.restore_snapshot_native(*id)?;
                    }
                }
                if let Some(prior) = undo_preview {
                    prior.restore(core, None)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn snapshot(&self) -> Option<u32> {
        match self {
            Self::Document { id, .. } => Some(*id),
            Self::Text(_) => None,
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Self::Document { bytes, .. } => *bytes,
            Self::Text(point) => point.bytes(),
        }
    }

    fn shared_with(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(left), Self::Text(right)) => Arc::ptr_eq(left, right),
            (Self::Document { id: left, .. }, Self::Document { id: right, .. }) => left == right,
            _ => false,
        }
    }
}

impl NativeEditor {
    /// Estimated payload retained for undo and redo. Adjacent actions can
    /// share a boundary. Excludes the caller's snapshots and pending preedit.
    pub fn history_payload_bytes(&self) -> usize {
        let mut prior: Option<&Checkpoint> = None;
        let mut total = 0usize;
        for entry in self.undo.iter().chain(self.redo.iter().rev()) {
            if !prior.is_some_and(|last| entry.before.shared_with(last)) {
                total = total.saturating_add(entry.before.bytes());
            }
            total = total.saturating_add(entry.after.bytes());
            prior = Some(&entry.after);
        }
        total
    }

    /// Retention limit for committed edits. Allocator and renderer overhead
    /// are outside this estimate.
    pub fn history_byte_budget(&self) -> usize {
        self.history_byte_budget
    }

    /// Zero disables undo. An oversize edit drops older entries too because
    /// undoing across a missing step would restore an inconsistent document.
    pub fn set_history_byte_budget(
        &mut self,
        revision: u64,
        bytes: usize,
    ) -> Result<(), NativeHostError> {
        self.session.check_revision(revision)?;
        self.require_no_composition()?;
        self.history_byte_budget = bytes;
        self.trim_history();
        Ok(())
    }

    pub(super) fn trim_history(&mut self) {
        while self.undo.len() > self.history_capacity
            || self.history_payload_bytes() > self.history_byte_budget
        {
            let Some(entry) = self
                .undo
                .pop_front()
                .or_else(|| (!self.redo.is_empty()).then(|| self.redo.remove(0)))
            else {
                break;
            };
            self.discard_entry(entry);
        }
    }

    pub(super) fn checkpoint(&mut self, range: Option<&NativeTextSelection>) -> Checkpoint {
        // Character formatting can register fonts and shapes outside the edited paragraph.
        let range =
            range.filter(|_| !self.has_external_snapshots && self.pending_character.is_none());
        if let Some(last) = self
            .undo
            .back()
            .filter(|entry| self.redo.is_empty() && entry.after_revision == self.session.revision())
        {
            match (&last.after, range) {
                (Checkpoint::Text(point), Some(target)) if point.covers(target) => {
                    return last.after.clone()
                }
                (Checkpoint::Document { .. }, None) => return last.after.clone(),
                _ => {}
            }
        }
        Checkpoint::capture(&mut self.session.core, range)
    }

    pub(super) fn release_checkpoint(&mut self, point: &Checkpoint) {
        if let Some(id) = point.snapshot() {
            self.release_snapshot(id);
        }
    }
}
