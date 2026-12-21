//! Recover missing rows for a saved, control-only paragraph of full-width TAC tables.
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::storage::Storage;

fn missing_rows(paragraph: &Paragraph) -> Option<impl Iterator<Item = LineSeg> + '_> {
    let [first] = paragraph.line_segs.as_slice() else {
        return None;
    };
    if paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || !paragraph.text.is_empty()
        || !paragraph.char_offsets.is_empty()
        || !paragraph.title_marks.is_empty()
        || !paragraph.field_ranges.is_empty()
        || !paragraph.orphan_field_ends.is_empty()
        || paragraph.char_count
            != u32::try_from(paragraph.controls.len())
                .ok()?
                .checked_mul(8)?
                .checked_add(1)?
        || first.text_start != 0
        || first.line_height <= 0
        || first.text_height != first.line_height
        || first.line_spacing < 0
        || first.segment_width <= 0
        || first.column_start != 0
    {
        return None;
    }
    let mut first_table = None;
    let mut previous_width = None;
    for (index, control) in paragraph.controls.iter().enumerate() {
        match control {
            Control::SectionDef(_) | Control::ColumnDef(_) if first_table.is_none() => {}
            Control::Table(table) if table.common.treat_as_char && table.caption.is_none() => {
                let width = i64::from(table.common.width)
                    + i64::from(table.outer_margin_left)
                    + i64::from(table.outer_margin_right);
                let height = i64::from(table.common.height)
                    + i64::from(table.outer_margin_top)
                    + i64::from(table.outer_margin_bottom);
                if width <= 0
                    || width > i64::from(first.segment_width)
                    || height != i64::from(first.line_height)
                    || previous_width
                        .is_some_and(|previous| previous + width <= i64::from(first.segment_width))
                {
                    return None;
                }
                first_table.get_or_insert(index);
                previous_width = Some(width);
            }
            _ => return None,
        }
    }
    let start = first_table? + 1;
    if start == paragraph.controls.len() {
        return None;
    }
    let advance = first.line_height.checked_add(first.line_spacing)?;
    first
        .vertical_pos
        .checked_add(advance.checked_mul(i32::try_from(paragraph.controls.len() - start).ok()?)?)?;
    Some((start..paragraph.controls.len()).map(move |index| {
        let mut line = first.clone();
        // This is a complete eight-unit control stream. The original HWPX
        // row axis can be ambiguous until there is a second row.
        line.text_start = index as u32 * 8;
        line.vertical_pos += advance * (index - start + 1) as i32;
        line.tag &= !(LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN);
        line
    }))
}

/// The first row proves the outer height and gap for each identically tall
/// table. Each adjacent pair exceeds the stored width. Supply just the absent
/// row partitions to layout; the original document remains the save source.
pub(crate) fn normalize_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    if !paragraphs
        .iter()
        .any(|paragraph| missing_rows(paragraph).is_some())
    {
        return Ok(None);
    }
    let mut projected = storage.vec(paragraphs.len())?;
    for paragraph in paragraphs {
        let mut copy = storage.clone_paragraph(paragraph)?;
        if let Some(rows) = missing_rows(paragraph) {
            for row in rows {
                storage.push(&mut copy.line_segs, row)?;
            }
            copy.hwpx_axis_shift = 0;
            copy.source_line_seg_vertical_pos = None;
        }
        storage.push(&mut projected, copy)?;
    }
    Ok(Some(projected))
}
