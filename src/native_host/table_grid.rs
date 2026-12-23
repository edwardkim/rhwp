//! Insert, delete, merge and split the cells that the host highlights.

use serde::{Deserialize, Serialize};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::table_cell_selection::{
    cell_index, position_in_cell, resolve_table, same_table, table_of, SelectedCells,
};
use super::table_object::can_edit_table;
use super::NativeHostError;
use crate::document_core::native_interaction::{legacy_cell_path, NativeTextSelection};

use super::commands::{MAX_CREATE_TABLE_CELLS, MAX_CREATE_TABLE_COLUMNS, MAX_CREATE_TABLE_ROWS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeTableGridAction {
    Merge {},
    Split {
        rows: u16,
        columns: u16,
        equal_row_height: bool,
        merge_first: bool,
    },
    Unmerge {},
    InsertRowAbove {},
    InsertRowBelow {},
    InsertColumnLeft {},
    InsertColumnRight {},
    DeleteRow {},
    DeleteColumn {},
}

impl NativeEditor {
    pub(super) fn edit_table_grid(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        all: bool,
        action: NativeTableGridAction,
        cells: &[u32],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let NativeTextSelection { anchor, focus } = selection;
        if !same_table(&anchor, &focus) {
            return Err(invalid(
                "cell selection endpoints belong to different tables",
            ));
        }
        core.native_editable_text_paragraph(&anchor)?;
        core.native_editable_text_paragraph(&focus)?;
        let table = resolve_table(core, &focus)?;
        if !can_edit_table(table) {
            return Err(NativeHostError::Unsupported(
                "locked tables and tables containing protected cells cannot be edited".into(),
            ));
        }
        let index = cell_index(&focus)?;
        let selected = SelectedCells::new(table, cell_index(&anchor)?, index, all, cells)?;
        if !selected.contains(table, index) || !selected.contains(table, cell_index(&anchor)?) {
            return Err(invalid(
                "cell selection endpoints lie outside the selected cells",
            ));
        }
        if !selected.rectangular {
            return Err(NativeHostError::Unsupported(
                "table structure edits require a rectangular cell selection".into(),
            ));
        }
        let count = selected.count(table);
        let range = selected.range;
        if count == 0 {
            return Err(invalid("the selected range has no cells"));
        }
        let cell = &table.cells[index];
        let (row, column) = (cell.row, cell.col);
        let (last_row, last_column) = (
            row.saturating_add(cell.row_span.saturating_sub(1)),
            column.saturating_add(cell.col_span.saturating_sub(1)),
        );
        let merged = cell.row_span > 1 || cell.col_span > 1;
        use NativeTableGridAction as Action;
        match action {
            Action::Merge {} if count < 2 => {
                return Err(invalid("select two or more cells to merge"))
            }
            Action::Unmerge {} if count != 1 || !merged => {
                return Err(invalid("select one merged cell to unmerge"));
            }
            Action::Split {
                rows,
                columns,
                merge_first,
                ..
            } => {
                if rows == 0 || columns == 0 || (rows == 1 && columns == 1) {
                    return Err(invalid("split dimensions must produce at least two cells"));
                }
                let increase = u32::from(rows) * u32::from(columns) - 1;
                if rows > MAX_CREATE_TABLE_ROWS
                    || columns > MAX_CREATE_TABLE_COLUMNS
                    || count > (MAX_CREATE_TABLE_CELLS / increase) as usize
                {
                    return Err(NativeHostError::LimitExceeded(
                        "splitting would add too many cells in a single edit".into(),
                    ));
                }
                if merge_first && (count != 1 || !merged) {
                    return Err(invalid("unmerge before splitting requires one merged cell"));
                }
            }
            _ => {}
        }

        let section = focus.section as usize;
        let paragraph = focus.paragraph as usize;
        let path = legacy_cell_path(&focus.cell_path);
        self.edit_explicit_ranges_transaction(revision, |core| {
            let (new_row, new_column, keep_offset) = match action {
                Action::Merge {} => {
                    core.merge_table_cells_by_path_native(
                        section,
                        paragraph,
                        &path,
                        range.top,
                        range.left,
                        range.bottom - 1,
                        range.right - 1,
                    )?;
                    (range.top, range.left, false)
                }
                Action::Split {
                    rows,
                    columns,
                    equal_row_height,
                    merge_first,
                } => {
                    if count == 1 {
                        core.split_table_cell_into_by_path_native(
                            section,
                            paragraph,
                            &path,
                            row,
                            column,
                            rows,
                            columns,
                            equal_row_height,
                            merge_first,
                        )?;
                        (row, column, true)
                    } else {
                        core.split_table_cells_in_range_by_path_native(
                            section,
                            paragraph,
                            &path,
                            range.top,
                            range.left,
                            range.bottom - 1,
                            range.right - 1,
                            rows,
                            columns,
                            equal_row_height,
                        )?;
                        (range.top, range.left, false)
                    }
                }
                Action::Unmerge {} => {
                    core.split_table_cell_by_path_native(section, paragraph, &path, row, column)?;
                    (row, column, true)
                }
                Action::InsertRowAbove {} | Action::InsertRowBelow {} => {
                    let below = matches!(action, Action::InsertRowBelow {});
                    core.insert_table_row_by_path_native(
                        section,
                        paragraph,
                        &path,
                        if below { last_row } else { row },
                        below,
                    )?;
                    (row + u16::from(!below), column, true)
                }
                Action::InsertColumnLeft {} | Action::InsertColumnRight {} => {
                    let right = matches!(action, Action::InsertColumnRight {});
                    core.insert_table_column_by_path_native(
                        section,
                        paragraph,
                        &path,
                        if right { last_column } else { column },
                        right,
                    )?;
                    (row, column + u16::from(!right), true)
                }
                Action::DeleteRow {} => {
                    core.delete_table_row_by_path_native(section, paragraph, &path, row)?;
                    (row, column, false)
                }
                Action::DeleteColumn {} => {
                    core.delete_table_column_by_path_native(section, paragraph, &path, column)?;
                    (row, column, false)
                }
            };
            // 줄이나 칸이 줄어 옛 셀 번호가 없을 수 있다.
            let table = table_of(core, &focus)?;
            let index = table
                .cell_index_at(
                    new_row.min(table.row_count - 1),
                    new_column.min(table.col_count - 1),
                )
                .ok_or_else(|| invalid("edited cell is missing from the table grid"))?;
            let mut next = focus.clone();
            if keep_offset {
                next.cell_path
                    .last_mut()
                    .ok_or_else(|| invalid("missing edited table cell"))?
                    .cell = index
                    .try_into()
                    .map_err(|_| invalid("edited cell index is out of range"))?;
            }
            if !keep_offset || core.check_native_interaction_support(&next).is_err() {
                next = position_in_cell(core, &focus, table, index)
                    .ok_or_else(|| invalid("the edited cell has no caret position"))?;
            }
            Ok(NativeTextSelection {
                anchor: next.clone(),
                focus: next,
            })
        })
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
