//! Form controls operated through the keyboard or an accessibility bridge.
use serde::{Deserialize, Serialize};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::NativeHostError;
use crate::document_core::native_interaction::{NativeCellPathEntry, NativeTextPosition};
use crate::document_core::queries::form_action::FormAddress;
pub use crate::document_core::queries::form_control::{
    FormControlChange as NativeFormControlChange, FormControlState as NativeFormControlState,
};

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
