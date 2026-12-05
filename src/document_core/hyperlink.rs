//! 본문·표 셀·글상자 단일 문단의 텍스트 하이퍼링크 편집 계약 (#6963).
//! offset은 UTF-16/바이트가 아닌 Unicode scalar 인덱스이며 범위는 [start, end)다.
//! 개체를 감싼 필드·다단락 필드·캡션은 이 API의 대상이 아니다.

use super::DocumentCore;
use crate::error::HwpError;
use crate::model::control::{Control, Field, FieldType, Parameter};
use crate::model::event::DocumentEvent;
use crate::model::hyperlink::{
    bookmark_command, command_bookmark, command_uri, destination_command,
};
use crate::model::paragraph::{FieldRange, Paragraph};
use crate::parser::tags;

/// 문단 주소. 빈 cell_path는 본문이며 각 경로 항목은 (컨트롤, 셀, 내부 문단)이다.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HyperlinkTarget {
    pub section: usize,
    pub para: usize,
    pub cell_path: Vec<(usize, usize, usize)>,
}

impl HyperlinkTarget {
    pub fn body(section: usize, para: usize) -> Self {
        Self {
            section,
            para,
            cell_path: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HyperlinkInfo {
    pub field_id: u32,
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub uri: String,
    /// 문서 내부 책갈피 링크의 대상 이름. `uri`에는 원문 주소(`?<이름>`)가 그대로 남는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
}

struct LinkEditTarget {
    range_index: usize,
    control_index: usize,
    // The UTF-16 boundaries immediately after FIELD_BEGIN and FIELD_END.
    picture_marker_ends: Option<(u32, u32)>,
}

impl DocumentCore {
    /// 지정 문단의 링크를 조회한다. 미지원 scheme도 원문 주소 그대로 반환한다.
    pub fn hyperlinks_native(
        &self,
        target: &HyperlinkTarget,
    ) -> Result<Vec<HyperlinkInfo>, HwpError> {
        let p = self.hyperlink_paragraph(target)?;
        Ok(p.field_ranges
            .iter()
            .filter_map(|range| {
                let Control::Field(field) = p.controls.get(range.control_idx)? else {
                    return None;
                };
                (field.field_type == FieldType::Hyperlink).then(|| HyperlinkInfo {
                    field_id: field.field_id,
                    start: range.start_char_idx,
                    end: range.end_char_idx,
                    text: p
                        .text
                        .chars()
                        .skip(range.start_char_idx)
                        .take(range.end_char_idx.saturating_sub(range.start_char_idx))
                        .collect(),
                    uri: command_uri(&field.command),
                    bookmark: command_bookmark(&field.command),
                })
            })
            .collect())
    }

    /// 선택한 표시 문자열에 웹 링크를 붙인다. 텍스트·글자 서식은 보존한다.
    /// 겹치는 필드와 빈 범위는 오류다. 무선택 삽입은 host가 텍스트 삽입과 함께 한 snapshot으로 묶는다.
    pub fn insert_hyperlink_native(
        &mut self,
        target: &HyperlinkTarget,
        start: usize,
        end: usize,
        uri: &str,
    ) -> Result<u32, HwpError> {
        self.insert_hyperlink_command(target, start, end, destination_command(uri)?)
    }

    /// 선택한 표시 문자열에 문서 내부 책갈피 링크를 붙인다. 책갈피가 문서에 있어야 한다.
    pub fn insert_bookmark_hyperlink_native(
        &mut self,
        target: &HyperlinkTarget,
        start: usize,
        end: usize,
        bookmark: &str,
    ) -> Result<u32, HwpError> {
        let command = self.existing_bookmark_command(bookmark)?;
        self.insert_hyperlink_command(target, start, end, command)
    }

    fn insert_hyperlink_command(
        &mut self,
        target: &HyperlinkTarget,
        start: usize,
        end: usize,
        command: String,
    ) -> Result<u32, HwpError> {
        self.validate_hyperlink_paragraph(target, start, end)?;
        let mut candidate = self.hyperlink_paragraph(target)?.clone();
        let len = candidate.text.chars().count();
        if start >= end || end > len {
            return Err(invalid(
                "하이퍼링크는 문단 안의 비어 있지 않은 범위가 필요합니다",
            ));
        }
        if candidate.field_ranges.iter().any(|r| {
            start < r.end_char_idx && r.start_char_idx < end
                || (r.start_char_idx == r.end_char_idx
                    && start <= r.start_char_idx
                    && r.start_char_idx < end)
        }) {
            return Err(invalid("기존 필드와 겹치는 하이퍼링크는 지원하지 않습니다"));
        }
        let mut max_id = 0;
        for s in &self.document.sections {
            for p in &s.paragraphs {
                super::queries::field_query::collect_max_field_id(p, &mut max_id);
            }
        }
        let field_id = max_id
            .checked_add(1)
            .ok_or_else(|| invalid("필드 ID 공간이 소진되었습니다"))?;
        // FieldRange가 정확한 위치 정본이다. END 갭을 controls[] 슬롯으로 오인하지 않는다.
        let positions = candidate.control_text_positions();
        let insert_idx = candidate
            .controls
            .iter()
            .enumerate()
            .position(|(idx, _)| {
                candidate
                    .field_ranges
                    .iter()
                    .find(|r| r.control_idx == idx)
                    .map_or(positions[idx], |r| r.start_char_idx)
                    > start
            })
            .unwrap_or(candidate.controls.len());
        let mut expected_positions = None;
        if candidate
            .controls
            .iter()
            .any(|control| matches!(control, Control::Picture(_)))
        {
            super::queries::field_query::raw_slot_gaps(&candidate)?;
            if !candidate.markpen_marks.is_empty() {
                return Err(invalid(
                    "그림과 함께 있는 형광펜 마커의 위치를 확인할 수 없습니다",
                ));
            }
            let mut positions = positions;
            positions.insert(insert_idx, start);
            expected_positions = Some(positions);
        }
        let original_format = crate::model::hyperlink_format::OriginalFormat::capture(
            &candidate,
            &self.document.doc_info.char_shapes,
            start,
            end,
        );
        let end_raw = raw_boundary(&candidate, end);
        let start_raw = raw_boundary(&candidate, start);
        shift_axis(&mut candidate, end_raw, 8)?;
        shift_axis(&mut candidate, start_raw, 8)?;
        for r in &mut candidate.field_ranges {
            if r.control_idx >= insert_idx {
                r.control_idx += 1;
            }
        }
        candidate.controls.insert(
            insert_idx,
            Control::Field(Field {
                field_type: FieldType::Hyperlink,
                command,
                ctrl_id: tags::FIELD_HYPERLINK,
                field_id,
                hyperlink_format: original_format.map(Box::new),
                ..Default::default()
            }),
        );
        candidate
            .ctrl_data_records
            .resize(candidate.controls.len() - 1, None);
        candidate.ctrl_data_records.insert(insert_idx, None);
        candidate.field_ranges.push(FieldRange {
            start_char_idx: start,
            end_char_idx: end,
            control_idx: insert_idx,
            ..Default::default()
        });
        candidate
            .field_ranges
            .sort_by_key(|r| (r.start_char_idx, r.control_idx));
        if let Some(expected) = expected_positions {
            super::queries::field_query::raw_slot_gaps(&candidate)?;
            if candidate.control_text_positions() != expected {
                return Err(invalid("링크 삽입 후 다른 개체의 글자 위치가 달라졌습니다"));
            }
            validate_link_picture_boundary(&candidate, &expected, insert_idx, start, end)?;
        }
        self.commit_hyperlink_paragraph(target, candidate, field_id)?;
        Ok(field_id)
    }

    /// 주소만 바꾼다. 동일 주소는 캐시/이벤트를 건드리지 않고 false를 반환한다.
    pub fn update_hyperlink_native(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
        uri: &str,
    ) -> Result<bool, HwpError> {
        let command = destination_command(uri)?;
        self.update_hyperlink_command(target, field_id, command, Some(uri))
    }

    /// 책갈피 링크의 대상 책갈피만 바꾼다. 동일 대상은 false를 반환한다.
    pub fn update_bookmark_hyperlink_native(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
        bookmark: &str,
    ) -> Result<bool, HwpError> {
        let command = self.existing_bookmark_command(bookmark)?;
        self.update_hyperlink_command(target, field_id, command, None)
    }

    /// `path`는 웹 링크의 `Path` 파라미터 값이다. 책갈피 링크는 `Path`를 쓰지 않는다.
    fn update_hyperlink_command(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
        command: String,
        path: Option<&str>,
    ) -> Result<bool, HwpError> {
        let idx = self.validate_existing_link(target, field_id)?.control_index;
        let p = self.hyperlink_paragraph(target)?;
        let Control::Field(field) = &p.controls[idx] else {
            unreachable!()
        };
        // 링크 종류(웹/책갈피)를 암묵적으로 바꾸지 않는다. Category/TargetType 파라미터가 어긋난다.
        // 외부 목적지는 종류를 보존하고 책갈피 링크와 구별한다.
        let same_kind = match path {
            Some(_) => {
                destination_command(&command_uri(&field.command)).is_ok()
                    && command_bookmark(&field.command).is_none()
            }
            None => command_bookmark(&field.command).is_some(),
        };
        if !same_kind {
            return Err(invalid(
                "다른 종류의 하이퍼링크는 이 주소로 수정할 수 없습니다",
            ));
        }
        if command_uri(&field.command) == command_uri(&command) {
            return Ok(false);
        }
        let mut candidate = p.clone();
        let Control::Field(field) = &mut candidate.controls[idx] else {
            unreachable!()
        };
        field.command = command.clone();
        field.raw_parameters_xml = None;
        let mut has_command = false;
        for item in &mut field.parameters.items {
            if let Parameter::String {
                name: Some(name),
                value,
                ..
            } = item
            {
                match name.as_str() {
                    "Command" => {
                        *value = command.clone();
                        has_command = true;
                    }
                    "Path" => {
                        if let Some(path) = path {
                            *value = path.to_string();
                        }
                    }
                    _ => {}
                }
            }
        }
        if !has_command && !field.parameters.is_empty() {
            field.parameters.items.push(Parameter::String {
                name: Some("Command".into()),
                value: command,
                preserve_space: false,
            });
        }
        // HWP5 command는 CTRL_HEADER에 따로 저장된다. 해석하지 않는 CTRL_DATA는 보존한다.
        self.commit_hyperlink_paragraph(target, candidate, field_id)?;
        Ok(true)
    }

    /// 표시 문자열만 교체한다. 필드 ID·주소·부가 정보와 인접 필드 범위를 보존한다.
    pub fn replace_hyperlink_text_native(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
        text: &str,
    ) -> Result<bool, HwpError> {
        if text.trim().is_empty() || text.chars().any(char::is_control) {
            return Err(invalid("표시할 글자를 한 줄로 입력해 주세요"));
        }
        let edit = self.validate_existing_link(target, field_id)?;
        let mut candidate = self.hyperlink_paragraph(target)?.clone();
        let (range_idx, ctrl_idx) = (edit.range_index, edit.control_index);
        let mut original_format = match &candidate.controls[ctrl_idx] {
            Control::Field(f) => f.hyperlink_format.clone(),
            _ => None,
        };
        let ranges = candidate.field_ranges.clone();
        let range = &ranges[range_idx];
        let start = range.start_char_idx;
        let end = range.end_char_idx;
        if ranges
            .iter()
            .enumerate()
            .any(|(idx, r)| idx != range_idx && start < r.end_char_idx && r.start_char_idx < end)
        {
            return Err(invalid("겹치는 필드의 표시 문자열은 수정할 수 없습니다"));
        }
        let old: String = candidate
            .text
            .chars()
            .skip(start)
            .take(end - start)
            .collect();
        if old == text {
            return Ok(false);
        }
        let raw_start = raw_boundary(&candidate, start);
        let shape = candidate
            .char_shapes
            .iter()
            .rev()
            .find(|s| s.start_pos <= raw_start)
            .cloned();
        let new_len = text.chars().count();
        // 다른 컨트롤은 바꾼 글자를 기준으로 옮긴다 — 지운 글자 사이·뒤 갭의 컨트롤은 새 글자 뒤로 간다.
        let positions: Vec<usize> = candidate
            .control_text_positions()
            .into_iter()
            .map(|at| match at {
                _ if at <= start => at,
                _ if at <= end => start + new_len,
                _ => at - (end - start) + new_len,
            })
            .collect();
        // 먼저 삽입하여 빈 필드로 축소되는 중간 상태를 피한다.
        candidate.insert_text_at(start, text);
        candidate.delete_text_at(start + new_len, end - start);
        // 경계 삽입의 일반 규칙이 이전 링크 끝까지 늘리지 않도록 정본에서 복원한다.
        for (idx, original) in ranges.into_iter().enumerate() {
            let mut adjusted = original;
            if idx == range_idx {
                adjusted.end_char_idx = start + new_len;
            } else if adjusted.start_char_idx >= end {
                adjusted.start_char_idx = adjusted.start_char_idx - (end - start) + new_len;
                adjusted.end_char_idx = adjusted.end_char_idx - (end - start) + new_len;
            }
            candidate.field_ranges[idx] = adjusted;
        }
        if let Some(format) = &mut original_format {
            format.repeat_first(new_len);
        }
        if let Control::Field(f) = &mut candidate.controls[ctrl_idx] {
            f.hyperlink_format = original_format;
        }
        candidate.rebuild_char_offsets(&positions);
        if edit.picture_marker_ends.is_some() {
            super::queries::field_query::raw_slot_gaps(&candidate)?;
            if candidate.control_text_positions() != positions {
                return Err(invalid(
                    "링크 문구 수정 후 다른 개체의 글자 위치가 달라졌습니다",
                ));
            }
            validate_link_picture_boundary(
                &candidate,
                &positions,
                ctrl_idx,
                start,
                start + new_len,
            )?;
        }
        // 새 글자는 기존 링크 첫 글자의 서식을 이어받는다.
        if let Some(mut shape) = shape {
            let new_start = raw_boundary(&candidate, start);
            shape.start_pos = new_start;
            candidate.char_shapes.retain(|s| s.start_pos != new_start);
            candidate.char_shapes.push(shape);
            candidate.char_shapes.sort_by_key(|s| s.start_pos);
        }
        candidate.stored_text_partition_dirty = true;
        self.commit_hyperlink_paragraph(target, candidate, field_id)?;
        Ok(true)
    }

    /// 링크의 시작/끝 마커만 제거한다. 표시 문자열과 글자 서식은 남긴다.
    pub fn remove_hyperlink_native(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
    ) -> Result<(), HwpError> {
        self.remove_hyperlink_with_format_native(target, field_id, false)
    }

    /// Studio 속성 해제: 링크로 덮은 색/밑줄만 복원한다. 정보 없는 외부 링크는 현재 서식 유지.
    pub fn remove_hyperlink_with_format_native(
        &mut self,
        target: &HyperlinkTarget,
        field_id: u32,
        restore_format: bool,
    ) -> Result<(), HwpError> {
        let edit = self.validate_existing_link(target, field_id)?;
        let mut candidate = self.hyperlink_paragraph(target)?.clone();
        let (range_idx, ctrl_idx) = (edit.range_index, edit.control_index);
        let range = candidate.field_ranges[range_idx].clone();
        let neighbor_positions = edit.picture_marker_ends.map(|_| {
            let mut positions = candidate.control_text_positions();
            positions.remove(ctrl_idx);
            positions
        });
        let formats = match &candidate.controls[ctrl_idx] {
            Control::Field(f) if restore_format => f
                .hyperlink_format
                .as_ref()
                .filter(|f| f.valid_for(range.end_char_idx - range.start_char_idx))
                .map(|f| f.edits(range.start_char_idx))
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let (start_raw, end_raw) = match edit.picture_marker_ends {
            Some(ends) => ends,
            None => {
                let end = raw_boundary(&candidate, range.end_char_idx);
                let start = if range.start_char_idx == range.end_char_idx {
                    end.checked_sub(8)
                        .ok_or_else(|| invalid("빈 필드 마커 좌표 오류"))?
                } else {
                    raw_boundary(&candidate, range.start_char_idx)
                };
                (start, end)
            }
        };
        if start_raw < 8 || end_raw.saturating_sub(start_raw) < 8 {
            return Err(invalid("필드 마커 좌표가 올바르지 않습니다"));
        }
        shift_axis(&mut candidate, end_raw, -8)?;
        shift_axis(&mut candidate, start_raw, -8)?;
        candidate.field_ranges.remove(range_idx);
        candidate.controls.remove(ctrl_idx);
        if ctrl_idx < candidate.ctrl_data_records.len() {
            candidate.ctrl_data_records.remove(ctrl_idx);
        }
        for range in &mut candidate.field_ranges {
            if range.control_idx > ctrl_idx {
                range.control_idx -= 1;
            }
        }
        if let Some(expected) = neighbor_positions {
            super::queries::field_query::raw_slot_gaps(&candidate)?;
            if candidate.control_text_positions() != expected {
                return Err(invalid("링크 제거 후 다른 개체의 글자 위치가 달라졌습니다"));
            }
        }
        candidate.forget_para_text_if_emptied();
        for (start, end, mods) in formats {
            let ids = self
                .document
                .modified_char_shape_ids(candidate.char_shape_ids_in_range(start, end), &mods);
            candidate.try_map_char_shape_range(start, end, |id| {
                ids.get(&id)
                    .copied()
                    .ok_or_else(|| invalid("원래 링크 글자 모양을 복원할 수 없습니다"))
            })?;
        }
        self.rebuild_resolved_styles();
        self.commit_hyperlink_paragraph(target, candidate, field_id)?;
        Ok(())
    }

    fn existing_bookmark_command(&self, bookmark: &str) -> Result<String, HwpError> {
        let command = bookmark_command(bookmark)?;
        if !self.has_bookmark_named(bookmark) {
            return Err(invalid("문서에 없는 책갈피입니다"));
        }
        Ok(command)
    }

    pub(crate) fn hyperlink_paragraph(
        &self,
        target: &HyperlinkTarget,
    ) -> Result<&Paragraph, HwpError> {
        let (paragraphs, idx) = self.hyperlink_paragraph_list(target)?;
        paragraphs
            .get(idx)
            .ok_or_else(|| invalid("문단 인덱스 초과"))
    }

    fn hyperlink_paragraph_list(
        &self,
        target: &HyperlinkTarget,
    ) -> Result<(&[Paragraph], usize), HwpError> {
        let mut paragraphs = self
            .document
            .sections
            .get(target.section)
            .ok_or_else(|| invalid("구역 인덱스 초과"))?
            .paragraphs
            .as_slice();
        let mut para_idx = target.para;
        for &(ctrl_idx, cell_idx, child_para) in &target.cell_path {
            let p = paragraphs
                .get(para_idx)
                .ok_or_else(|| invalid("상위 문단 인덱스 초과"))?;
            paragraphs = match p.controls.get(ctrl_idx) {
                Some(Control::Table(table)) => {
                    &table
                        .cells
                        .get(cell_idx)
                        .ok_or_else(|| invalid("셀 인덱스 초과"))?
                        .paragraphs
                }
                Some(Control::Shape(shape)) => {
                    &super::helpers::get_textbox_at(shape, cell_idx)
                        .ok_or_else(|| invalid("글상자가 없는 도형"))?
                        .paragraphs
                }
                _ => return Err(invalid("지원하지 않는 셀/글상자 경로")),
            };
            para_idx = child_para;
        }
        Ok((paragraphs, para_idx))
    }

    fn validate_existing_link(
        &self,
        target: &HyperlinkTarget,
        field_id: u32,
    ) -> Result<LinkEditTarget, HwpError> {
        let p = self.hyperlink_paragraph(target)?;
        let (range_index, control_index) = find_link(p, field_id)?;
        let range = &p.field_ranges[range_index];
        let (start, end) = (range.start_char_idx, range.end_char_idx);
        self.validate_hyperlink_paragraph(target, start, end)?;
        let picture_marker_ends = if p.controls.iter().any(|c| matches!(c, Control::Picture(_))) {
            let bad_markers = || invalid("그림 옆 링크의 시작·끝 마커를 확인할 수 없습니다");
            if start == end || !p.markpen_marks.is_empty() {
                return Err(bad_markers());
            }
            if p.controls.iter().filter(|control| {
                matches!(control, Control::Field(field) if field.field_id == field_id)
            }).count() != 1 {
                return Err(invalid("같은 ID의 필드를 구분할 수 없습니다"));
            }
            let gaps = super::queries::field_query::raw_slot_gaps(p)?;
            let positions = p.control_text_positions();
            validate_link_picture_boundary(p, &positions, control_index, start, end)?;
            let begin = crate::serializer::body_text::control_stream_slots(p)[control_index]
                .map(|(slot, _)| slot)
                .ok_or_else(bad_markers)?;
            let close = crate::serializer::body_text::field_stream_ends(p)[range_index]
                .ok_or_else(bad_markers)?;
            let check_slot = |slot: u32, gap: usize| {
                let (lower, upper) = gaps[gap];
                slot.checked_add(8)
                    .filter(|after| {
                        slot >= lower && *after <= upper && (slot - lower).is_multiple_of(8)
                    })
                    .ok_or_else(bad_markers)
            };
            Some((check_slot(begin, start)?, check_slot(close, end)?))
        } else {
            None
        };
        Ok(LinkEditTarget {
            range_index,
            control_index,
            picture_marker_ends,
        })
    }

    fn validate_hyperlink_paragraph(
        &self,
        target: &HyperlinkTarget,
        start: usize,
        end: usize,
    ) -> Result<(), HwpError> {
        let p = self.hyperlink_paragraph(target)?;
        if p.field_ranges.iter().any(|r| {
            r.start_char_idx > r.end_char_idx
                || r.end_char_idx > p.text.chars().count()
                || r.control_idx >= p.controls.len()
        }) {
            return Err(invalid("필드 범위가 문단과 일치하지 않습니다"));
        }
        let positions = if p.controls.iter().any(|c| matches!(c, Control::Picture(_))) {
            p.control_text_positions()
        } else {
            Vec::new()
        };
        if self.document.header.version.major == 3
            || !p.orphan_field_ends.is_empty()
            || !p.title_marks.is_empty()
            || p.controls.iter().enumerate().any(|(idx, c)| match c {
                Control::SectionDef(_) | Control::ColumnDef(_) => false,
                Control::Field(_) => !p.field_ranges.iter().any(|r| {
                    r.control_idx == idx
                        && r.start_char_idx <= r.end_char_idx
                        && r.inner_slot_count == 0
                }),
                Control::Picture(picture) => {
                    // An empty picture record has no resource to preserve.
                    picture.image_attr.bin_data_id == 0
                        || (start < positions[idx] && positions[idx] < end)
                }
                _ => true,
            })
            || p.char_offsets.len() != p.text.chars().count()
        {
            return Err(invalid(
                "개체·다단락 필드·HWP3 문단의 링크 편집은 아직 지원하지 않습니다",
            ));
        }
        // 앞 문단에서 열린 다단락 필드의 중간 문단도 편집 대상에서 제외한다.
        let mut open = std::collections::HashSet::new();
        let (paragraphs, para_idx) = self.hyperlink_paragraph_list(target)?;
        for preceding in &paragraphs[..para_idx] {
            for (idx, c) in preceding.controls.iter().enumerate() {
                if let Control::Field(f) = c {
                    if !preceding.field_ranges.iter().any(|r| r.control_idx == idx) {
                        open.insert(f.field_id);
                    }
                }
            }
            for end in &preceding.orphan_field_ends {
                open.remove(&end.begin_id_ref);
            }
        }
        if !open.is_empty() {
            return Err(invalid(
                "다단락 필드 안의 링크 편집은 아직 지원하지 않습니다",
            ));
        }
        Ok(())
    }

    fn commit_hyperlink_paragraph(
        &mut self,
        target: &HyperlinkTarget,
        candidate: Paragraph,
        field_id: u32,
    ) -> Result<(), HwpError> {
        let section = target.section;
        let para = target.para;
        let axis_changed = candidate.stored_text_partition_dirty;
        if target.cell_path.is_empty() {
            let stored_end = crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section].paragraphs[para],
            );
            self.document.sections[section].paragraphs[para] = candidate;
            if axis_changed {
                self.reflow_paragraph(section, para);
                let hwp3_layout = self.document.layout_profile().hwp3_layout();
                crate::renderer::composer::recalculate_section_vpos(
                    &mut self.document.sections[section].paragraphs,
                    para,
                    None,
                    stored_end,
                    &self.styles,
                    self.dpi,
                    hwp3_layout,
                );
                self.recompose_paragraph(section, para);
            }
        } else {
            *self.get_cell_paragraph_mut_by_path(section, para, &target.cell_path)? = candidate;
            let path = &target.cell_path;
            if axis_changed {
                let inner_para = path.last().unwrap().2;
                self.reflow_cell_paragraph_by_path(section, para, path, inner_para);
                self.recalculate_cell_paragraph_vpos_by_path(section, para, path, inner_para, None);
            }
            self.mark_cell_control_dirty(section, para, path[0].0);
        }
        self.document.sections[section].raw_stream = None;
        self.mark_section_dirty(section);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        self.event_log.push(DocumentEvent::HyperlinkChanged {
            section,
            para,
            cell_path: target.cell_path.clone(),
            field_id,
        });
        Ok(())
    }
}

fn invalid(message: &str) -> HwpError {
    HwpError::InvalidField(message.into())
}

fn find_link(p: &Paragraph, id: u32) -> Result<(usize, usize), HwpError> {
    let mut matches = p.field_ranges.iter().enumerate().filter_map(|(idx, r)| {
        match p.controls.get(r.control_idx) {
            Some(Control::Field(f)) if f.field_type == FieldType::Hyperlink && f.field_id == id => {
                Some((idx, r.control_idx))
            }
            _ => None,
        }
    });
    let first = matches
        .next()
        .ok_or_else(|| invalid("하이퍼링크 필드를 찾을 수 없습니다"))?;
    if matches.next().is_some() {
        return Err(invalid("하이퍼링크 필드 ID가 중복되어 편집할 수 없습니다"));
    }
    Ok(first)
}

/// 같은 글자 경계의 그림이 링크 안쪽으로 들어가지 않았는지 실제 저장 순서로 확인한다.
fn validate_link_picture_boundary(
    paragraph: &Paragraph,
    positions: &[usize],
    link_control: usize,
    start: usize,
    end: usize,
) -> Result<(), HwpError> {
    let boundary_pictures = paragraph
        .controls
        .iter()
        .enumerate()
        .filter(|&(index, control)| {
            matches!(control, Control::Picture(_))
                && (positions[index] == start || positions[index] == end)
        });
    let mut boundary_pictures = boundary_pictures.peekable();
    if boundary_pictures.peek().is_none() {
        return Ok(());
    }

    let bad_order = || invalid("링크 경계의 그림이 링크 밖에 남는지 확인할 수 없습니다");
    let slots = crate::serializer::body_text::control_stream_slots(paragraph);
    let (begin, _) = slots[link_control].ok_or_else(bad_order)?;
    let range_index = paragraph
        .field_ranges
        .iter()
        .position(|range| range.control_idx == link_control)
        .ok_or_else(bad_order)?;
    let close = crate::serializer::body_text::field_stream_ends(paragraph)[range_index]
        .ok_or_else(bad_order)?;
    for (index, _) in boundary_pictures {
        let (picture, _) = slots[index].ok_or_else(bad_order)?;
        if (positions[index] == start && picture >= begin)
            || (positions[index] == end && picture <= close)
        {
            return Err(bad_order());
        }
    }
    Ok(())
}

fn raw_boundary(p: &Paragraph, offset: usize) -> u32 {
    p.char_offsets
        .get(offset)
        .copied()
        .unwrap_or(p.char_count.saturating_sub(1))
}

/// 8-unit 마커를 넣거나 빼며 모든 raw UTF-16 참조 축을 함께 옮긴다.
/// 첫 글자 서식의 0 anchor는 그대로 둔다. 표시 문자 인덱스는 변하지 않는다.
fn shift_axis(p: &mut Paragraph, boundary: u32, delta: i32) -> Result<(), HwpError> {
    let shift = |v: &mut u32| -> Result<(), HwpError> {
        if *v >= boundary {
            *v = v
                .checked_add_signed(delta)
                .ok_or_else(|| invalid("필드 좌표 범위 초과"))?;
        }
        Ok(())
    };
    for v in &mut p.char_offsets {
        shift(v)?;
    }
    for shape in &mut p.char_shapes {
        if shape.start_pos != 0 {
            shift(&mut shape.start_pos)?;
        }
    }
    for range in &mut p.range_tags {
        shift(&mut range.start)?;
        shift(&mut range.end)?;
    }
    // 기존 저장 줄 경계는 HWPX 별도 축일 수 있으므로 재조판한다.
    p.stored_text_partition_dirty = true;
    p.char_count = p
        .char_count
        .checked_add_signed(delta)
        .ok_or_else(|| invalid("문단 길이 범위 초과"))?;
    Ok(())
}
