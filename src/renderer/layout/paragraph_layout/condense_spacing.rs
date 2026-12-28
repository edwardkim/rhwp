//! 비분배 줄의 수용 예산을 원 글자 대신 내부 공백에 배정한다.

use super::{
    effective_text_for_metrics, estimate_text_width_exact, LeadingSpacePlan, ResolvedStyleSet,
};
use crate::renderer::{
    composer::{condense_space_budget_for_px, whole_space_savings_hwp},
    hwpunit_to_px,
    space_compression::SpaceCompression,
};

pub(super) struct CondensePlan {
    pub runs: Vec<Option<SpaceCompression>>,
    pub saving_px: f64,
}

impl CondensePlan {
    pub fn prepare(
        line: &LeadingSpacePlan<'_>,
        styles: &ResolvedStyleSet,
        percent: u8,
        fit_width: f64,
        available: f64,
        dpi: f64,
    ) -> Option<Self> {
        let needed = fit_width - available;
        if percent == 0
            || percent > 75
            || needed <= 0.0
            || !needed.is_finite()
            || dpi <= 0.0
            || !dpi.is_finite()
        {
            return None;
        }
        let chars = line.spacing_chars();
        let end = chars.iter().rposition(|(ch, _)| *ch != ' ')? + 1;
        let mut position = 0;
        let mut entries = Vec::new();
        let mut budget = 0i64;
        for (index, run) in line.line.runs.iter().enumerate() {
            let text = effective_text_for_metrics(run);
            let field = line.body_field_runs.get(index).copied().unwrap_or(false);
            let length = if field { 1 } else { text.chars().count() };
            let eligible_end = end.saturating_sub(position).min(length);
            position += length;
            if index < line.natural_prefix_runs || field || run.char_overlap.is_some() {
                entries.push(None);
                continue;
            }
            // 원자적 표시 투영에서 새 공백 기회를 추측하지 않는다.
            if text.chars().count() != run.source_scalar_count() && text.contains(' ') {
                return None;
            }
            let count = text
                .chars()
                .take(eligible_end)
                .filter(|ch| *ch == ' ')
                .count();
            if count == 0 {
                entries.push(None);
                continue;
            }
            let style = run.text_style(styles);
            let natural = estimate_text_width_exact(" ", &style);
            let mut untracked = style;
            untracked.letter_spacing = 0.0;
            if let Some(latin) = untracked.ascii_punct_latin.as_mut() {
                latin.letter_spacing = 0.0;
            }
            let allowed = condense_space_budget_for_px(
                estimate_text_width_exact(" ", &untracked),
                percent,
                dpi,
            );
            if !natural.is_finite() || natural <= 0.0 || allowed <= 0 {
                return None;
            }
            budget += allowed * count as i64;
            entries.push(Some((eligible_end, count, allowed, natural)));
        }
        if needed > hwpunit_to_px(whole_space_savings_hwp(budget), dpi) {
            return None;
        }
        let share = needed / budget as f64;
        let mut runs = Vec::new();
        let mut saving_px = 0.0;
        for entry in entries {
            if let Some((end, count, allowed, natural)) = entry {
                let reduction_px = allowed as f64 * share;
                if reduction_px >= natural {
                    return None;
                }
                saving_px += reduction_px * count as f64;
                runs.push(Some(SpaceCompression {
                    start: 0,
                    end,
                    reduction_px,
                    every_glyph: false,
                }));
            } else {
                runs.push(None);
            }
        }
        Some(Self { runs, saving_px })
    }

    /// 저장 오른쪽 탭 뒤 내용이 오른쪽 여백을 넘은 줄. 한/글은 탭 앞 내용과 탭 전진은 그대로 두고
    /// 탭 뒤 글자 사이(n−1곳)만 똑같이 줄여 마지막 글자가 여백에서 끝나게 한다. 넘침이 크면
    /// 전진이 음수가 되어 글자가 겹치거나 뒤로 간다(한/글 2020: 새터민 보고서 21쪽 차례의
    /// 쪽 번호 — 두 자리든 세 자리든 마지막 숫자 원점이 638.9px 로 같고, 세 자리의 간격은
    /// 2.1·2.2px 로 고르다).
    pub fn after_right_tab(
        line: &LeadingSpacePlan<'_>,
        fit_width: f64,
        available: f64,
    ) -> Option<Self> {
        let needed = fit_width - available;
        if needed <= 0.0 || !needed.is_finite() {
            return None;
        }
        let runs = &line.line.runs;
        let tab_run = runs.iter().rposition(|run| run.text.contains('\t'))?;
        let mut spans = Vec::with_capacity(runs.len());
        let mut glyphs = 0usize;
        for (index, run) in runs.iter().enumerate() {
            let text = effective_text_for_metrics(run);
            let length = text.chars().count();
            let start = match index.cmp(&tab_run) {
                std::cmp::Ordering::Less => length,
                std::cmp::Ordering::Equal => text[..text.rfind('\t')? + 1].chars().count(),
                std::cmp::Ordering::Greater => 0,
            };
            let field = line.body_field_runs.get(index).copied().unwrap_or(false);
            if index >= tab_run
                && (field
                    || run.char_overlap.is_some()
                    || text
                        .chars()
                        .skip(start)
                        .any(|ch| ch.is_control() || ch == '\u{fffc}'))
            {
                return None;
            }
            glyphs += length - start;
            spans.push((start, length));
        }
        let gaps = glyphs.checked_sub(1).filter(|gaps| *gaps > 0)?;
        let reduction_px = needed / gaps as f64;
        // 마지막 글자 뒤에는 줄일 간격이 없다.
        let last = spans.iter().rposition(|(start, end)| end > start)?;
        spans[last].1 -= 1;
        Some(Self {
            runs: spans
                .into_iter()
                .map(|(start, end)| {
                    (end > start).then_some(SpaceCompression {
                        start,
                        end,
                        reduction_px,
                        every_glyph: true,
                    })
                })
                .collect(),
            saving_px: needed,
        })
    }
}
