//! 저장 쪽 프레임 안에서 빈 앵커 그림의 내용·물리 점유 소유를 정한다.

use super::{CellUnit, LayoutEngine};
use crate::model::control::Control;
use crate::model::shape::{TextWrap, VertRelTo};
use crate::renderer::hwpunit_to_px;

impl LayoutEngine {
    pub(super) fn delay_empty_anchor_topandbottom_flow_units_before_hard_break(
        &self,
        units: Vec<CellUnit>,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
    ) -> Vec<CellUnit> {
        if !matches!(
            table.layout_page_break(),
            crate::model::table::TablePageBreak::RowBreak
        ) || table.common.treat_as_char
        {
            return units;
        }
        // 지연은 같은 저장 프레임 안에서만 허용한다. 단조 재조판 사다리의
        // 먼 명시적 쪽 나눔을 현재 앵커 프레임의 끝으로 추측하지 않는다.
        let source_boundaries: Vec<bool> = units
            .iter()
            .map(|unit| same_cell_stored_frame_boundary(cell, unit))
            .collect();
        let mut has_future_stored_frame = vec![false; units.len()];
        let mut seen_stored_frame = false;
        for idx in (0..units.len()).rev() {
            has_future_stored_frame[idx] = seen_stored_frame;
            if source_boundaries[idx] {
                seen_stored_frame = true;
            }
        }

        // [#7840] 빈 앵커의 host 글줄은 제자리에 남고 그림 띠만 뒤로 미룬다. 저장 사다리가
        // 다음 문단을 그 띠 높이만큼만 전진시켰으면(다음 문단 vpos − 앵커 줄 vpos == 띠)
        // host 글줄은 띠 안에 놓인 것이다. 이미 계상한 host 글줄 높이를 띠에서 빼야 같은
        // 띠를 두 번 세지 않는다 — 156465345 4쪽: 그림 18298HU 앵커가 글줄 22.03px +
        // 띠 243.97px 로 계상돼 그림이 다음 쪽으로 밀리고 한/글에 없는 쪽 하나가 생겼다.
        let stored_profile = (self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().hwpx_stored_layout())
            && !self.profile.get().session_edited();
        let mut charged_host_line_h = std::collections::HashMap::<usize, f64>::new();
        for unit in units.iter().filter(|unit| unit.vis_start < unit.vis_end) {
            *charged_host_line_h.entry(unit.para_idx).or_default() += unit.height;
        }
        let stored_band_owns_host_line = |para_idx: usize, band: f64| -> bool {
            stored_profile
                && cell
                    .paragraphs
                    .get(para_idx)
                    .and_then(|para| para.line_segs.first())
                    .zip(
                        cell.paragraphs
                            .get(para_idx + 1)
                            .and_then(|next| next.line_segs.first()),
                    )
                    .is_some_and(|(line, next)| {
                        let synthetic =
                            crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                        line.tag & synthetic == 0
                            && next.tag & synthetic == 0
                            && (hwpunit_to_px(
                                next.vertical_pos.saturating_sub(line.vertical_pos),
                                self.dpi,
                            ) - band)
                                .abs()
                                <= 1.0
                    })
        };
        let mut reordered = Vec::with_capacity(units.len());
        let mut pending = Vec::new();
        for (idx, mut unit) in units.into_iter().enumerate() {
            let skipped_by_ladder = !has_future_stored_frame[idx]
                && stored_profile
                && Self::is_delayable_empty_anchor_topandbottom_flow_unit(cell, &unit)
                && crate::renderer::float_placement::stored_ladder_skips_picture_band(
                    &cell.paragraphs,
                    unit.para_idx,
                    self.dpi,
                );
            if skipped_by_ladder
                || (has_future_stored_frame[idx]
                    && Self::is_delayable_empty_anchor_topandbottom_flow_unit(cell, &unit))
            {
                // 저장 사다리가 다음 문단을 띠 끝에 놓았으면 띠는 앵커 자리에 있다.
                // 저장 프레임의 끝으로 미루면 뒤 글이 띠 위로 올라온다(docs#897).
                let mut stays_at_anchor = false;
                // 다른 문단의 편집 여부와 관계없이 원래 앵커의 그림 띠를 소비한다.
                if let Some(para) = cell.paragraphs.get(unit.para_idx) {
                    if let Some(height) =
                        crate::renderer::float_placement::deferred_picture_band_height(
                            para, self.dpi,
                        )
                    {
                        stays_at_anchor = stored_band_owns_host_line(unit.para_idx, height);
                        let height = if stays_at_anchor {
                            (height
                                - charged_host_line_h
                                    .get(&unit.para_idx)
                                    .copied()
                                    .unwrap_or(0.0))
                            .max(0.0)
                        } else {
                            height
                        };
                        unit.height = height;
                        unit.non_inline_control_range = Some((0, para.controls.len() - 1));
                    }
                }
                if stays_at_anchor {
                    reordered.push(unit);
                } else {
                    pending.push(unit);
                }
                continue;
            }
            // 빈 문단도 새 저장 프레임의 첫 줄일 수 있다.
            // 보이는 글자 유무로 앞 프레임의 그림 점유를 뒤로 넘기지 않는다.
            if source_boundaries[idx] && !pending.is_empty() {
                reordered.append(&mut pending);
            }
            reordered.push(unit);
        }
        reordered.append(&mut pending);
        reordered
    }

    /// 나뉘는 행에서 '쪽 영역 안으로 제한'한 글 앞 그림은 통째로 한 조각에 놓인다. 줄과 겹치므로
    /// 줄 높이를 뺀 몫만 유닛으로 세고, 그림이 새 조각을 열면 겹친 몫을 되돌린다. 그림 상자는
    /// 안 여백 안이 아니라 칸 상자에 맞춘다(문서 #606 21쪽: 넘어온 조각 237.4px = 그림
    /// 17808HU, 22쪽 286px = 그림 21451HU).
    pub(super) fn append_restricted_overlay_picture_unit(
        &self,
        units: &mut Vec<CellUnit>,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
    ) {
        if table.common.treat_as_char
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || cell.row_span != 1
            || !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || units.is_empty()
            || units.iter().any(|unit| {
                unit.vis_start == unit.vis_end
                    || unit.hard_break_before
                    || unit.stored_frame_break_before
            })
        {
            return;
        }
        let Some((para_idx, height)) =
            crate::renderer::float_placement::restricted_overlay_picture_cell(cell)
        else {
            return;
        };
        let (_, _, pad_top, pad_bottom) = self.resolve_cell_padding(cell, table);
        let lines: f64 = units.iter().map(|unit| unit.height).sum();
        let extra = hwpunit_to_px(height, self.dpi) - pad_top - pad_bottom - lines;
        let count = units.len();
        super::append_atomic_unit(
            units,
            para_idx,
            extra,
            Some((0, cell.paragraphs[para_idx].controls.len() - 1)),
        );
        if units.len() > count {
            units[count].carried_float_lead = -lines;
        }
    }

    /// 칸의 첫 조각이 그림 띠를 닫는 뒤 문단의 줄까지 담으면 그 띠를 돌려준다.
    /// 저장 줄이 되감긴 뒤의 문단은 다음 조각의 것이라 이 그림의 띠를 판정하지 않는다.
    pub(in crate::renderer::layout) fn first_fragment_picture_band(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        (start, end): (usize, usize),
        para_idx: usize,
        picture: &crate::model::image::Picture,
    ) -> Option<crate::renderer::float_placement::StoredCellFlowPictureFrame> {
        let closes_band = start == 0
            && self
                .cell_units(cell, table, styles)
                .iter()
                .take(end)
                .any(|unit| unit.para_idx == para_idx + 1 && unit.vis_end > 0);
        if !closes_band {
            return None;
        }
        let owned = cell
            .paragraphs
            .windows(2)
            .position(|pair| {
                matches!(
                    (pair[0].line_segs.last(), pair[1].line_segs.first()),
                    (Some(last), Some(next)) if next.vertical_pos < last.vertical_pos
                )
            })
            .filter(|&rewind| para_idx < rewind)
            .map_or(cell.paragraphs.len(), |rewind| rewind + 1);
        crate::renderer::float_placement::stored_cell_flow_picture_frame(
            &cell.paragraphs[..owned],
            para_idx,
            picture,
            !self.profile.get().session_edited()
                && (self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwpx_stored_layout()),
        )
        .filter(|frame| frame.closed_by_next_line)
    }

    /// 위 유닛을 가진 그림이 나뉜 행의 조각 안에 놓이는 위끝. 조각의 내용(그림과, 같은 조각에 남은
    /// 줄 중 큰 쪽)을 칸 상자 안에서 세로로 맞춘다. 줄을 앞 조각에 두고 넘어온 그림은 문단 원점이
    /// 이 조각에 없으므로 세로 오프셋을 버린다(문서 #606 21·22쪽: 넘어온 네 그림의 가운데가 모두
    /// 같다. 24쪽 행 10: 줄과 함께 남은 그림은 오프셋 450HU 를 더한 상자가 가운데다).
    pub(in crate::renderer::layout) fn restricted_overlay_picture_fragment_top(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        start: usize,
        common: &crate::model::shape::CommonObjAttr,
        cell_box: &crate::renderer::render_tree::BoundingBox,
    ) -> Option<f64> {
        crate::renderer::float_placement::restricted_overlay_picture_cell(cell)?;
        let units = self.cell_units(cell, table, styles);
        let owner = units.last().filter(|unit| unit.carried_float_lead < 0.0)?;
        let offset = if start == 0 {
            hwpunit_to_px(
                crate::renderer::float_placement::cell_picture_vertical_offset_hu(common),
                self.dpi,
            )
        } else {
            0.0
        };
        let lines = if start == 0 {
            -owner.carried_float_lead
        } else {
            0.0
        };
        let content = (offset + hwpunit_to_px(common.height as i32, self.dpi)).max(lines);
        let slack = (cell_box.height - content).max(0.0);
        let shift = match cell.vertical_align {
            crate::model::table::VerticalAlign::Top => 0.0,
            crate::model::table::VerticalAlign::Center => slack / 2.0,
            crate::model::table::VerticalAlign::Bottom => slack,
        };
        Some(cell_box.y + shift + offset)
    }

    /// `start`의 유닛이 앞 저장 프레임에서 이월된 띠이고 다음 저장 프레임이 그 띠 바로 아래에서
    /// 시작하면, 그 프레임의 첫 유닛 번호를 돌려준다. 저장 경계 표식은 띠 뒤의 줄에 있지만 물리
    /// 쪽 경계는 띠 앞이다(docs#897 30·31쪽: 차트 띠 11415HU, 다음 줄 vpos 11415).
    pub(super) fn deferred_band_frame_start(
        &self,
        cell: &crate::model::table::Cell,
        units: &[CellUnit],
        start: usize,
    ) -> Option<usize> {
        let (band, next) = (units.get(start)?, units.get(start + 1)?);
        if !Self::is_delayable_empty_anchor_topandbottom_flow_unit(cell, band)
            || !same_cell_stored_frame_boundary(cell, next)
        {
            return None;
        }
        // 호스트 줄과 띠 사이에 다른 문단이 있어야 이월된 띠다.
        let host = units[..start]
            .iter()
            .rposition(|unit| unit.para_idx == band.para_idx && unit.vis_start < unit.vis_end)?;
        if host + 1 == start {
            return None;
        }
        let height = crate::renderer::float_placement::deferred_picture_band_height(
            &cell.paragraphs[band.para_idx],
            self.dpi,
        )?;
        let origin = cell.paragraphs[next.para_idx]
            .line_segs
            .get(next.vis_start)?
            .vertical_pos;
        ((hwpunit_to_px(origin, self.dpi) - height).abs() <= hwpunit_to_px(1, self.dpi))
            .then_some(start + 1)
    }

    /// `start` 유닛이 이월된 띠와 그 아래 저장 프레임을 함께 여는가.
    pub(crate) fn cell_unit_opens_deferred_band_frame(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        start: usize,
    ) -> bool {
        self.deferred_band_frame_start(cell, &self.cell_units(cell, table, styles), start)
            .is_some()
    }

    /// 이월된 띠 앞에서 끝난 첫 조각의 내용 높이. 띠는 다음 조각이 소유하므로 정렬은 이 조각의
    /// 마지막 저장 줄 끝까지만 센다(docs#897 30쪽: 줄 끝 66334HU, 상자 67083HU, 한/글은 남는
    /// 높이의 반만큼 내려 그린다).
    pub(crate) fn opening_height_before_deferred_band(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        (start, end): (usize, usize),
    ) -> Option<f64> {
        if start != 0 {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        self.deferred_band_frame_start(cell, &units, end)?;
        let last = units[..end]
            .iter()
            .rev()
            .find(|unit| unit.vis_start < unit.vis_end)?;
        let line = cell.paragraphs[last.para_idx]
            .line_segs
            .get(last.vis_end - 1)?;
        Some(hwpunit_to_px(
            line.vertical_pos.checked_add(line.line_height)?,
            self.dpi,
        ))
    }

    /// 행의 내용 컷이 이월된 띠 앞에서 원본 저장 프레임을 닫는가.
    pub(crate) fn row_cut_ends_before_deferred_band_frame(
        &self,
        table: &crate::model::table::Table,
        row: usize,
        end_cut: &[usize],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> bool {
        self.indexed_row_cut_cell_order(table, row)
            .into_iter()
            .zip(end_cut)
            .filter_map(|(index, &end)| table.cells.get(index).map(|cell| (cell, end)))
            .any(|(cell, end)| {
                usize::from(cell.row) == row
                    && cell.row_span == 1
                    && self
                        .deferred_band_frame_start(cell, &self.cell_units(cell, table, styles), end)
                        .is_some()
            })
    }

    fn is_delayable_empty_anchor_topandbottom_flow_unit(
        cell: &crate::model::table::Cell,
        unit: &CellUnit,
    ) -> bool {
        if !Self::is_non_inline_control_flow_unit(unit) {
            return false;
        }
        let Some(para) = cell.paragraphs.get(unit.para_idx) else {
            return false;
        };
        para.text.trim().is_empty()
            && para.controls.iter().any(|control| match control {
                Control::Picture(pic) => {
                    !pic.common.treat_as_char
                        && pic.common.flow_with_text
                        && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(pic.common.vert_rel_to, VertRelTo::Para)
                }
                Control::Shape(shape) => {
                    let common = shape.common();
                    !common.treat_as_char
                        && common.flow_with_text
                        && matches!(common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(common.vert_rel_to, VertRelTo::Para)
                }
                _ => false,
            })
    }
}

/// 자식에서 전파된 reset은 부모 셀의 저장 프레임을 닫지 않는다.
/// 같은 셀의 인접 원본 줄이 실제로 되감긴 경계만 사용한다. 그림 띠가
/// 다음 글줄 앞을 소유한 양수 원점 재시작은 hard break로만 발행된다.
/// 그 경계도 이미 선택된 컷 앞에서 그림을 닫되, 새 저장 줄 경계로 승격하지 않는다.
fn same_cell_stored_frame_boundary(cell: &crate::model::table::Cell, unit: &CellUnit) -> bool {
    use crate::model::paragraph::LineSeg;
    if !unit.stored_frame_break_before && !unit.hard_break_before {
        return false;
    }
    let Some(para) = cell.paragraphs.get(unit.para_idx) else {
        return false;
    };
    let Some(current) = para.line_segs.get(unit.vis_start) else {
        return false;
    };
    let previous = if unit.vis_start > 0 {
        para.line_segs.get(unit.vis_start - 1)
    } else {
        cell.paragraphs[..unit.para_idx]
            .iter()
            .rev()
            .find_map(|paragraph| paragraph.line_segs.last())
    };
    previous.is_some_and(|previous| {
        (previous.tag | current.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && current.vertical_pos >= 0
            && current.vertical_pos < previous.vertical_pos
    })
}
