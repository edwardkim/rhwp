//! 구역 나누기·합치기 — 한/글의 [쪽-구역 나누기]와 구역 경계 지우기.
//!
//! 한/글 12.30(Mac)에서 확인한 동작:
//! - 새 구역은 새 쪽에서 시작하고 캐럿은 그 처음에 선다. 문단 처음이면 그 문단부터, 문단 끝이면
//!   다음 문단부터 새 구역이다. 문단 가운데, 구역 첫 문단의 처음, 구역 마지막 문단의 끝에서는
//!   문단을 나눈다(앞 구역에 빈 문단이 남거나 새 구역이 빈 문단으로 시작한다).
//! - 새 구역은 앞 구역의 용지·각주/미주 모양·쪽 테두리·바탕쪽·단 모양과 홀수/짝수 시작을 잇고,
//!   사용자 시작 쪽 번호와 그림·표·수식 시작 번호는 '이어서'로 둔다.
//! - 구역 경계를 지우면 뒤 구역은 앞 구역의 모양(용지·단 등)을 따른다.

use super::super::helpers::{json_ok_with, logical_paragraph_length};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::document::Section;
use crate::model::page::{ColumnDef, PageAreas};
use crate::model::paragraph::{ColumnBreakType, Paragraph};

/// 구역 첫 문단의 문단 머리 나누기 바이트. 한/글은 구역(0x01)과 다단(0x02)을 함께 적는다.
const SECTION_START_BREAK: u8 = 0x03;
/// `SectionDef`·`ColumnDef` 제어 문자(코드 2)의 control mask 비트.
const SECTION_COLUMN_DEF_MASK: u32 = 1 << 0x0002;
const EXTENDED_CONTROL_UNITS: u32 = 8;

/// Leading section/column declarations describe a section, even when its original
/// first paragraph also contains a user heading. Keep these controls at position zero.
pub(super) struct SectionStart {
    controls: Vec<(Control, Option<Vec<u8>>)>,
    kind: ColumnBreakType,
    bits: u8,
}

impl SectionStart {
    pub(super) fn leading(para: &Paragraph) -> Result<usize, HwpError> {
        let count = para
            .controls
            .iter()
            .take_while(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
            .count();
        let positions = para.control_utf16_positions();
        if (0..count).any(|i| positions.get(i).copied() != Some(i as u32 * EXTENDED_CONTROL_UNITS))
        {
            return Err(HwpError::RenderError(
                "구역 정의의 시작 위치를 확인할 수 없습니다.".to_string(),
            ));
        }
        Ok(count)
    }

    pub(super) fn take(para: &mut Paragraph, count: usize) -> Self {
        let mut controls = Vec::with_capacity(count);
        for _ in 0..count {
            let data = para.ctrl_data_records.first_mut().and_then(Option::take);
            controls.push((para.remove_control(0), data));
        }
        let kind = if matches!(
            para.column_type,
            ColumnBreakType::Section | ColumnBreakType::MultiColumn
        ) {
            std::mem::take(&mut para.column_type)
        } else {
            ColumnBreakType::None
        };
        let bits = if para.raw_break_type != 0 {
            para.raw_break_type & 3
        } else {
            match kind {
                ColumnBreakType::Section => 1,
                ColumnBreakType::MultiColumn => 2,
                _ => 0,
            }
        };
        para.raw_break_type &= !3;
        Self {
            controls,
            kind,
            bits,
        }
    }

    pub(super) fn attach(self, para: &mut Paragraph) {
        for (index, (control, data)) in self.controls.into_iter().enumerate() {
            insert_leading_control_at(para, index, control);
            if data.is_some() {
                para.align_ctrl_data_records();
                para.ctrl_data_records[index] = data;
            }
        }
        if self.kind != ColumnBreakType::None && para.column_type == ColumnBreakType::None {
            para.column_type = self.kind;
        }
        if self.bits != 0 && para.raw_break_type == 0 {
            para.raw_break_type = match para.column_type {
                ColumnBreakType::Page if !para.page_break_synthesized => 4,
                ColumnBreakType::Column => 8,
                _ => 0,
            };
        }
        para.raw_break_type |= self.bits;
        para.invalidate_layout_inputs();
    }
}

impl DocumentCore {
    /// Transfer an owned group to another section of the same document. The source and
    /// destination retain their own page definitions and their section order.
    pub fn move_paragraphs_between_sections_native(
        &mut self,
        source: usize,
        first: usize,
        end: usize,
        target: usize,
        before: usize,
    ) -> Result<(), HwpError> {
        let bad = || HwpError::RenderError("원본과 목적지 문단을 확인하세요.".to_string());
        let from = self.document.sections.get(source).ok_or_else(bad)?;
        let to = self.document.sections.get(target).ok_or_else(bad)?;
        if source == target
            || first >= end
            || end > from.paragraphs.len()
            || before > to.paragraphs.len()
        {
            return Err(bad());
        }
        let source_start = if first == 0 {
            Some(SectionStart::leading(&from.paragraphs[0])?)
        } else {
            None
        };
        let target_start = if before == 0 {
            to.paragraphs
                .first()
                .map(SectionStart::leading)
                .transpose()?
        } else {
            None
        };
        super::text_editing::validate_paragraph_move_group(
            &from.paragraphs[first..end],
            source_start,
        )?;
        // 구역 경계를 넘어 열린 필드 안에 다른 문단을 끼워 넣거나, 그 안의
        // 문단만 빼내지 않는다. 이동 묶음 자체의 양 끝은 위에서 검사했다.
        if field_at_boundary(&self.document.sections, source, first)
            || field_at_boundary(&self.document.sections, target, before)
        {
            return Err(HwpError::RenderError(
                "필드 범위를 가로지르는 구역 간 이동입니다.".to_string(),
            ));
        }

        // Insertion before a local column break inherits the preceding layout. At
        // section start, the section's original leading declarations stay in place.
        let columns_at = |sec: &Section, index: usize| {
            let col = Self::find_column_def_for_paragraph(&sec.paragraphs, index);
            crate::renderer::page_layout::PageLayoutInfo::from_page_def(
                &sec.section_def.page_def,
                &col,
                self.dpi,
            )
            .column_areas
        };
        let source_columns = columns_at(from, first);
        let target_columns = columns_at(to, before.saturating_sub(1));
        let rewrap = !source_columns
            .iter()
            .map(|area| area.width)
            .eq(target_columns.iter().map(|area| area.width));
        self.flush_cell_format_vpos();
        let mut origin = std::mem::take(&mut self.document.sections[source].paragraphs);
        let mut destination = std::mem::take(&mut self.document.sections[target].paragraphs);
        let origin_header = source_start.map(|n| SectionStart::take(&mut origin[0], n));
        let destination_header = target_start.map(|n| SectionStart::take(&mut destination[0], n));
        let mut moved: Vec<_> = origin.drain(first..end).collect();
        if rewrap {
            for para in &mut moved {
                para.invalidate_layout_inputs();
            }
        }
        destination.splice(before..before, moved);
        if origin.is_empty() {
            origin.push(Paragraph::new_empty());
        }
        if let Some(start) = origin_header {
            start.attach(&mut origin[0]);
        }
        if let Some(start) = destination_header {
            start.attach(&mut destination[0]);
        }
        if first < origin.len() {
            self.reconnect_moved_lines(&mut origin, first, first == 0);
        }
        if rewrap {
            self.document.sections[target].paragraphs = destination;
            for paragraph in before..before + end - first {
                self.reflow_paragraph(target, paragraph);
            }
            destination = std::mem::take(&mut self.document.sections[target].paragraphs);
        }
        self.reconnect_moved_lines(&mut destination, before, before == 0);
        if before + end - first < destination.len() {
            self.reconnect_moved_lines(&mut destination, before + end - first, false);
        }
        self.document.sections[source].paragraphs = origin;
        self.document.sections[target].paragraphs = destination;
        for index in [source, target] {
            self.document.sections[index].raw_stream = None;
            self.document.sections[index].raw_provenance = None;
        }
        self.rebuild_after_paragraph_move(source, target, before..before + end - first);
        self.event_log.push(
            crate::model::event::DocumentEvent::ParagraphRangeTransferred {
                source,
                first,
                end,
                target,
                before,
            },
        );
        Ok(())
    }

    /// Start a same-page column layout at a body caret, keeping the page/section definition.
    pub fn start_column_region_native(
        &mut self,
        section: usize,
        paragraph: usize,
        offset: usize,
        columns: u16,
        spacing: u16,
    ) -> Result<String, HwpError> {
        let host = self
            .document
            .sections
            .get(section)
            .and_then(|s| s.paragraphs.get(paragraph))
            .ok_or_else(|| HwpError::InvalidField("다단을 시작할 본문 문단이 없습니다".into()))?;
        let length = logical_paragraph_length(host);
        let page = &self.document.sections[section].section_def.page_def;
        let body = PageAreas::from_page_def(page).body_area;
        let usable = i64::from(body.right) - i64::from(body.left);
        if offset > length
            || !(1..=255).contains(&columns)
            || spacing > i16::MAX as u16
            || usable <= i64::from(columns - 1) * i64::from(spacing) + i64::from(columns)
        {
            return Err(HwpError::InvalidField(
                "문단 위치, 단 수와 단 사이 간격을 확인하세요".into(),
            ));
        }
        let start = if offset == 0 {
            paragraph
        } else if offset == length
            && paragraph + 1 < self.document.sections[section].paragraphs.len()
        {
            paragraph + 1
        } else {
            self.split_paragraph_native(section, paragraph, offset, None)?;
            paragraph + 1
        };
        let paragraphs = &self.document.sections[section].paragraphs;
        let mut column = Self::find_column_def_for_paragraph(paragraphs, start);
        let width_changed = column.column_count != columns
            || !column.same_width
            || (columns > 1 && column.spacing != spacing as i16);
        column.column_count = columns;
        column.same_width = true;
        column.spacing = spacing as i16;
        column.widths.clear();
        column.gaps.clear();
        column.raw_attr = 0;
        let end = paragraphs
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, p)| {
                p.controls
                    .iter()
                    .any(|c| matches!(c, Control::ColumnDef(_)))
            })
            .map_or(paragraphs.len(), |(i, _)| i);
        let p = &mut self.document.sections[section].paragraphs[start];
        if let Some(Control::ColumnDef(existing)) = p
            .controls
            .iter_mut()
            .find(|c| matches!(c, Control::ColumnDef(_)))
        {
            *existing = column;
        } else {
            let index = p
                .controls
                .iter()
                .take_while(|c| matches!(c, Control::SectionDef(_)))
                .count();
            insert_leading_control_at(p, index, Control::ColumnDef(column));
        }
        if start > 0 {
            if p.raw_break_type == 0 {
                p.raw_break_type = match p.column_type {
                    ColumnBreakType::Section => 1,
                    ColumnBreakType::Page if !p.page_break_synthesized => 4,
                    _ => 0,
                };
            }
            // 새 다단 영역은 기존의 다음 단 이동을 대신한다. 두 비트를 함께 쓰면
            // 저장본을 열 때 단 나누기가 우선하여 새 간격만 바꾼 정의를 놓친다.
            p.raw_break_type = (p.raw_break_type & !8) | 2;
            if matches!(
                p.column_type,
                ColumnBreakType::None | ColumnBreakType::Column
            ) {
                p.column_type = ColumnBreakType::MultiColumn;
            }
        }
        p.invalidate_layout_inputs();
        for i in start..end {
            self.reflow_paragraph(section, i);
        }
        self.document.sections[section].raw_stream = None;
        self.rebuild_section(section);
        if width_changed {
            self.reflow_body_footnotes(section);
        }
        Ok(json_ok_with(&format!(
            "\"paragraph\":{start},\"columns\":{columns},\"spacing\":{spacing}"
        )))
    }

    /// 본문 캐럿 자리에서 구역을 나눈다. 돌려주는 `section`·`para`는 새 구역의 첫 문단이다.
    pub fn split_section_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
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
        if section.trailing_lists.is_some() {
            return Err(unsupported_tail());
        }
        let length = logical_paragraph_length(para);
        let char_offset = char_offset.min(length);
        let last = para_idx + 1 == section.paragraphs.len();
        // 쪽·단·다단 설정 나누기가 걸린 문단의 처음에서는 한/글처럼 문단을 나눠, 나누기를 지닌 빈
        // 문단을 앞 구역에 남긴다(한/글 12.30에서 확인: 쪽이 하나 는다). 다음 문단에 나누기가 걸린
        // 문단의 끝에서도 문단을 나눠 새 구역이 빈 문단으로 시작하고, 나누기는 뒤 문단에 남는다.
        // HWP 3.0의 자연 쪽 경계에서 합성한 쪽 나누기는 사용자가 넣은 나누기가 아니다.
        let broken = |para: &Paragraph| match para.column_type {
            ColumnBreakType::Page => !para.page_break_synthesized,
            ColumnBreakType::Column | ColumnBreakType::MultiColumn => true,
            _ => false,
        };
        let next_broken = section.paragraphs.get(para_idx + 1).is_some_and(broken);
        let first_moved = if char_offset == 0 && para_idx > 0 && !broken(para) {
            para_idx
        } else if char_offset == length && length > 0 && !last && !next_broken {
            para_idx + 1
        } else {
            self.split_paragraph_native(section_idx, para_idx, char_offset, None)?;
            para_idx + 1
        };

        self.flush_cell_format_vpos();
        let tail_sealed = crate::model::section_tail::validate_preservation(&self.document).is_ok();
        let section = &mut self.document.sections[section_idx];
        let column_def = Self::find_column_def_for_paragraph(&section.paragraphs, first_moved - 1);
        // 구역 중간의 구역 정의(HWPX 한 파일의 여러 secPr 등)가 있으면 그 자리에서 쓰이는 정의를 잇는다.
        // 첫 문단의 정의는 구역 정의(`section_def`)가 주인이다.
        let mut section_def = section.paragraphs[1..first_moved]
            .iter()
            .rev()
            .flat_map(|para| para.controls.iter().rev())
            .find_map(|control| match control {
                Control::SectionDef(def) => Some((**def).clone()),
                _ => None,
            })
            .unwrap_or_else(|| section.section_def.clone());
        section_def.page_num = 0;
        section_def.picture_num = 0;
        section_def.table_num = 0;
        section_def.equation_num = 0;
        let mut paragraphs = section.paragraphs.split_off(first_moved);
        section.raw_stream = None;
        let source_cache_seal = section
            .raw_provenance
            .take()
            .filter(|seal| seal.preserves_source_line_cache);
        section.raw_provenance = source_cache_seal.clone();
        // 읽을 때 구역 정의는 구역 안 마지막 정의를 따른다. 옮긴 쪽에 정의가 있었으면 남은 구역은
        // 제 첫 문단의 정의를 되찾는다.
        let moved_def = paragraphs.iter().any(|para| {
            para.controls
                .iter()
                .any(|c| matches!(c, Control::SectionDef(_)))
        });
        if moved_def {
            if let Some(def) = section.paragraphs[0].controls.iter().find_map(|c| match c {
                Control::SectionDef(def) => Some((**def).clone()),
                _ => None,
            }) {
                section.section_def = def;
            }
        }

        let first = &mut paragraphs[0];
        let leading: Vec<_> = first
            .controls
            .iter()
            .take_while(|control| matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)))
            .collect();
        let own_section_def = leading.iter().find_map(|control| match control {
            Control::SectionDef(def) => Some((**def).clone()),
            _ => None,
        });
        let has_column_def = leading
            .iter()
            .any(|control| matches!(control, Control::ColumnDef(_)));
        // 다단 설정 나누기로 시작하는 문단은 제 단 정의를 그대로 새 구역의 단 정의로 쓴다.
        if !has_column_def {
            let column_def = if column_def.column_count == 0 {
                // 단 정의가 없는 구역은 한 단이다.
                ColumnDef {
                    column_count: 1,
                    same_width: true,
                    ..ColumnDef::default()
                }
            } else {
                column_def
            };
            let at = usize::from(own_section_def.is_some());
            insert_leading_control_at(first, at, Control::ColumnDef(column_def));
        }
        // 이미 구역 정의로 시작하는 문단은 그 정의를 새 구역의 정의로 올린다.
        let section_def = match own_section_def {
            Some(def) => def,
            None => {
                insert_leading_control_at(
                    first,
                    0,
                    Control::SectionDef(Box::new(section_def.clone())),
                );
                section_def
            }
        };
        first.column_type = ColumnBreakType::Section;
        first.raw_break_type = SECTION_START_BREAK;
        first.page_break_synthesized = false;
        first.invalidate_layout_inputs();
        // 새 구역은 새 쪽 맨 위에서 시작한다.
        self.reconnect_moved_lines(&mut paragraphs, 0, true);

        let new_section_idx = section_idx + 1;
        self.document.sections.insert(
            new_section_idx,
            Section {
                section_def,
                paragraphs,
                trailing_lists: None,
                raw_stream: None,
                raw_provenance: source_cache_seal,
            },
        );
        if tail_sealed {
            self.document.seal_section_tail_provenance();
        }
        self.rebuild_after_section_change();
        Ok(json_ok_with(&format!(
            "\"section\":{},\"para\":0,\"charOffset\":0",
            new_section_idx
        )))
    }

    /// `section_idx` 구역을 앞 구역에 합친다. 합친 문단은 앞 구역의 모양을 따른다.
    /// 돌려주는 `para`는 앞 구역에서 옮겨 온 첫 문단의 번호다.
    pub fn merge_section_native(&mut self, section_idx: usize) -> Result<String, HwpError> {
        let count = self.document.sections.len();
        if section_idx == 0 || section_idx >= count {
            return Err(HwpError::RenderError(format!(
                "합칠 구역 인덱스 {} 범위 오류 (총 {}개)",
                section_idx, count
            )));
        }
        let previous = section_idx - 1;
        if self.document.sections[previous].trailing_lists.is_some()
            || self.document.sections[section_idx].trailing_lists.is_some()
        {
            return Err(unsupported_tail());
        }
        if self.document.sections[section_idx].paragraphs.is_empty() {
            return Err(HwpError::RenderError(format!(
                "합칠 구역 {}에 문단이 없습니다",
                section_idx
            )));
        }
        self.flush_cell_format_vpos();
        // 뒤 구역 글은 앞 구역 폭으로 다시 접어야 한다. 접는 폭이 다르면 저장 줄 나눔을 버린다.
        let rewrap = (self.body_wrap_width(section_idx) - self.body_wrap_width(previous)).abs()
            > f64::EPSILON;
        let tail_sealed = crate::model::section_tail::validate_preservation(&self.document).is_ok();
        let removed = self.document.sections.remove(section_idx);
        let removed_source_cache = removed
            .raw_provenance
            .filter(|seal| seal.preserves_source_line_cache);
        let mut paragraphs = removed.paragraphs;
        if rewrap {
            for para in &mut paragraphs {
                para.invalidate_layout_inputs();
            }
        }
        if let Some(first) = paragraphs.first_mut() {
            while matches!(
                first.controls.first(),
                Some(Control::SectionDef(_) | Control::ColumnDef(_))
            ) {
                first.remove_control(0);
            }
            if matches!(
                first.column_type,
                ColumnBreakType::Section | ColumnBreakType::MultiColumn
            ) {
                first.column_type = ColumnBreakType::None;
            }
            first.raw_break_type = 0;
            first.invalidate_layout_inputs();
        }
        let first_moved = self.document.sections[previous].paragraphs.len();
        let mut merged = std::mem::take(&mut self.document.sections[previous].paragraphs);
        merged.append(&mut paragraphs);
        // 뒤 구역의 첫 줄은 쪽 맨 위(0)에 저장돼 있다. 쪽 바뀜으로 읽히지 않게 앞 글 흐름에 잇는다.
        self.reconnect_moved_lines(&mut merged, first_moved, false);
        let target = &mut self.document.sections[previous];
        target.paragraphs = merged;
        target.raw_stream = None;
        target.raw_provenance = target
            .raw_provenance
            .take()
            .filter(|seal| seal.preserves_source_line_cache)
            .or(removed_source_cache);
        if tail_sealed {
            self.document.seal_section_tail_provenance();
        }
        self.rebuild_after_section_change();
        Ok(json_ok_with(&format!(
            "\"section\":{},\"para\":{}",
            previous, first_moved
        )))
    }

    /// 이동한 본문과 그 안의 표·글상자에 주석이 있을 때만 번호를 다시 매긴다.
    pub(super) fn rebuild_after_paragraph_move(
        &mut self,
        source: usize,
        target: usize,
        moved: std::ops::Range<usize>,
    ) {
        let mut footnotes = false;
        let mut endnotes = false;
        let paragraphs = &mut self.document.sections[target].paragraphs[moved];
        let _ = crate::model::identity::walk::walk(paragraphs, |node| {
            if let crate::model::identity::walk::Node::Control(control) = node {
                footnotes |= matches!(**control, Control::Footnote(_));
                endnotes |= matches!(**control, Control::Endnote(_));
            }
            Ok(())
        });
        if endnotes {
            self.refresh_endnote_numbers(target);
        }
        self.rebuild_derived_state();
        // 쪽마다 다시 매기는 각주 번호는 새 쪽 배정 뒤에야 확정할 수 있다.
        if footnotes {
            self.refresh_footnote_numbers(source.min(target));
            if source != target {
                self.refresh_footnote_numbers(source.max(target));
            }
        }
    }

    /// 옮긴 `start` 문단부터 저장 줄 위치(쪽 안 좌표)를 다시 잇는다. `page_top`이면 `start` 문단의
    /// 줄을 새 쪽 맨 위(0)부터 차례로 다시 쌓고, 원래 쪽이 바뀌던 자리(저장 끝보다 앞선 시작)는 그대로
    /// 둔다. 아니면 `start` 문단의 저장 위치를 쪽 바뀜으로 읽지 않고 앞 글에 잇는다.
    ///
    /// 파일에서 읽은 원래 좌표(`source_line_seg_vertical_pos`, HWPX 저장이 쓰는 값)가 있으면 같은
    /// 규칙으로 그 좌표도 옮긴다. 메모리의 좌표는 구역 누적일 수 있어 저장에 쓰면 안 된다(#5847).
    fn reconnect_moved_lines(&self, paragraphs: &mut [Paragraph], start: usize, page_top: bool) {
        Self::reconnect_line_frames(paragraphs, start, |paragraphs| {
            self.relink_lines(paragraphs, start, page_top);
        });
    }

    /// 화면과 저장 좌표에 같은 이동을 적용하되 두 좌표의 원점은 섞지 않는다.
    pub(super) fn reconnect_line_frames(
        paragraphs: &mut [Paragraph],
        start: usize,
        relink: impl Fn(&mut [Paragraph]),
    ) {
        let swap_source = |paragraphs: &mut [Paragraph]| {
            for para in paragraphs.iter_mut() {
                let Some(source) = para.source_line_seg_vertical_pos.as_mut() else {
                    continue;
                };
                if source.len() == para.line_segs.len() {
                    for (seg, position) in para.line_segs.iter_mut().zip(source.iter_mut()) {
                        std::mem::swap(&mut seg.vertical_pos, position);
                    }
                }
            }
        };
        if paragraphs[start..]
            .iter()
            .any(|para| para.source_line_seg_vertical_pos.is_some())
        {
            // 앞 글도 파일 좌표로 맞춰 둔다. 바뀌는 것은 `start`부터다.
            swap_source(paragraphs);
            relink(paragraphs);
            swap_source(paragraphs);
        }
        relink(paragraphs);
    }

    fn relink_lines(&self, paragraphs: &mut [Paragraph], start: usize, page_top: bool) {
        let stored_end = crate::renderer::composer::paragraph_flow_end(&paragraphs[start]);
        if page_top {
            // 문단이 쪽을 넘어 이어졌어도 새 쪽에서는 한 흐름이다. 줄 전진량은 조판의 vpos 체인과 같다.
            let mut top = 0i32;
            for seg in &mut paragraphs[start].line_segs {
                seg.vertical_pos = top;
                let height = if seg.line_height > seg.text_height && seg.text_height > 0 {
                    seg.text_height
                } else {
                    seg.line_height
                };
                top = top.saturating_add(height.saturating_add(seg.line_spacing));
            }
        }
        crate::renderer::composer::recalculate_section_vpos(
            paragraphs,
            start,
            (!page_top).then(|| start..start + 1),
            stored_end.filter(|_| page_top),
            &self.styles,
            self.dpi,
            self.document.layout_profile().hwp3_layout(),
        );
    }

    /// 구역 수가 바뀌면 구역 번호로 맞춘 파생 상태를 모두 다시 만든다. 주석 번호는 그대로 둔다
    /// (새 구역은 앞 구역의 번호 매기기를 이어받는다).
    fn rebuild_after_section_change(&mut self) {
        self.rebuild_derived_state();
    }
}

/// 표·각주 등과 달리 최상위 본문은 구역이 달라도 하나의 필드 목록이다.
/// 파서와 같이 이전 문단의 필드를 먼저 닫고 문단 내에서 끝나지 않은 것만 연다.
fn field_at_boundary(sections: &[Section], section: usize, boundary: usize) -> bool {
    let current = &sections[section].paragraphs;
    let mut open = std::collections::HashSet::new();
    for p in sections[..section]
        .iter()
        .flat_map(|s| &s.paragraphs)
        .chain(&current[..boundary])
    {
        for end in &p.orphan_field_ends {
            open.remove(&end.begin_id_ref);
        }
        for (index, c) in p.controls.iter().enumerate() {
            if let Control::Field(field) = c {
                if !p
                    .field_ranges
                    .iter()
                    .any(|range| range.control_idx == index)
                {
                    open.insert(field.field_id);
                }
            }
        }
    }
    !open.is_empty()
        || current[boundary..]
            .iter()
            .flat_map(|p| &p.orphan_field_ends)
            .any(|end| end.begin_id_ref == 0)
}

fn unsupported_tail() -> HwpError {
    HwpError::RenderError(
        "바탕쪽·메모 목록을 원본 그대로 저장하는 구역은 아직 나누거나 합칠 수 없습니다".to_string(),
    )
}

/// 문단 맨 앞 `at`번째 컨트롤 자리(앞의 선행 정의 뒤)에 확장 제어 문자 하나를 넣고 그 8유닛만큼
/// 문단 좌표를 민다. 선행 정의는 글자보다 앞이므로 넣는 자리는 언제나 첫 글자 앞이다.
fn insert_leading_control_at(para: &mut Paragraph, at: usize, control: Control) {
    para.shift_for_inline_control_insert(at, 0);
    para.controls.insert(at, control);
    if para.ctrl_data_records.len() >= at && !para.ctrl_data_records.is_empty() {
        para.ctrl_data_records.insert(at, None);
    }
    para.char_count += EXTENDED_CONTROL_UNITS;
    para.control_mask |= SECTION_COLUMN_DEF_MASK;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::control::Field;
    use crate::model::paragraph::OrphanFieldEnd;

    #[test]
    fn changing_only_spacing_replaces_an_existing_column_break() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "앞뒤").unwrap();
        core.start_column_region_native(0, 0, 0, 2, 500).unwrap();
        core.insert_column_break_native(0, 0, 1).unwrap();
        let p = &core.document.sections[0].paragraphs[1];
        assert_eq!(p.column_type, ColumnBreakType::Column);
        core.start_column_region_native(0, 1, 0, 2, 1300).unwrap();
        let paragraphs = &core.document.sections[0].paragraphs;
        assert_eq!(paragraphs[1].column_type, ColumnBreakType::MultiColumn);
        assert_eq!(
            ColumnBreakType::from_raw_break_type(paragraphs[1].raw_break_type),
            ColumnBreakType::MultiColumn
        );
        assert_eq!(
            DocumentCore::find_column_def_for_paragraph(paragraphs, 0).spacing,
            500
        );
        assert_eq!(
            DocumentCore::find_column_def_for_paragraph(paragraphs, 1).spacing,
            1300
        );
    }

    #[test]
    fn reject_both_directions_of_a_move_inside_a_cross_section_field() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        let mut begin = Paragraph::new_empty();
        begin.controls.push(Control::Field(Field {
            field_id: 23,
            ..Default::default()
        }));
        let mut close = Paragraph::new_empty();
        close.orphan_field_ends.push(OrphanFieldEnd {
            begin_id_ref: 23,
            ..Default::default()
        });
        let next = Section {
            paragraphs: vec![Paragraph::new_empty(), close, Paragraph::new_empty()],
            ..Default::default()
        };
        core.document.sections[0].paragraphs = vec![Paragraph::new_empty(), begin];
        core.document.sections.push(next);
        assert!(field_at_boundary(&core.document.sections, 1, 0));
        assert!(field_at_boundary(&core.document.sections, 1, 1));
        assert!(!field_at_boundary(&core.document.sections, 1, 2));
        assert!(core
            .move_paragraphs_between_sections_native(0, 0, 1, 1, 1)
            .is_err());
        assert!(core
            .move_paragraphs_between_sections_native(1, 0, 1, 0, 0)
            .is_err());
        assert_eq!(core.document.sections[0].paragraphs.len(), 2);
        assert_eq!(core.document.sections[1].paragraphs.len(), 3);
    }
}
