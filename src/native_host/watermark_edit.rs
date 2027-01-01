//! Native editing and positioning of the current section's text watermark.

use serde::Serialize;

use crate::document_core::native_interaction::{NativeInteractionBounds, NativeTextPosition};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeWatermark {
    section: u32,
    text: String,
    start_position: Option<NativeTextPosition>,
    bounds: NativeInteractionBounds,
}

impl NativeWatermark {
    pub(super) fn retained_bytes(&self) -> usize {
        // page_setup only returns top-level positions with an empty cell path.
        self.text.capacity()
    }
}

impl NativeDocumentSession {
    pub fn watermark(&self, revision: u64, page: u32) -> Result<NativeWatermark, NativeHostError> {
        let setup = self.page_setup(revision, Some(page), None)?;
        let layout = &self.core.find_page(page)?.0.layout;
        let width = layout.page_width * 0.6;
        let height = (layout.page_height * 0.2).min(48.0);
        Ok(NativeWatermark {
            section: setup.section,
            text: self.core.text_watermark(setup.section as usize)?,
            start_position: setup.start_position,
            bounds: NativeInteractionBounds {
                x: (layout.page_width - width) / 2.0,
                y: (layout.page_height - height) / 2.0,
                width,
                height,
            },
        })
    }
}

impl NativeEditor {
    pub(super) fn set_watermark(
        &mut self,
        revision: u64,
        section: u32,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        let section = section as usize;
        if self
            .session()
            .document()
            .text_watermark_matches(section, text)?
        {
            return Ok(self.outcome(false, false));
        }
        let selection = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.set_text_watermark(section, text)?;
            Ok(selection)
        })
    }
}
