//! Hancom's paper-relative inline table width is a column grid projection.

use crate::model::{
    control::Control,
    page::{PageAreas, PageDef},
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    shape::SizeCriterion,
    style::LineSpacingType,
    table::Table,
};
use crate::renderer::{px_to_hwpunit, style_resolver::ResolvedStyleSet};
use crate::storage::Storage;

// A complete single-row grid provides an unambiguous first column and a
// physical width for every succeeding column. Keep those succeeding widths.
fn expansion(table: &Table, paper_width: u32) -> Option<u32> {
    if !table.common.treat_as_char
        || table.common.width_criterion != SizeCriterion::Paper
        || table.common.height_criterion != SizeCriterion::Paper
        || table.row_count != 1
        || table.common.height > i32::MAX as u32
        || table.col_count == 0
        || table.cells.len() != usize::from(table.col_count)
        || table.cell_spacing != 0
        || table.cells.iter().enumerate().any(|(index, cell)| {
            cell.row != 0
                || usize::from(cell.col) != index
                || cell.col_span != 1
                || cell.row_span != 1
                || cell.width == 0
        })
    {
        return None;
    }
    let width = table
        .cells
        .iter()
        .try_fold(0u32, |sum, cell| sum.checked_add(cell.width))?;
    paper_width.checked_sub(width).filter(|&delta| delta > 0)
}

pub(crate) fn normalize_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    page: &PageDef,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    let (paper_width, _) = page.layout_paper_size();
    if !paragraphs.iter().any(|p| {
        p.controls.iter().any(|control| {
            matches!(control, Control::Table(table) if expansion(table, paper_width).is_some())
        })
    }) {
        return Ok(None);
    }
    let mut projected =
        storage.try_collect(paragraphs.iter().map(|p| storage.clone_paragraph(p)))?;
    let body = PageAreas::from_page_def(page).body_area;
    let mut previous_end = None;
    for paragraph in &mut projected {
        let pure_host = paragraph.text.trim().is_empty()
            && paragraph
                .controls
                .iter()
                .filter(|c| !matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
                .count()
                == 1;
        let mut host_height = None;
        for control in &mut paragraph.controls {
            let Control::Table(table) = control else {
                continue;
            };
            let Some(delta) = expansion(table, paper_width) else {
                continue;
            };
            if pure_host {
                host_height = Some(
                    (table.common.height as i32)
                        .saturating_add(i32::from(table.outer_margin_top))
                        .saturating_add(i32::from(table.outer_margin_bottom)),
                );
            }
            table.common.width = paper_width;
            let first = &mut table.cells[0];
            first.width += delta;
            for child in &mut first.paragraphs {
                for line in &mut child.line_segs {
                    line.segment_width = line.segment_width.saturating_add(delta as i32);
                }
            }
        }
        let Some(height) = host_height.filter(|&h| h > 0) else {
            previous_end = None;
            continue;
        };
        let Some(style) = styles.para_styles.get(paragraph.para_shape_id as usize) else {
            previous_end = None;
            continue;
        };
        let Some(spacing) = (style.line_spacing_type == LineSpacingType::Percent).then(|| {
            ((f64::from(height) * (style.line_spacing - 100.) / 400.).round() * 4.) as i32
        }) else {
            previous_end = None;
            continue;
        };
        let before = px_to_hwpunit(style.spacing_before, dpi);
        let after = px_to_hwpunit(style.spacing_after, dpi);
        let mut y = if paragraph.column_type == ColumnBreakType::None {
            previous_end.map_or_else(
                || {
                    paragraph
                        .line_segs
                        .first()
                        .map_or(0, |line| line.vertical_pos)
                },
                |end: i32| end.saturating_add(before),
            )
        } else {
            0
        };
        if y.saturating_add(height) > body.height() && height <= body.height() {
            paragraph.column_type = ColumnBreakType::Page;
            y = before.max(0);
        }
        let line = LineSeg {
            text_start: 0,
            vertical_pos: y,
            line_height: height,
            text_height: height,
            baseline_distance: (i64::from(height) * 85 / 100) as i32,
            line_spacing: spacing,
            column_start: 0,
            segment_width: body.width(),
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
        };
        paragraph.replace_line_segs_with_space_metrics(storage.collect([line])?, Vec::new());
        paragraph.source_line_seg_vertical_pos = None;
        previous_end = Some(
            y.saturating_add(height)
                .saturating_add(spacing)
                .saturating_add(after),
        );
    }
    Ok(Some(projected))
}
