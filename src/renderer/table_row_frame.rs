//! 원본 행 선언을 이미 충족한 표의 본체와 닫힌 후속 줄 프레임.
//! 측정이 보존한 행 본체를 format·paint와 후속 줄 원점이 함께 소비한다.

use crate::model::{
    control::Control,
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    shape::{SizeCriterion, TextWrap, VertAlign, VertRelTo},
    table::Table,
};
use crate::renderer::float_placement::ParagraphFloatPlacement;
use crate::renderer::hwpunit_to_px;

/// 엇갈려 병합된 셀이 위·아래 경계를 정한 행의 물리 높이를 닫는다.
///
/// 셀 간격이 없는 비인라인 표에서는 한 행으로 닫힌 셀의 높이와 표 전체의 절대 높이를
/// 함께 보존한다. 병합 셀만 지나는 행 하나의 높이가 정해지지 않았고 그 행의 위와 아래에
/// 각각 독립된 칸 경계가 있으면, 표의 나머지 높이가 두 경계 사이의 공간이다.
/// 행 높이 하한을 모두 적용한 전체 표만 받는다. 일반 행 확대와 여러 미결정 행의 배분은
/// 호출자의 높이 맞춤 경로가 처리한다.
pub(crate) fn fit_staggered_rowspan_height(
    table: &Table,
    row_heights: &mut [f64],
    residual: f64,
) -> bool {
    if table.common.treat_as_char
        || table.common.height_criterion != SizeCriterion::Absolute
        || table.cell_spacing != 0
        || row_heights.len() != usize::from(table.row_count)
    {
        return false;
    }
    let Some(row) = row_heights.iter().position(|&height| height == 0.0) else {
        return false;
    };
    if row == 0 || row + 1 == row_heights.len() || row_heights[row + 1..].contains(&0.0) {
        return false;
    }

    let starts_at_top = table
        .cells
        .iter()
        .any(|cell| usize::from(cell.row) == row && cell.row_span > 1);
    let ends_at_bottom = table.cells.iter().any(|cell| {
        cell.row_span > 1 && usize::from(cell.row) + usize::from(cell.row_span) == row + 1
    });
    if !starts_at_top || !ends_at_bottom {
        return false;
    }
    row_heights[row] = residual;
    true
}

/// 첫 조각과 종료 쪽의 저장 원점이 전체 원본 행 본체를 정확히 나눈다.
/// 다음 원점에 남은 본체를 독립 빈 간격으로 다시 더하지 않기 위한 정수 단위 근거다.
/// 문단 지역 원점·편집 여부와 실제 조각 종료 여부는 각 호출자가 확인한다.
pub(crate) fn stored_rows_close_at_successor(
    rows: &[crate::model::HwpUnit],
    cell_spacing: i16,
    first_fragment: u32,
    successor_top: i32,
) -> bool {
    rows.len() >= 2
        && first_fragment > 0
        && first_fragment <= i32::MAX as u32
        && successor_top > 0
        && rows
            .iter()
            .all(|&height| height > 0 && height <= i32::MAX as u32)
        && rows.iter().map(|&height| i64::from(height)).sum::<i64>()
            + i64::from(cell_spacing) * (rows.len() - 1) as i64
            == i64::from(first_fragment) + i64::from(successor_top)
}

/// 저장 rowspan의 쪽 되감김으로 입증한 첫 물리 프레임을 행 원장에 투영한다.
///
/// 표의 선언 높이는 이 경우 전체 행 합이 아니라 첫 조각의 끝이다. 끝 행의
/// 저장 여유만 첫 프레임에 맞추고, 걸침 셀의 남은 높이는 실제 종료 행에서
/// 이어받는다. 내용 하한과 전체 걸침 높이는 줄이지 않는다.
/// HWPX 문단 지역 vpos를 쪽 되감김으로 읽지 않도록 호출자가 HWP5 출처를 확인한다.
pub(crate) fn project_first_rowspan_frame(
    table: &Table,
    rows: &mut [f64],
    content_floors: &[f64],
    span_content_floors: &[(usize, f64)],
    dpi: f64,
) -> bool {
    if table.common.treat_as_char
        || table.page_break != crate::model::table::TablePageBreak::RowBreak
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || rows.len() < 2
        || rows.len() != usize::from(table.row_count)
        || rows.len() != content_floors.len()
        || !dpi.is_finite()
        || dpi <= 0.0
        || !table.cells.iter().any(|cell| cell.row_span > 1)
    {
        return false;
    }
    let declared = hwpunit_to_px(table.common.height as i32, dpi);
    let spacing = hwpunit_to_px(i32::from(table.cell_spacing), dpi);
    let mut origin = spacing;
    let Some((closing_row, remaining)) = rows.iter().enumerate().find_map(|(row, &height)| {
        let end = origin + height + spacing;
        let result =
            (origin < declared && declared < end).then_some((row, declared - origin - spacing));
        origin = end;
        result
    }) else {
        return false;
    };
    if remaining <= 0.0 || remaining >= rows[closing_row] {
        return false;
    }
    if remaining < content_floors[closing_row] {
        // 남은 띠에 다음 행의 내용이 들어가지 않으면 그 띠는 앞 행이 갖는다.
        return closing_row > 0
            && extend_first_rowspan_frame(
                table,
                rows,
                content_floors,
                span_content_floors,
                (closing_row - 1, remaining),
                dpi,
            );
    }
    // 같은 물리 행이 여러 rowspan을 지지해도 높이는 한 번만 예약한다.
    let Some(&carry_row) = rewound_span_end_rows(table, closing_row, rows.len()).first() else {
        return false;
    };
    let carried = rows[closing_row] - remaining;
    // 이 경계에서 끝나는 다른 병합 셀의 실제 내용도 같은 높이 제약이다.
    // 이어받지 않는 셀은 뒤 행의 보충 높이를 사용할 수 없다.
    if span_content_floors.iter().any(|&(index, floor)| {
        let Some(cell) = table.cells.get(index) else {
            return true;
        };
        let start = usize::from(cell.row);
        let end = start + usize::from(cell.row_span);
        start <= closing_row
            && end == closing_row + 1
            && rows[start..end].iter().sum::<f64>() - carried < floor
    }) || rowspan_frame_is_edited(table)
    {
        return false;
    }
    rows[closing_row] = remaining;
    rows[carry_row] += carried;
    true
}

fn rowspan_frame_is_edited(table: &Table) -> bool {
    table.cells.iter().any(|cell| {
        cell.dirty_flag
            || cell.paragraphs.iter().any(|paragraph| {
                paragraph.stored_text_partition_is_dirty() || paragraph.cell_format_vpos_dirty
            })
    })
}

/// 첫 조각의 끝이 `row` 의 아래끝을 지나지만 다음 행은 그 띠에서 시작하지 않는 경우다.
///
/// 한/글은 첫 조각을 표의 선언 높이에서 닫으므로 `row` 의 상자가 `band` 만큼 더 커진다. 걸침
/// 칸의 선언 높이가 모자라 종료 행에 더해 둔 몫이 있으면 `row` 가 먼저 쓴 만큼 뺀다. 종료 행의
/// 내용·선언 높이와 그 행에서 끝나는 다른 걸침 칸의 높이는 줄이지 않는다.
fn extend_first_rowspan_frame(
    table: &Table,
    rows: &mut [f64],
    content_floors: &[f64],
    span_content_floors: &[(usize, f64)],
    (row, band): (usize, f64),
    dpi: f64,
) -> bool {
    // 네 행 이상이 이어진 병합 묶음은 행 단위로 나뉘고, 앞 조각의 남은 띠는 쪽 나눔이 걸침
    // 칸별로 따로 이월한다(`StraddleCellCarry`). 행 높이에 다시 넣으면 두 번 계상한다.
    let (first, end) = crate::renderer::layout::rowspan_block_range(table, row);
    if end - first > crate::renderer::height_measurer::BLOCK_UNIT_MAX_ROWS {
        return false;
    }
    // 다음 행이 스스로 저장 쪽 경계에서 나뉘면 그 띠는 다음 행의 첫 조각이다. 첫 줄 하나만
    // 앞 쪽에 남은 칸은 새 쪽의 첫 줄도 같은 위치(0)라서 같은 위치까지 경계로 본다.
    if table.cells.iter().any(|cell| {
        usize::from(cell.row) == row + 1
            && stored_lines_restart(cell, |previous, next| next <= previous) != Some(false)
    }) {
        return false;
    }
    let ends = rewound_span_end_rows(table, row, rows.len());
    if ends.is_empty() || rowspan_frame_is_edited(table) {
        return false;
    }
    rows[row] += band;
    let mut owed = band;
    for end_row in ends {
        let mut spare = rows[end_row] - content_floors[end_row];
        for (index, cell) in table.cells.iter().enumerate() {
            let start = usize::from(cell.row);
            let end = start + usize::from(cell.row_span);
            if end != end_row + 1 || start <= row || cell.height > i32::MAX as u32 {
                continue;
            }
            let floor = span_content_floors
                .iter()
                .filter(|&&(owner, _)| owner == index)
                .map(|&(_, floor)| floor)
                .fold(hwpunit_to_px(cell.height as i32, dpi), f64::max);
            spare = spare.min(rows[start..end].iter().sum::<f64>() - floor);
        }
        let paid = spare.clamp(0.0, owed);
        rows[end_row] -= paid;
        owed -= paid;
    }
    true
}

/// 칸의 저장 줄 가운데 앞 줄과 `restarts` 관계인 줄이 있는지 본다. 합성한 줄이나 음수 위치가 있으면 알 수 없다.
fn stored_lines_restart(
    cell: &crate::model::table::Cell,
    restarts: impl Fn(i32, i32) -> bool,
) -> Option<bool> {
    let mut restarted = false;
    let mut previous = None;
    for segment in cell
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.line_segs)
    {
        if segment.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || segment.vertical_pos < 0
            || segment.line_height <= 0
        {
            return None;
        }
        restarted |= previous.is_some_and(|position| restarts(position, segment.vertical_pos));
        previous = Some(segment.vertical_pos);
    }
    Some(restarted)
}

/// `row` 와 다음 행의 경계를 가로지르는 걸침 칸의 저장 줄이 새 쪽에서 되감기면, 그 칸들이
/// 끝나는 행을 위에서부터 돌려준다. 되감김이 없거나 저장 줄을 믿을 수 없으면 비어 있다.
fn rewound_span_end_rows(table: &Table, row: usize, row_count: usize) -> Vec<usize> {
    let mut witnessed_rewind = false;
    let mut ends = Vec::new();
    for cell in &table.cells {
        let start = usize::from(cell.row);
        let end = start + usize::from(cell.row_span);
        if start > row || end <= row + 1 || end > row_count {
            continue;
        }
        let Some(rewound) = stored_lines_restart(cell, |previous, next| next < previous) else {
            return Vec::new();
        };
        witnessed_rewind |= rewound;
        ends.push(end - 1);
    }
    if !witnessed_rewind {
        return Vec::new();
    }
    ends.sort_unstable();
    ends.dedup();
    ends
}

/// 모든 저장 행이 실제 측정 결과와 같으면 더 큰 개체 캐시로 다시 늘리지 않는다.
/// 보호 크기, 병합 행, 실제 행 성장과 편집으로 무효가 된 칸은 기존 계약을 유지한다.
///
/// 칸 문단에 저장 줄이 없어(HWPX `linesegarray` 생략) rhwp 가 줄을 계산했더라도, 판정의
/// 근거는 측정 행과 칸 선언의 일치다([#8968]). 계산한 줄이 칸 선언을 넘으면 행이 자라
/// 아래 비교에서 빠지고, 선언 안에 들면 행은 선언 높이 그대로다.
pub(crate) fn stored_rows_own_body(table: &Table, rows: &[f64], dpi: f64) -> bool {
    if !dpi.is_finite()
        || dpi <= 0.0
        || table.common.treat_as_char
        || table.common.size_protect
        || rows.len() < 2
        || rows.len() != usize::from(table.row_count)
        || table.cells.is_empty()
        || table.cells.iter().any(|cell| {
            cell.row_span != 1
                || cell.height == 0
                || cell.height > i32::MAX as u32
                || cell.dirty_flag
                || cell.paragraphs.is_empty()
                || cell.paragraphs.iter().any(|para| {
                    para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty
                })
        })
    {
        return false;
    }
    let unit = dpi / 7200.0;
    // 행마다 표 전체를 훑지 않고 행별 선언 높이 최댓값을 한 번에 모은다.
    let mut declared_rows: Vec<Option<u32>> = vec![None; rows.len()];
    for cell in &table.cells {
        if let Some(declared) = declared_rows.get_mut(usize::from(cell.row)) {
            *declared = Some(declared.map_or(cell.height, |height| height.max(cell.height)));
        }
    }
    rows.iter().zip(&declared_rows).all(|(measured, declared)| {
        let declared = declared.map(|height| hwpunit_to_px(height as i32, dpi));
        declared.is_some_and(|height| {
            measured.is_finite()
                && (measured - height).abs()
                    <= unit * 0.5 + (measured.abs() + height.abs()) * f64::EPSILON
        })
    })
}

/// 한컴 저장 상자가 후속 줄에서 정확히 닫히면 정규화된 본체 차이만 투영한다.
/// 원점은 현재 단의 실제 흐름이며 앞 단이나 문서 전체의 저장 원점을 이식하지 않는다.
pub(crate) fn normalized_empty_control_frame(
    host: &Paragraph,
    successor: &Paragraph,
    table: &Table,
    rows: &[f64],
    flow_origin: f64,
    dpi: f64,
    hwpx_object_frame: bool,
) -> Option<ParagraphFloatPlacement> {
    if !stored_rows_own_body(table, rows, dpi)
        || table.caption.is_some()
        || !flow_origin.is_finite()
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
    {
        return None;
    }
    let anchor = host.line_segs.first()?;
    let source_origin = host
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|positions| positions.first().copied())
        .unwrap_or(anchor.vertical_pos);
    let declared = hwpunit_to_px(table.common.height as i32, dpi);
    let body = rows.iter().sum::<f64>()
        + hwpunit_to_px(i32::from(table.cell_spacing), dpi) * rows.len().saturating_sub(1) as f64;
    if body >= declared {
        return None;
    }
    let mut frame = crate::renderer::float_placement::stored_empty_control_table_frame(
        host,
        successor,
        table,
        declared,
        0.0,
        source_origin,
        dpi,
    )?;
    let change = body - declared;
    frame.anchor_y += flow_origin;
    frame.table_top += flow_origin;
    frame.occupied_bottom += flow_origin + change;
    frame.stored_host_origin = frame.stored_host_origin.map(|origin| origin + flow_origin);
    frame.stored_successor_line_origin = frame
        .stored_successor_line_origin
        .map(|origin| origin + flow_origin + change);
    Some(frame)
}

pub(crate) fn clean_single_saved_line(para: &Paragraph) -> Option<&LineSeg> {
    clean_saved_line_in_column(para, ColumnBreakType::None)
}

fn clean_saved_line_in_column(para: &Paragraph, column: ColumnBreakType) -> Option<&LineSeg> {
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    (!para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && para.column_type == column
        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && line.text_start == 0
        && line.vertical_pos >= 0
        && line.text_height > 0
        && line.text_height <= line.line_height
        && line.segment_width > 0
        && para
            .source_line_seg_vertical_pos
            .as_ref()
            .is_none_or(|source| source.as_slice() == [line.vertical_pos]))
    .then_some(line)
}

/// 서로 다른 문단의 지역 원점을 한 셀의 누적 끝점으로 오인하지 않는다.
/// 닫힌 저장 줄 사다리만 내용 하한의 근거로 사용한다.
fn saved_single_line_ladder_end(
    paragraphs: &[Paragraph],
    inline_tables_validated: bool,
) -> Option<i64> {
    let mut content_end = None;
    let mut next_top = 0;
    for paragraph in paragraphs {
        let line = clean_single_saved_line(paragraph)?;
        let top = i64::from(line.vertical_pos);
        if top < next_top {
            return None;
        }
        let bottom = top + i64::from(line.line_height);
        content_end = Some(content_end.map_or(bottom, |end: i64| end.max(bottom)));
        let min_spacing = match paragraph.controls.as_slice() {
            [Control::Table(table)] if inline_tables_validated => {
                -i32::from(table.outer_margin_bottom)
            }
            _ => 0,
        };
        next_top = bottom + i64::from(line.line_spacing.min(0).max(min_spacing));
    }
    content_end
}

/// The host line owns the child's complete painted box, including outside margins.
pub(crate) fn stored_inline_tail_table_fits_line(para: &Paragraph) -> bool {
    stored_inline_table_fits_line(para, false)
}

fn stored_inline_table_fits_line(para: &Paragraph, multirow: bool) -> bool {
    let [Control::Table(child)] = para.controls.as_slice() else {
        return false;
    };
    let Some(line) = clean_single_saved_line(para) else {
        return false;
    };
    let height = i64::from(child.common.height);
    if !para.text.is_empty()
        || !child.common.treat_as_char
        || !child.common.flow_with_text
        || child.caption.is_some()
        || child.row_count == 0
        || (child.row_count > 1) != multirow
        || child.cells.is_empty()
        || (!multirow && child.cells.len() != usize::from(child.col_count))
        || (multirow && child.cell_spacing != 0)
        || child.cell_spacing < 0
        || child.common.width > i32::MAX as u32
        || height == 0
        || [
            child.outer_margin_left,
            child.outer_margin_right,
            child.outer_margin_top,
            child.outer_margin_bottom,
        ]
        .iter()
        .any(|&margin| margin < 0)
        || i64::from(child.common.width)
            + i64::from(child.outer_margin_left)
            + i64::from(child.outer_margin_right)
            > i64::from(line.segment_width)
        || height + i64::from(child.outer_margin_top) + i64::from(child.outer_margin_bottom)
            != i64::from(line.line_height)
    {
        return false;
    }

    // 여러 행은 행마다 열 주소와 칸 너비가 닫히고, 각 행의 선언 및 실제 글줄 하한을
    // 합친 높이가 안쪽 표 상자와 정확히 같아야 한다. 행을 가로지르는 병합은 제외한다.
    let mut width = u64::from(child.cell_spacing as u16) * (child.cells.len() - 1) as u64;
    let (mut row, mut col) = (0u16, 0u16);
    let (mut row_height, mut total) = (0i64, 0i64);
    for cell in &child.cells {
        // 여러 행의 자식 표 안에서 유일한 문단이 한 단을 선언하면 파서는
        // MultiColumn을 기록한다. 실제로 나뉠 단도, 앞서 이어진 문단도 없다.
        // 다른 쪽·구역·단 나누기는 종전대로 저장 높이의 근거에서 제외한다.
        let end = match cell.paragraphs.as_slice() {
            [p] if multirow
                && p.column_type == ColumnBreakType::MultiColumn
                && matches!(p.controls.as_slice(), [Control::ColumnDef(def)] if def.column_count == 1) =>
            {
                clean_saved_line_in_column(p, ColumnBreakType::MultiColumn)
                    .map(|line| i64::from(line.vertical_pos) + i64::from(line.line_height))
            }
            paragraphs => saved_single_line_ladder_end(paragraphs, false),
        };
        let Some(content_end) = end else {
            return false;
        };
        let padding = cell.effective_padding(&child.padding);
        let inside_width =
            i64::from(cell.width) - i64::from(padding.left) - i64::from(padding.right);
        if cell.dirty_flag
            || cell.row != row
            || cell.col != col
            || cell.row_span != 1
            || cell.col_span == 0
            || cell.col_span > child.col_count - col
            || (!multirow && cell.col_span != 1)
            || (multirow && (cell.text_direction != 0 || cell.line_wrap != 0 || child.physical_cell_width_hu(cell) != cell.width))
            || cell.width == 0
            || cell.height > child.common.height
            || [padding.left, padding.right, padding.top, padding.bottom]
                .iter()
                .any(|&value| value < 0)
            || cell.paragraphs.iter().any(|paragraph| {
                let line = &paragraph.line_segs[0];
                paragraph.controls.iter().any(|ctrl| {
                    !(multirow && matches!(ctrl, Control::ColumnDef(def) if def.column_count == 1))
                })
                    // 음수 문단 여백으로 왼쪽에 나간 줄도 칸 안 여백을 벗어나지 않으면 칸 안이다.
                    || i64::from(line.column_start) + i64::from(padding.left) < 0
                    || i64::from(line.column_start) + i64::from(line.segment_width) > inside_width
            })
            // 빈 공간도 자식의 선언 상자가 소유한다. 내용이 상자를 채울 필요는 없다.
            || content_end + i64::from(padding.top) + i64::from(padding.bottom) > height
        {
            return false;
        }
        width += u64::from(cell.width);
        col += cell.col_span;
        row_height = row_height
            .max(i64::from(cell.height))
            .max(content_end + i64::from(padding.top) + i64::from(padding.bottom));
        if col == child.col_count {
            if width != u64::from(child.common.width) || row >= child.row_count {
                return false;
            }
            total += row_height;
            row += 1;
            col = 0;
            width = 0;
            row_height = 0;
        }
    }
    col == 0 && row == child.row_count && (!multirow || total == height)
}

/// 여러 행의 인라인 표를 담은 칸은 표 앞뒤와 문단 안의 모든 저장 줄이 같은
/// 세로 좌표에서 이어져야 한다. 음수 간격은 잉크가 없는 공백 줄만 허용한다.
/// 공백 줄도 자체 상자 끝까지 포함하고, 뒤 글줄의 저장 시작을 따로 확인한다.
fn closed_multirow_tail_end(paragraphs: &[Paragraph]) -> Option<i64> {
    let (mut next, mut end) = (None, 0i64);
    for para in paragraphs {
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.column_type != ColumnBreakType::None
            || para.line_segs.first()?.text_start != 0
            || para
                .source_line_seg_vertical_pos
                .as_ref()
                .is_some_and(|source| {
                    !source
                        .iter()
                        .copied()
                        .eq(para.line_segs.iter().map(|s| s.vertical_pos))
                })
            || !matches!(
                para.controls.as_slice(),
                [] | [Control::PageHide(_)] | [Control::Table(_)]
            )
        {
            return None;
        }
        let mut previous = None;
        for line in &para.line_segs {
            let top = i64::from(line.vertical_pos);
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.text_height <= 0
                || line.text_height > line.line_height
                || line.segment_width <= 0
                || top < 0
                || next.is_some_and(|expected| expected != top)
                || previous.is_some_and(|start| start >= line.text_start)
                || (line.line_spacing < 0
                    && (!crate::renderer::is_single_blank_line_text(&para.text)
                        || !para.controls.is_empty()))
            {
                return None;
            }
            let bottom = top + i64::from(line.line_height);
            let advance = bottom + i64::from(line.line_spacing);
            if advance <= top {
                return None;
            }
            end = end.max(bottom);
            next = Some(advance);
            previous = Some(line.text_start);
        }
    }
    Some(end)
}

/// 칸 문단에 앵커된 자리차지(TopAndBottom) 개체의 저장 아래끝(HU) 최댓값.
///
/// 글자처럼 취급하지 않는 문단 기준 자리차지 개체는 host 문단의 저장 줄 높이에
/// 들어 있지 않지만 칸 내용이다. 저장 줄만으로 잰 내용 하한은 이 개체를 빠뜨려
/// 행을 개체보다 작게 줄인다(HACCP 연구보고서 pi=633 2×1: 범례 칸 선언 17130HU,
/// 저장 줄 1000HU, 그림 아래끝 234 + 9476HU — 한컴 2020 은 39·40쪽에 66 + 162px 로
/// 칸 선언 228px 을 그대로 그린다).
fn paragraph_anchored_block_end_hu(paragraphs: &[Paragraph]) -> i64 {
    paragraphs
        .iter()
        .flat_map(|paragraph| {
            let origin = paragraph
                .line_segs
                .first()
                .map_or(0, |seg| i64::from(seg.vertical_pos));
            paragraph.controls.iter().filter_map(move |control| {
                let common = match control {
                    Control::Picture(picture) => &picture.common,
                    Control::Shape(shape) => shape.common(),
                    _ => return None,
                };
                (!common.treat_as_char
                    && common.text_wrap == TextWrap::TopAndBottom
                    && common.vert_rel_to == VertRelTo::Para)
                    .then(|| {
                        origin + i64::from(common.vertical_offset as i32) + i64::from(common.height)
                    })
            })
        })
        .max()
        .unwrap_or(0)
}

/// 그림·도형만 품은 저장 칸의 내용(글줄 사다리와 문단 기준 자리차지 개체)이 안 여백을
/// 더해 `frame`(HU) 안에서 끝나는가. 중첩 표·세로 병합·편집된 칸은 판정하지 않는다.
pub(crate) fn stored_object_cell_closes_within(
    table: &Table,
    cell: &crate::model::table::Cell,
    frame: i64,
) -> bool {
    if cell.row_span != 1 || cell.dirty_flag || frame <= 0 {
        return false;
    }
    let mut line_end = 0i64;
    for paragraph in &cell.paragraphs {
        if paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || paragraph.line_segs.is_empty()
            || paragraph
                .controls
                .iter()
                .any(|control| !matches!(control, Control::Picture(_) | Control::Shape(_)))
        {
            return false;
        }
        for seg in &paragraph.line_segs {
            if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || seg.vertical_pos < 0 {
                return false;
            }
            line_end = line_end.max(i64::from(seg.vertical_pos) + i64::from(seg.line_height));
        }
    }
    let content = line_end.max(paragraph_anchored_block_end_hu(&cell.paragraphs));
    content + i64::from(cell.effective_vertical_padding_hu(&table.padding)) <= frame
}

/// 저장 칸에 문단 기준으로 놓인 어울림 안쪽 표의 끝이 표 선언 높이를 닫는 행을 찾아 키운다.
///
/// 어울림 개체는 글줄을 밀지 않으므로 줄 사다리만 잰 행 높이에는 그 끝이 들지 않는다.
/// 줄·안쪽 표·안 여백으로 계산한 행 높이의 합이 표 선언과 원본 단위로 같을 때에만 그 행이
/// 모자란 높이를 갖는다. 같지 않으면 호출자가 종전처럼 배분한다.
pub(crate) fn fit_square_child_rows_to_declared_height(
    table: &Table,
    row_heights: &mut [f64],
    dpi: f64,
) -> bool {
    if table.common.treat_as_char
        || table.common.height_criterion != SizeCriterion::Absolute
        || table.cell_spacing != 0
        || row_heights.len() != usize::from(table.row_count)
    {
        return false;
    }
    let row_with_child = |row: usize| {
        table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1 && !cell.dirty_flag)
            .filter_map(|cell| {
                let end = square_child_table_end_hu(&cell.paragraphs)?;
                Some(end + i64::from(cell.effective_vertical_padding_hu(&table.padding)))
            })
            .max()
            .map(|height| hwpunit_to_px(i32::try_from(height).unwrap_or(i32::MAX), dpi))
    };
    let total: f64 = (0..row_heights.len())
        .map(|row| row_with_child(row).unwrap_or(0.0).max(row_heights[row]))
        .sum();
    let declared = hwpunit_to_px(table.common.height as i32, dpi);
    if (total - declared).abs() >= dpi / 7200.0 {
        return false;
    }
    for (row, height) in row_heights.iter_mut().enumerate() {
        *height = row_with_child(row).unwrap_or(0.0).max(*height);
    }
    true
}

/// 저장 줄을 가진 칸 문단에 문단 위 기준으로 놓인 어울림 안쪽 표들의 가장 아래 끝(HU).
pub(crate) fn square_child_table_end_hu(paragraphs: &[Paragraph]) -> Option<i64> {
    paragraphs
        .iter()
        .filter(|paragraph| {
            !paragraph.cell_format_vpos_dirty && !paragraph.stored_text_partition_is_dirty()
        })
        .filter_map(|paragraph| {
            let origin = i64::from(paragraph.line_segs.first()?.vertical_pos);
            paragraph
                .controls
                .iter()
                .filter_map(|control| match control {
                    Control::Table(child)
                        if !child.common.treat_as_char
                            && child.common.text_wrap == TextWrap::Square
                            && child.common.vert_rel_to == VertRelTo::Para
                            && child.common.vert_align == VertAlign::Top =>
                    {
                        Some(
                            origin
                                + i64::from(child.common.vertical_offset as i32)
                                + i64::from(child.common.height)
                                + i64::from(child.outer_margin_bottom),
                        )
                    }
                    _ => None,
                })
                .max()
        })
        .max()
}

/// 원본 저장 줄과 선언 상자로 입증한 마지막 행의 빈 띠만 회수한다.
/// 측정 유무와 무관하게 같은 행 벡터를 소비하며, 쪽을 가른 행에는 호출하지 않는다.
pub(crate) fn declared_tail_row_height(
    table: &Table,
    row_heights: &[f64],
    cell_spacing: f64,
    dpi: f64,
) -> Option<f64> {
    let row_count = row_heights.len();
    if row_count < 2 || table.row_count as usize != row_count || table.common.height == 0 {
        return None;
    }
    let last_row = row_count - 1;

    // A verified side-by-side picture band can grow an earlier row beyond
    // its declared minimum. That physical growth belongs to the table, not
    // to a reduction of the unrelated final row's blank space.
    if table.cells.iter().any(|cell| {
        let row = usize::from(cell.row);
        row < last_row
            && cell.row_span == 1
            && cell.height > 0
            && cell.height <= i32::MAX as u32
            && row_heights[row] > hwpunit_to_px(cell.height as i32, dpi) + 0.5
            && cell.paragraphs.iter().any(|paragraph| {
                !paragraph.text.trim().is_empty()
                    && !paragraph.text.contains(['\r', '\n'])
                    && paragraph.line_segs.len() <= 1
                    && crate::renderer::float_placement::parallel_text_cell_float_band_height(
                        &paragraph.controls,
                        dpi,
                    )
                    .is_some_and(|band| {
                        band + hwpunit_to_px(
                            cell.effective_vertical_padding_hu(&table.padding),
                            dpi,
                        ) > hwpunit_to_px(cell.height as i32, dpi) + 0.5
                    })
            })
    }) {
        return None;
    }

    // 셀 저장 줄 사다리가 되감기면(다음 줄 vpos 가 앞 줄보다 작다) 한/글이 그 표를 쪽에서
    // 갈랐다는 저장 사실이다. 그 표의 선언 높이는 첫 조각 프레임일 뿐 표 전체가 아니고,
    // 아래 내용 하한도 되감긴 사다리로는 잴 수 없다(pic-in-head-01 pi=65 3×3: 선언 905.8 =
    // 18쪽 조각, 마지막 행 내용은 19쪽으로 이어진다).
    let has_stored_page_rewind = table.cells.iter().any(|cell| {
        let mut previous: Option<i32> = None;
        cell.paragraphs
            .iter()
            .flat_map(|paragraph| paragraph.line_segs.iter())
            .filter(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            .any(|seg| {
                let rewinds = previous.is_some_and(|vpos| seg.vertical_pos < vpos);
                previous = Some(seg.vertical_pos);
                rewinds
            })
    });
    if has_stored_page_rewind
        // 마지막 행 칸의 다음 문단이 앞 줄과 같은 자리(새 조각 위끝)에서 다시 시작한 것도
        // 같은 저장 사실이다.
        || crate::renderer::stored_float_anchor::stored_last_row_split_inside_cell(table)
    {
        return None;
    }

    // 마지막 행이 저장 선언으로만 잡힌 행인지 — 콘텐츠가 밀어 키운 행이면 여유가 없다.
    let declared_tail = table
        .cells
        .iter()
        .filter(|cell| {
            cell.row as usize == last_row && cell.row_span == 1 && cell.height < 0x8000_0000
        })
        .map(|cell| hwpunit_to_px(cell.height as i32, dpi))
        .fold(0.0f64, f64::max);
    if declared_tail <= 0.0 {
        return None;
    }
    // 마지막 행에서 끝나는 세로 병합 칸의 선언이 걸친 행 선언 합보다 커서 자란 행도 내용이
    // 아니라 선언으로 잡힌 행이다(어린이집 평가인증 보고서 170쪽 11×5: 행 9·10 선언 1475×2,
    // 병합 선언 3418, 표 선언 16071HU. 한/글 2020 정본은 앞 아홉 행 선언을 그대로 두고 두 행을
    // 37.8px 로 닫는다). 이때 축소 하한에는 그 병합 칸의 내용도 넣는다.
    let tail_spans = || {
        table.cells.iter().filter(|cell| {
            cell.row_span > 1
                && cell.height < 0x8000_0000
                && usize::from(cell.row) + usize::from(cell.row_span) == row_count
        })
    };
    let above_tail = |cell: &crate::model::table::Cell| {
        row_heights[usize::from(cell.row)..last_row]
            .iter()
            .sum::<f64>()
            + cell_spacing * (usize::from(cell.row_span) - 1) as f64
    };
    let tail_height = row_heights[last_row];
    let span_grown = (tail_height - declared_tail).abs() > 0.5;
    if span_grown
        && !tail_spans().any(|cell| {
            (hwpunit_to_px(cell.height as i32, dpi) - above_tail(cell) - tail_height).abs() <= 0.5
        })
    {
        return None;
    }

    // 축소 하한 = 마지막 행 셀들의 저장 줄 내용 높이 + 상하 패딩.
    let mut content_floor = 0.0f64;
    let mut has_inline_tail_table = false;
    for cell in &table.cells {
        if cell.row as usize != last_row || cell.row_span != 1 {
            continue;
        }
        if cell
            .paragraphs
            .iter()
            .any(crate::renderer::para_has_no_stored_line_segs)
        {
            return None;
        }
        let mut cell_has_inline_tail_table = false;
        let mut multirow = false;
        for paragraph in &cell.paragraphs {
            if !paragraph
                .controls
                .iter()
                .any(|control| matches!(control, Control::Table(_)))
            {
                continue;
            }
            let multiple =
                matches!(paragraph.controls.as_slice(), [Control::Table(t)] if t.row_count > 1);
            if cell.dirty_flag || !stored_inline_table_fits_line(paragraph, multiple) {
                return None;
            }
            multirow |= multiple;
            has_inline_tail_table = true;
            cell_has_inline_tail_table = true;
        }
        let content_hu = if multirow {
            closed_multirow_tail_end(&cell.paragraphs)?
        } else if cell_has_inline_tail_table {
            saved_single_line_ladder_end(&cell.paragraphs, true)?
        } else {
            cell.paragraphs
                .iter()
                .flat_map(|paragraph| paragraph.line_segs.iter())
                .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
                .max()
                .unwrap_or(0)
                .max(paragraph_anchored_block_end_hu(&cell.paragraphs))
        };
        let pad = hwpunit_to_px(cell.effective_vertical_padding_hu(&table.padding), dpi);
        let floor = hwpunit_to_px(i32::try_from(content_hu).ok()?, dpi) + pad;
        if floor > content_floor {
            content_floor = floor;
        }
    }
    if span_grown {
        for cell in tail_spans() {
            if cell.paragraphs.iter().any(|paragraph| {
                crate::renderer::para_has_no_stored_line_segs(paragraph)
                    || paragraph
                        .controls
                        .iter()
                        .any(|control| matches!(control, Control::Table(_)))
            }) {
                return None;
            }
            let content_hu = cell
                .paragraphs
                .iter()
                .flat_map(|paragraph| paragraph.line_segs.iter())
                .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
                .max()
                .unwrap_or(0)
                .max(paragraph_anchored_block_end_hu(&cell.paragraphs));
            let floor = hwpunit_to_px(i32::try_from(content_hu).ok()?, dpi)
                + hwpunit_to_px(cell.effective_vertical_padding_hu(&table.padding), dpi)
                - above_tail(cell);
            content_floor = content_floor.max(floor);
        }
    }
    if content_floor <= 0.0
        || (has_inline_tail_table
            && table.cells.iter().any(|cell| {
                cell.row_span > 1 && usize::from(cell.row) + usize::from(cell.row_span) > last_row
            }))
    {
        return None;
    }

    let spacing_total = cell_spacing * row_count.saturating_sub(1) as f64;
    let target_body_height = hwpunit_to_px(table.common.height as i32, dpi);
    let target_row_sum = (target_body_height - spacing_total).max(0.0);
    let current_row_sum = row_heights.iter().sum::<f64>();
    let reduction = current_row_sum - target_row_sum;
    // 반올림 급(≤0.5px)은 건드리지 않는다. 회수량의 상한은 비율이 아니라 마지막 행의 저장
    // 내용 하한(아래 검사)과 되감기 없는 사다리(위 검사)다 — 한/글은 표 선언 높이를 지키며
    // 앞 행이 커진 만큼을 마지막 행의 빈 공간에서 거둔다. 2025 행정업무운영 편람 구역 10
    // pi=85(6×5): 정본 괘선 행 12.3/33.3/20.2/13.3/308.1/**9.6** = 396.9 ≒ 선언 397.0,
    // 마지막 행 선언 21.5 · 내용 하한 8.9(감소 11.8px, 선언의 3%). 하한 아래로는 줄이지 않으므로
    // 거둘 공간이 모자라면 회수하지 않는다(issue3587 labnote pi=12: 감소 13.7 > 여유 7.5,
    // 정본도 마지막 행 24.6 그대로 표가 커진다).
    if reduction <= 0.5 {
        return None;
    }
    let target_tail = row_heights[last_row] - reduction;
    if target_tail < content_floor - 0.5 {
        return None;
    }

    Some(target_tail)
}
