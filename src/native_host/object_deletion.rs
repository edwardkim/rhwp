//! Restore a scalar caret after removing a whole display object.

use crate::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use crate::model::{control::Control, paragraph::Paragraph};
use crate::DocumentCore;

use super::NativeHostError;

pub(super) fn object_start(
    owner: &Paragraph,
    mut position: NativeTextPosition,
    control: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    let offset = owner.control_text_positions()[control].min(owner.text.chars().count());
    position.scalar_offset = u32::try_from(offset).map_err(|_| {
        NativeHostError::LimitExceeded("object caret offset is out of range".into())
    })?;
    Ok(position)
}

pub(super) fn selection_after_delete(
    core: &mut DocumentCore,
    mut position: NativeTextPosition,
) -> Result<NativeTextSelection, NativeHostError> {
    if core.check_native_interaction_support(&position).is_ok() {
        return Ok(collapsed(position));
    }

    position.scalar_offset = 0;
    let paragraphs = core.native_text_container(&position)?;
    if let Some(index) = nearest_text_paragraph(paragraphs, position.paragraph as usize) {
        position.paragraph = index;
        return Ok(collapsed(position));
    }

    for (index, section) in core.document().sections.iter().enumerate() {
        if let (Ok(section_index), Some(paragraph)) = (
            u32::try_from(index),
            nearest_text_paragraph(&section.paragraphs, 0),
        ) {
            position.section = section_index;
            position.paragraph = paragraph;
            return Ok(collapsed(position));
        }
    }

    // A document containing only unsupported inline positions still needs one
    // valid caret after deletion. Add a paragraph next to the former object.
    position.paragraph = position.paragraph.checked_add(1).ok_or_else(|| {
        NativeHostError::LimitExceeded("paragraph address range exhausted".into())
    })?;
    core.insert_paragraph_native(position.section as usize, position.paragraph as usize)?;
    Ok(collapsed(position))
}

fn nearest_text_paragraph(paragraphs: &[Paragraph], origin: usize) -> Option<u32> {
    paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| !paragraph.controls.iter().any(Control::is_logical_inline))
        .min_by_key(|(index, _)| (index.abs_diff(origin), *index < origin))
        .and_then(|(index, _)| u32::try_from(index).ok())
}

fn collapsed(position: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}
