//! 원본 표의 선언 조각과 공유 글줄 좌표계가 소유하는 텍스트 프레임.

use super::{
    stored_paragraph_origin_restarts, stored_plain_text_paragraph_frame_reset,
    stored_text_paragraphs_share_vpos_frame, LayoutEngine, ResolvedStyleSet,
};
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::table::{Cell, Table, TablePageBreak};
use crate::renderer::hwpunit_to_px;

impl LayoutEngine {
    fn original_stored_table_frame_is_usable(&self, table: &Table, frame_reflowed: bool) -> bool {
        let profile = self.profile.get();
        (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            && !table.common.treat_as_char
            && table.layout_page_break() == TablePageBreak::RowBreak
            && table.common.height > 0
            && !frame_reflowed
    }

    pub(crate) fn native_stored_table_has_fragment_frames(&self, table: &Table) -> bool {
        self.original_stored_table_frame_is_usable(
            table,
            self.render_normalization
                .borrow()
                .table_text_reflowed(table),
        ) && self.indexed_stored_row_boxes_exceed_object_frame(table)
    }

    /// 부모의 저장 조각 좌표계가 남아 있는가. 옛 컷의 수용 가능 여부와는 별도다.
    /// 다른 문단의 편집 provenance로 남은 셀/페이지 상대 좌표계까지 기각하지 않는다.
    pub(crate) fn table_uses_stored_fragment_coordinates(&self, table: &Table) -> bool {
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || table.common.height == 0
        {
            return false;
        }
        let source_geometry = |cell: &Cell| {
            !cell.dirty_flag
                && !cell.paragraphs.is_empty()
                && cell.paragraphs.iter().all(|para| {
                    !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && !crate::renderer::para_has_no_stored_line_segs(para)
                        && para.line_segs.iter().all(|line| {
                            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && line.vertical_pos >= 0
                                && line.line_height > 0
                        })
                })
        };
        // 셀 안에서 단조인 저장 좌표도 선언 첫 조각보다 큰 행 상자와 함께
        // 원본 분할 프레임을 나타낸다. 생성한 placeholder 높이로 인증하지 않는다.
        if Self::stored_row_boxes_exceed_object_frame(table)
            && table.cells.iter().all(source_geometry)
        {
            return true;
        }
        // cell.height에는 패딩만 저장되는 원본도 있다. 이 값들의 합으로
        // 실제 원본 줄의 쪽 재시작을 기각하거나 재생성 사다리를 인증하지 않는다.
        table.cells.iter().any(|cell| {
            if cell.dirty_flag {
                return false;
            }
            let mut previous = None;
            for para in &cell.paragraphs {
                if para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || crate::renderer::para_has_no_stored_line_segs(para)
                {
                    previous = None;
                    continue;
                }
                for line in &para.line_segs {
                    if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                        || line.vertical_pos < 0
                        || line.line_height <= 0
                    {
                        // 생성 호스트를 건너 실제 원본 두 줄의 관계를 만들지 않는다.
                        // 같은 셀의 다른 유효한 원본 쌍까지 지우지도 않는다.
                        previous = None;
                        continue;
                    }
                    if previous.is_some_and(|pos| line.vertical_pos < pos) {
                        return true;
                    }
                    previous = Some(line.vertical_pos);
                }
            }
            false
        })
    }

    /// 같은 원본 문단의 좌표 재시작이다. 이 사실만으로 물리 쪽을 강제하지 않는다.
    /// 측정의 지역 좌표 변환과 물리 프레임 인증이 같은 원본 경계를 조회한다.
    pub(super) fn native_intra_paragraph_source_restart(
        &self,
        table: &Table,
        cell: &Cell,
        paragraph: usize,
        line: usize,
    ) -> bool {
        let Some(para) = cell.paragraphs.get(paragraph) else {
            return false;
        };
        self.profile.get().hwp5_stored_pagination_layout()
            && self.original_stored_table_frame_is_usable(
                table,
                self.render_normalization
                    .borrow()
                    .cell_frame_reflowed(table, cell),
            )
            && cell.row_span == 1
            && !cell.dirty_flag
            && source_paragraph(para)
            && line
                .checked_sub(1)
                .and_then(|index| para.line_segs.get(index))
                .zip(para.line_segs.get(line))
                .is_some_and(|(last, first)| source_line_restart(last, first))
    }

    /// 실제 스캐너의 문단 내부 컷과 원본 개체의 첫 물리 프레임이 함께 닫히는가.
    /// 내용의 지역 재시작만으로 전체 표 수용을 금지하지 않는다.
    pub(crate) fn native_stored_table_has_intra_paragraph_frames(
        &self,
        table: &Table,
        styles: &ResolvedStyleSet,
    ) -> bool {
        self.profile.get().hwp5_stored_pagination_layout()
            && self.original_stored_table_frame_is_usable(
                table,
                self.render_normalization
                    .borrow()
                    .table_text_reflowed(table),
            )
            && table.cells.iter().any(|cell| {
                if cell.row_span != 1 || cell.dirty_flag {
                    return false;
                }
                // 최종 인증이 요구하는 원본 재시작이 없으면 유닛 구성·선행 행 합도
                // 필요 없다. 큰 표의 모든 셀에서 같은 표 전체를 반복 순회하지 않는다.
                if !cell.paragraphs.iter().any(|paragraph| {
                    source_paragraph(paragraph)
                        && paragraph
                            .line_segs
                            .windows(2)
                            .any(|lines| source_line_restart(&lines[0], &lines[1]))
                }) {
                    return false;
                }
                let Some(prefix) = source_rows_before_hu(table, cell.row) else {
                    return false;
                };
                let padding = cell.effective_padding(&table.padding);
                self.cell_units(cell, table, styles)
                    .windows(2)
                    .any(|units| {
                        let [before, after] = units else {
                            return false;
                        };
                        if !after.hard_break_before
                            || !after.page_frame_reset_before
                            || before.para_idx != after.para_idx
                            || before.vis_end != after.vis_start
                            || !self.native_intra_paragraph_source_restart(
                                table,
                                cell,
                                after.para_idx,
                                after.vis_start,
                            )
                        {
                            return false;
                        }
                        let last = &cell.paragraphs[before.para_idx].line_segs[before.vis_end - 1];
                        let end = prefix
                            + i64::from(last.vertical_pos)
                            + i64::from(last.line_height)
                            + i64::from(padding.top)
                            + i64::from(padding.bottom);
                        (end - i64::from(table.common.height)).abs() <= 2
                    })
            })
    }

    /// 원본 셀 문단 사이의 저장 되감김이 첫 물리 프레임을 닫는가.
    ///
    /// 한/글은 RowBreak 표가 쪽에서 나뉘면 셀 문단의 저장 vpos를 다음 조각에서
    /// 0부터 다시 적고, 개체 높이(`sz.height`)에는 첫 조각만 기록한다. 선언 셀
    /// 높이는 두 조각을 합한 값이다(07362 46·47쪽: 첫 조각 51.1px = 개체 높이,
    /// 다음 조각 158.3px = 셀 높이 − 개체 높이, 한/글 2020 Print 괘선).
    /// 되감김 앞 내용이 개체 높이 안에 닫히고 다음 문단 첫 줄은 들어가지 않을 때만
    /// 프레임 경계로 인정한다. 문단마다 0인 지역 원점은 `source_line_restart`의
    /// 앞 줄 양수 조건과 앞 문단들의 누적 증가 조건으로 제외한다.
    pub(crate) fn native_stored_table_has_cross_paragraph_frames(&self, table: &Table) -> bool {
        if !self.profile.get().hwp5_stored_pagination_layout()
            || table.common.treat_as_char
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return false;
        }
        let object = i64::from(table.common.height);
        table.cells.iter().any(|cell| {
            if cell.row_span != 1
                || cell.dirty_flag
                || cell.height <= table.common.height
                || !cell.paragraphs.iter().all(source_paragraph)
            {
                return false;
            }
            let Some(prefix) = source_rows_before_hu(table, cell.row) else {
                return false;
            };
            let padding = cell.effective_padding(&table.padding);
            let padding = i64::from(padding.top) + i64::from(padding.bottom);
            let mut previous: Option<&LineSeg> = None;
            let mut bottom = 0_i64;
            for paragraph in &cell.paragraphs {
                let first = &paragraph.line_segs[0];
                if let Some(last) = previous {
                    if source_line_restart(last, first) {
                        let end = prefix + bottom + padding;
                        return end <= object + 2 && end + i64::from(first.line_height) > object;
                    }
                }
                for line in &paragraph.line_segs {
                    if previous.is_some_and(|last| line.vertical_pos < last.vertical_pos) {
                        return false;
                    }
                    bottom = bottom.max(i64::from(line.vertical_pos) + i64::from(line.line_height));
                    previous = Some(line);
                }
            }
            false
        })
    }

    /// HWP/HWPX의 원본 조각은 같은 저장 좌표·문단 간격 인증을 쓴다.
    /// 문단마다 0인 지역 원점만으로 쪽 경계를 만들지 않는다. 선언 행의 합이
    /// 원본 object보다 크거나, 원본 첫 글줄 조각이 object를 정확히 닫아야 한다.
    /// 셀 선언 높이는 패딩만 담을 수도 있으므로 완전한 내용 높이로 가정하지 않는다.
    pub(super) fn original_stored_text_frame_cell(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
    ) -> bool {
        cell.row_span == 1
            && !cell.dirty_flag
            && self.original_stored_table_frame_is_usable(
                table,
                self.render_normalization
                    .borrow()
                    .cell_frame_reflowed(table, cell),
            )
            && (stored_text_paragraphs_share_vpos_frame(cell, styles, self.dpi)
                || equal_origins_follow_row_frame(cell, table, styles, self.dpi))
            && (self.indexed_stored_row_boxes_exceed_object_frame(table)
                || opening_text_frame_end_hu(cell, table, styles, self.dpi)
                    .is_some_and(|end| (end - i64::from(table.common.height)).abs() <= 2))
    }

    /// 같은 원점에 저장된 `para_idx` 문단이 이 칸의 첫 되감김이고, 같은 행 이웃 칸의 첫 되감김이
    /// `available` 안에서 닫히며 그 다음 줄은 들어가지 않는가. 짧은 칸의 되감김은 낭비 쪽을 막는
    /// 흡수 규칙(#1658)에 걸리지만, 이웃 칸이 바로 그 경계에서 나뉘면 흡수할 쪽이 남지 않는다.
    pub(super) fn equal_origin_restart_closes_with_row(
        &self,
        table: &Table,
        cell: &Cell,
        para_idx: usize,
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        if para_idx != 1
            || cell.paragraphs[0].line_segs.len() != 1
            || cell.paragraphs[1]
                .line_segs
                .first()
                .map(|line| line.vertical_pos)
                != cell.paragraphs[0]
                    .line_segs
                    .first()
                    .map(|line| line.vertical_pos)
            || stored_text_paragraphs_share_vpos_frame(cell, styles, self.dpi)
            || !self.original_stored_text_frame_cell(cell, table, styles)
        {
            return false;
        }
        table.cells.iter().any(|peer| {
            if peer.row != cell.row
                || peer.col == cell.col
                || !self.original_stored_text_frame_cell(peer, table, styles)
                || !stored_text_paragraphs_share_vpos_frame(peer, styles, self.dpi)
            {
                return false;
            }
            let lines: Vec<&LineSeg> = peer
                .paragraphs
                .iter()
                .flat_map(|para| &para.line_segs)
                .collect();
            lines
                .windows(2)
                .find(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
                .is_some_and(|pair| {
                    let end = pair[0].vertical_pos + pair[0].line_height;
                    let next = end + pair[0].line_spacing.max(0) + pair[1].line_height;
                    hwpunit_to_px(end, self.dpi) <= available + 0.5
                        && hwpunit_to_px(next, self.dpi) > available + 0.5
                })
        })
    }
}

/// 문단마다 한 줄뿐이고 모두 같은 원점에 선 칸은 그 칸만으로는 쪽마다 다시 시작한 것인지 문단별
/// 지역 원점인지 가를 수 없다. 같은 행의 다른 칸이 글줄을 칸 좌표로 이어 적다가 되감겼으면 이
/// 행은 쪽 경계에서 나뉘어 저장된 것이므로 이 칸의 같은 원점도 그 경계다(한/글 2020: 1170000-201700002
/// 257쪽 722×3 표 행 508 — 셋째 칸의 두 문단이 모두 500HU에 저장되고 둘째 문단은 258쪽에 놓인다).
fn equal_origins_follow_row_frame(
    cell: &Cell,
    table: &Table,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    super::stored_plain_text_cell_has_frame_reset(cell, styles, dpi)
        && table.cells.iter().any(|other| {
            other.row == cell.row
                && other.col != cell.col
                && other.row_span == 1
                && !other.dirty_flag
                && stored_text_paragraphs_share_vpos_frame(other, styles, dpi)
                && super::stored_plain_text_cell_has_frame_reset(other, styles, dpi)
        })
}

fn source_line_restart(previous: &LineSeg, current: &LineSeg) -> bool {
    previous.vertical_pos > 0 && current.vertical_pos == 0
}

fn source_paragraph(paragraph: &Paragraph) -> bool {
    paragraph.controls.is_empty()
        && !paragraph.stored_text_partition_is_dirty()
        && !paragraph.cell_format_vpos_dirty
        && !paragraph.line_segs.is_empty()
        && paragraph.line_segs.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
        })
}

/// 선행 행은 원본 글줄·패딩·선언 최소 높이로만 계산한다. 되감김이나 개체가
/// 있는 행의 물리 높이를 현재 측정 결과로 추정해 인증에 넣지 않는다.
fn source_row_height_hu(cell: &Cell, table: &Table) -> Option<i64> {
    if cell.dirty_flag || cell.height > i32::MAX as u32 {
        return None;
    }
    let mut previous = None;
    let mut bottom = 0_i64;
    for paragraph in &cell.paragraphs {
        if !source_paragraph(paragraph) {
            return None;
        }
        for line in &paragraph.line_segs {
            if previous.is_some_and(|vpos| line.vertical_pos < vpos) {
                return None;
            }
            previous = Some(line.vertical_pos);
            bottom = bottom.max(i64::from(line.vertical_pos) + i64::from(line.line_height));
        }
    }
    previous?;
    let padding = cell.effective_padding(&table.padding);
    Some((bottom + i64::from(padding.top) + i64::from(padding.bottom)).max(i64::from(cell.height)))
}

/// 선행 행의 독립 원본 높이. 걸친 셀과 개체·되감김으로 닫히지 않는 행은 제외한다.
fn source_rows_before_hu(table: &Table, end_row: u16) -> Option<i64> {
    if end_row == 0 {
        return Some(0);
    }
    // A span crossing any preceding row also starts in the prefix. Collect
    // maxima by source row even when the cells are not in row-major order.
    let mut heights = vec![None; usize::from(end_row)];
    for cell in table.cells.iter().filter(|cell| cell.row < end_row) {
        if cell.row_span > 1 {
            return None;
        }
        let height = source_row_height_hu(cell, table)?;
        let slot = &mut heights[usize::from(cell.row)];
        *slot = Some(slot.unwrap_or(0_i64).max(height));
    }
    heights.into_iter().try_fold(0_i64, |prefix, height| {
        Some(prefix + height? + i64::from(table.cell_spacing))
    })
}

/// 첫 문단 간 재시작 직전의 원본 잉크가 소유한 표 좌표계 끝점이다.
/// 뒤 조각의 개체는 첫 조각의 인증을 무효화하지 않는다. 인증 전에 만난 개체나
/// 합성 줄·문단 내부 되감김은 이 문단 간 텍스트 프레임의 증거로 쓰지 않는다.
fn opening_text_frame_end_hu(
    cell: &Cell,
    table: &Table,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i64> {
    if table.common.height > i32::MAX as u32 {
        return None;
    }
    let mut previous: Option<&LineSeg> = None;
    let mut closing = None;
    'paragraphs: for (index, paragraph) in cell.paragraphs.iter().enumerate() {
        if !source_paragraph(paragraph) {
            return None;
        }
        for (line_index, line) in paragraph.line_segs.iter().enumerate() {
            if let Some(before) = previous {
                // [#8743] 문단 첫 줄의 같은 원점 재시작도 문단 간 되감김이다.
                let restarts = if line_index == 0 && index > 0 {
                    stored_paragraph_origin_restarts(before, line)
                } else {
                    line.vertical_pos < before.vertical_pos
                };
                if restarts {
                    if line_index != 0
                        || index == 0
                        || !stored_plain_text_paragraph_frame_reset(
                            &cell.paragraphs[index - 1],
                            paragraph,
                            styles,
                            dpi,
                        )
                    {
                        return None;
                    }
                    closing = Some(before);
                    break 'paragraphs;
                }
            }
            previous = Some(line);
        }
    }
    let closing = closing?;
    let prefix = source_rows_before_hu(table, cell.row)?;
    let padding = cell.effective_padding(&table.padding);
    Some(
        prefix
            + i64::from(closing.vertical_pos)
            + i64::from(closing.line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom),
    )
}
