//! Bounded, atomic UTF-16 IME deltas over one plain body or editable cell paragraph.
//!
//! Context text includes the active native preview. Qt adapters translate their
//! preview-excluding offsets using `preedit`; Flutter deltas use this text as
//! their oldText. Offset conversion never clamps a surrogate or context boundary.

#[path = "ime_paragraph_breaks.rs"]
mod paragraph_breaks;
use paragraph_breaks::{is_break, ParagraphBreaks};
use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::{Checkpoint, Composition, HistoryEntry, NativeEditOutcome, NativeEditor};
use crate::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use crate::native_host::accessibility::{native_scalar_to_utf16, native_utf16_to_scalar};
use crate::native_host::commands::{NativeImeContext, NATIVE_IME_CONTEXT_SCALARS};
use crate::native_host::NativeHostError;
use crate::DocumentCore;

pub const MAX_IME_EDIT_BYTES: usize = 16 * 1024;
pub const MAX_IME_EDIT_SCALARS: usize = NATIVE_IME_CONTEXT_SCALARS;

/// Half-open UTF-16 offsets in the context specified by the containing request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeImeUtf16Range {
    pub start: u32,
    pub end: u32,
}

/// Direction-preserving UTF-16 selection; offsets refer to the resulting text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeImeUtf16Selection {
    pub anchor: u32,
    pub focus: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeImeEditContext {
    pub revision: u64,
    pub font_generation: u64,
    pub context: NativeImeContext,
    pub selection: NativeTextSelection,
    pub composition_id: Option<u64>,
    /// The entire active preview inside `context.text`, including an unchanged
    /// original selection when beginComposition has not received a preview yet.
    pub preedit: Option<NativeImeUtf16Range>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeImeReplacement {
    pub range: NativeImeUtf16Range,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeImePreedit {
    /// Range in the committed result, before this new preview is inserted.
    pub replacement: NativeImeReplacement,
    /// Selection in the final result; both ends must lie inside the new preview.
    pub selection: Option<NativeImeUtf16Selection>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeImeEdit {
    /// Replace only within the active preview, preserving its original undo and
    /// cancel baseline. Selection refers to the resulting context text.
    Continue {
        replacement: NativeImeReplacement,
        selection: Option<NativeImeUtf16Selection>,
    },
    /// Commit a context replacement and any existing composition as one undo
    /// entry. `selection` is in the committed result. An optional new preedit
    /// has its own cancellation baseline after that commit.
    Commit {
        replacement: NativeImeReplacement,
        selection: Option<NativeImeUtf16Selection>,
        preedit: Option<NativeImePreedit>,
    },
    /// Commit separated replacements from one original context as one undo
    /// entry, keeping the content and character styles between those ranges.
    /// This command requires a context without an active native composition.
    CommitBatch {
        replacements: Vec<NativeImeReplacement>,
        selection: Option<NativeImeUtf16Selection>,
    },
}

struct Replacement {
    range: NativeTextSelection,
    scalars: Range<usize>,
    result: String,
    end: usize,
    changed: bool,
}

struct PlannedPreedit {
    range: NativeTextSelection,
    text: String,
    original: String,
    selection: NativeTextSelection,
    changed: bool,
}

impl NativeEditor {
    pub fn ime_edit_context(
        &self,
        expected_revision: u64,
    ) -> Result<NativeImeEditContext, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        Self::validate_selection(&self.session.core, &self.selection)?;
        same_paragraph(&self.selection)?;
        if self.selection.focus.cell_path.is_empty() {
            Self::check_body_text_span(&self.session.core, &self.selection)?;
        }
        let context = self.ime_context(expected_revision)?;
        if context.anchor_scalar.is_none() || context.selection_truncated {
            return Err(limit("IME selection is outside the bounded context"));
        }
        let preedit = if let Some(composition) = &self.composition {
            same_paragraph(&composition.replacement_range)?;
            check_text_bound(&composition.original_text)?;
            let text = composition
                .preview_text
                .as_deref()
                .unwrap_or(&composition.original_text);
            check_text_bound(text)?;
            let start = composition.replacement_range.ordered().0;
            if !same_text_address(start, &context.position) {
                return Err(invalid("composition is outside the IME paragraph"));
            }
            let local = start
                .scalar_offset
                .checked_sub(context.absolute_start_scalar)
                .ok_or_else(|| limit("active preedit is outside the bounded context"))?;
            let end = local
                .checked_add(text.chars().count() as u32)
                .ok_or_else(|| limit("active preedit exceeds scalar addresses"))?;
            let range = NativeImeUtf16Range {
                start: native_scalar_to_utf16(&context.text, local)?,
                end: native_scalar_to_utf16(&context.text, end)?,
            };
            let scalars = scalar_range(&context.text, range)?;
            if scalar_text(&context.text, scalars) != text {
                return Err(invalid("active preview and IME context disagree"));
            }
            Some(range)
        } else {
            None
        };
        Ok(NativeImeEditContext {
            revision: self.session.revision(),
            font_generation: self.session.font_generation(),
            context,
            selection: self.selection.clone(),
            composition_id: self.composition_id(),
            preedit,
        })
    }

    pub fn apply_ime_edit(
        &mut self,
        expected_revision: u64,
        expected: &NativeImeEditContext,
        edit: NativeImeEdit,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.session.check_revision(expected_revision)?;
        // Reject large untrusted strings before counting scalars or comparing a
        // caller's entire context. The exact current snapshot remains authority.
        check_text_bound(&expected.context.text)?;
        check_text_bound(&expected.context.selected_text)?;
        Self::validate_selection(&self.session.core, &expected.selection)?;
        if expected != &self.ime_edit_context(expected_revision)? {
            return Err(invalid(
                "stale IME context, selection or composition identity",
            ));
        }
        match edit {
            NativeImeEdit::Continue {
                replacement,
                selection,
            } => self.continue_ime_edit(expected, replacement, selection),
            NativeImeEdit::Commit {
                replacement,
                selection,
                preedit,
            } => self.commit_ime_edit(expected, replacement, selection, preedit),
            NativeImeEdit::CommitBatch {
                replacements,
                selection,
            } => self.commit_ime_batch(expected, &replacements, selection),
        }
    }

    fn commit_ime_batch(
        &mut self,
        expected: &NativeImeEditContext,
        replacements: &[NativeImeReplacement],
        selection: Option<NativeImeUtf16Selection>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        if self.composition.is_some() {
            return Err(invalid("a batch requires an inactive IME composition"));
        }
        if replacements.len() > MAX_IME_EDIT_SCALARS {
            return Err(limit("IME batch exceeds the replacement count limit"));
        }

        let original = &expected.context.text;
        let characters: Vec<_> = original.chars().collect();
        let mut result = String::with_capacity(original.len());
        let mut planned = Vec::with_capacity(replacements.len());
        let mut last_end = 0;
        let mut inserted_bytes = 0;
        let mut inserted_scalars = 0;
        let mut result_scalars = 0;
        let mut default_caret = expected.context.cursor_scalar as usize;
        for (index, replacement) in replacements.iter().enumerate() {
            let range = scalar_range(original, replacement.range)?;
            if index != 0 && range.start <= last_end {
                return Err(invalid(
                    "IME batch replacements must be ordered and separated",
                ));
            }
            check_input(&replacement.text, None)?;
            let replacement_scalars = replacement.text.chars().count();
            inserted_bytes += replacement.text.len();
            inserted_scalars += replacement_scalars;
            if inserted_bytes > MAX_IME_EDIT_BYTES || inserted_scalars > MAX_IME_EDIT_SCALARS {
                return Err(limit("IME batch exceeds the combined input limit"));
            }

            result.extend(&characters[last_end..range.start]);
            result.push_str(&replacement.text);
            result_scalars += range.start - last_end + replacement_scalars;
            last_end = range.end;
            if characters[range.clone()]
                .iter()
                .copied()
                .ne(replacement.text.chars())
            {
                planned.push((
                    NativeTextSelection {
                        anchor: native_position(expected, range.start)?,
                        focus: native_position(expected, range.end)?,
                    },
                    replacement.text.as_str(),
                ));
                default_caret = result_scalars;
            }
        }
        result.extend(&characters[last_end..]);
        let selection = plan_selection(expected, &result, selection, default_caret)?;
        self.check_next_ime_window(expected, &result, &selection, None)?;
        if planned.is_empty() {
            self.adopt_selection(selection);
            return Ok(self.outcome(false, false));
        }

        self.check_edit_ready(expected.revision)?;
        Self::check_editable_text_span(&self.session.core, &self.selection)?;
        // Every range in a batch is expressed in this one paragraph.
        let target = planned[0].0.clone();
        let formulas = Self::formula_table(&self.session.core, &target.anchor).is_some();
        let patch = self.pending_character.clone();
        let keep_typing = patch.is_some()
            && planned.len() == 1
            && target == expected.selection
            && selection == Self::replacement_end(&target, planned[0].1)?;
        let outcome = self.commit_edit_transaction(
            (!formulas && patch.is_none()).then_some(&target),
            |core| {
                // Each range refers to the original context. Apply from right to
                // left so earlier scalar offsets remain valid.
                for (range, text) in planned.into_iter().rev() {
                    Self::apply_typed_replacement(
                        core,
                        &range,
                        text,
                        patch.as_ref().filter(|_| range == expected.selection),
                    )?;
                }
                Self::recalculate_formulas(core, &selection.focus)?;
                Ok((selection, None))
            },
        )?;
        self.pending_character = patch.filter(|_| keep_typing);
        Ok(outcome)
    }

    fn continue_ime_edit(
        &mut self,
        expected: &NativeImeEditContext,
        replacement: NativeImeReplacement,
        selection: Option<NativeImeUtf16Selection>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        check_input(&replacement.text, None)?;
        let preview_range = expected
            .preedit
            .ok_or_else(|| invalid("no active IME composition"))?;
        let preview_scalars = scalar_range(&expected.context.text, preview_range)?;
        let replacement = plan_replacement(expected, &expected.context.text, &replacement)?;
        if replacement.scalars.start < preview_scalars.start
            || replacement.scalars.end > preview_scalars.end
        {
            return Err(invalid(
                "continuing IME delta must stay inside its active preedit",
            ));
        }
        let removed = replacement.scalars.end - replacement.scalars.start;
        let inserted = replacement.end - replacement.scalars.start;
        let preview_end = preview_scalars.end - removed + inserted;
        let preview = scalar_text(&replacement.result, preview_scalars.start..preview_end);
        let selected = plan_selection(expected, &replacement.result, selection, preview_end)?;
        check_preview_selection(expected, &selected, preview_scalars.start..preview_end)?;
        self.check_next_ime_window(
            expected,
            &replacement.result,
            &selected,
            Some(preview_scalars.start..preview_end),
        )?;
        let composition = self
            .composition
            .as_ref()
            .expect("validated composition context");
        let baseline = composition.before.clone();
        let range = composition.replacement_range.clone();
        let changed = preview != composition.original_text;
        let mutation = replacement.changed;
        if mutation {
            let current = composition
                .preview_text
                .clone()
                .filter(|_| composition.changed);
            self.replace_preview(
                &baseline,
                &range,
                current,
                changed.then_some(preview.as_str()),
            )?;
            if changed && Self::recalculate_formulas(&mut self.session.core, &selected.focus)? {
                self.session.did_mutate()?;
            }
        }
        self.selection = selected;
        let composition = self
            .composition
            .as_mut()
            .expect("validated composition context");
        composition.preview_text = Some(preview);
        composition.changed = changed;
        Ok(self.outcome(mutation, false))
    }

    fn commit_ime_edit(
        &mut self,
        expected: &NativeImeEditContext,
        replacement: NativeImeReplacement,
        selection: Option<NativeImeUtf16Selection>,
        preedit: Option<NativeImePreedit>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let preview_text = preedit.as_ref().map(|p| p.replacement.text.as_str());
        check_ime_input(&replacement.text, preview_text, true)?;
        let committed = plan_replacement(expected, &expected.context.text, &replacement)?;
        let breaks =
            ParagraphBreaks::parse(&replacement.text, committed.range.anchor.scalar_offset)?;
        let mut committed_selection =
            plan_selection(expected, &committed.result, selection, committed.end)?;
        if let Some(breaks) = &breaks {
            breaks.project_selection(&mut committed_selection)?;
        } else {
            self.check_next_ime_window(expected, &committed.result, &committed_selection, None)?;
        }
        let baseline = if let Some(composition) = &self.composition {
            let range = scalar_range(
                &expected.context.text,
                expected.preedit.expect("composition context"),
            )?;
            replace_scalars(&expected.context.text, range, &composition.original_text)
        } else {
            expected.context.text.clone()
        };
        let history_changed = breaks.is_some() || committed.result != baseline;
        let restore_baseline =
            !history_changed && self.composition.as_ref().is_some_and(|value| value.changed);
        let preview = preedit
            .map(|preview| {
                let replacement =
                    plan_replacement(expected, &committed.result, &preview.replacement)?;
                // The next context query validates this cancellation baseline
                // too. A short preview can replace a span larger than either
                // bounded input after the commit has expanded the context.
                let original = scalar_text(&committed.result, replacement.scalars.clone());
                check_text_bound(&original)?;
                let selected = plan_selection(
                    expected,
                    &replacement.result,
                    preview.selection,
                    replacement.end,
                )?;
                let span = replacement.scalars.start..replacement.end;
                check_preview_selection(expected, &selected, span.clone())?;
                if breaks.is_none() {
                    self.check_next_ime_window(
                        expected,
                        &replacement.result,
                        &selected,
                        Some(span),
                    )?;
                }
                let mut preview = PlannedPreedit {
                    range: replacement.range,
                    original,
                    text: preview.replacement.text,
                    selection: selected,
                    changed: replacement.changed,
                };
                if let Some(breaks) = &breaks {
                    breaks.project_preedit(&mut preview)?;
                }
                Ok::<_, NativeHostError>(preview)
            })
            .transpose()?;
        let next_id = if preview.is_some() {
            Some(
                self.next_composition_id
                    .checked_add(1)
                    .ok_or_else(|| limit("composition identifiers exhausted"))?,
            )
        } else {
            None
        };
        let mutation = breaks.is_some()
            || committed.changed
            || restore_baseline
            || preview.as_ref().is_some_and(|value| value.changed);
        let slots =
            usize::from(mutation) + usize::from(history_changed) + usize::from(preview.is_some());
        let old_before = self.composition.as_ref().map(|value| value.before.clone());
        let formulas = Self::formula_table(&self.session.core, &committed.range.anchor).is_some();
        // Only new text at the insertion point or within its existing preview
        // inherits the reservation. An IME can also edit surrounding text.
        let typing = self.pending_character.is_some()
            && breaks.is_none()
            && match expected.preedit {
                Some(preedit) => {
                    replacement.range.start >= preedit.start && replacement.range.end <= preedit.end
                }
                None => committed.range == expected.selection,
            };
        let keep_typing = typing
            && committed_selection == Self::replacement_end(&committed.range, &replacement.text)?
            && preview
                .as_ref()
                .is_none_or(|next| next.range == committed_selection);
        let patch = self.pending_character.clone();
        let target =
            (!self.has_external_snapshots && breaks.is_none() && !formulas && patch.is_none())
                .then_some(&committed.range);
        let undo_selection = self
            .composition
            .as_ref()
            .map(|value| value.selection_before.clone())
            .unwrap_or_else(|| self.selection.clone());
        let ((after, preview_before), mut rollback) =
            self.ime_transaction(slots, mutation, target, |core, allocated| {
                if restore_baseline {
                    old_before
                        .as_ref()
                        .expect("restoring composition")
                        .restore_preedit(core)?;
                } else if let Some(breaks) = &breaks {
                    breaks.apply(core, &committed.range)?;
                    check_structured_window(core, &committed_selection, None)?;
                } else if committed.changed {
                    Self::apply_typed_replacement(
                        core,
                        &committed.range,
                        &replacement.text,
                        patch.as_ref().filter(|_| typing),
                    )?;
                }
                if !restore_baseline && (breaks.is_some() || committed.changed) {
                    Self::recalculate_formulas(core, &committed_selection.focus)?;
                }
                let after = history_changed.then(|| retain_checkpoint(core, allocated, target));
                let preview_before = preview.as_ref().map(|next| {
                    if let Some(Checkpoint::Text(point)) = &after {
                        if point.covers(&next.range) {
                            return Checkpoint::Text(point.clone());
                        }
                    }
                    retain_checkpoint(core, allocated, target.map(|_| &next.range))
                });
                if let Some(preview) = &preview {
                    if preview.changed {
                        Self::apply_typed_replacement(
                            core,
                            &preview.range,
                            &preview.text,
                            patch.as_ref().filter(|_| keep_typing),
                        )?;
                        Self::recalculate_formulas(core, &preview.selection.focus)?;
                    }
                    if breaks.is_some() {
                        check_structured_window(core, &preview.selection, Some(preview))?;
                    }
                }
                Ok((after, preview_before))
            })?;
        // Every fallible operation precedes publication of editor-owned state.
        self.composition = None;
        if history_changed {
            let before = match old_before {
                Some(point @ Checkpoint::Text(_)) if breaks.is_some() => rollback
                    .take()
                    .expect("break has a rollback")
                    .before_break(point),
                Some(point) => point,
                None => rollback.take().expect("changing action baseline"),
            };
            self.record(HistoryEntry {
                before,
                after: after.expect("changing action checkpoint"),
                after_revision: self.session.revision(),
                text_section: None,
                selection_before: undo_selection,
                selection_after: committed_selection.clone(),
            });
        } else if let Some(prior) = old_before {
            self.release_checkpoint(&prior);
        }
        if let Some(rollback) = rollback {
            self.release_checkpoint(&rollback);
        }
        if !keep_typing {
            self.pending_character = None;
        }
        self.selection = committed_selection.clone();
        if let Some(preview) = preview {
            self.composition = Some(Composition {
                id: self.next_composition_id,
                before: preview_before.expect("new composition baseline"),
                selection_before: committed_selection,
                replacement_range: preview.range,
                overwrites: false,
                original_text: preview.original,
                original_contains_inline: false,
                text_only: !formulas,
                preview_text: Some(preview.text),
                changed: preview.changed,
            });
            self.next_composition_id = next_id.expect("new composition identifier");
            self.selection = preview.selection;
        }
        Ok(self.outcome(mutation, history_changed))
    }

    fn check_next_ime_window(
        &self,
        expected: &NativeImeEditContext,
        result: &str,
        selection: &NativeTextSelection,
        preview: Option<Range<usize>>,
    ) -> Result<(), NativeHostError> {
        let position = &expected.context.position;
        let paragraph = &self.session.core.native_text_paragraph(position)?.text;
        let length = paragraph
            .chars()
            .count()
            .checked_sub(expected.context.text.chars().count())
            .and_then(|value| value.checked_add(result.chars().count()))
            .ok_or_else(|| limit("IME paragraph length overflow"))?;
        let preview = preview
            .map(|span| {
                Ok::<_, NativeHostError>((
                    native_position(expected, span.start)?.scalar_offset,
                    native_position(expected, span.end)?.scalar_offset,
                ))
            })
            .transpose()?;
        validate_ime_window(length, selection, preview)
    }

    /// The core event log remains append-only, matching edit_transaction. Only
    /// new snapshots are discarded on error; old composition/history/save state
    /// is untouched, and the native revision is advanced once after success.
    fn ime_transaction<T>(
        &mut self,
        snapshot_slots: usize,
        mutation: bool,
        target: Option<&NativeTextSelection>,
        edit: impl FnOnce(&mut DocumentCore, &mut Vec<u32>) -> Result<T, NativeHostError>,
    ) -> Result<(T, Option<Checkpoint>), NativeHostError> {
        self.check_snapshot_slots(snapshot_slots)?;
        if mutation {
            self.check_mutation_capacity()?;
        }
        let rollback = mutation.then(|| Checkpoint::capture(&mut self.session.core, target));
        let mut allocated = Vec::new();
        let result = edit(&mut self.session.core, &mut allocated).and_then(|result| {
            if mutation {
                self.session.did_mutate()?;
            }
            Ok(result)
        });
        match result {
            Ok(result) => Ok((result, rollback)),
            Err(error) => {
                for snapshot in allocated {
                    self.session.core.discard_snapshot_native(snapshot);
                }
                Err(match rollback {
                    Some(point) => self.rollback_and_release(point, error),
                    None => error,
                })
            }
        }
    }
}

fn retain_checkpoint(
    core: &mut DocumentCore,
    allocated: &mut Vec<u32>,
    target: Option<&NativeTextSelection>,
) -> Checkpoint {
    let point = Checkpoint::capture(core, target);
    if let Some(id) = point.snapshot() {
        allocated.push(id);
    }
    point
}

fn same_text_address(a: &NativeTextPosition, b: &NativeTextPosition) -> bool {
    a.section == b.section && a.paragraph == b.paragraph && a.cell_path == b.cell_path
}

fn same_paragraph(selection: &NativeTextSelection) -> Result<(), NativeHostError> {
    if !same_text_address(&selection.anchor, &selection.focus) {
        return Err(NativeHostError::Unsupported(
            "IME deltas require one plain body or table-cell paragraph".into(),
        ));
    }
    Ok(())
}

pub(super) fn check_text_bound(text: &str) -> Result<(), NativeHostError> {
    if text.len() > MAX_IME_EDIT_BYTES || text.chars().count() > MAX_IME_EDIT_SCALARS {
        return Err(limit("IME text exceeds the bounded input limit"));
    }
    Ok(())
}

fn check_input(text: &str, preview: Option<&str>) -> Result<(), NativeHostError> {
    check_ime_input(text, preview, false)
}

fn check_ime_input(
    text: &str,
    preview: Option<&str>,
    allow_breaks: bool,
) -> Result<(), NativeHostError> {
    if text.len().saturating_add(preview.map_or(0, str::len)) > MAX_IME_EDIT_BYTES {
        return Err(limit(
            "combined IME commit and preedit exceed the input limit",
        ));
    }
    check_text_bound(text)?;
    validate_ime_characters(text, allow_breaks)?;
    if let Some(preview) = preview {
        check_text_bound(preview)?;
        validate_ime_characters(preview, false)?;
        if text.len() + preview.len() > MAX_IME_EDIT_BYTES
            || text.chars().count() + preview.chars().count() > MAX_IME_EDIT_SCALARS
        {
            return Err(limit(
                "combined IME commit and preedit exceed the input limit",
            ));
        }
    }
    Ok(())
}

fn validate_ime_characters(text: &str, allow_breaks: bool) -> Result<(), NativeHostError> {
    if text.chars().any(|c| {
        if is_break(c) {
            !allow_breaks
        } else {
            c.is_control() && c != '\t'
        }
    }) {
        return Err(NativeHostError::Unsupported(
            "unsupported control character or paragraph break in IME text".into(),
        ));
    }
    Ok(())
}

// A structural commit creates new paragraphs. Validate the actual leaf inside
// the transaction so an out-of-window selection rolls back the entire edit.
fn check_structured_window(
    core: &DocumentCore,
    selection: &NativeTextSelection,
    preview: Option<&PlannedPreedit>,
) -> Result<(), NativeHostError> {
    let length = core
        .native_text_paragraph(&selection.focus)?
        .text
        .chars()
        .count();
    let preview = preview
        .map(|p| {
            Ok::<_, NativeHostError>((
                p.range.anchor.scalar_offset,
                NativeEditor::replacement_end(&p.range, &p.text)?
                    .focus
                    .scalar_offset,
            ))
        })
        .transpose()?;
    validate_ime_window(length, selection, preview)
}

fn validate_ime_window(
    length: usize,
    selection: &NativeTextSelection,
    preview: Option<(u32, u32)>,
) -> Result<(), NativeHostError> {
    if u32::try_from(length).is_err() {
        return Err(limit("IME paragraph exceeds native scalar addresses"));
    }
    let start =
        (selection.focus.scalar_offset as usize).saturating_sub(NATIVE_IME_CONTEXT_SCALARS / 2);
    let window = start..=length.min(start.saturating_add(NATIVE_IME_CONTEXT_SCALARS));
    let contains = |point: u32| window.contains(&(point as usize));
    if !contains(selection.anchor.scalar_offset) || !contains(selection.focus.scalar_offset) {
        return Err(limit(
            "resulting IME selection exceeds the next bounded context",
        ));
    }
    if preview.is_some_and(|(start, end)| !contains(start) || !contains(end)) {
        return Err(limit("resulting preedit exceeds the next bounded context"));
    }
    Ok(())
}

fn scalar_range(text: &str, range: NativeImeUtf16Range) -> Result<Range<usize>, NativeHostError> {
    if range.start > range.end {
        return Err(invalid("IME replacement range is reversed"));
    }
    Ok(native_utf16_to_scalar(text, range.start)? as usize
        ..native_utf16_to_scalar(text, range.end)? as usize)
}

fn scalar_text(text: &str, range: Range<usize>) -> String {
    text.chars()
        .skip(range.start)
        .take(range.end - range.start)
        .collect()
}

fn replace_scalars(text: &str, range: Range<usize>, replacement: &str) -> String {
    let mut result: String = text.chars().take(range.start).collect();
    result.push_str(replacement);
    result.extend(text.chars().skip(range.end));
    result
}

fn native_position(
    expected: &NativeImeEditContext,
    local: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    let mut position = expected.context.position.clone();
    position.scalar_offset = expected
        .context
        .absolute_start_scalar
        .checked_add(u32::try_from(local).map_err(|_| limit("IME scalar position overflow"))?)
        .ok_or_else(|| limit("IME scalar position overflow"))?;
    position.inline_affinity = if local == 0 {
        expected.context.start_inline_affinity
    } else {
        0
    };
    Ok(position)
}

fn plan_replacement(
    expected: &NativeImeEditContext,
    context: &str,
    replacement: &NativeImeReplacement,
) -> Result<Replacement, NativeHostError> {
    let scalars = scalar_range(context, replacement.range)?;
    let changed = scalar_text(context, scalars.clone()) != replacement.text;
    let result = replace_scalars(context, scalars.clone(), &replacement.text);
    let end = scalars.start + replacement.text.chars().count();
    Ok(Replacement {
        range: NativeTextSelection {
            anchor: native_position(expected, scalars.start)?,
            focus: native_position(expected, scalars.end)?,
        },
        scalars,
        result,
        end,
        changed,
    })
}

fn plan_selection(
    expected: &NativeImeEditContext,
    result: &str,
    selection: Option<NativeImeUtf16Selection>,
    default: usize,
) -> Result<NativeTextSelection, NativeHostError> {
    let (anchor, focus) = if let Some(selection) = selection {
        (
            native_utf16_to_scalar(result, selection.anchor)? as usize,
            native_utf16_to_scalar(result, selection.focus)? as usize,
        )
    } else {
        (default, default)
    };
    Ok(NativeTextSelection {
        anchor: native_position(expected, anchor)?,
        focus: native_position(expected, focus)?,
    })
}

fn check_preview_selection(
    expected: &NativeImeEditContext,
    selection: &NativeTextSelection,
    preview: Range<usize>,
) -> Result<(), NativeHostError> {
    let start = native_position(expected, preview.start)?.scalar_offset;
    let end = native_position(expected, preview.end)?.scalar_offset;
    if [
        selection.anchor.scalar_offset,
        selection.focus.scalar_offset,
    ]
    .into_iter()
    .any(|value| value < start || value > end)
    {
        return Err(invalid("IME selection must remain inside its preedit"));
    }
    Ok(())
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}

fn limit(message: &str) -> NativeHostError {
    NativeHostError::LimitExceeded(message.into())
}
