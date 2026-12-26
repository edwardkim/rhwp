//! Read-only cell-block selection against a document revision and its page layout.

use serde::{Deserialize, Serialize};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeInteractionBounds, NativeTextPosition,
    NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::model::table::{Cell, Table};
use crate::renderer::layout::{CellContext, CellPathEntry};
use crate::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TableNode};
use crate::DocumentCore;

use super::accessibility::clip_box;
use super::table_object::can_edit_table;
use super::{NativeDocumentSession, NativeHostError};

pub(crate) const CELL_SELECTION_RESERVATION: usize = 1024 * 1024;
// Only the two resolved cell paths survive in a summary response.
pub(crate) const CELL_SUMMARY_RESERVATION: usize =
    2 * NATIVE_CELL_PATH_MAX_DEPTH * std::mem::size_of::<NativeCellPathEntry>();
const MAX_PAGE_CELL_RECTS: usize = 16_384;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeTableCellPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeTableCellMove {
    Up,
    Down,
    Left,
    Right,
}

/// Zero-based, inclusive logical grid coordinates. Merged cells expand this range.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeCellGridRange {
    pub start_row: u16,
    pub start_column: u16,
    pub end_row: u16,
    pub end_column: u16,
}

impl From<CellRange> for NativeCellGridRange {
    fn from(range: CellRange) -> Self {
        Self {
            start_row: range.top,
            start_column: range.left,
            end_row: range.bottom - 1,
            end_column: range.right - 1,
        }
    }
}

#[derive(Debug)]
pub struct NativeTableCellQuery {
    pub grid_range: Option<NativeCellGridRange>,
    pub summary_only: bool,
    pub page: u32,
    pub font_generation: u64,
    pub anchor: Option<NativeTextPosition>,
    pub focus: Option<NativeTextPosition>,
    pub point: Option<NativeTableCellPoint>,
    pub outer_border_tolerance: Option<f64>,
    pub movement: Option<NativeTableCellMove>,
    pub extend: bool,
    pub all: bool,
    /// Optional physical cell set, in the table addressed by anchor/focus.
    /// Empty preserves the rectangular legacy request.
    pub cells: Vec<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeTableCellSelection {
    pub anchor: NativeTextPosition,
    pub focus: NativeTextPosition,
    pub bounds: Vec<NativeInteractionBounds>,
    pub row_count: u16,
    pub column_count: u16,
    pub selected_cell_count: usize,
    pub grid_editable: bool,
    pub grid_range: NativeCellGridRange,
    pub focus_merged: bool,
    pub cell_indices: Vec<u32>,
    pub rectangular: bool,
}

impl NativeDocumentSession {
    pub fn table_cell_selection(
        &self,
        revision: u64,
        query: NativeTableCellQuery,
    ) -> Result<Option<NativeTableCellSelection>, NativeHostError> {
        self.check_revision(revision)?;
        if self.font_generation() != query.font_generation {
            return Err(invalid("stale font generation"));
        }
        let core = self.document();
        if query.page >= core.page_count() {
            return Err(invalid("cell selection page is outside the document"));
        }
        if query
            .point
            .is_some_and(|point| !point.x.is_finite() || !point.y.is_finite())
            || (query.point.is_some() && (query.focus.is_some() || query.movement.is_some()))
            || (query.all && query.movement.is_some())
            || (!query.cells.is_empty()
                && (query.point.is_some() || query.movement.is_some() || query.all || query.extend))
        {
            return Err(invalid("invalid table cell selection operation"));
        }
        if query.summary_only
            && (query.anchor.is_none() || query.grid_range.is_none() || query.focus.is_some())
        {
            return Err(invalid("summaryOnly requires an anchor and gridRange"));
        }
        if query.grid_range.is_some()
            && (query.point.is_some()
                || query.movement.is_some()
                || query.all
                || query.extend
                || !query.cells.is_empty()
                || query.outer_border_tolerance.is_some())
        {
            return Err(invalid(
                "gridRange cannot be combined with another selection operation",
            ));
        }
        if let Some(tolerance) = query.outer_border_tolerance {
            if !(0.0..=32.0).contains(&tolerance)
                || query.anchor.is_some()
                || query.focus.is_some()
                || query.movement.is_some()
                || query.extend
                || query.all
                || !query.cells.is_empty()
            {
                return Err(invalid("invalid table border hit test"));
            }
            let point = query
                .point
                .ok_or_else(|| invalid("table border hit test requires a page point"))?;
            return Ok(core.with_page_tree_cached(query.page, |tree| {
                Ok(table_border_at_point(
                    core,
                    &tree.root,
                    tree.root.bbox,
                    point,
                    tolerance,
                ))
            })?);
        }

        let anchor = query.anchor;
        let mut focus = query.focus;
        for position in [&anchor, &focus].into_iter().flatten() {
            core.validate_native_text_position(position)?;
            if position.cell_path.is_empty() {
                return Err(invalid("cell selection requires a table cell"));
            }
        }
        if let Some(point) = query.point {
            let hit = core.with_page_tree_cached(query.page, |tree| {
                Ok(cell_at_point(core, &tree.root, point, anchor.as_ref()))
            })?;
            if hit.is_none() {
                return Ok(None);
            }
            focus = hit;
        }

        let mut anchor = anchor
            .or_else(|| focus.clone())
            .ok_or_else(|| invalid("cell selection requires a cell address or page point"))?;
        let mut focus = focus.unwrap_or_else(|| anchor.clone());
        if !same_table(&anchor, &focus) {
            return Err(invalid(
                "cell selection endpoints belong to different tables",
            ));
        }
        let table = resolve_table(core, &anchor)?;
        if table.row_count == 0 || table.col_count == 0 {
            return Err(invalid("empty table grid"));
        }
        if let Some(range) = query.grid_range {
            if range.start_row > range.end_row
                || range.start_column > range.end_column
                || range.end_row >= table.row_count
                || range.end_column >= table.col_count
            {
                return Err(invalid("cell range is outside the table grid"));
            }
            let endpoint = |row, col| {
                table
                    .cell_index_at(row, col)
                    .and_then(|idx| position_in_cell(core, &anchor, table, idx))
                    .ok_or_else(|| invalid("cell range has no text address"))
            };
            let a = endpoint(range.start_row, range.start_column)?;
            focus = endpoint(range.end_row, range.end_column)?;
            anchor = a;
        } else if query.all {
            if let Some(first) = table.cell_index_at(0, 0) {
                if let Some(position) = position_in_cell(core, &anchor, table, first) {
                    anchor = position;
                }
            }
            if let Some(last) = table.cell_index_at(table.row_count - 1, table.col_count - 1) {
                if let Some(position) = position_in_cell(core, &focus, table, last) {
                    focus = position;
                }
            }
        } else if let Some(direction) = query.movement {
            let cell = table
                .cells
                .get(cell_index(&focus)?)
                .ok_or_else(|| invalid("invalid focus cell"))?;
            if let Some(next) = adjacent_cell(table, cell, direction) {
                if let Some(position) = position_in_cell(core, &focus, table, next) {
                    focus = position;
                }
            }
            if !query.extend {
                anchor = focus.clone();
            }
        }
        let selected = SelectedCells::new(
            table,
            cell_index(&anchor)?,
            cell_index(&focus)?,
            query.all,
            &query.cells,
        )?;
        if let Some(indices) = &selected.explicit {
            for (endpoint, fallback) in [
                (&mut anchor, indices[0]),
                (&mut focus, indices[indices.len() - 1]),
            ] {
                if indices.binary_search(&cell_index(endpoint)?).is_err() {
                    *endpoint = position_in_cell(core, endpoint, table, fallback)
                        .ok_or_else(|| invalid("selected cell has no text address"))?;
                }
            }
        }
        let bounds = if query.summary_only {
            Vec::new()
        } else {
            core.with_page_tree_cached(query.page, |tree| {
                let mut bounds = Vec::new();
                walk_table_cells(&tree.root, tree.root.bbox, &mut |owner, index, clip, _| {
                    if owner.matches(&anchor) && selected.contains(table, index) {
                        bounds.push(NativeInteractionBounds {
                            x: clip.x,
                            y: clip.y,
                            width: clip.width,
                            height: clip.height,
                        });
                    }
                    bounds.len() < MAX_PAGE_CELL_RECTS
                });
                Ok(bounds)
            })?
        };
        let selected_cell_count = selected.count(table);
        let focus_merged = is_merged(&table.cells[cell_index(&focus)?]);
        let grid_editable = selected.rectangular
            && can_edit_table(table)
            && core.native_editable_text_paragraph(&focus).is_ok();
        Ok(Some(NativeTableCellSelection {
            anchor,
            focus,
            bounds,
            row_count: table.row_count,
            column_count: table.col_count,
            selected_cell_count,
            grid_editable,
            focus_merged,
            cell_indices: if !query.summary_only && selected_cell_count <= MAX_PAGE_CELL_RECTS {
                selected
                    .cells(table)
                    .map(|(index, _)| index as u32)
                    .collect()
            } else {
                Vec::new()
            },
            rectangular: selected.rectangular,
            grid_range: selected.range.into(),
        }))
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}

pub(super) fn resolve_table<'a>(
    core: &'a DocumentCore,
    position: &NativeTextPosition,
) -> Result<&'a Table, NativeHostError> {
    Ok(core.resolve_table_by_path(
        position.section as usize,
        position.paragraph as usize,
        &legacy_cell_path(&position.cell_path),
    )?)
}

pub(super) fn cell_index(position: &NativeTextPosition) -> Result<usize, NativeHostError> {
    position
        .cell_path
        .last()
        .map(|cell| cell.cell as usize)
        .ok_or_else(|| invalid("cell selection requires a table cell"))
}

pub(super) fn same_table(a: &NativeTextPosition, b: &NativeTextPosition) -> bool {
    match (a.cell_path.split_last(), b.cell_path.split_last()) {
        (Some((a_leaf, a_parents)), Some((b_leaf, b_parents))) => {
            a.section == b.section
                && a.paragraph == b.paragraph
                && a_parents == b_parents
                && a_leaf.control == b_leaf.control
        }
        _ => false,
    }
}

pub(super) fn position_in_cell(
    core: &DocumentCore,
    template: &NativeTextPosition,
    table: &Table,
    index: usize,
) -> Option<NativeTextPosition> {
    let cell = table.cells.get(index)?;
    let mut position = template.clone();
    position.scalar_offset = 0;
    position.inline_affinity = 0;
    let mut first = None;
    for paragraph in 0..cell.paragraphs.len() {
        let leaf = position.cell_path.last_mut()?;
        leaf.cell = index.try_into().ok()?;
        leaf.paragraph = paragraph.try_into().ok()?;
        if core.check_native_interaction_support(&position).is_ok() {
            return Some(position);
        }
        if first.is_none() && core.validate_native_text_position(&position).is_ok() {
            first = Some(position.clone());
        }
    }
    first
}

fn adjacent_cell(table: &Table, cell: &Cell, direction: NativeTableCellMove) -> Option<usize> {
    let (row, column) = match direction {
        NativeTableCellMove::Up => (cell.row.checked_sub(1)?, cell.col),
        NativeTableCellMove::Down => (cell.row.checked_add(cell.row_span)?, cell.col),
        NativeTableCellMove::Left => (cell.row, cell.col.checked_sub(1)?),
        NativeTableCellMove::Right => (cell.row, cell.col.checked_add(cell.col_span)?),
    };
    if row >= table.row_count || column >= table.col_count {
        return None;
    }
    table.cell_index_at(row, column)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CellRange {
    pub(super) top: u16,
    pub(super) left: u16,
    pub(super) bottom: u16,
    pub(super) right: u16,
}

/// Physical cell membership shared by page highlights, property reads and edits.
/// Rectangular selections need only their bounds, including for very large tables.
pub(super) struct SelectedCells {
    pub(super) range: CellRange,
    explicit: Option<Vec<usize>>,
    pub(super) rectangular: bool,
}

impl SelectedCells {
    pub(super) fn new(
        table: &Table,
        anchor: usize,
        focus: usize,
        all: bool,
        cells: &[u32],
    ) -> Result<Self, NativeHostError> {
        if cells.is_empty() {
            return Ok(Self {
                range: CellRange::selection(table, anchor, focus, all)?,
                explicit: None,
                rectangular: true,
            });
        }
        if all || cells.len() > MAX_PAGE_CELL_RECTS {
            return Err(invalid(
                "explicit cell set is too large or conflicts with whole-table selection",
            ));
        }
        let mut indices: Vec<_> = cells.iter().map(|&index| index as usize).collect();
        indices.sort_unstable();
        indices.dedup();
        let mut range = CellRange::between(table, indices[0], indices[0])?;
        let mut covered = 0u64;
        for &index in &indices {
            let cell = table
                .cells
                .get(index)
                .filter(|cell| {
                    cell.row_span != 0
                        && cell.col_span != 0
                        && cell
                            .row
                            .checked_add(cell.row_span)
                            .is_some_and(|end| end <= table.row_count)
                        && cell
                            .col
                            .checked_add(cell.col_span)
                            .is_some_and(|end| end <= table.col_count)
                        && table.cell_index_at(cell.row, cell.col) == Some(index)
                })
                .ok_or_else(|| invalid("explicit cell index is outside the table grid"))?;
            range.include(cell, table);
            covered += u64::from(cell.row_span) * u64::from(cell.col_span);
        }
        let area = u64::from(range.bottom - range.top) * u64::from(range.right - range.left);
        let rectangular = area == covered
            && range.count_cells(table) == indices.len()
            && (range.top..range.bottom).all(|row| {
                (range.left..range.right).all(|col| {
                    table
                        .cell_index_at(row, col)
                        .is_some_and(|index| indices.binary_search(&index).is_ok())
                })
            });
        Ok(Self {
            range,
            explicit: Some(indices),
            rectangular,
        })
    }

    pub(super) fn contains(&self, table: &Table, index: usize) -> bool {
        match &self.explicit {
            Some(indices) => indices.binary_search(&index).is_ok(),
            None => table
                .cells
                .get(index)
                .is_some_and(|cell| self.range.intersects(cell)),
        }
    }

    pub(super) fn cells<'a>(&'a self, table: &'a Table) -> impl Iterator<Item = (usize, &'a Cell)> {
        table
            .cells
            .iter()
            .enumerate()
            .filter(|(index, _)| self.contains(table, *index))
    }

    pub(super) fn count(&self, table: &Table) -> usize {
        self.explicit
            .as_ref()
            .map_or_else(|| self.range.count_cells(table), Vec::len)
    }
}

impl CellRange {
    pub(super) fn selection(
        table: &Table,
        anchor: usize,
        focus: usize,
        all: bool,
    ) -> Result<Self, NativeHostError> {
        let mut range = Self::between(table, anchor, focus)?;
        if all {
            range = Self {
                top: 0,
                left: 0,
                bottom: table.row_count,
                right: table.col_count,
            };
        } else {
            range.include_merged_cells(table);
        }
        Ok(range)
    }

    pub(super) fn count_cells(self, table: &Table) -> usize {
        table
            .cells
            .iter()
            .filter(|cell| self.intersects(cell))
            .count()
    }

    fn between(table: &Table, anchor: usize, focus: usize) -> Result<Self, NativeHostError> {
        let a = table
            .cells
            .get(anchor)
            .ok_or_else(|| invalid("invalid anchor cell"))?;
        let b = table
            .cells
            .get(focus)
            .ok_or_else(|| invalid("invalid focus cell"))?;
        if a.row >= table.row_count
            || b.row >= table.row_count
            || a.col >= table.col_count
            || b.col >= table.col_count
        {
            return Err(invalid("cell position is outside the table grid"));
        }
        let mut range = Self {
            top: a.row,
            left: a.col,
            bottom: a.row + 1,
            right: a.col + 1,
        };
        range.include(a, table);
        range.include(b, table);
        Ok(range)
    }

    fn include(&mut self, cell: &Cell, table: &Table) {
        self.top = self.top.min(cell.row);
        self.left = self.left.min(cell.col);
        self.bottom = self
            .bottom
            .max(cell.row.saturating_add(cell.row_span).min(table.row_count));
        self.right = self
            .right
            .max(cell.col.saturating_add(cell.col_span).min(table.col_count));
    }

    pub(super) fn intersects(self, cell: &Cell) -> bool {
        cell.row < self.bottom
            && cell.col < self.right
            && cell.row.saturating_add(cell.row_span) > self.top
            && cell.col.saturating_add(cell.col_span) > self.left
    }

    fn include_merged_cells(&mut self, table: &Table) {
        let columns = usize::from(table.col_count);
        let mut visited = *self;
        let mut scan = |rows: std::ops::Range<u16>, left: u16, right: u16| {
            // Some malformed documents omit trailing grid slots. Limit the work to
            // materialized slots and avoid scanning a claimed-but-missing grid.
            let present_rows = table.cell_grid.len().div_ceil(columns);
            for row in rows.take_while(|row| usize::from(*row) < present_rows) {
                let start = usize::from(row) * columns;
                let available = table.cell_grid.len() - start;
                let end = usize::from(right).min(available);
                if usize::from(left) < end {
                    for index in table.cell_grid[start + usize::from(left)..start + end]
                        .iter()
                        .flatten()
                    {
                        if let Some(cell) = table.cells.get(*index) {
                            self.include(cell, table);
                        }
                    }
                }
            }
            *self
        };
        let mut next = scan(visited.top..visited.bottom, visited.left, visited.right);
        while next != visited {
            // Each added strip belongs to the new rectangle and excludes the
            // previously visited rectangle, even when another merge grows it.
            scan(next.top..visited.top, next.left, next.right);
            scan(visited.bottom..next.bottom, next.left, next.right);
            scan(visited.top..visited.bottom, next.left, visited.left);
            let expanded = scan(visited.top..visited.bottom, visited.right, next.right);
            visited = next;
            next = expanded;
        }
    }
}

pub(super) struct LayoutTableAddress<'a> {
    section: usize,
    paragraph: usize,
    control: usize,
    parents: &'a [CellPathEntry],
}

impl<'a> LayoutTableAddress<'a> {
    pub(super) fn from_node(node: &'a RenderNode, table: &'a TableNode) -> Option<Self> {
        let section = table.section_index?;
        let paragraph = table.para_index?;
        let control = table.control_index?;
        let Some(context) = &table.cell_context else {
            return Some(Self {
                section,
                paragraph,
                control,
                parents: &[],
            });
        };
        if context.in_textbox || context.path.is_empty() {
            return None;
        }
        let (entry, preceding) = context.path.split_last()?;
        // Recursive block layout adds a placeholder for the nested table itself.
        // Inline layout keeps the host cell path, even when its indices happen
        // to equal the placeholder. A direct text run disambiguates that case.
        let recursive = entry.cell_index == 0
            && entry.cell_para_index == 0
            && context.nested_table_meta() == Some((paragraph, control))
            && !node
                .children
                .iter()
                .filter(|child| matches!(child.node_type, RenderNodeType::TableCell(_)))
                .any(|cell| has_inline_table_text(cell, context, control));
        Some(Self {
            section,
            paragraph: context.parent_para_index,
            control,
            parents: if recursive { preceding } else { &context.path },
        })
    }

    pub(super) fn matches(&self, position: &NativeTextPosition) -> bool {
        let Some((leaf, parents)) = position.cell_path.split_last() else {
            return false;
        };
        self.section == position.section as usize
            && self.paragraph == position.paragraph as usize
            && self.control == leaf.control as usize
            && self.parents.len() == parents.len()
            && self.parents.iter().zip(parents).all(|(a, b)| {
                a.control_index == b.control as usize
                    && a.cell_index == b.cell as usize
                    && a.cell_para_index == b.paragraph as usize
            })
    }

    pub(super) fn cell_position(&self, index: usize) -> Option<NativeTextPosition> {
        if self.parents.len() >= NATIVE_CELL_PATH_MAX_DEPTH {
            return None;
        }
        let mut path = Vec::with_capacity(self.parents.len() + 1);
        for entry in self.parents {
            path.push(NativeCellPathEntry {
                control: entry.control_index.try_into().ok()?,
                cell: entry.cell_index.try_into().ok()?,
                paragraph: entry.cell_para_index.try_into().ok()?,
            });
        }
        path.push(NativeCellPathEntry {
            control: self.control.try_into().ok()?,
            cell: index.try_into().ok()?,
            paragraph: 0,
        });
        Some(NativeTextPosition {
            section: self.section.try_into().ok()?,
            paragraph: self.paragraph.try_into().ok()?,
            scalar_offset: 0,
            cell_path: path,
            inline_affinity: 0,
        })
    }
}

pub(super) fn cell_at_point(
    core: &DocumentCore,
    root: &RenderNode,
    point: NativeTableCellPoint,
    anchor: Option<&NativeTextPosition>,
) -> Option<NativeTextPosition> {
    let mut hit: Option<NativeTextPosition> = None;
    walk_table_cells(root, root.bbox, &mut |owner, index, clip, _| {
        if point.x >= clip.x
            && point.y >= clip.y
            && point.x < clip.x + clip.width
            && point.y < clip.y + clip.height
            && anchor.is_none_or(|position| owner.matches(position))
        {
            if let Some(address) = owner.cell_position(index) {
                if hit
                    .as_ref()
                    .is_none_or(|current| address.cell_path.len() > current.cell_path.len())
                {
                    if let Ok(table) = resolve_table(core, &address) {
                        if let Some(position) = position_in_cell(core, &address, table, index) {
                            hit = Some(position);
                        }
                    }
                }
            }
        }
        true
    });
    hit
}

fn is_merged(cell: &Cell) -> bool {
    cell.row_span > 1 || cell.col_span > 1
}

fn table_border_at_point(
    core: &DocumentCore,
    node: &RenderNode,
    clip: BoundingBox,
    point: NativeTableCellPoint,
    tolerance: f64,
) -> Option<NativeTableCellSelection> {
    use RenderNodeType as Node;
    if !node.visible || node.editor_only || node.node_type.is_page_area() {
        return None;
    }
    let clip = match &node.node_type {
        Node::FootnoteArea | Node::TextBox => return None,
        Node::Body {
            clip_rect: Some(body),
        } => clip_box(*body, clip)?,
        _ => clip,
    };
    if let Node::Table(table) = &node.node_type {
        if table.cell_context.is_some() {
            return None;
        }
        let bounds = clip_box(node.bbox, clip)?;
        let x = point.x;
        let y = point.y;
        let left = node.bbox.x;
        let top = node.bbox.y;
        let right = left + node.bbox.width;
        let bottom = top + node.bbox.height;
        if x < bounds.x - tolerance
            || x > bounds.x + bounds.width + tolerance
            || y < bounds.y - tolerance
            || y > bounds.y + bounds.height + tolerance
            || [
                (x - left).abs(),
                (x - right).abs(),
                (y - top).abs(),
                (y - bottom).abs(),
            ]
            .into_iter()
            .all(|distance| distance > tolerance)
        {
            return None;
        }

        let address = LayoutTableAddress::from_node(node, table)?;
        return node.children.iter().find_map(|child| {
            let Node::TableCell(cell) = &child.node_type else {
                return None;
            };
            let index = cell.model_cell_index? as usize;
            let position = address.cell_position(index)?;
            let model = resolve_table(core, &position).ok()?;
            let position = position_in_cell(core, &position, model, index)?;
            core.check_native_interaction_support(&position).ok()?;
            Some(NativeTableCellSelection {
                anchor: position.clone(),
                focus: position,
                bounds: vec![NativeInteractionBounds {
                    x: node.bbox.x,
                    y: node.bbox.y,
                    width: node.bbox.width,
                    height: node.bbox.height,
                }],
                row_count: model.row_count,
                column_count: model.col_count,
                selected_cell_count: 1,
                grid_editable: can_edit_table(model),
                focus_merged: is_merged(model.cells.get(index)?),
                cell_indices: vec![index as u32],
                rectangular: true,
                grid_range: CellRange::between(model, index, index).ok()?.into(),
            })
        });
    }
    node.children
        .iter()
        .rev()
        .find_map(|child| table_border_at_point(core, child, clip, point, tolerance))
}

pub(super) fn walk_table_cells(
    node: &RenderNode,
    clip: BoundingBox,
    visitor: &mut impl FnMut(&LayoutTableAddress<'_>, usize, BoundingBox, &RenderNode) -> bool,
) -> bool {
    use RenderNodeType as Node;
    if !node.visible || node.editor_only || node.node_type.is_page_area() {
        return true;
    }
    let clip = match &node.node_type {
        Node::FootnoteArea | Node::TextBox => return true,
        Node::Body {
            clip_rect: Some(body),
        } => clip_box(*body, clip),
        Node::TableCell(cell) if cell.clip => clip_box(node.bbox, clip),
        _ => Some(clip),
    };
    let Some(clip) = clip else { return true };
    if let Node::Table(table) = &node.node_type {
        if let Some(owner) = LayoutTableAddress::from_node(node, table) {
            for child in node.children.iter().rev() {
                if !child.visible || child.editor_only {
                    continue;
                }
                if let Node::TableCell(cell) = &child.node_type {
                    if let (Some(index), Some(bounds)) =
                        (cell.model_cell_index, clip_box(child.bbox, clip))
                    {
                        if !visitor(&owner, index as usize, bounds, child) {
                            return false;
                        }
                    }
                }
            }
        }
    }
    node.children
        .iter()
        .rev()
        .all(|child| walk_table_cells(child, clip, visitor))
}

fn has_inline_table_text(node: &RenderNode, host: &CellContext, control: usize) -> bool {
    match &node.node_type {
        RenderNodeType::Table(_) | RenderNodeType::TextBox => false,
        RenderNodeType::TextRun(run) => run.cell_context.as_ref().is_some_and(|context| {
            !context.in_textbox
                && context.parent_para_index == host.parent_para_index
                && context.path.split_last().is_some_and(|(leaf, parents)| {
                    parents == host.path && leaf.control_index == control
                })
        }),
        _ => node
            .children
            .iter()
            .any(|child| has_inline_table_text(child, host, control)),
    }
}
