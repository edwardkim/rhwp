//! 각주·미주·머리말·꼬리말 글의 찾기와 모두 바꾸기.
//!
//! `search_query` 의 찾기는 본문과 표 칸·글상자만 본다. 그 결과를 쓰는 편집기는 칸 정보가
//! 없는 매치를 본문 위치로 보고 커서를 옮기거나 바꾸므로, 주석 매치를 같은 목록에 섞으면
//! 엉뚱한 본문 글자를 고친다. 그래서 별도 조회로 두고 영역 종류와 경로를 함께 준다.

use super::memo_query::delete_text_at_keeping_memos;
use super::search_query::find_matches;
use crate::document_core::helpers::get_textbox_from_shape;
use crate::document_core::{header_footer_apply_to_u8, DocumentCore};
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::paragraph::{normalize_text_newlines, Paragraph};
use crate::renderer::composer::{reflow_line_segs, ParagraphBox};

/// 본문 찾기(`search_query::MAX_NEST_DEPTH`)와 같은 중첩 상한.
const MAX_NEST_DEPTH: usize = 8;

/// 매치가 든 영역. 영역 안의 표·글상자 글도 바깥 영역으로 센다.
#[derive(Clone, Copy)]
enum Area {
    Footnote,
    Endnote,
    Header(u8),
    Footer(u8),
}

impl Area {
    fn of(control: &Control) -> Option<Self> {
        match control {
            Control::Footnote(_) => Some(Self::Footnote),
            Control::Endnote(_) => Some(Self::Endnote),
            Control::Header(h) => Some(Self::Header(header_footer_apply_to_u8(h.apply_to))),
            Control::Footer(f) => Some(Self::Footer(header_footer_apply_to_u8(f.apply_to))),
            _ => None,
        }
    }

    fn json(self) -> String {
        match self {
            Self::Footnote => "\"area\":\"footnote\"".to_string(),
            Self::Endnote => "\"area\":\"endnote\"".to_string(),
            Self::Header(apply_to) => format!("\"area\":\"header\",\"applyTo\":{apply_to}"),
            Self::Footer(apply_to) => format!("\"area\":\"footer\",\"applyTo\":{apply_to}"),
        }
    }
}

/// 매치 문단을 바로 담은 개체. 줄을 나눌 폭이 다르다.
#[derive(Clone, Copy)]
enum Holder {
    Note,
    HeaderFooter,
    /// 표 칸·글상자.
    Frame,
}

/// 매치가 하나 이상 있는 영역 안 문단.
struct AreaParagraph {
    section: usize,
    /// 영역 개체가 놓인 본문 문단.
    host: usize,
    area: Area,
    holder: Holder,
    /// `host` 에서 내려가는 `(control, cell, paragraph)` 경로. 주석·머리말은 셀 0 이다.
    path: Vec<(usize, usize, usize)>,
    /// 문단 글의 문자 `(시작, 길이)`.
    matches: Vec<(usize, usize)>,
}

struct AreaSearch<'a> {
    query: &'a str,
    case_sensitive: bool,
    section: usize,
    host: usize,
    path: Vec<(usize, usize, usize)>,
    found: Vec<AreaParagraph>,
}

impl AreaSearch<'_> {
    fn controls(&mut self, para: &Paragraph, area: Option<Area>) {
        if self.path.len() >= MAX_NEST_DEPTH {
            return;
        }
        for (control_idx, control) in para.controls.iter().enumerate() {
            match control {
                Control::Table(table) => {
                    for (cell_idx, cell) in table.cells.iter().enumerate() {
                        self.paragraphs(
                            &cell.paragraphs,
                            control_idx,
                            cell_idx,
                            area,
                            Holder::Frame,
                        );
                    }
                }
                Control::Shape(shape) => {
                    if let Some(text_box) = get_textbox_from_shape(shape) {
                        self.paragraphs(&text_box.paragraphs, control_idx, 0, area, Holder::Frame);
                    }
                }
                Control::Footnote(note) => {
                    let area = area.or(Area::of(control));
                    self.paragraphs(&note.paragraphs, control_idx, 0, area, Holder::Note);
                }
                Control::Endnote(note) => {
                    let area = area.or(Area::of(control));
                    self.paragraphs(&note.paragraphs, control_idx, 0, area, Holder::Note);
                }
                Control::Header(_) | Control::Footer(_) => {
                    if let Some(paragraphs) = control.header_footer_paragraphs() {
                        let area = area.or(Area::of(control));
                        self.paragraphs(paragraphs, control_idx, 0, area, Holder::HeaderFooter);
                    }
                }
                _ => {}
            }
        }
    }

    fn paragraphs(
        &mut self,
        paragraphs: &[Paragraph],
        control_idx: usize,
        cell_idx: usize,
        area: Option<Area>,
        holder: Holder,
    ) {
        for (para_idx, para) in paragraphs.iter().enumerate() {
            self.path.push((control_idx, cell_idx, para_idx));
            if let Some(area) = area {
                let matches = find_matches(&para.text, self.query, self.case_sensitive);
                if !matches.is_empty() {
                    self.found.push(AreaParagraph {
                        section: self.section,
                        host: self.host,
                        area,
                        holder,
                        path: self.path.clone(),
                        matches,
                    });
                }
            }
            self.controls(para, area);
            self.path.pop();
        }
    }
}

impl DocumentCore {
    /// 각주·미주·머리말·꼬리말(그 안의 표·글상자 포함)에서 글을 모두 찾는다.
    ///
    /// 결과는 문서 순서의 배열이다. `sec`·`para` 는 영역 개체가 놓인 본문 문단이고 `cellPath` 는
    /// 거기서 매치 문단까지의 경로다(꼴은 `search_all_text_native` 와 같다). 본문에 바로 달린 주석은
    /// `para`, 첫 경로의 `controlIndex`·`cellParaIndex`, `charOffset` 이 각주 편집 API 의 주소다. 본문과 본문
    /// 표의 글은 `search_all_text_native` 가 찾으므로 여기에는 없다. 수식 스크립트·바탕쪽·숨은
    /// 설명은 찾지 않는다.
    pub fn search_note_header_text_native(&self, query: &str, case_sensitive: bool) -> String {
        let hits: Vec<String> = self
            .find_note_header_paragraphs(query, case_sensitive)
            .iter()
            .flat_map(|found| {
                let path: Vec<String> = found
                    .path
                    .iter()
                    .map(|(control, cell, para)| {
                        format!(
                            "{{\"controlIndex\":{control},\"cellIndex\":{cell},\"cellParaIndex\":{para}}}"
                        )
                    })
                    .collect();
                let place = format!(
                    "{},\"sec\":{},\"para\":{},\"cellPath\":[{}]",
                    found.area.json(),
                    found.section,
                    found.host,
                    path.join(",")
                );
                found.matches.iter().map(move |(offset, length)| {
                    format!("{{{place},\"charOffset\":{offset},\"length\":{length}}}")
                })
            })
            .collect();
        format!("[{}]", hits.join(","))
    }

    /// `search_note_header_text_native` 가 찾는 글을 모두 바꾼다. 본문은 바꾸지 않는다.
    ///
    /// 반환: `{"ok":true,"count":N}` (`replace_all_native` 와 같다)
    pub fn replace_all_in_notes_headers_native(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, HwpError> {
        let new_text = normalize_text_newlines(new_text);
        let found = self.find_note_header_paragraphs(query, case_sensitive);
        let mut count = 0usize;
        // 뒤에서부터 바꾸고 문단마다 바로 줄을 나눈다. 안쪽 문단이 바깥 문단보다 뒤에 있으므로
        // 바깥 문단을 고치며 개체 번호가 달라져도 이미 처리한 경로만 어긋난다.
        for target in found.iter().rev() {
            let para_idx = target.path.last().map_or(0, |entry| entry.2);
            let para = self
                .get_cell_paragraphs_mut_by_path(target.section, target.host, &target.path)?
                .get_mut(para_idx)
                .ok_or_else(|| HwpError::RenderError("찾은 문단이 없습니다".to_string()))?;
            for &(offset, length) in target.matches.iter().rev() {
                if new_text.is_empty() {
                    delete_text_at_keeping_memos(para, offset, length);
                } else {
                    para.replace_text_inheriting_char_shapes(offset, length, &new_text);
                }
                count += 1;
            }
            self.reflow_note_header_paragraph(target, para_idx);
        }

        let mut sections: Vec<usize> = found.iter().map(|target| target.section).collect();
        sections.dedup();
        for &section in &sections {
            self.document.sections[section].raw_stream = None;
            self.recompose_section(section);
        }
        if !sections.is_empty() {
            self.paginate_if_needed();
            self.invalidate_page_tree_cache();
        }
        Ok(format!("{{\"ok\":true,\"count\":{count}}}"))
    }

    fn find_note_header_paragraphs(&self, query: &str, case_sensitive: bool) -> Vec<AreaParagraph> {
        let mut search = AreaSearch {
            query,
            case_sensitive,
            section: 0,
            host: 0,
            path: Vec::new(),
            found: Vec::new(),
        };
        if query.is_empty() {
            return search.found;
        }
        for (section_idx, section) in self.document.sections.iter().enumerate() {
            for (host, para) in section.paragraphs.iter().enumerate() {
                search.section = section_idx;
                search.host = host;
                search.controls(para, None);
            }
        }
        search.found
    }

    /// 바꾼 문단의 줄을 그 영역의 폭으로 다시 나눈다. 한 글자씩 고치는 편집 API 와 같은 폭을 쓴다.
    fn reflow_note_header_paragraph(&mut self, target: &AreaParagraph, para_idx: usize) {
        let (section, host, path) = (target.section, target.host, target.path.as_slice());
        match (target.holder, path) {
            (Holder::Note, [(control_idx, _, _)]) => {
                self.reflow_footnote_paragraph(section, host, *control_idx, para_idx);
            }
            (Holder::Note, _) => self.reflow_nested_note_paragraph(section, host, path, para_idx),
            (Holder::HeaderFooter, _) => {
                self.reflow_cell_paragraph_by_path(section, host, path, para_idx);
            }
            (Holder::Frame, _) => {
                self.reflow_cell_paragraph_by_path(section, host, path, para_idx);
                self.recalculate_cell_paragraph_vpos_by_path(section, host, path, para_idx, None);
            }
        }
    }

    /// 표 칸·글상자 안에 달린 주석의 문단. 주석은 칸이 아니라 쪽의 주석 자리에 놓이므로 쪽 글
    /// 영역 폭으로 나눈다.
    fn reflow_nested_note_paragraph(
        &mut self,
        section: usize,
        host: usize,
        path: &[(usize, usize, usize)],
        para_idx: usize,
    ) {
        let dpi = self.dpi;
        let styles = self.resolve_render_styles();
        let page_def = &self.document.sections[section].section_def.page_def;
        let width = crate::renderer::hwpunit_to_px(page_def.layout_stored_body_width(), dpi);
        let Ok(paragraphs) = self.get_cell_paragraphs_mut_by_path(section, host, path) else {
            return;
        };
        let Some(para) = paragraphs.get_mut(para_idx) else {
            return;
        };
        let margins = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.margin_left + style.margin_right);
        let paragraph_box = ParagraphBox::content_width_px((width - margins).max(0.0), dpi);
        reflow_line_segs(para, paragraph_box, &styles, dpi);
    }
}
