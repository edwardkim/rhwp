//! Project logical paragraph graphemes across style/language and stored-line splits.
use super::{ComposedParagraph, ComposedTextRun, SpaceMetric};
use crate::renderer::supplemental_metrics::scalar_eligibility;

/// 표시 글자는 같지만 원본 저장 표기에 따라 전진이 다른 글자의 위치.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SourceScalars<'a> {
    literal_figure_spaces: &'a [usize],
    unpaired_surrogates: &'a [(usize, u16)],
    /// 원문 U+00A0 글자가 있는 문단의 제어문자 묶음 빈칸 위치.
    nb_space_controls: Option<&'a [usize]>,
}

impl<'a> SourceScalars<'a> {
    pub(crate) fn of(para: &'a crate::model::paragraph::Paragraph) -> Self {
        Self {
            literal_figure_spaces: &para.literal_figure_spaces,
            unpaired_surrogates: &para.unpaired_surrogates,
            nb_space_controls: para.nb_space_control_indices.as_deref().filter(|controls| {
                // 출처를 기록하지 않은 입력은 종전의 반각 전진을 유지한다.
                para.text.contains('\u{00A0}')
                    && para
                        .text
                        .chars()
                        .enumerate()
                        .any(|(i, ch)| ch == '\u{00A0}' && controls.binary_search(&i).is_err())
            }),
        }
    }

    fn is_empty(self) -> bool {
        self.literal_figure_spaces.is_empty()
            && self.unpaired_surrogates.is_empty()
            && self.nb_space_controls.is_none()
    }

    /// 원문 리터럴 U+2007 인가. HWP 코드 31 과 표시 글자가 같다.
    fn is_literal_figure_space(self, index: usize, ch: char) -> bool {
        ch == '\u{2007}' && self.literal_figure_spaces.binary_search(&index).is_ok()
    }

    /// 제어문자 30 이 아니라 글자로 저장된 U+00A0 인가. 표시 글자가 같다.
    fn is_literal_nb_space(self, index: usize, ch: char) -> bool {
        ch == '\u{00A0}'
            && self
                .nb_space_controls
                .is_some_and(|controls| controls.binary_search(&index).is_err())
    }

    /// 혼자 남은 하위 서로게이트인가. 실제 U+25A1 과 표시 글자가 같지만 전진하지 않는다.
    /// 상위 반쪽은 한컴 2020 Print 에서 `□` 의 전각 전진을 유지한다(19211507 1쪽).
    fn is_unpaired_low_surrogate(self, index: usize, ch: char) -> bool {
        ch == '\u{25A1}'
            && self
                .unpaired_surrogates
                .binary_search_by_key(&index, |&(position, _)| position)
                .is_ok_and(|found| is_low_surrogate(self.unpaired_surrogates[found].1))
    }
}

/// UTF-16 하위 서로게이트 코드 단위인가.
pub(crate) fn is_low_surrogate(unit: u16) -> bool {
    (0xDC00..=0xDFFF).contains(&unit)
}

/// Logical scalar eligibility prepared once, before token/style subdivision.
pub(crate) struct ParagraphMetricScope<'a>(
    Option<Vec<bool>>,
    SpaceMetric,
    &'a [char],
    SourceScalars<'a>,
);

impl<'a> ParagraphMetricScope<'a> {
    pub(crate) fn allows(&self, index: usize) -> bool {
        self.0
            .as_ref()
            .is_none_or(|mask| mask.get(index).copied().unwrap_or(false))
    }
    pub(crate) fn new(chars: &'a [char], styles: &super::ResolvedStyleSet) -> Self {
        match Self::try_new(
            chars,
            styles,
            &crate::renderer::style_resolver::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }
    pub(crate) fn try_new<S: crate::renderer::style_resolver::storage::Storage>(
        chars: &'a [char],
        styles: &super::ResolvedStyleSet,
        storage: &S,
    ) -> Result<Self, S::Error> {
        let mask = if styles.supplemental_metrics.is_some() {
            let text = storage.chars(chars.iter().copied())?;
            Some(crate::renderer::supplemental_metrics::try_scalar_eligibility(&text, storage)?)
        } else {
            None
        };
        Ok(Self(
            mask,
            SpaceMetric::Stored,
            chars,
            SourceScalars::default(),
        ))
    }

    pub(crate) fn with_space_metric(mut self, metric: SpaceMetric) -> Self {
        self.1 = metric;
        self
    }

    pub(crate) fn with_source_scalars(mut self, scalars: SourceScalars<'a>) -> Self {
        self.3 = scalars;
        self
    }

    pub(crate) fn style(
        &self,
        styles: &super::ResolvedStyleSet,
        id: u32,
        lang: usize,
        index: usize,
    ) -> super::TextStyle {
        match self.try_style(
            styles,
            id,
            lang,
            index,
            &crate::renderer::style_resolver::storage::Unbounded,
        ) {
            Ok(style) => style,
            Err(never) => match never {},
        }
    }
    pub(crate) fn try_style<S: crate::renderer::style_resolver::storage::Storage>(
        &self,
        styles: &super::ResolvedStyleSet,
        id: u32,
        lang: usize,
        index: usize,
        storage: &S,
    ) -> Result<super::TextStyle, S::Error> {
        let mut style = self.2.get(index).map_or_else(
            || crate::renderer::layout::try_resolved_to_text_style(styles, id, lang, storage),
            |&ch| super::punctuation_slots::try_character_style(ch, lang, styles, id, storage),
        )?;
        if !self.allows(index) {
            style.supplemental_metrics = None;
        }
        if let Some(&ch) = self.2.get(index) {
            style.literal_figure_space = self.3.is_literal_figure_space(index, ch);
            style.unpaired_low_surrogate = self.3.is_unpaired_low_surrogate(index, ch);
            if self.3.is_literal_nb_space(index, ch) {
                style.literal_nb_space_em = styles.literal_nb_space_em(id);
            }
        }
        if style.literal_figure_space {
            style.literal_figure_space_em = styles.literal_figure_space_em(id, lang);
        }
        styles
            .word_spacing
            .metric_at(self.2, index)
            .unwrap_or(self.1)
            .apply_to_style(&mut style);
        // 이 scope는 새 줄의 채움·분할·투영을 측정한다.
        style.regenerated_font_metrics = true;
        Ok(style)
    }
}

pub(super) fn preserve_boundaries(
    composed: &mut ComposedParagraph,
    text: &str,
    styles: Option<&super::ResolvedStyleSet>,
) {
    let allowed = scalar_eligibility(text);
    if allowed.iter().all(|&value| value) {
        return;
    }
    for line in &mut composed.lines {
        let mut offset = line.char_start;
        let mut runs = Vec::new();
        for run in std::mem::take(&mut line.runs) {
            if run.footnote_marker.is_some() || run.inserted_control_text {
                runs.push(ComposedTextRun {
                    supplemental_metrics_blocked: true,
                    ..run
                });
                continue;
            }
            let len = run.text.chars().count();
            let end = offset.saturating_add(len);
            if run.display_text.is_some() || run.char_overlap.is_some() {
                runs.push(ComposedTextRun {
                    supplemental_metrics_blocked: true,
                    ..run
                });
            } else if styles.is_some_and(|styles| !uses_registered_metric(&run, styles)) {
                // An unrelated supplemental entry must not subdivide this nominal run.
                runs.push(run);
            } else if let Some(mask) = allowed.get(offset..end) {
                split_run(run, mask, &mut runs);
            } else {
                // A synthetic/unmapped run cannot prove source membership.
                runs.push(ComposedTextRun {
                    supplemental_metrics_blocked: true,
                    ..run
                });
            }
            offset = end;
        }
        line.runs = runs;
    }
}

fn uses_registered_metric(run: &ComposedTextRun, styles: &super::ResolvedStyleSet) -> bool {
    let style = run.text_style(styles);
    let Some(snapshot) = &style.supplemental_metrics else {
        return false;
    };
    run.text.chars().any(|ch| {
        let Some(entry) = snapshot.lookup(snapshot.context(), &style, ch) else {
            return false;
        };
        super::super::layout::trace_char_width_decisions(&ch.to_string(), &style)
            .iter()
            .any(|decision| decision.width_source == entry.width_source())
    })
}

fn split_run(run: ComposedTextRun, allowed: &[bool], output: &mut Vec<ComposedTextRun>) {
    if let Some(&first) = allowed.first() {
        if allowed.iter().all(|&value| value == first) {
            output.push(ComposedTextRun {
                supplemental_metrics_blocked: !first,
                ..run
            });
            return;
        }
    }
    let mut boundaries = run
        .text
        .char_indices()
        .map(|(byte, _)| byte)
        .collect::<Vec<_>>();
    boundaries.push(run.text.len());
    let mut start = 0;
    for end in 1..=allowed.len() {
        if end == allowed.len() || allowed[end] != allowed[start] {
            output.push(ComposedTextRun {
                text: run.text[boundaries[start]..boundaries[end]].to_owned(),
                supplemental_metrics_blocked: !allowed[start],
                ..run.clone()
            });
            start = end;
        }
    }
    if allowed.is_empty() {
        output.push(run);
    }
}

/// 표시 글자만으로 알 수 없는 원본 표기를 표시 변환 전에 런에 전달한다.
pub(super) fn preserve_source_scalars(composed: &mut ComposedParagraph, scalars: SourceScalars) {
    match preserve_source_scalars_with_storage(composed, scalars, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
pub(super) fn preserve_source_scalars_with_storage<S: crate::storage::Storage>(
    composed: &mut ComposedParagraph,
    scalars: SourceScalars,
    storage: &S,
) -> Result<(), S::Error> {
    if scalars.is_empty() {
        return Ok(());
    }
    for line in &mut composed.lines {
        let mut offset = line.char_start;
        let mut output = Vec::new();
        for run in std::mem::take(&mut line.runs) {
            let count = run.source_scalar_count();
            if count == 0 || !run.text.contains(['\u{2007}', '\u{25A1}', '\u{00A0}']) {
                offset += count;
                storage.push(&mut output, run)?;
                continue;
            }
            let mut boundaries: Vec<usize> =
                storage.collect(run.text.char_indices().map(|(byte, _)| byte))?;
            storage.push(&mut boundaries, run.text.len())?;
            // 묶음 빈칸이 아닌 글자는 앞 출처를 이어받아 런을 더 나누지 않는다.
            let mut nb_space = run
                .text
                .chars()
                .enumerate()
                .find(|&(_, ch)| ch == '\u{00A0}')
                .is_some_and(|(i, ch)| scalars.is_literal_nb_space(offset + i, ch));
            let flags: Vec<(bool, bool, bool)> =
                storage.collect(run.text.chars().enumerate().map(|(i, ch)| {
                    if ch == '\u{00A0}' {
                        nb_space = scalars.is_literal_nb_space(offset + i, ch);
                    }
                    (
                        scalars.is_literal_figure_space(offset + i, ch),
                        scalars.is_unpaired_low_surrogate(offset + i, ch),
                        nb_space,
                    )
                }))?;
            let mut start = 0;
            for end in 1..=flags.len() {
                if end == flags.len() || flags[end] != flags[start] {
                    storage.push(
                        &mut output,
                        ComposedTextRun {
                            text: storage.string(&run.text[boundaries[start]..boundaries[end]])?,
                            literal_figure_space: flags[start].0,
                            unpaired_low_surrogate: flags[start].1,
                            literal_nb_space: flags[start].2,
                            literal_soft_hyphen: run.literal_soft_hyphen,
                            ..crate::storage::try_clone(&run, storage)?
                        },
                    )?;
                    start = end;
                }
            }
            offset += count;
        }
        line.runs = output;
    }
    Ok(())
}
