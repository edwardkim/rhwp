use super::*;
use crate::document_core::inline_control::{
    InlineControlAddress, InlineControlCaret, InlineControlOwner,
};
use crate::native_host::object_deletion::existing_object_caret;

fn owner(section: u32, paragraph: u32, path: &[NativeCellPathEntry]) -> InlineControlOwner {
    InlineControlOwner::Body {
        section_index: section as usize,
        paragraph_index: paragraph as usize,
        cell_path: legacy_cell_path(path),
    }
}

fn invalid(reason: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(reason.into())
}

fn drag_offset(old: i32, delta: f64, reverse: bool, dpi: f64) -> Result<i32, NativeHostError> {
    let sign = if reverse { -1.0 } else { 1.0 };
    let value = f64::from(old) + (sign * delta * 7200.0 / dpi).round();
    if !value.is_finite() || value.abs() > f64::from(MAX_PICTURE_SIZE) {
        return Err(invalid("picture offset is outside the supported range"));
    }
    Ok(value as i32)
}

fn drag_placement(
    picture: &NativePictureObject,
    left: f64,
    top: f64,
    dpi: f64,
) -> Result<NativeObjectPlacement, NativeHostError> {
    let mut placement = picture.properties.placement;
    placement.horz_offset = drag_offset(
        placement.horz_offset,
        left - picture.bounds.x,
        matches!(placement.horz_align, HorzAlign::Right | HorzAlign::Outside),
        dpi,
    )?;
    placement.vert_offset = drag_offset(
        placement.vert_offset,
        top - picture.bounds.y,
        matches!(placement.vert_align, VertAlign::Bottom | VertAlign::Outside),
        dpi,
    )?;
    Ok(placement)
}

fn body_address(
    address: InlineControlAddress,
) -> Result<NativePictureObjectAddress, NativeHostError> {
    let InlineControlOwner::Body {
        section_index,
        paragraph_index,
        cell_path,
    } = address.owner
    else {
        return Err(invalid("unexpected destination outside the document body"));
    };
    Ok(NativePictureObjectAddress {
        section: section_index as u32,
        paragraph: paragraph_index as u32,
        control: address.control_index as u32,
        cell_path: cell_path
            .into_iter()
            .map(|(control, cell, paragraph)| NativeCellPathEntry {
                control: control as u32,
                cell: cell as u32,
                paragraph: paragraph as u32,
            })
            .collect(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Relocated {
    control_idx: u32,
    cell_path: Vec<RelocatedCell>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelocatedCell {
    control_index: u32,
    cell_index: u32,
    cell_para_index: u32,
}

impl NativeEditor {
    pub(crate) fn move_picture_object(
        &mut self,
        revision: u64,
        source: NativePictureObjectAddress,
        source_page: u32,
        page: u32,
        cursor: (f64, f64),
        top_left: (f64, f64),
    ) -> Result<(NativeEditOutcome, NativePictureObjectAddress), NativeHostError> {
        self.check_edit_ready(revision)?;
        let source_picture = self
            .session()
            .picture_object(revision, source_page, source.clone())?
            .ok_or_else(|| invalid("picture is not on its source page"))?;
        let (x, y) = cursor;
        let (left, top) = top_left;
        let sheet = self.session().page_size(page)?;
        if ![x, y, left, top].into_iter().all(f64::is_finite)
            || !(0.0..=sheet.width).contains(&x)
            || !(0.0..=sheet.height).contains(&y)
        {
            return Err(invalid("picture drop is outside the target page"));
        }
        if source_picture.properties.locked {
            return Err(NativeHostError::Unsupported(
                "picture or owner is locked".into(),
            ));
        }
        let core = self.session().document();
        let inline = source_picture.properties.treat_as_char;
        let (dest, logical) = match core.native_picture_drop_position(page, x, y) {
            Ok(hit) => hit,
            // A floating object or its caption may cover the text runs under the pointer.
            // Use the actual table cell bounds, or keep the original anchor on this page.
            Err(_) if !inline && page == source_page => {
                use crate::native_host::table_cell_selection::{
                    cell_at_point, NativeTableCellPoint,
                };
                let cell = core.with_page_tree_cached(page, |tree| {
                    Ok(cell_at_point(
                        core,
                        &tree.root,
                        NativeTableCellPoint { x, y },
                        None,
                    ))
                })?;
                (
                    cell.unwrap_or_else(|| NativeTextPosition {
                        section: source.section,
                        paragraph: source.paragraph,
                        inline_affinity: 0,
                        scalar_offset: 0,
                        cell_path: source.cell_path.clone(),
                    }),
                    0,
                )
            }
            Err(error) => return Err(error.into()),
        };
        core.native_editable_text_paragraph(&dest)?;
        let source_owner = owner(source.section, source.paragraph, &source.cell_path);
        let dest_owner = owner(dest.section, dest.paragraph, &dest.cell_path);
        if inline && source_owner == dest_owner {
            let para = core.native_text_paragraph(&dest)?;
            let pos = para.logical_control_positions()[source.control as usize];
            if logical == pos || logical == pos + 1 {
                return Ok((self.outcome(false, false), source));
            }
        }
        let relocate = source_owner != dest_owner
            && (source_page != page
                || !source.cell_path.is_empty()
                || !dest.cell_path.is_empty()
                || source.section != dest.section);
        if !inline && !relocate {
            let placement = drag_placement(&source_picture, left, top, core.dpi)?;
            let edit = self.update_picture_object(
                revision,
                source.clone(),
                None,
                None,
                Some(placement),
                None,
            )?;
            return Ok((edit, source));
        }
        // A selection inside another cell can refer to a sibling control that changes index.
        // Use a stable body caret when the old selection's owner can move.
        let selection = self.selection().clone();
        let mut moved = source.clone();
        let edit = self.edit_explicit_ranges_transaction(revision, |core| {
            if inline {
                let moved_slot = core.move_inline_control_native(
                    &InlineControlAddress {
                        owner: source_owner,
                        control_index: source.control as usize,
                    },
                    &InlineControlCaret {
                        owner: dest_owner,
                        char_offset: logical,
                    },
                )?;
                moved = body_address(moved_slot.address)?;
            } else {
                let raw = core.relocate_floating_picture_native(
                    source.section as usize,
                    source.paragraph as usize,
                    &legacy_cell_path(&source.cell_path),
                    source.control as usize,
                    dest.section as usize,
                    dest.paragraph as usize,
                    dest.scalar_offset as usize,
                    &legacy_cell_path(&dest.cell_path),
                    0,
                    0,
                )?;
                let relocated: Relocated = serde_json::from_str(&raw)
                    .map_err(|_| invalid("invalid relocated picture address"))?;
                moved = NativePictureObjectAddress {
                    section: dest.section,
                    paragraph: dest.paragraph,
                    control: relocated.control_idx,
                    cell_path: relocated
                        .cell_path
                        .into_iter()
                        .map(|e| NativeCellPathEntry {
                            control: e.control_index,
                            cell: e.cell_index,
                            paragraph: e.cell_para_index,
                        })
                        .collect(),
                };
                // A table cell uses a new reference frame. Measure its zero-offset bounds
                // before applying the drag so the destination's alignment stays intact.
                let laid_out = core
                    .with_page_tree_cached(page, |tree| {
                        Ok(find_picture(core, &tree.root, &|a, _| a == &moved))
                    })?
                    .ok_or_else(|| invalid("relocated picture has no bounds on the drop page"))?;
                let placement = drag_placement(&laid_out, left, top, core.dpi)?;
                moved.set_properties(
                    core,
                    &json!({"horzOffset":placement.horz_offset,"vertOffset":placement.vert_offset})
                        .to_string(),
                )?;
            }
            if selection.anchor.cell_path.is_empty()
                && selection.focus.cell_path.is_empty()
                && Self::validate_selection(core, &selection).is_ok()
            {
                return Ok(selection);
            }
            let mut origin = NativeTextPosition {
                section: source.section,
                paragraph: source.paragraph,
                inline_affinity: 0,
                scalar_offset: 0,
                cell_path: source.cell_path.clone(),
            };
            if core.native_text_paragraph(&origin).is_err() {
                origin.cell_path.clear();
            }
            existing_object_caret(core, origin)?.ok_or_else(|| {
                NativeHostError::Unsupported(
                    "no scalar caret remains after moving the picture".into(),
                )
            })
        })?;
        // A Vec collected from the core's usize tuples may reuse a larger allocation.
        moved.cell_path.shrink_to_fit();
        Ok((edit, moved))
    }
}
