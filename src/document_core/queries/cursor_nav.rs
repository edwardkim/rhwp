//! 커서 이동/줄 정보/경로 탐색/선택 영역 관련 native 메서드

use super::super::helpers::{
    find_logical_control_positions, get_textbox_from_shape, has_table_control,
    is_treat_as_char_object_control, navigable_text_len, utf16_pos_to_char_idx, LineInfoResult,
};
use crate::document_core::native_interaction::{
    legacy_cell_path, NativeInteractionBounds, NativeInteractionError, NativeSelectionRect,
    NativeTextPosition,
};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::renderer::render_tree::TextRunNode;
use std::sync::Arc;

/// 선택 영역이 문단 끝을 넘을 때 글자 끝에 더 칠하는 문단 부호 폭(px, 2.5pt).
/// 한컴 12.30 Mac에서 10pt·20pt 글자 모두 2.5pt로 같아 글자 크기와 무관한 상수로 둔다.
const PARAGRAPH_MARK_SELECTION_WIDTH: f64 = 2.5 * 96.0 / 72.0;

/// 셀 경로의 머리말·꼬리말 마디. 글상자처럼 셀 0 하나이고 `cell_para_idx`가 머리말·꼬리말 문단이다.
pub(crate) fn header_footer_step(
    control: &Control,
    step: usize,
    cell_idx: usize,
    cell_para_idx: usize,
) -> Result<&Paragraph, HwpError> {
    if cell_idx != 0 {
        return Err(HwpError::RenderError(format!(
            "경로[{}]: 머리말·꼬리말의 cell_index는 0이어야 합니다 ({})",
            step, cell_idx
        )));
    }
    let paragraphs = control.header_footer_paragraphs().ok_or_else(|| {
        HwpError::RenderError(format!("경로[{}]: 머리말·꼬리말이 아닙니다", step))
    })?;
    paragraphs.get(cell_para_idx).ok_or_else(|| {
        HwpError::RenderError(format!(
            "경로[{}]: 머리말·꼬리말 문단 {} 범위 초과 (총 {}개)",
            step,
            cell_para_idx,
            paragraphs.len()
        ))
    })
}

/// 셀 경로의 각주·미주 마디. 가변 경로 해석기와 같이 셀 0만 쓴다.
fn note_step(
    control: &Control,
    step: usize,
    cell_idx: usize,
    cell_para_idx: usize,
) -> Result<&Paragraph, HwpError> {
    let paragraphs = note_paragraphs(control, step, cell_idx)?;
    paragraphs.get(cell_para_idx).ok_or_else(|| {
        HwpError::RenderError(format!(
            "경로[{}]: 각주·미주 문단 {} 범위 초과 (총 {}개)",
            step,
            cell_para_idx,
            paragraphs.len()
        ))
    })
}

fn note_paragraphs(
    control: &Control,
    step: usize,
    cell_idx: usize,
) -> Result<&[Paragraph], HwpError> {
    if cell_idx != 0 {
        return Err(HwpError::RenderError(format!(
            "경로[{}]: 각주·미주의 cell_index는 0이어야 합니다 ({})",
            step, cell_idx
        )));
    }
    match control {
        Control::Footnote(note) => Ok(&note.paragraphs),
        Control::Endnote(note) => Ok(&note.paragraphs),
        _ => Err(HwpError::RenderError(format!(
            "경로[{}]: 각주·미주가 아닙니다",
            step
        ))),
    }
}

/// 셀 경로의 표 마디. 셀 65534는 그 표의 캡션이다(본문 셀 번호 API·가변 경로 해석기와 같은 꼴).
fn table_step_paragraphs(
    table: &crate::model::table::Table,
    step: usize,
    cell_idx: usize,
) -> Result<&[Paragraph], HwpError> {
    if cell_idx == crate::document_core::TABLE_CAPTION_CELL_SENTINEL {
        return table
            .caption
            .as_ref()
            .map(|caption| caption.paragraphs.as_slice())
            .ok_or_else(|| HwpError::RenderError(format!("경로[{}]: 표에 캡션이 없습니다", step)));
    }
    table
        .cells
        .get(cell_idx)
        .map(|cell| cell.paragraphs.as_slice())
        .ok_or_else(|| {
            HwpError::RenderError(format!(
                "경로[{}]: 셀 {} 범위 초과 (총 {}개)",
                step,
                cell_idx,
                table.cells.len()
            ))
        })
}

/// 셀 65534인 도형 마디는 그 도형의 캡션이다(가변 경로 해석기와 같은 꼴).
fn shape_caption_step(
    shape: &crate::model::shape::ShapeObject,
    step: usize,
) -> Result<&[Paragraph], HwpError> {
    DocumentCore::shape_caption_ref(shape)
        .map(|caption| caption.paragraphs.as_slice())
        .ok_or_else(|| HwpError::RenderError(format!("경로[{}]: 도형에 캡션이 없습니다", step)))
}

/// 글자겹침과 확장 필드는 화면 글자 수와 무관하게 모델의 캐럿 한 칸을 차지한다.
///
/// `compute_char_positions(run.text)`는 raw marker의 가상 글리프 폭을 반환하므로,
/// field display 런은 레이아웃이 확정한 bbox 끝을 모델 한 글자의 끝으로 쓴다.
pub(super) fn cursor_positions_for_render_run(run: &TextRunNode, bbox_width: f64) -> Vec<f64> {
    let is_expanded_field_marker = run.display_text.is_some()
        && run.text.chars().count() == 1
        && matches!(
            run.text.chars().next(),
            Some('\u{0015}' | '\u{0016}' | '\u{0017}' | '\u{2007}')
        );
    if (run.char_overlap.is_some() && !run.text.is_empty()) || is_expanded_field_marker {
        vec![0.0, bbox_width]
    } else {
        run.replay_positions_for(&run.text).into_owned()
    }
}

fn is_caret_logical_inline_control(ctrl: &Control) -> bool {
    ctrl.is_logical_inline()
}

fn control_only_caret_utf16_to_char_idx(para: &Paragraph, caret_utf16: u32) -> usize {
    if caret_utf16 == 0 || !para.char_offsets.is_empty() {
        return 0;
    }

    // HWP 원본 위치는 컨트롤 하나를 UTF-16 8 code unit으로 센다.
    // Studio 커서는 SectionDef/ColumnDef 같은 구조 컨트롤을 건너뛰고,
    // 본문 흐름을 차지하는 인라인 개체만 한 글자처럼 센다.
    let raw_control_count = (caret_utf16 / 8) as usize;
    para.controls
        .iter()
        .take(raw_control_count)
        .filter(|ctrl| is_caret_logical_inline_control(ctrl))
        .count()
}

#[derive(Clone, Copy)]
pub(crate) struct LineCursorHit {
    pub offset: usize,
    pub rect: Option<(u32, f64, f64, f64)>,
}

impl LineCursorHit {
    /// 화면 자리를 재지 않은 글자 자리.
    pub(crate) fn at(offset: usize) -> Self {
        Self { offset, rect: None }
    }
}

/// 셀 선택 rect 조회에 사용할 host page 계획.
///
/// #2215 Stage 3-A에서는 후보 계약을 production 계산과 분리해 먼저 고정한다.
/// Stage 3-B에서 `get_selection_rects_native`가 이 계획을 소비한다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SelectionPagePlan {
    Hinted(Vec<u32>),
    FullFallback(Vec<u32>),
}

/// 선택 사각형 조회가 가리키는 셀 컨테이너.
///
/// 기존 공개 API는 깊이 1 셀을 평면 좌표로 지정한다. 중첩 표는 같은 평면 좌표를
/// 공유할 수 있으므로 전체 path를 별도 variant로 보존한다(#4272).
#[derive(Clone, Copy)]
enum SelectionCellTarget<'a> {
    Flat {
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    },
    Path {
        parent_para_idx: usize,
        path: &'a [(usize, usize, usize)],
    },
}

impl SelectionCellTarget<'_> {
    fn parent_para_idx(self) -> usize {
        match self {
            Self::Flat {
                parent_para_idx, ..
            }
            | Self::Path {
                parent_para_idx, ..
            } => parent_para_idx,
        }
    }

    fn owns_path(
        self,
        parent: usize,
        actual: &[crate::renderer::layout::CellPathEntry],
        cpi: usize,
    ) -> bool {
        if self.parent_para_idx() != parent {
            return false;
        }
        match self {
            Self::Flat {
                control_idx,
                cell_idx,
                ..
            } => matches!(actual, [entry]
                if entry.control_index == control_idx && entry.cell_index == cell_idx && entry.cell_para_index == cpi),
            Self::Path { path, .. } => {
                actual.len() == path.len()
                    && actual
                        .iter()
                        .zip(path)
                        .enumerate()
                        .all(|(index, (entry, expected))| {
                            entry.control_index == expected.0
                                && entry.cell_index == expected.1
                                && entry.cell_para_index
                                    == if index + 1 == path.len() {
                                        cpi
                                    } else {
                                        expected.2
                                    }
                        })
            }
        }
    }
}

pub(crate) fn plan_selection_pages(
    host_pages: &[u32],
    start_page_hint: Option<u32>,
    end_page_hint: Option<u32>,
) -> SelectionPagePlan {
    let Some(start_page) = start_page_hint else {
        return SelectionPagePlan::FullFallback(host_pages.to_vec());
    };
    let Some(end_page) = end_page_hint else {
        return SelectionPagePlan::FullFallback(host_pages.to_vec());
    };

    if !host_pages.contains(&start_page) || !host_pages.contains(&end_page) {
        return SelectionPagePlan::FullFallback(host_pages.to_vec());
    }

    let range_start = start_page.min(end_page);
    let range_end = start_page.max(end_page);
    let candidates = host_pages
        .iter()
        .copied()
        .filter(|page| (range_start..=range_end).contains(page))
        .collect::<Vec<_>>();

    if candidates.is_empty() {
        SelectionPagePlan::FullFallback(host_pages.to_vec())
    } else {
        SelectionPagePlan::Hinted(candidates)
    }
}

// Keep the legacy JSON keys, order and precision at the public string boundary.
fn selection_rects_json(rects: Vec<NativeSelectionRect>) -> String {
    use std::fmt::Write;
    let mut json = String::from("[");
    for (index, rect) in rects.into_iter().enumerate() {
        if index != 0 {
            json.push(',');
        }
        let b = rect.bounds;
        write!(
            json,
            "{{\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}}",
            rect.page, b.x, b.y, b.width, b.height
        )
        .expect("writing to a String cannot fail");
    }
    json.push(']');
    json
}

impl DocumentCore {
    pub(crate) fn get_line_info_native(
        &self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let para = self.get_render_paragraph_ref(section_idx, para_idx)?;

        Self::compute_line_info(para, char_offset)
    }

    pub(crate) fn get_render_paragraph_ref(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<&Paragraph, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;

        if let Some(para) = section.paragraphs.get(para_idx) {
            return Ok(para);
        }

        let local_idx = para_idx
            .checked_sub(section.paragraphs.len())
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))?;

        self.pagination
            .get(section_idx)
            .and_then(|pagination| pagination.endnote_paragraphs.get(local_idx))
            .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", para_idx)))
    }

    fn render_paragraph_count_in_section(&self, section_idx: usize) -> usize {
        let body_count = self
            .document
            .sections
            .get(section_idx)
            .map(|section| section.paragraphs.len())
            .unwrap_or(0);
        let endnote_count = self
            .pagination
            .get(section_idx)
            .map(|pagination| pagination.endnote_paragraphs.len())
            .unwrap_or(0);
        body_count + endnote_count
    }

    /// 셀 내 문단의 줄 정보를 반환한다 (네이티브).
    pub(crate) fn get_line_info_in_cell_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .get_cell_paragraph_ref(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "셀 문단 참조 실패: sec={} ppi={} ci={} cei={} cpi={}",
                    section_idx, parent_para_idx, control_idx, cell_idx, cell_para_idx
                ))
            })?;

        Self::compute_line_info(para, char_offset)
    }

    /// 셀 경로가 가리키는 문단의 줄 정보를 반환한다 (표 안의 표 칸).
    ///
    /// 평면 [`Self::get_line_info_in_cell_native`] 는 바깥 칸 문단만 지목할 수 있다. 한 단계
    /// 경로(머리말·꼬리말 제외)는 평면 호출과 같다.
    pub fn get_line_info_in_cell_by_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path_json: &str,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let path = Self::parse_cell_path(path_json)?;
        if let [(control, cell, cell_para)] = path[..] {
            if !self.is_story_control(section_idx, parent_para_idx, control) {
                return self.get_line_info_in_cell_native(
                    section_idx,
                    parent_para_idx,
                    control,
                    cell,
                    cell_para,
                    char_offset,
                );
            }
        }
        let para = self.resolve_paragraph_by_path(section_idx, parent_para_idx, &path)?;
        Self::compute_line_info(para, char_offset)
    }

    /// 문단의 line_segs에서 charOffset이 속한 줄 정보를 계산한다 (JSON 반환).
    pub(crate) fn compute_line_info(
        para: &crate::model::paragraph::Paragraph,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let info = Self::compute_line_info_struct(para, char_offset)?;
        Ok(format!(
            "{{\"lineIndex\":{},\"lineCount\":{},\"charStart\":{},\"charEnd\":{}}}",
            info.line_index, info.line_count, info.char_start, info.char_end
        ))
    }

    /// 문단의 line_segs에서 charOffset이 속한 줄 정보를 구조체로 반환한다.
    pub(crate) fn compute_line_info_struct(
        para: &crate::model::paragraph::Paragraph,
        char_offset: usize,
    ) -> Result<LineInfoResult, HwpError> {
        let char_count = navigable_text_len(para);
        let line_segs = &para.line_segs;

        if line_segs.is_empty() {
            return Ok(LineInfoResult {
                line_index: 0,
                line_count: 1,
                char_start: 0,
                char_end: char_count,
            });
        }

        let line_char_starts = Self::build_line_char_starts(para);
        let line_count = line_char_starts.len();

        // charOffset이 속한 줄 찾기
        let mut line_index = 0;
        for i in 1..line_count {
            if char_offset >= line_char_starts[i] {
                line_index = i;
            } else {
                break;
            }
        }

        let char_start = line_char_starts[line_index];
        let raw_char_end = if line_index + 1 < line_count {
            line_char_starts[line_index + 1]
        } else {
            char_count
        };
        // 강제 줄바꿈(\n, 0x000A)이 줄 끝에 있으면 그 앞 위치를 char_end로 사용
        // (End 키가 다음 줄로 넘어가는 것을 방지)
        let char_end = if line_index + 1 < line_count && raw_char_end > char_start {
            let chars: Vec<char> = para.text.chars().collect();
            if raw_char_end > 0 && chars.get(raw_char_end - 1) == Some(&'\n') {
                raw_char_end - 1
            } else {
                raw_char_end
            }
        } else {
            raw_char_end
        };

        Ok(LineInfoResult {
            line_index,
            line_count,
            char_start,
            char_end,
        })
    }

    /// 문단의 line_segs에서 각 줄의 시작 char index 배열을 구한다.
    pub(crate) fn build_line_char_starts(para: &crate::model::paragraph::Paragraph) -> Vec<usize> {
        let char_offsets = &para.char_offsets;
        let mut starts: Vec<usize> = para
            .line_segs
            .iter()
            .map(|ls| {
                if ls.text_start == 0 {
                    0
                } else if char_offsets.is_empty() {
                    control_only_caret_utf16_to_char_idx(para, ls.text_start)
                } else {
                    utf16_pos_to_char_idx(char_offsets, ls.text_start)
                }
            })
            .collect();

        if char_offsets.is_empty() && starts.len() > 1 {
            let char_count = navigable_text_len(para);
            for i in 1..starts.len() {
                if starts[i] <= starts[i - 1] && starts[i - 1] < char_count {
                    starts[i] = starts[i - 1] + 1;
                }
            }
        }

        starts
    }

    /// 특정 줄의 문자 범위(charStart, charEnd)를 반환한다.
    pub(crate) fn get_line_char_range(
        para: &crate::model::paragraph::Paragraph,
        line_index: usize,
    ) -> (usize, usize) {
        let char_count = navigable_text_len(para);
        if para.line_segs.is_empty() {
            return (0, char_count);
        }
        let starts = Self::build_line_char_starts(para);
        let line_count = starts.len();
        if line_index >= line_count {
            return (char_count, char_count);
        }
        let char_start = starts[line_index];
        let char_end = if line_index + 1 < line_count {
            starts[line_index + 1]
        } else {
            char_count
        };
        (char_start, char_end)
    }

    /// 문서에 저장된 캐럿 위치를 반환한다 (네이티브).
    pub(crate) fn get_caret_position_native(&self) -> Result<String, HwpError> {
        let props = &self.document.doc_properties;
        let section_idx = props.caret_list_id as usize;
        let para_idx = props.caret_para_id as usize;
        let caret_utf16 = props.caret_char_pos;

        // 범위 검증
        let section = match self.document.sections.get(section_idx) {
            Some(s) => s,
            None => {
                // 범위 초과 시 문서 시작 반환
                return Ok("{\"sectionIndex\":0,\"paragraphIndex\":0,\"charOffset\":0}".to_string());
            }
        };

        let para = match section.paragraphs.get(para_idx) {
            Some(p) => p,
            None => {
                return Ok("{\"sectionIndex\":0,\"paragraphIndex\":0,\"charOffset\":0}".to_string());
            }
        };

        // UTF-16 → char index 변환
        let char_offset = if caret_utf16 == 0 {
            0
        } else if para.char_offsets.is_empty() {
            control_only_caret_utf16_to_char_idx(para, caret_utf16)
        } else {
            utf16_pos_to_char_idx(&para.char_offsets, caret_utf16)
        };

        // char_offset이 문단 길이를 초과하지 않도록
        let safe_offset = char_offset.min(navigable_text_len(para));

        Ok(format!(
            "{{\"sectionIndex\":{},\"paragraphIndex\":{},\"charOffset\":{}}}",
            section_idx, para_idx, safe_offset
        ))
    }

    /// 표의 행/열/셀 수를 반환한다 (네이티브).
    pub(crate) fn move_vertical_native(
        &self,
        sec: usize,
        para: usize,
        char_offset: usize,
        delta: i32,
        preferred_x: f64,
        cell_ctx: Option<(usize, usize, usize, usize)>,
    ) -> Result<String, HwpError> {
        // ═══ PHASE 1: preferredX 결정 ═══
        let actual_px = if preferred_x < 0.0 {
            match self.get_cursor_rect_values(sec, para, char_offset, cell_ctx) {
                Ok((_, x, _, _)) => x,
                Err(_) => 0.0,
            }
        } else {
            preferred_x
        };

        // ═══ PHASE 2: 현재 줄 정보 + 목표 줄 결정 ═══
        let current_para = self.resolve_paragraph(sec, para, cell_ctx)?;
        let line_info =
            Self::compute_line_info_struct(current_para, char_offset).unwrap_or(LineInfoResult {
                line_index: 0,
                line_count: 1,
                char_start: 0,
                char_end: navigable_text_len(current_para),
            });
        let target_line = line_info.line_index as i32 + delta;

        // ═══ PHASE 3: 목표 위치 결정 ═══
        // 결과: (sec, para, char_offset, cell_ctx)
        let new_pos: (usize, usize, usize, Option<(usize, usize, usize, usize)>);
        let mut rect_override: Option<(u32, f64, f64, f64)> = None;

        if target_line >= 0 && (target_line as usize) < line_info.line_count {
            // CASE A: 같은 문단 내 다른 줄
            // PartialParagraph로 같은 문단이 두 칼럼에 걸칠 수 있으므로
            // 현재 줄과 목표 줄의 칼럼이 다르면 preferredX를 변환한다.
            let px_for_target = if cell_ctx.is_none() {
                let cur_col = self.find_column_for_line(sec, para, line_info.line_index);
                let tgt_col = self.find_column_for_line(sec, para, target_line as usize);
                match (cur_col, tgt_col) {
                    (Some((fc, fx, _)), Some((tc, tx, _))) if fc != tc => {
                        let relative_x = actual_px - fx;
                        tx + relative_x
                    }
                    _ => actual_px,
                }
            } else {
                actual_px
            };
            let target_range = Self::get_line_char_range(current_para, target_line as usize);
            let hit = self.find_cursor_hit_at_x_on_line(
                sec,
                para,
                cell_ctx,
                target_range,
                px_for_target,
            )?;
            rect_override = hit.rect;
            new_pos = (sec, para, hit.offset, cell_ctx);
        } else if cell_ctx.is_some() {
            // CASE C: 셀 내부 경계
            new_pos = self.handle_cell_boundary(
                sec,
                para,
                char_offset,
                delta,
                actual_px,
                cell_ctx.unwrap(),
            )?;
        } else {
            // CASE B: 본문 문단/구역 경계
            new_pos = self.handle_body_boundary(sec, para, delta, actual_px)?;
        }

        // ═══ PHASE 4: 최종 커서 좌표 계산 + 결과 포맷 ═══
        Ok(self.format_vertical_move(new_pos, rect_override, actual_px))
    }

    /// 수직 이동 결과(평면 위치)를 `MoveVerticalResult` JSON 으로 만든다.
    /// 경로 기반 이동이 본문 탈출을 평면 경로에 맡길 때도 같은 형식을 쓴다.
    pub(crate) fn format_vertical_move(
        &self,
        new_pos: (usize, usize, usize, Option<(usize, usize, usize, usize)>),
        rect_override: Option<(u32, f64, f64, f64)>,
        actual_px: f64,
    ) -> String {
        let (rect_valid, page_idx, fx, fy, fh) = if let Some((p, x, y, h)) = rect_override {
            (true, p, x, y, h)
        } else {
            match self.get_cursor_rect_values(new_pos.0, new_pos.1, new_pos.2, new_pos.3) {
                Ok((p, x, y, h)) => (true, p, x, y, h),
                Err(_) => (false, 0, 0.0, 0.0, 16.0),
            }
        };

        // JSON 직렬화
        let pos_json = if let Some((ppi, ci, cei, cpi)) = new_pos.3 {
            // 글상자 여부: cell_index==0이고 컨트롤이 Shape
            let is_tb = cei == 0
                && self
                    .document
                    .sections
                    .get(new_pos.0)
                    .and_then(|s| s.paragraphs.get(ppi))
                    .and_then(|p| p.controls.get(ci))
                    .map(|c| matches!(c, Control::Shape(_)))
                    .unwrap_or(false);
            let tb_str = if is_tb { ",\"isTextBox\":true" } else { "" };
            format!(
                "\"sectionIndex\":{},\"paragraphIndex\":{},\"charOffset\":{},\"parentParaIndex\":{},\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}{}",
                new_pos.0, new_pos.1, new_pos.2, ppi, ci, cei, cpi, tb_str
            )
        } else {
            format!(
                "\"sectionIndex\":{},\"paragraphIndex\":{},\"charOffset\":{}",
                new_pos.0, new_pos.1, new_pos.2
            )
        };

        let rect_valid_str = if rect_valid {
            ""
        } else {
            ",\"rectValid\":false"
        };
        format!(
            "{{{},\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"height\":{:.1},\"preferredX\":{:.1}{}}}",
            pos_json, page_idx, fx, fy, fh, actual_px, rect_valid_str
        )
    }

    pub(crate) fn get_cursor_rect_on_line_native(
        &self,
        sec: usize,
        para: usize,
        line_index: usize,
        at_end: bool,
        cell_ctx: Option<(usize, usize, usize, usize)>,
    ) -> Result<String, HwpError> {
        let current_para = self.resolve_paragraph(sec, para, cell_ctx)?;
        let line_count = Self::build_line_char_starts(current_para).len().max(1);
        let target_line = line_index.min(line_count - 1);
        let target_range = Self::get_line_char_range(current_para, target_line);
        let preferred_x = if at_end { 1.0e12 } else { -1.0e12 };
        let hit =
            self.find_cursor_hit_at_x_on_line(sec, para, cell_ctx, target_range, preferred_x)?;

        let (page_idx, x, y, height) = if let Some((p, x, y, h)) = hit.rect {
            (p, x, y, h)
        } else {
            let fallback_offset = if at_end {
                target_range.1
            } else {
                target_range.0
            };
            self.get_cursor_rect_values(sec, para, fallback_offset, cell_ctx)?
        };

        Ok(format!(
            "{{\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"height\":{:.1}}}",
            page_idx, x, y, height
        ))
    }

    /// [`Self::get_cursor_rect_on_line_native`] 의 셀 경로판 (표 안의 표 칸).
    ///
    /// 줄 경계 자리는 앞 줄 끝과 다음 줄 처음을 함께 뜻하므로, 자리만 받는
    /// `getCursorRectByPath` 로는 Home(다음 줄 처음)을 그릴 수 없다. 평면판처럼 그 줄의
    /// 글 조각에서 맨 앞(맨 끝) 캐럿을 고르되, 렌더 노드는 전체 경로로 맞춘다.
    /// 한 단계 경로(머리말·꼬리말 제외)는 평면 호출과 같다.
    pub fn get_cursor_rect_on_line_by_path_native(
        &self,
        sec: usize,
        parent_para_idx: usize,
        path_json: &str,
        line_index: usize,
        at_end: bool,
    ) -> Result<String, HwpError> {
        let path = Self::parse_cell_path(path_json)?;
        if let [(control, cell, cell_para)] = path[..] {
            if !self.is_story_control(sec, parent_para_idx, control) {
                return self.get_cursor_rect_on_line_native(
                    sec,
                    parent_para_idx,
                    line_index,
                    at_end,
                    Some((parent_para_idx, control, cell, cell_para)),
                );
            }
        }
        let current_para = self.resolve_paragraph_by_path(sec, parent_para_idx, &path)?;
        let line_count = Self::build_line_char_starts(current_para).len().max(1);
        let target_line = line_index.min(line_count - 1);
        let target_range = Self::get_line_char_range(current_para, target_line);
        let preferred_x = if at_end { 1.0e12 } else { -1.0e12 };
        let (control, cell, cell_para) = path[0];
        let hit = self.find_cursor_hit_at_x_on_line_in(
            sec,
            parent_para_idx,
            Some((parent_para_idx, control, cell, cell_para)),
            Some(&path),
            target_range,
            preferred_x,
        )?;

        let (page_idx, x, y, height) = if let Some((p, x, y, h)) = hit.rect {
            (p, x, y, h)
        } else {
            let fallback_offset = if at_end {
                target_range.1
            } else {
                target_range.0
            };
            let json = self.get_cursor_rect_by_path_native(
                sec,
                parent_para_idx,
                path_json,
                fallback_offset,
            )?;
            use super::super::helpers::json_f64;
            (
                json_f64(&json, "pageIndex").unwrap_or(0.0) as u32,
                json_f64(&json, "x").unwrap_or(0.0),
                json_f64(&json, "y").unwrap_or(0.0),
                json_f64(&json, "height").unwrap_or(0.0),
            )
        };

        Ok(format!(
            "{{\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"height\":{:.1}}}",
            page_idx, x, y, height
        ))
    }

    /// 문단 참조를 얻는다 (본문/셀 통합).
    /// 오버플로우 타겟 글상자인 경우 소스의 오버플로우 문단으로 리디렉트한다.
    pub(crate) fn resolve_paragraph(
        &self,
        sec: usize,
        para: usize,
        cell_ctx: Option<(usize, usize, usize, usize)>,
    ) -> Result<&Paragraph, HwpError> {
        if let Some((ppi, ci, cei, cpi)) = cell_ctx {
            // 글상자(cei==0)이면 오버플로우 타겟인지 확인
            if cei == 0 {
                if let Some(p) = self.resolve_overflow_paragraph(sec, ppi, ci, cpi) {
                    return Ok(p);
                }
            }
            self.get_cell_paragraph_ref(sec, ppi, ci, cei, cpi)
                .ok_or_else(|| {
                    HwpError::RenderError(format!(
                        "셀 문단 참조 실패: sec={} ppi={} ci={} cei={} cpi={}",
                        sec, ppi, ci, cei, cpi
                    ))
                })
        } else {
            self.get_render_paragraph_ref(sec, para)
        }
    }

    /// 오버플로우 타겟 글상자의 문단을 소스의 오버플로우 문단으로 리디렉트한다.
    fn resolve_overflow_paragraph(
        &self,
        sec: usize,
        ppi: usize,
        ci: usize,
        cpi: usize,
    ) -> Option<&Paragraph> {
        let overflow_links = self.get_overflow_links(sec);
        let link = overflow_links
            .iter()
            .find(|l| l.target_parent_para == ppi && l.target_ctrl_idx == ci)?;
        let section = self.document.sections.get(sec)?;
        let src_para = section.paragraphs.get(link.source_parent_para)?;
        if let Control::Shape(s) = src_para.controls.get(link.source_ctrl_idx)? {
            let src_tb = get_textbox_from_shape(s)?;
            src_tb.paragraphs.get(link.overflow_start + cpi)
        } else {
            None
        }
    }

    /// 오버플로우 타겟 글상자의 유효 문단 수를 반환한다.
    fn overflow_para_count(&self, sec: usize, ppi: usize, ci: usize) -> Option<usize> {
        let overflow_links = self.get_overflow_links(sec);
        let link = overflow_links
            .iter()
            .find(|l| l.target_parent_para == ppi && l.target_ctrl_idx == ci)?;
        let section = self.document.sections.get(sec)?;
        let src_para = section.paragraphs.get(link.source_parent_para)?;
        if let Control::Shape(s) = src_para.controls.get(link.source_ctrl_idx)? {
            let src_tb = get_textbox_from_shape(s)?;
            Some(src_tb.paragraphs.len() - link.overflow_start)
        } else {
            None
        }
    }

    /// 오버플로우 소스 글상자의 렌더 문단 수(overflow_start)를 반환한다.
    fn source_rendered_para_count(&self, sec: usize, ppi: usize, ci: usize) -> Option<usize> {
        let overflow_links = self.get_overflow_links(sec);
        let link = overflow_links
            .iter()
            .find(|l| l.source_parent_para == ppi && l.source_ctrl_idx == ci)?;
        Some(link.overflow_start)
    }

    /// JSON 문자열에서 CellPathEntry 배열을 파싱한다.
    ///
    /// 셀 문단을 가리키는 경로이므로 모든 단계에 `controlIndex`·`cellIndex`·`cellParaIndex`가
    /// 필요하다.
    pub(crate) fn parse_cell_path(path_json: &str) -> Result<Vec<(usize, usize, usize)>, HwpError> {
        Self::parse_path_entries(path_json, false)
    }

    /// 표 자체를 가리키는 경로를 파싱한다 (`getTableDimensionsByPath` 등).
    ///
    /// 마지막 단계는 표 컨트롤만 정하므로 `controlIndex`만 필수다. 그 단계의
    /// `cellIndex`·`cellParaIndex`는 어떤 칸도 고르지 않아 생략할 수 있고, 주어져도 쓰지
    /// 않는다(생략하면 0). 앞 단계는 바깥 칸 문단을 지나야 하므로 세 필드가 모두 필요하다.
    pub fn parse_table_path(path_json: &str) -> Result<Vec<(usize, usize, usize)>, HwpError> {
        Self::parse_path_entries(path_json, true)
    }

    fn parse_path_entries(
        path_json: &str,
        last_step_is_table: bool,
    ) -> Result<Vec<(usize, usize, usize)>, HwpError> {
        use super::super::helpers::{json_usize, json_usize_opt};

        // 경량 JSON 파서: [{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]
        let trimmed = path_json.trim();
        if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
            return Err(HwpError::RenderError(
                "cellPath JSON은 배열이어야 합니다".to_string(),
            ));
        }
        let inner = &trimmed[1..trimmed.len() - 1];
        if inner.trim().is_empty() {
            return Ok(Vec::new());
        }

        // 중괄호 기준으로 각 엔트리 분리
        let mut entry_strs = Vec::new();
        let mut depth = 0;
        let mut start = 0;
        for (i, ch) in inner.char_indices() {
            match ch {
                '{' => {
                    if depth == 0 {
                        start = i;
                    }
                    depth += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        entry_strs.push(&inner[start..=i]);
                    }
                }
                _ => {}
            }
        }

        let last = entry_strs.len().saturating_sub(1);
        let mut entries = Vec::with_capacity(entry_strs.len());
        for (i, entry_str) in entry_strs.into_iter().enumerate() {
            let ci = json_usize(entry_str, "controlIndex")?;
            let (cei, cpi) = if last_step_is_table && i == last {
                (
                    json_usize_opt(entry_str, "cellIndex")?.unwrap_or(0),
                    json_usize_opt(entry_str, "cellParaIndex")?.unwrap_or(0),
                )
            } else {
                (
                    json_usize(entry_str, "cellIndex")?,
                    json_usize(entry_str, "cellParaIndex")?,
                )
            };
            entries.push((ci, cei, cpi));
        }
        Ok(entries)
    }

    /// 경로 기반으로 표를 탐색한다.
    /// path: [(control_index, cell_index, cell_para_index), ...]
    /// 마지막 엔트리의 control_index로 도달한 표를 반환.
    pub(crate) fn resolve_table_by_path<'a>(
        &'a self,
        sec: usize,
        parent_para: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&'a crate::model::table::Table, HwpError> {
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }

        let mut para = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec)))?
            .paragraphs
            .get(parent_para)
            .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", parent_para)))?;

        for (i, &(ctrl_idx, cell_idx, cell_para_idx)) in path.iter().enumerate() {
            // [Task #919] 경로 항목이 Shape (글상자) 인 경우 글상자 안 paragraphs 로 traverse.
            // 글상자 cellPath 첫 항목: control_index=글상자, cell_index=0, cell_para_index=글상자 안 paragraph.
            // 마지막 path 항목은 반드시 Table (실제 표).
            let ctrl = para.controls.get(ctrl_idx).ok_or_else(|| {
                HwpError::RenderError(format!("경로[{}]: controls[{}] 범위 초과", i, ctrl_idx))
            })?;

            // 마지막 항목은 Table 이어야 함
            if i == path.len() - 1 {
                return match ctrl {
                    Control::Table(t) => Ok(t),
                    _ => Err(HwpError::RenderError(format!(
                        "경로[{}]: controls[{}]가 표가 아닙니다",
                        i, ctrl_idx
                    ))),
                };
            }

            // 중간 항목: Table 또는 Shape(글상자)
            match ctrl {
                Control::Table(table) => {
                    let paragraphs = table_step_paragraphs(table, i, cell_idx)?;
                    para = paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 셀문단 {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            paragraphs.len()
                        ))
                    })?;
                }
                Control::Shape(shape) => {
                    let inner_paras = super::super::helpers::get_textbox_at(shape, cell_idx)
                        .map(|textbox| &textbox.paragraphs);
                    let inner = inner_paras.ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: controls[{}] Shape 에 텍스트박스가 없습니다",
                            i, ctrl_idx
                        ))
                    })?;
                    para = inner.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 글상자 안 paragraph {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            inner.len()
                        ))
                    })?;
                }
                Control::Picture(pic) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    let caption = pic.caption.as_ref().ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: controls[{}] 그림에 캡션이 없습니다",
                            i, ctrl_idx
                        ))
                    })?;
                    para = caption.paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션 paragraph {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            caption.paragraphs.len()
                        ))
                    })?;
                }
                Control::Header(_) | Control::Footer(_) => {
                    para = header_footer_step(ctrl, i, cell_idx, cell_para_idx)?;
                }
                Control::Footnote(_) | Control::Endnote(_) => {
                    para = note_step(ctrl, i, cell_idx, cell_para_idx)?;
                }
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "경로[{}]: controls[{}]가 표/글상자/그림 캡션이 아닙니다",
                        i, ctrl_idx
                    )));
                }
            }
        }

        unreachable!()
    }

    /// 경로 기반으로 셀을 탐색한다 (마지막 엔트리의 cell_index).
    pub(crate) fn resolve_cell_by_path<'a>(
        &'a self,
        sec: usize,
        parent_para: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&'a crate::model::table::Cell, HwpError> {
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }

        let last = path.last().unwrap();
        let table = self.resolve_table_by_path(sec, parent_para, path)?;
        table.cells.get(last.1).ok_or_else(|| {
            HwpError::RenderError(format!(
                "셀 {} 범위 초과 (총 {}개)",
                last.1,
                table.cells.len()
            ))
        })
    }

    /// 경로 기반으로 셀/글상자 내 문단을 탐색한다 (표와 글상자 모두 지원).
    pub(crate) fn resolve_paragraph_by_path<'a>(
        &'a self,
        sec: usize,
        parent_para: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&'a Paragraph, HwpError> {
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }

        let mut para = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec)))?
            .paragraphs
            .get(parent_para)
            .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", parent_para)))?;

        for (i, &(ctrl_idx, cell_idx, cell_para_idx)) in path.iter().enumerate() {
            let next_para = match para.controls.get(ctrl_idx) {
                Some(Control::Table(table)) => {
                    let paragraphs = table_step_paragraphs(table, i, cell_idx)?;
                    paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 셀문단 {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            paragraphs.len()
                        ))
                    })?
                }
                Some(Control::SectionDef(_)) if i == 0 => {
                    let masters = &self.document.sections[sec].section_def.master_pages;
                    (masters
                        .get(cell_idx)
                        .and_then(|own| own.paragraphs.get(cell_para_idx)))
                    .ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[0]: 바탕쪽 {cell_idx}의 문단 {cell_para_idx}이 없습니다"
                        ))
                    })?
                }
                // 셀 65534는 그 도형의 캡션이다(가변 경로 해석기와 같은 꼴).
                Some(Control::Shape(shape))
                    if cell_idx == crate::document_core::TABLE_CAPTION_CELL_SENTINEL =>
                {
                    shape_caption_step(shape, i)?
                        .get(cell_para_idx)
                        .ok_or_else(|| {
                            HwpError::RenderError(format!(
                                "경로[{}]: 도형 캡션문단 {} 범위 초과",
                                i, cell_para_idx
                            ))
                        })?
                }
                Some(Control::Shape(shape)) => {
                    let text_box = super::super::helpers::get_textbox_at(shape, cell_idx)
                        .ok_or_else(|| {
                            HwpError::RenderError(format!(
                                "경로[{}]: controls[{}]가 텍스트 글상자가 아닙니다",
                                i, ctrl_idx
                            ))
                        })?;
                    text_box.paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 글상자문단 {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            text_box.paragraphs.len()
                        ))
                    })?
                }
                Some(Control::Picture(pic)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    let caption = pic.caption.as_ref().ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: controls[{}] 그림에 캡션이 없습니다",
                            i, ctrl_idx
                        ))
                    })?;
                    caption.paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션문단 {} 범위 초과 (총 {}개)",
                            i,
                            cell_para_idx,
                            caption.paragraphs.len()
                        ))
                    })?
                }
                Some(ctrl @ (Control::Header(_) | Control::Footer(_))) => {
                    header_footer_step(ctrl, i, cell_idx, cell_para_idx)?
                }
                Some(ctrl @ (Control::Footnote(_) | Control::Endnote(_))) => {
                    note_step(ctrl, i, cell_idx, cell_para_idx)?
                }
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "경로[{}]: controls[{}]가 표/글상자/그림 캡션이 아닙니다",
                        i, ctrl_idx
                    )))
                }
            };

            para = next_para;
        }

        Ok(para)
    }

    /// [Task #1161] 컨트롤 복사/조회용으로 본문 또는 셀 경로의 문단을 통일 반환한다.
    ///
    /// `cell_path` 가 비어 있으면 본문 `sections[sec].paragraphs[para]` 를,
    /// 아니면 `resolve_paragraph_by_path` 로 셀/글상자 안 문단을 반환한다.
    /// 클립보드 native(copy/export/image) 들이 동일한 컨트롤 접근 진입점을
    /// 공유하도록 일원화한다.
    pub(crate) fn resolve_control_para<'a>(
        &'a self,
        sec: usize,
        para: usize,
        cell_path: &[(usize, usize, usize)],
    ) -> Result<&'a Paragraph, HwpError> {
        if cell_path.is_empty() {
            self.document
                .sections
                .get(sec)
                .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec)))?
                .paragraphs
                .get(para)
                .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", para)))
        } else {
            self.resolve_paragraph_by_path(sec, para, cell_path)
        }
    }

    /// 경로가 가리키는 컨테이너(표 셀/글상자)의 문단 수를 반환한다.
    pub(crate) fn resolve_container_para_count_by_path(
        &self,
        sec: usize,
        parent_para: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<usize, HwpError> {
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }

        let mut para = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec)))?
            .paragraphs
            .get(parent_para)
            .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", parent_para)))?;

        // 중간 경로 탐색 (마지막 엔트리 제외)
        for (i, &(ctrl_idx, cell_idx, cell_para_idx)) in path[..path.len() - 1].iter().enumerate() {
            let next_para = match para.controls.get(ctrl_idx) {
                Some(Control::Table(table)) => table_step_paragraphs(table, i, cell_idx)?
                    .get(cell_para_idx)
                    .ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 셀문단 {} 범위 초과",
                            i, cell_para_idx
                        ))
                    })?,
                Some(Control::Shape(shape))
                    if cell_idx == crate::document_core::TABLE_CAPTION_CELL_SENTINEL =>
                {
                    shape_caption_step(shape, i)?
                        .get(cell_para_idx)
                        .ok_or_else(|| {
                            HwpError::RenderError(format!(
                                "경로[{}]: 도형 캡션문단 {} 범위 초과",
                                i, cell_para_idx
                            ))
                        })?
                }
                Some(Control::Shape(shape)) => {
                    let text_box = super::super::helpers::get_textbox_at(shape, cell_idx)
                        .ok_or_else(|| {
                            HwpError::RenderError(format!("경로[{}]: 글상자가 아닙니다", i))
                        })?;
                    text_box.paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 글상자문단 {} 범위 초과",
                            i, cell_para_idx
                        ))
                    })?
                }
                Some(Control::Picture(pic)) => {
                    if cell_idx != 0 {
                        return Err(HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션의 cell_index는 0이어야 합니다 ({})",
                            i, cell_idx
                        )));
                    }
                    let caption = pic.caption.as_ref().ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: controls[{}] 그림에 캡션이 없습니다",
                            i, ctrl_idx
                        ))
                    })?;
                    caption.paragraphs.get(cell_para_idx).ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "경로[{}]: 그림 캡션문단 {} 범위 초과",
                            i, cell_para_idx
                        ))
                    })?
                }
                Some(ctrl @ (Control::Header(_) | Control::Footer(_))) => {
                    header_footer_step(ctrl, i, cell_idx, cell_para_idx)?
                }
                Some(ctrl @ (Control::Footnote(_) | Control::Endnote(_))) => {
                    note_step(ctrl, i, cell_idx, cell_para_idx)?
                }
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "경로[{}]: controls[{}]가 표/글상자/그림 캡션이 아닙니다",
                        i, ctrl_idx
                    )))
                }
            };
            para = next_para;
        }

        // 마지막 엔트리: 컨테이너의 문단 수 반환
        let last = path.last().unwrap();
        match para.controls.get(last.0) {
            Some(Control::Table(table)) => {
                Ok(table_step_paragraphs(table, path.len() - 1, last.1)?.len())
            }
            Some(Control::Shape(shape))
                if last.1 == crate::document_core::TABLE_CAPTION_CELL_SENTINEL =>
            {
                Ok(shape_caption_step(shape, path.len() - 1)?.len())
            }
            Some(Control::Shape(shape)) => {
                let text_box = super::super::helpers::get_textbox_at(shape, last.1)
                    .ok_or_else(|| HwpError::RenderError("글상자가 아닙니다".to_string()))?;
                Ok(text_box.paragraphs.len())
            }
            Some(Control::Picture(pic)) => {
                if last.1 != 0 {
                    return Err(HwpError::RenderError(format!(
                        "그림 캡션의 cell_index는 0이어야 합니다 ({})",
                        last.1
                    )));
                }
                let caption = pic
                    .caption
                    .as_ref()
                    .ok_or_else(|| HwpError::RenderError("그림에 캡션이 없습니다".to_string()))?;
                Ok(caption.paragraphs.len())
            }
            Some(ctrl @ (Control::Header(_) | Control::Footer(_))) if last.1 == 0 => Ok(ctrl
                .header_footer_paragraphs()
                .map_or(0, |paragraphs| paragraphs.len())),
            Some(ctrl @ (Control::Footnote(_) | Control::Endnote(_))) => {
                Ok(note_paragraphs(ctrl, path.len() - 1, last.1)?.len())
            }
            _ => Err(HwpError::RenderError(format!(
                "controls[{}]가 표/글상자/그림 캡션이 아닙니다",
                last.0
            ))),
        }
    }

    /// 커서 좌표를 (pageIndex, x, y, height) 튜플로 반환한다 (본문/셀 통합).
    pub(crate) fn get_cursor_rect_values(
        &self,
        sec: usize,
        para: usize,
        char_offset: usize,
        cell_ctx: Option<(usize, usize, usize, usize)>,
    ) -> Result<(u32, f64, f64, f64), HwpError> {
        let json = if let Some((ppi, ci, cei, cpi)) = cell_ctx {
            self.get_cursor_rect_in_cell_native(sec, ppi, ci, cei, cpi, char_offset)?
        } else {
            self.get_cursor_rect_native(sec, para, char_offset)?
        };
        use super::super::helpers::json_f64;
        let page_idx = json_f64(&json, "pageIndex").unwrap_or(0.0) as u32;
        let x = json_f64(&json, "x").unwrap_or(0.0);
        let y = json_f64(&json, "y").unwrap_or(0.0);
        let height = json_f64(&json, "height").unwrap_or(0.0);
        Ok((page_idx, x, y, height))
    }

    /// 렌더 트리에서 특정 줄(char_range)의 TextRun/ImageNode를 찾아 preferredX에 가장 가까운 커서 위치를 반환한다.
    pub(crate) fn find_cursor_hit_at_x_on_line(
        &self,
        sec: usize,
        para: usize,
        cell_ctx: Option<(usize, usize, usize, usize)>,
        char_range: (usize, usize),
        preferred_x: f64,
    ) -> Result<LineCursorHit, HwpError> {
        self.find_cursor_hit_at_x_on_line_in(sec, para, cell_ctx, None, char_range, preferred_x)
    }

    /// [`Self::find_cursor_hit_at_x_on_line`] 에 셀 경로를 더한 판. `cell_path` 가 있으면
    /// 문단은 그 경로로 찾고, 렌더 노드는 전체 경로가 같은 것만 고른다(표 안의 표 칸).
    /// 이때 `cell_ctx` 는 쪽을 찾는 바깥 칸(경로 첫 단계)이다.
    fn find_cursor_hit_at_x_on_line_in(
        &self,
        sec: usize,
        para: usize,
        cell_ctx: Option<(usize, usize, usize, usize)>,
        cell_path: Option<&[(usize, usize, usize)]>,
        char_range: (usize, usize),
        preferred_x: f64,
    ) -> Result<LineCursorHit, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        // 해당 문단이 포함된 페이지의 렌더 트리 빌드
        let pages = if let Some((ppi, _, _, _)) = cell_ctx {
            self.find_pages_for_paragraph(sec, ppi)?
        } else {
            self.find_pages_for_paragraph(sec, para)?
        };

        struct RunMatch {
            char_start: usize,
            char_count: usize,
            char_positions: Vec<f64>,
            bbox_x: f64,
            bbox_y: f64,
            bbox_h: f64,
        }

        #[derive(Clone, Copy)]
        struct PositionCandidate {
            offset: usize,
            page_index: u32,
            x: f64,
            y: f64,
            height: f64,
        }

        fn node_matches_context(
            node_sec: Option<usize>,
            node_para: Option<usize>,
            node_cell_ctx: Option<&crate::renderer::layout::CellContext>,
            sec: usize,
            para: usize,
            cell_ctx: Option<(usize, usize, usize, usize)>,
            cell_path: Option<&[(usize, usize, usize)]>,
        ) -> bool {
            if let (Some((ppi, ..)), Some(path)) = (cell_ctx, cell_path) {
                let cpi = path.last().map_or(0, |entry| entry.2);
                node_sec == Some(sec)
                    && node_cell_ctx.is_some_and(|ctx| path_cell_ctx_matches(ctx, ppi, path, cpi))
            } else if let Some((ppi, ci, cei, cpi)) = cell_ctx {
                node_sec == Some(sec)
                    && node_cell_ctx.as_ref().map_or(false, |ctx| {
                        ctx.parent_para_index == ppi
                            && ctx.path[0].control_index == ci
                            && ctx.path[0].cell_index == cei
                            && ctx.path[0].cell_para_index == cpi
                    })
            } else {
                node_sec == Some(sec) && node_para == Some(para) && node_cell_ctx.is_none()
            }
        }

        fn inline_image_caret_metrics(y: f64, h: f64) -> (f64, f64) {
            let fallback_h = 12.0;
            let baseline = h * 0.85;
            let ascent = fallback_h * 0.8;
            (y + (baseline - ascent).max(0.0), fallback_h)
        }

        fn collect_matching_runs(
            node: &RenderNode,
            sec: usize,
            para: usize,
            cell_ctx: Option<(usize, usize, usize, usize)>,
            cell_path: Option<&[(usize, usize, usize)]>,
            char_range: (usize, usize),
            result: &mut Vec<RunMatch>,
        ) {
            if let RenderNodeType::TextRun(ref tr) = node.node_type {
                let matches = node_matches_context(
                    tr.section_index,
                    tr.para_index,
                    tr.cell_context.as_ref(),
                    sec,
                    para,
                    cell_ctx,
                    cell_path,
                );
                // 번호/글머리표 TextRun (char_start: None)은 건너뛴다
                if let (true, Some(cs)) = (matches, tr.char_start) {
                    let cc = tr.logical_char_count();
                    // 이 run이 목표 줄의 char_range에 겹치는지 확인
                    if cs < char_range.1 && cs + cc > char_range.0 {
                        let positions = cursor_positions_for_render_run(tr, node.bbox.width);
                        result.push(RunMatch {
                            char_start: cs,
                            char_count: cc,
                            char_positions: positions,
                            bbox_x: node.bbox.x,
                            bbox_y: node.bbox.y,
                            bbox_h: node.bbox.height,
                        });
                    }
                }
            }
            for child in &node.children {
                collect_matching_runs(child, sec, para, cell_ctx, cell_path, char_range, result);
            }
        }

        fn collect_image_candidates(
            node: &RenderNode,
            sec: usize,
            para: usize,
            cell_ctx: Option<(usize, usize, usize, usize)>,
            cell_path: Option<&[(usize, usize, usize)]>,
            char_range: (usize, usize),
            control_positions: &[usize],
            caret_inline_controls: &[bool],
            page_index: u32,
            result: &mut Vec<PositionCandidate>,
        ) {
            if let RenderNodeType::Image(ref img) = node.node_type {
                let matches = node_matches_context(
                    img.section_index,
                    img.para_index,
                    img.cell_context.as_ref(),
                    sec,
                    para,
                    cell_ctx,
                    cell_path,
                );
                if matches {
                    if let Some(ci) = img.control_index {
                        if caret_inline_controls.get(ci).copied() != Some(true) {
                            return;
                        }
                        if let Some(pos) = control_positions.get(ci).copied() {
                            if pos >= char_range.0 && pos <= char_range.1 {
                                let (caret_y, caret_h) =
                                    inline_image_caret_metrics(node.bbox.y, node.bbox.height);
                                result.push(PositionCandidate {
                                    offset: pos,
                                    page_index,
                                    x: node.bbox.x,
                                    y: caret_y,
                                    height: caret_h,
                                });
                            }
                            let after = pos + 1;
                            if after >= char_range.0 && after <= char_range.1 {
                                let (caret_y, caret_h) =
                                    inline_image_caret_metrics(node.bbox.y, node.bbox.height);
                                result.push(PositionCandidate {
                                    offset: after,
                                    page_index,
                                    x: node.bbox.x + node.bbox.width,
                                    y: caret_y,
                                    height: caret_h,
                                });
                            }
                        }
                    }
                }
            }
            for child in &node.children {
                collect_image_candidates(
                    child,
                    sec,
                    para,
                    cell_ctx,
                    cell_path,
                    char_range,
                    control_positions,
                    caret_inline_controls,
                    page_index,
                    result,
                );
            }
        }

        let resolved = match cell_path {
            Some(path) => self.resolve_paragraph_by_path(sec, para, path),
            None => self.resolve_paragraph(sec, para, cell_ctx),
        };
        let (control_positions, caret_inline_controls) = resolved
            .map(|para| {
                (
                    find_logical_control_positions(para),
                    para.controls
                        .iter()
                        .map(is_treat_as_char_object_control)
                        .collect::<Vec<_>>(),
                )
            })
            .unwrap_or_default();

        // 페이지 순회하며 매칭 run 수집
        for &page_num in &pages {
            let tree = self.build_page_tree(page_num)?;
            let mut runs = Vec::new();
            collect_matching_runs(
                &tree.root, sec, para, cell_ctx, cell_path, char_range, &mut runs,
            );
            let mut candidates = Vec::new();
            collect_image_candidates(
                &tree.root,
                sec,
                para,
                cell_ctx,
                cell_path,
                char_range,
                &control_positions,
                &caret_inline_controls,
                page_num,
                &mut candidates,
            );

            if !runs.is_empty() {
                // preferredX에 가장 가까운 문자 찾기
                runs.sort_by_key(|a| a.char_start);
                for run in &runs {
                    for i in 0..=run.char_count {
                        let global_offset = run.char_start + i;
                        // char_range 범위 내의 문자만 고려
                        if global_offset < char_range.0 || global_offset > char_range.1 {
                            continue;
                        }
                        let x = run.bbox_x
                            + if i < run.char_positions.len() {
                                run.char_positions[i]
                            } else if !run.char_positions.is_empty() {
                                *run.char_positions.last().unwrap()
                            } else {
                                0.0
                            };
                        candidates.push(PositionCandidate {
                            offset: global_offset,
                            page_index: page_num,
                            x,
                            y: run.bbox_y,
                            height: run.bbox_h,
                        });
                    }
                }
            }

            if !candidates.is_empty() {
                let mut best = candidates[0];
                let mut best_dist = (best.x - preferred_x).abs();
                for candidate in &candidates[1..] {
                    let dist = (candidate.x - preferred_x).abs();
                    if dist < best_dist {
                        best = *candidate;
                        best_dist = dist;
                    }
                }
                return Ok(LineCursorHit {
                    offset: best.offset,
                    rect: Some((best.page_index, best.x, best.y, best.height)),
                });
            }
        }

        // 렌더 트리에서 못 찾은 경우 → 줄 시작으로 폴백
        Ok(LineCursorHit {
            offset: char_range.0,
            rect: None,
        })
    }

    /// 렌더 트리에서 특정 줄(char_range)의 TextRun/ImageNode를 찾아 preferredX에 가장 가까운 문자 offset을 반환한다.
    pub(crate) fn find_char_at_x_on_line(
        &self,
        sec: usize,
        para: usize,
        cell_ctx: Option<(usize, usize, usize, usize)>,
        char_range: (usize, usize),
        preferred_x: f64,
    ) -> Result<usize, HwpError> {
        Ok(self
            .find_cursor_hit_at_x_on_line(sec, para, cell_ctx, char_range, preferred_x)?
            .offset)
    }

    /// 본문 문단/구역 경계를 넘어 이동한다.
    pub(crate) fn handle_body_boundary(
        &self,
        sec: usize,
        para: usize,
        delta: i32,
        preferred_x: f64,
    ) -> Result<(usize, usize, usize, Option<(usize, usize, usize, usize)>), HwpError> {
        let section = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", sec)))?;
        let render_para_count = self.render_paragraph_count_in_section(sec);
        if render_para_count == 0 {
            return Ok((sec, 0, 0, None));
        }

        let current_para = para.min(render_para_count - 1);
        let target_para_i = current_para as i32 + delta;

        // 구역 경계 처리
        if target_para_i < 0 {
            if sec == 0 {
                return Ok((sec, current_para, 0, None)); // 문서 시작 — 이동 안 함
            }
            let prev_sec = sec - 1;
            let prev_para_count = self.render_paragraph_count_in_section(prev_sec);
            if prev_para_count == 0 {
                return Ok((sec, current_para, 0, None));
            }
            return self.enter_render_paragraph(prev_sec, prev_para_count - 1, delta, preferred_x);
        }

        let target_para = target_para_i as usize;
        if target_para >= render_para_count {
            if sec + 1 >= self.document.sections.len() {
                // 문서 끝 — 이동 안 함
                let para_len = self
                    .get_render_paragraph_ref(sec, current_para)
                    .map(navigable_text_len)
                    .unwrap_or(0);
                return Ok((sec, current_para, para_len, None));
            }
            return self.enter_render_paragraph(sec + 1, 0, delta, preferred_x);
        }

        // 칼럼 경계를 넘는 경우 preferredX를 대상 칼럼 좌표계로 변환
        let adjusted_px = if current_para < section.paragraphs.len()
            && target_para < section.paragraphs.len()
        {
            self.transform_preferred_x_across_columns(sec, current_para, target_para, preferred_x)
        } else {
            preferred_x
        };
        self.enter_render_paragraph(sec, target_para, delta, adjusted_px)
    }

    pub(crate) fn enter_render_paragraph(
        &self,
        sec: usize,
        target_para: usize,
        delta: i32,
        preferred_x: f64,
    ) -> Result<(usize, usize, usize, Option<(usize, usize, usize, usize)>), HwpError> {
        let body_count = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", sec)))?
            .paragraphs
            .len();

        if target_para < body_count {
            return self.enter_paragraph(sec, target_para, delta, preferred_x);
        }

        let para_ref = self.get_render_paragraph_ref(sec, target_para)?;
        let target_line = if delta > 0 {
            0
        } else if para_ref.line_segs.is_empty() {
            0
        } else {
            para_ref.line_segs.len() - 1
        };
        let range = Self::get_line_char_range(para_ref, target_line);
        let offset = self
            .find_char_at_x_on_line(sec, target_para, None, range, preferred_x)
            .unwrap_or(if delta > 0 {
                0
            } else {
                navigable_text_len(para_ref)
            });
        Ok((sec, target_para, offset, None))
    }

    /// 목표 문단으로 진입한다 (표면 표 문단이면 셀 내부로).
    pub(crate) fn enter_paragraph(
        &self,
        sec: usize,
        target_para: usize,
        delta: i32,
        preferred_x: f64,
    ) -> Result<(usize, usize, usize, Option<(usize, usize, usize, usize)>), HwpError> {
        let para_ref = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", sec)))?
            .paragraphs
            .get(target_para)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", target_para))
            })?;

        // 표 컨트롤 확인
        if let Some(ctrl_idx) = has_table_control(para_ref) {
            if let Some(Control::Table(ref table)) = para_ref.controls.get(ctrl_idx) {
                if delta > 0 {
                    // ArrowDown → 첫 셀(0,0)의 첫 줄
                    if let Some(first_cell) = table.cells.first() {
                        if !first_cell.paragraphs.is_empty() {
                            let cell_para = &first_cell.paragraphs[0];
                            let range = Self::get_line_char_range(cell_para, 0);
                            let cell_ctx = Some((target_para, ctrl_idx, 0, 0));
                            let offset = self
                                .find_char_at_x_on_line(sec, 0, cell_ctx, range, preferred_x)
                                .unwrap_or(0);
                            return Ok((sec, 0, offset, cell_ctx));
                        }
                    }
                    return Ok((sec, 0, 0, Some((target_para, ctrl_idx, 0, 0))));
                } else {
                    // ArrowUp → 마지막 셀의 마지막 줄
                    let last_cell_idx = table.cells.len().saturating_sub(1);
                    if let Some(last_cell) = table.cells.get(last_cell_idx) {
                        let last_cpi = last_cell.paragraphs.len().saturating_sub(1);
                        if let Some(cell_para) = last_cell.paragraphs.get(last_cpi) {
                            let last_line = if cell_para.line_segs.is_empty() {
                                0
                            } else {
                                cell_para.line_segs.len() - 1
                            };
                            let range = Self::get_line_char_range(cell_para, last_line);
                            let cell_ctx = Some((target_para, ctrl_idx, last_cell_idx, last_cpi));
                            let offset = self
                                .find_char_at_x_on_line(sec, last_cpi, cell_ctx, range, preferred_x)
                                .unwrap_or(navigable_text_len(cell_para));
                            return Ok((sec, last_cpi, offset, cell_ctx));
                        }
                    }
                    let last_cell_idx = table.cells.len().saturating_sub(1);
                    return Ok((sec, 0, 0, Some((target_para, ctrl_idx, last_cell_idx, 0))));
                }
            }
        }

        // 일반 문단
        let target_line = if delta > 0 {
            0
        } else {
            if para_ref.line_segs.is_empty() {
                0
            } else {
                para_ref.line_segs.len() - 1
            }
        };
        let range = Self::get_line_char_range(para_ref, target_line);
        let offset = self
            .find_char_at_x_on_line(sec, target_para, None, range, preferred_x)
            .unwrap_or(if delta > 0 {
                0
            } else {
                navigable_text_len(para_ref)
            });
        Ok((sec, target_para, offset, None))
    }

    /// 셀 내부 경계를 넘어 이동한다 (셀 문단 경계, 셀 간 이동, 표 탈출).
    pub(crate) fn handle_cell_boundary(
        &self,
        sec: usize,
        para: usize,
        char_offset: usize,
        delta: i32,
        preferred_x: f64,
        (ppi, ci, cei, cpi): (usize, usize, usize, usize),
    ) -> Result<(usize, usize, usize, Option<(usize, usize, usize, usize)>), HwpError> {
        // 표(글상자) 밖으로 갈 줄이 없으면(문서 끝) 제자리
        let stay = (sec, para, char_offset, Some((ppi, ci, cei, cpi)));
        let table_para = self
            .document
            .sections
            .get(sec)
            .ok_or_else(|| HwpError::RenderError("구역 범위 초과".to_string()))?
            .paragraphs
            .get(ppi)
            .ok_or_else(|| HwpError::RenderError("문단 범위 초과".to_string()))?;

        // 글상자인 경우: 문단 간 이동만, 셀 이동 없이 경계에서 본문 탈출
        if let Some(Control::Shape(shape)) = table_para.controls.get(ci) {
            if let Some(text_box) = super::super::helpers::get_textbox_at(shape, cei) {
                // 오버플로우 타겟: 소스의 오버플로우 문단 수 사용
                // 오버플로우 소스: 렌더 문단 수(overflow_start)만 사용
                let effective_para_count = self
                    .overflow_para_count(sec, ppi, ci)
                    .or_else(|| self.source_rendered_para_count(sec, ppi, ci))
                    .unwrap_or(text_box.paragraphs.len());

                if delta > 0 && cpi + 1 < effective_para_count {
                    let next_cpi = cpi + 1;
                    let cell_ctx = Some((ppi, ci, cei, next_cpi));
                    let next_para = self.resolve_paragraph(sec, next_cpi, cell_ctx)?;
                    let range = Self::get_line_char_range(next_para, 0);
                    let offset = self
                        .find_char_at_x_on_line(sec, next_cpi, cell_ctx, range, preferred_x)
                        .unwrap_or(0);
                    return Ok((sec, next_cpi, offset, cell_ctx));
                }
                if delta < 0 && cpi > 0 {
                    let prev_cpi = cpi - 1;
                    let cell_ctx = Some((ppi, ci, cei, prev_cpi));
                    let prev_para = self.resolve_paragraph(sec, prev_cpi, cell_ctx)?;
                    let last_line = if prev_para.line_segs.is_empty() {
                        0
                    } else {
                        prev_para.line_segs.len() - 1
                    };
                    let range = Self::get_line_char_range(prev_para, last_line);
                    let offset = self
                        .find_char_at_x_on_line(sec, prev_cpi, cell_ctx, range, preferred_x)
                        .unwrap_or(navigable_text_len(prev_para));
                    return Ok((sec, prev_cpi, offset, cell_ctx));
                }
                // 글상자 경계 → 본문 탈출
                return Ok(self
                    .exit_table_vertical(sec, ppi, delta, preferred_x)?
                    .unwrap_or(stay));
            }
        }

        let table = match table_para.controls.get(ci) {
            Some(Control::Table(t)) => t,
            _ => return Err(HwpError::RenderError("표 컨트롤이 아닙니다".to_string())),
        };

        let cell = table
            .cells
            .get(cei)
            .ok_or_else(|| HwpError::RenderError("셀 범위 초과".to_string()))?;

        // 1. 셀 내 다른 문단으로 이동 시도
        if delta > 0 && cpi + 1 < cell.paragraphs.len() {
            let next_cpi = cpi + 1;
            let next_para = &cell.paragraphs[next_cpi];
            let range = Self::get_line_char_range(next_para, 0);
            let cell_ctx = Some((ppi, ci, cei, next_cpi));
            let offset = self
                .find_char_at_x_on_line(sec, next_cpi, cell_ctx, range, preferred_x)
                .unwrap_or(0);
            return Ok((sec, next_cpi, offset, cell_ctx));
        }
        if delta < 0 && cpi > 0 {
            let prev_cpi = cpi - 1;
            let prev_para = &cell.paragraphs[prev_cpi];
            let last_line = if prev_para.line_segs.is_empty() {
                0
            } else {
                prev_para.line_segs.len() - 1
            };
            let range = Self::get_line_char_range(prev_para, last_line);
            let cell_ctx = Some((ppi, ci, cei, prev_cpi));
            let offset = self
                .find_char_at_x_on_line(sec, prev_cpi, cell_ctx, range, preferred_x)
                .unwrap_or(navigable_text_len(prev_para));
            return Ok((sec, prev_cpi, offset, cell_ctx));
        }

        // 2. 위/아래 셀로 이동 시도
        let target_row = if delta > 0 {
            (cell.row + cell.row_span) as i32
        } else {
            cell.row as i32 - 1
        };

        if target_row >= 0 && (target_row as u16) < table.row_count {
            if let Some(target_cell_idx) = table.cell_index_at(target_row as u16, cell.col) {
                let target_cell = &table.cells[target_cell_idx];
                let (target_cpi, target_line) = if delta > 0 {
                    (0, 0)
                } else {
                    let last_cpi = target_cell.paragraphs.len().saturating_sub(1);
                    let last_line = if let Some(p) = target_cell.paragraphs.get(last_cpi) {
                        if p.line_segs.is_empty() {
                            0
                        } else {
                            p.line_segs.len() - 1
                        }
                    } else {
                        0
                    };
                    (last_cpi, last_line)
                };

                if let Some(target_para) = target_cell.paragraphs.get(target_cpi) {
                    let range = Self::get_line_char_range(target_para, target_line);
                    let cell_ctx = Some((ppi, ci, target_cell_idx, target_cpi));
                    let offset = self
                        .find_char_at_x_on_line(sec, target_cpi, cell_ctx, range, preferred_x)
                        .unwrap_or(0);
                    return Ok((sec, target_cpi, offset, cell_ctx));
                }
            }
        }

        // 3. 표 탈출
        Ok(self
            .exit_table_vertical(sec, ppi, delta, preferred_x)?
            .unwrap_or(stay))
    }

    /// 표 밖으로 나가기 (위/아래 방향).
    ///
    /// 아래로 나갈 문단이 없으면(문서 끝) `None` — 호출한 쪽이 표 안 제자리에 둔다.
    pub(crate) fn exit_table_vertical(
        &self,
        sec: usize,
        ppi: usize,
        delta: i32,
        preferred_x: f64,
    ) -> Result<Option<(usize, usize, usize, Option<(usize, usize, usize, usize)>)>, HwpError> {
        let section = &self.document.sections[sec];
        if delta > 0 {
            let next = ppi + 1;
            if next < section.paragraphs.len() {
                return self
                    .enter_paragraph(sec, next, delta, preferred_x)
                    .map(Some);
            }
            // 구역 끝
            if sec + 1 < self.document.sections.len() {
                return self
                    .enter_paragraph(sec + 1, 0, delta, preferred_x)
                    .map(Some);
            }
            // 문서 끝 — 표 마지막 위치 유지
            Ok(None)
        } else {
            Ok(Some((sec, ppi, 0, None)))
        }
    }

    // ─── 다단 칼럼 경계 헬퍼 ────────────────────────────────

    /// 문단이 속한 칼럼의 영역(x, width)을 반환한다.
    /// 단일 단이면 None.
    pub(crate) fn get_column_area_for_paragraph(
        &self,
        sec: usize,
        para: usize,
    ) -> Option<(u16, f64, f64)> {
        let col_idx = self
            .para_column_map
            .get(sec)
            .and_then(|m| m.get(para))
            .copied()
            .unwrap_or(0);

        // 해당 문단이 포함된 페이지 찾기
        let pages = self.find_pages_for_paragraph(sec, para).ok()?;
        let first_page = *pages.first()?;
        let (page_content, _, _) = self.find_page(first_page).ok()?;
        let areas = &page_content.layout.column_areas;
        if areas.len() <= 1 {
            return None; // 단일 단
        }
        let area = areas.get(col_idx as usize)?;
        Some((col_idx, area.x, area.width))
    }

    /// preferredX를 현재 칼럼 좌표계에서 대상 칼럼 좌표계로 변환한다.
    /// 두 칼럼이 같거나 단일 단이면 원래 값을 그대로 반환한다.
    pub(crate) fn transform_preferred_x_across_columns(
        &self,
        sec: usize,
        from_para: usize,
        to_para: usize,
        preferred_x: f64,
    ) -> f64 {
        let from_col = self.get_column_area_for_paragraph(sec, from_para);
        let to_col = self.get_column_area_for_paragraph(sec, to_para);
        match (from_col, to_col) {
            (Some((fc, fx, _)), Some((tc, tx, _))) if fc != tc => {
                // 칼럼 상대 좌표 보존: (preferred_x - from_area.x) + to_area.x
                let relative_x = preferred_x - fx;
                tx + relative_x
            }
            _ => preferred_x,
        }
    }

    /// 특정 문단의 특정 줄이 속한 칼럼의 영역(col_idx, x, width)을 반환한다.
    /// 페이지네이션 결과의 PartialParagraph에서 start_line/end_line을 검사하여
    /// 해당 줄이 어떤 칼럼에 배치되었는지 판별한다.
    /// 단일 단이면 None.
    pub(crate) fn find_column_for_line(
        &self,
        sec: usize,
        para: usize,
        line_index: usize,
    ) -> Option<(u16, f64, f64)> {
        use crate::renderer::pagination::PageItem;

        let pages = self.find_pages_for_paragraph(sec, para).ok()?;
        for &page_num in &pages {
            let (page_content, _, _) = self.find_page(page_num).ok()?;
            let areas = &page_content.layout.column_areas;
            if areas.len() <= 1 {
                return None; // 단일 단
            }
            for col in &page_content.column_contents {
                for item in &col.items {
                    match item {
                        PageItem::FullParagraph { para_index } if *para_index == para => {
                            // 문단 전체가 이 칼럼에 있음 — 모든 줄이 이 칼럼
                            let area = areas.get(col.column_index as usize)?;
                            return Some((col.column_index, area.x, area.width));
                        }
                        PageItem::PartialParagraph {
                            para_index,
                            start_line,
                            end_line,
                        } if *para_index == para
                            && line_index >= *start_line
                            && line_index < *end_line =>
                        {
                            let area = areas.get(col.column_index as usize)?;
                            return Some((col.column_index, area.x, area.width));
                        }
                        _ => {}
                    }
                }
            }
        }
        None
    }

    // ─── Phase 4 네이티브: Selection API ─────────────────────

    /// 선택 영역의 줄별 사각형을 계산한다 (본문/셀 공통).
    ///
    /// cell_ctx: Some((ppi, ci, cei)) 면 셀 내부, None 이면 본문.
    /// start/end_para_idx: 셀 내부일 때는 cellParaIndex.
    pub(crate) fn get_selection_rects_native(
        &self,
        section_idx: usize,
        start_para_idx: usize,
        start_char_offset: usize,
        end_para_idx: usize,
        end_char_offset: usize,
        cell_ctx: Option<(usize, usize, usize)>,
        page_hints: Option<(u32, u32)>,
    ) -> Result<String, HwpError> {
        self.get_selection_rects_for_target_native(
            section_idx,
            start_para_idx,
            start_char_offset,
            end_para_idx,
            end_char_offset,
            cell_ctx.map(
                |(parent_para_idx, control_idx, cell_idx)| SelectionCellTarget::Flat {
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                },
            ),
            page_hints,
        )
        .map(selection_rects_json)
    }

    /// 전체 cellPath를 사용하는 중첩 셀 선택 사각형 조회(#4272).
    pub(crate) fn get_selection_rects_in_cell_by_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path_json: &str,
        start_para_idx: usize,
        start_char_offset: usize,
        end_para_idx: usize,
        end_char_offset: usize,
        page_hints: Option<(u32, u32)>,
    ) -> Result<String, HwpError> {
        let path = Self::parse_cell_path(path_json)?;
        if path.is_empty() {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        }
        self.get_selection_rects_for_target_native(
            section_idx,
            start_para_idx,
            start_char_offset,
            end_para_idx,
            end_char_offset,
            Some(SelectionCellTarget::Path {
                parent_para_idx,
                path: &path,
            }),
            page_hints,
        )
        .map(selection_rects_json)
    }

    pub(in crate::document_core) fn selection_rects_for_positions(
        &self,
        start: &NativeTextPosition,
        end: &NativeTextPosition,
    ) -> Result<Vec<NativeSelectionRect>, NativeInteractionError> {
        let path = legacy_cell_path(&start.cell_path);
        let target = (!path.is_empty()).then_some(SelectionCellTarget::Path {
            parent_para_idx: start.paragraph as usize,
            path: &path,
        });
        self.get_selection_rects_for_target_native(
            start.section as usize,
            start.leaf_paragraph() as usize,
            self.native_layout_offset(start)?,
            end.leaf_paragraph() as usize,
            self.native_layout_offset(end)?,
            target,
            None,
        )
        .map_err(Into::into)
    }

    fn get_selection_rects_for_target_native(
        &self,
        section_idx: usize,
        start_para_idx: usize,
        start_char_offset: usize,
        end_para_idx: usize,
        end_char_offset: usize,
        cell_target: Option<SelectionCellTarget<'_>>,
        page_hints: Option<(u32, u32)>,
    ) -> Result<Vec<NativeSelectionRect>, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        // ── 커서 위치를 pre-built tree에서 직접 찾는 헬퍼 ──
        #[derive(Clone)]
        struct CursorHit {
            page: u32,
            x: f64,
            y: f64,
            h: f64,
            line_id: Option<u32>,
        }

        #[derive(Clone, Copy)]
        enum CursorBias {
            Leading,
            Trailing,
        }

        fn cursor_score(
            offset: usize,
            char_start: usize,
            char_count: usize,
            bias: CursorBias,
        ) -> u8 {
            let char_end = char_start + char_count;
            match bias {
                CursorBias::Leading if offset == char_start => 0,
                CursorBias::Leading if offset < char_end => 1,
                CursorBias::Leading => 2,
                CursorBias::Trailing if offset == char_end => 0,
                CursorBias::Trailing if offset > char_start => 1,
                CursorBias::Trailing => 2,
            }
        }

        fn update_best_cursor(
            best: &mut Option<((usize, u8), CursorHit)>,
            score: (usize, u8),
            hit: CursorHit,
        ) {
            if best
                .as_ref()
                .map_or(true, |(best_score, _)| score < *best_score)
            {
                *best = Some((score, hit));
            }
        }

        // 본문 캐럿과 선택 줄의 시작이 같은 인라인 개체의 논리 칸을 사용한다.
        fn body_cursor_control_index(
            node: &RenderNode,
            section: usize,
            paragraph: usize,
            source: &Paragraph,
        ) -> Option<usize> {
            match &node.node_type {
                RenderNodeType::Equation(eq)
                    if eq.cell_index.is_none()
                        && eq.section_index == Some(section)
                        && eq.para_index == Some(paragraph) =>
                {
                    eq.control_index
                }
                RenderNodeType::FormObject(form)
                    if form.cell_location.is_none()
                        && form.section_index == section
                        && form.para_index == paragraph
                        && source
                            .controls
                            .get(form.control_index)
                            .is_some_and(Control::is_treat_as_char_object) =>
                {
                    Some(form.control_index)
                }
                _ => graphic_control_index(node, section, paragraph, None, source),
            }
        }

        fn find_body_cursor(
            node: &RenderNode,
            sec: usize,
            para: usize,
            render_para: &Paragraph,
            offset: usize,
            page: u32,
            bias: CursorBias,
        ) -> Option<CursorHit> {
            let control_positions = find_logical_control_positions(render_para);

            fn visit(
                node: &RenderNode,
                sec: usize,
                para: usize,
                render_para: &Paragraph,
                control_positions: &[usize],
                offset: usize,
                page: u32,
                bias: CursorBias,
                best: &mut Option<((usize, u8), CursorHit)>,
            ) {
                if node.node_type.is_page_area()
                    || matches!(node.node_type, RenderNodeType::FootnoteArea)
                    || matches!(&node.node_type, RenderNodeType::TextLine(line) if line.caption_owner.is_some())
                {
                    return;
                }
                if let Some(&pos) = body_cursor_control_index(node, sec, para, render_para)
                    .and_then(|index| control_positions.get(index))
                {
                    if offset == pos || offset == pos + 1 {
                        let x = if offset == pos {
                            node.bbox.x
                        } else {
                            node.bbox.x + node.bbox.width
                        };
                        update_best_cursor(
                            best,
                            (
                                0,
                                if matches!(node.node_type, RenderNodeType::FormObject(_)) {
                                    cursor_score(offset, pos, 1, bias)
                                } else {
                                    0
                                },
                            ),
                            CursorHit {
                                page,
                                x,
                                y: node.bbox.y,
                                h: node.bbox.height.max(10.0),
                                line_id: None,
                            },
                        );
                    }
                }

                if let RenderNodeType::TextRun(ref tr) = node.node_type {
                    // 번호/글머리표 TextRun (char_start: None)은 건너뛴다
                    if let (true, Some(cs)) = (
                        tr.section_index == Some(sec)
                            && tr.para_index == Some(para)
                            && tr.cell_context.is_none(),
                        tr.char_start,
                    ) {
                        let cc = tr.logical_char_count();
                        if offset >= cs && offset <= cs + cc {
                            let pos = cursor_positions_for_render_run(tr, node.bbox.width);
                            let lo = offset - cs;
                            let xr = if lo < pos.len() {
                                pos[lo]
                            } else if !pos.is_empty() {
                                *pos.last().unwrap()
                            } else {
                                0.0
                            };
                            update_best_cursor(
                                best,
                                (0, cursor_score(offset, cs, cc, bias)),
                                CursorHit {
                                    page,
                                    x: node.bbox.x + xr,
                                    y: node.bbox.y,
                                    h: node.bbox.height,
                                    line_id: None,
                                },
                            );
                        }
                    }
                }
                for child in &node.children {
                    visit(
                        child,
                        sec,
                        para,
                        render_para,
                        control_positions,
                        offset,
                        page,
                        bias,
                        best,
                    );
                }
            }

            let mut best = None;
            visit(
                node,
                sec,
                para,
                render_para,
                &control_positions,
                offset,
                page,
                bias,
                &mut best,
            );
            best.map(|(_, hit)| hit)
        }

        fn find_cell_cursor(
            node: &RenderNode,
            section: usize,
            target: SelectionCellTarget<'_>,
            cpi: usize,
            render_para: &Paragraph,
            offset: usize,
            page: u32,
            bias: CursorBias,
            required_line: Option<u32>,
        ) -> Option<CursorHit> {
            fn visit(
                node: &RenderNode,
                section: usize,
                target: SelectionCellTarget<'_>,
                cpi: usize,
                render_para: &Paragraph,
                control_positions: &[usize],
                line_context: Option<&crate::renderer::layout::CellContext>,
                line_id: Option<u32>,
                required_line: Option<u32>,
                offset: usize,
                page: u32,
                bias: CursorBias,
                best: &mut Option<((usize, u8), CursorHit)>,
            ) {
                // 같은 주소를 쓰는 머리말·꼬리말·바탕쪽 표 칸은 본문 선택에서 제외한다.
                if node.node_type.is_page_area() {
                    return;
                }
                // 양식은 평면 주소만 가지므로 같은 실제 글줄의 전체 셀 경로로 소유를 확인한다.
                let line_id = if matches!(node.node_type, RenderNodeType::TextLine(_)) {
                    Some(node.id)
                } else {
                    line_id
                };
                let matches_line = required_line.is_none() || line_id == required_line;
                let line_context = if matches!(node.node_type, RenderNodeType::TextLine(_)) {
                    node.children.iter().find_map(|child| {
                        if let RenderNodeType::TextRun(run) = &child.node_type {
                            run.cell_context.as_ref()
                        } else {
                            None
                        }
                    })
                } else {
                    line_context
                };
                let inline_control =
                    graphic_control_index(node, section, cpi, Some(target), render_para).or_else(
                        || {
                            let RenderNodeType::FormObject(form) = &node.node_type else {
                                return None;
                            };
                            let matches_cell = line_context.is_some_and(|ctx| {
                                target.owns_path(ctx.parent_para_index, &ctx.path, cpi)
                            });
                            (matches_cell
                                && form.section_index == section
                                && form.para_index == cpi
                                && form.cell_location.is_some()
                                && render_para
                                    .controls
                                    .get(form.control_index)
                                    .is_some_and(Control::is_treat_as_char_object))
                            .then_some(form.control_index)
                        },
                    );
                if let Some(position) =
                    inline_control.and_then(|control| control_positions.get(control).copied())
                {
                    if matches_line {
                        let end = position + 1;
                        let hit_offset =
                            if required_line.is_some() && matches!(bias, CursorBias::Trailing) {
                                offset.min(end)
                            } else {
                                offset
                            };
                        if hit_offset == position || hit_offset == end {
                            update_best_cursor(
                                best,
                                (
                                    offset - hit_offset,
                                    cursor_score(hit_offset, position, 1, bias),
                                ),
                                CursorHit {
                                    page,
                                    x: node.bbox.x
                                        + if hit_offset == position {
                                            0.0
                                        } else {
                                            node.bbox.width
                                        },
                                    y: node.bbox.y,
                                    h: node.bbox.height.max(10.0),
                                    line_id,
                                },
                            );
                        }
                    }
                }
                if let RenderNodeType::TextRun(ref tr) = node.node_type {
                    let matches_cell = tr.cell_context.as_ref().is_some_and(|ctx| match target {
                        SelectionCellTarget::Flat {
                            parent_para_idx,
                            control_idx,
                            cell_idx,
                        } => {
                            flat_cell_ctx_matches(ctx, parent_para_idx, control_idx, cell_idx, cpi)
                        }
                        SelectionCellTarget::Path {
                            parent_para_idx,
                            path,
                        } => path_cell_ctx_matches(ctx, parent_para_idx, path, cpi),
                    });
                    // 번호/글머리표 TextRun (char_start: None)은 건너뛴다
                    if let (true, Some(cs)) = (matches_line && matches_cell, tr.char_start) {
                        let cc = tr.logical_char_count();
                        // A hidden newline or an omitted stored character has no cursor.
                        // Clamp only the trailing endpoint within the already identified physical line.
                        let hit_offset =
                            if required_line.is_some() && matches!(bias, CursorBias::Trailing) {
                                offset.min(cs + cc)
                            } else {
                                offset
                            };
                        if hit_offset >= cs && hit_offset <= cs + cc {
                            let pos = cursor_positions_for_render_run(tr, node.bbox.width);
                            let lo = hit_offset - cs;
                            let xr = if lo < pos.len() {
                                pos[lo]
                            } else if !pos.is_empty() {
                                *pos.last().unwrap()
                            } else {
                                0.0
                            };
                            update_best_cursor(
                                best,
                                (offset - hit_offset, cursor_score(hit_offset, cs, cc, bias)
                                    + if tr.text.is_empty() && render_para.controls.iter().any(|control|
                                        matches!(control, Control::Form(form) if form.common.treat_as_char)) { 3 } else { 0 }),
                                CursorHit {
                                    page,
                                    x: node.bbox.x + xr,
                                    y: node.bbox.y,
                                    h: node.bbox.height,
                                line_id,
                                },
                            );
                        }
                    }
                }
                for child in &node.children {
                    visit(
                        child,
                        section,
                        target,
                        cpi,
                        render_para,
                        control_positions,
                        line_context,
                        line_id,
                        required_line,
                        offset,
                        page,
                        bias,
                        best,
                    );
                }
            }

            let mut best = None;
            let control_positions = find_logical_control_positions(render_para);
            visit(
                node,
                section,
                target,
                cpi,
                render_para,
                &control_positions,
                None,
                None,
                required_line,
                offset,
                page,
                bias,
                &mut best,
            );
            best.map(|(_, hit)| hit)
        }

        fn find_body_line_end_cursor(
            node: &RenderNode,
            sec: usize,
            para: usize,
            line_idx: usize,
            page: u32,
        ) -> Option<CursorHit> {
            fn visit(
                node: &RenderNode,
                sec: usize,
                para: usize,
                line_idx: usize,
                page: u32,
            ) -> Option<CursorHit> {
                if let RenderNodeType::TextLine(ref line) = node.node_type {
                    if line.section_index == Some(sec)
                        && line.para_index == Some(para)
                        && line.line_index.map(|idx| idx as usize) == Some(line_idx)
                    {
                        return Some(CursorHit {
                            page,
                            x: node.bbox.x + node.bbox.width,
                            y: node.bbox.y,
                            h: node.bbox.height,
                            line_id: None,
                        });
                    }
                }
                node.children
                    .iter()
                    .find_map(|child| visit(child, sec, para, line_idx, page))
            }

            visit(node, sec, para, line_idx, page)
        }

        fn collect_rendered_line_starts(
            node: &RenderNode,
            sec: usize,
            para: usize,
            render_para: &Paragraph,
            target: Option<SelectionCellTarget<'_>>,
            control_positions: &[usize],
            starts: &mut Vec<usize>,
        ) {
            // 본문 선택에 머리말·꼬리말·주석·캡션의 같은 문단 번호를 섞지 않는다.
            if matches!(
                node.node_type,
                RenderNodeType::Header
                    | RenderNodeType::Footer
                    | RenderNodeType::MasterPage
                    | RenderNodeType::FootnoteArea
            ) {
                return;
            }
            if let RenderNodeType::TextLine(line) = &node.node_type {
                if line.caption_owner.is_some() {
                    return;
                }
                let owns_run = |run: &TextRunNode| {
                    run.section_index == Some(sec)
                        && match target {
                            None => run.cell_context.is_none() && run.para_index == Some(para),
                            Some(SelectionCellTarget::Flat {
                                parent_para_idx,
                                control_idx,
                                cell_idx,
                            }) => run.cell_context.as_ref().is_some_and(|ctx| {
                                flat_cell_ctx_matches(
                                    ctx,
                                    parent_para_idx,
                                    control_idx,
                                    cell_idx,
                                    para,
                                )
                            }),
                            Some(SelectionCellTarget::Path {
                                parent_para_idx,
                                path,
                            }) => run.cell_context.as_ref().is_some_and(|ctx| {
                                path_cell_ctx_matches(ctx, parent_para_idx, path, para)
                            }),
                        }
                };
                // 셀 양식의 평면 주소는 같은 줄의 TextRun에 기록된 전체 셀 경로로 확인한다.
                let cell_line_owned = target.is_some() && node.children.iter().any(|child| {
                    matches!(&child.node_type, RenderNodeType::TextRun(run) if owns_run(run))
                });
                let control_start = node
                    .children
                    .iter()
                    .filter_map(|child| {
                        let index = if target.is_none() {
                            body_cursor_control_index(child, sec, para, render_para)?
                        } else if let Some(index) =
                            graphic_control_index(child, sec, para, target, render_para)
                        {
                            index
                        } else {
                            let RenderNodeType::FormObject(form) = &child.node_type else {
                                return None;
                            };
                            (cell_line_owned
                                && form.cell_location.is_some()
                                && form.section_index == sec
                                && form.para_index == para
                                && render_para
                                    .controls
                                    .get(form.control_index)
                                    .is_some_and(Control::is_treat_as_char_object))
                            .then_some(form.control_index)?
                        };
                        control_positions.get(index).copied()
                    })
                    .min();
                let start = node
                    .children
                    .iter()
                    .filter_map(|child| {
                        let RenderNodeType::TextRun(run) = &child.node_type else {
                            return None;
                        };
                        (owns_run(run) && (!run.text.is_empty() || control_start.is_none()))
                            .then_some(run.char_start)
                            .flatten()
                    })
                    .min()
                    .into_iter()
                    .chain(control_start)
                    .min();
                if let Some(start) = start {
                    starts.push(start);
                }
            }
            for child in &node.children {
                collect_rendered_line_starts(
                    child,
                    sec,
                    para,
                    render_para,
                    target,
                    control_positions,
                    starts,
                );
            }
        }

        // 본문 선택이 여러 문단에 걸치면 각 문단을 처리할 때 필요한 쪽만 추가한다.
        let lookup_para = cell_target
            .map(SelectionCellTarget::parent_para_idx)
            .unwrap_or(start_para_idx);
        let full_page_nums = self.find_pages_for_paragraph(section_idx, lookup_para)?;
        let page_plan = if cell_target.is_some() {
            plan_selection_pages(
                &full_page_nums,
                page_hints.map(|hints| hints.0),
                page_hints.map(|hints| hints.1),
            )
        } else {
            SelectionPagePlan::FullFallback(full_page_nums)
        };
        let (page_nums, used_hints) = match page_plan {
            SelectionPagePlan::Hinted(pages) => (pages, true),
            SelectionPagePlan::FullFallback(pages) => (pages, false),
        };

        let selection_tree = |pn| {
            if used_hints {
                return self.shared_page_tree_cached(pn);
            }
            if let Some(tree) = self.page_tree_cache.borrow().get(pn as usize) {
                return Ok(Arc::clone(tree));
            }
            // 긴 선택에서 아직 보이지 않는 쪽까지 공유 캐시에 남기지 않는다.
            self.build_page_tree(pn).map(Arc::new)
        };

        let mut tree_cache = Vec::with_capacity(page_nums.len());
        for pn in page_nums {
            tree_cache.push((pn, selection_tree(pn)?));
        }

        // 한 line segment의 양 cursor는 반드시 같은 page tree에서 찾는다. split paragraph의
        // 경계 offset은 이전 page의 trailing과 다음 page의 leading 양쪽에 존재할 수 있으므로,
        // 두 cursor를 독립적으로 첫-hit 탐색하면 서로 다른 page 좌표가 한 rect에 섞인다.
        let find_cursor_in_tree = |tree: &crate::renderer::render_tree::PageRenderTree,
                                   page: u32,
                                   para_idx: usize,
                                   render_para: &Paragraph,
                                   offset: usize,
                                   bias: CursorBias,
                                   required_line: Option<u32>|
         -> Option<CursorHit> {
            if let Some(target) = cell_target {
                find_cell_cursor(
                    &tree.root,
                    section_idx,
                    target,
                    para_idx,
                    render_para,
                    offset,
                    page,
                    bias,
                    required_line,
                )
            } else {
                find_body_cursor(
                    &tree.root,
                    section_idx,
                    para_idx,
                    render_para,
                    offset,
                    page,
                    bias,
                )
            }
        };

        // ── 단 영역 조회 헬퍼 ──
        let find_column_area = |page: u32, rx: f64| -> (f64, f64) {
            self.find_page(page)
                .map(|(pc, _, _)| {
                    let areas = &pc.layout.column_areas;
                    areas
                        .iter()
                        .find(|ca| rx >= ca.x - 2.0 && rx <= ca.x + ca.width + 2.0)
                        .or_else(|| {
                            areas.iter().min_by(|a, b| {
                                let da = (rx - (a.x + a.width / 2.0)).abs();
                                let db = (rx - (b.x + b.width / 2.0)).abs();
                                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                            })
                        })
                        .map(|ca| (ca.x, ca.x + ca.width))
                        .unwrap_or((0.0, 0.0))
                })
                .unwrap_or((0.0, 0.0))
        };

        // ── 메인 루프 ──
        let mut rects = Vec::new();
        let mut expected_segments = 0usize;
        let mut rendered_segments = 0usize;
        let mut last_segment_page: Option<u32> = None;

        for para_idx in start_para_idx..=end_para_idx {
            let para = match cell_target {
                Some(SelectionCellTarget::Flat {
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                }) => self
                    .get_cell_paragraph_ref(
                        section_idx,
                        parent_para_idx,
                        control_idx,
                        cell_idx,
                        para_idx,
                    )
                    .ok_or_else(|| {
                        HwpError::RenderError(format!(
                            "셀 문단 참조 실패: sec={} ppi={} ci={} cei={} cpi={}",
                            section_idx, parent_para_idx, control_idx, cell_idx, para_idx
                        ))
                    })?,
                Some(SelectionCellTarget::Path {
                    parent_para_idx,
                    path,
                }) => {
                    // path의 마지막 cellParaIndex만 현재 선택 문단 축으로 바꾼다.
                    // 문단당 한 번만 할당하며 RenderNode 순회 안에서는 원본 slice를 비교한다.
                    let mut para_path = path.to_vec();
                    if let Some(last) = para_path.last_mut() {
                        last.2 = para_idx;
                    }
                    self.resolve_paragraph_by_path(section_idx, parent_para_idx, &para_path)?
                }
                None => self.get_render_paragraph_ref(section_idx, para_idx)?,
            };

            let char_count = navigable_text_len(para);
            let line_count = Self::build_line_char_starts(para).len().max(1);

            let sel_start = if para_idx == start_para_idx {
                start_char_offset
            } else {
                0
            };
            let sel_end = if para_idx == end_para_idx {
                end_char_offset
            } else {
                char_count
            };
            // 문단 끝을 넘어가는 선택은 글자가 없어도(빈 문단, 문단 끝에서 시작) 문단 부호를 칠한다.
            let paragraph_mark_selected = para_idx < end_para_idx;
            if sel_start > sel_end || (sel_start == sel_end && !paragraph_mark_selected) {
                continue;
            }

            // 본문 문단이 다른 페이지에 있을 수 있으므로 트리 캐시에 추가
            let mut para_pages = None;
            if cell_target.is_none() {
                if let Ok(pp) = self.find_pages_for_paragraph(section_idx, para_idx) {
                    for &pn in &pp {
                        if !tree_cache.iter().any(|(p, _)| *p == pn) {
                            tree_cache.push((pn, selection_tree(pn)?));
                        }
                    }
                    para_pages = Some(pp);
                }
            }

            // 글자처럼 취급하는 표와 그림은 글줄 사이의 독립 논리 칸을 소유한다.
            // 양끝 캐럿 하나씩을 연결하면 개체 행과 뒤 글줄이 섞인다.
            if para.controls.iter().any(|control| {
                matches!(control, Control::Table(_) | Control::Picture(_))
                    && control.is_treat_as_char_object()
            }) && sel_start < sel_end
            {
                if used_hints {
                    return self.get_selection_rects_for_target_native(
                        section_idx,
                        start_para_idx,
                        start_char_offset,
                        end_para_idx,
                        end_char_offset,
                        cell_target,
                        None,
                    );
                }
                let selection = InlineObjectSelection {
                    section: section_idx,
                    para: para_idx,
                    target: cell_target,
                    source: para,
                    control_positions: find_logical_control_positions(para),
                    range: sel_start..sel_end,
                };
                let first = rects.len();
                for (page, tree) in &tree_cache {
                    selection.collect(&tree.root, *page, &mut rects);
                }
                if rects.len() > first {
                    if paragraph_mark_selected {
                        if let Some(last) = rects.last_mut() {
                            last.bounds.width += PARAGRAPH_MARK_SELECTION_WIDTH;
                        }
                    }
                    continue;
                }
            }

            // 편집한 HWPX는 저장 줄을 생략할 수 있다. 캐럿과 같은 렌더 트리의
            // 실제 TextLine 소유·글자 경계만 사용하며 좌표로 줄을 추정하지 않는다.
            let mut rendered_starts = Vec::new();
            // 저장 줄 없이 가져온 문단에는 재조판용 합성 줄만 남을 수 있다(#9139).
            // 이 경우 화면의 자동 줄바꿈은 실제로 그려진 TextLine에서 읽는다.
            let only_generated_lines = para
                .line_segs
                .iter()
                .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0);
            let rendered_lines_only = cell_target.is_some()
                || only_generated_lines
                || para.controls.iter().any(
                    |control| matches!(control, Control::Form(form) if form.common.treat_as_char),
                );
            let control_positions = find_logical_control_positions(para);
            // 긴 선택에서 문단마다 모아 둔 쪽을 모두 훑지 않도록 그 문단이 놓인 쪽만 본다.
            for (_, tree) in tree_cache.iter().filter(|(page, _)| {
                para_pages
                    .as_ref()
                    .is_none_or(|pages: &Vec<u32>| pages.contains(page))
            }) {
                collect_rendered_line_starts(
                    &tree.root,
                    section_idx,
                    para_idx,
                    para,
                    cell_target,
                    &control_positions,
                    &mut rendered_starts,
                );
            }
            rendered_starts.sort_unstable();
            rendered_starts.dedup();
            // 저장 줄이 하나뿐인 긴 문단처럼 저장 줄과 그려진 줄의 수가 다르면 그려진 줄로
            // 나눈다. 수가 같으면 저장 줄을 그대로 쓴다.
            if !rendered_lines_only && rendered_starts.len() == line_count {
                rendered_starts.clear();
            }
            let line_count = if rendered_starts.is_empty() {
                line_count
            } else {
                rendered_starts.len()
            };

            for line_idx in 0..line_count {
                let (line_char_start, line_char_end) = if rendered_starts.is_empty() {
                    Self::get_line_char_range(para, line_idx)
                } else {
                    (
                        rendered_starts[line_idx],
                        rendered_starts
                            .get(line_idx + 1)
                            .copied()
                            .unwrap_or(char_count),
                    )
                };
                let range_start = sel_start.max(line_char_start);
                let range_end = sel_end.min(line_char_end);
                // 문단 부호가 선 마지막 줄: 한컴처럼 글자 끝에 부호 폭만 더 칠한다.
                let ends_at_paragraph_mark = paragraph_mark_selected && line_idx + 1 == line_count;
                if range_start > range_end || (range_start == range_end && !ends_at_paragraph_mark)
                {
                    continue;
                }
                expected_segments += 1;

                let cursor_pair = tree_cache.iter().find_map(|(pn, tree)| {
                    if last_segment_page.is_some_and(|last| *pn < last) {
                        return None;
                    }
                    let left_hit = find_cursor_in_tree(
                        tree,
                        *pn,
                        para_idx,
                        para,
                        range_start,
                        CursorBias::Leading,
                        None,
                    );
                    let required_line = left_hit.as_ref().and_then(|hit| hit.line_id);
                    // range_end가 줄바꿈 등 비렌더링 문자 위치이면 같은 page tree에서 한 칸
                    // 앞으로 재시도한다. body line-end fallback도 같은 page로 제한한다.
                    let right_hit = find_cursor_in_tree(
                        tree,
                        *pn,
                        para_idx,
                        para,
                        range_end,
                        CursorBias::Trailing,
                        required_line,
                    )
                    .or_else(|| {
                        if range_end > range_start {
                            find_cursor_in_tree(
                                tree,
                                *pn,
                                para_idx,
                                para,
                                range_end - 1,
                                CursorBias::Trailing,
                                required_line,
                            )
                        } else {
                            None
                        }
                    })
                    .or_else(|| {
                        if cell_target.is_none() {
                            find_body_line_end_cursor(
                                &tree.root,
                                section_idx,
                                para_idx,
                                line_idx,
                                *pn,
                            )
                        } else {
                            None
                        }
                    });
                    left_hit.zip(right_hit)
                });

                if let Some((lh, rh)) = cursor_pair {
                    debug_assert_eq!(lh.page, rh.page);
                    last_segment_page = Some(lh.page);
                    let partial_start = range_start > line_char_start;

                    let selection_continues = cell_target.is_none()
                        && !ends_at_paragraph_mark
                        && ((range_end < sel_end) ||
                        (para_idx < end_para_idx && range_end == sel_end) ||
                        // 같은 문단 내 강제 줄바꿈: 줄 끝까지 선택되고 다음 줄 시작이 sel_end이면 확장
                        (range_end == sel_end && range_end >= line_char_end && line_idx + 1 < line_count));
                    let mark_width = if ends_at_paragraph_mark {
                        PARAGRAPH_MARK_SELECTION_WIDTH
                    } else {
                        0.0
                    };

                    let (area_left, area_right) = if cell_target.is_none() {
                        find_column_area(rh.page, rh.x)
                    } else {
                        (0.0, 0.0)
                    };

                    // y/h는 항상 left_hit 기준 (right_hit가 다음 줄에 있을 수 있음)
                    let (page_idx, rect_x, rect_y, rect_h) =
                        if !partial_start && cell_target.is_none() {
                            (lh.page, area_left, lh.y, lh.h)
                        } else {
                            (lh.page, lh.x, lh.y, lh.h)
                        };

                    let width = if selection_continues {
                        (area_right - rect_x).max(0.0)
                    } else if !partial_start && cell_target.is_none() {
                        (rh.x + mark_width - rect_x).max(0.0)
                    } else {
                        (rh.x - lh.x).abs() + mark_width
                    };

                    if width > 0.01 {
                        rendered_segments += 1;
                        rects.push(NativeSelectionRect {
                            page: page_idx,
                            bounds: NativeInteractionBounds {
                                x: rect_x,
                                y: rect_y,
                                width,
                                height: rect_h,
                            },
                        });
                    }
                }
            }
        }

        // page hint는 성능 힌트다. 후보 범위에서 필요한 segment를 모두 해소하지 못하면
        // 부분 rect를 반환하지 않고 기존 전체 host-page 탐색으로 정확성을 복구한다.
        if used_hints && rendered_segments != expected_segments {
            return self.get_selection_rects_for_target_native(
                section_idx,
                start_para_idx,
                start_char_offset,
                end_para_idx,
                end_char_offset,
                cell_target,
                None,
            );
        }

        Ok(rects)
    }
}

// Table and picture slots can own the entire line, with no TextRun on
// either side. Resolve their painted frame against the full model owner.
fn graphic_control_index(
    node: &crate::renderer::render_tree::RenderNode,
    section: usize,
    paragraph: usize,
    target: Option<SelectionCellTarget<'_>>,
    source: &Paragraph,
) -> Option<usize> {
    use crate::renderer::render_tree::RenderNodeType;
    let (s, parent, control, path) = match &node.node_type {
        RenderNodeType::Table(table) => table.model_address(node)?,
        RenderNodeType::Image(image)
            if image.fill_mode.is_none() && image.header_footer_ref.is_none() =>
        {
            let (parent, path) = match &image.cell_context {
                Some(ctx) => (ctx.parent_para_index, ctx.path.as_slice()),
                None if image.cell_index.is_none() => (image.para_index?, &[][..]),
                None => return None,
            };
            (image.section_index?, parent, image.control_index?, path)
        }
        RenderNodeType::Placeholder(placeholder) => {
            let location = placeholder
                .control_ref
                .as_ref()
                .filter(|r| r.kind == "picture")?;
            let (owner, path) = placeholder
                .cell_context
                .as_ref()
                .map_or((location.para_index, &[][..]), |ctx| {
                    (ctx.parent_para_index, ctx.path.as_slice())
                });
            (location.section_index, owner, location.control_index, path)
        }
        _ => return None,
    };
    let owns = target.map_or(path.is_empty() && parent == paragraph, |cell| {
        cell.owns_path(parent, path, paragraph)
    });
    (s == section
        && owns
        && source
            .controls
            .get(control)
            .is_some_and(Control::is_treat_as_char_object))
    .then_some(control)
}

/// Project a logical selection over the actual text runs and inline object owners.
struct InlineObjectSelection<'a> {
    section: usize,
    para: usize,
    target: Option<SelectionCellTarget<'a>>,
    source: &'a Paragraph,
    control_positions: Vec<usize>,
    range: std::ops::Range<usize>,
}

impl InlineObjectSelection<'_> {
    fn owns(
        &self,
        section: Option<usize>,
        para: Option<usize>,
        context: Option<&crate::renderer::layout::CellContext>,
    ) -> bool {
        section == Some(self.section)
            && match self.target {
                None => context.is_none() && para == Some(self.para),
                Some(SelectionCellTarget::Flat {
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                }) => context.is_some_and(|ctx| {
                    flat_cell_ctx_matches(ctx, parent_para_idx, control_idx, cell_idx, self.para)
                }),
                Some(SelectionCellTarget::Path {
                    parent_para_idx,
                    path,
                }) => context.is_some_and(|ctx| {
                    path_cell_ctx_matches(ctx, parent_para_idx, path, self.para)
                }),
            }
    }

    fn collect(
        &self,
        node: &crate::renderer::render_tree::RenderNode,
        page: u32,
        rects: &mut Vec<NativeSelectionRect>,
    ) {
        use crate::renderer::render_tree::RenderNodeType;
        if node.node_type.is_page_area() || matches!(node.node_type, RenderNodeType::FootnoteArea) {
            return;
        }
        if let Some(index) =
            graphic_control_index(node, self.section, self.para, self.target, self.source)
        {
            if self
                .control_positions
                .get(index)
                .is_some_and(|pos| self.range.contains(pos))
            {
                rects.push(NativeSelectionRect {
                    page,
                    bounds: NativeInteractionBounds {
                        x: node.bbox.x,
                        y: node.bbox.y,
                        width: node.bbox.width,
                        height: node.bbox.height,
                    },
                });
            }
            return;
        }
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if self.owns(run.section_index, run.para_index, run.cell_context.as_ref()) {
                if let Some(start) = run.char_start {
                    let count = run.logical_char_count();
                    let from = self.range.start.max(start);
                    let to = self.range.end.min(start + count);
                    if from < to {
                        let positions = cursor_positions_for_render_run(run, node.bbox.width);
                        if let (Some(left), Some(right)) =
                            (positions.get(from - start), positions.get(to - start))
                        {
                            let width = (right - left).abs();
                            if width > 0.01 {
                                rects.push(NativeSelectionRect {
                                    page,
                                    bounds: NativeInteractionBounds {
                                        x: node.bbox.x + left.min(*right),
                                        y: node.bbox.y,
                                        width,
                                        height: node.bbox.height,
                                    },
                                });
                            }
                        }
                    }
                }
            }
        }
        for child in &node.children {
            self.collect(child, page, rects);
        }
    }
}

/// [#2651] `get_selection_rects_native` 의 셀 매칭 술어. `cell_ctx` 는 평면
/// 3-튜플(parent_para_idx, control_idx, cell_idx)이라 애초에 중첩 셀을 정확히
/// 지정할 수 없다 — `path.len() == 1` 가드 없이 `path[0]` 만 비교하면, 중첩
/// 표 내부(depth>=2) run 이 그 중첩 표를 품은 바깥 셀과 동일한 `path[0]` 을
/// 가져 잘못 매칭된다(같은 클래스의 이미 고친 `cursor_rect.rs` 버그와 동형).
fn flat_cell_ctx_matches(
    ctx: &crate::renderer::layout::CellContext,
    ppi: usize,
    ci: usize,
    cei: usize,
    cpi: usize,
) -> bool {
    SelectionCellTarget::Flat {
        parent_para_idx: ppi,
        control_idx: ci,
        cell_idx: cei,
    }
    .owns_path(ctx.parent_para_index, &ctx.path, cpi)
}

/// 전체 중첩 경로가 같은 셀 컨테이너의 현재 문단을 가리키는지 확인한다.
///
/// `path`의 마지막 `cellParaIndex`는 선택 시작점 값일 수 있으므로 현재 조회 중인
/// `cpi`로 대체해 비교한다. 중간 엔트리의 문단 인덱스는 다음 표로 내려가는 경로의
/// 일부이므로 반드시 그대로 일치해야 한다.
fn path_cell_ctx_matches(
    ctx: &crate::renderer::layout::CellContext,
    parent_para_idx: usize,
    path: &[(usize, usize, usize)],
    cpi: usize,
) -> bool {
    SelectionCellTarget::Path {
        parent_para_idx,
        path,
    }
    .owns_path(ctx.parent_para_index, &ctx.path, cpi)
}

#[cfg(test)]
mod flat_cell_ctx_matches_tests {
    use super::{flat_cell_ctx_matches, path_cell_ctx_matches};
    use crate::renderer::layout::{CellContext, CellPathEntry};

    fn entry(control_index: usize, cell_index: usize, cell_para_index: usize) -> CellPathEntry {
        CellPathEntry {
            control_index,
            cell_index,
            cell_para_index,
            text_direction: 0,
        }
    }

    #[test]
    fn matches_direct_single_level_cell() {
        let ctx = CellContext {
            in_textbox: false,
            parent_para_index: 0,
            path: vec![entry(1, 2, 3)],
        };
        assert!(flat_cell_ctx_matches(&ctx, 0, 1, 2, 3));
    }

    #[test]
    fn rejects_nested_cell_sharing_the_same_outer_path_entry() {
        // 중첩 표 내부 run: path = [바깥 셀(1,2,3), 안쪽 셀(0,0,0)].
        // path[0] 은 바깥 셀 질의(0,1,2,3)와 정확히 같지만, 이 run 은 실제로
        // 안쪽 셀에 속하므로 매칭돼선 안 된다 — 종전엔 path.len() 가드가
        // 없어 여기서 잘못 true 를 반환했다(#2651).
        let ctx = CellContext {
            in_textbox: false,
            parent_para_index: 0,
            path: vec![entry(1, 2, 3), entry(0, 0, 0)],
        };
        assert!(!flat_cell_ctx_matches(&ctx, 0, 1, 2, 3));
    }

    #[test]
    fn rejects_mismatched_outer_indices() {
        let ctx = CellContext {
            in_textbox: false,
            parent_para_index: 0,
            path: vec![entry(1, 2, 3)],
        };
        assert!(!flat_cell_ctx_matches(&ctx, 0, 9, 9, 9));
    }

    #[test]
    fn path_matcher_uses_the_full_nested_container_path() {
        let ctx = CellContext {
            in_textbox: false,
            parent_para_index: 7,
            path: vec![entry(1, 0, 0), entry(2, 0, 12), entry(0, 50, 3)],
        };
        let query = vec![(1, 0, 0), (2, 0, 12), (0, 50, 0)];

        assert!(path_cell_ctx_matches(&ctx, 7, &query, 3));
        assert!(!path_cell_ctx_matches(&ctx, 7, &query, 2));
    }

    #[test]
    fn path_matcher_rejects_a_different_nested_cell_or_intermediate_paragraph() {
        let ctx = CellContext {
            in_textbox: false,
            parent_para_index: 7,
            path: vec![entry(1, 0, 0), entry(2, 0, 12), entry(0, 50, 0)],
        };

        assert!(!path_cell_ctx_matches(
            &ctx,
            7,
            &[(1, 0, 0), (2, 0, 12), (0, 49, 0)],
            0,
        ));
        assert!(!path_cell_ctx_matches(
            &ctx,
            7,
            &[(1, 0, 0), (2, 0, 11), (0, 50, 0)],
            0,
        ));
    }
}

#[cfg(test)]
mod issue_2215_selection_page_plan_tests {
    use super::{plan_selection_pages, SelectionPagePlan};

    fn host_pages() -> Vec<u32> {
        (0..115).collect()
    }

    #[test]
    fn same_page_hint_limits_the_plan_to_one_page() {
        assert_eq!(
            plan_selection_pages(&host_pages(), Some(54), Some(54)),
            SelectionPagePlan::Hinted(vec![54])
        );
    }

    #[test]
    fn cross_page_hints_keep_only_the_inclusive_host_range() {
        assert_eq!(
            plan_selection_pages(&host_pages(), Some(54), Some(55)),
            SelectionPagePlan::Hinted(vec![54, 55])
        );
        assert_eq!(
            plan_selection_pages(&host_pages(), Some(55), Some(54)),
            SelectionPagePlan::Hinted(vec![54, 55])
        );
    }

    #[test]
    fn missing_or_invalid_hints_preserve_the_full_fallback() {
        let pages = host_pages();
        for plan in [
            plan_selection_pages(&pages, None, None),
            plan_selection_pages(&pages, Some(54), None),
            plan_selection_pages(&pages, None, Some(54)),
            plan_selection_pages(&pages, Some(54), Some(999)),
        ] {
            assert_eq!(plan, SelectionPagePlan::FullFallback(pages.clone()));
        }
    }

    #[test]
    fn sparse_host_pages_do_not_invent_pages_inside_the_hint_range() {
        assert_eq!(
            plan_selection_pages(&[2, 4, 9, 10], Some(4), Some(10)),
            SelectionPagePlan::Hinted(vec![4, 9, 10])
        );
    }
}
