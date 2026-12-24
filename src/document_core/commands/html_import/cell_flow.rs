//! 셀 HTML 편집 후 인라인 표를 소유한 본문 줄도 현재 개체 점유로 발행한다.

use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::Paragraph;

impl DocumentCore {
    /// #7944. 단일 HTML 표의 글을 대상 칸의 기존 문단과 글자 모양으로 붙인다.
    /// 원본 경계와 대상 칸을 모두 검증한 뒤 한 번에 반영한다.
    pub(super) fn try_paste_html_cell_block(
        &mut self,
        section: usize,
        paragraph: usize,
        control: usize,
        cell: usize,
        cell_paragraph: usize,
        parsed: &[Paragraph],
    ) -> Result<Option<String>, HwpError> {
        let [host] = parsed else { return Ok(None) };
        let [Control::Table(source)] = host.controls.as_slice() else {
            return Ok(None);
        };
        if !host.text.trim().is_empty()
            || source.cells.len() < 2
            || source.cells.len() != usize::from(source.row_count) * usize::from(source.col_count)
            || source.cells.iter().any(|item| {
                item.row_span != 1
                    || item.col_span != 1
                    || item.paragraphs.len() != 1
                    || !item.paragraphs[0].controls.is_empty()
            })
        {
            return Ok(None);
        }
        let Some(Control::Table(target)) = self
            .document
            .sections
            .get_mut(section)
            .and_then(|s| s.paragraphs.get_mut(paragraph))
            .and_then(|p| p.controls.get_mut(control))
        else {
            return Ok(None);
        };
        let Some(start) = target.cells.get(cell) else {
            return Ok(None);
        };
        if cell_paragraph != 0 {
            return Ok(None);
        }
        let mut replacements = Vec::new();
        for item in &source.cells {
            let row = start.row.saturating_add(item.row);
            let col = start.col.saturating_add(item.col);
            if row >= target.row_count || col >= target.col_count {
                continue;
            }
            let Some(index) = target.cell_index_at(row, col) else {
                return Ok(None);
            };
            let Some(dest) = target.cells.get(index) else {
                return Ok(None);
            };
            if dest.cell_protect() {
                return Err(HwpError::RenderError(
                    "보호된 칸이 포함되어 있습니다".to_string(),
                ));
            }
            if dest.row_span != 1
                || dest.col_span != 1
                || dest.paragraphs.len() != 1
                || !dest.paragraphs[0].controls.is_empty()
            {
                return Ok(None);
            }
            replacements.push((index, item.paragraphs[0].text.as_str()));
        }
        for &(index, text) in &replacements {
            let para = &mut target.cells[index].paragraphs[0];
            para.replace_text_inheriting_char_shapes(0, para.text.chars().count(), text);
        }
        for &(index, _) in &replacements {
            self.reflow_cell_paragraph(section, paragraph, control, index, 0);
            self.recalculate_cell_paragraph_vpos_native(
                section, paragraph, control, index, 0, None,
            );
        }
        self.reflow_html_cell_host(section, paragraph, control);
        self.mark_cell_control_dirty(section, paragraph, control);
        self.document.sections[section].raw_stream = None;
        self.mark_section_dirty(section);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        self.event_log.push(DocumentEvent::HtmlImported {
            section,
            para: paragraph,
        });
        let offset = source.cells[0].paragraphs[0].text.chars().count();
        Ok(Some(format!(
            "{{\"ok\":true,\"cellParaIdx\":0,\"charOffset\":{offset}}}"
        )))
    }

    pub(super) fn reflow_html_cell_host(
        &mut self,
        section: usize,
        paragraph: usize,
        control: usize,
    ) {
        let host = &self.document.sections[section].paragraphs[paragraph];
        if !matches!(host.controls.get(control), Some(Control::Table(table)) if table.common.treat_as_char)
        {
            return;
        }
        let previous_end = crate::renderer::composer::paragraph_flow_end(host);
        let styles = self.resolve_render_styles();
        if let Some(Control::Table(table)) = self.document.sections[section].paragraphs[paragraph]
            .controls
            .get_mut(control)
        {
            crate::document_core::html_table_width::reserve_content_heights(
                table, &styles, self.dpi,
            );
        }
        // 동일 reflow는 실제 표 측정·바깥 여백을 줄 폭/높이에 함께 소비한다.
        // 저장의 작은 선언 높이로 재조판 결과를 덮어쓰지 않는다.
        self.reflow_paragraph(section, paragraph);
        let hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos(
            &mut self.document.sections[section].paragraphs,
            paragraph,
            None,
            previous_end,
            &self.styles,
            self.dpi,
            hwp3_layout,
        );
    }
}
