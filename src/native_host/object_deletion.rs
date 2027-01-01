//! Restore a scalar caret after removing a whole display object.

use crate::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use crate::model::{
    control::Control,
    image::Picture,
    paragraph::Paragraph,
    shape::{Caption, ShapeObject},
    table::Table,
};
use crate::DocumentCore;

use super::NativeHostError;

/// Deleting an owner also removes every object, including those in captions and text boxes.
pub(super) fn can_delete_table(table: &Table) -> bool {
    !table.common.locked
        && caption_deletable(table.caption.as_ref())
        && table
            .cells
            .iter()
            .all(|cell| !cell.cell_protect() && paragraphs_deletable(&cell.paragraphs))
}

pub(super) fn can_delete_picture(picture: &Picture) -> bool {
    !picture.common.locked && !picture.lock && caption_deletable(picture.caption.as_ref())
}

fn caption_deletable(caption: Option<&Caption>) -> bool {
    caption.is_none_or(|caption| paragraphs_deletable(&caption.paragraphs))
}

fn shape_deletable(shape: &ShapeObject) -> bool {
    if shape.common().locked {
        return false;
    }
    let caption = match shape {
        ShapeObject::Picture(picture) => return can_delete_picture(picture),
        ShapeObject::Group(group) => {
            return group.children.iter().all(shape_deletable)
                && caption_deletable(group.caption.as_ref())
        }
        ShapeObject::Ole(ole) => ole.caption.as_ref(),
        ShapeObject::Chart(chart) => chart.caption.as_ref(),
        _ => None,
    };
    caption_deletable(caption)
        && shape.drawing().is_none_or(|drawing| {
            drawing
                .text_box
                .as_ref()
                .is_none_or(|text_box| paragraphs_deletable(&text_box.paragraphs))
                && caption_deletable(drawing.caption.as_ref())
        })
}

fn paragraphs_deletable(paragraphs: &[Paragraph]) -> bool {
    paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .all(can_delete_control)
}

pub(super) fn can_delete_control(control: &Control) -> bool {
    match control {
        Control::Table(table) => can_delete_table(table),
        Control::Picture(picture) => can_delete_picture(picture),
        Control::Shape(shape) => shape_deletable(shape),
        Control::Equation(equation) => {
            !equation.common.locked && caption_deletable(equation.caption.as_ref())
        }
        Control::Form(form) => !form.common.locked,
        Control::Header(header) => paragraphs_deletable(&header.paragraphs),
        Control::Footer(footer) => paragraphs_deletable(&footer.paragraphs),
        Control::Footnote(note) => paragraphs_deletable(&note.paragraphs),
        Control::Endnote(note) => paragraphs_deletable(&note.paragraphs),
        Control::HiddenComment(comment) => paragraphs_deletable(&comment.paragraphs),
        Control::Field(field) => paragraphs_deletable(&field.memo_paragraphs),
        Control::SectionDef(section) => section
            .master_pages
            .iter()
            .all(|page| paragraphs_deletable(&page.paragraphs)),
        _ => true,
    }
}

/// Whether deleting text around this inline object may remove it as well.
pub(super) fn can_delete_inline(control: &Control) -> bool {
    match control {
        Control::Table(table) => can_delete_table(table),
        Control::Picture(picture) => can_delete_picture(picture),
        Control::Shape(shape) => match shape.as_ref() {
            ShapeObject::Picture(picture) => can_delete_picture(picture),
            shape => !shape.common().locked,
        },
        Control::Equation(equation) => !equation.common.locked,
        _ => true,
    }
}

pub(super) fn object_start(
    owner: &Paragraph,
    mut position: NativeTextPosition,
    control: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    let offset = owner.control_text_positions()[control].min(owner.text.chars().count());
    position.scalar_offset = u32::try_from(offset).map_err(|_| {
        NativeHostError::LimitExceeded("object caret offset is out of range".into())
    })?;
    position.inline_affinity = owner.logical_control_positions()[control].saturating_sub(
        crate::document_core::helpers::text_to_logical_offset(owner, offset),
    ) as u32;
    Ok(position)
}

pub(super) fn selection_after_delete(
    core: &mut DocumentCore,
    mut position: NativeTextPosition,
) -> Result<NativeTextSelection, NativeHostError> {
    if let Some(selection) = existing_object_caret(core, position.clone())? {
        return Ok(selection);
    }
    position.cell_path.clear();
    position.scalar_offset = 0;
    // A document containing only unsupported inline positions still needs one
    // valid caret after deletion. Add a paragraph next to the former object.
    position.paragraph = position.paragraph.checked_add(1).ok_or_else(|| {
        NativeHostError::LimitExceeded("paragraph address range exhausted".into())
    })?;
    core.insert_paragraph_native(position.section as usize, position.paragraph as usize)?;
    Ok(collapsed(position))
}

/// Find a usable scalar caret without changing the document while moving an object.
pub(super) fn existing_object_caret(
    core: &DocumentCore,
    mut position: NativeTextPosition,
) -> Result<Option<NativeTextSelection>, NativeHostError> {
    if core.check_native_interaction_support(&position).is_ok() {
        return Ok(Some(collapsed(position)));
    }

    // Scalar positions exclude paragraphs that still contain an inline object.
    // Prefer a neighboring paragraph in the same cell before leaving the cell.
    position.scalar_offset = 0;
    position.inline_affinity = 0;
    loop {
        let origin = position.leaf_paragraph() as usize;
        let paragraphs = core.native_text_container(&position)?;
        if let Some(index) = nearest_text_paragraph(paragraphs, origin) {
            position.set_leaf_paragraph(index);
            return Ok(Some(collapsed(position)));
        }
        if position.cell_path.pop().is_none() {
            break;
        }
    }

    for (index, section) in core.document().sections.iter().enumerate() {
        if let (Ok(section_index), Some(paragraph)) = (
            u32::try_from(index),
            nearest_text_paragraph(&section.paragraphs, 0),
        ) {
            position.section = section_index;
            position.paragraph = paragraph;
            return Ok(Some(collapsed(position)));
        }
    }

    Ok(None)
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
