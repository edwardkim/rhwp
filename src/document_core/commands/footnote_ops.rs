//! 각주 내용 편집 관련 native 메서드

use super::super::helpers::{
    build_tab_def_from_json, json_escape, json_has_border_keys, json_has_tab_keys,
    parse_json_i16_array, parse_para_shape_mods,
};
use super::formatting::{para_shape_mods_affect_text_flow, restore_para_meta};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::{ParaMeta, Paragraph};
use crate::renderer::composer::{reflow_line_segs, restamp_indentation, ParagraphBox};

impl DocumentCore {
    /// 구역의 각주 번호를 문서 순서대로 1부터 다시 매긴다.
    pub(crate) fn renumber_footnotes_in_section(&mut self, section_idx: usize) {
        let section = &mut self.document.sections[section_idx];
        let mut footnote_number = 1u16;
        for para in &mut section.paragraphs {
            for ctrl in &mut para.controls {
                match ctrl {
                    Control::Footnote(footnote) => {
                        footnote.number = footnote_number;
                        footnote_number = footnote_number.saturating_add(1);
                    }
                    Control::Table(table) => {
                        for cell in &mut table.cells {
                            for cell_para in &mut cell.paragraphs {
                                for cell_ctrl in &mut cell_para.controls {
                                    if let Control::Footnote(footnote) = cell_ctrl {
                                        footnote.number = footnote_number;
                                        footnote_number = footnote_number.saturating_add(1);
                                    }
                                }
                            }
                        }
                    }
                    Control::Shape(shape) => {
                        if let Some(text_box) =
                            shape.drawing_mut().and_then(|d| d.text_box.as_mut())
                        {
                            for text_para in &mut text_box.paragraphs {
                                for text_ctrl in &mut text_para.controls {
                                    if let Control::Footnote(footnote) = text_ctrl {
                                        footnote.number = footnote_number;
                                        footnote_number = footnote_number.saturating_add(1);
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// 본문 커서 위치의 각주 마커를 조회한다.
    ///
    /// direction:
    /// - "backward": 커서 바로 앞 마커(Backspace)
    /// - "forward": 커서 바로 뒤 마커(Delete)
    pub fn get_footnote_at_cursor_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        direction: &str,
    ) -> Result<String, HwpError> {
        if direction != "backward" && direction != "forward" {
            return Err(HwpError::RenderError(format!(
                "지원하지 않는 각주 조회 방향입니다: {}",
                direction
            )));
        }

        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;

        let positions = crate::document_core::helpers::find_control_text_positions(para);
        for (control_idx, ctrl) in para.controls.iter().enumerate() {
            let number = match ctrl {
                Control::Footnote(footnote) => footnote.number,
                Control::Endnote(endnote) => endnote.number,
                _ => continue,
            };
            let Some(marker_pos) = positions.get(control_idx).copied() else {
                continue;
            };
            let matches_cursor = match direction {
                "backward" => char_offset == marker_pos + 1,
                "forward" => char_offset == marker_pos,
                _ => false,
            };
            if matches_cursor {
                return Ok(format!(
                    "{{\"hit\":true,\"sectionIndex\":{},\"paragraphIndex\":{},\"controlIndex\":{},\"charOffset\":{},\"footnoteNumber\":{}}}",
                    section_idx,
                    para_idx,
                    control_idx,
                    marker_pos,
                    number,
                ));
            }
        }

        Ok("{\"hit\":false}".to_string())
    }

    /// 본문 각주 컨트롤을 삭제한다.
    ///
    /// 각주 내부 내용과 본문 마커를 함께 제거하고, 남은 각주 번호를 문서 순서대로 재계산한다.
    pub fn delete_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let (marker_pos, deleted_number) = {
            let section = self.document.sections.get(section_idx).ok_or_else(|| {
                HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
            })?;
            let para = section.paragraphs.get(para_idx).ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx))
            })?;
            let ctrl = para.controls.get(control_idx).ok_or_else(|| {
                HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
            })?;
            let number = match ctrl {
                Control::Footnote(footnote) => footnote.number,
                Control::Endnote(endnote) => endnote.number,
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "컨트롤 {}은 각주/미주가 아닙니다",
                        control_idx
                    )));
                }
            };
            let positions = crate::document_core::helpers::find_control_text_positions(para);
            let marker_pos = positions.get(control_idx).copied().ok_or_else(|| {
                HwpError::RenderError(format!(
                    "각주 컨트롤 {}의 본문 위치를 찾을 수 없습니다",
                    control_idx
                ))
            })?;
            (marker_pos, number)
        };

        {
            let section = &mut self.document.sections[section_idx];
            let para = &mut section.paragraphs[para_idx];

            let marker_utf16_pos = para.char_offsets.get(marker_pos).copied().unwrap_or(0);
            for offset in para.char_offsets.iter_mut().skip(marker_pos) {
                if *offset >= 8 {
                    *offset -= 8;
                }
            }
            // char_shapes/range_tags 도 char_offsets 와 함께 되돌린다 — 삽입 경로
            // (shift_for_inline_control_insert)와 대칭되는 삭제측 시프트가 없으면
            // 삭제 지점 이후 글자모양 run·range_tag 경계가 텍스트와 어긋난다.
            for cs in &mut para.char_shapes {
                if cs.start_pos > marker_utf16_pos {
                    cs.start_pos = cs.start_pos.saturating_sub(8);
                }
            }
            for rt in &mut para.range_tags {
                if rt.start >= marker_utf16_pos {
                    rt.start = rt.start.saturating_sub(8);
                }
                if rt.end >= marker_utf16_pos {
                    rt.end = rt.end.saturating_sub(8);
                }
            }

            para.controls.remove(control_idx);
            if control_idx < para.ctrl_data_records.len() {
                para.ctrl_data_records.remove(control_idx);
            }
            // 뒤 컨트롤 번호가 하나씩 당겨진다. 누름틀 범위가 옛 번호에 남으면 다음 컨트롤을
            // 가리켜, 각주 뒤 누름틀이 조회와 저장에서 사라진다.
            for range in &mut para.field_ranges {
                if range.control_idx > control_idx {
                    range.control_idx -= 1;
                }
            }
            if para.char_count >= 8 {
                para.char_count -= 8;
            }
            if !para
                .controls
                .iter()
                .any(|c| matches!(c, Control::Footnote(_) | Control::Endnote(_)))
            {
                para.control_mask &= !(1u32 << 0x0011);
            }
            para.forget_para_text_if_emptied();

            Self::reflow_paragraph_line_segs_after_control_delete(para, &self.styles, self.dpi);
            section.raw_stream = None;
        }

        Self::remap_active_field_root_control(
            &mut self.active_field,
            section_idx,
            para_idx,
            |index| match index.cmp(&control_idx) {
                std::cmp::Ordering::Less => Some(index),
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(index - 1),
            },
        );
        self.renumber_footnotes_in_section(section_idx);
        // 미주 번호는 구역마다 미주 모양의 번호 매기기를 따른다(뒤 구역까지).
        self.refresh_endnote_numbers(section_idx);
        self.mark_section_dirty(section_idx);
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        // 각주 번호는 구역의 각주 모양(시작 번호·이어 세기·쪽마다 새로 시작)을 따른다.
        self.refresh_footnote_numbers(section_idx);
        self.invalidate_page_tree_cache();

        self.event_log.push(DocumentEvent::FootnoteDeleted {
            section: section_idx,
            para: para_idx,
            ctrl: control_idx,
        });

        Ok(format!(
            "{{\"ok\":true,\"sectionIndex\":{},\"paragraphIndex\":{},\"controlIndex\":{},\"charOffset\":{},\"deletedNumber\":{}}}",
            section_idx,
            para_idx,
            control_idx,
            marker_pos,
            deleted_number,
        ))
    }

    /// 각주 컨트롤 내부 문단의 가변 참조를 얻는다.
    pub(crate) fn get_footnote_paragraph_mut(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
    ) -> Result<&mut Paragraph, HwpError> {
        let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get_mut(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;
        let ctrl = para.controls.get_mut(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        match ctrl {
            Control::Footnote(f) => {
                let len = f.paragraphs.len();
                if fn_para_idx >= len {
                    return Err(HwpError::RenderError(format!(
                        "각주 문단 인덱스 {} 범위 초과 (총 {}개)",
                        fn_para_idx, len
                    )));
                }
                Ok(&mut f.paragraphs[fn_para_idx])
            }
            Control::Endnote(e) => {
                let len = e.paragraphs.len();
                if fn_para_idx >= len {
                    return Err(HwpError::RenderError(format!(
                        "미주 문단 인덱스 {} 범위 초과 (총 {}개)",
                        fn_para_idx, len
                    )));
                }
                Ok(&mut e.paragraphs[fn_para_idx])
            }
            _ => Err(HwpError::RenderError(format!(
                "컨트롤 {}은 각주/미주가 아닙니다",
                control_idx
            ))),
        }
    }

    /// 각주 컨트롤 내부 문단의 불변 참조를 얻는다.
    pub(crate) fn get_footnote_paragraph_ref(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
    ) -> Option<&Paragraph> {
        let section = self.document.sections.get(section_idx)?;
        let para = section.paragraphs.get(para_idx)?;
        let ctrl = para.controls.get(control_idx)?;
        match ctrl {
            Control::Footnote(f) => f.paragraphs.get(fn_para_idx),
            Control::Endnote(e) => e.paragraphs.get(fn_para_idx),
            _ => None,
        }
    }

    /// 다단 쪽에서 단 폭 각주 영역에 그리는 본문 각주의 영역 폭(px). 쪽 폭 영역이면 None.
    fn footnote_column_frame_width(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Option<f64> {
        use crate::renderer::footnote_frames::FramePolicy;
        use crate::renderer::pagination::FootnoteSource;

        let section = self.document.sections.get(section_idx)?;
        if !matches!(
            section.paragraphs.get(para_idx)?.controls.get(control_idx),
            Some(Control::Footnote(_))
        ) {
            return None;
        }
        let pages = &self.pagination.get(section_idx)?.pages;
        pages.iter().find_map(|page| {
            let note = page.footnotes.iter().find(|note| {
                matches!(note.source, FootnoteSource::Body { para_index, control_index }
                    if para_index == para_idx && control_index == control_idx)
            })?;
            let policy = FramePolicy {
                placement: section.section_def.footnote_shape.placement,
                columns: page.layout.column_areas.len() as u16,
            };
            (!policy.spans_page()).then(|| policy.area(&page.layout, note.column_index).width)
        })
    }

    /// 각주 영역 폭이 바뀌면(단 각주 위치·단 수·단 간격·쪽 여백) 구역의 본문 각주 줄을 새 폭으로 나눈다.
    /// 영역 폭은 쪽 배정을 따르므로 새 조판으로 쪽을 나눈 뒤에 부른다.
    pub(crate) fn reflow_body_footnotes(&mut self, section_idx: usize) {
        let count = self.document.sections[section_idx].paragraphs.len();
        self.reflow_footnotes_of_paragraphs(section_idx, 0..count);
    }

    /// `reflow_body_footnotes`를 본문 문단 `range`에 달린 각주에만 적용한다.
    pub(crate) fn reflow_footnotes_of_paragraphs(
        &mut self,
        section_idx: usize,
        range: std::ops::Range<usize>,
    ) {
        let first = range.start;
        let notes: Vec<(usize, usize, usize)> = self.document.sections[section_idx].paragraphs
            [range]
            .iter()
            .enumerate()
            .flat_map(|(index, paragraph)| {
                let para = first + index;
                paragraph.controls.iter().enumerate().filter_map(
                    move |(control, ctrl)| match ctrl {
                        Control::Footnote(note) => Some((para, control, note.paragraphs.len())),
                        _ => None,
                    },
                )
            })
            .collect();
        if notes.is_empty() {
            return;
        }
        for (para, control, count) in notes {
            for note_para in 0..count {
                self.reflow_footnote_paragraph(section_idx, para, control, note_para);
            }
        }
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
    }

    /// 각주 문단 리플로우
    pub(crate) fn reflow_footnote_paragraph(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
    ) {
        use crate::renderer::hwpunit_to_px;

        // 각주 영역 폭 = 페이지 텍스트 영역 폭. 다단 쪽의 각 단 아래·오른쪽 단 아래 각주는
        // 그 단 폭 영역에 그리므로(한컴 12.30) 저장 줄도 그 폭으로 나눈다.
        let available_width = self
            .footnote_column_frame_width(section_idx, para_idx, control_idx)
            .unwrap_or_else(|| {
                let section = &self.document.sections[section_idx];
                let page_def = &section.section_def.page_def;
                let text_width = page_def.layout_stored_body_width();
                hwpunit_to_px(text_width, self.dpi)
            });

        // 문단 모양 변경 직후에는 새 id가 이전 rebuild의 styles에 없을 수 있다.
        // 머리말/꼬리말과 셀의 재조판처럼 현재 doc_info에서 해석한 같은 스타일로
        // 줄 폭과 들여쓰기 플래그를 만든다.
        let styles = self.resolve_render_styles();

        // 문단 여백 적용
        let para_shape_id = match self.get_footnote_paragraph_ref(
            section_idx,
            para_idx,
            control_idx,
            fn_para_idx,
        ) {
            Some(p) => p.para_shape_id,
            None => return,
        };
        let para_style = styles.para_styles.get(para_shape_id as usize);
        let margin_left = para_style.map(|s| s.margin_left).unwrap_or(0.0);
        let margin_right = para_style.map(|s| s.margin_right).unwrap_or(0.0);
        let final_width = (available_width - margin_left - margin_right).max(0.0);

        // 가변 참조로 리플로우 실행
        let section = &mut self.document.sections[section_idx];
        let ctrl = &mut section.paragraphs[para_idx].controls[control_idx];
        match ctrl {
            Control::Footnote(f) => {
                if let Some(para) = f.paragraphs.get_mut(fn_para_idx) {
                    // 각주 본문 상자 — 각주 영역은 자기 열이 아니므로 미스냅.
                    reflow_line_segs(
                        para,
                        ParagraphBox::content_width_px(final_width, self.dpi),
                        &styles,
                        self.dpi,
                    );
                }
            }
            Control::Endnote(e) => {
                if let Some(para) = e.paragraphs.get_mut(fn_para_idx) {
                    // 미주 본문 상자 — 각주와 같은 이유로 미스냅.
                    reflow_line_segs(
                        para,
                        ParagraphBox::content_width_px(final_width, self.dpi),
                        &styles,
                        self.dpi,
                    );
                }
            }
            _ => {}
        }
    }

    /// 각주/미주 내부 문단 속성 조회.
    pub fn get_para_properties_in_footnote_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .get_footnote_paragraph_ref(section_idx, para_idx, control_idx, fn_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "각주/미주 문단을 찾을 수 없습니다: sec={} para={} ctrl={} fn_para={}",
                    section_idx, para_idx, control_idx, fn_para_idx
                ))
            })?;
        Ok(self.build_para_properties_json(para.para_shape_id, section_idx))
    }

    /// 각주/미주 내부 문단 속성 적용.
    pub fn apply_para_format_in_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        let mut mods = parse_para_shape_mods(props_json);

        if json_has_tab_keys(props_json) {
            let para = self
                .get_footnote_paragraph_ref(section_idx, para_idx, control_idx, fn_para_idx)
                .ok_or_else(|| {
                    HwpError::RenderError("각주/미주 문단을 찾을 수 없음".to_string())
                })?;
            let base_tab_def_id = self
                .document
                .doc_info
                .para_shapes
                .get(para.para_shape_id as usize)
                .map(|ps| ps.tab_def_id)
                .unwrap_or(0);
            let new_td = build_tab_def_from_json(
                props_json,
                base_tab_def_id,
                &self.document.doc_info.tab_defs,
            );
            let new_tab_id = self.document.find_or_create_tab_def(new_td);
            mods.tab_def_id = Some(new_tab_id);
        }

        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }
        if let Some(arr) = parse_json_i16_array(props_json, "borderSpacing", 4) {
            mods.border_spacing = Some([arr[0], arr[1], arr[2], arr[3]]);
        }

        let base_id = self
            .get_footnote_paragraph_ref(section_idx, para_idx, control_idx, fn_para_idx)
            .ok_or_else(|| HwpError::RenderError("각주/미주 문단을 찾을 수 없음".to_string()))?
            .para_shape_id;
        let new_id = self.document.find_or_create_para_shape(base_id, &mods);
        let (old_indent, new_indent) = self.para_shape_indents(base_id, new_id);
        {
            let fn_para =
                self.get_footnote_paragraph_mut(section_idx, para_idx, control_idx, fn_para_idx)?;
            fn_para.para_shape_id = new_id;
            restamp_indentation(&mut fn_para.line_segs, old_indent, new_indent);
        }

        if para_shape_mods_affect_text_flow(&mods) {
            self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, fn_para_idx);
        }

        self.document.sections[section_idx].raw_stream = None;
        self.rebuild_section(section_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: section_idx,
            para: para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 각주 문단 정보를 반환한다.
    /// JSON: `{"ok":true,"paraCount":N,"textLen":N,"text":"..."}`
    pub fn get_footnote_info_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;
        let ctrl = para.controls.get(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        note_info_json(ctrl, control_idx)
    }

    /// 셀 경로(`...ByPath` API 꼴, 마지막 단계 문단이 주석 번호가 든 문단)로 각주·미주 정보를 준다.
    /// 표 셀·글상자(중첩 포함) 안 주석도 본문 `get_footnote_info_native`와 같은 꼴로 읽는다.
    pub fn get_footnote_info_by_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self.resolve_paragraph_by_path(section_idx, parent_para_idx, path)?;
        let ctrl = para.controls.get(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        note_info_json(ctrl, control_idx)
    }

    /// 각주 내 텍스트 삽입
    pub fn insert_text_in_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
        char_offset: usize,
        text: &str,
    ) -> Result<String, HwpError> {
        let new_chars_count = text.chars().count();
        let active = super::text_editing::active_field_control(
            self.active_field.as_ref(),
            section_idx,
            para_idx,
            Some(&[(control_idx, 0, fn_para_idx)]),
        );
        let fn_para =
            self.get_footnote_paragraph_mut(section_idx, para_idx, control_idx, fn_para_idx)?;
        let inserted_at = super::text_editing::insert_area_text(fn_para, char_offset, text, active);

        self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, fn_para_idx);

        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        let new_offset = inserted_at + new_chars_count;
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

    /// 각주 내 텍스트 삭제
    pub fn delete_text_in_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
        char_offset: usize,
        count: usize,
    ) -> Result<String, HwpError> {
        let fn_para =
            self.get_footnote_paragraph_mut(section_idx, para_idx, control_idx, fn_para_idx)?;
        // [Task #2337] undo 재삽입용 삭제 텍스트 확보 (HF 와 동일 방식 — char 슬라이스로
        // delete_text_at 클램핑과 동일 범위). 역연산 삭제 커맨드가 사용한다.
        let actual_offset = char_offset.min(fn_para.text.chars().count());
        let deleted_text: String = fn_para
            .text
            .chars()
            .skip(actual_offset)
            .take(count)
            .collect();
        let restore_text = fn_para.deleted_restore_text(actual_offset, count);
        fn_para.delete_text_at_removing_owned_controls(actual_offset, count);

        self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, fn_para_idx);

        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TextDeleted {
            section: section_idx,
            para: para_idx,
            offset: actual_offset,
            count,
        });
        let restore_field = if restore_text != deleted_text {
            format!(
                ",\"restoreText\":\"{}\"",
                super::super::helpers::json_escape(&restore_text)
            )
        } else {
            String::new()
        };
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"charOffset\":{},\"deletedText\":\"{}\"{}",
            actual_offset,
            super::super::helpers::json_escape(&deleted_text),
            restore_field
        )))
    }

    /// 각주 내 문단 분할 (Enter 키)
    pub fn split_paragraph_in_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
        char_offset: usize,
        restore_meta: Option<ParaMeta>,
    ) -> Result<String, HwpError> {
        // 문단 분할
        let mut new_para = {
            let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
                HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
            })?;
            let para = section.paragraphs.get_mut(para_idx).ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx))
            })?;
            let ctrl = para.controls.get_mut(control_idx).ok_or_else(|| {
                HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
            })?;
            match ctrl {
                Control::Footnote(f) => {
                    if fn_para_idx >= f.paragraphs.len() {
                        return Err(HwpError::RenderError(format!(
                            "각주 문단 인덱스 {} 범위 초과",
                            fn_para_idx
                        )));
                    }
                    f.paragraphs[fn_para_idx].split_at(char_offset)
                }
                Control::Endnote(e) => {
                    if fn_para_idx >= e.paragraphs.len() {
                        return Err(HwpError::RenderError(format!(
                            "미주 문단 인덱스 {} 범위 초과",
                            fn_para_idx
                        )));
                    }
                    e.paragraphs[fn_para_idx].split_at(char_offset)
                }
                _ => {
                    return Err(HwpError::RenderError(
                        "컨트롤이 각주/미주가 아닙니다".to_string(),
                    ))
                }
            }
        };
        if let Some(meta) = restore_meta {
            restore_para_meta(&mut new_para, meta, &self.document.doc_info.para_shapes);
        }

        // 새 문단 삽입
        let new_para_idx = fn_para_idx + 1;
        {
            let ctrl =
                &mut self.document.sections[section_idx].paragraphs[para_idx].controls[control_idx];
            match ctrl {
                Control::Footnote(f) => f.paragraphs.insert(new_para_idx, new_para),
                Control::Endnote(e) => e.paragraphs.insert(new_para_idx, new_para),
                _ => {}
            }
        }

        // 리플로우
        self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, fn_para_idx);
        self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, new_para_idx);

        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::ParagraphSplit {
            section: section_idx,
            para: para_idx,
            offset: char_offset,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"fnParaIndex\":{},\"charOffset\":0",
            new_para_idx
        )))
    }

    /// 각주 내 문단 병합 (Backspace at start)
    pub fn merge_paragraph_in_footnote_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        fn_para_idx: usize,
    ) -> Result<String, HwpError> {
        if fn_para_idx == 0 {
            return Err(HwpError::RenderError(
                "첫 번째 문단은 이전 문단과 병합할 수 없습니다".to_string(),
            ));
        }

        let merge_offset;
        let removed_meta;
        {
            let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
                HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
            })?;
            let para = section.paragraphs.get_mut(para_idx).ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx))
            })?;
            let ctrl = para.controls.get_mut(control_idx).ok_or_else(|| {
                HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
            })?;
            match ctrl {
                Control::Footnote(f) => {
                    if fn_para_idx >= f.paragraphs.len() {
                        return Err(HwpError::RenderError(format!(
                            "각주 문단 인덱스 {} 범위 초과",
                            fn_para_idx
                        )));
                    }
                    merge_offset = f.paragraphs[fn_para_idx - 1].text.chars().count();
                    let removed = f.paragraphs.remove(fn_para_idx);
                    removed_meta =
                        super::super::helpers::removed_para_meta_field(&removed.capture_meta());
                    f.paragraphs[fn_para_idx - 1].merge_from(&removed);
                }
                Control::Endnote(e) => {
                    if fn_para_idx >= e.paragraphs.len() {
                        return Err(HwpError::RenderError(format!(
                            "미주 문단 인덱스 {} 범위 초과",
                            fn_para_idx
                        )));
                    }
                    merge_offset = e.paragraphs[fn_para_idx - 1].text.chars().count();
                    let removed = e.paragraphs.remove(fn_para_idx);
                    removed_meta =
                        super::super::helpers::removed_para_meta_field(&removed.capture_meta());
                    e.paragraphs[fn_para_idx - 1].merge_from(&removed);
                }
                _ => {
                    return Err(HwpError::RenderError(
                        "컨트롤이 각주/미주가 아닙니다".to_string(),
                    ))
                }
            }
        }

        let prev_idx = fn_para_idx - 1;
        self.reflow_footnote_paragraph(section_idx, para_idx, control_idx, prev_idx);

        self.document.sections[section_idx].raw_stream = None;
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::ParagraphMerged {
            section: section_idx,
            para: para_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"fnParaIndex\":{},\"charOffset\":{}{}",
            prev_idx, merge_offset, removed_meta
        )))
    }
}

/// 각주·미주 컨트롤의 정보 JSON(`getFootnoteInfo`·`getFootnoteInfoByPath` 공용).
pub(crate) fn note_info_json(ctrl: &Control, control_idx: usize) -> Result<String, HwpError> {
    let (paragraphs, number) = match ctrl {
        Control::Footnote(f) => (&f.paragraphs, f.number),
        Control::Endnote(e) => (&e.paragraphs, e.number),
        _ => {
            return Err(HwpError::RenderError(format!(
                "컨트롤 {}은 각주/미주가 아닙니다",
                control_idx
            )))
        }
    };
    let texts: Vec<String> = paragraphs
        .iter()
        .map(|p| format!("\"{}\"", json_escape(&p.text)))
        .collect();
    let total_len: usize = paragraphs.iter().map(|p| p.text.chars().count()).sum();
    Ok(format!(
        "{{\"ok\":true,\"paraCount\":{},\"totalTextLen\":{},\"number\":{},\"texts\":[{}]}}",
        paragraphs.len(),
        total_len,
        number,
        texts.join(","),
    ))
}

#[cfg(test)]
mod tests {
    use crate::document_core::DocumentCore;
    use crate::model::control::Control;

    /// 본문 최상위(표/글상자 밖) 미주는 renumber_footnotes_in_section 의 바깥쪽 match 에
    /// Control::Endnote 분기가 없어 각주 삭제 후에도 번호가 갱신되지 않던 결함의 회귀 테스트.
    #[test]
    fn delete_footnote_renumbers_top_level_endnote_after_it() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "ab").unwrap();

        // 순서: 각주(offset 0) -> 미주(offset 1, 각주 삽입으로 +8 시프트됨)
        core.insert_footnote_native(0, 0, 0).unwrap();
        let endnote_offset = core.document.sections[0].paragraphs[0]
            .char_offsets
            .get(1)
            .copied()
            .unwrap() as usize;
        core.insert_endnote_native(0, 0, endnote_offset).unwrap();

        let footnote_ctrl_idx = core.document.sections[0].paragraphs[0]
            .controls
            .iter()
            .position(|c| matches!(c, Control::Footnote(_)))
            .expect("본문에 각주 컨트롤이 있어야 함");
        core.delete_footnote_native(0, 0, footnote_ctrl_idx)
            .unwrap();

        let remaining_endnote_number = core.document.sections[0].paragraphs[0]
            .controls
            .iter()
            .find_map(|c| match c {
                Control::Endnote(e) => Some(e.number),
                _ => None,
            })
            .expect("본문에 미주 컨트롤이 남아 있어야 함");

        assert_eq!(
            remaining_endnote_number, 1,
            "각주 삭제 후 본문 최상위 미주 번호가 1로 재계산되어야 함"
        );
    }

    /// 각주 문단 병합의 undo 가 사라진 문단의 스코프 메타데이터를 되돌리는지 (Task #2342).
    #[test]
    fn merge_paragraph_in_footnote_undo_restores_removed_paragraph_meta() {
        use crate::document_core::helpers::removed_para_meta_of;
        use crate::model::paragraph::NumberingRestart;

        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "ab").unwrap();
        core.insert_footnote_native(0, 0, 0).unwrap();
        let ctrl_idx = core.document.sections[0].paragraphs[0]
            .controls
            .iter()
            .position(|c| matches!(c, Control::Footnote(_)))
            .expect("각주 컨트롤");

        core.insert_text_in_footnote_native(0, 0, ctrl_idx, 0, 0, "HelloWorld")
            .unwrap();
        core.split_paragraph_in_footnote_native(0, 0, ctrl_idx, 0, 5, None)
            .unwrap();

        let second = core.get_footnote_paragraph_mut(0, 0, ctrl_idx, 1).unwrap();
        second.para_shape_id = 20;
        second.style_id = 5;
        second.numbering_restart = Some(NumberingRestart::NewStart(3));
        second.raw_header_extra = vec![0, 0, 0, 0, 0, 0, 0xBB, 0xBB, 0xBB, 0xBB];
        let text_before_merge = second.text.clone();

        let merged = core
            .merge_paragraph_in_footnote_native(0, 0, ctrl_idx, 1)
            .unwrap();
        let meta = removed_para_meta_of(&merged);
        core.split_paragraph_in_footnote_native(0, 0, ctrl_idx, 0, 5, Some(meta))
            .unwrap();

        let restored = core.get_footnote_paragraph_mut(0, 0, ctrl_idx, 1).unwrap();
        assert_eq!(restored.text, text_before_merge);
        assert_eq!(restored.para_shape_id, 20);
        assert_eq!(restored.style_id, 5);
        assert_eq!(
            restored.numbering_restart,
            Some(NumberingRestart::NewStart(3))
        );
        assert_eq!(
            restored.raw_header_extra,
            vec![0, 0, 0, 0, 0, 0, 0xBB, 0xBB, 0xBB, 0xBB]
        );
    }
}

#[cfg(test)]
mod delete_footnote_char_shape_tests {
    use crate::document_core::DocumentCore;
    use crate::model::paragraph::CharShapeRef;

    /// [reference-integrity 회귀] 각주 삭제 후 char_offsets 만 -8 시프트하고
    /// char_shapes.start_pos 는 그대로 두면, 삭제 지점 이후 글자모양 run 경계가
    /// 텍스트와 어긋난다(삽입측 shift_for_inline_control_insert 와 비대칭).
    #[test]
    fn delete_footnote_shifts_char_shapes_back_with_char_offsets() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "abcd").unwrap();
        core.insert_footnote_native(0, 0, 2).unwrap();

        // 각주 삽입 후 'c'(char idx 뒤쪽, 각주 마커 이후)의 글자모양을 별도 run(id=9)으로 지정.
        let (control_idx, marker_pos) = {
            let para = &core.document.sections[0].paragraphs[0];
            let positions = crate::document_core::helpers::find_control_text_positions(para);
            let ci = para
                .controls
                .iter()
                .position(|c| matches!(c, crate::model::control::Control::Footnote(_)))
                .expect("각주 컨트롤");
            (ci, positions[ci])
        };
        {
            let para = &mut core.document.sections[0].paragraphs[0];
            para.char_shapes.push(CharShapeRef {
                start_pos: marker_pos as u32 + 8,
                char_shape_id: 9,
            });
        }

        core.delete_footnote_native(0, 0, control_idx).unwrap();

        let para = &core.document.sections[0].paragraphs[0];
        assert_eq!(
            para.char_shape_id_at(2),
            Some(9),
            "각주 삭제 후 char_shapes.start_pos 가 되돌아가지 않아 글자모양 run 이 텍스트와 어긋남"
        );
    }
}
