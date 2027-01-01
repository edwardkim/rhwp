//! 문단 구성 결과와 기존 흐름 높이 조회.
//!
//! fit 높이·전체 높이·줄 전진량은 서로 다른 의미를 유지한다. 원본 IR이나
//! 페이지 상태를 변경하지 않는다. 기존 환경 변수 기반 진단 출력은 유지한다.

use super::super::para_near_rowbreak_table;
use super::stored_lines::stored_ladder_encodes_spacing_before;
use crate::model::{
    control::Control, paragraph::Paragraph, provenance::LayoutCompatibilityProfile,
};
use crate::renderer::{hwpunit_to_px, stored_float_anchor::heights_skipped_between_lines};

/// 문단 format() 결과: 문단의 실제 렌더링 높이 정보
#[derive(Debug, Clone)]
pub(in crate::renderer::typeset) struct FormattedParagraph {
    /// 구역의 저장 사다리가 무효이면 문단 끝도 저장 좌표로 다시 투영하지 않는다.
    pub(in crate::renderer::typeset) stored_ladder_is_filler: bool,
    /// 물리 개체 없는 재조판 줄의 높이·간격을 배치와 동일하게 수용한 결과다.
    pub(in crate::renderer::typeset) exact_reflow_text_box: bool,
    /// 같은 폭에서 재구성하고 줄 메트릭까지 확인한 일반 본문 결과.
    pub(in crate::renderer::typeset) computed_paragraph:
        Option<crate::renderer::composer::ComposedParagraph>,
    /// Measured remaining inline space on the composed tail line. None means
    /// that this path has no reliable width result (not an implicit overflow).
    pub(in crate::renderer::typeset) tail_line_remaining_width: Option<f64>,
    /// frame이 실제로 재조판한 줄만 보존한다. Some이면 source 줄로 되돌아가지 않는다.
    pub(in crate::renderer::typeset) computed_host_lines:
        Option<Vec<crate::renderer::float_placement::ParagraphHostLine>>,
    /// 측정한 줄의 문자 컷과 메트릭을 paint까지 같은 결과로 전달한다.
    pub(in crate::renderer::typeset) host_composition:
        Option<std::sync::Arc<crate::renderer::composer::ComposedParagraph>>,
    /// Shared physical rows for a no-LineSeg Square table host.
    pub(in crate::renderer::typeset) square_host_plan:
        Option<crate::renderer::inline_flow::InlineFlowPlan>,
    /// 총 높이 (spacing 포함)
    pub(in crate::renderer::typeset) total_height: f64,
    /// 줄별 콘텐츠 높이 (line_height만)
    pub(in crate::renderer::typeset) line_heights: Vec<f64>,
    /// 줄별 줄간격 (line_spacing)
    pub(in crate::renderer::typeset) line_spacings: Vec<f64>,
    /// spacing_before
    pub(in crate::renderer::typeset) spacing_before: f64,
    /// spacing_after
    pub(in crate::renderer::typeset) spacing_after: f64,
    /// 마지막 줄간격과 문단 뒤 간격을 제외한 물리 점유의 판단용 높이
    pub(in crate::renderer::typeset) height_for_fit: f64,
    /// `total_height` 에 섞어 넣은 TAC 표 바깥 여백(세로). 저장 사다리 지문처럼
    /// **생성기가 쓴 값과 대조하는** 계산에서는 이 몫을 도로 빼야 한다.
    pub(in crate::renderer::typeset) tac_outer_margin_v_px: f64,
}

/// 표의 마지막 조각 뒤까지 남겨 둔 현재 구성의 줄 범위.
#[derive(Debug, Clone)]
pub(in crate::renderer::typeset) struct FormattedHostTail {
    /// 앵커 줄까지 앞 단에서 수용한 경우에만 줄 기준 거리를 그 단에 한정한다.
    pub anchor_in_prefix: bool,
    /// 앵커 줄을 남긴 단에서 첫 행의 마지막 글줄과 안 여백까지 수용한 높이.
    pub opening_row_height: Option<f64>,
    pub first_line: usize,
    /// 첫 행을 이월하기 전 앞 단에 수용한 글줄도 한 번만 소비한다.
    pub next_line: usize,
    pub paragraph: FormattedParagraph,
}

impl FormattedParagraph {
    /// 앞 문단의 표를 비켜 문단 안에서 건너뛴 높이를 앞 줄의 간격에 넣는다. 줄은 저장된 거리만큼 떨어져
    /// 그려지므로, 저장 위치로 흐름을 되돌리지 못할 때는 이 높이까지 재야 표 아래의 줄이 다음 쪽으로 간다.
    pub(in crate::renderer::typeset) fn include_height_skipped_beside_float(
        &mut self,
        previous: Option<&Paragraph>,
        para: &Paragraph,
        dpi: f64,
    ) -> bool {
        let owns_float = para.controls.iter().any(|control| match control {
            Control::Table(table) => !table.common.treat_as_char,
            Control::Picture(picture) => !picture.common.treat_as_char,
            Control::Shape(shape) => !shape.common().treat_as_char,
            _ => false,
        });
        if owns_float || self.line_spacings.len() != para.line_segs.len() {
            return false;
        }
        let mut total = 0.0;
        for (spacing, skipped) in self
            .line_spacings
            .iter_mut()
            .zip(heights_skipped_between_lines(previous, para))
        {
            let skipped = hwpunit_to_px(skipped, dpi);
            *spacing += skipped;
            total += skipped;
        }
        self.total_height += total;
        self.height_for_fit += total;
        total > 0.0
    }

    pub(in crate::renderer::typeset) fn use_square_host_plan(
        &mut self,
        plan: crate::renderer::inline_flow::InlineFlowPlan,
        dpi: f64,
    ) {
        let Some(rows) = plan.text_rows.as_ref() else {
            return;
        };
        self.spacing_before = plan.text_spacing_before.unwrap_or(self.spacing_before);
        (self.line_heights, self.line_spacings) = rows
            .iter()
            .map(|row| {
                (
                    crate::renderer::hwpunit_to_px(row.line_height, dpi),
                    crate::renderer::hwpunit_to_px(row.line_spacing, dpi),
                )
            })
            .unzip();
        self.total_height = plan.end - plan.start;
        let text_fit = rows.last().map_or(0.0, |row| {
            plan.text_spacing_before.unwrap_or(0.0)
                + crate::renderer::hwpunit_to_px(row.vertical_pos + row.line_height, dpi)
        });
        let object_fit = plan
            .square_host_placement
            .map_or(0.0, |p| p.occupied_bottom);
        self.height_for_fit = text_fit.max(object_fit);
        self.square_host_plan = Some(plan);
    }

    /// 자리차지 개체가 줄 앞에 비운 거리를 줄 높이에 넣어, 쪽 나눔이 배치와 같은 자리를 보게 한다.
    /// 그 줄에 든 개체의 몫은 줄과 함께 옮겨 가고, 앞 줄까지의 몫은 앞 줄 아래에 남는다. 넣었으면 첫 줄
    /// 앞에 비운 거리를 돌려준다.
    pub(in crate::renderer::typeset) fn include_own_object_bands(
        &mut self,
        para: &Paragraph,
        column: crate::renderer::float_placement::ObjectColumn,
        dpi: f64,
    ) -> Option<f64> {
        let spacing_before = crate::renderer::px_to_hwpunit(self.spacing_before, dpi);
        let rows =
            crate::renderer::float_placement::own_object_band_rows(para, spacing_before, column)
                .filter(|_| self.line_count() == para.line_segs.len())?;
        let mut lead = 0.0;
        for (index, (before, own)) in rows.gaps(para, spacing_before).enumerate() {
            let (before, own) = (
                crate::renderer::hwpunit_to_px(before, dpi),
                crate::renderer::hwpunit_to_px(own, dpi),
            );
            if let Some(previous) = index.checked_sub(1) {
                self.drop_counted_gap(para, previous, before + own, dpi);
            }
            self.line_heights[index] += own;
            match index.checked_sub(1) {
                Some(previous) => self.line_spacings[previous] += before,
                None => lead = own,
            }
            self.total_height += before + own;
            self.height_for_fit += before + own;
        }
        Some(lead)
    }

    /// 저장된 줄 자리에서 읽은 같은 거리가 줄 간격에 이미 들어 있으면 뺀다. 두 번 세지 않기 위해서다.
    fn drop_counted_gap(&mut self, para: &Paragraph, previous: usize, gap: f64, dpi: f64) {
        let line = crate::renderer::hwpunit_to_px(para.line_segs[previous].line_spacing, dpi);
        let counted = self.line_spacings[previous] - line;
        if counted > 0.0 && (counted - gap).abs() < 0.5 {
            self.line_spacings[previous] = line;
            self.total_height -= counted;
            self.height_for_fit -= counted;
        }
    }

    /// 앞 문단의 자리차지 개체가 이 문단의 줄 사이에 비운 거리를 앞 줄 아래에 넣는다.
    pub(in crate::renderer::typeset) fn include_earlier_object_gaps(
        &mut self,
        para: &Paragraph,
        dpi: f64,
    ) {
        let Some(gaps) = crate::renderer::float_placement::row_gaps_below_earlier_object(para)
            .filter(|gaps| self.line_count() == gaps.len())
        else {
            return;
        };
        for (previous, gap) in gaps.into_iter().skip(1).enumerate() {
            let gap = crate::renderer::hwpunit_to_px(gap, dpi);
            self.drop_counted_gap(para, previous, gap, dpi);
            self.line_spacings[previous] += gap;
            self.total_height += gap;
            self.height_for_fit += gap;
        }
    }

    /// 특정 줄의 advance 높이 (콘텐츠 + 줄간격)
    ///
    /// Issue #3780: 연속 페이지 재배치에서 기록된 줄 인덱스가 새 레이아웃 줄 수를
    /// 넘는 off-by-one(len 31, index 31 실측 패닉)이 들어올 수 있다 — 존재하지
    /// 않는 줄의 advance 는 0.0 으로 방어해 렌더를 지속한다.
    #[inline]
    pub(in crate::renderer::typeset) fn line_advance(&self, line_idx: usize) -> f64 {
        if line_idx >= self.line_count() {
            return 0.0;
        }
        self.line_heights[line_idx] + self.line_spacings[line_idx]
    }

    /// 두 벡터가 함께 인덱싱되는 자리의 안전 상한 (구성은 zip 이라 보통 같다).
    #[inline]
    pub(in crate::renderer::typeset) fn line_count(&self) -> usize {
        self.line_heights.len().min(self.line_spacings.len())
    }

    /// 수용 범위의 끝 줄이 발행한 간격이다. 원본 높이에서 다시 계산하지 않는다.
    pub(in crate::renderer::typeset) fn line_tail_spacing(&self, end_line: usize) -> Option<f64> {
        end_line
            .checked_sub(1)
            .and_then(|index| self.line_spacings.get(index))
            .copied()
    }

    /// 줄 범위의 advance 합계 (Issue #3780 — 범위를 실제 줄 수로 클램프)
    pub(in crate::renderer::typeset) fn line_advances_sum(
        &self,
        range: std::ops::Range<usize>,
    ) -> f64 {
        let end = range.end.min(self.line_count());
        let start = range.start.min(end);
        (start..end)
            .map(|i| self.line_heights[i] + self.line_spacings[i])
            .sum()
    }

    /// 구성한 줄의 실제 점유 끝이다. fit 예산의 cap이나 문단 뒤 간격에서 역산하지 않는다.
    /// 음수 줄간격도 이미 점유한 앞 줄 상자를 지우지 않는다.
    pub(in crate::renderer::typeset) fn line_content_height(
        &self,
        range: std::ops::Range<usize>,
        leading: f64,
    ) -> f64 {
        let end = range.end.min(self.line_count());
        let mut top = leading;
        let mut bottom = leading;
        for line in range.start.min(end)..end {
            bottom = bottom.max(top + self.line_heights[line]);
            top += self.line_advance(line);
        }
        bottom
    }

    /// 원본 줄 사이의 부동 개체 공간을 같은 줄 프레임으로 측정·배치한다.
    /// 재조판·다른 줄 메트릭에는 저장 축을 덧씌우지 않는다.
    pub(in crate::renderer::typeset) fn host_text_bounds(
        &self,
        para: &Paragraph,
        range: std::ops::Range<usize>,
        dpi: f64,
    ) -> (f64, f64) {
        let unchanged_rows = self.line_count() == para.line_segs.len()
            && !self.stored_ladder_is_filler
            && self.computed_host_lines.is_none()
            && !self.exact_reflow_text_box
            && self.square_host_plan.is_none()
            && para.line_segs.iter().enumerate().all(|(index, line)| {
                self.line_heights[index] == crate::renderer::hwpunit_to_px(line.line_height, dpi)
                    && self.line_spacings[index]
                        == crate::renderer::hwpunit_to_px(line.line_spacing, dpi)
            });
        if unchanged_rows {
            if let Some((content, advance)) =
                crate::renderer::float_placement::stored_float_row_span_hu(para, range.clone(), dpi)
            {
                return (
                    crate::renderer::hwpunit_to_px(content, dpi),
                    crate::renderer::hwpunit_to_px(advance, dpi),
                );
            }
        }
        (
            self.line_content_height(range.clone(), 0.0),
            self.line_advances_sum(range),
        )
    }

    /// [#6753] `flow_advance_height` 가 실제로 트림한 것 중 **`spacing_before` 몫**(px).
    ///
    /// 트림 자체는 "저장 사다리가 이미 담았고 vpos-snap 이 좌표를 복원한다"는 전제 위에
    /// 서지만, **lazy 기준 역산**은 그 복원 이전의 sequential y 를 쓴다. 그래서 역산에만
    /// 이 값을 되돌려 준다(전진량은 그대로 둔다).
    pub(in crate::renderer::typeset) fn flow_trimmed_spacing_before(
        &self,
        para: &Paragraph,
        col_count: u16,
        allow_spacing_before_only: bool,
        spacing_restore_unavailable: bool,
        lazy_base: bool,
    ) -> f64 {
        let advance = self.flow_advance_height(
            para,
            col_count,
            allow_spacing_before_only,
            spacing_restore_unavailable,
            lazy_base,
        );
        if advance + 0.5 >= self.total_height {
            return 0.0; // 트림이 발동하지 않았다.
        }
        // `flow_advance_height` 의 `sb_trim` 과 같은 판정 — sa 만 트림된 경우는 0.
        let sa_trim = self.spacing_after > 0.5;
        let sb_trim =
            allow_spacing_before_only && self.spacing_before > 0.5 && !(lazy_base && !sa_trim);
        if sb_trim {
            self.spacing_before
        } else {
            0.0
        }
    }

    pub(in crate::renderer::typeset) fn flow_advance_height(
        &self,
        para: &Paragraph,
        col_count: u16,
        allow_spacing_before_only: bool,
        spacing_restore_unavailable: bool,
        lazy_base: bool,
    ) -> f64 {
        // 빈 저장 글줄도 물리 슬롯을 소유한다. 글자가 없어 뒤의 가시 줄
        // 스냅에 맡길 수 없으므로 다단에서도 후행 간격을 매번 버리지 않는다.
        // 합성·편집·여러 줄은 기존 경로로 남기고 같은 format 결과를 소비한다.
        if para.text.trim().is_empty()
            && para.controls.is_empty()
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && self.line_count() == 1
            && self.line_heights[0] > 0.0
            && matches!(para.line_segs.as_slice(), [line]
                if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && line.vertical_pos >= 0
                    && line.line_height > 0
                    && line.line_spacing >= 0)
        {
            return self.total_height;
        }
        // [#6970] 다단에서도 **합성(reflow) lineseg 문단은 트림하지 않는다** — 아래
        // `#2279 ①` 이 단단 경로에 건 가드와 같은 이유다. 트림은 "저장 ladder 가 spacing 을
        // 이미 반영하고 vpos-snap 이 좌표를 복원한다"는 전제 위에 서는데, 합성 문단에는 그
        // ladder 가 없어 트림분이 흐름에서 그냥 소실된다.
        //
        // 저장 `LINE_SEG` 가 없는 2단 문서에서 그 소실이 쌓여 단 채움 회계가 무너진다 —
        // `synth_no_ls_square_wrap.hwp` 실측: 문단 151개에서 Σ 741.6px(문단당 6~10px)를
        // 덜 세고, 단 0 은 `usedHeight 708.9 ≤ 가용 718.1` 로 "아직 남았다"고 판단해 계속
        // 담는다. 실제로 담은 항목 합은 1000.4px 라 282px 초과이고, 넘친 내용이 다음 단으로
        // 가지 않고 그 자리에 그려진다(off-canvas 20 · overflow 16).
        //
        // 다단에서 `height_for_fit` 을 쓰는 본래 이유(#391: trailing_ls 인플레이션이 단을
        // 조기 종료시킨다)는 **저장 ladder 가 있는 문단**에 대한 것이므로 그대로 둔다.
        let has_authoritative_seg_for_multicolumn = para.line_segs.iter().any(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        });
        // 저장 줄이 있어도 다음 빈 float 호스트가 현재 흐름에서 lane을 예약하면
        // 뒤의 vpos 스냅이 이 줄간격을 복원하지 않는다. 호출자가 인증한
        // 복원 불가 판정은 단 수와 관계없이 같은 흐름 계약으로 소비한다.
        if col_count > 1 && has_authoritative_seg_for_multicolumn && !spacing_restore_unavailable {
            // fit은 마지막 줄의 점유까지만 판정한다. 다음 문단의 원점을
            // 전진시키는 뒤 간격은 수용된 흐름에서 한 번 보존한다.
            return (self.height_for_fit + self.spacing_after).min(self.total_height);
        }
        // [#2279 ①] spacing 트림은 **비합성(authoritative) 저장 lineseg** 문단에만.
        // 저장 ladder 가 spacing 을 이미 반영하고 vpos-snap 이 좌표를 복원하는
        // 전제의 트림이므로, 합성(reflow) lineseg 문단은 ladder 가 없어 트림하면
        // sb·ls 가 흐름에서 그냥 소실된다 (한글 fresh 는 가산 — 기계생성 결재
        // 문서 −1쪽 계열, DIAG_ADV 실측 문단당 4~33px).
        // [#2279 ①-2] dirty(합성 혼합) ladder 구간도 동일 — #2243 전방-스냅만
        // 허용되어 트림분이 복원되지 않으므로 full advance 를 쓴다
        // (36398700 pi6..9 구간 −60px 폐합, 한글 재저장 anchor 실측).
        let has_authoritative_seg = para.line_segs.iter().any(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        });
        // [#2279 ①-4] lazy-base(page_base 미확립) 사다리에서는 sb-형 트림의
        // 복원(스냅)이 성립하지 않는다 — sb-형만 차단, sa-형 트림은 유지
        // (36398700 pi31/35 −13.5px 미복원 실측 vs issue_1853 캡션 문서의
        // sa-형 트림은 정상 복원되어 전면 차단 시 +1쪽 과다 반증).
        // 아직 page/lazy 원점이 없으면 다음 스냅이 줄간격을 복원한다는
        // 근거도 없다. 호출자는 원점 미확립을 같은 복원 불가 계약에 포함한다.
        // 실제 paint가 소비하는 줄·간격을 먼저 보존하고 확립된 축만 트림한다.
        let sa_trim = self.spacing_after > 0.5;
        let sb_trim =
            allow_spacing_before_only && self.spacing_before > 0.5 && !(lazy_base && !sa_trim);
        if std::env::var("RHWP_DIAG_LAZYBLK").is_ok()
            && allow_spacing_before_only
            && self.spacing_before > 0.5
            && lazy_base
            && !sa_trim
        {
            eprintln!(
                "DIAG_LAZYBLK sb={:.1} total={:.1} h4f={:.1}",
                self.spacing_before, self.total_height, self.height_for_fit
            );
        }
        // Normalization's rebuilt ladder no longer restores the original
        // outside spacing. Preserve its actual composed advances rather than
        // trimming against an anchor in a different coordinate frame.
        let ladder_rebuilt = para
            .source_line_seg_vertical_pos
            .as_ref()
            .is_some_and(|source| {
                source.len() != para.line_segs.len()
                    || source
                        .iter()
                        .zip(&para.line_segs)
                        .any(|(vpos, line)| *vpos != line.vertical_pos)
            });
        if para.controls.is_empty()
            && has_authoritative_seg
            && !spacing_restore_unavailable
            && !ladder_rebuilt
            && (sa_trim || sb_trim)
            && self.height_for_fit > 0.0
            && self.height_for_fit + 0.5 < self.total_height
        {
            // Fit excludes outside after-space; the accepted flow still
            // carries that band to the successor's origin.
            return (self.height_for_fit + self.spacing_after).min(self.total_height);
        }
        self.total_height
    }
}

/// 흐름 누적에 사용하는 독립 관측값. 전체 fit 높이와 섞지 않는다.
pub(in crate::renderer::typeset) struct ParagraphFlowHints {
    pub body_bottom_vpos: Option<i32>,
    pub trim_spacing_before_for_flow: bool,
    pub trimmed_sb_gate: f64,
}

pub(in crate::renderer::typeset) fn flow_hints(
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    profile: LayoutCompatibilityProfile,
    dpi: f64,
) -> ParagraphFlowHints {
    // fits: 문단 전체가 현재 공간에 들어가는가?
    // [Task #359] fit 판정은 height_for_fit (trailing_ls 제외) 으로,
    // 누적은 total_height (full) 로 분리. 각 항목별 trailing_ls 가
    // 누적에서 빠지면 N items 누적 시 N × trailing_ls 만큼 drift 발생
    // (k-water-rfp p3 case: 36 items × 평균 ~9px = ~311px LAYOUT_OVERFLOW).
    // trailing_ls 는 페이지 마지막 항목의 fit 판정에만 의미가 있음
    // (페이지 끝에는 다음 줄이 없으니 line_spacing 미적용).
    // [Task #1082] 본문 para 의 bottom offset vpos — 미주 vpos-delta 시드용.
    let body_bottom_vpos: Option<i32> = para.line_segs.last().map(|s| {
        s.vertical_pos
            .saturating_add(s.line_height)
            .saturating_add(s.line_spacing)
    });
    // HWP3-origin 변환본은 spacing_before 누적을 보존해야 dump-pages 요약과
    // 실제 한컴 줄 흐름이 유지된다(#1116).
    // A rewind starts a different saved coordinate frame. Its first paragraph
    // still advances from the accepted physical pen; a later lazy origin must
    // not be derived from an already shortened advance. Keep that paragraph's
    // complete flow until the new source frame has an actual successor anchor.
    let starts_new_stored_origin = para_idx
        .checked_sub(1)
        .and_then(|previous| paragraphs.get(previous))
        .is_some_and(|previous| {
            crate::renderer::height_cursor::paragraph_origin_rewinds(previous, para)
        });
    let trim_spacing_before_for_flow = !profile.hwp3_layout()
        && !starts_new_stored_origin
        && !para_near_rowbreak_table(paragraphs, para_idx)
        // [#5801] 저장 사다리가 문단 위 간격을 안 담았으면 트림의 전제가 깨진다 —
        // 트림하면 쪽 채움을 문단마다 sb 만큼 짧게 센다.
        && stored_ladder_encodes_spacing_before(
            paragraphs,
            para_idx,
            fmt.spacing_before,
            dpi,
        );
    // [#6753] 트림된 `sb` 되돌리기는 **저장 사다리가 권위인 네이티브 HWP5** 에 한정한다.
    //
    // HWPX 의 `vpos` 리셋은 writer-local 재시작일 수 있어 별도 기계(`#5801` 의 HWPX 전용
    // dirty 철회 · `#6063` · `stored_body_reset_fragment_matches_current_flow`)가 따로 다룬다.
    // 전 포맷에 켠 판은 `samples/` 전수에서 `issue1880_*.hwpx` 2건을 악화시켰다
    // (5쪽 넘침 1 → 4, 최대 +82.65px). 같은 판에서 HWP5 문서는 3건 전부 개선이었다.
    let trimmed_sb_gate = if profile.hwp5_stored_pagination_layout() {
        1.0
    } else {
        0.0
    };

    ParagraphFlowHints {
        body_bottom_vpos,
        trim_spacing_before_for_flow,
        trimmed_sb_gate,
    }
}
