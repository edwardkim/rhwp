//! #6788: 문자 단위 모양 구간 조회와 원자적 문단 복원.
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::{CharShapeRun, Paragraph};
use crate::renderer::composer::{paragraph_flow_end, reflow_line_segs, ParagraphBox};
use crate::renderer::page_layout::PageLayoutInfo;

fn range_error(detail: impl std::fmt::Display) -> HwpError {
    HwpError::RenderError(format!("글자 모양 구간: {detail}"))
}

fn validate_range(para: &Paragraph, start: usize, end: usize) -> Result<(), HwpError> {
    if start > end || end > para.char_offsets.len() {
        return Err(range_error(format!(
            "범위 {start}..{end}, 문단 길이 {}",
            para.char_offsets.len()
        )));
    }
    Ok(())
}

fn validate_runs(
    para: &Paragraph,
    start: usize,
    end: usize,
    runs: &[CharShapeRun],
    count: usize,
) -> Result<(), HwpError> {
    validate_range(para, start, end)?;
    let mut next = start;
    for run in runs {
        if run.start_offset != next
            || run.end_offset <= next
            || run.end_offset > end
            || run.char_shape_id as usize >= count
        {
            return Err(range_error(format!(
                "구간 {}..{}, 기대 시작 {next}, 범위 끝 {end}, ID {} (모양 수 {count})",
                run.start_offset, run.end_offset, run.char_shape_id
            )));
        }
        next = run.end_offset;
    }
    if next != end {
        return Err(range_error(format!(
            "구간 끝 {next}가 요청 끝 {end}와 다릅니다"
        )));
    }
    Ok(())
}

impl DocumentCore {
    pub fn get_char_shape_runs_native(
        &self,
        sec: usize,
        para: usize,
        start: usize,
        end: usize,
    ) -> Result<String, HwpError> {
        let paragraph = self
            .document
            .sections
            .get(sec)
            .and_then(|s| s.paragraphs.get(para))
            .ok_or_else(|| range_error(format!("구역 {sec} / 문단 {para} 없음")))?;
        validate_range(paragraph, start, end)?;
        serde_json::to_string(&paragraph.char_shape_runs(start, end))
            .map_err(|error| range_error(format!("JSON 인코딩 실패: {error}")))
    }

    pub fn get_char_shape_runs_in_cell_by_path_native(
        &mut self,
        sec: usize,
        para: usize,
        path: &[(usize, usize, usize)],
        start: usize,
        end: usize,
    ) -> Result<String, HwpError> {
        let paragraph = self.get_cell_paragraph_mut_by_path(sec, para, path)?;
        validate_range(paragraph, start, end)?;
        serde_json::to_string(&paragraph.char_shape_runs(start, end))
            .map_err(|error| range_error(format!("JSON 인코딩 실패: {error}")))
    }

    pub fn set_char_shape_runs_native(
        &mut self,
        sec: usize,
        para: usize,
        start: usize,
        end: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        let runs: Vec<CharShapeRun> = serde_json::from_str(json)
            .map_err(|error| range_error(format!("JSON 디코딩 실패: {error}")))?;
        let paragraph = self
            .document
            .sections
            .get(sec)
            .and_then(|s| s.paragraphs.get(para))
            .ok_or_else(|| range_error(format!("구역 {sec} / 문단 {para} 없음")))?;
        validate_runs(
            paragraph,
            start,
            end,
            &runs,
            self.document.doc_info.char_shapes.len(),
        )?;
        if start == end {
            return Ok("{\"ok\":true}".into());
        }
        let styles = self.resolve_render_styles();
        let section = &self.document.sections[sec];
        let columns = Self::find_initial_column_def(&section.paragraphs);
        let layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &columns, self.dpi);
        let width = layout
            .column_areas
            .first()
            .map_or(layout.body_area.width, |a| a.width);
        let available = ParagraphBox::body_for_style(
            width,
            styles.para_styles.get(paragraph.para_shape_id as usize),
            self.dpi,
        );
        let paragraph = &mut self.document.sections[sec].paragraphs[para];
        paragraph.restore_char_shape_runs(start, end, &runs);
        reflow_line_segs(paragraph, available, &styles, self.dpi);
        self.document.sections[sec].raw_stream = None;
        self.rebuild_paragraph_deferred_in_batch(sec, para);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec,
            para,
            start,
            end,
        });
        Ok("{\"ok\":true}".into())
    }

    pub fn set_char_shape_runs_in_cell_by_path_native(
        &mut self,
        sec: usize,
        para: usize,
        path: &[(usize, usize, usize)],
        start: usize,
        end: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        let runs: Vec<CharShapeRun> = serde_json::from_str(json)
            .map_err(|error| range_error(format!("JSON 디코딩 실패: {error}")))?;
        let count = self.document.doc_info.char_shapes.len();
        let paragraph = self.get_cell_paragraph_mut_by_path(sec, para, path)?;
        validate_runs(paragraph, start, end, &runs, count)?;
        if start == end {
            return Ok("{\"ok\":true}".into());
        }
        let before = paragraph_flow_end(paragraph);
        paragraph.restore_char_shape_runs(start, end, &runs);
        let &(control, cell, cell_para) = path.last().ok_or_else(|| range_error("빈 셀 경로"))?;
        if path.len() == 1 && !self.is_story_control(sec, para, control) {
            self.reflow_cell_paragraph(sec, para, control, cell, cell_para);
        } else {
            self.reflow_cell_paragraph_by_path(sec, para, path, cell_para);
        }
        // Studio의 실행 취소는 모양 ID 대신 구간을 복원한다. 줄 끝이 이동한
        // 글자처럼 취급 표는 다음 칸 문단의 저장 위치도 함께 복원한다.
        if self.tac_host_row_candidate(sec, para, path[0].0).is_some() {
            let paragraph = self.get_cell_paragraph_mut_by_path(sec, para, path)?;
            if paragraph_flow_end(paragraph) != before {
                paragraph.cell_format_vpos_dirty = true;
                self.pending_cell_format_vpos = true;
            }
        }
        self.mark_cell_control_dirty(sec, para, path[0].0);
        self.document.sections[sec].raw_stream = None;
        self.rebuild_formatted_cell(sec, para, path[0].0);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec,
            para,
            start,
            end,
        });
        Ok("{\"ok\":true}".into())
    }
}
