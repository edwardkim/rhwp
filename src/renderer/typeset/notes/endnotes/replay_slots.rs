//! 미주 단 재생이 실제 배치 경로에 넘기는 전역 색인 문단과 그 구성.
//!
//! 배치 경로는 전역 문단 번호로 자리를 찾으므로 구역의 모든 문단만큼 자리가 있어야 한다.
//! 그러나 재생이 읽는 것은 그 단에 놓인 문단뿐이고 나머지는 빈 문단이다. 재생마다 모든
//! 자리를 새로 만들어 구성하지 않도록, 한 구역의 미주 조판 동안 자리를 이어 쓴다.

use crate::renderer::composer::{compose_paragraph_in_context, ComposedParagraph};
use crate::renderer::typeset::{Paragraph, ResolvedStyleSet};

/// 재생과 재생 사이에는 모든 자리가 빈 문단과 그 구성이다.
#[derive(Default)]
pub(in crate::renderer::typeset) struct ReplaySlots {
    paragraphs: Vec<Paragraph>,
    composed: Vec<ComposedParagraph>,
    /// 빈 문단의 구성. 자리마다 같으므로 한 번만 구성한다.
    empty: Option<ComposedParagraph>,
}

impl ReplaySlots {
    /// `len` 개의 자리 가운데 `placed`의 자리만 채워 `measure`에 넘기고 다시 비운다.
    pub(super) fn replay<R>(
        &mut self,
        len: usize,
        placed: Vec<(usize, Paragraph)>,
        styles: &ResolvedStyleSet,
        measure: impl FnOnce(&[Paragraph], &[ComposedParagraph]) -> R,
    ) -> R {
        let prepared = placed.len()
            + len.saturating_sub(self.paragraphs.len())
            + usize::from(self.empty.is_none());
        crate::diagnostics::perf_counters::record_endnote_replay(prepared, placed.len());
        let empty = &*self
            .empty
            .get_or_insert_with(|| compose_paragraph_in_context(&Paragraph::default(), styles));
        self.paragraphs.resize_with(len, Paragraph::default);
        self.composed.resize_with(len, || empty.clone());

        let filled: Vec<usize> = placed.iter().map(|(index, _)| *index).collect();
        for (index, paragraph) in placed {
            self.composed[index] = compose_paragraph_in_context(&paragraph, styles);
            self.paragraphs[index] = paragraph;
        }
        let result = measure(&self.paragraphs, &self.composed);
        for index in filled {
            self.paragraphs[index] = Paragraph::default();
            self.composed[index] = empty.clone();
        }
        result
    }
}
