//! 미주 단 재생이 실제 배치 경로에 넘기는 문단과 그 구성.
//!
//! 단 바닥 재생은 전역 문단 번호를 보존하므로 구역의 모든 문단만큼 자리가 있어야 한다.
//! 그러나 재생이 읽는 것은 그 단에 놓인 문단뿐이고 나머지는 빈 문단이다. 재생마다 모든
//! 자리를 새로 만들어 구성하지 않도록, 한 구역의 미주 조판 동안 자리를 이어 쓴다.
//!
//! 이어지는 재생은 대부분 같은 문단을 다시 놓는다. 놓았던 문단의 복제본과 구성을 판 번호와
//! 함께 보관하고, 판이 같은 문단은 다시 복제하거나 구성하지 않는다. 배치 경로가 받는
//! 문단·구성 배열은 재생마다 새로 준비했을 때와 같다.

use crate::renderer::composer::{
    compose_paragraph, compose_paragraph_in_context, ComposedParagraph,
};
use crate::renderer::typeset::{Paragraph, ResolvedStyleSet};
use std::collections::HashMap;

/// 본문 문단의 판 번호. 본문은 구역의 미주 조판 동안 바뀌지 않는다.
/// 미주 문단의 판 번호는 1부터 발급한다(`EndnoteParagraphs`).
pub(super) const BODY_VERSION: u64 = 0;

/// 보관량이 이 수를 넘으면 방금 재생에 쓰지 않은 문단을 버린다.
const KEEP_AT_LEAST: usize = 256;

/// 재생이 단에 놓을 문단 하나.
pub(super) enum Placed<'a> {
    /// 판 번호로 내용을 식별하는 문단. 같은 판을 준비해 두었으면 그것을 쓴다.
    Kept {
        index: usize,
        version: u64,
        source: &'a Paragraph,
    },
    /// 이 재생에서만 쓰는 문단.
    Once {
        index: usize,
        paragraph: Box<Paragraph>,
    },
}

/// 자리에 넣은 문단의 판과, 이번 재생이 쓰지 않는 다른 경로의 구성.
type Carried = (u64, Option<ComposedParagraph>);

/// 한 문단의 한 판을 재생에 쓰려고 준비한 것.
struct Prepared {
    version: u64,
    paragraph: Paragraph,
    /// 단 바닥 재생이 쓰는 구성(`compose_paragraph_in_context`).
    in_context: Option<ComposedParagraph>,
    /// 잉크 범위 재생이 쓰는 구성(`compose_paragraph`).
    portable: Option<ComposedParagraph>,
    last_replay: u64,
}

/// 재생과 재생 사이에는 모든 자리가 빈 문단과 그 구성이다.
#[derive(Default)]
pub(in crate::renderer::typeset) struct ReplaySlots {
    paragraphs: Vec<Paragraph>,
    composed: Vec<ComposedParagraph>,
    /// 빈 문단의 구성. 자리마다 같으므로 한 번만 구성한다.
    empty: Option<ComposedParagraph>,
    empty_portable: Option<ComposedParagraph>,
    /// 전역 문단 번호별로 마지막에 준비한 판.
    kept: HashMap<usize, Prepared>,
    /// 보관한 것을 만든 본문 문단 배열과 스타일. 달라지면 보관한 것을 버린다.
    owner: Option<(usize, usize, usize)>,
    replays: u64,
}

impl ReplaySlots {
    /// 보관한 것이 이 본문과 스타일로 만든 것인지 확인하고 재생 한 번을 시작한다.
    fn begin(&mut self, body: &[Paragraph], styles: &ResolvedStyleSet) {
        let owner = (
            body.as_ptr() as usize,
            body.len(),
            std::ptr::from_ref(styles) as usize,
        );
        if self.owner != Some(owner) {
            self.kept.clear();
            self.paragraphs.clear();
            self.composed.clear();
            self.empty = None;
            self.owner = Some(owner);
        }
        self.replays += 1;
    }

    /// 같은 판을 준비해 두었으면 꺼내고, 아니면 원본을 복제한다.
    /// 보관한 판이 지금 판과 다르면 그 문단은 고쳐진 것이므로 보관한 것을 버린다.
    fn take(&mut self, index: usize, version: u64, source: &Paragraph) -> Prepared {
        match self.kept.remove(&index) {
            Some(prepared) if prepared.version == version => prepared,
            outdated => {
                if outdated.is_some() {
                    crate::diagnostics::perf_counters::record_endnote_replay_refresh();
                }
                Prepared {
                    version,
                    paragraph: source.clone(),
                    in_context: None,
                    portable: None,
                    last_replay: 0,
                }
            }
        }
    }

    fn keep(&mut self, index: usize, mut prepared: Prepared) {
        prepared.last_replay = self.replays;
        self.kept.insert(index, prepared);
    }

    /// 지난 단의 문단이 쌓이지 않게 한다. 무엇을 버리든 재생 결과는 같다.
    fn trim(&mut self, used: usize) {
        if self.kept.len() > KEEP_AT_LEAST.max(used * 4) {
            let current = self.replays;
            self.kept
                .retain(|_, prepared| prepared.last_replay == current);
        }
    }

    /// `len` 개의 자리 가운데 `placed`의 자리만 채워 `measure`에 넘기고 다시 비운다.
    pub(super) fn replay<R>(
        &mut self,
        len: usize,
        body: &[Paragraph],
        placed: Vec<Placed<'_>>,
        styles: &ResolvedStyleSet,
        measure: impl FnOnce(&[Paragraph], &[ComposedParagraph]) -> R,
    ) -> R {
        self.begin(body, styles);
        let placed_count = placed.len();
        let mut prepared_count =
            len.saturating_sub(self.paragraphs.len()) + usize::from(self.empty.is_none());
        let empty = self
            .empty
            .get_or_insert_with(|| compose_paragraph_in_context(&Paragraph::default(), styles))
            .clone();
        self.paragraphs.resize_with(len, Paragraph::default);
        self.composed.resize_with(len, || empty.clone());

        // 자리에 넣은 문단의 번호와, 보관할 문단이면 그 판과 다른 경로의 구성.
        // 같은 자리를 다시 채우면 나중 것이 남으므로 기록도 자리마다 하나만 둔다.
        let mut filled: HashMap<usize, Option<Carried>> = HashMap::with_capacity(placed_count);
        for entry in placed {
            match entry {
                Placed::Kept {
                    index,
                    version,
                    source,
                } => {
                    let prepared = self.take(index, version, source);
                    let composed = prepared.in_context.unwrap_or_else(|| {
                        prepared_count += 1;
                        compose_paragraph_in_context(&prepared.paragraph, styles)
                    });
                    self.paragraphs[index] = prepared.paragraph;
                    self.composed[index] = composed;
                    filled.insert(index, Some((version, prepared.portable)));
                }
                Placed::Once { index, paragraph } => {
                    prepared_count += 1;
                    self.composed[index] = compose_paragraph_in_context(&paragraph, styles);
                    self.paragraphs[index] = *paragraph;
                    filled.insert(index, None);
                }
            }
        }
        crate::diagnostics::perf_counters::record_endnote_replay(prepared_count, placed_count);

        let result = measure(&self.paragraphs, &self.composed);

        for (index, kept) in filled {
            let paragraph = std::mem::take(&mut self.paragraphs[index]);
            let composed = std::mem::replace(&mut self.composed[index], empty.clone());
            if let Some((version, portable)) = kept {
                self.keep(
                    index,
                    Prepared {
                        version,
                        paragraph,
                        in_context: Some(composed),
                        portable,
                        last_replay: 0,
                    },
                );
            }
        }
        self.trim(placed_count);
        result
    }

    /// 잉크 범위 재생: 0번 자리를 빈 문단으로 두고 `placed`를 순서대로 1번 자리부터 놓는다.
    pub(super) fn replay_local<R>(
        &mut self,
        body: &[Paragraph],
        placed: &[(usize, u64, &Paragraph)],
        styles: &ResolvedStyleSet,
        measure: impl FnOnce(&[Paragraph], &[ComposedParagraph]) -> R,
    ) -> R {
        self.begin(body, styles);
        let mut prepared_count = 0usize;
        let empty_portable = self
            .empty_portable
            .get_or_insert_with(|| compose_paragraph(&Paragraph::default()))
            .clone();
        let mut paragraphs: Vec<Paragraph> = Vec::with_capacity(placed.len() + 1);
        let mut composed: Vec<ComposedParagraph> = Vec::with_capacity(placed.len() + 1);
        paragraphs.push(Paragraph::default());
        composed.push(empty_portable);
        let mut others: Vec<Option<ComposedParagraph>> = Vec::with_capacity(placed.len());
        for (index, version, source) in placed {
            let prepared = self.take(*index, *version, source);
            composed.push(prepared.portable.unwrap_or_else(|| {
                prepared_count += 1;
                compose_paragraph(&prepared.paragraph)
            }));
            paragraphs.push(prepared.paragraph);
            others.push(prepared.in_context);
        }
        crate::diagnostics::perf_counters::record_endnote_extent_replay(
            prepared_count,
            placed.len(),
        );

        let result = measure(&paragraphs, &composed);

        let prepared = paragraphs.into_iter().zip(composed).skip(1).zip(others);
        for ((index, version, _), ((paragraph, portable), in_context)) in
            placed.iter().zip(prepared)
        {
            self.keep(
                *index,
                Prepared {
                    version: *version,
                    paragraph,
                    in_context,
                    portable: Some(portable),
                    last_replay: 0,
                },
            );
        }
        self.trim(placed.len());
        result
    }
}
