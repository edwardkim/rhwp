//! 그림 띠는 앞 쪽에, 빈 앵커 줄은 다음 쪽에 저장한 접힌 그림 칸.

use crate::model::{
    control::Control,
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    shape::{TextWrap, VertAlign, VertRelTo},
    table::{Cell, Table, TablePageBreak},
};

/// 나뉜 그림 칸의 두 조각. 높이는 모두 안 여백을 뺀 값(HU)이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StoredSplitPictureLine {
    pub picture_band_hu: i32,
    pub line_height_hu: i32,
}

fn picture_cell_parts(cell: &Cell) -> Option<StoredSplitPictureLine> {
    if cell.row_span != 1 || cell.text_direction != 0 {
        return None;
    }
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if !para.text.trim().is_empty()
        || para.column_type != ColumnBreakType::None
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.controls.is_empty()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.vertical_pos != 0
        || line.line_height <= 0
    {
        return None;
    }
    let mut picture_band_hu = 0;
    for control in &para.controls {
        let Control::Picture(picture) = control else {
            return None;
        };
        let common = &picture.common;
        let offset = common.vertical_offset as i32;
        let height = i32::try_from(common.height).ok()?;
        if common.treat_as_char
            || !common.flow_with_text
            || picture.caption.is_some()
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || offset < 0
            || height <= 0
            || common.margin.top != 0
            || common.margin.bottom != 0
        {
            return None;
        }
        picture_band_hu = picture_band_hu.max(offset.checked_add(height)?);
    }
    Some(StoredSplitPictureLine {
        picture_band_hu,
        line_height_hu: line.line_height,
    })
}

/// 자리차지 그림은 자기 앵커 줄을 그림 아래로 민다. 그런데 저장 줄이 칸 위끝(0)에 있고 표의 저장
/// 높이가 그림 띠와 안 여백만으로 닫히면, 한/글은 그림까지를 앞 쪽에 두고 밀린 줄을 다음 쪽에서
/// 시작한 것이다. 쪽을 넘는 표의 저장 높이는 첫 조각의 높이다(한/글 2020: 15605 = 그림 15323 +
/// 안 여백 282, 다음 쪽 조각 1382 = 줄 1100 + 안 여백 282). 저장 높이가 줄과 안 여백이면 반대로
/// 줄만 앞 쪽에 있고 그림이 다음 쪽으로 넘어간 표이며 여기서 받지 않는다.
///
/// 같은 저장 모양은 한 쪽에 들어간 그림 표에도 있으므로(앵커 줄이 그림 자리에 든다,
/// `stored_picture_tail_cell_end_hu`) 이 함수는 [`split_picture_line_table`]로 확인된 표에만 쓴다.
pub(crate) fn stored_split_picture_line(
    cell: &Cell,
    table: &Table,
) -> Option<StoredSplitPictureLine> {
    if table.common.treat_as_char
        || table.layout_page_break() != TablePageBreak::RowBreak
        || usize::from(cell.row) + 1 != usize::from(table.row_count)
    {
        return None;
    }
    let own = picture_cell_parts(cell)?;
    let mut framed = 0;
    let mut declared = 0;
    for other in table.cells.iter().filter(|other| other.row == cell.row) {
        let parts = picture_cell_parts(other)?;
        framed = framed.max(
            parts
                .picture_band_hu
                .checked_add(other.effective_vertical_padding_hu(&table.padding))?,
        );
        declared = declared.max(i32::try_from(other.height).ok()?);
    }
    super::collapsed_picture_row_closes_table(table, cell, framed, declared).then_some(own)
}

/// 표 다음 문단의 저장 줄이 표의 다음 쪽 조각(밀린 줄 + 안 여백 + 표 바깥 위아래 여백) 바로 아래에서
/// 시작하면 표는 그림 띠와 앵커 줄 사이에서 나뉘었다(한/글 2020: 1948 = 1100 + 282 + 566).
/// 나뉘지 않은 표의 다음 문단은 새 쪽 위끝(0)이나 표 전체의 아래에서 시작한다.
pub(crate) fn split_picture_line_table<'a>(
    host: &'a Paragraph,
    successor: &Paragraph,
) -> Option<&'a Table> {
    let [Control::Table(table)] = host.controls.as_slice() else {
        return None;
    };
    let start = successor.line_segs.first()?;
    if successor.column_type != ColumnBreakType::None
        || successor.stored_text_partition_is_dirty()
        || start.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    {
        return None;
    }
    let closing = table.row_count.checked_sub(1)?;
    let mut tail = 0;
    for cell in table.cells.iter().filter(|cell| cell.row == closing) {
        let parts = stored_split_picture_line(cell, table)?;
        tail = tail.max(
            parts
                .line_height_hu
                .checked_add(cell.effective_vertical_padding_hu(&table.padding))?,
        );
    }
    let margins = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
    (tail > 0 && start.vertical_pos == tail.checked_add(margins)?).then_some(table.as_ref())
}
