//! 구역 문단 처리의 keep_heading_with_following_block 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{PageItem, Paragraph, TypesetEngine, TypesetState};

/// 저장 쪽 경계의 증거는 재조판 누적 좌표와 섞지 않는다.
/// 줄 수·내용·셀 배치가 바뀐 원본 스냅샷은 현재 줄의 위치 증거가 아니다.
fn stored_row_position(paragraph: &Paragraph, row: usize) -> Option<i32> {
    if paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        // 현재 줄 구성의 공백/개체 원장은 파생 기하의 출처다. 유효한 새 줄도
        // 원본이 기록한 쪽 경계의 독립 증거로 다시 해석하지 않는다.
        || !paragraph.layout_space_metrics.is_empty()
        || paragraph.layout_object_projection
        || paragraph
            .line_segs
            .iter()
            .any(super::super::is_synthetic_line_seg)
    {
        return None;
    }
    let line = paragraph.line_segs.get(row)?;
    match &paragraph.source_line_seg_vertical_pos {
        Some(source) if source.len() == paragraph.line_segs.len() => source.get(row).copied(),
        Some(_) => None,
        None => Some(line.vertical_pos),
    }
}

fn page_first_row(items: &[PageItem]) -> Option<(usize, usize)> {
    items.iter().find_map(|item| match item {
        PageItem::PartialParagraph {
            para_index,
            start_line,
            ..
        } => Some((*para_index, *start_line)),
        PageItem::FullParagraph { para_index }
        | PageItem::Table { para_index, .. }
        | PageItem::PartialTable {
            para_index,
            is_continuation: false,
            ..
        }
        | PageItem::Shape { para_index, .. } => Some((*para_index, 0)),
        // A continued table host's coordinates belong to the preceding page.
        PageItem::PartialTable {
            is_continuation: true,
            ..
        }
        | PageItem::EndnoteSeparator { .. } => None,
    })
}

impl TypesetEngine {
    pub(crate) fn plain_text_edit_keeps_heading_geometry(
        paragraphs: &[Paragraph],
        para_index: usize,
        items: &[PageItem],
        body_height: f64,
        dpi: f64,
    ) -> bool {
        let para = &paragraphs[para_index];
        let last = para.line_segs.len() - 1;
        let Some(y) = stored_row_position(para, last) else {
            return true;
        };
        let Some((first, first_row)) = page_first_row(items) else {
            return false;
        };
        // Reflow replaces the saved provenance even when the row is unchanged.
        // An authored first row can be the page-origin witness for later items.
        if first == para_index {
            return false;
        }
        let Some(top) = paragraphs
            .get(first)
            .and_then(|p| stored_row_position(p, first_row))
        else {
            return true;
        };
        let height = crate::renderer::px_to_hwpunit(body_height, dpi);
        y.saturating_add(para.line_segs[last].line_height)
            <= top.saturating_add(height).saturating_add(283)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn keep_heading_with_following_block(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
    ) {
        match self.keep_heading_with_following_block_with_storage(
            st,
            para_idx,
            para,
            paragraphs,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn keep_heading_with_following_block_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        storage: &S,
    ) -> Result<(), S::Error> {
        // [Task #404] heading-orphan 패턴 보정 (vpos 기반).
        // 현재 paragraph 가 누적 height 로는 fit 하지만 HWP vpos 기준 페이지 한계를
        // 넘고, 다음 substantial block(Table/Shape/큰 paragraph)이 잔여 영역에 들어
        // 가지 않을 때 → 현재 paragraph 를 다음 페이지로 push 하여 heading + 후속
        // 블록을 같은 페이지에 배치.
        //
        // 조건 (모두 AND):
        //   A) current_items 비어있지 않음 (페이지 첫 item 자기참조 회피)
        //   B) 단일 단 + wrap-around zone 아님 (multi-column / wrap 의미 차이 회피)
        //   C) 누적 height 로 fit
        //   D) vpos overflow > 1mm (283 HU)
        //   E) 다음 paragraph 의 height 가 substantial (>30px ≈ 8mm) AND 잔여 영역에
        //      들어가지 않음
        //
        // Stage 1 진단 로그 분석으로 false positive 41건 → 1건(pi=83)으로 축소.
        // page_top_vpos 는 current_items 의 첫 item para_index 를 통해 즉시 계산
        // (TypesetState 필드 추적은 typeset_paragraph 내부 페이지 flush 와 동기 안 됨).
        // 편집으로 옮긴 문단의 자리는 한글이 쪽을 넘긴 기록이 아니라 앞 문단에 이은 값이다.
        let _: () = if !st.current_items.is_empty()
            && st.wrap_around_cs < 0
            && st.col_count == 1
            && !para.stored_flow_shifted
        {
            // 이어받은 문단은 현재 쪽에 배출한 첫 줄부터 저장 원점을 잰다 (#9382).
            let page_top_vpos_opt = page_first_row(&st.current_items).and_then(|(pi, row)| {
                paragraphs
                    .get(pi)
                    .and_then(|paragraph| stored_row_position(paragraph, row))
            });
            if let Some(page_top_vpos) = page_top_vpos_opt {
                let Some(last_index) = para.line_segs.len().checked_sub(1) else {
                    return Ok(());
                };
                let Some(last_vpos) = stored_row_position(para, last_index) else {
                    return Ok(());
                };
                let body_h_hu =
                    crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi);
                let para_h_px: f64 = para
                    .line_segs
                    .iter()
                    .map(|s| {
                        crate::renderer::hwpunit_to_px(
                            s.line_height.saturating_add(s.line_spacing),
                            self.dpi,
                        )
                    })
                    .sum();
                // [Task #643] vpos_end 는 마지막 줄의 bottom (vpos + lh) 기준.
                // para_h_px 누적은 트레일링 line_spacing 까지 포함하여 ~10-12 HU 과대.
                // HWP 가 페이지 끝에서 트레일링 ls 를 고려하지 않고 lh 만 fit 검사하는
                // 시멘틱 정합 (pi=39 page 3 fits 케이스).
                // 손상 입력의 거대한 vpos/height 로 i32 덧셈이 오버플로(패닉)하지
                // 않도록 saturating — 정상값에선 동일, 손상값은 i32::MAX 로 포화.
                let vpos_end = last_vpos.saturating_add(para.line_segs[last_index].line_height);
                let page_bottom_vpos = page_top_vpos.saturating_add(body_h_hu);

                let avail = st.available_height();
                let current_fits = st.current_height + para_h_px <= avail;
                let vpos_overflow = vpos_end > page_bottom_vpos + 283; // 1mm 안전여유

                let next_h_px: f64 = paragraphs
                    .get(para_idx + 1)
                    .map(|p| {
                        p.line_segs
                            .iter()
                            .map(|s| {
                                crate::renderer::hwpunit_to_px(
                                    s.line_height.saturating_add(s.line_spacing),
                                    self.dpi,
                                )
                            })
                            .sum::<f64>()
                    })
                    .unwrap_or(0.0);
                let next_substantial = next_h_px > 30.0;
                let next_doesnt_fit = st.current_height + para_h_px + next_h_px > avail;

                if current_fits && vpos_overflow && next_substantial && next_doesnt_fit {
                    st.advance_column_or_new_page_with_storage(storage)?;
                }
            }
        };
        Ok(())
    }
}

/// 「다음 문단과 함께」 판단에서 한 번에 묶어 보는 문단 수의 상한.
/// 제목이 몇 단계 이어진 경우만 다루며, 긴 연쇄는 한 쪽에 들어가지 않으므로 더 보지 않는다.
const KEEP_WITH_NEXT_CHAIN_LIMIT: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeepExtent {
    Advance,
    FirstUnit,
    Whole,
}

fn line_heights_px(paragraph: &Paragraph, dpi: f64) -> f64 {
    paragraph
        .line_segs
        .iter()
        .map(|s| crate::renderer::hwpunit_to_px(s.line_height.saturating_add(s.line_spacing), dpi))
        .sum()
}

impl TypesetEngine {
    /// 문단이 차지하는 높이(px). 블록 표 문단은 측정한 표 높이, 글 문단은 줄 높이 합이다.
    /// `FirstUnit`이면 다음 쪽으로 넘기지 않고 이 쪽에 함께 있어야 하는 첫 단위만 센다
    /// (글 문단은 첫 줄, 나눌 수 있는 표는 첫 행, 나누지 않는 표는 표 전체).
    fn keep_with_next_unit_px<S: crate::storage::Storage>(
        &self,
        input: &super::SectionLayoutInput<'_>,
        index: usize,
        column_width: f64,
        extent: KeepExtent,
        storage: &S,
    ) -> Result<f64, S::Error> {
        let first_unit = extent == KeepExtent::FirstUnit;
        let paragraph = &input.paragraphs[index];
        let styles = input.styles;
        let measured_tables = input.measured_tables;
        let style = styles.para_styles.get(paragraph.para_shape_id as usize);
        let before = style.map_or(0.0, |s| s.spacing_before);
        let after = style.map_or(0.0, |s| s.spacing_after);
        // 글자처럼 취급 표는 한 줄이라 나눌 수 없고, 블록 표는 「나누지 않음」일 때만 통째로 센다.
        let table = paragraph
            .controls
            .iter()
            .enumerate()
            .find_map(|(ci, c)| match c {
                crate::model::control::Control::Table(t) => measured_tables
                    .iter()
                    .find(|m| m.para_index == index && m.control_index == ci)
                    .map(|m| (t, m)),
                _ => None,
            });
        if let Some((table, measured)) = table {
            let whole = table.common.treat_as_char
                || table.page_break == crate::model::table::TablePageBreak::None;
            let height = if first_unit && !whole {
                measured
                    .row_heights
                    .first()
                    .copied()
                    .unwrap_or(measured.total_height)
            } else {
                measured.total_height
            };
            return Ok(before + height + if first_unit { 0.0 } else { after });
        }
        if paragraph.line_segs.is_empty()
            || (extent == KeepExtent::Whole
                && paragraph
                    .line_segs
                    .iter()
                    .all(super::super::is_synthetic_line_seg))
        {
            // 저장 줄이 없거나 합성 줄 수가 실제 단 너비에서 바뀔 수 있다.
            // 연쇄 중간은 다음 문단까지 전진하고 끝 문단은 마지막 줄까지만 맞춘다.
            let formatted = self.format_paragraph_with_known_square_band_with_storage(
                paragraph,
                input.composed.get(index),
                styles,
                Some(column_width),
                false,
                storage,
            )?;
            return Ok(match extent {
                KeepExtent::FirstUnit => {
                    formatted.spacing_before
                        + formatted.line_heights.first().copied().unwrap_or_default()
                }
                KeepExtent::Whole => formatted.height_for_fit,
                KeepExtent::Advance => formatted.total_height,
            });
        }
        Ok(if first_unit {
            before
                + paragraph.line_segs.first().map_or(0.0, |s| {
                    crate::renderer::hwpunit_to_px(s.line_height, self.dpi)
                })
        } else {
            before + line_heights_px(paragraph, self.dpi) + after
        })
    }

    /// [#8521] 문단 모양의 「다음 문단과 함께」(keep_with_next).
    ///
    /// 이 문단(과 같은 설정으로 이어진 문단들)과 다음 문단의 첫 단위가 남은 영역에 함께
    /// 들어가지 않으면 이 문단을 다음 쪽(단)으로 넘긴다. 새 쪽에서도 함께 들어가지 않으면
    /// 넘겨도 떨어지므로 넘기지 않는다.
    ///
    /// 저장 줄 위치가 없는 문단(직접 조판한 문단)에만 쓴다. 한/글이 저장한 문단은 이 설정을
    /// 반영한 쪽 위치를 이미 갖고 있고, 그 증거는 [`Self::keep_heading_with_following_block_with_storage`]
    /// 가 쓴다.
    pub(super) fn keep_with_next_unstored_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        input: &super::SectionLayoutInput<'_>,
        storage: &S,
    ) -> Result<(), S::Error> {
        let paragraphs = input.paragraphs;
        let para = &paragraphs[para_idx];
        let styles = input.styles;
        if st.current_items.is_empty() || st.wrap_around_cs >= 0 {
            return Ok(());
        }
        let keeps = |p: &Paragraph| {
            styles
                .para_styles
                .get(p.para_shape_id as usize)
                .is_some_and(|s| s.keep_with_next)
        };
        let protected = |p: &Paragraph| {
            styles
                .para_styles
                .get(p.para_shape_id as usize)
                .is_some_and(|s| s.keep_lines)
                && p.line_segs.len() != 1
        };
        if !keeps(para) && !protected(para) {
            return Ok(());
        }
        let stored =
            |p: &Paragraph| (0..p.line_segs.len()).any(|row| stored_row_position(p, row).is_some());
        if stored(para) {
            return Ok(());
        }
        // 다음 문단이 쪽·구역 나누기로 시작하면 어차피 다음 쪽에 놓이므로 함께 둘 대상이 없다.
        let breaks_before = |p: &Paragraph| {
            matches!(
                p.column_type,
                crate::model::paragraph::ColumnBreakType::Page
                    | crate::model::paragraph::ColumnBreakType::Column
                    | crate::model::paragraph::ColumnBreakType::MultiColumn
                    | crate::model::paragraph::ColumnBreakType::Section
            ) || styles
                .para_styles
                .get(p.para_shape_id as usize)
                .is_some_and(|s| s.page_break_before)
        };
        let column_width = crate::renderer::hwpunit_to_px(st.host_wrap_column_width_hu(), self.dpi);
        let mut need = 0.0;
        let mut index = para_idx;
        while index < paragraphs.len() {
            if index > para_idx && breaks_before(&paragraphs[index]) {
                return Ok(());
            }
            let chained =
                keeps(&paragraphs[index]) && index - para_idx < KEEP_WITH_NEXT_CHAIN_LIMIT;
            if chained && index + 1 < paragraphs.len() {
                need += self.keep_with_next_unit_px(
                    input,
                    index,
                    column_width,
                    KeepExtent::Advance,
                    storage,
                )?;
                index += 1;
                continue;
            }
            need += self.keep_with_next_unit_px(
                input,
                index,
                column_width,
                if index != para_idx && !protected(&paragraphs[index]) {
                    KeepExtent::FirstUnit
                } else {
                    KeepExtent::Whole
                },
                storage,
            )?;
            break;
        }
        let fits_here = st.current_height + need <= st.available_height();
        let fits_fresh = need <= st.base_available_height();
        if !fits_here && fits_fresh {
            st.advance_column_or_new_page_with_storage(storage)?;
        }
        Ok(())
    }
}
