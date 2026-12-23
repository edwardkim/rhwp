//! 표 나누기·붙이기, 셀 크기 같게, 행·열 바꾸기와 계산식.
//!
//! 줄·칸을 넣고 빼는 편집은 `table_grid.rs`에 있다. 여기서는 표 전체나 고른 셀의 값을 다룬다.

use serde::{Deserialize, Serialize};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use crate::document_core::{DocumentCore, TableTransposeClipboard};
use crate::model::control::Control;
use crate::model::table::{CellSizeAxis, Table};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::table_cell_selection::{
    cell_index, position_in_cell, resolve_table, same_table, table_of, SelectedCells,
};
use super::table_object::can_edit_table;
use super::{NativeDocumentSession, NativeHostError};

const MAX_FORMULA_BYTES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeBlockFunction {
    Sum,
    Average,
    Product,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeNumberChange {
    /// 세 자리마다 쉼표를 넣고, 있으면 뺀다.
    ToggleThousands,
    AddDecimal,
    RemoveDecimal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeTableToolAction {
    /// 커서가 있는 줄부터 뒤 표로 나눈다.
    Split {},
    /// 바로 뒤에 있는 표를 이어 붙인다.
    JoinNext {},
    EqualizeWidths {},
    EqualizeHeights {},
    /// 고른 셀을 행과 열을 바꿔 붙일 수 있게 기억한다. 문서는 바뀌지 않는다.
    CopyTransposed {},
    /// 기억한 셀을 커서가 있는 셀부터 채운다. 표 밖이면 새 표를 만든다.
    PasteTransposed {},
    /// 표 전체의 행과 열을 제자리에서 바꾼다.
    Transpose {},
    /// 커서가 있는 셀에 계산식을 넣거나, 이미 있는 계산식을 바꾼다.
    SetFormula {
        formula: String,
        /// `%g`나 `%.2f`. 뒤에 `,`를 붙이면 세 자리마다 쉼표를 넣는다.
        format: String,
    },
    /// 고른 셀의 계산식을 풀고 결과는 글로 남긴다.
    RemoveFormula {},
    /// 고른 셀의 비어 있는 끝 줄이나 끝 칸에 계산식을 채운다.
    BlockFormula {
        function: NativeBlockFunction,
    },
    /// 표의 계산식을 모두 다시 계산한다.
    Recalculate {},
    /// 고른 셀에 있는 수의 모양을 바꾼다.
    NumberFormat {
        change: NativeNumberChange,
    },
}

/// 한 셀에 든 계산식.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeCellFormula {
    pub formula: String,
    pub format: String,
    pub text: String,
}

/// 계산식을 넣기 전에 본 결과. 계산할 수 없으면 이유를 준다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeFormulaPreview {
    pub text: Option<String>,
    pub error: Option<String>,
}

impl NativeDocumentSession {
    /// 본문에 놓인 표의 셀이 아니면 계산식이 없는 것으로 본다.
    pub fn cell_formula(
        &self,
        revision: u64,
        position: &NativeTextPosition,
    ) -> Result<Option<NativeCellFormula>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        core.validate_native_text_position(position)?;
        let Ok((section, paragraph, control)) = body_table(core, position) else {
            return Ok(None);
        };
        let found = core.table_cell_formula(section, paragraph, control, cell_index(position)?)?;
        Ok(found.map(|(formula, format, text)| NativeCellFormula {
            formula,
            format,
            text,
        }))
    }

    pub fn formula_preview(
        &self,
        revision: u64,
        position: &NativeTextPosition,
        formula: &str,
        format: &str,
    ) -> Result<NativeFormulaPreview, NativeHostError> {
        self.check_revision(revision)?;
        check_formula(formula, format)?;
        let core = self.document();
        core.validate_native_text_position(position)?;
        let (section, paragraph, control) = body_table(core, position)?;
        let cell = cell_index(position)?;
        Ok(
            match core.preview_table_formula(section, paragraph, control, cell, formula, format) {
                Ok(text) => NativeFormulaPreview {
                    text: Some(text),
                    error: None,
                },
                Err(error) => NativeFormulaPreview {
                    text: None,
                    error: Some(error),
                },
            },
        )
    }
}

impl NativeEditor {
    pub(super) fn edit_table_tools(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        all: bool,
        cells: &[u32],
        action: NativeTableToolAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        use NativeTableToolAction as Action;

        self.check_edit_ready(revision)?;
        let NativeTextSelection { anchor, focus } = selection;
        if focus.cell_path.is_empty() {
            return if matches!(action, Action::PasteTransposed {}) {
                self.paste_transposed_table(revision, focus)
            } else {
                Err(invalid("table tools need a table cell"))
            };
        }
        let core = self.session().document();
        if !same_table(&anchor, &focus) {
            return Err(invalid(
                "cell selection endpoints belong to different tables",
            ));
        }
        core.validate_native_text_position(&anchor)?;
        core.validate_native_text_position(&focus)?;
        let table = resolve_table(core, &focus)?;
        let index = cell_index(&focus)?;
        let selected = SelectedCells::new(table, cell_index(&anchor)?, index, all, cells)?;
        let range = selected.range;
        let block = (range.top, range.left, range.bottom - 1, range.right - 1);
        if matches!(action, Action::CopyTransposed {}) {
            require_rectangle(&selected)?;
            let data = table
                .copy_transpose_range(block.0, block.1, block.2, block.3)
                .map_err(NativeHostError::Unsupported)?;
            self.session_mut().core.table_transpose_clipboard =
                Some(TableTransposeClipboard { data });
            return Ok(self.outcome(false, false));
        }
        core.native_editable_text_paragraph(&anchor)?;
        core.native_editable_text_paragraph(&focus)?;
        if !can_edit_table(table) {
            return Err(NativeHostError::Unsupported(
                "locked tables and tables containing protected cells cannot be edited".into(),
            ));
        }
        let (section, paragraph) = (focus.section as usize, focus.paragraph as usize);
        let path = legacy_cell_path(&focus.cell_path);
        match action {
            Action::CopyTransposed {} => unreachable!("handled before the edit checks"),
            Action::Split {} => {
                let cell = &table.cells[index];
                let (row, column) = (cell.row, cell.col);
                if row == 0 {
                    return Err(invalid("a table cannot be split at its first row"));
                }
                self.edit_explicit_ranges_transaction(revision, |core| {
                    let result = core.split_table_by_path_native(section, paragraph, &path, row)?;
                    caret_in_back_table(core, &focus, &result, column)
                })
            }
            Action::JoinNext {} => self.edit_explicit_ranges_transaction(revision, |core| {
                core.merge_table_with_next_by_path_native(section, paragraph, &path)?;
                Ok(collapsed(focus))
            }),
            Action::EqualizeWidths {} | Action::EqualizeHeights {} => {
                require_rectangle(&selected)?;
                let axis = if matches!(action, Action::EqualizeWidths {}) {
                    CellSizeAxis::Width
                } else {
                    CellSizeAxis::Height
                };
                self.edit_if_changed(revision, |core| {
                    #[derive(Deserialize)]
                    #[serde(rename_all = "camelCase")]
                    struct Equalized {
                        changed: bool,
                        cell_map: Vec<u32>,
                    }

                    let result = core.equalize_table_cell_sizes_by_path_native(
                        section, paragraph, &path, block, axis,
                    )?;
                    let result: Equalized = decode(&result)?;
                    if !result.changed {
                        return Ok(None);
                    }
                    // 셀 경계를 다시 맞추면서 셀 번호가 바뀔 수 있다.
                    let mut caret = focus;
                    if let Some(leaf) = caret.cell_path.last_mut() {
                        leaf.cell = *result
                            .cell_map
                            .get(leaf.cell as usize)
                            .ok_or_else(|| invalid("the resized table lost the caret cell"))?;
                    }
                    Ok(Some(collapsed(caret)))
                })
            }
            Action::PasteTransposed {} => {
                let (section, paragraph, control) = body_table(core, &focus)?;
                self.require_transposed_cells()?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    core.paste_table_cells_transposed_native(
                        section, paragraph, control, block.0, block.1,
                    )?;
                    caret_in_cell(core, &focus, block.0, block.1)
                })
            }
            Action::Transpose {} => {
                let (section, paragraph, control) = body_table(core, &focus)?;
                let (row, column) = (table.cells[index].row, table.cells[index].col);
                self.edit_explicit_ranges_transaction(revision, |core| {
                    core.transpose_table_cells_in_place_native(section, paragraph, control)?;
                    caret_in_cell(core, &focus, column, row)
                })
            }
            Action::SetFormula { formula, format } => {
                check_formula(&formula, &format)?;
                let (section, paragraph, control) = body_table(core, &focus)?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    core.set_table_cell_formula(
                        section, paragraph, control, index, &formula, &format,
                    )?;
                    caret_at_cell_start(core, &focus, index)
                })
            }
            Action::RemoveFormula {} => {
                let (section, paragraph, control) = body_table(core, &focus)?;
                let targets: Vec<usize> = selected.cells(table).map(|(cell, _)| cell).collect();
                self.edit_if_changed(revision, |core| {
                    #[derive(Deserialize)]
                    struct Removed {
                        removed: usize,
                    }

                    let mut removed = 0;
                    for cell in targets {
                        let result =
                            core.remove_table_cell_formulas(section, paragraph, control, cell)?;
                        removed += decode::<Removed>(&result)?.removed;
                    }
                    if removed == 0 {
                        return Ok(None);
                    }
                    caret_at_cell_start(core, &focus, index).map(Some)
                })
            }
            Action::BlockFormula { function } => {
                let (section, paragraph, control) = body_table(core, &focus)?;
                require_rectangle(&selected)?;
                let jobs = block_formulas(table, block, function)?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    for (cell, formula) in jobs {
                        core.set_table_cell_formula(
                            section, paragraph, control, cell, &formula, "%g",
                        )?;
                    }
                    caret_at_cell_start(core, &focus, index)
                })
            }
            Action::Recalculate {} => {
                let (section, paragraph, control) = body_table(core, &focus)?;
                self.edit_if_changed(revision, |core| {
                    let result =
                        core.recalculate_table_formulas(section, paragraph, control, None, true)?;
                    if decode::<Recalculated>(&result)?.changed.is_empty() {
                        return Ok(None);
                    }
                    caret_at_cell_start(core, &focus, index).map(Some)
                })
            }
            Action::NumberFormat { change } => {
                let edits = number_edits(core, &focus, &selected, table, change)?;
                self.edit_if_changed(revision, |core| {
                    if edits.is_empty() {
                        return Ok(None);
                    }
                    for edit in edits {
                        edit.apply(core)?;
                    }
                    caret_at_cell_start(core, &focus, index).map(Some)
                })
            }
        }
    }

    fn require_transposed_cells(&self) -> Result<(), NativeHostError> {
        let core = self.session().document();
        if core.table_transpose_clipboard.is_none() {
            return Err(invalid("copy the cells to transpose first"));
        }
        Ok(())
    }

    fn paste_transposed_table(
        &mut self,
        revision: u64,
        caret: NativeTextPosition,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.require_transposed_cells()?;
        let core = self.session().document();
        Self::check_editable_text_span(core, &collapsed(caret.clone()))?;
        self.edit_explicit_ranges_transaction(revision, |core| {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Created {
                para_idx: u32,
                control_idx: u32,
            }

            let created: Created =
                decode(&core.paste_table_cells_transposed_as_new_table_native(
                    caret.section as usize,
                    caret.paragraph as usize,
                    caret.scalar_offset as usize,
                )?)?;
            let mut cell = caret;
            cell.paragraph = created.para_idx;
            cell.cell_path = vec![NativeCellPathEntry {
                control: created.control_idx,
                cell: 0,
                paragraph: 0,
            }];
            caret_in_cell(core, &cell, 0, 0)
        })
    }

    /// 셀의 글을 고친 뒤 그 표의 계산식을 다시 계산한다. 결과가 바뀐 셀이 있으면 true다.
    pub(super) fn recalculate_formulas(
        core: &mut DocumentCore,
        edited: &NativeTextPosition,
    ) -> Result<bool, NativeHostError> {
        let Some((section, paragraph, control, cell)) = Self::formula_table(core, edited) else {
            return Ok(false);
        };
        let result =
            core.recalculate_table_formulas(section, paragraph, control, Some(cell), true)?;
        Ok(!decode::<Recalculated>(&result)?.changed.is_empty())
    }

    /// 이 자리를 고친 뒤 다시 계산해야 하는 표의 주소와 셀 번호.
    pub(super) fn formula_table(
        core: &DocumentCore,
        position: &NativeTextPosition,
    ) -> Option<(usize, usize, usize, usize)> {
        let (section, paragraph, control) = body_table(core, position).ok()?;
        core.has_table_formulas(section, paragraph, control)
            .then_some((section, paragraph, control, cell_index(position).ok()?))
    }
}

#[derive(Deserialize)]
struct Recalculated {
    changed: Vec<usize>,
}

/// 수 모양을 바꾸는 편집 하나.
enum NumberEdit {
    Formula {
        table: (usize, usize, usize),
        cell: usize,
        formula: String,
        format: String,
    },
    Text(NativeTextSelection, String),
}

impl NumberEdit {
    fn apply(self, core: &mut DocumentCore) -> Result<(), NativeHostError> {
        match self {
            Self::Formula {
                table: (section, paragraph, control),
                cell,
                formula,
                format,
            } => {
                core.set_table_cell_formula(section, paragraph, control, cell, &formula, &format)?;
            }
            Self::Text(selection, text) => {
                NativeEditor::apply_replacement(core, &selection, &text)?;
            }
        }
        Ok(())
    }
}

fn number_edits(
    core: &DocumentCore,
    focus: &NativeTextPosition,
    selected: &SelectedCells,
    table: &Table,
    change: NativeNumberChange,
) -> Result<Vec<NumberEdit>, NativeHostError> {
    let address = body_table(core, focus).ok();
    let mut edits = Vec::new();
    for (index, cell) in selected.cells(table) {
        // 계산식 셀은 결과 글이 아니라 결과 형식을 바꿔야 다시 계산해도 모양이 남는다.
        if let Some((section, paragraph, control)) = address {
            if let Some((formula, format, _)) =
                core.table_cell_formula(section, paragraph, control, index)?
            {
                let next = changed_format(&format, change);
                if next != format {
                    edits.push(NumberEdit::Formula {
                        table: (section, paragraph, control),
                        cell: index,
                        formula,
                        format: next,
                    });
                }
                continue;
            }
        }
        for (paragraph, content) in cell.paragraphs.iter().enumerate() {
            if !content.controls.is_empty() {
                continue;
            }
            let Some(next) = changed_number(&content.text, change) else {
                continue;
            };
            let mut start = focus.clone();
            let leaf = start
                .cell_path
                .last_mut()
                .ok_or_else(|| invalid("missing table cell"))?;
            leaf.cell = narrow(index)?;
            leaf.paragraph = narrow(paragraph)?;
            start.scalar_offset = 0;
            start.inline_affinity = 0;
            let mut end = start.clone();
            end.scalar_offset = narrow(content.text.chars().count())?;
            edits.push(NumberEdit::Text(
                NativeTextSelection {
                    anchor: start,
                    focus: end,
                },
                next,
            ));
        }
    }
    Ok(edits)
}

/// 계산식 결과 형식을 바꾼다. `%g`에서 소수 자리를 늘리면 첫째 자리부터 시작한다.
fn changed_format(format: &str, change: NativeNumberChange) -> String {
    let (spec, comma) = match format.strip_suffix(',') {
        Some(spec) => (spec, true),
        None => (format, false),
    };
    let decimals = spec
        .strip_prefix("%.")
        .and_then(|rest| rest.strip_suffix('f'))
        .and_then(|digits| digits.parse::<u32>().ok());
    let (spec, comma) = match change {
        NativeNumberChange::ToggleThousands => (spec.to_string(), !comma),
        NativeNumberChange::AddDecimal => {
            let next = decimals.map_or(1, |digits| (digits + 1).min(20));
            (format!("%.{next}f"), comma)
        }
        NativeNumberChange::RemoveDecimal => match decimals {
            Some(digits) => (format!("%.{}f", digits.saturating_sub(1)), comma),
            None => (spec.to_string(), comma),
        },
    };
    format!("{spec}{}", if comma { "," } else { "" })
}

/// 수 하나만 든 글이면 모양을 바꾼 글을 준다. 바뀌지 않으면 None이다.
fn changed_number(text: &str, change: NativeNumberChange) -> Option<String> {
    let trimmed = text.trim();
    let comma = trimmed.contains(',');
    let plain = trimmed.replace(',', "");
    let (sign, digits) = match plain.strip_prefix(['+', '-']) {
        Some(rest) => (&plain[..1], rest),
        None => ("", plain.as_str()),
    };
    let (whole, decimals) = match digits.split_once('.') {
        Some((whole, decimals)) => (whole, Some(decimals)),
        None => (digits, None),
    };
    let numeric = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !numeric(whole) || !decimals.is_none_or(numeric) {
        return None;
    }
    let (comma, decimals) = match change {
        NativeNumberChange::ToggleThousands => (!comma, decimals.map(str::to_string)),
        NativeNumberChange::AddDecimal => (comma, Some(format!("{}0", decimals.unwrap_or("")))),
        NativeNumberChange::RemoveDecimal => {
            let kept = decimals.map(|value| value[..value.len().saturating_sub(1)].to_string());
            (comma, kept.filter(|value| !value.is_empty()))
        }
    };
    let mut result = sign.to_string();
    for (index, digit) in whole.chars().enumerate() {
        if comma && index > 0 && (whole.len() - index).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    if let Some(decimals) = decimals {
        result.push('.');
        result.push_str(&decimals);
    }
    (result != text).then_some(result)
}

/// 고른 셀의 비어 있는 끝 줄이나 끝 칸에 넣을 계산식. 둘 다 비었거나 둘 다 차 있으면 방향을
/// 정할 수 없다.
fn block_formulas(
    table: &Table,
    (top, left, bottom, right): (u16, u16, u16, u16),
    function: NativeBlockFunction,
) -> Result<Vec<(usize, String)>, NativeHostError> {
    let cell_at = |row, column| {
        let index = table
            .cell_index_at(row, column)
            .ok_or_else(|| invalid("the selected range has no cell"))?;
        let cell = &table.cells[index];
        if cell.row_span != 1 || cell.col_span != 1 {
            return Err(NativeHostError::Unsupported(
                "block formulas need cells that are not merged".into(),
            ));
        }
        let empty = cell
            .paragraphs
            .iter()
            .all(|paragraph| paragraph.text.trim().is_empty() && paragraph.controls.is_empty());
        Ok((index, empty))
    };
    let (mut last_column_empty, mut last_row_empty) = (right > left, bottom > top);
    for row in top..=bottom {
        for column in left..=right {
            let (_, empty) = cell_at(row, column)?;
            last_column_empty &= column != right || empty;
            last_row_empty &= row != bottom || empty;
        }
    }
    if last_column_empty == last_row_empty {
        return Err(invalid(
            "leave the last row or the last column of the selection empty for the results",
        ));
    }
    let name = match function {
        NativeBlockFunction::Sum => "SUM",
        NativeBlockFunction::Average => "AVERAGE",
        NativeBlockFunction::Product => "PRODUCT",
    };
    let reference = |row: u16, column: u16| format!("{}{}", column_name(column), row + 1);
    let mut jobs = Vec::new();
    if last_column_empty {
        for row in top..=bottom {
            let formula = format!(
                "={name}({}:{})",
                reference(row, left),
                reference(row, right - 1)
            );
            jobs.push((cell_at(row, right)?.0, formula));
        }
    } else {
        for column in left..=right {
            let formula = format!(
                "={name}({}:{})",
                reference(top, column),
                reference(bottom - 1, column)
            );
            jobs.push((cell_at(bottom, column)?.0, formula));
        }
    }
    Ok(jobs)
}

fn column_name(column: u16) -> String {
    let mut value = u32::from(column) + 1;
    let mut name = Vec::new();
    while value > 0 {
        value -= 1;
        name.push(b'A' + (value % 26) as u8);
        value /= 26;
    }
    name.iter().rev().map(|&byte| char::from(byte)).collect()
}

/// 본문 문단에 바로 놓인 표의 주소. 코어의 계산식과 행·열 바꿈이 다루는 표다.
fn body_table(
    core: &DocumentCore,
    position: &NativeTextPosition,
) -> Result<(usize, usize, usize), NativeHostError> {
    let unsupported =
        || NativeHostError::Unsupported("this command works on tables placed in the body".into());
    let [cell] = position.cell_path.as_slice() else {
        return Err(unsupported());
    };
    let (section, paragraph, control) = (
        position.section as usize,
        position.paragraph as usize,
        cell.control as usize,
    );
    let owner = core
        .document()
        .sections
        .get(section)
        .and_then(|section| section.paragraphs.get(paragraph))
        .and_then(|paragraph| paragraph.controls.get(control));
    let Some(Control::Table(table)) = owner else {
        return Err(unsupported());
    };
    if cell.cell as usize >= table.cells.len() {
        return Err(unsupported());
    }
    Ok((section, paragraph, control))
}

fn caret_in_back_table(
    core: &DocumentCore,
    focus: &NativeTextPosition,
    result: &str,
    column: u16,
) -> Result<NativeTextSelection, NativeHostError> {
    #[derive(Deserialize)]
    struct Split {
        #[serde(rename = "backParaIdx", alias = "backCellParaIdx")]
        back: u32,
    }

    let back = decode::<Split>(result)?.back;
    let mut caret = focus.clone();
    let depth = caret.cell_path.len();
    if depth == 1 {
        caret.paragraph = back;
    } else {
        caret.cell_path[depth - 2].paragraph = back;
    }
    // 코어는 뒤 표를 그 표만 든 새 문단에 놓는다.
    caret.cell_path[depth - 1].control = 0;
    caret_in_cell(core, &caret, 0, column)
}

fn caret_in_cell(
    core: &DocumentCore,
    template: &NativeTextPosition,
    row: u16,
    column: u16,
) -> Result<NativeTextSelection, NativeHostError> {
    let table = table_of(core, template)?;
    let index = table
        .cell_index_at(row, column)
        .ok_or_else(|| invalid("the edited table has no such cell"))?;
    caret_at_cell_start(core, template, index)
}

fn caret_at_cell_start(
    core: &DocumentCore,
    template: &NativeTextPosition,
    index: usize,
) -> Result<NativeTextSelection, NativeHostError> {
    let table = table_of(core, template)?;
    position_in_cell(core, template, table, index)
        .map(collapsed)
        .ok_or_else(|| invalid("the edited cell has no caret position"))
}

fn require_rectangle(selected: &SelectedCells) -> Result<(), NativeHostError> {
    if selected.rectangular {
        return Ok(());
    }
    Err(NativeHostError::Unsupported(
        "this command requires a rectangular cell selection".into(),
    ))
}

fn check_formula(formula: &str, format: &str) -> Result<(), NativeHostError> {
    let invalid_line = |value: &str| value.trim().is_empty() || value.chars().any(char::is_control);
    if formula.len() > MAX_FORMULA_BYTES || invalid_line(formula) {
        return Err(invalid("a formula must be one line within its size limit"));
    }
    if format.len() > 16 || invalid_line(format) {
        return Err(invalid("invalid formula result format"));
    }
    Ok(())
}

fn decode<T: serde::de::DeserializeOwned>(result: &str) -> Result<T, NativeHostError> {
    serde_json::from_str(result).map_err(|_| invalid("invalid table edit result"))
}

fn narrow(value: usize) -> Result<u32, NativeHostError> {
    value
        .try_into()
        .map_err(|_| invalid("table address is out of range"))
}

fn collapsed(position: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
