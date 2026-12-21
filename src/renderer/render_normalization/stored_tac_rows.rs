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

/// Hancom 2020 refreshes the font-height spacing of an old stored captioned
/// TAC host. Its object and caption retain their stored frame while the next
/// text row advances according to the paragraph-end font height.
fn caption_host_spacing(
    paragraph: &Paragraph,
    info: &crate::model::document::DocInfo,
) -> Option<i32> {
    use crate::model::style::LineSpacingType;
    let [line] = paragraph.line_segs.as_slice() else {
        return None;
    };
    let [Control::Table(table)] = paragraph.controls.as_slice() else {
        return None;
    };
    let style = info.para_shapes.get(paragraph.para_shape_id as usize)?;
    let char_shape = info
        .char_shapes
        .get(paragraph.char_shapes.last()?.char_shape_id as usize)?;
    if paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || paragraph.text != " "
        || paragraph.char_count != 10
        || !table.common.treat_as_char
        || table.caption.is_none()
        || style.attr1 & (1 << 22) == 0
        || style.line_spacing_type != LineSpacingType::Percent
        || style.line_spacing <= 100
        || style.spacing_before != 0
        || style.spacing_after != 0
        || char_shape.relative_sizes != [100; 7]
        || char_shape.base_size <= 0
        || line.line_height <= char_shape.base_size
        || line.line_height != line.text_height
    {
        return None;
    }
    let nominal = i64::from(char_shape.base_size) * i64::from(style.line_spacing - 100);
    let old = (nominal + 50) / 100;
    if (i64::from(line.line_spacing) - old).abs() > 2 {
        return None;
    }
    // The Hancom 2020 re-save gives 468 HU and 936 HU for independently
    // measured 13pt hosts at 130% and 160%; the old nominal gaps are 392/780.
    let new_spacing = i32::try_from((nominal * 6 + 250) / 500).ok()?;
    (new_spacing > line.line_spacing).then_some(new_spacing)
}

pub(crate) fn normalize_caption_spacing_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    info: &crate::model::document::DocInfo,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    if !paragraphs
        .iter()
        .any(|paragraph| caption_host_spacing(paragraph, info).is_some())
    {
        return Ok(None);
    }
    let mut projected = storage.vec(paragraphs.len())?;
    let mut shift = 0i32;
    let mut previous = None;
    for paragraph in paragraphs {
        let mut copy = storage.clone_paragraph(paragraph)?;
        if paragraph.line_segs.is_empty()
            || paragraph.column_type != crate::model::paragraph::ColumnBreakType::None
        {
            shift = 0;
            previous = None;
        }
        for line in &mut copy.line_segs {
            let raw = line.vertical_pos;
            if previous.is_some_and(|prev| raw < prev)
                || line.tag & (LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN)
                    != 0
            {
                shift = 0;
            }
            previous = Some(raw);
            if shift != 0 {
                line.vertical_pos = raw.saturating_add(shift);
                copy.source_line_seg_vertical_pos = None;
            }
        }
        if let Some(spacing) = caption_host_spacing(paragraph, info) {
            shift = shift.saturating_add(spacing - copy.line_segs[0].line_spacing);
            copy.line_segs[0].line_spacing = spacing;
            copy.source_line_seg_vertical_pos = None;
        }
        storage.push(&mut projected, copy)?;
    }
    Ok(Some(projected))
}
