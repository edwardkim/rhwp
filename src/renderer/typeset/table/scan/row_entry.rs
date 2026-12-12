//! 일반 행 분할 진입 Query. 주석 행 컷과 분할 가능성·패딩을 조회하며 수용/이월은 부모 소유다.

use super::row::RowScanQuery;
use super::RowBlockQuery;
use crate::model::provenance::LayoutCompatibilityProfile;
use crate::model::style::{BorderLineType, CenterLine, HeadType};
use crate::model::table::{Cell, Table};
use crate::renderer::layout::table_layout::RowCutResult;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::typeset::{is_synthetic_line_seg, para_has_visible_text};

pub(in crate::renderer::typeset) struct RowEntryQuery<'a> {
    pub(in crate::renderer::typeset) row: &'a RowScanQuery<'a>,
    pub(in crate::renderer::typeset) row_start_cut: &'a [usize],
}

pub(in crate::renderer::typeset) struct TerminalNoteProbe {
    pub(in crate::renderer::typeset) remaining_band: f64,
    pub(in crate::renderer::typeset) source_cut: RowCutResult,
    pub(in crate::renderer::typeset) visible_height: f64,
}

pub(in crate::renderer::typeset) struct RowSplitGate {
    pub(in crate::renderer::typeset) native_short_parent_child_splittable: bool,
    pub(in crate::renderer::typeset) splittable: bool,
}

/// 안내문 오른쪽에 빈 칸을 남긴 경우도 좌우와 아래의 괘선·채움이 없으면
/// 한 줄의 물리 경계를 공유한다. 실제 수용은 빈 칸의 글줄과 안 여백까지
/// 포함한 행 전체의 컷과 표시 높이로 결정한다.
fn terminal_note_cells(table: &Table, row: usize, styles: &ResolvedStyleSet) -> bool {
    let mut cells = table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row);
    let Some(note) = cells.next() else {
        return false;
    };
    if note.row_span != 1
        || note.col != 0
        || note.col_span == 0
        || note.paragraphs.is_empty()
        || !note.paragraphs.iter().all(|paragraph| {
            paragraph.controls.is_empty()
                && para_has_visible_text(paragraph)
                && paragraph
                    .line_segs
                    .iter()
                    .filter(|seg| !is_synthetic_line_seg(seg))
                    .count()
                    == 1
        })
    {
        return false;
    }
    if note.col_span == table.col_count {
        return cells.next().is_none();
    }
    let open_below = |cell: &Cell| {
        cell.border_fill_id
            .checked_sub(1)
            .and_then(|i| styles.border_styles.get(usize::from(i)))
            .is_some_and(|style| {
                [0, 1, 3]
                    .iter()
                    .all(|&side| style.borders[side].line_type == BorderLineType::None)
                    && style.fill_color.is_none()
                    && style.image_fill.is_none()
                    && style.pattern.is_none()
                    && style.gradient.is_none()
                    && style.diagonal_attr & 0xfc == 0
                    && style.center_line == CenterLine::None
            })
    };
    if !open_below(note) {
        return false;
    }
    let mut next_col = note.col_span;
    for cell in cells {
        let [empty] = cell.paragraphs.as_slice() else {
            return false;
        };
        if cell.row_span != 1
            || cell.col != next_col
            || cell.col_span == 0
            || !empty.text.is_empty()
            || !empty.controls.is_empty()
            || !matches!(empty.line_segs.as_slice(), [line] if !is_synthetic_line_seg(line))
            || styles
                .para_styles
                .get(usize::from(empty.para_shape_id))
                .is_none_or(|p| p.head_type != HeadType::None)
            || !open_below(cell)
        {
            return false;
        }
        let Some(end) = next_col.checked_add(cell.col_span) else {
            return false;
        };
        next_col = end;
    }
    next_col == table.col_count
}

impl RowEntryQuery<'_> {
    pub(in crate::renderer::typeset) fn terminal_note_shape(
        &self,
        strict_painted_bottom_fit: bool,
        row_count: usize,
    ) -> bool {
        let Self { row, row_start_cut } = *self;
        let RowScanQuery {
            rows,
            r,
            cursor_row,
            ..
        } = *row;
        let RowBlockQuery {
            mt,
            table,
            rowspan_touched,
            ..
        } = *rows;
        !strict_painted_bottom_fit
            && mt.allows_row_break_split()
            && r > cursor_row
            && r + 1 == row_count
            && row_start_cut.is_empty()
            && !rowspan_touched[r]
            && terminal_note_cells(table, r, rows.styles)
    }

    /// 형상 guard 안에서만 실행한다. 남은 예산이 0이어도 원본처럼 컷을 먼저 조회한다.
    pub(in crate::renderer::typeset) fn terminal_note_probe(
        &self,
        avail_for_rows: f64,
        consumed: f64,
        cs_before: f64,
    ) -> TerminalNoteProbe {
        let Self { row, row_start_cut } = *self;
        let RowScanQuery { rows, r, .. } = *row;
        let RowBlockQuery {
            layout_engine,
            table,
            styles,
            ..
        } = *rows;
        let remaining_band = (avail_for_rows - consumed - cs_before).max(0.0);
        let source_cut =
            layout_engine.advance_row_cut(table, r, row_start_cut, remaining_band, styles);
        let visible_height = layout_engine.row_cut_content_height(
            table,
            r,
            row_start_cut,
            &source_cut.end_cut,
            styles,
        );

        TerminalNoteProbe {
            remaining_band,
            source_cut,
            visible_height,
        }
    }

    /// native child 조회는 can_intra_split보다 먼저 실행하는 기존 순서를 보존한다.
    /// `intra_row_cut_here` 는 [#7288] «쪽 경계에서» 가 이 자리의 행 내부 컷을 허용하는지다.
    /// 값 0 «나누지 않음» 표의 원자 규칙은 호출처가 판정해 넘긴다.
    pub(in crate::renderer::typeset) fn split_gate(
        &self,
        can_intra_split: bool,
        intra_row_cut_here: bool,
        physical_minimum_splittable: bool,
    ) -> RowSplitGate {
        let RowScanQuery { rows, r, .. } = *self.row;
        let RowBlockQuery {
            layout_engine,
            mt,
            table,
            styles,
            ..
        } = *rows;
        let native_short_parent_child_splittable =
            layout_engine.native_short_parent_child_row_is_fragmentable(table, r, styles);
        // A saved line can own several distinct floating picture units even
        // though the text-line inventory has only one line. Use the same
        // authenticated source plan consumed by measurement and actual paint.
        let stored_picture_cell_splittable = table.col_count == 1
            && r + 1 == table.row_count as usize
            && table.cells.iter().any(|cell| {
                cell.row as usize == r
                    && layout_engine
                        .stored_partitioned_picture_cell_is_fragmentable(cell, table, styles)
            });
        let independent_child = layout_engine
            .reflow_unrestricted_table_flow(table, styles)
            .is_some_and(|flow| flow.child_splittable)
            && layout_engine
                .reflow_unrestricted_fragment_frame(table, self.row_start_cut, &[], styles)
                .is_some();
        let splittable = can_intra_split
            && (intra_row_cut_here || independent_child)
            && (mt.is_row_splittable(r)
                || independent_child
                || physical_minimum_splittable
                || native_short_parent_child_splittable
                || stored_picture_cell_splittable
                || layout_engine.stored_single_line_row_is_fragmentable(table, r, styles));

        RowSplitGate {
            native_short_parent_child_splittable,
            splittable,
        }
    }

    pub(in crate::renderer::typeset) fn padding(&self) -> f64 {
        let Self { row, row_start_cut } = *self;
        let RowScanQuery { rows, r, .. } = *row;
        let RowBlockQuery {
            layout_engine,
            mt,
            table,
            styles,
            ..
        } = *rows;
        if layout_engine
            .reflow_unrestricted_fragment_frame(table, row_start_cut, &[], styles)
            .is_some()
        {
            return 0.0;
        }
        if mt.allows_row_break_split() {
            layout_engine.row_remaining_visible_padding_height(table, r, row_start_cut, styles)
        } else {
            mt.max_padding_for_row(r)
        }
    }

    pub(in crate::renderer::typeset) fn native_reset_tail(
        &self,
        profile: &LayoutCompatibilityProfile,
    ) -> bool {
        let Self { row, row_start_cut } = *self;
        let RowScanQuery {
            rows,
            r,
            cursor_row,
            ..
        } = *row;
        let RowBlockQuery {
            layout_engine,
            mt,
            table,
            styles,
            ..
        } = *rows;
        profile.hwp5_stored_pagination_layout()
            && !table.common.treat_as_char
            && mt.allows_row_break_split()
            && r > cursor_row
            && row_start_cut.is_empty()
            && layout_engine.row_block_has_internal_hard_break(table, r, r + 1, styles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::{LineSeg, Paragraph};
    use crate::renderer::style_resolver::{ResolvedBorderStyle, ResolvedParaStyle};

    #[test]
    fn terminal_note_accepts_only_unpainted_trailing_blank_cells() {
        let cell = |col: u16, col_span: u16, text: &str| Cell {
            row: 1,
            col,
            col_span,
            row_span: 1,
            border_fill_id: col + 1,
            paragraphs: vec![Paragraph {
                text: text.to_owned(),
                line_segs: vec![LineSeg {
                    line_height: 1000,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut table = Table {
            row_count: 2,
            col_count: 3,
            cells: vec![cell(0, 2, "안내"), cell(2, 1, "")],
            ..Default::default()
        };
        let mut style = ResolvedBorderStyle::default();
        for side in [0, 1, 3] {
            style.borders[side].line_type = BorderLineType::None;
        }
        let mut styles = ResolvedStyleSet {
            border_styles: vec![style; 3],
            para_styles: vec![ResolvedParaStyle::default()],
            ..Default::default()
        };
        assert!(terminal_note_cells(&table, 1, &styles));
        styles.border_styles[2].borders[3].line_type = BorderLineType::Solid;
        assert!(!terminal_note_cells(&table, 1, &styles));
        styles.border_styles[2].borders[3].line_type = BorderLineType::None;
        table.cells[1].paragraphs[0].text.push('값');
        assert!(!terminal_note_cells(&table, 1, &styles));
        table.cells.pop();
        assert!(!terminal_note_cells(&table, 1, &styles));
        table.cells[0].col_span = 3;
        assert!(terminal_note_cells(&table, 1, &styles));
    }
}
