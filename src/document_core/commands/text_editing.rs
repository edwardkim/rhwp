//! 텍스트 삽입/삭제/문단 분리·병합/범위 삭제/문단 쿼리 관련 native 메서드

use super::super::helpers::{
    get_textbox_from_shape, logical_paragraph_length, logical_to_text_offset,
};
use super::super::queries::rendering::FocusedPageTreePatch;
use super::clipboard::text_to_split_logical_offset;
use super::formatting::restore_para_meta;
use crate::document_core::{
    ActiveFieldInfo, DeferredPaginationDescriptor, DeferredPaginationTargetStatus, DocumentCore,
};
use crate::error::HwpError;
use crate::model::control::{Control, FieldType};
use crate::model::document::Document;
use crate::model::event::DocumentEvent;
use crate::model::page::{ColumnDef, PageAreas};
use crate::model::paragraph::{normalize_text_newlines, LineSeg, ParaMeta, Paragraph};
use crate::model::shape::{ShapeObject, TextWrap, VertRelTo};
use crate::model::style::Alignment;
use crate::renderer::composer::{
    compose_paragraph, control_owns_body_band, layout_picture_band, reflow_line_segs, ParagraphBox,
};
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::pagination::PageItem;
use crate::renderer::style_resolver::ResolvedStyleSet;

mod stored_vertical_frame;
use stored_vertical_frame::{StoredFloatPageBreak, StoredVerticalFrame};

/// 복사와 같은 경계로 지울 개체를 먼저 검증하여 실패 시 원문을 지킨다.
fn boundary_controls_to_delete(
    para: &Paragraph,
    start: (usize, bool),
    end: (usize, bool),
) -> Result<Vec<usize>, HwpError> {
    let positions = para.control_text_positions();
    let selected: Vec<usize> = para
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            let at = positions.get(index).copied()?;
            (Paragraph::is_split_movable_control(control)
                && (at > start.0 || (at == start.0 && !start.1))
                && (at < end.0 || (at == end.0 && end.1)))
                .then_some(index)
        })
        .collect();
    if !selected.is_empty()
        && (!para.field_ranges.is_empty()
            || !para.orphan_field_ends.is_empty()
            || para
                .controls
                .iter()
                .any(|control| matches!(control, Control::Field(_)))
            || selected.iter().any(|&index| {
                !matches!(
                    para.controls[index],
                    Control::Table(_)
                        | Control::Picture(_)
                        | Control::Shape(_)
                        | Control::Equation(_)
                        | Control::Footnote(_)
                        | Control::Endnote(_)
                        | Control::Form(_)
                ) || para.controls.iter().enumerate().any(|(other, control)| {
                    other != index
                        && Paragraph::is_split_movable_control(control)
                        && positions.get(other) == positions.get(index)
                })
            }))
    {
        return Err(HwpError::RenderError(
            "필드나 같은 자리의 여러 개체를 포함한 경계 삭제는 아직 지원하지 않습니다".into(),
        ));
    }
    Ok(selected)
}

#[derive(Clone, Copy)]
pub(crate) struct CellReflowMetrics {
    pub(crate) width: i32,
    pub(crate) horizontal_padding: i32,
    pub(crate) squeeze: bool,
}

impl CellReflowMetrics {
    fn new(width: i32, left: i16, right: i16, squeeze: bool) -> Self {
        Self {
            width,
            horizontal_padding: i32::from(left) + i32::from(right),
            squeeze,
        }
    }
}

fn validate_form_boundary_metadata(
    paragraph: &Paragraph,
    from: usize,
    to: usize,
) -> Result<(), HwpError> {
    if paragraph.range_tags.is_empty() && paragraph.markpen_marks.is_empty() {
        return Ok(());
    }
    let mut prefix = paragraph.clone();
    let suffix = prefix.split_at(to);
    let selected = prefix.split_at(from);
    let fragments = [&prefix, &selected, &suffix];
    // 기존 분할기가 경계에 걸친 범위 표지를 버리므로 원문 변경 전에 막는다.
    if fragments.iter().map(|p| p.range_tags.len()).sum::<usize>() != paragraph.range_tags.len()
        || fragments
            .iter()
            .map(|p| p.effective_markpen_range_tags().len())
            .sum::<usize>()
            != paragraph.effective_markpen_range_tags().len()
    {
        return Err(HwpError::RenderError(
            "양식 선택 경계에 걸친 범위 태그나 형광펜은 아직 지원하지 않습니다".into(),
        ));
    }
    Ok(())
}

/// 복사와 같은 글자 경계에 든 표·그림만 지울 수 있는지 변경 전에 확인한다.
fn cell_boundary_has_objects(
    paragraph: &Paragraph,
    start: usize,
    end: usize,
) -> Result<bool, HwpError> {
    let positions = paragraph.control_text_positions();
    let end_after = end >= paragraph.text.chars().count();
    let selected: Vec<usize> = paragraph
        .controls
        .iter()
        .enumerate()
        .filter_map(|(ci, control)| {
            let at = positions.get(ci).copied()?;
            (!matches!(
                control,
                Control::SectionDef(_) | Control::ColumnDef(_) | Control::Field(_)
            ) && at >= start
                && (at < end || (at == end && end_after)))
                .then_some(ci)
        })
        .collect();
    let has_objects = selected.iter().any(|&ci| {
        matches!(
            paragraph.controls[ci],
            Control::Table(_) | Control::Picture(_)
        )
    });
    if !has_objects {
        return Ok(false);
    }
    if !paragraph.range_tags.is_empty() || !paragraph.markpen_marks.is_empty() {
        return Err(HwpError::RenderError(
            "범위 태그나 형광펜이 있는 문단의 경계 개체 삭제는 아직 지원하지 않습니다".into(),
        ));
    }
    if !paragraph.field_ranges.is_empty()
        || !paragraph.orphan_field_ends.is_empty()
        || paragraph
            .controls
            .iter()
            .any(|c| matches!(c, Control::Field(_)))
        || selected.iter().any(|&ci| {
            !matches!(
                paragraph.controls[ci],
                Control::Table(_) | Control::Picture(_)
            ) || paragraph
                .controls
                .iter()
                .enumerate()
                .any(|(other, control)| {
                    other != ci
                        && Paragraph::is_split_movable_control(control)
                        && positions.get(other) == positions.get(ci)
                })
        })
    {
        return Err(HwpError::RenderError(
            "필드나 같은 자리의 여러 개체를 포함한 셀 경계 삭제는 아직 지원하지 않습니다".into(),
        ));
    }
    Ok(true)
}

fn delete_paragraph_boundary(
    paragraph: &mut Paragraph,
    start: usize,
    end: usize,
    has_objects: bool,
) {
    let text_len = paragraph.text.chars().count();
    let end = end.min(text_len);
    if start > end {
        return;
    }
    if has_objects {
        let end_after = end == text_len;
        let positions = paragraph.control_text_positions();
        // 복사와 같은 반개방 글자 범위를 쓴다. 문단 끝 경계는 후행 개체까지 포함한다.
        // 슬롯 제거를 공통 모델 연산에 맡겨 글자 모양과 필드의 컨트롤 번호도 함께 옮긴다.
        for control in (0..paragraph.controls.len()).rev() {
            let at = positions[control];
            if matches!(
                paragraph.controls[control],
                Control::Table(_) | Control::Picture(_)
            ) && at >= start
                && (at < end || (at == end && end_after))
            {
                paragraph.remove_control(control);
            }
        }
    }
    crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
        paragraph,
        start,
        end - start,
    );
}

/// flat·중첩 경로 모두 같은 문단 범위를 검증한 뒤 적용한다.
fn delete_cell_range(
    paragraphs: &mut Vec<Paragraph>,
    start_para: usize,
    start_offset: usize,
    end_para: usize,
    end_offset: usize,
) -> Result<bool, HwpError> {
    if start_para > end_para || (start_para == end_para && start_offset > end_offset) {
        return Err(HwpError::RenderError(
            "시작 위치가 끝 위치보다 뒤에 있습니다".into(),
        ));
    }
    let first = paragraphs
        .get(start_para)
        .ok_or_else(|| HwpError::RenderError("시작 셀 문단 범위 초과".into()))?;
    let last = paragraphs
        .get(end_para)
        .ok_or_else(|| HwpError::RenderError("끝 셀 문단 범위 초과".into()))?;
    let first_len = first.text.chars().count();
    if start_offset > first_len || end_offset > last.text.chars().count() {
        return Err(HwpError::RenderError("셀 글자 위치 범위 초과".into()));
    }
    if start_para == end_para && start_offset == end_offset {
        return Ok(false);
    }
    let first_end = if start_para == end_para {
        end_offset
    } else {
        first_len
    };
    let first_objects = cell_boundary_has_objects(first, start_offset, first_end)?;
    let last_objects = if start_para == end_para {
        false
    } else {
        cell_boundary_has_objects(last, 0, end_offset)?
    };
    // 끝 경계까지 검증을 마친 뒤에만 원문을 바꿔 실패 시 부분 삭제를 막는다.
    if start_para == end_para {
        delete_paragraph_boundary(
            &mut paragraphs[start_para],
            start_offset,
            end_offset,
            first_objects,
        );
    } else {
        delete_paragraph_boundary(&mut paragraphs[end_para], 0, end_offset, last_objects);
        paragraphs.drain(start_para + 1..end_para);
        delete_paragraph_boundary(
            &mut paragraphs[start_para],
            start_offset,
            first_end,
            first_objects,
        );
        let next = paragraphs.remove(start_para + 1);
        paragraphs[start_para].merge_from(&next);
    }
    Ok(true)
}

/// 논리 캐럿 범위에는 실제로 선택된 인라인 개체만 포함한다.
/// 글자 축 API와 달리 개체 직전·직후가 서로 다른 경계다.
fn logical_cell_boundary(
    paragraph: &Paragraph,
    from: usize,
    to: usize,
) -> Result<(usize, usize, Vec<usize>), HwpError> {
    let logical_length = logical_paragraph_length(paragraph);
    if from > to || to > logical_length {
        return Err(HwpError::RenderError("셀 캐럿 범위 초과".into()));
    }
    let (start, after_start) = logical_to_text_offset(paragraph, from);
    let (end, after_end) = logical_to_text_offset(paragraph, to);
    let positions = paragraph.logical_control_positions();
    let text_positions = paragraph.control_text_positions();
    let controls: Vec<_> = paragraph
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            if control.is_logical_inline() {
                return (from..to).contains(&positions[index]).then_some(index);
            }
            // 떠 있는 표·그림은 캐럿 칸 없이 글자 위치에 연결된다.
            // 글자 구간을 선택할 때 기존 셀 범위 소속을 보존한다.
            let at = text_positions[index];
            (start < end
                && matches!(control, Control::Table(_) | Control::Picture(_))
                && (at > start || (at == start && !after_start))
                && (at < end || (at == end && (after_end || to == logical_length))))
                .then_some(index)
        })
        .collect();
    // 개체를 포함하는 필드·범위 표지는 기존 셀 삭제 계약처럼 변경 전에 거절한다.
    if !controls.is_empty()
        && (!paragraph.range_tags.is_empty()
            || !paragraph.markpen_marks.is_empty()
            || !paragraph.field_ranges.is_empty()
            || !paragraph.orphan_field_ends.is_empty()
            || paragraph
                .controls
                .iter()
                .any(|control| matches!(control, Control::Field(_))))
    {
        return Err(HwpError::RenderError(
            "필드 또는 범위 표지가 있는 셀의 개체 경계 삭제는 아직 지원하지 않습니다".into(),
        ));
    }
    Ok((start, end, controls))
}

fn delete_logical_cell_boundary(
    paragraph: &mut Paragraph,
    (start, end, controls): (usize, usize, Vec<usize>),
) {
    for index in controls.into_iter().rev() {
        paragraph.remove_control(index);
    }
    crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
        paragraph,
        start,
        end - start,
    );
}

fn delete_cell_range_logical(
    paragraphs: &mut Vec<Paragraph>,
    start_para: usize,
    start_offset: usize,
    end_para: usize,
    end_offset: usize,
) -> Result<bool, HwpError> {
    if start_para > end_para || (start_para == end_para && start_offset > end_offset) {
        return Err(HwpError::RenderError(
            "시작 위치가 끝 위치보다 뒤에 있습니다".into(),
        ));
    }
    let first = paragraphs
        .get(start_para)
        .ok_or_else(|| HwpError::RenderError("시작 셀 문단 범위 초과".into()))?;
    let last = paragraphs
        .get(end_para)
        .ok_or_else(|| HwpError::RenderError("끝 셀 문단 범위 초과".into()))?;
    if [first, last].iter().all(|p| {
        p.controls
            .iter()
            .all(|control| !control.is_logical_inline())
    }) {
        return delete_cell_range(paragraphs, start_para, start_offset, end_para, end_offset);
    }
    let first_end = if start_para == end_para {
        end_offset
    } else {
        logical_paragraph_length(first)
    };
    let first_boundary = logical_cell_boundary(first, start_offset, first_end)?;
    if start_para == end_para {
        if start_offset == end_offset {
            return Ok(false);
        }
        delete_logical_cell_boundary(&mut paragraphs[start_para], first_boundary);
    } else {
        // 양쪽 경계가 유효한지 모두 확인한 뒤 변경한다.
        let last_boundary = logical_cell_boundary(last, 0, end_offset)?;
        delete_logical_cell_boundary(&mut paragraphs[end_para], last_boundary);
        paragraphs.drain(start_para + 1..end_para);
        delete_logical_cell_boundary(&mut paragraphs[start_para], first_boundary);
        let next = paragraphs.remove(start_para + 1);
        paragraphs[start_para].merge_from(&next);
    }
    Ok(true)
}

pub(super) fn cell_vpos_resets(previous: &Paragraph, current: &Paragraph) -> bool {
    if let Some(reset) = current.cell_vpos_reset {
        return reset;
    }
    match (previous.line_segs.first(), current.line_segs.first()) {
        (Some(previous), Some(current)) => {
            current.vertical_pos < previous.vertical_pos
                && current.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        }
        _ => false,
    }
}

/// 개체 캡션 글을 캡션 글 폭(`Caption::text_width`)으로 다시 줄 나눈다. 한컴 12.30은 캡션
/// 크기·위치·'여백 부분까지 너비 확대'나 개체 폭을 바꾸면 캡션 글을 새 폭으로 다시 줄바꿈하고
/// 그 폭을 캡션 글 최대 폭(lastWidth)으로 저장한다.
pub(crate) fn reflow_caption_to_width(
    caption: &mut crate::model::shape::Caption,
    width_hu: u32,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    caption.max_width = width_hu;
    let width_px = crate::renderer::hwpunit_to_px(width_hu as i32, dpi);
    for para in &mut caption.paragraphs {
        let style = styles.para_styles.get(para.para_shape_id as usize);
        reflow_line_segs(
            para,
            ParagraphBox::content_for_style(width_px, style, dpi),
            styles,
            dpi,
        );
    }
    recalculate_cell_paragraph_vpos(
        &mut caption.paragraphs,
        0,
        None,
        styles,
        dpi,
        is_hwp3_variant,
    );
}

pub(super) fn recalculate_cell_paragraph_vpos(
    paragraphs: &mut [Paragraph],
    start_para: usize,
    ignore_reset_at: Option<usize>,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    if paragraphs.is_empty() || start_para >= paragraphs.len() {
        return;
    }

    // RowBreak 거대 셀은 후속 문단 vpos를 뒤로 되돌려 다음 조각의 로컬 원점을
    // 표현하기도 한다. 그 경계까지 선형 편집 결과를 연결하되, 경계 이후 저장
    // 좌표는 페이지 분할 신호이므로 이동하지 않는다.
    // [Task #2299] 합성 seg(TAG_IMPLEMENTATION_PROPERTY, #1811)의 vpos=0 은 배치 전
    // placeholder 이지 분할 신호가 아니다 — 섹션 recalc 와 동일하게 정지 대상에서
    // 제외한다 (로드가 합성한 중간-셀 문단에서 가짜 정지 → 꼬리 미갱신 방지).
    let fragment_start = (1..=start_para)
        .rev()
        .find(|&idx| paragraphs[idx].cell_vpos_reset == Some(true))
        .unwrap_or(0);
    let stop_para = paragraphs
        .windows(2)
        .enumerate()
        .skip(start_para)
        .find_map(|(idx, pair)| {
            let reset_para = idx + 1;
            let is_inserted_paragraph = ignore_reset_at == Some(reset_para);
            (cell_vpos_resets(&pair[0], &pair[1]) && !is_inserted_paragraph).then_some(reset_para)
        })
        .unwrap_or(paragraphs.len());

    apply_cell_vpos_ladder(
        &mut paragraphs[fragment_start..stop_para],
        start_para - fragment_start,
        stop_para - fragment_start,
        styles,
        dpi,
        is_hwp3_variant,
    );
}

/// Shared line/object flow end used when publishing a cell vpos ladder.
fn cell_paragraph_flow_end(para: &Paragraph, dpi: f64) -> Option<i32> {
    let first = para.line_segs.first()?;
    let last = para.line_segs.last()?;
    let line_end = last
        .vertical_pos
        .saturating_add(last.line_height)
        .saturating_add(last.line_spacing);
    let picture_end = crate::renderer::float_placement::reflow_picture_host_advance(para, dpi)
        .map(|advance| {
            first
                .vertical_pos
                .saturating_add(crate::renderer::px_to_hwpunit(advance, dpi))
        })
        .unwrap_or(line_end);
    Some(line_end.max(picture_end))
}

/// [#4138] `[start_para, stop_para)` 구간의 셀 문단 vpos 사다리를 문단 간격·줄간격
/// 계산으로 재배치한다. `recalculate_cell_paragraph_vpos` 의 적용 루프를 분리한 것으로,
/// 호출자가 정지 지점(stop_para)을 결정한다 — 텍스트 편집 경로는 RowBreak 조각 경계를
/// 존중해 그 앞에서 멈추고, 셀 폭 변경 후 전체 재래핑 경로는 저장 경계 자체가 옛 폭
/// 기준이므로 끝까지 재배치한다.
fn apply_cell_vpos_ladder(
    paragraphs: &mut [Paragraph],
    start_para: usize,
    stop_para: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    if paragraphs.is_empty() || start_para >= paragraphs.len() {
        return;
    }

    let boundary_gaps: Vec<i32> = paragraphs
        .windows(2)
        .map(|pair| {
            let spacing_after = styles
                .para_styles
                .get(pair[0].para_shape_id as usize)
                .map(|style| style.spacing_after)
                .unwrap_or(0.0);
            let spacing_before = styles
                .para_styles
                .get(pair[1].para_shape_id as usize)
                .map(|style| style.spacing_before)
                .unwrap_or(0.0);
            let spacing_before =
                crate::renderer::hwp3_variant_flow_spacing_before(spacing_before, is_hwp3_variant);
            crate::renderer::px_to_hwpunit(spacing_after + spacing_before, dpi)
        })
        .collect();

    let mut next_vpos = if start_para > 0 {
        let previous = &paragraphs[start_para - 1];
        cell_paragraph_flow_end(previous, dpi)
            .map(|end| end.saturating_add(boundary_gaps[start_para - 1]))
            .unwrap_or(0)
    } else {
        paragraphs[0]
            .line_segs
            .first()
            .map(|seg| seg.vertical_pos)
            .unwrap_or(0)
    };

    for para_idx in start_para..stop_para {
        let para = &mut paragraphs[para_idx];
        if let Some(first_vpos) = para.line_segs.first().map(|seg| seg.vertical_pos) {
            let delta = next_vpos - first_vpos;
            for seg in &mut para.line_segs {
                seg.vertical_pos += delta;
            }
            if let Some(end) = cell_paragraph_flow_end(para, dpi) {
                next_vpos = end;
            }
        }
        if let Some(gap) = boundary_gaps.get(para_idx) {
            next_vpos += gap;
        }
    }
}

fn shift_paragraph_vpos_origin(para: &mut Paragraph, target_vpos: i32) {
    let Some(current_vpos) = para.line_segs.first().map(|seg| seg.vertical_pos) else {
        return;
    };
    let delta = target_vpos - current_vpos;
    for seg in &mut para.line_segs {
        seg.vertical_pos += delta;
    }
}

/// [Issue #2214] 문단 첫 줄을 원점으로 한 상대 flow advance.
/// line count가 아니라 후속 문단의 배치 위치를 실제로 바꾸는 높이 신호다.
fn relative_paragraph_flow_advance(paragraph: &Paragraph) -> Option<i64> {
    let first = paragraph.line_segs.first()?;
    let last = paragraph.line_segs.last()?;
    Some(
        i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing)
            - i64::from(first.vertical_pos),
    )
}

/// 다시 짜기 전 칸 문단의 흐름. 높이가 달라진 문단의 뒤만 다시 잇는 기준이다.
#[derive(Clone, Copy)]
pub(super) struct StoredCellFlow {
    /// 저장 위치가 되돌아가 다음 쪽 조각이 시작되는 문단인가.
    starts_fragment: bool,
    advance: Option<i64>,
}

pub(super) fn stored_cell_flow(paragraphs: &[Paragraph]) -> Vec<StoredCellFlow> {
    paragraphs
        .iter()
        .enumerate()
        .map(|(index, paragraph)| StoredCellFlow {
            starts_fragment: index > 0 && cell_vpos_resets(&paragraphs[index - 1], paragraph),
            advance: relative_paragraph_flow_advance(paragraph),
        })
        .collect()
}

/// 칸 문단을 모두 다시 짠 뒤, 흐름 높이가 달라진 문단의 다음 문단부터 위치를 잇는다.
///
/// 문단별 재조판은 저장된 시작 위치를 지키므로 줄 수가 바뀌면 뒤 문단과 겹치거나 사이가
/// 빈다. 높이가 모두 같으면 떠 있는 개체나 안쪽 표가 벌린 저장 간격을 건드리지 않는다.
/// 조각의 첫 위치는 쪽 나눔 신호이므로 조각마다 따로 잇는다.
pub(super) fn relink_reflowed_cell(
    paragraphs: &mut [Paragraph],
    stored: &[StoredCellFlow],
    styles: &ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    let mut start = 0;
    while start < stored.len() {
        let stop = (start + 1..stored.len())
            .find(|&index| stored[index].starts_fragment)
            .unwrap_or(stored.len());
        let changed = (start..stop).find(|&index| {
            relative_paragraph_flow_advance(&paragraphs[index]) != stored[index].advance
        });
        if let Some(changed) = changed {
            // 줄이 있던 문단의 시작 위치는 그대로다. 줄이 없던 문단은 이번에 처음 자리를 받는다.
            let first = changed + usize::from(stored[changed].advance.is_some());
            apply_cell_vpos_ladder(
                &mut paragraphs[start..stop],
                first - start,
                stop - start,
                styles,
                dpi,
                is_hwp3_variant,
            );
        }
        start = stop;
    }
}

/// focused page-tree patch가 사용하는 LineSeg identity가 동일한지 확인한다.
///
/// HWPX suffix edit은 저장 prefix를 보존할 수 있어도 마지막 줄의 `text_start`만 이동할
/// 수 있다. 줄 수·높이는 그대로라 `cellFlowChanged=false`가 맞지만 cache patch에는 같은
/// line signature가 필요하다 (#3137). 첫 HWPX edit의 metric/tag 정규화는 full reflow
/// fallback이므로 이 helper에서는 start 외의 identity만 비교한다.
fn line_seg_metrics_match_ignoring_text_start(left: &LineSeg, right: &LineSeg) -> bool {
    left.vertical_pos == right.vertical_pos
        && left.line_height == right.line_height
        && left.text_height == right.text_height
        && left.baseline_distance == right.baseline_distance
        && left.line_spacing == right.line_spacing
        && left.column_start == right.column_start
        && left.segment_width == right.segment_width
        && left.tag == right.tag
}

/// [#3137] focused geometry/page patch가 허용되는 실제 flat table cell인지 확인한다.
///
/// 공용 cell edit API는 표 캡션, 글상자, 그림 캡션도 다루지만 Stage 3/4 fast path의
/// page-tree identity와 layout cache 계약은 일반 `Control::Table` cell에만 성립한다.
fn is_focused_table_cell_target(
    document: &Document,
    section_idx: usize,
    parent_para_idx: usize,
    control_idx: usize,
    cell_idx: usize,
    cell_para_idx: usize,
) -> bool {
    if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL {
        return false;
    }
    document
        .sections
        .get(section_idx)
        .and_then(|section| section.paragraphs.get(parent_para_idx))
        .and_then(|paragraph| paragraph.controls.get(control_idx))
        .and_then(|control| match control {
            Control::Table(table) => table.cells.get(cell_idx),
            _ => None,
        })
        .and_then(|cell| cell.paragraphs.get(cell_para_idx))
        .is_some()
}

/// [#3137] page-tree를 다시 만들지 않고 재사용할 수 있는 focused caret의 문단 로컬 기하.
///
/// absolute page/cell 원점은 Studio가 직전 exact rect에서 보존한다. 여기서는 편집 전후가
/// 같은 visual line이라는 것을 보수적으로 확인하고, 그 line 안의 caret x만 계산한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FocusedLineSignature {
    text_start: u32,
    vertical_pos: i32,
    line_height: i32,
    text_height: i32,
    baseline_distance: i32,
    line_spacing: i32,
    column_start: i32,
    segment_width: i32,
    tag: u32,
}

impl From<&crate::model::paragraph::LineSeg> for FocusedLineSignature {
    fn from(line: &crate::model::paragraph::LineSeg) -> Self {
        Self {
            text_start: line.text_start,
            vertical_pos: line.vertical_pos,
            line_height: line.line_height,
            text_height: line.text_height,
            baseline_distance: line.baseline_distance,
            line_spacing: line.line_spacing,
            column_start: line.column_start,
            segment_width: line.segment_width,
            tag: line.tag,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct FocusedCursorLocalGeometry {
    line_index: usize,
    line_start: usize,
    line_signature: FocusedLineSignature,
    x: f64,
}

fn focused_cursor_local_geometry(
    paragraph: &Paragraph,
    char_offset: usize,
    styles: &ResolvedStyleSet,
) -> Option<FocusedCursorLocalGeometry> {
    use crate::renderer::layout::compute_char_positions;

    // Studio cell cursor offset과 이 native edit 경로의 char 인덱스가 일치하는 BMP 문단만
    // 대상으로 한다. 복합 인라인 컨트롤/강제 줄바꿈/탭은 page-tree exact 경로가 담당한다.
    if paragraph.text.chars().count() != paragraph.text.encode_utf16().count()
        || !paragraph.controls.is_empty()
        || paragraph
            .text
            .chars()
            .any(|ch| matches!(ch, '\r' | '\n' | '\t'))
    {
        return None;
    }

    let text_len = paragraph.text.chars().count();
    if char_offset > text_len {
        return None;
    }

    let composed = crate::renderer::composer::compose_paragraph_in_context(paragraph, styles);
    let line_index = composed
        .lines
        .iter()
        .rposition(|line| char_offset >= line.char_start)?;
    let line = composed.lines.get(line_index)?;
    let line_end = composed
        .lines
        .get(line_index + 1)
        .map(|next| next.char_start)
        .unwrap_or(text_len);
    if char_offset > line_end {
        return None;
    }

    // Justify는 강제 줄바꿈이 아닌 마지막 줄에서만 Left와 같은 원점/spacing을 쓴다.
    // 그 외 정렬은 편집으로 line start 또는 분배 간격이 움직이므로 exact 경로에 남긴다.
    let alignment = styles
        .para_styles
        .get(paragraph.para_shape_id as usize)
        .map(|style| style.alignment)
        .unwrap_or(Alignment::Left);
    let stable_alignment = alignment == Alignment::Left
        || (alignment == Alignment::Justify
            && line_index + 1 == composed.lines.len()
            && !line.has_line_break);
    if !stable_alignment {
        return None;
    }

    let mut remaining = char_offset.saturating_sub(line.char_start);
    let mut x = 0.0;
    for run in &line.runs {
        // PUA 표시 확장, 글자겹침, 각주 마커와 기타 언어 shaping은 exact walker에 맡긴다.
        if run.display_text.is_some()
            || run.char_overlap.is_some()
            || run.footnote_marker.is_some()
            || !(run.lang_index <= 3 || run.lang_index == 5)
        {
            return None;
        }
        let run_len = run.text.chars().count();
        let style = run.text_style(styles);
        // Justify underflow의 음수 자간 보정은 line origin/spacing을 별도로 움직인다.
        // cached page run과 같은 위치임을 증명할 수 없으므로 보수적으로 제외한다.
        if alignment == Alignment::Justify && style.letter_spacing < -0.01 {
            return None;
        }
        // 등록 글꼴로 커닝하는 run은 커닝 전 폭과 그린 자리가 다르다. exact 경로에 맡긴다.
        let kerning_slot =
            crate::renderer::kerning::ExactFontSlot::new(run.char_style_id, run.lang_index);
        if style.kerning
            && styles
                .kerning_measurement_context
                .as_ref()
                .is_some_and(|context| {
                    context
                        .layout_session()
                        .source_handle(kerning_slot)
                        .is_some()
                })
        {
            return None;
        }
        let positions = compute_char_positions(&run.text, &style);
        if positions.len() != run_len + 1 {
            return None;
        }
        if remaining <= run_len {
            x += positions[remaining];
            if !x.is_finite() {
                return None;
            }
            return Some(FocusedCursorLocalGeometry {
                line_index,
                line_start: line.char_start,
                line_signature: paragraph.line_segs.get(line_index)?.into(),
                x,
            });
        }
        x += *positions.last()?;
        remaining -= run_len;
    }

    if remaining != 0 || !x.is_finite() {
        return None;
    }
    Some(FocusedCursorLocalGeometry {
        line_index,
        line_start: line.char_start,
        line_signature: paragraph.line_segs.get(line_index)?.into(),
        x,
    })
}

fn focused_cursor_delta_x(
    before: Option<FocusedCursorLocalGeometry>,
    after: Option<FocusedCursorLocalGeometry>,
) -> Option<f64> {
    let before = before?;
    let after = after?;
    if before.line_index != after.line_index
        || before.line_start != after.line_start
        || before.line_signature != after.line_signature
    {
        return None;
    }
    let delta = after.x - before.x;
    delta.is_finite().then_some(delta)
}

fn focused_cursor_geometry_json_suffix(
    focused_page_tree_patch: Option<&FocusedPageTreePatch>,
    base_revision: u64,
    revision: u64,
    source_char_offset: usize,
    target_char_offset: usize,
    delta_x: Option<f64>,
) -> String {
    // absolute origin은 검증된 cached TextLine patch와 한 revision으로 묶일 때만 권위가
    // 있다. patch 실패 뒤 geometry만 내보내면 stale page-tree 기준 caret가 게시된다.
    let (Some(patch), Some(delta_x)) = (focused_page_tree_patch, delta_x) else {
        return String::new();
    };
    let start = patch
        .start_rect_json
        .as_deref()
        .map(|rect| format!(",\"startRect\":{rect}"))
        .unwrap_or_default();
    format!(
        ",\"focusedCursorGeometry\":{{\"baseRevision\":{},\"revision\":{},\"sourceCharOffset\":{},\"targetCharOffset\":{},\"deltaX\":{}{start}}}",
        base_revision, revision, source_char_offset, target_char_offset, delta_x
    )
}

fn focused_page_tree_patch_json_suffix(patch: Option<&FocusedPageTreePatch>) -> String {
    let Some(patch) = patch else {
        return String::new();
    };
    let rect = patch.dirty_rect;
    format!(
        ",\"focusedPagePatch\":{{\"pageIndex\":{},\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
        patch.page_index, rect.x, rect.y, rect.width, rect.height
    )
}

fn mix_structure_fingerprint(hash: &mut u64, value: usize) {
    for byte in value.to_le_bytes() {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

fn control_structure_tag(control: &Control) -> usize {
    match control {
        Control::SectionDef(_) => 1,
        Control::ColumnDef(_) => 2,
        Control::Table(_) => 3,
        Control::Shape(_) => 4,
        Control::Picture(_) => 5,
        Control::Header(_) => 6,
        Control::Footer(_) => 7,
        Control::Footnote(_) => 8,
        Control::Endnote(_) => 9,
        Control::AutoNumber(_) => 10,
        Control::NewNumber(_) => 11,
        Control::PageNumberPos(_) => 12,
        Control::Bookmark(_) => 13,
        Control::IndexMark(_) => 23,
        Control::PageNumCtrl(_) => 24,
        Control::Hyperlink(_) => 14,
        Control::Ruby(_) => 15,
        Control::CharOverlap(_) => 16,
        Control::PageHide(_) => 17,
        Control::HiddenComment(_) => 18,
        Control::Equation(_) => 19,
        Control::Field(_) => 20,
        Control::Form(_) => 21,
        Control::Unknown(_) => 22,
    }
}

fn mix_table_structure_fingerprint(hash: &mut u64, table: &crate::model::table::Table) {
    mix_structure_fingerprint(hash, table.row_count as usize);
    mix_structure_fingerprint(hash, table.col_count as usize);
    mix_structure_fingerprint(hash, table.cells.len());
    for cell in &table.cells {
        mix_structure_fingerprint(hash, cell.row as usize);
        mix_structure_fingerprint(hash, cell.col as usize);
        mix_structure_fingerprint(hash, cell.row_span as usize);
        mix_structure_fingerprint(hash, cell.col_span as usize);
        mix_structure_fingerprint(hash, cell.paragraphs.len());
        for paragraph in &cell.paragraphs {
            mix_structure_fingerprint(hash, paragraph.controls.len());
            for control in &paragraph.controls {
                mix_structure_fingerprint(hash, control_structure_tag(control));
                if let Control::Table(nested) = control {
                    mix_table_structure_fingerprint(hash, nested);
                }
            }
        }
    }
}

fn table_structure_fingerprint(table: &crate::model::table::Table) -> u64 {
    // 고정 FNV-1a 조합으로 row/column/span뿐 아니라 셀 문단과 control 구조도 묶는다.
    // Stage B fast path는 text-only edit만 허용하므로 구조가 달라지면 반드시 fallback한다.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    mix_table_structure_fingerprint(&mut hash, table);
    hash
}

fn target_table_first_global_page(
    core: &DocumentCore,
    section_index: usize,
    para_index: usize,
    control_index: usize,
) -> Option<u32> {
    let mut global_page = 0_u32;
    for (result_section, result) in core.pagination.iter().enumerate() {
        for page in &result.pages {
            if result_section == section_index
                && page.column_contents.iter().any(|column| {
                    column.items.iter().any(|item| {
                        matches!(
                            item,
                            PageItem::Table {
                                para_index: item_para,
                                control_index: item_control,
                            }
                                | PageItem::PartialTable {
                                    para_index: item_para,
                                    control_index: item_control,
                                    ..
                            } if *item_para == para_index && *item_control == control_index
                        )
                    })
                })
            {
                return Some(global_page);
            }
            global_page = global_page.saturating_add(1);
        }
    }
    None
}

/// Decide whether a Picture band needs another projection after pagination.
///
/// `None` means that the column which supplied the latest band projection
/// still owns its host. `Some` supplies the newly observed column for one
/// bounded re-projection. A changed column after that budget is exhausted
/// cannot be published: its LineSegs were made for a different width.
fn next_picture_band_column(
    host_index: usize,
    projected_column: u16,
    observed_column: u16,
    reprojections_remaining: usize,
) -> Result<Option<u16>, HwpError> {
    if observed_column == projected_column {
        return Ok(None);
    }
    if reprojections_remaining > 0 {
        return Ok(Some(observed_column));
    }

    Err(HwpError::RenderError(format!(
        "그림 배치 영역({}..)의 단 배치가 수렴하지 않습니다",
        host_index
    )))
}

/// 칸 문단의 글을 고친 뒤 줄을 다시 나눌 자리.
#[derive(Clone, Copy)]
struct CellRefill {
    /// 이 글자가 든 줄부터 다시 나눈다. 앞줄은 저장된 그대로 둔다.
    from: usize,
    /// 마지막 저장 줄 안에서만 고친다. 앞줄의 경계가 옮겨 갈 까닭이 없어 저장 줄을 되살려도 된다.
    in_last_line: bool,
}

impl CellRefill {
    /// `char_offset`부터 `delete_count`글자를 지우거나 바꾸기 전의 문단에서 정한다.
    ///
    /// - 지우는 범위에 줄의 시작이 들면, 그 줄이 지운 자리에서 시작하는 것으로 남아 앞줄의 남은 폭을 채우지 않는다.
    ///   지운 자리가 든 줄부터 다시 나눈다.
    /// - 둘째 줄부터 줄의 첫 낱말에서 지우면, 짧아진 낱말이 앞줄에 들어갈 수 있다. 앞줄부터 다시 나눈다.
    fn before_edit(para: &Paragraph, char_offset: usize, delete_count: usize) -> Self {
        let offsets = &para.char_offsets;
        let utf16 = |at: usize| offsets.get(at).copied().unwrap_or(u32::MAX);
        let line_starts = || para.line_segs.iter().map(|line| line.text_start);
        let start = utf16(char_offset);
        let moved_from = |from: usize| Self {
            from,
            in_last_line: false,
        };
        if delete_count > 0 && start != u32::MAX {
            let line = line_starts().filter(|&at| at <= start).max().unwrap_or(0);
            let line_char = offsets.partition_point(|&at| at < line);
            let in_first_word = para
                .text
                .chars()
                .take(char_offset)
                .skip(line_char)
                .all(|ch| !ch.is_whitespace());
            if line > 0 && in_first_word {
                return moved_from(line_char.saturating_sub(1));
            }
            let end = utf16(char_offset.saturating_add(delete_count));
            if line_starts().any(|at| start < at && at <= end) {
                return moved_from(char_offset.saturating_sub(1));
            }
        }
        Self {
            from: char_offset,
            in_last_line: para
                .line_segs
                .last()
                .is_none_or(|line| line.text_start <= start),
        }
    }
}

/// Each piece must contain both ends of any field it carries. Only fields whose
/// native representations travel with the paragraph are eligible.
pub(super) fn validate_paragraph_move_group(
    paragraphs: &[Paragraph],
    leading: Option<usize>,
) -> Result<(), HwpError> {
    use crate::model::paragraph::ColumnBreakType;
    use std::collections::HashSet;

    let invalid_field =
        || HwpError::RenderError("이동 경계를 넘거나 참조가 불분명한 필드입니다.".to_string());
    let mut open_fields = HashSet::new();
    for (i, para) in paragraphs.iter().enumerate() {
        let header = leading.filter(|_| i == 0);
        if header.is_none()
            && (matches!(
                para.column_type,
                ColumnBreakType::Section | ColumnBreakType::MultiColumn
            ) || para.raw_break_type & 3 != 0)
        {
            return Err(HwpError::RenderError(
                "구역 또는 다단 정의는 이동할 수 없습니다.".to_string(),
            ));
        }
        // End markers here close a field opened in a strictly earlier paragraph.
        for end in &para.orphan_field_ends {
            if !open_fields.remove(&end.begin_id_ref) {
                return Err(invalid_field());
            }
        }
        for (index, control) in para.controls.iter().enumerate().skip(header.unwrap_or(0)) {
            match control {
                Control::Table(_)
                | Control::Shape(_)
                | Control::Picture(_)
                | Control::Equation(_)
                | Control::Form(_)
                | Control::Hyperlink(_)
                | Control::IndexMark(_)
                | Control::HiddenComment(_)
                | Control::Ruby(_)
                | Control::CharOverlap(_)
                | Control::Bookmark(_)
                | Control::Footnote(_)
                | Control::Endnote(_) => {}
                Control::Field(field) => {
                    if !para.field_ranges.iter().any(|r| r.control_idx == index)
                        && (field.field_id == 0 || !open_fields.insert(field.field_id))
                    {
                        return Err(invalid_field());
                    }
                }
                _ => {
                    return Err(HwpError::RenderError(
                        "지원하지 않는 개체가 이동 범위에 있습니다.".to_string(),
                    ))
                }
            }
        }
    }
    if !open_fields.is_empty() {
        return Err(invalid_field());
    }
    Ok(())
}

impl DocumentCore {
    /// Return the completed Picture band which currently owns a body
    /// paragraph, together with the host's physical column width.
    pub(crate) fn picture_band_owning_body_paragraph(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Option<(usize, std::ops::Range<usize>, f64, (f64, f64))> {
        let section = self.document.sections.get(section_idx)?;
        let host_index = (0..=para_idx).rev().find(|&index| {
            section.paragraphs[index]
                .controls
                .iter()
                .any(control_owns_body_band)
        })?;
        let column_def = Self::find_column_def_for_paragraph(&section.paragraphs, host_index);
        let layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, self.dpi);
        let column_index = self
            .para_column_map
            .get(section_idx)
            .and_then(|columns| columns.get(host_index))
            .copied()
            .unwrap_or(0) as usize;
        let column_width = layout
            .column_areas
            .get(column_index)
            .or_else(|| layout.column_areas.first())
            .map(|area| area.width)
            .unwrap_or(layout.body_area.width);
        let band = layout_picture_band(
            &section.paragraphs,
            host_index,
            column_width,
            &self.styles,
            self.dpi,
            (layout.body_area.x, layout.body_area.y),
        )?;
        // Carries px, not HWPUNIT: the conversion belongs to `ParagraphBox`, so
        // that one paragraph gets one box however it is reached.
        band.paragraph_range.contains(&para_idx).then_some((
            host_index,
            band.paragraph_range,
            column_width,
            (layout.body_area.x, layout.body_area.y),
        ))
    }

    /// Apply one body-paragraph mutation through its complete Picture band.
    ///
    /// A Picture-band edit can change page flow enough to move its host into
    /// another physical column. Stage that bounded re-projection sequence on
    /// a complete derived-state copy, then commit it only after every width
    /// accepts the band.
    pub(crate) fn apply_body_edit_through_picture_band<F>(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        edit: F,
    ) -> Result<bool, HwpError>
    where
        F: FnOnce(&mut Paragraph),
    {
        self.try_apply_body_edit_through_picture_band(section_idx, para_idx, |paragraph| {
            edit(paragraph);
            Ok(())
        })
    }

    fn try_apply_body_edit_through_picture_band<F>(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        edit: F,
    ) -> Result<bool, HwpError>
    where
        F: FnOnce(&mut Paragraph) -> Result<(), HwpError>,
    {
        // Keep the ordinary scalar path cheap: only build the full staging
        // core after the live state proves this paragraph belongs to a
        // supported Picture band.
        if self
            .picture_band_owning_body_paragraph(section_idx, para_idx)
            .is_none()
        {
            return Ok(false);
        }

        let mut staged = self.picture_band_edit_shadow();
        let Some((host_index, mut previous_column)) =
            staged.stage_body_edit_through_picture_band(section_idx, para_idx, edit)?
        else {
            return Ok(false);
        };

        let mut reprojections_remaining = 2;
        loop {
            let current_column = staged
                .para_column_map
                .get(section_idx)
                .and_then(|columns| columns.get(host_index))
                .copied()
                .unwrap_or(0);
            let Some(next_column) = next_picture_band_column(
                host_index,
                previous_column,
                current_column,
                reprojections_remaining,
            )?
            else {
                break;
            };

            staged
                .stage_body_edit_through_picture_band(section_idx, host_index, |_| Ok(()))?
                .ok_or_else(|| {
                    HwpError::RenderError(format!(
                        "그림 배치 영역({}..)을 새 단 너비로 다시 배치할 수 없습니다",
                        host_index
                    ))
                })?;
            previous_column = next_column;
            reprojections_remaining -= 1;
        }

        self.commit_picture_band_edit(section_idx, staged);
        Ok(true)
    }

    /// Build only the state needed to stage a Picture-band body edit.
    ///
    /// The current paragraph-to-column map is the source width for the first
    /// projection. The staging core always paginates privately so it can find
    /// a destination column even when the live caller is batching. Every
    /// section starts dirty, so that pass rebuilds instead of borrowing live
    /// pagination or measurement state.
    fn picture_band_edit_shadow(&self) -> DocumentCore {
        let mut staged = DocumentCore::new_empty();
        staged.document = self.document.clone();
        staged.styles = self.styles.clone();
        staged.font_environment = self.font_environment.clone();
        staged.composed = self.composed.clone();
        if let Some(live) = &self.viewport_layout {
            staged.viewport_layout = Some(crate::document_core::ViewportLayout {
                demand: live.demand,
                ..Default::default()
            });
        }
        staged.dpi = self.dpi;
        staged.respect_vpos_reset = self.respect_vpos_reset;
        staged.batch_mode = false;
        staged.para_column_map = self.para_column_map.clone();
        staged.dirty_sections = vec![true; staged.document.sections.len()];
        let text_reflowed_paths = self.text_reflowed_table_paths_for_snapshot();
        staged.restore_text_reflowed_tables_from_snapshot(&text_reflowed_paths);
        staged
    }

    /// Commit a completed Picture-band staging core to this document core.
    ///
    /// A normal body edit finishes pagination in the staging core, so its
    /// document section and every derived layout result cross this boundary
    /// together. Batch mode retains the existing deferred-pagination contract:
    /// only the edited section becomes dirty on the live core.
    fn commit_picture_band_edit(&mut self, section_idx: usize, mut staged: DocumentCore) {
        let text_reflowed_paths = staged.text_reflowed_table_paths_for_snapshot();
        self.document.sections[section_idx] = staged.document.sections.remove(section_idx);
        self.restore_text_reflowed_tables_from_snapshot(&text_reflowed_paths);

        if self.batch_mode {
            self.invalidate_page_tree_cache();
            self.composed[section_idx] = staged.composed.remove(section_idx);
            self.mark_section_dirty(section_idx);
            if section_idx < self.dirty_paragraphs.len() {
                self.dirty_paragraphs[section_idx] = None;
            }
            return;
        }

        self.viewport_layout = staged.viewport_layout.take();
        self.pagination = std::mem::take(&mut staged.pagination);
        self.composed = std::mem::take(&mut staged.composed);
        self.render_normalization = std::mem::take(&mut staged.render_normalization);
        self.measured_tables = std::mem::take(&mut staged.measured_tables);
        self.dirty_sections = std::mem::take(&mut staged.dirty_sections);
        self.measured_sections = std::mem::take(&mut staged.measured_sections);
        self.dirty_paragraphs = std::mem::take(&mut staged.dirty_paragraphs);
        self.para_column_map = std::mem::take(&mut staged.para_column_map);
        self.para_offset = std::mem::take(&mut staged.para_offset);
        self.pending_pagination_job = None;
        self.deferred_pagination_descriptor = None;
        self.invalidate_page_tree_cache();
    }

    /// Prepare a complete Picture-band projection in a staging core.
    ///
    /// The source paragraph list remains untouched while the edit, the fresh
    /// band projection, released rows, and downstream vertical positions are
    /// prepared on a shadow copy. Its section is recomposed and paginated only
    /// in that staging core; the caller owns the live commit.
    /// Returns the host and its pre-publication column when the target has a
    /// supported Picture-band owner.
    fn stage_body_edit_through_picture_band<F>(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        edit: F,
    ) -> Result<Option<(usize, u16)>, HwpError>
    where
        F: FnOnce(&mut Paragraph) -> Result<(), HwpError>,
    {
        let Some((host_index, old_range, column_width_px, paper_origin_px)) =
            self.picture_band_owning_body_paragraph(section_idx, para_idx)
        else {
            return Ok(None);
        };
        let pre_publication_column = self
            .para_column_map
            .get(section_idx)
            .and_then(|columns| columns.get(host_index))
            .copied()
            .unwrap_or(0);

        let section = &self.document.sections[section_idx];
        let stored_host_end =
            crate::renderer::composer::paragraph_flow_end(&section.paragraphs[host_index]);
        let mut staged_paragraphs = section.paragraphs.clone();
        edit(&mut staged_paragraphs[para_idx])?;

        let Some(new_band) = layout_picture_band(
            &staged_paragraphs,
            host_index,
            column_width_px,
            &self.styles,
            self.dpi,
            paper_origin_px,
        ) else {
            return Err(HwpError::RenderError(format!(
                "그림 배치 영역({}..)의 편집 결과를 완전한 줄 배치로 만들 수 없습니다",
                host_index
            )));
        };
        let new_range = new_band.paragraph_range.clone();
        if new_range.start != host_index || !new_range.contains(&para_idx) {
            return Err(HwpError::RenderError(format!(
                "그림 배치 영역({}..)이 편집 문단 {}을 포함하지 않습니다",
                host_index, para_idx
            )));
        }

        for (paragraph, (line_segs, space_metrics)) in staged_paragraphs[new_range.clone()]
            .iter_mut()
            .zip(new_band.line_segs.into_iter().zip(new_band.space_metrics))
        {
            paragraph.publish_float_band_rows(line_segs, space_metrics);
        }

        // When an edited paragraph clears the exclusion earlier than before,
        // its old band successors become ordinary full-width paragraphs again.
        // Reflow those successors on the shadow state before calculating the
        // downstream vertical ladder.
        for released_para_idx in new_range.end..old_range.end {
            let column_def =
                Self::find_column_def_for_paragraph(&staged_paragraphs, released_para_idx);
            let layout =
                PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, self.dpi);
            let column_index = self
                .para_column_map
                .get(section_idx)
                .and_then(|columns| columns.get(released_para_idx))
                .copied()
                .unwrap_or(0) as usize;
            let column_area = layout
                .column_areas
                .get(column_index)
                .or_else(|| layout.column_areas.first())
                .unwrap_or(&layout.body_area);
            let paragraph = &mut staged_paragraphs[released_para_idx];
            let para_style = self
                .styles
                .para_styles
                .get(paragraph.para_shape_id as usize);
            // 본문: 열 상자.
            reflow_line_segs(
                paragraph,
                ParagraphBox::body_for_style(column_area.width, para_style, self.dpi),
                &self.styles,
                self.dpi,
            );
        }

        let affected_end = old_range.end.max(new_range.end);
        crate::renderer::composer::recalculate_section_vpos(
            &mut staged_paragraphs,
            host_index,
            Some(host_index..affected_end),
            stored_host_end,
            &self.styles,
            self.dpi,
            self.document.layout_profile().hwp3_layout(),
        );

        // This staging core owns the section source and every changed LineSeg
        // together. The caller can expose it only after convergence succeeds.
        let text_reflowed_paths = self.text_reflowed_table_paths_for_snapshot();
        self.document.sections[section_idx].paragraphs = staged_paragraphs;
        self.restore_text_reflowed_tables_from_snapshot(&text_reflowed_paths);
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        Ok(Some((host_index, pre_publication_column)))
    }

    /// [#2424] resumable step 시작 전에 descriptor가 여전히 같은 text-only table edit을
    /// 가리키는지 좌표로 다시 조회한다. 불일치하면 shadow state를 commit하지 않고 기존
    /// full pagination으로 fallback해야 한다.
    pub(crate) fn deferred_pagination_target_status(
        &self,
        descriptor: &DeferredPaginationDescriptor,
    ) -> DeferredPaginationTargetStatus {
        if descriptor.revision != self.deferred_pagination_revision
            || self.deferred_pagination_descriptor.as_ref() != Some(descriptor)
        {
            return DeferredPaginationTargetStatus::Superseded;
        }

        let Some(section) = self.document.sections.get(descriptor.section_index) else {
            return DeferredPaginationTargetStatus::TargetMissing;
        };
        let Some(paragraph) = section.paragraphs.get(descriptor.para_index) else {
            return DeferredPaginationTargetStatus::TargetMissing;
        };
        let Some(Control::Table(table)) = paragraph.controls.get(descriptor.control_index) else {
            return DeferredPaginationTargetStatus::TargetMissing;
        };
        if table
            .cells
            .get(descriptor.cell_index)
            .and_then(|cell| cell.paragraphs.get(descriptor.cell_para_index))
            .is_none()
        {
            return DeferredPaginationTargetStatus::TargetMissing;
        }
        if table_structure_fingerprint(table) != descriptor.table_structure_fingerprint {
            return DeferredPaginationTargetStatus::StructureChanged;
        }
        DeferredPaginationTargetStatus::Current
    }
}

fn body_paragraph_flow_signature(paragraph: &Paragraph) -> (usize, Option<i64>) {
    (
        paragraph.line_segs.len(),
        relative_paragraph_flow_advance(paragraph),
    )
}

#[derive(Clone, Copy)]
struct SquareOleWrapChainForEnter {
    bottom_vpos: i32,
    column_start: i32,
    segment_width: i32,
}

/// 이 문단(셀이면 그 경로)에서 입력을 받는 누름틀의 컨트롤 번호.
pub(super) fn active_field_control(
    active_field: Option<&ActiveFieldInfo>,
    section_idx: usize,
    para_idx: usize,
    cell_path: Option<&[(usize, usize, usize)]>,
) -> Option<usize> {
    active_field
        .filter(|af| {
            af.section_idx == section_idx
                && af.para_idx == para_idx
                && match (&af.cell_path, cell_path) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.as_slice() == b,
                    _ => false,
                }
        })
        .map(|af| af.control_idx)
}

/// 삽입 뒤 캐럿을 셀 때 쓰는 시작 자리. 문단 끝을 넘는 위치를 받으면 글은 문단 끝에 들어가므로
/// 캐럿도 거기서 센다. 끝에 붙은 개체 뒤는 글자 수보다 크지만 올바른 자리라 그대로 둔다.
pub(super) fn insertion_caret_base(para: &Paragraph, char_offset: usize) -> usize {
    char_offset.min(super::super::helpers::navigable_text_len(para))
}

/// 글자를 지우고 넣는다. 누름틀 문단은 누름틀 경계와 다른 컨트롤의 원시 슬롯을 지킨다.
/// `after_inline_control` 이면 `char_offset` 자리 개체 뒤에 넣는다 (#7444).
/// 실제로 지운 글자 수를 돌려준다.
fn replace_paragraph_text(
    para: &mut Paragraph,
    char_offset: usize,
    delete_count: usize,
    text: &str,
    active: Option<usize>,
    after_inline_control: bool,
) -> usize {
    let replacement_end = char_offset + delete_count;
    let replaced_memos = para.memos_within(char_offset, replacement_end);
    // Preserve the opening slots on either side of the replacement. The
    // generic delete/insert path can leave a following link's opening slot
    // ahead of the new memo text even when the link range is correct.
    let replaces_memo_at_shared_boundary = !text.is_empty()
        && !replaced_memos.is_empty()
        && para.field_ranges.iter().any(|range| {
            range.start_char_idx == char_offset
                && replaced_memos.contains(&range.control_idx)
                && ((range.end_char_idx == replacement_end
                    && para.field_ranges.iter().any(|next| {
                        next.start_char_idx == replacement_end
                            && next.end_char_idx > replacement_end
                            && matches!(
                                para.controls.get(next.control_idx),
                                Some(Control::Field(field)) if field.field_type == FieldType::Hyperlink
                            )
                    }))
                    || para
                        .controls
                        .iter()
                        .take(range.control_idx)
                        .zip(para.control_text_positions())
                        .any(|(control, at)| at == char_offset && control.is_logical_inline()))
        });
    if !text.is_empty() && (has_clickhere_field_range(para) || replaces_memo_at_shared_boundary) {
        let deleted = para.replace_text_keeping_slots(
            char_offset,
            delete_count,
            text,
            active,
            after_inline_control,
        );
        para.invalidate_layout_inputs();
        return deleted;
    }
    let deleted = if delete_count > 0 {
        if text.is_empty() {
            crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
                para,
                char_offset,
                delete_count,
            )
        } else {
            para.delete_text_at_removing_owned_controls(char_offset, delete_count)
        }
    } else {
        0
    };
    let inserted_at = para.insert_text_at_caret(char_offset, text, after_inline_control);
    para.regrow_replaced_memos(&replaced_memos, inserted_at, text.chars().count());
    // 본문·셀·중첩 셀이 공유하는 실제 입력 편집 경계다. 줄 구성 자체나
    // Undo의 원본 메타 복원과 구분해, 옛 줄의 탭 전진을 다시 수용하지 않는다.
    if deleted > 0 || !text.is_empty() {
        para.invalidate_layout_inputs();
    }
    deleted
}

fn para_has_visible_text_for_enter(para: &Paragraph) -> bool {
    para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
}

fn is_empty_topbottom_table_anchor_for_enter(para: &Paragraph) -> bool {
    !para_has_visible_text_for_enter(para)
        && para.controls.iter().any(|ctrl| {
            matches!(
                ctrl,
                Control::Table(table)
                    if !table.common.treat_as_char
                        && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(table.common.vert_rel_to, VertRelTo::Para)
            )
        })
}

fn square_ole_anchor_wrap_chain_for_enter(para: &Paragraph) -> Option<SquareOleWrapChainForEnter> {
    if para_has_visible_text_for_enter(para) || !para.char_offsets.is_empty() {
        return None;
    }
    let line_seg = para.line_segs.first()?;
    if line_seg.column_start <= 0 || line_seg.segment_width <= 0 {
        return None;
    }

    para.controls.iter().find_map(|ctrl| {
        let Control::Shape(shape) = ctrl else {
            return None;
        };
        if !matches!(shape.as_ref(), ShapeObject::Ole(_))
            || shape.common().treat_as_char
            || !matches!(shape.common().text_wrap, TextWrap::Square)
        {
            return None;
        }

        let height = shape.common().height.min(i32::MAX as u32) as i32;
        if height <= 0 {
            return None;
        }
        Some(SquareOleWrapChainForEnter {
            bottom_vpos: line_seg.vertical_pos.saturating_add(height),
            column_start: line_seg.column_start,
            segment_width: line_seg.segment_width,
        })
    })
}

fn is_empty_stored_square_wrap_line_for_enter(para: &Paragraph) -> bool {
    !para_has_visible_text_for_enter(para)
        && para.char_offsets.is_empty()
        && para.controls.is_empty()
        && para
            .line_segs
            .first()
            .is_some_and(|seg| seg.column_start > 0 && seg.segment_width > 0)
}

fn is_contentless_empty_paragraph_for_merge(para: &Paragraph) -> bool {
    para.text.is_empty() && para.char_offsets.is_empty() && para.controls.is_empty()
}

fn has_same_stored_wrap_line(lhs: &Paragraph, rhs: &Paragraph) -> bool {
    match (lhs.line_segs.first(), rhs.line_segs.first()) {
        (Some(a), Some(b)) => {
            a.column_start == b.column_start && a.segment_width == b.segment_width
        }
        _ => false,
    }
}

fn square_ole_wrap_chain_for_enter(
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> Option<SquareOleWrapChainForEnter> {
    let anchor = paragraphs.get(para_idx)?;
    if let Some(chain) = square_ole_anchor_wrap_chain_for_enter(anchor) {
        return Some(chain);
    }
    if !is_empty_stored_square_wrap_line_for_enter(anchor) {
        return None;
    }

    let mut idx = para_idx;
    while idx > 0 {
        idx -= 1;
        let prev = paragraphs.get(idx)?;
        if let Some(chain) = square_ole_anchor_wrap_chain_for_enter(prev) {
            return (chain.column_start == anchor.line_segs[0].column_start
                && chain.segment_width == anchor.line_segs[0].segment_width)
                .then_some(chain);
        }
        if is_empty_stored_square_wrap_line_for_enter(prev)
            && has_same_stored_wrap_line(prev, anchor)
        {
            continue;
        }
        return None;
    }
    None
}

fn next_line_vpos_after_para_for_enter(para: &Paragraph) -> i32 {
    para.line_segs
        .last()
        .map(|seg| {
            seg.vertical_pos
                .saturating_add(seg.line_height)
                .saturating_add(seg.line_spacing)
        })
        .unwrap_or(0)
}

fn empty_paragraph_after_normal_flow(anchor: &Paragraph) -> Paragraph {
    let mut para = empty_paragraph_after_table_anchor(anchor);
    if let Some(seg) = para.line_segs.first_mut() {
        seg.column_start = 0;
        seg.segment_width = 0;
        seg.vertical_pos = 0;
    }
    para
}

fn empty_paragraph_after_table_anchor(anchor: &Paragraph) -> Paragraph {
    let mut para = Paragraph::new_empty_like(anchor);
    if let Some(seg) = para.line_segs.first_mut() {
        if let Some(anchor_seg) = anchor.line_segs.first() {
            seg.segment_width = anchor_seg.segment_width;
        }
    }
    let mut raw_header_extra = vec![0u8; 10];
    raw_header_extra[0..2].copy_from_slice(&1u16.to_le_bytes());
    raw_header_extra[4..6].copy_from_slice(&1u16.to_le_bytes());
    para.raw_header_extra = raw_header_extra;
    para.has_para_text = false;
    para
}

fn empty_paragraph_after_square_wrap_anchor(anchor: &Paragraph) -> Paragraph {
    let mut para = empty_paragraph_after_table_anchor(anchor);
    if let (Some(seg), Some(anchor_seg)) = (para.line_segs.first_mut(), anchor.line_segs.first()) {
        *seg = anchor_seg.clone();
        seg.text_start = 0;
        seg.vertical_pos = 0;
    }
    para
}

/// 경계에 친 글자를 필드 밖에 두어야 하는 필드(누름틀·계산식)가 있는 문단인가.
/// 한/글 12.30은 계산식 결과 3 뒤에 친 9를 필드 밖에 두어, 다시 계산하면 129가 되었다.
fn has_clickhere_field_range(para: &Paragraph) -> bool {
    para.field_ranges.iter().any(|fr| {
        matches!(
            para.controls.get(fr.control_idx),
            Some(Control::Field(field))
                if matches!(field.field_type, FieldType::ClickHere | FieldType::Formula)
        )
    })
}

/// 각주·미주·머리말·꼬리말 문단에 글을 넣는다. 누름틀이 있는 문단은 본문·셀처럼 그 자리의 활성 누름틀이,
/// 없으면 그 자리의 첫 빈 누름틀만 새 글자를 품는다. 같은 자리의 빈 누름틀이 모두 글을 품지 않는다.
/// 실제로 넣은 글자 자리를 돌려준다.
pub(super) fn insert_area_text(
    para: &mut Paragraph,
    char_offset: usize,
    text: &str,
    active: Option<usize>,
) -> usize {
    if text.is_empty() || !has_clickhere_field_range(para) {
        return para.insert_text_at(char_offset, text);
    }
    let inserted_at = char_offset.min(para.text.chars().count());
    para.replace_text_keeping_slots(inserted_at, 0, text, active, char_offset > inserted_at);
    para.invalidate_layout_inputs();
    inserted_at
}

/// 서식 글도 일반 입력과 같은 활성 누름틀·개체 앞뒤 소속으로 넣는다.
pub(super) fn insert_body_text_with_field_affinity(
    para: &mut Paragraph,
    active_field: Option<&ActiveFieldInfo>,
    section_idx: usize,
    para_idx: usize,
    char_offset: usize,
    logical: Option<usize>,
    source: &Paragraph,
) {
    let active = active_field_control(active_field, section_idx, para_idx, None);
    let inserted_at = char_offset.min(para.text.chars().count());
    let after =
        logical.is_some_and(|offset| super::super::helpers::logical_to_text_offset(para, offset).1);
    // A text offset and a before/after flag cannot address the gap between two objects.
    let next_control = logical.filter(|_| after).and_then(|offset| {
        para.controls
            .iter()
            .zip(para.logical_control_positions())
            .position(|(ctrl, slot)| slot == offset && ctrl.is_logical_inline())
    });
    if next_control.is_some() {
        para.replace_text_at_control_boundary(
            char_offset,
            0,
            &source.text,
            active,
            after,
            next_control,
        );
        para.invalidate_layout_inputs();
    } else {
        replace_paragraph_text(para, char_offset, 0, &source.text, active, after);
    }
    para.inherit_inserted_text_controls(source, inserted_at);
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LocalBodyTextEdit {
    ok: bool,
    char_offset: usize,
    pub(crate) document_pagination_pending: bool,
    flow_changed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) affected_page_index: Option<u32>,
}

/// Page numbering resets carry no glyph or separate line box. A single
/// unchanged reset on the same accepted line does not invalidate local editing.
fn plain_body_page_reset(para: &Paragraph) -> Option<Option<u16>> {
    match para.controls.as_slice() {
        [] => Some(None),
        controls
            if controls
                .iter()
                .all(|c| matches!(c, Control::Equation(eq) if eq.common.treat_as_char)) =>
        {
            Some(None)
        }
        [Control::SectionDef(_), Control::ColumnDef(_), Control::Header(_), Control::Endnote(_), Control::Equation(eq)]
            if eq.common.treat_as_char =>
        {
            Some(None)
        }
        [Control::NewNumber(number)]
            if number.number_type == crate::model::control::AutoNumberType::Page =>
        {
            Some(Some(number.number))
        }
        _ => None,
    }
}

/// The old single line and the first following line bound the effect of a
/// body edit. A changed profile can affect every page, even with equal rows.
struct BodyEditPage {
    page: u32,
    profile: crate::model::provenance::LayoutCompatibilityProfile,
    row: LineSeg,
    following: Option<(usize, i32)>,
    page_number_reset: Option<u16>,
}

impl BodyEditPage {
    fn unchanged_page(
        self,
        core: &DocumentCore,
        section_idx: usize,
        para_idx: usize,
    ) -> Option<u32> {
        let paragraphs = &core.document.sections[section_idx].paragraphs;
        let profile = core.effective_layout_profile();
        // 원본 raw_stream은 텍스트만 바꿔도 무효화된다. 줄과 후속 원점이
        // 그대로라는 증거가 있으면 첫 편집의 세션 표시만으로 다른 쪽을 다시 나누지 않는다.
        // 구역 첫 줄의 미주·수식은 HWP 첫 편집 때 원본 보존 정책이 바뀌어
        // 먼 쪽의 저장 경계까지 달라질 수 있다. 정책이 달라지면 재조판한다.
        let profile_unchanged = if matches!(
            paragraphs[para_idx].controls.first(),
            Some(Control::SectionDef(_) | Control::Equation(_))
        ) {
            self.profile == profile
        } else {
            self.profile.with_session_edited(profile.session_edited()) == profile
        };
        (profile_unchanged
            && plain_body_page_reset(&paragraphs[para_idx]) == Some(self.page_number_reset)
            && paragraphs[para_idx].line_segs.as_slice() == std::slice::from_ref(&self.row)
            && self.following.is_none_or(|(next, y)| {
                paragraphs[next]
                    .line_segs
                    .first()
                    .is_some_and(|row| row.vertical_pos == y)
            }))
        .then_some(self.page)
    }
}

/// Replace a range on the same logical axis used by caret geometry. Source
/// control identities, field references and their raw slots move together.
fn replace_paragraph_at_logical_boundary(
    paragraph: &mut Paragraph,
    from: usize,
    to: usize,
    text: &str,
    active: Option<usize>,
) -> Result<usize, HwpError> {
    if from > to || to > logical_paragraph_length(paragraph) {
        return Err(HwpError::RenderError(
            "inline text range is outside the paragraph".into(),
        ));
    }
    let start = logical_to_text_offset(paragraph, from).0;
    let end = logical_to_text_offset(paragraph, to).0;
    let affinity = from.saturating_sub(super::super::helpers::text_to_logical_offset(
        paragraph, start,
    ));
    let removed: Vec<usize> = paragraph
        .controls
        .iter()
        .zip(paragraph.logical_control_positions())
        .enumerate()
        .filter_map(|(index, (control, slot))| {
            (control.is_logical_inline() && (from..to).contains(&slot)).then_some(index)
        })
        .collect();
    let active = active.map(|index| {
        index.saturating_sub(removed.iter().filter(|&&removed| removed < index).count())
    });
    for &index in removed.iter().rev() {
        paragraph.remove_control(index);
    }
    let mut at_boundary: Vec<(usize, usize)> = paragraph
        .controls
        .iter()
        .zip(paragraph.logical_control_positions())
        .zip(paragraph.control_scalar_positions())
        .enumerate()
        .filter_map(|(index, ((control, logical), scalar))| {
            (control.is_logical_inline() && scalar == start).then_some((logical, index))
        })
        .collect();
    at_boundary.sort_unstable();
    let next_control = at_boundary.get(affinity).map(|(_, index)| *index);
    paragraph.replace_text_at_control_boundary(
        start,
        end - start,
        text,
        active,
        affinity > 0,
        next_control,
    );
    paragraph.invalidate_layout_inputs();
    Ok(end - start)
}

impl DocumentCore {
    pub fn replace_body_text_local_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        let result =
            self.replace_body_text_local(section_idx, para_idx, char_offset, delete_count, text)?;
        Ok(serde_json::to_string(&result).expect("serializable local text edit result"))
    }

    pub(crate) fn replace_body_text_local(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
    ) -> Result<LocalBodyTextEdit, HwpError> {
        self.replace_body_text_local_inner(
            section_idx,
            para_idx,
            char_offset,
            delete_count,
            text,
            None,
        )
    }

    /// 같은 글자 자리에 이웃한 인라인 개체까지 구분하는 논리 좌표로 바꾼다.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn replace_body_text_logical(
        &mut self,
        section: usize,
        paragraph: usize,
        from: usize,
        to: usize,
        text: &str,
    ) -> Result<LocalBodyTextEdit, HwpError> {
        let value = self
            .document
            .sections
            .get(section)
            .and_then(|section| section.paragraphs.get(paragraph))
            .ok_or_else(|| {
                HwpError::RenderError("inline text paragraph is outside the document".into())
            })?;
        if from > to || to > logical_paragraph_length(value) {
            return Err(HwpError::RenderError(
                "inline text range is outside the paragraph".into(),
            ));
        }
        let scalar = logical_to_text_offset(value, from).0;
        let count = logical_to_text_offset(value, to).0.saturating_sub(scalar);
        self.replace_body_text_local_inner(
            section,
            paragraph,
            scalar,
            count,
            text,
            Some((from, to)),
        )
    }

    fn replace_body_text_local_inner(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
        logical_boundary: Option<(usize, usize)>,
    ) -> Result<LocalBodyTextEdit, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }
        let new_chars_count = text.chars().count();
        // 논리 경계 편집은 문단을 다시 짜므로 길이와 탭·줄 바꿈을 가리지 않는다.
        if logical_boundary.is_none()
            && (delete_count > 8
                || new_chars_count > 8
                || text.chars().any(|ch| matches!(ch, '\r' | '\n' | '\t')))
        {
            return Err(HwpError::RenderError(
                "local 본문 편집은 줄바꿈·탭 없는 최대 8자만 지원합니다".to_string(),
            ));
        }

        let para = &section.paragraphs[para_idx];
        let inserted_at = insertion_caret_base(para, char_offset);
        let flow_before = body_paragraph_flow_signature(para);
        let local_page =
            self.page_for_plain_body_edit(section_idx, para_idx, char_offset, delete_count, text);
        let old_col = self
            .para_column_map
            .get(section_idx)
            .and_then(|map| map.get(para_idx))
            .copied()
            .unwrap_or(0);
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[para_idx],
        );
        let active = active_field_control(self.active_field.as_ref(), section_idx, para_idx, None);
        // Both paths must edit on the same logical control boundary. In a picture
        // band the edit is fallible and must succeed before the shadow is committed.
        let replace = |paragraph: &mut Paragraph| -> Result<usize, HwpError> {
            if let Some((from, to)) = logical_boundary {
                replace_paragraph_at_logical_boundary(paragraph, from, to, text, active)
            } else {
                Ok(replace_paragraph_text(
                    paragraph,
                    char_offset,
                    delete_count,
                    text,
                    active,
                    false,
                ))
            }
        };
        let mut deleted_count = 0;
        let band_changed = local_page.is_none()
            && self.try_apply_body_edit_through_picture_band(section_idx, para_idx, |para| {
                deleted_count = replace(para)?;
                Ok(())
            })?;
        let (flow_changed, affected_page_index) = if band_changed {
            (true, None)
        } else {
            deleted_count = replace(&mut self.document.sections[section_idx].paragraphs[para_idx])?;
            self.document.sections[section_idx].raw_stream = None;

            self.reflow_paragraph(section_idx, para_idx);
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos(
                &mut self.document.sections[section_idx].paragraphs,
                para_idx,
                None,
                stored_end_for_reset,
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );

            let flow_after = body_paragraph_flow_signature(
                &self.document.sections[section_idx].paragraphs[para_idx],
            );
            // 원고지 구역의 칸 배치는 렌더 정규화본에만 있어, 쪽 나눔을 미루면 칸 없이 그린다.
            // 원고지 문서는 작아 입력마다 다시 나눈다.
            let cell_grid_section = self.document.sections[section_idx]
                .section_def
                .cell_grid()
                .is_some();
            let flow_changed = flow_before != flow_after || cell_grid_section;
            let affected_page_index = local_page
                .filter(|_| !flow_changed)
                .and_then(|before| before.unchanged_page(self, section_idx, para_idx));
            if let Some(page) = affected_page_index {
                self.recompose_body_paragraph_on_page(section_idx, para_idx, page);
            } else {
                self.recompose_paragraph(section_idx, para_idx);
                if !self.batch_mode {
                    if flow_changed {
                        self.paginate();
                        for _ in 0..2 {
                            let new_col = self
                                .para_column_map
                                .get(section_idx)
                                .and_then(|map| map.get(para_idx))
                                .copied()
                                .unwrap_or(0);
                            if new_col == old_col {
                                break;
                            }
                            let stored_end_for_reset =
                                crate::renderer::composer::paragraph_flow_end(
                                    &self.document.sections[section_idx].paragraphs[para_idx],
                                );
                            self.reflow_paragraph(section_idx, para_idx);
                            crate::renderer::composer::recalculate_section_vpos(
                                &mut self.document.sections[section_idx].paragraphs,
                                para_idx,
                                None,
                                stored_end_for_reset,
                                &self.styles,
                                self.dpi,
                                doc_hwp3_layout,
                            );
                            self.recompose_paragraph(section_idx, para_idx);
                            self.paginate();
                        }
                    } else {
                        self.refresh_render_normalized_body_paragraph_after_edit(
                            section_idx,
                            para_idx,
                        );
                    }
                }
            }

            (flow_changed, affected_page_index)
        };

        let new_offset = inserted_at + new_chars_count;
        let para = &self.document.sections[section_idx].paragraphs[para_idx];
        let caret_utf16_pos = if new_offset < para.char_offsets.len() {
            para.char_offsets[new_offset]
        } else if !para.char_offsets.is_empty() {
            let last = para.char_offsets.len() - 1;
            let last_char = para.text.chars().nth(last);
            para.char_offsets[last]
                + last_char
                    .map(|ch| if (ch as u32) > 0xFFFF { 2 } else { 1 })
                    .unwrap_or(1)
        } else {
            (para.controls.len() as u32) * 8
        };
        self.stamp_caret(section_idx as u32, para_idx as u32, caret_utf16_pos);

        if deleted_count > 0 {
            self.event_log.push(DocumentEvent::TextDeleted {
                section: section_idx,
                para: para_idx,
                offset: char_offset,
                count: deleted_count,
            });
        }
        if new_chars_count > 0 {
            self.event_log.push(DocumentEvent::TextInserted {
                section: section_idx,
                para: para_idx,
                offset: inserted_at,
                len: new_chars_count,
            });
        }

        Ok(LocalBodyTextEdit {
            ok: true,
            char_offset: new_offset,
            document_pagination_pending: affected_page_index.is_none()
                && (self.batch_mode || !flow_changed),
            flow_changed,
            affected_page_index,
        })
    }

    fn page_for_plain_body_edit(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
    ) -> Option<BodyEditPage> {
        use crate::model::paragraph::ColumnBreakType;
        use crate::renderer::pagination::PageItem;

        let section = &self.document.sections[section_idx];
        let para = &section.paragraphs[para_idx];
        let rendered_paragraphs = self.section_render_paragraphs(section_idx);
        let rendered = rendered_paragraphs.get(para_idx)?;
        let page_number_reset = plain_body_page_reset(para)?;
        // #9663, #10385. 구역 첫 줄의 미주와 수식은 본문 문자 위치만 달라질 수 있다.
        // 이 경우에도 기존 쪽 소유, 줄 전체와 다음 문단의 원점을 함께 확인한다.
        let section_opening = matches!(para.controls.first(), Some(Control::SectionDef(_)));
        if section_opening {
            let positions = para.control_text_positions();
            // 첫 문자 앞 입력도 정의·머리말 뒤, 미주·수식 앞의 본문 안에서만 허용한다.
            // 첫 자리에 개체가 붙어 있으면 캐럿의 앞뒤 소속에 따라 결과가 달라진다.
            let ambiguous_start = char_offset == 0
                && !matches!(positions.as_slice(), [0, 0, 0, note, equation]
                    if *note > 0 && *equation > 0);
            if para_idx != 0
                || para.column_type != ColumnBreakType::Section
                || delete_count != 0
                || ambiguous_start
                || char_offset >= para.text.chars().count()
                || text.chars().any(|ch| !ch.is_alphanumeric())
                || positions.iter().skip(3).any(|&pos| pos < char_offset)
            {
                return None;
            }
        }
        // #9663. 글자처럼 배치한 수식만 있는 줄은 기존 글 뒤부터 첫 수식에
        // 닿기 전까지만 허용한다. 수식의 양쪽 소속과 삭제 경계는 다시 조판한다.
        let equation_line = matches!(para.controls.first(), Some(Control::Equation(_)));
        if equation_line
            && (delete_count != 0
                || !text.chars().all(char::is_alphanumeric)
                || para
                    .control_text_positions()
                    .iter()
                    .any(|&pos| pos <= char_offset))
        {
            return None;
        }
        let edit_end = char_offset.checked_add(delete_count)?;
        if page_number_reset.is_some()
            && para
                .control_text_positions()
                .iter()
                .any(|&position| (char_offset..=edit_end).contains(&position))
        {
            return None;
        }
        if self.batch_mode
            || self.dirty_sections.iter().any(|&dirty| dirty)
            || self.pending_pagination_job.is_some()
            || self.deferred_pagination_descriptor.is_some()
            || section.section_def.cell_grid().is_some()
            || self
                .effective_layout_profile()
                .legacy_hwp3_stored_geometry()
            || (!section_opening && para.column_type != ColumnBreakType::None)
            || para.line_segs.len() != 1
            || para.stored_text_partition_is_dirty()
            || !para.title_marks.is_empty()
            || !para.orphan_field_ends.is_empty()
            || para.layout_only_fill_lines != 0
            || para.hwpx_axis_shift != 0
            || (delete_count == 0 && text.is_empty())
            || (!section_opening
                && !para
                    .text
                    .chars()
                    .take(char_offset)
                    .any(|ch| !ch.is_whitespace()))
            || char_offset.checked_add(delete_count)? > para.char_offsets.len()
            || text.chars().any(char::is_control)
            || rendered.line_segs != para.line_segs
            || rendered.text != para.text
            || rendered.layout_object_projection
            || rendered.layout_float_band
            || rendered.layout_stored_first_origin.is_some()
            || rendered.layout_rebased_body_axis
            || rendered.source_line_seg_vertical_pos.is_some()
        {
            return None;
        }

        let pages = self.find_pages_for_paragraph(section_idx, para_idx).ok()?;
        let [page] = pages.as_slice() else {
            return None;
        };
        let page_start = self.pagination[..section_idx]
            .iter()
            .map(|result| result.pages.len())
            .sum::<usize>();
        let content = self.pagination[section_idx]
            .pages
            .get((*page as usize).checked_sub(page_start)?)?;
        let mut owners = content.column_contents.iter().flat_map(|column| {
            column
                .items
                .iter()
                .filter(move |item| item.para_index() == para_idx)
                .map(move |item| (column, item))
        });
        let (column, PageItem::FullParagraph { .. }) = owners.next()? else {
            return None;
        };
        let layout = column.zone_layout.as_ref().unwrap_or(&content.layout);
        let pagination = &self.pagination[section_idx];
        // 본문 뒤의 수식이 빠짐없이 같은 단을 한 번씩 차지해야 한다.
        if section_opening || equation_line {
            let first = if section_opening {
                para.controls.len() - 1
            } else {
                0
            };
            for equation in first..para.controls.len() {
                if !matches!(owners.next(), Some((shape_column, PageItem::Shape { control_index, .. }))
                    if std::ptr::eq(column, shape_column) && *control_index == equation)
                {
                    return None;
                }
            }
        }
        if owners.next().is_some()
            || column.endnote_flow
            || column.computed_paragraphs.contains_key(&para_idx)
            || column.host_compositions.contains_key(&para_idx)
            || column.wrap_anchors.contains_key(&para_idx)
            || column.page_band_flow_starts.contains_key(&para_idx)
            || column.inline_flow_plans.contains_key(&para_idx)
            || pagination.hidden_empty_paras.contains(&para_idx)
            || pagination.pre_emitted_host_paras.contains(&para_idx)
            || pagination
                .wrap_around_paras
                .iter()
                .any(|wrapped| wrapped.para_index == para_idx)
            || (!section_opening
                && !crate::renderer::typeset::TypesetEngine::plain_text_edit_keeps_heading_geometry(
                    rendered_paragraphs,
                    para_idx,
                    &column.items,
                    layout.body_area.height,
                    self.dpi,
                ))
        {
            return None;
        }
        let following = section.paragraphs[para_idx + 1..]
            .iter()
            .enumerate()
            .find_map(|(offset, p)| {
                p.line_segs
                    .first()
                    .map(|row| (para_idx + 1 + offset, row.vertical_pos))
            });
        Some(BodyEditPage {
            page: *page,
            profile: self.effective_layout_profile(),
            row: para.line_segs[0].clone(),
            following,
            page_number_reset,
        })
    }

    /// char index → 캐럿 utf16 위치 (문단 끝 이상이면 끝 위치). 편집 경로 스탬핑과
    /// `set_caret_position_native` 가 같은 계산을 공유한다 — reader
    /// (`utf16_pos_to_char_idx`, cursor_nav.rs) 의 대칭.
    fn caret_utf16_at(para: &Paragraph, char_idx: usize) -> u32 {
        if char_idx < para.char_offsets.len() {
            para.char_offsets[char_idx]
        } else if !para.char_offsets.is_empty() {
            let last = para.char_offsets.len() - 1;
            let last_char = para.text.chars().nth(last);
            para.char_offsets[last]
                + last_char
                    .map(|ch| if (ch as u32) > 0xFFFF { 2 } else { 1 })
                    .unwrap_or(1)
        } else {
            (para.controls.len() as u32) * 8
        }
    }

    /// [#4180] 문서 캐럿 메타데이터 스탬핑의 유일한 쓰기 지점 — doc_properties
    /// (재직렬화 경로)와 raw_stream(passthrough 경로) 양쪽에 반영한다.
    pub(crate) fn stamp_caret(&mut self, sec: u32, para: u32, caret_utf16: u32) {
        Self::stamp_document_caret(&mut self.document, sec, para, caret_utf16);
    }

    fn stamp_document_caret(
        document: &mut crate::model::document::Document,
        sec: u32,
        para: u32,
        caret_utf16: u32,
    ) {
        document.doc_properties.caret_list_id = sec;
        document.doc_properties.caret_para_id = para;
        document.doc_properties.caret_char_pos = caret_utf16;
        // DocInfo raw_stream 내 캐럿 위치만 surgical update (전체 재직렬화 방지)
        if let Some(ref mut raw) = document.doc_info.raw_stream {
            let _ = crate::serializer::doc_info::surgical_update_caret(raw, sec, para, caret_utf16);
        }
    }

    /// [#4180] 저장 직전 UI 캐럿 반영 (한컴 의미론: 저장 시점 캐럿).
    ///
    /// 편집별 스탬핑은 "마지막 본문 편집 위치"를 남겨 열기 캐럿이 엉뚱한 페이지로
    /// 복원됐다 — 저장 흐름이 이 함수로 현재 캐럿을 덮어쓴다. 범위 밖 위치는
    /// 무시한다 (저장을 막지 않는다).
    pub(crate) fn set_caret_position_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_idx: usize,
    ) {
        Self::set_document_caret_position(&mut self.document, section_idx, para_idx, char_idx);
    }

    /// Use the same scalar-to-UTF16/raw DocInfo contract on an export snapshot.
    /// The caller validates its address; legacy out-of-range behavior is retained.
    pub(crate) fn set_document_caret_position(
        document: &mut crate::model::document::Document,
        section_idx: usize,
        para_idx: usize,
        char_idx: usize,
    ) {
        let Some(para) = document
            .sections
            .get(section_idx)
            .and_then(|s| s.paragraphs.get(para_idx))
        else {
            return;
        };
        let caret_utf16 = Self::caret_utf16_at(para, char_idx);
        Self::stamp_document_caret(document, section_idx as u32, para_idx as u32, caret_utf16);
    }

    pub(crate) fn set_document_caret_with_affinity(
        document: &mut Document,
        section: usize,
        paragraph: usize,
        scalar: usize,
        affinity: u32,
    ) -> Result<(), HwpError> {
        let value = document
            .sections
            .get(section)
            .and_then(|section| section.paragraphs.get(paragraph))
            .ok_or_else(|| HwpError::RenderError("saved caret is outside the document".into()))?;
        let length = value.text.chars().count();
        let slots = value
            .controls
            .iter()
            .zip(value.control_scalar_positions())
            .filter(|(control, at)| control.is_logical_inline() && *at == scalar)
            .count();
        if scalar > length || affinity as usize > slots {
            return Err(HwpError::RenderError(
                "saved caret affinity is outside the paragraph".into(),
            ));
        }
        if slots == 0 {
            Self::set_document_caret_position(document, section, paragraph, scalar);
            return Ok(());
        }
        let raw = Self::caret_utf16_at(value, scalar);
        let unit = crate::model::control::CTRL_CHAR_CODE_UNITS;
        let caret = if scalar < length || length == 0 {
            raw.saturating_sub((slots as u32 - affinity).saturating_mul(unit))
        } else {
            raw.saturating_add(affinity.saturating_mul(unit))
        };
        Self::stamp_document_caret(document, section as u32, paragraph as u32, caret);
        Ok(())
    }

    pub fn insert_text_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        self.insert_text_at_caret_native(section_idx, para_idx, char_offset, false, text)
    }

    /// [#7444] `after_inline_control` 이면 `char_offset` 자리에 놓인 개체 뒤에 넣는다
    /// ([`Paragraph::insert_text_at_caret`]).
    pub(crate) fn insert_text_at_caret_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        after_inline_control: bool,
        text: &str,
    ) -> Result<String, HwpError> {
        let (new_offset, _) = self.insert_body_text(
            section_idx,
            para_idx,
            char_offset,
            after_inline_control,
            text,
        )?;
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"charOffset\":{}",
            new_offset
        )))
    }

    /// Longer, collapsed native insertions still use normal insertion semantics,
    /// including picture bands and column changes. Only skip the final section
    /// pass when the same geometry proof as a short edit succeeds.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn insert_text_for_editor(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        text: &str,
    ) -> Result<Option<u32>, HwpError> {
        self.insert_body_text(section_idx, para_idx, char_offset, false, text)
            .map(|(_, page)| page)
    }

    fn insert_body_text(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        after_inline_control: bool,
        text: &str,
    ) -> Result<(usize, Option<u32>), HwpError> {
        let normalized = normalize_text_newlines(text);
        let text = normalized.as_ref();
        // 인덱스 범위 검증
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }

        // 텍스트 삽입
        let new_chars_count = text.chars().count();
        let active = active_field_control(self.active_field.as_ref(), section_idx, para_idx, None);
        let apply_insert = |para: &mut Paragraph| {
            replace_paragraph_text(para, char_offset, 0, text, active, after_inline_control);
        };
        let inserted_at = insertion_caret_base(
            &self.document.sections[section_idx].paragraphs[para_idx],
            char_offset,
        );
        let new_offset = inserted_at + new_chars_count;
        let local_page = if self.viewport_layout.is_none() {
            self.page_for_plain_body_edit(section_idx, para_idx, char_offset, 0, text)
        } else {
            None
        };
        let page = self.apply_body_text_edit(
            section_idx,
            para_idx,
            new_offset,
            local_page,
            &apply_insert,
        )?;

        self.event_log.push(DocumentEvent::TextInserted {
            section: section_idx,
            para: para_idx,
            offset: inserted_at,
            len: new_chars_count,
        });
        Ok((new_offset, page))
    }

    /// 텍스트 삭제 (네이티브 에러 타입)
    pub fn delete_text_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        self.delete_text_native_impl(section_idx, para_idx, char_offset, count, false)
    }

    /// Delete text for a replacement whose new text is not empty. A memo whose
    /// whole anchor is replaced keeps its field; a following insert expands the
    /// range over the replacement.
    pub(crate) fn delete_text_native_preserving_memos(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        self.delete_text_native_impl(section_idx, para_idx, char_offset, count, true)
    }

    fn delete_text_native_impl(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        count: usize,
        preserve_memos: bool,
    ) -> Result<String, HwpError> {
        // 인덱스 범위 검증
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }

        let char_offset = if count == 0 {
            char_offset
        } else {
            section.paragraphs[para_idx].body_text_deletion_start(char_offset)
        };

        // 텍스트 삭제
        let apply_delete = |para: &mut Paragraph| {
            if preserve_memos {
                para.delete_text_at_removing_owned_controls(char_offset, count);
            } else {
                crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
                    para,
                    char_offset,
                    count,
                );
            }
        };
        let local_page = if self.viewport_layout.is_none() {
            self.page_for_plain_body_edit(section_idx, para_idx, char_offset, count, "")
        } else {
            None
        };
        self.apply_body_text_edit(
            section_idx,
            para_idx,
            char_offset,
            local_page,
            &apply_delete,
        )?;

        self.event_log.push(DocumentEvent::TextDeleted {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
            count,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"charOffset\":{}",
            char_offset
        )))
    }

    /// [#7866] 본문 문단의 글자 `char_offset..+length` 를 `text` 로 한 단계에 바꾼다.
    /// 새 글자는 지운 글자의 글자 모양을 자리대로 잇는다
    /// ([`Paragraph::replace_text_inheriting_char_shapes`]). 지우기·넣기와 같은 재조판 꼬리를
    /// 한 번만 거치므로 넣은 글자가 앞 글자의 모양으로 조판됐다가 다시 바뀌는 일이 없다.
    pub fn replace_text_inheriting_char_shapes_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        length: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(text);
        let text = normalized.as_ref();
        self.validate_body_paragraph_index(section_idx, para_idx)?;
        // An empty replacement is a deletion: a memo whose whole anchor text
        // went away must go with it.
        if text.is_empty() {
            return self.delete_text_native_impl(section_idx, para_idx, char_offset, length, false);
        }
        let new_chars_count = text.chars().count();
        let apply_replace = |para: &mut Paragraph| {
            para.replace_text_inheriting_char_shapes(char_offset, length, text);
        };
        let inserted_at = insertion_caret_base(
            &self.document.sections[section_idx].paragraphs[para_idx],
            char_offset,
        );
        let new_offset = inserted_at + new_chars_count;
        self.apply_body_text_edit(section_idx, para_idx, new_offset, None, &apply_replace)?;

        self.event_log.push(DocumentEvent::TextDeleted {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
            count: length,
        });
        self.event_log.push(DocumentEvent::TextInserted {
            section: section_idx,
            para: para_idx,
            offset: inserted_at,
            len: new_chars_count,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"charOffset\":{}",
            new_offset
        )))
    }

    fn validate_body_paragraph_index(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<(), HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }
        Ok(())
    }

    /// 바로 앞 표의 마지막 조각이 수용한 동일 단의 본문 시작을 읽는다.
    fn terminal_float_edit_origin(&self, section_idx: usize, para_idx: usize) -> Option<i32> {
        if self.dirty_sections.get(section_idx).copied() != Some(false) {
            return None;
        }
        stored_vertical_frame::terminal_float_successor_origin(
            &self.document.sections.get(section_idx)?.paragraphs,
            para_idx,
            &self.pagination.get(section_idx)?.pages,
            &self.styles,
            self.dpi,
        )
    }

    /// 문단을 끼우거나 지우기 전에, 그 뒤에 남을 `successor` 문단이 가진 자리차지 개체의 높이를 읽는다.
    pub(crate) fn successor_object_lead(
        &self,
        section_idx: usize,
        successor: usize,
    ) -> Option<i32> {
        crate::renderer::composer::stored_object_lead(
            &self.document.sections.get(section_idx)?.paragraphs,
            successor,
            &self.styles,
            self.dpi,
            self.document.layout_profile().hwp3_layout(),
        )
    }

    /// 그림 문단의 맨 앞에서 나누면 그림과 글줄을 뒤쪽 문단이 가져간다. 글줄이 그림 아래에 남도록 그 높이를 읽는다.
    fn lead_taken_by_split(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Option<i32> {
        (char_offset == 0)
            .then(|| self.successor_object_lead(section_idx, para_idx))
            .flatten()
            .filter(|&lead| lead > 0 || self.carries_lone_object(section_idx, para_idx))
    }

    fn reflow_body_edit_vpos(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        stored_end: Option<i32>,
        retained_origin: Option<i32>,
    ) {
        use crate::renderer::composer::{recalculate_section_vpos_with_start, SectionReflowStart};

        // 외톨이줄 방지로 함께 넘어간 저장 줄은 폭·줄 경계·높이가 그대로인
        // 글자 교체에서 쪽 원점을 잃지 않아야 한다. 바뀐 조판은 별도로 재계산한다.
        let owner = &self.document.sections[section_idx].paragraphs[para_idx];
        let saved_widow_rows = (owner.controls.is_empty()
            && self
                .styles
                .para_styles
                .get(owner.para_shape_id as usize)
                .is_some_and(|style| style.widow_orphan)
            && owner
                .line_segs
                .windows(2)
                .any(|rows| rows[0].vertical_pos > 0 && rows[1].vertical_pos == 0))
        .then(|| owner.line_segs.clone());
        self.reflow_paragraph(section_idx, para_idx);
        if let Some(saved) = saved_widow_rows {
            let current = &mut self.document.sections[section_idx].paragraphs[para_idx].line_segs;
            if saved.len() == current.len()
                && saved.iter().zip(current.iter()).all(|(old, new)| {
                    old.text_start == new.text_start
                        && old.line_height == new.line_height
                        && old.text_height == new.text_height
                        && old.baseline_distance == new.baseline_distance
                        && old.line_spacing == new.line_spacing
                        && old.column_start == new.column_start
                        && old.segment_width == new.segment_width
                })
            {
                for (old, new) in saved.iter().zip(current.iter_mut()) {
                    new.vertical_pos = old.vertical_pos;
                    new.tag = (old.tag & !crate::model::paragraph::LineSeg::TAG_AUTO_HYPHENATION)
                        | (new.tag & crate::model::paragraph::LineSeg::TAG_AUTO_HYPHENATION);
                }
                // 마지막 실제 저장 흐름 원점 역시 그대로이므로 뒤 문단을 밀 이유가 없다.
                return;
            }
        }
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            para_idx,
            None,
            SectionReflowStart {
                stored_end,
                retained_origin,
                edited: true,
                successor_lead: None,
                split_lead: None,
                previous_shape: None,
            },
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
    }

    /// 본문 문단 글자 편집의 공통 꼬리. 그림 밴드를 거치는 편집이 아니면 raw 스트림을
    /// 무효화하고 문단에 `apply` 를 적용한 뒤 재조판 → vpos 재계산 → 재구성 → 재페이지네이션을
    /// 다단 재배치가 수렴할 때까지(최대 3회) 반복한다. 끝으로 `caret_char_offset` 에 캐럿을 둔다.
    fn apply_body_text_edit(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        caret_char_offset: usize,
        local_page: Option<BodyEditPage>,
        apply: &dyn Fn(&mut Paragraph),
    ) -> Result<Option<u32>, HwpError> {
        let retained_origin = self.terminal_float_edit_origin(section_idx, para_idx);
        let picture_band_applied =
            self.apply_body_edit_through_picture_band(section_idx, para_idx, apply)?;

        if !picture_band_applied {
            let checkpoint_profile = self.viewport_layout.as_ref().and_then(|_| {
                let original = &self.document.sections[section_idx].paragraphs[para_idx];
                (!self.batch_mode
                    && original.controls.is_empty()
                    && original.title_marks.is_empty())
                .then(|| self.effective_layout_profile())
            });
            // 편집 시 raw 스트림 무효화 (재직렬화 유도)
            self.document.sections[section_idx].raw_stream = None;
            apply(&mut self.document.sections[section_idx].paragraphs[para_idx]);

            // line_segs 재계산 (리플로우) → 재구성 → 재페이지네이션
            // 다단 수렴 루프 (최대 3회)
            let old_col = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(para_idx))
                .copied()
                .unwrap_or(0);
            // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
            let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section_idx].paragraphs[para_idx],
            );
            self.reflow_body_edit_vpos(
                section_idx,
                para_idx,
                stored_end_for_reset,
                retained_origin,
            );
            if let Some(page) = local_page
                .filter(|_| retained_origin.is_none())
                .and_then(|before| before.unchanged_page(self, section_idx, para_idx))
            {
                self.recompose_body_paragraph_on_page(section_idx, para_idx, page);
                self.set_caret_position_native(section_idx, para_idx, caret_char_offset);
                return Ok(Some(page));
            }
            let can_reuse_measurements = checkpoint_profile
                .is_some_and(|profile| profile == self.effective_layout_profile());
            if let Some(layout) = &mut self.viewport_layout {
                let paragraph = &self.document.sections[section_idx].paragraphs[para_idx];
                if can_reuse_measurements
                    && paragraph.controls.is_empty()
                    && paragraph.title_marks.is_empty()
                    && self
                        .render_normalization
                        .sections
                        .get(section_idx)
                        .is_some_and(Option::is_none)
                {
                    layout.text_edit = Some((section_idx, para_idx));
                }
            }
            self.recompose_paragraph(section_idx, para_idx);
            self.paginate_if_needed();

            for _ in 0..2 {
                let new_col = self
                    .para_column_map
                    .get(section_idx)
                    .and_then(|m| m.get(para_idx))
                    .copied()
                    .unwrap_or(0);
                if new_col == old_col {
                    break;
                }
                // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
                let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
                    &self.document.sections[section_idx].paragraphs[para_idx],
                );
                let retained_origin = self.terminal_float_edit_origin(section_idx, para_idx);
                self.reflow_body_edit_vpos(
                    section_idx,
                    para_idx,
                    stored_end_for_reset,
                    retained_origin,
                );
                self.recompose_paragraph(section_idx, para_idx);
                self.paginate_if_needed();
            }
        }

        self.set_caret_position_native(section_idx, para_idx, caret_char_offset);
        Ok(None)
    }

    /// 지정된 문단의 line_segs를 컬럼 너비 기반으로 재계산한다.
    pub(crate) fn reflow_paragraph(&mut self, section_idx: usize, para_idx: usize) {
        let para = &self.document.sections[section_idx].paragraphs[para_idx];
        // 분리 직후 새 번호 문단은 아직 번호 문자열이 없다. batch에서 쪽 나누기가
        // 지연되어도 줄 계산 전에 문서 순서의 번호 폭을 확정한다.
        if matches!(
            para.numbering_marker,
            crate::model::paragraph::NumberingMarker::Unresolved
        ) && self
            .styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| {
                matches!(
                    style.head_type,
                    crate::model::style::HeadType::Number | crate::model::style::HeadType::Outline
                )
            })
        {
            crate::renderer::layout::assign_numbering_markers(
                &mut self.document.sections,
                &self.styles,
            );
        }
        let section = &self.document.sections[section_idx];
        let page_def = &section.section_def.page_def;
        // 해당 문단에 적용되는 ColumnDef를 찾음 (구역 내 다단↔단일단 전환 지원)
        let column_def = Self::find_column_def_for_paragraph(&section.paragraphs, para_idx);
        let layout = PageLayoutInfo::from_page_def(page_def, &column_def, self.dpi);

        // 페이지네이션 매핑에서 문단의 소속 단 인덱스 조회
        let col_idx = self
            .para_column_map
            .get(section_idx)
            .and_then(|m| m.get(para_idx))
            .copied()
            .unwrap_or(0) as usize;
        let col_area = layout
            .column_areas
            .get(col_idx)
            .unwrap_or(&layout.column_areas[0]);

        // 문단 스타일 조회 — 여백은 `ParagraphBox::body_for_style` 가 해소한다.
        let para = &section.paragraphs[para_idx];
        let para_style = self.styles.para_styles.get(para.para_shape_id as usize);
        // 본문: 열 상자를 그대로 넘긴다. 이 자리가 대화형 편집의 관문이고,
        // 종전에 두 끝점을 버려 `column_start=0` 을 발행했던 지점이다.
        let column_width = col_area.width;
        reflow_line_segs(
            &mut self.document.sections[section_idx].paragraphs[para_idx],
            ParagraphBox::body_for_style(column_width, para_style, self.dpi),
            &self.styles,
            self.dpi,
        );
        // 글 없는 문단에서 어울림 표와 글자처럼 취급한 표가 만나는 줄은 어울림 표 아래로 내려간다. 저장된 줄 자리는
        // 이 사실을 담지 못하므로, rhwp가 만든 줄로 표시해 줄과 뒤 글의 자리를 새로 정하게 한다.
        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];
        if crate::renderer::inline_flow::is_blank_square_table_row(para) {
            for line in &mut para.line_segs {
                line.tag |= crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
            }
        }
        // 원고지 구역: 칸 수로 줄을 다시 나누고, 문단 세로 위치를 셈하는 줄 간격을 격자에 맞춘다.
        let document = &mut self.document;
        crate::renderer::cell_grid::fit_body_paragraph(
            &mut document.sections[section_idx],
            &document.doc_info.para_shapes,
            para_idx,
            column_width,
            &self.styles,
            self.dpi,
        );
    }

    /// 본문 문단을 다시 짠 서식 편집 뒤에 원고지 구역이면 칸 수로 다시 나눈다.
    pub(crate) fn fit_cell_grid(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) {
        let column_width = self.body_wrap_width(section_idx);
        let document = &mut self.document;
        if let Some(section) = document.sections.get_mut(section_idx) {
            crate::renderer::cell_grid::fit_body_paragraph(
                section,
                &document.doc_info.para_shapes,
                para_idx,
                column_width,
                styles,
                self.dpi,
            );
        }
    }

    /// 표 셀 내부 문단에 텍스트 삽입 (네이티브)
    pub fn insert_text_in_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        self.replace_text_in_cell_native_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            0,
            text,
            true,
        )
    }

    /// 표 셀 내부 단일 텍스트 삽입 후 전체 페이지네이션을 호출자가 지연한다.
    /// 결과 JSON의 `cellFlowChanged`는 상대 line advance 변화 여부다.
    pub fn insert_text_in_cell_native_deferred_pagination(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        self.replace_text_in_cell_native_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            0,
            text,
            false,
        )
    }

    /// 표 셀 내부의 짧은 IME 조합 문자열을 원자적으로 교체하고 전체 페이지네이션은 지연한다.
    pub fn replace_text_in_cell_native_deferred_pagination(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        let new_chars_count = text.chars().count();
        if delete_count == 0
            || delete_count > 8
            || new_chars_count == 0
            || new_chars_count > 8
            || text.chars().any(|ch| matches!(ch, '\r' | '\n' | '\t'))
        {
            return Err(HwpError::RenderError(
                "deferred 셀 replace는 줄바꿈·탭 없는 1~8자 교체만 지원합니다".to_string(),
            ));
        }

        let text_len = self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| HwpError::RenderError("교체할 셀 문단을 찾을 수 없습니다".to_string()))?
            .text
            .chars()
            .count();
        if char_offset > text_len || delete_count > text_len.saturating_sub(char_offset) {
            return Err(HwpError::RenderError(
                "deferred 셀 replace 범위가 문단 텍스트를 벗어났습니다".to_string(),
            ));
        }

        self.replace_text_in_cell_native_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            delete_count,
            text,
            false,
        )
    }

    pub(crate) fn replace_text_in_cell_native_impl(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
        paginate_immediately: bool,
    ) -> Result<String, HwpError> {
        self.replace_text_in_cell_field_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            delete_count,
            text,
            paginate_immediately,
            None,
        )
    }

    /// 셀 글 교체. `field_control`을 주면 넣는 글을 그 필드가 품는다(계산식 결과).
    pub(crate) fn replace_text_in_cell_field_impl(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        delete_count: usize,
        text: &str,
        paginate_immediately: bool,
        field_control: Option<usize>,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(text);
        let text = normalized.as_ref();
        let new_chars_count = text.chars().count();
        let focused_target_is_table_cell = !paginate_immediately
            && is_focused_table_cell_target(
                &self.document,
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
        let focused_base_revision = self.deferred_pagination_revision;
        // insert는 edit start, replace는 교체 전 조합 문자열의 끝이 현재 caret이다.
        let focused_source_offset = char_offset + delete_count;
        let focused_before = if focused_target_is_table_cell {
            self.get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .and_then(|paragraph| {
                focused_cursor_local_geometry(paragraph, focused_source_offset, &self.styles)
            })
        } else {
            None
        };

        let table_path = (section_idx, parent_para_idx, control_idx);
        let automatic_table_height = delete_count > 0
            && self
                .loaded_hwpx_cell_table_heights(table_path, cell_idx)
                .is_some_and(|(declared, content)| declared.abs_diff(content) <= 1);
        // 셀 문단 접근 검증 및 텍스트 교체
        let cell_path = [(control_idx, cell_idx, cell_para_idx)];
        let active = active_field_control(
            self.active_field.as_ref(),
            section_idx,
            parent_para_idx,
            Some(&cell_path),
        );
        let cell_para = self.get_cell_paragraph_mut(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        let old_text_len = cell_para.text.chars().count();
        let inserted_at = insertion_caret_base(cell_para, char_offset);
        let source_text_before =
            crate::model::raw_provenance::bytes_digest(cell_para.text.as_bytes());
        let stored_frame_before = StoredVerticalFrame::capture(cell_para);
        let flow_advance_before = relative_paragraph_flow_advance(cell_para);
        let local_contribution_before =
            crate::renderer::layout::LayoutEngine::paragraph_contributes_to_table_nested_text_flag(
                cell_para,
            );
        let units_fp_before =
            crate::renderer::layout::LayoutEngine::cell_paragraph_units_fingerprint(cell_para);
        let refill = CellRefill::before_edit(cell_para, char_offset, delete_count);
        let deleted_count = match field_control {
            Some(control) => cell_para.replace_text_keeping_slots(
                char_offset,
                delete_count,
                text,
                Some(control),
                false,
            ),
            None => {
                replace_paragraph_text(cell_para, char_offset, delete_count, text, active, false)
            }
        };
        debug_assert_eq!(deleted_count, delete_count);

        // 부모 컨트롤 dirty 마킹 (표 또는 글상자)
        self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);

        // 셀 폭 기반 리플로우
        self.reflow_cell_paragraph_with_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            Some(refill),
            false,
        );
        self.recalculate_cell_paragraph_vpos_native(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            None,
        );
        let (
            flow_advance_after,
            local_contribution_after,
            stored_frame_unchanged,
            source_text_after,
        ) = {
            let cell_para_after = self
                .get_cell_paragraph_ref(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .ok_or_else(|| {
                    HwpError::RenderError("편집 뒤 셀 문단을 다시 찾을 수 없습니다".to_string())
                })?;
            (
                relative_paragraph_flow_advance(cell_para_after),
                crate::renderer::layout::LayoutEngine::paragraph_contributes_to_table_nested_text_flag(
                    cell_para_after,
                ),
                stored_frame_before
                    .as_ref()
                    .is_some_and(|before| before.matches(cell_para_after)),
                crate::model::raw_provenance::bytes_digest(cell_para_after.text.as_bytes()),
            )
        };
        if automatic_table_height
            && flow_advance_before
                .zip(flow_advance_after)
                .is_some_and(|(before, after)| after < before)
        {
            self.shrink_loaded_hwpx_cell_table(table_path, cell_idx);
        }
        // 실제 줄 프레임이 같으면 표 전체의 저장 사다리를 무효화하지 않는다.
        // 이전 편집의 표식은 구역 전체의 로드 상태 복원 근거가 있을 때만 해제한다.
        if !stored_frame_unchanged
            && matches!(
                self.document.sections[section_idx].paragraphs[parent_para_idx]
                    .controls
                    .get(control_idx),
                Some(Control::Table(_))
            )
        {
            self.mark_table_text_reflowed_after_cell_edit(
                section_idx,
                parent_para_idx,
                control_idx,
            )?;
        }
        let loaded_frame_restored = self.restore_loaded_frames_after_cell_text_edit(
            section_idx,
            old_text_len,
            old_text_len - deleted_count + new_chars_count,
            source_text_before,
            source_text_after,
        );
        let units_fp_unchanged = !loaded_frame_restored
            && self
                .get_cell_paragraph_ref(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .is_some_and(|p| {
                    crate::renderer::layout::LayoutEngine::cell_paragraph_units_fingerprint(p)
                        == units_fp_before
                });
        let cell_flow_changed = loaded_frame_restored || flow_advance_before != flow_advance_after;
        let new_offset = inserted_at + new_chars_count;
        let focused_after = if focused_target_is_table_cell {
            self.get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .and_then(|paragraph| {
                focused_cursor_local_geometry(paragraph, new_offset, &self.styles)
            })
        } else {
            None
        };
        let focused_delta_x = focused_cursor_delta_x(focused_before, focused_after);

        // Table의 일반 cell만 pointer-key layout cache의 owner다. 표 캡션 sentinel과
        // Shape/Picture 텍스트 경로에는 cell_units cache가 없으므로 적용하지 않는다.
        if cell_idx != super::super::TABLE_CAPTION_CELL_SENTINEL {
            let control = &self.document.sections[section_idx].paragraphs[parent_para_idx].controls
                [control_idx];
            if let Control::Table(table) = control {
                if let Some(edited_cell) = table.cells.get(cell_idx) {
                    self.layout_engine.invalidate_cell_units_after_text_edit(
                        edited_cell,
                        table,
                        local_contribution_before,
                        local_contribution_after,
                        units_fp_unchanged,
                    );
                }
            }
        }

        // [#2308] editable IR이 단일 권위 상태다. clone paragraph를 mirror하지 않고
        // 명시적 logical path revision만 갱신한다. #2004 호환 projection이 있는
        // 섹션은 transient render 전에 해당 revision으로 재파생한다.
        let has_compat_projection = self
            .render_normalization
            .sections
            .get(section_idx)
            .is_some_and(|section| section.is_some());
        self.mark_render_normalization_path_dirty(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        let had_pending_flow_change = self
            .deferred_pagination_descriptor
            .as_ref()
            .is_some_and(|pending| pending.cell_flow_changed);
        if !paginate_immediately {
            let target_first_page =
                target_table_first_global_page(self, section_idx, parent_para_idx, control_idx);
            let table_structure_fingerprint = match &self.document.sections[section_idx].paragraphs
                [parent_para_idx]
                .controls[control_idx]
            {
                Control::Table(table) => table_structure_fingerprint(table),
                _ => 0,
            };
            let pending_flow_changed =
                self.deferred_pagination_descriptor
                    .as_ref()
                    .is_some_and(|pending| {
                        pending.section_index == section_idx
                            && pending.para_index == parent_para_idx
                            && pending.control_index == control_idx
                            && pending.cell_index == cell_idx
                            && pending.cell_para_index == cell_para_idx
                            && pending.cell_flow_changed
                    });
            self.deferred_pagination_revision =
                self.deferred_pagination_revision.wrapping_add(1).max(1);
            self.deferred_pagination_descriptor = Some(DeferredPaginationDescriptor {
                revision: self.deferred_pagination_revision,
                section_index: section_idx,
                para_index: parent_para_idx,
                control_index: control_idx,
                cell_index: cell_idx,
                cell_para_index: cell_para_idx,
                // 같은 target의 여러 deferred input 사이에서 한번 관측한 flow boundary는
                // full pagination이 소비할 때까지 유지한다.
                cell_flow_changed: pending_flow_changed || cell_flow_changed,
                target_first_page,
                table_structure_fingerprint,
            });
        }
        // raw 스트림 무효화, 재페이지네이션 (셀 편집 → composed 불변, section dirty만 설정)
        let source_cache_restored =
            self.finish_loaded_source_cache_after_cell_edit(section_idx, loaded_frame_restored);
        if has_compat_projection {
            self.invalidate_render_normalization_section(section_idx);
        }
        if (has_compat_projection || loaded_frame_restored || source_cache_restored)
            && !paginate_immediately
        {
            self.compute_render_normalized();
        }
        self.mark_section_pagination_dirty(section_idx);
        let new_text_len = old_text_len - deleted_count + new_chars_count;
        let focused_page_tree_patched = if !paginate_immediately
            && !source_cache_restored
            && !cell_flow_changed
            && !had_pending_flow_change
            && focused_delta_x.is_some()
            && focused_source_offset == old_text_len
            && new_offset == new_text_len
        {
            focused_after.and_then(|geometry| {
                self.try_patch_cached_focused_cell_tail_line(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                    geometry.line_index,
                    geometry.line_start,
                    old_text_len,
                    new_text_len,
                    // 조합 교체 시 source는 직전 끝이다. 실제 입력 위치만 시작점으로 보낸다.
                    (new_chars_count > 0 && inserted_at == char_offset).then_some(inserted_at),
                )
            })
        } else {
            None
        };
        if focused_page_tree_patched.is_none() {
            self.invalidate_page_tree_cache_from(0);
        }
        if paginate_immediately {
            self.paginate_after_cell_text_edit(section_idx);
        }

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
            cell: cell_idx,
        });
        let result_fields = if paginate_immediately {
            format!("\"charOffset\":{}", new_offset)
        } else {
            let focused_geometry = if !cell_flow_changed && !had_pending_flow_change {
                focused_cursor_geometry_json_suffix(
                    focused_page_tree_patched.as_ref(),
                    focused_base_revision,
                    self.deferred_pagination_revision,
                    focused_source_offset,
                    new_offset,
                    focused_delta_x,
                )
            } else {
                String::new()
            };
            let focused_page_patch =
                focused_page_tree_patch_json_suffix(focused_page_tree_patched.as_ref());
            format!(
                "\"charOffset\":{},\"cellFlowChanged\":{},\"focusedPageTreePatched\":{}{}{}",
                new_offset,
                cell_flow_changed,
                focused_page_tree_patched.is_some(),
                focused_page_patch,
                focused_geometry
            )
        };
        Ok(super::super::helpers::json_ok_with(&result_fields))
    }

    /// 표 셀 내부 문단에서 텍스트 삭제 (네이티브)
    pub fn delete_text_in_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        self.delete_text_in_cell_native_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            count,
            true,
        )
    }

    /// 표 셀 내부 단일 텍스트 삭제 후 전체 페이지네이션을 호출자가 지연한다.
    /// 결과 JSON의 `cellFlowChanged`는 상대 line advance 변화 여부다.
    pub fn delete_text_in_cell_native_deferred_pagination(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        self.delete_text_in_cell_native_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
            count,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn delete_text_in_cell_native_impl(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        count: usize,
        paginate_immediately: bool,
    ) -> Result<String, HwpError> {
        let focused_target_is_table_cell = !paginate_immediately
            && is_focused_table_cell_target(
                &self.document,
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
        let focused_base_revision = self.deferred_pagination_revision;
        // Backspace의 현재 caret은 삭제 범위 끝이다. forward Delete는 source 불일치로
        // Studio가 보수적으로 exact query에 fallback한다.
        let focused_source_offset = char_offset + count;
        let focused_before = if focused_target_is_table_cell {
            self.get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .and_then(|paragraph| {
                focused_cursor_local_geometry(paragraph, focused_source_offset, &self.styles)
            })
        } else {
            None
        };

        let table_path = (section_idx, parent_para_idx, control_idx);
        let automatic_table_height = count > 0
            && self
                .loaded_hwpx_cell_table_heights(table_path, cell_idx)
                .is_some_and(|(declared, content)| declared.abs_diff(content) <= 1);
        // 셀 문단 접근 검증 및 텍스트 삭제
        let cell_para = self.get_cell_paragraph_mut(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        let old_text_len = cell_para.text.chars().count();
        let source_text_before =
            crate::model::raw_provenance::bytes_digest(cell_para.text.as_bytes());
        let stored_frame_before = StoredVerticalFrame::capture(cell_para);
        let flow_advance_before = relative_paragraph_flow_advance(cell_para);
        let local_contribution_before =
            crate::renderer::layout::LayoutEngine::paragraph_contributes_to_table_nested_text_flag(
                cell_para,
            );
        let units_fp_before =
            crate::renderer::layout::LayoutEngine::cell_paragraph_units_fingerprint(cell_para);
        let refill = CellRefill::before_edit(cell_para, char_offset, count);
        let deleted_count = crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
            cell_para,
            char_offset,
            count,
        );

        // 부모 컨트롤 dirty 마킹 (표 또는 글상자)
        self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);

        // End-of-text backspace의 exact caret을 넘긴다. 저장 LineSeg prefix가 유효한
        // HWP/HWPX는 이 sentinel을 보고 비어 버린 마지막 저장 줄을 제외한 앞 실제
        // 줄부터 다시 나눠 5→4 shrink를 허용하고, 유효하지 않으면 helper가 full reflow한다.
        self.reflow_cell_paragraph_with_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            Some(refill),
            false,
        );
        self.recalculate_cell_paragraph_vpos_native(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            None,
        );
        let (
            flow_advance_after,
            local_contribution_after,
            stored_frame_unchanged,
            source_text_after,
        ) = {
            let cell_para_after = self
                .get_cell_paragraph_ref(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .ok_or_else(|| {
                    HwpError::RenderError("삭제 뒤 셀 문단을 다시 찾을 수 없습니다".to_string())
                })?;
            (
                relative_paragraph_flow_advance(cell_para_after),
                crate::renderer::layout::LayoutEngine::paragraph_contributes_to_table_nested_text_flag(
                    cell_para_after,
                ),
                stored_frame_before
                    .as_ref()
                    .is_some_and(|before| before.matches(cell_para_after)),
                crate::model::raw_provenance::bytes_digest(cell_para_after.text.as_bytes()),
            )
        };
        if automatic_table_height
            && flow_advance_before
                .zip(flow_advance_after)
                .is_some_and(|(before, after)| after < before)
        {
            self.shrink_loaded_hwpx_cell_table(table_path, cell_idx);
        }
        // 실제 줄 프레임이 같으면 표 전체의 저장 사다리를 무효화하지 않는다.
        // 이전 편집이 이미 기록한 재조판 표식은 그대로 유지한다.
        if !stored_frame_unchanged
            && matches!(
                self.document.sections[section_idx].paragraphs[parent_para_idx]
                    .controls
                    .get(control_idx),
                Some(Control::Table(_))
            )
        {
            self.mark_table_text_reflowed_after_cell_edit(
                section_idx,
                parent_para_idx,
                control_idx,
            )?;
        }
        let loaded_frame_restored = self.restore_loaded_frames_after_cell_text_edit(
            section_idx,
            old_text_len,
            old_text_len.saturating_sub(deleted_count),
            source_text_before,
            source_text_after,
        );
        let units_fp_unchanged = !loaded_frame_restored
            && self
                .get_cell_paragraph_ref(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .is_some_and(|p| {
                    crate::renderer::layout::LayoutEngine::cell_paragraph_units_fingerprint(p)
                        == units_fp_before
                });
        let cell_flow_changed = loaded_frame_restored || flow_advance_before != flow_advance_after;
        let focused_after = if focused_target_is_table_cell {
            self.get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .and_then(|paragraph| {
                focused_cursor_local_geometry(paragraph, char_offset, &self.styles)
            })
        } else {
            None
        };
        let focused_delta_x = (deleted_count == count)
            .then(|| focused_cursor_delta_x(focused_before, focused_after))
            .flatten();

        // Table의 일반 cell만 pointer-key layout cache의 owner다.
        if cell_idx != 65534 {
            let control = &self.document.sections[section_idx].paragraphs[parent_para_idx].controls
                [control_idx];
            if let Control::Table(table) = control {
                if let Some(edited_cell) = table.cells.get(cell_idx) {
                    self.layout_engine.invalidate_cell_units_after_text_edit(
                        edited_cell,
                        table,
                        local_contribution_before,
                        local_contribution_after,
                        units_fp_unchanged,
                    );
                }
            }
        }

        let has_compat_projection = self
            .render_normalization
            .sections
            .get(section_idx)
            .is_some_and(|section| section.is_some());
        self.mark_render_normalization_path_dirty(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        let had_pending_flow_change = self
            .deferred_pagination_descriptor
            .as_ref()
            .is_some_and(|pending| pending.cell_flow_changed);
        if !paginate_immediately {
            let target_first_page =
                target_table_first_global_page(self, section_idx, parent_para_idx, control_idx);
            let table_structure_fingerprint = match &self.document.sections[section_idx].paragraphs
                [parent_para_idx]
                .controls[control_idx]
            {
                Control::Table(table) => table_structure_fingerprint(table),
                _ => 0,
            };
            let pending_flow_changed =
                self.deferred_pagination_descriptor
                    .as_ref()
                    .is_some_and(|pending| {
                        pending.section_index == section_idx
                            && pending.para_index == parent_para_idx
                            && pending.control_index == control_idx
                            && pending.cell_index == cell_idx
                            && pending.cell_para_index == cell_para_idx
                            && pending.cell_flow_changed
                    });
            self.deferred_pagination_revision =
                self.deferred_pagination_revision.wrapping_add(1).max(1);
            self.deferred_pagination_descriptor = Some(DeferredPaginationDescriptor {
                revision: self.deferred_pagination_revision,
                section_index: section_idx,
                para_index: parent_para_idx,
                control_index: control_idx,
                cell_index: cell_idx,
                cell_para_index: cell_para_idx,
                cell_flow_changed: pending_flow_changed || cell_flow_changed,
                target_first_page,
                table_structure_fingerprint,
            });
        }

        // raw 스트림 무효화, 재페이지네이션 (셀 편집 → composed 불변)
        let source_cache_restored =
            self.finish_loaded_source_cache_after_cell_edit(section_idx, loaded_frame_restored);
        // Immediate edits need the same revision bump as deferred edits and
        // insertion. Otherwise pagination can reuse a projection that still
        // paints text which has already been deleted from the editable IR.
        if has_compat_projection {
            self.invalidate_render_normalization_section(section_idx);
        }
        if (has_compat_projection || loaded_frame_restored || source_cache_restored)
            && !paginate_immediately
        {
            self.compute_render_normalized();
        }
        self.mark_section_pagination_dirty(section_idx);
        let new_text_len = old_text_len.saturating_sub(deleted_count);
        let focused_page_tree_patched = if !paginate_immediately
            && !source_cache_restored
            && !cell_flow_changed
            && !had_pending_flow_change
            && focused_delta_x.is_some()
            && focused_source_offset == old_text_len
            && char_offset == new_text_len
        {
            focused_after.and_then(|geometry| {
                self.try_patch_cached_focused_cell_tail_line(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                    geometry.line_index,
                    geometry.line_start,
                    old_text_len,
                    new_text_len,
                    None,
                )
            })
        } else {
            None
        };
        if focused_page_tree_patched.is_none() {
            self.invalidate_page_tree_cache_from(0);
        }
        if paginate_immediately {
            self.paginate_after_cell_text_edit(section_idx);
        }

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
            cell: cell_idx,
        });
        let result_fields = if paginate_immediately {
            format!("\"charOffset\":{}", char_offset)
        } else {
            let focused_geometry = if !cell_flow_changed && !had_pending_flow_change {
                focused_cursor_geometry_json_suffix(
                    focused_page_tree_patched.as_ref(),
                    focused_base_revision,
                    self.deferred_pagination_revision,
                    char_offset + deleted_count,
                    char_offset,
                    focused_delta_x,
                )
            } else {
                String::new()
            };
            let focused_page_patch =
                focused_page_tree_patch_json_suffix(focused_page_tree_patched.as_ref());
            format!(
                "\"charOffset\":{},\"cellFlowChanged\":{},\"focusedPageTreePatched\":{}{}{}",
                char_offset,
                cell_flow_changed,
                focused_page_tree_patched.is_some(),
                focused_page_patch,
                focused_geometry
            )
        };
        Ok(super::super::helpers::json_ok_with(&result_fields))
    }

    /// 표 셀 또는 글상자 내부 문단에 대한 가변 참조를 얻는다.
    pub(crate) fn get_cell_paragraph_mut(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<&mut crate::model::paragraph::Paragraph, HwpError> {
        if self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .is_some()
        {
            self.materialize_managed_cell_metrics_for_edit(section_idx);
        }
        self.remember_caption_host(
            section_idx,
            parent_para_idx,
            &[(control_idx, cell_idx, cell_para_idx)],
        );
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        let section = &mut self.document.sections[section_idx];
        if parent_para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "부모 문단 인덱스 {} 범위 초과",
                parent_para_idx
            )));
        }
        let para = &mut section.paragraphs[parent_para_idx];
        if control_idx >= para.controls.len() {
            return Err(HwpError::RenderError(format!(
                "컨트롤 인덱스 {} 범위 초과",
                control_idx
            )));
        }
        match &mut para.controls[control_idx] {
            Control::Table(t) => {
                // cell_idx == 65534: 표 캡션 접근 (TypeScript에서 표 캡션 편집 시 사용)
                if cell_idx == 65534 {
                    let cap = t.caption.as_mut().ok_or_else(|| {
                        HwpError::RenderError("지정된 표 컨트롤에 캡션이 없습니다".to_string())
                    })?;
                    if cell_para_idx >= cap.paragraphs.len() {
                        return Err(HwpError::RenderError(format!(
                            "캡션 문단 인덱스 {} 범위 초과 (총 {}개)",
                            cell_para_idx,
                            cap.paragraphs.len()
                        )));
                    }
                    return Ok(&mut cap.paragraphs[cell_para_idx]);
                }
                if cell_idx >= t.cells.len() {
                    return Err(HwpError::RenderError(format!(
                        "셀 인덱스 {} 범위 초과 (총 {}개)",
                        cell_idx,
                        t.cells.len()
                    )));
                }
                let cell = &mut t.cells[cell_idx];
                if cell_para_idx >= cell.paragraphs.len() {
                    return Err(HwpError::RenderError(format!(
                        "셀 문단 인덱스 {} 범위 초과 (총 {}개)",
                        cell_para_idx,
                        cell.paragraphs.len()
                    )));
                }
                Ok(&mut cell.paragraphs[cell_para_idx])
            }
            Control::Shape(shape) => {
                // 셀 65534는 표와 같이 도형 캡션이다.
                let (paragraphs, what) = if cell_idx == 65534 {
                    let cap = Self::shape_caption_mut(shape).as_mut().ok_or_else(|| {
                        HwpError::RenderError("지정된 도형 컨트롤에 캡션이 없습니다".to_string())
                    })?;
                    (&mut cap.paragraphs, "캡션")
                } else {
                    let tb = super::super::helpers::get_textbox_at_mut(shape, cell_idx)
                        .ok_or_else(|| {
                            HwpError::RenderError(
                                "지정된 Shape 컨트롤에 텍스트 박스가 없습니다".to_string(),
                            )
                        })?;
                    (&mut tb.paragraphs, "글상자")
                };
                if cell_para_idx >= paragraphs.len() {
                    return Err(HwpError::RenderError(format!(
                        "{} 문단 인덱스 {} 범위 초과 (총 {}개)",
                        what,
                        cell_para_idx,
                        paragraphs.len()
                    )));
                }
                Ok(&mut paragraphs[cell_para_idx])
            }
            Control::Picture(pic) => {
                let cap = pic.caption.as_mut().ok_or_else(|| {
                    HwpError::RenderError("지정된 그림 컨트롤에 캡션이 없습니다".to_string())
                })?;
                if cell_para_idx >= cap.paragraphs.len() {
                    return Err(HwpError::RenderError(format!(
                        "캡션 문단 인덱스 {} 범위 초과 (총 {}개)",
                        cell_para_idx,
                        cap.paragraphs.len()
                    )));
                }
                Ok(&mut cap.paragraphs[cell_para_idx])
            }
            _ => Err(HwpError::RenderError(
                "지정된 컨트롤이 표, 글상자 또는 그림이 아닙니다".to_string(),
            )),
        }
    }

    /// 본문과 함께 흐르는 단일 행 HWPX 표의 선언 높이와, 외곽 선언을 제외한 내용 높이.
    /// `cellSz`에 지정된 칸 최소 높이는 측정에 남긴다.
    fn loaded_hwpx_cell_table_heights(
        &self,
        path: (usize, usize, usize),
        cell_idx: usize,
    ) -> Option<(u32, u32)> {
        if !self.effective_layout_profile().hwpx_container() {
            return None;
        }
        let (section, paragraph, control) = path;
        let Control::Table(table) = self
            .document
            .sections
            .get(section)?
            .paragraphs
            .get(paragraph)?
            .controls
            .get(control)?
        else {
            return None;
        };
        if table.row_count != 1
            || cell_idx >= table.cells.len()
            || table.common.treat_as_char
            || table.common.size_protect
            || !table.common.flow_with_text
            || table.common.vert_rel_to != VertRelTo::Para
            || table.common.text_wrap != TextWrap::TopAndBottom
            || table.caption.is_some()
            || table.cells.iter().any(|cell| {
                cell.row_span != 1
                    || cell.text_direction != 0
                    || cell
                        .paragraphs
                        .iter()
                        .any(|paragraph| !paragraph.controls.is_empty())
            })
        {
            return None;
        }
        let mut probe = table.clone();
        probe.common.height = 0;
        let content = self.table_content_height(&self.table_content_measurer(), &probe)
            + i64::from(table.outer_cell_spacing_hu());
        let content = u32::try_from(content).ok()?;
        (content > 0).then_some((table.common.height, content))
    }

    /// 편집 전에 내용으로 설명되는 외곽 높이만 줄인다. 한 단위 역변환 오차는 무시한다.
    fn shrink_loaded_hwpx_cell_table(&mut self, path: (usize, usize, usize), cell_idx: usize) {
        let Some((declared, height)) = self.loaded_hwpx_cell_table_heights(path, cell_idx) else {
            return;
        };
        let (section, paragraph, control) = path;
        if height.saturating_add(1) < declared {
            if let Control::Table(table) =
                &mut self.document.sections[section].paragraphs[paragraph].controls[control]
            {
                table.sync_ctrl_height(height);
            }
        }
    }

    /// 부모 컨트롤(표 또는 글상자)의 dirty를 마킹한다.
    pub(crate) fn mark_cell_control_dirty(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) {
        let _ = control_idx;
        // The outer paragraph is the measurement-cache owner for every nested
        // table below this control. One revision bit invalidates the complete
        // measured subtree without writing lifecycle state into source tables.
        self.mark_paragraph_dirty(section_idx, parent_para_idx);
    }

    pub(crate) fn reflow_cell_paragraph(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) {
        self.reflow_cell_paragraph_with_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            None,
            false,
        );
    }

    /// 셀 분할로 폭이 바뀌어 저장 LINE_SEG가 stale해진 문단만 재조판한다.
    ///
    /// 일반 편집 reflow는 원래 control host line을 보존해야 한다. split 경로만 한컴의
    /// 좁아진 셀 규칙(본문 뒤 inline control을 별도 line으로 저장)을 opt-in한다.
    pub(crate) fn reflow_cell_paragraph_after_split(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) {
        self.reflow_cell_paragraph_with_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            None,
            true,
        );
    }

    /// Reflow every paragraph selected from one table after a width-changing operation.
    ///
    /// The table-wide frame calculation is intentionally outside the paragraph loop:
    /// it derives each cell's resolved frame width from the same post-mutation table.
    pub(crate) fn reflow_table_cell_paragraphs(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cells: &[(usize, usize)],
    ) {
        self.reflow_table_cell_paragraphs_impl(
            section_idx,
            parent_para_idx,
            control_idx,
            cells,
            false,
        );
    }

    /// Reflow stale cell paragraphs after a table split with the split-specific rule.
    pub(crate) fn reflow_table_cell_paragraphs_after_split(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cells: &[(usize, usize)],
        metrics: &[CellReflowMetrics],
    ) {
        self.reflow_table_cell_paragraphs_with_metrics(
            section_idx,
            parent_para_idx,
            control_idx,
            cells,
            metrics,
            true,
        );
    }

    fn reflow_table_cell_paragraphs_impl(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cells: &[(usize, usize)],
        split_stale_cell_reflow: bool,
    ) {
        if cells.is_empty() {
            return;
        }

        let metrics = {
            let Some(Control::Table(table)) = self.document.sections[section_idx].paragraphs
                [parent_para_idx]
                .controls
                .get(control_idx)
            else {
                return;
            };
            Self::table_cell_reflow_metrics(table)
        };

        self.reflow_table_cell_paragraphs_with_metrics(
            section_idx,
            parent_para_idx,
            control_idx,
            cells,
            &metrics,
            split_stale_cell_reflow,
        );
    }

    fn reflow_table_cell_paragraphs_with_metrics(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cells: &[(usize, usize)],
        metrics: &[CellReflowMetrics],
        split_stale_cell_reflow: bool,
    ) {
        for &(cell_idx, para_count) in cells {
            let Some(cell_metrics) = metrics.get(cell_idx).copied() else {
                continue;
            };
            for cell_para_idx in 0..para_count {
                self.reflow_cell_paragraph_with_metrics(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                    cell_metrics,
                    None,
                    split_stale_cell_reflow,
                );
            }
        }
    }

    fn reflow_cell_paragraph_with_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        refill: Option<CellRefill>,
        split_stale_cell_reflow: bool,
    ) {
        // 셀/글상자 폭과 패딩 읽기 (불변 참조) — path 변형과 공유하는 helper 사용.
        let metrics = match self.document.sections[section_idx].paragraphs[parent_para_idx]
            .controls
            .get(control_idx)
            .and_then(|control| Self::cell_metrics_for_control(control, cell_idx))
        {
            Some(metrics) => metrics,
            None => return,
        };

        self.reflow_cell_paragraph_with_metrics(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            metrics,
            refill,
            split_stale_cell_reflow,
        );
    }

    fn reflow_cell_paragraph_with_metrics(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        metrics: CellReflowMetrics,
        refill: Option<CellRefill>,
        split_stale_cell_reflow: bool,
    ) {
        use crate::renderer::hwpunit_to_px;

        let styles = self.resolve_render_styles();
        let available_width = hwpunit_to_px(
            metrics.width.saturating_sub(metrics.horizontal_padding),
            self.dpi,
        )
        .max(0.0);

        // 문단 여백 계산
        let para_shape_id = {
            let cell_para = self.get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
            match cell_para {
                Some(p) => p.para_shape_id,
                None => return,
            }
        };
        let para_style = styles.para_styles.get(para_shape_id as usize);
        // Keep the style-derived origin as well as the width. The render frame
        // already consumes this box; passing only its width here published
        // column_start=0 after an edit despite a nonzero paragraph margin.
        let paragraph_box = ParagraphBox::content_for_style(available_width, para_style, self.dpi)
            .with_line_wrap_squeeze(metrics.squeeze);

        // 가변 참조로 리플로우 실행
        match self.document.sections[section_idx].paragraphs[parent_para_idx]
            .controls
            .get_mut(control_idx)
        {
            Some(Control::Table(table)) => {
                if let Some(cell) = table.cells.get_mut(cell_idx) {
                    if Self::project_cell_square_picture_band(
                        &mut cell.paragraphs,
                        available_width,
                        Some(cell_para_idx),
                        &styles,
                        self.dpi,
                    ) {
                        return;
                    }
                }
                let cell_para = if cell_idx == 65534 {
                    table
                        .caption
                        .as_mut()
                        .and_then(|caption| caption.paragraphs.get_mut(cell_para_idx))
                } else {
                    table
                        .cells
                        .get_mut(cell_idx)
                        .and_then(|cell| cell.paragraphs.get_mut(cell_para_idx))
                };
                if let Some(cell_para) = cell_para {
                    if let Some(refill) = refill {
                        // 저장 LINE_SEG와 token boundary가 맞는 HWP/HWPX 문단은 한컴의
                        // 증분 편집처럼 앞선 줄을 그대로 둔다. helper가 prefix가 유효하지
                        // 않으면 전체 reflow로 폴백하므로 source format만으로 HWPX의
                        // 권위 LineSeg를 버리면 안 된다 (#2185, #2214).
                        let stored_line_count = cell_para.line_segs.len();
                        let stored_line_segs = cell_para.line_segs.clone();
                        // 실제 paragraph를 먼저 full reflow하면 flow가 그대로인 tail edit도
                        // line-start/signature가 바뀌어 focused page-tree patch가 불가능해진다
                        // (#3137). 편집된 text와 기존 LineSeg를 함께 복제해 후보만 계산한다.
                        // 마지막 줄보다 앞을 고치면 뒤 줄의 경계가 옮겨 가므로 저장 줄을 되살리지 않는다.
                        let mut hwpx_full_reflow_candidate =
                            (matches!(self.source_format, crate::parser::FileFormat::Hwpx)
                                && refill.in_last_line)
                                .then(|| cell_para.clone());
                        // 셀 내용 상자 — 열이 없으므로 미스냅 (아래 셀 경로 모두 동일).
                        let preserved_prefix =
                            crate::renderer::composer::reflow_line_segs_after_cell_text_edit(
                                cell_para,
                                paragraph_box.clone(),
                                &styles,
                                self.dpi,
                                refill.from,
                            );
                        // HWPX adapter 문서는 유효한 저장 prefix를 유지한다. 다만 suffix
                        // helper가 줄 수를 바꾸지 않고 *마지막 focused line*의 start만
                        // 이동시킬 수 있다. metric/tag도 달라진 첫 edit는 helper 결과를
                        // 유지해 cache patch가 exact fallback하도록 둔다 (#2185/#3137).
                        // 마지막 start만 달라지거나 helper의 줄 수가 달라진 경우에만
                        // full-reflow 후보로 한컴 boundary를 판정한다. 후보 줄 수가
                        // 불변이면 저장 LineSeg를 복원하고, 줄 수가 달라질 때만 후보
                        // 전체를 적용한다 (#3137/#2214/#2424).
                        let hwpx_line_count_changed =
                            cell_para.line_segs.len() != stored_line_count;
                        let hwpx_tail_text_start_only_changed =
                            matches!(self.source_format, crate::parser::FileFormat::Hwpx)
                                && preserved_prefix
                                && stored_line_segs
                                    .last()
                                    .as_ref()
                                    .zip(cell_para.line_segs.last())
                                    .is_some_and(|(stored, current)| {
                                        stored.text_start != current.text_start
                                            && line_seg_metrics_match_ignoring_text_start(
                                                stored, current,
                                            )
                                    });
                        if matches!(self.source_format, crate::parser::FileFormat::Hwpx)
                            && preserved_prefix
                            && (hwpx_line_count_changed || hwpx_tail_text_start_only_changed)
                        {
                            if let Some(mut candidate) = hwpx_full_reflow_candidate.take() {
                                reflow_line_segs(
                                    &mut candidate,
                                    paragraph_box.clone(),
                                    &styles,
                                    self.dpi,
                                );
                                if candidate.line_segs.len() != stored_line_count {
                                    cell_para.line_segs = candidate.line_segs;
                                } else {
                                    cell_para.line_segs = stored_line_segs;
                                }
                            }
                        }
                    } else {
                        if split_stale_cell_reflow {
                            crate::renderer::composer::reflow_line_segs_after_cell_split(
                                cell_para,
                                paragraph_box.clone(),
                                &styles,
                                self.dpi,
                            );
                        } else {
                            reflow_line_segs(cell_para, paragraph_box.clone(), &styles, self.dpi);
                        }
                    }
                    cell_para.cell_lines_edited = true;
                }
            }
            Some(Control::Shape(shape)) if cell_idx == 65534 => {
                if let Some(cell_para) = Self::shape_caption_mut(shape)
                    .as_mut()
                    .and_then(|caption| caption.paragraphs.get_mut(cell_para_idx))
                {
                    reflow_line_segs(cell_para, paragraph_box.clone(), &styles, self.dpi);
                }
            }
            Some(Control::Shape(shape)) => {
                if let Some(tb) = super::super::helpers::get_textbox_at_mut(shape, cell_idx) {
                    if let Some(cell_para) = tb.paragraphs.get_mut(cell_para_idx) {
                        reflow_line_segs(cell_para, paragraph_box.clone(), &styles, self.dpi);
                    }
                }
            }
            Some(Control::Picture(pic)) => {
                if let Some(ref mut cap) = pic.caption {
                    if let Some(cell_para) = cap.paragraphs.get_mut(cell_para_idx) {
                        reflow_line_segs(cell_para, paragraph_box.clone(), &styles, self.dpi);
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn recalculate_cell_paragraph_vpos_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        start_para: usize,
        ignore_reset_at: Option<usize>,
    ) {
        let styles = &self.styles;
        let dpi = self.dpi;
        let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
        let Some(control) = self.document.sections[section_idx].paragraphs[parent_para_idx]
            .controls
            .get_mut(control_idx)
        else {
            return;
        };
        let paragraphs = match control {
            Control::Table(table) if cell_idx == 65534 => {
                let Some(caption) = table.caption.as_mut() else {
                    return;
                };
                &mut caption.paragraphs
            }
            Control::Table(table) => {
                let Some(cell) = table.cells.get_mut(cell_idx) else {
                    return;
                };
                &mut cell.paragraphs
            }
            Control::Shape(shape) if cell_idx == 65534 => {
                let Some(caption) = Self::shape_caption_mut(shape).as_mut() else {
                    return;
                };
                &mut caption.paragraphs
            }
            Control::Shape(shape) => {
                let Some(textbox) = super::super::helpers::get_textbox_at_mut(shape, cell_idx)
                else {
                    return;
                };
                &mut textbox.paragraphs
            }
            Control::Picture(picture) => {
                let Some(caption) = picture.caption.as_mut() else {
                    return;
                };
                &mut caption.paragraphs
            }
            _ => return,
        };
        recalculate_cell_paragraph_vpos(
            paragraphs,
            start_para,
            ignore_reset_at,
            styles,
            dpi,
            is_hwp3_variant,
        );
    }

    /// [#6639] 각 셀을 한 번 순회한다. 저장 RowBreak 원점은 유지하고 변경된 조각만 갱신한다.
    pub(crate) fn flush_cell_format_vpos(&mut self) {
        use crate::model::identity::walk::{walk, Node};

        if !std::mem::take(&mut self.pending_cell_format_vpos) {
            return;
        }
        let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
        for section in &mut self.document.sections {
            walk(&mut section.paragraphs, |node| {
                let Node::Paragraphs(paragraphs) = node else {
                    return Ok(());
                };
                if !paragraphs.iter().any(|p| p.cell_format_vpos_dirty) {
                    return Ok(());
                }
                // 구조 편집에도 표시가 문단과 함께 이동한다. 좌표 변경 전에 경계를 읽는다.
                for idx in 1..paragraphs.len() {
                    let reset = cell_vpos_resets(&paragraphs[idx - 1], &paragraphs[idx]);
                    paragraphs[idx].cell_vpos_reset = Some(reset);
                }
                let stops: Vec<usize> = paragraphs
                    .windows(2)
                    .enumerate()
                    .filter_map(|(idx, pair)| {
                        cell_vpos_resets(&pair[0], &pair[1]).then_some(idx + 1)
                    })
                    .chain(std::iter::once(paragraphs.len()))
                    .collect();
                let mut start = 0;
                for stop in stops {
                    let fragment = &mut paragraphs[start..stop];
                    let first = fragment.iter().position(|p| p.cell_format_vpos_dirty);
                    for para in fragment.iter_mut() {
                        para.cell_format_vpos_dirty = false;
                    }
                    if let Some(first) = first {
                        apply_cell_vpos_ladder(
                            fragment,
                            first,
                            fragment.len(),
                            &self.styles,
                            self.dpi,
                            is_hwp3_variant,
                        );
                    }
                    start = stop;
                }
                Ok(())
            })
            .expect("cell formatting traversal is infallible");
        }
    }

    /// [#4138] 표 셀의 vpos 사다리를 처음부터 끝까지 단조 재구축한다.
    ///
    /// `recalculate_cell_paragraph_vpos` 는 저장 vpos 역행을 RowBreak 조각 경계
    /// 신호로 존중해 그 앞에서 멈춘다. 셀 폭이 바뀌어 **모든** 문단을 재래핑한
    /// 직후에는 저장 경계 자체가 옛 폭 기준이라 더 이상 신호가 아니므로, 정지
    /// 없이 전 구간을 재배치한다. 간격 계산은 텍스트 편집 경로와 동일하다.
    pub(crate) fn rebuild_table_cell_vpos_ladder_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) {
        let styles = &self.styles;
        let dpi = self.dpi;
        let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
        let Some(Control::Table(table)) = self.document.sections[section_idx].paragraphs
            [parent_para_idx]
            .controls
            .get_mut(control_idx)
        else {
            return;
        };
        let Some(cell) = table.cells.get_mut(cell_idx) else {
            return;
        };
        let stop_para = cell.paragraphs.len();
        // Width reflow deliberately discards the old fragment coordinate frames.
        for para in &mut cell.paragraphs {
            para.cell_vpos_reset = Some(false);
        }
        apply_cell_vpos_ladder(
            &mut cell.paragraphs,
            0,
            stop_para,
            styles,
            dpi,
            is_hwp3_variant,
        );
    }

    /// [#2755] 컨트롤+cell_idx 로부터 셀 폭·좌우 패딩(HWPUNIT)을 해석한다.
    ///
    /// `reflow_cell_paragraph`(flat)와 `reflow_cell_paragraph_by_path`(중첩)가 공유한다.
    /// `None` = 표/글상자/그림 캡션이 아니거나 대상 셀/텍스트박스가 없음.
    pub(crate) fn table_cell_reflow_metrics(
        table: &crate::model::table::Table,
    ) -> Vec<CellReflowMetrics> {
        table
            .cells
            .iter()
            .zip(table.paragraph_frame_owner_widths())
            .map(|(cell, width)| {
                let padding = cell.paragraph_frame_padding(&table.padding);
                CellReflowMetrics::new(
                    width,
                    padding.left,
                    padding.right,
                    cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                )
            })
            .collect()
    }

    pub(crate) fn cell_metrics_for_control(
        control: &Control,
        cell_idx: usize,
    ) -> Option<CellReflowMetrics> {
        match control {
            Control::Table(table) => {
                if cell_idx == 65534 {
                    // 표 캡션: Top/Bottom 은 max_width, Left/Right 는 width.
                    let cap = table.caption.as_ref()?;
                    use crate::model::shape::CaptionDirection;
                    let w = match cap.direction {
                        CaptionDirection::Left | CaptionDirection::Right => cap.width,
                        _ => cap.max_width,
                    };
                    Some(CellReflowMetrics::new(w as i32, 0, 0, false))
                } else {
                    let cell = table.cells.get(cell_idx)?;
                    let owner_widths = table.paragraph_frame_owner_widths();
                    let width = *owner_widths.get(cell_idx)?;
                    let padding = cell.paragraph_frame_padding(&table.padding);
                    Some(CellReflowMetrics::new(
                        width,
                        padding.left,
                        padding.right,
                        cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                    ))
                }
            }
            Control::Shape(shape) if cell_idx == 65534 => {
                // 도형 캡션도 표 캡션처럼 Top/Bottom 은 max_width, Left/Right 는 width.
                let cap = Self::shape_caption_ref(shape)?;
                use crate::model::shape::CaptionDirection;
                let w = match cap.direction {
                    CaptionDirection::Left | CaptionDirection::Right => cap.width,
                    _ => cap.max_width,
                };
                Some(CellReflowMetrics::new(w as i32, 0, 0, false))
            }
            Control::Shape(shape) => {
                let tb = super::super::helpers::get_textbox_at(shape, cell_idx)?;
                let owner = shape.textbox_shape_at(cell_idx)?;
                // 묶음 자식은 독립 개체 common.sz가 없으며 orgSz와 합성 변환이 물리 프레임을 정한다.
                // layout_group_child와 같은 원본 폭을 쓰고, 바깥 Group의 폭으로 재래핑하지 않는다.
                let width = if matches!(shape.as_ref(), crate::model::shape::ShapeObject::Group(_))
                {
                    let attr = owner.shape_attr();
                    (attr.original_width as f64 * attr.render_sx.abs()) as i32
                } else {
                    owner.common().width as i32
                };
                Some(CellReflowMetrics::new(
                    width,
                    tb.margin_left,
                    tb.margin_right,
                    false,
                ))
            }
            Control::Picture(pic) => {
                let width = pic.caption.as_ref().map_or(pic.common.width, |caption| {
                    caption.text_width(pic.common.width, &pic.common.margin)
                });
                Some(CellReflowMetrics::new(width as i32, 0, 0, false))
            }
            _ => None,
        }
    }

    /// [#2755] path 의 CellPathEntry 사슬을 따라 **최내곽** 셀의 폭·좌우 패딩(HWPUNIT)을
    /// 해석한다. 마지막 엔트리를 제외한 각 엔트리에서 다음 중첩 컨트롤을 담은 컨테이너
    /// 문단(`cell_para_idx`)으로 하강한다 — `get_cell_paragraphs_mut_by_path` 의 불변 짝이다.
    pub(crate) fn resolve_innermost_cell_metrics(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Option<CellReflowMetrics> {
        let mut para = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(parent_para_idx)?;
        for (i, &(ctrl_idx, cell_idx, cell_para_idx)) in path.iter().enumerate() {
            let control = para.controls.get(ctrl_idx)?;
            if i + 1 == path.len() {
                if matches!(control, Control::Header(_) | Control::Footer(_)) {
                    // 머리말·꼬리말 영역 폭 = 쪽 글 영역 폭(`reflow_hf_paragraph`와 같다).
                    let page_def = &self
                        .document
                        .sections
                        .get(section_idx)?
                        .section_def
                        .page_def;
                    let width = page_def.layout_stored_body_width();
                    return (cell_idx == 0).then_some(CellReflowMetrics::new(width, 0, 0, false));
                }
                if matches!(control, Control::Footnote(_) | Control::Endnote(_)) {
                    // 각주·미주 글 폭 = 각주를 그린 단 폭, 없으면 쪽 글 영역 폭
                    // (`reflow_footnote_paragraph`와 같다). 셀 안 주석도 쪽 영역에 모아 그린다.
                    let width = (i == 0)
                        .then(|| {
                            self.footnote_column_frame_width(section_idx, parent_para_idx, ctrl_idx)
                        })
                        .flatten()
                        .map(|px| crate::renderer::px_to_hwpunit(px, self.dpi))
                        .or_else(|| {
                            let page_def = &self
                                .document
                                .sections
                                .get(section_idx)?
                                .section_def
                                .page_def;
                            Some(page_def.layout_stored_body_width())
                        })?;
                    return (cell_idx == 0).then_some(CellReflowMetrics::new(width, 0, 0, false));
                }
                return Self::cell_metrics_for_control(control, cell_idx);
            }
            para = match control {
                Control::Table(t) if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL => {
                    t.caption.as_ref()?.paragraphs.get(cell_para_idx)?
                }
                Control::Table(t) => t.cells.get(cell_idx)?.paragraphs.get(cell_para_idx)?,
                Control::Shape(s) => super::super::helpers::get_textbox_at(s, cell_idx)?
                    .paragraphs
                    .get(cell_para_idx)?,
                Control::Picture(p) => p.caption.as_ref()?.paragraphs.get(cell_para_idx)?,
                Control::Header(_) | Control::Footer(_) if cell_idx == 0 => {
                    control.header_footer_paragraphs()?.get(cell_para_idx)?
                }
                Control::Footnote(note) if cell_idx == 0 => note.paragraphs.get(cell_para_idx)?,
                Control::Endnote(note) if cell_idx == 0 => note.paragraphs.get(cell_para_idx)?,
                _ => return None,
            };
        }
        None
    }

    /// [#2755] path 기반 셀 리플로우 (깊이 ≥ 2 중첩 표 지원).
    ///
    /// `reflow_cell_paragraph`(flat)는 최외곽 표만 리플로우한다. 이 변형은 path 의
    /// CellPathEntry 사슬로 **최내곽** 셀의 폭을 해석하고, 그 폭으로 최내곽 셀의
    /// `cell_para_idx` 문단을 재래핑한다. 깊이 1 에서는 flat 형제와 동일한 결과를 낸다.
    pub(crate) fn reflow_cell_paragraph_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        cell_para_idx: usize,
    ) {
        use crate::renderer::hwpunit_to_px;

        let Some(metrics) = self.resolve_innermost_cell_metrics(section_idx, parent_para_idx, path)
        else {
            return;
        };
        let styles = self.resolve_render_styles();
        let dpi = self.dpi;
        let available_width = hwpunit_to_px(
            metrics.width.saturating_sub(metrics.horizontal_padding),
            dpi,
        )
        .max(0.0);

        // 머리말·꼬리말과 각주·미주 문단은 그 편집 경로(`reflow_hf_paragraph`,
        // `reflow_footnote_paragraph`)와 같은 상자로 다시 짠다.
        let story = self.is_story_path(section_idx, parent_para_idx, path);
        let Ok(paras) = self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)
        else {
            return;
        };
        if Self::project_cell_square_picture_band(
            paras,
            available_width,
            Some(cell_para_idx),
            &styles,
            dpi,
        ) {
            return;
        }
        let Some(cell_para) = paras.get_mut(cell_para_idx) else {
            return;
        };
        let para_style = styles.para_styles.get(cell_para.para_shape_id as usize);
        let paragraph_box = if story {
            let margins = para_style.map_or(0.0, |s| s.margin_left + s.margin_right);
            ParagraphBox::content_width_px((available_width - margins).max(0.0), dpi)
        } else {
            ParagraphBox::content_for_style(available_width, para_style, dpi)
                .with_line_wrap_squeeze(metrics.squeeze)
        };
        // 셀 내용 상자 — 열이 없으므로 미스냅.
        reflow_line_segs(cell_para, paragraph_box, &styles, dpi);
        cell_para.cell_lines_edited = true;
    }

    /// [#2755] path 기반 셀 문단 vpos 재계산 (깊이 ≥ 2 중첩 표 지원).
    /// `recalculate_cell_paragraph_vpos_native` 의 path 변형.
    pub(crate) fn recalculate_cell_paragraph_vpos_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_para: usize,
        ignore_reset_at: Option<usize>,
    ) {
        let styles = self.resolve_render_styles();
        let dpi = self.dpi;
        let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
        if let Ok(paras) = self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)
        {
            recalculate_cell_paragraph_vpos(
                paras,
                start_para,
                ignore_reset_at,
                &styles,
                dpi,
                is_hwp3_variant,
            );
        }
    }

    // ─── Phase 3 네이티브 구현: 커서 이동 API ─────────────────

    // [#5769] 통합 테스트(tests/cases/)에서 직접 호출하기 위해 pub 로 확장.
    // wasm_api.rs:6331 의 pub fn delete_range 래퍼는 wasm_bindgen 이므로
    // Rust 테스트에서 호출 불가 — 동일 동작의 native 경로를 공개한다.
    pub fn delete_range_native(
        &mut self,
        section_idx: usize,
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
        cell_ctx: Option<(usize, usize, usize)>,
    ) -> Result<String, HwpError> {
        self.delete_range_internal(
            section_idx,
            start_para,
            start_offset,
            end_para,
            end_offset,
            cell_ctx,
            None,
            None,
        )
    }

    /// 본문 선택을 복사와 같은 캐럿 축으로 지운다. 셀의 경계 개체는 이 API의 범위 밖이다.
    pub fn delete_range_logical_native(
        &mut self,
        section_idx: usize,
        start_para: usize,
        start_logical: usize,
        end_para: usize,
        end_logical: usize,
    ) -> Result<String, HwpError> {
        if start_para > end_para || (start_para == end_para && start_logical > end_logical) {
            return Err(HwpError::RenderError(
                "시작 위치가 끝 위치보다 뒤에 있음".into(),
            ));
        }
        let para = |index| {
            self.document
                .sections
                .get(section_idx)
                .and_then(|section| section.paragraphs.get(index))
        };
        for (index, logical) in [(start_para, start_logical), (end_para, end_logical)] {
            let p = para(index)
                .ok_or_else(|| HwpError::RenderError("지울 본문 위치를 확인해 주세요".into()))?;
            if logical > logical_paragraph_length(p) {
                return Err(HwpError::RenderError(
                    "지울 캐럿 위치를 확인해 주세요".into(),
                ));
            }
            // 문단 끝의 빈 선택을 개체 뒤 경계로 승격하면 떠 있는 개체가 지워진다.
            if start_para == end_para && start_logical == end_logical {
                return Ok(super::super::helpers::json_ok_with(&format!(
                    "\"paraIdx\":{},\"charOffset\":{}",
                    start_para, start_logical
                )));
            }
            if super::clipboard::has_only_inline_forms(p) {
                continue;
            }
            {
                let positions = p.control_text_positions();
                if logical < logical_paragraph_length(p)
                    && p.controls.iter().enumerate().any(|(ci, control)| {
                        Paragraph::is_split_movable_control(control)
                            && logical > text_to_split_logical_offset(p, positions[ci], false)
                            && logical < text_to_split_logical_offset(p, positions[ci], true)
                            && p.controls.iter().enumerate().any(|(other, control)| {
                                other != ci
                                    && Paragraph::is_split_movable_control(control)
                                    && positions[other] == positions[ci]
                            })
                    })
                {
                    return Err(HwpError::RenderError(
                        "같은 자리의 여러 개체 사이 경계는 아직 지원하지 않습니다".into(),
                    ));
                }
            }
        }
        let start = para(start_para).map_or((start_logical, false), |p| {
            logical_to_text_offset(p, start_logical)
        });
        let mut end = para(end_para).map_or((end_logical, false), |p| {
            logical_to_text_offset(p, end_logical)
        });
        end.1 |= para(end_para).is_some_and(|p| end_logical >= logical_paragraph_length(p));
        self.delete_range_internal(
            section_idx,
            start_para,
            start.0,
            end_para,
            end.0,
            None,
            Some((start.1, end.1)),
            Some((start_logical, end_logical)),
        )?;
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":{}",
            start_para, start_logical
        )))
    }

    fn delete_body_paragraph_range(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        start: (usize, bool),
        end: (usize, bool),
        selected: &[usize],
        logical_boundaries: bool,
        form_logical_range: Option<(usize, usize)>,
    ) -> Result<(), HwpError> {
        if let Some((from, to)) = form_logical_range {
            let paragraph = &mut self.document.sections[section_idx].paragraphs[para_idx];
            let suffix = paragraph.split_at(to);
            paragraph.split_at(from);
            paragraph.merge_from(&suffix);
            return Ok(());
        }
        if !logical_boundaries {
            delete_paragraph_boundary(
                &mut self.document.sections[section_idx].paragraphs[para_idx],
                start.0,
                end.0,
                true,
            );
            return Ok(());
        }
        if selected.is_empty() {
            crate::document_core::queries::memo_query::delete_text_at_keeping_memos(
                &mut self.document.sections[section_idx].paragraphs[para_idx],
                start.0,
                end.0.saturating_sub(start.0),
            );
            return Ok(());
        }
        let reflowed = self.text_reflowed_table_control_indices_at(section_idx, para_idx);
        self.forget_text_reflowed_tables_in_paragraph_at(section_idx, para_idx);
        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];
        let from = text_to_split_logical_offset(para, start.0, start.1);
        let to = text_to_split_logical_offset(para, end.0, end.1);
        // 문단 끝의 떠 있는 개체는 캐럿 칸이 없으므로 뒤 조각으로 남기지 않는다.
        let suffix = (!(end.1 && end.0 >= para.text.chars().count())).then(|| para.split_at(to));
        let _ = para.split_at(from);
        if let Some(suffix) = suffix {
            para.merge_from(&suffix);
        }
        let kept: Vec<usize> = reflowed
            .into_iter()
            .filter(|index| !selected.contains(index))
            .map(|index| index - selected.iter().filter(|&&removed| removed < index).count())
            .collect();
        self.inherit_text_reflowed_table_controls(section_idx, para_idx, 0, &kept)
    }

    fn delete_range_internal(
        &mut self,
        section_idx: usize,
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
        cell_ctx: Option<(usize, usize, usize)>,
        boundaries: Option<(bool, bool)>,
        form_logical_offsets: Option<(usize, usize)>,
    ) -> Result<String, HwpError> {
        // 인덱스/범위 검증 — section_idx 범위, start/end para 범위, 뒤집힌 오프셋(start > end)
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        if start_para > end_para {
            return Err(HwpError::RenderError(format!(
                "시작 문단 {} 이 끝 문단 {} 보다 뒤에 있습니다",
                start_para, end_para
            )));
        }
        if start_para == end_para && start_offset > end_offset {
            return Err(HwpError::RenderError(format!(
                "시작 오프셋 {} 이 끝 오프셋 {} 보다 뒤에 있습니다",
                start_offset, end_offset
            )));
        }
        if cell_ctx.is_none() {
            let para_count = self.document.sections[section_idx].paragraphs.len();
            if start_para >= para_count || end_para >= para_count {
                return Err(HwpError::RenderError(format!(
                    "문단 인덱스 범위 초과 (start={}, end={}, 총 {}개)",
                    start_para, end_para, para_count
                )));
            }
        }

        let (start_after, end_after) = boundaries.unwrap_or((false, false));
        let mut first_controls = Vec::new();
        let mut last_controls = Vec::new();
        let mut first_form_range = None;
        let mut last_form_range = None;
        if cell_ctx.is_none() {
            if let Some((from, to)) = form_logical_offsets {
                let paragraphs = &self.document.sections[section_idx].paragraphs;
                if super::clipboard::has_only_inline_forms(&paragraphs[start_para]) {
                    let end = if start_para == end_para {
                        to
                    } else {
                        logical_paragraph_length(&paragraphs[start_para])
                    };
                    validate_form_boundary_metadata(&paragraphs[start_para], from, end)?;
                    first_form_range = Some((from, end));
                }
                if start_para != end_para
                    && super::clipboard::has_only_inline_forms(&paragraphs[end_para])
                {
                    validate_form_boundary_metadata(&paragraphs[end_para], 0, to)?;
                    last_form_range = Some((0, to));
                }
            }
        }

        // 글자 축 API도 지원하지 않는 필드·개체 경계를 바꾸기 전에 거절한다.
        if boundaries.is_none() && cell_ctx.is_none() {
            let paragraphs = &self.document.sections[section_idx].paragraphs;
            let first_end = if start_para == end_para {
                (
                    end_offset,
                    end_offset >= paragraphs[end_para].text.chars().count(),
                )
            } else {
                (paragraphs[start_para].text.chars().count(), true)
            };
            boundary_controls_to_delete(&paragraphs[start_para], (start_offset, false), first_end)?;
            if start_para != end_para {
                boundary_controls_to_delete(
                    &paragraphs[end_para],
                    (0, false),
                    (
                        end_offset,
                        end_offset >= paragraphs[end_para].text.chars().count(),
                    ),
                )?;
            }
        }
        if boundaries.is_some() && cell_ctx.is_none() {
            let paragraphs = &self.document.sections[section_idx].paragraphs;
            let first_end = if start_para == end_para {
                (end_offset, end_after)
            } else {
                (paragraphs[start_para].text.chars().count(), true)
            };
            if first_form_range.is_none() {
                first_controls = boundary_controls_to_delete(
                    &paragraphs[start_para],
                    (start_offset, start_after),
                    first_end,
                )?;
            }
            if start_para != end_para && last_form_range.is_none() {
                last_controls = boundary_controls_to_delete(
                    &paragraphs[end_para],
                    (0, false),
                    (end_offset, end_after),
                )?;
            }
        }

        if let Some((ppi, ci, cei)) = cell_ctx {
            let changed = if cei == 65534 && start_para == end_para {
                // 기존 flat API의 표 캡션 문단 주소도 그대로 받는다.
                let paragraph =
                    self.get_cell_paragraph_mut(section_idx, ppi, ci, cei, start_para)?;
                let mut paragraphs = vec![paragraph.clone()];
                let changed = delete_cell_range(&mut paragraphs, 0, start_offset, 0, end_offset)?;
                if changed {
                    *paragraph = paragraphs.remove(0);
                }
                changed
            } else {
                let paragraphs =
                    self.get_cell_paragraphs_mut_by_path(section_idx, ppi, &[(ci, cei, 0)])?;
                delete_cell_range(paragraphs, start_para, start_offset, end_para, end_offset)?
            };
            if !changed {
                return Ok(super::super::helpers::json_ok_with(&format!(
                    "\"paraIdx\":{},\"charOffset\":{}",
                    start_para, start_offset
                )));
            }
            self.document.sections[section_idx].raw_stream = None;
            self.reflow_cell_paragraph(section_idx, ppi, ci, cei, start_para);

            // 부모 컨트롤 dirty 마킹 + 재페이지네이션
            self.mark_cell_control_dirty(section_idx, ppi, ci);
            self.mark_section_dirty(section_idx);
            self.paginate_if_needed();
            self.event_log.push(DocumentEvent::CellTextChanged {
                section: section_idx,
                para: ppi,
                ctrl: ci,
                cell: cei,
            });
            Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":{}",
                start_para, start_offset
            )))
        } else {
            // 셀 경로 검증 실패는 원시 저장 스트림에도 영향을 주지 않는다.
            let retained_origin = self.terminal_float_edit_origin(section_idx, start_para);
            let mut reflowed_split_float = None;
            self.document.sections[section_idx].raw_stream = None;
            // ─── 본문 deleteRange ───
            if start_para == end_para {
                // 같은 문단 내 삭제
                let count = end_offset - start_offset;
                if count > 0
                    || !first_controls.is_empty()
                    || first_form_range.is_some_and(|(from, to)| from < to)
                {
                    self.delete_body_paragraph_range(
                        section_idx,
                        start_para,
                        (start_offset, start_after),
                        (end_offset, end_after),
                        &first_controls,
                        boundaries.is_some(),
                        first_form_range,
                    )?;
                    // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
                    let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
                        &self.document.sections[section_idx].paragraphs[start_para],
                    );
                    self.reflow_body_edit_vpos(
                        section_idx,
                        start_para,
                        stored_end_for_reset,
                        retained_origin,
                    );
                }
                // 변경 문단만 재구성
                self.recompose_paragraph(section_idx, start_para);
            } else {
                // [#9593] 뒤 문단의 저장 첫 줄은 끝 문단의 끝 기준이다. 아래 병합(`merge_from`)은 끝 문단의 줄을
                // 가져오지 않으므로, 끝 문단을 고치기 전에 그 저장 흐름 end 를 잰다. 시작 문단 end 로 재면
                // 지운 문단들의 높이가 다음 위아래 배치 개체 문단의 #8440 점유로 더해진다.
                // 시작~끝 문단 사이에 쪽·단 리셋(저장 첫 줄이 앞 문단 end 보다 위)이 있으면 끝 문단 end 는 새 쪽
                // 좌표라, 앞 쪽에 남는 합친 문단 뒤의 리셋 판별에 쓸 수 없다 — 그때는 지금처럼 시작 문단 end.
                let (end_stored_end, deleted_page_prefix) = {
                    let paras = &self.document.sections[section_idx].paragraphs;
                    let one_flow = (start_para + 1..=end_para).all(|k| {
                        match (
                            paras[k].line_segs.first().map(|ls| ls.vertical_pos),
                            crate::renderer::composer::paragraph_flow_end(&paras[k - 1]),
                        ) {
                            (Some(first), Some(prev_end)) => first >= prev_end,
                            _ => false,
                        }
                    });
                    if one_flow {
                        (
                            crate::renderer::composer::paragraph_flow_end(&paras[end_para]),
                            None,
                        )
                    } else {
                        let prefix = paras.get(end_para + 1).and_then(|next| {
                            let explicit_page_break = [&paras[end_para], next].iter().any(|para| {
                                self.styles
                                    .para_styles
                                    .get(para.para_shape_id as usize)
                                    .is_some_and(|style| style.page_break_before)
                            });
                            if explicit_page_break {
                                return None;
                            }
                            stored_vertical_frame::deleted_page_prefix(
                                &paras[end_para - 1],
                                &paras[end_para],
                                next,
                            )
                        });
                        (None, prefix)
                    }
                };
                let float_page_break = end_stored_end.and_then(|_| {
                    if self.dirty_sections.get(section_idx).copied() != Some(false) {
                        return None;
                    }
                    StoredFloatPageBreak::capture(
                        &self.document.sections[section_idx].paragraphs,
                        end_para + 1,
                        &self.pagination.get(section_idx)?.pages,
                        &self.styles,
                        self.dpi,
                    )
                });
                let following_split_float = end_stored_end.and_then(|_| {
                    if self.dirty_sections.get(section_idx).copied() != Some(false) {
                        return None;
                    }
                    stored_vertical_frame::following_split_float_origin(
                        &self.document.sections[section_idx].paragraphs,
                        end_para,
                        &self.pagination.get(section_idx)?.pages,
                        &self.styles,
                        self.dpi,
                    )
                });
                // 1) 마지막 문단 앞부분 삭제
                self.delete_body_paragraph_range(
                    section_idx,
                    end_para,
                    (0, false),
                    (end_offset, end_after),
                    &last_controls,
                    boundaries.is_some(),
                    last_form_range,
                )?;
                // 2) 중간 문단 역순 제거 (composed도 동기)
                for mid_para in (start_para + 1..end_para).rev() {
                    self.forget_text_reflowed_tables_in_paragraph_at(section_idx, mid_para);
                    self.document.sections[section_idx]
                        .paragraphs
                        .remove(mid_para);
                    self.remove_composed_paragraph(section_idx, mid_para);
                }
                // 3) 첫 문단 뒷부분 삭제
                {
                    let para_len = self.document.sections[section_idx].paragraphs[start_para]
                        .text
                        .chars()
                        .count();
                    self.delete_body_paragraph_range(
                        section_idx,
                        start_para,
                        (start_offset, start_after),
                        (para_len, true),
                        &first_controls,
                        boundaries.is_some(),
                        first_form_range,
                    )?;
                }
                // 4) 첫-마지막 문단 병합 (마지막 문단이 이제 start_para+1에 위치)
                if start_para + 1 < self.document.sections[section_idx].paragraphs.len() {
                    let source_table_controls =
                        self.text_reflowed_table_control_indices_at(section_idx, start_para + 1);
                    let control_offset = self.document.sections[section_idx].paragraphs[start_para]
                        .controls
                        .len();
                    self.forget_text_reflowed_tables_in_paragraph_at(section_idx, start_para + 1);
                    let next = self.document.sections[section_idx]
                        .paragraphs
                        .remove(start_para + 1);
                    self.remove_composed_paragraph(section_idx, start_para + 1);
                    self.document.sections[section_idx].paragraphs[start_para].merge_from(&next);
                    self.inherit_text_reflowed_table_controls(
                        section_idx,
                        start_para,
                        control_offset,
                        &source_table_controls,
                    )?;
                }
                // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처([#9593] 끝 문단 기준, 줄이 없으면 시작 문단).
                let stored_end_for_reset = end_stored_end.or_else(|| {
                    crate::renderer::composer::paragraph_flow_end(
                        &self.document.sections[section_idx].paragraphs[start_para],
                    )
                });
                self.reflow_body_edit_vpos(
                    section_idx,
                    start_para,
                    stored_end_for_reset,
                    retained_origin,
                );
                // 표가 같은 쪽에서 위로 이동하면 예전 셀의 재시작 좌표는
                // 새 높이 예산의 컷을 결정할 수 없다. 저장에도 실제 컷을 전달한다.
                if let Some(source) = following_split_float {
                    let host = &self.document.sections[section_idx].paragraphs[start_para + 1];
                    if host
                        .line_segs
                        .first()
                        .is_some_and(|line| line.vertical_pos < source.source_origin)
                    {
                        if let Some(Control::Table(table)) = host.controls.get(source.control_index)
                        {
                            let key = super::super::TableTextReflowKey::from_table(table);
                            self.render_normalization
                                .text_reflowed_tables
                                .insert_body_shift(key);
                            reflowed_split_float = Some(source);
                        }
                    }
                }
                // [#9593] 앞 쪽에 합쳐진 줄의 높이를 새 쪽에 다시 남기지 않는다.
                // 표 호스트부터의 저장 리셋은 유지하고 새 쪽의 남은 줄 원점만 옮긴다.
                if let Some(prefix) = deleted_page_prefix {
                    let section = &mut self.document.sections[section_idx];
                    let body_height = PageAreas::from_page_def(&section.section_def.page_def)
                        .body_area
                        .height();
                    let paragraphs = &mut section.paragraphs;
                    let column = Self::find_column_def_for_paragraph(paragraphs, start_para);
                    if column.column_count <= 1
                        && crate::renderer::composer::paragraph_flow_end(&paragraphs[start_para])
                            .is_some_and(|end| end <= body_height)
                        && paragraphs[start_para + 1]
                            .line_segs
                            .first()
                            .is_some_and(|line| line.vertical_pos == prefix)
                    {
                        stored_vertical_frame::remove_stored_page_prefix(
                            &mut paragraphs[start_para + 1..],
                            prefix,
                        );
                    }
                }
                if let Some(page_break) = float_page_break {
                    let _ = page_break.reflow(
                        &mut self.document.sections[section_idx].paragraphs[start_para + 1..],
                    );
                }
                // 병합된 문단 재구성
                self.recompose_paragraph(section_idx, start_para);
            }

            // 재페이지네이션
            self.paginate_if_needed();
            if let Some(source) = reflowed_split_float {
                let host = start_para + 1;
                let shift = self.pagination.get(section_idx).and_then(|pagination| {
                    stored_vertical_frame::recut_float_tail_shift(
                        &self.document.sections[section_idx].paragraphs,
                        host,
                        source,
                        &pagination.pages,
                        &self.styles,
                        self.dpi,
                    )
                });
                if let Some(shift) = shift {
                    stored_vertical_frame::remove_stored_page_prefix(
                        &mut self.document.sections[section_idx].paragraphs[host + 1..],
                        shift,
                    );
                    self.recompose_section(section_idx);
                    self.paginate_if_needed();
                }
            }

            // 캐럿 위치 갱신
            self.document.doc_properties.caret_list_id = section_idx as u32;
            self.document.doc_properties.caret_para_id = start_para as u32;

            self.event_log.push(DocumentEvent::TextDeleted {
                section: section_idx,
                para: start_para,
                offset: start_offset,
                count: 0,
            });
            Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":{}",
                start_para, start_offset
            )))
        }
    }

    /// 표 셀에 대한 가변 참조를 얻는다.
    pub(crate) fn get_cell_mut(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<&mut crate::model::table::Cell, HwpError> {
        let section = &mut self.document.sections[section_idx];
        let para = section.paragraphs.get_mut(parent_para_idx).ok_or_else(|| {
            HwpError::RenderError(format!("부모 문단 인덱스 {} 범위 초과", parent_para_idx))
        })?;
        let ctrl = para.controls.get_mut(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        match ctrl {
            Control::Table(ref mut table) => table
                .cells
                .get_mut(cell_idx)
                .ok_or_else(|| HwpError::RenderError(format!("셀 인덱스 {} 범위 초과", cell_idx))),
            _ => Err(HwpError::RenderError(
                "테이블 컨트롤이 아닙니다".to_string(),
            )),
        }
    }

    // ─── Phase 4 네이티브 끝 ────────────────────────────────

    // ─── Phase 3 네이티브 끝 ─────────────────────────────────

    /// 표 셀 내부 문단에 대한 불변 참조를 얻는다.
    pub(crate) fn get_cell_paragraph_ref(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Option<&crate::model::paragraph::Paragraph> {
        let para = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(parent_para_idx)?;
        match para.controls.get(control_idx)? {
            Control::Table(table) => {
                if cell_idx == 65534 {
                    return table.caption.as_ref()?.paragraphs.get(cell_para_idx);
                }
                table.cells.get(cell_idx)?.paragraphs.get(cell_para_idx)
            }
            Control::Shape(shape) if cell_idx == 65534 => Self::shape_caption_ref(shape)?
                .paragraphs
                .get(cell_para_idx),
            Control::Shape(shape) => super::super::helpers::get_textbox_at(shape, cell_idx)?
                .paragraphs
                .get(cell_para_idx),
            Control::Picture(pic) => pic.caption.as_ref()?.paragraphs.get(cell_para_idx),
            _ => None,
        }
    }

    /// 문단을 분할한다.
    ///
    /// `restore_meta` 는 병합 undo 전용이다 — 병합으로 사라졌던 문단의 스코프
    /// 메타데이터를 새 문단에 되돌린다. 일반 Enter 분할은 `None` 으로 앞 문단의
    /// 서식을 잇는다 (Task #2342).
    pub fn split_paragraph_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        restore_meta: Option<ParaMeta>,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }

        if char_offset == 0
            && is_empty_topbottom_table_anchor_for_enter(
                &self.document.sections[section_idx].paragraphs[para_idx],
            )
        {
            self.document.sections[section_idx].raw_stream = None;
            let new_para_idx = para_idx + 1;
            let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
            let mut new_para = empty_paragraph_after_table_anchor(
                &self.document.sections[section_idx].paragraphs[para_idx],
            );
            if let Some(meta) = restore_meta {
                restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
            }
            self.document.sections[section_idx]
                .paragraphs
                .insert(new_para_idx, new_para);

            let old_col = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(para_idx))
                .copied()
                .unwrap_or(0);
            self.reflow_paragraph(section_idx, new_para_idx);
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                para_idx,
                Some(new_para_idx..new_para_idx + 1),
                crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.insert_composed_paragraph(section_idx, new_para_idx);
            self.paginate_if_needed();

            for _ in 0..2 {
                let new_col = self
                    .para_column_map
                    .get(section_idx)
                    .and_then(|m| m.get(para_idx))
                    .copied()
                    .unwrap_or(0);
                if new_col == old_col {
                    break;
                }
                self.reflow_paragraph(section_idx, new_para_idx);
                let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
                crate::renderer::composer::recalculate_section_vpos_with_start(
                    &mut self.document.sections[section_idx].paragraphs,
                    para_idx,
                    Some(new_para_idx..new_para_idx + 1),
                    crate::renderer::composer::SectionReflowStart::keeping_lead(
                        None,
                        successor_lead,
                    ),
                    &self.styles,
                    self.dpi,
                    doc_hwp3_layout,
                );
                self.recompose_paragraph(section_idx, new_para_idx);
                self.paginate_if_needed();
            }

            self.event_log.push(DocumentEvent::ParagraphSplit {
                section: section_idx,
                para: para_idx,
                offset: char_offset,
            });
            return Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":0",
                new_para_idx
            )));
        }

        let split_lead = self.lead_taken_by_split(section_idx, para_idx, char_offset);

        let square_ole_enter_chain = {
            let paragraphs = &self.document.sections[section_idx].paragraphs;
            (char_offset == 0)
                .then(|| square_ole_wrap_chain_for_enter(paragraphs, para_idx))
                .flatten()
        };
        if let Some(chain) = square_ole_enter_chain {
            self.document.sections[section_idx].raw_stream = None;
            let new_para_idx = para_idx + 1;
            // [Task #2299] 판정 기준을 실제 배치 기준과 일치시킨다: vpos 재계산이
            // 신규 문단을 anchor end + 문단 여백 gap 에 배치하므로, gap 을 빼고
            // 판정하면 wrap 영역 바깥(bottom_vpos 이하)에 wrap-줄 폭 문단이 놓인다.
            let anchor = &self.document.sections[section_idx].paragraphs[para_idx];
            // 신규 문단은 anchor 서식을 상속하므로(gap = anchor.after + anchor.before)
            // hwp3 변환은 spacing_before 성분에만 적용한다 — recalc 의 boundary_gap
            // 과 동일 산식.
            let enter_gap = {
                let (after, before) = self
                    .styles
                    .para_styles
                    .get(anchor.para_shape_id as usize)
                    .map(|style| (style.spacing_after, style.spacing_before))
                    .unwrap_or((0.0, 0.0));
                let before = crate::renderer::hwp3_variant_flow_spacing_before(
                    before,
                    self.document.layout_profile().hwp3_layout(),
                );
                crate::renderer::px_to_hwpunit(after + before, self.dpi)
            };
            let next_vpos = next_line_vpos_after_para_for_enter(anchor).saturating_add(enter_gap);
            let keep_wrap_zone = next_vpos < chain.bottom_vpos;
            let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
            let mut new_para = if keep_wrap_zone {
                empty_paragraph_after_square_wrap_anchor(
                    &self.document.sections[section_idx].paragraphs[para_idx],
                )
            } else {
                empty_paragraph_after_normal_flow(
                    &self.document.sections[section_idx].paragraphs[para_idx],
                )
            };
            // square-OLE wrap도 merge의 역연산으로 문단을 되살리는 경로다. Enter의
            // 기본 상속은 유지하되, merge undo가 준 원래 문단 메타는 모든 생성 분기에서
            // 동일하게 적용해야 한다 (Task #2342 review).
            if let Some(meta) = restore_meta {
                restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
            }
            self.document.sections[section_idx]
                .paragraphs
                .insert(new_para_idx, new_para);

            if !keep_wrap_zone {
                self.reflow_paragraph(section_idx, new_para_idx);
            }
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                para_idx,
                Some(new_para_idx..new_para_idx + 1),
                crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.insert_composed_paragraph(section_idx, new_para_idx);
            self.paginate_if_needed();

            self.event_log.push(DocumentEvent::ParagraphSplit {
                section: section_idx,
                para: para_idx,
                offset: char_offset,
            });
            return Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":0",
                new_para_idx
            )));
        }

        // 편집 시 raw 스트림 무효화 (재직렬화 유도)
        self.document.sections[section_idx].raw_stream = None;

        // 뒤 표가 차지한 높이는 나누기 전의 문단 끝에서 잰다. 나누면 줄 기록이 한 줄로 줄어, 여러 줄 문단
        // 뒤의 표가 사라진 줄만큼 더 내려간다.
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[para_idx],
        );

        // 문단 분리
        let mut new_para =
            self.document.sections[section_idx].paragraphs[para_idx].split_at(char_offset);
        if let Some(meta) = restore_meta {
            restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
        }

        // 새 문단을 현재 문단 뒤에 삽입
        let new_para_idx = para_idx + 1;
        self.document.sections[section_idx]
            .paragraphs
            .insert(new_para_idx, new_para);

        // 양쪽 문단 리플로우 → vpos 재계산 → 재구성 → 재페이지네이션 + 다단 수렴 루프
        let old_col1 = self
            .para_column_map
            .get(section_idx)
            .and_then(|m| m.get(para_idx))
            .copied()
            .unwrap_or(0);
        self.reflow_paragraph(section_idx, para_idx);
        self.reflow_paragraph(section_idx, new_para_idx);
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            para_idx,
            Some(new_para_idx..new_para_idx + 1),
            crate::renderer::composer::SectionReflowStart {
                split_lead,
                ..crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    None,
                )
            },
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
        self.recompose_paragraph(section_idx, para_idx);
        self.insert_composed_paragraph(section_idx, new_para_idx);
        self.paginate_if_needed();

        for _ in 0..2 {
            let new_col1 = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(para_idx))
                .copied()
                .unwrap_or(0);
            if new_col1 == old_col1 {
                break;
            }
            // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
            let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section_idx].paragraphs[para_idx],
            );
            self.reflow_paragraph(section_idx, para_idx);
            self.reflow_paragraph(section_idx, new_para_idx);
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                para_idx,
                Some(new_para_idx..new_para_idx + 1),
                crate::renderer::composer::SectionReflowStart {
                    split_lead,
                    ..crate::renderer::composer::SectionReflowStart::keeping_lead(
                        stored_end_for_reset,
                        None,
                    )
                },
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.recompose_paragraph(section_idx, para_idx);
            self.recompose_paragraph(section_idx, new_para_idx);
            self.paginate_if_needed();
        }

        self.event_log.push(DocumentEvent::ParagraphSplit {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":0",
            new_para_idx
        )))
    }

    /// 강제 쪽 나누기 삽입 (Ctrl+Enter)
    /// 커서 위치에서 문단을 분할하고, 새 문단에 ColumnBreakType::Page를 설정한다.
    pub fn insert_page_break_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        use crate::model::paragraph::ColumnBreakType;

        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        if para_idx >= self.document.sections[section_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과",
                para_idx
            )));
        }

        self.document.sections[section_idx].raw_stream = None;

        let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
        let split_lead = self.lead_taken_by_split(section_idx, para_idx, char_offset);
        // 문단 분리
        let new_para =
            self.document.sections[section_idx].paragraphs[para_idx].split_at(char_offset);
        let new_para_idx = para_idx + 1;
        self.document.sections[section_idx]
            .paragraphs
            .insert(new_para_idx, new_para);
        self.shift_measured_tables_for_insert(section_idx, new_para_idx);

        // 새 문단에 쪽 나누기 설정
        self.document.sections[section_idx].paragraphs[new_para_idx].column_type =
            ColumnBreakType::Page;
        self.document.sections[section_idx].paragraphs[new_para_idx].raw_break_type = 0x04;

        // 분할된 두 문단 리플로우
        self.reflow_paragraph(section_idx, para_idx);
        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[new_para_idx],
        );
        self.reflow_paragraph(section_idx, new_para_idx);

        // 삽입 지점부터 구역 끝까지 vpos 재계산 (페이지 재배치에 필요)
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            new_para_idx,
            Some(new_para_idx..new_para_idx + 1),
            crate::renderer::composer::SectionReflowStart {
                split_lead,
                ..crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    successor_lead,
                )
            },
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );

        // 전체 구역 재구성 + 재페이지네이션
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();

        self.event_log.push(DocumentEvent::ParagraphSplit {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":0",
            new_para_idx
        )))
    }

    /// CLI/MCP의 문단 앞 쪽 나눔 속성 설정. Ctrl+Enter의 문단 분할과 구분한다.
    /// 기존 텍스트/문단을 보존하고 다른 break 축과 명시적 저장 여부를 함께 갱신한다.
    /// 이미 같은 명시적 속성이 있으면 false를 반환한다.
    pub fn mark_page_break_at_paragraph_start_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<bool, HwpError> {
        use crate::model::paragraph::ColumnBreakType;
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;
        if para.column_type == ColumnBreakType::Page
            && para.raw_break_type & 0x04 != 0
            && !para.page_break_synthesized
        {
            return Ok(false);
        }
        self.document.sections[section_idx].raw_stream = None;
        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];
        para.column_type = ColumnBreakType::Page;
        para.raw_break_type |= 0x04;
        para.page_break_synthesized = false;

        self.reflow_after_paragraph_break_change(section_idx, para_idx);
        Ok(true)
    }

    /// 문단 머리의 명시적 쪽 나눔 속성만 해제한다.
    /// 다른 break 비트와 자연 쪽 경계에서 승격된 소유권은 보존한다.
    pub fn clear_page_break_at_paragraph_start_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<bool, HwpError> {
        use crate::model::paragraph::ColumnBreakType;

        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;
        let has_explicit_page = para.raw_break_type & 0x04 != 0
            || (para.column_type == ColumnBreakType::Page && !para.page_break_synthesized);
        if !has_explicit_page {
            return Ok(false);
        }

        self.document.sections[section_idx].raw_stream = None;
        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];
        para.raw_break_type &= !0x04;
        if !para.page_break_synthesized {
            para.column_type = ColumnBreakType::from_raw_break_type(para.raw_break_type);
        }

        self.reflow_after_paragraph_break_change(section_idx, para_idx);
        Ok(true)
    }

    fn reflow_after_paragraph_break_change(&mut self, section_idx: usize, para_idx: usize) {
        let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[para_idx],
        );
        self.reflow_paragraph(section_idx, para_idx);

        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            para_idx,
            Some(para_idx..para_idx + 1),
            crate::renderer::composer::SectionReflowStart::keeping_lead(
                stored_end_for_reset,
                successor_lead,
            ),
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );

        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();

        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: section_idx,
            para: para_idx,
        });
    }

    /// CLI/MCP의 문단 앞 단 나눔 속성 설정. 사용자 분할 명령과 구분한다.
    /// 쪽/단은 직교하는 저장 비트이며 유효 조판 분류는 파서와 같은 Page 우선이다.
    pub fn mark_column_break_at_paragraph_start_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<bool, HwpError> {
        use crate::model::paragraph::ColumnBreakType;
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;
        if para.raw_break_type & 0x08 != 0 {
            return Ok(false);
        }
        self.document.sections[section_idx].raw_stream = None;
        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];
        // 예전 IR은 명시적 쪽 속성을 enum에만 보관할 수 있다.
        // raw 비트를 만들 때 HWP writer의 enum fallback이 사라지므로 함께 보존한다.
        if para.column_type == ColumnBreakType::Page && !para.page_break_synthesized {
            para.raw_break_type |= 0x04;
        }
        para.raw_break_type |= 0x08;
        para.column_type =
            if para.column_type == ColumnBreakType::Page || para.raw_break_type & 0x04 != 0 {
                ColumnBreakType::Page
            } else {
                ColumnBreakType::Column
            };
        self.reflow_after_paragraph_break_change(section_idx, para_idx);
        Ok(true)
    }

    /// 단 나누기 삽입 (Ctrl+Shift+Enter).
    /// 시작 위치에서도 문단을 분리하고 새 문단에 단 나눔을 설정한다.
    /// 1단 문서에서는 쪽 나누기와 동일하게 동작한다.
    pub fn insert_column_break_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        use crate::model::paragraph::ColumnBreakType;

        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        if para_idx >= self.document.sections[section_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과",
                para_idx
            )));
        }

        self.document.sections[section_idx].raw_stream = None;

        let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
        let split_lead = self.lead_taken_by_split(section_idx, para_idx, char_offset);
        // 문단 분리
        let new_para =
            self.document.sections[section_idx].paragraphs[para_idx].split_at(char_offset);
        let new_para_idx = para_idx + 1;
        self.document.sections[section_idx]
            .paragraphs
            .insert(new_para_idx, new_para);
        self.shift_measured_tables_for_insert(section_idx, new_para_idx);

        // 새 문단에 단 나누기 설정
        self.document.sections[section_idx].paragraphs[new_para_idx].column_type =
            ColumnBreakType::Column;
        self.document.sections[section_idx].paragraphs[new_para_idx].raw_break_type = 0x08;

        // 분할된 두 문단 리플로우
        self.reflow_paragraph(section_idx, para_idx);
        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[new_para_idx],
        );
        self.reflow_paragraph(section_idx, new_para_idx);

        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            new_para_idx,
            Some(new_para_idx..new_para_idx + 1),
            crate::renderer::composer::SectionReflowStart {
                split_lead,
                ..crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    successor_lead,
                )
            },
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );

        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();

        self.event_log.push(DocumentEvent::ParagraphSplit {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":0",
            new_para_idx
        )))
    }

    /// 표 셀(중첩 표 포함) 문단에 단 나누기를 넣는다 (셀 안 Ctrl+Shift+Enter, #9747).
    ///
    /// 한/글 2022는 셀 문단을 캐럿 자리에서 둘로 나누고 뒤 문단에 단 나누기
    /// (HWPX `columnBreak="1"`)를 둔다. 분할은 `split_paragraph_in_cell_by_path`를 그대로
    /// 쓰고, 뒤 문단의 나누기 값은 본문 `insert_column_break_native`와 같다.
    /// `path`는 `...ByPath` API의 셀 경로이고 마지막 단계 문단이 나눌 문단이다.
    /// 반환: JSON `{"ok":true,"cellParaIndex":N,"charOffset":0}`
    pub fn insert_column_break_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
    ) -> Result<String, HwpError> {
        use crate::model::paragraph::ColumnBreakType;

        let result = self.split_paragraph_in_cell_by_path(
            section_idx,
            parent_para_idx,
            path,
            char_offset,
            None,
        )?;
        // 분할이 성공했으면 경로는 비어 있지 않다.
        let new_cell_para_idx = path.last().map_or(0, |&(_, _, cpi)| cpi + 1);
        let new_para = self
            .get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?
            .get_mut(new_cell_para_idx)
            .ok_or_else(|| HwpError::RenderError("셀문단 범위 초과".to_string()))?;
        new_para.column_type = ColumnBreakType::Column;
        new_para.raw_break_type = 0x08;

        // 분할 뒤 바뀐 나누기 값을 조판에 반영한다.
        self.mark_cell_control_dirty(section_idx, parent_para_idx, path[0].0);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        Ok(result)
    }

    /// 다단 설정 변경
    ///
    /// 구역의 초기 ColumnDef 컨트롤을 찾아 수정한다.
    /// 없으면 첫 문단에 새 ColumnDef를 삽입한다.
    ///
    /// ColumnDef는 문단 컨트롤로 저장되며, SectionDef와 독립적이다.
    /// 수정 후 recompose + repaginate로 조판을 갱신한다.
    pub fn set_column_def_native(
        &mut self,
        section_idx: usize,
        column_count: u16,
        column_type: u8, // 0=일반(Normal), 1=배분(Distribute), 2=평행(Parallel)
        same_width: bool,
        spacing_hu: i16, // 단 간격 (HWPUNIT)
    ) -> Result<String, HwpError> {
        use crate::model::page::{ColumnDirection, ColumnType};

        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }

        // HWP 단 정의는 단 수를 8비트로 저장한다. 더 큰 값은 저장할 때 잘려 다른 단 수가 된다.
        if column_count > u16::from(u8::MAX) {
            return Err(HwpError::RenderError(format!(
                "단 수 {} 범위 초과 (최대 {})",
                column_count,
                u8::MAX
            )));
        }

        let col_type = match column_type {
            1 => ColumnType::Distribute,
            2 => ColumnType::Parallel,
            _ => ColumnType::Normal,
        };

        // [#4972] 단 설정은 본문이 접히는 폭을 바꾼다 — 쪽 여백(#4956)과 같은 이유로 저장
        // line_segs 가 옛 폭의 줄 나눔으로 남으면 새 단을 넘어 삐져나온다.
        let wrap_width_before = self.body_wrap_width(section_idx);

        // 구역의 초기 ColumnDef 찾기 (find_initial_column_def와 동일 로직)
        let mut found = false;
        let paragraphs = &mut self.document.sections[section_idx].paragraphs;
        for para in paragraphs.iter_mut() {
            for ctrl in para.controls.iter_mut() {
                if let Control::ColumnDef(ref mut cd) = ctrl {
                    cd.column_count = column_count;
                    cd.column_type = col_type;
                    cd.same_width = same_width;
                    cd.spacing = spacing_hu;
                    // [#7523] HWP 저장은 raw_attr 가 있으면 그 값을 쓴다 — 비워서 바꾼 필드로
                    // 속성을 다시 만들게 한다. 옛 단 수의 단별 너비도 새 단에 맞지 않는다.
                    cd.raw_attr = 0;
                    if same_width || cd.widths.len() != column_count as usize {
                        cd.widths.clear();
                        cd.gaps.clear();
                    }
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }

        // 기존 ColumnDef가 없으면 첫 문단에 삽입
        if !found {
            let cd = ColumnDef {
                column_count,
                column_type: col_type,
                same_width,
                spacing: spacing_hu,
                direction: ColumnDirection::LeftToRight,
                ..Default::default()
            };
            if !self.document.sections[section_idx].paragraphs.is_empty() {
                self.document.sections[section_idx].paragraphs[0]
                    .controls
                    .push(Control::ColumnDef(cd));
            }
        }

        let wrap_changed = self.body_wrap_width(section_idx) != wrap_width_before;
        if wrap_changed {
            self.reflow_body_paragraphs_in_section(section_idx);
        }

        // 조판 갱신
        self.document.sections[section_idx].raw_stream = None;
        self.rebuild_section(section_idx);
        // 단 폭이 바뀌면 각주 영역 폭도 바뀐다. 한/글처럼 이미 있는 각주도 새 폭으로 다시 나눈다.
        if wrap_changed {
            self.reflow_body_footnotes(section_idx);
        }

        Ok("{\"ok\":true}".to_string())
    }

    /// 문단 병합 (네이티브 에러 타입)
    pub fn merge_paragraph_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if para_idx == 0 {
            return Err(HwpError::RenderError(
                "첫 번째 문단은 병합할 수 없습니다".to_string(),
            ));
        }
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }

        // 편집 시 raw 스트림 무효화 (재직렬화 유도)
        self.document.sections[section_idx].raw_stream = None;

        let preserve_square_ole_wrap_line = {
            let paragraphs = &self.document.sections[section_idx].paragraphs;
            let prev_idx = para_idx - 1;
            is_contentless_empty_paragraph_for_merge(&paragraphs[para_idx])
                && square_ole_wrap_chain_for_enter(paragraphs, prev_idx).is_some()
        };

        let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
        // 빈 문단에 그림 문단을 이으면 그림과 글줄이 앞 문단으로 가므로, 글줄은 그림 아래에 남는다.
        let merged_lead = {
            let previous = &self.document.sections[section_idx].paragraphs[para_idx - 1];
            (previous.text.is_empty() && previous.controls.is_empty())
                .then(|| self.lead_taken_by_split(section_idx, para_idx, 0))
                .flatten()
        };
        // 현재 문단을 이전 문단에 병합
        let source_table_controls =
            self.text_reflowed_table_control_indices_at(section_idx, para_idx);
        let prev_idx = para_idx - 1;
        let control_offset = self.document.sections[section_idx].paragraphs[prev_idx]
            .controls
            .len();
        self.forget_text_reflowed_tables_in_paragraph_at(section_idx, para_idx);
        let current_para = self.document.sections[section_idx]
            .paragraphs
            .remove(para_idx);
        // 다음 문단은 없어지는 그림 문단의 글줄 뒤에 저장돼 있다.
        let merged_end =
            merged_lead.and_then(|_| crate::renderer::composer::paragraph_flow_end(&current_para));
        let removed_meta =
            super::super::helpers::removed_para_meta_field(&current_para.capture_meta());
        let merge_point =
            self.document.sections[section_idx].paragraphs[prev_idx].merge_from(&current_para);
        self.inherit_text_reflowed_table_controls(
            section_idx,
            prev_idx,
            control_offset,
            &source_table_controls,
        )?;

        if preserve_square_ole_wrap_line {
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                prev_idx,
                None,
                crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.remove_composed_paragraph(section_idx, para_idx);
            self.recompose_paragraph(section_idx, prev_idx);
            self.paginate_if_needed();

            self.event_log.push(DocumentEvent::ParagraphMerged {
                section: section_idx,
                para: para_idx,
            });
            return Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":{}{}",
                prev_idx, merge_point, removed_meta
            )));
        }

        // 병합된 문단 리플로우 → vpos 재계산 → 재구성 → 재페이지네이션 + 다단 수렴 루프
        let old_col = self
            .para_column_map
            .get(section_idx)
            .and_then(|m| m.get(prev_idx))
            .copied()
            .unwrap_or(0);
        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = merged_end.or_else(|| {
            crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section_idx].paragraphs[prev_idx],
            )
        });
        self.reflow_paragraph(section_idx, prev_idx);
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            prev_idx,
            None,
            crate::renderer::composer::SectionReflowStart {
                split_lead: merged_lead,
                ..crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    successor_lead,
                )
            },
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
        self.remove_composed_paragraph(section_idx, para_idx);
        self.recompose_paragraph(section_idx, prev_idx);
        self.paginate_if_needed();

        for _ in 0..2 {
            let new_col = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(prev_idx))
                .copied()
                .unwrap_or(0);
            if new_col == old_col {
                break;
            }
            // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
            let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section_idx].paragraphs[prev_idx],
            );
            self.reflow_paragraph(section_idx, prev_idx);
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                prev_idx,
                None,
                crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    successor_lead,
                ),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.recompose_paragraph(section_idx, prev_idx);
            self.paginate_if_needed();
        }

        self.event_log.push(DocumentEvent::ParagraphMerged {
            section: section_idx,
            para: para_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":{}{}",
            prev_idx, merge_point, removed_meta
        )))
    }

    /// Exchange two adjacent non-empty body paragraph ranges without cloning or importing
    /// their controls. Boundaries use the current section's paragraph indices.
    pub fn swap_paragraph_ranges_native(
        &mut self,
        section_idx: usize,
        first: usize,
        middle: usize,
        end: usize,
    ) -> Result<(), HwpError> {
        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError("구역을 찾을 수 없습니다.".to_string()))?;
        if first >= middle || middle >= end || end > section.paragraphs.len() {
            return Err(HwpError::RenderError(
                "이웃한 두 문단 범위를 지정하세요.".to_string(),
            ));
        }
        use super::section_ops::SectionStart;
        let leading = if first == 0 {
            Some(SectionStart::leading(&section.paragraphs[0])?)
        } else {
            None
        };
        validate_paragraph_move_group(&section.paragraphs[first..middle], leading)?;
        validate_paragraph_move_group(&section.paragraphs[middle..end], None)?;
        self.flush_cell_format_vpos();
        let hwp3 = self.document.layout_profile().hwp3_layout();
        let section = &mut self.document.sections[section_idx];
        section.raw_stream = None;
        section.raw_provenance = None;
        let start = leading.map(|n| SectionStart::take(&mut section.paragraphs[0], n));
        // 첫 문단은 앞 문단에서 시작 위치를 구할 수 없으므로 두 좌표의 원점을 각각 보존한다.
        let origin = (first == 0).then(|| {
            let p = &section.paragraphs[0];
            (
                p.line_segs
                    .first()
                    .map(|line| line.vertical_pos)
                    .unwrap_or(0),
                p.source_line_seg_vertical_pos
                    .as_deref()
                    .and_then(|v| v.first())
                    .copied()
                    .unwrap_or(0),
            )
        });
        section.paragraphs[first..end].rotate_left(middle - first);
        if let Some(start) = start {
            start.attach(&mut section.paragraphs[0]);
        }
        if let Some((render, saved)) = origin {
            let p = &mut section.paragraphs[0];
            if let Some(first) = p.line_segs.first() {
                let delta = render.saturating_sub(first.vertical_pos);
                for line in &mut p.line_segs {
                    line.vertical_pos = line.vertical_pos.saturating_add(delta);
                }
            }
            if let Some(positions) = &mut p.source_line_seg_vertical_pos {
                if let Some(first) = positions.first() {
                    let delta = saved.saturating_sub(*first);
                    for pos in positions {
                        *pos = pos.saturating_add(delta);
                    }
                }
            }
        }
        Self::reconnect_line_frames(&mut section.paragraphs, first, |paragraphs| {
            crate::renderer::composer::recalculate_section_vpos(
                paragraphs,
                first,
                Some(first..end),
                None,
                &self.styles,
                self.dpi,
                hwp3,
            );
        });
        self.rebuild_after_paragraph_move(section_idx, section_idx, first..end);
        self.event_log.push(DocumentEvent::ParagraphRangesSwapped {
            section: section_idx,
            first,
            middle,
            end,
        });
        Ok(())
    }

    /// 문단 삭제 (네이티브 에러 타입)
    pub fn delete_paragraph_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let section = &self.document.sections[section_idx];
        if section.paragraphs.len() <= 1 {
            return Err(HwpError::RenderError(
                "구역의 마지막 문단은 삭제할 수 없습니다".to_string(),
            ));
        }
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            )));
        }

        let successor_lead = self.successor_object_lead(section_idx, para_idx + 1);
        let removed_char_count = self.document.sections[section_idx].paragraphs[para_idx]
            .text
            .chars()
            .count();
        self.document.sections[section_idx].raw_stream = None;
        self.forget_text_reflowed_tables_in_paragraph_at(section_idx, para_idx);
        self.document.sections[section_idx]
            .paragraphs
            .remove(para_idx);

        let reflow_idx = if para_idx > 0 { para_idx - 1 } else { 0 };
        let old_col = self
            .para_column_map
            .get(section_idx)
            .and_then(|m| m.get(reflow_idx))
            .copied()
            .unwrap_or(0);
        self.remove_composed_paragraph(section_idx, para_idx);
        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = self.document.sections[section_idx]
            .paragraphs
            .get(reflow_idx)
            .and_then(crate::renderer::composer::paragraph_flow_end);
        if reflow_idx < self.document.sections[section_idx].paragraphs.len() {
            self.reflow_paragraph(section_idx, reflow_idx);
        }
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            reflow_idx,
            None,
            crate::renderer::composer::SectionReflowStart::keeping_lead(
                stored_end_for_reset,
                successor_lead,
            ),
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
        if reflow_idx < self.document.sections[section_idx].paragraphs.len() {
            self.recompose_paragraph(section_idx, reflow_idx);
        }
        self.paginate_if_needed();

        for _ in 0..2 {
            let new_col = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(reflow_idx))
                .copied()
                .unwrap_or(0);
            if new_col == old_col {
                break;
            }
            // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
            let stored_end_for_reset = self.document.sections[section_idx]
                .paragraphs
                .get(reflow_idx)
                .and_then(crate::renderer::composer::paragraph_flow_end);
            if reflow_idx < self.document.sections[section_idx].paragraphs.len() {
                self.reflow_paragraph(section_idx, reflow_idx);
            }
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                reflow_idx,
                None,
                crate::renderer::composer::SectionReflowStart::keeping_lead(
                    stored_end_for_reset,
                    successor_lead,
                ),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            if reflow_idx < self.document.sections[section_idx].paragraphs.len() {
                self.recompose_paragraph(section_idx, reflow_idx);
            }
            self.paginate_if_needed();
        }

        let new_count = self.document.sections[section_idx].paragraphs.len();
        self.event_log.push(DocumentEvent::ParagraphDeleted {
            section: section_idx,
            para: para_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"removedCharCount\":{},\"newParagraphCount\":{}",
            removed_char_count, new_count
        )))
    }

    /// 빈 문단 삽입 (네이티브 에러 타입)
    ///
    /// `para_idx == paragraphs.len()` 이면 구역 끝에 추가(append).
    pub fn insert_paragraph_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            )));
        }
        let para_count = self.document.sections[section_idx].paragraphs.len();
        if para_idx > para_count {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개, 최대 {})",
                para_idx, para_count, para_count
            )));
        }

        self.document.sections[section_idx].raw_stream = None;

        let successor_lead = self.successor_object_lead(section_idx, para_idx);
        // 새 문단은 앞 문단의 서식을 상속한다 (한글에서 문단 끝에 Enter 를 친 것과 같은 결과).
        // para_idx == 0 이면 앞 문단이 없으므로 뒤로 밀려날 현재 0번 문단을 상속원으로 쓴다.
        // 두 경우 모두 없을 때(빈 구역)만 상속원이 존재하지 않는다.
        let template_idx = para_idx.saturating_sub(1);
        let paragraphs = &mut self.document.sections[section_idx].paragraphs;
        let new_para = paragraphs
            .get(template_idx)
            .map_or_else(Paragraph::new_empty, Paragraph::new_empty_like);
        paragraphs.insert(para_idx, new_para);

        // 구역의 첫 문단은 "여기서 구역이 시작한다"는 나누기 표식과 구역·단 정의를 지닌다.
        // 이들은 문단 내용이 아니라 **자리**에 딸리므로, 그 앞에 문단을 끼우면 새 첫 문단으로
        // 옮겨야 한다. 표식이 남으면 밀려난 문단이 1번에서 계속 구역 시작을 주장해 거기서
        // 쪽이 끊기고, 정의가 남으면 저장 파일에 구역 정의가 둘이 된다(#9930).
        //
        // 0번이 아닌 자리는 옮기지 않는다 — 그쪽 표식은 사용자가 그 문단에 직접 넣은
        // 쪽/단 나누기이므로 문단을 따라가는 게 맞다.
        let displaced_first = para_idx == 0 && paragraphs.len() > 1;
        if displaced_first {
            if let [new_first, displaced, ..] = &mut paragraphs[..] {
                new_first.take_section_start_from(displaced);
            }
        }

        let reflow_target = if para_idx > 0 { para_idx - 1 } else { para_idx };
        let old_col = self
            .para_column_map
            .get(section_idx)
            .and_then(|m| m.get(reflow_target))
            .copied()
            .unwrap_or(0);
        self.reflow_paragraph(section_idx, para_idx);
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            reflow_target,
            Some(para_idx..para_idx + 1),
            crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
        self.insert_composed_paragraph(section_idx, para_idx);
        if displaced_first {
            // 정의 자리를 거둔 만큼 글자 위치가 당겨졌다.
            self.recompose_paragraph(section_idx, 1);
        }
        self.paginate_if_needed();

        for _ in 0..2 {
            let new_col = self
                .para_column_map
                .get(section_idx)
                .and_then(|m| m.get(reflow_target))
                .copied()
                .unwrap_or(0);
            if new_col == old_col {
                break;
            }
            self.reflow_paragraph(section_idx, para_idx);
            let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_with_start(
                &mut self.document.sections[section_idx].paragraphs,
                reflow_target,
                Some(para_idx..para_idx + 1),
                crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
                &self.styles,
                self.dpi,
                doc_hwp3_layout,
            );
            self.recompose_paragraph(section_idx, para_idx);
            self.paginate_if_needed();
        }

        let new_count = self.document.sections[section_idx].paragraphs.len();
        self.event_log.push(DocumentEvent::ParagraphInserted {
            section: section_idx,
            para: para_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"newParagraphCount\":{}",
            para_idx, new_count
        )))
    }

    /// 셀 내부 문단 분할 (네이티브 에러 타입)
    ///
    /// `restore_meta` 는 병합 undo 전용이다 — 병합으로 사라졌던 문단의 스코프 메타를
    /// 되돌린다. `None` 이면 기존 Enter 분할 시맨틱 그대로다 (Task #2342).
    pub fn split_paragraph_in_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        restore_meta: Option<ParaMeta>,
    ) -> Result<String, HwpError> {
        // 셀 문단 검증 및 분할
        let cell_para = self.get_cell_paragraph_mut(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        let original_vpos = cell_para.line_segs.first().map(|seg| seg.vertical_pos);
        let mut new_para = cell_para.split_at(char_offset);
        if let Some(meta) = restore_meta {
            restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
        }

        // 새 문단을 셀/글상자에 삽입
        let new_cell_para_idx = cell_para_idx + 1;
        match self.document.sections[section_idx].paragraphs[parent_para_idx]
            .controls
            .get_mut(control_idx)
        {
            Some(Control::Table(table)) => {
                // [#4288] cell_idx == 65534 는 표 캡션 접근 sentinel이다
                // (get_cell_paragraph_mut와 동일 관례). 이 분기를 빼먹으면
                // table.cells[65534] 인덱싱으로 패닉한다 — 손상된 문서가 아니라
                // 캡션 문단에서 Enter(분할)를 누르는 정상 편집 동작만으로도 발생.
                if cell_idx == 65534 {
                    if let Some(ref mut cap) = table.caption {
                        cap.paragraphs.insert(new_cell_para_idx, new_para);
                    }
                } else {
                    table.cells[cell_idx]
                        .paragraphs
                        .insert(new_cell_para_idx, new_para);
                }
            }
            Some(Control::Shape(shape)) if cell_idx == 65534 => {
                if let Some(cap) = Self::shape_caption_mut(shape).as_mut() {
                    cap.paragraphs.insert(new_cell_para_idx, new_para);
                }
            }
            Some(Control::Shape(shape)) => {
                if let Some(tb) = super::super::helpers::get_textbox_at_mut(shape, cell_idx) {
                    tb.paragraphs.insert(new_cell_para_idx, new_para);
                }
            }
            Some(Control::Picture(pic)) => {
                if let Some(ref mut cap) = pic.caption {
                    cap.paragraphs.insert(new_cell_para_idx, new_para);
                }
            }
            _ => {}
        }

        // 양쪽 문단 리플로우
        self.reflow_cell_paragraph(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        );
        self.reflow_cell_paragraph(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            new_cell_para_idx,
        );
        if let Some(vpos) = original_vpos {
            let cell_para = self.get_cell_paragraph_mut(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            shift_paragraph_vpos_origin(cell_para, vpos);
        }
        self.recalculate_cell_paragraph_vpos_native(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            Some(new_cell_para_idx),
        );

        // raw 스트림 무효화, section dirty, 재페이지네이션.
        // dirty 전파는 by_path 변형과 동형 — 셀 문단 분할/병합은 행 높이를
        // 바꾸므로 최외곽 host 문단의 측정 캐시를 무효화해야 한다.
        self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
            cell: cell_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellParaIndex\":{},\"charOffset\":0",
            new_cell_para_idx
        )))
    }

    /// 셀 내부 문단 병합 (네이티브 에러 타입)
    ///
    /// cell_para_idx 문단을 이전 문단(cell_para_idx - 1)에 병합한다.
    pub fn merge_paragraph_in_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<String, HwpError> {
        if cell_para_idx == 0 {
            return Err(HwpError::RenderError(
                "셀 첫 번째 문단은 병합할 수 없습니다".to_string(),
            ));
        }

        // 검증: 셀 문단 인덱스 범위 확인
        {
            let cell_para = self.get_cell_paragraph_mut(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            let _ = cell_para; // 검증만 수행
        }

        // 문단 제거 및 이전 문단에 병합
        let prev_idx = cell_para_idx - 1;
        let original_vpos = self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                prev_idx,
            )
            .and_then(|para| para.line_segs.first().map(|seg| seg.vertical_pos));
        let merge_point;
        // 사라지는 문단의 스코프 메타를 캡처해 결과에 실어 보낸다 — undo(split)가 이걸
        // 되돌려주지 않으면 되살아난 문단이 앞 문단 서식을 뒤집어쓴다 (Task #2342).
        let removed_meta;
        match self.document.sections[section_idx].paragraphs[parent_para_idx]
            .controls
            .get_mut(control_idx)
        {
            Some(Control::Table(table)) => {
                // [#4288] split 쪽과 동일한 캡션 sentinel 결함. cell_idx==65534를
                // 걸러내지 않으면 table.cells[65534]에서 패닉한다.
                if cell_idx == 65534 {
                    let cap = table.caption.as_mut().ok_or_else(|| {
                        HwpError::RenderError("지정된 표 컨트롤에 캡션이 없습니다".to_string())
                    })?;
                    let removed = cap.paragraphs.remove(cell_para_idx);
                    removed_meta = removed.capture_meta();
                    merge_point = cap.paragraphs[prev_idx].merge_from(&removed);
                } else {
                    let removed = table.cells[cell_idx].paragraphs.remove(cell_para_idx);
                    removed_meta = removed.capture_meta();
                    merge_point = table.cells[cell_idx].paragraphs[prev_idx].merge_from(&removed);
                }
            }
            Some(Control::Shape(shape)) if cell_idx == 65534 => {
                let cap = Self::shape_caption_mut(shape).as_mut().ok_or_else(|| {
                    HwpError::RenderError("지정된 도형 컨트롤에 캡션이 없습니다".to_string())
                })?;
                let removed = cap.paragraphs.remove(cell_para_idx);
                removed_meta = removed.capture_meta();
                merge_point = cap.paragraphs[prev_idx].merge_from(&removed);
            }
            Some(Control::Shape(shape)) => {
                if let Some(tb) = super::super::helpers::get_textbox_at_mut(shape, cell_idx) {
                    let removed = tb.paragraphs.remove(cell_para_idx);
                    removed_meta = removed.capture_meta();
                    merge_point = tb.paragraphs[prev_idx].merge_from(&removed);
                } else {
                    return Err(HwpError::RenderError(
                        "지정된 Shape 컨트롤에 텍스트 박스가 없습니다".to_string(),
                    ));
                }
            }
            Some(Control::Picture(pic)) => {
                if let Some(ref mut cap) = pic.caption {
                    let removed = cap.paragraphs.remove(cell_para_idx);
                    removed_meta = removed.capture_meta();
                    merge_point = cap.paragraphs[prev_idx].merge_from(&removed);
                } else {
                    return Err(HwpError::RenderError(
                        "지정된 그림 컨트롤에 캡션이 없습니다".to_string(),
                    ));
                }
            }
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표, 글상자 또는 그림이 아닙니다".to_string(),
                ));
            }
        }

        // 병합된 문단 리플로우
        self.reflow_cell_paragraph(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            prev_idx,
        );
        if let Some(vpos) = original_vpos {
            let cell_para = self.get_cell_paragraph_mut(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                prev_idx,
            )?;
            shift_paragraph_vpos_origin(cell_para, vpos);
        }
        self.recalculate_cell_paragraph_vpos_native(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            prev_idx,
            None,
        );

        // raw 스트림 무효화, section dirty, 재페이지네이션.
        // dirty 전파는 by_path 변형과 동형 — 셀 문단 분할/병합은 행 높이를
        // 바꾸므로 최외곽 host 문단의 측정 캐시를 무효화해야 한다.
        self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
            cell: cell_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellParaIndex\":{},\"charOffset\":{}{}",
            prev_idx,
            merge_point,
            super::super::helpers::removed_para_meta_field(&removed_meta)
        )))
    }

    // ─── Phase 1 Native: 기본 편집 보조 API ────────────────────

    /// 구역 내 문단 수 (네이티브)
    pub fn get_paragraph_count_native(&self, section_idx: usize) -> Result<usize, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            ))
        })?;
        Ok(section.paragraphs.len())
    }

    /// 문단 글자 수 (네이티브)
    pub fn get_paragraph_length_native(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<usize, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            ))
        })?;
        let para = section.paragraphs.get(para_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            ))
        })?;
        Ok(para.text.chars().count())
    }

    /// 문단에 텍스트박스가 있는 Shape 컨트롤의 인덱스를 반환 (네이티브)
    /// 없으면 -1 반환
    pub fn get_textbox_control_index_native(&self, section_idx: usize, para_idx: usize) -> i32 {
        let section = match self.document.sections.get(section_idx) {
            Some(s) => s,
            None => return -1,
        };
        let para = match section.paragraphs.get(para_idx) {
            Some(p) => p,
            None => return -1,
        };
        for (ci, ctrl) in para.controls.iter().enumerate() {
            if let Control::Shape(shape) = ctrl {
                if get_textbox_from_shape(shape.as_ref()).is_some() {
                    return ci as i32;
                }
            }
        }
        -1
    }

    /// 문서 트리에서 다음 편집 가능한 컨트롤/본문을 찾는다.
    /// `(sec, para, ctrl_idx)`에서 시작, delta=+1(앞), delta=-1(뒤) 방향으로 탐색.
    /// ctrl_idx가 -1이면 해당 문단의 본문 텍스트에서 출발한 것으로 간주.
    ///
    /// 반환 JSON:
    ///   `{"type":"textbox","sec":N,"para":N,"ci":N}`
    ///   `{"type":"table","sec":N,"para":N,"ci":N}`
    ///   `{"type":"body","sec":N,"para":N}`
    ///   `{"type":"none"}`
    pub fn find_next_editable_control_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        ctrl_idx: i32,
        delta: i32,
    ) -> String {
        let sections = &self.document.sections;

        // 헬퍼: 문단 내 편집 가능한 컨트롤을 방향에 따라 검색
        fn find_in_para(
            sections: &[crate::model::document::Section],
            sec: usize,
            para: usize,
            start_ci: i32,
            forward: bool,
        ) -> Option<(usize, &'static str)> {
            let section = sections.get(sec)?;
            let p = section.paragraphs.get(para)?;
            let controls = &p.controls;
            if forward {
                let from = if start_ci < 0 {
                    0usize
                } else {
                    (start_ci as usize) + 1
                };
                for ci in from..controls.len() {
                    match &controls[ci] {
                        Control::Shape(shape) => {
                            if get_textbox_from_shape(shape.as_ref()).is_some() {
                                return Some((ci, "textbox"));
                            }
                        }
                        Control::Table(_) => {
                            return Some((ci, "table"));
                        }
                        _ => {}
                    }
                }
            } else {
                let until = if start_ci < 0 {
                    controls.len()
                } else {
                    start_ci as usize
                };
                for ci in (0..until).rev() {
                    match &controls[ci] {
                        Control::Shape(shape) => {
                            if get_textbox_from_shape(shape.as_ref()).is_some() {
                                return Some((ci, "textbox"));
                            }
                        }
                        Control::Table(_) => {
                            return Some((ci, "table"));
                        }
                        _ => {}
                    }
                }
            }
            None
        }

        // 헬퍼: 문단이 편집 가능한 컨트롤을 하나라도 갖고 있는지
        fn has_navigable_control(
            sections: &[crate::model::document::Section],
            sec: usize,
            para: usize,
        ) -> bool {
            sections.get(sec)
                .and_then(|s| s.paragraphs.get(para))
                .map(|p| p.controls.iter().any(|c| {
                    matches!(c, Control::Table(_))
                    || matches!(c, Control::Shape(s) if get_textbox_from_shape(s.as_ref()).is_some())
                }))
                .unwrap_or(false)
        }

        let forward = delta > 0;

        // 1) 같은 문단에서 탐색
        if let Some((ci, ty)) = find_in_para(sections, section_idx, para_idx, ctrl_idx, forward) {
            return format!(
                "{{\"type\":\"{}\",\"sec\":{},\"para\":{},\"ci\":{}}}",
                ty, section_idx, para_idx, ci
            );
        }

        // 2) 같은 섹션의 다른 문단 탐색
        if let Some(section) = sections.get(section_idx) {
            let para_count = section.paragraphs.len();
            let para_range: Box<dyn Iterator<Item = usize>> = if forward {
                Box::new((para_idx + 1)..para_count)
            } else if para_idx > 0 {
                Box::new((0..para_idx).rev())
            } else {
                Box::new(std::iter::empty())
            };
            for pi in para_range {
                let search_start = if forward {
                    -1
                } else {
                    section.paragraphs[pi].controls.len() as i32
                };
                if let Some((ci, ty)) =
                    find_in_para(sections, section_idx, pi, search_start, forward)
                {
                    return format!(
                        "{{\"type\":\"{}\",\"sec\":{},\"para\":{},\"ci\":{}}}",
                        ty, section_idx, pi, ci
                    );
                }
                // 네비게이션 가능한 컨트롤이 없는 문단 → body
                if !has_navigable_control(sections, section_idx, pi) {
                    return format!(
                        "{{\"type\":\"body\",\"sec\":{},\"para\":{}}}",
                        section_idx, pi
                    );
                }
            }
        }

        // 3) 다른 섹션 탐색
        let sec_range: Box<dyn Iterator<Item = usize>> = if forward {
            Box::new((section_idx + 1)..sections.len())
        } else if section_idx > 0 {
            Box::new((0..section_idx).rev())
        } else {
            Box::new(std::iter::empty())
        };
        for si in sec_range {
            if let Some(section) = sections.get(si) {
                let para_range: Box<dyn Iterator<Item = usize>> = if forward {
                    Box::new(0..section.paragraphs.len())
                } else {
                    Box::new((0..section.paragraphs.len()).rev())
                };
                for pi in para_range {
                    let search_start = if forward {
                        -1
                    } else {
                        section.paragraphs[pi].controls.len() as i32
                    };
                    if let Some((ci, ty)) = find_in_para(sections, si, pi, search_start, forward) {
                        return format!(
                            "{{\"type\":\"{}\",\"sec\":{},\"para\":{},\"ci\":{}}}",
                            ty, si, pi, ci
                        );
                    }
                    if !has_navigable_control(sections, si, pi) {
                        return format!("{{\"type\":\"body\",\"sec\":{},\"para\":{}}}", si, pi);
                    }
                }
            }
        }

        // 4) 문서 경계
        "{\"type\":\"none\"}".to_string()
    }

    /// 커서에서 이전 방향으로 가장 가까운 선택 가능 컨트롤을 찾는다.
    /// F11 키 기능: 표, 그림, 글상자, 수식, 누름틀 등을 객체 선택.
    ///
    /// 반환 JSON:
    ///   `{"type":"table"|"shape"|"picture"|"equation"|"field","sec":N,"para":N,"ci":N}`
    ///   `{"type":"none"}`
    pub fn find_nearest_control_backward_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> String {
        let sections = &self.document.sections;

        // 컨트롤 타입 분류 (선택 가능한 것만)
        fn classify_control(ctrl: &Control) -> Option<&'static str> {
            match ctrl {
                Control::Table(_) => Some("table"),
                Control::Picture(_) => Some("picture"),
                Control::Shape(_) => Some("shape"),
                Control::Equation(_) => Some("equation"),
                Control::Form(_) => Some("form"),
                Control::Field(_) => Some("field"),
                Control::Bookmark(_) => Some("bookmark"),
                _ => None,
            }
        }

        // 문단 내에서 char_offset 이전의 컨트롤을 역순으로 탐색
        fn find_in_para_before(
            para: &crate::model::paragraph::Paragraph,
            char_offset: usize,
        ) -> Option<(usize, usize, &'static str)> {
            let positions = para.control_edit_positions();
            for ci in (0..para.controls.len()).rev() {
                if let Some(&pos) = positions.get(ci) {
                    if pos < char_offset {
                        if let Some(ty) = classify_control(&para.controls[ci]) {
                            return Some((ci, pos, ty));
                        }
                    }
                }
            }
            None
        }

        // 문단 전체에서 마지막 선택 가능 컨트롤 찾기
        fn find_last_in_para(
            para: &crate::model::paragraph::Paragraph,
        ) -> Option<(usize, usize, &'static str)> {
            let positions = para.control_edit_positions();
            for ci in (0..para.controls.len()).rev() {
                if let Some(ty) = classify_control(&para.controls[ci]) {
                    let pos = positions.get(ci).copied().unwrap_or(0);
                    return Some((ci, pos, ty));
                }
            }
            None
        }

        fn fmt_result(ty: &str, sec: usize, para: usize, ci: usize, char_pos: usize) -> String {
            format!(
                "{{\"type\":\"{}\",\"sec\":{},\"para\":{},\"ci\":{},\"charPos\":{}}}",
                ty, sec, para, ci, char_pos
            )
        }

        // 1) 같은 문단에서 char_offset 이전 탐색
        if let Some(section) = sections.get(section_idx) {
            if let Some(para) = section.paragraphs.get(para_idx) {
                if let Some((ci, cp, ty)) = find_in_para_before(para, char_offset) {
                    return fmt_result(ty, section_idx, para_idx, ci, cp);
                }
            }
        }

        // 2) 이전 문단들 역순 탐색 (같은 섹션)
        if let Some(section) = sections.get(section_idx) {
            for pi in (0..para_idx).rev() {
                if let Some((ci, cp, ty)) = find_last_in_para(&section.paragraphs[pi]) {
                    return fmt_result(ty, section_idx, pi, ci, cp);
                }
            }
        }

        // 3) 이전 섹션 역순 탐색
        for si in (0..section_idx).rev() {
            if let Some(section) = sections.get(si) {
                for pi in (0..section.paragraphs.len()).rev() {
                    if let Some((ci, cp, ty)) = find_last_in_para(&section.paragraphs[pi]) {
                        return fmt_result(ty, si, pi, ci, cp);
                    }
                }
            }
        }

        "{\"type\":\"none\"}".to_string()
    }

    /// 현재 위치 이후의 가장 가까운 선택 가능 컨트롤을 찾는다 (Shift+F11).
    pub fn find_nearest_control_forward_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> String {
        let sections = &self.document.sections;

        fn classify_control(ctrl: &Control) -> Option<&'static str> {
            match ctrl {
                Control::Table(_) => Some("table"),
                Control::Picture(_) => Some("picture"),
                Control::Shape(_) => Some("shape"),
                Control::Equation(_) => Some("equation"),
                Control::Form(_) => Some("form"),
                Control::Field(_) => Some("field"),
                Control::Bookmark(_) => Some("bookmark"),
                _ => None,
            }
        }

        fn find_in_para_after(
            para: &crate::model::paragraph::Paragraph,
            char_offset: usize,
        ) -> Option<(usize, usize, &'static str)> {
            let positions = para.control_edit_positions();
            for ci in 0..para.controls.len() {
                if let Some(&pos) = positions.get(ci) {
                    if pos > char_offset {
                        if let Some(ty) = classify_control(&para.controls[ci]) {
                            return Some((ci, pos, ty));
                        }
                    }
                }
            }
            None
        }

        fn find_first_in_para(
            para: &crate::model::paragraph::Paragraph,
        ) -> Option<(usize, usize, &'static str)> {
            let positions = para.control_edit_positions();
            for ci in 0..para.controls.len() {
                if let Some(ty) = classify_control(&para.controls[ci]) {
                    let pos = positions.get(ci).copied().unwrap_or(0);
                    return Some((ci, pos, ty));
                }
            }
            None
        }

        fn fmt_result(ty: &str, sec: usize, para: usize, ci: usize, char_pos: usize) -> String {
            format!(
                "{{\"type\":\"{}\",\"sec\":{},\"para\":{},\"ci\":{},\"charPos\":{}}}",
                ty, sec, para, ci, char_pos
            )
        }

        // 1) 같은 문단에서 char_offset 이후 탐색
        if let Some(section) = sections.get(section_idx) {
            if let Some(para) = section.paragraphs.get(para_idx) {
                if let Some((ci, cp, ty)) = find_in_para_after(para, char_offset) {
                    return fmt_result(ty, section_idx, para_idx, ci, cp);
                }
            }
        }

        // 2) 이후 문단 정순 탐색 (같은 섹션)
        if let Some(section) = sections.get(section_idx) {
            for pi in (para_idx + 1)..section.paragraphs.len() {
                if let Some((ci, cp, ty)) = find_first_in_para(&section.paragraphs[pi]) {
                    return fmt_result(ty, section_idx, pi, ci, cp);
                }
            }
        }

        // 3) 이후 섹션 정순 탐색
        for si in (section_idx + 1)..sections.len() {
            if let Some(section) = sections.get(si) {
                for pi in 0..section.paragraphs.len() {
                    if let Some((ci, cp, ty)) = find_first_in_para(&section.paragraphs[pi]) {
                        return fmt_result(ty, si, pi, ci, cp);
                    }
                }
            }
        }

        "{\"type\":\"none\"}".to_string()
    }

    /// 문단 텍스트 부분 추출 (네이티브)
    pub fn get_text_range_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.document.sections.len()
            ))
        })?;
        let para = section.paragraphs.get(para_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과 (총 {}개)",
                para_idx,
                section.paragraphs.len()
            ))
        })?;
        let text_chars: Vec<char> = para.text.chars().collect();
        let total = text_chars.len();
        if char_offset > total {
            return Err(HwpError::RenderError(format!(
                "char_offset {} 범위 초과 (문단 길이 {})",
                char_offset, total
            )));
        }
        let end = (char_offset + count).min(total);
        let result: String = text_chars[char_offset..end].iter().collect();
        Ok(result)
    }

    /// 셀 내 문단 수 (네이티브)
    pub fn get_cell_paragraph_count_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<usize, HwpError> {
        let para = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?;
        match para.controls.get(control_idx) {
            Some(Control::Table(table)) => {
                if cell_idx == 65534 {
                    let cap = table
                        .caption
                        .as_ref()
                        .ok_or_else(|| HwpError::RenderError("표에 캡션이 없습니다".to_string()))?;
                    return Ok(cap.paragraphs.len());
                }
                let cell = table.cells.get(cell_idx).ok_or_else(|| {
                    HwpError::RenderError(format!(
                        "셀 인덱스 {} 범위 초과 (총 {}개)",
                        cell_idx,
                        table.cells.len()
                    ))
                })?;
                Ok(cell.paragraphs.len())
            }
            Some(Control::Shape(shape)) if cell_idx == 65534 => {
                let caption = Self::shape_caption_ref(shape)
                    .ok_or_else(|| HwpError::RenderError("도형에 캡션이 없습니다".to_string()))?;
                Ok(caption.paragraphs.len())
            }
            Some(Control::Shape(shape)) => {
                let text_box = super::super::helpers::get_textbox_at(shape, cell_idx)
                    .ok_or_else(|| HwpError::RenderError("도형에 글상자가 없습니다".to_string()))?;
                Ok(text_box.paragraphs.len())
            }
            Some(Control::Picture(pic)) => {
                let caption = pic
                    .caption
                    .as_ref()
                    .ok_or_else(|| HwpError::RenderError("그림에 캡션이 없습니다".to_string()))?;
                Ok(caption.paragraphs.len())
            }
            _ => Err(HwpError::RenderError(format!(
                "컨트롤 인덱스 {}가 표/글상자가 아닙니다",
                control_idx
            ))),
        }
    }

    /// 셀 내 문단 글자 수 (네이티브)
    pub fn get_cell_paragraph_length_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<usize, HwpError> {
        let cell_para = self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "셀 문단 접근 실패: sec={}, para={}, ctrl={}, cell={}, cellPara={}",
                    section_idx, parent_para_idx, control_idx, cell_idx, cell_para_idx
                ))
            })?;
        Ok(cell_para.text.chars().count())
    }

    /// 셀 내 텍스트 부분 추출 (네이티브)
    pub fn get_text_in_cell_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        let cell_para = self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "셀 문단 접근 실패: sec={}, para={}, ctrl={}, cell={}, cellPara={}",
                    section_idx, parent_para_idx, control_idx, cell_idx, cell_para_idx
                ))
            })?;
        let text_chars: Vec<char> = cell_para.text.chars().collect();
        let total = text_chars.len();
        if char_offset > total {
            return Err(HwpError::RenderError(format!(
                "char_offset {} 범위 초과 (셀 문단 길이 {})",
                char_offset, total
            )));
        }
        let end = (char_offset + count).min(total);
        let result: String = text_chars[char_offset..end].iter().collect();
        Ok(result)
    }

    // ─── Phase 1 Native 끝 ──────────────────────────────────

    // ─── Phase 2 Native: 커서/히트 테스트 API ────────────────────

    /// 문단이 포함된 문서 전체 기준 페이지 번호(0부터 시작)를 반환한다.
    /// 커서·검색에 필요한 내용 없는 자리 항목도 포함하며 조판 결과만 읽는다.
    pub fn find_pages_for_paragraph(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<Vec<u32>, HwpError> {
        self.find_paragraph_pages(section_idx, para_idx, false)
    }

    /// 문단의 내용이 배치된 문서 전체 기준 페이지 번호(0부터 시작)를 반환한다.
    /// 조판 경계의 0줄·0행 자리 항목을 제외하며 문서 상태는 변경하지 않는다.
    /// 기존 커서와 검색용 조회에는 영향을 주지 않는다.
    pub fn find_content_pages_for_paragraph(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<Vec<u32>, HwpError> {
        self.find_paragraph_pages(section_idx, para_idx, true)
    }

    fn find_paragraph_pages(
        &self,
        section_idx: usize,
        para_idx: usize,
        content_only: bool,
    ) -> Result<Vec<u32>, HwpError> {
        if section_idx >= self.pagination.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.pagination.len()
            )));
        }
        let mut global_offset = 0u32;
        for (sec_i, pr) in self.pagination.iter().enumerate() {
            if sec_i == section_idx {
                let mut result = Vec::new();
                for (local_i, page) in pr.pages.iter().enumerate() {
                    let global_page = global_offset + local_i as u32;
                    for col in &page.column_contents {
                        for item in &col.items {
                            let pi = match item {
                                crate::renderer::pagination::PageItem::FullParagraph {
                                    para_index,
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::PartialParagraph {
                                    para_index,
                                    start_line,
                                    end_line,
                                } => {
                                    (!content_only || end_line > start_line).then_some(*para_index)
                                }
                                crate::renderer::pagination::PageItem::Table {
                                    para_index, ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::PartialTable {
                                    para_index,
                                    start_row,
                                    end_row,
                                    ..
                                } => (!content_only || end_row > start_row).then_some(*para_index),
                                crate::renderer::pagination::PageItem::Shape {
                                    para_index, ..
                                } => Some(*para_index),
                                crate::renderer::pagination::PageItem::EndnoteSeparator {
                                    ..
                                } => None,
                            };
                            if pi == Some(para_idx) {
                                if result.last() != Some(&global_page) {
                                    result.push(global_page);
                                }
                            }
                        }
                        // 어울림 문단도 페이지 탐색 대상에 포함
                        for wp in &col.wrap_around_paras {
                            if wp.para_index == para_idx || wp.table_para_index == para_idx {
                                if result.last() != Some(&global_page) {
                                    result.push(global_page);
                                }
                            }
                        }
                    }
                }
                // 전역 wrap_around_paras에서도 확인
                if result.is_empty() {
                    for wp in &pr.wrap_around_paras {
                        if wp.para_index == para_idx {
                            // 표 호스트 문단의 페이지에서 렌더링됨
                            if let Ok(table_pages) = self.find_paragraph_pages(
                                section_idx,
                                wp.table_para_index,
                                content_only,
                            ) {
                                return Ok(table_pages);
                            }
                        }
                    }
                }
                return if result.is_empty() {
                    Err(HwpError::RenderError(format!(
                        "문단 (sec={}, para={})이 페이지에 없습니다",
                        section_idx, para_idx
                    )))
                } else {
                    Ok(result)
                };
            }
            global_offset += pr.pages.len() as u32;
        }
        Err(HwpError::RenderError(format!(
            "구역 인덱스 {} 범위 초과",
            section_idx
        )))
    }

    /// [#4179] 본문 텍스트 매칭 스캔용 후보 페이지 — `find_pages_for_paragraph` 에서
    /// 호스트 문단 텍스트가 원리적으로 렌더될 수 없는 페이지를 뺀다.
    ///
    /// 분할 표 호스트 문단의 본문 텍스트는 표 시작 페이지(cont=false, 표 앞/옆 줄)
    /// 또는 표가 끝까지 소비된 페이지(end_cut 빈 Vec, 표 뒤 줄)에만 렌더된다.
    /// 순수-중간 연속 컷(cont=true && end_cut 비어있지 않음)은 표가 페이지 바닥까지
    /// 이어져 텍스트 줄이 배치될 수 없다 — 실측: dump-pages 와 render tree 전수 대조.
    /// #4127 의 문단 단위 스킵을 페이지 단위로 일반화한 것으로, 제외 근거가 같아
    /// 스캔 순서·결과 좌표는 불변이다. 필터가 후보를 전부 비우면(어울림 폴백 등
    /// 예상 밖 구성) 원본 후보로 폴백한다 — #4128 과 같은 보수 계약.
    pub(crate) fn find_text_scan_pages_for_paragraph(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<Vec<u32>, HwpError> {
        use crate::renderer::pagination::PageItem;

        let pages = self.find_pages_for_paragraph(section_idx, para_idx)?;
        let global_offset: u32 = self.pagination[..section_idx]
            .iter()
            .map(|pr| pr.pages.len() as u32)
            .sum();
        let pr = &self.pagination[section_idx];

        let page_can_render_para_text = |global_page: u32| -> bool {
            let Some(page) = global_page
                .checked_sub(global_offset)
                .and_then(|local| pr.pages.get(local as usize))
            else {
                // 다른 구역 페이지(어울림 폴백 등) — 판정 불가면 후보 유지
                return true;
            };
            for col in &page.column_contents {
                for item in &col.items {
                    match item {
                        PageItem::PartialTable {
                            para_index,
                            is_continuation,
                            end_cut,
                            ..
                        } if *para_index == para_idx => {
                            if !*is_continuation || end_cut.is_empty() {
                                return true;
                            }
                        }
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. }
                        | PageItem::Table { para_index, .. }
                        | PageItem::Shape { para_index, .. }
                            if *para_index == para_idx =>
                        {
                            return true;
                        }
                        _ => {}
                    }
                }
                for wp in &col.wrap_around_paras {
                    if wp.para_index == para_idx || wp.table_para_index == para_idx {
                        return true;
                    }
                }
            }
            false
        };

        let filtered: Vec<u32> = pages
            .iter()
            .copied()
            .filter(|&gp| page_can_render_para_text(gp))
            .collect();
        if filtered.is_empty() {
            Ok(pages)
        } else {
            Ok(filtered)
        }
    }

    /// [#4128] 셀 내부 위치가 실제로 렌더되는 페이지만 반환한다.
    ///
    /// `find_pages_for_paragraph` 는 `para_index` 만 매칭해 표가 걸친 모든 페이지를
    /// 돌려주지만, 본 함수는 PartialTable 의 행 범위·유닛 컷(pagination 메타데이터)을
    /// `cell_units` 와 대조해 대상 위치가 있는 페이지(보통 1개, 컷 경계에서 2개)로
    /// 좁힌다. render tree 는 짓지 않는다.
    ///
    /// `target`: `(cell_para_idx, char_offset)` — chars 기준. `None` 은 셀 전체
    /// (행/블록 겹침) 질의. 셀 해석 실패(캡션 센티널·글상자 등)나 좁힌 결과가 비면
    /// legacy `find_pages_for_paragraph` 로 폴백한다 — 후보가 넓어질 뿐 정확성은
    /// 불변이다.
    pub(crate) fn find_pages_for_cell_position(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        target: Option<(usize, usize)>,
    ) -> Result<Vec<u32>, HwpError> {
        use crate::model::control::Control;
        use crate::renderer::pagination::PageItem;

        let resolved = self
            .document
            .sections
            .get(section_idx)
            .and_then(|s| s.paragraphs.get(parent_para_idx))
            .and_then(|p| p.controls.get(control_idx))
            .and_then(|c| match c {
                Control::Table(t) => t.cells.get(cell_idx).map(|cell| (t, cell)),
                _ => None,
            });
        let Some((table, cell)) = resolved else {
            return self.find_pages_for_paragraph(section_idx, parent_para_idx);
        };

        // char offset(chars) → 줄 인덱스. `LineSeg.text_start` 는 UTF-16 code unit
        // 기준이므로 변환 후 마지막 `text_start <= off16` 줄을 취한다. line_segs 가
        // 없는 문단(중첩 표 host·빈 문단)은 줄 0 = 문단 첫 유닛으로 매핑한다 —
        // 그런 문단의 유닛 서수는 `cell_units` 의 atom 유닛이 권위라 줄 매핑이
        // 필요 없다 (행 수준으로 강등하면 거대 셀에서 전 페이지가 후보로 남는다).
        let line_target: Option<(usize, usize, bool)> = target.and_then(|(cpi, off)| {
            let para = cell.paragraphs.get(cpi)?;
            if para.line_segs.is_empty() {
                return Some((cpi, 0, true));
            }
            let off16: usize = para.text.chars().take(off).map(char::len_utf16).sum();
            let li = para
                .line_segs
                .partition_point(|s| (s.text_start as usize) <= off16)
                .saturating_sub(1);
            let at_line_start = para
                .line_segs
                .get(li)
                .is_some_and(|s| s.text_start as usize == off16);
            Some((cpi, li, at_line_start))
        });

        if section_idx >= self.pagination.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과 (총 {}개)",
                section_idx,
                self.pagination.len()
            )));
        }
        let mut global_offset = 0u32;
        for (sec_i, pr) in self.pagination.iter().enumerate() {
            if sec_i != section_idx {
                global_offset += pr.pages.len() as u32;
                continue;
            }
            let mut result = Vec::new();
            for (local_i, page) in pr.pages.iter().enumerate() {
                let global_page = global_offset + local_i as u32;
                let mut contains = false;
                'cols: for col in &page.column_contents {
                    for item in &col.items {
                        match item {
                            PageItem::Table {
                                para_index,
                                control_index,
                            } if *para_index == parent_para_idx
                                && *control_index == control_idx =>
                            {
                                contains = true;
                            }
                            PageItem::PartialTable {
                                para_index,
                                control_index,
                                start_row,
                                end_row,
                                start_cut,
                                end_cut,
                                is_block_split,
                                start_cut_is_block,
                                ..
                            } if *para_index == parent_para_idx
                                && *control_index == control_idx =>
                            {
                                contains |= self
                                    .layout_engine
                                    .partial_table_page_contains_cell_position(
                                        table,
                                        cell,
                                        *start_row,
                                        *end_row,
                                        start_cut,
                                        end_cut,
                                        *is_block_split,
                                        *start_cut_is_block,
                                        line_target,
                                        &self.styles,
                                    );
                            }
                            _ => {}
                        }
                        if contains {
                            break 'cols;
                        }
                    }
                    // 어울림 표 host 문단은 행/컷 부기가 없다 — legacy 와 동일 포함
                    for wp in &col.wrap_around_paras {
                        if wp.table_para_index == parent_para_idx {
                            contains = true;
                            break 'cols;
                        }
                    }
                }
                if contains {
                    result.push(global_page);
                }
            }
            return if result.is_empty() {
                // 메타데이터 해석이 어긋난 경우의 안전망 — legacy 전체 후보로 회귀
                self.find_pages_for_paragraph(section_idx, parent_para_idx)
            } else {
                Ok(result)
            };
        }
        Err(HwpError::RenderError(format!(
            "구역 인덱스 {} 범위 초과",
            section_idx
        )))
    }
}

fn find_text_y(node: &crate::renderer::render_tree::RenderNode, text: &str) -> Option<f64> {
    use crate::renderer::render_tree::RenderNodeType;
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.text.contains(text) {
            return Some(node.bbox.y);
        }
    }
    for child in &node.children {
        if let Some(y) = find_text_y(child, text) {
            return Some(y);
        }
    }
    None
}

// ─── 중첩 표 path 기반 편집 API ──────────────────────────────────

impl DocumentCore {
    /// cellPath를 따라가서 최종 셀의 문단 목록에 대한 가변 참조를 얻는다.
    /// path: [(control_index, cell_index, cell_para_index), ...]
    pub(crate) fn get_cell_paragraphs_mut_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&mut Vec<Paragraph>, HwpError> {
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }
        self.remember_caption_host(section_idx, parent_para_idx, path);
        let section = self
            .document
            .sections
            .get_mut(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let para = section
            .paragraphs
            .get_mut(parent_para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", parent_para_idx)))?;
        Self::paragraphs_mut_below(para, path)
    }

    /// `para`에서 비어 있지 않은 `path`를 따라 내려간 문단 목록.
    pub(crate) fn paragraphs_mut_below<'a>(
        mut para: &'a mut Paragraph,
        path: &[(usize, usize, usize)],
    ) -> Result<&'a mut Vec<Paragraph>, HwpError> {
        for (i, &(ctrl_idx, cell_idx, cell_para_idx)) in path.iter().enumerate() {
            let is_last = i == path.len() - 1;
            let paragraphs = match para.controls.get_mut(ctrl_idx) {
                // 셀 65534는 그 표의 캡션이다(본문 셀 번호 API와 같은 꼴).
                Some(Control::Table(t)) => {
                    if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL {
                        &mut t
                            .caption
                            .as_mut()
                            .ok_or_else(|| {
                                HwpError::RenderError(format!("경로[{}]: 표에 캡션이 없습니다", i))
                            })?
                            .paragraphs
                    } else {
                        let cell = t.cells.get_mut(cell_idx).ok_or_else(|| {
                            HwpError::RenderError(format!("경로[{}]: 셀 {} 범위 초과", i, cell_idx))
                        })?;
                        &mut cell.paragraphs
                    }
                }
                Some(Control::Shape(shape)) => {
                    if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL {
                        &mut Self::shape_caption_mut(shape)
                            .as_mut()
                            .ok_or_else(|| {
                                HwpError::RenderError(format!(
                                    "경로[{}]: 도형에 캡션이 없습니다",
                                    i
                                ))
                            })?
                            .paragraphs
                    } else {
                        let text_box = super::super::helpers::get_textbox_at_mut(shape, cell_idx)
                            .ok_or_else(|| {
                            HwpError::RenderError(format!(
                                "경로[{}]: controls[{}]가 텍스트 글상자가 아닙니다",
                                i, ctrl_idx
                            ))
                        })?;
                        &mut text_box.paragraphs
                    }
                }
                // 각주·미주는 셀 0이다(머리말·꼬리말과 같은 꼴).
                Some(Control::Footnote(note)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 각주의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    &mut note.paragraphs
                }
                Some(Control::Endnote(note)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 미주의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    &mut note.paragraphs
                }
                Some(Control::Picture(pic)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    let caption = pic.caption.as_mut().ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: controls[{}] 그림에 캡션이 없습니다",
                            i, ctrl_idx
                        ))
                    })?;
                    &mut caption.paragraphs
                }
                Some(ctrl @ (Control::Header(_) | Control::Footer(_))) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 머리말·꼬리말의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    ctrl.header_footer_paragraphs_mut()
                        .expect("머리말·꼬리말 컨트롤")
                }
                // 숨은 설명도 셀 0이다. 캐럿은 두지 않지만 책갈피 이름 바꾸기·지우기가 지난다.
                Some(Control::HiddenComment(comment)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 숨은 설명의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    &mut comment.paragraphs
                }
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "경로[{}]: controls[{}]가 표/글상자/그림 캡션이 아닙니다",
                        i, ctrl_idx
                    )))
                }
            };
            if is_last {
                return Ok(paragraphs);
            }
            para = paragraphs.get_mut(cell_para_idx).ok_or_else(|| {
                HwpError::RenderError(format!(
                    "경로[{}]: 컨테이너 문단 {} 범위 초과",
                    i, cell_para_idx
                ))
            })?;
        }
        unreachable!()
    }

    /// cellPath를 따라가서 최종 셀의 문단에 대한 가변 참조를 얻는다.
    /// path: [(control_index, cell_index, cell_para_index), ...]
    pub(crate) fn get_cell_paragraph_mut_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&mut Paragraph, HwpError> {
        if self
            .resolve_paragraph_by_path(section_idx, parent_para_idx, path)
            .is_ok()
        {
            self.materialize_managed_cell_metrics_for_edit(section_idx);
        }
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }
        let last_path_index = path.len() - 1;
        let cell_para_idx = path[last_path_index].2;
        let cell_paragraphs =
            self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?;
        cell_paragraphs.get_mut(cell_para_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "경로[{}]: 셀문단 {} 범위 초과",
                last_path_index, cell_para_idx
            ))
        })
    }

    /// 경로 기반 문자 인덱스 삽입. 깊이 1은 기존 셀의 리플로우 경로를 쓴다.
    pub fn insert_text_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        if let [(control, cell, para)] = path {
            if !self.is_story_control(section_idx, parent_para_idx, *control) {
                return self.insert_text_in_cell_native(
                    section_idx,
                    parent_para_idx,
                    *control,
                    *cell,
                    *para,
                    char_offset,
                    text,
                );
            }
        }
        self.replace_text_in_cell_by_path(
            section_idx,
            parent_para_idx,
            path,
            char_offset,
            0,
            text,
            false,
        )
    }

    /// 경로 기반 문자 인덱스 삭제.
    pub fn delete_text_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        if let [(control, cell, para)] = path {
            if !self.is_story_control(section_idx, parent_para_idx, *control) {
                return self.delete_text_in_cell_native(
                    section_idx,
                    parent_para_idx,
                    *control,
                    *cell,
                    *para,
                    char_offset,
                    count,
                );
            }
        }
        self.replace_text_in_cell_by_path(
            section_idx,
            parent_para_idx,
            path,
            char_offset,
            count,
            "",
            false,
        )
    }

    /// 커서로 선택한 글의 실제 범위. 중첩 칸의 읽기·입력·되돌리기가 같은 축을 쓴다.
    pub(crate) fn cell_caret_text_range(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        offset: usize,
        count: usize,
    ) -> Result<(usize, usize, bool), HwpError> {
        let para = self.resolve_paragraph_by_path(section_idx, parent_para_idx, path)?;
        let (start, after_control) = logical_to_text_offset(para, offset);
        let end = if count == 0 {
            start
        } else {
            logical_to_text_offset(para, offset.saturating_add(count)).0
        };
        Ok((start, end.saturating_sub(start), after_control))
    }

    // Only a previously reflowed plain line in a horizontal, unsplit cell can
    // keep its frame. A following cell paragraph might inherit a new origin.
    // A repeated header needs no check: the caller requires the whole table on
    // one page, where no header is repeated.
    fn plain_cell_line(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Option<&LineSeg> {
        let &[(control, cell, 0)] = path else {
            return None;
        };
        let section = self.document.sections.get(section_idx)?;
        let Control::Table(table) = section
            .paragraphs
            .get(parent_para_idx)?
            .controls
            .get(control)?
        else {
            return None;
        };
        let cell = table.cells.get(cell)?;
        let [para] = cell.paragraphs.as_slice() else {
            return None;
        };
        let [row] = para.line_segs.as_slice() else {
            return None;
        };
        if table.common.treat_as_char
            || table.common.text_wrap != TextWrap::TopAndBottom
            || table.caption.is_some()
            || cell.row_span != 1
            || cell.text_direction != 0
            || cell.line_wrap != 0
            || !para.cell_lines_edited
            || para.text.trim().is_empty()
            || para.text.chars().any(char::is_control)
            || !para.controls.is_empty()
            || !para.field_ranges.is_empty()
            || !para.orphan_field_ends.is_empty()
            || !para.title_marks.is_empty()
            || para.char_shapes.len() > 1
        {
            return None;
        }
        Some(row)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn page_for_editor_cell(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Option<(u32, LineSeg)> {
        let section = self.document.sections.get(section_idx)?;
        if self.batch_mode
            || self.viewport_layout.is_some()
            || self.pending_pagination_job.is_some()
            || self.deferred_pagination_descriptor.is_some()
            || self.dirty_sections.iter().any(|&dirty| dirty)
            || section.raw_stream.is_some()
            || section.section_def.cell_grid().is_some()
            || self
                .effective_layout_profile()
                .legacy_hwp3_stored_geometry()
            || self
                .render_normalization
                .sections
                .get(section_idx)
                .is_some_and(Option::is_some)
        {
            return None;
        }
        let row = self.plain_cell_line(section_idx, parent_para_idx, path)?;
        let pages = self
            .find_pages_for_paragraph(section_idx, parent_para_idx)
            .ok()?;
        let [page] = pages.as_slice() else {
            return None;
        };
        let first = self.pagination[..section_idx]
            .iter()
            .map(|s| s.pages.len())
            .sum::<usize>();
        let content = self.pagination[section_idx]
            .pages
            .get((*page as usize).checked_sub(first)?)?;
        let whole = content.column_contents.iter().any(|column| {
            !column.endnote_flow
                && column.items.iter().any(|item| {
                    matches!(
                        item, PageItem::Table { para_index, control_index }
                        if *para_index == parent_para_idx && *control_index == path[0].0
                    )
                })
        });
        whole.then(|| (*page, row.clone()))
    }

    /// Native editor ranges are validated scalar offsets, with no inline
    /// controls or paragraph breaks. Keep the same path reflow as before.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn replace_text_in_editor_cell(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        offset: usize,
        count: usize,
        text: &str,
    ) -> Result<Option<u32>, HwpError> {
        let before = self.page_for_editor_cell(section_idx, parent_para_idx, path);
        self.apply_cell_text_range(
            section_idx,
            parent_para_idx,
            path,
            (offset, count, false),
            text,
            before,
        )
    }

    pub(crate) fn replace_text_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        offset: usize,
        count: usize,
        text: &str,
        at_caret: bool,
    ) -> Result<String, HwpError> {
        let normalized = normalize_text_newlines(text);
        let text = normalized.as_ref();
        let range = if at_caret {
            self.cell_caret_text_range(section_idx, parent_para_idx, path, offset, count)?
        } else {
            (offset, count, false)
        };
        self.apply_cell_text_range(section_idx, parent_para_idx, path, range, text, None)?;
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"charOffset\":{}",
            offset + text.chars().count()
        )))
    }

    fn apply_cell_text_range(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        (start, count, after_control): (usize, usize, bool),
        text: &str,
        local_page: Option<(u32, LineSeg)>,
    ) -> Result<Option<u32>, HwpError> {
        let active = active_field_control(
            self.active_field.as_ref(),
            section_idx,
            parent_para_idx,
            Some(path),
        );
        let cell_para = self.get_cell_paragraph_mut_by_path(section_idx, parent_para_idx, path)?;
        replace_paragraph_text(cell_para, start, count, text, active, after_control);

        let inner_cell_para_idx = path.last().map(|entry| entry.2).unwrap_or(0);
        self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, path, inner_cell_para_idx);
        self.recalculate_cell_paragraph_vpos_by_path(
            section_idx,
            parent_para_idx,
            path,
            inner_cell_para_idx,
            None,
        );

        // 최외곽 표 dirty 마킹
        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(section_idx, parent_para_idx, outer_ctrl);

        self.document.sections[section_idx].raw_stream = None;
        let page = local_page.and_then(|(page, old_row)| {
            (self.plain_cell_line(section_idx, parent_para_idx, path)? == &old_row).then_some(page)
        });
        if let Some(page) = page {
            // Layout caches also hold text-dependent single-line overflow
            // decisions keyed by paragraph address. The frame alone is reusable.
            self.layout_engine.clear_layout_caches();
            self.invalidate_render_normalization_section(section_idx);
            self.invalidate_page_tree_cache_page(page);
        } else {
            self.mark_section_dirty(section_idx);
            self.paginate_if_needed();
        }

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: outer_ctrl,
            cell: path[0].1,
        });
        Ok(page)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn replace_cell_text_logical(
        &mut self,
        section: usize,
        paragraph: usize,
        path: &[(usize, usize, usize)],
        from: usize,
        to: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        let active =
            active_field_control(self.active_field.as_ref(), section, paragraph, Some(path));
        let leaf = self.get_cell_paragraph_mut_by_path(section, paragraph, path)?;
        let start = logical_to_text_offset(leaf, from).0;
        replace_paragraph_at_logical_boundary(leaf, from, to, text, active)?;
        // Reuse the same reflow, source invalidation and events as scalar cell
        // edits after the single slot-aware replacement has been performed.
        self.replace_text_in_cell_by_path(section, paragraph, path, start, 0, "", false)
    }

    /// path 기반 셀 내 범위 삭제 (중첩 표 지원). `deleteRangeInCell`(flat)의 cellPath 변형.
    ///
    /// flat deleteRangeInCell 은 controlIndex/cellIndex 를 최외곽(cellPath[0]) 축으로 받아
    /// 중첩 셀에서 바깥 셀을 삭제한다. 이 변형은 path 로 최내곽 셀을 해석해 그 셀의
    /// 문단 목록에 직접 범위 삭제를 적용한다. start_para/end_para 는 최내곽 셀 내부 인덱스다.
    #[allow(clippy::too_many_arguments)]
    pub fn delete_range_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
    ) -> Result<String, HwpError> {
        self.delete_cell_range_by_path(
            section_idx,
            parent_para_idx,
            path,
            start_para,
            start_offset,
            end_para,
            end_offset,
            false,
        )
    }

    /// 셀 선택의 논리 캐럿 범위를 지운다. 기존 글자 축 API와 함께 유지한다.
    #[allow(clippy::too_many_arguments)]
    pub fn delete_range_in_cell_by_path_logical_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
    ) -> Result<String, HwpError> {
        self.delete_cell_range_by_path(
            section_idx,
            parent_para_idx,
            path,
            start_para,
            start_offset,
            end_para,
            end_offset,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn delete_cell_range_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_para: usize,
        start_offset: usize,
        end_para: usize,
        end_offset: usize,
        logical: bool,
    ) -> Result<String, HwpError> {
        let paragraphs =
            self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?;
        let changed = if logical {
            delete_cell_range_logical(paragraphs, start_para, start_offset, end_para, end_offset)?
        } else {
            delete_cell_range(paragraphs, start_para, start_offset, end_para, end_offset)?
        };
        if !changed {
            return Ok(super::super::helpers::json_ok_with(&format!(
                "\"paraIdx\":{},\"charOffset\":{}",
                start_para, start_offset
            )));
        }

        // [#2755] flat `delete_range_native` 셀 분기와 동일하게 병합 생존 문단(start_para)을
        // 셀 폭 기준으로 재래핑한다. by_path 리플로우는 최내곽 셀 폭을 해석하므로 깊이 1·2+ 를
        // 모두 처리하고, by_path 본문이 표/글상자/그림 캡션의 다중 문단까지 처리하는 것과도
        // 정합한다(flat delete_range 는 vpos 재계산을 하지 않으므로 여기서도 리플로우만 한다).
        self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, path, start_para);

        // dirty/이벤트는 delete_text_in_cell_by_path 와 동형(최외곽 컨트롤 기준).
        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(section_idx, parent_para_idx, outer_ctrl);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();
        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: outer_ctrl,
            cell: path[0].1,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"charOffset\":{}",
            start_para, start_offset
        )))
    }

    /// path 기반 셀 문단 분할 (중첩 표 지원)
    ///
    /// `restore_meta` 는 병합 undo 전용이다 — 평면 형제와 같은 규약이다 (Task #2342).
    pub fn split_paragraph_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
        restore_meta: Option<ParaMeta>,
    ) -> Result<String, HwpError> {
        // [#2755] 빈 경로는 패닉이 아니라 Err 로 거절한다. `parse_cell_path` 가 "[]" 에
        // Ok(Vec::new()) 를 반환하므로 빈 경로가 여기 도달할 수 있고, wasm 에서 Rust 패닉은
        // HwpDocument 인스턴스 전체를 무효화한다. get_cell_paragraph(s)_mut_by_path 형제와 동형.
        let last = path
            .last()
            .ok_or_else(|| HwpError::RenderError("경로가 비어있습니다".to_string()))?;
        let cell_para_idx = last.2;
        let paragraph = self
            .get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?
            .get_mut(cell_para_idx)
            .ok_or_else(|| HwpError::RenderError("셀문단 범위 초과".to_string()))?;
        // [#2755] 리플로우 후 재적용할 원본 vpos(분할 대상 문단 첫 seg).
        let split_origin_vpos = paragraph.line_segs.first().map(|seg| seg.vertical_pos);
        let mut new_para = paragraph.split_at(char_offset);
        if let Some(meta) = restore_meta {
            restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
        }
        self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?
            .insert(cell_para_idx + 1, new_para);

        // [#2755] flat split 형제(:2387)와 동일하게 분할된 두 문단을 셀 폭으로 재래핑한 뒤
        // vpos 를 재계산한다(리플로우가 line_segs 를 재작성하므로 shift/recalc 를 그 뒤에 둔다).
        self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, path, cell_para_idx);
        self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, path, cell_para_idx + 1);
        if let Some(vpos) = split_origin_vpos {
            if let Ok(paras) =
                self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)
            {
                if let Some(p) = paras.get_mut(cell_para_idx) {
                    shift_paragraph_vpos_origin(p, vpos);
                }
            }
        }
        self.recalculate_cell_paragraph_vpos_by_path(
            section_idx,
            parent_para_idx,
            path,
            cell_para_idx,
            Some(cell_para_idx + 1),
        );

        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(section_idx, parent_para_idx, outer_ctrl);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: outer_ctrl,
            cell: path[0].1,
        });
        let new_cpi = cell_para_idx + 1;
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellParaIndex\":{},\"charOffset\":0",
            new_cpi
        )))
    }

    /// path 기반 셀 문단 병합 (중첩 표 지원)
    pub fn merge_paragraph_in_cell_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<String, HwpError> {
        // [#2755] 빈 경로는 패닉이 아니라 Err 로 거절한다(split_paragraph_in_cell_by_path 동형).
        let last = path
            .last()
            .ok_or_else(|| HwpError::RenderError("경로가 비어있습니다".to_string()))?;
        let cell_para_idx = last.2;
        if cell_para_idx == 0 {
            return Err(HwpError::RenderError(
                "첫 문단은 병합할 수 없습니다".to_string(),
            ));
        }
        let prev_idx = cell_para_idx - 1;
        let paragraphs =
            self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)?;
        if cell_para_idx >= paragraphs.len() {
            return Err(HwpError::RenderError("셀문단 범위 초과".to_string()));
        }
        // [#2755] 리플로우 후 재적용할 원본 vpos(병합 생존 문단 첫 seg).
        let merge_origin_vpos = paragraphs[prev_idx]
            .line_segs
            .first()
            .map(|seg| seg.vertical_pos);
        let removed = paragraphs.remove(cell_para_idx);
        // 사라지는 문단의 스코프 메타 — undo(split)가 되돌릴 값이다 (Task #2342).
        let removed_meta = removed.capture_meta();
        let previous = &mut paragraphs[prev_idx];
        let merge_point = logical_paragraph_length(previous);
        previous.merge_from(&removed);

        // [#2755] flat merge 형제(:2486)와 동일하게 병합 생존 문단을 셀 폭으로 재래핑한 뒤
        // vpos 를 재계산한다(리플로우가 line_segs 를 재작성하므로 shift/recalc 를 그 뒤에 둔다).
        self.reflow_cell_paragraph_by_path(section_idx, parent_para_idx, path, prev_idx);
        if let Some(vpos) = merge_origin_vpos {
            if let Ok(paras) =
                self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, path)
            {
                if let Some(p) = paras.get_mut(prev_idx) {
                    shift_paragraph_vpos_origin(p, vpos);
                }
            }
        }
        self.recalculate_cell_paragraph_vpos_by_path(
            section_idx,
            parent_para_idx,
            path,
            prev_idx,
            None,
        );

        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(section_idx, parent_para_idx, outer_ctrl);
        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellTextChanged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: outer_ctrl,
            cell: path[0].1,
        });
        let prev_cpi = cell_para_idx - 1;
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellParaIndex\":{},\"charOffset\":{}{}",
            prev_cpi,
            merge_point,
            super::super::helpers::removed_para_meta_field(&removed_meta)
        )))
    }

    /// path 기반 셀 텍스트 조회 (중첩 표 지원)
    pub fn get_text_in_cell_by_path(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        let para = self.resolve_paragraph_by_path(section_idx, parent_para_idx, path)?;
        let text_chars: Vec<char> = para.text.chars().collect();
        let total = text_chars.len();
        if char_offset > total {
            return Err(HwpError::RenderError(format!(
                "char_offset {} 범위 초과 (셀 문단 길이 {})",
                char_offset, total
            )));
        }
        let end = (char_offset + count).min(total);
        Ok(text_chars[char_offset..end].iter().collect())
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::document_core::helpers::removed_para_meta_of;
    use crate::model::paragraph::{CharShapeRef, ColumnBreakType, NumberingRestart};

    #[test]
    fn issue3137_focused_geometry_requires_verified_page_tree_patch() {
        let patch = FocusedPageTreePatch {
            page_index: 0,
            start_rect_json: None,
            dirty_rect: crate::renderer::render_tree::BoundingBox::new(0.0, 0.0, 1.0, 1.0),
        };

        assert!(
            focused_cursor_geometry_json_suffix(None, 1, 2, 3, 4, Some(5.0)).is_empty(),
            "geometry without a verified page patch must not be published"
        );
        assert!(
            focused_cursor_geometry_json_suffix(Some(&patch), 1, 2, 3, 4, None).is_empty(),
            "page patch without verified local delta must not publish geometry"
        );
        assert!(
            focused_cursor_geometry_json_suffix(Some(&patch), 1, 2, 3, 4, Some(5.0))
                .contains("focusedCursorGeometry")
        );
    }

    #[test]
    fn issue3137_focused_fast_path_admits_only_regular_table_cells() {
        use crate::model::document::Section;
        use crate::model::shape::{Caption, DrawingObjAttr, RectangleShape, TextBox};
        use crate::model::table::{Cell, Table};

        let table = Table {
            cells: vec![Cell {
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            }],
            caption: Some(Caption {
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            }),
            ..Default::default()
        };
        let textbox = ShapeObject::Rectangle(RectangleShape {
            drawing: DrawingObjAttr {
                text_box: Some(TextBox {
                    paragraphs: vec![Paragraph::default()],
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        });
        let document = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![
                        Control::Table(Box::new(table)),
                        Control::Shape(Box::new(textbox)),
                    ],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };

        assert!(is_focused_table_cell_target(&document, 0, 0, 0, 0, 0));
        assert!(!is_focused_table_cell_target(
            &document,
            0,
            0,
            0,
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            0,
        ));
        assert!(!is_focused_table_cell_target(&document, 0, 0, 1, 0, 0));
        assert!(!is_focused_table_cell_target(&document, 0, 0, 0, 1, 0));
    }

    /// [#4288] cell_idx==TABLE_CAPTION_CELL_SENTINEL(65534)는 표 캡션 접근
    /// sentinel이다(get_cell_paragraph_mut 등 다른 함수는 이미 처리). split/merge는
    /// 이 sentinel을 걸러내지 않고 table.cells[65534]를 그대로 인덱싱해 패닉했다 —
    /// 손상된 문서가 아니라 캡션에서 Enter/Backspace를 누르는 정상 편집만으로 재현.
    fn table_with_caption(paragraphs: Vec<Paragraph>) -> Document {
        use crate::model::document::Section;
        use crate::model::shape::Caption;
        use crate::model::table::{Cell, Table};

        let table = Table {
            cells: vec![Cell {
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            }],
            caption: Some(Caption {
                paragraphs,
                ..Default::default()
            }),
            ..Default::default()
        };
        Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(table))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn split_paragraph_in_caption_cell_does_not_panic() {
        let mut core = DocumentCore::new_empty();
        core.document = table_with_caption(vec![Paragraph::default()]);

        let result = core.split_paragraph_in_cell_native(
            0,
            0,
            0,
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            0,
            0,
            None,
        );
        assert!(result.is_ok(), "캡션 문단 분할이 패닉 없이 처리되어야 함");
    }

    #[test]
    fn merge_paragraph_in_caption_cell_does_not_panic() {
        let mut core = DocumentCore::new_empty();
        core.document = table_with_caption(vec![Paragraph::default(), Paragraph::default()]);

        let result = core.merge_paragraph_in_cell_native(
            0,
            0,
            0,
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            1,
        );
        assert!(result.is_ok(), "캡션 문단 병합이 패닉 없이 처리되어야 함");
    }

    /// 본문 문단 병합의 undo 가 사라진 문단의 스코프 메타데이터를 되돌리는지 (Task #2342).
    ///
    /// `split_at` 은 새 문단을 앞 문단에서 파생시키므로, 되돌린 문단은 메타 복원 없이는
    /// 문단 1 의 서식을 뒤집어쓴다.
    #[test]
    fn merge_paragraph_undo_restores_removed_paragraph_meta() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "첫째").unwrap();
        core.split_paragraph_native(0, 0, 2, None).unwrap();
        core.insert_text_native(0, 1, 0, "둘째").unwrap();

        core.document.sections[0].paragraphs[0].para_shape_id = 10;
        core.document.sections[0].paragraphs[0].style_id = 1;
        let second = &mut core.document.sections[0].paragraphs[1];
        second.para_shape_id = 20;
        second.style_id = 5;
        second.column_type = ColumnBreakType::Page;
        second.raw_break_type = 0x04;
        second.numbering_restart = Some(NumberingRestart::NewStart(7));
        second.raw_header_extra = vec![0, 0, 0, 0, 0, 0, 0xBB, 0xBB, 0xBB, 0xBB];
        second.tab_extended = vec![[100, 0, 0x0200, 0, 0, 0, 9]];

        let merged = core.merge_paragraph_native(0, 1).unwrap();
        let meta = removed_para_meta_of(&merged);
        core.split_paragraph_native(0, 0, 2, Some(meta)).unwrap();

        let restored = &core.document.sections[0].paragraphs[1];
        assert_eq!(restored.text, "둘째");
        assert_eq!(restored.para_shape_id, 20);
        assert_eq!(restored.style_id, 5);
        assert_eq!(restored.column_type, ColumnBreakType::Page);
        assert_eq!(restored.raw_break_type, 0x04);
        assert_eq!(
            restored.numbering_restart,
            Some(NumberingRestart::NewStart(7))
        );
        assert_eq!(
            restored.raw_header_extra,
            vec![0, 0, 0, 0, 0, 0, 0xBB, 0xBB, 0xBB, 0xBB]
        );
        assert_eq!(restored.tab_extended, vec![[100, 0, 0x0200, 0, 0, 0, 9]]);
        assert_eq!(core.document.sections[0].paragraphs[0].para_shape_id, 10);
    }

    /// 메타를 넘기지 않는 일반 Enter 분할은 앞 문단의 서식을 잇는다 (기존 시맨틱 고정).
    #[test]
    fn split_paragraph_without_meta_inherits_previous_paragraph_shape() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "첫째둘째").unwrap();
        core.document.sections[0].paragraphs[0].para_shape_id = 33;
        core.document.sections[0].paragraphs[0].style_id = 4;

        core.split_paragraph_native(0, 0, 2, None).unwrap();

        let new_para = &core.document.sections[0].paragraphs[1];
        assert_eq!(new_para.para_shape_id, 33);
        assert_eq!(new_para.style_id, 4);
    }

    /// insert_paragraph_native 는 새 문단의 서식을 이웃에서 상속해야 한다.
    ///
    /// `Paragraph::new_empty()` 를 그대로 삽입하면 para_shape_id/style_id 는 0 이 되고
    /// char_shapes 는 비어 저장기가 charPrIDRef="0" 을 쓴다. 0 은 기본 서식이 아니라
    /// 문서 header 의 0번 항목이므로, 삽입된 문단만 다른 서식으로 보인다.
    ///
    /// 경계별로 검증한다: para_idx == 0 / 중간 / 끝(== len) / 상속원 없음.
    fn set_shape(
        core: &mut DocumentCore,
        idx: usize,
        para_shape_id: u16,
        style_id: u8,
        char_shape_id: u32,
    ) {
        let para = &mut core.document.sections[0].paragraphs[idx];
        para.para_shape_id = para_shape_id;
        para.style_id = style_id;
        para.char_shapes = vec![CharShapeRef {
            start_pos: 0,
            char_shape_id,
        }];
    }

    fn shape_of(core: &DocumentCore, idx: usize) -> (u16, u8, Option<u32>) {
        let p = &core.document.sections[0].paragraphs[idx];
        (
            p.para_shape_id,
            p.style_id,
            p.char_shapes.first().map(|cs| cs.char_shape_id),
        )
    }

    /// 서로 다른 서식을 가진 두 문단을 공개 API 로만 구성한다
    /// (composed / para_column_map 을 엔진이 동기화하도록 둔다).
    fn core_with_two_shaped_paragraphs() -> DocumentCore {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "첫째").unwrap();
        core.split_paragraph_native(0, 0, 2, None).unwrap();
        core.insert_text_native(0, 1, 0, "둘째").unwrap();
        set_shape(&mut core, 0, 12, 3, 7);
        set_shape(&mut core, 1, 14, 5, 9);
        core
    }

    /// deleteRange 에 start/end 오프셋이 뒤집힌 값(start > end, 같은 문단)이 들어오면
    /// `end_offset - start_offset` 가 usize 언더플로해서 패닉하면 안 된다.
    #[test]
    fn delete_range_native_rejects_inverted_offsets_same_paragraph() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "ABCDE").unwrap();

        // start_offset(4) > end_offset(1): 뒤집힌 범위
        let result = core.delete_range_native(0, 0, 4, 0, 1, None);
        assert!(
            result.is_err(),
            "뒤집힌 범위는 에러를 반환해야 한다 (패닉 대신)"
        );
    }

    /// deleteRange 에 범위를 벗어난 section_idx/para_idx 가 들어오면
    /// 인덱싱 패닉이 아니라 에러를 반환해야 한다.
    #[test]
    fn delete_range_native_rejects_out_of_bounds_indices() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "ABC").unwrap();

        let result = core.delete_range_native(0, 5, 0, 5, 1, None);
        assert!(
            result.is_err(),
            "범위 밖 para_idx 는 에러를 반환해야 한다 (패닉 대신)"
        );
    }

    #[test]
    fn delete_range_in_cell_by_path_deletes_within_resolved_cell() {
        use crate::model::control::Control;
        use crate::model::table::{Cell, Table};

        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        let mut cell_para = Paragraph::default();
        cell_para.text = "ABCDE".to_string();
        cell_para.char_count = 5;
        cell_para.char_offsets = vec![0, 1, 2, 3, 4];
        let table = Table {
            cells: vec![Cell {
                paragraphs: vec![cell_para],
                ..Default::default()
            }],
            ..Default::default()
        };
        core.document.sections[0].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(table)));
        let ctrl_idx = core.document.sections[0].paragraphs[0].controls.len() - 1;

        // 셀 문단 offset 1..3(BC) 삭제. path 로 최내곽 셀을 해석해야 한다.
        core.delete_range_in_cell_by_path(0, 0, &[(ctrl_idx, 0, 0)], 0, 1, 0, 3)
            .unwrap();

        let Control::Table(t) = &core.document.sections[0].paragraphs[0].controls[ctrl_idx] else {
            panic!("expected table");
        };
        assert_eq!(
            t.cells[0].paragraphs[0].text, "ADE",
            "path 로 해석한 셀에서 BC 가 삭제돼야 한다"
        );
    }

    #[test]
    fn delete_range_in_nested_cell_by_path_preserves_outer_cell() {
        use crate::model::control::Control;
        use crate::model::table::{Cell, Table};

        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        let mut inner_para = Paragraph::default();
        inner_para.text = "INNER".to_string();
        inner_para.char_count = 5;
        inner_para.char_offsets = vec![0, 1, 2, 3, 4];
        let nested_table = Table {
            cells: vec![Cell {
                paragraphs: vec![inner_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut outer_para = Paragraph::default();
        outer_para.text = "OUTER".to_string();
        outer_para.char_count = 5;
        outer_para.char_offsets = vec![0, 1, 2, 3, 4];
        outer_para
            .controls
            .push(Control::Table(Box::new(nested_table)));
        let nested_ctrl_idx = outer_para.controls.len() - 1;
        let outer_table = Table {
            cells: vec![Cell {
                paragraphs: vec![outer_para],
                ..Default::default()
            }],
            ..Default::default()
        };
        core.document.sections[0].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(outer_table)));
        let outer_ctrl_idx = core.document.sections[0].paragraphs[0].controls.len() - 1;
        let path = [(outer_ctrl_idx, 0, 0), (nested_ctrl_idx, 0, 0)];

        // INNER의 1..3(NN)만 지우고, 같은 컨테이너의 바깥 셀 OUTER는 보존해야 한다.
        core.delete_range_in_cell_by_path(0, 0, &path, 0, 1, 0, 3)
            .unwrap();

        let Control::Table(outer) =
            &core.document.sections[0].paragraphs[0].controls[outer_ctrl_idx]
        else {
            panic!("expected outer table");
        };
        assert_eq!(outer.cells[0].paragraphs[0].text, "OUTER");
        let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[nested_ctrl_idx] else {
            panic!("expected nested table");
        };
        assert_eq!(inner.cells[0].paragraphs[0].text, "IER");
    }

    /// [#2755] 셀 폭 200 HWPUNIT + 권위 `line_segs` 를 가진 1×1 표 문서를 만든다.
    ///
    /// `formatting.rs` 의 `cell_reflow_width_tests::core_with_narrow_cell` 과 동형이며,
    /// `line_seg_starts` 로 저장된 줄 경계를 직접 지정해 "실제 `.hwp`/`.hwpx` 에서 파싱한
    /// 셀 문단"(권위 `line_segs` 보유) 상태를 재현한다. 기존 `by_path` 테스트는
    /// `Paragraph::default()` 를 써 `line_segs` 가 비어 있었고, 그 경우 레이아웃의
    /// 셀 재조판(`recompose_cell_lines_in_frame`)이 재래핑해 주므로 결함이 관측되지 않았다.
    ///
    /// 페이지 본문 폭(수만 HWPUNIT)과 셀 폭(200 HWPUNIT)을 극단적으로 벌려, 어떤 폰트 폭
    /// 추정치를 쓰든 "페이지 폭 사용" 과 "셀 폭 사용" 이 줄 수로 갈리게 한다.
    fn core_with_narrow_cell_line_segs(text: &str, line_seg_starts: &[u32]) -> DocumentCore {
        use crate::model::control::Control;
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::page::PageDef;
        use crate::model::paragraph::LineSeg;
        use crate::model::table::{Cell, Table};

        let mut doc = Document::default();

        let mut cell_para = Paragraph {
            text: text.to_string(),
            char_offsets: (0..text.chars().count() as u32).collect(),
            char_count: text.chars().count() as u32,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: line_seg_starts
                .iter()
                .map(|&text_start| LineSeg {
                    text_start,
                    // 실제 native HWP의 유효 LINE_SEG처럼 양의 dimension을 둔다.
                    // 대량 삭제가 `[0, 20]`을 `[0, 0]`으로 접은 경우에도 prefix
                    // guard가 full reflow를 선택하는지를 검증한다.
                    line_height: 1000,
                    text_height: 900,
                    baseline_distance: 750,
                    tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        cell_para.has_para_text = true;

        let mut table = Table {
            row_count: 1,
            col_count: 1,
            ..Default::default()
        };
        table.cells = vec![Cell {
            row: 0,
            col: 0,
            col_span: 1,
            row_span: 1,
            width: 200, // 셀 폭 — 페이지 본문 폭(수만 HWPUNIT)의 1% 미만
            paragraphs: vec![cell_para],
            ..Default::default()
        }];

        let mut para = Paragraph::default();
        para.controls.push(Control::Table(Box::new(table)));

        let mut section = Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    margin_left: 8504,
                    margin_right: 8504,
                    margin_top: 5668,
                    margin_bottom: 4252,
                    margin_header: 4252,
                    margin_footer: 4252,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        };
        section.paragraphs.push(para);
        doc.sections.push(section);

        let mut core = DocumentCore::new_empty();
        core.document = doc;
        core.composed = vec![Vec::new()];
        core.dirty_sections = vec![true];
        core.dirty_paragraphs = vec![None];
        core
    }

    /// 첫 셀의 첫 문단을 꺼낸다.
    fn narrow_cell_para(core: &DocumentCore) -> &Paragraph {
        use crate::model::control::Control;
        let Control::Table(t) = &core.document.sections[0].paragraphs[0].controls[0] else {
            panic!("표 컨트롤이어야 함");
        };
        &t.cells[0].paragraphs[0]
    }

    const RAW_TABLE_FRAME_WIDTH: u32 = 4_998;
    const RESOLVED_TABLE_FRAME_WIDTH: i32 = 5_002;

    fn paragraph_for_table_frame_mutation() -> Paragraph {
        let text = "reflow this cell".to_string();
        let char_offsets = text
            .chars()
            .scan(0u32, |offset, character| {
                let current = *offset;
                *offset += character.len_utf16() as u32;
                Some(current)
            })
            .collect();
        Paragraph {
            char_count: text.encode_utf16().count() as u32 + 1,
            char_offsets,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            has_para_text: true,
            text,
            ..Default::default()
        }
    }

    fn table_with_short_row_frame_target() -> crate::model::table::Table {
        use crate::model::table::{Cell, Table};
        use crate::model::Padding;

        let mut cells = Vec::new();
        for row in 0..2 {
            for col in 0..2 {
                cells.push(Cell {
                    row,
                    col,
                    row_span: 1,
                    col_span: 1,
                    width: RAW_TABLE_FRAME_WIDTH,
                    padding: Padding {
                        left: 141,
                        right: 141,
                        top: 141,
                        bottom: 141,
                    },
                    paragraphs: vec![if (row, col) == (0, 1) {
                        paragraph_for_table_frame_mutation()
                    } else {
                        Paragraph::default()
                    }],
                    ..Default::default()
                });
            }
        }
        let mut table = Table {
            row_count: 2,
            col_count: 2,
            padding: Padding::default(),
            cells,
            ..Default::default()
        };
        table.common.width = 10_000;
        table
    }

    fn core_with_table_frame_mutation_target() -> DocumentCore {
        use crate::model::document::Section;

        let document = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(
                        Box::new(table_with_short_row_frame_target()),
                    )],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core
    }

    fn core_with_nested_table_frame_mutation_target() -> (DocumentCore, Vec<(usize, usize, usize)>)
    {
        use crate::model::document::Section;
        use crate::model::table::{Cell, Table};

        let inner = table_with_short_row_frame_target();
        let outer_table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
                width: 10_000,
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(inner))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let document = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(outer_table))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        (core, vec![(0, 0, 0), (0, 1, 0)])
    }

    /// [#7412] 셀 내용 상자는 한/글 저장본처럼 폭을 4 HWPUNIT 격자로 내려 발행한다.
    /// 소유자 폭(5002)과 원시 폭(4998)은 격자 뒤에도 5000 대 4996 으로 갈린다.
    fn resolved_table_frame_segment_width(dpi: f64) -> i32 {
        let width = crate::renderer::px_to_hwpunit(
            crate::renderer::hwpunit_to_px(RESOLVED_TABLE_FRAME_WIDTH, dpi),
            dpi,
        );
        width - width.rem_euclid(4)
    }

    #[test]
    fn flat_cell_text_mutation_uses_table_owned_frame_width() {
        let mut core = core_with_table_frame_mutation_target();
        let Control::Table(table) = &core.document.sections[0].paragraphs[0].controls[0] else {
            panic!("expected table");
        };
        assert_eq!(
            table.paragraph_frame_owner_widths()[1],
            RESOLVED_TABLE_FRAME_WIDTH
        );

        core.delete_text_in_cell_native(0, 0, 0, 1, 0, 0, 1)
            .expect("flat cell delete should reflow its paragraph");

        let Control::Table(table) = &core.document.sections[0].paragraphs[0].controls[0] else {
            panic!("expected table");
        };
        assert_eq!(
            table.cells[1].paragraphs[0].line_segs[0].segment_width,
            resolved_table_frame_segment_width(core.dpi),
            "flat cell mutation must reflow through the table-owned frame"
        );
    }

    #[test]
    fn nested_cell_text_mutation_uses_table_owned_frame_width() {
        let (mut core, path) = core_with_nested_table_frame_mutation_target();
        let Control::Table(outer) = &core.document.sections[0].paragraphs[0].controls[0] else {
            panic!("expected outer table");
        };
        let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[0] else {
            panic!("expected inner table");
        };
        assert_eq!(
            inner.paragraph_frame_owner_widths()[1],
            RESOLVED_TABLE_FRAME_WIDTH
        );

        core.delete_text_in_cell_by_path(0, 0, &path, 0, 1)
            .expect("nested cell delete should reflow its paragraph");

        let Control::Table(outer) = &core.document.sections[0].paragraphs[0].controls[0] else {
            panic!("expected outer table");
        };
        let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[0] else {
            panic!("expected inner table");
        };
        assert_eq!(
            inner.cells[1].paragraphs[0].line_segs[0].segment_width,
            resolved_table_frame_segment_width(core.dpi),
            "nested cell mutation must reflow through the table-owned frame"
        );
    }

    /// [#2755] 항목 1 — `delete_range_in_cell_by_path` 가 깊이 1 셀에서 셀 폭 리플로우를
    /// 수행해야 한다.
    ///
    /// 형제 `delete_range_native` 의 셀 분기는 단일/다중 문단 양쪽에서
    /// `reflow_cell_paragraph` 를 호출한다. 리플로우가 없으면 저장된 줄 경계가 그대로 남아
    /// 셀이 계속 2줄로 조판되고(둘째 줄은 빈 줄) 행 높이도 줄지 않는다.
    #[test]
    fn delete_range_in_cell_by_path_reflows_depth1_cell_line_segs() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell_line_segs(&text, &[0, 20]);

        // 40자 중 39자를 지운다 — 남는 텍스트는 1자다.
        core.delete_range_in_cell_by_path(0, 0, &[(0, 0, 0)], 0, 0, 0, 39)
            .expect("범위 삭제가 성공해야 함");

        let para = narrow_cell_para(&core);
        assert_eq!(para.text.chars().count(), 1, "39자가 삭제돼야 함");
        let line_count = para.line_segs.len();
        assert_eq!(
            line_count, 1,
            "1자만 남았으므로 셀 폭 리플로우 후 1줄이어야 함 (실제 {line_count}줄 — \
             리플로우가 없으면 저장된 2줄 경계가 그대로 남는다)"
        );
    }

    /// [#2755] 항목 3 — `delete_text_in_cell_by_path` 도 같은 계약을 지켜야 한다.
    ///
    /// 삽입 쌍둥이 `insert_text_in_cell_by_path` 는 #2172 에서 깊이 1 위임 가드를 받았고,
    /// flat `delete_text_in_cell_native` 는 리플로우와 vpos 재계산을 모두 수행한다.
    #[test]
    fn delete_text_in_cell_by_path_reflows_depth1_cell_line_segs() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell_line_segs(&text, &[0, 20]);

        core.delete_text_in_cell_by_path(0, 0, &[(0, 0, 0)], 0, 39)
            .expect("텍스트 삭제가 성공해야 함");

        let para = narrow_cell_para(&core);
        assert_eq!(para.text.chars().count(), 1, "39자가 삭제돼야 함");
        let line_count = para.line_segs.len();
        assert_eq!(
            line_count, 1,
            "1자만 남았으므로 셀 폭 리플로우 후 1줄이어야 함 (실제 {line_count}줄)"
        );
    }

    /// [#2755] 항목 4 — 빈 `cellPath` 는 패닉이 아니라 `Err` 여야 한다.
    ///
    /// `parse_cell_path` 는 `"[]"` 에 대해 `Ok(Vec::new())` 를 반환하므로 빈 경로가 코어까지
    /// 도달할 수 있다. wasm 에서 Rust 패닉은 `HwpDocument` 인스턴스 전체를 무효화한다.
    /// 형제 `get_cell_paragraphs_mut_by_path` / `get_cell_paragraph_mut_by_path` 는 이미
    /// 빈 경로를 `Err` 로 거절한다.
    #[test]
    fn cell_paragraph_ops_by_path_reject_empty_path_with_error() {
        let mut core = core_with_narrow_cell_line_segs("AB", &[0]);

        assert!(
            core.split_paragraph_in_cell_by_path(0, 0, &[], 1, None)
                .is_err(),
            "빈 경로 분할은 Err 여야 한다"
        );
        assert!(
            core.merge_paragraph_in_cell_by_path(0, 0, &[]).is_err(),
            "빈 경로 병합은 Err 여야 한다"
        );
    }

    /// [#2755] 깊이 2 중첩 표: 바깥 표(1셀, 폭 5000) 문단 안에 안쪽 표(1셀, 폭 200 + 권위
    /// line_segs)를 두고, path = [(outer,0,0),(inner,0,0)] 를 함께 돌려준다.
    ///
    /// 깊이 ≥ 2 에서 `reflow_cell_paragraph`(flat 좌표)로는 최내곽 셀을 재래핑할 수 없었다.
    /// `reflow_cell_paragraph_by_path` 가 최내곽 셀 폭(200)을 해석해 재래핑하는지 검증한다.
    fn core_with_nested_narrow_cell(
        text: &str,
        line_seg_starts: &[u32],
    ) -> (DocumentCore, Vec<(usize, usize, usize)>) {
        use crate::model::control::Control;
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::page::PageDef;
        use crate::model::paragraph::LineSeg;
        use crate::model::table::{Cell, Table};

        let mut inner_para = Paragraph {
            text: text.to_string(),
            char_offsets: (0..text.chars().count() as u32).collect(),
            char_count: text.chars().count() as u32,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: line_seg_starts
                .iter()
                .map(|&text_start| LineSeg {
                    text_start,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        inner_para.has_para_text = true;

        let inner_table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                width: 200, // 최내곽 셀 폭
                paragraphs: vec![inner_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut outer_cell_para = Paragraph::default();
        outer_cell_para
            .controls
            .push(Control::Table(Box::new(inner_table)));
        let inner_ctrl_idx = outer_cell_para.controls.len() - 1;

        let outer_table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                width: 5000, // 바깥 셀은 넉넉히 — 안쪽 셀 폭이 실제 리플로우 기준임을 분리
                paragraphs: vec![outer_cell_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut body_para = Paragraph::default();
        body_para
            .controls
            .push(Control::Table(Box::new(outer_table)));
        let outer_ctrl_idx = body_para.controls.len() - 1;

        let mut section = Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    margin_left: 8504,
                    margin_right: 8504,
                    margin_top: 5668,
                    margin_bottom: 4252,
                    margin_header: 4252,
                    margin_footer: 4252,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        };
        section.paragraphs.push(body_para);
        let mut doc = Document::default();
        doc.sections.push(section);

        let mut core = DocumentCore::new_empty();
        core.document = doc;
        core.composed = vec![Vec::new()];
        core.dirty_sections = vec![true];
        core.dirty_paragraphs = vec![None];
        let path = vec![(outer_ctrl_idx, 0, 0), (inner_ctrl_idx, 0, 0)];
        (core, path)
    }

    /// [#2755] 깊이 2 — `delete_range_in_cell_by_path` 가 최내곽 셀을 재래핑한다.
    #[test]
    fn delete_range_in_nested_cell_by_path_reflows_inner_cell() {
        let text = "A".repeat(40);
        let (mut core, path) = core_with_nested_narrow_cell(&text, &[0, 20]);

        core.delete_range_in_cell_by_path(0, 0, &path, 0, 0, 0, 39)
            .expect("범위 삭제가 성공해야 함");

        let paras = core.get_cell_paragraphs_mut_by_path(0, 0, &path).unwrap();
        assert_eq!(paras[0].text.chars().count(), 1, "39자가 삭제돼야 함");
        assert_eq!(
            paras[0].line_segs.len(),
            1,
            "깊이 2 안쪽 셀도 1자만 남으면 1줄로 재래핑돼야 함"
        );
    }

    /// [#2755] 깊이 2 — `delete_text_in_cell_by_path` 가 최내곽 셀을 재래핑한다.
    #[test]
    fn delete_text_in_nested_cell_by_path_reflows_inner_cell() {
        let text = "A".repeat(40);
        let (mut core, path) = core_with_nested_narrow_cell(&text, &[0, 20]);

        core.delete_text_in_cell_by_path(0, 0, &path, 0, 39)
            .expect("텍스트 삭제가 성공해야 함");

        let paras = core.get_cell_paragraphs_mut_by_path(0, 0, &path).unwrap();
        assert_eq!(paras[0].text.chars().count(), 1, "39자가 삭제돼야 함");
        assert_eq!(
            paras[0].line_segs.len(),
            1,
            "깊이 2 안쪽 셀도 재래핑돼야 함"
        );
    }

    /// [#2755] 깊이 2 — `split_paragraph_in_cell_by_path` 가 분할된 두 문단을 재래핑한다.
    #[test]
    fn split_paragraph_in_nested_cell_by_path_reflows_inner_cell() {
        let text = "A".repeat(40);
        let (mut core, path) = core_with_nested_narrow_cell(&text, &[0, 20]);

        // 20 지점에서 분할 → 앞뒤 각각 20자. 폭 200 재래핑이면 각 문단이 여러 줄로 나뉜다.
        core.split_paragraph_in_cell_by_path(0, 0, &path, 20, None)
            .expect("문단 분할이 성공해야 함");

        let paras = core.get_cell_paragraphs_mut_by_path(0, 0, &path).unwrap();
        assert_eq!(paras.len(), 2, "안쪽 셀 문단이 2개로 분할돼야 함");
        assert!(
            paras[0].line_segs.len() > 1,
            "앞 문단(20자)이 좁은 셀 폭으로 재래핑되면 여러 줄이어야 함 (실제 {}줄 — \
             재래핑이 없으면 split_at 이 남긴 1줄)",
            paras[0].line_segs.len()
        );
        assert!(
            paras[1].line_segs.len() > 1,
            "뒤 문단(20자)도 재래핑돼야 함 (실제 {}줄)",
            paras[1].line_segs.len()
        );
    }

    /// [#2755] 깊이 2 — `merge_paragraph_in_cell_by_path` 가 병합 생존 문단을 재래핑한다.
    #[test]
    fn merge_paragraph_in_nested_cell_by_path_reflows_inner_cell() {
        // 안쪽 셀에 짧은 문단 2개를 두고 병합하면 40자가 합쳐져 좁은 폭에서 여러 줄이 된다.
        let (mut core, path) = core_with_nested_narrow_cell(&"A".repeat(20), &[0]);
        {
            let paras = core.get_cell_paragraphs_mut_by_path(0, 0, &path).unwrap();
            let mut second = Paragraph {
                text: "B".repeat(20),
                char_offsets: (0..20).collect(),
                char_count: 20,
                char_shapes: vec![CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 0,
                }],
                line_segs: vec![crate::model::paragraph::LineSeg {
                    text_start: 0,
                    ..Default::default()
                }],
                ..Default::default()
            };
            second.has_para_text = true;
            paras.push(second);
        }

        // 두 번째 문단(index 1)을 첫 번째에 병합.
        let merge_path = vec![path[0], (path[1].0, path[1].1, 1)];
        core.merge_paragraph_in_cell_by_path(0, 0, &merge_path)
            .expect("문단 병합이 성공해야 함");

        let paras = core.get_cell_paragraphs_mut_by_path(0, 0, &path).unwrap();
        assert_eq!(paras.len(), 1, "병합 후 문단은 1개여야 함");
        assert_eq!(paras[0].text.chars().count(), 40, "40자가 합쳐져야 함");
        assert!(
            paras[0].line_segs.len() > 1,
            "병합 문단(40자)이 좁은 셀 폭으로 재래핑되면 여러 줄이어야 함 (실제 {}줄)",
            paras[0].line_segs.len()
        );
    }

    #[test]
    fn insert_paragraph_inherits_shape_from_previous_paragraph() {
        let mut core = core_with_two_shaped_paragraphs();

        // 중간 삽입: 앞 문단(idx 0)에서 상속
        core.insert_paragraph_native(0, 1).unwrap();
        assert_eq!(
            shape_of(&core, 1),
            (12, 3, Some(7)),
            "중간 삽입은 앞 문단 상속"
        );
        assert_eq!(shape_of(&core, 2), (14, 5, Some(9)), "밀려난 문단은 불변");
    }

    #[test]
    fn insert_paragraph_at_zero_inherits_from_following_paragraph() {
        let mut core = core_with_two_shaped_paragraphs();

        // para_idx == 0: 앞 문단이 없으므로 뒤로 밀려날 현재 0번을 상속원으로 쓴다
        core.insert_paragraph_native(0, 0).unwrap();
        assert_eq!(
            shape_of(&core, 0),
            (12, 3, Some(7)),
            "0번 삽입은 뒤 문단 상속"
        );
    }

    #[test]
    fn insert_paragraph_at_end_inherits_from_last_paragraph() {
        let mut core = core_with_two_shaped_paragraphs();
        let para_count = core.document.sections[0].paragraphs.len();

        // para_idx == len: 맨 끝에 덧붙이기, 마지막 문단에서 상속
        core.insert_paragraph_native(0, para_count).unwrap();
        assert_eq!(
            shape_of(&core, para_count),
            (14, 5, Some(9)),
            "끝 삽입은 마지막 문단 상속"
        );
    }

    /// 상속원이 존재하지 않는 유일한 경우 — new_empty() 로 후퇴한다.
    #[test]
    fn new_empty_like_without_char_shapes_leaves_char_shapes_empty() {
        let mut template = Paragraph::new_empty();
        template.para_shape_id = 12;
        template.style_id = 3;
        assert!(template.char_shapes.is_empty());

        let para = Paragraph::new_empty_like(&template);
        assert_eq!(para.para_shape_id, 12);
        assert_eq!(para.style_id, 3);
        assert!(
            para.char_shapes.is_empty(),
            "템플릿에 글자모양이 없으면 빈 채로 둔다"
        );
    }

    /// new_empty_like 는 템플릿 문단 *끝* 글자모양만, start_pos 를 0 으로
    /// 정규화해 가져온다 — 새 문단은 템플릿 뒤에 이어지므로(문단 끝 Enter)
    /// 혼합 글자모양 문단에서 첫 엔트리(7)가 아니라 끝 엔트리(9)가 기준이다.
    #[test]
    fn new_empty_like_takes_last_char_shape_at_pos_zero() {
        let mut template = Paragraph::new_empty();
        template.text = "가나다".to_string();
        template.char_shapes = vec![
            CharShapeRef {
                start_pos: 0,
                char_shape_id: 7,
            },
            CharShapeRef {
                start_pos: 2,
                char_shape_id: 9,
            },
        ];

        let para = Paragraph::new_empty_like(&template);
        assert_eq!(para.char_shapes.len(), 1, "끝 글자모양만 상속");
        assert_eq!(para.char_shapes[0].start_pos, 0);
        assert_eq!(para.char_shapes[0].char_shape_id, 9);
        assert!(para.text.is_empty(), "텍스트는 상속하지 않는다");
    }

    #[test]
    fn test_page_overflow_with_enter() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        assert_eq!(core.page_count(), 1, "초기 페이지 수");
        assert_eq!(
            core.document.sections[0].paragraphs.len(),
            1,
            "초기 문단 수"
        );

        // Enter를 500번 입력하여 페이지 오버플로우 유발
        for i in 0..500 {
            let para_count = core.document.sections[0].paragraphs.len();
            core.split_paragraph_native(0, para_count - 1, 0, None)
                .unwrap();
        }

        let para_count = core.document.sections[0].paragraphs.len();
        let page_count = core.page_count();
        assert_eq!(para_count, 501, "문단 수");
        assert!(
            page_count >= 2,
            "페이지 수: {} (2 이상이어야 함)",
            page_count
        );
    }

    #[test]
    fn test_paragraph_y_positions_after_split() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        // 첫 문단에 긴 텍스트 입력 (줄바꿈 발생)
        let long_text = "The quick brown fox jumps over the lazy dog. ";
        let text = long_text.repeat(5);
        core.insert_text_native(0, 0, 0, &text).unwrap();

        // 첫 문단이 여러 줄로 구성되는지 확인
        let para0_lines = core.composed[0][0].lines.len();
        eprintln!("문단0 줄 수: {}", para0_lines);
        assert!(
            para0_lines >= 2,
            "첫 문단은 2줄 이상이어야 함: {}",
            para0_lines
        );

        // Enter로 문단 분리 (텍스트 끝에서)
        let text_len = core.document.sections[0].paragraphs[0].text.chars().count();
        core.split_paragraph_native(0, 0, text_len, None).unwrap();

        // 두 번째 문단에 텍스트 입력
        core.insert_text_native(0, 1, 0, "Second paragraph")
            .unwrap();

        // 렌더 트리 빌드 (페이지 0)
        let tree = core.build_page_tree(0).unwrap();
        let tree_str = format!("{:?}", tree);

        // 렌더 트리에서 문단들의 Y 좌표를 추출
        // 두 번째 문단 "Second" 텍스트가 존재하는지 확인
        assert!(
            tree_str.contains("Second paragraph"),
            "두 번째 문단 텍스트가 렌더 트리에 없음"
        );

        // 렌더 트리에서 TextRun Y 좌표 확인
        let para0_last_y = find_text_y(&tree.root, "dog.");
        let para1_y = find_text_y(&tree.root, "Second");
        eprintln!(
            "문단0 마지막줄 Y: {:?}, 문단1 Y: {:?}",
            para0_last_y, para1_y
        );

        if let (Some(y0), Some(y1)) = (para0_last_y, para1_y) {
            assert!(
                y1 > y0,
                "문단1 Y({:.1})가 문단0 Y({:.1})보다 커야 함 (겹침 감지)",
                y1,
                y0
            );
        }
    }

    /// 줄간격 160%(기본값)에서 페이지 넘김 확인
    #[test]
    fn test_page_break_with_default_line_spacing() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        // 텍스트를 넣고 Enter로 문단 분리 반복 → 페이지 넘김 검증
        let text = "Line spacing 160 percent default.";
        for i in 0..100 {
            let para_count = core.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core.insert_text_native(0, last, 0, text).unwrap();
            core.split_paragraph_native(0, last, text.len(), None)
                .unwrap();
        }

        let page_count = core.page_count();
        eprintln!("160% 줄간격: 문단 101개, 페이지 수: {}", page_count);
        assert!(
            page_count >= 2,
            "160% 줄간격에서 페이지 넘김 필요: {}",
            page_count
        );
    }

    /// 줄간격 100%에서 200%보다 더 많은 문단이 한 페이지에 들어가는지 확인
    /// (비교 대상이 160%면 height_for_fit 모델의 trail_ls 절약 효과로 1페이지 역전 가능 → 200% 사용)
    #[test]
    fn test_page_break_with_tight_line_spacing() {
        // 100% 줄간격 문서
        let mut core100 = DocumentCore::new_empty();
        core100.create_blank_document_native().unwrap();
        let text = "Tight spacing test line.";
        // 첫 문단에 줄간격 100% 적용
        core100
            .apply_para_format_native(0, 0, r#"{"lineSpacing":100}"#)
            .unwrap();
        for i in 0..500 {
            let para_count = core100.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core100.insert_text_native(0, last, 0, text).unwrap();
            core100
                .split_paragraph_native(0, last, text.len(), None)
                .unwrap();
            // 새 문단에도 100% 적용
            let new_last = core100.document.sections[0].paragraphs.len() - 1;
            core100
                .apply_para_format_native(0, new_last, r#"{"lineSpacing":100}"#)
                .unwrap();
        }
        let pages_100 = core100.page_count();

        // 200% 줄간격 문서 (비교 기준)
        let mut core200 = DocumentCore::new_empty();
        core200.create_blank_document_native().unwrap();
        core200
            .apply_para_format_native(0, 0, r#"{"lineSpacing":200}"#)
            .unwrap();
        for i in 0..500 {
            let para_count = core200.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core200.insert_text_native(0, last, 0, text).unwrap();
            core200
                .split_paragraph_native(0, last, text.len(), None)
                .unwrap();
            let new_last = core200.document.sections[0].paragraphs.len() - 1;
            core200
                .apply_para_format_native(0, new_last, r#"{"lineSpacing":200}"#)
                .unwrap();
        }
        let pages_200 = core200.page_count();

        eprintln!(
            "100% → {}페이지, 200% → {}페이지 (문단 501개)",
            pages_100, pages_200
        );
        // 100%는 200%보다 같거나 적은 페이지 수
        assert!(
            pages_100 <= pages_200,
            "100% 줄간격({})이 200%({})보다 적은/같은 페이지 수여야 함",
            pages_100,
            pages_200
        );
    }

    /// 줄간격 300%에서 160%보다 더 빨리 페이지가 넘어가는지 확인
    #[test]
    fn test_page_break_with_wide_line_spacing() {
        // 300% 줄간격
        let mut core300 = DocumentCore::new_empty();
        core300.create_blank_document_native().unwrap();
        let text = "Wide spacing test line.";
        core300
            .apply_para_format_native(0, 0, r#"{"lineSpacing":300}"#)
            .unwrap();
        for i in 0..30 {
            let para_count = core300.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core300.insert_text_native(0, last, 0, text).unwrap();
            core300
                .split_paragraph_native(0, last, text.len(), None)
                .unwrap();
            let new_last = core300.document.sections[0].paragraphs.len() - 1;
            core300
                .apply_para_format_native(0, new_last, r#"{"lineSpacing":300}"#)
                .unwrap();
        }
        let pages_300 = core300.page_count();

        // 160% 줄간격 (동일 문단 수)
        let mut core160 = DocumentCore::new_empty();
        core160.create_blank_document_native().unwrap();
        for i in 0..30 {
            let para_count = core160.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core160.insert_text_native(0, last, 0, text).unwrap();
            core160
                .split_paragraph_native(0, last, text.len(), None)
                .unwrap();
        }
        let pages_160 = core160.page_count();

        eprintln!(
            "300% → {}페이지, 160% → {}페이지 (문단 31개)",
            pages_300, pages_160
        );
        assert!(
            pages_300 >= pages_160,
            "300% 줄간격({})이 160%({})보다 많은/같은 페이지 수여야 함",
            pages_300,
            pages_160
        );
    }

    /// 혼합 줄간격: 문단마다 다른 줄간격에서 페이지 넘김 정상 동작 확인
    #[test]
    fn test_page_break_with_mixed_line_spacing() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        let spacings = [160, 100, 300, 250, 120, 200];
        let text = "Mixed spacing paragraph content here.";

        for i in 0..120 {
            let para_count = core.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core.insert_text_native(0, last, 0, text).unwrap();
            // 현재 문단에 다양한 줄간격 적용
            let spacing = spacings[i % spacings.len()];
            let json = format!(r#"{{"lineSpacing":{}}}"#, spacing);
            core.apply_para_format_native(0, last, &json).unwrap();
            core.split_paragraph_native(0, last, text.len(), None)
                .unwrap();
        }

        let page_count = core.page_count();
        let para_count = core.document.sections[0].paragraphs.len();
        eprintln!(
            "혼합 줄간격: 문단 {}개, 페이지 수: {}",
            para_count, page_count
        );
        assert!(
            page_count >= 2,
            "혼합 줄간격에서 페이지 넘김 필요: {}",
            page_count
        );

        // 각 페이지에 문단이 배치되었는지 확인 (렌더 트리 빌드 가능)
        for p in 0..page_count {
            let tree = core.build_page_tree(p as u32);
            assert!(
                tree.is_ok(),
                "페이지 {} 렌더 트리 빌드 실패: {:?}",
                p,
                tree.err()
            );
        }
    }

    /// 고정(Fixed) 줄간격에서 페이지 넘김 정상 동작 확인
    #[test]
    fn test_page_break_with_fixed_line_spacing() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        let text = "Fixed spacing paragraph.";
        // Fixed 줄간격 30px
        core.apply_para_format_native(0, 0, r#"{"lineSpacing":30,"lineSpacingType":"Fixed"}"#)
            .unwrap();

        for i in 0..50 {
            let para_count = core.document.sections[0].paragraphs.len();
            let last = para_count - 1;
            core.insert_text_native(0, last, 0, text).unwrap();
            core.split_paragraph_native(0, last, text.len(), None)
                .unwrap();
            let new_last = core.document.sections[0].paragraphs.len() - 1;
            core.apply_para_format_native(
                0,
                new_last,
                r#"{"lineSpacing":30,"lineSpacingType":"Fixed"}"#,
            )
            .unwrap();
        }

        let page_count = core.page_count();
        eprintln!("Fixed 줄간격: 문단 51개, 페이지 수: {}", page_count);
        assert!(
            page_count >= 1,
            "Fixed 줄간격에서 페이지 수 확인: {}",
            page_count
        );

        // 렌더 트리 정상 빌드 확인
        for p in 0..page_count {
            let tree = core.build_page_tree(p as u32);
            assert!(tree.is_ok(), "페이지 {} 렌더 트리 빌드 실패", p);
        }
    }

    /// 각 줄간격별 페이지당 수용 줄 수가 논리적으로 맞는지 확인
    #[test]
    fn test_line_count_per_page_varies_by_spacing() {
        let spacings = vec![100, 160, 250, 300];
        let mut page_counts = Vec::new();

        for spacing in &spacings {
            let mut core = DocumentCore::new_empty();
            core.create_blank_document_native().unwrap();
            let json = format!(r#"{{"lineSpacing":{}}}"#, spacing);
            core.apply_para_format_native(0, 0, &json).unwrap();

            let text = "Test line for spacing comparison.";
            for _ in 0..60 {
                let last = core.document.sections[0].paragraphs.len() - 1;
                core.insert_text_native(0, last, 0, text).unwrap();
                core.split_paragraph_native(0, last, text.len(), None)
                    .unwrap();
                let new_last = core.document.sections[0].paragraphs.len() - 1;
                core.apply_para_format_native(0, new_last, &json).unwrap();
            }
            page_counts.push((*spacing, core.page_count()));
        }

        eprintln!("줄간격별 페이지 수 (문단 61개):");
        for (spacing, pages) in &page_counts {
            eprintln!("  {}% → {}페이지", spacing, pages);
        }

        // 줄간격이 클수록 페이지 수가 많아야 함
        for i in 1..page_counts.len() {
            assert!(
                page_counts[i].1 >= page_counts[i - 1].1,
                "줄간격 {}%({})가 {}%({})보다 적은 페이지 수",
                page_counts[i].0,
                page_counts[i].1,
                page_counts[i - 1].0,
                page_counts[i - 1].1
            );
        }
    }

    /// 기존 문서 중간 문단의 줄간격을 10%씩 증가시키면 페이지 경계를 정확히 돌파하는지 검증
    #[test]
    fn test_page_boundary_with_incremental_spacing_increase() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        // 160% 줄간격으로 30개의 multi-line 문단 생성 (1페이지에 거의 맞도록)
        // height_for_fit 모델에서 trailing line_spacing은 제외되므로,
        // single-line 문단으로는 spacing 증가 효과가 약화됨 → multi-line text 사용
        let text = "Test paragraph for spacing. ".repeat(20);
        let text = text.as_str();
        for _ in 0..29 {
            let last = core.document.sections[0].paragraphs.len() - 1;
            core.insert_text_native(0, last, 0, text).unwrap();
            core.split_paragraph_native(0, last, text.len(), None)
                .unwrap();
        }
        // 마지막 문단에도 텍스트
        let last = core.document.sections[0].paragraphs.len() - 1;
        core.insert_text_native(0, last, 0, text).unwrap();

        let initial_pages = core.page_count();
        eprintln!(
            "초기 페이지 수: {} (30 multi-line 문단 160%)",
            initial_pages
        );

        // 문단 15~25의 줄간격을 10%씩 증가 (170%, 180%, ..., 270%)
        let mut prev_pages = initial_pages;
        let mut boundary_crossed_at = 0;
        for step in 0..20 {
            let spacing = 170 + step * 10; // 170% → 360%
            for para_idx in 5..30 {
                if para_idx < core.document.sections[0].paragraphs.len() {
                    let json = format!(r#"{{"lineSpacing":{}}}"#, spacing);
                    core.apply_para_format_native(0, para_idx, &json).unwrap();
                }
            }
            let pages = core.page_count();
            if pages > prev_pages && boundary_crossed_at == 0 {
                boundary_crossed_at = spacing;
                eprintln!(
                    "  페이지 경계 돌파: {}% 줄간격에서 {}→{}페이지",
                    spacing, prev_pages, pages
                );
            }
            prev_pages = pages;
        }

        eprintln!("최종 페이지 수: {} (줄간격 360%)", prev_pages);
        assert!(
            prev_pages > initial_pages,
            "줄간격 증가로 페이지 수 증가 필요: {} → {}",
            initial_pages,
            prev_pages
        );
        assert!(
            boundary_crossed_at > 0,
            "페이지 경계 돌파 시점이 감지되어야 함"
        );

        // 모든 페이지 렌더 트리 정상 빌드 확인
        for p in 0..prev_pages {
            let tree = core.build_page_tree(p as u32);
            assert!(
                tree.is_ok(),
                "페이지 {} 렌더 트리 빌드 실패: {:?}",
                p,
                tree.err()
            );
        }
    }

    /// 셀 문단 편집 관문은 새 줄을 source partition으로 원자 발행한다.
    #[test]
    fn reflow_cell_paragraph_publishes_current_stored_partition() {
        use crate::model::control::Control;
        use crate::model::table::{Cell, Table};

        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        let mut cell_para = Paragraph::default();
        cell_para.text = "ABCDE".to_string();
        cell_para.char_count = 6;
        cell_para.char_offsets = vec![0, 1, 2, 3, 4];
        cell_para.char_shapes = vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }];
        cell_para.invalidate_layout_inputs();

        let table = Table {
            cells: vec![Cell {
                width: 8000, // 내폭 > 0 이어야 관문이 reflow_line_segs 까지 진행
                paragraphs: vec![cell_para],
                ..Default::default()
            }],
            ..Default::default()
        };
        core.document.sections[0].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(table)));
        let ctrl_idx = core.document.sections[0].paragraphs[0].controls.len() - 1;

        // flat 관문
        core.reflow_cell_paragraph(0, 0, ctrl_idx, 0, 0);
        let partition_is_current = |core: &DocumentCore| {
            let Control::Table(t) = &core.document.sections[0].paragraphs[0].controls[ctrl_idx]
            else {
                panic!("expected table");
            };
            !t.cells[0].paragraphs[0].stored_text_partition_is_dirty()
        };
        assert!(partition_is_current(&core));

        // path 관문도 같은 source-partition publication을 소유한다.
        {
            let Control::Table(t) = &mut core.document.sections[0].paragraphs[0].controls[ctrl_idx]
            else {
                panic!("expected table");
            };
            t.cells[0].paragraphs[0].invalidate_layout_inputs();
        }
        core.reflow_cell_paragraph_by_path(0, 0, &[(ctrl_idx, 0, 0)], 0);
        assert!(partition_is_current(&core));
    }

    /// 셀 그림 삭제 뒤 renderer verdict는 새 composition에만 만들어진다.
    #[test]
    fn cell_picture_delete_updates_source_without_cache_state() {
        use crate::model::control::Control;
        use crate::model::image::Picture;
        use crate::model::paragraph::LineSeg;
        use crate::model::table::{Cell, Table};

        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();

        // 저장 ls==1 + 인라인 그림 2개 + 넓은 char run 셀 문단 (리뷰어 시나리오).
        let mut cell_para = Paragraph::default();
        cell_para.text = "가나다라마바사아".to_string();
        let n = cell_para.text.chars().count() as u32;
        // 그림 2개(8×2 code unit)가 텍스트 앞에 배치된 오프셋 구조.
        cell_para.char_offsets = (0..n).map(|i| 16 + i).collect();
        cell_para.char_count = n + 16 + 1;
        cell_para.char_shapes = vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }];
        cell_para.line_segs = vec![LineSeg {
            text_start: 0,
            line_height: 800,
            baseline_distance: 640,
            ..Default::default()
        }];
        let mut pic = Picture::default();
        pic.common.width = 1000;
        pic.common.height = 1000; // 남은 그림 height>0 → branch 1 (높이 조정만)
        cell_para
            .controls
            .push(Control::Picture(Box::new(pic.clone())));
        cell_para.controls.push(Control::Picture(Box::new(pic)));
        cell_para.ctrl_data_records = vec![None, None];

        let table = Table {
            cells: vec![Cell {
                width: 8000,
                paragraphs: vec![cell_para],
                ..Default::default()
            }],
            ..Default::default()
        };
        core.document.sections[0].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(table)));
        let ctrl_idx = core.document.sections[0].paragraphs[0].controls.len() - 1;

        let path_json = format!(
            r#"[{{"controlIdx":{},"cellIdx":0,"cellParaIdx":0}}]"#,
            ctrl_idx
        );
        core.delete_cell_picture_control_by_path_native(0, 0, &path_json, 0)
            .expect("셀 그림 삭제");

        let Control::Table(t) = &core.document.sections[0].paragraphs[0].controls[ctrl_idx] else {
            panic!("expected table");
        };
        let para = &t.cells[0].paragraphs[0];
        assert_eq!(para.controls.len(), 1, "그림 1개가 삭제돼야 함");
    }

    #[test]
    fn picture_frame_column_convergence_accepts_stable_and_rejects_exhaustion() {
        const HOST: usize = 325;

        let projected = next_picture_band_column(HOST, 0, 1, 2)
            .expect("a changed column has reprojection budget")
            .expect("a changed column needs another projection");
        assert_eq!(projected, 1);
        assert_eq!(
            next_picture_band_column(HOST, projected, 1, 1)
                .expect("a stable projection must converge"),
            None,
            "the host keeps the column that supplied its final projection"
        );

        let mut projected = 0;
        let mut reprojections_remaining = 2;
        for observed in [1, 0] {
            projected =
                next_picture_band_column(HOST, projected, observed, reprojections_remaining)
                    .expect("the bounded reprojection is still available")
                    .expect("an alternating column needs another projection");
            reprojections_remaining -= 1;
        }
        assert_eq!(projected, 0);
        assert_eq!(reprojections_remaining, 0);
        assert!(
            matches!(
                next_picture_band_column(HOST, projected, 1, reprojections_remaining),
                Err(HwpError::RenderError(ref message))
                    if message == "그림 배치 영역(325..)의 단 배치가 수렴하지 않습니다"
            ),
            "an exhausted alternating column sequence must be rejected before commit"
        );
    }
}
