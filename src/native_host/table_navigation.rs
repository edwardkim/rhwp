use std::cmp::Ordering;

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeTextSelection,
};
use crate::document_core::TABLE_CAPTION_CELL_SENTINEL;
use crate::model::control::Control;

use super::{NativeEditOutcome, NativeEditor, NativeHostError, NativeTableCellDirection};

impl NativeEditor {
    /// 읽는 순서에서 캐럿이 든 칸 뒤에 다른 칸이 없는지 본다.
    fn in_last_table_cell(&self) -> Result<bool, NativeHostError> {
        let focus = &self.selection().focus;
        let table = crate::native_host::table_cell_selection::resolve_table(
            self.session().document(),
            focus,
        )?;
        let leaf = focus.cell_path.last().expect("a resolved table has a cell");
        let last = table.cells.iter().map(|cell| (cell.row, cell.col)).max();
        Ok(table
            .cells
            .get(leaf.cell as usize)
            .is_some_and(|cell| Some((cell.row, cell.col)) == last))
    }

    /// 다음 칸으로 간다. 마지막 칸이면 아래에 줄을 하나 넣고 그 첫 칸으로 간다.
    pub(super) fn advance_table_cell(
        &mut self,
        revision: u64,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let next = self.table_cell_selection(NativeTableCellDirection::Next)?;
        if next != *self.selection() || !self.in_last_table_cell()? {
            return self.set_selection(revision, next);
        }
        let core = self.session().document();
        let table = crate::native_host::table_cell_selection::resolve_table(core, &next.focus)?;
        if !crate::native_host::table_object::can_edit_table(table) {
            return Err(NativeHostError::Unsupported(
                "locked tables and tables containing protected cells cannot be edited".into(),
            ));
        }
        let row = table.row_count.saturating_sub(1);
        let caret = NativeTextSelection {
            anchor: next.focus.clone(),
            focus: next.focus,
        };
        let mut outcome = self.edit_explicit_ranges_transaction(revision, |core| {
            core.insert_table_row_by_path_native(
                caret.focus.section as usize,
                caret.focus.paragraph as usize,
                &legacy_cell_path(&caret.focus.cell_path),
                row,
                true,
            )?;
            Ok(caret)
        })?;
        let next = self.table_cell_selection(NativeTableCellDirection::Next)?;
        self.set_selection(outcome.revision, next)?;
        outcome.selection = self.selection().clone();
        Ok(outcome)
    }

    pub(super) fn table_cell_selection(
        &self,
        direction: NativeTableCellDirection,
    ) -> Result<NativeTextSelection, NativeHostError> {
        let selection = self.selection();
        let mut parent = selection.focus.clone();
        let leaf = parent.cell_path.pop().ok_or_else(|| {
            NativeHostError::Unsupported("table cell navigation requires a cell selection".into())
        })?;
        parent.scalar_offset = 0;

        let core = self.session().document();
        // The current body or enclosing cell paragraph owns the innermost table.
        // An editable check on the parent still permits leaving a protected leaf.
        let owner = core.native_editable_text_paragraph(&parent)?;
        let Some(Control::Table(table)) = owner.controls.get(leaf.control as usize) else {
            return Err(NativeHostError::Unsupported(
                "table cell navigation requires an owning table".into(),
            ));
        };
        if table.common.locked {
            return Err(NativeHostError::Unsupported(
                "table cell navigation requires an unlocked table".into(),
            ));
        }

        let Some(source) = table
            .cells
            .get(leaf.cell as usize)
            .filter(|_| leaf.cell as usize != TABLE_CAPTION_CELL_SENTINEL)
        else {
            return Err(NativeHostError::Unsupported(
                "table cell navigation starts in a table cell".into(),
            ));
        };
        let source_anchor = (source.row, source.col);
        let step = match direction {
            NativeTableCellDirection::Next => Ordering::Greater,
            NativeTableCellDirection::Previous => Ordering::Less,
        };
        // Use one stored anchor per real cell. Grid entries covered by merged
        // cells would otherwise visit that same cell multiple times.
        let candidates = table.cells.iter().enumerate().filter_map(|(index, cell)| {
            let anchor = (cell.row, cell.col);
            if anchor.cmp(&source_anchor) != step
                || cell.row >= table.row_count
                || cell.col >= table.col_count
                || index == TABLE_CAPTION_CELL_SENTINEL
                || cell.cell_protect()
            {
                return None;
            }
            let paragraph = cell
                .paragraphs
                .iter()
                .position(|paragraph| paragraph.controls.is_empty())?;
            Some((anchor, index, paragraph))
        });
        let candidate = match direction {
            NativeTableCellDirection::Next => candidates.min(),
            NativeTableCellDirection::Previous => candidates.max(),
        };
        let Some((_, cell, paragraph)) = candidate else {
            return Ok(selection.clone());
        };

        let to_u32 = |index| {
            u32::try_from(index).map_err(|_| {
                NativeHostError::LimitExceeded("table cell address range exhausted".into())
            })
        };
        let mut point = parent;
        point.cell_path.push(NativeCellPathEntry {
            control: leaf.control,
            cell: to_u32(cell)?,
            paragraph: to_u32(paragraph)?,
        });
        Ok(NativeTextSelection {
            anchor: point.clone(),
            focus: point,
        })
    }
}
