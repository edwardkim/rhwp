//! 각주 예약의 Query와 현재/완료 쪽 반영 Command. 전역 state 캡슐화는 R5에서 연결한다.

use crate::renderer::typeset::{FootnoteFragment, FootnoteRef, FootnoteSource, TypesetState};

/// 본문 각주의 줄이 남은 공간에 드는지 볼 때 허용하는 px 환산 오차(약 4 HU).
/// 한/글은 HWPUNIT 으로 비교해 13 HU 만 넘쳐도 그 줄을 다음 쪽으로 넘긴다(문서 #1262 107쪽).
const OWN_LINE_NOTE_TOLERANCE_PX: f64 = 0.05;
/// [`TypesetState::footnote_fragment_fits_current_page`] 의 공용 여유.
const FRAGMENT_FIT_TOLERANCE_PX: f64 = 0.5;

impl TypesetState {
    pub(in crate::renderer::typeset) fn has_deferred_body_footnotes(&self) -> bool {
        !self.data.deferred_body_footnotes.is_empty()
    }

    pub(in crate::renderer::typeset) fn defer_body_footnote_for_next_page(
        &mut self,
        note: FootnoteRef,
        height: f64,
    ) {
        self.defer_splittable_body_footnote(note, height, Vec::new(), None);
    }

    /// 다음 쪽으로 넘기는 각주 조각. `lines` 는 각주 전체를 펼친 줄의
    /// (줄 높이, 줄간격)이며, 비어 있으면 조각을 통째로만 옮긴다.
    /// `source` 가 있으면 너비가 다른 단에서 그 단 폭으로 다시 나눈다.
    fn defer_splittable_body_footnote(
        &mut self,
        note: FootnoteRef,
        height: f64,
        lines: Vec<(f64, f64)>,
        source: Option<std::sync::Arc<Vec<crate::model::paragraph::Paragraph>>>,
    ) {
        let width = self.footnote_area_width();
        self.data
            .deferred_body_footnotes
            .push(DeferredBodyFootnote {
                note,
                height,
                lines,
                width,
                source,
            });
    }

    /// 각 단 아래 각주를 너비가 다른 단에 이을 수 있으면, 그 단에서 각주를 다시 나눌 스타일을 둔다.
    /// 구역 조판마다 한 번만 복제한다.
    pub(in crate::renderer::typeset) fn prepare_note_refold(
        &mut self,
        styles: &crate::renderer::typeset::ResolvedStyleSet,
        dpi: f64,
    ) -> bool {
        if !self.footnote_frame_policy().continues_in_next_column() {
            return false;
        }
        let layout = self
            .data
            .current_zone_layout
            .as_ref()
            .unwrap_or(&self.data.layout);
        let widths = layout.column_areas.iter().map(|area| area.width);
        let (low, high) = widths.fold((f64::MAX, f64::MIN), |(low, high), width| {
            (low.min(width), high.max(width))
        });
        if high - low <= 0.5 {
            return false;
        }
        if self.data.note_refold.is_none() {
            self.data.note_refold = Some(NoteRefold {
                styles: std::sync::Arc::new(styles.clone()),
                dpi,
            });
        }
        true
    }

    /// 이어받은 조각을 지금 각주 영역 폭으로 다시 나눈다(한/글 12.30). 폭이 같거나 다시 나눌
    /// 원본이 없으면 그대로 둔다. 다시 나눈 줄은 조각의 줄 축(`FootnoteFragment::refold`)이 된다.
    fn refold_deferred_footnote(&self, deferred: DeferredBodyFootnote) -> DeferredBodyFootnote {
        let width = self.footnote_area_width();
        let (Some(refold), Some(source)) =
            (self.data.note_refold.as_ref(), deferred.source.as_ref())
        else {
            return deferred;
        };
        if deferred.lines.is_empty() || (width - deferred.width).abs() <= 0.5 {
            return deferred;
        }
        let fragment = deferred.note.fragment.unwrap_or(FootnoteFragment {
            start_line: 0,
            end_line: deferred.lines.len(),
            draw_separator: true,
            draw_number: true,
            refold: None,
        });
        // 지금 줄 축에서 조각의 첫 줄이 시작하는 글자부터 다시 나눈다.
        let current = fragment.refold.map(|at| {
            crate::renderer::footnote_frames::refold_note_paragraphs(
                source,
                at,
                deferred.width,
                &refold.styles,
                refold.dpi,
            )
            .0
        });
        let Some(at) = current
            .as_deref()
            .unwrap_or(source)
            .iter()
            .enumerate()
            .flat_map(|(index, para)| {
                (0..para.line_segs.len()).map(move |line| (index, para.line_seg_text_start(line)))
            })
            .nth(fragment.start_line)
        else {
            return deferred;
        };
        let (paragraphs, start_line) = crate::renderer::footnote_frames::refold_note_paragraphs(
            source,
            at,
            width,
            &refold.styles,
            refold.dpi,
        );
        let mut lines = Vec::new();
        for para in &paragraphs {
            let composed = crate::renderer::composer::compose_paragraph(para);
            if composed.lines.is_empty() || composed.lines.len() != para.line_segs.len() {
                return deferred;
            }
            lines.extend(composed.lines.iter().map(|line| {
                (
                    crate::renderer::hwpunit_to_px(line.line_height, refold.dpi),
                    crate::renderer::hwpunit_to_px(line.line_spacing, refold.dpi),
                )
            }));
        }
        if start_line >= lines.len() {
            return deferred;
        }
        let end_line = lines.len();
        DeferredBodyFootnote {
            note: FootnoteRef {
                fragment: Some(FootnoteFragment {
                    start_line,
                    end_line,
                    refold: Some(at),
                    ..fragment
                }),
                ..deferred.note
            },
            height: note_lines_fragment_height(&lines, start_line, end_line),
            lines,
            width,
            source: deferred.source,
        }
    }

    /// 쪽 전환을 확정한 뒤 다음 각주 lane의 같은 조각 높이를 fit과 paint에 예약한다.
    /// 앞 쪽에 남은 본문을 각주 suffix의 쪽으로 먼저 옮기지 않는다.
    pub(in crate::renderer::typeset) fn drain_deferred_body_footnotes(&mut self) {
        match self.drain_deferred_body_footnotes_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn drain_deferred_body_footnotes_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        let mut queue = std::mem::take(&mut self.data.deferred_body_footnotes).into_iter();
        while let Some(deferred) = queue.next() {
            let deferred = self.refold_deferred_footnote(deferred);
            let draw_separator = deferred
                .note
                .fragment
                .map_or(true, |fragment| fragment.draw_separator);
            // 이어받은 조각도 이 쪽 각주 영역보다 길면 한/글처럼 들어가는 줄까지만
            // 이 쪽에 두고, 남은 줄과 뒤 번호는 다시 다음 쪽 각주 영역으로 넘긴다.
            if let Some((head, tail)) = self.split_deferred_footnote_for_current_page(&deferred) {
                self.record_current_footnote_with_storage(head.note, storage)?;
                self.add_footnote_fragment_height(head.height, draw_separator);
                self.data.deferred_body_footnotes.push(tail);
                self.data.deferred_body_footnotes.extend(queue);
                break;
            }
            self.record_current_footnote_with_storage(deferred.note, storage)?;
            self.add_footnote_fragment_height(deferred.height, draw_separator);
        }
        Ok(())
    }

    /// 미룬 조각이 현재 쪽에 다 들어가지 않을 때, 들어가는 가장 긴 앞 줄 조각과 남은 조각.
    /// 줄 메트릭이 없거나 한 줄도 들어가지 않으면 종전처럼 통째로 둔다.
    fn split_deferred_footnote_for_current_page(
        &self,
        deferred: &DeferredBodyFootnote,
    ) -> Option<(DeferredBodyFootnote, DeferredBodyFootnote)> {
        if deferred.lines.is_empty() {
            return None;
        }
        let fragment =
            deferred
                .note
                .fragment
                .unwrap_or(crate::renderer::pagination::FootnoteFragment {
                    start_line: 0,
                    end_line: deferred.lines.len(),
                    draw_separator: true,
                    draw_number: true,
                    refold: None,
                });
        let start = fragment.start_line;
        let end = fragment.end_line.min(deferred.lines.len());
        let fits = |height: f64| {
            self.footnote_fragment_fits_current_page(height, fragment.draw_separator, 0.0)
        };
        if start >= end || fits(deferred.height) {
            return None;
        }
        let split_line = (start + 1..end)
            .rev()
            .find(|&split| fits(note_lines_fragment_height(&deferred.lines, start, split)))?;
        let with_fragment = |fragment| FootnoteRef {
            fragment: Some(fragment),
            ..deferred.note.clone()
        };
        Some((
            DeferredBodyFootnote {
                note: with_fragment(crate::renderer::pagination::FootnoteFragment {
                    end_line: split_line,
                    ..fragment
                }),
                height: note_lines_fragment_height(&deferred.lines, start, split_line),
                lines: Vec::new(),
                width: deferred.width,
                source: None,
            },
            DeferredBodyFootnote {
                note: with_fragment(crate::renderer::pagination::FootnoteFragment {
                    start_line: split_line,
                    end_line: end,
                    draw_separator: true,
                    draw_number: false,
                    refold: fragment.refold,
                }),
                height: note_lines_fragment_height(&deferred.lines, split_line, end),
                lines: deferred.lines.clone(),
                width: deferred.width,
                source: deferred.source.clone(),
            },
        ))
    }

    /// 각주 높이 추가
    pub(in crate::renderer::typeset) fn add_footnote_height(&mut self, height: f64) {
        self.add_footnote_fragment_height(height, true);
    }

    /// 각주 조각 높이 추가. 물리 쪽의 구분선은 표시 플래그에 따라 한 번만 예약한다.
    pub(in crate::renderer::typeset) fn add_footnote_fragment_height(
        &mut self,
        height: f64,
        draw_separator: bool,
    ) {
        if self.add_scoped_footnote_height(height, draw_separator) {
            return;
        }
        // [#2097 진단] 각주 예약 시점 — 동작 불변.
        if std::env::var("RHWP_DIAG_FN").is_ok() {
            eprintln!(
                "DIAG_FN add h={:.1} cur_total={:.1} page={} cur_h={:.1} first={}",
                height,
                self.data.current_footnote_height,
                self.data.pages.len() + 1,
                self.data.current_height,
                self.data.is_first_footnote_on_page
            );
        }
        if self.data.is_first_footnote_on_page {
            if draw_separator {
                self.data.current_footnote_height += self.data.footnote_separator_overhead;
                self.data.current_page_has_footnote_separator = true;
            }
            self.data.is_first_footnote_on_page = false;
        } else {
            // 번호 없는 tail이 page의 첫 각주였고, 뒤의 일반 note가 처음으로
            // separator를 요구하는 경우다. layout은 footnote 전체 중 하나라도
            // draw_separator이면 선을 그리므로, reservation도 같은 시점에 한 번
            // 보충해야 본문/FootnoteArea 충돌이 생기지 않는다.
            if draw_separator && !self.data.current_page_has_footnote_separator {
                self.data.current_footnote_height += self.data.footnote_separator_overhead;
                self.data.current_page_has_footnote_separator = true;
            }
            self.data.current_footnote_height += self.data.footnote_between_notes_margin;
        }
        self.data.current_footnote_height += height;
        self.sync_current_page_footnote_area();
    }

    /// 하나의 각주 fragment를 현재 page에 더했을 때의 높이.
    ///
    /// 일반 note와 달리 continuation tail은 separator 없이 시작할 수 있으므로,
    /// queue fit 판정은 `projected_footnote_height`의 "첫 note면 separator" 가정이
    /// 아니라 실제 fragment flag를 사용해야 한다.
    pub(in crate::renderer::typeset) fn projected_footnote_fragment_height(
        &self,
        content_height: f64,
        draw_separator: bool,
    ) -> f64 {
        self.data.current_footnote_height
            + if self.data.is_first_footnote_on_page {
                0.0
            } else {
                self.data.footnote_between_notes_margin
            }
            + if draw_separator && !self.data.current_page_has_footnote_separator {
                self.data.footnote_separator_overhead
            } else {
                0.0
            }
            + content_height
    }

    /// 현재 page의 body/각주 lane에 새 각주 fragment가 들어가는지 판정한다.
    ///
    /// `overlap_guard`는 table fragment처럼 pagination의 flow origin과 실제 paint
    /// 하단이 어긋날 수 있는 경로에서만 사용한다. 후보 식별과 fit을 분리해 caller가
    /// 현재 page에 각주를 추가해도 되는지를 같은 식으로 판정하게 한다.
    pub(in crate::renderer::typeset) fn footnote_fragment_fits_current_page(
        &self,
        content_height: f64,
        draw_separator: bool,
        overlap_guard: f64,
    ) -> bool {
        let footnote_only_capacity = (self.base_available_height()
            - self.data.current_zone_y_offset
            - self.data.current_bottom_fixed_exclusion)
            .max(0.0);
        if let Some(fits) = self.uncharged_footnote_frame_fits(
            content_height,
            draw_separator,
            footnote_only_capacity,
        ) {
            return fits;
        }
        let projected = self.projected_footnote_fragment_height(content_height, draw_separator);
        let page_available = (self.base_available_height()
            - projected.max(0.0)
            - self.data.current_zone_y_offset
            - self.data.current_bottom_fixed_exclusion)
            .max(0.0);

        projected.max(0.0) <= footnote_only_capacity + 0.5
            && self.data.current_height + overlap_guard
                <= page_available + FRAGMENT_FIT_TOLERANCE_PX
    }

    pub(in crate::renderer::typeset) fn reserve_painted_footnote_area(&mut self, height: f64) {
        self.data.current_footnote_height = height;
        self.data.current_footnote_body_bottom_reserved = true;
        self.sync_current_page_footnote_area();
    }

    /// 조회와 확정이 같은 구분선·각주 사이 간격을 예약한다.
    fn completed_page_note_added_height(
        &self,
        page_idx: usize,
        content_height: f64,
    ) -> Option<f64> {
        let page = self.data.pages.get(page_idx)?;
        let has_separator = page.footnotes.iter().any(|note| {
            note.fragment
                .map(|fragment| fragment.draw_separator)
                .unwrap_or(true)
        });
        Some(
            content_height
                + if has_separator {
                    0.0
                } else {
                    self.data.footnote_separator_overhead
                }
                + if page.footnotes.is_empty() {
                    0.0
                } else {
                    self.data.footnote_between_notes_margin
                },
        )
    }

    /// 완료된 표시 쪽의 마지막 본문 조각과 새 각주가 같은 물리 예산에 들어야 한다.
    /// 저장 좌표나 줄간격을 다시 추측하지 않고 수용한 조각의 확정 점유 끝을 쓴다.
    pub(in crate::renderer::typeset) fn completed_body_fragment_note_fits(
        &self,
        page_idx: usize,
        col_idx: usize,
        para_idx: usize,
        content_height: f64,
    ) -> bool {
        let Some(page) = self.data.pages.get(page_idx) else {
            return false;
        };
        let Some(column) = page.column_contents.get(col_idx) else {
            return false;
        };
        let Some(crate::renderer::pagination::PageItem::PartialParagraph {
            para_index,
            end_line,
            ..
        }) = column.items.last()
        else {
            return false;
        };
        if *para_index != para_idx {
            return false;
        }
        let Some(bottom) = self
            .data
            .paragraph_fragment_content_bottoms
            .get(&(*para_index, *end_line))
        else {
            return false;
        };
        let Some(added) = self.completed_page_note_added_height(page_idx, content_height) else {
            return false;
        };
        let projected = page.layout.footnote_area.height.max(0.0) + added;
        bottom.content_bottom + column.zone_y_offset
            <= page.layout.body_area.height - projected + 0.5
    }

    /// 분할 문단의 표시가 든 완료 쪽에 통째 각주를 소급 등록한다.
    /// 소유·공존 가능 여부는 호출자가 입증하고 이 명령은 같은 예약량을 확정한다.
    pub(in crate::renderer::typeset) fn add_footnote_to_completed_page(
        &mut self,
        page_idx: usize,
        number: u16,
        source: FootnoteSource,
        content_height: f64,
    ) -> bool {
        let Some(added_height) = self.completed_page_note_added_height(page_idx, content_height)
        else {
            return false;
        };
        let Some(page) = self.data.pages.get_mut(page_idx) else {
            return false;
        };
        let existing_height = page.layout.footnote_area.height.max(0.0);
        page.footnotes.push(FootnoteRef {
            column_index: 0,
            number,
            source,
            fragment: None,
        });
        page.layout
            .update_footnote_area(existing_height + added_height);
        true
    }

    /// 이미 완료된 page에 두 줄 native HWP5 각주의 첫 fragment를 소급 등록한다.
    pub(in crate::renderer::typeset) fn add_footnote_fragment_to_completed_page(
        &mut self,
        page_idx: usize,
        number: u16,
        source: FootnoteSource,
        fragment: FootnoteFragment,
        content_height: f64,
    ) -> bool {
        let data = &mut *self.data;
        let Some(page) = data.pages.get_mut(page_idx) else {
            return false;
        };
        let first = page.footnotes.is_empty();
        let has_separator = page.footnotes.iter().any(|footnote| {
            footnote
                .fragment
                .map(|existing| existing.draw_separator)
                .unwrap_or(true)
        });
        let existing_height = page.layout.footnote_area.height.max(0.0);
        page.footnotes.push(FootnoteRef {
            column_index: 0,
            number,
            source,
            fragment: Some(fragment),
        });
        let added_height = content_height
            + if fragment.draw_separator && !has_separator {
                data.footnote_separator_overhead
            } else {
                0.0
            }
            + if !first {
                data.footnote_between_notes_margin
            } else {
                0.0
            };
        page.layout
            .update_footnote_area(existing_height + added_height);
        true
    }

    pub(in crate::renderer::typeset) fn projected_footnote_height(
        &self,
        note_content_height: f64,
        note_count: usize,
    ) -> f64 {
        self.projected_footnote_height_in_frame(note_content_height, note_count, false)
    }

    /// 새 쪽의 각주 영역에는 앞 쪽의 본문 각주와 구분선을 이어 붙이지 않는다.
    pub(in crate::renderer::typeset) fn projected_fresh_footnote_height(
        &self,
        note_content_height: f64,
        note_count: usize,
    ) -> f64 {
        self.projected_footnote_height_in_frame(note_content_height, note_count, true)
    }

    fn projected_footnote_height_in_frame(
        &self,
        note_content_height: f64,
        note_count: usize,
        fresh: bool,
    ) -> f64 {
        if let Some(height) =
            self.projected_scoped_footnote_height(note_content_height, note_count, fresh)
        {
            return height;
        }
        let current_height = if fresh {
            0.0
        } else {
            self.data.current_footnote_height
        };
        if note_count == 0 {
            return current_height;
        }
        let separator = if !fresh && self.data.current_page_has_footnote_separator {
            0.0
        } else {
            self.data.footnote_separator_overhead
        };
        let between_count = if fresh || self.data.is_first_footnote_on_page {
            note_count.saturating_sub(1)
        } else {
            note_count
        };
        current_height
            + separator
            + self.data.footnote_between_notes_margin * between_count as f64
            + note_content_height
    }

    pub(in crate::renderer::typeset) fn sync_current_page_footnote_area(&mut self) {
        let data = &mut *self.data;
        if data.current_footnote_height <= 0.0 {
            return;
        }
        if let Some(page) = data.pages.last_mut() {
            page.layout
                .update_footnote_area(data.current_footnote_height);
        }
    }

    pub(in crate::renderer::typeset) fn replace_own_line_notes(
        &mut self,
        notes: Vec<crate::renderer::typeset::OwnLineNote>,
    ) {
        self.data.own_line_notes = notes;
    }

    /// 이미 등록한 각주 위에 `notes` 를 차례로 더했을 때 본문 가용 높이가 줄어드는 양.
    /// 실제 예약(`add_footnote_fragment_height`)과 같은 구분선·각주 사이 간격을 쓴다.
    pub(in crate::renderer::typeset) fn own_line_note_cost<'a>(
        &self,
        notes: impl Iterator<Item = &'a crate::renderer::typeset::OwnLineNote>,
    ) -> f64 {
        let (sum, count) = notes.fold((0.0, 0usize), |(sum, count), note| {
            (sum + note.content_height, count + 1)
        });
        if count == 0 {
            return 0.0;
        }
        let current = self.data.current_footnote_height;
        let projected = self.projected_footnote_height(sum, count);
        let penalty = |height: f64| height.max(0.0);
        (penalty(projected) - penalty(current)).max(0.0)
    }

    /// 참조 줄 순서대로 본문 각주가 이 쪽에 어떻게 놓일지 정하고, 참조 줄마다 그 줄까지의
    /// 각주가 본문에서 빼는 높이를 돌려준다(`notes` 는 줄 순서, `space_after_line` 은 그 줄
    /// 아래끝 뒤에 남는 본문 공간).
    ///
    /// 한/글은 줄을 놓을 때마다 그 줄의 각주를 등록한다. 각주가 다 들어가면 뒤 줄은 그 위에
    /// 들어가야 한다. 다 들어가지 않으면 그 줄 뒤 공간에 들어가는 가장 긴 앞 조각(저장 각주
    /// 사다리의 나눔 또는 줄 단위)만 이 쪽에 남고, 뒤 줄은 그 앞 조각 위에 남는 공간을 쓴다
    /// — 글자 줄만 있는 각주는 앞 조각이 남은 공간을 거의 다 채우지만, 나눌 수 없는 표 줄이
    /// 걸리면 앞 조각이 짧아 뒤 본문이 이어진다(i838 90쪽 각주 273). 한 줄도 들어가지 않으면
    /// 각주는 통째로 다음 쪽에서 시작한다. 어느 쪽이든 뒤 번호 각주는 다음 쪽으로 따라간다.
    pub(in crate::renderer::typeset) fn own_line_note_levels(
        &self,
        notes: &[crate::renderer::typeset::OwnLineNote],
        space_after_line: impl Fn(usize) -> f64,
    ) -> Vec<OwnLineNoteLevel> {
        let mut levels: Vec<OwnLineNoteLevel> = Vec::new();
        let mut placed: Vec<crate::renderer::typeset::OwnLineNote> = Vec::new();
        let mut deferred = self.has_deferred_body_footnotes();
        for note in notes {
            if !deferred {
                let space = space_after_line(note.line) + OWN_LINE_NOTE_TOLERANCE_PX;
                let with = |content_height: f64| {
                    let mut probe = note.clone();
                    probe.content_height = content_height;
                    self.own_line_note_cost(placed.iter().chain(std::iter::once(&probe)))
                };
                if with(note.content_height) <= space {
                    placed.push(note.clone());
                } else {
                    let prefix = note
                        .stored_split
                        .map(|split| split.prefix_height)
                        .filter(|&height| with(height) <= space)
                        .or_else(|| {
                            (1..note.lines.len())
                                .rev()
                                .map(|end| own_line_note_fragment_height(note, 0, end))
                                .find(|&height| with(height) <= space)
                        });
                    if let Some(height) = prefix {
                        let mut probe = note.clone();
                        probe.content_height = height;
                        placed.push(probe);
                    }
                    deferred = true;
                }
            }
            let cost = self.own_line_note_cost(placed.iter());
            match levels.last_mut() {
                Some(level) if level.line == note.line => level.cost = cost,
                _ => levels.push(OwnLineNoteLevel {
                    line: note.line,
                    cost,
                }),
            }
        }
        levels
    }

    /// 확정한 본문 조각의 줄이 참조한 각주를 그 조각의 쪽에 등록한다.
    /// 남은 본문 아래에 각주가 들어가지 않으면 다음 쪽 각주 영역으로 넘긴다
    /// (한/글은 넘친 각주를 다음 쪽에 이어 싣는다).
    pub(in crate::renderer::typeset) fn register_own_line_notes_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_idx: usize,
        lines: std::ops::Range<usize>,
        trailing_slack: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 각주 영역은 본문 마지막 줄의 아래끝까지 올라올 수 있다. 그 줄 뒤
        // 줄간격·문단 뒤 간격은 본문과 각주가 함께 쓰는 빈 공간이다.
        // 예약(`own_line_note_levels`)과 같은 여유로 판정한다.
        let guard =
            FRAGMENT_FIT_TOLERANCE_PX - OWN_LINE_NOTE_TOLERANCE_PX - trailing_slack.max(0.0);
        let notes: Vec<_> = self
            .data
            .own_line_notes
            .iter()
            .filter(|note| {
                note.para_index == para_idx
                    && lines.contains(&note.line)
                    && !self
                        .data
                        .line_registered_notes
                        .contains(&(para_idx, note.control_index))
            })
            .cloned()
            .collect();
        for note in notes {
            if std::env::var_os("RHWP_DIAG_OWN_NOTES").is_some() {
                eprintln!(
                    "DIAG_OWN_NOTE_REG pi={para_idx} lines={lines:?} note_line={} number={} h={:.1} page={} cur_h={:.1} nlines={} stored={:?} deferred={}",
                    note.line, note.number, note.content_height, self.data.pages.len(), self.data.current_height,
                    note.lines.len(), note.stored_split.map(|s| (s.prefix.end_line, s.prefix_height)), self.has_deferred_body_footnotes()
                );
            }
            let source = FootnoteSource::Body {
                para_index: para_idx,
                control_index: note.control_index,
            };
            let whole = FootnoteRef {
                column_index: 0,
                number: note.number,
                source: source.clone(),
                fragment: None,
            };
            if self.has_deferred_body_footnotes() {
                // 앞 번호가 다음 쪽으로 넘어갔으면 뒤 번호도 그 뒤를 잇는다.
                self.defer_splittable_body_footnote(
                    whole,
                    note.content_height,
                    note.lines.clone(),
                    note.source.clone(),
                );
            } else if self.footnote_fragment_fits_current_page(note.content_height, true, guard) {
                self.record_current_footnote_with_storage(whole, storage)?;
                self.add_footnote_fragment_height(note.content_height, true);
            } else if let Some(split) = self.own_line_note_split(&note, guard) {
                self.record_current_footnote_with_storage(
                    FootnoteRef {
                        column_index: 0,
                        number: note.number,
                        source: source.clone(),
                        fragment: Some(split.prefix),
                    },
                    storage,
                )?;
                self.add_footnote_fragment_height(split.prefix_height, split.prefix.draw_separator);
                self.defer_splittable_body_footnote(
                    FootnoteRef {
                        column_index: 0,
                        number: note.number,
                        source,
                        fragment: Some(split.suffix),
                    },
                    split.suffix_height,
                    note.lines.clone(),
                    note.source.clone(),
                );
            } else {
                self.defer_splittable_body_footnote(
                    whole,
                    note.content_height,
                    note.lines.clone(),
                    note.source.clone(),
                );
            }
            self.data
                .line_registered_notes
                .insert((para_idx, note.control_index));
        }
        Ok(())
    }

    /// 현재 쪽에 다 들어가지 않는 각주의 앞 조각. 저장 각주 사다리의 나눔이 들어가면
    /// 그것을, 아니면 남은 공간에 들어가는 가장 많은 줄을 앞 조각으로 쓴다.
    fn own_line_note_split(
        &self,
        note: &crate::renderer::typeset::OwnLineNote,
        guard: f64,
    ) -> Option<crate::renderer::typeset::notes::footnotes::boundary::NativeHwp5FootnoteFragmentSplit>
    {
        let fits = |height: f64| self.footnote_fragment_fits_current_page(height, true, guard);
        if let Some(split) = note.stored_split.filter(|split| fits(split.prefix_height)) {
            return Some(split);
        }
        let line_count = note.lines.len();
        let fragment_height =
            |start: usize, end: usize| own_line_note_fragment_height(note, start, end);
        let split_line = (1..line_count)
            .rev()
            .find(|&end| fits(fragment_height(0, end)))?;
        Some(
            crate::renderer::typeset::notes::footnotes::boundary::NativeHwp5FootnoteFragmentSplit {
                prefix: crate::renderer::pagination::FootnoteFragment {
                    start_line: 0,
                    end_line: split_line,
                    draw_separator: true,
                    draw_number: true,
                    refold: None,
                },
                prefix_height: fragment_height(0, split_line),
                suffix: crate::renderer::pagination::FootnoteFragment {
                    start_line: split_line,
                    end_line: line_count,
                    draw_separator: true,
                    draw_number: false,
                    refold: None,
                },
                suffix_height: fragment_height(split_line, line_count),
                force_next_page: false,
            },
        )
    }
}

/// 참조 줄 하나까지의 본문 각주가 이 쪽 본문에서 빼는 높이.
#[derive(Debug, Clone, Copy)]
pub(in crate::renderer::typeset) struct OwnLineNoteLevel {
    pub line: usize,
    /// 이 줄까지 이 쪽에 놓이는 각주(다 들어가지 않는 각주는 앞 조각)가 본문에서 빼는 높이.
    pub cost: f64,
}

/// 다음 쪽 각주 영역으로 넘긴 각주 조각과 그 예약 높이.
#[derive(Debug, Clone)]
pub(in crate::renderer::typeset) struct DeferredBodyFootnote {
    pub note: FootnoteRef,
    pub height: f64,
    /// 각주 전체를 펼친 줄의 (줄 높이, 줄간격). 비어 있으면 통째로만 옮긴다.
    pub lines: Vec<(f64, f64)>,
    /// `lines` 와 조각의 줄 번호를 나눈 각주 영역 폭(px).
    pub width: f64,
    /// 너비가 다른 단에서 다시 나눌 각주 원본 문단. 없으면 줄을 그대로 잇는다.
    pub source: Option<std::sync::Arc<Vec<crate::model::paragraph::Paragraph>>>,
}

/// 이어받은 각주를 다시 나눌 때 쓰는 구역의 해소 스타일.
#[derive(Clone)]
pub(in crate::renderer::typeset) struct NoteRefold {
    pub styles: std::sync::Arc<crate::renderer::typeset::ResolvedStyleSet>,
    pub dpi: f64,
}

/// 각주 줄 `start..end` 조각의 높이 — 마지막 줄 뒤 줄간격은 넣지 않는다.
fn own_line_note_fragment_height(
    note: &crate::renderer::typeset::OwnLineNote,
    start: usize,
    end: usize,
) -> f64 {
    note_lines_fragment_height(&note.lines, start, end)
}

fn note_lines_fragment_height(lines: &[(f64, f64)], start: usize, end: usize) -> f64 {
    lines[start..end]
        .iter()
        .enumerate()
        .map(|(index, (height, spacing))| {
            height
                + if start + index + 1 < end {
                    *spacing
                } else {
                    0.0
                }
        })
        .sum()
}
