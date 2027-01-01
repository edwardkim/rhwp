//! Form controls operated through the keyboard or an accessibility bridge.
use serde::{Deserialize, Serialize};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};
use crate::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::queries::form_action::FormAddress;
pub use crate::document_core::queries::form_control::{
    FormControlChange as NativeFormControlChange, FormControlState as NativeFormControlState,
};
use crate::model::{control::Control, paragraph::Paragraph};

/// Paragraphs tried before giving up on a place to start editing.
const MAX_START_PARAGRAPHS: usize = 10_000;

/// The paragraph that owns the control and its index there. `scalarOffset` is
/// accepted as delivered in the region anchor and otherwise ignored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeFormControlAddress {
    pub position: NativeTextPosition,
    pub control: u32,
}

impl NativeFormControlAddress {
    pub(super) fn retained_bytes(&self) -> usize {
        self.position.cell_path.capacity() * std::mem::size_of::<NativeCellPathEntry>()
    }
}

impl From<&NativeFormControlAddress> for FormAddress {
    fn from(value: &NativeFormControlAddress) -> Self {
        Self {
            section: value.position.section as usize,
            para: value.position.paragraph as usize,
            control: value.control as usize,
            cell_path: value
                .position
                .cell_path
                .iter()
                .map(|step| {
                    (
                        step.control as usize,
                        step.cell as usize,
                        step.paragraph as usize,
                    )
                })
                .collect(),
        }
    }
}

/// Where editing can start when a form control is changed before any caret was
/// placed. A caret is not supported next to an inline control, so the paragraph
/// of the control itself usually cannot hold it: take the first paragraph of the
/// document that can.
pub fn form_edit_selection(
    session: &NativeDocumentSession,
    form: &NativeFormControlAddress,
) -> Result<NativeTextSelection, NativeHostError> {
    let core = session.document();
    let caret = |position: &NativeTextPosition| {
        let selection = NativeTextSelection {
            anchor: position.clone(),
            focus: position.clone(),
        };
        NativeEditor::validate_selection(core, &selection)
            .is_ok()
            .then_some(selection)
    };
    if let Some(selection) = caret(&form.position) {
        return Ok(selection);
    }
    let mut remaining = MAX_START_PARAGRAPHS;
    for (section, content) in core.document().sections.iter().enumerate() {
        for (paragraph, own) in content.paragraphs.iter().enumerate() {
            let mut position = NativeTextPosition {
                section: section as u32,
                paragraph: paragraph as u32,
                inline_affinity: 0,
                scalar_offset: 0,
                cell_path: Vec::new(),
            };
            if let Some(selection) = first_caret(own, &mut position, &mut remaining, &caret) {
                return Ok(selection);
            }
            if remaining == 0 {
                break;
            }
        }
    }
    Err(NativeHostError::Unsupported(
        "no paragraph can hold the caret needed to edit a form control".into(),
    ))
}

fn first_caret(
    paragraph: &Paragraph,
    position: &mut NativeTextPosition,
    remaining: &mut usize,
    caret: &impl Fn(&NativeTextPosition) -> Option<NativeTextSelection>,
) -> Option<NativeTextSelection> {
    *remaining = remaining.checked_sub(1)?;
    if let Some(selection) = caret(position) {
        return Some(selection);
    }
    if position.cell_path.len() >= NATIVE_CELL_PATH_MAX_DEPTH {
        return None;
    }
    for (control, own) in paragraph.controls.iter().enumerate() {
        let Control::Table(table) = own else { continue };
        for (cell, own) in table.cells.iter().enumerate() {
            for (index, own) in own.paragraphs.iter().enumerate() {
                position.cell_path.push(NativeCellPathEntry {
                    control: control as u32,
                    cell: cell as u32,
                    paragraph: index as u32,
                });
                let found = first_caret(own, position, remaining, caret);
                position.cell_path.pop();
                if found.is_some() {
                    return found;
                }
            }
        }
    }
    None
}

impl NativeEditor {
    /// One undoable edit; the text selection stays where it is.
    pub(super) fn set_form_control(
        &mut self,
        revision: u64,
        form: &NativeFormControlAddress,
        change: &NativeFormControlChange,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let deltas = self
            .session()
            .document()
            .plan_form_control_native(&form.into(), change)
            .map_err(|error| NativeHostError::InvalidArgument(error.to_string()))?;
        if deltas.is_empty() {
            return Ok(self.outcome(false, false));
        }
        let selection = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.apply_form_control_values_native(
                deltas.iter().map(|delta| (&delta.address, &delta.after)),
            )?;
            Ok(selection)
        })
    }
}
