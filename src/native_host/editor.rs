//! Opt-in native editor state. The document engine itself remains history-free.
//!
//! Offsets are Unicode scalar indices. Plain-text replacement supports body
//! ranges within one body section or table cell, including nested tables.
//! Inline affinity locates either side of a logical object. Cell IME composition
//! stays within one paragraph.

use std::collections::VecDeque;

mod history;
use history::{Checkpoint, DEFAULT_HISTORY_BYTES};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeTextPosition, NativeTextSelection,
};
use crate::model::control::Control;
use crate::DocumentCore;

use super::commands::NativeCharacterFormatting;
use super::save::{NativeSaveFormat, PreparedSave, SaveSnapshot, SerializedSave};
use super::{NativeDocumentSession, NativeHostError};

#[path = "ime_edit.rs"]
pub mod ime_edit;

const DEFAULT_HISTORY_CAPACITY: usize = 16;

/// The host must choose what losing input focus does to an active composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeCompositionFocusLoss {
    Commit,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeEditOutcome {
    pub revision: u64,
    pub selection: NativeTextSelection,
    /// This call changed document contents, including an IME preview or rollback.
    pub document_changed: bool,
    /// This call changed undo/redo history; committing a preview need not repaint.
    pub history_changed: bool,
    /// Pass this identifier back with IME events to reject late events from a
    /// previous composition even when the document revision has not changed.
    pub composition_id: Option<u64>,
}

struct HistoryEntry {
    before: Checkpoint,
    after: Checkpoint,
    /// Session revision of `after`. While it is current, the next action can
    /// share `after` as its baseline instead of cloning the same document.
    after_revision: u64,
    /// Body text edits differ from their snapshots only inside this section,
    /// so undo/redo can rebuild that section instead of the whole document.
    text_section: Option<usize>,
    selection_before: NativeTextSelection,
    selection_after: NativeTextSelection,
}

struct Composition {
    id: u64,
    before: Checkpoint,
    selection_before: NativeTextSelection,
    /// The replaced span can differ from the user's undo/cancel selection when
    /// an atomic IME event supplies an explicit surrounding-text range.
    replacement_range: NativeTextSelection,
    /// The span came from overwrite typing, not from the user's selection.
    overwrites: bool,
    original_text: String,
    original_contains_inline: bool,
    /// The edited paragraph alone is enough to undo the committed text.
    text_only: bool,
    preview_text: Option<String>,
    changed: bool,
}

/// A single owner of document edits, selection, composition and bounded history.
///
/// Retention is bounded by both action count and estimated model bytes.
/// The core's existing snapshot reservation still covers structural edits,
/// pending composition and rollback. Undo does not rewind published events.
pub struct NativeEditor {
    session: NativeDocumentSession,
    selection: NativeTextSelection,
    /// The shape remembered by copying a format. It belongs to the editor, not
    /// to the document, so undo leaves it alone.
    pub(super) copied_format: Option<super::style_edit::CopiedFormat>,
    /// The body selection to return to when leaving a header or footer.
    pub(super) story_return: Option<NativeTextSelection>,
    /// Validated changes reserved for typing at one body caret, including its IME preview.
    pub(super) pending_character: Option<NativeCharacterFormatting>,
    undo: VecDeque<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    history_capacity: usize,
    history_byte_budget: usize,
    has_external_snapshots: bool,
    composition: Option<Composition>,
    next_composition_id: u64,
}

impl NativeEditor {
    pub fn new(
        session: NativeDocumentSession,
        selection: NativeTextSelection,
    ) -> Result<Self, NativeHostError> {
        Self::try_new(session, selection).map_err(|failed| {
            let (_, error) = *failed;
            error
        })
    }

    /// Enter editing without losing the viewer session when its selected target
    /// is unsupported. The returned session is unchanged on every error path.
    /// Hosts that retain an open document should use this instead of `new`.
    pub fn try_new(
        session: NativeDocumentSession,
        selection: NativeTextSelection,
    ) -> Result<Self, Box<(NativeDocumentSession, NativeHostError)>> {
        let available = Self::available_history_capacity(&session);
        Self::try_with_history_capacity(session, selection, DEFAULT_HISTORY_CAPACITY.min(available))
    }

    pub fn with_history_capacity(
        session: NativeDocumentSession,
        selection: NativeTextSelection,
        history_capacity: usize,
    ) -> Result<Self, NativeHostError> {
        Self::try_with_history_capacity(session, selection, history_capacity).map_err(|failed| {
            let (_, error) = *failed;
            error
        })
    }

    fn try_with_history_capacity(
        session: NativeDocumentSession,
        selection: NativeTextSelection,
        history_capacity: usize,
    ) -> Result<Self, Box<(NativeDocumentSession, NativeHostError)>> {
        if session.core.batch_mode {
            return Err(Box::new((
                session,
                NativeHostError::Unsupported(
                    "finish the document batch before opening a native editor".into(),
                ),
            )));
        }
        if let Err(error) = Self::validate_selection(&session.core, &selection) {
            return Err(Box::new((session, error)));
        }
        let available = Self::available_history_capacity(&session);
        if history_capacity == 0 || history_capacity > available {
            return Err(Box::new((
                session,
                NativeHostError::LimitExceeded(format!(
                    "native editor history capacity must be in 1..={available}"
                )),
            )));
        }
        Ok(Self {
            has_external_snapshots: session.core.snapshot_count() != 0,
            history_byte_budget: DEFAULT_HISTORY_BYTES,
            session,
            selection,
            copied_format: None,
            story_return: None,
            pending_character: None,
            undo: VecDeque::new(),
            redo: Vec::new(),
            history_capacity,
            composition: None,
            next_composition_id: 1,
        })
    }

    pub fn session(&self) -> &NativeDocumentSession {
        &self.session
    }

    pub(super) fn session_mut(&mut self) -> &mut NativeDocumentSession {
        &mut self.session
    }

    /// Keep history and selection while replacing fonts; finish IME first.
    pub fn set_font_sources(
        &mut self,
        expected_revision: u64,
        paths: &[std::path::PathBuf],
        environment: Option<crate::renderer::font_environment::FontEnvironment>,
    ) -> Result<bool, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        self.session.set_font_sources(paths, environment)
    }

    /// Save only after IME composition ends. HWP stamps a body focus or
    /// retains the stored caret when a cell has focus. HWPX uses its source
    /// settings or the serializer default.
    pub fn prepare_save(
        &mut self,
        format: NativeSaveFormat,
    ) -> Result<PreparedSave, NativeHostError> {
        self.prepare_save_bounded(format, usize::MAX)
    }

    pub(in crate::native_host) fn prepare_save_bounded(
        &mut self,
        format: NativeSaveFormat,
        max_bytes: usize,
    ) -> Result<PreparedSave, NativeHostError> {
        if format == NativeSaveFormat::Hwpx {
            self.require_no_composition()?;
            return self.session.prepare_save_bounded(format, max_bytes);
        }
        let save = self.save_snapshot(format)?.serialize(max_bytes)?;
        self.accept_save(save)
    }

    pub(in crate::native_host) fn save_snapshot(
        &self,
        format: NativeSaveFormat,
    ) -> Result<SaveSnapshot, NativeHostError> {
        self.require_no_composition()?;
        match format {
            NativeSaveFormat::Hwp if self.selection.focus.cell_path.is_empty() => self
                .session
                .save_snapshot_with_caret(format, &self.selection.focus),
            _ => self.session.save_snapshot(format),
        }
    }

    pub(in crate::native_host) fn accept_save(
        &mut self,
        save: SerializedSave,
    ) -> Result<PreparedSave, NativeHostError> {
        self.session.accept_save(save)
    }

    pub fn acknowledge_save(
        &mut self,
        token: super::save::NativeSaveToken,
    ) -> Result<super::save::NativeSaveStatus, NativeHostError> {
        self.session.acknowledge_save(token)
    }

    pub fn cancel_save(
        &mut self,
        token: super::save::NativeSaveToken,
    ) -> Result<super::save::NativeSaveStatus, NativeHostError> {
        self.session.cancel_save(token)
    }

    pub fn selection(&self) -> &NativeTextSelection {
        &self.selection
    }

    pub fn can_undo(&self) -> bool {
        self.composition.is_none() && !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        self.composition.is_none() && !self.redo.is_empty()
    }

    pub fn history_capacity(&self) -> usize {
        self.history_capacity
    }

    pub fn composition_id(&self) -> Option<u64> {
        self.composition.as_ref().map(|composition| composition.id)
    }

    /// Return the session after releasing this editor's undo resources. An active
    /// composition returns the editor intact so the host can commit or cancel it.
    pub fn into_session(mut self) -> Result<NativeDocumentSession, Box<Self>> {
        if self.composition.is_some() {
            return Err(Box::new(self));
        }
        self.discard_history();
        Ok(self.session)
    }

    pub fn set_selection(
        &mut self,
        expected_revision: u64,
        selection: NativeTextSelection,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        Self::validate_selection(&self.session.core, &selection)?;
        self.adopt_selection(self.after_note_number(selection));
        if self.story_return.is_some()
            && (self.session.core)
                .native_story(&self.selection.focus)
                .is_none()
        {
            self.story_return = None;
        }
        Ok(self.outcome(false, false))
    }

    /// A note paragraph starts with its automatic number and placeholder. The
    /// caret stays behind them, so typing and deletion cannot break the number.
    fn after_note_number(&self, mut selection: NativeTextSelection) -> NativeTextSelection {
        for position in [&mut selection.anchor, &mut selection.focus] {
            let start = self.session.core.native_story_text_start(position);
            if position.scalar_offset < start {
                position.scalar_offset = start;
                position.inline_affinity = 0;
            }
        }
        selection
    }

    fn adopt_selection(&mut self, selection: NativeTextSelection) {
        if selection != self.selection {
            self.pending_character = None;
        }
        self.selection = selection;
    }

    /// Insert at a collapsed selection, delete with an empty string, or replace a
    /// range within a body section or table cell. Newlines and tabs are outside
    /// this text replacement contract.
    pub fn replace_selection(
        &mut self,
        expected_revision: u64,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection.clone();
        self.replace_range(expected_revision, &selection, text)
    }

    /// Shared scalar range replacement for editor commands and host adapters.
    /// The undo selection is the caller's actual selection, not this edit range.
    pub(super) fn replace_range(
        &mut self,
        expected_revision: u64,
        selection: &NativeTextSelection,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        Self::validate_text(text)?;
        self.replace_range_with_controls(expected_revision, selection, text)
    }

    /// Tabs and forced line breaks stay inside their paragraph. Callers accept
    /// them only from a key or a clipboard line that names them on purpose.
    pub(super) fn replace_range_with_controls(
        &mut self,
        expected_revision: u64,
        selection: &NativeTextSelection,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        Self::validate_selection(&self.session.core, selection)?;
        let selection_after = Self::replacement_end(selection, text)?;
        let moved = selection_after != self.selection;
        let (start, end) = selection.ordered();
        let joins_cell_paragraphs =
            !start.cell_path.is_empty() && start.leaf_paragraph() != end.leaf_paragraph();
        let has_inline = Self::selection_has_objects(&self.session.core, selection)?;
        if !joins_cell_paragraphs && self.selected_text(selection) == text && !has_inline {
            self.selection = selection_after;
            if moved {
                self.pending_character = None;
            }
            return Ok(self.outcome(false, false));
        }
        // A committed mutation clears all search data. Only the single-leaf
        // text operation can prove that other structural addresses survived.
        // Formulas in the same table rewrite other cells, which neither the
        // paragraph history nor the kept search index covers.
        let formulas = Self::formula_table(&self.session.core, start).is_some();
        let cached = if formulas {
            None
        } else {
            self.session.take_search_for_replacement(start, end)
        };
        let typing = self
            .pending_character
            .clone()
            .filter(|_| selection == &self.selection);
        let outcome = if let Some(patch) = typing {
            let outcome = self.edit_transaction(expected_revision, |core| {
                Self::apply_typed_replacement(core, selection, text, Some(&patch))?;
                Ok(selection_after)
            })?;
            self.pending_character = Some(patch);
            Ok(outcome)
        } else if joins_cell_paragraphs {
            self.edit_explicit_ranges_transaction(expected_revision, |core| {
                Self::apply_replacement(core, selection, text)?;
                Self::recalculate_formulas(core, &selection_after.focus)?;
                Ok(selection_after)
            })
        } else {
            Self::check_editable_text_span(&self.session.core, &self.selection)?;
            // Removing an object changes the control list, which text history does not keep.
            let plain = !has_inline && !formulas;
            self.commit_edit_transaction(plain.then_some(selection), |core| {
                let page = Self::apply_replacement(core, selection, text)?;
                let changed = Self::recalculate_formulas(core, &selection_after.focus)?;
                Ok((selection_after, page.filter(|_| !changed)))
            })
        }?;
        if let Some(index) = cached {
            self.session.refresh_search_paragraph(index, start);
        }
        Ok(outcome)
    }

    pub(super) fn check_edit_ready(&self, expected_revision: u64) -> Result<(), NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        Self::validate_selection(&self.session.core, &self.selection)
    }

    pub(super) fn require_body_selection(&self, operation: &str) -> Result<(), NativeHostError> {
        if !self.selection.focus.cell_path.is_empty() {
            return Err(NativeHostError::Unsupported(format!(
                "{operation} currently supports body text only"
            )));
        }
        Ok(())
    }

    /// Commit one known-changing action. The closure can mutate only the core;
    /// editor selection/history are published after every fallible step succeeds.
    /// This does not rewind the core's already-emitted event log on rollback.
    pub(super) fn edit_transaction(
        &mut self,
        expected_revision: u64,
        edit: impl FnOnce(&mut DocumentCore) -> Result<NativeTextSelection, NativeHostError>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        Self::check_editable_text_span(&self.session.core, &self.selection)?;
        self.commit_edit_transaction(None, |core| Ok((edit(core)?, None)))
    }

    /// Transact over independently validated ranges while retaining the live
    /// selection as the undo origin. Explicit replacements check each edited leaf.
    pub(super) fn edit_explicit_ranges_transaction(
        &mut self,
        expected_revision: u64,
        edit: impl FnOnce(&mut DocumentCore) -> Result<NativeTextSelection, NativeHostError>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        let event_count = self.session.core.event_log.len();
        let result = self.commit_edit_transaction(None, |core| Ok((edit(core)?, None)));
        if result.is_err() {
            self.session.core.event_log.truncate(event_count);
        }
        result
    }

    /// Like the transaction above, but an edit that reports no change (`None`)
    /// leaves the revision and the undo history alone.
    pub(super) fn edit_if_changed(
        &mut self,
        expected_revision: u64,
        edit: impl FnOnce(&mut DocumentCore) -> Result<Option<NativeTextSelection>, NativeHostError>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let mut unchanged = false;
        let result = self.edit_explicit_ranges_transaction(expected_revision, |core| {
            edit(core)?.ok_or_else(|| {
                unchanged = true;
                NativeHostError::InvalidArgument("nothing changed".into())
            })
        });
        if unchanged {
            return Ok(self.outcome(false, false));
        }
        result
    }

    fn commit_edit_transaction(
        &mut self,
        text_range: Option<&NativeTextSelection>,
        edit: impl FnOnce(
            &mut DocumentCore,
        ) -> Result<(NativeTextSelection, Option<u32>), NativeHostError>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_mutation_capacity()?;
        self.check_snapshot_slots(2)?;
        let selection_before = self.selection.clone();
        let before = self.checkpoint(text_range);
        let result = edit(&mut self.session.core).and_then(|(selection, page)| {
            Self::validate_selection(&self.session.core, &selection)?;
            Ok((selection, page))
        });
        let (selection_after, affected_page) = match result {
            Ok(result) => result,
            Err(error) => return Err(self.rollback_and_release(before, error)),
        };
        let after = match before.recapture(&mut self.session.core) {
            Ok(after) => after,
            Err(error) => return Err(self.rollback_and_release(before, error)),
        };
        if let Err(error) = self.session.did_mutate_with_affected_page(affected_page) {
            self.release_checkpoint(&after);
            return Err(self.rollback_and_release(before, error));
        }
        self.adopt_selection(selection_after.clone());
        self.record(HistoryEntry {
            before,
            after,
            after_revision: self.session.revision(),
            text_section: text_range.and_then(Self::body_text_section),
            selection_before,
            selection_after,
        });
        Ok(self.outcome(true, true))
    }

    pub fn begin_composition(
        &mut self,
        expected_revision: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.start_composition(expected_revision, false)
    }

    /// Compose over the character after the caret, as overwrite typing does.
    /// Cancelling, or committing no text, leaves that character in place.
    pub fn begin_overwrite_composition(
        &mut self,
        expected_revision: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.start_composition(expected_revision, true)
    }

    fn start_composition(
        &mut self,
        expected_revision: u64,
        overwrite: bool,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        Self::validate_selection(&self.session.core, &self.selection)?;
        if !self.selection.focus.cell_path.is_empty() {
            if self.selection.anchor.leaf_paragraph() != self.selection.focus.leaf_paragraph() {
                return Err(NativeHostError::Unsupported(
                    "cell composition requires one paragraph".into(),
                ));
            }
            Self::check_editable_text_span(&self.session.core, &self.selection)?;
        }
        self.check_snapshot_slots(2)?;
        let next_id = self.next_composition_id.checked_add(1).ok_or_else(|| {
            NativeHostError::LimitExceeded("composition identifiers exhausted".into())
        })?;
        let range = if overwrite {
            self.overwritten_range(1)?
        } else {
            self.selection.clone()
        };
        let overwrites = range != self.selection;
        let original_text = self.selected_text(&range);
        let original_contains_inline = Self::selection_has_objects(&self.session.core, &range)?;
        ime_edit::check_text_bound(&original_text)?;
        let text_only = !original_contains_inline
            && Self::formula_table(&self.session.core, range.ordered().0).is_none();
        let before = self.checkpoint(text_only.then_some(&range));
        self.composition = Some(Composition {
            id: self.next_composition_id,
            before,
            selection_before: self.selection.clone(),
            replacement_range: range,
            overwrites,
            original_text,
            original_contains_inline,
            text_only,
            preview_text: None,
            changed: false,
        });
        self.next_composition_id = next_id;
        Ok(self.outcome(false, false))
    }

    /// Replace the current preview while keeping the original selection and
    /// formatting for cancellation. Intermediate jamo are never history entries.
    pub fn update_composition(
        &mut self,
        expected_revision: u64,
        composition_id: u64,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        let composition = self.require_composition(composition_id)?;
        ime_edit::check_text_bound(text)?;
        Self::validate_text(text)?;
        if composition.preview_text.as_deref() == Some(text) {
            return Ok(self.outcome(false, false));
        }
        let selection_before = composition.replacement_range.clone();
        let selection_after = Self::replacement_end(&selection_before, text)?;
        let before = composition.before.clone();
        let changed = text != composition.original_text || composition.original_contains_inline;
        let needs_mutation = changed || composition.changed;
        if needs_mutation {
            let current = composition
                .preview_text
                .clone()
                .filter(|_| composition.changed);
            self.replace_preview(&before, &selection_before, current, changed.then_some(text))?;
            if changed
                && Self::recalculate_formulas(&mut self.session.core, &selection_after.focus)?
            {
                self.session.did_mutate()?;
            }
        }
        self.selection = selection_after;
        let composition = self.composition.as_mut().expect("validated composition");
        composition.preview_text = Some(text.to_owned());
        composition.changed = changed;
        Ok(self.outcome(needs_mutation, false))
    }

    /// Record already-applied preedit exactly once. The host sends its final
    /// committed text through update_composition before calling this method.
    pub fn commit_composition(
        &mut self,
        expected_revision: u64,
        composition_id: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        let composition = self.require_composition(composition_id)?;
        if composition.overwrites && composition.preview_text.as_deref() == Some("") {
            return self.cancel_composition(expected_revision, composition_id);
        }
        let changed = composition.changed;
        // A host can finish an atomic preview (also on focus loss) with a
        // range or an interior caret. Only its trailing caret keeps typing.
        let moved = self.pending_character.is_some()
            && self.selection
                != Self::replacement_end(
                    &composition.replacement_range,
                    composition.preview_text.as_deref().unwrap_or_default(),
                )?;
        let before = composition.before.clone();
        let after = if changed {
            self.check_snapshot_slots(1)?;
            Some(before.recapture(&mut self.session.core)?)
        } else {
            None
        };
        let composition = self.composition.take().expect("validated composition");
        if let Some(after) = after {
            self.record(HistoryEntry {
                before,
                after,
                after_revision: self.session.revision(),
                text_section: if composition.text_only {
                    Self::body_text_section(&composition.replacement_range)
                } else {
                    None
                },
                selection_before: composition.selection_before,
                selection_after: self.selection.clone(),
            });
        } else {
            self.release_checkpoint(&before);
        }
        if moved {
            self.pending_character = None;
        }
        Ok(self.outcome(false, changed))
    }

    pub fn cancel_composition(
        &mut self,
        expected_revision: u64,
        composition_id: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        let composition = self.require_composition(composition_id)?;
        let changed = composition.changed;
        let before = composition.before.clone();
        if changed {
            self.check_mutation_capacity()?;
            before.restore(&mut self.session.core, None)?;
            self.session.did_mutate()?;
        }
        let composition = self.composition.take().expect("validated composition");
        self.selection = composition.selection_before;
        self.release_checkpoint(&before);
        Ok(self.outcome(changed, false))
    }

    pub fn focus_lost(
        &mut self,
        expected_revision: u64,
        policy: NativeCompositionFocusLoss,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        match (self.composition_id(), policy) {
            (Some(id), NativeCompositionFocusLoss::Commit) => {
                self.commit_composition(expected_revision, id)
            }
            (Some(id), NativeCompositionFocusLoss::Cancel) => {
                self.cancel_composition(expected_revision, id)
            }
            (None, _) => Ok(self.outcome(false, false)),
        }
    }

    pub fn undo(&mut self, expected_revision: u64) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        let Some(entry) = self.undo.back() else {
            return Ok(self.outcome(false, false));
        };
        self.check_mutation_capacity()?;
        entry
            .before
            .restore(&mut self.session.core, entry.text_section)?;
        self.session.did_mutate()?;
        let entry = self.undo.pop_back().expect("checked history entry");
        self.pending_character = None;
        self.selection = entry.selection_before.clone();
        self.redo.push(entry);
        Ok(self.outcome(true, true))
    }

    pub fn redo(&mut self, expected_revision: u64) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        let Some(entry) = self.redo.last() else {
            return Ok(self.outcome(false, false));
        };
        self.check_mutation_capacity()?;
        entry
            .after
            .restore(&mut self.session.core, entry.text_section)?;
        self.session.did_mutate()?;
        let entry = self.redo.pop().expect("checked history entry");
        self.pending_character = None;
        self.selection = entry.selection_after.clone();
        self.undo.push_back(entry);
        Ok(self.outcome(true, true))
    }

    pub fn clear_history(
        &mut self,
        expected_revision: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        self.require_no_composition()?;
        let changed = !self.undo.is_empty() || !self.redo.is_empty();
        self.discard_history();
        Ok(self.outcome(false, changed))
    }

    fn available_history_capacity(session: &NativeDocumentSession) -> usize {
        DocumentCore::MAX_SNAPSHOTS.saturating_sub(session.core.snapshot_count() + 2) / 2
    }

    fn check_snapshot_slots(&self, count: usize) -> Result<(), NativeHostError> {
        if self.session.core.snapshot_count() + count > DocumentCore::MAX_SNAPSHOTS
            || self
                .session
                .core
                .next_snapshot_id
                .checked_add(count as u32)
                .is_none()
        {
            return Err(NativeHostError::LimitExceeded(
                "native editor snapshot budget exhausted".into(),
            ));
        }
        Ok(())
    }

    fn check_mutation_capacity(&self) -> Result<(), NativeHostError> {
        self.session
            .revision()
            .checked_add(1)
            .ok_or_else(|| NativeHostError::LimitExceeded("document revision exhausted".into()))
            .map(|_| ())
    }

    fn require_no_composition(&self) -> Result<(), NativeHostError> {
        if self.composition.is_some() {
            Err(NativeHostError::InvalidArgument(
                "commit or cancel the active composition first".into(),
            ))
        } else {
            Ok(())
        }
    }

    fn require_composition(&self, id: u64) -> Result<&Composition, NativeHostError> {
        self.composition
            .as_ref()
            .filter(|composition| composition.id == id)
            .ok_or_else(|| {
                NativeHostError::InvalidArgument("inactive or stale composition identifier".into())
            })
    }

    pub(super) fn validate_text(text: &str) -> Result<(), NativeHostError> {
        if text.chars().any(char::is_control) {
            return Err(NativeHostError::Unsupported(
                "text input does not insert control characters, tabs or paragraphs".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn validate_selection(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        if !selection.anchor.cell_path.is_empty() || !selection.focus.cell_path.is_empty() {
            return core
                .check_native_selection_support(selection)
                .map_err(Into::into);
        }
        for position in [&selection.anchor, &selection.focus] {
            core.validate_native_text_position(position)
                .map_err(|error| NativeHostError::InvalidArgument(error.to_string()))?;
        }
        if selection.anchor.section != selection.focus.section {
            return Err(NativeHostError::Unsupported(
                "cross-section text replacement is not supported".into(),
            ));
        }
        core.check_native_selection_support(selection)
            .map_err(|error| NativeHostError::Unsupported(error.to_string()))
    }

    pub(super) fn check_editable_text_span(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        let (start, end) = selection.ordered();
        if start.cell_path.is_empty() {
            return Self::check_body_text_span(core, selection);
        }
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        // Resolve through the editable path to check every ancestor cell's
        // protection before any mutation, including a join through the range.
        core.native_editable_text_paragraph(start)?;
        if start.scalar_offset < core.native_story_text_start(start) {
            return Err(NativeHostError::Unsupported(
                "the automatic note number cannot be edited as text".into(),
            ));
        }
        if first == last {
            Self::check_inline_deletion_protection(core, selection)
        } else {
            Self::check_spanning_deletion(core, start, end)
        }
    }

    /// A span across paragraphs also removes the objects inside it. Locked
    /// objects and fields cut by either edge keep the whole span in place.
    /// Keep this separate from selection validation: read-only navigation and
    /// identical-text no-ops do not need to modify an object's paragraph.
    pub(super) fn check_body_text_span(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        let (start, end) = selection.ordered();
        if start.paragraph == end.paragraph {
            Self::check_inline_deletion_protection(core, selection)
        } else {
            Self::check_spanning_deletion(core, start, end)
        }
    }

    pub(super) fn check_spanning_deletion(
        core: &DocumentCore,
        start: &NativeTextPosition,
        end: &NativeTextPosition,
    ) -> Result<(), NativeHostError> {
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        let from = core.native_layout_offset(start)?;
        let to = core.native_layout_offset(end)?;
        let (from_text, to_text) = (start.scalar_offset as usize, end.scalar_offset as usize);
        let paragraphs = core.native_text_container(start)?;
        for (index, paragraph) in paragraphs.iter().enumerate().take(last + 1).skip(first) {
            let (opens, closes) = (index == first, index == last);
            let whole_fields = paragraph.orphan_field_ends.is_empty()
                && paragraph.field_ranges.iter().all(|field| {
                    let before = opens && field.end_char_idx <= from_text;
                    let after = closes && field.start_char_idx >= to_text;
                    let removed = (!opens || field.start_char_idx >= from_text)
                        && (!closes || field.end_char_idx <= to_text);
                    before || after || removed
                })
                && paragraph
                    .controls
                    .iter()
                    .enumerate()
                    .all(|(slot, control)| {
                        !matches!(control, Control::Field(_))
                            || paragraph
                                .field_ranges
                                .iter()
                                .any(|field| field.control_idx == slot)
                    });
            if !whole_fields {
                return Err(NativeHostError::Unsupported(
                    "a selection cannot remove only one side of a field".into(),
                ));
            }
            // Floating objects at the end of the last paragraph go with it.
            let to_end =
                closes && to == crate::document_core::helpers::logical_paragraph_length(paragraph);
            let locked = paragraph
                .controls
                .iter()
                .zip(paragraph.logical_control_positions())
                .any(|(control, slot)| {
                    let removed = (!opens || slot >= from) && (!closes || slot < to || to_end);
                    let structural =
                        matches!(control, Control::SectionDef(_) | Control::ColumnDef(_));
                    removed && !structural && !super::object_deletion::can_delete_control(control)
                });
            if locked {
                return Err(NativeHostError::Unsupported(
                    "locked objects cannot be removed with the selected text".into(),
                ));
            }
        }
        Ok(())
    }

    /// The text-only clipboard and exporter omit objects. Hosts copy those
    /// spans as fragments.
    pub(super) fn check_exportable_text_span(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        let (start, end) = selection.ordered();
        if start.paragraph == end.paragraph {
            return Self::check_inline_deletion_protection(core, selection);
        }
        for paragraph in &core.document().sections[start.section as usize].paragraphs
            [start.paragraph as usize..=end.paragraph as usize]
        {
            if paragraph.controls.iter().any(|control| {
                // Blank documents carry these section/column definitions. Other
                // controls (including fields, bookmarks, headers and unknown
                // controls) are not plain text.
                !matches!(control, Control::SectionDef(_) | Control::ColumnDef(_))
            }) {
                return Err(NativeHostError::Unsupported(
                    "text clipboard export cannot include semantic-control paragraphs".into(),
                ));
            }
        }
        Ok(())
    }

    /// Whether removing the selection removes more than text.
    fn selection_has_objects(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<bool, NativeHostError> {
        let (start, end) = selection.ordered();
        if start.leaf_paragraph() != end.leaf_paragraph() {
            return Self::spans_objects(core, start, end);
        }
        let paragraph = core.native_text_paragraph(start)?;
        let from = core.native_layout_offset(start)?;
        let to = core.native_layout_offset(end)?;
        Ok(paragraph
            .controls
            .iter()
            .zip(paragraph.logical_control_positions())
            .any(|(control, slot)| control.is_logical_inline() && (from..to).contains(&slot)))
    }

    fn spans_objects(
        core: &DocumentCore,
        start: &NativeTextPosition,
        end: &NativeTextPosition,
    ) -> Result<bool, NativeHostError> {
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        Ok(core.native_text_container(start)?[first..=last]
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .any(|control| !matches!(control, Control::SectionDef(_) | Control::ColumnDef(_))))
    }

    fn check_inline_deletion_protection(
        core: &DocumentCore,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        let (start, end) = selection.ordered();
        let paragraph = core.native_editable_text_paragraph(start)?;
        let from = core.native_layout_offset(start)?;
        let to = core.native_layout_offset(end)?;
        for (control, slot) in paragraph
            .controls
            .iter()
            .zip(paragraph.logical_control_positions())
        {
            if !control.is_logical_inline() || !(from..to).contains(&slot) {
                continue;
            }
            if !super::object_deletion::can_delete_inline(control) {
                return Err(NativeHostError::Unsupported(
                    "locked inline objects cannot be removed".into(),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn replacement_end(
        selection: &NativeTextSelection,
        text: &str,
    ) -> Result<NativeTextSelection, NativeHostError> {
        let (start, _) = selection.ordered();
        let length = u32::try_from(text.chars().count()).map_err(|_| {
            NativeHostError::LimitExceeded("input text exceeds the scalar address range".into())
        })?;
        let mut end = start.clone();
        end.scalar_offset = end.scalar_offset.checked_add(length).ok_or_else(|| {
            NativeHostError::LimitExceeded("input text exceeds the scalar address range".into())
        })?;
        if length > 0 {
            end.inline_affinity = 0;
        }
        Ok(NativeTextSelection {
            anchor: end.clone(),
            focus: end,
        })
    }

    pub(super) fn selected_text(&self, selection: &NativeTextSelection) -> String {
        let (start, end) = selection.ordered();
        let paragraphs = self
            .session
            .core
            .native_text_container(start)
            .expect("validated text container");
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        let selection_paragraphs = &paragraphs[first..=last];
        selection_paragraphs
            .iter()
            .enumerate()
            .map(|(index, paragraph)| {
                let from = if index == 0 {
                    start.scalar_offset as usize
                } else {
                    0
                };
                let count = if index + 1 == selection_paragraphs.len() {
                    end.scalar_offset as usize - from
                } else {
                    usize::MAX
                };
                paragraph
                    .text
                    .chars()
                    .skip(from)
                    .take(count)
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn apply_typed_replacement(
        core: &mut DocumentCore,
        range: &NativeTextSelection,
        text: &str,
        patch: Option<&NativeCharacterFormatting>,
    ) -> Result<(), NativeHostError> {
        Self::apply_replacement(core, range, text)?;
        if let Some(patch) = patch.filter(|_| !text.is_empty()) {
            let start = range.ordered().0;
            let offset = start.scalar_offset as usize;
            core.apply_char_format_native(
                start.section as usize,
                start.paragraph as usize,
                offset,
                offset + text.chars().count(),
                &patch.properties()?,
            )?;
        }
        Ok(())
    }

    pub(super) fn apply_replacement(
        core: &mut DocumentCore,
        selection: &NativeTextSelection,
        text: &str,
    ) -> Result<Option<u32>, NativeHostError> {
        // Also covers IME previews and command edit ranges distinct from the
        // editor's current selection. This check precedes all core mutations.
        Self::check_editable_text_span(core, selection)?;
        Self::apply_checked_replacement(core, selection, text)
    }

    fn apply_checked_replacement(
        core: &mut DocumentCore,
        selection: &NativeTextSelection,
        text: &str,
    ) -> Result<Option<u32>, NativeHostError> {
        let (start, end) = selection.ordered();
        if start.leaf_paragraph() == end.leaf_paragraph()
            && core
                .native_text_paragraph(start)?
                .controls
                .iter()
                .any(Control::is_logical_inline)
        {
            let from = core.native_layout_offset(start)?;
            let to = core.native_layout_offset(end)?;
            if start.cell_path.is_empty() {
                let result = core.replace_body_text_logical(
                    start.section as usize,
                    start.paragraph as usize,
                    from,
                    to,
                    text,
                )?;
                if result.document_pagination_pending {
                    core.paginate_if_needed();
                }
                return Ok(result.affected_page_index);
            }
            core.replace_cell_text_logical(
                start.section as usize,
                start.paragraph as usize,
                &legacy_cell_path(&start.cell_path),
                from,
                to,
                text,
            )?;
            return Ok(None);
        }
        if start.leaf_paragraph() != end.leaf_paragraph() && Self::spans_objects(core, start, end)?
        {
            // The clipboard splice removes text and objects by the same logical
            // edges that copying uses, then joins the two remaining sides.
            let caret = core.splice_clipboard_fragment(selection, Vec::new())?;
            return if text.is_empty() {
                Ok(None)
            } else {
                Self::apply_checked_replacement(core, &caret, text)
            };
        }
        if !start.cell_path.is_empty() {
            let path = legacy_cell_path(&start.cell_path);
            let section = start.section as usize;
            let paragraph = start.paragraph as usize;
            let offset = start.scalar_offset as usize;
            if start.leaf_paragraph() == end.leaf_paragraph() {
                return Ok(core.replace_text_in_editor_cell(
                    section,
                    paragraph,
                    &path,
                    offset,
                    (end.scalar_offset - start.scalar_offset) as usize,
                    text,
                )?);
            } else {
                core.delete_range_in_cell_by_path(
                    section,
                    paragraph,
                    &path,
                    start.leaf_paragraph() as usize,
                    offset,
                    end.leaf_paragraph() as usize,
                    end.scalar_offset as usize,
                )?;
                if !text.is_empty() {
                    core.insert_text_in_cell_by_path(section, paragraph, &path, offset, text)?;
                }
            }
            return Ok(None);
        }
        if start.paragraph == end.paragraph
            && end.scalar_offset - start.scalar_offset <= 8
            && text.chars().count() <= 8
            && !text.contains(['\r', '\n', '\t'])
        {
            let result = core.replace_body_text_local(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                (end.scalar_offset - start.scalar_offset) as usize,
                text,
            )?;
            // Page-local and already reflowed edits have settled geometry.
            if result.document_pagination_pending {
                core.paginate_if_needed();
            }
            return Ok(result.affected_page_index);
        }
        if start == end && !text.is_empty() {
            return Ok(core.insert_text_for_editor(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                text,
            )?);
        }
        if start != end {
            core.delete_range_native(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                end.paragraph as usize,
                end.scalar_offset as usize,
                None,
            )?;
        }
        if !text.is_empty() {
            core.insert_text_native(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                text,
            )?;
        }
        Ok(None)
    }

    /// Replace the current preedit span. Returning to the original text
    /// restores its exact styles and coordinates, even for a reverse selection.
    fn replace_preview(
        &mut self,
        before: &Checkpoint,
        range: &NativeTextSelection,
        current: Option<String>,
        text: Option<&str>,
    ) -> Result<(), NativeHostError> {
        self.check_mutation_capacity()?;
        let Some(text) = text else {
            before.restore(&mut self.session.core, None)?;
            self.session.did_mutate()?;
            return Ok(());
        };
        // A structural selection can span paragraphs and formatted controls.
        // Rebuild it from its full baseline rather than changing its shape twice.
        // Each formatted preview can register new fonts and shapes. Replaying
        // from the baseline avoids accumulating temporary jamo in DocInfo.
        if (range.anchor != range.focus || self.pending_character.is_some())
            && before.snapshot().is_some()
        {
            self.check_snapshot_slots(1)?;
            let rollback = Checkpoint::capture(&mut self.session.core, None);
            let reset = if current.is_some() {
                before.restore(&mut self.session.core, None)
            } else {
                Ok(())
            };
            let result = reset
                .and_then(|_| {
                    Self::apply_typed_replacement(
                        &mut self.session.core,
                        range,
                        text,
                        self.pending_character.as_ref(),
                    )
                })
                .and_then(|_| self.session.did_mutate().map(|_| ()));
            if let Err(error) = result {
                return Err(self.rollback_and_release(rollback, error));
            }
            self.release_checkpoint(&rollback);
            return Ok(());
        }
        let span = match current.as_deref() {
            Some(preview) => NativeTextSelection {
                anchor: range.ordered().0.clone(),
                focus: Self::replacement_end(range, preview)?.focus,
            },
            None => range.clone(),
        };
        // Reject protected spans before changing or restoring anything.
        Self::check_editable_text_span(&self.session.core, &span)?;
        let result = Self::apply_checked_replacement(&mut self.session.core, &span, text)
            .and_then(|page| self.session.did_mutate_with_affected_page(page).map(|_| ()));
        match result {
            Ok(()) => Ok(()),
            Err(error) => Err(self.restore_composition_preview(before, range, current, error)),
        }
    }

    /// Recover the document state of the previous IME step after an in-place
    /// preview edit failed. This slow path restores the composition baseline.
    fn restore_composition_preview(
        &mut self,
        before: &Checkpoint,
        replacement: &NativeTextSelection,
        preview: Option<String>,
        original_error: NativeHostError,
    ) -> NativeHostError {
        let restored =
            before
                .restore(&mut self.session.core, None)
                .and_then(|_| match preview.as_deref() {
                    Some(text) => {
                        Self::apply_replacement(&mut self.session.core, replacement, text)
                            .map(|_| ())
                    }
                    None => Ok(()),
                });
        // A rejected update must leave the previously published revision valid.
        match restored {
            Ok(()) => original_error,
            Err(error) => error,
        }
    }

    fn record(&mut self, mut entry: HistoryEntry) {
        // A formatted composition changes DocInfo too. Restore the full snapshot.
        if self.pending_character.is_some() {
            entry.text_section = None;
        }
        while let Some(entry) = self.redo.pop() {
            self.discard_entry(entry);
        }
        self.undo.push_back(entry);
        self.trim_history();
    }

    fn discard_entry(&mut self, entry: HistoryEntry) {
        self.release_checkpoint(&entry.before);
        self.release_checkpoint(&entry.after);
    }

    /// The only section a body text replacement can change.
    fn body_text_section(selection: &NativeTextSelection) -> Option<usize> {
        let (start, end) = selection.ordered();
        (start.cell_path.is_empty() && end.cell_path.is_empty() && start.section == end.section)
            .then_some(start.section as usize)
    }

    /// Discard a snapshot unless remaining history or composition still uses it.
    pub(super) fn release_snapshot(&mut self, id: u32) {
        let shared =
            self.undo.iter().chain(&self.redo).any(|entry| {
                entry.before.snapshot() == Some(id) || entry.after.snapshot() == Some(id)
            }) || self
                .composition
                .as_ref()
                .is_some_and(|value| value.before.snapshot() == Some(id));
        if !shared {
            self.session.core.discard_snapshot_native(id);
        }
    }

    /// Restore a failed action's baseline; release it only if this action owned it.
    fn rollback_and_release(
        &mut self,
        before: Checkpoint,
        original_error: NativeHostError,
    ) -> NativeHostError {
        let restored = before.restore(&mut self.session.core, None);
        self.release_checkpoint(&before);
        restored.err().unwrap_or(original_error)
    }

    fn discard_history(&mut self) {
        while let Some(entry) = self.undo.pop_front() {
            self.discard_entry(entry);
        }
        while let Some(entry) = self.redo.pop() {
            self.discard_entry(entry);
        }
    }

    pub(super) fn outcome(
        &self,
        document_changed: bool,
        history_changed: bool,
    ) -> NativeEditOutcome {
        NativeEditOutcome {
            revision: self.session.revision(),
            selection: self.selection.clone(),
            document_changed,
            history_changed,
            composition_id: self.composition_id(),
        }
    }
}
