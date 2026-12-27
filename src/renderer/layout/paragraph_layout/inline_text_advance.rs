//! 인라인 표 문단의 측정·배치·glyph가 공유하는 원본 문자별 전진.

use super::super::text_measurement::{build_cluster_len, char_width_decision};
use super::{estimate_text_width_exact, TextStyle};
use crate::renderer::composer::is_lang_neutral;
use crate::renderer::style_resolver::detect_lang_category;

pub(super) struct StoredLineFrame {
    pub column_x: f64,
    pub first_x: f64,
    pub continuation_x: f64,
    pub dpi: f64,
}

/// 저장 줄 하나에 글자처럼 놓인 표들의 첫 위치와 끝 위치, 개수, 바깥 여백까지의 폭 합.
struct LineTables {
    first: usize,
    last: usize,
    count: usize,
    width: f64,
}

/// 이 줄의 글자처럼 취급한 개체가 모두 폭을 아는 표일 때만 돌려준다.
/// 그림·수식처럼 여기서 배치하지 않는 개체가 섞인 줄은 `Err` 다.
fn line_tables(
    para: &crate::model::paragraph::Paragraph,
    composed: &super::ComposedParagraph,
    table_widths: &[(usize, f64)],
    positions: &[usize],
    line_index: usize,
) -> Result<Option<LineTables>, ()> {
    let owner = |control: usize| super::super::control_line_seg_index(para, control);
    let table_width = |control: usize| {
        table_widths
            .iter()
            .find(|(index, _)| *index == control)
            .map(|(_, width)| *width)
    };
    // 원본 주소가 있는 컨트롤은 실제 저장 줄을 권위로 쓴다.
    // 요약의 기본 line_index=0이 앞선 일반 본문 줄까지 막지 않는다.
    // 문서 첫 문단의 구역·단 정의는 줄에서 자리를 차지하지 않는다.
    if composed.inline_controls.iter().any(|control| {
        use crate::model::control::Control::{ColumnDef, SectionDef};
        !matches!(
            para.controls.get(control.control_index),
            Some(SectionDef(_) | ColumnDef(_))
        ) && table_width(control.control_index).is_none()
            && owner(control.control_index)
                .map_or(control.line_index == line_index, |line| line == line_index)
    }) {
        return Err(());
    }
    let mut tables: Option<LineTables> = None;
    for (index, control) in para.controls.iter().enumerate() {
        // 요약에 빠진 컨트롤도 원본의 실제 저장 줄을 확인한다.
        // 문자열에서 빠진 TAC 폭을 공백 여유로 중복 배분하지 않는다.
        if !control.is_treat_as_char_object() || owner(index) != Some(line_index) {
            continue;
        }
        let width = table_width(index).ok_or(())?;
        let position = *positions.get(index).ok_or(())?;
        let entry = tables.get_or_insert(LineTables {
            first: position,
            last: position,
            count: 0,
            width: 0.0,
        });
        entry.first = entry.first.min(position);
        entry.last = entry.last.max(position);
        entry.count += 1;
        entry.width += width;
    }
    Ok(tables)
}

pub(super) struct InlineTextAdvance {
    widths: Vec<f64>,
    prefix: Vec<f64>,
    languages: Vec<usize>,
}

impl InlineTextAdvance {
    /// 기존 세그먼트의 언어 소유를 보존하고 공통 문자/클러스터 메트릭을 한 번만 잰다.
    pub(super) fn new(
        chars: &[char],
        segments: &[(usize, usize)],
        mut style_at: impl FnMut(usize, usize) -> TextStyle,
    ) -> Self {
        let cluster_len = build_cluster_len(chars);
        let mut widths = vec![0.0; chars.len()];
        let mut languages = vec![0; chars.len()];
        for &(start, end) in segments {
            let mut language = 0;
            for index in start..end {
                if !is_lang_neutral(chars[index]) {
                    language = detect_lang_category(chars[index]);
                }
                languages[index] = language;
                let style = style_at(index, language);
                widths[index] = if chars[index] == '\t' {
                    // 이 스타일은 원본 탭 순번부터의 저장 확장을 이미 가진다.
                    estimate_text_width_exact("\t", &style)
                } else {
                    char_width_decision(chars, &cluster_len, index, &style, true).final_width_px
                };
            }
        }
        let mut prefix = Vec::with_capacity(chars.len() + 1);
        prefix.push(0.0);
        for width in &widths {
            prefix.push(prefix.last().copied().unwrap_or(0.0) + width);
        }
        Self {
            widths,
            prefix,
            languages,
        }
    }

    pub(super) fn advance(&self, index: usize) -> f64 {
        self.widths[index]
    }

    /// 저장 글줄도 일반 본문과 같은 양쪽 정렬 계획을 소비한다. 글자처럼 취급한 표는 바깥
    /// 여백까지의 폭을 줄에서 먼저 차지하고, 남은 여유를 표 앞뒤의 띄어쓰기에 함께 나눈다.
    /// 표가 아닌 개체·재조판 줄·탭/필드/겹친 글자는 각 owner의 기존 계약에 남긴다.
    pub(super) fn justify_stored_lines(
        &mut self,
        chars: &[char],
        para: &crate::model::paragraph::Paragraph,
        composed: Option<&super::ComposedParagraph>,
        styles: &super::ResolvedStyleSet,
        table_widths: &[(usize, f64)],
        frame: StoredLineFrame,
        mut style_at: impl FnMut(usize, usize) -> TextStyle,
    ) {
        let Some(composed) = composed.filter(|composed| {
            !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && !para.layout_object_projection
                && composed.frame_geometry.is_none()
                && composed.lines.len() == para.line_segs.len()
        }) else {
            return;
        };
        let Some(paragraph_style) = styles.para_styles.get(composed.para_style_id as usize) else {
            return;
        };
        let cluster_len = build_cluster_len(chars);
        let positions = para.control_text_positions();
        for (line_index, line) in composed.lines.iter().enumerate() {
            let stored = &para.line_segs[line_index];
            let start = line.char_start;
            let end = composed
                .lines
                .get(line_index + 1)
                .map_or(chars.len(), |next| next.char_start);
            if !super::needs_word_distribution(
                paragraph_style.alignment,
                line_index + 1 == composed.lines.len(),
                line.has_line_break,
            ) || start >= end
                || end > chars.len()
                || stored.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || stored.column_start < 0
                || stored.segment_width <= 0
                || line.runs.iter().any(|run| {
                    run.char_overlap.is_some()
                        || run.footnote_marker.is_some()
                        || run.display_text.is_some()
                        || run.inserted_control_text
                })
                || chars[start..end]
                    .iter()
                    .any(|ch| ch.is_control() || *ch == '\u{FFFC}')
                || !line
                    .runs
                    .iter()
                    .flat_map(|run| run.text.chars())
                    .eq(chars[start..end].iter().copied())
            {
                continue;
            }
            let Ok(tables) = line_tables(para, composed, table_widths, &positions, line_index)
            else {
                continue;
            };
            // HWP3 원본은 표가 든 줄의 공백 보정값을 따로 저장한다.
            if tables.is_some() && styles.source_hwp3_native {
                continue;
            }
            // 표도 줄의 요소다. 표 뒤 공백은 줄머리 공백이 아니고, 표 앞 공백은 줄 끝 공백이 아니다.
            let first_table = tables.as_ref().map(|tables| tables.first.max(start));
            let plan = super::LeadingSpacePlan::new(line, first_table);
            let fixed_prefix = super::unjustified_leading_spaces_by_run(
                line,
                first_table.map_or(usize::MAX, |position| position - start),
            );
            let trailing_limit = tables
                .as_ref()
                .map_or(end - start, |tables| end - tables.last.clamp(start, end));
            let line_x = if line_index == 0 {
                frame.first_x
            } else {
                frame.continuation_x
            };
            let right = frame.column_x
                + super::hwpunit_to_px(stored.column_start + stored.segment_width, frame.dpi);
            let available = right - line_x - tables.as_ref().map_or(0.0, |tables| tables.width);
            if available <= 0.0 {
                continue;
            }
            let mut dash_plan = None;
            let (word, character, dash) = super::compute_line_extra_spacing_with_dash_plan(
                line,
                plan.leading_spaces,
                tables.as_ref().map_or(0, |tables| tables.count),
                trailing_limit,
                &plan,
                0.0,
                false,
                super::terminal_tracking_for_distribution(line, styles, trailing_limit),
                &fixed_prefix,
                styles,
                None,
                paragraph_style.alignment,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                end - start,
                self.width(start, end),
                available,
                paragraph_style.default_tab_width,
                paragraph_style.condense_min_space,
                false,
                &mut dash_plan,
                0,
            );
            // 띄어쓰기가 없는 줄은 글자 사이를 벌린다. 줄 끝 글자 뒤에는 벌릴 자리가 없으므로
            // 그 글자의 전진을 본문 끝에서 멈춘다. 뒤에 표가 더 있으면 그 사이도 벌린다.
            let row_end = tables.as_ref().and_then(|tables| {
                let last = start + chars[start..end].iter().rposition(|ch| *ch != ' ')?;
                (character > 0.0 && tables.last <= last).then_some(last)
            });
            // 각 run의 자연 대시 복원량까지 동일한 문자 전진에 반영한다.
            let mut index = start;
            for (run_index, run) in plan.line.runs.iter().enumerate() {
                for _ in run.text.chars() {
                    let mut style = style_at(index, self.languages[index]);
                    style.extra_word_spacing = plan.spacing(run_index, word);
                    style.extra_char_spacing = if row_end.is_some_and(|last| index >= last) {
                        0.0
                    } else {
                        plan.spacing(run_index, character)
                    };
                    style.extra_dash_advance = dash_plan
                        .as_ref()
                        .and_then(|values| values.get(run_index))
                        .copied()
                        .unwrap_or(dash);
                    style.unjustified_leading_spaces = start + plan.leading_spaces;
                    self.widths[index] =
                        char_width_decision(chars, &cluster_len, index, &style, true)
                            .final_width_px;
                    index += 1;
                }
            }
        }
        self.prefix.clear();
        self.prefix.push(0.0);
        for width in &self.widths {
            self.prefix
                .push(self.prefix.last().copied().unwrap_or(0.0) + width);
        }
    }

    pub(super) fn apply_saved_table_line_spacing(
        &mut self,
        chars: &[char],
        start: usize,
        end: usize,
        correction: f64,
        available_text_width: f64,
        quantum: f64,
    ) {
        let visible_end = chars[start..end]
            .iter()
            .rposition(|ch| *ch != ' ')
            .map_or(start, |position| start + position + 1);
        let spaces = chars[start..visible_end]
            .iter()
            .filter(|ch| **ch == ' ')
            .count();
        if correction <= 0.0
            || spaces == 0
            || self.width(start, visible_end) + correction * spaces as f64
                > available_text_width + quantum
        {
            return;
        }
        for (index, ch) in chars[start..visible_end].iter().enumerate() {
            if *ch == ' ' {
                self.widths[start + index] += correction;
            }
        }
        // 같은 위치를 run 측정과 glyph 렌더링이 소비한다.
        for index in start..self.widths.len() {
            self.prefix[index + 1] = self.prefix[index] + self.widths[index];
        }
    }

    pub(super) fn language(&self, index: usize) -> usize {
        self.languages[index]
    }

    pub(super) fn width(&self, start: usize, end: usize) -> f64 {
        self.prefix[end] - self.prefix[start]
    }

    pub(super) fn positions(&self, start: usize, end: usize) -> Vec<f64> {
        let origin = self.prefix[start];
        self.prefix[start..=end]
            .iter()
            .map(|position| position - origin)
            .collect()
    }
}
