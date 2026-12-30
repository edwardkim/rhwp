//! 단을 연 글자처럼 표의 저장 첫 줄 원점을 뒤 저장 배치에도 전달한다.
//!
//! 측정은 단 첫 표의 저장 vpos 를 뒤 저장 좌표의 기준으로 빼므로 측정 좌표에는 그 거리가 없다.
//! 배치는 표를 그 거리만큼 내려 놓는다(#7203). 측정이 확정한 줄 자리와 문단 끝을 그대로 쓰면
//! 앞 문단들이 이미 내려온 거리만큼 위로 되감긴다(한/글 2020: 2021년 고등교육기관 졸업자
//! 취업통계 보도자료 9쪽 — 첫 표의 저장 원점 1000HU, 뒤 표가 13.33px 위에 놓였다).
//!
//! 단 안의 저장 vpos 와 대조해 기준을 뺀 값으로 확인한 자리만 옮긴다.

use super::{hwpunit_to_px, para_has_non_whitespace_text, tac_column_top_stored_vpos_px};
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::renderer::float_placement::InlineBoxPlacement;
use crate::renderer::pagination::{ColumnContent, PageItem};
use crate::renderer::style_resolver::ResolvedStyleSet;
use std::collections::HashMap;

pub(super) struct OpeningTacLead {
    pub(super) inline_placements: HashMap<(usize, usize), InlineBoxPlacement>,
    pub(super) paragraph_flow_ends: HashMap<usize, f64>,
}

/// 저장 줄을 따르는 단의 첫 표가 만든 거리와, 그 거리를 반영한 뒤 배치.
pub(super) fn resolve(
    column: &ColumnContent,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<OpeningTacLead> {
    let Some(PageItem::Table {
        para_index: opener,
        control_index: 0,
    }) = column.items.first()
    else {
        return None;
    };
    if column.endnote_flow
        || column.start_height != 0.0
        || column
            .inline_placements
            .get(&(*opener, 0))
            .is_some_and(InlineBoxPlacement::owns_vertical_frame)
    {
        return None;
    }
    let host = paragraphs.get(*opener)?;
    if !matches!(host.controls.first(), Some(Control::Table(table)) if table.common.treat_as_char)
        || para_has_non_whitespace_text(host)
    {
        return None;
    }
    let spacing = |para: &Paragraph| {
        styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or((0.0, 0.0), |style| {
                (style.spacing_before, style.spacing_after)
            })
    };
    let lead = tac_column_top_stored_vpos_px(host, spacing(host).0, dpi)?;
    let base = host.line_segs.first()?.vertical_pos;
    let unit = hwpunit_to_px(2, dpi);
    let omits_lead = |y: f64, stored: i32| (y + lead - hwpunit_to_px(stored, dpi)).abs() <= unit;

    let mut inline_placements = column.inline_placements.clone();
    for (&(para, _), placement) in &mut inline_placements {
        let on_stored_line = para > *opener
            && placement.owns_vertical_frame()
            && paragraphs.get(para).is_some_and(|para| {
                para.line_segs
                    .iter()
                    .any(|line| omits_lead(placement.y, line.vertical_pos))
            });
        if on_stored_line {
            placement.y += lead;
            placement.advance_end = placement.advance_end.map(|end| end + lead);
            if let Some(frame) = placement
                .stored_column_frame
                .as_mut()
                .filter(|frame| frame.source_origin_hu == base)
            {
                frame.column_anchor_y += lead;
            }
        }
    }
    let mut paragraph_flow_ends = column.stored_paragraph_flow_ends.clone();
    for (&para, end) in &mut paragraph_flow_ends {
        let at_stored_end = para > *opener
            && paragraphs.get(para).is_some_and(|para| {
                para.line_segs.last().is_some_and(|line| {
                    let stored = line
                        .vertical_pos
                        .saturating_add(line.line_height)
                        .saturating_add(line.line_spacing);
                    omits_lead(*end, stored) || omits_lead(*end - spacing(para).1, stored)
                })
            });
        if at_stored_end {
            *end += lead;
        }
    }
    Some(OpeningTacLead {
        inline_placements,
        paragraph_flow_ends,
    })
}
