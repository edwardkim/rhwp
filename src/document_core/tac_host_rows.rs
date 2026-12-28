//! 편집으로 높이가 바뀐 글자처럼 취급 표의 크기와 그 표가 놓인 본문 저장 줄을 맞춘다.
//!
//! 한컴은 칸 높이(cellSz)는 그대로 두고 표 높이(sz)를 행 내용으로 다시 정한다. 표가 놓인
//! 저장 줄도 같은 차이만큼 키우거나 줄이고, 그 뒤 줄과 뒤 문단의 vpos를 같은 차이만큼
//! 옮긴다. 표 앞 줄(구역·단 정의만 든 줄 등)과 문단 사이 간격은 저장값 그대로 둔다.
//! 저장 줄이 옛 높이로 남으면 그 줄을 쓰는 배치가 표를 거절하고, 다시 열면 뒤 문단이
//! 옛 줄 끝으로 올라붙는다. 높이는 쪽 나누기가 잰 값을 쓰고, 줄을 고치면 쪽을 다시 나눈다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{TextWrap, VertRelTo};
use crate::renderer::composer::paragraph_flow_end;
use crate::renderer::layout::control_line_seg_index;
use crate::renderer::pagination::{PageContent, PageItem};
use crate::renderer::px_to_hwpunit;

/// px 왕복 반올림 오차는 높이 변화로 보지 않는다.
const ROUNDING_HU: i64 = 10;

/// 고치는 중인 글자처럼 취급 그림·도형의 자리와 고치기 전 점유 크기(HU).
/// `owner`는 그 개체가 든 문단까지의 칸 경로이고, 본문 개체면 비어 있다.
pub(crate) struct InlineObject {
    section: usize,
    paragraph: usize,
    owner: Vec<(usize, usize, usize)>,
    control: usize,
    size: (i32, i32),
}

/// 직전 쪽 나누기 측정과 비교할 표: (구역, 문단, 컨트롤, 직전 측정 높이 px).
pub(crate) type TacHostRowCandidate = (usize, usize, usize, f64);

impl DocumentCore {
    /// 편집 대상이 알려진 경우 구역을 다시 조합하기 전에 그 표의 직전 측정값만 보관한다.
    pub(crate) fn tac_host_row_candidate(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Option<TacHostRowCandidate> {
        let control = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(para_idx)?
            .controls
            .get(control_idx)?;
        if !matches!(control, Control::Table(table) if table.common.treat_as_char) {
            return None;
        }
        let previous = self
            .measured_sections
            .get(section_idx)?
            .get_measured_table(para_idx, control_idx)?;
        Some((section_idx, para_idx, control_idx, previous.total_height))
    }

    /// 캡션 글을 고치기 직전에 부른다. `path` 끝 마디가 그림이나 도형의 캡션일 때만 적는다.
    pub(crate) fn remember_caption_host(
        &mut self,
        section: usize,
        paragraph: usize,
        path: &[(usize, usize, usize)],
    ) {
        let Some((&(control, cell, _), owner)) = path.split_last() else {
            return;
        };
        let caption = match self.inline_object_host(section, paragraph, owner) {
            Some(host) => match host.controls.get(control) {
                Some(Control::Picture(_)) => true,
                Some(Control::Shape(_)) => cell == super::TABLE_CAPTION_CELL_SENTINEL,
                _ => false,
            },
            None => false,
        };
        if caption {
            self.remember_inline_object(section, paragraph, owner, control);
        }
    }

    /// 글자처럼 취급 그림·도형을 고치기 직전에 부른다. 한 편집이 같은 개체를 여러 번 만지면
    /// 처음 크기를 지킨다.
    pub(crate) fn remember_inline_object(
        &mut self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
        control: usize,
    ) {
        let Some(size) = self.inline_object_size(section, paragraph, owner, control) else {
            return;
        };
        if self.inline_object.as_ref().is_some_and(|object| {
            (object.section, object.paragraph, object.control) == (section, paragraph, control)
                && object.owner == owner
        }) {
            return;
        }
        self.sync_inline_object();
        self.inline_object = Some(InlineObject {
            section,
            paragraph,
            owner: owner.to_vec(),
            control,
            size,
        });
    }

    /// 고친 개체의 점유 크기가 달라졌으면(캡션 줄 수가 바뀐 때 등) 그 개체가 놓인 글줄을 다시
    /// 잡는다. 옛 높이로 남은 줄은 개체를 줄 위로 밀어 올리고 뒤 문단이 캡션에 겹친다.
    pub(crate) fn sync_inline_object(&mut self) {
        let Some(InlineObject {
            section,
            paragraph,
            owner,
            control,
            size,
        }) = self.inline_object.take()
        else {
            return;
        };
        if self
            .inline_object_size(section, paragraph, &owner, control)
            .is_none_or(|now| now == size)
        {
            return;
        }
        if let Some(&(_, _, inner)) = owner.last() {
            self.reflow_cell_paragraph_by_path(section, paragraph, &owner, inner);
            self.recalculate_cell_paragraph_vpos_by_path(section, paragraph, &owner, inner, None);
        } else {
            let stored_end =
                paragraph_flow_end(&self.document.sections[section].paragraphs[paragraph]);
            self.reflow_paragraph(section, paragraph);
            let hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos(
                &mut self.document.sections[section].paragraphs,
                paragraph,
                None,
                stored_end,
                &self.styles,
                self.dpi,
                hwp3_layout,
            );
        }
        self.document.sections[section].raw_stream = None;
        self.recompose_section(section);
    }

    fn inline_object_host(
        &self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
    ) -> Option<&Paragraph> {
        if owner.is_empty() {
            self.document
                .sections
                .get(section)?
                .paragraphs
                .get(paragraph)
        } else {
            self.resolve_paragraph_by_path(section, paragraph, owner)
                .ok()
        }
    }

    pub(crate) fn inline_object_size(
        &self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
        control: usize,
    ) -> Option<(i32, i32)> {
        let control = self
            .inline_object_host(section, paragraph, owner)?
            .controls
            .get(control)?;
        matches!(control, Control::Picture(_) | Control::Shape(_))
            .then(|| crate::renderer::composer::inline_control_size_hwp(control))
            .flatten()
    }

    /// 이번 쪽 나누기에서 다시 잴, 바뀐 문단의 글자처럼 취급 표와 직전 측정 높이.
    /// 구역 전체를 다시 재는 경우(불러오기 등)는 편집한 표를 가릴 수 없어 넣지 않는다.
    pub(crate) fn tac_host_row_candidates(&self) -> Vec<TacHostRowCandidate> {
        let mut candidates = Vec::new();
        for (section_idx, dirty) in self.dirty_paragraphs.iter().enumerate() {
            let (Some(dirty), Some(section)) =
                (dirty.as_deref(), self.document.sections.get(section_idx))
            else {
                continue;
            };
            for (para_idx, para) in section.paragraphs.iter().enumerate() {
                if !dirty.get(para_idx).copied().unwrap_or(false) {
                    continue;
                }
                for control_idx in 0..para.controls.len() {
                    if let Some(candidate) =
                        self.tac_host_row_candidate(section_idx, para_idx, control_idx)
                    {
                        candidates.push(candidate);
                    }
                }
            }
        }
        candidates
    }

    /// 쪽 나누기가 방금 잰 높이가 직전과 달라진 표의 저장 줄을 맞춘다. 바꾼 것이 있으면 true다.
    /// 쪽 나누기와 같은 측정값을 쓰므로, 다시 쪽을 나누면 저장 줄 경로가 표를 받아들인다.
    pub(crate) fn sync_tac_host_rows(&mut self, candidates: &[TacHostRowCandidate]) -> bool {
        let rounding = crate::renderer::hwpunit_to_px(ROUNDING_HU as i32, self.dpi);
        let mut changed = false;
        for &(section_idx, para_idx, control_idx, previous) in candidates {
            let Some(current) = self
                .measured_sections
                .get(section_idx)
                .and_then(|section| section.get_measured_table(para_idx, control_idx))
                .map(|table| table.total_height)
            else {
                continue;
            };
            if (current - previous).abs() <= rounding {
                continue;
            }
            changed |= self.sync_tac_host_row(section_idx, para_idx, control_idx, current);
        }
        changed
    }

    /// 표 줄을 맞추며 옮긴 문단이 지금 쪽 나누기에서 한 단짜리 쪽 맨 앞에 놓였는데 저장 줄은
    /// 앞 쪽에 이어 있는 자리: (구역, 문단).
    pub(crate) fn shifted_page_starts(&self) -> Vec<(usize, usize)> {
        let mut starts = Vec::new();
        for (section_idx, result) in self.pagination.iter().enumerate() {
            let Some(section) = self.document.sections.get(section_idx) else {
                continue;
            };
            for pair in result.pages.windows(2) {
                // 글줄은 앞 쪽에 남고 자기 표만 넘어온 문단은 이 쪽에서 시작하지 않는다.
                let Some(para_idx) = page_start_paragraph(&pair[1])
                    .filter(|&index| !holds_paragraph(&pair[0], index))
                else {
                    continue;
                };
                if section
                    .paragraphs
                    .get(para_idx)
                    .is_some_and(|para| para.stored_flow_shifted)
                    && continues_previous(&section.paragraphs, para_idx).is_some()
                {
                    starts.push((section_idx, para_idx));
                }
            }
        }
        starts
    }

    /// 저장 사본에서 그 문단부터 쪽 원점 좌표로 적는다. 한컴은 쪽 첫 문단의 첫 줄 vpos를 그
    /// 문단 위 간격으로 적는다. 앞 쪽에 잇는 저장 줄이 남으면 다시 열 때 저장 사다리를 따르는
    /// 조판이 그 문단을 앞 쪽에 둔다. 편집 중인 저장 줄은 이어 둔 채라 다음 편집도 쪽을 새로
    /// 나눈다(쪽 원점을 편집 중에 적으면 표가 더 자랄 때 그 자리가 강제 쪽 나눔으로 남는다).
    pub(crate) fn write_page_starts(&self, document: &mut Document, starts: &[(usize, usize)]) {
        for &(section_idx, para_idx) in starts {
            let Some(paragraphs) = document
                .sections
                .get_mut(section_idx)
                .map(|section| &mut section.paragraphs)
            else {
                continue;
            };
            let Some((first, previous_end)) = continues_previous(paragraphs, para_idx) else {
                continue;
            };
            let spacing_before = self
                .styles
                .para_styles
                .get(paragraphs[para_idx].para_shape_id as usize)
                .map_or(0, |style| {
                    px_to_hwpunit(style.spacing_before, self.dpi).max(0)
                });
            shift_following(
                paragraphs,
                para_idx,
                Some(previous_end),
                spacing_before.saturating_sub(first),
            );

            // If the edited paragraph flow moved material onto a new page
            // before its former start, the old zero must not open a second
            // page. Use only adjacent, complete items accepted on this
            // actual single-column page. Explicit breaks and split items
            // retain their own source frames.
            let page = self.pagination.get(section_idx).and_then(|result| {
                result
                    .pages
                    .iter()
                    .find(|page| page_start_paragraph(page) == Some(para_idx))
            });
            let Some([column]) = page.map(|page| page.column_contents.as_slice()) else {
                continue;
            };
            for pair in column.items.windows(2) {
                let PageItem::FullParagraph {
                    para_index: previous,
                } = pair[0]
                else {
                    continue;
                };
                let next = match pair[1] {
                    PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                        para_index
                    }
                    _ => continue,
                };
                if previous.checked_add(1) != Some(next) {
                    continue;
                }
                let Some(current) = paragraphs.get(next) else {
                    continue;
                };
                let Some(line) = current.line_segs.first() else {
                    continue;
                };
                if line.vertical_pos != 0
                    || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || current.column_type != crate::model::paragraph::ColumnBreakType::None
                    || self
                        .styles
                        .para_styles
                        .get(current.para_shape_id as usize)
                        .is_some_and(|style| style.page_break_before)
                {
                    continue;
                }
                let Some(end) = paragraph_flow_end(&paragraphs[previous]) else {
                    continue;
                };
                let gap = self
                    .styles
                    .para_styles
                    .get(paragraphs[previous].para_shape_id as usize)
                    .map_or(0.0, |style| style.spacing_after)
                    + self
                        .styles
                        .para_styles
                        .get(current.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before);
                shift_following(
                    paragraphs,
                    next,
                    None,
                    end.saturating_add(px_to_hwpunit(gap, self.dpi)),
                );
            }
        }
    }

    fn sync_tac_host_row(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        measured_px: f64,
    ) -> bool {
        let content = i64::from(px_to_hwpunit(measured_px, self.dpi));
        let Some(paragraphs) = self
            .document
            .sections
            .get_mut(section_idx)
            .map(|section| &mut section.paragraphs)
        else {
            return false;
        };
        let Some(declared) = paragraphs
            .get(para_idx)
            .and_then(|para| para.controls.get(control_idx))
            .and_then(|ctrl| match ctrl {
                Control::Table(table) => Some(i64::from(table.common.height)),
                _ => None,
            })
        else {
            return false;
        };
        let Some(shifted) = move_host_row(paragraphs, para_idx, control_idx, declared, content)
        else {
            return false;
        };
        self.recompose_paragraph(section_idx, para_idx);
        self.mark_paragraph_dirty(section_idx, para_idx);
        for index in shifted {
            self.mark_paragraph_dirty(section_idx, index);
        }
        self.mark_section_dirty(section_idx);
        true
    }
}

/// 한 문단 목록(본문·셀·글상자) 안에서 `paragraphs[para_idx]`의 글자처럼 취급 표가
/// `declared`에서 `content`로 높이가 바뀌었을 때, 표가 놓인 저장 줄과 같은 저장 흐름의
/// 뒤 문단 vpos를 같은 차이만큼 옮기고 표 높이를 갱신한다.
/// 바뀐 뒤 문단 번호 목록을 돌려주며, 아무것도 바꾸지 않으면 None이다.
pub(crate) fn move_host_row(
    paragraphs: &mut [Paragraph],
    para_idx: usize,
    control_idx: usize,
    declared: i64,
    content: i64,
) -> Option<Vec<usize>> {
    let para = paragraphs.get(para_idx)?;
    let Some(Control::Table(table)) = para.controls.get(control_idx) else {
        return None;
    };
    if !table.common.treat_as_char
        || table.caption.is_some()
        || table.common.height == 0
        || declared <= 0
    {
        return None;
    }
    // 표 외곽 상자 전체가 그 줄의 글자 높이일 때만 표가 그 저장 줄을 소유한다.
    let row = control_line_seg_index(para, control_idx)?;
    let seg = para.line_segs.get(row)?;
    let old_band =
        declared + i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || i64::from(seg.text_height) != old_band
    {
        return None;
    }
    let delta = content - declared;
    if delta.abs() <= ROUNDING_HU || content <= 0 {
        return None;
    }
    let (Ok(content), Ok(delta), Ok(old_band)) = (
        u32::try_from(content),
        i32::try_from(delta),
        i32::try_from(old_band),
    ) else {
        return None;
    };
    let new_band = old_band.saturating_add(delta);
    let old_end = paragraph_flow_end(para);

    let para = &mut paragraphs[para_idx];
    if let Some(Control::Table(table)) = para.controls.get_mut(control_idx) {
        table.sync_ctrl_height(content);
    }
    for (index, seg) in para.line_segs.iter_mut().enumerate() {
        // 한컴은 문단의 모든 줄 line_height에 가장 높은 줄 높이를 적는다.
        if seg.line_height == old_band {
            seg.line_height = new_band;
        }
        if index == row {
            seg.text_height = new_band;
            seg.baseline_distance = ((i64::from(seg.baseline_distance) * i64::from(new_band)
                + i64::from(old_band) / 2)
                / i64::from(old_band)) as i32;
        } else if index > row {
            seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
        }
    }
    shift_source_positions(para, row + 1, delta);
    Some(shift_following(paragraphs, para_idx + 1, old_end, delta))
}

/// 한 문단 목록 안에서 `paragraphs[para_idx]`에 문단 기준으로 붙은 위아래 배치 표
/// (글자처럼 취급 아님)가 `declared`에서 `height`로 높이가 바뀌었을 때, 옛 표 아래 끝보다
/// 아래에 저장된 그 문단의 줄과 같은 저장 흐름의 뒤 문단 vpos를 같은 차이만큼 옮긴다.
/// 표 높이(sz)는 바꾸지 않는다. 옮긴 뒤 문단 번호 목록을 돌려주며, 옮길 것이 없으면 None이다.
pub(crate) fn move_block_below(
    paragraphs: &mut [Paragraph],
    para_idx: usize,
    control_idx: usize,
    declared: i64,
    height: i64,
) -> Option<Vec<usize>> {
    let para = paragraphs.get(para_idx)?;
    let Some(Control::Table(table)) = para.controls.get(control_idx) else {
        return None;
    };
    if table.common.treat_as_char
        || table.common.text_wrap != TextWrap::TopAndBottom
        || table.common.vert_rel_to != VertRelTo::Para
        || declared <= 0
    {
        return None;
    }
    let delta = i32::try_from(height - declared).ok()?;
    if i64::from(delta).abs() <= ROUNDING_HU {
        return None;
    }
    // 표 윗변은 앵커 문단 첫 줄에서 세로 오프셋만큼 내려온 자리다.
    let first = para.line_segs.first()?;
    let old_bottom =
        i64::from(first.vertical_pos) + i64::from(table.common.vertical_offset as i32) + declared;
    let below = |seg: &LineSeg| {
        seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && i64::from(seg.vertical_pos) >= old_bottom
    };
    let host_rows = para.line_segs.iter().position(below);
    let next_below = paragraphs
        .get(para_idx + 1)
        .and_then(|next| next.line_segs.first())
        .is_some_and(below);
    if host_rows.is_none() && !next_below {
        return None;
    }
    let old_end = paragraph_flow_end(&paragraphs[para_idx]);
    let para = &mut paragraphs[para_idx];
    if let Some(row) = host_rows {
        for seg in para.line_segs.iter_mut().skip(row) {
            seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
        }
        shift_source_positions(para, row, delta);
        para.stored_flow_shifted = true;
    }
    if !next_below {
        return Some(Vec::new());
    }
    Some(shift_following(paragraphs, para_idx + 1, old_end, delta))
}

/// `from` 문단부터 같은 저장 흐름의 문단 vpos를 `delta`만큼 옮기고 옮긴 문단을 돌려준다.
/// 쪽·단 시작으로 vpos가 앞 문단 끝보다 작아지는 문단부터는 저장 좌표를 그대로 둔다.
fn shift_following(
    paragraphs: &mut [Paragraph],
    from: usize,
    mut previous_end: Option<i32>,
    delta: i32,
) -> Vec<usize> {
    let mut shifted = Vec::new();
    let mut previous_empty_box = None;
    for (index, next) in paragraphs.iter_mut().enumerate().skip(from) {
        let empty_box = next.stored_empty_line_box();
        let shared_origin = empty_box.is_some() && empty_box == previous_empty_box;
        previous_empty_box = empty_box;
        let Some(first) = next.line_segs.first() else {
            continue;
        };
        if !shared_origin && previous_end.is_some_and(|end| first.vertical_pos < end) {
            break;
        }
        previous_end = paragraph_flow_end(next);
        next.stored_flow_shifted = true;
        for seg in &mut next.line_segs {
            seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
        }
        shift_source_positions(next, 0, delta);
        shifted.push(index);
    }
    shifted
}

/// 한 단짜리 쪽의 첫 항목이 문단 첫 줄에서 시작하면 그 문단.
fn page_start_paragraph(page: &PageContent) -> Option<usize> {
    let [column] = page.column_contents.as_slice() else {
        return None;
    };
    match column.items.first()? {
        PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
            Some(*para_index)
        }
        PageItem::PartialParagraph {
            para_index,
            start_line: 0,
            ..
        } => Some(*para_index),
        _ => None,
    }
}

/// 쪽에 그 문단의 글이나 개체가 놓였는가.
fn holds_paragraph(page: &PageContent, para_idx: usize) -> bool {
    page.column_contents
        .iter()
        .flat_map(|column| &column.items)
        .any(|item| item.para_index() == para_idx)
}

/// 저장 줄이 앞 문단 흐름에 이어 있으면 (첫 줄 vpos, 앞 문단 끝).
fn continues_previous(paragraphs: &[Paragraph], para_idx: usize) -> Option<(i32, i32)> {
    let first = paragraphs.get(para_idx)?.line_segs.first()?;
    let previous_end = paragraph_flow_end(paragraphs.get(para_idx.checked_sub(1)?)?)?;
    (first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && first.vertical_pos >= previous_end)
        .then_some((first.vertical_pos, previous_end))
}

/// HWPX 저장이 되돌려 쓰는 원본 vpos도 같은 줄만큼 옮긴다.
fn shift_source_positions(para: &mut Paragraph, from: usize, delta: i32) {
    if let Some(positions) = para.source_line_seg_vertical_pos.as_mut() {
        for position in positions.iter_mut().skip(from) {
            *position = position.saturating_add(delta);
        }
    }
}
