//! 부동 개체의 흐름 예약과 실제 배치가 함께 쓰는 프레임.

mod column_frame;
mod column_ole;
mod computed_host_origin;
mod first_line;
mod nested_wrap_flow;
mod split_host;
pub(crate) use split_host::stored_host_line_below_table;
mod visible_host_successor;
pub use column_frame::StoredColumnFrame;
pub use first_line::FloatPushedFirstLine;
pub(crate) use nested_wrap_flow::stored_nested_wrap_anchor_height_hu;
pub(crate) use visible_host_successor::shared_spacing as stored_visible_host_successor_spacing;
pub(crate) mod restarted_tac;
mod stored_column_spacing;
mod stored_float_rows;
mod stored_nested_host;
mod stored_opening_row_frame;
mod stored_row_grid;
mod stored_rowspan_frame;
pub(crate) use stored_rowspan_frame::{
    closed_sparse_text_rows, mark_stored_row_owners, solve_sparse_text_rows, sparse_text_rows,
    sparse_text_rows_at_height, SparseTextRows,
};
mod stored_table_source;
pub(crate) use column_ole::column_ole_placement;
pub(crate) use stored_float_rows::{owns_embedded_float_bands, stored_float_row_span_hu};
pub(crate) use stored_nested_host::{stored_nested_host_content_bottom, stored_nested_host_frame};
pub(crate) use stored_opening_row_frame::{stored_plain_opening_row_frame, StoredOpeningRowFrame};
pub(crate) use stored_table_source::unchanged_split_source;
pub(crate) use stored_table_source::{
    stored_complete_table_source_is_current, stored_line_origins_are_current,
    stored_plain_table_source_is_current, stored_row_content_is_current,
};
mod overlay_outer_frame;
pub(crate) use overlay_outer_frame::overlay_table_outer_margin_left_hu;
pub(in crate::renderer) use stored_column_spacing::source_line_position;
pub use stored_column_spacing::StoredColumnTopSpacing;
pub(crate) use stored_column_spacing::{
    edited_column_top_spacing_before, stored_column_top_spacing_before,
};

mod stored_picture_stack;
pub(crate) use stored_picture_stack::{
    picture_after_opening_stack, stored_picture_stack_before_host,
};

mod picture_box;
pub(crate) use picture_box::ParagraphPictureBand;
mod stored_cell_flow_picture;
pub(crate) use picture_box::{
    paragraph_picture_band, picture_host_follows_cell_content, picture_outer_box,
};
pub(crate) use stored_cell_flow_picture::{
    stored_cell_flow_picture_extent, stored_cell_flow_picture_frame, StoredCellFlowPictureFrame,
};
mod reflow_block_cell;
mod reflow_block_lines;
pub(crate) use reflow_block_lines::{
    reflow_block_cell_flow_in_width, reflow_block_cell_flow_in_width_with_storage,
    reflow_block_cell_flow_with_composed, reflow_block_cell_flow_with_composed_with_storage,
};
mod stored_closed_cell_frame;
pub(crate) use reflow_block_cell::{
    has_reflow_block_cell_host, reflow_block_cell_flow, reflow_external_table_flow,
    reflow_external_table_flow_with_storage, reflow_host_line_height,
    supports_reflow_external_table_frame, ReflowBlockCellFlow, ReflowBlockOrigin,
    ReflowExternalTableFlow,
};
pub(crate) use stored_closed_cell_frame::stored_table_between_text_lines;
pub(crate) mod stored_empty_host_frame;
mod stored_nested_before_host;
mod stored_nested_closing_host;
mod stored_nested_terminal_line;
mod stored_padded_line;
mod stored_row_picture_frame;
pub(crate) use stored_nested_before_host::{
    inline_pictures_follow_table, stored_nested_before_host_placement,
    stored_opening_table_before_blank_host_frame, stored_opening_table_before_host_frame,
    stored_table_before_host_frame, stored_table_before_page_closing_host_frame,
    stored_visible_table_before_host_frame,
};
pub(crate) use stored_nested_closing_host::stored_nested_host_closes_after_previous_line;
pub(crate) use stored_nested_terminal_line::stored_nested_terminal_host_line_height_hu;
pub(crate) use stored_row_picture_frame::{
    stored_captioned_picture_row_heights, stored_picture_only_cell_height_hu,
};
mod stored_cut_outer_frame;
mod stored_header_frame;
pub(crate) use stored_cut_outer_frame::stored_hwpx_cut_owns_outer_frame;
pub(crate) use stored_header_frame::{
    stored_independent_table_frame_host, stored_repeated_header_rowbreak_outer_frame,
    stored_rowbreak_fragment_opens_outer_top, stored_rowbreak_opening_uses_host_budget,
    stored_rowbreak_outer_frame_host, stored_whole_header_next_page_placement,
};
mod stored_span_opening;
pub(crate) use stored_span_opening::{
    stored_span_opening_frame, stored_span_opening_rows, StoredSpanOpeningFrame,
};
mod stored_span_content_frame;
pub(crate) use stored_span_content_frame::stored_continuous_span_prefixes_hu;
mod overlay_anchor;
mod picture_anchor;
mod square_lane;
pub(crate) use overlay_anchor::overlay_anchor_line_offset_hu;
pub(crate) use picture_anchor::stored_picture_anchor_delta;
pub(crate) use square_lane::{
    flanking_successor_host_advance_hu, square_successor_starts_beside_table,
    stored_empty_square_side_lane_offset_hu, stored_line_lane_probe,
    stored_rows_flank_square_table, StoredLineLaneProbe,
};
mod stored_text_page_frame;
mod unstored_float_stack;
pub(crate) use stored_text_page_frame::{stored_text_page_frame, StoredTextPageFrame};

use std::ops::Range;

use crate::model::control::Control;
use crate::model::image::Picture;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{
    CommonObjAttr, HorzAlign, HorzRelTo, ShapeObject, TextFlow, TextWrap, VertAlign, VertRelTo,
};
use crate::model::style::Alignment;
use crate::model::table::{Table, TablePageBreak};
use crate::model::HwpUnit;

use super::hwpunit_to_px;
use super::layout::picture_flow_frame_size_hu;
use super::layout_frame::{FrameExclusion, FrameExclusionPolicy, LayoutFrame};
use super::page_layout::LayoutRect;

mod stored_editor_tail_frame;
pub(crate) use stored_editor_tail_frame::{stored_editor_tail_frame, StoredEditorTailFrame};

mod stored_square_top_band;
pub(crate) use stored_square_top_band::{
    stored_empty_line_has_closed_source_box, stored_square_top_band, table_reserved_height_hu,
};

/// 다음 저장 줄이 증명한 호스트 줄 상자의 끝이다.
/// 줄간격은 다음 원점을 증명하지만 현재 줄 상자에는 포함하지 않는다.
/// 별도 개체의 바깥여백은 이 저장 텍스트 축을 이동시킬 수 없다.
/// 호출자가 확정한 저장/배치 경로에서 측정과 paint가 같은 값을 소비한다.
pub(crate) fn stored_host_line_end_hu(
    para: &Paragraph,
    next_para: Option<&Paragraph>,
) -> Option<i32> {
    let first = para.line_segs.first()?;
    let next = next_para?.line_segs.first()?;
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let end = first.vertical_pos.saturating_add(first.line_height);
    (first.tag & synthetic == 0
        && next.tag & synthetic == 0
        && next.vertical_pos == end.saturating_add(first.line_spacing))
    .then_some(end)
}

/// Required box for saved text in a cell. The declaration already owns its
/// padding when the saved line box fills it; otherwise actual text plus active
/// padding must fit, independently of the number of rows in the table.
pub(crate) fn stored_text_cell_required_height(content: f64, declared: f64, padding: f64) -> f64 {
    // 높이가 없는 셀 선언은 안 여백을 담은 물리 상자를 입증하지 못한다.
    // 작은 저장 글줄도 유효한 점유이므로 양수 프레임의 허용치로 여백을 생략하지 않는다.
    if declared <= 0.0
        || content > declared + 1.5
        || (content + 0.5 < declared && content + padding > declared)
    {
        content + padding
    } else {
        content
    }
}

/// 저장 텍스트 줄과 그 줄 안의 수식은 셀 전체 프레임이 아니라 줄의 점유다.
/// 실제 문자가 있는 줄은 활성 안 여백도 수용해야 한다. 그림·자식 표의 저장
/// 줄과 빈 셀은 별도의 물리 프레임 계약을 유지한다.
pub(crate) fn stored_text_line_cell_minimum(
    cell: &crate::model::table::Cell,
    content: f64,
    padding: f64,
) -> Option<f64> {
    if cell.dirty_flag
        || !cell
            .paragraphs
            .iter()
            .any(|paragraph| !paragraph.text.is_empty())
        || cell.paragraphs.iter().any(|paragraph| {
            paragraph.stored_text_partition_is_dirty()
                || paragraph.cell_format_vpos_dirty
                || paragraph.controls.iter().any(|control| {
                    !matches!(control, Control::Equation(equation) if equation.common.treat_as_char)
                        && !super::cell_control_is_text_metadata(control)
                })
                || paragraph.line_segs.is_empty()
                || paragraph.line_segs.iter().any(|line| {
                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                        || line.line_height <= 0
                })
        })
    {
        return None;
    }
    Some(content + padding)
}

/// A natural, progressing saved text frame closes at its last line's ink
/// plus active padding. The final line spacing advances a successor outside
/// this closed cell; it is not another line or a physical blank band.
pub(crate) fn stored_plain_closed_cell_ink_height(
    cell: &crate::model::table::Cell,
    table: &Table,
) -> Option<i32> {
    let ink_end = stored_plain_cell_ink_height(cell)?;
    let padding = cell.effective_vertical_padding_hu(&table.padding);
    let padded_end = i64::from(ink_end) + i64::from(padding);
    // 한 칸짜리 인라인 표는 셀 선언이 더 작아도 표 자체의 선언과
    // 마지막 저장 줄의 끝이 같은 본체를 독립적으로 나타낼 수 있다.
    // 글자처럼 취급하는 표는 쪽에서 나뉘지 않으므로 쪽 나눔 속성은 이 판정과 무관하다.
    let closes_table = table.common.treat_as_char
        && table.row_count == 1
        && table.col_count == 1
        && table.cells.len() == 1
        && cell.height < table.common.height
        && padded_end == i64::from(table.common.height);
    // #10522 146쪽: 행 분할 병합 칸의 마지막 빈 문단도 저장된 한 줄이다.
    // 선언 셀 높이가 짧아도 앞줄 전진과 빈 줄 원점이 정확히 이어지면 실제
    // 끝과 여백까지 수용한다. 중간 공백이나 임의의 행 확장은 여기에 들지 않는다.
    let closes_terminal_empty_line = cell.row_span > 1
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && padded_end > i64::from(cell.height)
        && cell
            .paragraphs
            .split_last()
            .is_some_and(|(last, preceding)| {
                last.text.is_empty()
                    && matches!(last.line_segs.as_slice(), [line] if preceding.last()
                    .and_then(|paragraph| paragraph.line_segs.last())
                    .is_some_and(|previous| previous.vertical_pos
                        .checked_add(previous.line_height)
                        .and_then(|end| end.checked_add(previous.line_spacing))
                        == Some(line.vertical_pos)))
            });
    ((padded_end - i64::from(cell.height)).abs() <= 1 || closes_table || closes_terminal_empty_line)
        .then_some(ink_end)
        .or_else(|| stored_padded_line::closed_content_height_hu(cell, padding))
}

/// Complete original line boxes, including intentional empty lines, in one
/// natural cell frame. Its last advance does not enlarge the closing ink box.
pub(crate) fn stored_plain_cell_ink_height(cell: &crate::model::table::Cell) -> Option<i32> {
    stored_plain_cell_ink_height_from(cell, 0)
}

/// 시작 위치를 독립적으로 확인한 저장 줄 사다리의 원본 좌표계 끝.
pub(super) fn stored_plain_cell_ink_height_from(
    cell: &crate::model::table::Cell,
    first_origin: i32,
) -> Option<i32> {
    stored_plain_cell_ink_height_with_empty_lines(cell, first_origin, false)
}

/// 행을 닫을 때 한 단 정의 등 글줄을 추가하지 않는 메타데이터를 보존한다.
pub(super) fn stored_text_cell_ink_height_from(
    cell: &crate::model::table::Cell,
    first_origin: i32,
) -> Option<i32> {
    use crate::model::{control::Control, paragraph::ColumnBreakType};
    stored_cell_ink_height_with_controls(cell, first_origin, false, |para, first| {
        // HWPX의 첫 한 단 정의에도 MultiColumn이 붙는다. 실제 단·쪽 나눔과
        // 다단, 후속 문단에서의 단 재설정은 이 줄의 닫힘 근거가 아니다.
        let initial_column = first
            && para.column_type == ColumnBreakType::MultiColumn
            && para.controls.iter().any(
                |control| matches!(control, Control::ColumnDef(column) if column.column_count == 1),
            );
        ((para.column_type == ColumnBreakType::None || initial_column)
            && super::cell_paragraph_has_only_text_metadata(para))
        .then_some(0)
    })
}

fn stored_plain_cell_ink_height_with_empty_lines(
    cell: &crate::model::table::Cell,
    first_origin: i32,
    allow_compact_empty_lines: bool,
) -> Option<i32> {
    stored_cell_ink_height(cell, first_origin, allow_compact_empty_lines, |para| {
        para.controls.is_empty().then_some(0)
    })
}

fn stored_cell_ink_height(
    cell: &crate::model::table::Cell,
    first_origin: i32,
    allow_compact_empty_lines: bool,
    control_end: impl Fn(&Paragraph) -> Option<i32>,
) -> Option<i32> {
    stored_cell_ink_height_with_controls(
        cell,
        first_origin,
        allow_compact_empty_lines,
        |para, _| {
            if para.column_type != crate::model::paragraph::ColumnBreakType::None {
                return None;
            }
            control_end(para)
        },
    )
}

fn stored_cell_ink_height_with_controls(
    cell: &crate::model::table::Cell,
    first_origin: i32,
    allow_compact_empty_lines: bool,
    control_end: impl Fn(&Paragraph, bool) -> Option<i32>,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    if cell.dirty_flag || cell.text_direction != 0 || cell.height >= 0x8000_0000 {
        return None;
    }
    let mut ink_end = 0_i32;
    let mut next_origin = 0_i32;
    let mut exact_successor = false;
    let mut first = true;
    for para in &cell.paragraphs {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return None;
        }
        ink_end = ink_end.max(control_end(para, first)?);
        for line in &para.line_segs {
            let compact_empty_line = allow_compact_empty_lines
                && line.line_spacing < 0
                && para.text.is_empty()
                && para.line_segs.len() == 1;
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || (line.line_spacing < 0 && !compact_empty_line)
                || line.vertical_pos < next_origin
                || (exact_successor && line.vertical_pos != next_origin)
                || (first && line.vertical_pos != first_origin)
            {
                return None;
            }
            let line_end = line.vertical_pos.checked_add(line.line_height)?;
            ink_end = ink_end.max(line_end);
            next_origin = line_end;
            exact_successor = compact_empty_line;
            if compact_empty_line {
                // 한컴은 빈 저장 줄에만 줄 높이보다 짧은 전진을 기록한다.
                // 다음 저장 줄이 바로 그 전진으로 시작할 때 겹침을 인정한다.
                next_origin = line_end.checked_add(line.line_spacing)?;
                if next_origin <= line.vertical_pos {
                    return None;
                }
            }
            first = false;
        }
    }
    (!first && !exact_successor).then_some(ink_end)
}

/// Every saved row closes at the same declared horizontal table boundary.
/// A nested table may extend beyond its parent's content area; shrinking a
/// complete source grid invalidates its line metrics and cell boundaries.
/// 호출자는 실제 표의 재조판 여부를 확인한다. 다른 문단의 편집 여부는
/// 이 표의 완전한 열 구획을 무효화하는 근거가 아니다.
pub(crate) fn stored_complete_column_frame(table: &Table) -> bool {
    complete_declared_column_grid(table)
        && table.cells.iter().all(|cell| {
            cell.paragraphs
                .iter()
                .all(|paragraph| !super::para_has_no_stored_line_segs(paragraph))
        })
}

/// 원본 셀의 열 소속과 선언 폭이 모든 행에서 같은 그리드를 닫는가.
/// 글줄 캐시는 문자 배치의 근거이며, 그 결측은 원본 열 너비를 축소할 명령이 아니다.
/// 저장 글줄까지 필요한 세로 프레임 소비자는 위의 별도 인증을 유지한다.
pub(crate) fn complete_declared_column_grid(table: &Table) -> bool {
    let cols = usize::from(table.col_count);
    source_row_widths(table).is_some_and(|widths| {
        widths.iter().all(|width| {
            *width + table.inner_cell_spacing_hu(cols) + i64::from(table.outer_cell_spacing_hu())
                == i64::from(table.common.width)
        })
    })
}

/// 고치지 않은 원본 셀이 모든 행과 열을 한 번씩 소유할 때 행마다의 선언 폭 합.
/// 행마다 합이 달라도 열 너비는 원본이 정한 값이다.
pub(crate) fn source_row_widths(table: &Table) -> Option<Vec<i64>> {
    let rows = usize::from(table.row_count);
    let cols = usize::from(table.col_count);
    if rows == 0 || cols == 0 || table.common.width == 0 {
        return None;
    }
    let mut widths = vec![0_i64; rows];
    let mut ownership = vec![vec![false; cols]; rows];
    for cell in &table.cells {
        let r = usize::from(cell.row);
        let c = usize::from(cell.col);
        let rs = usize::from(cell.row_span);
        let cs = usize::from(cell.col_span);
        if rs == 0
            || cs == 0
            || r + rs > rows
            || c + cs > cols
            || cell.dirty_flag
            || cell.paragraphs.is_empty()
            || cell
                .paragraphs
                .iter()
                .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        {
            return None;
        }
        for row in r..r + rs {
            if ownership[row][c..c + cs].iter().any(|owned| *owned) {
                return None;
            }
            ownership[row][c..c + cs].fill(true);
            widths[row] +=
                i64::from(cell.width) - i64::from(table.cell_spacing) * cs.saturating_sub(1) as i64;
        }
    }
    ownership
        .iter()
        .all(|row| row.iter().all(|owned| *owned))
        .then_some(widths)
}

/// A rewinding successor can close a terminal table fragment independently of
/// measured text. Its source origin must equal the original suffix row boxes,
/// repeated leading headers and outer margins. The preceding fragment cannot
/// consume those rows even when its current page has spare content capacity.
pub(crate) fn stored_table_terminal_suffix_start(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
) -> Option<usize> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    if !host.text.is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.column_type != ColumnBreakType::None
        || successor.column_type != ColumnBreakType::None
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_rel_to != VertRelTo::Para
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !table.repeat_header
        || !stored_complete_column_frame(table)
    {
        return None;
    }
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    if anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || next.vertical_pos <= 0
        || next.vertical_pos >= anchor.vertical_pos
    {
        return None;
    }
    let headers = table.leading_header_rows();
    if headers.is_empty() {
        return None;
    }
    stored_suffix_at_line(table, next, &headers)
}

/// 원본 끝 조각의 행 상자와 여백이 다음 저장 줄의 원점을 정확히 닫는지 확인한다.
/// 호출자는 먼저 저장 그리드와 반복하는 제목 행의 소유를 확인한다.
fn stored_suffix_at_line(
    table: &Table,
    next: &crate::model::paragraph::LineSeg,
    headers: &[usize],
) -> Option<usize> {
    let rows = usize::from(table.row_count);
    let mut heights = vec![0_i64; rows];
    for cell in &table.cells {
        if cell.row_span == 1 && cell.height < 0x8000_0000 {
            let row = usize::from(cell.row);
            heights[row] = heights[row].max(i64::from(cell.height));
        }
    }
    if headers.iter().any(|&row| heights[row] <= 0) {
        return None;
    }
    let spacing = i64::from(table.cell_spacing);
    let repeated = headers
        .iter()
        .map(|&row| heights[row] + spacing)
        .sum::<i64>();
    // 조각의 실제 점유와 같이 행 사이 간격과 양 끝의 빈 띠를 구분한다.
    let mut suffix = repeated
        + i64::from(table.outer_cell_spacing_hu())
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    for row in (headers.len()..rows).rev() {
        if heights[row] <= 0 {
            return None;
        }
        suffix += heights[row];
        if row + 1 < rows {
            suffix += spacing;
        }
        // Source values are integer HWP units; no pixel fit tolerance is used.
        if suffix == i64::from(next.vertical_pos) {
            return Some(row);
        }
        if suffix > i64::from(next.vertical_pos) {
            break;
        }
    }
    None
}

/// 같은 문단의 둘째 줄이 다음 쪽의 표 꼬리 바로 아래에서 시작하는 저장 경계.
pub(crate) fn same_host_rowbreak_suffix_start(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
) -> Option<usize> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [head, tail] = host.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    if !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.column_type != ColumnBreakType::None
        || successor.column_type != ColumnBreakType::None
        || !successor.controls.is_empty()
        || [host, successor]
            .iter()
            .any(|para| para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty)
        || [head, tail, next].iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0
        })
        || tail.text_start == 0
        || tail.vertical_pos <= 0
        || tail.vertical_pos >= head.vertical_pos
        || tail
            .vertical_pos
            .checked_add(tail.line_height)?
            .checked_add(tail.line_spacing)?
            != next.vertical_pos
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.allow_overlap
        || table.common.size_protect
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || !table.leading_header_rows().is_empty()
        || !stored_complete_column_frame(table)
    {
        return None;
    }
    let tail_char = host
        .char_offsets
        .partition_point(|&position| position < tail.text_start);
    if !host
        .text
        .chars()
        .skip(tail_char)
        .any(|ch| !ch.is_whitespace())
    {
        return None;
    }
    let heights = table.get_raw_row_heights();
    if heights
        .iter()
        .any(|&height| height == 0 || height > i32::MAX as u32)
    {
        return None;
    }
    // 07612 p155: 2764HU = 1241 + 1241 + 141 + 141. 양쪽 수치는
    // 원본 칸과 호스트가 기록한 값이며 같은 범위를 다음 본문 줄도 확인한다.
    let mut suffix = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    for (row, &height) in heights.iter().enumerate().skip(1).rev() {
        suffix += i64::from(height);
        if row + 1 < heights.len() {
            suffix += i64::from(table.cell_spacing);
        }
        if suffix == i64::from(tail.vertical_pos) {
            return Some(row);
        }
        if suffix > i64::from(tail.vertical_pos) {
            break;
        }
    }
    None
}

mod topbottom_stack;
pub(crate) use topbottom_stack::cell_text_host_topbottom_stack;
mod empty_successor;
pub(crate) use empty_successor::StoredEmptySuccessorGeometry;
pub(crate) use empty_successor::{
    stored_empty_host_line_after_band, stored_empty_successor_advance,
    stored_empty_successor_geometry, stored_lines_fit_above_empty_host_table,
};

/// Inline picture ink can contain subsequent empty lines through signed saved
/// spacing. A closed source boundary owns advance independently of picture ink.
pub(crate) fn stored_inline_picture_successor_advance(
    current: &Paragraph,
    next: &Paragraph,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let [Control::Picture(picture)] = current.controls.as_slice() else {
        return None;
    };
    let [line] = current.line_segs.as_slice() else {
        return None;
    };
    let successor = next.line_segs.first()?;
    let height = i64::from(picture.common.height)
        + i64::from(picture.common.margin.top)
        + i64::from(picture.common.margin.bottom);
    if !picture.common.treat_as_char
        || picture.caption.is_some()
        || !current.text.trim().is_empty()
        || !next.controls.is_empty()
        || current.stored_text_partition_is_dirty()
        || next.stored_text_partition_is_dirty()
        || current.cell_format_vpos_dirty
        || next.cell_format_vpos_dirty
        || (line.tag | successor.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_spacing >= 0
        || i64::from(line.line_height) != height
    {
        return None;
    }
    let after = styles
        .para_styles
        .get(current.para_shape_id as usize)?
        .spacing_after;
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let advance = i64::from(line.line_height) + i64::from(line.line_spacing);
    let delta = i64::from(successor.vertical_pos) - i64::from(line.vertical_pos);
    (advance >= 0 && delta == advance + i64::from(super::px_to_hwpunit(after + before, dpi)))
        .then_some(hwpunit_to_px(advance as i32, dpi) + after)
}

/// A complete stored row grid closes at the declared table boundary. In this
/// contract the saved line origins (including paragraph-before) and padding
/// own the row boxes; auxiliary cell heights must not move the surplus into
/// the last row. A reset, edited line, merged row or unclosed grid cannot use
/// this certificate. Callers additionally exclude reflowed/edit-session tables.
pub(crate) fn stored_complete_row_frame_heights(
    table: &Table,
    styles: &super::style_resolver::ResolvedStyleSet,
    stored_picture_layout: bool,
    hwpx_stored_layout: bool,
) -> Option<Vec<i32>> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};

    if let Some(rows) = stored_captioned_picture_row_heights(table) {
        return Some(rows.into());
    }
    if let Some(height) = stored_row_picture_frame::stored_pushed_line_row_height(table) {
        return Some(vec![height]);
    }
    if table.cells.iter().any(|cell| cell.row_span > 1) {
        return stored_rowspan_frame::closed_row_heights(table)
            .or_else(|| stored_rowspan_frame::closed_sparse_text_rows(table))
            .or_else(|| {
                stored_picture_layout
                    .then(|| stored_rowspan_frame::closed_picture_row_heights(table, styles))
                    .flatten()
            });
    }
    let row_count = usize::from(table.row_count);
    if hwpx_stored_layout && row_count == 1 {
        return stored_hwpx_inline_row_height(table).map(|height| vec![height]);
    }
    if row_count < 2 || table.common.height > i32::MAX as u32 {
        return None;
    }
    let mut rows = vec![0_i32; row_count];
    let mut constrained_rows = vec![0_i32; row_count];
    let mut declarations_valid = true;
    let mut nonnegative_spacing = true;
    let mut has_anchored_picture = false;
    let mut columns = vec![0_usize; row_count];
    for cell in &table.cells {
        let row = usize::from(cell.row);
        if row >= row_count
            || cell.row_span != 1
            || cell.dirty_flag
            || cell.text_direction != 0
            || cell.paragraphs.is_empty()
        {
            return None;
        }
        let padding = cell.effective_padding(&table.padding);
        if padding.top < 0 || padding.bottom < 0 {
            return None;
        }
        let picture_band = table
            .common
            .treat_as_char
            .then(|| stored_picture_only_cell_height_hu(cell))
            .flatten();
        let mut last_end = None;
        for (index, para) in cell.paragraphs.iter().enumerate() {
            if para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || super::para_has_no_stored_line_segs(para)
            {
                return None;
            }
            let line_owns_content = if para.controls.is_empty() {
                para.column_type == ColumnBreakType::None
            } else {
                picture_band.is_some()
                    || stored_row_picture_frame::controls_preserve_stored_picture_lines(para)
                    // 한 단짜리 단 정의는 줄을 옮기지 않으므로 글만 있는 문단과 같다.
                    || para.controls.iter().all(|control| {
                        matches!(control, crate::model::control::Control::ColumnDef(def)
                            if def.column_count <= 1)
                    })
            };
            for line in &para.line_segs {
                if line.vertical_pos < 0
                    || line.line_height <= 0
                    || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || last_end.is_some_and(|end| line.vertical_pos < end)
                {
                    return None;
                }
                nonnegative_spacing &= line.line_spacing >= 0;
                last_end = Some(line.vertical_pos.checked_add(line.line_height)?);
            }
            // 뒤 저장 줄이 그림 아래에서 시작하면 그 전진에 그림이 이미 들어 있다.
            // 그림과 겹치거나 되감긴 줄은 다음 반복에서 이 프레임을 무효화한다.
            if !line_owns_content {
                if !stored_picture_layout || !table.common.treat_as_char {
                    return None;
                }
                let end = stored_row_picture_frame::stored_anchored_picture_end_hu(cell, index)?;
                last_end = Some(last_end?.max(end));
                has_anchored_picture = true;
            }
        }
        // 떠 있는 그림이 폭 없는 호스트 줄을 흡수하면, 그 줄의 크기 대신
        // 그림 띠가 행을 닫는다. 전체 표 선언 높이와 같은 경우에만 채택한다.
        let physical_height = picture_band
            .unwrap_or(last_end?)
            .checked_add(i32::from(padding.top))?
            .checked_add(i32::from(padding.bottom))?;
        rows[row] = rows[row].max(physical_height);
        if let Ok(declared) = i32::try_from(cell.height) {
            constrained_rows[row] = constrained_rows[row].max(physical_height).max(declared);
        } else {
            declarations_valid = false;
        }
        columns[row] = columns[row].checked_add(usize::from(cell.col_span))?;
    }
    if rows.iter().any(|height| *height <= 0)
        || columns
            .iter()
            .any(|count| *count != usize::from(table.col_count))
    {
        return None;
    }
    let total = rows.iter().map(|height| i64::from(*height)).sum::<i64>()
        + table.inner_cell_spacing_hu(row_count)
        + i64::from(table.outer_cell_spacing_hu());
    if has_anchored_picture {
        // 그림이 행을 키워도 다른 행의 셀 선언은 최소 높이다. 그 하한까지
        // 포함한 행 합이 표 전체 높이와 정확히 맞을 때만 비례 축소를 생략한다.
        if !nonnegative_spacing || !stored_complete_column_frame(table) {
            return None;
        }
    } else if nonnegative_spacing && total == i64::from(table.common.height) {
        return Some(rows);
    }
    // 선언이 내용보다 작은 행은 실제 줄과 안 여백을 담아야 한다. 다른 행의
    // 선언 여유는 보존하며, 그 하한들이 원래 개체 전체 프레임을 정확히 닫는
    // 경우만 채택한다. 부족분을 마지막 행에 주면 앞선 행 원점이 틀어진다.
    // 마지막 줄의 후행 spacing은 이 닫힌 내용 상자에 더하지 않는다.
    let constrained_total = constrained_rows
        .iter()
        .map(|height| i64::from(*height))
        .sum::<i64>()
        + table.inner_cell_spacing_hu(row_count)
        + i64::from(table.outer_cell_spacing_hu());
    (declarations_valid && constrained_total == i64::from(table.common.height))
        .then_some(constrained_rows)
}

/// 저장 HWPX 인라인 한 칸 표는 `cellSz`에 초기 높이를 기록할 수 있다.
/// 끊김 없는 저장 글줄과 실효 여백이 절대 개체 높이를 정확히 닫을 때
/// 그 높이를 본체 행에 쓴다. 쪽 나눔 계약은 그대로 적용된다.
fn stored_hwpx_inline_row_height(table: &Table) -> Option<i32> {
    use crate::model::shape::SizeCriterion;

    let [cell] = table.cells.as_slice() else {
        return None;
    };
    if !table.common.treat_as_char
        || table.common.height_criterion != SizeCriterion::Absolute
        || table.page_break != TablePageBreak::RowBreak
        || table.row_count != 1
        || table.col_count != 1
        || table.cell_spacing != 0
        || table.caption.is_some()
        || (cell.row, cell.col, cell.row_span, cell.col_span) != (0, 0, 1, 1)
        || cell.height == 0
        || cell.height >= table.common.height
    {
        return None;
    }
    let padding = cell.effective_padding(&table.padding);
    if padding.top < 0 || padding.bottom < 0 {
        return None;
    }
    let height = i32::try_from(table.common.height).ok()?;
    let padding = i32::from(padding.top) + i32::from(padding.bottom);
    let end = stored_plain_cell_ink_height(cell)?.checked_add(padding)?;
    (end == height).then_some(height)
}

/// 한 칸 표의 가운데 정렬된 어울림 그림은 폭 없는 빈 저장 줄과 같은
/// 원점을 쓴다. 한컴 인쇄본에서 바깥 표 선언은 그림과 안 여백이 들어가는
/// 한 셀 선언보다 작을 수 있다. 그림 배치와 같은 흐름 오프셋으로 증명한다.
fn stored_single_picture_end_hu(para: &Paragraph) -> Option<i32> {
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let common = &picture.common;
    if !para.text.is_empty()
        || line.segment_width != 0
        || common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.margin.top != 0
        || common.margin.bottom != 0
        || picture.caption.is_some()
        || picture.shape_attr.rotation_angle.rem_euclid(360) != 0
    {
        return None;
    }
    let (_, height) = picture_flow_frame_size_hu(picture);
    (height > 0)
        .then_some(height)?
        .checked_add(cell_wrap_vertical_offset_hu(common))
}

/// An original plain grid can close its final cell's unused band at the
/// object boundary while preserving every preceding saved row boundary.
/// Certify all ink and active padding before shortening that final band.
/// A frame ending before the last row, a rewind, or a nested object belongs
/// to fragment composition instead. Callers exclude edited/reflow profiles.
pub(crate) fn stored_plain_object_row_frame_heights(table: &Table) -> Option<Vec<i32>> {
    let row_count = usize::from(table.row_count);
    let centered_single_cell = row_count == 1
        && table.col_count == 1
        && matches!(
            table.cells.as_slice(),
            [cell] if cell.vertical_align == crate::model::table::VerticalAlign::Center
        );
    // 문단 위끝에서 본문을 따라가는 어울림 표도 앞 행의 원점을 유지한다.
    // 절대 크기의 단순 다행 표만 대상으로 삼는다. 상대 크기나 캡션이 있으면
    // 개체 높이만으로 셀 영역의 아래끝을 결정할 수 없다.
    let plain_square = row_count >= 2
        && table.common.text_wrap == TextWrap::Square
        && table.common.vert_rel_to == VertRelTo::Para
        && table.common.vert_align == VertAlign::Top
        && table.common.flow_with_text
        && !table.common.allow_overlap
        && table.common.height_criterion == crate::model::shape::SizeCriterion::Absolute
        && table.caption.is_none();
    if (row_count < 2 && !centered_single_cell)
        || table.common.treat_as_char
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !(is_para_topbottom_float(&table.common) || plain_square)
        || table.common.height > i32::MAX as u32
        || table
            .cells
            .iter()
            .any(|cell| cell.row_span != 1 || (plain_square && cell.col_span != 1))
        || !stored_complete_column_frame(table)
    {
        return None;
    }
    let mut rows = table
        .get_raw_row_heights()
        .into_iter()
        .map(|height| i32::try_from(height).ok())
        .collect::<Option<Vec<_>>>()?;
    if rows.len() != row_count || rows.iter().any(|height| *height <= 0) {
        return None;
    }
    let prefix = rows[..row_count - 1]
        .iter()
        .map(|height| i64::from(*height))
        .sum::<i64>()
        + table.inner_cell_spacing_hu(row_count)
        + i64::from(table.outer_cell_spacing_hu());
    let closing = i32::try_from(i64::from(table.common.height) - prefix).ok()?;
    if closing <= 0 || closing >= rows[row_count - 1] {
        return None;
    }
    rows[row_count - 1] = closing;
    for cell in &table.cells {
        let ink = stored_cell_ink_height(cell, 0, centered_single_cell, |para| {
            if para.controls.is_empty() {
                Some(0)
            } else if centered_single_cell
                && cell.paragraphs.len() == 1
                && table.common.height_criterion == crate::model::shape::SizeCriterion::Absolute
            {
                stored_single_picture_end_hu(para)
            } else {
                None
            }
        })?;
        let padding = cell.effective_padding(&table.padding);
        if plain_square && (padding.top < 0 || padding.bottom < 0) {
            return None;
        }
        let required = ink.checked_add(i32::from(padding.top) + i32::from(padding.bottom))?;
        if required > *rows.get(usize::from(cell.row))? {
            return None;
        }
    }
    Some(rows)
}

/// An initial empty paragraph and the next text line can share a saved slot.
/// The auxiliary cell height then includes its advance once too many. Require
/// that exact surplus and a natural complete source frame before using its box.
pub(crate) fn stored_coincident_empty_cell_height(
    cell: &crate::model::table::Cell,
    table: &Table,
) -> Option<i32> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    if cell.row_span != 1 || cell.dirty_flag || cell.text_direction != 0 {
        return None;
    }
    let initial = cell.paragraphs.first()?;
    let [first] = initial.line_segs.as_slice() else {
        return None;
    };
    let next = cell.paragraphs.get(1)?;
    if !initial.text.trim().is_empty()
        || !initial.controls.is_empty()
        || next.text.trim().is_empty()
        || first.vertical_pos != 0
        || next.line_segs.first()?.vertical_pos != 0
    {
        return None;
    }
    let mut previous = None;
    let mut end = 0_i32;
    for (index, para) in cell.paragraphs.iter().enumerate() {
        if !para.controls.is_empty()
            || para.column_type != ColumnBreakType::None
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return None;
        }
        for (li, line) in para.line_segs.iter().enumerate() {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.vertical_pos < 0
                || line.line_height <= 0
                || line.line_spacing < 0
                || previous.is_some_and(|origin| {
                    line.vertical_pos < origin
                        || (line.vertical_pos == origin && !(index == 1 && li == 0))
                })
            {
                return None;
            }
            end = end.max(line.vertical_pos.checked_add(line.line_height)?);
            previous = Some(line.vertical_pos);
        }
    }
    let padding = cell.effective_padding(&table.padding);
    let physical = end
        .checked_add(i32::from(padding.top))?
        .checked_add(i32::from(padding.bottom))?;
    let duplicate = first.line_height.checked_add(first.line_spacing)?;
    (duplicate > 0 && i64::from(physical) + i64::from(duplicate) == i64::from(cell.height))
        .then_some(physical)
}

/// [#6032] 직전 문단에서 저장 vpos가 **되감기면** 이 빈-host 자리차지 표는 한글이
/// 새 쪽 첫 흐름 anchor로 배치한 개체다 (직전 쪽 말미 anchor의 표가 다음 쪽으로
/// 흘러넘친 뒤). 한글은 넘친 표 아래 흐름을 outer margin만큼만 전진시키는 반면
/// rhwp 흐름은 host 줄 간격까지 계상해 소폭 아래로 표류하고, 그 위에
/// `vertical_offset`이 다시 얹혀 표 하단 괘선이 다음 문단 글줄을 관통한다
/// (2912695 p2 "작성요령" 표 +6.1pt). 흐름이 저장 anchor 근방일 때만 저장 vpos로
/// host y를 되감는다 — 큰 격차는 pagination 자체가 다른 경우라 손대지 않는다.
pub(crate) fn native_empty_topbottom_rewind_anchor_saved_para_y(
    native_hwp5_layout: bool,
    prev_para: Option<&Paragraph>,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &crate::model::table::Table,
    flow_para_y: f64,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    const MAX_REWIND_DRIFT_PX: f64 = 24.0;
    if !native_hwp5_layout
        || para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || !is_para_topbottom_float(&table.common)
        || !matches!(
            table.common.vert_rel_to,
            crate::model::shape::VertRelTo::Para
        )
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }
    let stored_vpos = |paragraph: &Paragraph| {
        paragraph
            .line_segs
            .iter()
            .rev()
            .find(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            .map(|seg| seg.vertical_pos)
    };
    let host_vpos = stored_vpos(para)?;
    let prev_vpos = stored_vpos(prev_para?)?;
    let next_vpos = stored_vpos(next_para?)?;
    // 되감김(쪽 경계 신호) + 다음 문단이 같은 쪽에서 host 아래로 이어지는지 확인 —
    // 이 두 조건이 host vpos가 새 쪽의 page-relative 좌표임을 뒷받침한다.
    if host_vpos <= 0 || host_vpos >= prev_vpos || next_vpos <= host_vpos {
        return None;
    }
    let saved_para_y = col_area.y + hwpunit_to_px(host_vpos, dpi);
    let drift = flow_para_y - saved_para_y;
    if !(0.0 < drift && drift <= MAX_REWIND_DRIFT_PX) {
        return None;
    }
    let v_off = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi).max(0.0);
    let bottom = saved_para_y + v_off + hwpunit_to_px(table.common.height as i32, dpi);
    (bottom <= col_area.y + col_area.height + 0.5).then_some(saved_para_y)
}

/// 통째로 이월한 표의 전량 측정 상자를 후속 원본 줄이 닫는 경우의 새 쪽 원점.
/// 이전 쪽의 호스트 줄 높이는 새 쪽에서 수용한 개체의 뒤 간격을 대신하지 않는다.
pub(crate) fn stored_relocated_measured_table_successor_origin(
    stored_layout: bool,
    host: &Paragraph,
    table: &Table,
    successor: Option<&Paragraph>,
    measured_height: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let next = successor?;
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let line = next.line_segs.first()?;
    if !stored_layout
        || !host.text.trim().is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || next.column_type != ColumnBreakType::None
        || anchor.line_height <= 0
        || line.line_height <= 0
        || anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || table.cells.iter().any(|cell| cell.dirty_flag)
        || !(is_para_topbottom_float(&table.common)
            || square_float_outer_margin_top_hu(table).is_some())
        || !table.common.flow_with_text
        || table.common.allow_overlap
        || table.caption.is_some()
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !measured_height.is_finite()
        || measured_height <= 0.0
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let host_vpos = ladder_vpos(host, 0, anchor.vertical_pos);
    let next_vpos = ladder_vpos(next, 0, line.vertical_pos);
    let extent = (measured_height * 7200.0 / dpi).round() as i64
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    (next_vpos > 0 && host_vpos > next_vpos && extent == i64::from(next_vpos))
        .then(|| hwpunit_to_px(next_vpos, dpi))
}

/// 이월한 그림 행과 캡션 행의 실제 끝을 후속 저장 줄이 닫는다.
pub(crate) fn stored_relocated_picture_caption_rows(
    host: &Paragraph,
    table: &Table,
    next: &Paragraph,
    dpi: f64,
) -> Option<[f64; 2]> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let original_line = |paragraph: &Paragraph| {
        !paragraph.stored_text_partition_is_dirty()
            && !paragraph.cell_format_vpos_dirty
            && matches!(paragraph.line_segs.as_slice(), [line] if
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && line.vertical_pos >= 0 && line.line_height > 0)
    };
    if table.row_count != 2
        || table.col_count != 1
        || table.cells.len() != 2
        || table.cell_spacing != 0
        || table.caption.is_some()
        || (table.repeat_header && table.cells.iter().any(|cell| cell.is_header))
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.allow_overlap
        || !host.text.is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !original_line(host)
        || next.column_type != ColumnBreakType::None
        || !original_line(next)
        || table.cells.iter().any(|cell| {
            cell.dirty_flag || cell.col != 0 || cell.col_span != 1 || cell.row_span != 1
        })
    {
        return None;
    }
    let host_pos = ladder_vpos(host, 0, host.line_segs[0].vertical_pos);
    let next_pos = ladder_vpos(next, 0, next.line_segs[0].vertical_pos);
    if next_pos <= 0 || next_pos >= host_pos {
        return None;
    }
    let picture_cell = table.cells.iter().find(|cell| cell.row == 0)?;
    let caption_cell = table.cells.iter().find(|cell| cell.row == 1)?;
    let [picture_host] = picture_cell.paragraphs.as_slice() else {
        return None;
    };
    let [caption] = caption_cell.paragraphs.as_slice() else {
        return None;
    };
    let [Control::Picture(picture)] = picture_host.controls.as_slice() else {
        return None;
    };
    if !original_line(picture_host)
        || !original_line(caption)
        || !picture_host.text.is_empty()
        || !para_has_non_whitespace_text(caption)
        || caption
            .controls
            .iter()
            .any(|control| !matches!(control, Control::Footnote(_)))
        || picture_host.line_segs[0].vertical_pos != 0
        || caption.line_segs[0].vertical_pos != 0
        || picture.caption.is_some()
        || !is_para_topbottom_float(&picture.common)
        || picture.common.vert_align != VertAlign::Top
        || !picture.common.flow_with_text
        || picture.common.allow_overlap
        || signed_hwpunit(picture.common.vertical_offset) > 0
        || i64::from(picture.common.height) < i64::from(picture_host.line_segs[0].line_height)
    {
        return None;
    }
    let rows = [
        i64::from(picture.common.height)
            + i64::from(picture_cell.effective_vertical_padding_hu(&table.padding)),
        i64::from(caption.line_segs[0].line_height)
            + i64::from(caption_cell.effective_vertical_padding_hu(&table.padding)),
    ];
    let next_line = rows.iter().sum::<i64>()
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    (next_line == i64::from(next_pos)).then(|| rows.map(|height| hwpunit_to_px(height as i32, dpi)))
}

/// 원본 HWP5·HWPX에서 새 쪽으로 이월한 빈 그림 표는 저장 셀 프레임이
/// 실제 그림·아래 캡션보다 클 수 있다. 표 프레임을 보존하면서 흐름만 다음
/// 저장 글줄 원점에서 재개하는 형상을 확인한다. 반환값은 본문 상대 좌표다.
pub(crate) fn stored_relocated_picture_successor_origin(
    stored_layout: bool,
    host_para: &Paragraph,
    table: &crate::model::table::Table,
    next_para: Option<&Paragraph>,
    dpi: f64,
) -> Option<f64> {
    if !stored_layout
        || host_para.stored_text_partition_is_dirty()
        || host_para.cell_format_vpos_dirty
        || host_para
            .text
            .chars()
            .any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || host_para.controls.len() != 1
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
    {
        return None;
    }
    let host_seg = host_para
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    let next_para = next_para?;
    if next_para.stored_text_partition_is_dirty() || next_para.cell_format_vpos_dirty {
        return None;
    }
    let next_seg = next_para
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    if host_seg.vertical_pos <= 0
        || next_seg.vertical_pos <= 0
        || next_seg.vertical_pos >= host_seg.vertical_pos
    {
        return None;
    }

    let cell = table.cells.first()?;
    if cell.row != 0
        || cell.col != 0
        || cell.row_span != 1
        || cell.col_span != 1
        || cell.height <= table.common.height
        || cell.paragraphs.len() != 1
    {
        return None;
    }
    let cell_para = cell.paragraphs.first()?;
    let cell_seg = cell_para
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    let Control::Picture(picture) = cell_para.controls.first()? else {
        return None;
    };
    if !cell_para.text.trim().is_empty()
        || cell_para.controls.len() != 1
        || cell_para.line_segs.len() != 1
        || cell_seg.vertical_pos != 0
        || picture.common.treat_as_char
        || !picture.common.flow_with_text
        || !matches!(picture.common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(picture.common.vert_rel_to, VertRelTo::Para)
        || !picture.caption.as_ref().is_some_and(|caption| {
            matches!(
                caption.direction,
                crate::model::shape::CaptionDirection::Bottom
            ) && !caption.paragraphs.is_empty()
        })
    {
        return None;
    }

    let boundary_sum = i64::from(host_seg.vertical_pos)
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(signed_hwpunit(picture.common.vertical_offset));
    if boundary_sum.abs() > 8 {
        return None;
    }

    Some(hwpunit_to_px(next_seg.vertical_pos, dpi))
}

/// 글자 없는 셀 문단의 흐름 그림과 오버레이 도형은 하나의 문단 원점을 공유한다.
/// 셀 콘텐츠 측정은 이미 이 개체들의 끝점을 함께 사용한다. 그림 하나만 다시
/// 셀 가운데/아래로 정렬하면 함께 저장된 그림 틀에서 분리된다.
pub(crate) fn cell_paragraph_has_mixed_object_frame(para: &Paragraph) -> bool {
    if !para.text.trim().is_empty() || para.text.contains(['\r', '\n']) {
        return false;
    }
    let mut has_flow_picture = false;
    let mut has_overlay_shape = false;
    for control in &para.controls {
        let common = match control {
            Control::Picture(picture) => {
                has_flow_picture |= picture.common.flow_with_text
                    && picture.common.text_wrap == TextWrap::TopAndBottom;
                &picture.common
            }
            Control::Shape(shape) => {
                has_overlay_shape |= matches!(
                    shape.common().text_wrap,
                    TextWrap::InFrontOfText | TextWrap::BehindText
                );
                shape.common()
            }
            _ => return false,
        };
        if common.treat_as_char
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
        {
            return false;
        }
    }
    has_flow_picture && has_overlay_shape
}

/// 저장 줄이 없는 그림 전용 셀의 자리차지 띠와 인라인 줄을 함께 배치한다.
/// 측정과 paint 모두 이 상대 좌표와 점유 높이를 소비한다.
pub(crate) struct ReflowPictureCellFrame {
    pub pictures: Vec<(usize, usize, LayoutRect)>,
    pub content_height: f64,
    pub text_paragraph_offsets: Option<Vec<f64>>,
    /// 첫 문단이 보이는 글줄을 가진 그림 호스트다. 그 글줄은 일반 문단 배치로 그리고,
    /// 그림만 이 프레임의 자리에 놓는다.
    pub host_text: bool,
}

struct ReflowPictureParagraphFrame {
    pictures: Vec<(usize, LayoutRect)>,
    content_height: f64,
    advance: f64,
}

pub(crate) fn reflow_picture_cell_frame(
    cell: &crate::model::table::Cell,
    inner_width: f64,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<ReflowPictureCellFrame> {
    // 병합 셀은 여러 행에 점유 높이를 나누는 별도 계약을 사용한다.
    if cell.row_span != 1 || cell.text_direction != 0 || cell.paragraphs.is_empty() {
        return None;
    }
    if let Some(frame) = reflow_picture_and_text_frame(&cell.paragraphs, inner_width, styles, dpi) {
        return Some(frame);
    }
    if let Some(frame) = reflow_text_host_picture_frame(&cell.paragraphs, inner_width, styles, dpi)
    {
        return Some(frame);
    }
    let mut pictures = Vec::new();
    let mut y = 0.0;
    let mut content_height: f64 = 0.0;
    for (para_index, para) in cell.paragraphs.iter().enumerate() {
        let frame = reflow_picture_paragraph_frame(para, inner_width, styles, dpi, false)?;
        let style = styles.para_styles.get(para.para_shape_id as usize);
        y += super::cell_paragraph_spacing_before(
            para,
            para_index,
            style.map_or(0.0, |s| s.spacing_before),
        );
        content_height = content_height.max(y + frame.content_height);
        pictures.extend(frame.pictures.into_iter().map(|(control_index, mut rect)| {
            rect.y += y;
            (para_index, control_index, rect)
        }));
        // 다음 문단은 마지막 줄의 줄간격과 문단 뒤 간격까지 소비한다.
        // 셀 끝에는 뒤따를 줄이 없으므로 정렬 높이에 꼬리 간격을 넣지 않는다.
        y += frame.advance + style.map_or(0.0, |s| s.spacing_after);
    }
    Some(ReflowPictureCellFrame {
        pictures,
        content_height,
        text_paragraph_offsets: None,
        host_text: false,
    })
}

fn reflow_picture_and_text_frame(
    paragraphs: &[Paragraph],
    inner_width: f64,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<ReflowPictureCellFrame> {
    let (host, following) = paragraphs.split_first()?;
    let [Control::Picture(picture)] = host.controls.as_slice() else {
        return None;
    };
    if picture.common.treat_as_char
        || picture.common.text_wrap != TextWrap::TopAndBottom
        || !following.iter().any(|para| !para.text.trim().is_empty())
        || following
            .iter()
            .any(|para| !para.controls.is_empty() || !super::para_has_no_stored_line_segs(para))
    {
        return None;
    }

    // 줄을 별도로 소유하지 않는 그림 호스트와 뒤 본문은 같은 셀 정렬을 소비한다.
    let host_frame = reflow_picture_paragraph_frame(host, inner_width, styles, dpi, true)?;
    let host_style = styles.para_styles.get(host.para_shape_id as usize);
    let host_top = super::cell_paragraph_spacing_before(
        host,
        0,
        host_style.map_or(0.0, |style| style.spacing_before),
    );
    let mut y = host_top + host_frame.advance + host_style.map_or(0.0, |s| s.spacing_after);
    let mut content_height = host_top + host_frame.content_height;
    let mut text_paragraph_offsets = vec![0.0];
    for (index, para) in following.iter().enumerate() {
        text_paragraph_offsets.push(y);
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let width = super::layout_frame::ParagraphBox::content_for_style(inner_width, style, dpi);
        if !width.is_usable() {
            return None;
        }
        let mut reflowed = para.clone();
        reflowed.line_segs.clear();
        super::composer::reflow_line_segs(&mut reflowed, width, styles, dpi);
        y += super::cell_paragraph_spacing_before(
            para,
            index + 1,
            style.map_or(0.0, |style| style.spacing_before),
        );
        for line in &reflowed.line_segs {
            y += hwpunit_to_px(line.line_height, dpi);
            content_height = content_height.max(y);
            y += hwpunit_to_px(line.line_spacing, dpi);
        }
        y += style.map_or(0.0, |style| style.spacing_after);
    }
    Some(ReflowPictureCellFrame {
        pictures: host_frame
            .pictures
            .into_iter()
            .map(|(control, mut rect)| {
                rect.y += host_top;
                (0, control, rect)
            })
            .collect(),
        content_height,
        text_paragraph_offsets: Some(text_paragraph_offsets),
        host_text: false,
    })
}

/// 저장 줄 없는 첫 문단이 글줄과 문단 기준 자리차지(TopAndBottom) 그림을 함께 가진 칸.
///
/// 그림은 문단 원점에서 세로 오프셋만큼 내려간 자리에 놓이고, 오프셋이 호스트 글줄
/// 높이 이상이면 글줄은 그림 위 공간에 놓여 둘이 같은 문단 원점을 쓴다
/// ([`topbottom_host_line_below`], #4138·#8688 과 같은 규칙). 문단 점유는 글줄 전진과
/// 그림 띠 끝의 최댓값이다. 한/글 2024 가 같은 문서를 HWPX 로 저장한 줄 정보가 이 관계를
/// 적는다(호스트 줄 vpos 0·lh 1000·ls 1300, 그림 오프셋 1465·높이 19440, 다음 문단
/// vpos 20905 = 오프셋 + 그림 높이).
///
/// 뒤 문단은 개체가 없고 저장 줄이 없거나 저장 사다리가 없는(첫 줄 vpos 0 하나) 문단만
/// 받는다 — 저장 vpos 가 흐름을 적은 칸은 기존 저장 흐름 경로가 맡는다.
fn reflow_text_host_picture_frame(
    paragraphs: &[Paragraph],
    inner_width: f64,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<ReflowPictureCellFrame> {
    use super::layout_frame::ParagraphBox;
    let (host, following) = paragraphs.split_first()?;
    if !super::para_has_no_stored_line_segs(host)
        || host.text.trim().is_empty()
        || host.text.contains(['\r', '\n'])
        || host.controls.is_empty()
        || following.iter().any(|para| {
            !para.controls.is_empty()
                || !(super::para_has_no_stored_line_segs(para)
                    || matches!(para.line_segs.as_slice(), [line] if line.vertical_pos == 0))
        })
    {
        return None;
    }
    let px = |hu: i32| hwpunit_to_px(hu, dpi);
    let host_style = styles.para_styles.get(host.para_shape_id as usize);
    let host_box = ParagraphBox::content_for_style(inner_width, host_style, dpi);
    if !host_box.is_usable() {
        return None;
    }
    let mut host_lines = host.clone();
    host_lines.line_segs.clear();
    super::composer::reflow_line_segs(&mut host_lines, host_box, styles, dpi);
    let [host_line] = host_lines.line_segs.as_slice() else {
        return None;
    };
    if host_line.line_height <= 0 {
        return None;
    }

    let mut pictures: Vec<(usize, usize, LayoutRect)> = Vec::new();
    let mut band_end = 0.0f64;
    for (index, control) in host.controls.iter().enumerate() {
        let Control::Picture(picture) = control else {
            return None;
        };
        let c = &picture.common;
        if c.treat_as_char
            || picture.caption.is_some()
            || !c.flow_with_text
            || c.allow_overlap
            || c.text_wrap != TextWrap::TopAndBottom
            || c.vert_rel_to != VertRelTo::Para
            || c.vert_align != VertAlign::Top
            || !matches!(c.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
            || signed_hwpunit(c.width) <= 0
            || signed_hwpunit(c.height) <= 0
            // 글줄이 그림 아래로 밀리는 형상은 이 프레임의 계약이 아니다.
            || topbottom_flow_vertical_offset_hu(c) < host_line.line_height
        {
            return None;
        }
        let width = px(signed_hwpunit(c.width));
        let height = px(signed_hwpunit(c.height));
        let reference_left = if c.horz_rel_to == HorzRelTo::Para {
            host_style.map_or(0.0, |s| s.margin_left)
        } else {
            0.0
        };
        let x = crate::renderer::object_alignment::aligned_horizontal_origin(
            reference_left,
            (inner_width - reference_left).max(width),
            width,
            c.horz_align,
            px(signed_hwpunit(c.horizontal_offset)),
        );
        let y = px(topbottom_flow_vertical_offset_hu(c)) + px(i32::from(c.margin.top));
        let rect = LayoutRect {
            x,
            y,
            width,
            height,
        };
        if pictures.iter().any(|(_, _, other)| {
            rect.x < other.x + other.width
                && other.x < rect.x + rect.width
                && rect.y < other.y + other.height
                && other.y < rect.y + rect.height
        }) {
            return None;
        }
        band_end = band_end.max(y + height + px(i32::from(c.margin.bottom)));
        pictures.push((0, index, rect));
    }

    let host_top = super::cell_paragraph_spacing_before(
        host,
        0,
        host_style.map_or(0.0, |style| style.spacing_before),
    );
    let line_end = px(host_line.line_height);
    let line_advance = line_end + px(host_line.line_spacing);
    let mut content_height = host_top + line_end.max(band_end);
    let mut y =
        host_top + line_advance.max(band_end) + host_style.map_or(0.0, |style| style.spacing_after);
    let mut text_paragraph_offsets = vec![0.0];
    for (index, para) in following.iter().enumerate() {
        text_paragraph_offsets.push(y);
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let width = ParagraphBox::content_for_style(inner_width, style, dpi);
        if !width.is_usable() {
            return None;
        }
        let mut reflowed = para.clone();
        reflowed.line_segs.clear();
        super::composer::reflow_line_segs(&mut reflowed, width, styles, dpi);
        y += super::cell_paragraph_spacing_before(
            para,
            index + 1,
            style.map_or(0.0, |style| style.spacing_before),
        );
        for line in &reflowed.line_segs {
            y += px(line.line_height);
            content_height = content_height.max(y);
            y += px(line.line_spacing);
        }
        y += style.map_or(0.0, |style| style.spacing_after);
    }
    for (_, _, rect) in &mut pictures {
        rect.y += host_top;
    }
    Some(ReflowPictureCellFrame {
        pictures,
        content_height,
        text_paragraph_offsets: Some(text_paragraph_offsets),
        host_text: true,
    })
}

fn reflow_picture_paragraph_frame(
    para: &Paragraph,
    inner_width: f64,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
    picture_owns_host: bool,
) -> Option<ReflowPictureParagraphFrame> {
    use super::layout_frame::ParagraphBox;
    if let Some(frame) = unstored_float_stack::paragraph_frame(para, inner_width, styles, dpi) {
        return Some(frame);
    }
    if !para.text.is_empty() || !crate::renderer::para_has_no_stored_line_segs(para) {
        return None;
    }
    let style = styles.para_styles.get(para.para_shape_id as usize);
    let paragraph_box = ParagraphBox::content_for_style(inner_width, style, dpi);
    if !paragraph_box.is_usable() {
        return None;
    }
    let mut pictures: Vec<(usize, LayoutRect)> = Vec::new();
    let mut inline_count = 0;
    let mut band_end = 0.0f64;
    let px = |hu| hwpunit_to_px(hu, dpi);
    for (index, control) in para.controls.iter().enumerate() {
        let Control::Picture(picture) = control else {
            return None;
        };
        let c = &picture.common;
        if picture.caption.is_some()
            || signed_hwpunit(c.width) <= 0
            || signed_hwpunit(c.height) <= 0
        {
            return None;
        }
        if c.treat_as_char {
            inline_count += 1;
            continue;
        }
        // 자리차지와 겹침 허용 개체는 다른 흐름이다. 용지/쪽 기준 앵커도
        // 셀 안의 문단 원점으로 옮기지 않는다.
        if !c.flow_with_text
            || c.allow_overlap
            || c.text_wrap != TextWrap::TopAndBottom
            || c.vert_rel_to != VertRelTo::Para
            || c.vert_align != VertAlign::Top
            || !matches!(c.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        {
            return None;
        }
        let width = px(signed_hwpunit(c.width));
        let height = px(signed_hwpunit(c.height));
        let reference_left = if c.horz_rel_to == HorzRelTo::Para {
            style.map_or(0.0, |s| s.margin_left)
        } else {
            0.0
        };
        let reference_width = inner_width - reference_left;
        let offset = px(signed_hwpunit(c.horizontal_offset));
        let x = crate::renderer::object_alignment::aligned_horizontal_origin(
            reference_left,
            reference_width.max(width),
            width,
            c.horz_align,
            offset,
        );
        let y = px(topbottom_flow_vertical_offset_hu(c)) + px(i32::from(c.margin.top));
        let rect = LayoutRect {
            x,
            y,
            width,
            height,
        };
        // 서로 겹치는 float의 충돌 해결은 별도 소유자다. 이 프레임은
        // 이미 분리된 자리차지 개체들이 만드는 배제 영역을 다룬다.
        if pictures.iter().any(|(_, other)| {
            rect.x < other.x + other.width
                && other.x < rect.x + rect.width
                && rect.y < other.y + other.height
                && other.y < rect.y + rect.height
        }) {
            return None;
        }
        band_end = band_end.max(y + height + px(i32::from(c.margin.bottom)));
        pictures.push((index, rect));
    }
    // 인라인 그림만 있는 셀도 같은 줄 나눔과 점유 높이를 사용한다.
    // 부동 그림이 없으면 앞에서 예약할 띠의 높이는 0이다.
    if inline_count == 0 {
        return (picture_owns_host && !pictures.is_empty()).then_some(
            ReflowPictureParagraphFrame {
                pictures,
                content_height: band_end,
                advance: band_end,
            },
        );
    }

    // 기존 줄 나눔으로 개체 폭·UTF-16 슬롯·줄 높이·줄간격을 확정한다.
    // 원본에 저장 줄을 만들어 넣거나 개체 순서를 바꾸지 않는다.
    let mut reflowed = para.clone();
    reflowed.line_segs.clear();
    super::composer::reflow_line_segs(&mut reflowed, paragraph_box, styles, dpi);
    let positions = para.control_utf16_positions();
    for (line_index, line) in reflowed.line_segs.iter().enumerate() {
        let end = reflowed.line_segs.get(line_index + 1).map(|l| l.text_start);
        let members: Vec<_> = para
            .controls
            .iter()
            .enumerate()
            .filter_map(|(index, control)| {
                let Control::Picture(p) = control else {
                    return None;
                };
                (p.common.treat_as_char
                    && positions[index] >= line.text_start
                    && end.is_none_or(|end| positions[index] < end))
                .then_some((index, p))
            })
            .collect();
        let row_width: f64 = members
            .iter()
            .map(|(_, p)| {
                px(signed_hwpunit(p.common.width)
                    + i32::from(p.common.margin.left)
                    + i32::from(p.common.margin.right))
            })
            .sum();
        let indent = super::layout::table_layout::effective_margin_left_line(
            0.0,
            style.map_or(0.0, |s| s.indent),
            line_index,
        );
        let mut x = px(line.column_start) + indent;
        let free = (px(line.segment_width) - indent - row_width).max(0.0);
        match style.map(|s| s.alignment) {
            Some(Alignment::Center | Alignment::Distribute) => x += free / 2.0,
            Some(Alignment::Right) => x += free,
            _ => {}
        }
        for (index, picture) in members {
            let c = &picture.common;
            let width = px(signed_hwpunit(c.width));
            let height = px(signed_hwpunit(c.height));
            let left = px(i32::from(c.margin.left));
            let baseline_offset = if line.text_height > 0 {
                px(line.baseline_distance) * (1.0 - height / px(line.text_height)).max(0.0)
            } else {
                0.0
            };
            pictures.push((
                index,
                LayoutRect {
                    x: x + left,
                    y: band_end + px(line.vertical_pos) + baseline_offset,
                    width,
                    height,
                },
            ));
            x += left + width + px(i32::from(c.margin.right));
        }
    }
    if pictures.len() != para.controls.len() {
        return None;
    }
    let content_height = pictures
        .iter()
        .map(|(_, r)| r.y + r.height)
        .fold(0.0, f64::max);
    pictures.sort_by_key(|(index, _)| *index);
    let advance = reflowed.line_segs.last().map_or(content_height, |line| {
        band_end + px(line.vertical_pos) + px(line.line_height) + px(line.line_spacing)
    });
    Some(ReflowPictureParagraphFrame {
        pictures,
        content_height,
        advance,
    })
}

/// Paragraph-relative floats whose signed vertical intervals overlap occupy
/// one band. Negative offsets do not remove the object's flow height: when
/// its owner moves to another fragment the paragraph origin moves with it.
pub(crate) fn parallel_cell_float_band_height(controls: &[Control], dpi: f64) -> Option<f64> {
    parallel_float_band_height_of(controls.iter(), dpi)
}

/// Text can share a vertical band with several side-by-side paragraph floats.
/// Section and column definitions do not contribute an object to that band.
pub(crate) fn parallel_text_cell_float_band_height(controls: &[Control], dpi: f64) -> Option<f64> {
    parallel_float_band_height_of(
        controls
            .iter()
            .filter(|control| !matches!(control, Control::SectionDef(_) | Control::ColumnDef(_))),
        dpi,
    )
}

fn parallel_float_band_height_of<'a>(
    controls: impl Iterator<Item = &'a Control>,
    dpi: f64,
) -> Option<f64> {
    let mut count = 0;
    let mut latest_start = f64::NEG_INFINITY;
    let mut earliest_end = f64::INFINITY;
    let mut bottom = 0.0f64;
    for control in controls {
        count += 1;
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => return None,
        };
        if common.treat_as_char
            || !matches!(
                common.text_wrap,
                TextWrap::Square | TextWrap::Tight | TextWrap::Through
            )
            || common.vert_rel_to != VertRelTo::Para
        {
            return None;
        }
        let start = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
        let height = hwpunit_to_px(signed_hwpunit(common.height), dpi)
            + hwpunit_to_px(i32::from(common.margin.top), dpi)
            + hwpunit_to_px(i32::from(common.margin.bottom), dpi);
        if height <= 0.5 {
            return None;
        }
        latest_start = latest_start.max(start);
        earliest_end = earliest_end.min(start + height);
        bottom = bottom.max(start.max(0.0) + height);
    }
    (count >= 2 && latest_start + 0.5 < earliest_end).then_some(bottom)
}

/// Physical TopAndBottom picture band shared by saved-fragment reservation
/// and a reflowed host's published successor origin. The host-relative offset
/// is applied by the caller: a deferred band has already consumed that offset.
fn topbottom_picture_band_height(picture: &Picture, dpi: f64) -> Option<f64> {
    use crate::model::shape::CaptionDirection;
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || picture
            .caption
            .as_ref()
            .is_some_and(|caption| caption.direction != CaptionDirection::Bottom)
    {
        return None;
    }
    let (_, height) = picture_flow_frame_size_hu(picture);
    if height <= 0 {
        return None;
    }
    let caption = picture.caption.as_ref().map_or(0.0, |caption| {
        super::composer::caption_height_px(&picture.caption, dpi)
            + hwpunit_to_px(caption.spacing as i32, dpi)
    });
    Some(
        hwpunit_to_px(height, dpi)
            + hwpunit_to_px(
                i32::from(common.margin.top) + i32::from(common.margin.bottom),
                dpi,
            )
            + caption,
    )
}

/// 글 문단에서 문단 기준 자리차지 그림이 그 문단 모든 줄의 글자 상자 아래에서 시작하면
/// 줄과 그림은 각자 문단 위를 원점으로 자리를 잡는다. 문단 점유는 `max(줄 전진, 오프셋 + 그림 띠)`
/// 이므로 둘을 더한 합산이 두 번 센 몫(px)을 돌려준다. 그림이 줄 상자와 겹치면 줄이 그림 띠
/// 아래로 밀리므로 합산이 맞고 0 이다.
///
/// 1191000 307쪽 1×1 칸 p5: 줄 vpos 14960·lh 1100·ls 1100, 그림 오프셋 1752·높이 28132 →
/// 한/글 저장 조각 끝 14960 + 1752 + 28132 = 44844(+ 안 여백 282 = 표 선언 45126). 합산은
/// 줄 전진 2200 을 더 세어 첫 조각이 쪽 예산을 넘었다. 여러 줄이어도 같다(문서 이슈 #785
/// 499쪽: 줄 넷 0..6500, 오프셋 7059 + 그림 5321 + 안 여백 282 < 칸 선언 12945).
pub(crate) fn text_host_topbottom_picture_overlap_px(para: &Paragraph, dpi: f64) -> f64 {
    use crate::model::paragraph::LineSeg;
    let (Some(first), Some(last)) = (para.line_segs.first(), para.line_segs.last()) else {
        return 0.0;
    };
    if para.text.trim().is_empty()
        || para.controls.is_empty()
        || para.line_segs.iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0
        })
        // 쪽을 넘겨 되감긴 줄과 그림 아래로 내려간 줄은 이어진 글줄 묶음이 아니다.
        || para.line_segs.windows(2).any(|pair| {
            pair[1].vertical_pos
                != pair[0]
                    .vertical_pos
                    .saturating_add(pair[0].line_height)
                    .saturating_add(pair[0].line_spacing)
        })
    {
        return 0.0;
    }
    let lines_bottom = last.vertical_pos - first.vertical_pos + last.line_height;
    let mut band_bottom = 0_i64;
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return 0.0;
        };
        let common = &picture.common;
        if common.treat_as_char
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || !common.flow_with_text
            || picture.caption.is_some()
        {
            return 0.0;
        }
        let offset = topbottom_flow_vertical_offset_hu(common);
        if offset < lines_bottom {
            return 0.0;
        }
        band_bottom = band_bottom.max(
            i64::from(offset)
                + i64::from(signed_hwpunit(common.height))
                + i64::from(common.margin.top)
                + i64::from(common.margin.bottom),
        );
    }
    let advance = i64::from(lines_bottom) + i64::from(last.line_spacing.max(0));
    hwpunit_to_px(advance.min(band_bottom).max(0) as i32, dpi)
}

/// An empty reflowed anchor keeps the complete block's physical advance even
/// though its text line is short. Parallel pictures share a band, not a sum.
/// An upward offset of a picture kept inside the page area (`flowWithText`)
/// counts as zero, like a body paragraph's band (#8852, #10466). Absolute
/// anchors and visible host text retain their separate paths.
pub(crate) fn reflow_picture_host_advance(para: &Paragraph, dpi: f64) -> Option<f64> {
    if !para.text.trim().is_empty() || para.line_segs.len() != 1 || para.controls.is_empty() {
        return None;
    }
    let mut advance = 0.0f64;
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        // `topbottom_picture_band_height` below admits only paragraph-relative,
        // top-aligned `flowWithText` pictures, whose upward offset is clamped.
        let offset = topbottom_flow_vertical_offset_hu(&picture.common);
        advance =
            advance.max(hwpunit_to_px(offset, dpi) + topbottom_picture_band_height(picture, dpi)?);
    }
    Some(advance)
}

/// #8627: 저장된 첫 조각이 마지막 그림의 시작과 끝 사이에서 닫히면
/// 빈 앵커 줄은 앞 조각에 남았던 줄이다. 그림을 포함한 행 전체를
/// 이월할 때에는 그림 아래에 같은 줄을 다시 쌓지 않는다.
pub(crate) fn cell_picture_band(
    cell: &crate::model::table::Cell,
    para: &Paragraph,
    dpi: f64,
) -> Option<picture_box::ParagraphPictureBand> {
    let mut band = paragraph_picture_band(para, dpi)?;
    if band.host_line_below
        && cell
            .paragraphs
            .last()
            .is_some_and(|last| std::ptr::eq(last, para))
        && picture_host_follows_cell_content(&cell.paragraphs, cell.paragraphs.len() - 1)
        && !cell.dirty_flag
    {
        let line = &para.line_segs[0];
        let end = hwpunit_to_px(line.vertical_pos, dpi) + band.height;
        let Ok(height) = i32::try_from(cell.height) else {
            return Some(band);
        };
        let frame = hwpunit_to_px(height, dpi);
        if line.vertical_pos > 0 && hwpunit_to_px(line.vertical_pos, dpi) < frame && frame < end {
            band.host_line_below = false;
        }
    }
    Some(band)
}

/// 저장 줄 사다리가 빈 앵커의 그림 띠를 건너뛰고 다음 문단을 앵커 줄 바로 아래에 놓았는가.
///
/// 한/글은 남은 자리에 들지 않는 자리차지 그림만 다음 쪽으로 보내고 뒤 줄은 이 쪽에 이어 놓는다.
/// 그 줄들은 쪽이 바뀐 표식 없이 저장된다(문서 #618 154·155쪽: 그림 44809HU 앵커 줄 42668,
/// 다음 줄 44268, 인쇄본은 그림이 155쪽 맨 위에 있다).
pub(crate) fn stored_ladder_skips_picture_band(
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> bool {
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    let ([line], Some(next)) = (
        para.line_segs.as_slice(),
        paragraphs
            .get(para_idx + 1)
            .and_then(|next| next.line_segs.first()),
    ) else {
        return false;
    };
    let advance = line.line_height + line.line_spacing.max(0);
    // 앵커 줄이 이미 띠 아래에 저장돼 있으면 사다리에 띠가 들어 있다. 그때 다음 줄이 앵커 줄에
    // 붙는 것은 당연하다(kaf_table_section 33쪽: 그림 12615HU, 앵커 줄 12615).
    let before = match para_idx.checked_sub(1).map(|index| &paragraphs[index]) {
        None => 0,
        Some(previous) => match previous.line_segs.last() {
            Some(last) if last.vertical_pos <= line.vertical_pos => {
                last.vertical_pos + last.line_height + last.line_spacing.max(0)
            }
            Some(_) => 0,
            None => return false,
        },
    };
    let gap = crate::renderer::hwpunit_to_px(line.vertical_pos - before, dpi);
    line.tag & synthetic == 0
        && next.tag & synthetic == 0
        && next.vertical_pos - line.vertical_pos == advance
        && deferred_picture_band_height(para, dpi).is_some_and(|band| {
            band > crate::renderer::hwpunit_to_px(advance, dpi) + 1.0 && band > gap + 1.0
        })
}

/// A saved empty anchor may remain on the preceding page while its indivisible
/// picture band moves to the next one. That band opens at the new fragment
/// origin: the old page's paragraph offset is consumed, but object margins and
/// captions still belong to its physical reservation.
pub(crate) fn deferred_picture_band_height(para: &Paragraph, dpi: f64) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if !para.text.trim().is_empty()
        || para.text.contains(['\r', '\n'])
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.line_height <= 0
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || para.controls.is_empty()
    {
        return None;
    }
    let mut band = 0.0_f64;
    for control in &para.controls {
        band = band.max(match control {
            Control::Picture(picture) => topbottom_picture_band_height(picture, dpi)?,
            // 차트 같은 OLE 개체와 그리기 개체도 나눌 수 없는 자리차지 띠다(docs#897).
            Control::Shape(shape) => topbottom_shape_band_height(shape, dpi)?,
            // 같은 문단의 글 앞/뒤 표는 띠에 겹쳐 그려질 뿐 높이를 예약하지 않는다.
            Control::Table(table) if nested_table_is_overlay(table) => continue,
            // 붙여 넣은 글에 딸려 온 구역 정의와 단 정의·필드 표식·새 번호는 자리를 차지하지 않는다.
            Control::SectionDef(_) => continue,
            control if super::cell_control_is_text_metadata(control) => continue,
            _ => return None,
        });
    }
    (band > 0.0).then_some(band)
}

/// 캡션 없는 문단 기준 자리차지 도형의 바깥 상자 높이다. 그림 띠와 같은 조건을 쓴다.
fn topbottom_shape_band_height(shape: &crate::model::shape::ShapeObject, dpi: f64) -> Option<f64> {
    use crate::model::shape::ShapeObject;
    let common = shape.common();
    let has_caption = match shape {
        ShapeObject::Group(group) => group.caption.is_some(),
        ShapeObject::Picture(picture) => picture.caption.is_some(),
        ShapeObject::Chart(chart) => chart.caption.is_some() || chart.drawing.caption.is_some(),
        ShapeObject::Ole(ole) => ole.caption.is_some() || ole.drawing.caption.is_some(),
        _ => shape.drawing().is_some_and(|d| d.caption.is_some()),
    };
    if common.treat_as_char
        || !common.flow_with_text
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || has_caption
    {
        return None;
    }
    let height = i32::try_from(common.height).ok().filter(|h| *h > 0)?;
    Some(
        hwpunit_to_px(height, dpi)
            + hwpunit_to_px(
                i32::from(common.margin.top) + i32::from(common.margin.bottom),
                dpi,
            ),
    )
}

/// The saved object line and the successor independently close an inline
/// table's complete flow slot, including trailing line and paragraph spacing.
/// The returned advance starts at the line origin (after paragraph-before).
pub(crate) fn stored_inline_table_successor_advance(
    host: &Paragraph,
    next: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if matches!(host.controls.as_slice(), [Control::Table(_)]) {
        return stored_tac_line_successor_advance(host, 0, next, styles, dpi);
    }
    // 저장 줄 하나에 나란히 놓인 표들은 그 줄을 나눠 쓴다. 줄 높이는 가장 높은 표의 바깥
    // 상자이고, 표마다 높이를 더하지 않는다. 폭 합이 줄보다 넓으면 한 줄에 놓인 것이 아니다.
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let mut width = 0_i64;
    let mut tallest = None;
    for (index, control) in host.controls.iter().enumerate() {
        let Control::Table(table) = control else {
            return None;
        };
        if !table.common.treat_as_char || table.common.height == 0 || table.caption.is_some() {
            return None;
        }
        width += i64::from(table.common.width)
            + i64::from(table.outer_margin_left)
            + i64::from(table.outer_margin_right);
        let outer = i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom);
        if tallest.is_none_or(|(_, height)| outer > height) {
            tallest = Some((index, outer));
        }
    }
    if width > i64::from(line.segment_width) {
        return None;
    }
    stored_table_line_successor_advance(host, tallest?.0, next, styles, dpi)
}

/// A sole inline table may share its source slot with metadata and wrapping
/// floats. Those floats reserve their clearance separately; another inline or
/// paragraph TopAndBottom object has an independent flow owner and is excluded.
pub(crate) fn stored_tac_line_successor_advance(
    host: &Paragraph,
    control_index: usize,
    next: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if host.controls.iter().enumerate().any(|(index, control)| {
        index != control_index
            && match control {
                Control::Table(other) => {
                    other.common.treat_as_char || is_para_topbottom_float(&other.common)
                }
                Control::Picture(picture) => {
                    picture.common.treat_as_char || is_para_topbottom_float(&picture.common)
                }
                Control::Shape(shape) => {
                    shape.common().treat_as_char || is_para_topbottom_float(shape.common())
                }
                Control::Equation(_) => true,
                _ => false,
            }
    }) {
        return None;
    }
    stored_table_line_successor_advance(host, control_index, next, styles, dpi)
}

/// 줄 높이를 정한 표 `control_index` 와 다음 문단의 저장 위치로 그 줄의 전진량을 확인한다.
/// 같은 줄에 다른 흐름 소유자가 없는지는 호출자가 먼저 확인한다.
fn stored_table_line_successor_advance(
    host: &Paragraph,
    control_index: usize,
    next: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let Control::Table(table) = host.controls.get(control_index)? else {
        return None;
    };
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let successor = next.line_segs.first()?;
    if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    inline_table_line_advance(host, table, line, next, successor, styles, dpi)
}

/// 저장 줄 또는 셀의 첫 합성 줄을 뒤 문단의 저장 위치와 대조한다.
/// 합성 줄은 셀의 첫 문단임을 확인한 경로에서만 전달한다.
pub(super) fn inline_table_line_advance(
    host: &Paragraph,
    table: &Table,
    line: &crate::model::paragraph::LineSeg,
    next: &Paragraph,
    successor: &crate::model::paragraph::LineSeg,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    if !table.common.treat_as_char
        || table.common.height == 0
        || host
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
        || host.stored_text_partition_is_dirty()
        || next.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || next.cell_format_vpos_dirty
        || successor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
    {
        return None;
    }
    // #8480 저장 줄이 위·아래 캡션과 그 간격까지 한 상자로 닫는 경우도
    // 후속 줄과의 전진 등식으로 검증한다. 캡션은 줄 높이에 다시 더하지 않는다.
    let outer = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let line_height = i64::from(line.line_height);
    if line_height != outer
        && line_height != outer + stored_empty_host_frame::stored_vertical_caption_hu(table)?
    {
        return None;
    }
    let host_style = styles.para_styles.get(host.para_shape_id as usize)?;
    let after = host_style.spacing_after;
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let advance = line.line_height.checked_add(line.line_spacing)?;
    let gap = super::px_to_hwpunit(after + before, dpi);
    let delta = if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        // 첫 합성 줄은 셀의 0에서 시작한다. 뒤 저장 줄이 앞 간격, 개체 상자,
        // 음수 줄간격과 문단 간격의 합에 정확히 닿을 때만 겹침을 인정한다.
        if line.vertical_pos != 0
            || line.line_spacing >= 0
            || advance <= 0
            || successor.vertical_pos <= 0
            || successor.line_height <= 0
        {
            return None;
        }
        successor
            .vertical_pos
            .checked_sub(super::px_to_hwpunit(host_style.spacing_before, dpi))?
    } else {
        crate::renderer::composer::stored_tac_successor_delta_hu(host, line, successor, gap)?
    };
    (delta == advance.checked_add(gap)?).then(|| hwpunit_to_px(advance, dpi) + after)
}

/// 칸 문단의 '겹침 허용 안 함' 어울림 그림을 쌓은 결과.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CellNoOverlapSquareStack {
    /// (control 번호, 원래 자리에서 아래로 내린 거리 px). 내리지 않은 그림은 없다.
    pub shifts: Vec<(usize, f64)>,
    /// 문단 원점부터 쌓인 그림 중 가장 아래 그림의 시각 바닥 px.
    pub bottom: f64,
    /// 쌓기에 든 그림의 control 번호.
    pub members: Vec<usize>,
    /// 쌓인 그림 상자 (x0, x1, y0, y1) px. 문단 원점 기준, 바깥 여백 포함.
    pub boxes: Vec<(f64, f64, f64, f64)>,
}

/// 칸 문단의 어울림(Square) 그림이 뒤 글줄을 막는 상자들. 쌓기 결과가 있으면
/// 쌓인 자리, 없으면 오프셋 자리(겹침 허용 그림 포함)다.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CellSquareTextObstacles {
    /// (x0, x1, y0, y1) px. 문단 원점 기준, 바깥 여백 포함.
    pub boxes: Vec<(f64, f64, f64, f64)>,
}

impl CellSquareTextObstacles {
    /// 같은 칸 글줄(문단 원점 기준 `y`, 높이 `line_h`)이 어울림 그림 옆에 놓일 수 없으면
    /// 막는 그림 아래로 내린 `y` 를 돌려준다. 한컴은 어울림 그림이 줄 띠를 가로질러
    /// 남은 폭이 줄에 모자라면 그 줄을 그림 아래로 보낸다(빈 줄도 마찬가지). 남은
    /// 폭은 칸 안쪽 폭 `inner_w` 에서 겹치는 그림 상자를 뺀 가장 넓은 빈 구간이다.
    /// 글이 있는 줄(문단 원점 기준 `y`, 높이 `line_h`)이 가로 `x0..x1` 에 그려질 때
    /// 그 자리와 겹치는 어울림 그림이 있으면 그 그림 아래로 내린 `y` 를 돌려준다.
    /// 그림 옆 빈 자리에 글이 들어가면(그림이 글 오른쪽에 있는 칸 등) 그대로 둔다.
    pub(crate) fn text_span_top(&self, y: f64, line_h: f64, x0: f64, x1: f64) -> f64 {
        const EPS: f64 = 0.01;
        let mut y = y;
        loop {
            let next = self
                .boxes
                .iter()
                .filter(|&&(bx0, bx1, y0, y1)| {
                    y0 < y + line_h.max(EPS) - EPS
                        && y < y1 - EPS
                        && bx0 < x1 - EPS
                        && x0 < bx1 - EPS
                })
                .map(|&(_, _, _, y1)| y1)
                .fold(f64::INFINITY, f64::min);
            if !next.is_finite() || next <= y {
                return y;
            }
            y = next;
        }
    }

    pub(crate) fn text_line_top(&self, y: f64, line_h: f64, need_w: f64, inner_w: f64) -> f64 {
        const EPS: f64 = 0.01;
        let mut y = y;
        loop {
            let mut hits: Vec<_> = self
                .boxes
                .iter()
                .filter(|&&(_, _, y0, y1)| y0 < y + line_h.max(EPS) - EPS && y < y1 - EPS)
                .copied()
                .collect();
            if hits.is_empty() {
                return y;
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut cursor = 0.0f64;
            let mut widest = 0.0f64;
            for &(x0, x1, _, _) in &hits {
                widest = widest.max(x0.min(inner_w) - cursor);
                cursor = cursor.max(x1);
            }
            widest = widest.max(inner_w - cursor);
            if widest + EPS >= need_w {
                return y;
            }
            let next = hits
                .iter()
                .map(|&(_, _, _, y1)| y1)
                .fold(f64::INFINITY, f64::min);
            if next.partial_cmp(&y) != Some(std::cmp::Ordering::Greater) {
                return y;
            }
            y = next;
        }
    }
}

/// 쌓기에 든 그림을 실제 배치 자리에서 차례로 놓는다. 뒤 그림 상자(바깥 여백 포함)가
/// 이미 놓인 그림 상자와 겹치면 그 아래로 내리고 다시 확인한다. 오프셋만으로 자리가
/// 정해진 그림이면 `cell_no_overlap_square_stack` 의 이동량과 같고, 배치 경로가 문단
/// 흐름으로 그림을 이미 내려 놓았으면 더 내리지 않는다.
#[derive(Debug, Default)]
pub(crate) struct NoOverlapSquarePlacer {
    /// (x0, x1, y0, y1) px. 바깥 여백 포함.
    placed: Vec<(f64, f64, f64, f64)>,
}

impl NoOverlapSquarePlacer {
    /// `x`, `y` 는 바깥 여백을 더하기 전 상자 원점이다. 내린 `y` 를 돌려준다.
    pub(crate) fn place(
        &mut self,
        stack: Option<&CellNoOverlapSquareStack>,
        control_idx: usize,
        common: &CommonObjAttr,
        x: f64,
        y: f64,
        dpi: f64,
    ) -> f64 {
        if !stack.is_some_and(|stack| stack.members.contains(&control_idx)) {
            return y;
        }
        self.place_box(common, x, y, dpi)
    }

    /// 앞 그림과 겹치면 그 아래로 이동한다. x와 y는 바깥 상자의 원점이다.
    fn place_box(&mut self, common: &CommonObjAttr, x: f64, y: f64, dpi: f64) -> f64 {
        match self.place_box_with_storage(common, x, y, dpi, &crate::storage::Unbounded) {
            Ok(y) => y,
            Err(never) => match never {},
        }
    }

    fn place_box_with_storage<S: crate::storage::Storage>(
        &mut self,
        common: &CommonObjAttr,
        x: f64,
        y: f64,
        dpi: f64,
        storage: &S,
    ) -> Result<f64, S::Error> {
        const EPS: f64 = 0.01;
        let px = |hu| hwpunit_to_px(hu, dpi);
        let outer_w = px(signed_hwpunit(common.width))
            + px(i32::from(common.margin.left))
            + px(i32::from(common.margin.right));
        let outer_h = px(signed_hwpunit(common.height))
            + px(i32::from(common.margin.top))
            + px(i32::from(common.margin.bottom));
        let (x0, x1) = (x, x + outer_w);
        let mut y0 = y;
        while let Some(lower) = self
            .placed
            .iter()
            .filter(|&&(px0, px1, py0, py1)| {
                x0 < px1 - EPS && px0 < x1 - EPS && y0 < py1 - EPS && py0 < y0 + outer_h - EPS
            })
            .map(|&(_, _, _, py1)| py1)
            .reduce(f64::max)
        {
            y0 = lower;
        }
        storage.push(&mut self.placed, (x0, x1, y0, y0 + outer_h))?;
        Ok(y0)
    }

    /// 온전한 칸과 분할 칸 모두 이 조각에 실제로 놓인 그림끼리 충돌을 해결한다.
    pub(crate) fn place_topbottom_picture(
        &mut self,
        para: &Paragraph,
        common: &CommonObjAttr,
        x: f64,
        y: f64,
        dpi: f64,
    ) -> f64 {
        if !unstored_cell_no_overlap_topbottom_picture(para, common) {
            return y;
        }
        self.place_box(
            common,
            x - hwpunit_to_px(i32::from(common.margin.left), dpi),
            y,
            dpi,
        )
    }
}

/// 저장 줄 없는 빈 칸 문단에서 문단·단 기준 그림은 같은 칸 안쪽을 가로 기준으로 삼는다.
fn unstored_cell_no_overlap_topbottom_picture(para: &Paragraph, common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && !common.allow_overlap
        && common.flow_with_text
        && matches!(common.text_wrap, TextWrap::TopAndBottom)
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
        && para.text.trim().is_empty()
        && crate::renderer::para_has_no_stored_line_segs(para)
}

/// The only placed control in this cell is a paragraph-anchored picture.
pub(crate) fn unstored_standalone_topbottom_picture(
    cell: &crate::model::table::Cell,
) -> Option<(usize, &Picture)> {
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    if !para.text.trim().is_empty() || !crate::renderer::para_has_no_stored_line_segs(para) {
        return None;
    }
    let mut placed =
        para.controls.iter().enumerate().filter(|(_, control)| {
            !matches!(control, Control::ColumnDef(_) | Control::SectionDef(_))
        });
    let (Some((index, Control::Picture(picture))), None) = (placed.next(), placed.next()) else {
        return None;
    };
    is_para_topbottom_float(&picture.common).then_some((index, picture))
}

/// 칸 기준으로 해석한 그림의 물리 상자를 배치와 같은 순서로 쌓는다.
pub(crate) fn unstored_cell_topbottom_stack_height<S: crate::storage::Storage>(
    para: &Paragraph,
    inner_width: f64,
    dpi: f64,
    storage: &S,
) -> Result<Option<f64>, S::Error> {
    if para.controls.len() < 2 {
        return Ok(None);
    }
    let mut placer = NoOverlapSquarePlacer::default();
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return Ok(None);
        };
        let common = &picture.common;
        if !unstored_cell_no_overlap_topbottom_picture(para, common) || picture.caption.is_some() {
            return Ok(None);
        }
        let width = hwpunit_to_px(signed_hwpunit(common.width), dpi);
        let x = crate::renderer::object_alignment::aligned_horizontal_origin(
            0.0,
            inner_width,
            width,
            common.horz_align,
            hwpunit_to_px(signed_hwpunit(common.horizontal_offset), dpi),
        ) - hwpunit_to_px(i32::from(common.margin.left), dpi);
        let y = hwpunit_to_px(topbottom_flow_vertical_offset_hu(common), dpi);
        placer.place_box_with_storage(common, x, y, dpi, storage)?;
    }
    Ok(placer.placed.iter().map(|placed| placed.3).reduce(f64::max))
}

/// 글자처럼 취급한 쪽 나눔(RowBreak) 표에서 저장 줄 없는 빈 문단 하나가 문단 기준 자리차지
/// 그림을 둘 이상 앵커한 칸. 웹한글기안기·한컴은 그림 띠 아래에 빈 앵커 줄 하나(문단 글자
/// 크기)를 둔다. 행 높이 측정과 칸 세로 정렬이 같은 판정을 쓴다.
pub(crate) fn unstored_multi_flow_picture_cell(
    table: &Table,
    cell: &crate::model::table::Cell,
) -> bool {
    table.common.treat_as_char
        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        && cell.paragraphs.len() == 1
        && cell.paragraphs[0].text.trim().is_empty()
        && crate::renderer::para_has_no_stored_line_segs(&cell.paragraphs[0])
        && cell.paragraphs[0]
            .controls
            .iter()
            .filter(|control| {
                matches!(control, Control::Picture(picture)
                    if !picture.common.treat_as_char
                        && picture.common.flow_with_text
                        && matches!(picture.common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(picture.common.vert_rel_to, VertRelTo::Para))
            })
            .count()
            >= 2
}

/// 그림 띠 아래 빈 앵커 줄 높이(px): 400HU 자리 줄이 아니라 그 문단 글자 크기의 줄이다.
pub(crate) fn unstored_anchor_line_px(
    para: &Paragraph,
    styles: &super::style_resolver::ResolvedStyleSet,
) -> Option<f64> {
    para.char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))
        .and_then(|id| styles.char_styles.get(id as usize))
        .map(|style| style.font_size)
        .filter(|size| *size > 0.0)
}

/// 칸 문단 `para_idx` 의 쌓기 결과. 쌓기는 그림 자리를 오프셋만으로 정하는
/// 형상의 계약이라, 호스트 문단에 보이는 글자가 있으면 기존 경로에 남긴다(None).
/// 그 문단의 그림은 글줄 흐름을 따라 놓이고(좁은 칸에서는 이미 차례로 아래에
/// 놓인다), 높이 측정도 글줄과 그림 흐름으로 한다. 쌓기를 더하면 같은 이동을
/// 두 번 하거나 행을 이중으로 키운다.
pub(crate) fn cell_paragraph_no_overlap_square_stack(
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<CellNoOverlapSquareStack> {
    let host = paragraphs.get(para_idx)?;
    if !host.text.trim().is_empty() {
        return None;
    }
    cell_no_overlap_square_stack(&host.controls, dpi, false)
}

/// 저장 줄 없는 칸 호스트 문단의 어울림 그림이 음수 세로 오프셋으로 문단 원점 위로
/// 올라가는 양(px, 0 이하). 칸 내용 위(`room_above` px 위)로는 올라가지 않는다.
/// 한컴은 칸의 둘째 이후 문단에 달린 그림을 오프셋만큼 올려 놓고, 뒤 글줄도 그 그림
/// 바닥 아래에 둔다(사진 행 높이가 오프셋만큼 낮다).
pub(crate) fn cell_square_host_picture_lift(
    common: &crate::model::shape::CommonObjAttr,
    room_above: f64,
    dpi: f64,
) -> f64 {
    hwpunit_to_px(signed_hwpunit(common.vertical_offset).min(0), dpi).max(-room_above.max(0.0))
}

/// 칸 문단 중 저장 줄 없는 어울림 그림 호스트가 있는가(그 뒤 글줄을 그림 아래로 내리는 칸).
pub(crate) fn cell_has_square_text_obstacle_host(paragraphs: &[Paragraph], dpi: f64) -> bool {
    (0..paragraphs.len()).any(|idx| {
        crate::renderer::para_has_no_stored_line_segs(&paragraphs[idx])
            && cell_paragraph_square_text_obstacles(paragraphs, idx, dpi).is_some()
    })
}

/// 칸 문단 `para_idx` 의 어울림 그림이 같은 칸 뒤 글줄을 막는 상자들.
/// 한컴은 그림이 쌓였든(#8576), 한 줄로 나란하든, 겹침 허용이든 어울림 그림이
/// 줄 띠의 폭을 막으면 글줄을 그 아래로 보낸다. 범위는 쌓기와 같다: 호스트 문단에
/// 보이는 글자가 없고, 글자처럼 취급 아님 + Square 그림이 문단 기준 위쪽 정렬·
/// 문단/단 기준 왼쪽 정렬(오프셋만으로 자리가 정해지는 형상)일 때만 돌려준다.
/// 음수 세로 오프셋은 그대로 둔다. 칸 내용 위로는 나가지 않게 쓰는 쪽이 묶는다
/// (`cell_square_host_picture_lift`).
pub(crate) fn cell_paragraph_square_text_obstacles(
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<CellSquareTextObstacles> {
    let host = paragraphs.get(para_idx)?;
    if !host.text.trim().is_empty() {
        return None;
    }
    let stack = cell_no_overlap_square_stack(&host.controls, dpi, false);
    let mut boxes = Vec::new();
    let mut horz_rel_to = None;
    for (control_idx, control) in host.controls.iter().enumerate() {
        let Control::Picture(picture) = control else {
            continue;
        };
        let common = &picture.common;
        if common.treat_as_char || !matches!(common.text_wrap, TextWrap::Square) {
            continue;
        }
        if !matches!(common.vert_rel_to, VertRelTo::Para)
            || !matches!(common.vert_align, VertAlign::Top)
            || !matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
            || !matches!(common.horz_align, HorzAlign::Left)
            || *horz_rel_to.get_or_insert(common.horz_rel_to) != common.horz_rel_to
        {
            return None;
        }
        if let Some(index) = stack
            .as_ref()
            .and_then(|stack| stack.members.iter().position(|&m| m == control_idx))
        {
            boxes.push(stack.as_ref()?.boxes[index]);
            continue;
        }
        let x0 = i64::from(signed_hwpunit(common.horizontal_offset));
        let outer_w = i64::from(signed_hwpunit(common.width))
            + i64::from(common.margin.left)
            + i64::from(common.margin.right);
        let outer_h = i64::from(signed_hwpunit(common.height))
            + i64::from(common.margin.top)
            + i64::from(common.margin.bottom);
        if outer_w <= 0 || outer_h <= 0 {
            return None;
        }
        let y0 = i64::from(signed_hwpunit(common.vertical_offset));
        boxes.push((
            hwpunit_to_px(x0 as i32, dpi),
            hwpunit_to_px((x0 + outer_w) as i32, dpi),
            hwpunit_to_px(y0 as i32, dpi),
            hwpunit_to_px((y0 + outer_h) as i32, dpi),
        ));
    }
    (!boxes.is_empty()).then_some(CellSquareTextObstacles { boxes })
}

/// 칸 한 문단의 어울림(Square) 그림이 '겹침 허용 안 함'이면 한컴은 뒤 그림을
/// 앞 그림과 겹치지 않게 그 아래로 내려 놓는다(그림 높이 간격으로 쌓이고,
/// 모자라면 칸이 늘어난다). 그림 배치·칸 세로 정렬·칸 높이 측정이 이 한 결과를
/// 같이 써야 쌓인 범위가 장부마다 갈리지 않는다.
///
/// 범위는 좁게 둔다: 글자처럼 취급 아님 + Square + 겹침 허용 안 함 그림만 쌓고,
/// 그 그림이 문단 기준 위쪽 정렬·문단/단 기준 왼쪽 정렬(오프셋만으로 자리가
/// 정해지는 형상)이 아니면 기존 경로에 남긴다(None). 실제로 내려간 그림이
/// 없어도 None 이다. 음수 세로 오프셋은 문단 원점 위로 나가지 않는다(배치가
/// 칸 안으로 묶는 것과 같다). 상자는 바깥 여백을 포함한다.
pub(crate) fn cell_no_overlap_square_stack(
    controls: &[Control],
    dpi: f64,
    restart_at_fragment_origin: bool,
) -> Option<CellNoOverlapSquareStack> {
    struct StackBox {
        control_idx: usize,
        x0: i64,
        x1: i64,
        y: i64,
        outer_h: i64,
        visual_h: i64,
    }
    let mut boxes: Vec<StackBox> = Vec::new();
    let mut horz_rel_to = None;
    for (control_idx, control) in controls.iter().enumerate() {
        let Control::Picture(picture) = control else {
            continue;
        };
        let common = &picture.common;
        if common.treat_as_char
            || common.allow_overlap
            || !matches!(common.text_wrap, TextWrap::Square)
        {
            continue;
        }
        if !matches!(common.vert_rel_to, VertRelTo::Para)
            || !matches!(common.vert_align, VertAlign::Top)
            || !matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
            || !matches!(common.horz_align, HorzAlign::Left)
            || *horz_rel_to.get_or_insert(common.horz_rel_to) != common.horz_rel_to
        {
            return None;
        }
        let x0 = i64::from(signed_hwpunit(common.horizontal_offset));
        let (width, height) = if restart_at_fragment_origin {
            picture_flow_frame_size_hu(picture)
        } else {
            (signed_hwpunit(common.width), signed_hwpunit(common.height))
        };
        let outer_w =
            i64::from(width) + i64::from(common.margin.left) + i64::from(common.margin.right);
        let visual_h = i64::from(height);
        let outer_h = visual_h + i64::from(common.margin.top) + i64::from(common.margin.bottom);
        if outer_w <= 0 || visual_h <= 0 {
            return None;
        }
        boxes.push(StackBox {
            control_idx,
            x0,
            x1: x0 + outer_w,
            y: if restart_at_fragment_origin {
                0
            } else {
                i64::from(signed_hwpunit(common.vertical_offset).max(0))
            },
            outer_h,
            visual_h: visual_h + i64::from(common.margin.top),
        });
    }
    if boxes.len() < 2 {
        return None;
    }
    let mut shifts = Vec::new();
    let mut bottom = 0i64;
    for index in 0..boxes.len() {
        let (placed, rest) = boxes.split_at_mut(index);
        let current = &mut rest[0];
        let original_y = current.y;
        // 앞 그림과 겹치면 그 그림 아래로 내리고, 내린 자리에서 다시 확인한다.
        while let Some(lower) = placed
            .iter()
            .filter(|prev| {
                current.x0 < prev.x1
                    && prev.x0 < current.x1
                    && current.y < prev.y + prev.outer_h
                    && prev.y < current.y + current.outer_h
            })
            .map(|prev| prev.y + prev.outer_h)
            .max()
        {
            current.y = lower;
        }
        if current.y > original_y {
            shifts.push((
                current.control_idx,
                hwpunit_to_px((current.y - original_y) as i32, dpi),
            ));
        }
        bottom = bottom.max(current.y + current.visual_h);
    }
    (!shifts.is_empty()).then(|| CellNoOverlapSquareStack {
        members: boxes.iter().map(|b| b.control_idx).collect(),
        boxes: boxes
            .iter()
            .map(|b| {
                (
                    hwpunit_to_px(b.x0 as i32, dpi),
                    hwpunit_to_px(b.x1 as i32, dpi),
                    hwpunit_to_px(b.y as i32, dpi),
                    hwpunit_to_px((b.y + b.outer_h) as i32, dpi),
                )
            })
            .collect(),
        shifts,
        bottom: hwpunit_to_px(bottom as i32, dpi),
    })
}

/// A single whitespace host line and its parallel flow pictures share an
/// origin, but the line and the picture band have separate fragment owners.
/// Explicit newlines, visible text, inline objects and distinct bands keep
/// their own line/anchor contracts.
pub(crate) fn parallel_cell_picture_band_height(para: &Paragraph, dpi: f64) -> Option<f64> {
    if !para.text.trim().is_empty()
        || para.text.contains(['\r', '\n'])
        || para.line_segs.len() > 1
        || !para.controls.iter().all(|control| {
            matches!(control,
                Control::Picture(picture) if picture.common.flow_with_text
                    && picture.common.text_wrap == TextWrap::Square
                    && picture.common.vert_align == VertAlign::Top
            )
        })
    {
        return None;
    }
    parallel_cell_float_band_height(&para.controls, dpi)
}

/// 재조판된 빈 블록 표 host는 자기 글줄과 표의 흐름 원점을 공유한다.
/// 셀 배치가 같은 흐름 상자로 소비하는 음수 오프셋도 글줄을 별도로 더하지 않는다.
/// 양수 오프셋의 빈 띠, 뒤의 빈 문단, 본문·필드·TAC·실제 저장 줄은 별도 계약이다.
/// 단 정의는 흐름을 설정하며 자체 글줄을 만들지 않는다.
pub(crate) fn reflow_block_table_host_occupied_height(
    para: &Paragraph,
    line_height: f64,
    table_height: f64,
) -> Option<f64> {
    if !crate::renderer::para_has_no_stored_line_segs(para) || !para.text.is_empty() {
        return None;
    }
    let mut has_table = false;
    for control in &para.controls {
        match control {
            Control::Table(table)
                if !table.common.treat_as_char
                    && table.common.flow_with_text
                    && table.common.text_wrap == TextWrap::TopAndBottom
                    && table.common.vert_rel_to == VertRelTo::Para
                    && table.common.vert_align == VertAlign::Top
                    && signed_hwpunit(table.common.vertical_offset) <= 0 =>
            {
                has_table = true;
            }
            Control::ColumnDef(_) => {}
            _ => return None,
        }
    }
    has_table.then_some(line_height.max(table_height))
}

/// 재조판된 빈 블록 표 host 문단의 흐름 높이. 표와 별개인 폭을 가진 줄은 표 아래에 놓인다.
pub(crate) fn reflow_block_table_host_flow_height(
    para: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
    line_height: f64,
    table_height: f64,
) -> Option<f64> {
    let occupied = reflow_block_table_host_occupied_height(para, line_height, table_height)?;
    Some(
        if crate::renderer::reflow_float_host_line::cell_host_line_follows_table(para, styles, dpi)
        {
            line_height + table_height
        } else {
            occupied
        },
    )
}

/// 문단에서 자리를 차지하는 유일한 컨트롤인 표. 책갈피와 책갈피 필드는 글자 위치만 표시하고
/// 줄·띠를 점유하지 않으므로 세지 않는다(#10914: 표 + 공백 + `%bmk` 필드).
fn sole_occupying_table(para: &Paragraph) -> Option<&Table> {
    let mut occupying = para.controls.iter().filter(|control| {
        !matches!(control, Control::Bookmark(_))
            && !matches!(control, Control::Field(field)
                if field.field_type == crate::model::control::FieldType::Bookmark)
    });
    match (occupying.next(), occupying.next()) {
        (Some(Control::Table(table)), None) => Some(table.as_ref()),
        _ => None,
    }
}

/// Literal whitespace after a paragraph-relative block object still owns a
/// text line. Its saved line slot follows the object's outer box; a zero-text
/// anchor owns only the object band. Inline, wrapping and multiple-object hosts
/// require their own composed text/object ordering.
fn block_table_trailing_whitespace_line_hu(
    para: &Paragraph,
    table: &Table,
    control_index: usize,
) -> Option<i32> {
    if para.text.is_empty()
        || !para.text.chars().all(char::is_whitespace)
        || !sole_occupying_table(para).is_some_and(|sole| std::ptr::eq(sole, table))
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || signed_hwpunit(table.common.vertical_offset) != 0
        || para.control_text_positions().get(control_index).copied()? >= para.text.chars().count()
        || para.line_segs.len() != 1
    {
        return None;
    }
    let line = &para.line_segs[0];
    // 음수 줄간격도 원본 호스트의 다음 줄 전진에 포함된다.
    // 100% 미만 간격을 0으로 올리면 표 뒤 본문을 불필요하게 밀어낸다.
    let advance = line.line_height.checked_add(line.line_spacing)?;
    (line.line_height > 0
        && advance > 0
        && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .then_some(advance)
}

/// 첫 개체 뒤의 한 줄 공백도 실제 글줄이다. 빈 개체 앵커와 달리
/// 자리차지 표 뒤에서 자신의 줄 상자를 소비한다. 여러 줄·캡션·별도 앵커는
/// 각각의 기존 줄 구성과 개체 상자 계약을 유지한다.
fn whitespace_follows_block_table(para: &Paragraph) -> bool {
    let Some(table) = sole_occupying_table(para) else {
        return false;
    };
    !para.text.is_empty()
        && para.text.chars().all(char::is_whitespace)
        && !para.text.contains(['\r', '\n'])
        && para.char_offsets.len() == para.text.chars().count()
        && para.control_text_positions().first() == Some(&0)
        && is_para_topbottom_float(&table.common)
        && table.common.flow_with_text
        && table.common.vert_align == VertAlign::Top
        && table.common.vertical_offset == 0
        && table.caption.is_none()
}

/// 표는 다음 쪽 맨 위로 넘어가고 공백 줄은 앞쪽 끝에 남은 저장 배치. 되감긴 뒤 문단의 첫 줄이
/// 새 쪽에서 표 바깥 상자 하나만큼만 내려와 있으면 그 사이에 공백 줄이 없다(07148 문단 123 안쪽
/// 문단 60: 줄 64216, 표 141 + 1582 + 141 = 뒤 문단 줄 1864).
fn whitespace_line_stays_on_previous_page(paragraphs: &[Paragraph], index: usize) -> bool {
    let (Some(para), Some(next)) = (paragraphs.get(index), paragraphs.get(index + 1)) else {
        return false;
    };
    let (Some(table), [host], Some(after)) = (
        sole_occupying_table(para),
        para.line_segs.as_slice(),
        next.line_segs.first(),
    ) else {
        return false;
    };
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    !para.stored_text_partition_is_dirty()
        && !next.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && !next.cell_format_vpos_dirty
        && host.tag & synthetic == 0
        && after.tag & synthetic == 0
        && after.vertical_pos < host.vertical_pos
        && i64::from(after.vertical_pos)
            == i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
}

/// 문단 목록 안에서 `whitespace_follows_block_table` 의 공백 줄이 표와 같은 흐름에 있는가.
pub(crate) fn whitespace_line_follows_block_table(paragraphs: &[Paragraph], index: usize) -> bool {
    paragraphs
        .get(index)
        .is_some_and(whitespace_follows_block_table)
        && !whitespace_line_stays_on_previous_page(paragraphs, index)
}

/// 문단 목록 안에서 `block_table_trailing_whitespace_line_hu` 의 줄 전진을 소비하는가.
pub(crate) fn trailing_whitespace_line_in_flow_hu(
    paragraphs: &[Paragraph],
    index: usize,
    table: &Table,
    control_index: usize,
) -> Option<i32> {
    block_table_trailing_whitespace_line_hu(paragraphs.get(index)?, table, control_index)
        .filter(|_| !whitespace_line_stays_on_previous_page(paragraphs, index))
}

/// 글자 없는 host 의 문단 기준 자리차지 표와 그림이 바깥 상자째 차례로 쌓여 저장 줄에 닿는다.
/// 줄 vpos = 앞 문단 끝 + Σ(표 위 여백 + 본체 + 아래 여백) + Σ(그림 위 여백 + 본체 + 아래 여백)
/// 이면 각 개체는 제 위 여백 아래에서 시작한다(1490000-200800034 구역 1 문단 975: 원점 8400 +
/// 표 141 + 18315 + 141 + 그림 22212 = 줄 49209. 한/글 2020 Print 79쪽 표 첫 줄이 원점 + 141HU).
/// 조판의 host 줄 배치와 출력의 표 원점이 같은 판정을 쓴다.
pub(crate) fn stored_empty_host_table_picture_stack_reaches_line(
    para: &Paragraph,
    prev: Option<&Paragraph>,
) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};
    let [seg] = para.line_segs.as_slice() else {
        return false;
    };
    if !para.text.is_empty() || seg.tag & 0x80000000 != 0 || seg.line_height <= 0 {
        return false;
    }
    let (mut tables, mut pictures, mut bands) = (0usize, 0usize, 0i64);
    for control in &para.controls {
        match control {
            Control::Table(table) if is_para_topbottom_float(&table.common) => {
                tables += 1;
                bands += i64::from(table.outer_margin_top)
                    + i64::from(table.common.height)
                    + i64::from(table.outer_margin_bottom);
            }
            Control::Picture(picture)
                if !picture.common.treat_as_char
                    && matches!(picture.common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(picture.common.vert_rel_to, VertRelTo::Para)
                    && picture.caption.is_none() =>
            {
                pictures += 1;
                bands += i64::from(picture.common.height)
                    + i64::from(picture.common.margin.top)
                    + i64::from(picture.common.margin.bottom);
            }
            _ => return false,
        }
    }
    let Some(origin) = prev.and_then(|prev| prev.line_segs.last()).map(|last| {
        i64::from(last.vertical_pos)
            + i64::from(last.line_height)
            + i64::from(last.line_spacing.max(0))
    }) else {
        return false;
    };
    tables > 0 && pictures > 0 && i64::from(seg.vertical_pos) == origin + bands
}

/// 글자 없는 앵커 문단의 저장 줄이 자리차지 표 뒤에서 제 줄 상자를 소비하는가.
///
/// 저장 사다리가 두 등식을 모두 닫을 때만 인정한다: 호스트 줄의 `vpos`가
/// `문단 원점 + 표 바깥 상자`이고, 다음 문단의 첫 줄이 `호스트 줄 + lh + ls`에 놓인다.
/// (1490000-200800034 설문지 칸: 2160 + 6080 = 8240, 8240 + 1920 = 10160.)
/// 다음 문단이 호스트 줄과 같은 자리에서 시작하는 빈 앵커는 표 띠만 소유한다.
pub(crate) fn stored_empty_anchor_line_follows_block_table(
    paragraphs: &[Paragraph],
    index: usize,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let para = paragraphs.get(index)?;
    let [Control::Table(table)] = para.controls.as_slice() else {
        return None;
    };
    let ([line], Some(next)) = (
        para.line_segs.as_slice(),
        paragraphs.get(index + 1)?.line_segs.first(),
    ) else {
        return None;
    };
    let authentic = |seg: &LineSeg| {
        seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.line_height > 0
            && seg.line_spacing >= 0
    };
    if !para.text.is_empty()
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.vert_align != VertAlign::Top
        // 문단 위로 올리는 음수 오프셋은 띠를 줄이지 않는다. 아래 등식이 그 띠를 직접 닫는다.
        || signed_hwpunit(table.common.vertical_offset) > 0
        || table.caption.is_some()
        || !authentic(line)
        || !authentic(next)
        || paragraphs[index.saturating_sub(1)..=index + 1]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
    {
        return None;
    }
    let origin = match index.checked_sub(1) {
        None => 0,
        Some(previous) => {
            let previous = &paragraphs[previous];
            let last = previous.line_segs.last()?;
            if !previous.controls.is_empty() || !authentic(last) {
                return None;
            }
            i64::from(last.vertical_pos)
                + i64::from(last.line_height)
                + i64::from(last.line_spacing)
        }
    };
    let band = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let slot = line.line_height.checked_add(line.line_spacing)?;
    (i64::from(line.vertical_pos) == origin + band
        && i64::from(next.vertical_pos) == i64::from(line.vertical_pos) + i64::from(slot))
    .then_some(slot)
}

/// 글줄과 같은 문단의 글자처럼 취급 표 하나를 저장 줄 상자가 그대로 품는가.
///
/// 표의 제어 문자가 속한 저장 줄의 높이가 `표 높이 + 위·아래 바깥여백`과 같으면
/// 그 줄이 표의 세로 자리 전체다(1490000-200800034 설문지 칸: 3449 + 568 = 4017).
/// 줄 뒤에 표 높이를 다시 더하지 않는다.
pub(crate) fn stored_line_holds_inline_table(para: &Paragraph) -> bool {
    use crate::model::paragraph::LineSeg;
    let [Control::Table(table)] = para.controls.as_slice() else {
        return false;
    };
    if !table.common.treat_as_char
        || para.text.trim().is_empty()
        || para.line_segs.len() < 2
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return false;
    }
    // 표의 줄과 바로 뒤 글줄은 보이는 글자 위치가 같다. 배치와 같은 제어 슬롯 축에서
    // 소유 줄을 먼저 고른다. 글자 위치로 압축하면 표 다음 줄까지 표의 줄로 보게 된다.
    let Some(line_index) = crate::renderer::layout::control_line_seg_index(para, 0) else {
        return false;
    };
    // 표가 첫 줄에 있어도, 같은 줄에 표 앞 공백이 있어도 같다. 그 줄의 글자가 모두
    // 공백이고 줄 높이가 표 바깥 상자이면 그 줄이 표의 세로 자리다(한/글 2020: 광주광역시
    // 정비 조례 별지 6쪽 — 공백 두 칸과 3×7 표만 든 첫 줄 8257HU 가 표 높이 + 위·아래 바깥
    // 여백이고, 둘째 줄이 「2) 주택접도율 현황」이다. 표를 글줄 뒤에 다시 쌓으면 표 높이만큼
    // 두 번 세고 그린다).
    let line_start = para.line_seg_text_start(line_index);
    let line = &para.line_segs[line_index];
    // 표가 시작하는 줄 안의 글자만 검사한다. 다음 줄의 첫 글자는 이 범위 밖이다.
    let start = para.utf16_pos_to_char_idx(line_start);
    let end = if line_index + 1 < para.line_segs.len() {
        para.utf16_pos_to_char_idx(para.line_seg_text_start(line_index + 1))
    } else {
        para.text.chars().count()
    };
    start <= end
        && para
            .text
            .chars()
            .skip(start)
            .take(end - start)
            .all(char::is_whitespace)
        && i64::from(line.line_height)
            == i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
}

/// `control_index` 뒤의 글자처럼 놓인 표가 저장 둘째 줄 이후에 있는가.
///
/// 이때 표 앞 줄의 전진은 표를 놓는 쪽이 저장 줄 원점 차이로 더한다. 떠 있는 개체가 같은 줄의
/// 전진을 먼저 더하면 표가 그만큼 아래로 밀린다.
pub(crate) fn later_stored_line_holds_inline_table(para: &Paragraph, control_index: usize) -> bool {
    use crate::model::paragraph::LineSeg;
    if para
        .line_segs
        .iter()
        .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return false;
    }
    para.controls
        .iter()
        .enumerate()
        .skip(control_index + 1)
        .any(|(index, control)| {
            matches!(control, Control::Table(table) if table.common.treat_as_char)
                && crate::renderer::layout::control_line_seg_index(para, index).is_some_and(
                    |line| {
                        line > 0
                            && para.line_segs[..=line]
                                .windows(2)
                                .all(|pair| pair[1].vertical_pos > pair[0].vertical_pos)
                    },
                )
        })
}

/// 문단의 표가 모두 글자처럼 취급 표이고, 보이는 글자와 함께 놓인 저장 줄이 그 바깥 상자를 품는가.
///
/// 표만 든 줄은 [`stored_line_holds_inline_table`]이 판정한다. 여기서는 글줄 배치가 표를
/// 글자와 함께 그린다. 줄 높이가 `표 높이 + 위·아래 바깥여백` 이상이면 그 줄이 표의
/// 세로 자리 전체이므로 글줄 뒤에 표 높이를 다시 더하지 않는다(문서 이슈 #173 3쪽: 「현행」 표
/// 1383HU 와 글이 함께 든 첫 줄이 1383HU 다).
pub(crate) fn stored_text_lines_hold_inline_tables(para: &Paragraph) -> bool {
    use crate::model::paragraph::LineSeg;
    if para.line_segs.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return false;
    }
    let line_has_visible_text = |index: usize| {
        let start = para.utf16_pos_to_char_idx(para.line_seg_text_start(index));
        let end = if index + 1 < para.line_segs.len() {
            para.utf16_pos_to_char_idx(para.line_seg_text_start(index + 1))
        } else {
            para.text.chars().count()
        };
        para.text
            .chars()
            .skip(start)
            .take(end.saturating_sub(start))
            .any(|c| !c.is_whitespace())
    };
    let mut tables = para
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| match control {
            Control::Table(table) => Some((index, table)),
            _ => None,
        })
        .peekable();
    tables.peek().is_some()
        && tables.all(|(index, table)| {
            table.common.treat_as_char
                && crate::renderer::layout::control_line_seg_index(para, index).is_some_and(
                    |line| {
                        i64::from(para.line_segs[line].line_height)
                            >= i64::from(table.common.height)
                                + i64::from(table.outer_margin_top)
                                + i64::from(table.outer_margin_bottom)
                            && line_has_visible_text(line)
                    },
                )
        })
}

/// 제한 없는 문단 기준 자리차지 개체는 셀 내용 clip 밖에서도 그린다.
/// 실제 개체 주소는 CellContext로 보존하며 부모 글줄의 clip은 유지한다.
/// 칸 안 개체의 세로 기준이 `쪽`·`종이`이면 칸이 아니라 현재 쪽에서 위치를 잰다.
/// 한/글 2020 Print(#9833 0254 12쪽)는 중첩 표 제목 칸에 둔 종이 기준 차트 그림을
/// 저장 오프셋 그대로 용지 좌표에 그린다. 글자처럼 취급 개체는 줄 흐름을 따른다.
pub(crate) fn page_anchored_cell_object(common: &CommonObjAttr) -> bool {
    !common.treat_as_char && matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
}

pub(crate) fn unrestricted_cell_float(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && !common.flow_with_text
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
}

/// 앞 자리차지 표와 같은 문단 원점에 놓인 전폭 어울림 표의 뒤 글줄.
/// 제어 두 개가 가시 본문보다 먼저 저장되고 첫 표의 외곽을 지난 오프셋에서
/// 뒤 표가 시작한다. 원본 한컴 인쇄에서는 두 표를 먼저 배치한 뒤 마지막
/// 조각 아래에 호스트 글줄을 한 번 내보낸다.
pub(crate) fn stored_coanchored_square_suffix(para: &Paragraph, table: &Table) -> bool {
    let [Control::Table(first), Control::Table(last)] = para.controls.as_slice() else {
        return false;
    };
    if !std::ptr::eq(last.as_ref(), table)
        || !is_para_topbottom_float(&first.common)
        || !first.common.flow_with_text
        || first.common.vert_rel_to != VertRelTo::Para
        || signed_hwpunit(first.common.vertical_offset) != 0
        || table.common.treat_as_char
        || table.common.text_wrap != TextWrap::Square
        || !table.common.flow_with_text
        || !table.common.allow_overlap
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.vert_align != VertAlign::Top
        || table.common.horz_rel_to != HorzRelTo::Page
        || table.common.horz_align != HorzAlign::Left
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !para_has_non_whitespace_text(para)
        || para.line_segs.is_empty()
        || para.line_segs.iter().any(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.segment_width <= 0
        })
    {
        return false;
    }
    let Some(&first_text) = para.char_offsets.first() else {
        return false;
    };
    let positions = para.control_utf16_positions();
    let width = i64::from(para.line_segs[0].segment_width);
    let first_outer_height = i64::from(first.common.height)
        + i64::from(first.outer_margin_top)
        + i64::from(first.outer_margin_bottom);
    // 확장 제어 둘은 모두 첫 가시 문자보다 앞선 원본 UTF-16 슬롯을 소유한다.
    matches!(positions.as_slice(), [a, b] if a < b && b.checked_add(8).is_some_and(|end| end <= first_text))
        && i64::from(first.common.width) >= width
        && i64::from(table.common.width)
            + i64::from(signed_hwpunit(table.common.horizontal_offset).max(0))
            >= width
        && i64::from(signed_hwpunit(table.common.vertical_offset)) >= first_outer_height
}

/// The renderer defers visible TopAndBottom host text unless the saved lines
/// independently place that text above the object. A Square host remains an
/// opening text fragment. Reuse this ownership when converting a line origin
/// to the paragraph origin before leading space.
pub(crate) fn partial_table_defers_visible_host(
    para: &Paragraph,
    table: &Table,
    control_index: usize,
) -> bool {
    stored_coanchored_square_suffix(para, table)
        || (!table.common.treat_as_char
            && is_para_topbottom_float(&table.common)
            && table.layout_page_break() == TablePageBreak::RowBreak
            && para_has_non_whitespace_text(para)
            && !super::layout::stored_host_lines_precede_float(para, table, control_index))
}

pub(crate) fn partial_table_opening_host_owns_lead(
    para: &Paragraph,
    table: &Table,
    control_index: usize,
    host_was_emitted: bool,
) -> bool {
    !host_was_emitted
        && !table.common.treat_as_char
        && !partial_table_defers_visible_host(para, table, control_index)
        && para.text.chars().any(|c| c > '\u{001f}' && c != '\u{fffc}')
}

/// 조정 가능한 재조판 표는 셀의 선언 최소 높이와 현재 내용으로 행을 구성한다.
/// 단일 행도 개체의 이전 바깥 높이를 최소값으로 다시 받으면 줄 수가 줄어든 뒤
/// 빈 공간과 Center 이동이 남는다. 보호·noAdjust·저장 줄 표는 원래 프레임을 쓴다.
pub(crate) fn reflow_table_uses_row_height_constraints(table: &Table) -> bool {
    !table.common.treat_as_char
        && !table.common.size_protect
        && table.raw_table_record_attr & 0x08 == 0
        && table.row_count > 0
        && !table.cells.is_empty()
        && table.cells.iter().all(|cell| {
            !cell.paragraphs.is_empty()
                && cell
                    .paragraphs
                    .iter()
                    .all(crate::renderer::para_has_no_stored_line_segs)
        })
}

/// 새 표의 외곽 높이는 글줄을 포함한 추정치다. 행으로 배치하는 동안에는
/// 크기 조절과 저장 모두 칸의 최소 높이와 실제 내용을 기준으로 삼는다.
pub(crate) fn is_new_table_laid_out_by_rows(table: &Table) -> bool {
    table
        .cells
        .iter()
        .flat_map(|cell| &cell.paragraphs)
        .any(|paragraph| paragraph.created_table_cell)
        && reflow_table_uses_row_height_constraints(table)
}

/// 부모의 중첩 표 예약도 자식 행 배치와 같은 최소 높이 소유자를 사용한다.
/// 재조판 행이 이미 셀 선언과 내용을 담았다면 옛 개체 상자로 다시 늘리지 않는다.
pub(crate) fn table_body_height_with_declared_floor(table: &Table, measured: f64, dpi: f64) -> f64 {
    if reflow_table_uses_row_height_constraints(table) {
        measured
    } else {
        measured.max(crate::renderer::hwpunit_to_px(
            table.common.height as i32,
            dpi,
        ))
    }
}

/// 자리차지 개체가 흐름에 추가하는 문단 기준 앞 공간.
/// 음수 오프셋은 앞 공간을 만들지 않는다. 셀의 가운데 정렬도 이 점유 프레임을
/// 소비하므로 음수 저장값을 별도의 정렬 이동으로 다시 적용하지 않는다.
/// [#8688] 빈 문단의 저장 글줄이 문단 기준 자리차지 그림 아래로 밀려 따로 한 줄을 차지하는가.
/// 한/글 2024 Print 합성(오프셋 0, 저장 줄 1100HU·폭 40932HU, 그림 39249HU): 1행 표의 행 =
/// 안 여백 + 그림 + 글줄. 오프셋이 줄 높이 이상이면(#4138, 2202HU) 글줄은 그림 위 공간에
/// 놓인다. 저장 줄 폭이 0이거나(exam_science 4쪽, #6660) 줄이 그림 높이를 덮으면 줄은 그림
/// 자리에 흡수된다.
pub(crate) fn topbottom_host_line_below(
    line: &crate::model::paragraph::LineSeg,
    common: &CommonObjAttr,
) -> bool {
    line.segment_width > 0
        && topbottom_flow_vertical_offset_hu(common) < line.line_height
        && line.line_height < signed_hwpunit(common.height)
}

/// [#10129] 글 호스트의 저장 줄이 모두 문단 기준 자리차지 표 위 공간에서 끝나고, 다음 문단의
/// 저장 첫 줄이 그 표의 바깥 아래끝에 놓였는가. 그러면 문단은 띠 아래끝에서 닫히고 호스트의
/// 뒤 간격은 띠 안에 묻힌다 — 흐름이 그 위에 뒤 간격을 다시 더하지 않는다.
///
/// 띠 아래끝 = 첫 줄 vpos + 세로 오프셋 + 바깥 위 여백 + 표 높이 + 바깥 아래 여백.
/// 한/글 저장 사다리 근거: 1,770개 HWP(samples·10k 오라클)의 이 형상 216건 중 다음 문단 첫 줄이
/// 띠 아래끝보다 뒤에 저장된 사례는 0건이고, 뒤 간격이 있는 66건도 정확히 띠 아래끝에 놓인다.
/// 그 등식이 성립할 때만 인정하며, 저장 줄이 낡았거나 편집된 문단은 증거로 쓰지 않는다.
pub(crate) fn stored_host_lines_close_at_table_band_end(
    para: &crate::model::paragraph::Paragraph,
    next: &crate::model::paragraph::Paragraph,
    table: &Table,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let common = &table.common;
    let valid = |p: &crate::model::paragraph::Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.is_empty()
            && p.line_segs.iter().all(|line| {
                line.line_height > 0 && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
    };
    if common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || !is_para_topbottom_float(common)
        || common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || signed_hwpunit(common.height) <= 0
        || !valid(para)
        || !valid(next)
        || !para_has_non_whitespace_text(para)
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
    {
        return false;
    }
    let (Some(first), Some(last), Some(successor)) = (
        para.line_segs.first(),
        para.line_segs.last(),
        next.line_segs.first(),
    ) else {
        return false;
    };
    let offset = i64::from(signed_hwpunit(common.vertical_offset));
    let first_vpos = i64::from(first.vertical_pos);
    let line_end =
        i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing);
    let band_end = first_vpos
        + offset
        + i64::from(table.outer_margin_top)
        + i64::from(signed_hwpunit(common.height))
        + i64::from(table.outer_margin_bottom);
    offset >= line_end - first_vpos && i64::from(successor.vertical_pos) == band_end
}

/// 문단 기준 개체 프레임이 문단을 닫을 때 띠 아래끝 뒤에 더할 문단 뒤 간격.
/// 조판(`finish_paragraph_float_flow`)과 배치(`layout`)가 같은 값을 소비한다.
pub(crate) fn paragraph_float_closing_spacing_after(
    stored_ladder_is_source: bool,
    para: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
    spacing_after: f64,
) -> f64 {
    let closes_at_band_end = stored_ladder_is_source
        && next.is_some_and(|next| {
            matches!(para.controls.as_slice(), [Control::Table(table)]
                if stored_host_lines_close_at_table_band_end(para, next, table))
        });
    if closes_at_band_end {
        0.0
    } else {
        spacing_after
    }
}

pub(crate) fn topbottom_flow_vertical_offset_hu(common: &CommonObjAttr) -> i32 {
    signed_hwpunit(common.vertical_offset).max(0)
}

/// A non-overlapping, paragraph-flow table's top caption belongs to the
/// occupied outer box. A negative offset cannot move that caption before
/// the accepted flow origin while only the table body is checked for overlap.
pub(crate) fn captioned_table_flow_vertical_offset_hu(table: &Table) -> i32 {
    let common = &table.common;
    if !common.treat_as_char
        && common.flow_with_text
        && !common.allow_overlap
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top
        && table
            .caption
            .as_ref()
            .is_some_and(|caption| caption.direction == crate::model::shape::CaptionDirection::Top)
    {
        topbottom_flow_vertical_offset_hu(common)
    } else {
        signed_hwpunit(common.vertical_offset)
    }
}

/// A saved empty line after co-anchored, non-overlapping pictures closes the
/// continuation band. Pictures that fit the opening frame stay there even if
/// an earlier sibling was deferred. The original control indices remain owners.
#[derive(Debug, Clone)]
pub(crate) struct StoredPartitionedPictureCellFlow {
    pub controls: Vec<(usize, i32)>,
    pub opening_count: usize,
    pub opening_slack_hu: i32,
    pub closing_line_height_hu: i32,
}

impl StoredPartitionedPictureCellFlow {
    pub fn content_height_hu(&self) -> i32 {
        self.controls.iter().map(|(_, height)| height).sum::<i32>()
            + self.opening_slack_hu
            + self.closing_line_height_hu
    }
}

pub(crate) fn stored_partitioned_picture_cell_flow(
    cell: &crate::model::table::Cell,
    table: &Table,
) -> Option<StoredPartitionedPictureCellFlow> {
    use crate::model::paragraph::LineSeg;
    if table.common.treat_as_char
        || table.layout_page_break() == TablePageBreak::None
        || table.cell_spacing != 0
        || table.col_count != 1
        || cell.row_span != 1
        || cell.row + 1 != table.row_count
        || cell.dirty_flag
        || cell.text_direction != 0
    {
        return None;
    }
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if !para.text.is_empty()
        || para.empty_control_stream_position(0).is_none()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.column_type != crate::model::paragraph::ColumnBreakType::None
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
        || line.line_height <= 0
        || line.segment_width <= 0
        || para.controls.len() < 2
    {
        return None;
    }
    let mut pictures = Vec::new();
    let mut intersection_left = i32::MIN;
    let mut intersection_right = i32::MAX;
    let mut total = 0_i32;
    for (index, control) in para.controls.iter().enumerate() {
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        let height = signed_hwpunit(common.height);
        let width = signed_hwpunit(common.width);
        if common.treat_as_char
            || !common.flow_with_text
            || common.allow_overlap
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || common.horz_rel_to != HorzRelTo::Column
            || common.horz_align != HorzAlign::Left
            || signed_hwpunit(common.vertical_offset) > 0
            || common.margin.top != 0
            || common.margin.bottom != 0
            || picture.caption.is_some()
            || picture.shape_attr.rotation_angle.rem_euclid(360) != 0
            || height <= 0
            || width <= 0
        {
            return None;
        }
        let x = signed_hwpunit(common.horizontal_offset);
        intersection_left = intersection_left.max(x);
        intersection_right = intersection_right.min(x.checked_add(width)?);
        total = total.checked_add(height)?;
        pictures.push((index, height));
    }
    if intersection_left >= intersection_right {
        return None;
    }
    let consumed = total.checked_sub(line.vertical_pos)?;
    if consumed <= 0 {
        return None;
    }
    let previous_rows: i32 = table
        .cells
        .iter()
        .filter(|other| other.row < cell.row)
        .try_fold(0_i32, |sum, other| {
            (other.row_span == 1 && signed_hwpunit(other.height) > 0)
                .then(|| sum.checked_add(signed_hwpunit(other.height)))
                .flatten()
        })?;
    let opening_content = signed_hwpunit(table.common.height)
        .checked_sub(previous_rows)?
        .checked_sub(cell.effective_vertical_padding_hu(&table.padding))?;
    if opening_content < consumed {
        return None;
    }
    let mut remaining = opening_content;
    let mut opening = Vec::new();
    let mut deferred = Vec::new();
    for picture in pictures {
        if picture.1 <= remaining {
            remaining -= picture.1;
            opening.push(picture);
        } else {
            deferred.push(picture);
        }
    }
    // Authenticate the packing with the independently stored closing-line
    // origin. A stale declaration or manually edited source must not invent
    // a page owner merely because one picture happens to fit.
    if opening.is_empty()
        || deferred.is_empty()
        || opening.iter().map(|(_, height)| height).sum::<i32>() != consumed
        || deferred.iter().map(|(_, height)| height).sum::<i32>() != line.vertical_pos
    {
        return None;
    }
    let opening_count = opening.len();
    opening.extend(deferred);
    opening_content
        .checked_add(line.vertical_pos)?
        .checked_add(line.line_height)?;
    Some(StoredPartitionedPictureCellFlow {
        controls: opening,
        opening_count,
        opening_slack_hu: remaining,
        closing_line_height_hu: line.line_height,
    })
}

/// 셀의 문단 기준 어울림 개체가 만드는 흐름 프레임의 앞 공간.
/// 흐름과 함께 이동하는 그림의 음수 오프셋은 앞 공간을 만들지 않는다.
/// 측정에서 양수 부분만 예약한 뒤 출력에서 음수 변위를 다시 적용하면
/// 세로 정렬한 프레임과 그림 원점이 갈라진다. 배경·절대배치 개체의
/// 의도된 음수 변위는 그대로 보존한다. 위쪽 정렬 자리차지 개체는 본문과 같은 규칙이다(문서 #1135
/// 16쪽: 오프셋 -500 인 그림의 칸은 줄 위치 1920 + 높이 27699 + 안 여백 282 만큼 커진다).
pub(crate) fn cell_wrap_vertical_offset_hu(common: &CommonObjAttr) -> i32 {
    if matches!(common.text_wrap, TextWrap::TopAndBottom) {
        return body_para_topbottom_vertical_offset_hu(common);
    }
    let offset = signed_hwpunit(common.vertical_offset);
    if !common.treat_as_char
        && common.flow_with_text
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(
            common.text_wrap,
            TextWrap::Square | TextWrap::Tight | TextWrap::Through
        )
    {
        offset.max(0)
    } else {
        offset
    }
}

/// 저장 줄이 바깥 여백 상자를 비켜 놓인 칸 안 어울림·자리차지 그림의 잉크 원점(HU).
/// 저장 `horzOffset`·`vertOffset` 은 여백 상자의 왼쪽 위를 가리키므로 그림은 왼쪽·위
/// 여백만큼 안쪽이다. 저장 줄 시작이 상자 너비와 맞지 않으면 `None` 이다.
pub(crate) fn stored_cell_square_picture_margin_origin_hu(
    para: &Paragraph,
    common: &CommonObjAttr,
) -> Option<(i32, i32)> {
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::Square | TextWrap::TopAndBottom)
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        || common.horz_align != HorzAlign::Left
    {
        return None;
    }
    let left = i32::from(common.margin.left);
    // 글줄 아래에서 시작하는 자리차지 그림도 오프셋이 바깥 여백 상자의 원점이다. 글 없는 문단의
    // 그림 띠와 같은 규칙이다(문서 이슈 #785 499쪽: 오프셋 6612 + 왼쪽 여백 907).
    if common.text_wrap == TextWrap::TopAndBottom {
        return (text_host_topbottom_picture_overlap_px(para, 96.0) > 0.0)
            .then(|| (left, i32::from(common.margin.top)));
    }
    let right = i32::from(common.margin.right);
    if left <= 0 {
        return None;
    }
    let box_right =
        signed_hwpunit(common.horizontal_offset) + left + signed_hwpunit(common.width) + right;
    para.line_segs
        .first()
        .is_some_and(|line| (line.column_start - box_right).abs() <= 4)
        .then_some((left, i32::from(common.margin.top)))
}

/// 칸 안 어울림 개체가 아래로 차지하는 바깥 여백. 칸 높이와 세로 정렬은 이 여백까지 내용으로
/// 센다(문서 #269 6쪽: 오프셋 331 + 높이 17008 + 아래 여백 1417 + 안 여백 282 = 표 높이 19038).
pub(crate) fn cell_wrap_outer_bottom_hu(common: &CommonObjAttr) -> i32 {
    if !common.treat_as_char
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(
            common.text_wrap,
            TextWrap::Square | TextWrap::Tight | TextWrap::Through
        )
    {
        i32::from(common.margin.bottom).max(0)
    } else {
        0
    }
}

/// 칸 안 어울림 개체가 옆에 글줄 자리를 남기지 않으면 그 문단의 줄은 개체 아래로 밀리고,
/// 저장 줄 위치는 음수 오프셋까지 더한 개체 바닥이다(문서 #269: 높이 16724 + 오프셋 -675 =
/// 줄 위치 16049). 배치 높이는 [`cell_wrap_vertical_offset_hu`] 로 음수를 0 으로 올려 재므로,
/// 줄이 개체 아래인지 가릴 때는 그 차이를 되돌린다.
pub(crate) fn cell_wrap_raised_offset_hu(common: &CommonObjAttr) -> i32 {
    if common.treat_as_char || !matches!(common.vert_rel_to, VertRelTo::Para) {
        return 0;
    }
    cell_wrap_vertical_offset_hu(common) - signed_hwpunit(common.vertical_offset)
}

/// 문단 기준 위쪽에 붙은 글 앞·뒤 개체를 쪽 영역 안으로 제한하면
/// 음수 오프셋은 문단 위끝까지 적용한다. 자유 배치의 저장 오프셋은 보존한다.
pub(crate) fn para_overlay_vertical_offset_hu(common: &CommonObjAttr) -> i32 {
    let offset = signed_hwpunit(common.vertical_offset);
    if !common.treat_as_char
        && common.flow_with_text
        && common.vert_rel_to == VertRelTo::Para
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
        && matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
    {
        offset.max(0)
    } else {
        offset
    }
}

/// 칸 안 그림의 문단 기준 세로 오프셋. 측정(`cell_wrap_object_visual_bottom`)과 배치가 같은
/// 값을 쓴다.
pub(crate) fn cell_picture_vertical_offset_hu(common: &CommonObjAttr) -> i32 {
    match common.text_wrap {
        TextWrap::InFrontOfText | TextWrap::BehindText => para_overlay_vertical_offset_hu(common),
        _ => cell_wrap_vertical_offset_hu(common),
    }
}

/// 글 없는 칸의 유일한 내용이 '쪽 영역 안으로 제한'한 글 앞 그림이면, 그림을 가진 문단 번호와
/// 가장 큰 그림 상자 높이(HU). 이 그림은 줄을 밀지 않지만 쪽 아래로 넘칠 수 없어서, 행이
/// 나뉘면 통째로 다음 조각에 놓인다.
pub(crate) fn restricted_overlay_picture_cell(
    cell: &crate::model::table::Cell,
) -> Option<(usize, i32)> {
    if cell.paragraphs.iter().any(|para| {
        !para.text.trim().is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
    }) {
        return None;
    }
    let mut hosts = cell
        .paragraphs
        .iter()
        .enumerate()
        .filter(|(_, para)| !para.controls.is_empty());
    let (index, host) = hosts.next()?;
    if hosts.next().is_some() {
        return None;
    }
    let mut height = 0;
    for control in &host.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        if common.treat_as_char
            || !common.flow_with_text
            || common.text_wrap != TextWrap::InFrontOfText
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || picture.caption.is_some()
        {
            return None;
        }
        height = height.max(i32::try_from(common.height).ok()?);
    }
    (height > 0 && u32::try_from(height).ok()? <= cell.height).then_some((index, height))
}

/// 본문 문단 기준 자리차지(TopAndBottom) 개체의 세로 오프셋. '쪽 영역 안으로 제한'
/// (`flow_with_text`)인 위쪽 정렬 개체의 음수 오프셋은 문단 원점 위로 올라가지 않는다
/// — 셀의 [`cell_wrap_vertical_offset_hu`] 와 같은 규칙이다. 한/글 2020·2022 Print 의
/// 공개 문서 그림 6건이 모두 음수 오프셋을 0 으로 본 자리에 있다(1351000-201800239 s0 pi785
/// −27507 → 앵커 줄, 6470000-201400005 pi415 −12874, 1240000-201200005 pi536 −34600,
/// 1130000-201300023 pi1717 −41977, 1490000-200900026 pi181 −1504, 1490000-200800034
/// pi919 −44943). 같은 문서의 오프셋을 −12000·−9000 으로 바꾼 한/글 2020 Print 탐침도
/// 앵커 줄에 둔다. 제한이 꺼진 개체·다른 정렬·글자처럼 취급 개체는 저장 오프셋 그대로다.
pub(crate) fn body_para_topbottom_vertical_offset_hu(common: &CommonObjAttr) -> i32 {
    let offset = signed_hwpunit(common.vertical_offset);
    if !common.treat_as_char
        && common.flow_with_text
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(common.text_wrap, TextWrap::TopAndBottom)
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        offset.max(0)
    } else {
        offset
    }
}

/// 문단이 품은 자리차지 그림·도형이 그 문단의 첫 줄을 아래로 미는 높이(HWPUNIT).
///
/// 문단 기준 위쪽 정렬 자리차지 개체 하나만 있을 때만 답한다. 여럿이면 쌓기 규칙이 따로 있고,
/// 표는 표 띠 규칙이 맡는다. 어울림·글 앞뒤 개체는 줄을 아래로 밀지 않으므로 세지 않는다. 줄이 개체 띠를 온전히 비켜 가는 저장 배치인지는 쓰는 쪽이 저장 줄의
/// 자리와 견주어 확인한다.
pub(crate) fn own_flow_object_push_hu(para: &Paragraph) -> Option<i32> {
    let mut objects = para
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Picture(picture) => Some(&picture.common),
            Control::Shape(shape) => Some(shape.common()),
            _ => None,
        })
        .filter(|common| {
            common.treat_as_char
                || !matches!(
                    common.text_wrap,
                    TextWrap::Square | TextWrap::BehindText | TextWrap::InFrontOfText
                )
        });
    let common = objects.next()?;
    if objects.next().is_some()
        || para
            .controls
            .iter()
            .any(|control| matches!(control, Control::Table(_)))
        || common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
    {
        return None;
    }
    let height = signed_hwpunit(common.height);
    (height > 0)
        .then(|| topbottom_flow_vertical_offset_hu(common).checked_add(height))
        .flatten()?
        .checked_add(i32::from(common.margin.top) + i32::from(common.margin.bottom))
}

/// 칸의 저장 사다리에 자기 문단의 자리차지 개체 바로 아래로 밀린 줄이 있는가.
///
/// 앞 문단 끝에 개체 높이를 더한 자리와 저장 줄이 정확히 같을 때만 참이다. 이런 칸은 개체와
/// 그 아래 줄을 모두 사다리가 품고 있어, 줄을 다시 쌓은 높이로는 밀린 줄이 빠진다.
/// 156489219 5쪽: 앞 문단 끝 10828 + 그림 16241 = 저장 줄 27069.
pub(crate) fn stored_cell_has_line_below_own_object(paragraphs: &[Paragraph]) -> bool {
    (1..paragraphs.len())
        .any(|index| stored_origin_above_pushed_line_hu(paragraphs, index).is_some())
}

/// 자기 자리차지 개체가 첫 줄을 아래로 민 문단의 문단 위끝(칸 내용 기준 HWPUNIT).
///
/// 저장 줄은 개체 아래끝에 있으므로 문단 위끝은 저장 줄에서 개체 띠를 뺀 자리다. 그 자리와 앞
/// 문단 끝의 차이가 문단 간격일 때만, 곧 앞 줄 한 줄과 개체 띠보다 작을 때만 답한다(문서 이슈
/// #785 499쪽: 줄 13457 − 띠 7657 = 5800 = 앞 문단 끝 5400 + 문단 아래 간격 400).
pub(crate) fn stored_origin_above_pushed_line_hu(
    paragraphs: &[Paragraph],
    index: usize,
) -> Option<i32> {
    let para = paragraphs.get(index)?;
    let last = paragraphs.get(index.checked_sub(1)?)?.line_segs.last()?;
    let origin = last
        .vertical_pos
        .checked_add(last.line_height)?
        .checked_add(last.line_spacing)?;
    let push = own_flow_object_push_hu(para)?;
    let top = para.line_segs.first()?.vertical_pos.checked_sub(push)?;
    (0..last.line_height.min(push).max(1))
        .contains(&top.checked_sub(origin)?)
        .then_some(top)
}

/// 같은 문단의 자리차지 표가 문단 첫 줄을 자기 바로 아래로 밀었고, 글자처럼 취급한 표가 그
/// 첫 줄에 놓인 저장 사다리인가.
///
/// 문단 앞 간격은 문단 윗변에서 잰다. 자리차지 표의 바깥 상자가 그 간격보다 크면 첫 줄은
/// 상자 아래끝에서 바로 시작하므로 앞 간격이 남지 않는다. 148760848 문단 0: 첫 줄 18447 =
/// 머리표 상자 18165 + 282, 문단 앞 간격 4000 은 저장 위치에 없다. 한/글 2020 Print 도 제목
/// 표를 머리표 바로 아래에 그린다. 문단 윗변은 쪽 원점이거나 앞 문단 마지막 줄의 끝이어야 한다.
pub(crate) fn stored_inline_table_line_closes_own_float_band(
    para: &Paragraph,
    control_index: usize,
    prev: Option<&Paragraph>,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let intact = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && p.line_segs
                .iter()
                .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    };
    let Some(first) = para.line_segs.first().filter(|_| intact(para)) else {
        return false;
    };
    if !matches!(para.controls.get(control_index), Some(Control::Table(table)) if table.common.treat_as_char)
        || crate::renderer::layout::control_line_seg_index(para, control_index) != Some(0)
    {
        return false;
    }
    let mut floats = para.controls[..control_index].iter().filter(|control| {
        !matches!(
            control,
            Control::SectionDef(_) | Control::ColumnDef(_) | Control::PageNumberPos(_)
        )
    });
    let (Some(Control::Table(float)), None) = (floats.next(), floats.next()) else {
        return false;
    };
    let offset = body_para_topbottom_vertical_offset_hu(&float.common);
    if !is_para_topbottom_float(&float.common)
        || float.common.vert_align != VertAlign::Top
        || float.caption.is_some()
        || offset < 0
    {
        return false;
    }
    let origin = i64::from(first.vertical_pos)
        - i64::from(offset)
        - i64::from(float.outer_margin_top)
        - i64::from(float.common.height)
        - i64::from(float.outer_margin_bottom);
    origin == 0
        || prev
            .filter(|previous| intact(previous))
            .and_then(|previous| previous.line_segs.last())
            .is_some_and(|last| {
                i64::from(last.vertical_pos)
                    + i64::from(last.line_height)
                    + i64::from(last.line_spacing)
                    == origin
            })
}

/// 문단 기준 위쪽 정렬 자리차지(TopAndBottom) 그림이 음수 세로 오프셋으로 **문단 위끝보다
/// 위**로 올라간 몫(px). 한/글은 그 몫을 앞 흐름(쪽 위 여백 등) 위에 겹쳐 그리고, 본문 흐름은
/// 문단 위끝 아래로 들어온 띠(`오프셋 + 높이 + 아래 여백`)만큼만 민다. 2026-12 산업통상부
/// 보도자료 머리 배너(국민예산 BI):
///
/// ```text
///   198608525 문단 0  그림 오프셋 −5668 · 높이 6074 → 같은 문단 저장 줄 vpos 406 (= −5668 + 6074)
///   198608455 문단 0  그림 오프셋 −7085 · 높이 6877 → 띠 끝 −208, 다음 문단 vpos 300 (= 빈 줄 500 − 200)
/// ```
///
/// 배치(`layout_body_picture`)가 그림 원점에 쓰는 유효 오프셋
/// ([`body_para_topbottom_vertical_offset_hu`] — 쪽 영역 안으로 제한된 그림은 0)을 그대로 쓴다.
/// 그 밖의 정렬·글자처럼 취급 그림은 0 이다.
pub(crate) fn topbottom_picture_overhang_above_para_px(common: &CommonObjAttr, dpi: f64) -> f64 {
    if common.treat_as_char
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        return 0.0;
    }
    let offset = body_para_topbottom_vertical_offset_hu(common);
    if offset >= 0 {
        0.0
    } else {
        hwpunit_to_px(offset.saturating_neg(), dpi)
    }
}

/// 위쪽 정렬 자리차지 도형의 잉크는 바깥 상자의 위 여백 안쪽에서 시작한다.
/// 조판의 점유 높이와 실제 도형·후속 본문 배치가 같은 값을 소비한다.
pub(crate) fn topbottom_shape_top_margin_hu(common: &CommonObjAttr) -> i32 {
    if !common.treat_as_char
        && common.text_wrap == TextWrap::TopAndBottom
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        i32::from(common.margin.top)
    } else {
        0
    }
}

/// [#8399] 본문 줄 옆에 흐르는(어울림·Tight·Through) 비-TAC 도형.
///
/// 한/글은 이 도형의 위치 오프셋을 **바깥 여백 상자의 원점**으로 읽는다. 잉크는 여백만큼
/// 안쪽에서 시작하고(가로 #5808), 본문 줄은 바깥 상자 전체로 깎인다. 한/글 2024 실측
/// (60×20mm 글상자, 바깥 여백 283):
///
/// ```text
///   오프셋(용지)     잉크 왼쪽·위        깎인 줄
///   8504 · 13000    8787 · 13283       cs=17574 (= 0 + 283+17008+283)
///   36000 · 9922    36283 · 10205      sw=27496 (= 36000 − 본문 왼쪽 8504)
/// ```
///
/// Tight·Through 글상자도 한/글은 Square 로 저장하고 같은 자리에 그린다. 그림은 오프셋이
/// 잉크 원점이다(#3821) — 이 규칙은 도형에만 적용한다.
pub(crate) fn shape_wraps_beside_text(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && matches!(
            common.text_wrap,
            TextWrap::Square | TextWrap::Tight | TextWrap::Through
        )
}

/// [#8399] 위쪽 정렬 어울림 도형의 잉크는 바깥 상자의 위 여백 안쪽에서 시작한다.
pub(crate) fn beside_shape_top_margin_hu(common: &CommonObjAttr) -> i32 {
    if shape_wraps_beside_text(common)
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        i32::from(common.margin.top)
    } else {
        0
    }
}

/// 글 앞·뒤 도형의 오프셋은 바깥 상자를 지정한다. 용지·쪽 기준의 가운데와
/// 끝 정렬에는 그 상자의 일반 여백과 틀 밖 그림자 크기를 모두 반영한다.
/// 도형 본체를 그림자 안쪽으로 옮기는 일은 실제 그리기에서 맡는다.
pub(crate) fn overlay_shape_margin_origin_hu(shape: &ShapeObject) -> (i32, i32) {
    let common = shape.common();
    if common.treat_as_char
        || !matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
    {
        return (0, 0);
    }
    let [shadow_left, shadow_right, shadow_top, shadow_bottom] =
        crate::model::shape::shadow::hwp_margin_extents(shape)
            .unwrap_or_default()
            .map(i32::from);
    let fixed_x = matches!(common.horz_rel_to, HorzRelTo::Paper | HorzRelTo::Page);
    let fixed_y = matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page);
    let left = i32::from(common.margin.left);
    let right = i32::from(common.margin.right) + shadow_left + shadow_right;
    let top = i32::from(common.margin.top);
    let bottom = i32::from(common.margin.bottom) + shadow_top + shadow_bottom;
    let x = match common.horz_align {
        HorzAlign::Left | HorzAlign::Inside => left,
        HorzAlign::Center if fixed_x => (left - right) / 2,
        HorzAlign::Right | HorzAlign::Outside if fixed_x => -right,
        _ => 0,
    };
    let y = match common.vert_align {
        VertAlign::Top | VertAlign::Inside => top,
        VertAlign::Center if fixed_y => (top - bottom) / 2,
        VertAlign::Bottom | VertAlign::Outside if fixed_y => -bottom,
        _ => 0,
    };
    (x, y)
}

/// 원본 HWPX noAdjust 셀의 완전한 저장 줄 프레임이 점유하는 끝점.
/// 여백을 이미 계상하는 중첩/TAC의 relaxed-pad 경로에서 줄 사이 저장 공간을
/// 재사용한다. noAdjust 자체는 본문 표의 안 여백을 지울 근거가 아니다.
/// 빈 줄도 포함하며, 편집·재조판·개체·되감김은 이 계약의 입력으로 받지 않는다.
pub(crate) fn stored_hwpx_no_adjust_cell_content_end(
    cell: &crate::model::table::Cell,
    table: &Table,
    dpi: f64,
    hwpx_stored: bool,
    session_edited: bool,
    text_reflowed: bool,
    padding_in_stored_frame: bool,
) -> Option<f64> {
    if !padding_in_stored_frame
        || !hwpx_stored
        || session_edited
        || text_reflowed
        || table.raw_table_record_attr & 0x08 == 0
        || cell.text_direction != 0
        || cell.paragraphs.is_empty()
    {
        return None;
    }
    let mut previous = None;
    let mut end = 0i64;
    for (pi, para) in cell.paragraphs.iter().enumerate() {
        if !para.controls.is_empty() || para.line_segs.is_empty() {
            return None;
        }
        for (li, seg) in para.line_segs.iter().enumerate() {
            if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || seg.vertical_pos < 0
                || seg.line_height <= 0
                || (previous.is_none() && seg.vertical_pos != 0)
                || (previous.is_some()
                    && (seg.is_first_line_of_page() || seg.is_first_line_of_column()))
                || previous.is_some_and(|pos| {
                    seg.vertical_pos < pos || (pi > 0 && li == 0 && seg.vertical_pos == pos)
                })
            {
                return None;
            }
            previous = Some(seg.vertical_pos);
            end = end.max(i64::from(seg.vertical_pos) + i64::from(seg.line_height));
        }
    }
    i32::try_from(end).ok().map(|hu| hwpunit_to_px(hu, dpi))
}

/// 자리차지 1칸 표에서 마지막 저장 줄과 실효 안 여백이 개체 높이를
/// 정확히 닫으면, 칸의 높이와 내용 정렬에 같은 저장 프레임을 사용한다.
/// 부유 장식과 자리차지 그림이 겹치는 칸도 이 계약으로 두 개체를 보존한다.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredInlineContentFrame {
    pub content_height_hu: i32,
    pub body_height_hu: i32,
}

pub(crate) fn stored_inline_content_frame(
    cell: &crate::model::table::Cell,
    table: &Table,
) -> Option<StoredInlineContentFrame> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    use crate::model::shape::SizeCriterion;
    if !table.common.treat_as_char
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || table.caption.is_some()
        || table.common.width_criterion != SizeCriterion::Absolute
        || table.common.height_criterion != SizeCriterion::Absolute
        || cell.row_span != 1
        || cell.col_span != 1
        || cell.text_direction != 0
        || cell.paragraphs.is_empty()
        || !crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs)
    {
        return None;
    }
    let pad = cell.effective_padding(&table.padding);
    if pad.top < 0 || pad.bottom < 0 {
        return None;
    }
    let mut previous_position = None;
    let mut content_end = 0_i32;
    for para in &cell.paragraphs {
        if para.column_type != ColumnBreakType::None
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || crate::renderer::para_has_no_stored_line_segs(para)
        {
            return None;
        }
        for line in &para.line_segs {
            if line.vertical_pos < 0
                || line.line_height <= 0
                || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || previous_position.is_some_and(|previous| line.vertical_pos < previous)
            {
                return None;
            }
            previous_position = Some(line.vertical_pos);
            content_end = content_end.max(line.vertical_pos.checked_add(line.line_height)?);
        }
    }
    let body_height = content_end
        .checked_add(i32::from(pad.top))?
        .checked_add(i32::from(pad.bottom))?;
    if body_height <= 0 || body_height != signed_hwpunit(table.common.height) {
        return None;
    }
    let mut has_inline_picture = false;
    for para in &cell.paragraphs {
        let owners = stored_control_line_indices(para)?;
        for (control, owner) in para.controls.iter().zip(owners) {
            let (common, height) = match control {
                Control::Picture(picture) if picture.caption.is_none() => {
                    let (_, height) = picture_flow_frame_size_hu(picture);
                    has_inline_picture |= picture.common.treat_as_char;
                    (&picture.common, height)
                }
                Control::Shape(shape) if !shape.common().treat_as_char => {
                    (shape.common(), signed_hwpunit(shape.common().height))
                }
                _ => return None,
            };
            if height <= 0
                || signed_hwpunit(common.width) <= 0
                || common.width_criterion != SizeCriterion::Absolute
                || common.height_criterion != SizeCriterion::Absolute
            {
                return None;
            }
            let object_end = if common.treat_as_char {
                let owner = para.line_segs.get(owner)?;
                let occupied_height = height
                    .checked_add(i32::from(common.margin.top))?
                    .checked_add(i32::from(common.margin.bottom))?;
                if occupied_height > owner.line_height {
                    return None;
                }
                owner.vertical_pos.checked_add(occupied_height)?
            } else {
                if common.vert_rel_to != VertRelTo::Para
                    || common.vert_align != VertAlign::Top
                    || !matches!(
                        common.text_wrap,
                        TextWrap::BehindText | TextWrap::InFrontOfText
                    )
                {
                    return None;
                }
                let top = para
                    .line_segs
                    .first()?
                    .vertical_pos
                    .checked_add(signed_hwpunit(common.vertical_offset))?;
                if top < 0 {
                    return None;
                }
                top.checked_add(height)?
            };
            if object_end > content_end {
                return None;
            }
        }
    }
    // 원본 #8481 320쪽은 줄 끝 9,320HU와 상하 안 여백 282HU가
    // 개체 높이 9,602HU를 닫는다. 저장 칸 높이 9,288HU로 그리면
    // 본문 줄은 그대로인데 칸의 아래 테두리만 약 4px 위에 온다.
    let closed_plain_text_frame = !cell.dirty_flag
        && table.layout_page_break() == TablePageBreak::RowBreak
        && cell.vertical_align == crate::model::table::VerticalAlign::Center
        && cell.width == table.common.width
        && i64::from(cell.height) < i64::from(content_end)
        && cell.paragraphs.len() > 1
        && cell
            .paragraphs
            .iter()
            .all(|para| para.controls.is_empty() && !para.text.trim().is_empty());
    (has_inline_picture || closed_plain_text_frame).then_some(StoredInlineContentFrame {
        content_height_hu: content_end,
        body_height_hu: body_height,
    })
}

/// Original cell frame shared by an empty anchor line and its picture band.
/// All pictures retain their signed offsets from one paragraph origin.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredEmptyPictureCellFrame {
    pub line_offset_hu: i32,
    pub picture_band_origin_hu: i32,
    pub content_height_hu: i32,
}

impl StoredEmptyPictureCellFrame {
    pub(crate) fn paragraph_origin_offset_px(
        self,
        inner_height: f64,
        align: crate::model::table::VerticalAlign,
        dpi: f64,
    ) -> f64 {
        use crate::model::table::VerticalAlign;
        let free = (inner_height - hwpunit_to_px(self.content_height_hu, dpi)).max(0.0);
        let alignment = match align {
            VerticalAlign::Top => 0.0,
            VerticalAlign::Center => free / 2.0,
            VerticalAlign::Bottom => free,
        };
        alignment + hwpunit_to_px(self.line_offset_hu, dpi)
    }

    /// 문단 원점에서 그림 윗변까지의 거리. 본문과 함께 흐르는 글 앞·글 뒤 그림은 음수 오프셋이어도
    /// 칸 안 여백 위로 나가지 않는다(문서 이슈 #346 24쪽: −10,529·−10,356HU 두 그림의 윗변이
    /// 모두 칸 안쪽 위끝에 놓인다).
    pub(crate) fn picture_top_offset_hu(self, common: &CommonObjAttr) -> i32 {
        let offset = signed_hwpunit(common.vertical_offset);
        let overlay = matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        );
        self.picture_band_origin_hu
            + if overlay && common.flow_with_text {
                offset.max(0)
            } else {
                offset
            }
    }
}

/// A paragraph-relative Square float starts at the empty paragraph's origin,
/// not after its anchor line. Center/Bottom alignment consumes the union of
/// that line and the picture boxes, including their negative top extents.
fn stored_empty_square_picture_cell_frame(
    cell: &crate::model::table::Cell,
    hwpx_styles: Option<&super::style_resolver::ResolvedStyleSet>,
    dpi: f64,
) -> Option<StoredEmptyPictureCellFrame> {
    use crate::model::paragraph::LineSeg;
    use crate::model::table::VerticalAlign;
    if cell.dirty_flag
        || cell.text_direction != 0
        || !matches!(
            cell.vertical_align,
            VerticalAlign::Center | VerticalAlign::Bottom
        )
    {
        return None;
    }
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    // HWPX colPr also sets MultiColumn in the HWP5-compatible IR header.
    // It configures this stored anchor; explicit page/column/section breaks
    // still prevent one uninterrupted picture frame.
    if !para.text.is_empty()
        || !matches!(
            para.column_type,
            crate::model::paragraph::ColumnBreakType::None
                | crate::model::paragraph::ColumnBreakType::MultiColumn
        )
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.controls.is_empty()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
    {
        return None;
    }
    let mut top = 0_i32;
    let mut bottom = line.line_height;
    let mut has_picture = false;
    for control in &para.controls {
        // Frame settings do not occupy a line or a picture box. Keep them
        // outside the occupied union, as for an object-only table anchor.
        if matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)) {
            continue;
        }
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        let height = signed_hwpunit(common.height);
        if common.treat_as_char
            || !common.flow_with_text
            || common.text_wrap != TextWrap::Square
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || common.margin.top != 0
            || common.margin.bottom != 0
            || picture.caption.is_some()
            || picture.shape_attr.rotation_angle.rem_euclid(360) != 0
            || height <= 0
        {
            return None;
        }
        let offset = signed_hwpunit(common.vertical_offset);
        top = top.min(offset);
        bottom = bottom.max(offset.checked_add(height)?);
        has_picture = true;
    }
    if !has_picture {
        return None;
    }
    if line.vertical_pos != 0 {
        // 그림만 있는 가운데 정렬 칸의 문단 앞 간격은 빈 줄에 기록된다.
        // 저장 줄 전체가 단독 그림 안에 들면 사진 바깥에 그 간격을 더하지 않는다.
        let [Control::Picture(picture)] = para.controls.as_slice() else {
            return None;
        };
        let style = hwpx_styles?.para_styles.get(para.para_shape_id as usize)?;
        if cell.vertical_align != VerticalAlign::Center
            || cell.row_span != 1
            || line.segment_width != 0
            || line.vertical_pos < 0
            || super::px_to_hwpunit(style.spacing_before, dpi) != line.vertical_pos
            || picture.common.allow_overlap
            || picture.common.vertical_offset != 0
            || line.vertical_pos.checked_add(line.line_height)? > bottom
        {
            return None;
        }
    }
    let origin = top.checked_neg()?;
    Some(StoredEmptyPictureCellFrame {
        line_offset_hu: origin,
        picture_band_origin_hu: origin,
        content_height_hu: bottom.checked_sub(top)?,
    })
}

/// 그림 하나만 있는 셀의 폭 없는 첫 줄이 문단 앞 간격에 놓인 경우다.
/// 그림은 문단 원점에서 시작하고 저장 줄은 그 안에 놓인다(#8427, #10048).
/// 셀의 행 높이와 전체·분할 배치가 같은 기준으로 앞 간격을 해석한다.
pub(crate) fn stored_picture_with_lead_height_hu(
    cell: &crate::model::table::Cell,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let height = stored_picture_only_cell_height_hu(cell)?;
    let para = cell.paragraphs.first()?;
    let line = para.line_segs.first()?;
    let before = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_before;
    (line.vertical_pos > 0 && line.vertical_pos == super::px_to_hwpunit(before, dpi))
        .then_some(height)
}

/// 빈 그림 앵커와 뒤 문단의 저장 위치가 함께 증명하는 셀 내용 끝점.
/// 다음 문단이 그림 바닥 뒤에서 시작하면 그 전진량에 그림이 이미 포함된다.
/// 편집·합성 줄·겹침 허용 그림·다른 개체가 있으면 이 원본 흐름을 사용하지 않는다.
pub(crate) fn stored_picture_cell_content_end_hu(
    cell: &crate::model::table::Cell,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let flow = stored_picture_cell_flow(cell, styles, dpi)?;
    // 가운데·아래 정렬 칸의 배치는 첫 그림의 음수 오프셋을 프레임 밖으로 적용하지 않는다
    // (`stored_picture_cut_frame`). 행 높이도 그 그림 전체를 담아야 한다: 문서 #242 13쪽의
    // 셋째 도표는 오프셋 -3335HU 인데 표 선언 높이는 그림 높이와 안 여백을 그대로 더한 값이다.
    // 문서 #831 209쪽(그림 4049, 오프셋 -168, 안 여백 282)의 인쇄본 행 높이도 4331HU 다.
    let first_picture_end = if cell.vertical_align == crate::model::table::VerticalAlign::Top {
        None
    } else {
        cell.paragraphs[0]
            .controls
            .iter()
            .zip(&flow.control_offsets_hu[0])
            .filter_map(|(control, offset)| match control {
                Control::Picture(picture) => offset
                    .checked_sub(flow.initial_offset_hu)?
                    .checked_add(signed_hwpunit(picture.common.height)),
                _ => None,
            })
            .max()
    };
    Some(
        first_picture_end.map_or(flow.content_end_hu, |picture_end| {
            flow.content_end_hu.max(picture_end)
        }),
    )
}

pub(crate) struct StoredPictureCellFlow {
    pub paragraph_origins_hu: Vec<i32>,
    pub control_offsets_hu: Vec<Vec<i32>>,
    pub initial_offset_hu: i32,
    pub content_end_hu: i32,
}

impl StoredPictureCellFlow {
    pub fn picture_start_hu(&self, paragraph: usize, control: usize) -> i32 {
        self.paragraph_origins_hu[paragraph]
            + if paragraph == 0 {
                0
            } else {
                self.initial_offset_hu
            }
            + self.control_offsets_hu[paragraph][control]
    }

    pub fn line_start_hu(&self, paragraph: usize, stored_position: i32) -> i32 {
        stored_position
            + if paragraph == 0 {
                0
            } else {
                self.initial_offset_hu
            }
    }
}

pub(crate) fn stored_picture_cell_flow(
    cell: &crate::model::table::Cell,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<StoredPictureCellFlow> {
    use crate::model::paragraph::LineSeg;
    if cell.text_direction != 0 || cell.dirty_flag || cell.paragraphs.is_empty() {
        return None;
    }
    let mut end = 0;
    let mut has_picture = false;
    let mut origins = Vec::new();
    let mut offsets = Vec::new();
    let mut initial_offset = 0;
    for (index, para) in cell.paragraphs.iter().enumerate() {
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        if !para.text.trim().is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
            || line.vertical_pos < end
        {
            return None;
        }
        if index == 0 && line.vertical_pos != 0 {
            stored_picture_with_lead_height_hu(cell, styles, dpi)?;
        }
        // 저장 줄이 직전 그림 끝에서 첫 그림의 전체 띠만큼 전진했다면
        // 그 줄은 첫 그림 뒤의 앵커다. 그림에 그 전진량을 다시 얹지 않는다.
        let first_band = para.controls.first().and_then(|control| {
            let Control::Picture(picture) = control else {
                return None;
            };
            signed_hwpunit(picture.common.vertical_offset)
                .checked_add(signed_hwpunit(picture.common.height))
        });
        let origin = if index == 0 {
            0
        } else if first_band
            .is_some_and(|band| band > 0 && end.checked_add(band) == Some(line.vertical_pos))
        {
            end
        } else {
            line.vertical_pos
        };
        origins.push(origin);
        end = line.vertical_pos.checked_add(line.line_height)?;
        let mut control_offsets = Vec::new();
        let mut picture_end = i32::MIN;
        // 겹침을 허용하지 않아도 가로로 떨어진 그림은 서로를 밀지 않고 저마다의 오프셋에
        // 놓인다(문서 #680 32쪽: 두 그림이 2228·1940HU 에서 나란히 시작한다).
        let side_by_side = super::height_measurer::HeightMeasurer::pictures_sit_side_by_side(
            para,
            i64::from(signed_hwpunit(cell.width)),
        );
        for (control_index, control) in para.controls.iter().enumerate() {
            let Control::Picture(picture) = control else {
                return None;
            };
            let common = &picture.common;
            if !is_para_topbottom_float(common)
                || !common.flow_with_text
                || common.allow_overlap
                || common.vert_align != VertAlign::Top
                || picture.caption.is_some()
                || common.margin.top != 0
                || common.margin.bottom != 0
                || signed_hwpunit(common.height) <= 0
            {
                return None;
            }
            let own_offset = signed_hwpunit(common.vertical_offset);
            let mut offset = if side_by_side {
                own_offset
            } else {
                own_offset.max(picture_end)
            };
            // 앞 줄 아래에서 열린 첫 그림의 음수 오프셋은 앞 줄을 되감지 않는다(문서 #1135 16쪽).
            // 줄 원점은 같은 저장 흐름을 읽는 그림 프레임과 공유한다.
            if index > 0 && !has_picture && control_index == 0 && origin == line.vertical_pos {
                if let Some(frame) =
                    stored_cell_flow_picture_frame(&cell.paragraphs, index, picture, true)
                {
                    offset = frame.top_hu.checked_sub(line.vertical_pos)?;
                }
            }
            if index == 0 && control_index == 0 {
                initial_offset = offset.min(0);
            }
            control_offsets.push(offset);
            picture_end = offset.checked_add(signed_hwpunit(common.height))?;
            // 칸 위로 완전히 이탈한 저장 오프셋은 정상 그림 사다리의 근거가 아니다.
            // 기존 배치의 이탈 오프셋 판정을 그대로 사용한다.
            if origin.checked_add(picture_end)? <= 0 {
                return None;
            }
            has_picture = true;
            end = end.max(origin.checked_add(picture_end)?);
            if topbottom_host_line_below(line, common) {
                end = end.max(
                    origin
                        .checked_add(picture_end)?
                        .checked_add(line.line_height)?,
                );
            }
        }
        offsets.push(control_offsets);
    }
    has_picture.then_some(StoredPictureCellFlow {
        paragraph_origins_hu: origins,
        control_offsets_hu: offsets,
        initial_offset_hu: initial_offset,
        content_end_hu: end,
    })
}

/// 안 여백만 선언한 가운데 정렬 행의 실제 높이는 표의 선언 높이가 증명한다.
/// 다른 행의 선언 높이에 저장 줄로 닫은 이 행을 더하면 표 높이와 같다
/// (문서 이슈 #346 24쪽: 11,711 + 14,293 = 26,004HU).
fn collapsed_picture_row_closes_table(
    table: &Table,
    cell: &crate::model::table::Cell,
    framed_height: i32,
    declared_row_height: i32,
) -> bool {
    let padding = cell.effective_padding(&table.padding);
    if cell.vertical_align != crate::model::table::VerticalAlign::Center
        || declared_row_height != i32::from(padding.top) + i32::from(padding.bottom)
        || table.cells.iter().any(|other| other.row_span != 1)
    {
        return false;
    }
    let rest = (0..table.row_count)
        .filter(|row| *row != cell.row)
        .map(|row| {
            table
                .cells
                .iter()
                .filter(|other| other.row == row)
                .map(|other| i64::from(other.height))
                .max()
        })
        .try_fold(0i64, |sum, height| Some(sum + height?));
    let gaps = i64::from(table.row_count.saturating_sub(1)) * i64::from(table.cell_spacing);
    rest.is_some_and(|rest| {
        rest + gaps + i64::from(framed_height) == i64::from(table.common.height)
    })
}

pub(crate) fn stored_empty_picture_cell_frame(
    cell: &crate::model::table::Cell,
    table: &Table,
    hwpx_styles: Option<&super::style_resolver::ResolvedStyleSet>,
    dpi: f64,
) -> Option<StoredEmptyPictureCellFrame> {
    use crate::model::paragraph::LineSeg;
    use crate::model::table::VerticalAlign;
    if let Some(frame) = stored_empty_square_picture_cell_frame(cell, hwpx_styles, dpi) {
        return Some(frame);
    }
    if cell.row_span != 1 || cell.text_direction != 0 || cell.vertical_align == VerticalAlign::Top {
        return None;
    }
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if !para.text.trim().is_empty()
        || para.column_type != crate::model::paragraph::ColumnBreakType::None
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.controls.is_empty()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
        || line.line_height <= 0
    {
        return None;
    }
    let padding = cell.effective_padding(&table.padding);
    let tail_height = line
        .line_height
        .checked_add(i32::from(padding.top))?
        .checked_add(i32::from(padding.bottom))?;
    let row_height = table
        .cells
        .iter()
        .filter(|other| other.row == cell.row && other.row_span == 1)
        .map(|other| signed_hwpunit(other.height))
        .max()?;
    let framed_height = line.vertical_pos.checked_add(tail_height)?;
    // 빈 셀의 선언 높이는 마지막 줄과 안 여백이며, 저장 줄 위치까지 더하면 행을 닫는다.
    let closes_declared_row = cell.vertical_align == VerticalAlign::Bottom
        && signed_hwpunit(cell.height) == tail_height
        && framed_height == row_height;
    if padding.top < 0
        || padding.bottom < 0
        || !(closes_declared_row
            || collapsed_picture_row_closes_table(table, cell, framed_height, row_height))
    {
        return None;
    }
    let mut picture_band_end = 0;
    let mut has_flow_picture = false;
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        let offset = signed_hwpunit(common.vertical_offset);
        if common.treat_as_char
            || !common.flow_with_text
            || picture.caption.is_some()
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || !matches!(
                common.text_wrap,
                TextWrap::TopAndBottom | TextWrap::InFrontOfText | TextWrap::BehindText
            )
            || (offset < 0 && (closes_declared_row || common.text_wrap == TextWrap::TopAndBottom))
            || signed_hwpunit(common.height) <= 0
            || common.margin.top != 0
            || common.margin.bottom != 0
        {
            return None;
        }
        has_flow_picture |= common.text_wrap == TextWrap::TopAndBottom;
        // 글 앞·글 뒤 그림은 줄을 밀지 않는다. 선언 행으로 닫는 칸은 두 띠를 함께 담는다.
        if closes_declared_row || common.text_wrap == TextWrap::TopAndBottom {
            picture_band_end =
                picture_band_end.max(offset.checked_add(signed_hwpunit(common.height))?);
        }
    }
    if !has_flow_picture || picture_band_end > line.vertical_pos {
        return None;
    }
    Some(StoredEmptyPictureCellFrame {
        line_offset_hu: line.vertical_pos,
        picture_band_origin_hu: line.vertical_pos - picture_band_end,
        content_height_hu: line.vertical_pos.checked_add(line.line_height)?,
    })
}

/// 내용 유닛을 소비하지 않는 시작 행의 물리 공간과 이어받는 행의 요구 높이.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredEmptyOpeningRowFrame {
    pub opening_height: f64,
    pub continuation_height: f64,
    /// 다음 조각의 셀 위 안여백에서 시작하는 그림 띠 자체의 높이.
    pub deferred_picture_band_height: Option<f64>,
}

impl StoredEmptyOpeningRowFrame {
    pub(crate) fn deferred_continuation_height(self, start_row_height: Option<f64>) -> Option<f64> {
        self.deferred_picture_band_height?;
        (start_row_height == Some(self.continuation_height)).then_some(self.continuation_height)
    }
}

/// 앞 내용이 모두 끝난 행도 두 저장 상자 사이에 빈 물리 잔여를 남길 수 있다.
/// 내용 컷과 첫·다음 행 높이를 같은 원본 계획으로 보존한다.
#[derive(Debug, Clone)]
pub(crate) struct StoredCompletePrefixFrame {
    pub end_row: usize,
    pub opening_height: f64,
    pub last_row_height: f64,
    pub closing_row_height: f64,
    pub end_cut: Vec<usize>,
}

/// A source cut and the physical boxes on either side, closed independently
/// by the following paragraph's stored origin.
#[derive(Debug, Clone)]
pub(crate) struct StoredRowFrames {
    pub opening_anchor_hu: i32,
    pub opening_table_top_hu: i32,
    pub opening_cut: Vec<usize>,
    pub opening_height: f64,
    pub closing_height: f64,
    pub closing_is_blank: bool,
}

/// 빈 문단의 원본 어울림 형제 표가 공유하는 저장 호스트 프레임.
/// 음수 세로 오프셋은 같은 저장 줄에 놓인 형제의 별도 상단이 아니다.
/// 한컴 단일 속성 대조군에서 이를 0으로 바꿔도 전체 텍스트/그림 배치는 같다.
pub(crate) fn stored_square_sibling_outer_frame(para: &Paragraph) -> bool {
    if !para.text.trim().is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !matches!(para.line_segs.as_slice(), [line]
            if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && (line.vertical_pos > 0
                    || para.controls.iter().any(|c| matches!(c, Control::SectionDef(_))))
                && line.line_height > 0)
    {
        return false;
    }
    // 구역·단·쪽 번호 설정은 줄을 차지하지 않아 나란한 표의 자리와 무관하다.
    let objects: Vec<_> = para
        .controls
        .iter()
        .filter(|control| {
            !matches!(
                control,
                Control::SectionDef(_)
                    | Control::ColumnDef(_)
                    | Control::PageNumberPos(_)
                    | Control::PageHide(_)
            )
        })
        .collect();
    objects.len() >= 2
        && objects.into_iter().all(|control| {
            matches!(control, Control::Table(t)
        if !t.common.treat_as_char && t.common.flow_with_text
            // 위 캡션은 바깥 상자의 윗변에서 시작해 표를 그 높이만큼 내린다(문서 #684 1쪽).
            && t.caption.as_ref().is_none_or(|caption| {
                matches!(caption.direction, crate::model::shape::CaptionDirection::Top)
            })
            && signed_hwpunit(t.common.width) > 0 && signed_hwpunit(t.common.height) > 0
            && t.common.text_wrap == TextWrap::Square
            && t.common.vert_rel_to == VertRelTo::Para
            && t.common.vert_align == VertAlign::Top
            && matches!(t.common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
            && matches!(t.common.horz_align, HorzAlign::Left | HorzAlign::Right)
            && signed_hwpunit(t.common.horizontal_offset) >= 0
            && t.cells.iter().all(|cell| cell.paragraphs.iter().all(|p|
                !p.stored_text_partition_is_dirty() && !p.cell_format_vpos_dirty)))
        })
}

/// 빈 개체 앵커의 줄·흐름에 아무것도 더하지 않는 제어인가.
///
/// 구역·단 설정과, 쪽·종이 기준으로 떠 있는 그림·도형은 앵커 줄을 차지하지도
/// 그 줄 위치에 기대지도 않는다. 표 셀에 그림을 넣으면 그림이 표 문단의 형제
/// 제어로 붙는데(#1151), 이것 때문에 문단이 표 하나만 든 앵커가 아니게 되면
/// 표 바깥 여백 상자가 흐름에서 빠져 표와 뒤 문단이 여백만큼 올라간다.
pub(crate) fn control_leaves_table_anchor_empty(control: &Control) -> bool {
    match control {
        // 책갈피와 번호 재시작은 위치·카운터의 의미만 가지며 글줄의
        // 잉크·공간을 점유하지 않는다. 이 설정이 표와 같은 문단에 있다는
        // 이유로 빈 앵커의 바깥여백 상자를 버리지 않는다.
        Control::SectionDef(_)
        | Control::ColumnDef(_)
        | Control::Bookmark(_)
        | Control::NewNumber(_) => true,
        Control::Picture(picture) => detached_from_anchor_line(&picture.common),
        Control::Shape(shape) => detached_from_anchor_line(shape.common()),
        _ => false,
    }
}

fn detached_from_anchor_line(common: &crate::model::shape::CommonObjAttr) -> bool {
    !common.treat_as_char && matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
}

/// 칸 안 문단에 매였지만 세로 기준이 종이·쪽인 떠 있는 개체(어울림·글 앞·글 뒤)는 칸의
/// 흐름에 들지 않는다. 개체는 쪽 좌표에 놓이고, 칸 높이·세로 정렬 높이·행 나눔 유닛은
/// 이 개체를 세지 않는다. 웹한글기안기는 이런 사각형(종이 기준 237px, 높이 154px)을 쪽
/// 좌표에 그리고 칸은 저장 높이(100px) 그대로 둔다. 자리차지(`TopAndBottom`)는 이 규칙
/// 밖이다(칸 안 사례 없음, 종전 회계 유지).
pub(crate) fn cell_object_detached_from_cell_flow(common: &CommonObjAttr) -> bool {
    detached_from_anchor_line(common) && !matches!(common.text_wrap, TextWrap::TopAndBottom)
}

/// 칸 안 문단에 매인 글 앞·글 뒤 개체 가운데 `쪽 영역 안으로 제한`(flowWithText)을 끈
/// 문단 기준 개체. 한/글은 이 개체를 칸 문단이 아니라 표를 담은 본문 줄의 위쪽과 단
/// 왼쪽에서 띄운다. 같은 개체의 제한을 켜면 칸 문단에서 띄운다.
pub(crate) fn cell_overlay_anchored_to_host_line(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && !common.flow_with_text
        && matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(common.horz_rel_to, HorzRelTo::Para)
}

/// 자리차지하지 않는 표 하나만 든 폭0 저장 줄은 그 개체의 앵커다.
/// 이 문단의 줄 간격을 개체의 캡션 간격으로 사용하지 않는다.
pub(crate) fn object_only_saved_table_anchor(para: &Paragraph, table: &Table) -> bool {
    // Section and column settings do not add a visible object or a text line.
    // A natural zero-width anchor keeps that ownership at a positive source
    // before-space as well; its paragraph spacing is resolved separately.
    let allow_frame_settings = !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && matches!(para.line_segs.as_slice(), [line]
            if line.vertical_pos >= 0
                && line.segment_width == 0
                && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0);
    let mut objects = para.controls.iter().filter(|control| {
        !(allow_frame_settings
            && (matches!(control, Control::PageNumberPos(_))
                || control_leaves_table_anchor_empty(control)))
    });
    let only_table = matches!(objects.next(), Some(Control::Table(_))) && objects.next().is_none();
    !table.common.treat_as_char
        && is_para_topbottom_float(&table.common)
        && para.text.is_empty()
        && only_table
        && matches!(para.line_segs.as_slice(), [line] if line.segment_width == 0 && line.tag & 0x8000_0000 == 0)
}

pub(crate) fn block_table_caption_host_spacing_px(
    para: &Paragraph,
    table: &Table,
    dpi: f64,
) -> f64 {
    if object_only_saved_table_anchor(para, table)
        || textless_single_float_host(para, table)
        || textless_page_square_table_host(para, table)
        || saved_inline_sibling_owns_caption_host_line(para, table, dpi)
    {
        0.0
    } else {
        para.line_segs
            .first()
            .map_or(0.0, |line| hwpunit_to_px(line.line_spacing, dpi))
    }
}

/// [#8149] 글자 없이 문단 기준 자리차지 표 하나만 든 host 는 캡션 아래에 둘 글줄이 없다.
/// 저장 줄의 폭(`segment_width`)이 0 이 아니어도 같다 — 한글문서파일형식 30쪽 표 185 는 host
/// 줄 폭이 39628 인데 저장 사다리가 다음 host 줄을 `위 + 표 + 캡션 + 아래` 바닥(187.9px)에
/// 둔다. host 줄간격(600HU)을 캡션에 더하면 상자가 8.0px 길어져 뒤 표가 그만큼 내려갔다.
pub(crate) fn textless_single_float_host(para: &Paragraph, table: &Table) -> bool {
    !table.common.treat_as_char
        && is_para_topbottom_float(&table.common)
        && para.text.is_empty()
        && para
            .controls
            .iter()
            .filter(|control| {
                !matches!(
                    control,
                    Control::SectionDef(_) | Control::ColumnDef(_) | Control::Field(_)
                )
            })
            .all(|control| matches!(control, Control::Table(t) if std::ptr::eq(t.as_ref(), table)))
}

/// 글자 없이 쪽 기준 어울림 표 하나만 든 host 도 캡션 아래에 둘 글줄이 없다. host 줄은 표가
/// 시작한 쪽에 남고, 이어받은 끝 조각의 캡션 바로 아래에서 다음 문단이 시작한다(문서 #850
/// 6쪽: 캡션 줄 아래끝 827.5px = 문단 18 의 저장 vpos 62066). host 줄간격 720HU 를 캡션에
/// 더하면 흐름이 9.6px 내려가 빈 문단 18 이 자리를 잃는다.
fn textless_page_square_table_host(para: &Paragraph, table: &Table) -> bool {
    page_anchored_square(table)
        && para.text.is_empty()
        && matches!(para.controls.as_slice(), [Control::Table(only)] if std::ptr::eq(only.as_ref(), table))
}

/// 글 없는 host 에 자리차지 표 하나와 글자처럼 취급한 표만 있는지 본다. 앞의 표는 host 줄 위에
/// 상자를 차지하고 뒤의 표는 host 줄 안에 놓인다.
fn textless_float_host_ignoring_inline_tables(para: &Paragraph, table: &Table) -> bool {
    para.text.is_empty() && host_has_one_float_and_inline_tables(para, table)
}

/// host 의 개체가 자리차지 표 하나와 글자처럼 취급한 표뿐인지 본다. 글자 유무는 보지 않는다.
fn host_has_one_float_and_inline_tables(para: &Paragraph, table: &Table) -> bool {
    !table.common.treat_as_char
        && is_para_topbottom_float(&table.common)
        && para.controls.iter().all(|control| match control {
            Control::SectionDef(_) | Control::ColumnDef(_) | Control::Field(_) => true,
            // 쪽 번호 위치는 본문 줄 상자를 만들지 않는다. 구역의 첫 문단에도
            // 저장된 두 표와 다음 줄이 닫는 높이 등식을 그대로 적용한다.
            Control::PageNumberPos(_) => true,
            Control::Table(t) => t.common.treat_as_char || std::ptr::eq(t.as_ref(), table),
            _ => false,
        })
}

/// 원본 한 줄의 높이와 캡션·여백이 인라인 형제의 상자를 정확히 닫으면
/// 그 줄의 후행 간격은 형제의 흐름에 속한다. 같은 앵커의 부동 캡션에 다시 붙이지 않는다.
fn saved_inline_sibling_owns_caption_host_line(para: &Paragraph, table: &Table, dpi: f64) -> bool {
    if table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return false;
    }
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    if line.line_height <= 0
        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    {
        return false;
    }
    let Some(owner) = para.controls.iter().position(|control| {
        matches!(control, Control::Table(candidate) if std::ptr::eq(candidate.as_ref(), table))
    }) else { return false; };
    let Some(owner_line) = crate::renderer::layout::control_line_seg_index(para, owner) else {
        return false;
    };
    para.controls.iter().enumerate().any(|(index, control)| {
        let Control::Table(sibling) = control else {
            return false;
        };
        if !sibling.common.treat_as_char
            || crate::renderer::layout::control_line_seg_index(para, index) != Some(owner_line)
        {
            return false;
        }
        let caption_hu = sibling.caption.as_ref().map_or(0_i64, |caption| {
            i64::from(crate::renderer::px_to_hwpunit(
                crate::renderer::composer::caption_height_px(&sibling.caption, dpi),
                dpi,
            )) + i64::from(caption.spacing)
        });
        i64::from(line.line_height)
            == i64::from(sibling.common.height)
                + caption_hu
                + i64::from(sibling.outer_margin_top)
                + i64::from(sibling.outer_margin_bottom)
    })
}

/// 선언 개체 높이와 바깥 위·아래 여백이 본문을 닫는 원본 표 프레임.
/// 폭0 앵커 줄은 표를 가리킬 뿐 위여백을 대신 점유하는 본문 글줄이 아니다.
/// 구역·단·쪽번호 설정은 이 앵커의 가시 내용을 늘리지 않는다.
pub(crate) fn stored_body_filling_rowbreak_frame(
    para: &Paragraph,
    table: &Table,
    body_height: f64,
    dpi: f64,
    hwpx_stored: bool,
    session_edited: bool,
) -> bool {
    if !hwpx_stored
        || session_edited
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.vert_align != VertAlign::Top
        || signed_hwpunit(table.common.vertical_offset) != 0
        || table.common.height == 0
        || table.common.height >= 0x8000_0000
        || table.outer_margin_top == 0
        || body_height <= 0.0
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return false;
    }
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    if line.vertical_pos != 0
        || line.segment_width != 0
        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || para
            .controls
            .iter()
            .filter(|ctrl| matches!(ctrl, Control::Table(_)))
            .count()
            != 1
        || para.controls.iter().any(|ctrl| {
            !matches!(
                ctrl,
                Control::Table(_)
                    | Control::SectionDef(_)
                    | Control::ColumnDef(_)
                    | Control::PageNumberPos(_)
            )
        })
    {
        return false;
    }
    let frame_hu = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    // 용지 정규화와 단위 변환의 끝자리 차이는 원본 정수 단위에서 비교한다.
    // px 변환 뒤 2HU를 다시 비교하면 경계의 부동소수 오차로 동일성이 깨진다.
    let body_hu = (body_height * 7200.0 / dpi).round() as i64;
    (frame_hu - body_hu).abs() <= 2
}

/// 저장 TAC 줄과 그 줄 아래의 부동 표는 각각 별도의 바깥 프레임을 소유한다.
/// 빈 문자열만으로 줄이 비었다고 판단하지 않고 TAC의 외곽 band를 확인한다.
pub(crate) fn stored_inline_host_has_separate_float_frame(para: &Paragraph, table: &Table) -> bool {
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    if !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.vertical_pos < 0
        || line.line_height <= 0
        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || signed_hwpunit(table.common.vertical_offset) < line.line_height
    {
        return false;
    }
    let mut float_count = 0;
    let mut inline_band = None;
    for (index, control) in para.controls.iter().enumerate() {
        match control {
            Control::Table(inline) if inline.common.treat_as_char => {
                if crate::renderer::layout::control_line_seg_index(para, index) != Some(0) {
                    return false;
                }
                let band = i64::from(inline.common.height)
                    + i64::from(inline.outer_margin_top)
                    + i64::from(inline.outer_margin_bottom);
                inline_band = Some(inline_band.map_or(band, |previous: i64| previous.max(band)));
            }
            Control::Table(_) => float_count += 1,
            Control::SectionDef(_)
            | Control::ColumnDef(_)
            | Control::PageNumberPos(_)
            | Control::Header(_)
            | Control::Footer(_) => {}
            _ => return false,
        }
    }
    float_count == 1 && inline_band == Some(i64::from(line.line_height))
}

/// 글자처럼 취급한 표가 첫 줄을 채우고 둘째 줄에 자리차지 표가 걸린 빈 호스트에서, 둘째 줄이
/// 표에 밀려나기 전의 자연 위끝(HWPUNIT, 첫 줄 원점 기준).
///
/// 한글은 이 표의 문단 기준 오프셋을 앵커 문자가 놓인 줄에서 잰다. 저장 둘째 줄은 표 아래로
/// 밀려난 뒤의 자리라 앵커로 쓸 수 없다(문서 #1187 6·22쪽: 제목 표 줄 3214 + 줄 간격 1080 +
/// 오프셋 257HU 아래에 본문 표의 위 괘선이 온다).
pub(crate) fn stored_float_line_top_below_inline_table(
    para: &Paragraph,
    table: &Table,
) -> Option<i32> {
    let [first, second] = para.line_segs.as_slice() else {
        return None;
    };
    let [Control::Table(inline), Control::Table(float)] = para.controls.as_slice() else {
        return None;
    };
    let line_index = |index| crate::renderer::layout::control_line_seg_index(para, index);
    let natural = first.line_height.checked_add(first.line_spacing)?;
    (std::ptr::eq(float.as_ref(), table)
        && para.text.is_empty()
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && inline.common.treat_as_char
        && is_para_topbottom_float(&float.common)
        && float.common.flow_with_text
        && matches!(float.common.vert_align, VertAlign::Top | VertAlign::Inside)
        && first.line_height > 0
        && first.line_spacing >= 0
        && [first, second].iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
        && i64::from(first.line_height)
            == i64::from(inline.common.height)
                + i64::from(inline.outer_margin_top)
                + i64::from(inline.outer_margin_bottom)
        && line_index(0) == Some(0)
        && line_index(1) == Some(1)
        && second.vertical_pos.checked_sub(first.vertical_pos)? > natural)
        .then_some(natural)
}

/// 바깥 여백은 셀 열 수와 무관하게 개체 프레임에 속한다.
/// 이미 결정된 배치 원점과 중첩 프레임은 호출자가 처리한다.
pub(crate) fn column_rowbreak_fragment_opens_outer_top(
    hwpx_stored: bool,
    native_host: Option<&Paragraph>,
    table: &Table,
    is_continuation: bool,
    start_row: usize,
    start_cut: &[usize],
    starts_at_column_top: bool,
) -> bool {
    let native_inline_frame =
        native_host.is_some_and(|para| stored_inline_host_has_separate_float_frame(para, table));
    // 빈 저장 앵커와 표제 아래에 열리는 표는 같은 개체 프레임이다.
    // 표제의 쪽나눔 유무는 Para 앵커가 소유하는 바깥 여백을 바꾸지 않는다.
    // 표제의 글줄 잉크와 표의 바깥 여백은 별도로 소유하며 캡션 간격도 별도로 계산한다.
    let native_object_frame =
        native_host.is_some_and(|para| stored_independent_table_frame_host(para, table));
    // 저장 앵커가 첫 글줄 안에서 시작하면 그 글줄이 표 위 여백을 이미 소유한다.
    // 독립된 본문 밴드 뒤에서 시작하는 앵커만 첫 조각과 다음 쪽에 여백을 연다.
    // [#5585] 이어받은 조각의 이 계약은 저장 HWPX 와 저장 쪽 나눔을 쓰는 HWP5 에 같다 —
    // 한글 2020 PDF 는 HWP5 문단 기준 표(148776468 pi=169·pi=121)의 이어받은 조각도 쪽
    // 머리에서 바깥 위 여백(140HU)만큼 내려 그리고, 다음 문단은 저장 vpos 그대로 그 아래에
    // 둔다. HWP5 의 첫 조각은 호스트 간격이 이미 위 여백을 소유하므로 넓히지 않는다
    // (넓히면 hwpspec 178→180쪽). [#7531] 위 행에서 내려온 병합 칸 한가운데서 이어지는
    // 조각도 같다 — 정본 코퍼스의 그런 조각 29건이 모두 여백을 열고(80168·86712·aift·
    // hwpx_sample2·deferred_takeplace 등), 한글 2020 으로 다시 뽑은 1371000-201200057
    // 정본도 병합 칸 안에서 이어지는 10·14·15쪽과 그렇지 않은 8쪽의 표 윗변이 같은 자리다.
    let para_anchor_below_first_line = native_inline_frame
        || native_host.is_some_and(|host| {
            object_only_saved_table_anchor(host, table)
                && host
                    .line_segs
                    .first()
                    .is_some_and(|line| line.vertical_pos >= line.line_height)
        });
    // [#7531] 글이 있는 한 줄 호스트에서 표가 그 글줄 아래(세로 오프셋 ≥ 줄 높이)에서
    // 시작하면 그 글줄은 표 위 여백을 소유하지 않는다 — 독립 밴드 뒤 앵커와 같다.
    // 한/글 2024 PDF(deferred_takeplace_fill_ahead 4·5쪽, 문단 기준 표)는 첫 조각과
    // 이어받는 조각 모두 바깥 위 여백 283HU 아래에 괘선을 그린다.
    // 1×1 RowBreak 쪽 조각은 #7095 의 별도 상자 계약이 여백을 소유하므로 제외한다
    // (1382000 16쪽 1×1 표: 정본은 여기서 여백을 다시 열지 않는다).
    let single_cell_frame = table.row_count == 1 && table.col_count == 1;
    let para_anchor_below_text_line = !single_cell_frame
        && native_host.is_some_and(|host| {
            let [line] = host.line_segs.as_slice() else {
                return false;
            };
            para_has_non_whitespace_text(host)
                && !host.stored_text_partition_is_dirty()
                && !host.cell_format_vpos_dirty
                && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
                && signed_hwpunit(table.common.vertical_offset) >= line.line_height
        });
    (hwpx_stored || native_object_frame || native_inline_frame)
        && !table.common.treat_as_char
        && is_para_topbottom_float(&table.common)
        && (table.common.horz_rel_to == HorzRelTo::Column
            || (table.common.horz_rel_to == HorzRelTo::Para
                && table.common.vert_rel_to == VertRelTo::Para
                && (native_host.is_some_and(|host| object_only_saved_table_anchor(host, table))
                    || para_anchor_below_text_line
                    || ((hwpx_stored || is_continuation) && para_anchor_below_first_line))))
        && table.layout_page_break() == TablePageBreak::RowBreak
        && table.outer_margin_top > 0
        && ((!is_continuation && start_row == 0 && start_cut.is_empty())
            || (is_continuation
                && starts_at_column_top
                && (table.common.horz_rel_to == HorzRelTo::Column
                    || (native_host.is_some_and(|host| {
                        !host.stored_text_partition_is_dirty()
                            && !host.cell_format_vpos_dirty
                            && !host.line_segs.is_empty()
                    })))))
}

/// A paragraph-following front overlay still owns a physical RowBreak frame.
/// Its text wrapping policy does not remove the frame margins when its source
/// cells continue on another page. Fixed overlays and behind-text backgrounds
/// keep their separate placement contract.
pub(crate) fn paragraph_following_overlay_rowbreak_frame(table: &Table) -> bool {
    !table.common.treat_as_char
        && table.common.flow_with_text
        && table.common.vert_rel_to == VertRelTo::Para
        && table.common.text_wrap == TextWrap::InFrontOfText
        && table.layout_page_break() == TablePageBreak::RowBreak
}

/// A grid fragment closes its border frame before the column bottom. A text
/// slice inside one ordinary row does not reopen that lower physical band.
/// A captioned object's lower margin belongs after its terminal caption.
/// Footer/footnote capacity may already be narrower than the frame boundary.
pub(crate) fn column_rowbreak_grid_bottom_margin_px(
    opens_outer_frame: bool,
    table: &Table,
    is_continuation: bool,
    has_grid_boundary: bool,
    is_nonterminal: bool,
    dpi: f64,
) -> f64 {
    if opens_outer_frame
        && is_continuation
        && has_grid_boundary
        && is_nonterminal
        && table.caption.is_none()
    {
        hwpunit_to_px(table.outer_margin_bottom as i32, dpi)
    } else {
        0.0
    }
}

pub(crate) fn column_rowbreak_caption_outer_spacing_px(
    fragment_opens_outer_margin: bool,
    para: &Paragraph,
    table: &Table,
    dpi: f64,
) -> f64 {
    if fragment_opens_outer_margin
        && object_only_saved_table_anchor(para, table)
        && table.caption.as_ref().is_some_and(|caption| {
            matches!(
                caption.direction,
                crate::model::shape::CaptionDirection::Top
                    | crate::model::shape::CaptionDirection::Bottom
            )
        })
    {
        hwpunit_to_px(table.outer_margin_bottom as i32, dpi)
    } else {
        0.0
    }
}

/// 앞 항목의 물리 하단이 뒤 문단의 저장 줄 원점과 바로 맞닿을 수 있는가.
///
/// 종료 표 조각과, 글자 없는 앞 문단에 놓인 캡션 없는 자리차지 그림이 해당한다. 그림 띠는 뒤
/// 문단의 상자가 아니라 줄을 밀어내므로, 띠 하단에 놓인 줄은 앞 간격을 띠 안에서 이미 썼다.
pub(crate) fn previous_item_can_share_successor_spacing(
    previous: Option<&crate::renderer::pagination::PageItem>,
    paragraphs: &[Paragraph],
    para_index: usize,
) -> bool {
    use crate::renderer::pagination::PageItem;
    match previous {
        Some(PageItem::PartialTable {
            para_index: owner, ..
        }) => *owner < para_index,
        Some(PageItem::Shape {
            para_index: owner,
            control_index,
        }) if *owner + 1 == para_index => paragraphs.get(*owner).is_some_and(|host| {
            host.text.trim().is_empty()
                && matches!(host.controls.get(*control_index), Some(Control::Picture(picture))
                    if !picture.common.treat_as_char
                        && picture.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                        && picture.common.vert_rel_to == crate::model::shape::VertRelTo::Para
                        && picture.caption.is_none())
        }),
        _ => false,
    }
}

/// 종료 표 조각 바로 뒤의 저장 문단은 조각의 물리 하단에서 시작할 수 있다.
/// 그 문단의 spacing_before는 이미 공유 경계에 반영되어 있으므로
/// 쪽 나눔과 실제 배치가 같은 값을 재사용해 중복 예약하지 않는다
/// (#7406, 39–40쪽; RowBreak 대조군 5쪽의 가시 본문도 같은 경계를 공유한다).
pub(crate) fn stored_successor_shared_spacing_px(
    stored_layout: bool,
    previous_can_share: bool,
    para: &Paragraph,
    spacing_before: f64,
    flow_from_body_top: f64,
    dpi: f64,
) -> f64 {
    if !stored_layout
        || !previous_can_share
        || spacing_before <= 0.0
        || !para.controls.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return 0.0;
    }
    let Some(first) = para.line_segs.first() else {
        return 0.0;
    };
    if first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return 0.0;
    }
    let saved_top = hwpunit_to_px(first.vertical_pos, dpi);
    if saved_top > 0.0 && (saved_top - flow_from_body_top).abs() <= 1.0 {
        spacing_before
    } else {
        0.0
    }
}

/// 캡션이 있는 떠 있는 그림의 끝과 다음 저장 글줄의 시작이 일치할 수 있다.
/// 이 경우 다음 문단의 앞 간격은 그림·캡션 배치 경계에 이미 포함되어 있으므로
/// 다시 더하지 않는다.
pub(crate) fn hwpx_after_picture_caption_shared_spacing_px(
    hwpx_stored: bool,
    previous: Option<&Paragraph>,
    para: &Paragraph,
    spacing_before: f64,
    flow_from_body_top: f64,
    dpi: f64,
) -> f64 {
    if !hwpx_stored || spacing_before <= 0.0 {
        return 0.0;
    }
    let has_bottom_caption = previous.is_some_and(|previous| {
        previous.controls.iter().any(|control| {
            matches!(control,
                Control::Picture(picture)
                    if !picture.common.treat_as_char
                        && picture.common.text_wrap == TextWrap::TopAndBottom
                        && picture.caption.as_ref().is_some_and(|caption|
                            caption.direction == crate::model::shape::CaptionDirection::Bottom))
        })
    });
    if !has_bottom_caption {
        return 0.0;
    }
    let Some(first) = para.line_segs.first() else {
        return 0.0;
    };
    if first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return 0.0;
    }
    let saved_top = hwpunit_to_px(first.vertical_pos, dpi);
    if saved_top > 0.0 && (saved_top - flow_from_body_top).abs() <= 1.0 {
        spacing_before
    } else {
        0.0
    }
}

/// 다시 시작하는 뒤 문단이 선언된 개체 바깥 상자를 정확히 닫는다.
/// 사이의 저장된 빈 줄 사다리는 이 프레임에 속하며 별도 문단 전진이 아니다.
/// 이 원본 관계는 새 단의 개체 원점도 결정한다.
/// 원래 문단 기준 오프셋은 이월 전에 이미 소비됐다.
#[derive(Debug, Clone)]
pub(crate) struct StoredTableFrameWithGuides {
    pub guide_range: Range<usize>,
    pub top_hu: i32,
    pub bottom_hu: i32,
}

pub(crate) fn stored_table_frame_with_guides(
    paragraphs: &[Paragraph],
    host_index: usize,
    table: &Table,
) -> Option<StoredTableFrameWithGuides> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let host = paragraphs.get(host_index)?;
    if !host.text.is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.column_type != ColumnBreakType::None
        || host.stored_text_partition_is_dirty()
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || table.common.vert_rel_to != VertRelTo::Para
        || table.common.horz_rel_to != HorzRelTo::Column
        || table.layout_page_break() != TablePageBreak::RowBreak
        || signed_hwpunit(table.common.vertical_offset) <= 0
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
    {
        return None;
    }
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    if anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || anchor.vertical_pos <= 0 {
        return None;
    }
    let top_hu = i32::from(table.outer_margin_top);
    let bottom_hu = i32::try_from(
        i64::from(top_hu) + i64::from(table.common.height) + i64::from(table.outer_margin_bottom),
    )
    .ok()?;
    let mut end = host_index + 1;
    let mut previous = anchor;
    while let Some(guide) = paragraphs.get(end) {
        if guide.para_shape_id != host.para_shape_id
            || !guide.text.is_empty()
            || !guide.controls.is_empty()
            || guide.column_type != ColumnBreakType::None
            || guide.stored_text_partition_is_dirty()
        {
            break;
        }
        let [line] = guide.line_segs.as_slice() else {
            return None;
        };
        if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || previous.line_height.saturating_add(previous.line_spacing) <= 0
            || line.vertical_pos
                != previous
                    .vertical_pos
                    .checked_add(previous.line_height)?
                    .checked_add(previous.line_spacing)?
        {
            return None;
        }
        previous = line;
        end += 1;
    }
    if end == host_index + 1 {
        return None;
    }
    let successor = paragraphs.get(end)?;
    if successor.stored_text_partition_is_dirty() || successor.column_type != ColumnBreakType::None
    {
        return None;
    }
    let first = successor.line_segs.first()?;
    if first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || first.vertical_pos != bottom_hu
        || first.vertical_pos >= anchor.vertical_pos
    {
        return None;
    }
    Some(StoredTableFrameWithGuides {
        guide_range: host_index + 1..end,
        top_hu,
        bottom_hu,
    })
}

/// 문단 내부 컨트롤은 그 원시 UTF-16 위치가 속한 저장 줄을 앵커로 사용한다.
/// 전체 표 높이와 바깥여백이 뒤 문단의 저장 원점을 정확히 닫는 경우만
/// 원점을 확정한다. 첫/끝 줄의 기존 배치와 편집·재조판은 호출자가 분리한다.
pub(crate) fn stored_interior_control_table_frame(
    host: &Paragraph,
    successor: &Paragraph,
    control_index: usize,
    table: &Table,
    measured_height: f64,
    frame_vpos: i32,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;
    let valid = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.line_segs.is_empty()
            && para
                .line_segs
                .iter()
                .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            && para.line_segs.windows(2).all(|pair| {
                pair[1].text_start > pair[0].text_start
                    && pair[1].vertical_pos > pair[0].vertical_pos
            })
    };
    if !valid(host)
        || !valid(successor)
        || host.text.trim().is_empty()
        || host.controls.len() != 1
        || !matches!(host.controls.first(), Some(Control::Table(_)))
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        || table.common.horz_rel_to != HorzRelTo::Column
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || signed_hwpunit(table.common.vertical_offset) <= 0
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || (measured_height * 7200.0 / dpi).round() != f64::from(table.common.height)
    {
        return None;
    }
    let line_index = *stored_control_line_indices(host)?.get(control_index)?;
    if line_index == 0 || line_index + 1 >= host.line_segs.len() {
        return None;
    }
    let anchor = host.line_segs.get(line_index)?.vertical_pos;
    let top = i64::from(anchor)
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(table.outer_margin_top);
    let bottom = top + i64::from(table.common.height) + i64::from(table.outer_margin_bottom);
    let host_end = host
        .line_segs
        .iter()
        .map(|line| i64::from(line.vertical_pos) + i64::from(line.line_height))
        .max()?;
    // 남은 호스트 글줄과 표가 겹치지 않는 독립 저장 프레임이어야 한다.
    if anchor < frame_vpos
        || top < host_end
        || bottom != i64::from(successor.line_segs.first()?.vertical_pos)
    {
        return None;
    }
    let px = |value: i64| (value - i64::from(frame_vpos)) as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: px(i64::from(anchor)),
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: px(top),
        occupied_bottom: px(bottom),
    })
}

/// 마지막 저장 글줄에 매단 캡션 표는 다음 저장 줄까지 닫힌 전체 상자를
/// 소유한다. 한컴 2020 Print에서 캡션은 마지막 글줄의 세로 오프셋 뒤에 열린다.
pub(crate) fn stored_captioned_table_after_host_frame(
    host: &Paragraph,
    successor: &Paragraph,
    control_index: usize,
    table: &Table,
    measured_height: f64,
    frame_vpos: i32,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    use crate::model::shape::CaptionDirection;
    let caption = table.caption.as_ref()?;
    let first = host.line_segs.first()?;
    let last = host.line_segs.last()?;
    let next = successor.line_segs.first()?;
    let offset = signed_hwpunit(table.common.vertical_offset);
    if host.line_segs.len() < 2
        || host.text.trim().is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || successor.column_type != ColumnBreakType::None
        || !successor.text.is_empty()
        || !successor.controls.is_empty()
        || host.line_segs.iter().any(|line| {
            line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        || host.line_segs.windows(2).any(|lines| {
            lines[1].text_start <= lines[0].text_start
                || lines[1].vertical_pos <= lines[0].vertical_pos
        })
        || next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || *stored_control_line_indices(host)?.get(control_index)? + 1 != host.line_segs.len()
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.vert_align != VertAlign::Top
        || table.layout_page_break() != TablePageBreak::RowBreak
        || caption.direction != CaptionDirection::Top
        || offset <= 0
        || !measured_height.is_finite()
        || measured_height <= 0.0
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let body_height = i64::from(table.common.height);
    let extent = (measured_height * 7200.0 / dpi).round() as i64;
    let caption_height = super::composer::caption_height_px(&table.caption, dpi);
    let caption_extent =
        (caption_height * 7200.0 / dpi).round() as i64 + i64::from(caption.spacing);
    let top = i64::from(last.vertical_pos) + i64::from(offset);
    let bottom =
        top + extent + i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    // 저장 높이·캡션·전체 행이 같은 후속 저장 줄을 닫아야 한다.
    if first.vertical_pos < frame_vpos
        || caption_extent <= 0
        || extent != body_height + caption_extent
        || top < i64::from(last.vertical_pos) + i64::from(last.line_height)
        || (bottom - i64::from(next.vertical_pos)).abs() > 2
    {
        return None;
    }
    let px = |hu: i64| (hu - i64::from(frame_vpos)) as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: px(i64::from(first.vertical_pos)),
        stored_host_origin: None,
        stored_successor_line_origin: Some(px(i64::from(next.vertical_pos))),
        table_left: None,
        table_top: px(top + i64::from(table.outer_margin_top)),
        occupied_bottom: px(i64::from(next.vertical_pos)),
    })
}

/// A saved TAC line can close the preceding float's complete outer frame
/// at the column origin inside the same control-only host. Its height belongs
/// to the TAC, while its start closes the zero-offset float's full outer box.
/// A float offset after the TAC is a different ordering, not this frame.
pub(crate) fn stored_float_frame_before_tac_line(
    host: &Paragraph,
    control_index: usize,
    table: &Table,
    measured_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;
    host.empty_control_stream_position(control_index)?;
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    // 구역 첫 문단은 표 앞에 구역·단·쪽 번호 정의를 함께 싣는다. 흐름을 차지하지 않는다.
    let mut hosted = host
        .controls
        .iter()
        .filter(|control| !crate::renderer::control_is_body_flow_neutral_marker(control));
    let (Some(Control::Table(a)), Some(Control::Table(b)), None) =
        (hosted.next(), hosted.next(), hosted.next())
    else {
        return None;
    };
    let tac = if std::ptr::eq(a.as_ref(), table) {
        b
    } else if std::ptr::eq(b.as_ref(), table) {
        a
    } else {
        return None;
    };
    let offset = signed_hwpunit(table.common.vertical_offset);
    if host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || table.common.treat_as_char
        || !tac.common.treat_as_char
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_rel_to != VertRelTo::Para
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || table.caption.is_some()
        || tac.caption.is_some()
        || offset != 0
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || !measured_height.is_finite()
        || !dpi.is_finite()
        || dpi <= 0.0
        || (measured_height * 7200.0 / dpi).round() != f64::from(table.common.height)
        || i64::from(line.line_height)
            != i64::from(tac.common.height)
                + i64::from(tac.outer_margin_top)
                + i64::from(tac.outer_margin_bottom)
    {
        return None;
    }
    let bottom = i64::from(ladder_vpos(host, 0, line.vertical_pos));
    let top = bottom - i64::from(table.common.height) - i64::from(table.outer_margin_bottom);
    let anchor = top - i64::from(offset) - i64::from(table.outer_margin_top);
    if anchor != 0 {
        return None;
    }
    let px = |hu: i64| hu as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: px(anchor),
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: px(top),
        occupied_bottom: px(bottom),
    })
}

/// 빈 호스트와 다음 저장 줄이 전체 개체 바깥 상자를 정확히 닫는다.
/// 실측 본체·수직 캡션이 전체 선언 프레임과 같을 때 오프셋·양쪽 여백을 한 번 소비한다.
/// 분할 조각의 선언 높이, 편집 뒤 캐시, 합성 줄은 이 원점의 증거가 아니다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_opening_serial_table_stack_frame(
    host: &Paragraph,
    successor: &Paragraph,
    control_index: usize,
    measured_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    if !host.text.trim().is_empty()
        || !host
            .controls
            .iter()
            .any(|control| matches!(control, Control::SectionDef(_)))
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || (line.tag | next.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
        || line
            .vertical_pos
            .checked_add(line.line_height)?
            .checked_add(line.line_spacing)?
            != next.vertical_pos
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let mut end = 0_i64;
    let mut count = 0;
    let mut current = None;
    for (index, control) in host.controls.iter().enumerate() {
        let Control::Table(table) = control else {
            if matches!(
                control,
                Control::SectionDef(_)
                    | Control::ColumnDef(_)
                    | Control::PageNumberPos(_)
                    | Control::PageHide(_)
            ) {
                continue;
            }
            return None;
        };
        if !is_para_topbottom_float(&table.common)
            || !table.common.flow_with_text
            || table.common.vert_align != VertAlign::Top
            || table.common.horz_rel_to != HorzRelTo::Column
            || table.caption.is_some()
            || table.common.height == 0
            || signed_hwpunit(table.common.vertical_offset) < 0
            || i64::from(signed_hwpunit(table.common.vertical_offset)) > end
        {
            return None;
        }
        count += 1;
        let top = end + i64::from(table.outer_margin_top);
        end = top + i64::from(table.common.height) + i64::from(table.outer_margin_bottom);
        if index == control_index {
            if (measured_height * 7200.0 / dpi).round() != f64::from(table.common.height) {
                return None;
            }
            current = Some((top, end));
        }
    }
    if count < 2 || end != i64::from(line.vertical_pos) {
        return None;
    }
    let (top, bottom) = current?;
    let px = |hu: i64| hu as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: 0.0,
        stored_host_origin: Some(px(end)),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: px(top),
        occupied_bottom: px(bottom),
    })
}

pub(crate) fn stored_empty_control_table_frame(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    measured_height: f64,
    host_spacing_before: f64,
    frame_vpos: i32,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    let offset = signed_hwpunit(table.common.vertical_offset);
    // 구역 재계산이 만든 누적 vpos와 원본 쪽 상대 프레임을 섞지 않는다.
    // 실제 저장본 스냅샷이 있으면 호스트와 후속 닫힘을 같은 원본 축으로 읽는다.
    let anchor_vpos = ladder_vpos(host, 0, anchor.vertical_pos);
    let next_vpos = ladder_vpos(successor, 0, next.vertical_pos);
    // 한 단 선언은 좌표계를 소유하며 별도 물리 높이를 만들지 않는다.
    // 다른 개체와 다단 선언은 순수한 단일 표 상자로 해석하지 않는다.
    let single_column = host
        .controls
        .iter()
        .any(|control| matches!(control, Control::ColumnDef(column) if column.column_count == 1));
    let single_table_host = host
        .controls
        .iter()
        .filter(|control| matches!(control, Control::Table(_)))
        .count()
        == 1
        && host.controls.iter().all(|control| {
            matches!(
                control,
                Control::Table(_) | Control::SectionDef(_) | Control::PageNumberPos(_)
            ) || matches!(control, Control::ColumnDef(column) if column.column_count == 1)
                || matches!(control, Control::NewNumber(number)
                    if number.number_type == crate::model::control::AutoNumberType::Page)
        });
    if !host.text.trim().is_empty()
        || !single_table_host
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || !(matches!(
            host.column_type,
            ColumnBreakType::None | ColumnBreakType::Page | ColumnBreakType::Section
        ) || (host.column_type == ColumnBreakType::MultiColumn && single_column))
        || successor.column_type != ColumnBreakType::None
        || anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || anchor.line_height <= 0
        || next.line_height <= 0
        || anchor_vpos < frame_vpos
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para
        )
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || !measured_height.is_finite()
        || !host_spacing_before.is_finite()
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    // 위/아래 캡션은 본체와 같은 수직 개체 상자를 소유한다. 측정·배치가
    // 공유하는 캡션 높이와 저장 후속 줄이 모두 일치할 때만 원점을 재사용한다.
    let caption_extent = if let Some(caption) = &table.caption {
        use crate::model::shape::CaptionDirection;
        if !matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        ) || caption.spacing < 0
            || caption.paragraphs.is_empty()
            || caption.paragraphs.iter().any(|para| {
                para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || para
                        .controls
                        .iter()
                        .any(|control| !matches!(control, Control::AutoNumber(_)))
                    || para.line_segs.is_empty()
                    || para.line_segs.iter().any(|line| {
                        line.line_height <= 0
                            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    })
            })
        {
            return None;
        }
        let height = super::composer::caption_height_px(&table.caption, dpi);
        if height <= 0.0 || !height.is_finite() {
            return None;
        }
        height * 7200.0 / dpi + f64::from(caption.spacing)
    } else {
        0.0
    };
    let measured_extent = (measured_height * 7200.0 / dpi).round();
    if measured_extent != (f64::from(table.common.height) + caption_extent).round() {
        return None;
    }
    let unpositioned_extent = i64::from(table.outer_margin_top)
        + measured_extent as i64
        + i64::from(table.outer_margin_bottom);
    // 앞 쪽 문단에 고정된 개체가 새 쪽의 전체 프레임을 소유하면 이전
    // 문단 오프셋은 소진됐다. 본체·캡션·양쪽 여백과 뒤 원본 줄의 정확한
    // 종료식으로 새 쪽 기준을 확인하며 되감김만으로 오프셋을 버리지 않는다.
    let offset_consumed = frame_vpos == 0
        && next_vpos > 0
        && next_vpos < anchor_vpos
        && unpositioned_extent == i64::from(next_vpos);
    let leading_band = (host_spacing_before * 7200.0 / dpi).round() as i64;
    let positioned_offset = if offset < 0 {
        if leading_band != 0
            || !stored_empty_host_frame::stored_outer_box_owns_negative_offset(
                host,
                successor,
                table,
                anchor_vpos,
                next_vpos,
                0,
            )
        {
            return None;
        }
        0
    } else if offset_consumed {
        0
    } else {
        i64::from(offset)
    };
    let object_extent = positioned_offset + unpositioned_extent;
    // 명시적 쪽 나눔이나 양수 되감김이 전체 실측 바깥 상자를 정확히 닫으면
    // 새 쪽 원점을 공유한다. 되감김 자체나 첫 조각의 선언 높이만으로 판단하지 않는다.
    let complete_rewound_frame = frame_vpos == 0
        && next_vpos > 0
        && next_vpos < anchor_vpos
        && object_extent == i64::from(next_vpos);
    // 빈 호스트 줄은 표 아래에 저장될 수도 있다. 명시적 쪽 나눔 뒤 호스트 줄이 바깥 상자의
    // 끝(세로 오프셋 포함)에 있고 뒤 문단이 그 줄 전진 끝에서 시작하면, 표는 쪽 위끝에서
    // 오프셋만큼 내려온 상자이고 흐름은 호스트 줄까지 소비한다(문서 #633 82쪽:
    // 720 + 6364 = 7084, 7084 + 1000 + 800 = 8884). 빈칸이라도 글자가 있는 호스트 줄은 표 뒤의
    // 글줄 항목이 따로 소비하므로 여기서 더하면 두 번 센다(문서 #606 12쪽 문단 17).
    let host_line_end =
        i64::from(anchor_vpos) + i64::from(anchor.line_height) + i64::from(anchor.line_spacing);
    let host_line_below_frame = host.text.is_empty()
        && host.column_type == ColumnBreakType::Page
        && frame_vpos == 0
        && table.caption.is_none()
        && leading_band == 0
        && object_extent == i64::from(anchor_vpos)
        && host_line_end == i64::from(next_vpos);
    let anchor_origin = if host_line_below_frame
        || ((host.column_type == ColumnBreakType::Page || complete_rewound_frame)
            && object_extent == i64::from(next_vpos))
    {
        0
    } else if table.caption.is_some()
        && leading_band > 0
        && leading_band <= i64::from(anchor_vpos)
        && i64::from(anchor_vpos) - leading_band + object_extent == i64::from(next_vpos)
    {
        // 저장 호스트 줄이 앞 간격을 포함하는 경우도 전체 실측 바깥 상자가
        // 원본 후속 줄을 정확히 닫을 때만 그 간격 앞의 개체 원점을 재사용한다.
        i64::from(anchor_vpos) - leading_band
    } else {
        i64::from(anchor_vpos)
    };
    // 원본 사다리가 전체 바깥 상자를 닫으면 예약과 paint가 같은 상자를
    // 소비한다. 동일 저장 출처의 위여백 원점 계약을 적용하며 후속 줄의
    // occupied bottom은 유지한다.
    let paint_inset = if table.caption.is_none()
        && anchor_origin == i64::from(anchor_vpos)
        && positioned_offset == 0
        && crate::renderer::stored_float_anchor::stored_topbottom_flow_advance_hu(
            host,
            Some(successor),
            table,
        ) == Some(object_extent)
    {
        crate::renderer::stored_float_anchor::stored_topbottom_object_span(
            host,
            Some(successor),
            table,
            leading_band,
        )
        .0
    } else {
        i64::from(table.outer_margin_top)
    };
    let top = anchor_origin + positioned_offset + paint_inset;
    let frame_bottom = anchor_origin + object_extent;
    // [#8481] 빈 호스트의 저장 줄 상자(줄 높이 + 줄간격)가 개체 바깥 상자보다 크면
    // 후속 줄은 그 줄 상자 끝에서 시작한다. 두 끝 중 큰 쪽이 원본 후속 줄과 정확히
    // 같을 때만 수용한다(mode4 310쪽 문단 36: 표 1864HU < 줄 2080HU = 후속 줄).
    let bottom = if frame_bottom == i64::from(next_vpos) {
        frame_bottom
    } else if host_line_below_frame {
        host_line_end
    } else if table.caption.is_none()
        && anchor_origin == i64::from(anchor_vpos)
        && positioned_offset == 0
        && leading_band == 0
        && frame_bottom < host_line_end
        && host_line_end == i64::from(next_vpos)
    {
        host_line_end
    } else {
        return None;
    };
    let px = |value: i64| (value - i64::from(frame_vpos)) as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: px(anchor_origin),
        stored_host_origin: None,
        stored_successor_line_origin: Some(px(bottom)),
        table_left: None,
        table_top: px(top),
        occupied_bottom: px(bottom),
    })
}

/// 셀 캐시보다 큰 저장 글줄 상자는 여백 판정 높이의 독립적인 하한이다.
/// 판정할 여백 자체를 하한에 더하면 과도한 여백도 항상 정상으로 판정된다.
/// 측정·컷·paint는 여백을 제외한 같은 글줄 높이로 기존 방어 가드를 판단한다.
pub(crate) fn stored_text_cell_padding_height_hu(
    cell: &crate::model::table::Cell,
    table: &Table,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    if table.common.treat_as_char
        || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        || cell.dirty_flag
        || cell.text_direction != 0
        || cell.height == 0
        || cell.height >= 0x8000_0000
        // 이미 원본 개체 상자가 높이를 소유한 셀은 그 기존 계획을 유지한다.
        || cell.vertical_padding_guard_height_hu(table) != cell.height
        || cell.paragraphs.is_empty()
    {
        return None;
    }
    let mut minimum_line = i32::MAX;
    for para in &cell.paragraphs {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
            || !para.controls.iter().all(
                |control| matches!(control, Control::ColumnDef(column) if column.column_count == 1),
            )
        {
            return None;
        }
        for line in &para.line_segs {
            if line.line_height <= 0
                || line.vertical_pos < 0
                || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            {
                return None;
            }
            minimum_line = minimum_line.min(line.line_height);
        }
    }
    if minimum_line <= i32::try_from(cell.height).ok()? {
        return None;
    }
    Some(minimum_line)
}

/// 작은 자식 표가 두 부모 viewport를 소유함을 닫힌 원본 상자로 확인한 결과.
#[derive(Clone, Debug)]
pub(crate) struct StoredNestedRowFrames {
    pub lines: Vec<(usize, usize, i32)>,
    pub reset: usize,
    pub opening_height_hu: i32,
    pub closing_height_hu: i32,
    pub parent_row_height_hu: i32,
}

/// 앞 온전한 행과 자식 첫 상자가 부모 선언을 닫고, 뒤 줄이 자식 마지막 상자를 닫는다.
/// 되감김이나 표의 크기만으로 페이지 소유를 추측하지 않는다.
pub(crate) fn stored_nested_row_frames(
    parent: &Table,
    cell: &crate::model::table::Cell,
    child: &Table,
) -> Option<StoredNestedRowFrames> {
    match stored_nested_row_frames_with_storage(parent, cell, child, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn stored_nested_row_frames_with_storage<S: crate::storage::Storage>(
    parent: &Table,
    cell: &crate::model::table::Cell,
    child: &Table,
    storage: &S,
) -> Result<Option<StoredNestedRowFrames>, S::Error> {
    crate::storage::with_optional(|failure| {
        use crate::model::paragraph::{ColumnBreakType, LineSeg};
        let structural = |para: &Paragraph| {
            !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && !para.line_segs.is_empty()
            && para.controls.iter().all(
                |control| matches!(control, Control::ColumnDef(column) if column.column_count == 1),
            )
            && para.line_segs.iter().all(|line| {
                line.line_height > 0 && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
        };
        let text_end = |text_cell: &crate::model::table::Cell, table: &Table| {
            if text_cell.dirty_flag || text_cell.text_direction != 0 {
                return None;
            }
            let mut previous = None;
            let mut end = 0i64;
            for para in &text_cell.paragraphs {
                if !structural(para) {
                    return None;
                }
                for (index, line) in para.line_segs.iter().enumerate() {
                    let top = ladder_vpos(para, index, line.vertical_pos);
                    if top < 0 || previous.is_some_and(|before| top < before) {
                        return None;
                    }
                    previous = Some(top);
                    end = end.max(i64::from(top) + i64::from(line.line_height));
                }
            }
            let padding = text_cell.effective_padding(&table.padding);
            Some(end + i64::from(padding.top) + i64::from(padding.bottom))
        };
        let last_row = usize::from(parent.row_count).checked_sub(1)?;
        let host = cell.paragraphs.first()?;
        let successor = cell.paragraphs.get(1)?;
        let [anchor] = host.line_segs.as_slice() else {
            return None;
        };
        let [child_cell] = child.cells.as_slice() else {
            return None;
        };
        // 이 계획은 같은 셀 원점에서 시작한 본체의 두 프레임이다. 오프셋이나
        // 바깥여백을 가진 개체는 별도 위치 상자의 증거가 필요하다.
        if last_row == 0
            || usize::from(cell.row) != last_row
            || cell.row_span != 1
            || cell.dirty_flag
            || parent.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || !is_para_topbottom_float(&parent.common)
            || !is_para_topbottom_float(&child.common)
            || !child.common.flow_with_text
            || child.common.allow_overlap
            || child.common.vertical_offset != 0
            || child.outer_margin_top != 0
            || child.outer_margin_bottom != 0
            || child.caption.is_some()
            || child.row_count != 1
            || child.col_count != 1
            || child_cell.dirty_flag
            || child_cell.text_direction != 0
            || host.stored_text_partition_is_dirty()
            || host.cell_format_vpos_dirty
            || !host.text.trim().is_empty()
            || anchor.line_height <= 0
            || anchor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || ladder_vpos(host, 0, anchor.vertical_pos) != 0
            || !matches!(
                host.column_type,
                ColumnBreakType::None | ColumnBreakType::MultiColumn
            )
            || host
                .controls
                .iter()
                .filter(|control| matches!(control, Control::Table(_)))
                .count()
                != 1
            || !host.controls.iter().all(|control| {
                matches!(control, Control::Table(table) if std::ptr::eq(table.as_ref(), child))
                    || matches!(control, Control::ColumnDef(column) if column.column_count == 1)
            })
            || !structural(successor)
            || parent.common.height == 0
            || child.common.height == 0
        {
            return None;
        }
        let mut lines = Vec::new();
        let mut reset = None;
        for (pi, para) in child_cell.paragraphs.iter().enumerate() {
            if !structural(para) {
                return None;
            }
            for (li, line) in para.line_segs.iter().enumerate() {
                if super::height_measurer::stored_seg_is_row_fragment(para, li) {
                    continue;
                }
                let top = ladder_vpos(para, li, line.vertical_pos);
                if top < 0 || (lines.is_empty() && top != 0) {
                    return None;
                }
                if lines.last().is_some_and(|&(_, _, before)| top <= before) {
                    if top != 0 || reset.replace(lines.len()).is_some() {
                        return None;
                    }
                }
                crate::storage::optional(storage.push(&mut lines, (pi, li, top)), failure)?;
            }
        }
        let reset = reset?;
        let padding = child_cell.effective_padding(&child.padding);
        let (pi, li, top) = *lines.get(reset.checked_sub(1)?)?;
        let first_ink_end = i64::from(top)
            + i64::from(child_cell.paragraphs[pi].line_segs[li].line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        if first_ink_end > i64::from(child.common.height) {
            return None;
        }
        let (pi, li, top) = *lines.last()?;
        let closing = i64::from(top)
            + i64::from(child_cell.paragraphs[pi].line_segs[li].line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        let next = successor.line_segs.first()?;
        if i64::from(ladder_vpos(successor, 0, next.vertical_pos)) != closing {
            return None;
        }
        let mut row_heights = crate::storage::optional(storage.filled(last_row, None), failure)?;
        for other in &parent.cells {
            if other.row_span != 1 {
                return None;
            }
            if usize::from(other.row) < last_row {
                let height = text_end(other, parent)?;
                let slot = &mut row_heights[usize::from(other.row)];
                *slot = Some(slot.unwrap_or(0i64).max(height));
            }
        }
        let prefix = row_heights
            .into_iter()
            .try_fold(0i64, |sum, height| Some(sum + height?))?
            + i64::from(parent.cell_spacing) * last_row as i64;
        let parent_padding = cell.effective_padding(&parent.padding);
        let parent_pad = i64::from(parent_padding.top) + i64::from(parent_padding.bottom);
        let opening = i64::from(child.common.height) + parent_pad;
        if prefix + opening != i64::from(parent.common.height) {
            return None;
        }
        for other in parent
            .cells
            .iter()
            .filter(|other| usize::from(other.row) == last_row)
        {
            if !std::ptr::eq(other, cell) && text_end(other, parent)? > opening {
                return None;
            }
        }
        let mut final_end = closing;
        for para in cell.paragraphs.iter().skip(1) {
            if !structural(para) {
                return None;
            }
            for (index, line) in para.line_segs.iter().enumerate() {
                let top = i64::from(ladder_vpos(para, index, line.vertical_pos));
                if top < closing {
                    return None;
                }
                final_end = final_end.max(top + i64::from(line.line_height));
            }
        }
        Some(StoredNestedRowFrames {
            lines,
            reset,
            opening_height_hu: i32::try_from(child.common.height).ok()?,
            closing_height_hu: i32::try_from(closing).ok()?,
            parent_row_height_hu: i32::try_from(opening + final_end + parent_pad).ok()?,
        })
    })
}

/// 공백 호스트의 저장 줄이 float 뒤에 있을 때, 앞 본문과 그 줄이 닫는 개체 상자.
/// 공백 줄을 개체 앞에 다시 예약하지 않고 원래 뒤 줄과 후속 문단을 보존한다.
pub(crate) fn stored_float_before_whitespace_line_frame(
    previous: &Paragraph,
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    measured_height: f64,
    successor_spacing_before: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::{
        control::Control,
        paragraph::{ColumnBreakType, LineSeg},
    };
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let before = previous.line_segs.last()?;
    let after = successor.line_segs.first()?;
    if host.text.is_empty()
        || !host.text.chars().all(char::is_whitespace)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.column_type != ColumnBreakType::None
        || successor.column_type != ColumnBreakType::None
        || [previous, host, successor].iter().any(|para| {
            para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para.source_line_seg_vertical_pos.is_some()
                || para
                    .line_segs
                    .iter()
                    .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        })
        || before.line_height <= 0
        || anchor.line_height <= 0
        || i64::from(anchor.line_height) + i64::from(anchor.line_spacing) <= 0
        || table.common.treat_as_char
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        || table.caption.is_some()
        || signed_hwpunit(table.common.vertical_offset) < 0
        || !measured_height.is_finite()
        || !successor_spacing_before.is_finite()
        || successor_spacing_before < 0.0
        || !dpi.is_finite()
        || dpi <= 0.0
        || (measured_height * 7200.0 / dpi).round() != f64::from(table.common.height)
    {
        return None;
    }
    let previous_advance = match previous.controls.as_slice() {
        [] => i64::from(before.line_height) + i64::from(before.line_spacing),
        [Control::Table(previous_table)]
            if previous.text.trim().is_empty()
                && before.segment_width == 0
                && is_para_topbottom_float(&previous_table.common)
                && previous_table.common.flow_with_text
                && previous_table.common.vertical_offset == 0
                && previous_table.caption.is_none() =>
        {
            // 폭 0 호스트는 앞 표의 글줄을 별도로 전진하지 않는다.
            i64::from(previous_table.common.height)
                + i64::from(previous_table.outer_margin_top)
                + i64::from(previous_table.outer_margin_bottom)
        }
        _ => return None,
    };
    let start = i64::from(before.vertical_pos) + previous_advance;
    let top = start
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(table.outer_margin_top);
    let end = top + i64::from(table.common.height) + i64::from(table.outer_margin_bottom);
    let host_line_end = end + i64::from(anchor.line_height) + i64::from(anchor.line_spacing);
    let next_before = (successor_spacing_before * 7200.0 / dpi).round() as i64;
    if start < 0
        || end != i64::from(anchor.vertical_pos)
        || !(host_line_end == i64::from(after.vertical_pos)
            || host_line_end.checked_add(next_before) == Some(i64::from(after.vertical_pos)))
    {
        return None;
    }
    let px = |hu: i64| hu as f64 * dpi / 7200.0;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: px(start),
        stored_host_origin: Some(px(end)),
        stored_successor_line_origin: Some(px(i64::from(after.vertical_pos))),
        table_left: None,
        table_top: px(top),
        // 호스트의 공백 줄은 표 뒤에서 실제 줄 상자와 간격을 점유한다.
        // 표 끝만 예약하면 뒤 가시 호스트의 표가 자기 제목 위로 되감긴다.
        occupied_bottom: px(i64::from(after.vertical_pos)),
    })
}

/// 앞 글줄의 전진 끝과 다음 쪽의 본문 재시작이 닫는 저장 표 상자다.
/// 표가 원래 줄 폭을 가진 빈 호스트에 저장되어도 개체 원점은 같은 바깥 상자다.
/// 빈 호스트 줄은 상자 앞이나 뒤에 저장될 수 있다. 앞 줄 끝과 실측 본체·여백으로
/// 그 소속을 확인하고 호스트 줄 높이를 별도로 더하지 않는다.
pub(crate) fn stored_adjacent_line_table_frame(
    previous: &Paragraph,
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    measured_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    let before = previous.line_segs.last()?;
    let after = successor.line_segs.first()?;
    // 문단 재구성으로 바뀐 누적 좌표가 아니라 세 원본 줄의 같은 쪽 축을 쓴다.
    // 뒤 원점만 복원하고 앞 두 줄을 누적 축에서 읽으면 앞 표까지 새 쪽으로 밀린다.
    let anchor_vpos = ladder_vpos(host, 0, anchor.vertical_pos);
    let before_vpos = ladder_vpos(previous, previous.line_segs.len() - 1, before.vertical_pos);
    let after_vpos = ladder_vpos(successor, 0, after.vertical_pos);
    let valid = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && !para.line_segs.is_empty()
            && para.line_segs.iter().all(|line| {
                line.line_height > 0 && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
    };
    if !valid(previous)
        || !valid(host)
        || !valid(successor)
        // 이전 제목의 쪽 시작과 후속 본문의 쪽 시작은 이 호스트가 속한
        // 현재 프레임을 무효로 만들지 않는다. 호스트 자체의 전환은 별개다.
        || !matches!(previous.column_type, ColumnBreakType::None | ColumnBreakType::Page)
        || host.column_type != ColumnBreakType::None
        || !matches!(successor.column_type, ColumnBreakType::None | ColumnBreakType::Page)
        || !previous.controls.is_empty()
        || !successor.controls.is_empty()
        || para_has_non_whitespace_text(host)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || anchor_vpos <= 0
        || before_vpos < 0
        || after_vpos != 0
        || table.common.treat_as_char
        || !table.common.flow_with_text
        || !is_para_topbottom_float(&table.common)
        // 가로 문단·단 기준은 별도로 계산한다. 같은 저장 세로 앵커의
        // 위 여백과 점유 끝은 가로 기준에 따라 달라지지 않는다.
        || !matches!(table.common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || signed_hwpunit(table.common.vertical_offset) < 0
        || table.common.height == 0
        || !measured_height.is_finite()
        || dpi <= 0.0
        || (measured_height * 7200.0 / dpi).round() != f64::from(table.common.height)
    {
        return None;
    }
    let frame_start_hu =
        i64::from(before_vpos) + i64::from(before.line_height) + i64::from(before.line_spacing);
    let frame_end_hu = frame_start_hu
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    // 앞에 저장된 앵커와 바깥 상자 뒤에 저장된 빈 줄을 구분한다.
    // 두 경계 어느 쪽도 닫지 않는 vpos를 표의 원점으로 추정하지 않는다.
    if ![frame_start_hu, frame_end_hu].contains(&i64::from(anchor_vpos))
        // 공백 호스트는 자체 줄 상자를 소비한다. 뒤 경계에 저장된 위치만으로
        // 그 줄을 빈 개체 앵커로 바꾸지 않으며, 기존 앞 경계 계약은 보존한다.
        || (i64::from(anchor_vpos) != frame_start_hu && !host.text.is_empty())
    {
        return None;
    }
    let anchor_y = hwpunit_to_px(i32::try_from(frame_start_hu).ok()?, dpi);
    let table_top = anchor_y
        + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
        + hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y,
        stored_host_origin: Some(anchor_y),
        stored_successor_line_origin: None,
        table_left: None,
        table_top,
        occupied_bottom: table_top
            + measured_height
            + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi),
    })
}

/// 마지막 행이 이어지는 저장 표에서 전체 행 프레임과 첫 개체 프레임의
/// 차이가 뒤 문단의 저장 원점을 정확히 닫으면 종료 조각의 물리 높이이다.
/// 내용 유닛에 없는 빈 밴드도 보존하며, 편집·로컬 재시작은 증거로 쓰지 않는다.
pub(crate) fn stored_rowbreak_closing_frame_height(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let before = host.line_segs.first()?;
    let after = successor.line_segs.first()?;
    // 뒤 문단이 첫 조각의 아래끝보다 위에서 시작하면 같은 쪽에 이어진 문단이 아니다. 종료
    // 조각이 길면 새 쪽의 원점도 호스트보다 클 수 있어 두 vpos 의 크기만으로는 알 수 없다.
    let starts_above_first_frame_end = i64::from(after.vertical_pos)
        < i64::from(before.vertical_pos)
            + i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom);
    if host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host
            .line_segs
            .iter()
            .chain(&successor.line_segs)
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || !successor.controls.is_empty()
        || after.vertical_pos <= 0
        || !starts_above_first_frame_end
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.row_count <= 1
        || table.common.height == 0
        || table.caption.is_some()
    {
        return None;
    }
    let rows = table.get_raw_row_heights();
    if rows.len() != usize::from(table.row_count) || rows.contains(&0) {
        return None;
    }
    let whole = rows.iter().map(|height| i64::from(*height)).sum::<i64>()
        + i64::from(table.cell_spacing) * (rows.len() - 1) as i64;
    let remaining = whole - i64::from(table.common.height);
    // 뒤 문단 원점은 표 상자와 바깥 여백을 함께 닫는다. 반환 높이는
    // 표 상자만 소유하고 여백은 기존 조각 배치가 별도로 예약한다.
    let margins = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    (remaining > 0 && remaining + margins == i64::from(after.vertical_pos))
        .then(|| remaining as f64 * dpi / 7200.0)
}

/// 세 쪽 이상에 이어진 마지막 행의 종료 조각 물리 높이.
///
/// 한/글은 행 선언 높이에서 앞 조각들이 쓴 상자를 뺀 나머지를 종료 조각에 준다. 가운데
/// 조각은 쪽 전체 상자(본문 높이 − 바깥 위·아래 여백 − 비끝 조각 안쪽 거리)이므로,
/// 뒤 문단의 저장 원점으로 구한 종료 조각과 첫 개체 프레임을 뺀 나머지가 그 상자의 정수
/// 배일 때만 저장 원점을 증거로 쓴다. 배수가 아니면 뒤 문단은 이 조각에 붙어 있지 않다.
/// 금융위 보도자료 「연금자산의 효율적 관리 방안」 1~6쪽: 582 + 354380 − 첫 프레임 21019 −
/// 종료 34999 = 298944 = 4 × 74736, 한/글 2020 Print 의 종료 조각은 내용보다 2224HU 길다.
///
/// `leading_rows_hu` 는 마지막 행 앞 행들의 높이 합이다. 선언이 0 인 빈 행은 측정 높이를 쓴다.
pub(crate) fn stored_rowbreak_paged_closing_frame_height(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    leading_rows_hu: i64,
    body_height_hu: i64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let after = successor.line_segs.first()?;
    let last_row = table.row_count.checked_sub(1)?;
    let mut tail = table.cells.iter().filter(|cell| cell.row == last_row);
    let (Some(cell), None) = (tail.next(), tail.next()) else {
        return None;
    };
    if host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || cell.dirty_flag
        || host.line_segs.is_empty()
        || host
            .line_segs
            .iter()
            .chain(&successor.line_segs)
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || !host.text.trim().is_empty()
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !successor.text.trim().is_empty()
        || !successor.controls.is_empty()
        || last_row == 0
        || cell.row_span != 1
        || cell.height > i32::MAX as u32
        || table.common.height == 0
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
    {
        return None;
    }
    let margins = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    let closing = i64::from(after.vertical_pos) - margins;
    let page_frame = body_height_hu - margins - i64::from(rowbreak_fragment_bottom_inset_hu(table));
    let whole = leading_rows_hu
        + i64::from(cell.height)
        + i64::from(table.cell_spacing) * i64::from(last_row);
    let middle = whole - i64::from(table.common.height) - closing;
    if closing <= 0 || closing > page_frame || page_frame <= 0 || middle <= 0 {
        return None;
    }
    let pages = (middle + page_frame / 2) / page_frame;
    // 안쪽 거리 100 은 정본에서 101~104 로 잰 값이라 조각마다 그만큼의 오차가 남는다.
    (pages >= 1 && (middle - pages * page_frame).abs() <= 4 * pages)
        .then(|| closing as f64 * dpi / 7200.0)
}

/// host 문단의 글이 모두 자리차지 표 위에서 끝나는가. 글이 없거나, 저장 줄이 하나이고
/// 그 줄 상자(`lh + ls`)가 문단 기준 세로 오프셋 안에서 닫히면 다음 문단은 표 바로 뒤에
/// 온다 — 표 뒤로 이어지는 host 글줄이 후속 원점에 섞이지 않는다.
/// [#9479] 50627 「□ 자격요건 …」 host: 줄 1600+960 ≤ 오프셋 3115.
pub(crate) fn host_text_precedes_table(host: &Paragraph, table: &Table) -> bool {
    if host.text.trim().is_empty() {
        return true;
    }
    let [line] = host.line_segs.as_slice() else {
        return false;
    };
    table.common.vert_rel_to == VertRelTo::Para
        && line.line_height > 0
        && i64::from(line.line_height) + i64::from(line.line_spacing.max(0))
            <= i64::from(signed_hwpunit(table.common.vertical_offset))
}

/// 원본 쪽 프레임에서 재개한 단일 셀 뒤 빈 문단의 저장 원점이다.
/// 셀 선언 높이에는 여러 앞 조각이 들어갈 수 있으므로 첫 상자 하나만
/// 빼서 마지막 상자를 추측하지 않는다. 호출자가 실제 재개 컷의 출처를
/// 확인하고 이 하단과 현재 조각 원점의 차이를 예약·배치에 함께 전달한다.
/// 후속 문단 원점에는 아래 바깥여백도 들어 있다. 표 상자의 하단에서는
/// 이를 제외하여 예약과 배치가 같은 여백을 다시 내용 높이로 소비하지 않는다.
pub(crate) fn stored_single_cell_closing_frame_bottom(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let [cell] = table.cells.as_slice() else {
        return None;
    };
    let [next] = successor.line_segs.as_slice() else {
        return None;
    };
    if table.row_count != 1
        || table.col_count != 1
        || cell.row_span != 1
        || cell.col_span != 1
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || table.common.height == 0
        || table.common.height >= cell.height
        || cell.height > i32::MAX as u32
        || !host_text_precedes_table(host, table)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !successor.text.is_empty()
        || !successor.controls.is_empty()
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || next.vertical_pos <= 0
        || host.line_segs.is_empty()
        || host
            .line_segs
            .iter()
            .chain(&successor.line_segs)
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    if table.outer_margin_bottom == 0 {
        return Some(hwpunit_to_px(next.vertical_pos, dpi));
    }
    stored_closed_cell_frame::terminal_cell_border_before_successor_hu(table, successor)
        .map(|bottom| hwpunit_to_px(bottom, dpi))
        .or_else(|| {
            // 잉크 끝과 독립 두 프레임의 빈 종료 띠는 서로 다른 소유다.
            // 실제 한 번의 저장 재시작과 셀 총높이/후속 원점 종료식을 함께 인증한다.
            stored_two_frame_successor_origin_hu(table, successor)?;
            closing_frame_height_after_host_text(host, successor, table, dpi)
        })
}

/// 독립 두 프레임 종료식으로 입증된 종료 조각 본체 높이.
/// 바깥 여백은 기존 예약·배치 경로에서 별도로 소유한다.
pub(crate) fn stored_single_cell_closing_frame_height(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    dpi: f64,
) -> Option<f64> {
    if !host.text.trim().is_empty() {
        return None;
    }
    closing_frame_height_after_host_text(host, successor, table, dpi)
}

/// 꼬리 조각 예약(`stored_single_cell_closing_frame_bottom`)만 쓰는 종료식이다. host 글이
/// 모두 표 위에서 끝나면(`host_text_precedes_table`) 후속 원점은 표 바로 뒤라 같은 등식이
/// 성립한다. 첫 조각·여는 프레임 판정은 종전대로 빈 host 만 본다.
fn closing_frame_height_after_host_text(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let [cell] = table.cells.as_slice() else {
        return None;
    };
    let [next] = successor.line_segs.as_slice() else {
        return None;
    };
    if table.row_count != 1
        || table.col_count != 1
        || cell.row_span != 1
        || cell.col_span != 1
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.caption.is_some()
        || table.common.height == 0
        || table.common.height >= cell.height
        || cell.height > i32::MAX as u32
        || !host_text_precedes_table(host, table)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !successor.text.trim().is_empty()
        || !successor.controls.is_empty()
        || cell.dirty_flag
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || next.vertical_pos <= 0
        || host.line_segs.is_empty()
        || host
            .line_segs
            .iter()
            .chain(&successor.line_segs)
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    if table.outer_margin_bottom > 0 {
        // A resumed source viewport can own a blank closing band. The
        // independently stored successor closes the remaining cell frame,
        // including both fragment margins. Do not infer it from ink height.
        let remaining = i64::from(cell.height) - i64::from(table.common.height);
        let outer = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
        if remaining + outer != i64::from(next.vertical_pos) {
            return None;
        }
        Some(hwpunit_to_px(
            next.vertical_pos
                .checked_sub(i32::from(table.outer_margin_bottom))?,
            dpi,
        ))
    } else {
        Some(hwpunit_to_px(next.vertical_pos, dpi))
    }
}

/// 다음 빈 문단이 누적 저장 원점과 개체 프레임의 끝을 정확히 잇는 경우,
/// 선언 높이를 첫 RowBreak 조각의 물리 높이로 반환한다.
pub(crate) fn stored_cumulative_rowbreak_opening_frame_height(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    dpi: f64,
) -> Option<f64> {
    let first = host.line_segs.first()?;
    let next = successor.line_segs.first()?;
    if host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || !para_has_non_whitespace_text(host)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !successor.text.is_empty()
        || !successor.controls.is_empty()
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.row_count <= 1
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
    {
        return None;
    }
    let offset = signed_hwpunit(table.common.vertical_offset);
    let expected =
        i64::from(first.vertical_pos) + i64::from(offset) + i64::from(table.common.height);
    (offset > 0 && expected == i64::from(next.vertical_pos))
        .then(|| hwpunit_to_px(table.common.height as i32, dpi))
}

/// 종료 조각의 실제 하단과 뒤 원본 줄 사이에 저장된 바깥 아래 여백이다.
/// 원본 줄의 시작점과 프레임의 종료식이 맞는 경우만 반환한다.
pub(crate) fn stored_terminal_rowbreak_outer_margin_px(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    fragment_bottom: f64,
    dpi: f64,
) -> Option<f64> {
    stored_terminal_rowbreak_outer_margin_with_consumed_host_px(
        host,
        successor,
        table,
        fragment_bottom,
        false,
        dpi,
    )
}

/// 앞 프레임에서 이미 소비한 제목·주석은 이어받기 프레임의 공간을 다시 차지하지 않는다.
/// 다른 개체가 없고 뒤 저장 줄이 종료 여백을 정확히 닫는 경우에만 이 계약을 확장한다.
pub(crate) fn stored_terminal_rowbreak_outer_margin_with_consumed_host_px(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    fragment_bottom: f64,
    host_consumed_in_previous_frame: bool,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    // 나뉜 빈 어울림 표의 host 줄이 끝 조각 뒤에 저장됐으면, 조각의 바깥 상자를 닫는 줄은
    // 다음 문단이 아니라 그 host 줄이다(문서 #848 52쪽: 조각 끝 31530 + 바깥 아래 283HU =
    // host 줄 31806, 다음 문단 33806 = host 줄 + 2000HU).
    let line = square_split_host_line_after_tail(host, table, successor)
        .or_else(|| successor.line_segs.first())?;
    let consumed_host = host_consumed_in_previous_frame
        && host
            .controls
            .iter()
            .filter(|c| matches!(c, Control::Table(_)))
            .count()
            == 1
        && host.controls.iter().all(|c| {
            matches!(
                c,
                Control::Table(_) | Control::Footnote(_) | Control::Endnote(_)
            )
        })
        && successor.text.is_empty()
        && successor.controls.is_empty();
    // 이 함수는 끝 조각에서만 부른다 — 제목 줄은 첫 조각 위에서 이미 끝났다.
    let titled_square = stored_titled_square_continuation(host, table);
    if (!consumed_host
        && !titled_square
        && (para_has_non_whitespace_text(host)
            || !matches!(host.controls.as_slice(), [Control::Table(_)])))
        || host.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || host
            .line_segs
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
        || table.common.treat_as_char
        || !(is_para_topbottom_float(&table.common)
            || empty_square_fragment_box(host, table)
            || titled_square)
        // 빈 어울림 표는 칸 단위로 나눠도 끝 조각이 같은 바깥 상자를 닫는다(문서 #848 64쪽:
        // 12행 표의 끝 두 행 + 위·아래 141HU = 다음 문단 vpos 19834).
        || !(table.layout_page_break() == TablePageBreak::RowBreak
            || (table.layout_page_break() == TablePageBreak::CellBreak
                && empty_square_fragment_box(host, table)))
        || table.outer_margin_bottom == 0
    {
        return None;
    }
    let margin = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    ((fragment_bottom + margin - hwpunit_to_px(line.vertical_pos, dpi)).abs() <= 0.5)
        .then_some(margin)
}

/// 저장된 상자가 본문을 글줄 하나도 남기지 않고 채우는가. 그러면 저장 때도 쪽 맨 위에서 나뉜
/// 기록이다(예술인 권리 비교표 29쪽: 40102HU + 여백 566HU, 본문 41106HU, 글줄 1100HU).
pub(crate) fn stored_box_fills_page(
    para: &crate::model::paragraph::Paragraph,
    table: &crate::model::table::Table,
    page_height: f64,
    dpi: f64,
) -> bool {
    para.line_segs.first().is_some_and(|line| {
        let outer = i32::try_from(table.common.height)
            .unwrap_or(i32::MAX)
            .saturating_add(i32::from(table.outer_margin_top))
            .saturating_add(i32::from(table.outer_margin_bottom));
        (0.0..hwpunit_to_px(line.line_height, dpi))
            .contains(&(page_height - hwpunit_to_px(outer, dpi)))
    })
}

/// 표 앞에서 선행 소비한 줄 다음의 저장 원점이 종료 조각의 바깥 상자를 닫는다.
/// 다음 쪽 첫 줄은 문단 첫 줄과 다르므로 실제 소유 컷을 받아 판정한다.
pub(crate) fn stored_terminal_rowbreak_outer_margin_after_prefix_px(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    successor_start_line: usize,
    fragment_bottom: f64,
    dpi: f64,
) -> Option<f64> {
    let previous = successor
        .line_segs
        .get(successor_start_line.checked_sub(1)?)?;
    let line = successor.line_segs.get(successor_start_line)?;
    if !ParagraphFloatPlacement::stored_head_host_lines_are_valid(host, table, 0)
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !successor.controls.is_empty()
        || successor.stored_text_partition_is_dirty()
        || successor.cell_format_vpos_dirty
        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
        || line.vertical_pos >= previous.vertical_pos
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.outer_margin_bottom == 0
    {
        return None;
    }
    let margin = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    ((fragment_bottom + margin - hwpunit_to_px(line.vertical_pos, dpi)).abs() <= dpi / 7200.0)
        .then_some(margin)
}

/// 문단 상대 떠 있는 개체의 확정된 배치. 모든 값은 단 상대 px다.
/// 예약과 출력이 같은 결과를 사용하므로 renderer에서 원점을 다시 더하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParagraphFloatPlacement {
    /// 기하만으로 문단 흐름을 소비하지 않는다. 떠 있는 배제 영역 위에
    /// 후속 텍스트가 들어갈 공간이 남을 수 있다.
    pub flow: ParagraphFloatFlow,
    pub anchor_y: f64,
    /// 텍스트 생성과 공유하는 유효 저장 줄 또는 현재 재조판 호스트 원점.
    /// None이면 이어받기를 포함한 기존 흐름 호스트 계약을 유지한다.
    pub stored_host_origin: Option<f64>,
    /// 전체 저장 프레임이 닫는 후속 첫 글줄 원점. 후속 문단의 앞 간격도 이 경계에 포함된다.
    pub stored_successor_line_origin: Option<f64>,
    /// 바깥여백을 이미 소비한 표 왼쪽 원점. None이면 기존 가로 배치 계약이다.
    pub table_left: Option<f64>,
    /// 표와 캡션을 함께 담는 배치 상자의 상단. 위 캡션은 이 상자 안에서 배치한다.
    pub table_top: f64,
    pub occupied_bottom: f64,
}
crate::storage::clone_copy!(ParagraphFloatPlacement);

/// 본문 제한을 켠 빈 호스트의 세로 캡션 표는 완전한 흐름 상자를 공유한다.
/// 원점은 호출자가 확정한 lane이며 표와 캡션을 다시 독립 이동하지 않는다.
pub(crate) fn captioned_para_table_frame(
    table: &Table,
    outer_top: f64,
    before: f64,
    measured_height: f64,
    after: f64,
) -> Option<ParagraphFloatPlacement> {
    let caption = table.caption.as_ref()?;
    if !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || !matches!(
            caption.direction,
            crate::model::shape::CaptionDirection::Top
                | crate::model::shape::CaptionDirection::Bottom
        )
        || caption.paragraphs.is_empty()
        || ![outer_top, before, measured_height, after]
            .iter()
            .all(|value| value.is_finite())
        || measured_height <= 0.0
    {
        return None;
    }
    let table_top = outer_top + before;
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: outer_top,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top,
        occupied_bottom: table_top + measured_height + after,
    })
}

/// A trailing picture is anchored to the stored line containing its control.
/// Reserve its band only when the following stored text can use the gap.
pub(crate) fn trailing_picture_gap_placement(
    host: &Paragraph,
    following: &[Paragraph],
    control_index: usize,
    host_y: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let [Control::Picture(picture)] = host.controls.as_slice() else {
        return None;
    };
    let common = &picture.common;
    if control_index != 0
        || picture.caption.is_some()
        || common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.horz_rel_to != HorzRelTo::Column
        || common.text_wrap != TextWrap::TopAndBottom
        || host.stored_text_partition_is_dirty()
        || host.text.trim().is_empty()
        || host.line_segs.len() < 2
    {
        return None;
    }
    let index = super::layout::control_line_seg_index(host, control_index)?;
    if index + 1 != host.line_segs.len() {
        return None;
    }
    let first = host.line_segs.first()?;
    let owner = host.line_segs.get(index)?;
    if host.line_segs.iter().any(|line| {
        line.line_height <= 0
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    }) || host.line_segs.windows(2).any(|pair| {
        pair[1].vertical_pos
            != pair[0]
                .vertical_pos
                .saturating_add(pair[0].line_height)
                .saturating_add(pair[0].line_spacing)
    }) {
        return None;
    }
    let anchor_delta = owner.vertical_pos.checked_sub(first.vertical_pos)?;
    let offset = body_para_topbottom_vertical_offset_hu(common);
    let band_top = owner.vertical_pos.checked_add(offset)?;
    // Confirm a visible successor line genuinely fits in the gap before the
    // picture. The saved text ladder must still be continuous up to that line.
    let mut expected = owner
        .vertical_pos
        .checked_add(owner.line_height)?
        .checked_add(owner.line_spacing)?;
    let mut visible_fits = false;
    for paragraph in following {
        if !paragraph.controls.is_empty()
            || paragraph.stored_text_partition_is_dirty()
            || paragraph.column_type != crate::model::paragraph::ColumnBreakType::None
        {
            break;
        }
        for line in &paragraph.line_segs {
            if line.vertical_pos != expected
                || line.line_height <= 0
                || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            {
                return None;
            }
            if line.vertical_pos.checked_add(line.line_height)? > band_top {
                if !visible_fits {
                    return None;
                }
                let anchor_y = host_y + hwpunit_to_px(anchor_delta, dpi);
                let top = anchor_y + hwpunit_to_px(offset, dpi);
                let height = hwpunit_to_px(common.height as i32, dpi)
                    + hwpunit_to_px(
                        i32::from(common.margin.top) + i32::from(common.margin.bottom),
                        dpi,
                    );
                return Some(ParagraphFloatPlacement {
                    flow: ParagraphFloatFlow::Exclusion,
                    anchor_y,
                    stored_host_origin: Some(host_y),
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top + height,
                });
            }
            visible_fits |= !paragraph.text.trim().is_empty();
            expected = line
                .vertical_pos
                .checked_add(line.line_height)?
                .checked_add(line.line_spacing)?;
        }
    }
    None
}

/// A following flow table must preserve the accepted end of earlier flow
/// frames, including their outer margins and a stored inline line's trailing
/// advance. Painted borders alone do not carry that reservation. Exclusion-only
/// overlays and inline boxes without an accepted advance do not establish a floor.
pub(crate) fn preceding_control_flow_bottom_px(
    placements: &std::collections::HashMap<(usize, usize), ParagraphFloatPlacement>,
    inline_placements: &std::collections::HashMap<(usize, usize), InlineBoxPlacement>,
    para_index: usize,
) -> Option<f64> {
    placements
        .iter()
        .filter(|((index, _), placement)| {
            *index < para_index && placement.advances_paragraph_flow()
        })
        .map(|(_, placement)| placement.occupied_bottom)
        .chain(
            inline_placements
                .iter()
                .filter(|((index, _), _)| *index < para_index)
                .filter_map(|(_, placement)| placement.advance_end),
        )
        .filter(|bottom| bottom.is_finite())
        .reduce(f64::max)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParagraphFloatFlow {
    Exclusion,
    /// 같은 문단의 앞 글줄과 뒤 글줄 사이에 놓인 자리차지 표다.
    SplitHost {
        prefix_lines: usize,
    },
    /// A valid saved successor strip participates in the object's side flow.
    /// The host advances independently; leaving the strip closes the accepted
    /// outer box. An exclusion without that strip retains its prior flow owner.
    StoredSquareWrap,
    /// 저장된 호스트 줄이 어울림 표의 바깥 상자 아래에서 시작한다.
    /// occupied_bottom은 글줄의 시작이고 줄간격을 포함한 전진은 한 번만 소비한다.
    StoredBelowSquare {
        line_advance: f64,
    },
    /// A control-only anchor consumes the formatted object box, including its
    /// after-space. It has no separate host text line to emit on a budget miss.
    EmptyHost,
    /// 계산한 빈 글줄은 표와 독립적으로 흐름을 전진한다. 표의 실제 상자는
    /// 배제 영역으로 남겨 다음 줄이 그 위의 빈 공간을 사용할 수 있게 한다.
    ComputedEmptyHost {
        line_advance: f64,
        /// 괘선 앞의 바깥 위 여백도 점유한다. 세로 오프셋의 실제 빈 공간과 구별한다.
        outer_box_top: f64,
    },
    /// The trailing object cannot fit in the host line's remaining inline space.
    NextLine,
    /// 같은 계산 줄의 형제 표 본체가 호스트 글줄보다 먼저 흐름을 차지한다.
    /// 글 뒤 개체의 폭 부족으로 생긴 NextLine과 글줄 소유를 혼동하지 않는다.
    CoanchoredTable,
    /// The saved successor line starts at the picture's occupied bottom. Its
    /// spacing-before is already inside that reservation, not an extra gap.
    StoredPicture {
        next_flow_y: f64,
    },
    /// 같은 호스트의 복수 그림은 합집합 상자와 호스트 줄을 한 번 소유한다.
    StoredPictureGroup {
        next_flow_y: f64,
    },
    /// TAC 줄과 함께 수용한 그림이다. 호스트 줄은 다른 쪽에 남을 수도
    /// 있으며, 문단 끝은 표의 흐름과 그림의 점유를 합쳐 닫는다.
    InlineHostPicture {
        next_flow_y: f64,
    },
    /// 용지 기준 프레임은 쪽 시작 본문을 예약하되 뒤 호스트 글줄을 되감지 않는다.
    AbsolutePageFrame,
    /// 글앞·글뒤 개체의 확정된 원점. 본문 배제 및 시작/끝 전진을 소유하지 않는다.
    AbsoluteOverlay,
}

/// 뒤 호스트의 용지 기준 자리차지 도형과 본문 재시작이 같은 상자를 닫는 경우.
/// 문단 기준 이동이나 로컬 되감김을 쪽 소유로 추정하지 않는다.
pub(crate) fn stored_future_paper_shape_frame(
    following: &[Paragraph],
    reset_line: &crate::model::paragraph::LineSeg,
    body: &LayoutRect,
    paper_width: f64,
    dpi: f64,
) -> Option<(usize, usize, ParagraphFloatPlacement)> {
    use crate::model::paragraph::LineSeg;
    let reset_vpos = reset_line.vertical_pos;
    if reset_vpos <= 0 || !dpi.is_finite() || dpi <= 0.0 {
        return None;
    }
    let valid_line = |line: &LineSeg| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0
    };
    let origin = hwpunit_to_px(reset_vpos, dpi);
    if origin >= body.height {
        return None;
    }
    let mut result = None;
    for (owner, para) in following.iter().enumerate() {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
            || !para.line_segs.iter().all(valid_line)
        {
            continue;
        }
        for (ci, control) in para.controls.iter().enumerate() {
            let Control::Shape(shape) = control else {
                continue;
            };
            let common = shape.common();
            if common.treat_as_char
                || !matches!(common.text_wrap, TextWrap::TopAndBottom | TextWrap::Square)
                || common.vert_rel_to != VertRelTo::Paper
                || common.vert_align != VertAlign::Top
                || common.height == 0
                || common.height > i32::MAX as u32
                || common.width == 0
                || common.width > i32::MAX as u32
            {
                continue;
            }
            // 어울림 개체도 원본의 전폭 줄이 완전 프레임 뒤에서 재개할 수 있다.
            // 옆 차선의 줄이나 로컬 되감김을 자리차지 프레임으로 바꾸지 않는다.
            let square_frame = common.text_wrap == TextWrap::Square;
            if square_frame {
                let full_width = |line: &LineSeg| {
                    line.column_start == 0
                        && (hwpunit_to_px(line.segment_width as i32, dpi) - body.width).abs()
                            <= dpi / 7200.0
                };
                if !valid_line(reset_line)
                    || !full_width(reset_line)
                    || !para
                        .line_segs
                        .iter()
                        .all(|line| line.vertical_pos >= reset_vpos && full_width(line))
                    || !para.line_segs.windows(2).all(|lines| {
                        lines[1].vertical_pos >= lines[0].vertical_pos
                            && lines[1].text_start >= lines[0].text_start
                    })
                {
                    continue;
                }
            }
            let caption = super::composer::shape_caption_for_layout(shape);
            if caption.as_ref().is_some_and(|caption| {
                caption.paragraphs.iter().any(|p| {
                    p.stored_text_partition_is_dirty()
                        || p.cell_format_vpos_dirty
                        || p.line_segs.is_empty()
                        || !p.line_segs.iter().all(valid_line)
                        || !p.controls.iter().all(|c| {
                            matches!(
                                c,
                                Control::AutoNumber(_) | Control::Field(_) | Control::Hyperlink(_)
                            )
                        })
                })
            }) {
                continue;
            }
            let frame_height = super::composer::captioned_shape_height_px(
                hwpunit_to_px(common.height as i32, dpi),
                &caption,
                dpi,
            );
            let top_margin = if square_frame {
                i32::from(common.margin.top)
            } else {
                topbottom_shape_top_margin_hu(common)
            };
            let top = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi)
                + hwpunit_to_px(top_margin, dpi);
            let bottom = top + frame_height + hwpunit_to_px(i32::from(common.margin.bottom), dpi);
            if top < 0.0 || !bottom.is_finite() || (bottom - body.y - origin).abs() > dpi / 7200.0 {
                continue;
            }
            let width = hwpunit_to_px(common.width as i32, dpi);
            let offset = hwpunit_to_px(signed_hwpunit(common.horizontal_offset), dpi);
            let (ref_x, ref_width) = if common.horz_rel_to == HorzRelTo::Paper {
                (0.0, paper_width)
            } else {
                (body.x, body.width)
            };
            let mut left = match common.horz_align {
                HorzAlign::Left | HorzAlign::Inside => ref_x + offset,
                HorzAlign::Center => ref_x + (ref_width - width) / 2.0 + offset,
                HorzAlign::Right | HorzAlign::Outside => ref_x + ref_width - width - offset,
            };
            if square_frame && matches!(common.horz_align, HorzAlign::Left | HorzAlign::Inside) {
                left += hwpunit_to_px(i32::from(common.margin.left), dpi);
            }
            if left + width < body.x || left > body.x + body.width {
                continue;
            }
            // 둘 이상의 원본 개체가 같은 원점을 닫으면 소유를 임의로 선택하지 않는다.
            if result.is_some() {
                return None;
            }
            result = Some((
                owner,
                ci,
                ParagraphFloatPlacement {
                    flow: ParagraphFloatFlow::AbsolutePageFrame,
                    anchor_y: 0.0,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: square_frame.then_some(left),
                    table_top: top - body.y,
                    occupied_bottom: origin,
                },
            ));
        }
    }
    result
}

/// 확정 개체 프레임의 후속 줄은 이미 앞 간격을 포함한 저장 원점을 소유한다.
/// 실제 커서가 그 경계에 있을 때만 측정과 배치가 같은 앞 간격을 한 번 소비한다.
pub(crate) fn stored_frame_successor_shared_spacing_px(
    placements: &std::collections::HashMap<(usize, usize), ParagraphFloatPlacement>,
    para_index: usize,
    spacing_before: f64,
    current_y: f64,
) -> f64 {
    if spacing_before <= 0.0 {
        return 0.0;
    }
    placements
        .iter()
        .find_map(|(&(owner, _), placement)| {
            let origin = placement.stored_successor_line_origin?;
            (owner.checked_add(1) == Some(para_index) && (origin - current_y).abs() <= 0.5)
                .then_some(spacing_before)
        })
        .unwrap_or(0.0)
}

/// 저장된 끝 조각의 외곽과 다음 글줄의 원점이 닿으면 앞쪽 이월로
/// 조각이 줄어도 앞 간격을 다시 더하지 않는다. 현재 쪽의 시작 행과
/// 그 행 내부의 컷을 사용해 원래 조각보다 실제로 줄어든 경우만 고른다.
fn shifted_suffix_shares_successor_origin(
    previous_item: Option<&crate::renderer::pagination::PageItem>,
    host: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
    successor_origin: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    use crate::renderer::pagination::PageItem;

    let Some(PageItem::PartialTable {
        is_continuation: true,
        start_row,
        start_cut,
        end_cut,
        ..
    }) = previous_item
    else {
        return false;
    };
    let Some(next) = next else {
        return false;
    };
    let Some(line) = next.line_segs.first() else {
        return false;
    };
    if !end_cut.is_empty()
        || table.repeat_header
        || table.caption.is_some()
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || next.column_type != ColumnBreakType::None
        || !next.controls.is_empty()
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || hwpunit_to_px(line.vertical_pos, dpi) <= successor_origin
        || !stored_complete_column_frame(table)
    {
        return false;
    }
    let Some(row) = stored_suffix_at_line(table, line, &[]) else {
        return false;
    };
    row < *start_row || (row == *start_row && !start_cut.is_empty())
}

/// 편집하지 않은 문단의 저장 첫 줄이 단 위끝에서 잰 `flow_from_body_top` 과 1HU 안에서 같은가.
fn stored_first_line_is_at(para: &Paragraph, flow_from_body_top: f64, dpi: f64) -> bool {
    !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && para.column_type == crate::model::paragraph::ColumnBreakType::None
        && para.line_segs.first().is_some_and(|line| {
            line.vertical_pos > 0
                && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && (flow_from_body_top * 7200.0 / dpi - f64::from(line.vertical_pos)).abs() <= 1.0
        })
}

/// 빈 문단에 달린 자리차지 그림이 다음 줄을 밀어냈으면, 그 줄은 그림의 바깥 상자 바닥에서
/// 바로 시작하고 앞 간격을 다시 두지 않는다. 현재 흐름 끝(그림 바닥)이 다음 문단의 저장 첫
/// 줄과 1HU 안에서 같을 때만 인정한다(문서 이슈 #831 105쪽: 1600 + 602 + 17651 = 19853).
fn stored_line_starts_at_float_bottom(
    host: &Paragraph,
    control_index: usize,
    next: &Paragraph,
    flow_from_body_top: f64,
    dpi: f64,
) -> bool {
    let real = |para: &Paragraph| {
        (!para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty)
            .then(|| para.line_segs.first())
            .flatten()
            .filter(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            .map(|line| i64::from(line.vertical_pos))
    };
    let common = match (host.controls.as_slice(), control_index) {
        ([Control::Picture(picture)], 0) => &picture.common,
        ([Control::Shape(shape)], 0) => shape.common(),
        _ => return false,
    };
    let (Some(anchor), Some(line)) = (real(host), real(next)) else {
        return false;
    };
    let offset = i64::from(signed_hwpunit(common.vertical_offset));
    let outer_bottom = anchor
        + offset
        + i64::from(common.margin.top)
        + i64::from(signed_hwpunit(common.height))
        + i64::from(common.margin.bottom);
    host.text.trim().is_empty()
        && is_para_topbottom_float(common)
        && common.vert_align == VertAlign::Top
        && offset >= 0
        && line > anchor
        // 앵커 줄 위의 앞 간격만큼은 상자가 위에서 시작한다.
        && line <= outer_bottom
        && stored_first_line_is_at(next, flow_from_body_top, dpi)
}

/// [#8149] 글 없는 host 의 문단 기준 자리차지 표 상자 바로 뒤 문단은 한/글이 앞 간격을 그
/// 표의 바깥 아래 여백 안에서 소비한다 — 다음 글줄이 상자 바닥에 놓인다. 저장 사다리가 상자를
/// 인증하면 `stored_frame_successor_shared_spacing_px` 가 같은 일을 하므로, 이 함수는 인증
/// 배치가 없을 때(다음 문단에 저장 줄이 없는 「4.3.x」 제목 등)만 쓴다. 한글문서파일형식 50쪽:
/// 표 317·321 뒤 제목 318·322 가 앞 간격 13.3px 만큼 내려가 표 323 마지막 행이 넘어갔다.
///
/// 앞 간격이 바깥 아래 여백 띠 안에 다 들어갈 때만 앞 간격 전부를 띠가 흡수한다. 앞 간격이
/// 띠보다 크면 한/글은 흡수하지 않는다 — 한/글 Print 는 float_fragment_frames split-rows-60
/// (앞 간격 40.0px > 여백 3.8px) 2쪽 "다음 문단"을 조각 끝 + 여백 + 앞 간격 전부(310.72px)에
/// 둔다. 일부만 빼면 정책연구용역 175쪽(4.0 > 1.9)·1341000 연구보고서 55쪽(7.6 > 1.9)이 어긋난다.
/// 조판과 배치가 같은 직전 항목으로 판정한다.
///
/// 저장 조판에서 다음 문단의 저장 첫 줄이 있으면 그 줄이 증언하는 앞 간격 소비량(커서 + 앞
/// 간격 − 저장 위치)을 쓴다. samples 의 흡수 사례 118곳 중 117곳은 저장 줄이 위 규칙의 흡수량을
/// 증언한다. hwpspec 54쪽 pi=341(이어지는 마지막 조각 뒤 테두리 문단)은 소비 0(저장 vpos 141.8px =
/// 상자 끝 128.4 + 앞 간격 13.3), rowbreak-problem-pages 5쪽 pi=12 는 앞 간격 전부를 증언한다 —
/// 이 경우 흡수량만 빼면 devel 의 `stored_successor_shared_spacing_px` 가 저장 줄과
/// 맞추던 커서가 어긋나 문단이 내려간다.
pub(crate) fn empty_host_float_successor_absorbed_spacing_px(
    previous_items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    para_index: usize,
    spacing_before: f64,
    stored_layout: bool,
    hwpx_container: bool,
    hwp5_origin_hwpx: bool,
    flow_from_body_top: f64,
    dpi: f64,
) -> f64 {
    use crate::renderer::pagination::PageItem;
    if spacing_before <= 0.0 {
        return 0.0;
    }
    // 표를 품은 글줄의 글자처럼 취급한 도형은 표 조각 뒤에 실리지만 흐름 끝을 바꾸지 않는다.
    // 그 문단의 마지막 표 조각이 직전 흐름 항목이다.
    let previous_item = match previous_items {
        [.., table @ (PageItem::Table {
            para_index: owner, ..
        }
        | PageItem::PartialTable {
            para_index: owner, ..
        }), PageItem::Shape {
            para_index,
            control_index,
        }] if owner == para_index
            && paragraphs
                .get(*para_index)
                .and_then(|host| host.controls.get(*control_index))
                .is_some_and(|control| {
                    matches!(control, Control::Shape(shape) if shape.common().treat_as_char)
                        || matches!(control, Control::Picture(picture)
                            if picture.common.treat_as_char)
                }) =>
        {
            Some(table)
        }
        items => items.last(),
    };
    if let Some(PageItem::Shape {
        para_index: owner,
        control_index,
    }) = previous_item
    {
        return if stored_layout
            && owner.checked_add(1) == Some(para_index)
            && paragraphs
                .get(*owner)
                .zip(paragraphs.get(para_index))
                .is_some_and(|(host, next)| {
                    stored_line_starts_at_float_bottom(
                        host,
                        *control_index,
                        next,
                        flow_from_body_top,
                        dpi,
                    )
                })
        {
            spacing_before
        } else {
            0.0
        };
    }
    let (owner, control_index) = match previous_item {
        Some(PageItem::Table {
            para_index,
            control_index,
        }) => (*para_index, *control_index),
        Some(PageItem::PartialTable {
            para_index,
            control_index,
            end_row,
            is_continuation,
            ..
        }) => {
            let complete = paragraphs
                .get(*para_index)
                .and_then(|host| host.controls.get(*control_index))
                .is_some_and(|control| matches!(control, Control::Table(t) if *end_row >= t.row_count as usize));
            if !complete {
                return 0.0;
            }
            // 저장 줄이 없는 HWPX 표 호스트와 후속 문단은 여백을 공유한다는
            // 원본 증거가 없다. HWP5 유래 HWPX라도 호스트 저장 줄이 없는 경우에는
            // 이 규칙을 적용한다. 호스트 저장 줄이 보존된 HWP5 유래 사양서의
            // 줄 없는 제목은 원본 HWP의 앞 간격 흡수 계약을 유지한다.
            let missing_line_needs_spacing = hwpx_container
                && (!hwp5_origin_hwpx
                    || paragraphs
                        .get(*para_index)
                        .is_none_or(|host| host.line_segs.is_empty()));
            if *is_continuation
                && paragraphs
                    .get(para_index.saturating_add(1))
                    .and_then(|next| next.line_segs.first())
                    .map_or(missing_line_needs_spacing, |line| {
                        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            != 0
                    })
            {
                return 0.0;
            }
            (*para_index, *control_index)
        }
        _ => return 0.0,
    };
    if owner.checked_add(1) != Some(para_index) {
        return 0.0;
    }
    let Some(host) = paragraphs.get(owner) else {
        return 0.0;
    };
    // 다음 문단의 저장 첫 줄이 현재 흐름 끝(표 상자 바닥)과 1HU 안에서 같으면, 한/글은 그 줄을
    // 상자 바닥에 놓았고 앞 간격을 다시 두지 않았다. 글이 있는 호스트의 끝 조각 뒤도 같다
    // (문서 이슈 #683 74쪽: 이어진 표의 끝 = 다음 줄 8292).
    if stored_layout
        && matches!(host.controls.get(control_index), Some(Control::Table(table))
            if is_para_topbottom_float(&table.common))
        && paragraphs
            .get(para_index)
            .is_some_and(|next| stored_first_line_is_at(next, flow_from_body_top, dpi))
    {
        return spacing_before;
    }
    if host
        .text
        .chars()
        .any(|c| !c.is_whitespace() && c > '\u{001F}' && c != '\u{FFFC}')
    {
        return 0.0;
    }
    let Some(Control::Table(table)) = host.controls.get(control_index) else {
        return 0.0;
    };
    if !is_para_topbottom_float(&table.common) || signed_hwpunit(table.common.vertical_offset) != 0
    {
        return 0.0;
    }
    // 빈 호스트와 그 뒤 빈 줄을 한 문단에서 나누면 새 글줄의 자연 원점은 이미
    // 앞 간격을 포함한다. 이 원점이 직전 표의 배제 구역 안에 있어 표 아래로
    // 밀린 경우에는 앞 간격까지 다시 밀지 않는다. 조각과 쪽 경계는 제외한다.
    // HWP5에서 내보낸 HWPX도 같은 저장 줄과 문단 간격을 보존한다.
    if (!hwpx_container || hwp5_origin_hwpx)
        && matches!(previous_item, Some(PageItem::Table { .. }))
        && host.text.is_empty()
        && paragraphs.get(para_index).is_some_and(|next| {
            let ([anchor], [line]) = (host.line_segs.as_slice(), next.line_segs.as_slice()) else {
                return false;
            };
            let before = crate::renderer::px_to_hwpunit(spacing_before, dpi);
            let extent = i64::from(table.outer_margin_top)
                + i64::from(table.common.height)
                + i64::from(table.outer_margin_bottom);
            let end = i64::from(anchor.vertical_pos)
                + i64::from(anchor.line_height)
                + i64::from(anchor.line_spacing);
            let flow = i64::from(crate::renderer::px_to_hwpunit(flow_from_body_top, dpi));
            next.text.is_empty()
                && next.controls.is_empty()
                && next.column_type == crate::model::paragraph::ColumnBreakType::None
                && anchor.line_height > 0
                && line.line_height > 0
                && i64::from(line.vertical_pos) == end + i64::from(before)
                && i64::from(line.vertical_pos) < flow
                && flow == i64::from(anchor.vertical_pos) - i64::from(before) + extent
                && host.para_shape_id == next.para_shape_id
        })
    {
        return spacing_before;
    }
    let outer_bottom = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi).max(0.0);
    // HWP는 끝 조각 확정 시 host 문단의 뒤 간격을 첫 쪽에 남겨 둔다.
    // HWPX에서만 원래 끝 조각으로 입증한 공유 관계를 옮긴다.
    if stored_layout
        && hwpx_container
        && shifted_suffix_shares_successor_origin(
            previous_item,
            host,
            table,
            paragraphs.get(para_index),
            flow_from_body_top + spacing_before,
            dpi,
        )
    {
        return spacing_before;
    }
    // 저장 HWPX의 종료 조각 뒤에 같은 문단 모양이 이어질 때, 앞 쪽
    // 좌표에 남은 저장 줄은 이 조각의 끝과 별도의 앞 간격을 증명하지 않는다.
    // 한컴 인쇄는 이 줄을 조각 끝에서 시작한다. 새로 편집한 문단이나 표
    // 끝을 가리키는 유효한 저장 좌표에는 기존 간격 판정을 적용한다.
    if stored_layout
        && hwpx_container
        && table.layout_page_break() == TablePageBreak::RowBreak
        && matches!(host.controls.as_slice(), [Control::Table(_)])
        && matches!(previous_item, Some(PageItem::PartialTable {
            is_continuation: true, end_cut, ..
        }) if end_cut.is_empty())
        && paragraphs.get(para_index).is_some_and(|next| {
            next.para_shape_id == host.para_shape_id
                && next.controls.is_empty()
                && next.column_type == crate::model::paragraph::ColumnBreakType::None
                && !next.text.trim().is_empty()
                && !next.stored_text_partition_is_dirty()
                && !next.cell_format_vpos_dirty
                && next.line_segs.first().is_some_and(|line| {
                    line.vertical_pos > 0
                        && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                        && hwpunit_to_px(line.vertical_pos, dpi) + spacing_before
                            < flow_from_body_top
                })
        })
    {
        return spacing_before;
    }
    if spacing_before > outer_bottom {
        return 0.0;
    }
    let absorbed = spacing_before;
    // 다음 문단의 저장 첫 줄이 이 쪽 커서 기준으로 앞 간격 소비량(0..=앞 간격)을 증언하면 그
    // 값을 쓴다. 증언 범위 밖의 vpos(구역·쪽 경계 되감기 등)면 위 규칙을 그대로 쓴다.
    let stored_consumption = stored_layout
        .then(|| paragraphs.get(para_index))
        .flatten()
        .filter(|para| !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty)
        .and_then(|para| para.line_segs.first())
        .filter(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
        .map(|line| hwpunit_to_px(line.vertical_pos, dpi))
        .filter(|saved_top| *saved_top > 0.0)
        .map(|saved_top| flow_from_body_top + spacing_before - saved_top)
        .filter(|consumed| (-1.0..=spacing_before + 1.0).contains(consumed));
    match stored_consumption {
        Some(consumed) if (consumed - absorbed).abs() <= 1.0 => absorbed,
        Some(consumed) if consumed.abs() <= 1.0 => 0.0,
        Some(consumed) if (consumed - spacing_before).abs() <= 1.0 => spacing_before,
        Some(consumed) => consumed.clamp(0.0, spacing_before),
        None => absorbed,
    }
}

/// A genuine source ladder and its independently stored successor close the
/// paragraph's trailing space. This is an endpoint,
/// not a height to add to a cursor that may already include leading spacing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StoredParagraphSuccessorFlow {
    flow_origin_hu: i32,
    content_bottom_hu: i32,
    flow_end_hu: i32,
}

/// 로컬 전진의 끝은 측정 커서에 속한다. 확정된 출력 축이 있을 때만
/// 같은 값을 paint의 절대 끝점으로 발행할 수 있다.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StoredParagraphFlowProjection {
    pub content_bottom: f64,
    pub advance_end: f64,
    pub paint_end: Option<f64>,
}

impl StoredParagraphSuccessorFlow {
    /// Page bases use the column anchor; lazy bases use the body origin.
    /// Without a column base, preserve the certified local interval at the
    /// accepted cursor. This does not establish an absolute source axis or
    /// move the cursor back to a guessed page origin.
    pub(crate) fn project(
        self,
        current_y: f64,
        base_hu: Option<i32>,
        anchor_y: f64,
        dpi: f64,
    ) -> Option<StoredParagraphFlowProjection> {
        let (flow_origin, content_bottom, flow_end) = if let Some(base) = base_hu {
            (
                anchor_y + hwpunit_to_px(self.flow_origin_hu.checked_sub(base)?, dpi),
                anchor_y + hwpunit_to_px(self.content_bottom_hu.checked_sub(base)?, dpi),
                anchor_y + hwpunit_to_px(self.flow_end_hu.checked_sub(base)?, dpi),
            )
        } else {
            (
                current_y,
                current_y
                    + hwpunit_to_px(
                        self.content_bottom_hu.checked_sub(self.flow_origin_hu)?,
                        dpi,
                    ),
                current_y + hwpunit_to_px(self.flow_end_hu.checked_sub(self.flow_origin_hu)?, dpi),
            )
        };
        // 앞 개체의 실제 점유가 저장 시작을 넘겼으면 같은 저장 축이 아니다.
        // 내용 하단만 검사하면 짧은 제목을 이미 지난 저장 끝으로 되감게 된다.
        (current_y.is_finite()
            && current_y <= flow_origin + hwpunit_to_px(1, dpi)
            && flow_origin <= content_bottom
            && content_bottom <= flow_end)
            .then_some(StoredParagraphFlowProjection {
                content_bottom,
                advance_end: flow_end,
                paint_end: base_hu.map(|_| flow_end),
            })
    }
}

/// 끝 조각 뒤 빈 글줄의 원본 시작이 표 아래 바깥여백을 독립적으로 증언한다.
/// 이미 여백을 소비했거나 저장 축이 현재 쪽과 다르면 등식이 닫히지 않는다.
pub(crate) fn stored_terminal_empty_line_gap(
    next: &Paragraph,
    table: &Table,
    styles: &super::style_resolver::ResolvedStyleSet,
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    flow_end: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    let [line] = next.line_segs.as_slice() else {
        return None;
    };
    if profile.session_edited()
        || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
        || !is_para_topbottom_float(&table.common)
        || table.outer_margin_bottom <= 0
        || !next.text.trim().is_empty()
        || !next.controls.is_empty()
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
        || !flow_end.is_finite()
        || flow_end < 0.0
    {
        return None;
    }
    let source_top = match &next.source_line_seg_vertical_pos {
        Some(source) if source.len() == 1 => source[0],
        Some(_) => return None,
        None => line.vertical_pos,
    };
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    if source_top < 0 || !before.is_finite() || before < 0.0 {
        return None;
    }
    let before_hu = super::px_to_hwpunit(before, dpi);
    let cursor_hu = super::px_to_hwpunit(flow_end, dpi);
    let margin_hu = i32::from(table.outer_margin_bottom);
    let delta =
        i64::from(source_top) - i64::from(before_hu) - i64::from(cursor_hu) - i64::from(margin_hu);
    (delta.abs() <= 1).then(|| hwpunit_to_px(margin_hu, dpi))
}

/// The first whole table and any host line share one stored column origin.
/// Source coordinates remain separate from the accepted relative placement.
///
/// 쪽 첫 저장 줄이 문단 앞 간격만큼 내려 있고 다음 문단까지 간격 사다리가 닫히면 저장 원점은
/// 0이다. 쪽을 문단으로 열든 표로 열든 같은 규칙이므로, 표 항목이 단을 여는 조판·배치·저장 TAC
/// 프레임이 모두 이 조회를 쓴다(156731281 3쪽: 붙임 표 host 줄 1500 = 앞 간격, 다음 줄 5400 =
/// 1500 + 1500 + 900 + 앞 간격 1500, 한/글 Print 의 본문도 원점 0 기준).
pub(crate) fn stored_table_column_origin(
    para: &Paragraph,
    next: Option<&Paragraph>,
    has_host_line: bool,
    placement: Option<&ParagraphFloatPlacement>,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let source = para.line_segs.first()?.vertical_pos;
    if super::stored_page_origin::stored_first_margin_is_page_relative(para, next, styles, dpi) {
        return Some(0);
    }
    // 쪽 맨 위 표의 상자 바로 아래에 저장된 기준 줄은 본문 위끝에서 잰 자리다(문서 #744 84쪽).
    if next.is_some_and(|next| {
        stored_empty_host_frame::page_top_table_host_line_advance_hu(para, next).is_some()
    }) {
        return Some(0);
    }
    if has_host_line && super::composer::stored_tac_host_frame(para).is_none() {
        placement
            .and_then(|placement| placement.stored_host_origin)
            .map(|origin| source.saturating_sub(super::px_to_hwpunit(origin, dpi)))
    } else {
        // 저장 host 줄이 원점 + 문단 앞 간격에 있으면 그 줄은 표 위가 아니라 앞 간격 뒤의 자리다
        // ([#8735] 2차 중간보고서 73쪽 pi887: 줄 1000 = 앞 간격 1000, 다음 줄 40580 =
        // 0 + 141 + 40298 + 141).
        let spacing_before_hu = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map(|style| super::px_to_hwpunit(style.spacing_before.max(0.0), dpi));
        if spacing_before_hu
            .is_some_and(|before| stored_carried_float_drops_offset(para, next, before))
        {
            return Some(0);
        }
        Some(
            stored_textless_float_box_origin(para, next, source, spacing_before_hu)
                .unwrap_or(source),
        )
    }
}

/// 앞 쪽에서 넘어온 글자 없는 host 의 자리차지 표는 세로 오프셋을 버리고 단 윗변에서 시작한다.
/// 저장 host 줄이 되감겨도 다음 문단 줄이 `바깥 위 여백 + 표 높이 + 바깥 아래 여백` 과 정확히
/// 같으면 오프셋은 이 쪽에 쓰이지 않은 것이다(문서 #1150 3쪽: 오프셋 301HU, host 줄 2000 =
/// 앞 간격, 다음 줄 18306 = 141 + 18024 + 141, 한/글 Print 의 표도 단 윗변 + 141HU).
pub(crate) fn stored_carried_float_drops_offset(
    para: &Paragraph,
    next: Option<&Paragraph>,
    spacing_before_hu: i32,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let ([Control::Table(table)], [line], Some(next)) =
        (para.controls.as_slice(), para.line_segs.as_slice(), next)
    else {
        return false;
    };
    let Some(following) = next.line_segs.first() else {
        return false;
    };
    para.text.is_empty()
        && is_para_topbottom_float(&table.common)
        && matches!(table.common.vert_align, VertAlign::Top)
        && signed_hwpunit(table.common.vertical_offset) > 0
        && table.common.height < 0x8000_0000
        && table.caption.is_none()
        && spacing_before_hu >= 0
        && line.vertical_pos == spacing_before_hu
        && (line.tag | following.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && ![para, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        && i64::from(following.vertical_pos)
            == i64::from(table.outer_margin_top)
                + i64::from(table.common.height)
                + i64::from(table.outer_margin_bottom)
}

/// 한 문단의 첫 표 위에 인라인 표 줄이 들어가지 않는 경우, 그 줄이
/// 시작할 수 있는 문단 기준 최소 거리(HU). 단의 절대 저장 좌표에 의존하지 않는다.
/// 앞 그림의 줄을 다시 계산하면 뒤의 모든 저장 좌표가 함께 이동할 수 있다.
pub(crate) fn offset_float_before_inline_line_hu(
    para: &Paragraph,
    next: Option<&Paragraph>,
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;

    let [Control::Table(float), Control::Table(inline)] = para.controls.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let next = next?;
    let following = next.line_segs.first()?;
    let offset = signed_hwpunit(float.common.vertical_offset);
    // 공백은 인라인 표와 같은 줄의 전진일 뿐 별도 줄을 만들지 않는다. 아래의 저장 줄 등식이
    // 한 줄을 확인하므로 공백만 든 host 도 글 없는 host 와 같다.
    if para_has_non_whitespace_text(para)
        || !host_has_one_float_and_inline_tables(para, float)
        || !inline.common.treat_as_char
        || !matches!(float.common.vert_align, VertAlign::Top)
        || float.caption.is_some()
        || inline.caption.is_some()
        || offset <= 0
        || line.line_height <= 0
        || super::layout::host_line_fits_above_offset_float(para, 1, dpi)
        || (line.tag | following.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || [para, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
    {
        return None;
    }
    let outer_height = |t: &Table| {
        i64::from(t.common.height)
            + i64::from(t.outer_margin_top)
            + i64::from(t.outer_margin_bottom)
    };
    // 인라인 표가 한 줄을 온전히 차지하고 다음 문단까지 정확히 한 줄
    // 전진한 경우에만 앞 표의 상자와 인라인 줄을 별도 점유로 인정한다.
    if i64::from(line.line_height) != outer_height(inline)
        || i64::from(following.vertical_pos) - i64::from(line.vertical_pos)
            != i64::from(line.line_height) + i64::from(line.line_spacing)
    {
        return None;
    }
    i32::try_from(i64::from(offset) + outer_height(float)).ok()
}

/// 단을 여는 host 에서 첫 저장 줄이 자리차지 표 상자 바로 아래에 있고 그 host 에 글자처럼 취급한
/// 표가 있으면, 첫 줄의 단 원점 기준 위끝(HU)을 돌려준다. 줄은 표 상자의 바깥 아래 여백까지 지난
/// 뒤에 시작하므로 표가 전진시킨 높이가 아니라 이 저장 위치가 줄 위끝이다. 표가 뒤 줄에 있으면
/// 그 줄은 첫 줄 위끝에서 저장 줄 전진만큼 아래다(#10233).
pub(crate) fn stored_inline_host_line_top_below_float(
    para: &Paragraph,
    next: Option<&Paragraph>,
) -> Option<i32> {
    para.controls
        .iter()
        .any(|control| matches!(control, Control::Table(t) if t.common.treat_as_char))
        .then_some(())?;
    let source = para.line_segs.first()?.vertical_pos;
    let origin = stored_textless_float_box_origin(para, next, source, None)?;
    Some(source - origin)
}

/// [#8149] 단 첫머리의 글 없는 host 문단 기준 자리차지 표: 저장 host 줄은 문단 앞 간격 뒤에
/// 있지만 표 상자는 문단 위끝(단 원점)에서 바깥 위 여백만큼 내려 시작한다. 저장 사다리가 다음
/// 줄을 `원점 + 오프셋 + 위 여백 + 높이 + 아래 캡션 + 아래 여백` 에 두면 그 원점이 단의 저장
/// 원점이다. 첫 줄 vpos 를 원점으로 쓰면 그 쪽의 저장 앵커가 모두 앞 간격만큼 위로 읽혀 저장
/// 첫 조각 프레임을 버린다(한글문서파일형식 42쪽: 표 270 줄 500, 다음 줄 18828 =
/// 0 + 566 + 14476 + 1802 + 1984 → 원점 0, 표 273 첫 조각 234.3px).
fn stored_textless_float_box_origin(
    para: &Paragraph,
    next: Option<&Paragraph>,
    source: i32,
    spacing_before_hu: Option<i32>,
) -> Option<i32> {
    // 글자처럼 취급한 표는 host 줄 안의 내용이다. 줄 높이에 이미 들어 있어 표 상자 등식에 끼지 않는다.
    let mut floats = para.controls.iter().filter_map(|control| match control {
        Control::Table(table) if !table.common.treat_as_char => Some(table),
        _ => None,
    });
    let (Some(table), None) = (floats.next(), floats.next()) else {
        return None;
    };
    let line_owns_inline_table = para
        .controls
        .iter()
        .any(|control| matches!(control, Control::Table(t) if t.common.treat_as_char));
    if !textless_float_host_ignoring_inline_tables(para, table)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        // 쪽을 넘긴 양수 오프셋 표는 오프셋을 버린다(#4068) — 저장 등식이 이 쪽의 상자가 아니다.
        || table.common.vertical_offset != 0
        || table.common.height >= 0x8000_0000
    {
        return None;
    }
    let next = next?;
    let next_line = next.line_segs.first().filter(|line| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    })?;
    if next.stored_text_partition_is_dirty() || next.cell_format_vpos_dirty {
        return None;
    }
    let frame = i64::from(table.common.vertical_offset)
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + stored_empty_host_frame::stored_bottom_caption_hu(table)?
        + i64::from(table.outer_margin_bottom);
    let origin = i64::from(next_line.vertical_pos) - frame;
    // 저장 host 줄이 앞 간격 뒤, 표 위 바깥 여백 띠 안에서 시작하는 형상. 다음 줄만으로 원점을
    // 정하므로 표 아래에 놓인 host 줄은 이 갈래의 증거가 아니다(issue7198 첫 쪽).
    if !line_owns_inline_table
        && (0..i64::from(source)).contains(&origin)
        && (i64::from(source) < origin + i64::from(table.outer_margin_top)
            || spacing_before_hu
                .is_some_and(|before| i64::from(source) - origin == i64::from(before)))
    {
        return i32::try_from(origin).ok();
    }
    // host 줄이 표 상자 바로 아래(`원점 + 상자`)에 있고 다음 줄이 그 한 줄 전진 뒤에 있으면
    // 그 원점도 같은 등식의 해다(36388005: 0 + 140 + 16653 + 852 = host 17645, 다음 줄
    // 17645 + 1200 + 240 = 19085). 위 갈래가 쓰는 "다음 줄 − 상자" 는 host 줄 전진을 빼지 않아
    // 이 형상에서 1440 으로 어긋나므로 host 줄에서 상자를 뺀다.
    //
    // [#10233] host 줄이 여럿이어도 같다 — 표 상자 아래 첫 줄부터 저장 줄이 한 줄 전진씩
    // 이어지고 다음 문단이 마지막 줄 전진 뒤에 있으면 첫 줄 위끝이 상자 바닥이다
    // (36306566: 0 + 140 + 16653 + 852 = 첫 줄 17645, 표 줄 17645 + 1200 + 720 = 19565,
    // 다음 문단 19565 + 17028 + 780 = 37373). 한 줄 전진만 맞추면 뒤 줄의 글자처럼 취급한
    // 표가 아래 여백만큼 위로 온다.
    let host_lines = para.line_segs.as_slice();
    let last = host_lines.last()?;
    if host_lines
        .iter()
        .any(|line| line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let advance = |line: &crate::model::paragraph::LineSeg| {
        i64::from(line.line_height) + i64::from(line.line_spacing)
    };
    let continuous = host_lines.windows(2).all(|pair| {
        i64::from(pair[1].vertical_pos) == i64::from(pair[0].vertical_pos) + advance(&pair[0])
    });
    let below_origin = i64::from(source) - frame;
    (below_origin >= 0
        && continuous
        && i64::from(next_line.vertical_pos) == i64::from(last.vertical_pos) + advance(last))
    .then(|| i32::try_from(below_origin).ok())
    .flatten()
}

/// A saved restart at the current paragraph's own before-margin is a page
/// origin when both the prior accepted flow end and the new ladder agree.
/// Unlike a near-top threshold, the margin can have any valid source size.
pub(crate) fn stored_margin_page_restart(
    previous: &Paragraph,
    current: &Paragraph,
    next: Option<&Paragraph>,
    styles: &super::style_resolver::ResolvedStyleSet,
    frame_origin_hu: i32,
    actual_previous_end: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let Some(last) = previous.line_segs.last() else {
        return false;
    };
    let Some(first) = current.line_segs.first() else {
        return false;
    };
    // Rebasing a paragraph that already moved to a new physical page does
    // not establish another page break at the following saved restart. This
    // certificate requires both ladders in the original page-relative frame.
    if frame_origin_hu != 0
        || previous.stored_text_partition_is_dirty()
        || previous.cell_format_vpos_dirty
        || current.stored_text_partition_is_dirty()
        || current.cell_format_vpos_dirty
        || !previous.controls.is_empty()
        || !current.controls.is_empty()
        || current.text.trim().is_empty()
        || last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || last.line_height <= 0
        || last.line_spacing < 0
        || first.vertical_pos <= 0
        || first.vertical_pos >= last.vertical_pos
        || !super::layout::stored_first_margin_is_page_relative(current, next, styles, dpi)
    {
        return false;
    }
    let after = styles
        .para_styles
        .get(previous.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_after);
    let source_end =
        i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing)
            - i64::from(frame_origin_hu);
    source_end >= 0
        && source_end <= i64::from(i32::MAX)
        && actual_previous_end.is_finite()
        && after.is_finite()
        && after >= 0.0
        && (hwpunit_to_px(source_end as i32, dpi) + after - actual_previous_end).abs()
            <= hwpunit_to_px(1, dpi)
}

pub(crate) fn stored_paragraph_successor_flow(
    para: &Paragraph,
    next: &Paragraph,
    styles: &super::style_resolver::ResolvedStyleSet,
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    dpi: f64,
) -> Option<StoredParagraphSuccessorFlow> {
    use crate::model::paragraph::LineSeg;

    let text_before_flow_table = para.controls.is_empty()
        && !para.text.trim().is_empty()
        && next.text.trim().is_empty()
        && next.controls.iter().any(|control| {
            // TAC의 저장 줄이 실제 표 바깥 상자 전체를 소유할 때만 같은
            // 후속 원점이다. 캡션 등 다른 점유가 섞인 줄을 표 원점으로 대체하지 않는다.
            matches!(control, Control::Table(table)
                if is_para_topbottom_float(&table.common)
                    || (table.common.treat_as_char
                        && super::layout::LayoutEngine::tac_stored_band_is_outer_box(next, table)))
        });
    // A single TAC shape owns its saved line box. A plain successor can prove
    // that the trailing band is real even when paint collapses the empty text
    // run and subsequently reserves the shape's box separately.
    let inline_shape_before_text = matches!(para.controls.as_slice(), [Control::Shape(_)])
        && stored_column_spacing::closed_inline_object_line(para)
        && next.controls.is_empty()
        && !next.text.trim().is_empty()
        && next.column_type == crate::model::paragraph::ColumnBreakType::None;

    if profile.session_edited()
        || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
        || !(text_before_flow_table || inline_shape_before_text)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || para.line_segs.iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.vertical_pos < 0
                || line.line_height <= 0
                || line.line_spacing < 0
        })
        || para.line_segs.windows(2).any(|pair| {
            pair[0]
                .vertical_pos
                .checked_add(pair[0].line_height)
                .is_none_or(|bottom| bottom > pair[1].vertical_pos)
        })
    {
        return None;
    }
    let last = para.line_segs.last()?;
    let after = next.line_segs.first()?;
    if after.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    let own_style = styles.para_styles.get(para.para_shape_id as usize)?;
    let spacing_before = own_style.spacing_before;
    let spacing_after = own_style.spacing_after;
    let next_before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let hu_per_px = 1.0 / hwpunit_to_px(1, dpi);
    let flow_origin_hu =
        source_line_position(para, 0)?.checked_sub((spacing_before * hu_per_px).round() as i32)?;
    let content_bottom_hu = source_line_position(para, para.line_segs.len().checked_sub(1)?)?
        .checked_add(last.line_height)?;
    let flow_end_hu = content_bottom_hu
        .checked_add(last.line_spacing)?
        .checked_add((spacing_after * hu_per_px).round() as i32)?;
    (spacing_before.is_finite()
        && spacing_before >= 0.0
        && spacing_after.is_finite()
        && spacing_after >= 0.0
        && next_before.is_finite()
        && next_before >= 0.0
        && flow_end_hu.checked_add((next_before * hu_per_px).round() as i32)
            == Some(source_line_position(next, 0)?))
    .then_some(())?;
    // [#8790] 위 등식은 원본 저장 축 안의 상대 관계다. 투영(`project`)의 기준점은 현재
    // 줄 축(`line_segs`)에서 잡히므로, 원본 축 값을 그대로 넘기면 문서를 열 때 다시 계산한
    // 축 이동량만큼 어긋난다(36302427: 합성 줄 첫 문단 뒤 모든 문단이 3840HU 당겨져, 표
    // 문단 앞 글줄마다 흐름이 51.2px 더 전진). 이 문단의 줄이 같은 양만큼 옮겨졌을 때만
    // 그 양으로 현재 축에 맞춘다.
    let mut shifts = para.line_segs.iter().enumerate().map(|(index, line)| {
        source_line_position(para, index).and_then(|source| line.vertical_pos.checked_sub(source))
    });
    let shift = shifts.next()??;
    if shifts.any(|other| other != Some(shift)) {
        return None;
    }
    Some(StoredParagraphSuccessorFlow {
        flow_origin_hu: flow_origin_hu.checked_add(shift)?,
        content_bottom_hu: content_bottom_hu.checked_add(shift)?,
        flow_end_hu: flow_end_hu.checked_add(shift)?,
    })
}

/// 두 프레임 셀의 선언 총높이와 후속 글줄이 독립적으로 첫 상자의 끝을 정한다.
/// 여러 쪽에 걸친 셀의 저장 사다리는 이 계약에 해당하지 않는다.
pub(crate) fn stored_two_frame_successor_origin_hu(
    table: &Table,
    successor: &Paragraph,
) -> Option<i32> {
    let [cell] = table.cells.as_slice() else {
        return None;
    };
    let [line] = successor.line_segs.as_slice() else {
        return None;
    };
    if cell.dirty_flag
        || table.row_count != 1
        || table.col_count != 1
        || table.common.height == 0
        || cell.height > i32::MAX as u32
        || successor.stored_text_partition_is_dirty()
        || successor.cell_format_vpos_dirty
        || !successor.controls.is_empty()
        || !successor.text.trim().is_empty()
        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
    {
        return None;
    }
    let mut previous = None;
    let mut resets = 0;
    let mut flat_index = 0;
    for para in &cell.paragraphs {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return None;
        }
        for (index, seg) in para.line_segs.iter().enumerate() {
            if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || seg.vertical_pos < 0
                || seg.line_height <= 0
            {
                return None;
            }
            // The first line on each side of a page may both have origin zero.
            // Only a same-paragraph restart followed by the next complete
            // stored line advance distinguishes this from local paragraph axes.
            let zero_restart = index == 1
                && para.line_segs[0].vertical_pos == 0
                && seg.vertical_pos == 0
                && para.line_segs.get(2).is_some_and(|next| {
                    next.vertical_pos == seg.line_height.saturating_add(seg.line_spacing.max(0))
                });
            if previous.is_some_and(|pos| seg.vertical_pos < pos)
                || zero_restart
                || previous.is_some_and(|pos| flat_index == 1 && pos == 0 && seg.vertical_pos == 0)
            {
                if seg.vertical_pos != 0 {
                    return None;
                }
                resets += 1;
            }
            previous = Some(seg.vertical_pos);
            flat_index += 1;
        }
    }
    let extent = i64::from(table.common.height) + i64::from(line.vertical_pos)
        - i64::from(table.outer_margin_top)
        - i64::from(table.outer_margin_bottom);
    (resets == 1 && extent == i64::from(cell.height)).then_some(line.vertical_pos)
}

/// 실제 재조판에서 확정한 호스트 줄. 문자 위치는 `Paragraph.text`의 scalar 축,
/// 세로 위치는 spacing-before를 제외한 첫 텍스트 줄 상대 px다.
#[derive(Debug, Clone, Copy)]
pub struct ParagraphHostLine {
    pub char_start: usize,
    pub top: f64,
    pub height: f64,
}

/// 양수 앞 간격을 가진 빈 후속 줄의 기존 저장 프레임 계약.
/// 다음 문단/실제 앞 커서를 받지 않는 호출은 0앞간격으로 흐름을 되감지 않는다.
pub fn stored_picture_successor_placement(
    para: &Paragraph,
    successor: &Paragraph,
    spacing_before: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    stored_picture_successor_with_following_placement(
        para,
        successor,
        None,
        spacing_before,
        0.0,
        successor_spacing_before,
        frame_vpos,
        f64::NAN,
        None,
        dpi,
    )
}

/// 그림 호스트의 저장 프레임 끝과 후속 줄이 같은 흐름을 소유하는지 확인한다.
/// 양수 앞 간격이 없거나 글자를 가진 후속 줄은 다음 저장 줄까지의 전진(그 줄의 앞 간격
/// 포함)과 실제 앞 커서도 일치해야 한다. 그림과 줄이 기하적으로 닿는다는 사실만으로
/// 흐름을 되감지 않는다 — 글자 있는 후속 줄은 세 독립 기록(그림 하단 = 후속 저장 줄,
/// 후속 줄 끝 + 다음 앞 간격 = 다음 저장 줄, 스냅된 실제 커서 = 그림 앵커)이 모두 맞을 때만
/// 이 프레임을 따른다.
/// 호스트의 0폭 줄은 그림이 소유하며, 후속 빈 줄은 자신의 음수 간격도 보존한다.
/// 독립 글줄을 가진 호스트는 실제 조판한 끝까지 그림 앞에 들어가야 한다.
/// 편집/합성·명시 경계는 호출자와 이 함수의 저장 계약에서 제외한다.
/// 아래 캡션이 전체 개체 프레임을 닫은 경우도 같은 후속 앞 간격 계약을 쓴다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_picture_successor_with_following_placement(
    para: &Paragraph,
    successor: &Paragraph,
    following: Option<(&Paragraph, f64)>,
    spacing_before: f64,
    spacing_after: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    actual_host_flow_end: Option<f64>,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;

    if let Some(placement) = stored_captioned_picture_successor_placement(
        para,
        successor,
        spacing_before,
        successor_spacing_before,
        frame_vpos,
        actual_host_flow_y,
        dpi,
    ) {
        return Some(placement);
    }
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    let common = &picture.common;
    let independent_host_line = host.segment_width > 0;
    if (host.segment_width == 0 && para.text.chars().any(|c| c > '\u{001f}' && c != '\u{fffc}'))
        || host.segment_width < 0
        || para.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || !successor.controls.is_empty()
        || successor.column_type != crate::model::paragraph::ColumnBreakType::None
        || host.tag & 0x8000_0000 != 0
        || next.tag & 0x8000_0000 != 0
        || host.line_height <= 0
        || next.line_height <= 0
        || common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.margin.top != 0
        || picture.caption.is_some()
        || !dpi.is_finite()
        || dpi <= 0.0
        || !spacing_before.is_finite()
        || !spacing_after.is_finite()
        || spacing_after < 0.0
        || !successor_spacing_before.is_finite()
        || successor_spacing_before < 0.0
    {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let anchor_y = host_y - spacing_before;
    let top = anchor_y + hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    let bottom =
        top + hwpunit_to_px(height, dpi) + hwpunit_to_px(i32::from(common.margin.bottom), dpi);
    if independent_host_line
        && (!actual_host_flow_y.is_finite()
            || (actual_host_flow_y - anchor_y).abs() > dpi / 7200.0
            // 끝 줄 아래 줄간격은 줄 상자가 아니다. 세로 오프셋 그림은 그 띠에서
            // 시작할 수 있다(한국역량체계 연구 36쪽 pi=109: 줄 700+1100 ≤ 그림 2017 < +660).
            || !actual_host_flow_end.is_some_and(|end| {
                end.is_finite()
                    && end - hwpunit_to_px(host.line_spacing.max(0), dpi) <= top + dpi / 7200.0
            }))
    {
        return None;
    }
    let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let successor_has_text = !successor.text.is_empty();
    if successor_spacing_before == 0.0 || successor_has_text || independent_host_line {
        let (following, following_spacing_before) = following?;
        let after = following.line_segs.first()?;
        let last = successor.line_segs.last()?;
        let advance = last.line_height.checked_add(last.line_spacing)?;
        let advance_px = hwpunit_to_px(advance, dpi) + following_spacing_before;
        let after_px = hwpunit_to_px(after.vertical_pos.checked_sub(last.vertical_pos)?, dpi);
        let valid_successor_rows = successor.line_segs.windows(2).all(|rows| {
            let (left, right) = (&rows[0], &rows[1]);
            left.line_height > 0
                && right.line_height > 0
                && right.text_start > left.text_start
                && right.tag
                    & (LineSeg::TAG_IMPLEMENTATION_PROPERTY
                        | LineSeg::TAG_FIRST_LINE_OF_PAGE
                        | LineSeg::TAG_FIRST_LINE_OF_COLUMN)
                    == 0
                && left
                    .vertical_pos
                    .checked_add(left.line_height)
                    .and_then(|y| y.checked_add(left.line_spacing))
                    == Some(right.vertical_pos)
        });
        // 가시 후속 줄도 자신의 앞 간격을 가질 수 있다. 그림 끝·뒤 줄의
        // 실제 전진·스냅 호스트가 같은 저장 프레임을 증명하면 이미 포함된
        // 앞 간격을 논리 원점에서 빼고 실제 글줄이 한 번만 소비하게 한다.
        if !valid_successor_rows
            || following.column_type != crate::model::paragraph::ColumnBreakType::None
            || after.tag & 0x8000_0000 != 0
            || advance <= 0
            || !following_spacing_before.is_finite()
            || following_spacing_before < 0.0
            || (after_px - advance_px).abs() > dpi / 7200.0
            || !actual_host_flow_y.is_finite()
            || ((actual_host_flow_y - anchor_y).abs() > dpi / 7200.0
                && (independent_host_line
                    || actual_host_flow_y > anchor_y
                    || anchor_y - actual_host_flow_y
                        > hwpunit_to_px(host.line_spacing.max(0), dpi)
                    || !actual_host_flow_end.is_some_and(|end| {
                        end.is_finite()
                            && end - hwpunit_to_px(host.line_spacing.max(0), dpi)
                                <= top + dpi / 7200.0
                    })))
        {
            return None;
        }
    }
    // 정수 HWPUNIT의 반올림 1단위만 허용하며 픽셀 여유를 더하지 않는다.
    if anchor_y < 0.0 || height <= 0 || (bottom + spacing_after - next_y).abs() > dpi / 7200.0 {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::StoredPicture {
            next_flow_y: next_y - successor_spacing_before,
        },
        anchor_y,
        stored_host_origin: Some(host_y),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}

/// 같은 저장 호스트의 그림·아래 캡션 상자를 합집합으로 예약한다.
/// 다음 저장 원점 또는 명시 쪽 경계가 같은 프레임을 닫아야 한다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_picture_group_frame_placement(
    para: &Paragraph,
    successor: &Paragraph,
    spacing_before: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<Vec<ParagraphFloatPlacement>> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};

    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    if para.controls.len() < 2
        || para.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || [host, next].iter().any(|line| {
            line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        || !matches!(
            successor.column_type,
            ColumnBreakType::None | ColumnBreakType::Page
        )
        || ![
            dpi,
            spacing_before,
            successor_spacing_before,
            actual_host_flow_y,
        ]
        .iter()
        .all(|value| value.is_finite())
        || dpi <= 0.0
        || spacing_before < 0.0
        || successor_spacing_before < 0.0
    {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let anchor_y = host_y - spacing_before;
    let unit = dpi / 7200.0;
    if anchor_y < 0.0 || (actual_host_flow_y - anchor_y).abs() > unit {
        return None;
    }
    let mut bottom = host_y + hwpunit_to_px(host.line_height, dpi);
    let mut tops = Vec::with_capacity(para.controls.len());
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        let (height, caption_space) = stored_group_picture_height(picture, dpi)?;
        let top = anchor_y + hwpunit_to_px(signed_hwpunit(picture.common.vertical_offset), dpi);
        let text_bottom = host_y + hwpunit_to_px(host.line_height, dpi);
        if top < anchor_y || (para_has_non_whitespace_text(para) && top < text_bottom) {
            return None;
        }
        let picture_bottom = top + height + caption_space;
        bottom = bottom.max(picture_bottom);
        tops.push(top);
    }
    let successor_origin = if successor.column_type == ColumnBreakType::None {
        let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
        if (bottom - next_y).abs() > unit {
            return None;
        }
        Some(next_y)
    } else {
        None
    };
    Some(
        tops.into_iter()
            .map(|top| ParagraphFloatPlacement {
                flow: ParagraphFloatFlow::StoredPictureGroup {
                    next_flow_y: bottom
                        - successor_origin.map_or(0.0, |_| successor_spacing_before),
                },
                anchor_y,
                stored_host_origin: Some(host_y),
                stored_successor_line_origin: successor_origin,
                table_left: None,
                table_top: top,
                occupied_bottom: bottom,
            })
            .collect(),
    )
}

/// 원본 그림과 아래 캡션의 같은 물리 상자를 두 저장 프레임 경로가 사용한다.
fn stored_group_picture_height(picture: &Picture, dpi: f64) -> Option<(f64, f64)> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::CaptionDirection;
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.margin.top != 0
    {
        return None;
    }
    let caption_spacing = if let Some(caption) = &picture.caption {
        if caption.direction != CaptionDirection::Bottom
            || caption.spacing < 0
            || caption.paragraphs.is_empty()
            || caption.paragraphs.iter().any(|p| {
                p.stored_text_partition_is_dirty()
                    || p.cell_format_vpos_dirty
                    || p.line_segs.is_empty()
                    || !p
                        .controls
                        .iter()
                        .all(|c| matches!(c, Control::AutoNumber(_)))
                    || p.line_segs.iter().any(|line| {
                        line.line_height <= 0
                            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    })
            })
        {
            return None;
        }
        hwpunit_to_px(i32::from(caption.spacing), dpi)
    } else {
        0.0
    };
    let (width, height) = picture_flow_frame_size_hu(picture);
    let caption_height = super::composer::caption_height_px(&picture.caption, dpi);
    if width <= 0 || height <= 0 || !caption_height.is_finite() {
        return None;
    }
    Some((
        hwpunit_to_px(height, dpi) + hwpunit_to_px(i32::from(common.margin.bottom), dpi),
        caption_spacing + caption_height,
    ))
}

/// 앞 저장 줄 끝과 뒤 빈 호스트 사이를 가로로 나란한 그림 행이 정확히 소유한다.
/// 음수 오프셋을 가진 개별 앵커는 그 행의 공통 위끝으로 투영하며,
/// 호스트 줄과 다음 본문까지 닫히는 경우에만 이미 소비한 그림 높이를 다시 빼지 않는다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_picture_group_before_host_placement(
    previous: &Paragraph,
    para: &Paragraph,
    successor: &Paragraph,
    spacing_after: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<Vec<ParagraphFloatPlacement>> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let prev = previous.line_segs.last()?;
    let next = successor.line_segs.first()?;
    if para.controls.len() < 2
        || para_has_non_whitespace_text(para)
        || [previous, para, successor]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty())
        || para.column_type != ColumnBreakType::None
        || successor.column_type != ColumnBreakType::None
        || [prev, host, next].iter().any(|line| {
            line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        || ![
            dpi,
            spacing_after,
            successor_spacing_before,
            actual_host_flow_y,
        ]
        .iter()
        .all(|value| value.is_finite())
        || dpi <= 0.0
        || spacing_after < 0.0
        || successor_spacing_before < 0.0
    {
        return None;
    }
    let prev_end = prev
        .vertical_pos
        .checked_add(prev.line_height)?
        .checked_add(prev.line_spacing)?;
    let top = hwpunit_to_px(prev_end.checked_sub(frame_vpos)?, dpi);
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let next_flow_y = next_y - successor_spacing_before;
    let host_end = host_y
        + hwpunit_to_px(host.line_height.checked_add(host.line_spacing)?, dpi)
        + spacing_after;
    let unit = dpi / 7200.0;
    if top < 0.0 || (top - actual_host_flow_y).abs() > unit || (host_end - next_flow_y).abs() > unit
    {
        return None;
    }
    let (max_height, offsets) = stored_parallel_picture_row(para, dpi)?;
    if offsets.iter().any(|offset| *offset >= 0) || (top + max_height - host_y).abs() > unit {
        return None;
    }
    Some(
        offsets
            .into_iter()
            .map(|offset| ParagraphFloatPlacement {
                flow: ParagraphFloatFlow::StoredPictureGroup { next_flow_y },
                anchor_y: top - hwpunit_to_px(offset, dpi),
                stored_host_origin: Some(host_y),
                stored_successor_line_origin: Some(next_y),
                table_left: None,
                table_top: top,
                occupied_bottom: host_y,
            })
            .collect(),
    )
}

/// 같은 가로 기준의 겹치지 않는 그림 행에서 공통 높이와 원래 오프셋을 구한다.
fn stored_parallel_picture_row(para: &Paragraph, dpi: f64) -> Option<(f64, Vec<i32>)> {
    if para.controls.len() < 2 {
        return None;
    }
    let mut max_height = 0.0f64;
    let mut offsets = Vec::with_capacity(para.controls.len());
    let mut intervals = Vec::with_capacity(para.controls.len());
    let mut horizontal_reference = None;
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        let (height, caption_space) = stored_group_picture_height(picture, dpi)?;
        let offset = signed_hwpunit(common.vertical_offset);
        if common.horz_align != HorzAlign::Left {
            return None;
        }
        if horizontal_reference.is_some_and(|reference| reference != common.horz_rel_to) {
            return None;
        }
        horizontal_reference = Some(common.horz_rel_to);
        let (width, _) = picture_flow_frame_size_hu(picture);
        let left =
            i64::from(signed_hwpunit(common.horizontal_offset)) - i64::from(common.margin.left);
        let right = left
            + i64::from(width)
            + i64::from(common.margin.left)
            + i64::from(common.margin.right);
        intervals.push((left, right));
        offsets.push(offset);
        max_height = max_height.max(height + caption_space);
    }
    intervals.sort_unstable();
    if intervals.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return None;
    }
    Some((max_height, offsets))
}

/// 그림과 아래 캡션의 실측 끝이 뒤 저장 줄을 닫으면 그 줄의 앞 간격은
/// 이미 개체 프레임에 포함된다. 빈 호스트는 흐름 원점도 일치해야 한다.
#[allow(clippy::too_many_arguments)]
fn stored_captioned_picture_successor_placement(
    para: &Paragraph,
    successor: &Paragraph,
    spacing_before: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    use crate::model::shape::CaptionDirection;

    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    // 같은 저장 시각 줄의 좌우 조각도 하나의 그림 호스트 원점을 공유한다.
    let has_text = para_has_non_whitespace_text(para);
    let host = if has_text {
        para.line_segs.first()?
    } else {
        super::layout::stored_single_visual_line(para)?
    };
    let next = successor.line_segs.first()?;
    let caption = picture.caption.as_ref()?;
    let common = &picture.common;
    if para.stored_text_partition_is_dirty()
        || successor.stored_text_partition_is_dirty()
        || !successor.controls.is_empty()
        || successor.column_type != ColumnBreakType::None
        || para.cell_format_vpos_dirty
        || successor.cell_format_vpos_dirty
        || para.line_segs.iter().any(|line| {
            line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        || successor.line_segs.iter().any(|line| {
            line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        || common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || (!has_text && common.margin.top != 0)
        || !matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        )
        || caption.spacing < 0
        || caption.paragraphs.is_empty()
        || caption.paragraphs.iter().any(|p| {
            p.stored_text_partition_is_dirty()
                || p.cell_format_vpos_dirty
                || p.line_segs.is_empty()
                || !p
                    .controls
                    .iter()
                    .all(|c| matches!(c, Control::AutoNumber(_)))
                || p.line_segs.iter().any(|line| {
                    line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                })
        })
        || ![
            dpi,
            spacing_before,
            successor_spacing_before,
            actual_host_flow_y,
        ]
        .iter()
        .all(|value| value.is_finite())
        || dpi <= 0.0
        || spacing_before < 0.0
        || successor_spacing_before < 0.0
    {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let origin = host_y - spacing_before;
    // #8483: 글이 있으면 그림은 제어 문자를 소유한 줄에서 시작한다.
    // 마지막 줄을 밀어낸 그림과 쪽을 넘는 저장 줄은 이 프레임에 속하지 않는다.
    let anchor_y = if has_text {
        let owner = super::layout::control_line_seg_index(para, 0)?;
        let line = para.line_segs.get(owner)?;
        if para.line_segs.windows(2).any(|pair| {
            pair[1].vertical_pos < pair[0].vertical_pos || pair[1].text_start < pair[0].text_start
        }) {
            return None;
        }
        let end = para.line_segs.last()?;
        let anchor = line.vertical_pos.checked_sub(host.vertical_pos)?;
        if line
            .vertical_pos
            .checked_add(signed_hwpunit(common.vertical_offset))?
            < end.vertical_pos.checked_add(end.line_height)?
        {
            return None;
        }
        origin + hwpunit_to_px(anchor, dpi)
    } else {
        origin
    };
    let top = anchor_y + hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    let caption_height = super::composer::caption_height_px(&picture.caption, dpi);
    let bottom = top
        + hwpunit_to_px(height, dpi)
        + hwpunit_to_px(
            i32::from(common.margin.top)
                + i32::from(common.margin.bottom)
                + i32::from(caption.spacing),
            dpi,
        )
        + caption_height;
    let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let unit = dpi / 7200.0;
    // 글이 있는 호스트는 저장 줄과 그림 끝이 다음 줄까지의 공간을 증명한다.
    // 앞 흐름이 그 원점을 지나면 저장 좌표로 돌아가 앞 본문을 덮을 수 없다.
    // 빈 호스트의 첫 줄은 그림 아래로 밀린 위치일 수 있어 원점 일치도 필요하다.
    if origin < 0.0
        || height <= 0
        || caption_height <= 0.0
        || !caption_height.is_finite()
        || actual_host_flow_y > origin + unit
        || (!has_text && (actual_host_flow_y - origin).abs() > unit)
        || (bottom - next_y).abs() > unit
    {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::StoredPicture {
            next_flow_y: next_y - successor_spacing_before,
        },
        anchor_y,
        stored_host_origin: Some(host_y),
        stored_successor_line_origin: Some(next_y),
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}

/// 본문 끝 그림의 소유 줄과 뒤 문단의 저장 어울림 경계가 같은 프레임을 증명한다.
/// 첫 줄 기준 추정 대신 컨트롤의 UTF-16 소유 줄을 배치와 예약에 함께 전달한다.
pub(crate) fn stored_tail_square_picture_placement(
    para: &Paragraph,
    successor: &Paragraph,
    control_index: usize,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;
    let Control::Picture(picture) = para.controls.get(control_index)? else {
        return None;
    };
    let common = &picture.common;
    let valid = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.line_segs.is_empty()
            && para.line_segs.iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0
            })
            && para.line_segs.windows(2).all(|pair| {
                pair[1].vertical_pos >= pair[0].vertical_pos
                    && pair[1].text_start >= pair[0].text_start
            })
    };
    if !valid(para)
        || !valid(successor)
        || para.text.trim().is_empty()
        || common.treat_as_char
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.horz_rel_to != HorzRelTo::Column
        || common.vert_align != VertAlign::Top
        || common.horz_align != HorzAlign::Left
        || !common.flow_with_text
        || !actual_host_flow_y.is_finite()
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let owner = *stored_control_line_indices(para)?.get(control_index)?;
    if owner == 0 || owner + 1 != para.line_segs.len() {
        return None;
    }
    let first = para.line_segs.first()?;
    let line = para.line_segs.get(owner)?;
    let top = i64::from(line.vertical_pos) + i64::from(signed_hwpunit(common.vertical_offset));
    let left = signed_hwpunit(common.horizontal_offset);
    let (width, height) = picture_flow_frame_size_hu(picture);
    let right = left.checked_add(width)?;
    // 마지막 본문 줄은 그림 위에서 완결되고, 뒤 저장 줄의 양쪽 경계는
    // 같은 그림의 좌우를 정확히 가리켜야 한다. 줄 위치만으로는 인정하지 않는다.
    if width <= 0
        || height <= 0
        || line.vertical_pos <= first.vertical_pos
        || top < i64::from(line.vertical_pos) + i64::from(line.line_height)
        || !successor.line_segs.iter().any(|before| {
            let end = i64::from(before.vertical_pos) + i64::from(before.line_height);
            i64::from(before.vertical_pos) <= top
                && top < end
                && before.column_start + before.segment_width as i32 == left
                && successor.line_segs.iter().any(|after| {
                    after.vertical_pos == before.vertical_pos && after.column_start == right
                })
        })
    {
        return None;
    }
    let anchor_y = actual_host_flow_y + hwpunit_to_px(line.vertical_pos - first.vertical_pos, dpi);
    let top = anchor_y + hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::Exclusion,
        anchor_y,
        stored_host_origin: Some(actual_host_flow_y),
        stored_successor_line_origin: None,
        table_left: None,
        table_top: top,
        occupied_bottom: top + hwpunit_to_px(height, dpi),
    })
}

/// 그림 앞의 저장 줄 끝, 그림 프레임, 뒤쪽 호스트 줄과 후속 줄이 모두
/// 같은 저장 축에서 닫힐 때만 그림이 호스트 텍스트 앞의 공간을 소유한다.
/// 실제 앞 흐름도 그 경계에 있어야 하므로 편집되거나 누락된 공간을 되감지 않는다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_picture_before_host_placement(
    previous: &Paragraph,
    para: &Paragraph,
    successor: &Paragraph,
    previous_spacing_after: f64,
    spacing_after: f64,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    // 용지 기준의 장식선은 독립해 그려지며 문단 기준 그림의 흐름 상자를 소비하지 않는다.
    let mut picture = None;
    for control in &para.controls {
        match control {
            Control::Picture(value) if picture.is_none() => picture = Some(value),
            Control::Shape(shape)
                if matches!(shape.as_ref(), crate::model::shape::ShapeObject::Line(_))
                    && !shape.common().treat_as_char
                    && shape.common().vert_rel_to == VertRelTo::Paper
                    && matches!(
                        shape.common().text_wrap,
                        TextWrap::InFrontOfText | TextWrap::BehindText
                    ) => {}
            _ => return None,
        }
    }
    let picture = picture?;
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let prev = previous.line_segs.last()?;
    let next = successor.line_segs.first()?;
    let common = &picture.common;
    if para.column_type != crate::model::paragraph::ColumnBreakType::None
        || successor.column_type != crate::model::paragraph::ColumnBreakType::None
        || [prev, host, next]
            .iter()
            .any(|line| line.tag & 0x8000_0000 != 0 || line.line_height <= 0)
        || common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !dpi.is_finite()
        || dpi <= 0.0
        || !actual_host_flow_y.is_finite()
        || !previous_spacing_after.is_finite()
        || !spacing_after.is_finite()
        || !successor_spacing_before.is_finite()
    {
        return None;
    }
    let prev_end = prev
        .vertical_pos
        .checked_add(prev.line_height)?
        .checked_add(prev.line_spacing)?;
    let previous_end = hwpunit_to_px(prev_end.checked_sub(frame_vpos)?, dpi);
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    // 글자 표시 여부와 별개로 저장 호스트 줄은 그림·캡션 뒤의 공간을 소유한다.
    let object_height = super::composer::captioned_picture_height_px(picture, dpi)
        + hwpunit_to_px(
            i32::from(common.margin.top) + i32::from(common.margin.bottom),
            dpi,
        );
    let host_end = host_y
        + hwpunit_to_px(host.line_height.checked_add(host.line_spacing)?, dpi)
        + spacing_after;
    let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let next_flow_y = next_y - successor_spacing_before;
    let unit = dpi / 7200.0;
    let base_bottom = previous_end + offset + object_height;
    let leading = if (base_bottom - host_y).abs() <= unit {
        0.0
    } else if previous_spacing_after > 0.0
        && (base_bottom + previous_spacing_after - host_y).abs() <= unit
    {
        // 앞 문단 뒤 간격까지 지나야 저장 그림 상자가 뒤 호스트 줄을 닫는다.
        // 그 간격은 그림 원점에만 반영하고 뒤 저장 줄을 다시 밀지 않는다.
        previous_spacing_after
    } else {
        return None;
    };
    let anchor_y = previous_end + leading;
    let top = anchor_y + offset;
    let bottom = top + object_height;
    // 커서가 앞 문단의 보이는 줄과 뒤 간격까지만 소비했으면, 뒤 저장 줄이
    // 인증한 그림 상자 앞에서 남아 있는 저장 줄간격을 한 번만 소비한다.
    let previous_visible_end =
        previous_end - hwpunit_to_px(prev.line_spacing, dpi) + previous_spacing_after;
    let at_verified_cursor = (actual_host_flow_y - previous_end).abs() <= unit
        || (leading > 0.0
            && ((actual_host_flow_y - previous_visible_end).abs() <= unit
                || (actual_host_flow_y - anchor_y).abs() <= unit));
    if anchor_y < 0.0
        || top < anchor_y
        || height <= 0
        || !at_verified_cursor
        || (host_end - next_flow_y).abs() > unit
    {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::StoredPicture { next_flow_y },
        anchor_y,
        stored_host_origin: Some(host_y),
        stored_successor_line_origin: Some(next_y),
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}

/// 빈 개체 호스트 줄이 그림 프레임을 소유하고 후속 줄이 그 하단에서 시작하는
/// 완전한 저장 흐름. 앞 줄 끝과 현재 커서까지 일치해야 글줄 점유를 중복하지 않는다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_picture_empty_host_placement(
    previous: &Paragraph,
    para: &Paragraph,
    successor: &Paragraph,
    successor_spacing_before: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let prev = previous.line_segs.last()?;
    let next = successor.line_segs.first()?;
    let common = &picture.common;
    if para.text.chars().any(|c| c > '\u{001f}' && c != '\u{fffc}')
        || para.column_type != crate::model::paragraph::ColumnBreakType::None
        || successor.column_type != crate::model::paragraph::ColumnBreakType::None
        || [prev, host, next]
            .iter()
            .any(|line| line.tag & 0x8000_0000 != 0 || line.line_height <= 0)
        || common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || picture.caption.is_some()
        || !dpi.is_finite()
        || dpi <= 0.0
        || !actual_host_flow_y.is_finite()
        || !successor_spacing_before.is_finite()
    {
        return None;
    }
    let prev_end = prev
        .vertical_pos
        .checked_add(prev.line_height)?
        .checked_add(prev.line_spacing)?;
    if prev_end != host.vertical_pos {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let top = host_y + hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    let bottom = top
        + hwpunit_to_px(height, dpi)
        + hwpunit_to_px(
            i32::from(common.margin.top) + i32::from(common.margin.bottom),
            dpi,
        );
    let next_y = hwpunit_to_px(next.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let unit = dpi / 7200.0;
    if host_y < 0.0
        || top < host_y
        || height <= 0
        || (actual_host_flow_y - host_y).abs() > unit
        || (bottom - next_y).abs() > unit
    {
        return None;
    }
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::StoredPicture {
            next_flow_y: next_y - successor_spacing_before,
        },
        anchor_y: host_y,
        stored_host_origin: Some(host_y),
        stored_successor_line_origin: Some(next_y),
        table_left: None,
        table_top: top,
        occupied_bottom: bottom,
    })
}

/// HWP3 stores a Square-picture host in the leaving page, followed by an
/// explicit page break. Its physical frame overflows that page and is owned
/// by the next page, while the saved successor lines already reserve its band.
pub(crate) fn hwp3_square_picture_before_page_break_placement(
    para: &Paragraph,
    following: &[Paragraph],
    frame_vpos: i32,
    actual_host_flow_y: f64,
    available_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::ColumnBreakType;
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let next = following.first()?;
    let common = &picture.common;
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.text.chars().any(|c| c > '\u{001f}' && c != '\u{fffc}')
        || host.tag & 0x8000_0000 != 0
        || host.line_height <= 0
        || common.treat_as_char
        || !common.flow_with_text
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || picture.caption.is_some()
        || next.column_type != ColumnBreakType::Page
        || next.stored_text_partition_is_dirty()
        || !next.controls.is_empty()
        || !next.text.trim().is_empty()
        || !matches!(next.line_segs.as_slice(), [line]
            if line.vertical_pos == 0 && line.line_height > 0
                && line.tag & 0x8000_0000 == 0)
        || !dpi.is_finite()
        || dpi <= 0.0
        || !available_height.is_finite()
        || !actual_host_flow_y.is_finite()
    {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    let frame_height = height
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let bottom = hwpunit_to_px(frame_height, dpi);
    if host_y < 0.0
        || offset < 0.0
        || frame_height <= 0
        || bottom > available_height
        || (actual_host_flow_y - host_y).abs() > dpi / 7200.0
        || host_y + offset + bottom <= available_height
    {
        return None;
    }
    // The saved blank-line ladder on the next page must already reserve the
    // complete picture band before its first visible text. Otherwise adding
    // zero flow here would merely move the overlap to the next page.
    let mut previous_vpos = 0;
    let mut reserved = false;
    for (index, successor) in following.iter().enumerate() {
        if !successor.controls.is_empty()
            || successor.stored_text_partition_is_dirty()
            || successor.cell_format_vpos_dirty
            || (index > 0 && successor.column_type == ColumnBreakType::Page)
        {
            return None;
        }
        let first = successor.line_segs.first()?;
        if first.vertical_pos < previous_vpos
            || successor
                .line_segs
                .iter()
                .any(|line| line.tag & 0x8000_0000 != 0)
        {
            return None;
        }
        if successor
            .text
            .chars()
            .any(|c| c > '\u{001f}' && c != '\u{fffc}')
        {
            reserved = first.vertical_pos >= frame_height;
            break;
        }
        previous_vpos = successor.line_segs.last()?.vertical_pos;
    }
    if !reserved {
        return None;
    }
    Some(ParagraphFloatPlacement {
        // The following saved empty lines and caption already consume the
        // picture band. Do not add the picture height to them a second time.
        flow: ParagraphFloatFlow::StoredPicture { next_flow_y: 0.0 },
        anchor_y: -offset,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: 0.0,
        occupied_bottom: bottom,
    })
}

/// 앞 쪽의 호스트는 남고 그림만 다음 쪽 상단을 소유하는 저장 경계.
/// 현재 프레임의 물리 초과와 다음 본문 원점의 전체 그림 높이가 함께 이를 입증한다.
pub(crate) fn stored_picture_next_page_placement(
    para: &Paragraph,
    following: &[Paragraph],
    frame: StoredColumnFrame,
    preceding_reset: Option<usize>,
    actual_host_flow_y: f64,
    host_spacing_before: f64,
    available_height: f64,
    dpi: f64,
) -> Option<(ParagraphFloatPlacement, usize)> {
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let common = &picture.common;
    // 공백만 있는 호스트 줄도 앞 쪽에 남고 그림만 넘어간다(문서 #848 8쪽: 호스트 글 " ",
    // 다음 쪽 첫 줄 27795 = 그림 25945 + 캡션 1850).
    if para_has_non_whitespace_text(para)
        || host.tag & 0x8000_0000 != 0
        || host.line_height <= 0
        || common.treat_as_char
        || common.allow_overlap
        || !common.flow_with_text
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !dpi.is_finite()
        || dpi <= 0.0
        || !available_height.is_finite()
        || !actual_host_flow_y.is_finite()
        || !frame.column_anchor_y.is_finite()
    {
        return None;
    }
    // 저장 vpos의 기준을 그림 아래로 옮겼을 때도 물리 단 원점은 남는다.
    // 수용과 배치가 사용하는 같은 좌표축으로 호스트의 초과를 판정한다.
    let host_y = frame.column_anchor_y
        + hwpunit_to_px(host.vertical_pos.checked_sub(frame.source_origin_hu)?, dpi);
    let offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    // [#8732] 아래 캡션은 그림과 함께 다음 쪽으로 간다. 다음 쪽 본문의 저장 재시작은
    // 그림 틀 + 캡션 간격 + 캡션 문단의 저장 줄 끝에서 시작한다(1480000-201500223
    // 51쪽: 20765 + 850 + 1100 = 22715). 다른 방향 캡션은 이 등식의 근거가 없다.
    // 위 캡션도 같은 틀에 든다 — 다음 쪽 재시작 = 캡션 간격 + 캡션 줄 끝 + 그림(07612 34쪽
    // 문단 115: 35쪽 첫 줄 27330 = 그림 25380 + 위 캡션 1950).
    let caption_extent = match picture.caption.as_ref() {
        None => 0,
        Some(caption)
            if matches!(
                caption.direction,
                crate::model::shape::CaptionDirection::Bottom
                    | crate::model::shape::CaptionDirection::Top
            ) =>
        {
            let last = caption.paragraphs.last()?.line_segs.last()?;
            i32::from(caption.spacing)
                .checked_add(last.vertical_pos)?
                .checked_add(last.line_height)?
        }
        Some(_) => return None,
    };
    let frame_height = height
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?
        .checked_add(caption_extent)?;
    let bottom = hwpunit_to_px(frame_height, dpi);
    if host_y < 0.0
        || offset < 0.0
        || frame_height <= 0
        || bottom > available_height
        // 흐름 시작은 문단 위끝이고 저장 줄은 앞 간격 뒤에 있다(문서 #744 113쪽: 앞 간격 1500HU).
        || [0.0, host_spacing_before]
            .iter()
            .all(|before| (actual_host_flow_y + before - host_y).abs() > dpi / 7200.0)
        || host_y + offset + bottom <= available_height
    {
        return None;
    }
    let mut previous_end = host.vertical_pos;
    for (reset_index, next) in following.iter().enumerate() {
        let first = next.line_segs.first()?;
        if next
            .line_segs
            .iter()
            .any(|line| line.tag & 0x8000_0000 != 0 || line.line_height <= 0)
        {
            return None;
        }
        if first.vertical_pos < previous_end {
            // 앞 그림의 재시작 줄은 그 그림의 쪽을 연다. 현재 그림은 그 다음
            // 자기 높이의 재시작 줄을 소유하므로, 인증된 앞 경계만 건너뛴다.
            if preceding_reset == Some(reset_index)
                && next.controls.is_empty()
                && next.text.trim().is_empty()
                && next.column_type == crate::model::paragraph::ColumnBreakType::None
            {
                previous_end = next.line_segs.last()?.vertical_pos;
                continue;
            }
            // 다음 쪽 첫 저장 줄이 그림(·캡션) 아래끝과 정확히 같다는 것이 이월의 근거다.
            // 그 줄이 빈 문단이어도 저장 사다리의 같은 등식이 쪽 소유를 증명한다.
            // [#8795] 그 문단의 자기 개체는 다음 쪽에서 자기 줄을 기준으로 놓이며 줄의
            // 저장 원점을 바꾸지 않는다(1351000-201500141 pi972: 31878 = 그림 높이).
            // 강제 쪽·단 나눔은 자기 이유로 되감기므로 이 등식의 근거가 아니다.
            if first.vertical_pos != frame_height
                || next.column_type != crate::model::paragraph::ColumnBreakType::None
            {
                return None;
            }
            return Some((
                ParagraphFloatPlacement {
                    flow: ParagraphFloatFlow::StoredPicture {
                        next_flow_y: bottom,
                    },
                    anchor_y: -offset,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: 0.0,
                    occupied_bottom: bottom,
                },
                reset_index,
            ));
        }
        // 뒤 그림의 호스트도 현재 쪽에 남을 수 있다. 그 그림의 물리 상자까지
        // 현재 쪽을 넘는 경우에만 호스트를 지나 현재 그림의 재시작 줄을 찾는다.
        // 본문·표·같은 쪽에 드는 다른 개체를 빈 공간으로 취급하지 않는다.
        if !next.controls.is_empty() {
            let [Control::Picture(later)] = next.controls.as_slice() else {
                return None;
            };
            let c = &later.common;
            let (_, later_height) = picture_flow_frame_size_hu(later);
            let later_top = frame.column_anchor_y
                + hwpunit_to_px(first.vertical_pos.checked_sub(frame.source_origin_hu)?, dpi)
                + hwpunit_to_px(signed_hwpunit(c.vertical_offset).max(0), dpi);
            let later_bottom = later_top
                + hwpunit_to_px(
                    later_height
                        .checked_add(i32::from(c.margin.top))?
                        .checked_add(i32::from(c.margin.bottom))?,
                    dpi,
                );
            if next
                .text
                .chars()
                .any(|ch| ch > '\u{001f}' && ch != '\u{fffc}')
                || next.column_type != crate::model::paragraph::ColumnBreakType::None
                || c.treat_as_char
                || c.allow_overlap
                || !c.flow_with_text
                || c.text_wrap != TextWrap::TopAndBottom
                || c.vert_rel_to != VertRelTo::Para
                || c.vert_align != VertAlign::Top
                || later.caption.is_some()
                || later_height <= 0
                || later_bottom <= available_height
            {
                return None;
            }
        }
        previous_end = next.line_segs.last()?.vertical_pos;
    }
    None
}

/// 쪽 영역 안으로 제한한 본문 문단 기준 개체가 본문 아래 끝을 넘으면 다음 쪽 본문 맨 위에 놓는다.
///
/// 웹한글기안기 인쇄 실측(#8660): 문단 기준(`vert=Para`, 위 정렬)·`쪽 영역 안으로 제한`
/// (`flow_with_text`)인 그림·사각형의 아래 끝이 본문 아래 끝을 1px 이라도 넘으면, 배치 속성
/// (글앞·글뒤·어울림·자리차지)과 겹침 허용에 상관없이 개체만 다음 쪽 본문 위 끝에 그린다.
/// 기준 문단과 뒤 글줄은 원래 쪽에 남고, 다음 쪽이 없으면 쪽을 새로 만든다. 다음 쪽에서
/// 자리차지 개체는 뒤 글을 개체 아래로 밀고, 글앞 개체는 밀지 않는다.
/// 제한을 끈 개체(`flow_with_text = false`)는 같은 쪽에서 삐져나가므로 대상이 아니다.
/// 표 칸 안 개체(#2032)는 본문 조판 경로를 지나지 않으므로 영향이 없다.
pub(crate) fn overflow_para_object_next_page_placement(
    control: &Control,
    host_flow_y: f64,
    has_following_table: bool,
    available_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    let (common, frame_height_hu) = match control {
        // 아래 캡션은 그림과 한 상자로 넘어간다. 한/글 2020 Print: 호상옷 보고서(문서 #710) 112쪽
        // 어울림 그림은 48714 + 4086 + 10345 = 63145 로 본문(65767) 안에 들지만 캡션 간격 850 과
        // 캡션 줄 1000, 아래 여백 1417 까지 더하면 넘쳐 113쪽 본문 맨 위에 놓인다.
        Control::Picture(picture)
            if picture.caption.as_ref().is_none_or(|caption| {
                caption.direction == crate::model::shape::CaptionDirection::Bottom
            }) =>
        {
            let caption = super::layout::picture_vertical_caption_hu(picture, dpi);
            (
                &picture.common,
                picture_flow_frame_size_hu(picture)
                    .1
                    .checked_add(i32::try_from(caption).ok()?)?,
            )
        }
        Control::Shape(shape)
            if crate::renderer::composer::shape_caption_for_layout(shape).is_none() =>
        {
            let common = shape.common();
            (common, signed_hwpunit(common.height))
        }
        _ => return None,
    };
    if common.treat_as_char
        || !common.flow_with_text
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !dpi.is_finite()
        || dpi <= 0.0
        || !available_height.is_finite()
        || !host_flow_y.is_finite()
    {
        return None;
    }
    let offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let frame_height = frame_height_hu
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let height = hwpunit_to_px(frame_height, dpi);
    // 위로 당긴 개체는 실측하지 않았다.
    if offset < 0.0 || frame_height <= 0 {
        return None;
    }
    if host_flow_y + offset + height <= available_height + 0.5 {
        return None;
    }
    // [#9528] 본문보다 높은 개체도 같다. 한/글 2020·2024 는 다음 쪽 본문 맨 위에 그리고 아래 끝은
    // 본문 밖으로 넘긴다(156398201 pi=24 258mm 포스터, 본문 252mm). 이미 본문 맨 위에서
    // 시작하는 개체는 다음 쪽으로 옮겨도 같은 자리라 옮기지 않는다.
    // #8114. 첫 빈 문단의 그림이 가용 높이보다 크고 다음 문단이 표이면
    // 그 표는 첫 쪽에 남고 그림만 다음 쪽으로 이동한다. 단독 그림은 #9528을 따른다.
    if host_flow_y + offset <= 0.5
        && !(has_following_table
            && matches!(control, Control::Picture(_))
            && common.text_wrap == TextWrap::TopAndBottom
            && height > available_height + 0.5)
    {
        return None;
    }
    let next_flow_y = if common.text_wrap == TextWrap::TopAndBottom {
        height
    } else {
        0.0
    };
    Some(ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::StoredPicture { next_flow_y },
        anchor_y: -offset,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: 0.0,
        occupied_bottom: next_flow_y,
    })
}

/// 앞 쪽의 빈 호스트와 본문 줄은 남고 완전한 병렬 그림 행만 다음 쪽을 소유한다.
/// 실제 앞 커서·물리 초과·연속 저장 줄의 재시작이 모두 같은 행 높이를 증명한다.
pub(crate) fn stored_picture_group_next_page_placements(
    para: &Paragraph,
    following: &[Paragraph],
    frame_vpos: i32,
    actual_host_flow_y: f64,
    available_height: f64,
    dpi: f64,
) -> Option<Vec<ParagraphFloatPlacement>> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    if para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || host.line_height <= 0
        || host.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || ![dpi, actual_host_flow_y, available_height]
            .iter()
            .all(|v| v.is_finite())
        || dpi <= 0.0
    {
        return None;
    }
    let (height, offsets) = stored_parallel_picture_row(para, dpi)?;
    // 현재 쪽에 붙인 첫 그림의 원점과 같은 행을 다음 쪽 상단에서 재개한다.
    // 가로 형제의 음수 오프셋은 별도 높이 차감이나 다른 쪽 소유의 근거가 아니다.
    if offsets.iter().copied().max() != Some(0) {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let unit = dpi / 7200.0;
    if host_y < 0.0
        || height > available_height
        || host_y + height <= available_height
        || (actual_host_flow_y - host_y).abs() > unit
    {
        return None;
    }
    let mut previous = host;
    for next in following {
        if !next.controls.is_empty()
            || next.stored_text_partition_is_dirty()
            || next.column_type != ColumnBreakType::None
            || next.line_segs.is_empty()
            || next.line_segs.iter().any(|line| {
                line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            })
        {
            return None;
        }
        let first = &next.line_segs[0];
        if first.vertical_pos < previous.vertical_pos {
            if (hwpunit_to_px(first.vertical_pos, dpi) - height).abs() > unit {
                return None;
            }
            return Some(
                offsets
                    .into_iter()
                    .map(|offset| ParagraphFloatPlacement {
                        flow: ParagraphFloatFlow::StoredPictureGroup {
                            next_flow_y: height,
                        },
                        anchor_y: -hwpunit_to_px(offset, dpi),
                        stored_host_origin: None,
                        stored_successor_line_origin: Some(height),
                        table_left: None,
                        table_top: 0.0,
                        occupied_bottom: height,
                    })
                    .collect(),
            );
        }
        for line in &next.line_segs {
            let end = previous
                .vertical_pos
                .checked_add(previous.line_height)?
                .checked_add(previous.line_spacing)?;
            if line.vertical_pos != end {
                return None;
            }
            previous = line;
        }
    }
    None
}

/// 앞쪽에서 프레임이 넘친 배경 그림은 다음 원점의 겹침 허용 레이블과 같은
/// 쪽을 소유한다. 배경은 보이지만 글줄을 전진시키지 않으므로 예약 높이는 0이다.
pub(crate) fn stored_background_picture_next_page_placement(
    para: &Paragraph,
    following: &[Paragraph],
    frame_vpos: i32,
    actual_host_flow_y: f64,
    available_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    use crate::model::paragraph::LineSeg;
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let common = &picture.common;
    if para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || host.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || host.line_height <= 0
        || common.treat_as_char
        || !common.allow_overlap
        || !common.flow_with_text
        || common.text_wrap != TextWrap::BehindText
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || picture.caption.is_some()
        || !dpi.is_finite()
        || dpi <= 0.0
        || !actual_host_flow_y.is_finite()
        || !available_height.is_finite()
    {
        return None;
    }
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    let offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi);
    let (_, height) = picture_flow_frame_size_hu(picture);
    let picture_height = hwpunit_to_px(height, dpi);
    if host_y < 0.0
        || offset < 0.0
        || height <= 0
        || offset + picture_height > available_height
        || (actual_host_flow_y - host_y).abs() > dpi / 7200.0
        || host_y + offset + picture_height <= available_height
    {
        return None;
    }
    let mut previous = host;
    for next in following {
        let [line] = next.line_segs.as_slice() else {
            return None;
        };
        if next.stored_text_partition_is_dirty()
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
            || para_has_non_whitespace_text(next)
        {
            return None;
        }
        if line.vertical_pos < previous.vertical_pos {
            if line.vertical_pos != 0
                || next.controls.is_empty()
                || !next.controls.iter().all(|control| {
                    matches!(control, Control::Table(table)
                    if !table.common.treat_as_char && table.common.allow_overlap
                        && table.common.vert_rel_to == VertRelTo::Para
                        && table.common.horz_rel_to == HorzRelTo::Column
                        && signed_hwpunit(table.common.vertical_offset) >= 0
                        && i64::from(signed_hwpunit(table.common.vertical_offset))
                            + i64::from(table.common.height) <= i64::from(height))
                })
            {
                return None;
            }
            return Some(ParagraphFloatPlacement {
                flow: ParagraphFloatFlow::StoredPicture { next_flow_y: 0.0 },
                // 이월된 프레임은 새 쪽 원점에서 시작한다. 출력에서 원본
                // 호스트 오프셋을 다시 더하므로 같은 계획에 역변환을 기록한다.
                anchor_y: -offset,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top: 0.0,
                occupied_bottom: picture_height,
            });
        }
        if i64::from(line.vertical_pos)
            != i64::from(previous.vertical_pos)
                + i64::from(previous.line_height)
                + i64::from(previous.line_spacing)
        {
            return None;
        }
        previous = line;
    }
    None
}

/// 표의 캡션 포함 바깥 상자와 뒤 본문의 저장 재시작 원점이 일치하면
/// 표만 다음 쪽을 소유한다. 재시작 전 본문/빈 줄은 원래 쪽에 보존한다.
/// 두 번째 값은 재시작이 문단 첫 줄일 때 `following` 안의 그 문단 위치다. 그 문단은 표와 같은
/// 다음 쪽에서 시작한다. 문단 안쪽 줄에서 재시작하면 그 문단이 스스로 나뉘므로 묶지 않는다.
pub(crate) fn stored_table_next_page_placement(
    para: &Paragraph,
    following: &[Paragraph],
    table: &Table,
    styles: &super::style_resolver::ResolvedStyleSet,
    measured_height: f64,
    frame_vpos: i32,
    actual_host_flow_y: f64,
    available_height: f64,
    dpi: f64,
) -> Option<(ParagraphFloatPlacement, Option<usize>)> {
    use crate::model::paragraph::LineSeg;
    let host = para.line_segs.first()?;
    let visible_host = para_has_non_whitespace_text(para);
    let valid_saved_line = |line: &LineSeg| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0
    };
    // 필드는 호스트 글줄에 속한 표시 정보이며 별도 흐름 상자가 아니다.
    // 표 외에 높이를 소비하는 개체가 있으면 이 계획으로 대체하지 않는다.
    let tables: Vec<&Table> = para
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .collect();
    // [#8770] 공백 host 에 나란히 앵커한 문단 기준 표 묶음은 함께 다음 쪽으로 간다.
    // 각 표가 자기 자리에서 쪽에 들어가지 않아야 하고, 뒤 본문의 저장 재시작이 묶음의
    // 바깥 상자 최댓값과 정확히 같아야 한다(4680000-202100038 1쪽 pi22: 어울림·자리차지
    // 4×2 표 둘, 2쪽 첫 줄 8466 = 141 + 8184 + 141). 넘어간 표는 세로 오프셋을 버리고
    // 바깥 위 여백 아래에 놓인다(한/글 Print 2쪽 두 표 위끝 모두 본문 위 + 1.9px).
    let group = tables.len() > 1;
    let group_member = |member: &Table| {
        member.layout_page_break() == TablePageBreak::None
            && !member.common.treat_as_char
            && member.common.vert_rel_to == VertRelTo::Para
            && matches!(
                member.common.text_wrap,
                TextWrap::TopAndBottom | TextWrap::Square
            )
            && member.common.flow_with_text
            && member.common.vert_align == VertAlign::Top
            && matches!(
                member.common.horz_rel_to,
                HorzRelTo::Column | HorzRelTo::Para
            )
            && member.caption.is_none()
            && member.common.height > 0
    };
    if tables.is_empty()
        || (group
            && (visible_host
                || !tables.iter().any(|member| std::ptr::eq(*member, table))
                || !tables.iter().all(|member| group_member(member))))
        || !para.controls.iter().all(|control| {
            matches!(
                control,
                Control::Table(_) | Control::Field(_) | Control::Hyperlink(_)
            )
        })
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !para.line_segs.iter().all(valid_saved_line)
        || !para.line_segs.windows(2).all(|lines| {
            i64::from(lines[1].vertical_pos)
                == i64::from(lines[0].vertical_pos)
                    + i64::from(lines[0].line_height)
                    + i64::from(lines[0].line_spacing)
        })
        || table.common.treat_as_char
        || (!group && !is_para_topbottom_float(&table.common))
        || !table.common.flow_with_text
        || table.common.vert_align != VertAlign::Top
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para
        )
        || !measured_height.is_finite()
        || !dpi.is_finite()
        || dpi <= 0.0
        || !available_height.is_finite()
        || !actual_host_flow_y.is_finite()
    {
        return None;
    }
    // 측정된 세로 캡션과 원본 글줄 상자를 같은 전체 표 프레임에 포함한다.
    // 캡션에 자체 흐름 개체가 있거나 저장 줄이 무효이면 추정하지 않는다.
    let caption_extent_hu = if let Some(caption) = &table.caption {
        use crate::model::shape::CaptionDirection;
        if !matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        ) || caption.spacing < 0
            || caption.paragraphs.is_empty()
            || caption.paragraphs.iter().any(|paragraph| {
                paragraph.stored_text_partition_is_dirty()
                    || paragraph.cell_format_vpos_dirty
                    || paragraph.line_segs.is_empty()
                    || !paragraph.line_segs.iter().all(valid_saved_line)
                    || !paragraph.controls.iter().all(|control| {
                        matches!(
                            control,
                            Control::AutoNumber(_) | Control::Field(_) | Control::Hyperlink(_)
                        )
                    })
            })
        {
            return None;
        }
        let height = super::composer::caption_height_px(&table.caption, dpi);
        if !height.is_finite() || height <= 0.0 {
            return None;
        }
        (height * 7200.0 / dpi).round() as i64 + i64::from(caption.spacing)
    } else {
        0
    };
    let measured_extent_hu = (measured_height * 7200.0 / dpi).round() as i64;
    if measured_extent_hu != i64::from(table.common.height) + caption_extent_hu {
        return None;
    }
    let top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let frame_height_hu = measured_extent_hu
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let bottom = frame_height_hu as f64 * dpi / 7200.0;
    let host_y = hwpunit_to_px(host.vertical_pos.checked_sub(frame_vpos)?, dpi);
    // 저장 host 줄 위끝은 문단 앞 간격 뒤의 좌표다. 실제 흐름의 문단 시작에도 같은
    // 앞 간격을 더해 같은 축에서 비교한다.
    let host_spacing_before = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_before;
    if !host_spacing_before.is_finite() || host_spacing_before < 0.0 {
        return None;
    }
    let actual_host_line_y = actual_host_flow_y + host_spacing_before;
    let offset = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
    // 묶음의 각 표는 선언 높이로 바깥 상자를 잰다(지금 표는 위에서 측정 높이와 대조했다).
    let member_frame_hu = |member: &Table| {
        i64::from(member.common.height)
            + i64::from(member.outer_margin_top)
            + i64::from(member.outer_margin_bottom)
    };
    let member_overflows = |member: &Table| {
        let frame = member_frame_hu(member) as f64 * dpi / 7200.0;
        frame <= available_height
            && host_y + hwpunit_to_px(signed_hwpunit(member.common.vertical_offset), dpi) + frame
                > available_height
    };
    let frame_height_hu = if group {
        tables.iter().map(|member| member_frame_hu(member)).max()?
    } else {
        frame_height_hu
    };
    let group_bottom = frame_height_hu as f64 * dpi / 7200.0;
    if host_y <= 0.0
        || (!group && offset < 0.0)
        || bottom > available_height
        || (group && !tables.iter().all(|member| member_overflows(member)))
        || (!visible_host && actual_host_line_y + dpi / 7200.0 < host_y)
        || (visible_host && actual_host_flow_y + offset + bottom <= available_height)
        || host_y.max(actual_host_flow_y) + offset + bottom <= available_height
    {
        return None;
    }
    let bottom = group_bottom;
    let mut previous = para.line_segs.last()?;
    let mut previous_para = para;
    for (next_index, next) in following.iter().enumerate() {
        if next.stored_text_partition_is_dirty() || next.line_segs.is_empty() {
            return None;
        }
        for (line_index, line) in next.line_segs.iter().enumerate() {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0 {
                return None;
            }
            // [#8997] 쪽 끝에 들어가지 못한 빈 문단 줄은 앞 줄과 같은 vpos 로 저장된다
            // (#6035 의 비전진 쌍 = 저장 시점 쪽 경계 흔적). 높이를 소비하지 않는 이 줄은
            // 사다리를 끊지 않고, 재시작 등식은 뒤 줄에서 그대로 검사한다
            // (1543000-202100035 s2 pi894·pi895 모두 55334, pi896 재시작 22586 = 283+22020+283).
            if line_index == 0
                && next.line_segs.len() == 1
                && line.vertical_pos == previous.vertical_pos
                && next.controls.is_empty()
                && !para_has_non_whitespace_text(next)
                && !std::ptr::eq(previous_para, para)
            {
                previous_para = next;
                continue;
            }
            if line.vertical_pos < previous.vertical_pos {
                // 문서 끝의 빈 줄도 표 아래에서 재시작하는 저장 프레임이다.
                // 뒤에 다른 개체나 본문이 있으면 그 본문의 직접 재시작만 수용한다.
                let terminal_blank_tail = following[next_index..].iter().all(|p| {
                    !para_has_non_whitespace_text(p)
                        && p.controls.is_empty()
                        && !p.stored_text_partition_is_dirty()
                        && !p.line_segs.is_empty()
                        && p.line_segs.iter().all(|s| {
                            s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && s.line_height > 0
                        })
                });
                let inline_object_restart = line_index == 0
                    && next.controls.iter().any(|control| match control {
                        Control::Table(inline) => inline.common.treat_as_char,
                        _ => false,
                    });
                // 빈 문단의 첫 줄 재시작도 바깥 상자 등식이 표만의 이월을 입증한다.
                // 그 문단은 아래 반환값으로 표와 같은 다음 쪽에 묶인다(#8732 의 빈 되감김).
                let blank_restart = line_index == 0
                    && next.controls.is_empty()
                    && !para_has_non_whitespace_text(next);
                if i64::from(line.vertical_pos) != frame_height_hu
                    || !(para_has_non_whitespace_text(next)
                        || terminal_blank_tail
                        || group
                        || inline_object_restart
                        || blank_restart)
                {
                    return None;
                }
                return Some((
                    ParagraphFloatPlacement {
                        flow: ParagraphFloatFlow::NextLine,
                        anchor_y: 0.0,
                        stored_host_origin: None,
                        // 재시작 줄 = 바깥 상자 아래끝이 저장 사다리로 입증됐다. host 의 뒤
                        // 간격은 앞 쪽 host 줄에 남고 새 쪽의 재시작 줄 앞에 다시 붙지 않는다.
                        stored_successor_line_origin: Some(bottom),
                        table_left: None,
                        table_top: top,
                        occupied_bottom: bottom,
                    },
                    (line_index == 0).then_some(next_index),
                ));
            }
            // 문단 경계의 저장 사다리는 줄간격 외에 앞뒤 문단 간격도 소비한다.
            // 조판과 같은 해석된 스타일을 사용하며 문단 안쪽 줄에는 더하지 않는다.
            let paragraph_gap_hu = if line_index == 0 {
                let after = styles
                    .para_styles
                    .get(previous_para.para_shape_id as usize)?
                    .spacing_after;
                let before = styles
                    .para_styles
                    .get(next.para_shape_id as usize)?
                    .spacing_before;
                i64::from(super::px_to_hwpunit(after + before, dpi))
            } else {
                0
            };
            if i64::from(line.vertical_pos)
                != i64::from(previous.vertical_pos)
                    + i64::from(previous.line_height)
                    + i64::from(previous.line_spacing)
                    + paragraph_gap_hu
            {
                return None;
            }
            previous = line;
        }
        previous_para = next;
    }
    None
}

/// A saved CellBreak table can store its first fragment height in common.height.
/// Accept that boundary only when BOTH fragments close in source units: a whole
/// row prefix equals the frame, and the remaining rows plus repeated header end
/// at the following paragraph's reset LINESEG. This is not a page-height clamp.
pub fn stored_cellbreak_fragment_row_end(
    table: &Table,
    host: &Paragraph,
    successor: &Paragraph,
) -> Option<usize> {
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let next = successor.line_segs.first()?;
    if table.layout_page_break() != TablePageBreak::CellBreak
        || table.common.treat_as_char
        || table.common.text_wrap != TextWrap::TopAndBottom
        || table.common.vert_rel_to != VertRelTo::Para
        || table.caption.is_some()
        || table.cell_spacing != 0
        || table.outer_margin_top != 0
        || table.outer_margin_bottom != 0
        || host.text.chars().any(|c| c > '\u{001f}' && c != '\u{fffc}')
        || line.segment_width != 0
        || line.tag & 0x8000_0000 != 0
        || next.tag & 0x8000_0000 != 0
        || next.vertical_pos <= 0
        || next.vertical_pos >= line.vertical_pos
        || !successor.controls.is_empty()
    {
        return None;
    }
    let heights = (0..table.row_count)
        .map(|row| {
            table
                .cells
                .iter()
                .filter(|cell| cell.row == row && cell.row_span == 1)
                .map(|cell| i64::from(cell.height))
                .max()
                .filter(|h| *h > 0 && *h <= i64::from(i32::MAX))
        })
        .collect::<Option<Vec<_>>>()?;
    let mut prefix = 0_i64;
    let end = heights.iter().position(|height| {
        prefix += height;
        prefix == i64::from(table.common.height)
    })? + 1;
    if end >= heights.len()
        || table.cells.iter().any(|cell| {
            usize::from(cell.row) < end && usize::from(cell.row) + usize::from(cell.row_span) > end
        })
    {
        return None;
    }
    let header_height: i64 = if table.repeat_header {
        table
            .leading_header_rows()
            .iter()
            .map(|&row| heights[row])
            .sum()
    } else {
        0
    };
    let tail: i64 = heights[end..].iter().sum::<i64>() + header_height;
    (tail == i64::from(next.vertical_pos)).then_some(end)
}

/// 앞 쪽에서 넘어온 그림 바로 아래에서 쪽을 연 문단의 첫 글줄이 저장된 위치. 그 줄은 문단 위 간격 없이 그림
/// 아래끝(`bottom`, 쪽 위 기준)에 놓이고 뒤 글도 이 값에서 잰다. 옮기지도 새로 만들지도 않은 문단은 글줄이 그
/// 자리에 저장돼 있을 때만 센다.
pub(crate) fn line_below_carried_picture(para: &Paragraph, bottom: f64, dpi: f64) -> Option<i32> {
    let line = para.line_segs.first()?;
    let computed = line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
    let inserted = computed && !para.layout_lines_from_load;
    let stored_there = !computed && (hwpunit_to_px(line.vertical_pos, dpi) - bottom).abs() <= 0.5;
    (para.stored_flow_shifted || inserted || stored_there).then_some(line.vertical_pos)
}

/// 앞 쪽에서 넘어와 자기 흐름 끝을 따로 정한 그림 항목. 이 항목은 앞뒤 본문의 순서를 끊지 않는다.
pub(crate) fn is_carried_picture_item(
    item: &crate::renderer::pagination::PageItem,
    placements: &std::collections::HashMap<(usize, usize), ParagraphFloatPlacement>,
) -> bool {
    matches!(item, crate::renderer::pagination::PageItem::Shape { para_index, control_index }
        if placements
            .get(&(*para_index, *control_index))
            .is_some_and(|placement| matches!(placement.flow, ParagraphFloatFlow::StoredPicture { .. })))
}

impl ParagraphFloatPlacement {
    pub(crate) fn with_cell_host_line_origin(mut self, origin: f64) -> Self {
        self.anchor_y += origin;
        self.table_top += origin;
        self.occupied_bottom += origin;
        self.stored_host_origin = self.stored_host_origin.map(|y| y + origin);
        self.stored_successor_line_origin = self.stored_successor_line_origin.map(|y| y + origin);
        self
    }

    /// [#10692] 쪽 맨 위를 다른 개체와 나눠 쓰는 자리. 개체를 `top` 만큼 내리고, 뒤 글은 이미 예약된
    /// 높이 `reserved` 보다 위에서 시작하지 않는다.
    pub(crate) fn on_shared_page_top(self, top: f64, reserved: f64) -> Self {
        let flow = match self.flow {
            ParagraphFloatFlow::StoredPicture { next_flow_y } => {
                ParagraphFloatFlow::StoredPicture {
                    next_flow_y: (next_flow_y + top).max(reserved),
                }
            }
            flow => flow,
        };
        Self {
            flow,
            ..self.with_cell_host_line_origin(top)
        }
    }

    /// An independently accepted float anchor also owns its horizontal
    /// column reference. Unauthenticated stored offsets keep the normal
    /// cell-flow alignment contract.
    pub(crate) fn with_cell_column_anchor(
        mut self,
        table: &Table,
        area: &LayoutRect,
        table_width: f64,
        dpi: f64,
    ) -> Self {
        if !table.common.treat_as_char
            && table.common.text_wrap == TextWrap::TopAndBottom
            && table.common.horz_rel_to == HorzRelTo::Column
        {
            let left = area.x + hwpunit_to_px(table.outer_margin_left as i32, dpi);
            let right = topbottom_float_outer_margin_right_hu(table)
                .map_or(0.0, |hu| hwpunit_to_px(hu, dpi));
            let width = area.width - hwpunit_to_px(table.outer_margin_left as i32, dpi) - right;
            let offset = hwpunit_to_px(signed_hwpunit(table.common.horizontal_offset), dpi);
            self.table_left = Some(match table.common.horz_align {
                HorzAlign::Left | HorzAlign::Inside => left + offset,
                HorzAlign::Center => left + (width - table_width) / 2.0 + offset,
                HorzAlign::Right | HorzAlign::Outside => left + width - table_width - offset,
            });
        }
        self
    }

    /// 빈 호스트의 형제 표는 앞 형제가 확정한 흐름 원점에서 바깥 상자를 점유한다.
    /// lane과 일반 block이 같은 앞·본체·뒤 상자를 예약하고 paint에 전달한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_empty_sibling_box(
        para: &Paragraph,
        table: &Table,
        flow_top: f64,
        host_origin: f64,
        table_height: f64,
        before: f64,
        after: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !empty_topbottom_sibling_host(para, table)
            || ![flow_top, host_origin, table_height, before, after, dpi]
                .iter()
                .all(|value| value.is_finite())
            || dpi <= 0.0
            || table_height <= 0.0
        {
            return None;
        }
        let table_top = flow_top + before;
        let coanchored = is_textless_coanchored_float_host(para);
        // 공동 앵커의 호스트 줄은 별도로 진행하므로 문단 뒤 간격과 줄 꼬리는
        // 개체 배제 띠의 일부가 아니다. 표는 본체와 아래 바깥여백만 점유한다.
        let occupied_after = if coanchored {
            hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi)
        } else {
            after
        };
        Some(Self {
            // 공동 앵커의 양수 오프셋 표는 표 사이 본문을 위한 배제 띠다.
            // 문단 종료의 합집합이 이 표의 하단까지 흐름을 밀지 않도록,
            // 수용과 배치가 같은 흐름 소유를 전달한다.
            flow: if coanchored && signed_hwpunit(table.common.vertical_offset) > 0 {
                ParagraphFloatFlow::Exclusion
            } else {
                ParagraphFloatFlow::NextLine
            },
            anchor_y: host_origin,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: table_top + table_height + occupied_after,
        })
    }

    /// 실제 앞 글줄 끝에 도착한 빈 저장 호스트의 바깥 상자를 확정한다.
    /// 호스트 앞 간격은 글줄 사다리의 간격이며, 괘선 위 바깥 여백과 다르다.
    /// 오프셋0도 바깥 상자의 원점이다. 앞 글줄·저장 사다리·실제 흐름 끝이
    /// 닫히면 위 여백을 한 번 소비하며, 음수 오프셋은 별도 배치 계약을 유지한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_stored_empty_host_after_line(
        previous: &Paragraph,
        host: &Paragraph,
        table: &Table,
        styles: &super::style_resolver::ResolvedStyleSet,
        page_base: i32,
        column_anchor: f64,
        flow_start: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !dpi.is_finite()
            || dpi <= 0.0
            || !flow_start.is_finite()
            || !table_height.is_finite()
            || table_height <= 0.0
            || para_has_non_whitespace_text(host)
            || host.controls.len() != 1
            || !matches!(host.controls.first(), Some(Control::Table(_)))
            || !is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || signed_hwpunit(table.common.vertical_offset) < 0
            || table.outer_margin_top == 0
            || table.caption.is_some()
            || previous.stored_text_partition_is_dirty()
            || host.stored_text_partition_is_dirty()
            || !previous
                .controls
                .iter()
                .all(super::composer::control_is_width_neutral_marker)
        {
            return None;
        }
        let last = previous.line_segs.last()?;
        let first = host.line_segs.first()?;
        if [last, first].iter().any(|line| {
            line.line_height <= 0
                || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        }) {
            return None;
        }
        let after = styles
            .para_styles
            .get(previous.para_shape_id as usize)?
            .spacing_after;
        let before = styles
            .para_styles
            .get(host.para_shape_id as usize)?
            .spacing_before;
        let line_end = last
            .vertical_pos
            .checked_add(last.line_height)?
            .checked_add(last.line_spacing)?;
        let gap = hwpunit_to_px(first.vertical_pos.checked_sub(line_end)?, dpi);
        let expected_flow =
            column_anchor + hwpunit_to_px(line_end.checked_sub(page_base)?, dpi) + after;
        // 저장 간격식과 실제 소비 끝이 함께 닫혀야 여백을 아직 쓰지 않은 상자다.
        if (gap - after - before).abs() > dpi / 7200.0
            || (flow_start - expected_flow).abs() > dpi / 7200.0
        {
            return None;
        }
        let table_top = flow_start
            + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
        Some(Self {
            // 폭0의 원본 개체 앵커는 별도 글줄이 아니라 표 상자의 원점이다.
            // 첫 조각도 이 소유를 받아야 가상의 호스트 줄을 먼저 예약하지 않는다.
            // 실제 공백·텍스트 줄은 기존 배제 흐름을 유지한다.
            flow: if object_only_saved_table_anchor(host, table) {
                ParagraphFloatFlow::EmptyHost
            } else {
                ParagraphFloatFlow::Exclusion
            },
            anchor_y: flow_start,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: table_top
                + table_height
                + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi),
        })
    }

    /// 뒤 본문이 단 원점에서 이어지는 저장 그림은 새 글줄 원점을 소유하지 않는다.
    /// 이전 쪽 호스트의 저장 좌표·끝 줄간격을 현재 단에 다시 연결하지 않는다.
    pub fn resumes_column_text_at_origin(self) -> bool {
        matches!(
            self.flow,
            ParagraphFloatFlow::StoredPicture { next_flow_y }
                | ParagraphFloatFlow::StoredPictureGroup { next_flow_y }
                if next_flow_y == 0.0
        )
    }

    /// Close a paragraph only after its text and logically trailing objects have
    /// been placed. The object reservation already includes its outer margins;
    /// paragraph spacing-after belongs after the resulting occupied line box.
    /// Repeated consumers must not add that reservation a second time.
    pub fn paragraph_end(self, text_flow_end: f64, spacing_after: f64) -> f64 {
        match self.flow {
            ParagraphFloatFlow::Exclusion
            | ParagraphFloatFlow::StoredSquareWrap
            | ParagraphFloatFlow::AbsoluteOverlay => text_flow_end,
            ParagraphFloatFlow::StoredBelowSquare { line_advance } => {
                self.occupied_bottom + line_advance
            }
            ParagraphFloatFlow::EmptyHost => self.occupied_bottom,
            ParagraphFloatFlow::ComputedEmptyHost { line_advance, .. } => {
                self.anchor_y + line_advance
            }
            ParagraphFloatFlow::NextLine
            | ParagraphFloatFlow::CoanchoredTable
            | ParagraphFloatFlow::SplitHost { .. } => {
                // A certified successor line at or below the accepted frame
                // bottom already closes this paragraph. Adding the host's
                // trailing space again would move that same successor beyond
                // its source line; the successor consumes its own before-space
                // at that origin once.
                match self
                    .stored_successor_line_origin
                    .filter(|origin| origin.is_finite() && *origin >= self.occupied_bottom - 0.5)
                {
                    Some(origin) => text_flow_end.max(origin.max(self.occupied_bottom)),
                    None => text_flow_end.max(self.occupied_bottom + spacing_after),
                }
            }
            ParagraphFloatFlow::InlineHostPicture { next_flow_y } => text_flow_end.max(next_flow_y),
            ParagraphFloatFlow::StoredPicture { next_flow_y }
            | ParagraphFloatFlow::StoredPictureGroup { next_flow_y } => next_flow_y,
            ParagraphFloatFlow::AbsolutePageFrame => text_flow_end.max(self.occupied_bottom),
        }
    }

    /// [`Self::paragraph_end`] 와 같되, 저장 사다리가 뒤 빈 앵커의 줄을 이 표의 바깥 상자
    /// 아래끝에 두었으면(`closed_stack_lift`) 흐름은 상자 아래끝이 아니라 뒤 문단 윗변에서 끝난다.
    pub fn paragraph_end_before_successor(
        self,
        text_flow_end: f64,
        spacing_after: f64,
        closed_stack_lift: Option<f64>,
    ) -> f64 {
        match (self.flow, closed_stack_lift) {
            (ParagraphFloatFlow::NextLine, Some(lift)) => self.occupied_bottom - lift,
            _ => self.paragraph_end(text_flow_end, spacing_after),
        }
    }

    /// 남은 폭이 부족하면 배제 프레임을 흐름으로 전환한다. 이미 다른 소유
    /// 규칙이 확정한 흐름은 폭이 남는다는 이유로 배제 프레임으로 되돌리지 않는다.
    pub fn with_tail_line_space(
        mut self,
        remaining_width: Option<f64>,
        table: &Table,
        dpi: f64,
    ) -> Self {
        if self.flow != ParagraphFloatFlow::Exclusion {
            return self;
        }
        let width = hwpunit_to_px(table.common.width as i32, dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_left), dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_right), dpi);
        self.flow = if remaining_width.is_some_and(|remaining| {
            dpi.is_finite()
                && dpi > 0.0
                && remaining.is_finite()
                && width.is_finite()
                && width > 0.0
                && width > remaining
        }) {
            ParagraphFloatFlow::NextLine
        } else {
            ParagraphFloatFlow::Exclusion
        };
        self
    }

    /// First fragments use the paragraph reference before spacing-before, not
    /// the whole-object outer-margin box. Keep the text anchor unchanged, and
    /// place the border (or top caption) below the actual last host line.
    /// Call before resolving preceding-object exclusions: converting an already
    /// constrained box could move it back into an occupied band.
    pub fn for_first_fragment(
        mut self,
        table: &Table,
        paragraph_top: f64,
        applied_spacing_before: f64,
        host_line_height: f64,
        dpi: f64,
    ) -> Self {
        // 부분 조각은 전체 저장 프레임의 후속 줄 원점을 증명하지 않는다.
        self.stored_successor_line_origin = None;
        let box_tail = self.occupied_bottom - self.table_top;
        // 문단 기준 오프셋은 문단 윗변(위 간격 앞)에서 센다. 생성 경로마다 앵커가 저장 줄 윗변
        // (`from_stored_host`)이거나 이미 문단 윗변(`from_stored_head_host` 등)이라, 앵커가 호출자의
        // 문단 시작과 같으면 위 간격을 다시 빼지 않고 호스트 줄 하한은 그 줄 윗변(문단 시작 + 위
        // 간격, 저장 원점이 있으면 그 원점)에서 센다. 한/글 정본: 1613000 185쪽 29×3 표(문단 윗변
        // 94.03 + 오프셋 86.47 + 바깥 위 3.77), issue1880 1·4쪽 자리차지 표(문단 윗변 + 오프셋).
        let anchor_is_paragraph_top =
            applied_spacing_before > 0.5 && (self.anchor_y - paragraph_top).abs() <= 0.5;
        let (paragraph_anchor, host_origin) = if anchor_is_paragraph_top {
            (
                self.anchor_y,
                self.stored_host_origin
                    .filter(|origin| (origin - applied_spacing_before - self.anchor_y).abs() <= 0.5)
                    .unwrap_or(self.anchor_y + applied_spacing_before),
            )
        } else if self.anchor_y > paragraph_top + applied_spacing_before + 0.5 {
            // 둘째 줄부터는 앞 간격을 갖지 않는다. 그 줄에 앵커한 표의 기준은 줄 윗변이다.
            (self.anchor_y, self.anchor_y)
        } else {
            (self.anchor_y - applied_spacing_before, self.anchor_y)
        };
        let positioned_top =
            paragraph_anchor + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
        self.table_top = positioned_top.max(host_origin + host_line_height);
        self.occupied_bottom = self.table_top + box_tail;
        self
    }

    /// Recover a stored host only when the next source row accounts for exactly
    /// this measured band. A raw vpos by itself is not a page-layout oracle.
    /// The caller supplies a continuous, unedited column source frame; no painted
    /// node or successor's rendered position participates in this decision.
    pub fn with_stored_band_origin(
        mut self,
        para: &Paragraph,
        next: &Paragraph,
        frame_vpos: i32,
        frame_origin: f64,
        dpi: f64,
    ) -> Self {
        use crate::model::paragraph::LineSeg;
        let ([host], Some(successor)) = (para.line_segs.as_slice(), next.line_segs.first()) else {
            return self;
        };
        if para.controls.len() != 1
            || para.stored_text_partition_is_dirty()
            || next.stored_text_partition_is_dirty()
            || [host, successor]
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
            || successor.vertical_pos <= host.vertical_pos
            || host.vertical_pos < frame_vpos
            || !next.controls.is_empty()
            || !frame_origin.is_finite()
            || !dpi.is_finite()
            || dpi <= 0.0
        {
            return self;
        }
        let source_advance =
            (i64::from(successor.vertical_pos) - i64::from(host.vertical_pos)) as f64 * dpi
                / 7200.0;
        let measured_advance = self.occupied_bottom - self.anchor_y;
        // One HWPUNIT permits integer source rounding, not a visual tolerance.
        if (source_advance - measured_advance).abs() > dpi / 7200.0 {
            return self;
        }
        let origin = frame_origin
            + (i64::from(host.vertical_pos) - i64::from(frame_vpos)) as f64 * dpi / 7200.0;
        if !origin.is_finite() || origin < self.anchor_y {
            return self; // Never rewind already consumed flow into an earlier band.
        }
        let shift = origin - self.anchor_y;
        self.anchor_y = origin;
        self.stored_host_origin = Some(origin);
        self.table_top += shift;
        self.occupied_bottom += shift;
        self
    }

    /// This result owns a control following text on the paragraph's last logical
    /// line, not every paragraph-relative object drawn below some stored rows.
    /// Paragraph boundaries already live in the IR; an internal hard break ends
    /// the preceding text line even when the control has the same scalar offset.
    /// Missing character mapping is not evidence of a tail attachment.
    /// 표 제어문자가 글 맨 앞(첫 줄 시작)에 있고 뒤에 보이는 글이 있을 때의 위치(0).
    fn text_head_control_position(para: &Paragraph, control_index: usize) -> Option<usize> {
        let text_len = para.text.chars().count();
        if text_len == 0 || para.char_offsets.len() != text_len {
            return None;
        }
        let position = *para.control_text_positions().get(control_index)?;
        (position == 0
            && !para.text.contains('\n')
            && (para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
                || crate::renderer::is_unstored_whitespace_object_host(para)))
        .then_some(position)
    }

    fn text_tail_control_position(para: &Paragraph, control_index: usize) -> Option<usize> {
        let text_len = para.text.chars().count();
        if text_len == 0 || para.char_offsets.len() != text_len {
            return None;
        }
        let position = *para.control_text_positions().get(control_index)?;
        (position == text_len
            && (para.text.rsplit('\n').next().is_some_and(|line| {
                line.chars()
                    .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
            }) || crate::renderer::is_unstored_whitespace_object_host(para)))
        .then_some(position)
    }

    /// 저장 TAC 줄 뒤의 별도 부동 상자는 같은 호스트의 원점을 유지한다.
    /// 이미 소비한 TAC 끝에 문단 오프셋을 다시 더하지 않는다. 호출부가
    /// 인증한 연속 단 원점과 이 호스트의 실제 줄 밴드를 함께 요구한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_stored_inline_host(
        para: &Paragraph,
        table: &Table,
        stored_origin: Option<f64>,
        table_height: f64,
        before: f64,
        after: f64,
        dpi: f64,
    ) -> Option<Self> {
        let origin = stored_origin?;
        if !stored_inline_host_has_separate_float_frame(para, table)
            || ![origin, table_height, before, after, dpi]
                .iter()
                .all(|value| value.is_finite())
            || dpi <= 0.0
            || table_height < 0.0
        {
            return None;
        }
        let table_top =
            origin + before + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
        Some(Self {
            flow: ParagraphFloatFlow::Exclusion,
            anchor_y: origin,
            stored_host_origin: Some(origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: table_top + table_height + after,
        })
    }

    /// Preserve the same formatted before/body/after box in whole fit and paint.
    /// No text line is inferred from an empty control-only host.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_empty_reflow_host(
        para: &Paragraph,
        table: &Table,
        origin: f64,
        stored_origin: Option<f64>,
        applied_spacing_before: f64,
        table_height: f64,
        before: f64,
        after: f64,
        dpi: f64,
    ) -> Option<Self> {
        // 동일 단의 실제 원점0·연속 저장 사다리를 확인한 경우만 저장 원점을 쓴다.
        // 폭0 자체는 현재 흐름과 저장/paint 원점이 같다는 증거가 아니다.
        let stored_origin = stored_origin.filter(|_| saved_whole_empty_table_anchor(para, table));
        if !(empty_table_host_uses_formatted_box(para, table) || stored_origin.is_some()) {
            return None;
        }
        // [#8149] 저장 원점은 host 줄 위치(문단 앞 간격 뒤)다. 한/글은 문단 기준 표를 그보다
        // 위인 문단 윗변에 두므로(`from_saved_whole_empty_host` 와 같은 #7620 규칙) 상자는 적용한
        // 앞 간격을 뺀 자리에서 세운다(한글문서파일형식 13쪽 표 51: 종전 +6.7px).
        Self::empty_host_box(
            table,
            stored_origin.map_or(origin, |stored| stored - applied_spacing_before),
            stored_origin,
            table_height,
            before,
            after,
            dpi,
        )
    }

    /// [#7620] 쪽 경계 나눔이 켜졌지만 통째로 들어가는 빈 개체 앵커 표의 배치.
    ///
    /// 저장 첫 줄 원점은 문단 위 간격이 적용된 뒤의 좌표다(앞 줄 끝 + 앞 문단 아래 간격 +
    /// 이 문단 위 간격). 한글은 문단 기준 표를 그보다 위인 문단 윗변에 두고, 다음 줄은
    /// `문단 윗변 + 바깥 여백 위 + 표 높이 + 바깥 여백 아래`에서 시작한다. 그래서 상자는
    /// 문단 윗변에서 세우고 `tail` 에는 문단 아래 간격을 넣지 않는다. 분할 조각의
    /// 컷·높이는 소유하지 않으므로 호출자는 whole-fit 이 확정된 경우에만 이 배치를 기록한다.
    pub(crate) fn from_saved_whole_empty_host(
        para: &Paragraph,
        table: &Table,
        stored_origin: Option<f64>,
        applied_spacing_before: f64,
        table_height: f64,
        tail: f64,
        dpi: f64,
    ) -> Option<Self> {
        let origin = stored_origin.filter(|_| saved_empty_table_anchor_props(para, table))?;
        let mut placement = Self::empty_host_box(
            table,
            origin - applied_spacing_before,
            Some(origin),
            table_height,
            hwpunit_to_px(i32::from(table.outer_margin_top), dpi),
            tail,
            dpi,
        )?;
        // 앵커는 저장 줄 원점이다(`for_first_fragment` 가 여기서 위 간격을 뺀다).
        placement.anchor_y = origin;
        Some(placement)
    }

    /// A validated complete-row prefix owns its first physical fragment box.
    /// The empty anchor line does not precede this box as an extra text line.
    pub(crate) fn from_saved_prefix_empty_host(
        para: &Paragraph,
        table: &Table,
        origin: f64,
        prefix_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !saved_empty_table_anchor_props(para, table) {
            return None;
        }
        Self::empty_host_box(
            table,
            origin,
            Some(origin),
            prefix_height,
            hwpunit_to_px(i32::from(table.outer_margin_top), dpi),
            0.0,
            dpi,
        )
    }

    fn empty_host_box(
        table: &Table,
        origin: f64,
        stored_origin: Option<f64>,
        table_height: f64,
        before: f64,
        after: f64,
        dpi: f64,
    ) -> Option<Self> {
        if ![origin, table_height, before, after]
            .iter()
            .all(|value| value.is_finite())
            || table_height < 0.0
        {
            return None;
        }
        // A positive paragraph offset is physical space before the flow
        // object even though it has no content unit or saved host line.
        let table_top =
            origin + before + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
        Some(Self {
            flow: ParagraphFloatFlow::Exclusion,
            anchor_y: origin,
            stored_host_origin: stored_origin,
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: table_top + table_height + after,
        })
    }

    /// 저장 사다리가 증언하는 빈 host 자리차지 표의 상자.
    ///
    /// 글자 없는 host 문단의 문단 기준 자리차지 표는 host 의 문단 앞 간격·줄 상자·
    /// 문단 뒤 간격을 흐름에 싣지 않는다. 표는 문단 위끝(앞 간격 이전)에서 시작하고,
    /// 다음 문단은 `표 + 위·아래 바깥여백` 바로 뒤에서 시작한다. 한/글 저장 사다리가
    /// 이를 그대로 적는다 — `다음.vpos − host.vpos = 세로오프셋 + 위여백 + 선언높이 +
    /// 아래여백 − 문단 앞 간격`(host vpos 는 앞 간격 뒤의 줄 위치다).
    /// `2025 행정업무운영 편람(최종).hwp` 구역 10 pi=73(앞 간격 20px): 저장 델타 278.8 =
    /// 291.3 + 7.5 − 20.0, 한/글 정본 299쪽 표 안 괘선 326.5(rhwp 종전 328.3, 앞 간격만큼
    /// 아래 앉고 흐름은 앞·뒤 간격과 줄 상자 43.3px 를 더 예약해 다음 표 pi=74 를 다음
    /// 쪽으로 넘겼다). pi=74(앞 간격 0): 327.3 = 319.8 + 7.5.
    ///
    /// 문단 단위 저장 증거로만 발동한다 — 등식이 ±2HU 안에서 맞지 않으면(쪽 경계 되감기,
    /// 다른 개체·글자가 섞인 host, 합성 줄) `None`. 측정한 표 높이가 선언과 1px 넘게
    /// 다르면 그 선언 상자가 그려지는 표가 아니므로 역시 `None`.
    pub(crate) fn from_empty_stored_ladder_host(
        para: &Paragraph,
        next: &Paragraph,
        table: &Table,
        origin: f64,
        spacing_before: f64,
        measured_table_height: f64,
        origin_closes_float_frame: bool,
        dpi: f64,
    ) -> Option<Self> {
        stored_empty_host_frame::from_stored_ladder(
            para,
            next,
            table,
            origin,
            spacing_before,
            measured_table_height,
            origin_closes_float_frame,
            dpi,
        )
    }

    /// 저장 사다리의 로컬 간격 계약을 인증하고 본체만 현재 재조판 높이로 갱신한다.
    /// 호출자는 해당 자식 표의 물리 프레임을 갱신했다는 출처를 확인한다.
    pub(crate) fn from_reflowed_empty_ladder_host(
        para: &Paragraph,
        next: &Paragraph,
        table: &Table,
        origin: f64,
        spacing_before: f64,
        measured_table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        stored_empty_host_frame::from_reflowed_ladder(
            para,
            next,
            table,
            origin,
            spacing_before,
            measured_table_height,
            dpi,
        )
    }

    /// 저장 LineSeg 대신 현재 frame에서 계산된 줄로 앵커를 결정한다.
    /// 모든 호스트 줄이 표보다 앞서는 계약만 소유하며, 혼합 배치를 임의로
    /// 본문 뒤 배치로 바꾸지 않는다. source의 UTF-16 위치/높이는 읽지 않는다.
    pub fn from_computed_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        let char_pos = Self::text_tail_control_position(para, control_index)?;
        Self::from_computed_host_at(
            char_pos,
            control_index,
            para,
            table,
            text_origin,
            lines,
            table_height,
            dpi,
        )
    }

    /// [#7418] 표 제어문자가 글 **앞**에 있는 host 의 계산 줄 배치.
    ///
    /// 글 끝 앵커 모델(`from_computed_host`, #6950 이 논리 순서를 지킨다)과 따로 둔다. 같은
    /// 기하 검사 — «모든 host 줄이 문단 기준 오프셋 위끝 전에 끝난다» — 를 통과할 때만 글이
    /// 표 위에 선다(한/글 자리차지: 오프셋 안에 자리가 있으면 글을 위에 둔다). 70833 pi=83
    /// (`- 규제 차등화…`, 줄 20px ≤ 오프셋 23.8)·21298295 pi=4(16 ≤ 20.2)·156403546 pi=22
    /// (20 ≤ 26.4)가 정본에서 표 위 제목이다. 오프셋이 줄보다 작으면(pr-1674: 0) None — 글은
    /// 표 아래로 간다.
    pub fn from_computed_head_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        let char_pos = Self::text_head_control_position(para, control_index)?;
        Self::from_computed_host_at(
            char_pos,
            control_index,
            para,
            table,
            text_origin,
            lines,
            table_height,
            dpi,
        )
    }

    /// 공백 호스트도 실제 재조판 줄을 점유한다. 줄이 양수 표 오프셋 안에
    /// 들어가면 그 줄 원점과 바깥여백을 같은 예약/배치 프레임으로 보존한다.
    /// 개행·저장 줄·다른 개체가 있으면 별도 소유 계약을 유지한다.
    pub(crate) fn from_computed_whitespace_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        let text_len = para.text.chars().count();
        if text_len == 0
            || !para.text.chars().all(|ch| matches!(ch, ' ' | '\t'))
            || !para.line_segs.is_empty()
            || para.char_offsets.len() != text_len
            || !matches!(para.controls.as_slice(), [Control::Table(_)])
        {
            return None;
        }
        let char_pos = *para.control_text_positions().get(control_index)?;
        Self::from_computed_host_at(
            char_pos,
            control_index,
            para,
            table,
            text_origin,
            lines,
            table_height,
            dpi,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn from_computed_host_at(
        char_pos: usize,
        control_index: usize,
        para: &Paragraph,
        table: &Table,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !dpi.is_finite()
            || dpi <= 0.0
            || !table_height.is_finite()
            || table_height < 0.0
            || !is_para_topbottom_float(&table.common)
            || !matches!(table.common.vert_align, VertAlign::Top)
            || lines
                .first()
                .is_none_or(|line| line.char_start != 0 || line.top != 0.0)
        {
            return None;
        }
        let text_len = para.text.chars().count();
        if lines.iter().any(|line| {
            line.char_start > text_len
                || !line.top.is_finite()
                || !line.height.is_finite()
                || line.height < 0.0
        }) || lines
            .windows(2)
            .any(|pair| pair[1].char_start < pair[0].char_start || pair[1].top < pair[0].top)
        {
            return None;
        }
        let anchor = lines.get(Self::computed_anchor_line(
            para,
            control_index,
            char_pos,
            lines,
        )?)?;
        if signed_hwpunit(table.common.vertical_offset) <= 0 {
            return computed_host_origin::stacked_frame(
                para,
                table,
                char_pos,
                text_origin,
                lines,
                table_height,
                dpi,
            );
        }
        let offset_top =
            anchor.top + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
        if lines.iter().any(|line| line.top + line.height > offset_top) {
            return None;
        }
        let anchor_y = text_origin + anchor.top;
        let table_top =
            text_origin + offset_top + hwpunit_to_px(table.outer_margin_top as i32, dpi);
        let occupied_bottom =
            table_top + table_height + hwpunit_to_px(table.outer_margin_bottom as i32, dpi);
        [anchor_y, table_top, occupied_bottom]
            .iter()
            .all(|v| v.is_finite())
            .then_some(Self {
                flow: ParagraphFloatFlow::Exclusion,
                anchor_y,
                // 단독 앵커는 표 예약에 쓴 글줄 원점도 소유한다. 같은 위치의
                // 형제 표가 있으면 모든 표를 소비한 흐름이 글줄 원점을 정한다.
                // 표 하나의 빈 공간만 보고 전체 호스트를 되감지 않는다.
                stored_host_origin: (!computed_host_origin::shares_float_anchor(para, char_pos))
                    .then_some(text_origin),
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom,
            })
    }

    /// 계산 줄에서 제어문 `control_index`가 놓인 줄을 고른다.
    ///
    /// 글자가 없는 인라인 개체 줄과 그 뒤 글줄은 같은 `char_start`를 갖는다. 제어문이
    /// 그 시작 위치에 있고 문단 순서에서 이 위치 이후의 인라인 개체보다 앞서면, 같은
    /// 시작 위치의 첫 줄(개체 줄)에 속한다 — 개체가 그 앞 줄을 열었기 때문이다. 그 밖에는
    /// 위치가 시작한 마지막 줄이다. (#10183 / 36383989 pi=7: 자리차지 표 → 공백 →
    /// 인라인 표 → 본문. 한컴 Print는 표를 문단 위끝 + 세로 오프셋 182.2px에 둔다.)
    fn computed_anchor_line(
        para: &Paragraph,
        control_index: usize,
        char_pos: usize,
        lines: &[ParagraphHostLine],
    ) -> Option<usize> {
        let last = lines.iter().rposition(|line| line.char_start <= char_pos)?;
        let start = lines[last].char_start;
        if start != char_pos {
            return Some(last);
        }
        let first = lines.iter().position(|line| line.char_start == start)?;
        let precedes_run_objects = para
            .controls
            .iter()
            .zip(para.control_text_positions())
            .take(control_index)
            .all(|(control, position)| !control.is_treat_as_char_object() || position < start);
        Some(if precedes_run_objects { first } else { last })
    }

    /// 선행 개체의 점유 구간을 지나도록 표 상자만 전진시킨다.
    /// 앵커 줄은 움직이지 않으며, 정렬된 구간을 한 번씩만 방문한다.
    pub fn clear_occupied_bands(mut self, bands: impl IntoIterator<Item = Range<f64>>) -> Self {
        let mut bands: Vec<_> = bands
            .into_iter()
            .filter(|band| band.start.is_finite() && band.end.is_finite() && band.start < band.end)
            .collect();
        bands.sort_by(|a, b| a.start.total_cmp(&b.start));
        for band in bands {
            if self.table_top < band.end && self.occupied_bottom > band.start {
                let shift = band.end - self.table_top;
                self.table_top = band.end;
                self.occupied_bottom += shift;
            }
        }
        self
    }

    /// 저장 줄이 호스트 텍스트 전부를 표 앞에 배치하는 계약일 때 사용한다.
    /// `text_origin`은 spacing-before가 반영된 첫 텍스트 줄의 단 상대 원점이다.
    /// 원본이 아닌 합성/재조판 줄은 저장 좌표의 증거로 사용하지 않는다.
    pub fn from_stored_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !Self::stored_empty_tail_line_owns_control(para, control_index) {
            Self::text_tail_control_position(para, control_index)?;
        }
        Self::from_stored_host_at(para, table, control_index, text_origin, table_height, dpi)
    }

    /// 글 끝의 강제 줄바꿈 뒤 빈 줄에 제어문자만 있는 저장 호스트. 세로 오프셋은 그 빈 줄에서
    /// 잰다(문서 이슈 #785 54쪽: 둘째 줄 1800 + 오프셋 1526 + 위 여백 141 에 표 윗변).
    fn stored_empty_tail_line_owns_control(para: &Paragraph, control_index: usize) -> bool {
        para.text.ends_with('\n')
            && para_has_non_whitespace_text(para)
            && para.line_segs.len() > 1
            && super::layout::control_line_seg_index(para, control_index)
                == Some(para.line_segs.len() - 1)
    }

    /// A natural empty host still has an explicit paragraph-relative anchor.
    /// When its line ends above the declared offset, it is the same preceding
    /// line frame as a text host, even if the successor starts on another page.
    pub(crate) fn from_empty_stored_offset_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !Self::empty_offset_host_controls(para)
            || para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
            || para.cell_format_vpos_dirty
        {
            return None;
        }
        Self::from_stored_host_at(para, table, control_index, text_origin, table_height, dpi)
    }

    /// 빈 호스트가 가진 제어가 표 하나와 **저장 글줄 안에 머무는 것**뿐인가.
    ///
    /// 단·구역 정의는 흐름에 자리가 없고, 글자처럼 취급하는 개체는 저장 글줄 높이에 이미
    /// 들어 있다. 그 글줄이 표 위에서 끝나는지는 `from_stored_host_at` 이
    /// (`stored_host_lines_are_valid`) 따로 확인한다. 떠 있는 개체가 하나 더 있으면 그
    /// 개체의 띠는 이 프레임이 모르므로 받지 않는다 (#8506: 결재 표지 칸 문단
    /// `[단 정의][제목 표][빈 TAC 그림]`).
    fn empty_offset_host_controls(para: &Paragraph) -> bool {
        let mut tables = 0usize;
        para.controls.iter().all(|control| match control {
            Control::Table(_) => {
                tables += 1;
                tables == 1
            }
            Control::SectionDef(_) | Control::ColumnDef(_) => true,
            Control::Shape(_) | Control::Picture(_) | Control::Equation(_) => {
                control.is_treat_as_char_object()
            }
            _ => false,
        }) && tables == 1
    }

    /// 앞뒤 저장 줄이 같게 닫는 빈 호스트의 실제 줄 상자다.
    /// 후속 줄까지 표 앞 띠에 있으면 이 호스트의 빈 줄도 그 띠를 점유한다.
    pub(crate) fn stored_empty_offset_host_owns_line(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        next: &Paragraph,
    ) -> bool {
        use crate::model::paragraph::{ColumnBreakType, LineSeg};
        let ([line], Some(successor)) = (para.line_segs.as_slice(), next.line_segs.first()) else {
            return false;
        };
        para.text.is_empty()
            && matches!(para.controls.as_slice(), [Control::Table(_)])
            && table.layout_page_break() == TablePageBreak::RowBreak
            && Self::stored_host_lines_are_valid(para, table, control_index)
            && !para.cell_format_vpos_dirty
            && next.controls.is_empty()
            && next.column_type == ColumnBreakType::None
            && !next.stored_text_partition_is_dirty()
            && !next.cell_format_vpos_dirty
            && !successor.is_first_line_of_page()
            && !successor.is_first_line_of_column()
            && successor.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.line_height > 0
            && line.line_spacing >= 0
            && successor.line_height > 0
            && i64::from(line.vertical_pos)
                + i64::from(line.line_height)
                + i64::from(line.line_spacing)
                == i64::from(successor.vertical_pos)
            && i64::from(successor.vertical_pos) + i64::from(successor.line_height)
                <= i64::from(line.vertical_pos)
                    + i64::from(signed_hwpunit(table.common.vertical_offset))
    }

    /// 글 앞 개체도 저장 호스트 줄이 양수 오프셋 안에서 모두 끝나면
    /// 같은 앵커 상자를 예약한다. 계산 줄과 저장 줄의 제어문자 소유를 구분한다.
    /// 원점은 글줄 앞 간격을 더하기 전의 문단 시작이다.
    pub fn from_stored_head_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        Self::text_head_control_position(para, control_index)?;
        Self::from_stored_host_at(para, table, control_index, text_origin, table_height, dpi)
    }

    /// [#8686] 제어문자가 글 중간에 있어도 세로 오프셋은 그 제어문자가 속한 저장 줄
    /// (#6860 앵커 줄)에서 잰다. 저장 호스트 줄이 모두 표 띠 위에서 끝나면 글 앞·뒤
    /// 제어문자와 같은 앵커 계약이다.
    pub fn from_stored_inner_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        Self::text_inner_control_position(para, control_index)?;
        Self::from_stored_host_at(para, table, control_index, text_origin, table_height, dpi)
    }

    fn text_inner_control_position(para: &Paragraph, control_index: usize) -> Option<usize> {
        let text_len = para.text.chars().count();
        if text_len == 0 || para.char_offsets.len() != text_len {
            return None;
        }
        let position = *para.control_text_positions().get(control_index)?;
        (position > 0
            && position < text_len
            && !para.text.contains('\n')
            && para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}'))
        .then_some(position)
    }

    /// 저장 글 앞 제어문자와 선행 호스트 줄이 동일한 앵커 계약에 속하는지 확인한다.
    pub(crate) fn stored_head_host_lines_are_valid(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
    ) -> bool {
        Self::text_head_control_position(para, control_index).is_some()
            && Self::stored_host_lines_are_valid(para, table, control_index)
    }

    fn from_stored_host_at(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        if !dpi.is_finite()
            || dpi <= 0.0
            || !table_height.is_finite()
            || table_height < 0.0
            || !is_para_topbottom_float(&table.common)
            || !matches!(table.common.vert_align, VertAlign::Top)
            || !Self::stored_host_lines_are_valid(para, table, control_index)
        {
            return None;
        }
        let anchor_y = text_origin
            + super::layout::stored_float_anchor_offset_px(para, table, control_index, dpi);
        let table_top = anchor_y
            + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
            + hwpunit_to_px(table.outer_margin_top as i32, dpi);
        let occupied_bottom =
            table_top + table_height + hwpunit_to_px(table.outer_margin_bottom as i32, dpi);
        [anchor_y, table_top, occupied_bottom]
            .iter()
            .all(|v| v.is_finite())
            .then_some(Self {
                flow: ParagraphFloatFlow::Exclusion,
                anchor_y,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom,
            })
    }

    /// 저장 앵커의 줄 소유를 판정하는 공통 근거. 개체 바깥여백도 이 판정을 소비한다.
    pub(crate) fn stored_host_lines_are_valid(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
    ) -> bool {
        is_para_topbottom_float(&table.common)
            && table.common.vert_align == VertAlign::Top
            && super::layout::stored_host_lines_precede_float(para, table, control_index)
            && !para.stored_text_partition_is_dirty()
            && !para.line_segs.is_empty()
            && para.line_segs.iter().all(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            && para.line_segs.windows(2).all(|pair| {
                pair[1].vertical_pos >= pair[0].vertical_pos
                    && pair[1].text_start >= pair[0].text_start
            })
    }
}

/// 개체 배치에 쓰이는 실제 좌표계. Paper와 Page(본문 영역)를 구분하며,
/// 셀/문단의 container를 종이나 단으로 대체하지 않는다.
///
/// #6812: 점유 영역도 paint와 같은 원점·정렬 해석을 사용할 수 있도록
/// 렌더 노드 생성과 무관한 계산으로 분리한다. 크기는 호출자가 캡션과
/// 바깥 여백까지 포함해 해석한 개체 상자의 크기다.
pub(crate) struct ObjectPlacementFrame<'a> {
    pub(crate) container: &'a LayoutRect,
    pub(crate) column: &'a LayoutRect,
    pub(crate) body: &'a LayoutRect,
    pub(crate) paper: &'a LayoutRect,
    pub(crate) paragraph_y: f64,
    pub(crate) alignment: Alignment,
    pub(crate) dpi: f64,
    /// 안쪽·바깥쪽 정렬을 풀 쪽 번호. 쪽 번호가 정해지기 전의 조판 단계는 0이다.
    pub(crate) page_number: u32,
}

impl ObjectPlacementFrame<'_> {
    /// 기준 영역 → 정렬 → signed offset. 저장 LineSeg나 paint 목록은 읽지 않는다.
    pub(crate) fn position(&self, common: &CommonObjAttr, width: f64, height: f64) -> (f64, f64) {
        let h_offset = hwpunit_to_px(signed_hwpunit(common.horizontal_offset), self.dpi);
        let v_offset = hwpunit_to_px(signed_hwpunit(common.vertical_offset), self.dpi);
        let x = if common.treat_as_char {
            match self.alignment {
                Alignment::Center | Alignment::Distribute => {
                    self.container.x + (self.container.width - width).max(0.0) / 2.0
                }
                Alignment::Right => self.container.x + (self.container.width - width).max(0.0),
                _ => self.container.x,
            }
        } else {
            let reference = match common.horz_rel_to {
                HorzRelTo::Paper => self.paper,
                HorzRelTo::Page => self.body,
                HorzRelTo::Column => self.column,
                HorzRelTo::Para => self.container,
            };
            crate::renderer::object_alignment::aligned_horizontal_origin(
                reference.x,
                reference.width,
                width,
                common.horz_align.on_page(self.page_number),
                h_offset,
            )
        };
        let y = if common.treat_as_char {
            self.paragraph_y
        } else {
            let (reference_y, reference_height) = match common.vert_rel_to {
                VertRelTo::Paper => (self.paper.y, self.paper.height),
                VertRelTo::Page => (self.body.y, self.body.height),
                VertRelTo::Para => (self.paragraph_y, self.container.height),
            };
            match common.vert_align {
                VertAlign::Top | VertAlign::Inside => reference_y + v_offset,
                VertAlign::Center => reference_y + (reference_height - height) / 2.0 + v_offset,
                VertAlign::Bottom | VertAlign::Outside => {
                    reference_y + reference_height - height - v_offset
                }
            }
        };
        (x, y)
    }

    /// [#7696] 쪽·종이 기준 자리차지(TopAndBottom) 그림·도형의 바깥 여백 포함 세로 밴드
    /// `(top, bottom)` (절대 y px). 자리차지 개체는 그 세로 구간에서 본문을 받지 않는다.
    /// 조판(흐름 배제 구간)과 배치(문단 시작 점프)가 이 한 계산을 공유한다.
    /// 단과 가로로 겹치지 않거나 문단 기준·글자처럼 취급 개체면 `None`.
    pub(crate) fn page_anchored_topbottom_band(&self, control: &Control) -> Option<(f64, f64)> {
        self.page_anchored_band(control, TextWrap::TopAndBottom)
            .map(|(_, top, bottom)| (top, bottom))
    }

    /// 쪽·종이 기준 어울림 그림·도형의 양옆에 글줄이 설 수 있는 폭이 없으면 글줄은 자리차지처럼
    /// 그 세로 구간을 비운다. 그때의 바깥 여백 포함 세로 밴드 `(top, bottom)`.
    pub(crate) fn page_anchored_square_band(&self, control: &Control) -> Option<(f64, f64)> {
        let ((left, right), top, bottom) = self.page_anchored_band(control, TextWrap::Square)?;
        let lane = hwpunit_to_px(super::layout_frame::MINIMUM_USABLE_INTERVAL_HWP, self.dpi);
        (left - self.column.x < lane && self.column.x + self.column.width - right < lane)
            .then_some((top, bottom))
    }

    fn page_anchored_band(
        &self,
        control: &Control,
        wrap: TextWrap,
    ) -> Option<((f64, f64), f64, f64)> {
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => return None,
        };
        if common.treat_as_char
            || common.text_wrap != wrap
            || !matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
            || common.width == 0
            || common.height == 0
        {
            return None;
        }
        let width = hwpunit_to_px(
            common.width as i32 + i32::from(common.margin.left) + i32::from(common.margin.right),
            self.dpi,
        );
        let content_height = hwpunit_to_px(common.height as i32, self.dpi);
        let caption = match control {
            Control::Picture(picture) => picture.caption.clone(),
            Control::Shape(shape) => super::composer::shape_caption_for_layout(shape),
            _ => None,
        };
        let height = super::composer::captioned_shape_height_px(content_height, &caption, self.dpi)
            + hwpunit_to_px(
                i32::from(common.margin.top) + i32::from(common.margin.bottom),
                self.dpi,
            );
        let (x, y) = self.position(common, width, height);
        if ![x, y].iter().all(|v| v.is_finite())
            || x + width <= self.column.x + 0.5
            || x >= self.column.x + self.column.width - 0.5
        {
            return None;
        }
        Some(((x, x + width), y, y + height))
    }

    /// [#9274] 쪽·종이 기준 자리차지(TopAndBottom) 표의 바깥 여백 포함 세로 밴드
    /// `(top, bottom)` (절대 y px). 그림·도형 밴드(`page_anchored_topbottom_band`)와 같은
    /// 계약이다 — 위치가 host 흐름과 무관하므로 밴드 위 본문은 밴드 위에 남고, 밴드에
    /// 닿는 줄만 밴드 아래로 간다. 표 위치·높이는 그리기·host 도달 점프와 같은 식
    /// (`absolute_table_vertical_geometry`, `table_reserved_height_hu`)을 쓴다.
    /// 문단 기준·글자처럼 취급 표, 캡션 표, 단과 가로로 겹치지 않는 표는 `None`.
    pub(crate) fn page_anchored_topbottom_table_band(&self, table: &Table) -> Option<(f64, f64)> {
        let common = &table.common;
        if common.treat_as_char
            || common.text_wrap != TextWrap::TopAndBottom
            || table.caption.is_some()
            || common.width == 0
            || common.height == 0
        {
            return None;
        }
        let (ref_y, ref_h) = match common.vert_rel_to {
            VertRelTo::Page => (self.body.y, self.body.height),
            VertRelTo::Paper => (self.paper.y, self.paper.height),
            VertRelTo::Para => return None,
        };
        let height_hu = stored_square_top_band::table_reserved_height_hu(table).max(common.height);
        let height = hwpunit_to_px(height_hu.min(i32::MAX as u32) as i32, self.dpi);
        let (top, bottom) = absolute_table_vertical_geometry(table, ref_y, ref_h, height, self.dpi);
        let top = top - hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
        let width = hwpunit_to_px(
            common.width as i32
                + i32::from(table.outer_margin_left)
                + i32::from(table.outer_margin_right),
            self.dpi,
        );
        let (x, _) = self.position(common, width, height);
        if ![x, top, bottom].iter().all(|v| v.is_finite())
            || x + width <= self.column.x + 0.5
            || x >= self.column.x + self.column.width - 0.5
        {
            return None;
        }
        Some((top, bottom))
    }

    /// 자리차지 개체의 완전한 바깥 상자 뒤에 저장된 빈 호스트 줄의 원점.
    /// 첫 저장 vpos가 개체 뒤의 줄이면 그 값을 쪽 원점으로 빼지 않는다.
    /// 개체·캡션·바깥 여백과 원본 줄이 같은 경계를 닫을 때만 인증한다.
    pub(crate) fn stored_topbottom_host_line_origin(&self, para: &Paragraph) -> Option<f64> {
        use crate::model::paragraph::LineSeg;
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.vertical_pos <= 0
            || line.line_height <= 0
            || para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{fffc}')
        {
            return None;
        }
        let origin = hwpunit_to_px(line.vertical_pos, self.dpi);
        let mut witnessed = false;
        for control in &para.controls {
            match control {
                Control::SectionDef(_) => continue,
                Control::ColumnDef(columns) if columns.column_count == 1 => continue,
                _ => {}
            }
            let (_, bottom) = self.page_anchored_topbottom_band(control)?;
            if (bottom - self.column.y - origin).abs() > self.dpi / 7200.0 {
                return None;
            }
            witnessed = true;
        }
        witnessed.then_some(origin)
    }

    /// 실제 출력과 같은 여백·캡션 포함 상자. 흐름에 영향을 주는 Square 그림만 등록한다.
    /// `allow_overlap`은 floating 개체 간 허용이며 TAC 줄의 어울림을 취소하지 않는다.
    pub(crate) fn picture_exclusion(
        &self,
        picture: &Picture,
        paragraph: &Paragraph,
        control_index: usize,
        styles: &super::style_resolver::ResolvedStyleSet,
    ) -> Option<FrameExclusion> {
        let common = &picture.common;
        if common.treat_as_char || common.text_wrap != TextWrap::Square {
            return None;
        }
        let (width, height) = picture_flow_frame_size_hu(picture);
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut width = hwpunit_to_px(width, self.dpi);
        let mut height = hwpunit_to_px(height, self.dpi);
        if let Some(caption) = &picture.caption {
            use crate::model::shape::CaptionDirection;
            let spacing = hwpunit_to_px(caption.spacing as i32, self.dpi);
            match caption.direction {
                CaptionDirection::Top | CaptionDirection::Bottom => {
                    height +=
                        super::composer::caption_height_px(&picture.caption, self.dpi) + spacing;
                }
                CaptionDirection::Left | CaptionDirection::Right => {
                    width += hwpunit_to_px(caption.width as i32, self.dpi) + spacing;
                }
            }
        }
        width += hwpunit_to_px(
            i32::from(common.margin.left) + i32::from(common.margin.right),
            self.dpi,
        );
        height += hwpunit_to_px(
            i32::from(common.margin.top) + i32::from(common.margin.bottom),
            self.dpi,
        );
        let (x, mut y) = self.position(common, width, height);
        // paint와 같은 control 소유 줄을 문단 상대 앵커로 소비한다.
        y += stored_picture_anchor_delta(
            paragraph,
            control_index,
            self.column.width,
            styles,
            self.dpi,
        )
        .unwrap_or(0.0);
        if common.flow_with_text && common.vert_rel_to == VertRelTo::Para {
            y = y.min((self.column.y + self.column.height - height).max(self.column.y));
        }
        if width <= 0.0
            || height <= 0.0
            || ![x, y, width, height].iter().all(|value| value.is_finite())
        {
            return None;
        }
        let hu = |px| super::px_to_hwpunit(px, self.dpi);
        Some(FrameExclusion {
            horizontal: hu(x)..hu(x + width),
            vertical: hu(y)..hu(y + height),
            policy: frame_exclusion_policy(common.text_flow),
        })
    }

    /// [#8282] 어울림 도형의 바깥 여백 포함 상자. 그림과 같은 흐름 배제 계약이다.
    /// 캡션 도형은 캡션 상자를 따로 가지므로 기존 경로에 남긴다.
    pub(crate) fn shape_exclusion(
        &self,
        shape: &crate::model::shape::ShapeObject,
    ) -> Option<FrameExclusion> {
        let common = shape.common();
        if common.treat_as_char
            || common.text_wrap != TextWrap::Square
            || super::composer::shape_caption_for_layout(shape).is_some()
        {
            return None;
        }
        let margin = &common.margin;
        let width = i64::from(common.width) + i64::from(margin.left) + i64::from(margin.right);
        let height = i64::from(common.height) + i64::from(margin.top) + i64::from(margin.bottom);
        let width = hwpunit_to_px(i32::try_from(width).ok()?, self.dpi);
        let height = hwpunit_to_px(i32::try_from(height).ok()?, self.dpi);
        let (x, y) = self.position(common, width, height);
        if width <= 0.0
            || height <= 0.0
            || ![x, y, width, height].iter().all(|value| value.is_finite())
        {
            return None;
        }
        let hu = |px| super::px_to_hwpunit(px, self.dpi);
        Some(FrameExclusion {
            horizontal: hu(x)..hu(x + width),
            vertical: hu(y)..hu(y + height),
            policy: frame_exclusion_policy(common.text_flow),
        })
    }

    /// [#7548] 쪽·종이 기준 어울림(Square) 표의 바깥 여백 포함 상자.
    ///
    /// 문단 기준 표는 host 문단 frame(`plan_square_table_host`)이 같은 상자를 만든다.
    /// 쪽·종이 기준 표는 host 흐름 밖의 절대 위치라 host 와 무관하게 뒤 재조판 문단이
    /// 이 상자를 피한다 — 옆 공간이 있으면 그 줄만 좁히고, 쓸 수 있는 폭이 없으면
    /// `LayoutFrame` 이 상자 바닥으로 줄을 넘긴다. `allow_overlap` 은 개체끼리의 겹침
    /// 허용이라 글 배제를 취소하지 않는다(그림과 같은 계약). 옆 캡션은 둘째 가로 상자를
    /// 가지므로 기존 경로에 남긴다.
    pub(crate) fn page_anchored_square_table_exclusion(
        &self,
        table: &Table,
    ) -> Option<FrameExclusion> {
        let common = &table.common;
        if common.treat_as_char
            || common.text_wrap != TextWrap::Square
            || !matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
            || table.caption.is_some()
        {
            return None;
        }
        let margin = |a: i16, b: i16| hwpunit_to_px(i32::from(a) + i32::from(b), self.dpi);
        let width = hwpunit_to_px(common.width as i32, self.dpi)
            + margin(table.outer_margin_left, table.outer_margin_right);
        let height = hwpunit_to_px(common.height as i32, self.dpi)
            + margin(table.outer_margin_top, table.outer_margin_bottom);
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let (x, y) = self.position(common, width, height);
        if ![x, y].iter().all(|value| value.is_finite()) {
            return None;
        }
        let hu = |px| super::px_to_hwpunit(px, self.dpi);
        Some(FrameExclusion {
            horizontal: hu(x)..hu(x + width),
            vertical: hu(y)..hu(y + height),
            policy: frame_exclusion_policy(common.text_flow),
        })
    }
}

pub(crate) fn frame_exclusion_policy(flow: TextFlow) -> FrameExclusionPolicy {
    match flow {
        TextFlow::BothSides => FrameExclusionPolicy::BothSides,
        TextFlow::LargestOnly => FrameExclusionPolicy::LargestSide,
        TextFlow::LeftOnly => FrameExclusionPolicy::LeftSide,
        TextFlow::RightOnly => FrameExclusionPolicy::RightSide,
    }
}

/// 분할기가 확정한 TAC 줄의 배치. x/y는 해당 단 원점 기준(px), 여백 포함 pen 좌표다.
/// 렌더는 이 결과를 소비하며 별도의 그림 회피 판정을 반복하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InlineBoxPlacement {
    pub x: f64,
    pub y: f64,
    pub clearance: f64,
    /// 회피 프레임이 x도 확정했는가. 저장 줄의 수직 끝점과 독립된 소유권이다.
    pub resolved_x: bool,
    /// 저장 TAC 줄이 확정한 다음 흐름 위치(단 상대). 이 경우 x는 기존 표 정렬이 담당한다.
    pub advance_end: Option<f64>,
    /// 원본 개체 줄이 확정한 가로 펜. 없으면 기존 표 정렬을 소비한다.
    /// advance_end가 없으면 가로 소유만 인증하며 y·세로 전진을 덮어쓰지 않는다.
    pub stored_horizontal_pen: Option<f64>,
    /// 수용한 저장 TAC 줄의 기준값과 단 앵커. 뒤 글줄도 같은 쌍을 소비한다.
    pub stored_column_frame: Option<StoredColumnFrame>,
}
crate::storage::clone_copy!(InlineBoxPlacement);

impl InlineBoxPlacement {
    /// 회피 배치나 명시적인 줄 끝은 세로 프레임도 소유한다.
    /// 저장 가로 펜만 인증한 결과는 원본 줄의 세로 배치에 관여하지 않는다.
    pub(crate) fn owns_vertical_frame(&self) -> bool {
        self.stored_horizontal_pen.is_none() || self.advance_end.is_some()
    }
}

/// 가로 구간에서 원자적 inline 상자가 들어갈 첫 줄을 찾는다.
/// 그림 경계에서만 이동하는 LayoutFrame을 사용하며 저장 vpos는 입력받지 않는다.
/// 원래 프레임보다 넓은 상자는 축소하지 않고, 배제 영역이 없는 전폭 줄까지 기다린다.
pub(crate) fn place_inline_box(
    horizontal: Range<f64>,
    top: f64,
    width: f64,
    height: f64,
    alignment: Alignment,
    exclusions: &[FrameExclusion],
    dpi: f64,
) -> Option<InlineBoxPlacement> {
    if exclusions.is_empty()
        || ![horizontal.start, horizontal.end, top, width, height, dpi]
            .iter()
            .all(|v| v.is_finite())
        || horizontal.end <= horizontal.start
        || width <= 0.0
        || height <= 0.0
        || dpi <= 0.0
    {
        return None;
    }
    let hu = |px| super::px_to_hwpunit(px, dpi);
    let base = hu(horizontal.start)..hu(horizontal.end);
    let base_width = base
        .end
        .checked_sub(base.start)
        .filter(|width| *width > 0)?;
    let start = hu(top);
    let band_height = hu(height).max(1);
    // 다른 세로/가로 영역의 그림 때문에 기존 정렬·leading 경로를 대체하지 않는다.
    if !exclusions.iter().any(|e| {
        e.horizontal.start < base.end
            && base.start < e.horizontal.end
            && e.vertical.start < start.saturating_add(band_height)
            && start < e.vertical.end
    }) {
        return None;
    }
    let mut frame = LayoutFrame::new(base.clone(), start, exclusions.to_vec());
    frame.minimum_width = hu(width).max(1).min(base_width);
    let intervals = frame.carve(band_height);
    let lane = match alignment {
        Alignment::Right => intervals.last(),
        _ => intervals.first(),
    }?;
    let left = hwpunit_to_px(lane.start, dpi);
    let right = hwpunit_to_px(lane.end, dpi);
    let x = match alignment {
        Alignment::Right => (right - width).max(left),
        Alignment::Center => (left + (right - left - width) / 2.0).max(left),
        _ => left,
    };
    let y = hwpunit_to_px(frame.top, dpi).max(top);
    Some(InlineBoxPlacement {
        x,
        y,
        clearance: y - top,
        resolved_x: true,
        advance_end: None,
        stored_horizontal_pen: None,
        stored_column_frame: None,
    })
}

/// A paper/page-anchored side-wrap float that can explain a stored body row's
/// missing right-side width.
///
/// Width alone is deliberately insufficient: a same-width object on another
/// vertical band must not make an unrelated paragraph keep stale narrow rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FloatCarveEvidence {
    pub(crate) width: i32,
    pub(crate) vertical: Range<i32>,
}

impl FloatCarveEvidence {
    /// A stored row may use this evidence only when its missing width matches
    /// and at least one of the paragraph's stored vertical bands intersects the
    /// float. A same-width object elsewhere is not an exclusion provenance.
    pub(crate) fn matches_stored_rows(
        &self,
        missing_width: i32,
        rows: &[crate::model::paragraph::LineSeg],
        tolerance: i32,
    ) -> bool {
        (missing_width - self.width).abs() <= tolerance
            && rows.iter().any(|segment| {
                let top = segment.vertical_pos;
                let bottom = top.saturating_add(segment.line_height.max(1));
                top < self.vertical.end && self.vertical.start < bottom
            })
    }
}

/// 균일한 저장 줄 상자의 좁음이 같은 세로 구간의 실제 어울림 개체에서 왔는지 확인한다.
/// 줄 구성과 배치가 함께 소비하며, 개체의 왼쪽·오른쪽 어느 lane도 같은 규칙을 쓴다.
/// 양쪽 inset이나 폭만 같은 다른 세로 구간의 개체는 소유 근거가 아니다.
pub(crate) fn uniform_stored_rows_match_float_carve(
    rows: &[crate::model::paragraph::LineSeg],
    horizontal: Range<i32>,
    evidence: &[FloatCarveEvidence],
    tolerance: i32,
) -> bool {
    let Some(first) = rows.first() else {
        return false;
    };
    rows.iter().all(|segment| {
        segment.column_start == first.column_start && segment.segment_width == first.segment_width
    }) && stored_row_lane_matches_float_carve(first, rows, horizontal, evidence, tolerance)
}

/// 폭이 바뀌는 문단의 한 저장 lane도 같은 문단·개체의 세로 구간 근거를 소비한다.
/// 문단 전체가 같은 lane을 쓰는지는 프레임 재조판의 별도 조건이며 paint의 조건이 아니다.
pub(crate) fn stored_row_lane_matches_float_carve(
    row: &crate::model::paragraph::LineSeg,
    paragraph_rows: &[crate::model::paragraph::LineSeg],
    horizontal: Range<i32>,
    evidence: &[FloatCarveEvidence],
    tolerance: i32,
) -> bool {
    let lane_end = row.column_start.checked_add(row.segment_width);
    let edge_lane = row.segment_width > 0
        && row.column_start >= horizontal.start
        && lane_end.is_some_and(|end| {
            end <= horizontal.end && (row.column_start == horizontal.start || end == horizontal.end)
        });
    let missing = (horizontal.end - horizontal.start).saturating_sub(row.segment_width);
    edge_lane
        && missing > tolerance
        && evidence
            .iter()
            .any(|candidate| candidate.matches_stored_rows(missing, paragraph_rows, tolerance))
}

/// Interpret an HWPUNIT value that may have been stored through a signed field.
pub(crate) fn signed_hwpunit(value: HwpUnit) -> i32 {
    value as i32
}

/// [#7008] 문단의 중첩 표가 **어느 줄에 속하는가** — `para.controls` 와 같은 길이로,
/// 표가 아닌 컨트롤 자리는 `None`.
///
/// 줄 소속을 추측하지 않는다. 저장 `LINE_SEG` 사다리가 있으면 **그 소속을 보존**하고
/// (컨트롤 시작과 줄 시작을 같은 원시 UTF-16 축으로 정규화한다),
/// 사다리가 없는 문단은 `None` 을 돌려 호출자가 재조판 경로로 가게 한다.
///
/// 이 매핑이 있으면 문단 높이는 "줄별 점유 높이의 합" 으로 계산된다 — 같은 줄의 표를
/// 세로로 합산하지 않고, 여러 줄이면 각 줄이 제 몫을 낸다.
pub(crate) fn para_nested_table_line_indices(para: &Paragraph) -> Option<Vec<Option<usize>>> {
    match para_nested_table_line_indices_with_storage(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn para_nested_table_line_indices_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<Option<Vec<Option<usize>>>, S::Error> {
    let Some(lines) = stored_control_line_indices_with_storage(para, storage)? else {
        return Ok(None);
    };
    Ok(Some(
        storage.collect(
            para.controls
                .iter()
                .zip(lines)
                .map(|(ctrl, line)| matches!(ctrl, Control::Table(_)).then_some(line)),
        )?,
    ))
}

/// 저장 줄과 컨트롤은 모두 PARA_TEXT UTF-16 축에서 비교한다.
/// visible character 위치로 투영하면 한 갭 안의 서로 다른 컨트롤 시작이 소실된다.
pub(crate) fn stored_control_line_indices(para: &Paragraph) -> Option<Vec<usize>> {
    match stored_control_line_indices_with_storage(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn stored_control_line_indices_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<Option<Vec<usize>>, S::Error> {
    if para.line_segs.is_empty() || crate::renderer::para_has_no_stored_line_segs(para) {
        return Ok(None);
    }
    Ok(Some(
        storage.collect(
            para.control_utf16_positions_with_storage(storage)?
                .into_iter()
                .map(|pos| {
                    (0..para.line_segs.len())
                        .rfind(|&li| para.line_seg_text_start(li) <= pos)
                        .unwrap_or(0)
                }),
        )?,
    ))
}

/// 측정과 셀 배치가 함께 소비하는 중첩 표의 저장 줄 그룹.
/// 저장 줄이 없으면 TAC의 같은 줄 소속을 가정하지 않고 종전 적층 폴백을 유지한다.
pub(crate) struct NestedTableGroup {
    pub(crate) line: Option<usize>,
    pub(crate) controls: Vec<usize>,
    pub(crate) side_by_side: bool,
}

impl NestedTableGroup {
    /// 앞줄과 뒷줄 사이에 이미 표가 들어 있으면 뒷줄은 표의 시작점이 아니라
    /// 표 바깥 상자의 끝이다. 그 외에는 종전처럼 제어가 속한 줄의 위끝을 쓴다.
    pub(crate) fn top_hu(
        &self,
        paragraphs: &[Paragraph],
        index: usize,
        stored: bool,
    ) -> Option<i32> {
        let line = self.line?;
        let para = paragraphs.get(index)?;
        let saved = para.line_segs.get(line)?.vertical_pos;
        if stored && line == 1 && self.controls.as_slice() == [0] {
            if let [Control::Table(table)] = para.controls.as_slice() {
                if let Some(top) =
                    stored_cell_picture_line_origin_from_top_hu(paragraphs, index, &table.common)
                        .filter(|&top| top > para.line_segs[0].vertical_pos)
                {
                    return Some(
                        top.saturating_add(signed_hwpunit(table.common.vertical_offset).max(0)),
                    );
                }
            }
        }
        Some(saved)
    }
}

/// A saved parent ladder can describe an anchor line without including its
/// block table's physical height. In that case subsequent paragraphs belong
/// after the block, including paragraphs with no visible text. Keep that flow
/// composition separate from page-local saved coordinates.
pub(crate) struct StoredBlockCellFlow {
    pub(crate) paragraph_origins: Vec<f64>,
    pub(crate) origins: Vec<Vec<Option<f64>>>,
    pub(crate) bottom: f64,
    /// 온전한 저장 프레임은 CellUnit 합으로 물리 빈 밴드를 다시 추측하지 않는다.
    pub(crate) closed_before_host: bool,
    /// 표의 원본 바깥 상자와 앞뒤 글줄의 저장 전진이 같은 프레임을 닫는다.
    pub(crate) table_between_text_lines: bool,
}

/// Stored text rows in successive column bands share a cell frame.
/// A new band starts after the preceding occupied line box plus the
/// inter-band space, rather than that line's ordinary trailing line spacing.
/// Object rows, explicit page/column breaks and incomplete saved ladders keep
/// their existing composition and fragment contracts.
pub(crate) struct StoredSingleColumnCellFlow {
    pub(crate) line_origins_hu: Vec<Vec<i32>>,
    pub(crate) content_end_hu: i32,
    line_ends_hu: Vec<Vec<i32>>,
    /// 여러 단으로 나눈 띠에 있는 문단의 단 상자(칸 안쪽 왼쪽부터의 거리, 폭).
    columns_hu: Vec<Option<(i32, i32)>>,
    /// 줄마다 다음 단으로 넘어가는 그림 문단의 줄별 단 상자. 다른 문단은 비어 있다.
    line_columns_hu: Vec<Vec<(i32, i32)>>,
}

impl StoredSingleColumnCellFlow {
    /// 줄 순서로 센 세로 전진. 둘째 단의 줄은 앞 단이 이미 차지한 높이를 다시 세지 않는다.
    pub(crate) fn line_advances_hu(&self) -> Vec<(usize, usize, i32)> {
        let lines: Vec<_> = self
            .line_origins_hu
            .iter()
            .zip(&self.line_ends_hu)
            .enumerate()
            .flat_map(|(pi, (tops, ends))| {
                tops.iter()
                    .zip(ends)
                    .enumerate()
                    .map(move |(li, (&top, &end))| (pi, li, top, end))
            })
            .collect();
        let mut covered = 0;
        lines
            .iter()
            .enumerate()
            .map(|(index, &(pi, li, top, end))| {
                let reach = match lines.get(index + 1) {
                    None => self.content_end_hu,
                    Some(next) if next.2 > top => next.2,
                    Some(_) => end,
                };
                let advance = (reach - covered).max(0);
                covered += advance;
                (pi, li, advance)
            })
            .collect()
    }

    /// 줄마다 다음 단으로 넘어가는 그림 문단에서 그 줄이 놓이는 단의 가로 상자.
    ///
    /// 그림은 단보다 넓어도 줄이지 않으므로 문단 상자([`Self::column_area`])는 칸 안쪽 전체로 두고
    /// 줄의 시작 자리만 이 상자로 정한다(문서 #848 51쪽: 단 폭 19472에 그림 폭 19903).
    pub(crate) fn line_area(
        &self,
        paragraph: usize,
        line: usize,
        inner: &LayoutRect,
        dpi: f64,
    ) -> Option<LayoutRect> {
        let &(x, width) = self.line_columns_hu.get(paragraph)?.get(line)?;
        Some(LayoutRect {
            x: inner.x + hwpunit_to_px(x, dpi),
            width: hwpunit_to_px(width, dpi),
            ..*inner
        })
    }

    /// 문단이 놓이는 단의 가로 상자. 한 단인 띠는 칸 안쪽 전체를 그대로 쓴다.
    pub(crate) fn column_area(&self, paragraph: usize, inner: &LayoutRect, dpi: f64) -> LayoutRect {
        match self.columns_hu.get(paragraph).copied().flatten() {
            Some((x, width)) => LayoutRect {
                x: inner.x + hwpunit_to_px(x, dpi),
                width: hwpunit_to_px(width, dpi),
                ..*inner
            },
            None => *inner,
        }
    }
}

/// 띠 하나의 단 모양과 지금 채우는 단.
struct StoredCellBand {
    first_paragraph: usize,
    spacing_hu: i32,
    columns: u16,
    column: u16,
}

/// 글자처럼 취급한 그림만 한 줄에 하나씩 놓은 문단인가. 단 정의는 줄을 차지하지 않는다.
fn stored_picture_per_line(para: &Paragraph) -> bool {
    let mut line = 0;
    para.text.is_empty()
        && para
            .controls
            .iter()
            .enumerate()
            .all(|(index, control)| match control {
                Control::ColumnDef(_) => true,
                Control::Picture(picture) if picture.common.treat_as_char => {
                    line += 1;
                    super::layout::control_line_seg_index(para, index) == Some(line - 1)
                }
                _ => false,
            })
        && line > 1
        && line == para.line_segs.len()
}

/// 글자처럼 취급한 도형이 제 저장 줄 안에 드는가. 그런 도형은 글자처럼 줄을 따라 옮겨질 뿐이다
/// (문서 #812 4쪽: 2단 목록의 줄마다 글머리 원이 하나씩 있다).
fn stored_line_holds_inline_shape(para: &Paragraph, control: usize) -> bool {
    let Some(Control::Shape(shape)) = para.controls.get(control) else {
        return false;
    };
    let common = shape.common();
    common.treat_as_char
        && super::layout::control_line_seg_index(para, control)
            .and_then(|line| para.line_segs.get(line))
            .is_some_and(|line| {
                i64::from(common.height)
                    + i64::from(common.margin.top)
                    + i64::from(common.margin.bottom)
                    <= i64::from(line.line_height)
            })
}

pub(crate) fn stored_single_column_cell_flow(
    paragraphs: &[Paragraph],
    section_column_spacing_hu: i32,
) -> Option<StoredSingleColumnCellFlow> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let definitions = || {
        paragraphs.iter().flat_map(|para| {
            para.controls.iter().filter_map(|control| match control {
                Control::ColumnDef(columns) => Some(columns),
                _ => None,
            })
        })
    };
    let multi_column = definitions().any(|columns| columns.column_count > 1);
    if section_column_spacing_hu < 0
        || !(multi_column
            || paragraphs.iter().skip(1).any(|para| {
                para.controls
                    .iter()
                    .any(|control| matches!(control, Control::ColumnDef(_)))
            }))
    {
        return None;
    }
    // 칸은 구역의 단을 물려받지 않는다. 단 정의가 없는 첫 띠는 간격 없는 한 단이다.
    let mut band = StoredCellBand {
        first_paragraph: 0,
        spacing_hu: 0,
        columns: 1,
        column: 0,
    };
    let mut paragraph_columns = Vec::with_capacity(paragraphs.len());
    let mut columns_hu = vec![None; paragraphs.len()];
    let mut line_columns: Vec<Vec<u16>> = Vec::with_capacity(paragraphs.len());
    let mut line_columns_hu = vec![Vec::new(); paragraphs.len()];
    let mut band_origin = 0_i64;
    let mut occupied_end = 0_i64;
    let mut previous_top = None;
    let mut has_transition = false;
    let mut origins = Vec::with_capacity(paragraphs.len());
    let mut ends = Vec::with_capacity(paragraphs.len());
    for (pi, para) in paragraphs.iter().enumerate() {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.stored_rows_include_hidden_guide()
            || para.line_segs.is_empty()
            || !matches!(
                para.column_type,
                ColumnBreakType::None | ColumnBreakType::MultiColumn
            )
        {
            return None;
        }
        let positions = para.control_utf16_positions();
        let pictures_per_line = multi_column && stored_picture_per_line(para);
        let mut defines_band = None;
        for (ci, control) in para.controls.iter().enumerate() {
            // 값이 문단의 실제 글자로 저장된 누름틀은 별도 줄 상자를 차지하지 않는다.
            // 빈 필드, 개체를 감싼 필드, 숨긴 안내문까지 담은 저장 줄(#9005)은 제외한다.
            if matches!(control, Control::Field(field)
                if field.field_type == crate::model::control::FieldType::ClickHere)
                && para.field_ranges.iter().any(|range| {
                    range.control_idx == ci
                        && range.start_char_idx < range.end_char_idx
                        && range.inner_slot_count == 0
                })
            {
                continue;
            }
            if pictures_per_line && matches!(control, Control::Picture(_)) {
                continue;
            }
            if multi_column && stored_line_holds_inline_shape(para, ci) {
                continue;
            }
            let Control::ColumnDef(columns) = control else {
                return None;
            };
            if defines_band.is_some()
                || columns.column_count == 0
                || (columns.column_count > 1 && !columns.same_width)
                || positions.get(ci).copied() != Some(0)
            {
                return None;
            }
            defines_band = Some(columns);
        }
        if let Some(columns) = defines_band {
            let spacing_hu = i32::from(columns.spacing);
            if multi_column && spacing_hu < 0 {
                return None;
            }
            if pi > 0 {
                // 단 수가 바뀌는 띠 사이는 앞뒤 띠의 단 간격을 절반씩 더한 만큼 벌어진다
                // (문서 #862 96쪽: 1단 0·2단 2268·1단 0, 한/글 2020 Print 의 띠 사이 1134).
                let gap = if multi_column {
                    (band.spacing_hu + spacing_hu) / 2
                } else {
                    section_column_spacing_hu
                };
                close_stored_cell_band(
                    &band,
                    paragraphs,
                    &paragraph_columns,
                    &line_columns,
                    &mut columns_hu,
                    &mut line_columns_hu,
                )?;
                band_origin = occupied_end.checked_add(i64::from(gap))?;
                has_transition = true;
            }
            band = StoredCellBand {
                first_paragraph: pi,
                spacing_hu,
                columns: columns.column_count,
                column: 0,
            };
        }
        let mut lines = Vec::with_capacity(para.line_segs.len());
        let mut line_ends = Vec::with_capacity(para.line_segs.len());
        let mut picture_columns = Vec::new();
        for (li, line) in para.line_segs.iter().enumerate() {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.vertical_pos < 0
                || line.line_height <= 0
            {
                return None;
            }
            let top = band_origin.checked_add(i64::from(line.vertical_pos))?;
            if previous_top.is_some_and(|previous| top <= previous) {
                // 다음 단은 문단 경계나 그림 한 장짜리 줄 사이에서 띠의 시작 높이로 되돌아간다
                // (문서 #848 51쪽: 한 문단의 그림 두 줄이 모두 0, 한/글 2020 Print 는 나란히 그린다).
                if (li > 0 && !pictures_per_line)
                    || line.vertical_pos != 0
                    || band.column + 1 >= band.columns
                {
                    return None;
                }
                band.column += 1;
                has_transition |= li > 0;
            }
            if pictures_per_line {
                picture_columns.push(band.column);
            }
            let end = top.checked_add(i64::from(line.line_height))?;
            occupied_end = occupied_end.max(end);
            previous_top = Some(top);
            lines.push(i32::try_from(top).ok()?);
            line_ends.push(i32::try_from(end).ok()?);
        }
        paragraph_columns.push(band.column);
        line_columns.push(picture_columns);
        origins.push(lines);
        ends.push(line_ends);
    }
    // 첫 문단부터 여러 단인 칸은 띠가 바뀌지 않아도 저장 줄이 다음 단으로 넘어간다
    // (문서 이슈 #137 6쪽: 2단 목록 하나가 칸 전체를 채운다).
    if !has_transition && paragraph_columns.iter().all(|&column| column == 0) {
        return None;
    }
    close_stored_cell_band(
        &band,
        paragraphs,
        &paragraph_columns,
        &line_columns,
        &mut columns_hu,
        &mut line_columns_hu,
    )?;
    Some(StoredSingleColumnCellFlow {
        line_origins_hu: origins,
        content_end_hu: i32::try_from(occupied_end).ok()?,
        line_ends_hu: ends,
        columns_hu,
        line_columns_hu,
    })
}

/// 여러 단 띠가 끝나면 저장 줄이 쓴 단 폭과 단 간격으로 각 문단의 단 상자를 정한다.
fn close_stored_cell_band(
    band: &StoredCellBand,
    paragraphs: &[Paragraph],
    paragraph_columns: &[u16],
    line_columns: &[Vec<u16>],
    columns_hu: &mut [Option<(i32, i32)>],
    line_columns_hu: &mut [Vec<(i32, i32)>],
) -> Option<()> {
    if band.columns <= 1 {
        return Some(());
    }
    let members = band.first_paragraph..paragraph_columns.len();
    let width = paragraphs[members.clone()]
        .iter()
        .flat_map(|para| &para.line_segs)
        .map(|line| line.column_start.saturating_add(line.segment_width))
        .max()
        .filter(|&width| width > 0)?;
    let pitch = width.checked_add(band.spacing_hu)?;
    let column_box = |column: u16| Some((i32::from(column).checked_mul(pitch)?, width));
    for index in members {
        if line_columns[index].is_empty() {
            columns_hu[index] = Some(column_box(paragraph_columns[index])?);
        } else {
            line_columns_hu[index] = line_columns[index]
                .iter()
                .map(|&column| column_box(column))
                .collect::<Option<_>>()?;
        }
    }
    Some(())
}

pub(crate) fn stored_block_cell_flow(
    paragraphs: &[Paragraph],
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
    mut table_height: impl FnMut(&Table) -> f64,
) -> Option<StoredBlockCellFlow> {
    match stored_block_cell_flow_with_storage(
        paragraphs,
        styles,
        dpi,
        |table| Ok(table_height(table)),
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// 앞의 빈 줄 전진이 마지막 표 앵커를 정확히 닫으면, 문단과 함께 흐르는
/// 비겹침 표가 위로 돌아갈 별도의 저장 슬롯은 없다. 이때 폭 없는 앵커와
/// 중첩 표는 같은 흐름 원점을 쓴다. 표 앞에 실제 내용이나 이웃 개체가
/// 있거나 저장 줄이 끊겼다면 부호 있는 기존 앵커 배치가 판단한다.
fn terminal_table_shares_empty_host(paragraphs: &[Paragraph]) -> bool {
    let Some((last, prefix)) = paragraphs.split_last() else {
        return false;
    };
    let [Control::Table(table)] = last.controls.as_slice() else {
        return false;
    };
    if !table.common.flow_with_text
        || table.common.allow_overlap
        || prefix.is_empty()
        || prefix.iter().any(|p| !p.controls.is_empty())
        || !matches!(last.line_segs.as_slice(), [line] if line.segment_width == 0)
    {
        return false;
    }
    let mut origin = 0_i64;
    for para in paragraphs {
        let [line] = para.line_segs.as_slice() else {
            return false;
        };
        if !para.text.is_empty()
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || line.line_height <= 0
            || i64::from(line.vertical_pos) != origin
        {
            return false;
        }
        origin += i64::from(line.line_height) + i64::from(line.line_spacing);
    }
    true
}

pub(crate) fn stored_block_cell_flow_with_storage<S: crate::storage::Storage>(
    paragraphs: &[Paragraph],
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
    mut table_height: impl FnMut(&Table) -> Result<f64, S::Error>,
    storage: &S,
) -> Result<Option<StoredBlockCellFlow>, S::Error> {
    // Mixed inline/wrapping/absolute objects have their own line composition.
    // This plan covers saved text lines and empty hosts of paragraph-relative
    // block tables. NO_LS and collapsed ladders retain their existing paths.
    if !super::cell_vpos_ladder_is_intact(paragraphs)
        || paragraphs.iter().any(|p| {
            p.stored_text_partition_is_dirty()
                || p.cell_format_vpos_dirty
                || p.line_segs.is_empty()
                || p.line_segs.iter().any(|s| {
                    s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                })
                || p.controls.iter().any(|c| match c {
                    Control::Table(t) => {
                        !p.text.trim().is_empty()
                            // Only a single object anchor line is replaced by
                            // this block. Other host lines need line-level
                            // text/object composition, not paragraph omission.
                            || p.line_segs.len() != 1
                            || t.common.treat_as_char
                            || t.common.text_wrap != TextWrap::TopAndBottom
                            || t.common.vert_rel_to != VertRelTo::Para
                            || t.common.vert_align != VertAlign::Top
                            || (signed_hwpunit(t.common.vertical_offset) < 0
                                && !terminal_table_shares_empty_host(paragraphs))
                            || t.caption.is_some()
                    }
                    Control::Field(_) => false,
                    // A single-column definition sets the host context and
                    // owns no additional line or object box.
                    Control::ColumnDef(columns) => columns.column_count > 1,
                    _ => true,
                })
        })
    {
        return Ok(None);
    }
    let mut heights: Vec<Vec<f64>> = storage.vec(paragraphs.len())?;
    let mut unabsorbed_block = false;
    for (pi, para) in paragraphs.iter().enumerate() {
        let h: Vec<f64> = storage.try_collect(para.controls.iter().map(|c| match c {
            Control::Table(t) => table_height(t),
            _ => Ok(0.0),
        }))?;
        let block_height: f64 = nested_table_groups_with_storage(para, false, storage)?
            .iter()
            .map(|group| nested_group_occupied_height(para, group, &h, 0.0, dpi))
            .sum();
        if block_height > 0.0 {
            // 표 뒤에 있는 저장 호스트 줄은 뒤 줄까지의 간격에 표 높이를 다시 담지
            // 않는다. 앞 줄 끝·표 바깥 상자·호스트·뒤 줄이 같은 프레임을 닫으면
            // 짧은 뒤 간격은 저장 정보 누락의 근거가 아니다. 실제 배치와 같은
            // 원본 프레임을 대조해 완전한 저장 사다리를 합산 흐름으로 바꾸지 않는다.
            let before_host_frame = para.controls.iter().enumerate().any(|(ci, control)| {
                let Control::Table(table) = control else {
                    return false;
                };
                if stored_closed_cell_frame::stored_table_between_text_lines(
                    paragraphs, pi, table, styles, dpi,
                )
                .is_some()
                {
                    return true;
                }
                let body = h[ci]
                    - hwpunit_to_px(
                        i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
                        dpi,
                    );
                stored_nested_before_host::stored_table_before_host_frame(
                    paragraphs, pi, table, ci, 0.0, body, styles, dpi,
                )
                .is_some()
            });
            if before_host_frame {
                storage.push(&mut heights, h)?;
                continue;
            }
            if let Some(next) = paragraphs.get(pi + 1) {
                let saved_gap = hwpunit_to_px(
                    next.line_segs[0]
                        .vertical_pos
                        .saturating_sub(para.line_segs[0].vertical_pos),
                    dpi,
                );
                // 표는 호스트 줄이 아니라 문단 윗변에서 시작한다. 표 상자가 다음 저장 줄에서
                // 닫히면 줄 앞 간격도 표가 차지한 간격이다(문서 #788 41쪽).
                let saved_gap = if super::cell_paragraph_spacing::stored_float_from_paragraph_top_ends_at_successor(
                    paragraphs, pi + 1, styles, dpi,
                ) {
                    saved_gap
                        + styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before)
                } else {
                    saved_gap
                };
                // The successor is not positioned after the physical block.
                // Its stored coordinate cannot be the complete parent extent.
                // 같은 높이를 행별로 더한 끝자리 오차는 저장 정보 누락이 아니다.
                unabsorbed_block |= saved_gap + 0.5 * dpi / 7200.0 < block_height;
            } else {
                // The last host has no successor that can witness the block's
                // extent. Its saved anchor line can be shorter than the block;
                // both begin at the same paragraph origin, rather than stacking
                // the anchor line before the table.
                unabsorbed_block |=
                    hwpunit_to_px(para.line_segs[0].line_height, dpi) < block_height;
            }
        }
        storage.push(&mut heights, h)?;
    }
    if !unabsorbed_block {
        // 호스트 앞에서 닫힌 표는 저장 위치를 재사용할 수 있다. 이 결과를
        // 반환하지 않으면 fallback이 호스트 아래에 같은 표 높이를 다시 더한다.
        return Ok(stored_closed_cell_frame::closed_before_host_flow(
            paragraphs, styles, &heights, dpi,
        ));
    }
    let mut result = StoredBlockCellFlow {
        paragraph_origins: storage.vec(paragraphs.len())?,
        origins: {
            let mut origins = storage.vec(paragraphs.len())?;
            for p in paragraphs {
                origins.push(storage.filled(p.controls.len(), None)?);
            }
            origins
        },
        bottom: 0.0,
        closed_before_host: false,
        table_between_text_lines: false,
    };
    // [#11059] 폭 0 줄이 문단 앞 간격과 정확히 같은 자리에서 표에 흡수되면
    // 그 줄의 위치를 표의 원점과 칸 점유 높이에 더하지 않는다. 독립 글줄,
    // 앞 간격보다 아래에 저장한 줄과 실제 표의 세로 오프셋은 그대로 둔다.
    let first = &paragraphs[0];
    let top = first.line_segs[0].vertical_pos;
    let absorbed = top > 0
        && first.line_segs[0].segment_width == 0
        && matches!(first.controls.as_slice(), [Control::Table(t)]
            if t.common.flow_with_text
                && crate::renderer::empty_host_line_absorbed_by_topbottom_float(first, &t.common))
        && styles
            .para_styles
            .get(first.para_shape_id as usize)
            .is_some_and(|style| super::px_to_hwpunit(style.spacing_before, dpi) == top);
    let mut cursor = hwpunit_to_px(if absorbed { 0 } else { top }, dpi);
    for (pi, para) in paragraphs.iter().enumerate() {
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let has_block = para.controls.iter().any(|c| matches!(c, Control::Table(_)));
        let before = if has_block {
            0.0
        } else {
            super::cell_paragraph_spacing_before(para, pi, style.map_or(0.0, |s| s.spacing_before))
        };
        cursor += before;
        storage.push(&mut result.paragraph_origins, cursor)?;
        if has_block {
            for group in nested_table_groups_with_storage(para, false, storage)? {
                let group_top = cursor;
                let mut advance = 0.0_f64;
                for ci in group.controls {
                    let Control::Table(table) = &para.controls[ci] else {
                        continue;
                    };
                    // Table origins exclude its top margin; the occupied span
                    // includes both outer margins and the explicit lead.
                    let lead =
                        super::layout::table_layout::para_relative_float_table_lead(table, dpi);
                    result.origins[pi][ci] =
                        Some(group_top + if group.side_by_side { 0.0 } else { advance });
                    advance = if group.side_by_side {
                        advance.max(lead + heights[pi][ci])
                    } else {
                        advance + lead + heights[pi][ci]
                    };
                }
                cursor += advance;
            }
            for (ci, control) in para.controls.iter().enumerate() {
                if let Control::Table(table) = control {
                    if let Some(advance) =
                        trailing_whitespace_line_in_flow_hu(paragraphs, pi, table, ci)
                    {
                        cursor += hwpunit_to_px(advance, dpi);
                    }
                }
            }
        } else {
            for (li, seg) in para.line_segs.iter().enumerate() {
                if super::height_measurer::stored_seg_is_row_fragment(para, li) {
                    continue;
                }
                cursor += hwpunit_to_px(seg.line_height, dpi);
                if pi + 1 != paragraphs.len() || li + 1 != para.line_segs.len() {
                    cursor += hwpunit_to_px(seg.line_spacing, dpi);
                }
            }
        }
        if pi + 1 < paragraphs.len() {
            cursor += style.map_or(0.0, |s| s.spacing_after);
        }
        result.bottom = cursor;
    }
    Ok(Some(result))
}

/// 쪽·종이 기준 글 앞으로/글 뒤로 표. 줄 흐름을 밀지 않고 칸 밖 좌표계에 놓인다.
pub(crate) fn nested_table_is_page_anchored_non_flow(table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(
            table.common.text_wrap,
            TextWrap::BehindText | TextWrap::InFrontOfText
        )
        && matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
}

/// 저장 줄 없는 문단의 글자처럼 취급 표 바깥 여백 중 줄 상자가 담지 못한 몫(px).
///
/// 글자 있는 host 의 조성 줄은 `표 높이 + 바깥 여백` 으로 발행되고, 글자 없는 host 줄
/// (`tac_table_host_line_metrics`)은 표 높이만 싣는다. 표 점유 상자에서 가장 큰 줄 높이를
/// 뺀 부족분(0..=여백)만 쪽 예산에 더한다.
pub(crate) fn tac_table_outer_margin_shortfall_px(
    para: &Paragraph,
    tallest_line_px: f64,
    dpi: f64,
) -> f64 {
    para.controls
        .iter()
        .filter_map(|ctrl| match ctrl {
            Control::Table(t) if t.common.treat_as_char => {
                let margins = crate::renderer::hwpunit_to_px(
                    i32::from(t.common.margin.top) + i32::from(t.common.margin.bottom),
                    dpi,
                );
                let occupied =
                    crate::renderer::hwpunit_to_px(t.common.height as i32, dpi) + margins;
                Some((occupied - tallest_line_px).clamp(0.0, margins))
            }
            _ => None,
        })
        .fold(0.0f64, f64::max)
}

/// 문단 기준 글 앞/뒤 표는 같은 앵커에 겹치는 개체이며 별도의 흐름 띠가 아니다.
/// HWP5의 직인 표와 HWPX의 배경 표 모두 이 계약을 소비한다. TAC는 글줄에 참여한다.
pub(crate) fn nested_table_is_overlay(table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(
            table.common.text_wrap,
            TextWrap::BehindText | TextWrap::InFrontOfText
        )
        && table.common.vert_rel_to == VertRelTo::Para
        && matches!(
            table.common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para
        )
}

/// [#8648] 칸 안의 글 앞/뒤 표 가운데 쪽·종이 기준으로 놓이는 표다. 글 앞/뒤 배치는 글줄을
/// 밀지 않으므로 칸의 흐름 높이에 쌓이지 않고, 세로 위치도 칸이 아니라 쪽에서 정해지므로
/// 칸 내용의 시각 하단도 늘리지 않는다. 결재문서 발신명의 상자 안의 쪽 기준 빈 직인
/// 칸(7226HU)이 같은 줄의 글자처럼 취급 표(7593HU) 아래로 쌓여 상자가 선언 9513HU 보다
/// 커지고, 쪽 아래 정렬이 상자를 그만큼 위로 올렸다.
pub(crate) fn nested_table_is_page_overlay(table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(
            table.common.text_wrap,
            TextWrap::BehindText | TextWrap::InFrontOfText
        )
        && table.common.vert_rel_to != VertRelTo::Para
}

/// A detached overlay contributes its frame to the owning cell independently of
/// its host line. Stored hosts must identify that line in the original ladder.
pub(crate) fn nested_table_takes_no_flow(
    cell: &crate::model::table::Cell,
    para_idx: usize,
    table: &Table,
) -> bool {
    let host = &cell.paragraphs[para_idx];
    (nested_table_is_overlay(table) || nested_table_is_page_overlay(table))
        && (crate::renderer::para_has_no_stored_line_segs(host)
            || (cell.paragraphs.len() == 1 && single_stored_overlay_anchor(host))
            || stored_overlay_host_flow_line(host, cell.paragraphs.get(para_idx + 1)).is_some()
            || stored_inline_table_line_excludes_overlay(host, cell.paragraphs.get(para_idx + 1))
            || stored_band_host_line_excludes_overlay(host, cell.paragraphs.get(para_idx + 1)))
}

/// 자리차지 띠와 글 앞/뒤 표가 같은 빈 문단에 있고, 다음 문단이 호스트 줄 끝에서 시작하는가.
/// 이때 띠는 다음 저장 조각으로 넘어가고, 띠에 겹쳐 놓인 표는 흐름을 전진시키지 않는다.
/// docs#897 30쪽 칸: 차트(11415HU)와 축 이름표(오프셋 10602HU)를 가진 문단의 저장 줄
/// 62466 + 1400 + 632 = 다음 문단 64498.
fn stored_band_host_line_excludes_overlay(host: &Paragraph, successor: Option<&Paragraph>) -> bool {
    let (Some(line), Some([next])) = (
        stored_empty_flow_line(host),
        successor
            .filter(|next| next.column_type == crate::model::paragraph::ColumnBreakType::None)
            .and_then(stored_empty_lines),
    ) else {
        return false;
    };
    deferred_picture_band_height(host, crate::renderer::DEFAULT_DPI).is_some()
        && i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing)
            == i64::from(next.vertical_pos)
}

/// 글자처럼 취급 표 하나와 글 앞/뒤 표가 같은 빈 문단에 있고, 저장 줄 하나가 글자처럼 취급
/// 표의 바깥 상자와 같으며 다음 문단이 그 줄 끝에서 시작하는가. 이때 글 앞/뒤 표는 줄 높이에
/// 들어 있지 않다(10416119 별지 13호: 이름 표와 그 위의 직인 표가 모두 4895HU, 저장 줄 5175HU).
fn stored_inline_table_line_excludes_overlay(
    host: &Paragraph,
    successor: Option<&Paragraph>,
) -> bool {
    let (Some(line), Some(next)) = (
        stored_empty_flow_line(host),
        successor.and_then(|next| {
            stored_empty_flow_line(next)
                .filter(|_| next.column_type == crate::model::paragraph::ColumnBreakType::None)
        }),
    ) else {
        return false;
    };
    let mut inline = None;
    for control in &host.controls {
        match control {
            Control::Table(table) if table.common.treat_as_char && inline.is_none() => {
                inline = Some(table);
            }
            Control::Table(table)
                if nested_table_is_overlay(table) || nested_table_is_page_overlay(table) => {}
            _ => return false,
        }
    }
    let Some(inline) = inline.filter(|table| table.caption.is_none()) else {
        return false;
    };
    let outer = i64::from(inline.common.height)
        + i64::from(inline.outer_margin_top)
        + i64::from(inline.outer_margin_bottom);
    i64::from(line.line_height) == outer
        && i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing)
            == i64::from(next.vertical_pos)
}

pub(crate) fn cell_contains_detached_paragraph_table(cell: &crate::model::table::Cell) -> bool {
    cell.paragraphs.iter().enumerate().any(|(pi, paragraph)| {
        paragraph.controls.iter().any(|control| {
            matches!(control, Control::Table(child)
                if nested_table_is_overlay(child) && nested_table_takes_no_flow(cell, pi, child))
        })
    })
}

fn stored_empty_flow_lines(para: &Paragraph) -> Option<&[crate::model::paragraph::LineSeg]> {
    stored_empty_lines(para).filter(|lines| lines.iter().all(|line| line.segment_width > 0))
}

/// 빈 문단의 유효한 저장 줄이다. 칸 폭을 모두 차지하는 자리차지 개체의 호스트 줄은 글자가 놓일
/// 폭이 없어 폭 0 으로 저장되지만, 그 줄의 세로 시작 위치는 앞 줄을 닫는 증거로 유효하다.
fn stored_empty_lines(para: &Paragraph) -> Option<&[crate::model::paragraph::LineSeg]> {
    use crate::model::paragraph::LineSeg;
    if para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return None;
    }
    let lines = para.line_segs.as_slice();
    (!lines.is_empty()
        && lines.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && line.text_height > 0
                && line.text_height <= line.line_height
                && line.baseline_distance >= 0
                && line.baseline_distance <= line.line_height
                && line.line_spacing >= 0
                && line.segment_width >= 0
        }))
    .then_some(lines)
}

fn stored_empty_flow_line(para: &Paragraph) -> Option<&crate::model::paragraph::LineSeg> {
    let [line] = stored_empty_flow_lines(para)? else {
        return None;
    };
    Some(line)
}

/// 칸의 유일한 문단이 글 앞/뒤 개체의 앵커이고, 실제 저장 줄의 높이가 글자 높이일 때
/// 그 줄에는 개체의 높이가 들어 있지 않다. 다음 저장 줄이 없는 마지막 문단의 경우다.
pub(super) fn single_stored_overlay_anchor(para: &Paragraph) -> bool {
    !para.controls.is_empty()
        && crate::renderer::empty_host_controls_are_flow_neutral(para)
        && stored_empty_flow_line(para).is_some_and(|line| line.line_height == line.text_height)
}

/// 비자리차지 부동 개체나 표지는 호스트의 저장 글줄을 지우지 않는다.
/// 다음 독립 저장 줄이 줄 상자와 후행 간격을 정확히 닫아야 한다.
/// 개체 높이나 쪽 제한 속성은 호스트 줄의 소유 근거가 아니다.
pub(crate) fn stored_overlay_host_flow_line<'a>(
    para: &'a Paragraph,
    successor: Option<&Paragraph>,
) -> Option<&'a crate::model::paragraph::LineSeg> {
    if para.controls.is_empty() || !crate::renderer::empty_host_controls_are_flow_neutral(para) {
        return None;
    }
    let line = stored_empty_flow_line(para)?;
    let successor = successor?;
    if successor.column_type != crate::model::paragraph::ColumnBreakType::None {
        return None;
    }
    let [next] = stored_empty_lines(successor)? else {
        return None;
    };
    let end = line
        .vertical_pos
        .checked_add(line.line_height)?
        .checked_add(line.line_spacing)?;
    (end == next.vertical_pos).then_some(line)
}

/// 쪽·종이 기준 자리차지 표는 흐름 좌표와 무관하게 놓인다. 호스트의 마지막 저장 줄이
/// 다음 문단의 첫 저장 줄을 줄 상자와 뒤 간격으로 정확히 닫으면, 그 표는 둘 사이 흐름을
/// 밀지 않았고 뒤 저장 줄은 쪽 원점 축의 좌표 그대로다(#10548: 쪽 아래 기관 표를 얹은 빈
/// 앵커 줄 vpos 0·lh 1200·ls 720 → 다음 문단 vpos 1920). 표가 줄 사이를 밀었다면 다음
/// 저장 줄은 그 띠 아래로 내려가 등식이 깨진다.
pub(crate) fn stored_page_topbottom_table_keeps_ladder(
    para: &Paragraph,
    table: &Table,
    successor: Option<&Paragraph>,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let common = &table.common;
    let valid = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.is_empty()
            && p.line_segs.iter().all(|line| {
                line.line_height > 0 && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
    };
    let Some(successor) = successor else {
        return false;
    };
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
        || successor.column_type != crate::model::paragraph::ColumnBreakType::None
        || !valid(para)
        || !valid(successor)
    {
        return false;
    }
    let (Some(last), Some(next)) = (para.line_segs.last(), successor.line_segs.first()) else {
        return false;
    };
    last.vertical_pos
        .checked_add(last.line_height)
        .and_then(|end| end.checked_add(last.line_spacing))
        == Some(next.vertical_pos)
}

/// Empty source lines after a floating table remain real flow when the original
/// source ladder is continuous. A guide without this independent closure keeps
/// the existing non-flow treatment; edited and synthetic inputs cannot certify it.
pub(crate) fn stored_overlay_guide_owns_flow(paragraphs: &[Paragraph], index: usize) -> bool {
    let Some(current) = paragraphs.get(index) else {
        return false;
    };
    if !current.controls.is_empty()
        || current.column_type != crate::model::paragraph::ColumnBreakType::None
        || stored_empty_flow_line(current).is_none()
    {
        return false;
    }
    let Some(owner) = (0..index).rev().find(|&previous| {
        !paragraphs[previous].controls.is_empty()
            || para_has_non_whitespace_text(&paragraphs[previous])
    }) else {
        return false;
    };
    if stored_overlay_host_flow_line(&paragraphs[owner], paragraphs.get(owner + 1)).is_none() {
        return false;
    }
    for cursor in owner + 1..=index {
        let previous = stored_empty_flow_line(&paragraphs[cursor - 1]);
        let next = stored_empty_flow_line(&paragraphs[cursor]);
        let (Some(previous), Some(next)) = (previous, next) else {
            return false;
        };
        if paragraphs[cursor].column_type != crate::model::paragraph::ColumnBreakType::None
            || previous
                .vertical_pos
                .checked_add(previous.line_height)
                .and_then(|end| end.checked_add(previous.line_spacing))
                != Some(next.vertical_pos)
        {
            return false;
        }
    }
    true
}

/// The paragraph origin precedes its leading space. Overlay offsets are signed,
/// and the supplied height already contains both outer margins. Measurement and
/// painting consume this same outer frame, independently of cursor advance.
pub(crate) fn nested_overlay_outer_frame(
    para: &Paragraph,
    control_index: usize,
    table: &Table,
    paragraph_origin: f64,
    outer_height: f64,
    dpi: f64,
) -> Option<Range<f64>> {
    if !nested_table_is_overlay(table)
        || !matches!(table.common.vert_align, VertAlign::Top)
        || !paragraph_origin.is_finite()
        || !outer_height.is_finite()
        || outer_height < 0.0
    {
        return None;
    }
    let anchor_offset = stored_in_front_table_anchor_offset(para, control_index, table);
    let top = paragraph_origin
        + hwpunit_to_px(
            anchor_offset.saturating_add(nested_overlay_vertical_offset_hu(table)),
            dpi,
        );
    Some(top..top + outer_height)
}

/// A saved foreground table following a trailing blank reservation belongs to
/// that control's last stored line. The offset is relative to the line, so it
/// does not move the preceding text or add a separate flow band (#8179).
fn stored_in_front_table_anchor_offset(
    para: &Paragraph,
    control_index: usize,
    table: &Table,
) -> i32 {
    let common = &table.common;
    if common.text_wrap != TextWrap::InFrontOfText
        || common.horz_rel_to != HorzRelTo::Para
        || common.horz_align != HorzAlign::Left
        || !common.flow_with_text
        || common.allow_overlap
        || signed_hwpunit(common.vertical_offset) > 0
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !para.text.ends_with(' ')
        || para.line_segs.len() < 2
        || para
            .line_segs
            .iter()
            .any(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return 0;
    }
    let last_index = para.line_segs.len() - 1;
    if crate::renderer::layout::control_line_seg_index(para, control_index) != Some(last_index)
        || para.control_text_positions().get(control_index).copied()
            != Some(para.text.chars().count())
    {
        return 0;
    }
    para.line_segs[last_index]
        .vertical_pos
        .saturating_sub(para.line_segs[0].vertical_pos)
        .max(0)
}

/// 칸 안 문단 기준 글 앞/뒤 표의 세로 오프셋. '쪽 영역 안으로 제한'(`flow_with_text`)이
/// 켜진 표의 음수 오프셋은 문단 원점 위로 올라가지 않는다 — 칸 안 어울림 개체의
/// [`cell_wrap_vertical_offset_hu`] 와 같은 규칙이다. 웹한글기안기 인쇄에서 칸 첫 문단의
/// 표(-10385 HU)는 칸 위끝에, 열한째 문단의 표(-6000 HU)는 그 문단 줄 위끝에 놓인다.
/// 제한이 꺼진 표는 저장 오프셋 그대로다.
pub(crate) fn nested_overlay_vertical_offset_hu(table: &Table) -> i32 {
    let offset = signed_hwpunit(table.common.vertical_offset);
    if table.common.flow_with_text {
        offset.max(0)
    } else {
        offset
    }
}

/// Original stored cell positions describe the first line, after leading space.
/// Reflow has no stored line origin to subtract from. The first cell paragraph
/// uses the same saved-leading-space result as text measurement and painting.
pub(crate) fn nested_overlay_stored_line_lead(
    para: &Paragraph,
    para_index: usize,
    spacing_before: f64,
    dpi: f64,
) -> f64 {
    if crate::renderer::para_has_no_stored_line_segs(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return 0.0;
    }
    if para_index == 0 {
        crate::renderer::cell_first_para_stored_lead(para, spacing_before, dpi)
    } else {
        spacing_before
    }
}

/// 문단 기준 어울림 표 바로 옆의 마지막 빈 저장 줄은 표 아래로 밀린 줄이 아니다.
/// 두 줄의 오른쪽 끝이 같고, 왼쪽 끝 차이가 표의 오프셋과 바깥 폭으로 정확히
/// 설명되면 마지막 빈 줄이 있어도 표의 양수 세로 오프셋까지 칸 높이에 포함한다.
fn stored_square_tail_offset(
    host: &Paragraph,
    following: &[Paragraph],
    table: &Table,
) -> Option<i32> {
    let [tail] = following else { return None };
    let ([line], [side]) = (host.line_segs.as_slice(), tail.line_segs.as_slice()) else {
        return None;
    };
    let common = &table.common;
    let dy = signed_hwpunit(common.vertical_offset);
    let dx = signed_hwpunit(common.horizontal_offset);
    if common.treat_as_char
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.horz_rel_to != HorzRelTo::Para
        || common.horz_align != HorzAlign::Left
        || dy <= 0
        || dx < 0
        || host.para_shape_id != tail.para_shape_id
        || !matches!(host.controls.as_slice(), [Control::Table(_)])
        || !tail.text.is_empty()
        || !tail.controls.is_empty()
        || [host, tail]
            .iter()
            .any(|p| p.cell_format_vpos_dirty || p.stored_text_partition_is_dirty())
        || side.vertical_pos < line.vertical_pos
        || side.segment_width <= 0
        || line.segment_width <= side.segment_width
    {
        return None;
    }
    let occupied = i64::from(dx)
        + i64::from(common.width)
        + i64::from(table.outer_margin_left)
        + i64::from(table.outer_margin_right);
    (i64::from(side.column_start) - i64::from(line.column_start) == occupied
        && i64::from(line.segment_width) - i64::from(side.segment_width) == occupied)
        .then_some(dy)
}

/// [#8686] 저장 호스트 줄이 인증한 자리차지 표의 배제 띠 끝(문단 원점 기준 좌표계).
/// 배치가 흐름을 전진시키지 않는 같은 프레임이므로, 측정은 뒤 문단이 오프셋 위
/// 공간에 들어가도 칸 내용이 이 띠 끝까지 닿는다고 센다.
///
/// 띠 위 오프셋 공간에 들어가지 않는 첫 뒤 문단부터는 배치가 띠 끝 아래로 보내므로,
/// 그 문단부터 같은 저장 프레임 끝(vpos 되감김 전)까지의 저장 줄 높이를 띠 끝 뒤에 더한다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stored_host_exclusion_bottom(
    para: &Paragraph,
    following: &[Paragraph],
    table: &Table,
    control_index: usize,
    paragraph_origin: f64,
    host_line_top: f64,
    body_height: f64,
    dpi: f64,
) -> Option<f64> {
    if let Some(offset) = stored_square_tail_offset(para, following, table) {
        let margin = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
        return Some(host_line_top + hwpunit_to_px(offset.checked_add(margin)?, dpi) + body_height);
    }
    let frame = stored_host_exclusion_frame(
        para,
        table,
        control_index,
        paragraph_origin,
        body_height,
        dpi,
    )?;
    let host_top = para.line_segs.first()?.vertical_pos;
    let band_start = frame.table_top - hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let mut previous = para.line_segs.last()?.vertical_pos;
    let mut tail: Option<(i32, i32)> = None;
    for next in following {
        let Some(first) = next.line_segs.first() else {
            break;
        };
        if first.vertical_pos < previous {
            break;
        }
        previous = first.vertical_pos;
        let end = next
            .line_segs
            .iter()
            .map(|line| line.vertical_pos.saturating_add(line.line_height))
            .max()
            .unwrap_or(first.vertical_pos);
        if let Some((_, tail_end)) = tail.as_mut() {
            *tail_end = (*tail_end).max(end);
            continue;
        }
        let top = host_line_top + hwpunit_to_px(first.vertical_pos - host_top, dpi);
        if top + hwpunit_to_px(first.line_height, dpi) <= band_start {
            // 띠 위 오프셋 공간에 든다.
            continue;
        }
        if top > frame.occupied_bottom + 1.0 {
            // 띠 끝보다 아래에 저장된 문단은 띠에 밀린 것이 아니라 제 저장 위치에 있다.
            // 그 위치는 문단 자신의 측정이 센다.
            break;
        }
        tail = Some((first.vertical_pos, end));
    }
    Some(
        frame.occupied_bottom
            + tail.map_or(0.0, |(start, end)| {
                hwpunit_to_px(end.saturating_sub(start), dpi)
            }),
    )
}

fn stored_host_exclusion_frame(
    para: &Paragraph,
    table: &Table,
    control_index: usize,
    paragraph_origin: f64,
    body_height: f64,
    dpi: f64,
) -> Option<ParagraphFloatPlacement> {
    if para.cell_format_vpos_dirty
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }
    ParagraphFloatPlacement::from_stored_host(
        para,
        table,
        control_index,
        paragraph_origin,
        body_height,
        dpi,
    )
    .or_else(|| {
        ParagraphFloatPlacement::from_stored_head_host(
            para,
            table,
            control_index,
            paragraph_origin,
            body_height,
            dpi,
        )
    })
    .or_else(|| {
        ParagraphFloatPlacement::from_stored_inner_host(
            para,
            table,
            control_index,
            paragraph_origin,
            body_height,
            dpi,
        )
    })
    .filter(|frame| frame.flow == ParagraphFloatFlow::Exclusion)
}

/// [#8686] 흐름을 전진시키지 않은 자리차지 표의 바깥 상자 띠에는 글줄이 들어갈 수 없다.
/// 문단 첫 줄(`origin + spacing_before`부터 `line_height`)이 띠와 겹치면 문단 원점을
/// 띠 끝으로 옮긴다. 띠 위 오프셋 공간에 들어가는 줄은 그 자리에 둔다.
pub(crate) fn clear_topbottom_bands(
    bands: &[Range<f64>],
    origin: f64,
    spacing_before: f64,
    line_height: f64,
) -> f64 {
    let mut origin = origin;
    let mut sorted: Vec<&Range<f64>> = bands
        .iter()
        .filter(|band| band.start.is_finite() && band.end.is_finite() && band.start < band.end)
        .collect();
    sorted.sort_by(|a, b| a.start.total_cmp(&b.start));
    for band in sorted {
        let top = origin + spacing_before;
        if top < band.end && top + line_height.max(0.0) > band.start {
            origin = band.end;
        }
    }
    origin
}

/// 어울림(Square) 그림 옆에는 남은 폭에 들어가는 줄만 놓인다. 쪼갤 수 없는 `required_width`
/// 폭의 줄(TAC 표)이 `line_y`에서 그림 세로 범위와 겹치는데 그림 왼쪽·오른쪽 어느 틈에도
/// 들어가지 않으면 줄 시작을 그 그림의 아래끝으로 내린다. 내린 자리에서 다른 그림과 다시
/// 겹칠 수 있으므로 더 내려가지 않을 때까지 반복한다. 틈에 들어가는 줄은 그 자리에 둔다.
pub(crate) fn clear_square_floats_for_unbreakable_line(
    floats: &[LayoutRect],
    area: &LayoutRect,
    line_y: f64,
    required_width: f64,
) -> f64 {
    let mut y = line_y;
    loop {
        let mut next_y = y;
        for float in floats {
            if float.height <= 0.0 || y < float.y - 0.5 || y >= float.y + float.height - 0.5 {
                continue;
            }
            let left_gap = (float.x - area.x).max(0.0);
            let right_gap = (area.x + area.width - (float.x + float.width)).max(0.0);
            if required_width > left_gap.max(right_gap) + 0.5 {
                next_y = next_y.max(float.y + float.height);
            }
        }
        if next_y <= y {
            return y;
        }
        y = next_y;
    }
}

/// 흐름 표는 나란함/적층을 따르지만 배경의 시각 높이는 같은 앵커에서 최댓값으로 합친다.
/// 측정과 셀 정렬이 같은 결과를 소비하며 배경을 뒤에 놓인 새 흐름으로 더하지 않는다.
pub(crate) fn nested_group_occupied_height(
    para: &Paragraph,
    group: &NestedTableGroup,
    heights: &[f64],
    stored_line_lead: f64,
    dpi: f64,
) -> f64 {
    let mut flow_height = 0.0_f64;
    let mut overlay_height = 0.0_f64;
    for &ci in &group.controls {
        let Control::Table(table) = &para.controls[ci] else {
            continue;
        };
        if nested_table_is_page_anchored_non_flow(table) {
            // 쪽·종이 기준 글 앞/뒤 표는 칸 흐름 밖 좌표에 놓인다. 칸의 줄도, 칸 높이도
            // 차지하지 않는다.
            continue;
        }
        if nested_table_is_overlay(table) {
            // The callers of the group measurement already add the stored
            // line's offset. Keep the overlay extent relative to that line.
            let group_anchor = if group.line == para.line_segs.len().checked_sub(1) {
                hwpunit_to_px(stored_in_front_table_anchor_offset(para, ci, table), dpi)
            } else {
                0.0
            };
            let bottom = nested_overlay_outer_frame(
                para,
                ci,
                table,
                -stored_line_lead - group_anchor,
                heights[ci],
                dpi,
            )
            .map_or(heights[ci], |frame| frame.end);
            overlay_height = overlay_height.max(bottom);
        } else if nested_table_is_page_overlay(table) {
            continue;
        } else if group.side_by_side {
            flow_height = flow_height.max(heights[ci]);
        } else {
            flow_height += heights[ci];
        }
    }
    flow_height.max(overlay_height)
}

/// [#4533] 절대배치 캡이 증거로 쓰는 호스트 위 저장 갭의 시작점이다.
/// 앞 문단의 흐름 중첩 표가 그 갭을 채웠으면 갭은 이 표가 예약한 공간이 아니다.
/// 저장 줄 끝만 보면 앞 표가 차지한 띠를 이 표의 절대배치 증거로 오인한다.
pub(crate) fn nested_host_gap_start(
    paragraphs: &[Paragraph],
    pidx: usize,
    para_top: f64,
    prior_nested_end: f64,
    dpi: f64,
) -> f64 {
    let line_end = paragraphs
        .iter()
        .take(pidx)
        .flat_map(|prev| prev.line_segs.iter())
        .map(|s| crate::renderer::hwpunit_to_px(s.vertical_pos.saturating_add(s.line_height), dpi))
        .filter(|&e| e <= para_top + 0.5)
        .fold(f64::NEG_INFINITY, f64::max);
    if prior_nested_end > 0.0 {
        line_end.max(prior_nested_end.min(para_top))
    } else {
        line_end
    }
}

pub(crate) fn nested_table_groups(para: &Paragraph, _hwpx_stored: bool) -> Vec<NestedTableGroup> {
    match nested_table_groups_with_storage(para, _hwpx_stored, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn nested_table_groups_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    _hwpx_stored: bool,
    storage: &S,
) -> Result<Vec<NestedTableGroup>, S::Error> {
    let lines = para_nested_table_line_indices_with_storage(para, storage)?;
    let mut groups: Vec<NestedTableGroup> = Vec::new();
    for (ci, ctrl) in para.controls.iter().enumerate() {
        if !matches!(ctrl, Control::Table(_)) {
            continue;
        }
        let line = lines.as_ref().and_then(|v| v[ci]);
        if let Some(group) = groups.iter_mut().find(|g| g.line == line) {
            storage.push(&mut group.controls, ci)?;
        } else {
            storage.push(
                &mut groups,
                NestedTableGroup {
                    line,
                    controls: storage.collect([ci])?,
                    side_by_side: false,
                },
            )?;
        }
    }
    for group in &mut groups {
        let tables: Vec<&Table> =
            storage.collect(
                group
                    .controls
                    .iter()
                    .filter_map(|&ci| match &para.controls[ci] {
                        Control::Table(t)
                            if !nested_table_is_overlay(t) && !nested_table_is_page_overlay(t) =>
                        {
                            Some(t.as_ref())
                        }
                        _ => None,
                    }),
            )?;
        group.side_by_side = if group.line.is_some() {
            line_nested_table_group_is_side_by_side_with_storage(&tables, storage)?
        } else {
            para_float_group_is_side_by_side_with_storage(para, storage)?
        };
    }
    Ok(groups)
}

/// [#6787] 한 **줄**에 놓인 중첩 표들이 나란히 놓이는 무리인가 — 즉 그 줄이 예약해야 할
/// 높이가 합이 아니라 **최댓값**인가.
///
/// 나란히 놓이는 길은 둘이다.
///
/// - **글줄 안 순서**(`#7008`) — 글자처럼 취급되는 표는 글줄 흐름에 참여하므로, 같은
///   줄에 있다는 것 자체가 나란함이다. 오프셋을 쓰지 않는다.
/// - **가로 오프셋**(`#6787`) — 문단-기준(`VertRelTo::Para`) 자리차지(`TopAndBottom`)
///   비-TAC 표들이 각자 `horzOffset` 을 갖고 **가로로 겹치지 않으면** 한/글은 같은 y 에
///   놓는다(`#6494` 의 칸 안 짝). 하나라도 조건을 벗어나면 세로 적층으로 본다.
///
/// ⭐ **측정(`height_measurer`)과 배치(`table_layout`)가 이 하나의 판정을 함께 쓴다** —
/// 두 축이 문자 그대로 같은 함수를 부르므로 발동 조건이 갈리는 일이 구조적으로 없다.
/// (그 비대칭이 `#6787` 의 실제 결함이었다.)
pub(crate) fn line_nested_table_group_is_side_by_side(tables: &[&Table]) -> bool {
    match line_nested_table_group_is_side_by_side_with_storage(tables, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn line_nested_table_group_is_side_by_side_with_storage<S: crate::storage::Storage>(
    tables: &[&Table],
    storage: &S,
) -> Result<bool, S::Error> {
    if tables.len() < 2 {
        return Ok(false);
    }
    // 글자처럼 취급되는 표들은 같은 줄에 있다는 사실만으로 나란하다.
    if tables.iter().all(|table| table.common.treat_as_char) {
        return Ok(true);
    }
    let mut spans: Vec<(i32, i32)> = Vec::new();
    for table in tables {
        if !para_float_group_member_is_eligible(table) {
            return Ok(false);
        }
        let start = signed_hwpunit(table.common.horizontal_offset);
        let width = table.common.width.min(i32::MAX as u32) as i32;
        storage.push(&mut spans, (start, start.saturating_add(width)))?;
    }
    spans.sort_unstable();
    Ok(
        // 가로 구간이 하나라도 겹치면 나란히 놓을 수 없다.
        spans.windows(2).all(|w| w[0].1 <= w[1].0 + 1),
    )
}

/// 저장 사다리가 없어 줄 소속을 모르는 문단의 폴백 — 문단 전체를 한 무리로 본다.
pub(crate) fn para_float_group_is_side_by_side(para: &Paragraph) -> bool {
    match para_float_group_is_side_by_side_with_storage(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn para_float_group_is_side_by_side_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<bool, S::Error> {
    let tables: Vec<&Table> =
        storage.collect(para.controls.iter().filter_map(|ctrl| match ctrl {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        }))?;
    Ok(tables.iter().all(|t| !t.common.treat_as_char)
        && line_nested_table_group_is_side_by_side_with_storage(&tables, storage)?)
}

/// 나란히 무리의 자격 — 무리 판정과 레인 배치가 **같은 술어**를 쓴다.
pub(crate) fn para_float_group_member_is_eligible(table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        // 칸 안에서는 단 기준과 문단 기준이 같은 칸 안쪽 폭에서 출발한다(어린이집 평가인증
        // 보고서 190쪽: 문단 기준 0 과 단 기준 27960HU 인 두 표를 한/글이 같은 y 에 놓는다).
        && matches!(
            table.common.horz_rel_to,
            HorzRelTo::Para | HorzRelTo::Column
        )
        && signed_hwpunit(table.common.horizontal_offset) >= 0
}

/// Resolve the deliberately small Picture/Square side-wrap subset used by a
/// caller-owned `LayoutFrame`.
///
/// The caller owns both the paragraph-relative anchor and the exclusion's
/// lifetime. This function intentionally has no fallback policy: only an
/// uncaptained, non-TAC Picture with `Square` and the two recovered side-wrap
/// flows has a physical-row representation. Every other object shape remains
/// with its existing owner.
/// [#6175] 용지/쪽 기준 어울림 개체의 흐름 폭과 세로 band(HWPUNIT, 바깥 여백 포함).
///
/// `stored_rows_require_external_geometry` 가 저장 행의 결손 폭과 같은 **세로 band**의
/// 이 값을 함께 대조해, 균일하게 좁은 저장 행의 좁음이 문단 자신의 테두리 inset에서
/// 온 것인지 외부 개체에서 온 것인지 가른다. 셀에서는 #5818 이 같은 혼동을 같은 셀의
/// Square float 실재로 갈랐고, 이것은 그 계약의 본문 판이다.
///
/// 문단 기준 개체는 `resolve_picture_exclusion`의 caller-owned frame이 직접 소유한다.
/// 여기서는 그 frame이 지원하지 않는 용지/쪽 기준 개체만 수집한다.
pub(crate) fn paper_or_page_float_carve_evidence(
    paragraphs: &[crate::model::paragraph::Paragraph],
    body_top_hu: i32,
) -> Vec<FloatCarveEvidence> {
    match paper_or_page_float_carve_evidence_with_storage(
        paragraphs,
        body_top_hu,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn paper_or_page_float_carve_evidence_with_storage<S: crate::storage::Storage>(
    paragraphs: &[crate::model::paragraph::Paragraph],
    body_top_hu: i32,
    storage: &S,
) -> Result<Vec<FloatCarveEvidence>, S::Error> {
    use crate::model::control::Control;
    let mut evidence = Vec::new();
    for para in paragraphs {
        for control in &para.controls {
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                Control::Table(table) => &table.common,
                _ => continue,
            };
            if common.treat_as_char
                || !matches!(
                    common.text_wrap,
                    TextWrap::Square | TextWrap::Tight | TextWrap::Through
                )
            {
                continue;
            }
            if !matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
                || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
            {
                continue;
            }
            let width = (common.width as i32)
                .saturating_add(i32::from(common.margin.left))
                .saturating_add(i32::from(common.margin.right));
            let height = (common.height as i32)
                .saturating_add(i32::from(common.margin.top))
                .saturating_add(i32::from(common.margin.bottom));
            // 저장 LINE_SEG.vpos는 본문 상대다. Paper 오프셋을 그대로 비교하면
            // 실제로 그림 옆에 놓인 짧은 문단을 다른 세로 밴드로 오인한다.
            // Page 오프셋은 이미 본문 상대이므로 원점을 다시 빼지 않는다.
            let top = signed_hwpunit(common.vertical_offset).saturating_sub(
                if common.vert_rel_to == VertRelTo::Paper {
                    body_top_hu
                } else {
                    0
                },
            );
            let vertical = top..top.saturating_add(height);
            let candidate = FloatCarveEvidence { width, vertical };
            if width > 0 && height > 0 && !evidence.contains(&candidate) {
                storage.push(&mut evidence, candidate)?;
            }
        }
    }
    Ok(evidence)
}

/// [#6202] 용지 기준(`Paper`/`Page`) 어울림 개체를 재는 데 필요한 쪽 원점.
///
/// `Column`/`Para` 기준은 문단 밴드 안에서 끝나지만, 용지 기준은 본문 상자가 용지 안
/// 어디에 있는지를 알아야 한다. 그 값 **두 개**면 공식은 같다 — 기준점만 바뀐다.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PaperOrigin {
    /// 본문 상자의 용지 기준 왼쪽 (HWPUNIT).
    pub(crate) body_left: i32,
    /// 본문 상자의 용지 기준 위쪽 (HWPUNIT).
    pub(crate) body_top: i32,
    /// 이 밴드가 시작하는 문단의 **본문 절대** 세로 위치 (HWPUNIT).
    ///
    /// `Para` 기준은 `paragraph_top`(밴드-로컬)에 오프셋을 더하면 되지만, 용지 기준은
    /// 절대 좌표로 나오므로 밴드-로컬로 옮겨야 한다. 두 좌표계를 섞으면 밴드 끝이
    /// 어긋나 배제 루프가 밴드 밖 문단까지 훑는다(#6202 실측: pi=8 까지 가서 bail).
    pub(crate) band_abs_top: i32,
}

pub(crate) fn resolve_picture_exclusion(
    picture: &Picture,
    column_horizontal: Range<i32>,
    paragraph_horizontal: Range<i32>,
    paragraph_top: i32,
    paper: PaperOrigin,
) -> Option<FrameExclusion> {
    // A paragraph-relative, top-aligned block picture reserves the whole
    // column. Its outer margins belong to the reserved height, not to text.
    let common = &picture.common;
    if is_para_topbottom_float(common)
        && common.flow_with_text
        && common.vert_align == VertAlign::Top
        && picture.caption.is_none()
    {
        let (_, height) = picture_flow_frame_size_hu(picture);
        let top = paragraph_top.saturating_add(topbottom_flow_vertical_offset_hu(common));
        let bottom = top
            .saturating_add(height)
            .saturating_add(i32::from(common.margin.top))
            .saturating_add(i32::from(common.margin.bottom));
        return (top < bottom && !column_horizontal.is_empty()).then_some(FrameExclusion {
            horizontal: column_horizontal,
            vertical: top..bottom,
            policy: FrameExclusionPolicy::BothSides,
        });
    }
    resolve_float_exclusion(
        &picture.common,
        picture_flow_frame_size_hu(picture),
        false,
        column_horizontal,
        paragraph_horizontal,
        paragraph_top,
        paper,
    )
}

/// [#8399] 어울림 비-TAC 도형의 배제 밴드. 오프셋이 바깥 여백 상자의 원점이다
/// ([`shape_wraps_beside_text`]) — 밴드는 그 상자 전체, 잉크는 여백만큼 안쪽이다.
pub(crate) fn resolve_shape_exclusion(
    common: &CommonObjAttr,
    column_horizontal: Range<i32>,
    paragraph_horizontal: Range<i32>,
    paragraph_top: i32,
    paper: PaperOrigin,
) -> Option<FrameExclusion> {
    if !shape_wraps_beside_text(common) {
        return None;
    }
    resolve_float_exclusion(
        common,
        (
            i32::try_from(common.width).ok()?,
            i32::try_from(common.height).ok()?,
        ),
        true,
        column_horizontal,
        paragraph_horizontal,
        paragraph_top,
        paper,
    )
}

/// `size` 는 개체 잉크 크기(HWPUNIT). `offset_is_outer_origin` 이면 위치 오프셋이 바깥 여백
/// 상자를 가리키므로 잉크를 왼쪽·위 여백만큼 안쪽으로 옮긴 뒤 같은 공식으로 밴드를 잰다.
fn resolve_float_exclusion(
    common: &CommonObjAttr,
    (width, height): (i32, i32),
    offset_is_outer_origin: bool,
    column_horizontal: Range<i32>,
    paragraph_horizontal: Range<i32>,
    paragraph_top: i32,
    paper: PaperOrigin,
) -> Option<FrameExclusion> {
    // [#6202] 용지 기준 개체도 잰다. 코퍼스 1,997건 표본에서 Square float 개체를
    // 막는 관문은 사실상 `horz_rel`/`vert_rel` 의 `Paper|Page` 뿐이었다(각 57건).
    //
    // 156483689 실측 — 계산이 저장 사다리를 **1 HU 오차로 재현**한다:
    //
    // ```text
    //   그림  w=12482 h=9366  vert=Paper(36844) horz=Paper(42333)
    //   본문  왼쪽 5670 HU · 폭 48188 HU
    //   가로  깎인 줄 오른끝 5670+36664 = 42334   vs  그림 왼쪽 42333   (1 HU)
    //   세로  밴드 36844−5670 .. +9366 = 31174..40540
    //         pi=5 29631..32031 깎임 · pi=6 34431 깎임 · pi=7 에서 40540 지나 전폭 복귀
    // ```
    let paper_relative_horz = matches!(common.horz_rel_to, HorzRelTo::Paper | HorzRelTo::Page);
    let paper_relative_vert = matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page);
    if common.treat_as_char
        // [#6202] 캡션이 붙은 개체도 잰다 — 156483689 실측에서 밴드 높이는 캡션을 뺀
        // 그림 높이(9366 HU) 그대로이고, 저장 사다리의 깎임 끝(40540 HU)과 일치한다.
        || (common.text_wrap != TextWrap::Square && !offset_is_outer_origin)
        || !matches!(
            common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para | HorzRelTo::Paper | HorzRelTo::Page
        )
        || !matches!(
            common.vert_rel_to,
            VertRelTo::Para | VertRelTo::Paper | VertRelTo::Page
        )
        || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
    {
        return None;
    }
    let policy = frame_exclusion_policy(common.text_flow);

    if column_horizontal.is_empty() || paragraph_horizontal.is_empty() || width <= 0 || height <= 0
    {
        return None;
    }

    let horizontal_offset = signed_hwpunit(common.horizontal_offset);
    let column_end = column_horizontal.end;
    let reference = match common.horz_rel_to {
        HorzRelTo::Column => column_horizontal,
        HorzRelTo::Para => paragraph_horizontal,
        // 용지 기준은 본문 왼쪽을 빼 컬럼 좌표로 옮긴다 — 이후 공식은 동일하다.
        HorzRelTo::Paper | HorzRelTo::Page => {
            (-paper.body_left)..(column_end.saturating_sub(paper.body_left))
        }
    };
    let reference_width = reference.end.saturating_sub(reference.start);
    let visible_left = match common.horz_align {
        HorzAlign::Left | HorzAlign::Inside => reference.start.saturating_add(horizontal_offset),
        HorzAlign::Center => reference
            .start
            .saturating_add(
                reference_width
                    .saturating_sub(width)
                    .max(0)
                    .saturating_div(2),
            )
            .saturating_add(horizontal_offset),
        HorzAlign::Right | HorzAlign::Outside => reference
            .end
            .saturating_sub(width)
            .saturating_sub(horizontal_offset),
    };
    let visible_top = if paper_relative_vert {
        // 용지 기준 세로 = (용지 오프셋 − 본문 위쪽) − 밴드 시작 문단의 절대 위치.
        signed_hwpunit(common.vertical_offset)
            .saturating_sub(paper.body_top)
            .saturating_sub(paper.band_abs_top)
    } else {
        paragraph_top.saturating_add(signed_hwpunit(common.vertical_offset))
    };
    let _ = paper_relative_horz;
    let (visible_left, visible_top) = if offset_is_outer_origin {
        (
            // 도형 렌더(#5808)와 같이 왼쪽 정렬만 여백만큼 안쪽으로 옮긴다.
            if matches!(common.horz_align, HorzAlign::Left | HorzAlign::Inside) {
                visible_left.saturating_add(i32::from(common.margin.left))
            } else {
                visible_left
            },
            visible_top.saturating_add(beside_shape_top_margin_hu(common)),
        )
    } else {
        (visible_left, visible_top)
    };
    let horizontal = visible_left.saturating_sub(i32::from(common.margin.left))
        ..visible_left
            .saturating_add(width)
            .saturating_add(i32::from(common.margin.right));
    let vertical = visible_top.saturating_sub(i32::from(common.margin.top))
        ..visible_top
            .saturating_add(height)
            .saturating_add(i32::from(common.margin.bottom));

    (!horizontal.is_empty() && !vertical.is_empty()).then_some(FrameExclusion {
        horizontal,
        vertical,
        policy,
    })
}

/// A non-TAC `TopAndBottom` object positioned from its host paragraph.
/// [#7687] 글자 없는(빈·공백뿐인) host 문단에 문단 기준 자리차지(TopAndBottom) 표가 둘 이상
/// 매달리고 그중 양수 세로 오프셋 표가 있는 **다중 자리차지 host** 인가.
///
/// 한/글 2020 규칙(정본 실측 — `samples/한글문서파일형식_5.0_revision1.3.hwp` 구역 3 pi=130 의
/// 저장 사다리 10810/12910/28197 과 합성 H1~H6 Print PDF): 오프셋 0 표는 흐름을 자기 띠 끝까지
/// 전진시키고 host 줄 상자는 그 띠 **아래**에 놓인다. 양수 오프셋 표는 흐름을 전진시키지 않는
/// 배제 띠일 뿐이다. 뒤 문단은 평범한 줄로 표 사이 틈을 채우다가 줄 상자가 띠에 걸리면 그 줄만
/// 띠 아래로 간다(앞 간격은 띠 안에서 흡수). 곧 글이 있는 host 의 공동 앵커 모델과 같은 규칙이라
/// 조판·배치 모두 그 경로로 보낸다.
///
/// 범위는 정본이 있는 형상 — 자리차지 표가 **정확히 둘**이고 첫 표(컨트롤 순서)가 오프셋 0,
/// 둘째 표가 양수 오프셋 — 으로 한정한다. 첫 표부터 양수 오프셋이거나(정책연구 pi=515 95HU,
/// `issue1639_empty_host_positive_only_float` 200/50/800HU) 표가 셋 이상인 빈 host 는 한/글이
/// 표끼리 어떻게 쌓는지 독립 근거가 없어 종전 lane 적층 경로를 유지한다(samples A/B 에서
/// 넓은 술어가 그 문서들의 표를 겹쳤다).
pub(crate) fn is_textless_coanchored_float_host(para: &Paragraph) -> bool {
    if para_has_non_whitespace_text(para) {
        return false;
    }
    let mut tables = para.controls.iter().filter_map(|control| match control {
        Control::Table(table) if is_para_topbottom_float(&table.common) => Some(table),
        _ => None,
    });
    let (Some(first), Some(second), None) = (tables.next(), tables.next(), tables.next()) else {
        return false;
    };
    let lead = signed_hwpunit(first.common.vertical_offset);
    let offset = signed_hwpunit(second.common.vertical_offset);
    if lead == 0 {
        return offset > 0;
    }
    // [#8516] 첫 표도 양수 오프셋인 표지 서식(1395·2666 HU, 왼쪽·오른쪽)은 두 표가 같은 가로 기준에서
    // **가로로 겹치지 않을 때** 각자 자기 오프셋에 나란히 놓인다(다음 문단 저장 vpos = 아래 표 바닥).
    // 가로로 떨어진 두 표는 서로 밀지 않으므로 어느 쪽이 위인지는 묻지 않는다(결재문서 36300012 1쪽:
    // 첫 표 3843, 둘째 표 3772 HU — 다음 문단 저장 vpos 17312 = 3772 + 138 + 13264 + 138).
    // 가로로 겹치는 형상(정책연구 pi=515 등)은 표끼리 쌓는 규칙의 근거가 없어 종전 경로에 남긴다.
    let (a, b) = (
        float_horizontal_range_hu(first),
        float_horizontal_range_hu(second),
    );
    lead > 0
        && offset > 0
        && first.common.horz_rel_to == second.common.horz_rel_to
        && (a.end <= b.start || b.end <= a.start)
}

/// [#8516] 같은 host 의 앞선 문단 기준 자리차지 표 가운데 이 표와 **가로로 겹치는** 표가 있는가.
///
/// 같은 문단에 공동 앵커된 자리차지 표는 각자 자기 세로 오프셋에 놓인다(조판의 표 밴드도 같은
/// 문단 소유 밴드를 서로 짚지 않는다, #1510). 앞 표 아래로 내려 쌓는 것은 두 표가 가로로 겹쳐
/// 같은 자리를 다툴 때뿐이다 — 가로 기준이 다르면 비교할 수 없으므로 겹친다고 본다.
pub(crate) fn coanchored_float_overlaps_preceding_horizontally(
    para: &Paragraph,
    control_index: usize,
) -> bool {
    let Some(Control::Table(current)) = para.controls.get(control_index) else {
        return true;
    };
    let range = float_horizontal_range_hu(current);
    para.controls
        .iter()
        .take(control_index)
        .filter_map(|control| match control {
            Control::Table(previous) if is_para_topbottom_float(&previous.common) => Some(previous),
            _ => None,
        })
        .any(|previous| {
            let other = float_horizontal_range_hu(previous);
            previous.common.horz_rel_to != current.common.horz_rel_to
                || (range.start < other.end && other.start < range.end)
        })
}

/// [#10691] 다른 문단의 자리차지 표가 남긴 띠를 이 표의 상자가 위에서 가로지르는가.
///
/// 위 끝이 띠보다 위에 있어도 아래 끝이 띠 안으로 들어가면 두 표는 겹친다. 한/글은 두 표가 모두
/// 겹침을 허용하지 않고 이 표가 쪽 영역 안으로 제한될 때만 이 표를 띠 아래로 보낸다. 한쪽이라도
/// 겹침을 허용하거나 이 표의 제한이 꺼져 있으면 앵커 자리에 겹쳐 그린다(띠 주인의 제한은 상관없다).
/// 가로로 떨어진 표는 같은 자리를 다투지 않으므로 나란히 둔다 — 가로 기준이 다르면 비교할 수
/// 없으므로 겹친다고 본다. 조판과 그리기가 같은 판정을 쓴다.
pub(crate) fn float_table_crosses_band(
    table: &Table,
    band_owner: &Table,
    table_top: f64,
    table_height: f64,
    band_top: f64,
) -> bool {
    if table.common.allow_overlap
        || band_owner.common.allow_overlap
        || !table.common.flow_with_text
        || table_top >= band_top
        || table_top + table_height <= band_top + 0.5
    {
        return false;
    }
    let (range, other) = (
        float_horizontal_range_hu(table),
        float_horizontal_range_hu(band_owner),
    );
    table.common.horz_rel_to != band_owner.common.horz_rel_to
        || (range.start < other.end && other.start < range.end)
}

/// 표의 가로 점유 구간(HU) — 가로 기준 원점에서 바깥 여백을 포함한 [왼쪽, 오른쪽).
fn float_horizontal_range_hu(table: &Table) -> std::ops::Range<i64> {
    let start = i64::from(signed_hwpunit(table.common.horizontal_offset));
    let left = start - i64::from(table.outer_margin_left);
    let right = start + i64::from(table.common.width) + i64::from(table.outer_margin_right);
    left..right
}

/// [#8735] 공백만 있는 host 의 저장 첫 줄이 표를 품지 않으면 그 줄은 글 있는 host 의 줄처럼
/// 표 띠 **아래**로 밀린 줄 상자다 — 조판 흐름의 판정.
///
/// `#5871` 은 공백 host 를 「저장 줄이 표를 품을 때」(lh ≥ 표 바깥 상자)만 글자 없는 host 로
/// 본다. 품지 않는 쪽은 두 술어(글자 없음 / 비공백 글자 있음) 사이에 남아, 조판이 표 예약에
/// 문단 앞 간격·바깥 위 여백·host 줄간격을 얹고 그 줄을 다시 따로 세었다. 한/글 저장 사다리는
/// 그 줄을 띠 끝에 둔다 — 36325626 결재문서 1쪽: 앞 문단 끝 6392 + 바깥 위 138 + 표 7029 +
/// 바깥 아래 138 = 13697(저장 줄 vpos), 문단 앞 간격 852 는 어디에도 없다. 곧 글 있는 host 의
/// 흐름(표 상자만 예약, 밀린 첫 줄은 띠 위에 남는 앞 간격만 소비 — `#7330`)이 그대로 맞는다.
/// 배치는 같은 형상을 `para_float_host_is_whitespace` 경로가 저장 사다리대로 놓는다.
pub(crate) fn whitespace_host_line_below_float(para: &Paragraph) -> bool {
    if para_has_non_whitespace_text(para)
        || para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return false;
    }
    let mut floats = para.controls.iter().filter_map(|control| match control {
        Control::Table(table) if is_para_topbottom_float(&table.common) => Some(table),
        _ => None,
    });
    let (Some(table), None) = (floats.next(), floats.next()) else {
        return false;
    };
    let Some(first) = para.line_segs.first() else {
        return false;
    };
    let band = i64::from(table.common.height.min(i32::MAX as u32))
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && first.line_height > 0
        && i64::from(first.line_height) < band
        && matches!(table.common.vert_align, VertAlign::Top)
        && {
            // 단을 여는 host 의 저장 줄이 `오프셋 + 표 바깥 상자` 끝에 있으면 오프셋이 있어도
            // 그 줄은 표 아래로 밀린 줄이다(지구대기감시 별표 3쪽: 83 + 141 + 20836 + 141 = 21201).
            let offset = i64::from(signed_hwpunit(table.common.vertical_offset));
            offset == 0 || (offset > 0 && offset + band == i64::from(first.vertical_pos))
        }
}

/// 단을 여는 공백 host 의 자리차지 표가 여럿이고 저장 첫 줄이 그 바깥 상자를 모두 쌓은 끝에 있으면,
/// 그 줄은 표들 아래에서 제 높이를 차지한다. 그 줄 전진(HWPUNIT)을 돌려준다.
///
/// 표들이 나란하거나 오프셋으로 벌어진 host 는 이 합과 맞지 않는다(문서 이슈 #140 1쪽:
/// 3560 + 3363 + 9458 = 저장 줄 16381, 다음 문단 저장 줄 18633 = 16381 + 1500 + 752).
pub(crate) fn whitespace_host_line_after_float_stack_hu(para: &Paragraph) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if para.text.is_empty()
        || para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
    {
        return None;
    }
    let mut count = 0;
    let mut stack = 0i64;
    for control in &para.controls {
        let Control::Table(table) = control else {
            continue;
        };
        if !is_para_topbottom_float(&table.common) || table.common.vert_align != VertAlign::Top {
            return None;
        }
        count += 1;
        stack += i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom);
    }
    (count > 1 && stack == i64::from(line.vertical_pos))
        .then(|| line.line_height.checked_add(line.line_spacing))
        .flatten()
}

/// 문단 기준 자리차지 표 가운데 **마지막**(컨트롤 순서) 표인가 — host 줄 상자는 그 표 뒤에서 한 번
/// 계상한다.
pub(crate) fn is_last_para_topbottom_float(para: &Paragraph, control_index: usize) -> bool {
    para.controls
        .iter()
        .enumerate()
        .rfind(|(_, control)| {
            matches!(control, Control::Table(table) if is_para_topbottom_float(&table.common))
        })
        .is_some_and(|(index, _)| index == control_index)
}

pub(crate) fn is_para_topbottom_float(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && matches!(common.text_wrap, TextWrap::TopAndBottom)
        && matches!(common.vert_rel_to, VertRelTo::Para)
}

/// 보이는 글자 없이 문단 기준 자리차지 표를 가진 문단. 이 문단의 흐름 원점은 그려지는
/// 글줄이 아니라 표가 세로 오프셋을 재는 문단 상단이다.
pub(crate) fn para_relative_float_table_host(para: &Paragraph) -> bool {
    !para_has_non_whitespace_text(para)
        && para.controls.iter().any(|control| {
            matches!(control, Control::Table(table) if is_para_topbottom_float(&table.common))
        })
}

/// 앞 문단 표의 이어지는 조각 바로 뒤에서 시작하는 [`para_relative_float_table_host`] 의
/// 문단 상단을 흐름 위치에서 끌어올릴 거리(px).
///
/// 한/글은 그 문단의 저장 첫 줄을 조각 점유 끝에 두고(문단 위 간격은 조각 띠와 겹친다),
/// 문단 기준 개체의 세로 오프셋은 문단 상단 = 저장 첫 줄 − 문단 위 간격에서 잰다. 다만
/// 자리차지 표는 앞 조각 띠와 겹치지 않으므로 표 윗변은 저장 첫 줄보다 위로 가지 않는다.
/// 그래서 끌어올림은 `min(문단 위 간격, 세로 오프셋)` 이다. 저장 첫 줄이 현재 흐름
/// 위치(단 위끝 기준)와 같을 때만 그 등식이 증명된다([#8735] 2차 중간보고서 pi826: 조각 끝 =
/// 저장 줄 17616, 한/글 표 윗변 = 17616 − 1000 + 오프셋 1089 + 바깥 위 여백 283,
/// pi1826: 13048 − 1000 + 1668 + 283; 반례 19087555 pi3: 앞 간격 500 · 오프셋 0 이라 표
/// 윗변 = 저장 줄 + 141).
pub(crate) fn split_successor_float_host_origin_lift(
    para: &Paragraph,
    flow_from_column_top: f64,
    spacing_before: f64,
    dpi: f64,
) -> Option<f64> {
    let line = para.line_segs.first()?;
    let offset = para.controls.iter().find_map(|control| match control {
        Control::Table(table) if is_para_topbottom_float(&table.common) => Some(hwpunit_to_px(
            signed_hwpunit(table.common.vertical_offset),
            dpi,
        )),
        _ => None,
    })?;
    let lift = spacing_before.min(offset);
    (para_relative_float_table_host(para)
        && lift > 0.0
        && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && (crate::renderer::px_to_hwpunit(flow_from_column_top, dpi) - line.vertical_pos).abs()
            <= 1)
        .then_some(lift)
}

/// 문단 기준 자리차지 표의 마지막 조각 뒤 흐름이 소유하는 바깥 아래 여백.
/// 표 선·내용 높이와 구분해 조판과 paint에서 같은 전진량을 소비한다.
pub(crate) fn terminal_table_outer_bottom_flow_px(table: &Table, dpi: f64) -> f64 {
    if is_para_topbottom_float(&table.common) {
        hwpunit_to_px(table.outer_margin_bottom as i32, dpi)
    } else {
        0.0
    }
}

/// 빈 host 의 문단 기준 어울림 표인가. 통째로 든 표처럼 조각도 바깥 여백까지 자기 상자다.
pub(crate) fn empty_square_fragment_box(para: &Paragraph, table: &Table) -> bool {
    square_float_outer_margin_top_hu(table).is_some() && !para_has_non_whitespace_text(para)
}

/// 저장된 제목 줄 아래에 놓인 어울림 표가 다음 쪽으로 이어질 때도 조각마다 바깥 상자를 다시 연다.
///
/// 제목 줄은 첫 조각 위에서 끝나므로 이어받기 조각에는 글줄이 없고, 빈 호스트의 어울림 표와 같은
/// 상자만 남는다. 문서 #779 20~24쪽: 한/글 2020 Print 의 이어받기 위 괘선은 본문 위 + 바깥 위
/// 여백(140HU)이다. 저장 HWPX 는 `stored_square_fragment_margins` 가 첫 조각과 함께 연다.
pub(crate) fn stored_titled_square_continuation(para: &Paragraph, table: &Table) -> bool {
    square_float_outer_margin_top_hu(table).is_some()
        && table.layout_page_break() == TablePageBreak::RowBreak
        && table.caption.is_none()
        && para_has_non_whitespace_text(para)
        && matches!(para.controls.as_slice(), [Control::Table(only)] if std::ptr::eq(only.as_ref(), table))
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && matches!(para.line_segs.as_slice(), [line]
            if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.segment_width > 0
                && line.line_height > 0
                && signed_hwpunit(table.common.vertical_offset) >= line.line_height)
}

/// 빈 host 의 문단 기준 글 앞·글 뒤 표가 첫 조각 위에 여는 바깥 위 여백(HU).
///
/// 이런 표도 바깥 상자를 문단 위끝에 맞추므로 괘선은 그만큼 아래에서 시작한다. 문서 #1265
/// 68쪽: 저장 줄 19179HU + 바깥 위 141HU, 한/글 2020·2024 Print 의 위 괘선과 같다.
///
/// 쪽 영역 안으로 제한한 글 앞 RowBreak 표는 [`paragraph_following_overlay_rowbreak_frame`]
/// 계약이 모든 조각에서 같은 여백을 이미 연다. 여기서 다시 열지 않는다.
pub(crate) fn overlay_first_fragment_outer_top_hu(para: &Paragraph, table: &Table) -> Option<i32> {
    (matches!(
        table.common.text_wrap,
        TextWrap::InFrontOfText | TextWrap::BehindText
    ) && !table.common.treat_as_char
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        && matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        && table.outer_margin_top > 0
        && table.caption.is_none()
        && !paragraph_following_overlay_rowbreak_frame(table)
        && !para_has_non_whitespace_text(para))
    .then(|| i32::from(table.outer_margin_top))
}

/// [#8836] 비공백 글이 있는 host 의 쪽·용지 기준 자리차지 표 — 띠가 같은 문단의 첫 글줄을
/// 밀어 내리는 형상이다. 문단 기준 표와 같은 `#7330` 앞 간격 규칙을 따른다.
///
/// 36346146 결재문서 1쪽: 쪽 기준 머리 표(바깥 위 140 + 높이 15617 + 바깥 아래 852 = 16609)가
/// host 첫 줄을 저장 vpos 16609 로 민다. 문단 앞 간격 400(2배 HWPUNIT → 200HU)은 그 띠 안에서
/// 흡수되고 저장 줄은 띠 끝 그대로다. 한/글 2022 Print 도 그 자리에 그린다.
pub(crate) fn is_absolute_topbottom_float_text_host(para: &Paragraph, table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
        && matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
        && para_has_non_whitespace_text(para)
}

/// [#7330] 같은 문단의 문단 기준 자리차지 개체가 host 첫 글줄을 `pushed_line_top` 까지
/// 밀었을 때, 그 글줄이 그 위에 더 소비할 문단 앞 간격(0 이상).
///
/// 앞 간격은 문단 상단에서 재는 거리라 글줄 원점은 `max(문단 상단 + 앞 간격, 개체 점유 끝)`
/// 이다 — 두 거리를 더하지 않는다(한/글 저장 vpos: 점유가 앞 간격보다 크면 점유 끝, 작으면
/// 문단 상단 + 앞 간격). 측정이 이 값을 확정해 단 결과에 남기고 배치가 같은 값을 소비한다.
pub(crate) fn float_pushed_line_spacing_before(
    paragraph_top: f64,
    spacing_before: f64,
    pushed_line_top: f64,
) -> f64 {
    let spacing = (paragraph_top + spacing_before.max(0.0) - pushed_line_top).max(0.0);
    if spacing.is_finite() {
        spacing
    } else {
        0.0
    }
}

/// 빈 문단에서 문단 기준 자리차지 표가 형제의 흐름 밴드를 함께 소비한다.
pub(crate) fn empty_topbottom_sibling_host(para: &Paragraph, table: &Table) -> bool {
    is_para_topbottom_float(&table.common)
        && matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        && !para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        && para.controls.iter().filter(|control| {
            matches!(control, Control::Table(t) if is_para_topbottom_float(&t.common))
        }).take(2).count() >= 2
}

/// 행 단위로 나뉘는 자리차지 표의 문단 앵커를 확인한다.
pub(crate) fn rowbreak_float_anchor_line(para: &Paragraph, control_index: usize) -> Option<usize> {
    let Control::Table(table) = para.controls.get(control_index)? else {
        return None;
    };
    if !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || !table.common.flow_with_text
        || table.common.allow_overlap
        || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        || para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return None;
    }
    if !para.line_segs.is_empty()
        && para.line_segs.iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
    {
        return crate::renderer::layout::control_line_seg_index(para, control_index);
    }

    // 저장 줄이 없는 HWPX에서도 개행 없이 자리차지 표만 있는 문단의 앵커는 하나다.
    (para.line_segs.len() <= 1
        && para.text.chars().all(|c| matches!(c, ' ' | '\u{FFFC}'))
        && para.controls.iter().all(|control| {
            control_leaves_table_anchor_empty(control)
                || matches!(control, Control::Table(table) if is_para_topbottom_float(&table.common))
        }))
    .then_some(0)
}

/// 글앞·글뒤의 비-TAC 그림·도형은 보이지만 흐름을 전진시키지 않는 장식이다.
pub(crate) fn is_non_flow_decoration(control: &Control) -> bool {
    let common = match control {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        _ => return false,
    };
    !common.treat_as_char
        && matches!(
            common.text_wrap,
            TextWrap::BehindText | TextWrap::InFrontOfText
        )
}

/// 분할된 문단 기준 자리차지 표의 이어지는 조각 바로 뒤 문단이 소비할 앞 간격.
///
/// 이어지는 조각은 단 위끝에서 시작하고, 뒤 문단의 상단도 그 단 위끝이다. 앞 간격은 문단
/// 상단에서 재므로 글줄 원점은 `max(단 위끝 + 앞 간격, 조각 점유 끝)` 이다
/// ([`float_pushed_line_spacing_before`] 와 같은 규칙). 저장 사다리가 뒤 문단 첫 줄을
/// 표 바깥 상자 바로 뒤(host 줄 + 오프셋 + 바깥 여백 + 높이)에 둘 때만 적용한다 — 교육부
/// 보도자료 2쪽은 그 자리에 첫 줄을 두지만, 쪽마다 vpos 를 되감는 저장본(rowbreak-problem-
/// pages 14쪽)은 앞 간격을 더한 자리를 적는다. 조판·출력·저장 사다리 기준이 같은 값을 쓴다.
pub(crate) fn split_float_successor_spacing_before(
    fragment_host: &Paragraph,
    successor: &Paragraph,
    column_top: f64,
    spacing_before: f64,
    fragment_bottom: f64,
) -> Option<f64> {
    let table = fragment_host
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) if is_para_topbottom_float(&table.common) => Some(table),
            _ => None,
        })?;
    // 계산한 빈 호스트는 이어받기 조각의 점유 끝이 앞 간격의 하한을 소유한다.
    // 구현 태그가 있는 옛 줄 위치를 저장 사다리 증거로 사용하지 않는다.
    if computed_fragment_host_uses_column_origin(fragment_host, table) {
        return Some(float_pushed_line_spacing_before(
            column_top,
            spacing_before,
            fragment_bottom,
        ));
    }
    stored_float_successor_at_box_end(fragment_host, table, successor)
        .then(|| float_pushed_line_spacing_before(column_top, spacing_before, fragment_bottom))
}

/// HWPX 안의 첫 조각 높이로는 마지막 쪽의 외곽을 계산할 수 없다.
/// 저장된 빈 줄이 첫 상자 안으로 돌아가지만 실제 이월 끝보다 훨씬 뒤에 있고,
/// 빈 줄에서 다음 본문까지 문단 간격을 포함한 온전한 한 줄이 저장되어 있다면
/// 새 단의 점유 끝을 그 빈 줄 원점으로 삼는다. 같은 값으로 페이지 분배와
/// 출력 양쪽에서 기준을 잡아 빈 줄 간격을 다시 더하지 않도록 한다.
pub(crate) fn split_hwpx_blank_successor_spacing(
    host: &Paragraph,
    blank: &Paragraph,
    following: &Paragraph,
    column_top: f64,
    spacing: (f64, f64),
    fragment_bottom: f64,
    dpi: f64,
) -> Option<f64> {
    let limit = stored_blank_start_limit(host, blank, following, spacing, dpi)?;
    let end = super::px_to_hwpunit(fragment_bottom - column_top, dpi);
    (end < limit).then(|| float_pushed_line_spacing_before(column_top, spacing.0, fragment_bottom))
}

/// 저장된 다음 줄과 일치하는 온전한 빈 줄 앞의 경계(HU).
fn stored_blank_start_limit(
    host: &Paragraph,
    blank: &Paragraph,
    following: &Paragraph,
    spacing: (f64, f64),
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let [Control::Table(table)] = host.controls.as_slice() else {
        return None;
    };
    let ([anchor], [gap], [next]) = (
        host.line_segs.as_slice(),
        blank.line_segs.as_slice(),
        following.line_segs.as_slice(),
    ) else {
        return None;
    };
    let (spacing_before, spacing_after) = spacing;
    let heading = host.column_type == ColumnBreakType::Page
        && !host.text.trim().is_empty()
        && anchor.vertical_pos == 0
        && anchor.segment_width == gap.segment_width
        && signed_hwpunit(table.common.vertical_offset) > 0
        && host.para_shape_id == blank.para_shape_id
        && spacing_before == 0.0
        && spacing_after > 0.0;
    let empty = host.column_type == ColumnBreakType::None
        && host.text.trim().is_empty()
        && anchor.segment_width == 0
        && spacing_before > 0.0
        && spacing_after == 0.0;
    if !(empty || heading)
        || !is_para_topbottom_float(&table.common)
        || !table.repeat_header
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !blank.text.trim().is_empty()
        || !blank.controls.is_empty()
        || following.text.trim().is_empty()
        || !following.controls.is_empty()
        || blank.para_shape_id != following.para_shape_id
        || gap.segment_width <= 0
        || gap.segment_width != next.segment_width
        || gap.line_height <= 0
        || gap.line_spacing <= 0
        || blank.column_type != ColumnBreakType::None
        || following.column_type != ColumnBreakType::None
        || [host, blank, following].iter().any(|p| {
            p.cell_format_vpos_dirty
                || p.stored_text_partition_is_dirty()
                || p.line_segs[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
    {
        return None;
    }
    let paragraph_spacing = super::px_to_hwpunit(spacing_before + spacing_after, dpi);
    let step = gap
        .line_height
        .checked_add(gap.line_spacing)?
        .checked_add(paragraph_spacing)?;
    if anchor.vertical_pos < gap.vertical_pos
        && gap.vertical_pos < stored_float_box_end(host, table)?
        && gap.vertical_pos.checked_add(step)? == next.vertical_pos
    {
        gap.vertical_pos.checked_sub(step)
    } else {
        None
    }
}

/// 이월된 표의 제목 줄과 그 문단의 뒤 간격은 첫 쪽에서 이미 소비했다.
/// 그 뒤 빈 줄이 원래 제목과 같은 문단 모양과 온전한 줄 전진을 유지한 경우만 적용한다.
pub(crate) fn split_hwpx_heading_owns_after(
    host: &Paragraph,
    blank: Option<&Paragraph>,
    following: Option<&Paragraph>,
    spacing: (f64, f64),
    dpi: f64,
) -> bool {
    let (Some(blank), Some(following)) = (blank, following) else {
        return false;
    };
    spacing.1 > 0.0
        && stored_blank_start_limit(host, blank, following, spacing, dpi)
            .is_some_and(|limit| limit > 0)
}

/// 저장된 문단 기준 표의 바깥 상자와 바로 뒤 글줄이 같은 경계에서 만나는지 확인한다.
pub(crate) fn stored_float_successor_at_box_end(
    host: &Paragraph,
    table: &Table,
    successor: &Paragraph,
) -> bool {
    successor.line_segs.first().is_some_and(|line| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && stored_float_box_end(host, table) == Some(line.vertical_pos)
    })
}

/// 끝 조각이 실제로 소비한 단 흐름과 뒤 문단의 저장 시작이 같은 원점인지 확인한다.
pub(crate) fn stored_float_successor_origin_at_flow_end(
    successor: &Paragraph,
    styles: &super::style_resolver::ResolvedStyleSet,
    flow_end: f64,
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};

    let line = successor.line_segs.first()?;
    let style = styles.para_styles.get(successor.para_shape_id as usize)?;
    if successor.column_type != ColumnBreakType::None
        || successor.cell_format_vpos_dirty
        || style.page_break_before
        || line.is_first_line_of_page()
        || line.is_first_line_of_column()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
        || !flow_end.is_finite()
        || flow_end <= 0.0
        || !style.spacing_before.is_finite()
        || style.spacing_before < 0.0
        || successor
            .source_line_seg_vertical_pos
            .as_ref()
            .is_some_and(|source| source.first() != Some(&line.vertical_pos))
    {
        return None;
    }
    // 조각의 실수 픽셀 합을 정수로 절삭하면 한 저장 단위의 차이가
    // 두 단위로 바뀔 수 있다. 끝 조각의 원점은 절삭하기 전 좌표에서 대조한다.
    let source_start = hwpunit_to_px(line.vertical_pos, dpi);
    let flow_start = flow_end + style.spacing_before;
    let tolerance = hwpunit_to_px(1, dpi) + f64::EPSILON * source_start.abs().max(1.0) * 4.0;
    ((source_start - flow_start).abs() <= tolerance).then_some(line.vertical_pos)
}

pub(crate) fn stored_float_box_end(host: &Paragraph, table: &Table) -> Option<i32> {
    let line = host.line_segs.first().filter(|line| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    })?;
    let box_end = i64::from(line.vertical_pos)
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    i32::try_from(box_end).ok()
}

/// 저장 줄 없이 재조판한 host의 이어받기 표는 현재 단 위끝을 앞 간격의 원점으로 쓴다.
/// 공백 글줄과 TAC 형제는 첫 조각에서 이미 소비됐으므로 끝 조각 뒤에서 원점을 다시 열지 않는다.
/// 가시 본문·실제 저장 줄·둘 이상의 흐름 개체·음수 오프셋은 기존 원점 계약을 유지한다.
pub(crate) fn computed_fragment_host_uses_column_origin(para: &Paragraph, table: &Table) -> bool {
    computed_empty_table_host(para, table)
        || (!para.layout_object_projection
            && para
                .text
                .chars()
                .all(|ch| ch.is_whitespace() || ch.is_control() || ch == '\u{FFFC}')
            && crate::renderer::is_unstored_whitespace_object_host(para)
            && is_para_topbottom_float(&table.common)
            && matches!(table.common.vert_align, VertAlign::Top)
            && signed_hwpunit(table.common.vertical_offset) >= 0)
}

/// With no line box, an empty block host places its sole flow table
/// inside the before/after space already reserved by table formatting. Text and
/// whitespace hosts retain their own line boxes; negative/absolute positions
/// and saved frames have different origins.
pub(crate) fn reflow_empty_table_host(para: &Paragraph, table: &Table) -> bool {
    para.line_segs.is_empty() && computed_empty_table_host(para, table)
}

/// 저장 줄 없이 재조판한 빈 문단의 계산 줄을 글자처럼 취급한 표가 채우고, 문단 기준
/// 자리차지 표 하나가 함께 있는 호스트. 자리차지 표는 계산 줄과 같은 문단 위끝에서
/// 세로 오프셋으로 놓이며, 줄과 표는 병렬로 점유한다. 문단 끝은 둘 중 아래쪽이다.
/// 줄의 높이는 글자처럼 취급한 표가 정하므로, 빈 호스트처럼 표 높이를 줄에 예약하지 않는다.
pub(crate) fn computed_inline_line_float_host(para: &Paragraph, table: &Table) -> bool {
    let mut inline_tables = 0usize;
    let mut float_tables = 0usize;
    for control in para.controls.iter().filter(|control| {
        !control_leaves_table_anchor_empty(control) && !is_non_flow_decoration(control)
    }) {
        match control {
            Control::Table(other) if other.common.treat_as_char => inline_tables += 1,
            Control::Table(other) if is_para_topbottom_float(&other.common) => float_tables += 1,
            _ => return false,
        }
    }
    para.text.is_empty()
        && !para.layout_object_projection
        && para.line_segs.iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        && inline_tables > 0
        && float_tables == 1
        && is_para_topbottom_float(&table.common)
        && matches!(table.common.vert_align, VertAlign::Top)
        && signed_hwpunit(table.common.vertical_offset) >= 0
}

/// 계산 줄은 현재 글자·문단 모양에서 구성한다. 캐시에 남은 옛 줄 높이는
/// 독립 저장 사다리가 아니며, 줄 부재와 같은 재조판 계약으로 처리한다.
pub(crate) fn computed_empty_table_host(para: &Paragraph, table: &Table) -> bool {
    // 구역·단 설정은 표 앵커와 함께 저장되지만 가시 글줄이나 개체가 아니다.
    // 글앞·글뒤 장식도 흐름을 점유하지 않는다.
    // 실제 표 하나만 이 빈 호스트의 포맷 상자를 소유한다.
    let mut objects = para.controls.iter().filter(|control| {
        !control_leaves_table_anchor_empty(control) && !is_non_flow_decoration(control)
    });
    let only_table = matches!(objects.next(), Some(Control::Table(_))) && objects.next().is_none();
    para.text.is_empty()
        // An implementation-tagged LineSeg still describes a computed line.
        // Lack of a trustworthy saved anchor does not erase that line box.
        // 개체 흐름이 확정한 투영 줄은 별도 원점 소유자가 있다. 저장 줄의
        // 좌표 이동에 붙인 구현 태그를 새 빈 줄로 해석하지 않는다.
        && !para.layout_object_projection
        && para.line_segs.iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
        && only_table
        && is_para_topbottom_float(&table.common)
        && matches!(table.common.vert_align, VertAlign::Top)
        && signed_hwpunit(table.common.vertical_offset) >= 0
}

/// 빈 HWPX 호스트의 자리차지 표 뒤에서 다음 빈 문단은 표의 바깥
/// 아래끝에서 자기 줄을 연다. 호스트의 뒤 간격을 표 밖에 다시 더하지 않는다.
pub(crate) fn computed_table_host_skips_after_before_blank(
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> bool {
    computed_empty_table_host(para, table)
        && next.is_some_and(|next| {
            next.text.is_empty()
                && next.controls.is_empty()
                && crate::renderer::para_has_no_stored_line_segs(next)
        })
}

/// 재조판한 빈 호스트에는 표 바깥 상자를 대신 소유하는 저장 줄이 없다.
/// 새 물리 조각은 바깥여백을 소유한다. 계산한 빈 호스트에는 저장된
/// 조각 원점이 없으므로 행 내부 컷도 새 쪽의 바깥 상자를 다시 연다.
/// 공개 `paper_square_split` HWPX/HWP의 첫/이어받기 Print PDF 괘선 차이가
/// 정확히 283HU이며, 예산과 출력은 이 판정을 함께 사용한다.
pub(crate) fn computed_rowbreak_owns_outer_frame(
    para: &Paragraph,
    table: &Table,
    _start_cut: &[usize],
) -> bool {
    table.layout_page_break() == TablePageBreak::RowBreak && computed_empty_table_host(para, table)
}

/// 선언이 실제 저장 행 점유의 비끝 prefix를 소유하면, 전체 표 높이가 아니다.
pub(crate) fn stored_rowbreak_owns_fragment_outer_frame(para: &Paragraph, table: &Table) -> bool {
    stored_row_grid::owns_fragment_outer_frame(para, table)
}

/// 빈 개체 앵커는 글줄을 점유하지 않고 표 포맷의 앞/뒤 간격을 소비한다.
/// 폭 0 저장 줄의 vpos는 이전 흐름 위치일 수 있으므로 새 단의 원점을 덮지 않는다.
/// 이 전환은 명시적 쪽·단 나누기로 새 프레임을 여는 통째 표에 적용한다.
/// 같은 프레임 안의 저장 표는 폭 0이어도 원본 줄 원점을 계속 소유한다.
/// 분할 표의 저장 앵커는 원본 조각의 컷·높이·단을 소유하므로 통째 표 상자로
/// 치환하지 않는다. 일반 저장 글줄·음수 오프셋·절대 좌표도 기존 계약을 유지한다.
pub(crate) fn empty_table_host_uses_formatted_box(para: &Paragraph, table: &Table) -> bool {
    reflow_empty_table_host(para, table)
        || (table.layout_page_break() == TablePageBreak::None
            && matches!(
                para.column_type,
                crate::model::paragraph::ColumnBreakType::Page
                    | crate::model::paragraph::ColumnBreakType::Column
            )
            && object_only_saved_table_anchor(para, table)
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && para.line_segs.iter().all(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            && table.common.vert_align == VertAlign::Top
            && signed_hwpunit(table.common.vertical_offset) >= 0)
}

/// 저장 원점이 별도로 입증되어야 하는 통째 빈 개체 앵커의 속성 계약.
fn saved_whole_empty_table_anchor(para: &Paragraph, table: &Table) -> bool {
    table.layout_page_break() == TablePageBreak::None && saved_empty_table_anchor_props(para, table)
}

/// [#7620] 쪽 나눔 속성을 뺀 빈 개체 앵커의 저장 계약. 쪽 경계 나눔은 분할을 허용할 뿐
/// 그 표가 실제로 나뉜다는 뜻이 아니다 — 통째 수용 여부는 호출자의 whole-fit 판정이 정한다.
fn saved_empty_table_anchor_props(para: &Paragraph, table: &Table) -> bool {
    object_only_saved_table_anchor(para, table)
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && para.line_segs.iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
        && table.common.vert_align == VertAlign::Top
        && signed_hwpunit(table.common.vertical_offset) >= 0
}

/// 빈 개체 앵커 문단의 저장 사다리가 표 바깥 여백 상자를 담지 않는다.
///
/// 한컴 저장본은 다음 문단을 바깥 여백 상자(위 여백 + 표 + 아래 여백) 아래에 두거나 새 쪽
/// 원점으로 되감는다. 편집 vpos 재계산(`recalculate_section_vpos`)은 이 앵커를 한 줄
/// (`lh + ls`)로만 잇는다. 단 맨 위 폴백은 사다리가 상자를 담는다고 보고 위 여백을 그림
/// 위치에만 더하므로(#4068), 이 사다리에서는 다음 문단이 표 아랫부분과 겹친다.
pub(crate) fn empty_table_anchor_ladder_lacks_outer_box(
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> bool {
    let stored_vpos = |para: &Paragraph| {
        para.line_segs
            .first()
            .filter(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            .map(|line| line.vertical_pos)
    };
    let (Some(host), Some(next)) = (stored_vpos(para), next.and_then(stored_vpos)) else {
        return false;
    };
    // 구역·단 설정은 앵커 줄에 내용을 더하지 않는다.
    let mut objects = para
        .controls
        .iter()
        .filter(|control| !control_leaves_table_anchor_empty(control));
    let only_table = matches!(objects.next(), Some(Control::Table(_))) && objects.next().is_none();
    let outer_box = i32::from(table.outer_margin_top)
        .saturating_add(signed_hwpunit(table.common.height))
        .saturating_add(i32::from(table.outer_margin_bottom));
    only_table
        && para.text.is_empty()
        && para.line_segs.len() == 1
        && table.layout_page_break() == TablePageBreak::None
        && is_para_topbottom_float(&table.common)
        && table.common.vert_align == VertAlign::Top
        && signed_hwpunit(table.common.vertical_offset) >= 0
        && (host..host.saturating_add(outer_box)).contains(&next)
}

/// 실제 예약에서 선택한 저장 원점 증거를 첫 조각도 그대로 소비한다.
pub(crate) fn empty_table_host_uses_shared_formatted_box(
    para: &Paragraph,
    table: &Table,
    placement: Option<&ParagraphFloatPlacement>,
) -> bool {
    placement.is_some_and(|plan| {
        matches!(
            plan.flow,
            ParagraphFloatFlow::EmptyHost | ParagraphFloatFlow::ComputedEmptyHost { .. }
        )
    }) || empty_table_host_uses_formatted_box(para, table)
        || (saved_whole_empty_table_anchor(para, table)
            && placement.is_some_and(|plan| {
                plan.flow == ParagraphFloatFlow::Exclusion && plan.stored_host_origin.is_some()
            }))
}

/// 쪽·종이 기준 표의 외곽 여백을 포함한 가시 원점과 흐름 하단.
/// 예약과 paint가 같은 가장자리 정렬 결과를 소비한다.
pub(crate) fn absolute_table_vertical_geometry(
    table: &Table,
    ref_y: f64,
    ref_h: f64,
    height: f64,
    dpi: f64,
) -> (f64, f64) {
    // 쪽 아래에 맞춘 표의 음수 오프셋은 본문 아래로 밀어내는 값이다. '쪽 영역 안으로 제한'이면
    // 바깥 상자는 본문 아래끝을 넘지 않는다(한/글 2020: 안산시 지역보건의료계획 결과보고 1쪽
    // 부서명 표 — 오프셋 -291HU, 바깥 상자 아래끝 = 본문 아래끝).
    let offset_hu = signed_hwpunit(table.common.vertical_offset);
    let keeps_inside_body = table.common.flow_with_text
        && table.common.vert_rel_to == VertRelTo::Page
        && table.common.vert_align == VertAlign::Bottom;
    let offset = hwpunit_to_px(
        if keeps_inside_body {
            offset_hu.max(0)
        } else {
            offset_hu
        },
        dpi,
    );
    let top_margin = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom_margin = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let top = match table.common.vert_align {
        VertAlign::Top | VertAlign::Inside => ref_y + offset + top_margin,
        VertAlign::Center => ref_y + (ref_h - height) / 2.0 + offset,
        VertAlign::Bottom | VertAlign::Outside => ref_y + ref_h - height - offset - bottom_margin,
    };
    (top, top + height + bottom_margin)
}

/// [#8554] 쪽·용지 기준 자리차지(비-TAC) 표의 띠 아래끝(px, 바깥 아래 여백 포함).
/// 본문 흐름이 이 표의 host 에 이르렀을 때 띠 아래로 점프하는 기준(`calculate_shape_reserved_heights`)과
/// 같은 높이·좌표식이다. 문단 기준 표·다른 배치는 `None`.
pub(crate) fn absolute_topbottom_table_band_bottom_px(
    table: &Table,
    body_y: f64,
    body_height: f64,
    page_height: f64,
    dpi: f64,
) -> Option<f64> {
    if table.common.treat_as_char || table.common.text_wrap != TextWrap::TopAndBottom {
        return None;
    }
    let (ref_y, ref_h) = match table.common.vert_rel_to {
        VertRelTo::Page => (body_y, body_height),
        VertRelTo::Paper => (0.0, page_height),
        VertRelTo::Para => return None,
    };
    let height_hu =
        stored_square_top_band::table_reserved_height_hu(table).max(table.common.height);
    let height = hwpunit_to_px(height_hu.min(i32::MAX as u32) as i32, dpi);
    Some(absolute_table_vertical_geometry(table, ref_y, ref_h, height, dpi).1)
}

/// 이미 위에서 배제·배치한 쪽 기준 자리차지 표의 빈 앵커 줄은 원래
/// 저장 사다리의 독립 줄이다. 셀 높이 또는 표 높이로 진행량을 대체하지 않는다.
pub(crate) fn stored_absolute_table_host_after_band(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    col_top: f64,
    host_top: f64,
    band_bottom: f64,
    dpi: f64,
) -> bool {
    if table.common.treat_as_char
        || table.common.text_wrap != TextWrap::TopAndBottom
        || !matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
        || !para.text.is_empty()
        || para.controls.len() != 1
        || para.stored_text_partition_is_dirty()
        || host_top + 0.5 < band_bottom
    {
        return false;
    }
    let Some(line) = stored_empty_flow_line(para) else {
        return false;
    };
    let Some(next) = next.filter(|next| {
        !next.text.trim().is_empty()
            && next.controls.is_empty()
            && next.column_type == crate::model::paragraph::ColumnBreakType::None
            && !next.stored_text_partition_is_dirty()
    }) else {
        return false;
    };
    let Some(successor) = next.line_segs.first().filter(|line| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    }) else {
        return false;
    };
    let source_top = col_top + hwpunit_to_px(line.vertical_pos, dpi);
    let end =
        i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing);
    line.segment_width > 0
        && line.line_height > 0
        && line.line_height + line.line_spacing > 0
        && source_top > band_bottom + 0.5
        && (source_top - host_top).abs() <= 0.5
        && end == i64::from(successor.vertical_pos)
}

/// 쪽·용지 기준 자리차지(비-TAC) 표의 띠에 저장 줄이 걸렸거나 띠 아래끝에 놓인 빈 host —
/// 다음 문단의 저장 첫 줄이 「띠 아래끝 + host 줄 전진」에 있으면 한/글은 host 줄을 띠 아래의
/// 독립 줄로 뒀다([#8554] 배치 규칙). 조판이 같은 줄을 흐름에 싣도록 띠 아래끝(본문 위끝
/// 기준 px)과 host 줄 전진(`줄높이 + 줄간격`, HU)을 돌려준다.
///
/// 36400525 결재문서 1쪽: 쪽 기준 머리 표(오프셋 2 + 바깥 위 138 + 높이 26454 + 바깥 아래
/// 138 = 26732)의 빈 host 줄은 저장 vpos 0(띠 안)이고, 다음 문단 저장 vpos 는
/// 28332 = 26732 + 1000 + 600 이다. 다음 문단이 띠 아래끝에 바로 붙는 문서(쪽 아래 고정 틀
/// 등)는 host 줄이 띠 아래로 가지 않았으므로 해당하지 않는다.
///
/// [#8481] 1613000-202500122 차례 쪽: 용지 기준 머리 표(오프셋 0, 높이 12974)의 아래끝은
/// 본문 위끝(10488) 기준 2486 이고, 빈 host 줄의 저장 vpos 가 바로 그 2486 이다. 다음 문단
/// 저장 vpos 는 4086 = 2486 + 1000 + 600 — host 줄이 띠 아래끝에서 자기 줄 상자를 차지한다.
/// `body_y`·`page_height` 는 용지 기준 띠를 본문 위끝 기준으로 옮기는 데 쓴다.
pub(crate) fn page_band_pushed_empty_host_line(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    body_y: f64,
    body_height: f64,
    page_height: f64,
    dpi: f64,
) -> Option<(f64, i32)> {
    let stored = |seg: &&crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    // 글자처럼 취급하는 개체가 줄을 소유하면 빈 host 줄이 아니다 — 그 줄의 전진은 개체가 한다
    // (exam_eng 1쪽: 용지 기준 머리 표 아래의 TAC 표 줄).
    let line_owned_by_inline_object = para.controls.iter().any(|control| match control {
        Control::Table(inline) => inline.common.treat_as_char,
        Control::Picture(picture) => picture.common.treat_as_char,
        Control::Shape(shape) => shape.common().treat_as_char,
        Control::Equation(_) => true,
        _ => false,
    });
    if matches!(table.common.vert_rel_to, VertRelTo::Para)
        || para_has_non_whitespace_text(para)
        || para.line_segs.len() != 1
        || line_owned_by_inline_object
    {
        return None;
    }
    let seg = para.line_segs.first().filter(stored)?;
    let successor = next?.line_segs.first().filter(stored)?;
    // 본문 위끝 기준 띠 아래끝. 용지 기준 띠가 본문 위끝보다 위에서 끝나면 본문 흐름과 무관하다.
    let band_bottom =
        absolute_topbottom_table_band_bottom_px(table, body_y, body_height, page_height, dpi)?
            - body_y;
    if band_bottom <= 0.5 {
        return None;
    }
    let advance = seg.line_height.max(0) + seg.line_spacing.max(0);
    let expected = crate::renderer::px_to_hwpunit(band_bottom, dpi) + advance;
    (hwpunit_to_px(seg.vertical_pos, dpi) <= band_bottom + 0.5
        && (successor.vertical_pos - expected).abs() <= 2)
        .then_some((band_bottom, advance))
}

/// 쪽·용지 기준 자리차지(비-TAC) 표의 빈 host 줄이 띠 **위**에 남았는가 — 저장 줄 상자가 띠
/// 위끝 앞에서 끝나고 다음 문단의 저장 첫 줄이 띠 아래끝에 있다. 표가 밀어낸 줄이 아니므로
/// 띠 아래에서 그 줄을 다시 세지 않는다([`page_band_pushed_empty_host_line`] 의 반대 경우).
///
/// 36321423(#10247)을 한/글 2020 으로 다시 저장한 파일: host 줄 21318 + 1200 = 22518 < 띠 위끝 22837,
/// 다음 문단 33546 = 22837 + 140 + 9717 + 852. Print 도 다음 글을 띠 아래끝에 그린다.
pub(crate) fn page_band_leaves_empty_host_line_above(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    body_y: f64,
    body_height: f64,
    page_height: f64,
    dpi: f64,
) -> bool {
    let stored = |seg: &&crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    let [seg] = para.line_segs.as_slice() else {
        return false;
    };
    let (Some(seg), Some(successor), Some(band_bottom)) = (
        Some(seg).filter(stored),
        next.and_then(|next| next.line_segs.first()).filter(stored),
        absolute_topbottom_table_band_bottom_px(table, body_y, body_height, page_height, dpi),
    ) else {
        return false;
    };
    let band_bottom = crate::renderer::px_to_hwpunit(band_bottom - body_y, dpi);
    let band_top = band_bottom
        - table.common.height.min(i32::MAX as u32) as i32
        - i32::from(table.outer_margin_top)
        - i32::from(table.outer_margin_bottom);
    !para_has_non_whitespace_text(para)
        && seg.vertical_pos.saturating_add(seg.line_height.max(0)) <= band_top
        && (successor.vertical_pos - band_bottom).abs() <= 2
}

/// [#8859] 뒤 문단의 저장 첫 줄이 빈 host 의 저장 줄 끝(`vpos + 줄 높이 + 줄간격`)에서
/// 바로 시작하는가. 저장 사다리가 뒤 글을 host 줄 바로 아래 — 양수 오프셋 표 위 틈 — 에
/// 두었다는 증거다.
fn stored_following_starts_at_host_row_end(host: &Paragraph, following: &Paragraph) -> bool {
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let Some(host_row) = host
        .line_segs
        .iter()
        .find(|segment| segment.tag & synthetic == 0)
    else {
        return false;
    };
    let Some(first) = following
        .line_segs
        .first()
        .filter(|segment| segment.tag & synthetic == 0)
    else {
        return false;
    };
    let host_end = i64::from(host_row.vertical_pos)
        + i64::from(
            host_row
                .line_height
                .saturating_add(host_row.line_spacing)
                .max(0),
        );
    !following.stored_text_partition_is_dirty() && i64::from(first.vertical_pos) == host_end
}

/// A positive-offset empty host float whose next body paragraph is generated, or
/// whose stored first row starts right at the host row end. Hancom consumes the empty host's physical row,
/// lays that body paragraph in the remaining gap above the float, then resumes
/// ordinary flow below the float.
///
/// Returns the stored host row's `(vertical_pos, line_height + line_spacing)`.
/// The first coordinate anchors the float; their sum anchors the generated text.
pub(crate) fn empty_offset_float_deferred_text_ladder_hu(
    host: &Paragraph,
    table: &Table,
    following: &Paragraph,
) -> Option<(i32, i32)> {
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && ch != '\u{FFFC}')
    };

    let qualifies = is_para_topbottom_float(&table.common)
        && table.common.flow_with_text
        && signed_hwpunit(table.common.vertical_offset) > 0
        && host.controls.len() == 1
        && !has_non_whitespace_text(host)
        && has_non_whitespace_text(following)
        // HWPX 원본에 linesegarray가 없어도 parser가 계산 segment를 보충한다.
        // 저장 segment 가 있으면 그 위치가 우선한다 — 저장 첫 줄이 host 줄 끝에서 바로
        // 시작할 때만 이 규칙과 같은 자리(표 위 틈)를 말한다([#8859], 결재문서 36379333
        // 2쪽: host vpos 0·줄 1400HU, 제목 저장 vpos 1400, 표 위끝 3629HU — 한/글 PDF 도
        // 제목을 표 위 틈에 둔다). 다른 자리를 가리키는 저장 줄은 종전대로 제외한다.
        && (following.line_segs.iter().all(|segment| {
            segment.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        }) || stored_following_starts_at_host_row_end(host, following));
    let first_line_height = following.line_segs.first()?.line_height;
    let table_top =
        i64::from(signed_hwpunit(table.common.vertical_offset)) + i64::from(table.outer_margin_top);
    qualifies.then(|| {
        host.line_segs
            .iter()
            .find(|segment| {
                segment.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            // 첫 계산 줄조차 표 위에 들어가지 않으면 표 뒤의 정상 흐름을 쓴다.
            // 양수 오프셋이라는 이유만으로 본문을 앞으로 보내면 작은 틈에서 겹친다.
            .filter(|segment| {
                first_line_height > 0
                    && i64::from(
                        segment
                            .line_height
                            .saturating_add(segment.line_spacing)
                            .max(0),
                    ) + i64::from(first_line_height)
                        <= table_top
            })
            .map(|segment| {
                (
                    segment.vertical_pos,
                    segment
                        .line_height
                        .saturating_add(segment.line_spacing)
                        .max(0),
                )
            })
    })?
}

/// [#6366] 원본 HWPX 문단 기준 글앞으로 다행·다열 표가 `flowWithText` 이면
/// 데코레이션 Shape 단축에서 빼 쪽 분할에 참여한다.
///
/// 모든 `flowWithText` 글앞으로/글뒤로 표에 열면 #5918 쪽수가 늘고
/// text-overlap 기준선이 커진다. 한글 6쪽 정합 픽스처
/// (`2700727_animal_facility_standards.hwpx` pi=9)만 연다: 원본 HWPX,
/// 비-TAC, IN_FRONT_OF_TEXT, vert=문단, horz=문단, 40행 이상 6열 이상.
/// #5918 의 4×5·31×7 글앞으로 표는 데코레이션으로 남긴다.
pub(crate) fn original_hwpx_infront_para_flow_paginates(
    original_hwpx: bool,
    table: &Table,
) -> bool {
    original_hwpx
        && !table.common.treat_as_char
        && table.common.flow_with_text
        && matches!(table.common.text_wrap, TextWrap::InFrontOfText)
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        && matches!(table.common.horz_rel_to, HorzRelTo::Para)
        && table.row_count >= 40
        && table.col_count >= 6
}

/// 표의 바깥 상자 아래에 저장된 빈 호스트 줄. 다음 번호 문단의 줄 기록이 없어도
/// 앞 문단의 마지막 줄과 표/캡션의 실제 저장 높이로 그 원점을 증명할 수 있다.
/// #10522 시설오염 보고서 80쪽: 8000 + 400 + 11213 + 1850 + 282 = 21745HU.
pub(crate) fn stored_empty_rowbreak_host_before_unstored_text(
    native_stored_layout: bool,
    para: &Paragraph,
    table: &Table,
    previous: Option<&Paragraph>,
    next: Option<&Paragraph>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let previous = previous?;
    let next = next?;
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    let before = previous.line_segs.last()?;
    if !native_stored_layout
        || !para.text.is_empty()
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
        || !is_para_topbottom_float(&table.common)
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.common.vertical_offset != 0
        || !table
            .caption
            .as_ref()
            .is_some_and(|caption| caption.direction == crate::model::shape::CaptionDirection::Top)
        || !next.line_segs.is_empty()
        || !crate::renderer::layout::para_has_non_whitespace_text(next)
        || !previous.controls.is_empty()
        || [para, previous, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || [host, before].iter().any(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.line_spacing < 0
        })
        || host.segment_width <= 0
    {
        return None;
    }
    let previous_after = crate::renderer::px_to_hwpunit(
        styles
            .para_styles
            .get(previous.para_shape_id as usize)?
            .spacing_after,
        dpi,
    );
    let frame_end = i64::from(before.vertical_pos)
        + i64::from(before.line_height)
        + i64::from(before.line_spacing)
        + i64::from(previous_after)
        + i64::from(table.common.height)
        + stored_empty_host_frame::stored_vertical_caption_hu(table)?
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    if frame_end != i64::from(host.vertical_pos) {
        return None;
    }
    // 종료 경로는 호스트의 뒤 간격과 다음 문단의 앞 간격을 이미 소비한다.
    // 저장 빈 줄의 독립 몫만 추가해 다음 번호 문단과 뒤 표 위치를 보존한다.
    let host_after = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_after;
    let next_before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let advance = host
        .line_height
        .checked_add(host.line_spacing)?
        .checked_sub(crate::renderer::px_to_hwpunit(
            host_after + next_before,
            dpi,
        ))?;
    (advance > 0).then_some(advance)
}

/// Stored host-line evidence for the narrow native-HWP RowBreak flow contract (#2439).
///
/// The returned value is the non-synthetic stored line advance in HWPUNIT.  Callers may combine
/// it with the positive object offset for pagination, or with the painted lane bottom and outer
/// bottom for layout.  Keeping the structural predicate here prevents typeset/full/partial layout
/// from drifting apart.  A broad empty-host outer-margin rule is disproven by #2097.
pub(crate) fn native_empty_host_rowbreak_line_advance_hu(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
) -> Option<i32> {
    let next = next_para.filter(|next| next.controls.is_empty())?;
    native_folded_empty_rowbreak_host_advance_hu(native_hwp5_layout, para, table, next)
}

/// 빈 저장 앵커에 속한 반복 격자의 끝 행은 원본 셀 높이 안에서 물리 띠를 닫는다.
/// 실제 글줄과 다음 조각의 소유는 내용 컷이 정한다.
pub(crate) fn native_repeat_grid_terminal_row_height_hu(
    native_hwp5_layout: bool,
    host: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> Option<i32> {
    if !table.repeat_header || table.common.horz_rel_to != HorzRelTo::Column {
        return None;
    }
    native_empty_host_rowbreak_line_advance_hu(native_hwp5_layout, host, table, next)?;
    let row = table.row_count.checked_sub(1)?;
    table
        .cells
        .iter()
        .filter(|cell| cell.row == row)
        .try_fold(0_i32, |height, cell| {
            if cell.row_span != 1
                || cell.dirty_flag
                || cell.paragraphs.iter().any(|paragraph| {
                    !paragraph.controls.is_empty()
                        || crate::renderer::para_has_no_stored_line_segs(paragraph)
                })
            {
                return None;
            }
            Some(height.max(i32::try_from(cell.height).ok()?))
        })
        .filter(|height| *height > 0)
}

/// 저장 줄 사다리가 상자 높이를 포함하지 않는 연속 배치에서, 다음 문단이
/// 실제 글줄 앞에 두 자리차지 표를 갖는지 확인한다. 앵커 표가 통째 들어갈 때
/// 자신의 양수 오프셋과 바깥 여백을 분할 예약 없이 별도 상자로 소비한다.
pub(crate) fn native_empty_rowbreak_before_stored_float_stack(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> bool {
    let Some(next) = next else { return false };
    let [Control::Table(first), Control::Table(second)] = next.controls.as_slice() else {
        return false;
    };
    !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && is_para_topbottom_float(&first.common)
        && is_para_topbottom_float(&second.common)
        && signed_hwpunit(first.common.vertical_offset) == 0
        && signed_hwpunit(second.common.vertical_offset) > 0
        && native_folded_empty_rowbreak_host_advance_hu(native_hwp5_layout, para, table, next)
            .is_some()
}

fn native_folded_empty_rowbreak_host_advance_hu(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next: &Paragraph,
) -> Option<i32> {
    rowbreak_empty_host_line_advance_hu(native_hwp5_layout, para, table, next, true, 0, 0, false)
}

/// 같은 문단의 어울림 개체가 표의 세로 오프셋이 비운 띠 안에 통째로 드는가. 그런 개체는 표
/// 바깥 상자의 자리를 바꾸지 않는다(문서 #1086 1쪽: 로고 묶음 높이 5174, 표 오프셋 5460).
fn fits_in_offset_band(common: &crate::model::shape::CommonObjAttr, offset_hu: i32) -> bool {
    let top = signed_hwpunit(common.vertical_offset);
    !common.treat_as_char
        && common.text_wrap == TextWrap::Square
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top
        && top >= i32::from(common.margin.top)
        && i64::from(top) + i64::from(common.height) + i64::from(common.margin.bottom)
            <= i64::from(offset_hu)
}

/// 쪽 맨 위 빈 host 의 저장 줄이 자리차지 표의 바깥 상자 바로 아래에 있고, 다음 문단이 그 줄
/// 상자와 자기 문단 앞 간격 뒤에서 시작할 때의 host 줄 전진량.
///
/// 저장 줄이 표의 양수 오프셋까지 품은 절대 자리를 적으므로 표 아래 흐름은 오프셋과 host 줄을
/// 함께 소비한다(문서 #610 1쪽: 5036 = 508 + 283 + 3962 + 283, 9152 = 5036 + 1500 + 1200 + 1416).
pub(crate) fn stored_page_top_empty_host_line_advance_hu(
    stored_layout: bool,
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let next = next?;
    let offset = signed_hwpunit(table.common.vertical_offset);
    let objects = para
        .controls
        .iter()
        .filter(|control| match control {
            Control::Table(_) | Control::Equation(_) => true,
            Control::Picture(picture) => !fits_in_offset_band(&picture.common, offset),
            Control::Shape(shape) => !fits_in_offset_band(shape.common(), offset),
            _ => false,
        })
        .count();
    let ([line], Some(follow)) = (para.line_segs.as_slice(), next.line_segs.first()) else {
        return None;
    };
    if !stored_layout
        || !para.text.is_empty()
        || objects != 1
        || offset <= 0
        || table.caption.is_some()
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || para.stored_text_partition_is_dirty()
        || next.stored_text_partition_is_dirty()
        || [line, follow].iter().any(|seg| {
            seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || seg.line_height <= 0
                || seg.segment_width <= 0
        })
    {
        return None;
    }
    let advance = line.line_height.checked_add(line.line_spacing)?;
    let before = super::px_to_hwpunit(
        styles
            .para_styles
            .get(next.para_shape_id as usize)?
            .spacing_before,
        dpi,
    );
    let box_bottom = i64::from(offset)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    (advance > 0
        && i64::from(line.vertical_pos) == box_bottom
        && (i64::from(follow.vertical_pos) - box_bottom - i64::from(advance) - i64::from(before))
            .abs()
            <= 1)
        .then_some(advance)
}

/// 여러 쪽으로 나뉜 빈 host RowBreak 표가 **끝난 뒤** 흐름에 남는 host 줄 전진량.
///
/// 한글은 나뉜 자리차지 표의 마지막 조각 아래에 host 문단의 줄 상자(`lh + ls`)를 두고
/// 다음 문단을 그 뒤에 잇는다. 저장 사다리 `next.vpos - host.vpos == lh + ls`
/// (#2808 판별자)가 그 줄이 실제 흐름이라는 직접 증거다. #2439 의 양수 오프셋·개체 없는
/// 다음 문단 조건은 표 **앞쪽** 원점·fit 계약(오프셋 가산)의 모양이라, 끝 조각 뒤 계상에는
/// 요구하지 않는다(#687: 오프셋 0, 다음 문단에 글앞으로 TAC 도형 — 한컴 4쪽에서
/// 「향후 계획」이 표 끝 + 2252HU). 사다리가 표 높이를 품은 물리 사다리는 등식이 깨져
/// 그대로 배제된다.
pub(crate) fn split_rowbreak_empty_host_terminal_line_advance_hu(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
    host_spacing_after_hu: i32,
    next_spacing_before_hu: i32,
    // 저장 위치가 호스트 줄을 꼬리 조각 아래에 두었는가. 칸 나눔 표도 같은 줄을 잇는다.
    host_line_follows_tail: bool,
) -> Option<i32> {
    rowbreak_empty_host_line_advance_hu(
        native_hwp5_layout,
        para,
        table,
        next_para?,
        false,
        host_spacing_after_hu,
        next_spacing_before_hu,
        host_line_follows_tail,
    )
}

/// 나뉜 빈 어울림 표의 끝 조각 뒤에 저장된 host 줄.
///
/// host 줄이 본문 폭을 가지고 다음 문단이 정확히 그 줄 상자만큼 아래에서 시작하면, 한/글은
/// 표 옆이 아니라 끝 조각 아래에 host 줄을 놓은 것이다. 사다리가 표 높이를 품으면 성립하지 않는다.
fn square_split_host_line_after_tail<'a>(
    host: &'a Paragraph,
    table: &Table,
    next: &Paragraph,
) -> Option<&'a crate::model::paragraph::LineSeg> {
    use crate::model::paragraph::LineSeg;
    let ([line], Some(after)) = (host.line_segs.as_slice(), next.line_segs.first()) else {
        return None;
    };
    (empty_square_fragment_box(host, table)
        && matches!(host.controls.as_slice(), [Control::Table(_)])
        && table.layout_page_break() == TablePageBreak::RowBreak
        && (line.tag | after.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.segment_width > 0
        && line.vertical_pos > 0
        && line.line_height > 0
        && after.vertical_pos == line.vertical_pos + line.line_height + line.line_spacing)
        .then_some(line)
}

/// 글자 없이 문단 기준 자리차지 표 하나로 시작하는 문단인가.
fn opens_with_topbottom_table(para: &Paragraph) -> bool {
    matches!(para.controls.as_slice(), [Control::Table(table)]
        if is_para_topbottom_float(&table.common))
}

fn rowbreak_empty_host_line_advance_hu(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next: &Paragraph,
    leading_offset_contract: bool,
    host_spacing_after_hu: i32,
    next_spacing_before_hu: i32,
    host_line_follows_tail: bool,
) -> Option<i32> {
    if native_hwp5_layout && !leading_offset_contract {
        if let Some(line) = square_split_host_line_after_tail(para, table, next) {
            return Some(line.line_height + line.line_spacing).filter(|advance| *advance > 0);
        }
    }
    let cell_break_tail = !leading_offset_contract
        && (host_spacing_after_hu > 0 || host_line_follows_tail)
        && table.layout_page_break() == TablePageBreak::CellBreak;
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    };
    if !native_hwp5_layout
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || has_non_whitespace_text(para)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || (!cell_break_tail && table.layout_page_break() != TablePageBreak::RowBreak)
        || (leading_offset_contract && signed_hwpunit(table.common.vertical_offset) <= 0)
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
        || para
            .controls
            .iter()
            .filter(|control| {
                matches!(control, Control::Table(candidate)
                    if is_para_topbottom_float(&candidate.common))
            })
            .count()
            != 1
        // 끝 조각 뒤의 다음 문단이 글자처럼 표 하나만 든 줄이어도 그 저장 줄은 실제
        // 흐름 줄이다(156403546 pi=6: 1×3 글자처럼 표, vpos 20923 = host 17787 + 1900 + 1236).
        || !(has_non_whitespace_text(next)
            // 꼬리 조각 아래로 확인한 호스트 줄이면 다음 문단이 빈 줄이어도 저장 줄이 이어진다.
            || (host_line_follows_tail && next.controls.is_empty())
            // 다음이 빈 앵커여도 그 표는 호스트 줄 아래에서 시작한다. 저장 간격이 아래 등식을
            // 채울 때만 줄로 센다(고용센터 보고서 247쪽 pi=21·22). 개체를 더 품은 문단의 줄은
            // 마지막 개체 뒤에서 따로 놓이므로 여기서 다시 세지 않는다.
            || (host_line_follows_tail
                && para.controls.len() == 1
                && opens_with_topbottom_table(next))
            || (!leading_offset_contract
                && matches!(next.controls.as_slice(), [Control::Table(inline)]
                    if inline.common.treat_as_char))
            // 공백 글자를 저장한 host 줄 뒤에는 글 없는 문단도 그 줄 끝에서 시작한다
            // (문서 이슈 #360 10쪽 pi=100: 33672 = host 32608 + 1500 − 436).
            || (!leading_offset_contract
                && !para.text.is_empty()
                && next.text.is_empty()
                && next.controls.is_empty()))
    {
        return None;
    }

    let host_seg = para
        .line_segs
        .iter()
        .find(|seg| seg.tag & 0x80000000 == 0 && seg.line_height > 0)?;
    // [#7198] 저장 사다리는 줄간격을 **부호 그대로** 담는다. 음수 줄간격을 0 으로 깎으면
    // `next - host == lh + ls` 인 사다리가 등식에서 떨어져, host 줄 전진과 양수 offset 이
    // 흐름에서 빠진다(156467175 1쪽: 448 != 1500, 제목이 한글보다 11.7px 위).
    let advance = host_seg.line_height + host_seg.line_spacing;
    if advance <= 0 {
        return None;
    }
    // [#2808] 저장 vpos ladder 로 한컴이 host 줄 advance 를 실제 흐름에 계상했는지
    // 검증한다. #2439 재현 문서(기계 반복 양식)는 ladder 가 표 높이를 접고
    // `next.vpos - host.vpos == advance` 로 저장되는 반면(= advance 가 실 흐름 증거),
    // 일반 물리 ladder 문서는 델타가 표 높이+offset 을 이미 포함하므로 advance 를
    // 다시 더하면 이중 계상되어 쪽 경계 한 줄이 +1 로 밀린다 (10k r19 회귀 4건).
    let next_vpos = next
        .line_segs
        .iter()
        .find(|seg| seg.tag & 0x80000000 == 0 && seg.line_height > 0)?
        .vertical_pos;
    let residual = i64::from(next_vpos) - i64::from(host_seg.vertical_pos) - i64::from(advance);
    // 이어받은 표 뒤의 공백 host 줄은 원래 문단 뒤 간격까지 저장할 수 있다
    // (농업직업교육 보고서 153쪽: 620 = 줄 300 + 줄간격 120 + 문단 뒤 200HU).
    // 문단 뒤 간격은 호출부가 이미 소비하므로 여기서는 줄의 전진만 반환한다.
    // 행 단위로 나뉜 표의 끝 조각 뒤 host 줄도 같은 사다리를 남긴다(경찰대학 발전방안 45쪽
    // pi=163: 다음 문단 23346 = host 20646 + 줄 1100 + 줄간격 1100 + 문단 뒤 500).
    let has_saved_after = !leading_offset_contract
        && host_spacing_after_hu > 0
        && ((residual - i64::from(host_spacing_after_hu)).abs() <= 1
            // 다음 문단의 저장 첫 줄은 그 문단의 앞 간격 아래에 있다(문서 #616 19쪽: 16072 =
            // host 13172 + 줄 1200 + 줄간격 600 + 문단 뒤 600 + 다음 문단 앞 500).
            || (next_spacing_before_hu > 0
                && (residual
                    - i64::from(host_spacing_after_hu)
                    - i64::from(next_spacing_before_hu))
                .abs()
                    <= 1));
    // 문단 뒤 간격이 없어도 다음 문단의 저장 시작에는 그 문단 위 간격이 들어 있다(고용센터
    // 보고서 247쪽: 53822 = host 51722 + 줄 1000 + 줄간격 800 + 다음 문단 위 300).
    let has_saved_before = host_line_follows_tail
        && host_spacing_after_hu <= 0
        && next_spacing_before_hu > 0
        && (residual - i64::from(next_spacing_before_hu)).abs() <= 1;
    // 꼬리 조각 아래로 확인한 호스트 줄은 문단 뒤 간격이 없어도 정확한 사다리가 증거다.
    if !has_saved_after
        && !has_saved_before
        && ((cell_break_tail && !host_line_follows_tail) || residual.abs() > 1)
    {
        return None;
    }
    Some(advance)
}

/// [#6147] 저장 사다리가 "빈 앵커 문단의 줄 하나"만 증언하는 자리차지 밴드의 host 줄 계약.
///
/// 한글은 자리차지(TopAndBottom) 개체를 매단 **빈 앵커 문단**도 개체 아래에 자기 줄
/// 상자(`lh + ls`)를 차지한다. rhwp 는 #1147 이래 이 줄을 일괄 억제해 왔고(빈 앵커 vpos 가
/// 이미 갭을 인코딩한다는 전제), 그래서 밴드 바로 아래 첫 본문 문단이 개체에 딱 붙는다.
///
/// 억제가 옳은 문단과 아닌 문단은 **저장 사다리가 가른다** — `next.vpos - host.vpos` 가
/// 정확히 `lh + ls`(줄간격 부호 그대로, #7198) 이면 한글이 개체 높이를 접고 host 줄 advance 만 흐름에
/// 계상했다는 뜻이라, 그 줄은 별도로 더해야 할 실 흐름이다(= #1147 의 "vpos 가 이미
/// 갭을 인코딩" 전제가 성립하지 않는 문단). 델타가 개체 높이를 품은 일반 물리 사다리는
/// 등식이 깨져 자연 배제된다 — #2439 의 [#2808] 판별자와 같은 축이다.
///
/// #2439(`native_empty_host_rowbreak_line_advance_hu`)는 이 계약의 **단일 표·양수 offset·
/// RowBreak·native HWP5** 특수형이고, 이 함수는 같은 증거를 HWPX 저장 레이아웃과 다중
/// 자리차지 개체(보도자료 서식의 머리표 2~3개)로 넓힌다. 개체가 여럿이면 마지막 자리차지
/// 개체에서만 계상해 밴드마다 중복 가산되지 않게 한다.
pub(crate) fn stored_empty_anchor_band_host_line_advance_hu(
    stored_layout: bool,
    para: &Paragraph,
    control_index: usize,
    prev_para: Option<&Paragraph>,
    next_para: Option<&Paragraph>,
) -> Option<i32> {
    // host 글자가 **한 자도 없어야** 한다. 공백 한 칸이라도 있으면 #1147 억제가
    // 애초에 걸리지 않아 조판이 이미 host 줄을 계상하고 있고(156272593 pi=44:
    // `text=" "` → `PartialParagraph` 항목 존재), 여기서 또 더하면 이중 계상이라
    // 쪽이 하나 늘어난다(코퍼스 4,000 표본 유일 회귀). 판정을 #1147 의 조판 술어
    // (`para.text.is_empty()`)와 정확히 같은 축에 둔다.
    if !stored_layout || !para.text.is_empty() {
        return None;
    }
    // 편집으로 무효화된 저장 시작점은 문단 종료 진행량의 증거가 아니다.
    // 그런 문단은 현재 재조판 흐름을 사용하고 원본 사다리를 다시 더하지 않는다.
    if para.stored_text_partition_is_dirty()
        || next_para.is_some_and(Paragraph::stored_text_partition_is_dirty)
    {
        return None;
    }
    // [#7621] 폭 0 host 줄이 오프셋 0 띠의 시작에 있으면 그 줄은 띠에 흡수된다(#7470).
    // 한글은 그런 줄을 띠와 별도로 전진하지 않으므로(다음 vpos − 현 vpos = 개체 높이),
    // 사다리 `lh + ls` 는 띠 아래 host 줄의 증거가 될 수 없다.
    if para.controls.iter().any(|control| match control {
        Control::Table(table) => {
            crate::renderer::empty_host_line_absorbed_by_topbottom_float(para, &table.common)
        }
        Control::Picture(picture) => {
            crate::renderer::empty_host_line_absorbed_by_topbottom_float(para, &picture.common)
        }
        Control::Shape(shape) => {
            crate::renderer::empty_host_line_absorbed_by_topbottom_float(para, shape.common())
        }
        _ => false,
    }) {
        return None;
    }
    // 개체에 줄 폭 전체가 막힌 host 줄(`segment_width = 0`)은 오프셋이 음수여도 띠 아래에
    // 따로 놓이지 않는다. 이때 사다리의 `lh + ls` 는 띠를 포함한 전진량이다.
    if para.line_segs.first().is_some_and(|seg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.segment_width == 0
    }) {
        return None;
    }
    // 다음 본문 줄의 저장 시작점이 표 밴드 아래 호스트 진행량을 증명해야 한다.
    // 개체 없는 빈 후속 문단도 자기 줄 상자로 흐름을 잇는 저장 줄이라 같은 증거가 된다.
    // 개체를 가진 빈 후속 문단(앵커 스택)의 사다리는 개체-개체 간격이라 제외한다.
    // 후속 본문에 표가 있어도 같은 글줄 증거와 마지막 개체의 단일 종료를 따른다.
    // 다만 이 문단의 저장 줄이 자기 띠 아래끝보다 아래에 있으면 그 줄은 띠와 따로 놓인 줄이라
    // 다음이 빈 앵커여도 같은 증거가 된다.
    let next_vpos = next_text_paragraph_vpos(next_para).or_else(|| {
        stored_host_line_starts_below_own_band(para, control_index, prev_para)
            .then(|| next_stored_paragraph_vpos(next_para))
            .flatten()
    });
    stored_anchor_band_host_line_from_ladder(para, control_index, next_vpos)
        .or_else(|| stored_empty_host_frame::stacked_table_host_line_advance_hu(para, next_para?))
        .or_else(|| stored_empty_host_frame::page_top_table_host_line_advance_hu(para, next_para?))
}

/// 빈 앵커의 저장 줄이 자기 자리차지 표의 바깥 상자 아래끝이나 그 아래에서 시작하는가.
///
/// 띠에 흡수된 줄은 문단 시작(앞 문단의 저장 끝, 쪽·구역 첫머리면 0)에 남고, 띠 아래로
/// 밀린 줄은 거기에 표의 위치와 바깥 높이를 더한 자리 이후에 있다.
/// 개체를 더 품은 문단의 줄은 다른 개체에도 밀리므로 한 표의 상자로 판정하지 않는다.
fn stored_host_line_starts_below_own_band(
    para: &Paragraph,
    control_index: usize,
    prev_para: Option<&Paragraph>,
) -> bool {
    let stored = |line: &&crate::model::paragraph::LineSeg| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.line_height > 0
    };
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return false;
    };
    if para.controls.iter().enumerate().any(|(index, control)| {
        index != control_index
            && matches!(
                control,
                Control::Table(_) | Control::Shape(_) | Control::Picture(_) | Control::Equation(_)
            )
    }) {
        return false;
    }
    let Some(host) = para.line_segs.first().filter(stored) else {
        return false;
    };
    let origin = match prev_para {
        None => 0,
        Some(prev) => {
            let Some(line) = prev.line_segs.last().filter(stored) else {
                return false;
            };
            // 앞 문단이 더 아래에 있으면 이 문단은 새 쪽·단의 첫머리다.
            if line.vertical_pos > host.vertical_pos {
                0
            } else {
                i64::from(line.vertical_pos)
                    + i64::from(line.line_height)
                    + i64::from(line.line_spacing.max(0))
            }
        }
    };
    i64::from(host.vertical_pos)
        >= origin
            + i64::from(signed_hwpunit(table.common.vertical_offset).max(0))
            + i64::from(table.outer_margin_top)
            + i64::from(table.common.height)
            + i64::from(table.outer_margin_bottom)
}

/// [#6312] 글이 있는 자리차지 host 문단의 저장 사다리가 host 줄만 증언하면
/// 표 밴드 아래에 그 줄 상자(`lh + ls`)를 계상한다.
///
/// #6147 은 빈 앵커(`text.is_empty()`)에만 발동한다. 글이 있으면 #1147 억제가
/// 꺼져 조판이 host 줄을 이미 계상한다고 가정했는데, `is_current_visible_para_float`
/// 경로는 표 뒤에 줄 높이/줄간격을 건너뛰어 다음 문단이 표에 붙는다
/// (156721992 1쪽: 한글 27.0pt 자리, rhwp 0). 같은 사다리 등식
/// `next.vpos - host.vpos == lh+ls` 가 표 높이를 접었다는 뜻이라 표 높이를
/// 다시 더하지 않는다(#4090 이중 계상 차단과 같은 축).
/// 양수 오프셋 자리차지(vert=문단) 표 위에 host 글줄이 들어갈 자리가 없으면 글은 표
/// 아래에서 시작한다(#7418 계약: 줄이 오프셋 안에 들어가면 표 위 제목, 아니면 표 아래).
/// 저장 사다리도 같은 말을 해야 한다 — 다음 문단이 host 마지막 줄 바로 뒤(lh+ls)에서
/// 시작하면 표 밴드는 그 줄 앞에 있다(학교 급식 안내문: 줄 69438 = 문단 상단 + 오프셋 +
/// 표 높이, 다음 문단 71014 = 줄 + 1576). 조판과 출력이 같은 판정을 쓴다.
/// `host_spacing_after_hu` 는 host 문단 모양의 문단 뒤 간격이다.
pub(crate) fn visible_host_text_flows_below_offset_float(
    para: &Paragraph,
    table: &Table,
    next_vpos: Option<i32>,
    host_spacing_after_hu: i32,
) -> bool {
    let offset = signed_hwpunit(table.common.vertical_offset);
    let stored = |seg: &&crate::model::paragraph::LineSeg| seg.tag & 0x8000_0000 == 0;
    offset > 0
        && is_para_topbottom_float(&table.common)
        && para
            .line_segs
            .first()
            .filter(stored)
            .is_some_and(|first| first.line_height > offset)
        && para
            .line_segs
            .last()
            .filter(stored)
            .zip(next_vpos)
            .is_some_and(|(last, next)| {
                // 문단 뒤 간격이 있는 host 는 그 간격까지 사다리에 남는다(경찰대학 발전방안
                // 53쪽 pi=201: 다음 문단 25712 = 줄 23512 + 1000 + 300 + 문단 뒤 900).
                let residual = i64::from(next)
                    - i64::from(last.vertical_pos)
                    - i64::from(last.line_height)
                    - i64::from(last.line_spacing);
                // 다음 문단이 새 쪽 첫머리에 저장됐으면 사다리는 이 줄 뒤를 말하지 않는다.
                // 줄이 오프셋 안에 들어가지 않는다는 위 판정만으로 정한다.
                next < last.vertical_pos
                    || residual == 0
                    || (host_spacing_after_hu > 0 && residual == i64::from(host_spacing_after_hu))
            })
}

pub(crate) fn stored_visible_anchor_band_host_line_advance_hu(
    stored_layout: bool,
    para: &Paragraph,
    control_index: usize,
    next_para: Option<&Paragraph>,
) -> Option<i32> {
    stored_visible_anchor_band_host_line_advance_from_vpos(
        stored_layout,
        para,
        control_index,
        next_plain_text_vpos(next_para),
    )
}

pub(crate) fn stored_visible_anchor_band_host_line_advance_from_vpos(
    stored_layout: bool,
    para: &Paragraph,
    control_index: usize,
    next_plain_text_vpos: Option<i32>,
) -> Option<i32> {
    if !stored_layout || !para_has_non_whitespace_text(para) {
        return None;
    }
    stored_anchor_band_host_line_from_ladder(para, control_index, next_plain_text_vpos)
}

fn next_plain_text_vpos(next_para: Option<&Paragraph>) -> Option<i32> {
    let next = next_para?;
    if !next.controls.is_empty() {
        return None;
    }
    next_text_paragraph_vpos(Some(next))
}

fn next_text_paragraph_vpos(next_para: Option<&Paragraph>) -> Option<i32> {
    let next = next_para?;
    // 빈 앵커 스택의 뒤 문단은 개체-개체 간격이라 증거가 아니다. 개체 없는 빈 문단은
    // 글자가 없어도 자기 줄 상자로 흐름을 잇는 저장 줄이므로 증거가 된다.
    // 글자처럼 취급한 개체만 있는 문단도 그 개체가 자기 저장 줄에 놓이므로 증거가 된다.
    if !para_has_non_whitespace_text(next)
        && !next.controls.is_empty()
        && !holds_only_inline_objects(next)
    {
        return None;
    }
    next_stored_paragraph_vpos(Some(next))
}

/// 문단의 표·그림·도형이 하나 이상이고 모두 글자처럼 취급되는가.
fn holds_only_inline_objects(para: &Paragraph) -> bool {
    let mut objects = para
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Table(table) => Some(&table.common),
            Control::Picture(picture) => Some(&picture.common),
            Control::Shape(shape) => Some(shape.common()),
            _ => None,
        })
        .peekable();
    objects.peek().is_some() && objects.all(|common| common.treat_as_char)
}

fn next_stored_paragraph_vpos(next_para: Option<&Paragraph>) -> Option<i32> {
    let next = next_para?;
    // 가시 글자가 없는 표 호스트도 원본 줄 상자와 종료 진행량을 소유한다.
    // 합성 줄은 제외하고, 편집으로 무효화된 저장 정보는 호출부에서 제외한다.
    next.line_segs
        .iter()
        .enumerate()
        .find(|(_, seg)| seg.tag & 0x8000_0000 == 0 && seg.line_height > 0)
        .map(|(index, seg)| ladder_vpos(next, index, seg.vertical_pos))
}

fn ladder_vpos(paragraph: &Paragraph, index: usize, fallback: i32) -> i32 {
    paragraph
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|source| source.get(index).copied())
        .unwrap_or(fallback)
}

fn stored_anchor_band_host_line_from_ladder(
    para: &Paragraph,
    control_index: usize,
    next_plain_text_vpos: Option<i32>,
) -> Option<i32> {
    // [#11059] 종이·쪽에 고정된 앞뒤 장식은 호스트의 줄을 차지하지 않는다.
    // 인라인 내용이 섞이면 그 내용의 줄이므로 저장 간격이 같아도 물러난다.
    let mut last_float = None;
    for (index, control) in para.controls.iter().enumerate() {
        let common = match control {
            Control::Table(table) => &table.common,
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => continue,
        };
        // 글 앞·글 뒤 개체는 줄 자리도 띠도 차지하지 않으므로 이 판정에 관여하지 않는다.
        if !common.treat_as_char
            && matches!(
                common.text_wrap,
                TextWrap::InFrontOfText | TextWrap::BehindText
            )
        {
            continue;
        }
        // 어울림 개체는 줄 옆에 놓여 줄 폭만 줄인다. 저장 줄이 폭을 갖고 그 옆에 있으면
        // 줄을 띠 아래로 민 것은 자리차지 개체이므로 이 판정에 관여하지 않는다
        // (공정위 참고자료 표지: 오른쪽 어울림 로고 + 자리차지 표, 줄 폭 31312).
        if !common.treat_as_char
            && common.text_wrap == TextWrap::Square
            && para.line_segs.first().is_some_and(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && line.segment_width > 0
            })
        {
            continue;
        }
        if !is_para_topbottom_float(common) {
            return None;
        }
        last_float = Some(index);
    }
    if last_float != Some(control_index) {
        return None;
    }
    // 다음 문단의 저장 시작점과 현재 문단의 종료 진행량을 대조한다.
    // 앵커 스택에서 별도로 보존하던 줄간격도 이 전체 진행량에 포함되어 있으므로
    // 소비 지점에서 중복 가산하지 않는다.
    let next_vpos = next_plain_text_vpos?;

    // [#6312] 사다리 등식은 재조판 좌표가 아니라 원본 저장 vpos 로 본다.
    let (host_index, host_seg) = para
        .line_segs
        .iter()
        .enumerate()
        .find(|(_, seg)| seg.tag & 0x8000_0000 == 0 && seg.line_height > 0)?;
    // [#7198] 줄간격은 부호 그대로 — `native_empty_host_rowbreak_line_advance_hu` 와 같은 축.
    let advance = host_seg.line_height + host_seg.line_spacing;
    if advance <= 0 {
        return None;
    }
    let host_vpos = ladder_vpos(para, host_index, host_seg.vertical_pos);
    ((next_vpos - host_vpos - advance).abs() <= 1).then_some(advance)
}

/// 문단에 공백·개체 마커가 아닌 실제 글자가 있는가.
pub(crate) fn para_has_non_whitespace_text(para: &Paragraph) -> bool {
    para.text
        .chars()
        .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
        || crate::renderer::is_unstored_whitespace_object_host(para)
}

/// A saved empty line that ends before a paragraph-relative table offset
/// does not own the table's outer frame. Continuations reopen that frame too.
///
/// 저장 줄이 같은 문단의 글자처럼 표를 싣는 경우도 같다 — 그 표는 줄 안에 있고 오프셋 표의
/// 바깥 틀을 소유하지 않는다(#4599, 1790387 21쪽: 이어받기 조각 괘선 = 본문 상단 + 위 여백).
pub(crate) fn stored_empty_offset_rowbreak_fragment_repeats_outer_margin(
    stored_layout: bool,
    para: &Paragraph,
    table: &Table,
) -> bool {
    let float_then_inline_tables =
        match para.controls.split_first() {
            Some((Control::Table(first), rest)) => rest.is_empty()
                || (std::ptr::eq(first.as_ref(), table)
                    && rest.iter().all(
                        |control| matches!(control, Control::Table(t) if t.common.treat_as_char),
                    )),
            _ => false,
        };
    stored_layout
        && table.layout_page_break() == TablePageBreak::RowBreak
        && !para_has_non_whitespace_text(para)
        && float_then_inline_tables
        && !para.cell_format_vpos_dirty
        && para
            .line_segs
            .first()
            .is_some_and(|line| line.segment_width > 0)
        && ParagraphFloatPlacement::stored_host_lines_are_valid(para, table, 0)
}

/// [#5922] native HWP5 CellBreak 자리차지 표의 연속 조각 바깥 여백 재개방 계약.
///
/// 한글은 다쪽으로 이어지는 CellBreak 조각을 쪽마다 표 바깥 여백(상·하)을 다시
/// 열어 그린다(화성시 별표2 실측: 본문 상단 42.52pt + 0.5mm 여백 = 괘선 44pt).
/// RowBreak 의 #2439 계약과 달리 저장 ladder 증거를 요구할 수 없다 — 거대 표의
/// 저장 vpos ladder 는 표 높이를 접기 때문이다. 대신 구조를 좁힌다: native HWP5,
/// 비-TAC TopAndBottom(vert=문단), 쪽나눔=CellBreak, 빈 host 문단(표 전용).
/// 바깥 여백이 0 이면 더해질 값이 없어 no-op다.
pub(crate) fn empty_host_cellbreak_fragment_repeats_outer_margin(
    stored_layout: bool,
    para: &Paragraph,
    table: &Table,
) -> bool {
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    };
    stored_layout
        && !table.common.treat_as_char
        && is_para_topbottom_float(&table.common)
        && matches!(table.layout_page_break(), TablePageBreak::CellBreak)
        && !has_non_whitespace_text(para)
}

/// [#7095] 본문을 통째로 담은 1×1 `RowBreak` 쪽 조각의 비끝 상자 아래 안쪽 거리 (HU).
///
/// 한/글 2020 정본에서 비끝 조각 상자 아래 = 본문 아래 − `outer_margin_bottom` − 이 값.
/// 정본 PDF 는 A4 쪽을 595×841pt 로 내 내용이 0.99895 배 축소되므로 그 척도를 걷은 뒤 쟀다:
/// 156060125 104HU · 30269 103HU(쪽 rect 척도), 위 가장자리 적합 척도로는 101HU.
/// 156060125 한 필드 돌연변이 7종(바깥 아래 여백 · 표 안 여백 · 칸 테두리 · 쪽 위/아래 여백
/// ±30000HU)에서 흔들리지 않는 상수라 이름 붙은 필드가 아니다.
pub(crate) const SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU: i32 = 100;

/// [#8101] 이 표의 비끝 조각 상자 아래 안쪽 거리 (HU).
///
/// `noAdjust`(표 속성 bit 3) 표는 이 inset 없이 본문 아래 − `outer_margin_bottom` 에서 닫는다.
/// 한/글 2020 정본 1342000 의 쪽 끝 표 아래 괘선(쪽 척도를 걷은 값)은 `noAdjust` 표 121·170·
/// 99·49쪽이 본문 아래 − 바깥 아래 여백 −0.15·−0.14·−0.14·−0.03px, 같은 문서의 `noAdjust` 아닌
/// 표 157·213·108쪽은 그 선 − 100HU 에 ±0.12px 로 맞는다. inset 을 넣으면 `noAdjust` 표의
/// 조각마다 걸침 칸 몫이 100HU 씩 덜 소비되어 그 칸의 끝 행이 남는 몫을 한꺼번에 받는다
/// (126쪽 행 60 +490HU → 쪽 끝 한 줄이 밀려 127–145쪽 연쇄).
pub(crate) fn rowbreak_fragment_bottom_inset_hu(table: &Table) -> i32 {
    if (table.attr | table.raw_table_record_attr) & 0x08 != 0 {
        0
    } else {
        SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU
    }
}

/// [#7095] 본문을 통째로 담은 1×1 `RowBreak` 표의 쪽 조각인가.
///
/// 이 형상에서 한/글은 조각마다 표 바깥 여백(위·아래)을 다시 연다. 저장된 쪽 프레임의
/// 비끝 조각 상자는 본문 아래에서 [`SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU`] 만큼
/// 더 안쪽에 고정한다. 형상만으로 저장 프레임을 보장하지는 않는다. runtime 파생 줄의
/// 내용 컷은 paint에서 출처를 확인해 내용 높이를 보존한다.
/// 페이지네이터 예산(`typeset.rs`)과 렌더러 상자(`table_partial.rs`)가 같은 술어를 써야
/// 컷과 그림이 어긋나지 않는다.
///
/// 근거는 native HWP5 저장본(156060125 · 30269)이다. HWPX 계보는 조각 기하 계약이 따로
/// 있고(`hwpx_stored_layout` 계열), 넓히면 `rowbreak-problem-pages.hwpx` 16쪽에서 칸 안
/// 글상자가 꼬리말과 겹친다(PR #7098 실측).
pub(crate) fn native_single_cell_rowbreak_page_fragment(
    native_hwp5_layout: bool,
    table: &Table,
) -> bool {
    native_hwp5_layout
        && table.row_count == 1
        && table.col_count == 1
        && !table.common.treat_as_char
        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
}

/// 저장된 native RowBreak 표는 새 쪽에서 잘린 셀을 마칠 수 있다. 호스트의 양수
/// 개체 오프셋이 없어도 한컴은 바깥 위 여백을 다시 연다(86712 p28: 141HU,
/// PDF 첫 괘선 77.5px, 본문 상단 75.6px).
/// #2097에서 반증한 광범위한 빈 호스트 여백 규칙과 구분한다. 다열 격자의
/// 새 조각은 중간 행 내부 컷에서도 독립 프레임을 연다. 원본의 위 여백만
/// 0·141·282 HU로 바꾼 한컴 Print는 모두74쪽이며, 중간 행에서 이어지는
/// 조각의 위 괘선도 선언 여백에 따라 이동했다. 마지막 행인지로 바깥
/// 프레임 소유를 제한하지 않는다. 한 열의 거대 셀(#2214)은 이 여백을
/// 다시 열지 않아야 PDF와 맞는다.
/// [#7418] 두 열 표도 여백을 다시 연다. 76076 p34의 첫 괘선은 77.3px(HWP
/// 2020) / 77.5px(2024), 78494 p20·p21은 77.5px이다. 모두 본문 상단
/// 75.6px에 141HU를 더한 값이다. 이전 `col_count > 2` 조건은 76076 p34가
/// 여백 없이 정렬된 것으로 잘못 판단했다.
/// [#8105] 표의 문단 기준 세로 오프셋은 첫 조각에서 소진되므로 이어지는 조각의 여백과
/// 무관하다. 1342000 구역 1 표(오프셋 5280·752HU)의 한/글 2020 이어지는 조각 윗변은
/// 26·27·28·29·31·34·55쪽 모두 본문 위 + 141HU 다(종전 `vertical_offset == 0` 조건은 여백을 빠뜨렸다).
/// 반복 머리행이 시작하는 문단 기준 어울림 표도 같은 바깥 상자를 연다.
pub(crate) fn native_multirow_rowbreak_reopens_outer_top(
    native_hwp5_layout: bool,
    table: &Table,
    is_continuation: bool,
    start_cut: &[usize],
) -> bool {
    native_hwp5_layout
        && is_continuation
        && table.row_count > 1
        && table.col_count > 1
        && !start_cut.is_empty()
        && table.outer_margin_top > 0
        && (is_para_topbottom_float(&table.common) || native_square_repeated_header_rowbreak(table))
        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
}

pub(crate) fn native_square_repeated_header_rowbreak(table: &Table) -> bool {
    !table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::Square)
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        && table.repeat_header
        && !table.leading_header_rows().is_empty()
}

/// Physical bottom of a nonterminal single-cell page fragment. Callers use
/// the same column-relative boundary for row fitting and page-relative painting.
pub(crate) fn single_cell_page_fragment_bottom(table: &Table, body_bottom: f64, dpi: f64) -> f64 {
    body_bottom
        - hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi)
        - hwpunit_to_px(rowbreak_fragment_bottom_inset_hu(table), dpi)
}

mod rowbreak_frame;
pub(crate) use rowbreak_frame::{rowbreak_fragment_bounds, rowbreak_fragment_frame_bottom};

/// [#6887] 문단 기준 왼쪽 정렬 어울림 표가 원점에 싣는 바깥 왼쪽 여백 (HU).
///
/// 한글은 `horzRelTo="PARA"` + `horzAlign="LEFT"` 인 float 의 저장 `horzOffset` 을
/// **바깥 여백 상자의 왼끝** 기준으로 읽는다 — 표 자신의 왼끝은 거기서
/// `outMargin.left` 만큼 더 안쪽이다. 같은 좌표를 다루는 개체 경로
/// (`shape_layout::form_object_origin`)는 이미 `ref_x + m_left + h_offset` 로
/// 이 여백을 싣고 있고, 표 경로만 빠져 있었다 (156492236: 선언 outMargin.left
/// 1417HU=18.89px 만큼 그림이 17쪽 전부에서 왼쪽으로 치우침).
///
/// `#6378` 이 연 `HorzRelTo::Column` 형상과 겹치지 않게 `Para` 기준으로만 열고,
/// 오른쪽·가운데 정렬은 `ref_w` 산식이 달라 건드리지 않는다. 여백이 0 이면
/// 더해질 값이 없어 no-op 다.
/// [#8715] 단 기준 왼쪽 정렬 **어울림(Square)** 표의 왼쪽 바깥여백 (HU).
///
/// 문단 기준 어울림 표(`#6887`)와 같은 규칙이다 — 저장 `horzOffset` 은 바깥 여백 상자의
/// 왼끝을 가리키고 표 자신은 `outMargin.left` 만큼 안쪽이다. 빈 host 의 비분할 경로
/// (`layout.rs` 의 `empty_square_host_geometry` 단 기준 갈래)는 이미 이 여백을 연다. 분할 표
/// 조각은 `compute_table_x_position` 의 단 기준 갈래를 지나므로 여기서 같은 값을 준다.
/// 정본: 상주시 별표(20579561) 5~8쪽 16×3 표(단 기준·오프셋 0·바깥 왼쪽 141HU) 의 왼 괘선이
/// 한/글 2020 PDF 에서 77.5px(= 본문 75.6 + 1.9), 종전 rhwp 75.6.
pub(crate) fn column_relative_left_aligned_square_outer_margin_left_hu(
    table: &Table,
) -> Option<i32> {
    if table.common.treat_as_char
        || !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.horz_rel_to, HorzRelTo::Column)
        || !matches!(table.common.horz_align, HorzAlign::Left | HorzAlign::Inside)
        || table.outer_margin_left <= 0
    {
        return None;
    }
    Some(i32::from(table.outer_margin_left))
}

pub(crate) fn para_relative_left_aligned_outer_margin_left_hu(table: &Table) -> Option<i32> {
    if table.common.treat_as_char
        || !matches!(table.common.horz_rel_to, HorzRelTo::Para)
        || !matches!(table.common.horz_align, HorzAlign::Left | HorzAlign::Inside)
        || table.outer_margin_left <= 0
    {
        return None;
    }
    Some(i32::from(table.outer_margin_left))
}

/// 저장 글줄이 어울림 표의 바깥 상자 오른쪽에서 단 끝까지 이어지는 경우의 왼쪽 바깥여백.
pub(crate) fn stored_column_square_table_outer_margin_left_hu(
    para: &Paragraph,
    table: &Table,
    column_width_hu: i32,
) -> Option<i32> {
    let common = &table.common;
    if common.treat_as_char
        || common.text_wrap != TextWrap::Square
        || common.horz_rel_to != HorzRelTo::Column
        || common.horz_align != HorzAlign::Left
        || common.width == 0
        || table.outer_margin_left == 0
        || para.stored_text_partition_is_dirty()
        || !matches!(para.controls.as_slice(), [Control::Table(_)])
    {
        return None;
    }
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let offset = signed_hwpunit(common.horizontal_offset);
    let margin_left = i32::from(table.outer_margin_left);
    let outer_right = i64::from(offset)
        + i64::from(margin_left)
        + i64::from(common.width)
        + i64::from(table.outer_margin_right);
    (offset >= 0
        && line.segment_width > 0
        && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && i64::from(line.column_start) == outer_right
        && line.column_start.checked_add(line.segment_width) == Some(column_width_hu))
    .then_some(margin_left)
}

/// [#7063] 왼쪽 정렬 **자리차지(TopAndBottom)** 표의 왼쪽 바깥여백 (HU).
///
/// 위 [`para_relative_left_aligned_outer_margin_left_hu`] 와 같은 규칙이지만 **다른
/// 갈래**다. 그쪽은 어울림(Square) 표의 `#6887` 계약이고 `layout.rs` 의 Square 전용
/// 분기 하나만 소비한다. 그 술어를 넓히면 Square 표가 이 조건에서 탈락해
/// `#6887` 이 깨지므로(`left_and_inside_apply_the_declared_margin_once`), 자리차지
/// 갈래는 여기서 따로 판정한다.
///
/// 정본 실측(`hwpx_sample2` engine 2020, 자리차지 표 20여 개): 좌단 차가 선언
/// `outMargin.left` 와 같다 — 141HU→1.86px · 283HU→3.78px · 0HU→0. 같은 쪽에서
/// 글줄 참여 표는 이미 이 여백을 받아 형제끼리 갈렸다(19쪽 표1 39.70 / 표2 37.80,
/// 정본은 둘 다 39.66).
///
/// 범위를 자리차지로 묶는 이유: 흐름 표(block)의 바깥여백은 `HostSpacing`
/// (`spacing_before`)이 이미 흐름에 싣고 있어 여기서 또 실으면 두 번 든다
/// (`byeolpyo1` 의 이미 맞던 표가 1.9px 내려간다 — 실측).
/// 오른쪽·가운데 정렬은 `ref_w` 산식이 달라 열지 않는다.
/// 폭0이거나 표 옆 띠에 놓인 저장 어울림 앵커는 독립 글줄 없이 문단 원점에서 개체를 연다.
/// 그 문단의 앞 간격을 표 상자 앞에 다시 더하지 않는다.
pub(crate) fn stored_empty_square_host_uses_paragraph_origin(
    para: &Paragraph,
    table: &Table,
) -> bool {
    !table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::Square)
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        && matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        && para.text.is_empty()
        && matches!(para.controls.as_slice(), [Control::Table(_)])
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && matches!(para.line_segs.as_slice(), [line]
            if (line.segment_width == 0 || line_sits_right_of_square_table(line, table))
                && line.vertical_pos >= 0
                && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
}

/// 빈 줄이 어울림 표의 바깥 오른쪽 끝에서 시작하는가. 표 옆 띠로 밀린 줄은 표보다 앞서 놓인
/// 글줄이 아니므로 폭0 앵커와 같이 표의 원점에 앞 간격을 더하지 않는다(문서 이슈 #328 10쪽:
/// 저장 줄 46604 = 1140 + 45182 + 141 × 2, 한/글은 표를 문단 앞 간격 500 위에서 연다).
fn line_sits_right_of_square_table(line: &crate::model::paragraph::LineSeg, table: &Table) -> bool {
    line.column_start > 0
        && i64::from(line.column_start)
            == i64::from(signed_hwpunit(table.common.horizontal_offset))
                + i64::from(table.common.width)
                + i64::from(table.outer_margin_left)
                + i64::from(table.outer_margin_right)
}

/// [#7287] **어울림(Square) 자리차지** 표의 위쪽 바깥여백 (HU).
///
/// 가로 [`para_relative_left_aligned_outer_margin_left_hu`](`#6887`) 의 세로판이다.
///
/// 이 갈래는 종전에 `layout.rs` 의 `table_y_start` 체인에서 **전용 분기가 없어**
/// 마지막 폴백(`y_offset` = 흐름 위치)으로 떨어졌다. 저장 앵커 경로(`stored_top` ·
/// 빈 host lane)는 모두 `is_para_topbottom_float` 를 요구해 어울림은 타지 않고,
/// `compute_table_y_position` 의 절대 배치 분기도 `TopAndBottom | BehindText |
/// InFrontOfText` 만 받는다. 그래서 위쪽 바깥여백을 아무도 내지 않았다.
///
/// 정본 실측(`pdf/hwpctl_API_v2.4-hwp-2020.pdf`): 이 형상 5건이 전부 정본보다
/// `+2.88 .. +3.67px` 위였고, 선언 `outMargin.top` 283HU(3.77px)에서 괘선
/// stroke/2(0.32px)를 뺀 값과 같다.
///
/// 오른쪽·가운데 정렬과 글줄 참여(`treat_as_char`) 표는 실측 근거가 없어 열지 않는다.
pub(crate) fn square_float_outer_margin_top_hu(table: &Table) -> Option<i32> {
    if !matches!(table.common.text_wrap, TextWrap::Square)
        || table.common.treat_as_char
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || !matches!(table.common.horz_align, HorzAlign::Left | HorzAlign::Inside)
        || table.outer_margin_top <= 0
    {
        return None;
    }
    Some(i32::from(table.outer_margin_top))
}

/// 저장된 후속 원점이 표의 바깥 하단을 닫을 때만 표 자체의 아래 여백을 반환한다.
/// 이 상자는 별도 호스트 글줄의 뒤 간격을 다시 소유하지 않는다.
pub(crate) fn stored_empty_square_host_closing_margin(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    styles: &super::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if !stored_empty_square_host_uses_paragraph_origin(para, table)
        || table.caption.is_some()
        || table.cells.iter().any(|cell| cell.dirty_flag)
    {
        return None;
    }
    let next = next?;
    if next.stored_text_partition_is_dirty() || next.cell_format_vpos_dirty {
        return None;
    }
    let source = para.line_segs.first()?;
    let after = next.line_segs.first()?;
    if after.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    let before = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_before;
    let next_before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let closing = i64::from(source.vertical_pos) - i64::from(super::px_to_hwpunit(before, dpi))
        + i64::from(signed_hwpunit(table.common.vertical_offset))
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    (closing == i64::from(after.vertical_pos) - i64::from(super::px_to_hwpunit(next_before, dpi)))
        .then(|| hwpunit_to_px(table.outer_margin_bottom as i32, dpi))
}

pub(crate) fn topbottom_float_outer_margin_left_hu(table: &Table) -> Option<i32> {
    if !matches!(table.common.text_wrap, TextWrap::TopAndBottom)
        || table.common.treat_as_char
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Para | HorzRelTo::Column
        )
        || !matches!(table.common.horz_align, HorzAlign::Left | HorzAlign::Inside)
        || table.outer_margin_left <= 0
    {
        return None;
    }
    Some(i32::from(table.outer_margin_left))
}

/// 오른쪽 정렬 자리차지 표는 기준 영역의 오른끝에서 바깥여백 상자를 닫는다.
/// 본문/단 기준의 동일 정렬 계약이며 글줄 참여·어울림·가운데 정렬은 별도다.
/// 쪽(본문) 기준도 같다: 문서 #875의 장 표지 차례 표(오른쪽 여백 140HU)는 본문 오른끝에서
/// 그 여백만큼 안쪽에 선다(33쪽 한/글 2020 Print 353px).
pub(crate) fn topbottom_float_outer_margin_right_hu(table: &Table) -> Option<i32> {
    if table.common.treat_as_char
        || table.common.text_wrap != TextWrap::TopAndBottom
        || !matches!(
            table.common.horz_rel_to,
            HorzRelTo::Para | HorzRelTo::Column | HorzRelTo::Page
        )
        || !matches!(
            table.common.horz_align,
            HorzAlign::Right | HorzAlign::Outside
        )
        || table.outer_margin_right <= 0
    {
        return None;
    }
    Some(i32::from(table.outer_margin_right))
}

/// [#6378] 원본 HWPX 단 기준 RowBreak 자리차지 표의 사방 균등 outMargin (HU).
///
/// `hwp5_stored_pagination_layout` 이 꺼진 원본 HWPX 는 native HWP5 빈-host
/// RowBreak helper(`native_empty_host_physical_outer_box_paint_inset`)가 표
/// 원점에 싣는 바깥 여백을 주지 않는다. 같은 문서 HWP 경로(`tac-img-02`)는
/// 1mm(283HU) 안쪽에 둔다. HWPX XML `pageBreak="CELL"` 도 이 픽스처에서는
/// IR `RowBreak` 로 들어온다. 모든 원본 HWPX 표·연속 block 표(#1133)에
/// 더하면 간격이 3.8px 줄고 글자 겹침 기준선이 커지므로, native helper 와
/// 같은 형상만 연다: 비-TAC TopAndBottom(vert=문단), 단·왼쪽, RowBreak,
/// 하나 이상의 행·1열, 사방 균등 양의 outMargin, 오프셋 0. 단일 셀도
/// 같은 바깥 상자를 쓰므로 행 수는 상단 여백을 없앨 근거가 아니다.
pub(crate) fn original_hwpx_column_rowbreak_equal_outer_margin_hu(
    original_hwpx: bool,
    table: &Table,
) -> Option<i32> {
    let declared_height = signed_hwpunit(table.common.height);
    if !original_hwpx
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || !matches!(table.common.horz_rel_to, HorzRelTo::Column)
        || !matches!(table.common.horz_align, HorzAlign::Left | HorzAlign::Inside)
        || signed_hwpunit(table.common.horizontal_offset) != 0
        || signed_hwpunit(table.common.vertical_offset) != 0
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || table.row_count == 0
        || table.col_count != 1
        || table.cells.len() != usize::from(table.row_count)
        || !table.cells.iter().enumerate().all(|(row, cell)| {
            cell.row == row as u16 && cell.col == 0 && cell.row_span == 1 && cell.col_span == 1
        })
        || signed_hwpunit(table.common.width) <= 0
        || declared_height <= 0
        || table.outer_margin_left <= 0
        || table.outer_margin_right <= 0
        || table.outer_margin_top <= 0
        || table.outer_margin_bottom <= 0
        || table.outer_margin_left != table.outer_margin_right
        || table.outer_margin_left != table.outer_margin_top
        || table.outer_margin_left != table.outer_margin_bottom
        || table.caption.is_some()
    {
        return None;
    }
    Some(i32::from(table.outer_margin_left))
}

/// [#5870] 빈 host 자리차지 float 의 저장 사다리가 **물리 공식과 정확히 일치**하는지 —
/// `next.vpos - host.vpos == v_off + outer_top + 선언높이 + outer_bottom` (±2HU) — 를
/// 검증하고, 일치하면 흐름에 더 계상해야 할 여분(`v_off + outer_top + outer_bottom`, HU)을
/// 돌려준다. 한글은 이 형상의 흐름을 그 합만큼 전진시키는데(10645 [별지 제11호서식]
/// 40쪽: 저장 델타 8413 = 1840+140+6293+140 정확 일치), rhwp 의 일반 빈-앵커 계약은
/// 표 높이만 전진시켜 다음 float 가 위로 올라와 겹쳤다(19.7px). 광역 "빈 host 에
/// v_off+outer 가산"은 #2097 이 반증했으므로(82802 pi75 는 outer 를 한 번만 담아 저장 —
/// 이 등식에 걸리지 않는다) 문단 단위 저장 증거를 게이트로 쓴다.
///
/// 추가 조임 두 겹 — ① RowBreak 표 제외: 빈-host RowBreak 는 별도 저장 계약군
/// (#2439·#3931·#3820 rowbreak tail 등)이 흐름·조각을 이미 다뤄 이중 계상이 된다
/// (r 게이트 실측: 3931×3·3930·3820·5699·5801·3565 회귀). ② 호출부는 **다음 문단도
/// 빈 float 표 앵커**일 때만 발동한다 — 이 결함의 실증상이 float 뒤 float 겹침이고,
/// 후속이 텍스트면 저장 vpos 재고정으로 어차피 무결하다. 나머지 구조 조건(빈 host·
/// 단일 표·비합성 lineseg·프로파일)도 호출부가 확인한다.
pub(crate) fn empty_host_physical_ladder_extras_hu(
    table: &Table,
    host_vpos: i32,
    next_vpos: i32,
) -> Option<i64> {
    if matches!(table.layout_page_break(), TablePageBreak::RowBreak) {
        return None;
    }
    let extras = i64::from(signed_hwpunit(table.common.vertical_offset).max(0))
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    if extras <= 0 {
        return None;
    }
    let stored_delta = i64::from(next_vpos) - i64::from(host_vpos);
    let physical_delta = extras + i64::from(table.common.height.min(i32::MAX as u32));
    ((stored_delta - physical_delta).abs() <= 2).then_some(extras)
}

/// [#3931] native HWP5 다행 RowBreak 표가 cell 내부 저장 page reset을 갖고,
/// 후속 source 문단도 host anchor 위로 되감기는 빈-host 형상인지 판별한다.
///
/// 반환값은 host의 저장 line advance다. 첫 fragment를 앞선 표 바로 뒤에 그릴 때
/// layout cursor에 남은 이전 host trailing margin이 이 advance 이내면 회수할 수
/// 있다는 구조 증거로 사용한다.
pub(crate) fn native_multirow_internal_reset_rowbreak_anchor_advance_hu(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
) -> Option<i32> {
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    };
    if !native_hwp5_layout
        || table.row_count <= 1
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || has_non_whitespace_text(para)
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }

    let host_seg = para.line_segs.iter().find(|seg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.line_height > 0
    })?;
    let next_seg = next_para?
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    if next_seg.vertical_pos >= host_seg.vertical_pos {
        return None;
    }

    let has_internal_reset = table.cells.iter().any(|cell| {
        let mut previous_vpos = None;
        for cell_para in &cell.paragraphs {
            for seg in cell_para.line_segs.iter().filter(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            }) {
                if previous_vpos.is_some_and(|previous| previous > 0 && seg.vertical_pos <= 0) {
                    return true;
                }
                previous_vpos = Some(seg.vertical_pos);
            }
        }
        false
    });
    if !has_internal_reset {
        return None;
    }

    let advance = host_seg.line_height + host_seg.line_spacing.max(0);
    (advance > 0).then_some(advance)
}

/// Native HWP5가 빈 host의 저장 LINE_SEG 사다리에 표의 outer box 전체를 기록한
/// 경우만 paint origin에 outer-left/top을 복원한다.
///
/// 모든 empty-host 표에 outer margin을 더하는 규칙은 #2097 실물과 충돌한다. 이
/// helper는 표 높이와 위·아래 outer margin의 합이 다음 실제 저장 vpos와 정확히
/// 일치하는 단일 whole-table 형상만 식별한다. Pagination/flow는 이미 이 outer box를
/// 예약하므로 caller는 paint subtree만 이동해야 한다.
pub(crate) fn native_empty_host_physical_outer_box_paint_inset(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
) -> bool {
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    };
    let declared_height = signed_hwpunit(table.common.height);
    if !native_hwp5_layout
        || has_non_whitespace_text(para)
        || para.controls.len() != 1
        || !matches!(para.controls.first(), Some(Control::Table(_)))
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || !matches!(table.common.horz_rel_to, HorzRelTo::Column)
        || !matches!(table.common.horz_align, HorzAlign::Left)
        || signed_hwpunit(table.common.horizontal_offset) != 0
        || signed_hwpunit(table.common.vertical_offset) != 0
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || table.row_count <= 1
        || table.col_count != 1
        || table.cells.len() != usize::from(table.row_count)
        || !table.cells.iter().enumerate().all(|(row, cell)| {
            cell.row == row as u16
                && cell.col == 0
                && cell.row_span == 1
                && cell.col_span == 1
        })
        || signed_hwpunit(table.common.width) <= 0
        || declared_height <= 0
        || table.outer_margin_left <= 0
        || table.outer_margin_right <= 0
        || table.outer_margin_top <= 0
        || table.outer_margin_bottom <= 0
        // 저장 vpos 사다리는 세로 outer box만 직접 증명한다. p120처럼 네 방향
        // margin이 같은 경우에만 그 증거를 수평 paint inset까지 확장한다.
        || table.outer_margin_left != table.outer_margin_right
        || table.outer_margin_left != table.outer_margin_top
        || table.outer_margin_left != table.outer_margin_bottom
        || table.caption.is_some()
        || next_para.is_some_and(|next| has_non_whitespace_text(next) || !next.controls.is_empty())
    {
        return false;
    }

    fn stored_seg(paragraph: &Paragraph) -> Option<&crate::model::paragraph::LineSeg> {
        paragraph.line_segs.iter().find(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && seg.line_height > 0
        })
    }
    let Some(host_seg) = stored_seg(para) else {
        return false;
    };
    let Some(next_seg) = next_para.and_then(stored_seg) else {
        return false;
    };
    let stored_advance = i64::from(next_seg.vertical_pos) - i64::from(host_seg.vertical_pos);
    let physical_outer_height = i64::from(declared_height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    stored_advance > 0 && (stored_advance - physical_outer_height).abs() <= 1
}

/// Paint-only geometry for the narrow native-HWP5 stored-reset table fragment contract.
///
/// These 1x1 RowBreak tables store the first physical fragment height in
/// `CommonObjAttr::height`, then restart the cell LINE_SEG ladder at `vpos=0` in the next
/// paragraph.  The paginator deliberately keeps its composed trailing line spacing for flow
/// ownership, but the painted first-fragment frame must stop at the stored height.  Both physical
/// fragments also paint inside the equal four-way outer margin already reserved by flow.
///
/// Callers must use this result only to change the paint subtree.  It is not a pagination or flow
/// height contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativeStoredResetFragmentPaintGeometry {
    pub(crate) outer_top_hu: i32,
    /// `Some` only for the first fragment.  A successor receives the same origin inset but keeps
    /// its measured fragment height.
    pub(crate) first_fragment_height_hu: Option<i32>,
}

/// Recognize one physical fragment of a native-HWP5 1x1 stored-reset RowBreak table.
///
/// The predicate intentionally contains no paragraph, table, or fixture identifier.  In
/// particular, the declared head height must be independently proven by the last stored line
/// before the cross-paragraph rewind plus the effective vertical cell padding.  The fragment cut
/// must then meet that exact rewind boundary.
pub(crate) fn native_hwp5_stored_reset_fragment_paint_geometry(
    native_hwp5_layout: bool,
    host_para: &Paragraph,
    table: &Table,
    is_continuation: bool,
    start_cut: &[usize],
    end_cut: &[usize],
) -> Option<NativeStoredResetFragmentPaintGeometry> {
    let has_non_whitespace_text = |paragraph: &Paragraph| {
        paragraph
            .text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
    };
    let cell = table.cells.first()?;
    let declared_height_hu = signed_hwpunit(table.common.height);
    if !native_hwp5_layout
        || has_non_whitespace_text(host_para)
        || host_para.controls.len() != 1
        || !matches!(host_para.controls.first(), Some(Control::Table(_)))
        || table.common.treat_as_char
        || !is_para_topbottom_float(&table.common)
        || !matches!(table.common.vert_align, VertAlign::Top)
        || !matches!(table.common.horz_rel_to, HorzRelTo::Column)
        || !matches!(table.common.horz_align, HorzAlign::Left)
        || signed_hwpunit(table.common.horizontal_offset) != 0
        || signed_hwpunit(table.common.vertical_offset) != 0
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || cell.row != 0
        || cell.col != 0
        || cell.row_span != 1
        || cell.col_span != 1
        || signed_hwpunit(table.common.width) <= 0
        || declared_height_hu <= 0
        || table.caption.is_some()
        || table.outer_margin_left <= 0
        || table.outer_margin_right <= 0
        || table.outer_margin_top <= 0
        || table.outer_margin_bottom <= 0
        || table.outer_margin_left != table.outer_margin_right
        || table.outer_margin_left != table.outer_margin_top
        || table.outer_margin_left != table.outer_margin_bottom
    {
        return None;
    }

    let effective_padding = cell.effective_padding(&table.padding);
    if effective_padding.top < 0 || effective_padding.bottom < 0 {
        return None;
    }

    // Count only real stored text lines.  A composed atom/spacer makes the count diverge from the
    // RowCut and is therefore rejected by the exact fragment-boundary check below.
    let mut previous: Option<(usize, &crate::model::paragraph::LineSeg)> = None;
    let mut stored_lines_before = 0usize;
    let mut reset_witness = None;
    'paragraphs: for (para_index, paragraph) in cell.paragraphs.iter().enumerate() {
        for seg in paragraph.line_segs.iter().filter(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && seg.text_height > 0
        }) {
            if let Some((previous_para_index, previous_seg)) = previous {
                if previous_para_index != para_index
                    && previous_seg.vertical_pos > 0
                    && seg.vertical_pos == 0
                {
                    reset_witness = Some((stored_lines_before, previous_seg));
                    break 'paragraphs;
                }
            }
            stored_lines_before += 1;
            previous = Some((para_index, seg));
        }
    }
    let (reset_unit_end, previous_seg) = reset_witness?;
    let stored_head_height_hu = i64::from(previous_seg.vertical_pos)
        + i64::from(previous_seg.text_height)
        + i64::from(effective_padding.top)
        + i64::from(effective_padding.bottom);
    if (stored_head_height_hu - i64::from(declared_height_hu)).abs() > 1 {
        return None;
    }

    let is_first_fragment = !is_continuation
        && start_cut.is_empty()
        && end_cut.len() == 1
        && end_cut[0] == reset_unit_end;
    let is_final_successor = is_continuation
        && start_cut.len() == 1
        && start_cut[0] == reset_unit_end
        && end_cut.is_empty();
    if !is_first_fragment && !is_final_successor {
        return None;
    }

    Some(NativeStoredResetFragmentPaintGeometry {
        outer_top_hu: i32::from(table.outer_margin_top),
        first_fragment_height_hu: is_first_fragment.then_some(declared_height_hu),
    })
}

/// [Task #1658 v3] 페이지 하단 고정(vert=쪽·valign=Bottom) 자리차지 개체 (결재/서명 틀).
/// 한글은 이를 본문 하단에 절대배치(겹침 허용)하고 본문 텍스트를 그 위까지만 흐르게
/// 한다(하단 배타 영역) — 문서순 flow 소비 대상이 아니다. #1653 RCA 패턴 B.
pub(crate) fn is_page_bottom_fixed_float(common: &CommonObjAttr) -> bool {
    !common.treat_as_char
        && matches!(common.text_wrap, TextWrap::TopAndBottom)
        && matches!(common.vert_rel_to, VertRelTo::Page)
        && matches!(common.vert_align, VertAlign::Bottom)
}

/// Horizontal reference data used by float placement and table layout.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FloatPlacementContext {
    pub col_area: LayoutRect,
    pub body_area: Option<LayoutRect>,
    pub paper_width: Option<f64>,
    pub host_margin_left: f64,
    pub host_margin_right: f64,
}

impl FloatPlacementContext {
    pub(crate) fn new(col_area: LayoutRect) -> Self {
        Self {
            col_area,
            body_area: None,
            paper_width: None,
            host_margin_left: 0.0,
            host_margin_right: 0.0,
        }
    }

    pub(crate) fn with_body_area(mut self, body_area: LayoutRect) -> Self {
        self.body_area = Some(body_area);
        self
    }

    pub(crate) fn with_paper_width(mut self, paper_width: f64) -> Self {
        self.paper_width = Some(paper_width);
        self
    }

    pub(crate) fn with_host_margins(mut self, left: f64, right: f64) -> Self {
        self.host_margin_left = left;
        self.host_margin_right = right;
        self
    }
}

/// Compute the same depth-0 horizontal range used by table layout.
pub(crate) fn horizontal_range(
    common: &CommonObjAttr,
    width_px: f64,
    ctx: FloatPlacementContext,
    dpi: f64,
) -> (f64, f64) {
    let h_offset = hwpunit_to_px(signed_hwpunit(common.horizontal_offset), dpi);
    let col_area = ctx.col_area;
    let (ref_x, ref_w) = match common.horz_rel_to {
        HorzRelTo::Paper => {
            let fallback_paper_w = if width_px > col_area.width {
                col_area.x * 2.0 + width_px
            } else {
                col_area.x * 2.0 + col_area.width
            };
            let paper_w = ctx.paper_width.unwrap_or(fallback_paper_w);
            (0.0, paper_w)
        }
        HorzRelTo::Page => ctx
            .body_area
            .filter(|body| body.width > 0.0)
            .map(|body| (body.x, body.width))
            .unwrap_or((col_area.x, col_area.width)),
        HorzRelTo::Para => (
            col_area.x + ctx.host_margin_left,
            col_area.width - ctx.host_margin_left,
        ),
        HorzRelTo::Column => (col_area.x, col_area.width),
    };

    let x = crate::renderer::object_alignment::aligned_horizontal_origin(
        ref_x,
        ref_w,
        width_px,
        common.horz_align,
        h_offset,
    ) + overlay_outer_frame::overlay_outer_margin_left_hu(common)
        .map(|margin| hwpunit_to_px(margin, dpi))
        .unwrap_or(0.0);
    (x, x + width_px.max(0.0))
}

/// A placed float lane in page/column-relative coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FloatLane {
    /// Control identity within the paragraph owning this lane set.
    pub control_index: Option<usize>,
    pub x_start: f64,
    pub x_end: f64,
    pub top: f64,
    pub bottom: f64,
}

impl FloatLane {
    fn overlaps_x(&self, x_start: f64, x_end: f64) -> bool {
        ranges_overlap(self.x_start, self.x_end, x_start, x_end)
    }
}

/// Tracks bottom reservations for horizontally independent float lanes.
#[derive(Debug, Default, Clone)]
pub(crate) struct FloatLaneSet {
    lanes: Vec<FloatLane>,
}

impl FloatLaneSet {
    pub(crate) fn new() -> Self {
        Self { lanes: Vec::new() }
    }

    pub(crate) fn clear(&mut self) {
        self.lanes.clear();
    }

    pub(crate) fn lanes(&self) -> &[FloatLane] {
        &self.lanes
    }

    pub(crate) fn pushed_top(&self, x_start: f64, x_end: f64, raw_top: f64) -> f64 {
        self.lanes
            .iter()
            .filter(|lane| lane.overlaps_x(x_start, x_end))
            .fold(raw_top, |top, lane| top.max(lane.bottom))
    }

    /// 세로로도 겹치는 차선만 피한다. 아래쪽 차선은 그 위에 놓일 상자를 밀지 않는다.
    pub(crate) fn first_free_top(&self, x_start: f64, x_end: f64, top: f64, height: f64) -> f64 {
        let mut lanes: Vec<_> = self
            .lanes
            .iter()
            .filter(|lane| lane.overlaps_x(x_start, x_end))
            .collect();
        lanes.sort_by(|a, b| a.top.total_cmp(&b.top));
        lanes.into_iter().fold(top, |top, lane| {
            if lane.top < top + height && top < lane.bottom {
                lane.bottom
            } else {
                top
            }
        })
    }

    pub(crate) fn place(
        &mut self,
        control_index: Option<usize>,
        x_start: f64,
        x_end: f64,
        raw_top: f64,
        height: f64,
    ) -> FloatLane {
        let top = self.pushed_top(x_start, x_end, raw_top);
        self.place_at(control_index, x_start, x_end, top, height)
    }

    /// 이미 정한 자리에 차선을 등록한다.
    pub(crate) fn place_at(
        &mut self,
        control_index: Option<usize>,
        x_start: f64,
        x_end: f64,
        top: f64,
        height: f64,
    ) -> FloatLane {
        let lane = FloatLane {
            control_index,
            x_start,
            x_end,
            top,
            bottom: top + height.max(0.0),
        };
        self.lanes.push(lane);
        lane
    }

    pub(crate) fn max_bottom(&self) -> f64 {
        self.lanes
            .iter()
            .map(|lane| lane.bottom)
            .fold(0.0, f64::max)
    }
}

pub(crate) fn ranges_overlap(a_start: f64, a_end: f64, b_start: f64, b_end: f64) -> bool {
    let a0 = a_start.min(a_end);
    let a1 = a_start.max(a_end);
    let b0 = b_start.min(b_end);
    let b1 = b_start.max(b_end);
    a0 < b1 && b0 < a1
}

/// [#8715] 문단 기준 어울림 표의 첫 조각이 오프셋 위에 더 여는 바깥 위 여백(px).
///
/// 문단 기준 양수 오프셋은 표의 바깥 상자(바깥 여백 포함)를 문단 위끝에서 띄운다. 그래서
/// 괘선 위끝은 `문단 위끝 + 오프셋 + outer_margin_top` 이다 — 자리차지 표의 비분할 경로
/// (`compute_table_y_position`, #898·#6598)와 같은 기준이다. 정본: 상주시 장기요양기관 지정
/// 심사 기준(20579561) 1쪽, 오프셋 1859HU·바깥 위 141HU 어울림 표의 위 괘선이 한/글 2020
/// PDF 에서 163.5px(= 137.4 + 24.8 + 1.9)이고 rhwp 는 162.2 였다. 분할 예산과 조각 배치가
/// 같은 값을 쓴다. 자리차지(TopAndBottom) 분할 조각은 앞 표·host 여백 갈래가 따로 정하므로
/// 이 값을 쓰지 않는다. 글자 없는 host 의 표는 빈 host 원점 갈래가 이미 바깥 위 여백을 연다
/// (같은 문서 5쪽 오프셋 98HU 표: 한/글 위 괘선 140 = 137.4 + 1.3 + 1.9, 종전 rhwp 와 같다).
pub(crate) fn para_square_first_fragment_outer_top_px(
    para: &Paragraph,
    table: &Table,
    dpi: f64,
) -> f64 {
    if !para_has_non_whitespace_text(para)
        || table.common.treat_as_char
        || !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || signed_hwpunit(table.common.vertical_offset) <= 0
    {
        return 0.0;
    }
    hwpunit_to_px(i32::from(table.outer_margin_top).max(0), dpi)
}

/// [#8481] 앞 문단의 저장 줄 끝이 증언하는 앵커 자리에서 표 시작점(앵커 + 오프셋)이 이미
/// 본문 아래끝 밖이면, 오프셋은 앞 쪽에서 쓰이지 않았다.
///
/// [`para_offset_consumed_by_page_break`] 는 앵커 문단 첫 줄의 저장 vpos 를 앵커 자리로 읽는다.
/// 그 값이 앞 문단의 저장 줄 끝보다 위를 가리키면(앵커가 앞 문단과 겹치는 낡은 값) 실제 앵커는
/// 앞 문단 끝이다. 거기에 오프셋을 얹은 표 시작점이 본문 밖이면 표는 앞 쪽에서 시작조차 못 하고
/// 문단째 새 쪽으로 넘어가므로, 새 쪽에서 오프셋을 그대로 쓴다. 정본: 1051000-201000050
/// 165쪽(구역 1 문단 1350) — 앞 문단 끝 64810HU + 오프셋 2660 = 67470 > 본문 65767, 한/글 2024
/// 표 위 괘선 171.4px = 본문 위 132.3 + 오프셋 35.5 + 바깥 위 3.8.
pub(crate) fn para_offset_anchor_starts_beyond_page(
    previous: Option<&Paragraph>,
    para: &Paragraph,
    table: &Table,
    available_height: f64,
    dpi: f64,
) -> bool {
    let common = &table.common;
    let offset = signed_hwpunit(common.vertical_offset);
    if common.treat_as_char
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || offset <= 0
        || !available_height.is_finite()
        || available_height <= 0.0
    {
        return false;
    }
    let (Some(host), Some(previous_last)) = (
        para.line_segs.first(),
        previous.and_then(|previous| previous.line_segs.last()),
    ) else {
        return false;
    };
    let valid = |line: &crate::model::paragraph::LineSeg| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.line_height > 0
    };
    if !valid(host) || !valid(previous_last) {
        return false;
    }
    let previous_end = i64::from(previous_last.vertical_pos)
        + i64::from(previous_last.line_height)
        + i64::from(previous_last.line_spacing);
    // 앞 문단이 같은 저장 쪽에서 앵커보다 위에서 시작해 앵커를 지나 끝날 때만 낡은 값이다.
    if i64::from(previous_last.vertical_pos) > i64::from(host.vertical_pos)
        || previous_end <= i64::from(host.vertical_pos)
    {
        return false;
    }
    hwpunit_to_px(
        i32::try_from(previous_end + i64::from(offset)).unwrap_or(i32::MAX),
        dpi,
    ) >= available_height
}

/// [#8810] 쪽 기준(`VertRelTo::Page`) 자리차지 표의 첫 조각 세로 오프셋(px, 부호 있음).
///
/// 쪽 기준 오프셋의 원점은 본문 위끝이다(비분할 경로 `compute_table_y_position` 과 같은
/// 기준). 첫 조각이 빈 쪽을 여는 자리 — 흐름 원점이 본문 위끝 — 에서는 이 오프셋이 곧
/// 흐름 원점에서의 거리이므로, 분할 예산과 조각 배치가 같은 값을 소비한다. 음수면 표가
/// 본문 위로 올라가고 그만큼 첫 조각이 길어진다. 정본: 공개 결재문서 `36400259` 1쪽, 오프셋
/// −1426HU(−19.0px) 표의 첫 글줄이 한/글 PDF 에서 본문 위 113.4 보다 18.6px 위에 있다.
///
/// 흐름이 이미 내려간 자리에서 시작하는 조각은 쪽 기준 원점과 흐름 원점이 다르므로 호출자가
/// 이 값을 쓰지 않는다. 정렬이 위가 아닌 표는 오프셋의 의미가 달라 제외한다.
pub(crate) fn page_relative_first_fragment_offset_px(table: &Table, dpi: f64) -> Option<f64> {
    (!table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
        && matches!(table.common.vert_rel_to, VertRelTo::Page)
        && matches!(table.common.vert_align, VertAlign::Top))
    .then(|| hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi))
}

/// 쪽 기준 어울림 표의 첫 조각이 흐름 원점에서 더 내려갈 거리(px).
///
/// 쪽 기준 오프셋의 원점은 본문 위끝이라, 흐름이 `flow_height` 만큼 내려간 쪽에서 표를
/// 나누기 시작하면 첫 조각은 흐름 자리가 아니라 저장 오프셋 자리에 놓인다. 분할 예산과
/// 조각 배치가 같은 값을 소비한다. 문서 #850 5쪽 문단 17: 흐름 680.8px, 오프셋
/// 53720HU(716.3px)인 33행 표를 한/글은 716.3px 에 놓고 그 쪽에 7행만 담는다.
/// 흐름이 이미 오프셋을 지났으면 0 을 돌려준다.
pub(crate) fn page_anchored_square_first_fragment_advance_px(
    table: &Table,
    flow_height: f64,
    dpi: f64,
) -> f64 {
    if !page_anchored_square(table) {
        return 0.0;
    }
    (hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi) - flow_height).max(0.0)
}

/// 쪽 위끝을 기준으로 놓인 어울림 표인가.
fn page_anchored_square(table: &Table) -> bool {
    let common = &table.common;
    !common.treat_as_char
        && common.text_wrap == TextWrap::Square
        && common.vert_rel_to == VertRelTo::Page
        && common.vert_align == VertAlign::Top
}

/// 글자처럼 취급 표가 줄 하나를 채우고, 자리차지 표의 제어 문자가 놓인 다음 줄은 저장 위치가
/// 되감겼는가. 되감긴 줄은 다음 쪽에 있으므로 그 줄에 앵커된 표도 앞 줄의 표보다 먼저 놓이지 않고,
/// 세로 오프셋은 새 쪽 위끝에서 잰다(문서 이슈 #992 3쪽: 본문 위 + 1124HU + 바깥 위 141HU).
pub(crate) fn stored_float_line_opens_page_after_inline_table(para: &Paragraph) -> bool {
    para.controls.iter().enumerate().any(|(index, control)| {
        let Control::Table(table) = control else {
            return false;
        };
        if !is_para_topbottom_float(&table.common) {
            return false;
        }
        let Some(line) =
            crate::renderer::layout::control_line_seg_index(para, index).filter(|&line| line > 0)
        else {
            return false;
        };
        let (Some(above), Some(own)) = (para.line_segs.get(line - 1), para.line_segs.get(line))
        else {
            return false;
        };
        own.vertical_pos < above.vertical_pos
            && para.controls[..index].iter().enumerate().any(|(ci, c)| {
                matches!(c, Control::Table(inline)
                    if inline.common.treat_as_char
                        && i64::from(above.line_height) >= i64::from(inline.common.height))
                    && crate::renderer::layout::control_line_seg_index(para, ci) == Some(line - 1)
            })
    })
}

/// [#6143] 문단 기준 양수 오프셋이 **쪽 경계에서 이미 소진**됐는지 판정한다.
///
/// 오프셋의 기준점은 앵커 문단이 놓인 자리다. 저장 사다리가 준 앵커 자리에 오프셋을
/// 얹었을 때 표 상단이 이 쪽 바닥에서 최소 조각(`MIN_FRAGMENT_KEEP_PX`)도 남기지 못하는
/// 자리에 떨어진다면, 그 자리는 **앞 쪽 바닥**이고 오프셋은 거기서 이미 쓰였다. 그런
/// 조각을 이 쪽 최상단에서 다시 오프셋만큼 밀면 쪽 상단에 빈 띠가 생기고, 그만큼 조각이
/// 짧아져 표가 한 쪽 더 갈라진다(156555538 9쪽: 앵커 vpos=32514(433.5px) + off=41592
/// (554.6px) = 988.1px 로 가용 990.3px 의 바닥. 한글 17쪽 ↔ rhwp 18쪽).
///
/// 반대로 앵커 자리 + 오프셋이 쪽 안에 여유 있게 들어가면 그 오프셋은 이 쪽에서 유효한
/// 통상적인 미세 이동이므로 그대로 둔다(1342000 교육부 맵 p25: 200.0 + 10.0 ≪ 585.9).
///
/// [#8105] 첫 조각이 시작하려면 최소 조각(25px)뿐 아니라 나눌 수 없는 0행 전체가 들어가야
/// 한다. `hwpx_sample2.hwp` 표 `pi=69` 는 앵커 1016.48 + 오프셋 4.0 뒤에 26.4px 가 남지만
/// 0행(한 줄, 선언 28.41px)이 들어가지 않아 한/글 2024 는 표를 6쪽에서 오프셋 없이 연다 —
/// 저장 첫 프레임 1038.01px 와 PDF 첫 조각 1037.88px 가 본문 아래 닫는 선 − (본문 위 + 바깥
/// 위 여백) 이다. 오프셋을 그대로 물면 첫 조각이 4px 짧아져 그 몫이 다음 조각으로 넘어간다.
pub(crate) fn para_offset_consumed_by_page_break(
    para: &Paragraph,
    table: &Table,
    available_height: f64,
    dpi: f64,
) -> bool {
    /// 오프셋을 적용한 자리에 이만큼도 안 남으면 그 자리에서는 조각이 시작될 수 없다.
    const MIN_FRAGMENT_KEEP_PX: f64 = 25.0;

    let common = &table.common;
    if common.treat_as_char || !matches!(common.vert_rel_to, VertRelTo::Para) {
        return false;
    }
    let offset = signed_hwpunit(common.vertical_offset);
    if offset <= 0 {
        return false;
    }
    if !available_height.is_finite() || available_height <= 0.0 {
        return false;
    }
    if stored_float_line_opens_page_after_inline_table(para) {
        return false;
    }
    let anchor_top = para
        .line_segs
        .first()
        .map(|seg| hwpunit_to_px(seg.vertical_pos, dpi))
        .unwrap_or(0.0);
    // 0행 칸이 모두 한 줄 이하면 그 행은 가를 수 없다 — 첫 조각은 행 전체를 담아야 한다.
    let first_row_cells = || {
        table
            .cells
            .iter()
            .filter(|cell| cell.row == 0 && cell.row_span <= 1)
    };
    let unsplittable_first_row = first_row_cells().next().is_some()
        && first_row_cells().all(|cell| {
            cell.paragraphs.len() <= 1
                && cell.paragraphs.iter().all(|para| para.line_segs.len() <= 1)
        });
    let entry_need = if unsplittable_first_row {
        first_row_cells()
            .map(|cell| hwpunit_to_px(cell.height as i32, dpi))
            .fold(MIN_FRAGMENT_KEEP_PX, f64::max)
    } else {
        MIN_FRAGMENT_KEEP_PX
    };
    anchor_top + hwpunit_to_px(offset, dpi) + entry_need >= available_height
}

/// [#8737] 셀 내용의 저장 끝(마지막 문단 마지막 줄의 vpos + 줄 높이, HWPUNIT).
/// 한/글은 셀 세로 정렬을 이 내용 묶음(자리차지 그림 + 그에 밀린 줄 포함)에 적용한다.
///
/// 마지막 문단의 앵커 줄이 폭 0 이면 그 줄은 표를 밀지 않고 표가 문단 위끝을 연다. 내용은 그 표의
/// 바깥 상자 끝까지다(문서 이슈 #305 6쪽: 줄 41797, 표 9356 + 위아래 여백 566, 한컴 인쇄의 칸 위
/// 여백 23.4px = (55221 - 51719) / 2).
pub(crate) fn stored_cell_content_extent_hu(paragraphs: &[Paragraph]) -> Option<i32> {
    let index = paragraphs.len().checked_sub(1)?;
    let last = paragraphs[index].line_segs.last()?;
    let line_end = last.vertical_pos.checked_add(last.line_height)?;
    let Some(origin) = stored_cell_zero_width_line_origin_hu(paragraphs, index) else {
        return Some(line_end);
    };
    let [Control::Table(table)] = paragraphs[index].controls.as_slice() else {
        return Some(line_end);
    };
    let table_end = origin
        .checked_add(signed_hwpunit(table.common.vertical_offset).max(0))?
        .checked_add(i32::from(table.outer_margin_top))?
        .checked_add(i32::try_from(table.common.height).ok()?)?
        .checked_add(i32::from(table.outer_margin_bottom))?;
    Some(line_end.max(table_end))
}

/// 칸의 둘째 이후 문단이 폭 0 앵커 줄로 표를 열 때 그 문단의 위끝(HWPUNIT, 칸 내용 기준).
///
/// 저장 줄이 앞 문단의 끝과 같아야 표에 밀리지 않은 문단 위끝이다.
pub(crate) fn stored_cell_zero_width_line_origin_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let para = paragraphs.get(para_index)?;
    let previous = paragraphs[para_index.checked_sub(1)?].line_segs.last()?;
    let line = para.line_segs.first()?;
    (super::zero_width_line_hosts_topbottom_table(para)
        && previous.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && previous
            .vertical_pos
            .checked_add(previous.line_height)?
            .checked_add(previous.line_spacing)?
            == line.vertical_pos)
        .then_some(line.vertical_pos)
}

/// 첫 줄을 수용한 가로 칸의 같은 줄 사다리가 선언한 칸 끝을 넘어가는지 확인한다.
/// 선언 프레임을 저장 이후의 줄 추가에도 그대로 사용할 수 있는지 판단하는 근거다.
pub(crate) fn table_cell_lines_exceed_frame(table: &Table) -> bool {
    table.cells.iter().any(|cell| {
        let Ok(height) = i32::try_from(cell.height) else {
            return false;
        };
        let Some(first) = cell.paragraphs.first().and_then(|p| p.line_segs.first()) else {
            return false;
        };
        if cell.text_direction != 0
            || first.vertical_pos < 0
            || first.line_height <= 0
            || first.vertical_pos.saturating_add(first.line_height) > height
            || !stored_cell_content_extent_hu(&cell.paragraphs).is_some_and(|end| end > height)
        {
            return false;
        }

        // 쪽별로 0부터 다시 시작하는 줄의 끝은 칸 전체의 좌표가 아니다.
        let mut previous = first.vertical_pos;
        cell.paragraphs
            .iter()
            .flat_map(|p| &p.line_segs)
            .all(|line| {
                let continues = line.vertical_pos >= previous;
                previous = line.vertical_pos;
                continues
            })
    })
}

/// [#11059, #6787] 음수 이동을 문단 위끝에서 멈춘 높이가 저장 첫 줄과
/// 맞아도, 같은 문단의 다른 자리차지 표까지 그 줄 위에 들어간다는 보장은 없다.
pub(crate) fn stored_cell_table_pushed_line_origin_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
    common: &CommonObjAttr,
) -> Option<i32> {
    let origin = stored_cell_picture_line_origin_from_top_hu(paragraphs, para_index, common)?;
    if signed_hwpunit(common.vertical_offset) < 0
        && paragraphs
            .get(para_index)?
            .controls
            .iter()
            .filter(|control| {
                matches!(control, Control::Table(table)
                if !table.common.treat_as_char && table.common.text_wrap == TextWrap::TopAndBottom)
            })
            .nth(1)
            .is_some()
    {
        return None;
    }
    Some(origin)
}

/// [#8756] 칸 문단의 자리차지 표가 자기 앵커 줄을 아래로 민 저장 형상(`stored_cell_table_pushed_line_origin_hu`)
/// 이면 칸 내용의 저장 끝(HWPUNIT)을 돌려준다.
///
/// 한/글은 이 표를 문단 시작에 두고 밀린 줄을 그 아래에 둔 채 저장하므로, 칸이 차지하는 내용은
/// 저장 끝까지다. 재조판 스택은 밀린 줄 뒤에 표를 다시 쌓아 내용을 표 높이만큼 부풀린다(10k
/// 00039 r15: 저장 끝 8067HU, 선언 10072HU 인데 스택은 192px = 14400HU). 측정·배치의 칸 요구
/// 높이와 칸 세로 정렬이 이 값을 함께 쓴다.
pub(crate) fn stored_cell_pushed_line_block_extent_hu(paragraphs: &[Paragraph]) -> Option<i32> {
    let pushed = paragraphs.iter().enumerate().any(|(index, para)| {
        para.controls.iter().any(|control| match control {
            Control::Table(table) => {
                stored_cell_table_pushed_line_origin_hu(paragraphs, index, &table.common).is_some()
            }
            _ => false,
        })
    });
    // 자식 표의 글줄이 바뀌면 호스트의 옛 끝으로 현재 조각의 높이를 닫을 수 없다.
    if !pushed
        || paragraphs.iter().flat_map(|para| &para.controls).any(
            |control| matches!(control, Control::Table(child) if child.has_edited_cell_lines()),
        )
    {
        return None;
    }
    // 저장 끝은 칸 내용이 한 프레임에 이어 저장됐을 때만 내용 높이다. 쪽을 넘는 칸은 조각마다
    // vpos 를 0 부터 다시 저장하므로(#1949 115쪽 거대 칸) 마지막 줄 끝이 내용 높이가 아니다.
    let mut previous = i32::MIN;
    let continuous = paragraphs
        .iter()
        .flat_map(|para| para.line_segs.iter())
        .all(|line| {
            let ordered = line.vertical_pos >= previous;
            previous = line.vertical_pos;
            ordered
        });
    if continuous {
        stored_cell_content_extent_hu(paragraphs)
    } else {
        None
    }
}

/// [#8737] 셀 세로 정렬이 저장 내용 묶음을 옮기는 양(px).
pub(crate) fn stored_cell_block_align_shift(
    align: crate::model::table::VerticalAlign,
    inner_height: f64,
    paragraphs: &[Paragraph],
    dpi: f64,
) -> f64 {
    use crate::model::table::VerticalAlign;
    let Some(extent) = stored_cell_content_extent_hu(paragraphs) else {
        return 0.0;
    };
    let free = (inner_height - hwpunit_to_px(extent, dpi)).max(0.0);
    match align {
        VerticalAlign::Top => 0.0,
        VerticalAlign::Center => free / 2.0,
        VerticalAlign::Bottom => free,
    }
}

/// [#8737] 셀 문단의 자리차지 그림(세로 기준 문단)이 **자기 앵커 줄을 아래로 민** 저장 형상이면
/// 그림 원점(문단 시작, HWPUNIT, 셀 내용 기준)을 돌려준다.
///
/// 한/글은 이 그림을 문단 맨 위에 두고 첫 줄을 그림 틀 아래로 밀어 저장한다. 그래서 첫 줄
/// vpos 가 「문단 시작 + 그림 틀(높이 + 위아래 바깥 여백 + 양수 세로 오프셋)」과 정확히 같다
/// (1311000-201100031 33쪽: 0 + 12615 = 12615). 이 등식이 없으면(줄이 그림에 밀리지 않은
/// #5734 의 쌓인 그림 등) `None` 이고, 호출자는 종전대로 저장 줄 vpos 를 원점으로 쓴다.
pub(crate) fn stored_cell_picture_pushed_line_origin_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
    common: &CommonObjAttr,
) -> Option<i32> {
    if signed_hwpunit(common.vertical_offset) < 0 {
        return None;
    }
    stored_cell_picture_line_origin_from_top_hu(paragraphs, para_index, common)
}

/// [`stored_cell_picture_line_origin_from_top_hu`]와 같은 저장 형상에서 그림 위끝(HWPUNIT, 셀
/// 내용 기준)을 돌려준다. 음수 세로 오프셋은 문단 위로 올라가지 않고 그림이 위 바깥여백에서
/// 멈춘다(문서 이슈 #837 74쪽). 문서 #791 12쪽 왼쪽 칸: 오프셋 −500, 그림 23857, 첫 줄 23857.
pub(crate) fn stored_cell_pushed_picture_top_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
    common: &CommonObjAttr,
) -> Option<i32> {
    let offset = signed_hwpunit(common.vertical_offset);
    let lead = if offset < 0 {
        i32::from(common.margin.top)
    } else {
        offset
    };
    stored_cell_picture_line_origin_from_top_hu(paragraphs, para_index, common)?.checked_add(lead)
}

/// 음수 세로 오프셋도 받는 판정. 한/글은 그림을 문단 위끝에서 멈추므로 줄을 덜 밀지 않는다
/// (문서 이슈 #837 74쪽: 그림 높이 9704, 오프셋 -576, 저장 줄 9704).
pub(crate) fn stored_cell_picture_line_origin_from_top_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
    common: &CommonObjAttr,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let para = paragraphs.get(para_index)?;
    let first = para.line_segs.first()?;
    let offset = signed_hwpunit(common.vertical_offset).max(0);
    if common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || !common.flow_with_text
        || para.stored_text_partition_is_dirty()
        || first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    {
        return None;
    }
    let frame = i32::try_from(common.height)
        .ok()?
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?
        .checked_add(offset)?;
    // 같은 문단에서 줄바꿈 뒤에 놓인 표는 앞줄의 끝에서 시작한다.
    // 두 번째 저장 줄이 표 바깥 높이만큼 정확히 밀린 경우에만 이 간격을 쓴다.
    if let ([Control::Table(table)], [_, next]) =
        (para.controls.as_slice(), para.line_segs.as_slice())
    {
        if frame > 0
            && first.line_height > 0
            && first.line_spacing >= 0
            && next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && next.text_start > first.text_start
            && !para.cell_format_vpos_dirty
            && !table.has_edited_cell_lines()
            && para.text.ends_with('\n')
            && para.control_utf16_positions().first() == Some(&para.line_seg_text_start(1))
        {
            let end = first
                .vertical_pos
                .checked_add(first.line_height)?
                .checked_add(first.line_spacing)?;
            if end.checked_add(frame)? == next.vertical_pos {
                return Some(end);
            }
        }
    }
    let para_start = if para_index == 0 {
        0
    } else {
        let previous = paragraphs[para_index - 1].line_segs.last()?;
        if previous.line_spacing < 0 || previous.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
            return None;
        }
        previous
            .vertical_pos
            .checked_add(previous.line_height)?
            .checked_add(previous.line_spacing)?
    };
    (frame > 0 && first.vertical_pos == para_start.checked_add(frame)?).then_some(para_start)
}

/// 칸 맨 위 자리차지 그림이 자기 빈 앵커 줄을 덮고, 그 줄의 저장 전진 끝에서 시작하는 다음
/// 문단이 그림 아래에 놓이면 그림 원점(칸 내용 기준 0)을 돌려준다.
///
/// 칸 세로 정렬은 그림과 다음 문단을 담은 저장 내용 묶음 전체에 적용된다(한/글 2020: 상장 리츠
/// 육성 보도자료 1쪽 부처 로고 칸 — 앵커 줄 0..6080HU 가 로고 5669HU 를 덮고 다음 그림이
/// 6080HU 에서 시작한다. 로고만 가운데에 두면 다음 그림에 가려진다).
pub(crate) fn stored_opening_cell_picture_above_next_line(
    paragraphs: &[Paragraph],
    para_index: usize,
    common: &CommonObjAttr,
) -> bool {
    use crate::model::paragraph::LineSeg;
    let (0, [host, next, ..]) = (para_index, paragraphs) else {
        return false;
    };
    let ([line], Some(successor)) = (host.line_segs.as_slice(), next.line_segs.first()) else {
        return false;
    };
    let offset = signed_hwpunit(common.vertical_offset);
    let frame = i64::from(common.height)
        + i64::from(common.margin.top)
        + i64::from(common.margin.bottom)
        + i64::from(offset);
    is_para_topbottom_float(common)
        && common.vert_align == VertAlign::Top
        && common.flow_with_text
        && offset >= 0
        && host.text.trim().is_empty()
        && host.controls.len() == 1
        && !host.stored_text_partition_is_dirty()
        && !next.stored_text_partition_is_dirty()
        && (line.tag | successor.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.vertical_pos == 0
        && line.line_height > 0
        && i64::from(line.line_height) < frame
        && i64::from(line.line_height) + i64::from(line.line_spacing)
            == i64::from(successor.vertical_pos)
        && frame <= i64::from(successor.vertical_pos)
}

/// 쪽·용지 기준 자리차지 표 위에 글줄 본체가 들어가면 그 줄은 위에 남는다.
/// 줄 뒤 간격은 다음 줄 원점에는 포함하되 표와 충돌하는 본체 높이에 더하지 않는다.
pub(crate) fn line_advance_above_page_table(
    line: &crate::model::paragraph::LineSeg,
    host_top: f64,
    band_top: f64,
    dpi: f64,
) -> Option<f64> {
    let height = line.line_height.max(0);
    (host_top + hwpunit_to_px(height, dpi) <= band_top + 0.5)
        .then(|| hwpunit_to_px(height.saturating_add(line.line_spacing.max(0)), dpi))
}

/// 저장 줄 끝이 다음 문단의 저장 앵커와 정확히 닿는 글 문단을 이미 저장 위치보다 한 줄 넘게
/// 아래에 수용했으면, 앵커가 내려온 거리(px)를 돌려준다. 앞쪽 내용이 저장한 뒤 늘어난 쪽이다.
pub(crate) fn stored_anchor_displacement(
    previous: Option<&Paragraph>,
    para: &Paragraph,
    flow_height: f64,
    source_origin_hu: i32,
    dpi: f64,
) -> Option<f64> {
    let previous = previous?;
    let last = previous.line_segs.last()?;
    let first = para.line_segs.first()?;
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    if !previous.controls.is_empty()
        || last.tag & synthetic != 0
        || first.tag & synthetic != 0
        || last.line_height <= 0
        || i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing)
            != i64::from(first.vertical_pos)
    {
        return None;
    }
    let anchor = hwpunit_to_px(first.vertical_pos.checked_sub(source_origin_hu)?, dpi);
    let line_box = hwpunit_to_px(last.line_height + last.line_spacing.max(0), dpi);
    (anchor + line_box <= flow_height).then_some(flow_height - anchor)
}

/// 같은 문단의 자리차지 그림이 첫 줄을 밀어낸 높이(HWPUNIT). 그 줄의 글자처럼 취급 그림은 띠 아래에
/// 놓인다.
///
/// 한/글 2020 Print(문서 #564 118쪽): 칸의 유일한 문단이 높이 45070 그림을 앵커하고 저장 첫 줄은
/// 45070 에서 시작한다. 그 줄의 범례 그림 위끝은 832.4px = 칸 안쪽 위 + 45070 이고, 칸 높이는
/// 45070 + 줄 높이 1767 + 안 여백 282 = 표 선언 47119 다. 측정과 배치가 함께 쓴다.
pub(crate) fn first_line_below_own_picture_band(
    cell: &crate::model::table::Cell,
    para_index: usize,
) -> Option<i32> {
    use crate::model::control::Control;
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    // 앞 문단이 있으면 첫 줄 위치에 앞 흐름과 문단 간격이 섞이므로 첫 문단만 본다.
    if para_index != 0 {
        return None;
    }
    let para = cell.paragraphs.first()?;
    let line = para.line_segs.first()?;
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos <= 0
    {
        return None;
    }
    para.controls
        .iter()
        .any(|control| {
            let Control::Picture(picture) = control else {
                return false;
            };
            let common = &picture.common;
            !common.treat_as_char
                && common.text_wrap == TextWrap::TopAndBottom
                && common.vert_rel_to == VertRelTo::Para
                && common.vert_align == VertAlign::Top
                && picture.caption.is_none()
                && signed_hwpunit(common.vertical_offset)
                    .max(0)
                    .checked_add(i32::from(common.margin.top))
                    .and_then(|top| top.checked_add(i32::try_from(common.height).ok()?))
                    .and_then(|bottom| bottom.checked_add(i32::from(common.margin.bottom)))
                    == Some(line.vertical_pos)
        })
        .then_some(line.vertical_pos)
}

/// 글자 없는 문단에서 글자처럼 취급한 형제 개체의 줄 아래로 오프셋이 내려간 문단 기준 어울림 표.
pub(crate) fn square_table_starts_below_inline_line(para: &Paragraph, table: &Table) -> bool {
    let inline_line = para
        .controls
        .iter()
        .any(|control| matches!(control, Control::Table(t) if t.common.treat_as_char));
    let line_height = para.line_segs.first().map_or(0, |line| line.line_height);
    inline_line
        && !para
            .text
            .chars()
            .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace())
        && !table.common.treat_as_char
        && matches!(table.common.text_wrap, TextWrap::Square)
        && matches!(table.common.vert_rel_to, VertRelTo::Para)
        && matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
        && line_height > 0
        && signed_hwpunit(table.common.vertical_offset) >= line_height
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{HorzAlign, HorzRelTo, VertAlign};
    use crate::model::table::Cell;
    use crate::renderer::layout_frame::FrameExclusionPolicy;

    fn base_common() -> CommonObjAttr {
        CommonObjAttr {
            text_wrap: TextWrap::TopAndBottom,
            vert_rel_to: VertRelTo::Para,
            horz_rel_to: HorzRelTo::Column,
            horz_align: HorzAlign::Left,
            ..Default::default()
        }
    }

    fn supported_picture(flow: TextFlow) -> Picture {
        Picture {
            common: CommonObjAttr {
                width: 300,
                height: 200,
                text_wrap: TextWrap::Square,
                text_flow: flow,
                vert_rel_to: VertRelTo::Para,
                vert_align: VertAlign::Top,
                horz_rel_to: HorzRelTo::Column,
                horz_align: HorzAlign::Left,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn picture_exclusion_maps_all_four_side_wrap_flows() {
        let both_sides = resolve_picture_exclusion(
            &supported_picture(TextFlow::BothSides),
            0..1_000,
            0..1_000,
            50,
            PaperOrigin::default(),
        )
        .expect("BothSides is represented by the physical row frame");
        assert_eq!(both_sides.policy, FrameExclusionPolicy::BothSides);

        let largest_only = resolve_picture_exclusion(
            &supported_picture(TextFlow::LargestOnly),
            0..1_000,
            0..1_000,
            50,
            PaperOrigin::default(),
        )
        .expect("LargestOnly has a recovered frame policy");
        assert_eq!(largest_only.policy, FrameExclusionPolicy::LargestSide);

        // #7484 independently printed LeftOnly/RightOnly picture rows.
        // Preserve their physical lane ownership after ordinary and local edits.
        let left_only = resolve_picture_exclusion(
            &supported_picture(TextFlow::LeftOnly),
            0..1_000,
            0..1_000,
            50,
            PaperOrigin::default(),
        )
        .expect("LeftOnly has a physical left-side lane");
        assert_eq!(left_only.policy, FrameExclusionPolicy::LeftSide);
        let right_only = resolve_picture_exclusion(
            &supported_picture(TextFlow::RightOnly),
            0..1_000,
            0..1_000,
            50,
            PaperOrigin::default(),
        )
        .expect("RightOnly has a physical right-side lane");
        assert_eq!(right_only.policy, FrameExclusionPolicy::RightSide);
    }

    #[test]
    fn picture_exclusion_uses_flow_frame_for_oversized_current_square_float() {
        let mut picture = supported_picture(TextFlow::BothSides);
        picture.shape_attr.current_width = 900;
        picture.shape_attr.current_height = 800;

        let exclusion =
            resolve_picture_exclusion(&picture, 0..1_000, 0..1_000, 50, PaperOrigin::default())
                .expect("Square side-wrap float has a physical row frame");

        assert_eq!(exclusion.horizontal, 0..300);
        assert_eq!(exclusion.vertical, 50..250);
    }

    #[test]
    fn picture_exclusion_rejects_non_square_or_inline_hosts() {
        let mut picture = supported_picture(TextFlow::BothSides);
        picture.common.treat_as_char = true;
        assert!(
            resolve_picture_exclusion(&picture, 0..1_000, 0..1_000, 0, PaperOrigin::default())
                .is_none()
        );

        picture.common.treat_as_char = false;
        picture.common.text_wrap = TextWrap::TopAndBottom;
        assert!(
            resolve_picture_exclusion(&picture, 0..1_000, 0..1_000, 0, PaperOrigin::default())
                .is_none()
        );
    }

    #[test]
    fn signed_hwpunit_preserves_negative_offsets() {
        assert_eq!(signed_hwpunit((-43892i32) as u32), -43892);
        assert_eq!(signed_hwpunit(51100), 51100);
    }

    #[test]
    fn para_topbottom_float_predicate_requires_non_tac_para_topbottom() {
        let mut common = base_common();
        assert!(is_para_topbottom_float(&common));

        common.treat_as_char = true;
        assert!(!is_para_topbottom_float(&common));

        common.treat_as_char = false;
        common.text_wrap = TextWrap::Square;
        assert!(!is_para_topbottom_float(&common));

        common.text_wrap = TextWrap::TopAndBottom;
        common.vert_rel_to = VertRelTo::Page;
        assert!(!is_para_topbottom_float(&common));
    }

    #[test]
    fn lane_set_does_not_push_non_overlapping_ranges() {
        let mut lanes = FloatLaneSet::new();
        let first = lanes.place(None, 0.0, 100.0, 10.0, 40.0);
        let second = lanes.place(None, 120.0, 200.0, 10.0, 20.0);

        assert_eq!(first.bottom, 50.0);
        assert_eq!(second.bottom, 30.0);
        assert_eq!(lanes.max_bottom(), 50.0);
    }

    #[test]
    fn lane_set_pushes_overlapping_ranges() {
        let mut lanes = FloatLaneSet::new();
        lanes.place(None, 0.0, 100.0, 10.0, 40.0);
        let second = lanes.place(None, 90.0, 160.0, 10.0, 20.0);

        assert_eq!(second.bottom, 70.0);
        assert_eq!(lanes.max_bottom(), 70.0);
    }

    #[test]
    fn horizontal_range_matches_column_right_offset_rule() {
        let mut common = base_common();
        common.horz_align = HorzAlign::Right;
        common.horizontal_offset = 10;

        let ctx = FloatPlacementContext::new(LayoutRect {
            x: 20.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        });
        let (x0, x1) = horizontal_range(&common, 50.0, ctx, 7200.0);

        assert_eq!(x0, 160.0);
        assert_eq!(x1, 210.0);
    }

    #[test]
    fn horizontal_range_uses_body_area_for_page_relative_objects() {
        let mut common = base_common();
        common.horz_rel_to = HorzRelTo::Page;
        common.horz_align = HorzAlign::Center;

        let ctx = FloatPlacementContext::new(LayoutRect {
            x: 20.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        })
        .with_body_area(LayoutRect {
            x: 40.0,
            y: 0.0,
            width: 300.0,
            height: 100.0,
        });
        let (x0, x1) = horizontal_range(&common, 100.0, ctx, 7200.0);

        assert_eq!(x0, 140.0);
        assert_eq!(x1, 240.0);
    }

    fn stored_reset_fragment_candidate() -> (Paragraph, Table) {
        let mut cell = Cell::new_empty(0, 0, 41_954, 2_282, 1);
        cell.paragraphs = vec![
            Paragraph {
                line_segs: vec![
                    LineSeg {
                        vertical_pos: 0,
                        line_height: 2_000,
                        text_height: 1_000,
                        line_spacing: 1_000,
                        ..Default::default()
                    },
                    LineSeg {
                        vertical_pos: 1_000,
                        line_height: 2_000,
                        text_height: 1_000,
                        line_spacing: 1_000,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            Paragraph {
                line_segs: vec![LineSeg {
                    vertical_pos: 0,
                    line_height: 2_000,
                    text_height: 1_000,
                    line_spacing: 1_000,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ];
        let table = Table {
            row_count: 1,
            col_count: 1,
            page_break: TablePageBreak::RowBreak,
            padding: crate::model::Padding {
                top: 141,
                bottom: 141,
                ..Default::default()
            },
            common: CommonObjAttr {
                width: 41_954,
                height: 2_282,
                treat_as_char: false,
                text_wrap: TextWrap::TopAndBottom,
                vert_rel_to: VertRelTo::Para,
                vert_align: VertAlign::Top,
                horz_rel_to: HorzRelTo::Column,
                horz_align: HorzAlign::Left,
                ..Default::default()
            },
            outer_margin_left: 283,
            outer_margin_right: 283,
            outer_margin_top: 283,
            outer_margin_bottom: 283,
            cells: vec![cell],
            ..Default::default()
        };
        let host = Paragraph {
            controls: vec![Control::Table(Box::new(table.clone()))],
            ..Default::default()
        };
        (host, table)
    }

    #[test]
    fn stored_reset_fragment_geometry_separates_first_paint_height_from_successor_origin() {
        // 저장 상자가 닫히는 추가 경계와 닫히지 않는 반례를 함께 확인한다.
        {
            let table = Table {
                common: CommonObjAttr {
                    height: 50,
                    flow_with_text: true,
                    ..base_common()
                },
                outer_margin_top: 2,
                outer_margin_bottom: 2,
                ..Default::default()
            };
            let previous = Paragraph {
                line_segs: vec![LineSeg {
                    vertical_pos: 100,
                    line_height: 20,
                    line_spacing: 10,
                    ..Default::default()
                }],
                ..Default::default()
            };
            let host = Paragraph {
                text: " ".into(),
                controls: vec![Control::Table(Box::new(table.clone()))],
                line_segs: vec![LineSeg {
                    vertical_pos: 184,
                    line_height: 15,
                    line_spacing: -7,
                    ..Default::default()
                }],
                ..Default::default()
            };
            let mut next = Paragraph {
                line_segs: vec![LineSeg {
                    vertical_pos: 195,
                    line_height: 10,
                    ..Default::default()
                }],
                ..Default::default()
            };
            let frame = stored_float_before_whitespace_line_frame(
                &previous, &host, &next, &table, 50.0, 3.0, 7200.0,
            )
            .expect("저장 상자와 후속 줄의 간격이 닫힌다");
            assert_eq!(frame.table_top, 132.0);
            assert_eq!(frame.stored_successor_line_origin, Some(195.0));
            next.line_segs[0].vertical_pos += 1;
            assert!(stored_float_before_whitespace_line_frame(
                &previous, &host, &next, &table, 50.0, 3.0, 7200.0,
            )
            .is_none());
        }
        let (host, table) = stored_reset_fragment_candidate();

        assert_eq!(
            native_hwp5_stored_reset_fragment_paint_geometry(true, &host, &table, false, &[], &[2],),
            Some(NativeStoredResetFragmentPaintGeometry {
                outer_top_hu: 283,
                first_fragment_height_hu: Some(2_282),
            })
        );
        assert_eq!(
            native_hwp5_stored_reset_fragment_paint_geometry(true, &host, &table, true, &[2], &[],),
            Some(NativeStoredResetFragmentPaintGeometry {
                outer_top_hu: 283,
                first_fragment_height_hu: None,
            })
        );

        // A neighboring cut is not the stored reset boundary.
        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            true,
            &host,
            &table,
            false,
            &[],
            &[1],
        )
        .is_none());
    }

    #[test]
    fn stored_reset_fragment_geometry_rejects_unproven_neighboring_shapes() {
        let (host, table) = stored_reset_fragment_candidate();

        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            false,
            &host,
            &table,
            false,
            &[],
            &[2],
        )
        .is_none());

        let mut visible_host = host.clone();
        visible_host.text = "표 제목".to_string();
        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            true,
            &visible_host,
            &table,
            false,
            &[],
            &[2],
        )
        .is_none());

        let mut wrong_declared_height = table.clone();
        wrong_declared_height.common.height += 1_000;
        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            true,
            &host,
            &wrong_declared_height,
            false,
            &[],
            &[2],
        )
        .is_none());

        let mut asymmetric_margin = table.clone();
        asymmetric_margin.outer_margin_right += 1;
        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            true,
            &host,
            &asymmetric_margin,
            false,
            &[],
            &[2],
        )
        .is_none());

        let mut same_paragraph_rewind = table.clone();
        let reset = same_paragraph_rewind.cells[0].paragraphs.remove(1);
        same_paragraph_rewind.cells[0].paragraphs[0]
            .line_segs
            .extend(reset.line_segs);
        assert!(native_hwp5_stored_reset_fragment_paint_geometry(
            true,
            &host,
            &same_paragraph_rewind,
            false,
            &[],
            &[2],
        )
        .is_none());
    }

    fn physical_outer_box_candidate() -> (Paragraph, Table, Paragraph) {
        let table = Table {
            row_count: 6,
            col_count: 1,
            page_break: TablePageBreak::RowBreak,
            common: CommonObjAttr {
                width: 41_954,
                height: 23_790,
                treat_as_char: false,
                text_wrap: TextWrap::TopAndBottom,
                vert_rel_to: VertRelTo::Para,
                vert_align: VertAlign::Top,
                horz_rel_to: HorzRelTo::Column,
                horz_align: HorzAlign::Left,
                ..Default::default()
            },
            outer_margin_left: 283,
            outer_margin_right: 283,
            outer_margin_top: 283,
            outer_margin_bottom: 283,
            cells: (0..6)
                .map(|row| Cell::new_empty(0, row, 41_954, 3_965, 1))
                .collect(),
            ..Default::default()
        };
        let host = Paragraph {
            line_segs: vec![LineSeg {
                vertical_pos: 0,
                line_height: 1,
                ..Default::default()
            }],
            controls: vec![Control::Table(Box::new(table.clone()))],
            ..Default::default()
        };
        let next = Paragraph {
            line_segs: vec![LineSeg {
                vertical_pos: 24_356,
                line_height: 1_000,
                ..Default::default()
            }],
            ..Default::default()
        };
        (host, table, next)
    }

    #[test]
    fn physical_outer_box_paint_inset_requires_exact_native_stored_ladder() {
        let (host, table, next) = physical_outer_box_candidate();
        assert!(native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&next),
        ));
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            false,
            &host,
            &table,
            Some(&next),
        ));

        let mut short = next.clone();
        short.line_segs[0].vertical_pos = 23_790;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&short),
        ));

        let mut mismatched = next.clone();
        mismatched.line_segs[0].vertical_pos += 2;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&mismatched),
        ));

        let mut synthetic_host = host.clone();
        synthetic_host.line_segs[0].tag = LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &synthetic_host,
            &table,
            Some(&next),
        ));

        let mut synthetic_next = next.clone();
        synthetic_next.line_segs[0].tag = LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&synthetic_next),
        ));
    }

    #[test]
    fn physical_outer_box_paint_inset_rejects_neighboring_float_contracts() {
        let (host, table, next) = physical_outer_box_candidate();

        let mut positive_offset = table.clone();
        positive_offset.common.vertical_offset = 350;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &positive_offset,
            Some(&next),
        ));

        let mut horizontal_offset = table.clone();
        horizontal_offset.common.horizontal_offset = 350;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &horizontal_offset,
            Some(&next),
        ));

        let mut visible_host = host.clone();
        visible_host.text = "표 제목".to_string();
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &visible_host,
            &table,
            Some(&next),
        ));

        let mut two_tables = host.clone();
        two_tables
            .controls
            .push(Control::Table(Box::new(table.clone())));
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &two_tables,
            &table,
            Some(&next),
        ));

        let mut next_object_host = next.clone();
        next_object_host
            .controls
            .push(Control::Table(Box::new(table.clone())));
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&next_object_host),
        ));

        let mut next_visible = next.clone();
        next_visible.text = "다음 본문".to_string();
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &table,
            Some(&next_visible),
        ));

        let mut tac = table.clone();
        tac.common.treat_as_char = true;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &tac,
            Some(&next),
        ));

        let mut square = table.clone();
        square.common.text_wrap = TextWrap::Square;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &square,
            Some(&next),
        ));

        let mut page_relative = table.clone();
        page_relative.common.vert_rel_to = VertRelTo::Page;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &page_relative,
            Some(&next),
        ));

        let mut right_aligned = table.clone();
        right_aligned.common.horz_align = HorzAlign::Right;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &right_aligned,
            Some(&next),
        ));

        let mut missing_margin = table.clone();
        missing_margin.outer_margin_left = 0;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &missing_margin,
            Some(&next),
        ));

        let mut asymmetric_margin = table.clone();
        asymmetric_margin.outer_margin_right += 1;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &asymmetric_margin,
            Some(&next),
        ));

        let mut one_by_one = table.clone();
        one_by_one.row_count = 1;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &one_by_one,
            Some(&next),
        ));

        let mut two_columns = table.clone();
        two_columns.col_count = 2;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &two_columns,
            Some(&next),
        ));

        let mut missing_cells = table.clone();
        missing_cells.cells.clear();
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &missing_cells,
            Some(&next),
        ));

        let mut duplicate_row = table.clone();
        duplicate_row.cells[1].row = 0;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &duplicate_row,
            Some(&next),
        ));

        let mut spanning_row = table.clone();
        spanning_row.cells[0].row_span = 2;
        assert!(!native_empty_host_physical_outer_box_paint_inset(
            true,
            &host,
            &spanning_row,
            Some(&next),
        ));
    }
}
