//! 문단 구성의 조회·계산 경로. 페이지/단 상태의 변경은 상위 흐름 조정자가 수행한다.
//!
//! 재구성 선택 → 줄 메트릭 → 예산/배치용 결과 조립의 기존 순서를 보존한다.
//! context는 필요한 엔진 관측만 제공하며 전체 TypesetEngine/TypesetState를 받지 않는다.
//! 줄 메트릭의 기존 경험적 분기는 그대로이며 이번 이동이 그 타당성의 새 승인은 아니다.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::renderer::composer::ComposedParagraph;
use crate::renderer::float_placement::is_para_topbottom_float;
use crate::renderer::hwpunit_to_px;
use crate::renderer::style_resolver::{ResolvedParaStyle, ResolvedStyleSet};
use crate::renderer::typeset::{
    empty_paragraph_fallback_line_metrics, line_has_tac_control_with_storage,
    para_is_treat_as_char_picture_only, text_line_is_picture_lead_in_with_storage,
};

use super::context::ParagraphFormatContext;
use super::metrics::FormattedParagraph;

pub(in crate::renderer::typeset) fn format_paragraph_for_flow_with_storage<
    S: crate::storage::Storage,
>(
    ctx: &ParagraphFormatContext<'_>,
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    styles: &ResolvedStyleSet,
    column_width_px: Option<f64>,
    hwp3_body_reflow: bool,
    known_square_band: bool,
    storage: &S,
) -> Result<FormattedParagraph, S::Error> {
    let para_style_id = composed.map(|c| c.para_style_id as usize).unwrap_or(0);
    let para_style = styles.para_styles.get(para_style_id);

    let recomposed = recompose_for_flow_with_storage(
        ctx,
        para,
        composed,
        styles,
        para_style,
        column_width_px,
        known_square_band,
        storage,
    )?;
    let composed = recomposed.as_ref().or(composed);
    // Reflow has no saved vertical ladder which could restore omitted spacing.
    // Reserve the same paragraph before-space consumed by the composed paint
    // path; otherwise the next object's shared origin rewinds into prior text.
    let flow_spacing = crate::renderer::reflow_spacing::plain_text_spacing(para, para_style, 0);
    let spacing_before = flow_spacing
        .map(|s| s.before)
        .unwrap_or_else(|| para_style.map_or(0.0, |s| s.spacing_before));
    let spacing_after = flow_spacing
        .map(|s| s.after)
        .unwrap_or_else(|| para_style.map_or(0.0, |s| s.spacing_after));
    // [Task #874 Case 3] `<...>` 단독 paragraph 의 paragraph-level extra spacing 제거.
    // 이전 #866 Stage 2 는 paragraph 위·아래 각 +20px (총 +40px) 을 paragraph 자체 height
    // 에 포함시켰으나, typeset 의 zone 전환 패딩(solo_zone_pad +16px enter +16px leave)
    // 이 이미 동일 역할을 담당하므로 이중 패딩이 발생 (한컴 PDF 대비 +48px excess, 4·5쪽
    // 누적 +17~30pt 사용자 피드백). zone 전환 패딩만 유지.

    let (line_heights, line_spacings) = resolve_line_metrics_with_storage(
        ctx,
        para,
        composed,
        styles,
        para_style,
        column_width_px,
        storage,
    )?;

    let lines_total: f64 = line_heights
        .iter()
        .zip(line_spacings.iter())
        .map(|(h, s)| h + s)
        .sum();
    // 글자처럼 취급되는 표의 **바깥 여백**은 줄 상자 밖이지만 쪽 예산은 차지한다.
    // 한컴 저장 lineseg 의 vertsize 가 `표 높이 + outMargin(위+아래)` 이다(실측 18/18).
    // 줄 높이 자체에 더하면 그리기 좌표까지 밀려 조판이 무너지므로(실측 82.3%→54.0%),
    // **예산 값(total_height·height_for_fit)에만** 더한다.
    //
    // 🔴 이 가산분은 `tac_outer_margin_v_px` 로 따로 들고 다닌다. HWPX 저장조판의
    // "사다리가 문단 여백을 뺐는가" 지문(아래 `ladder_omits_spacing`)이 **±2px 창**이라,
    // 이 3.7px 가 섞이면 판정이 뒤집혀 cap 승격과 전방 스냅이 통째로 사라진다.
    // 그러면 표가 없는 뒤 문단까지 32px 씩 당겨 올라가 용지 밖으로 밀린다(실측 28.3px).
    //
    // 🔴 **저장 조판이 없는 문단에만** 더한다. 파일에서 열린 문단은 한컴이 계산해 둔
    // `lineseg` 를 그대로 쓰므로 여기서 또 더하면 이중 가산이 되어, 분할 표 꼬리가 페이지를
    // 단독 점유하고 뒤 본문이 밀린다(#2373 핀: 한글 2022 정답지 4쪽 ↔ 가산 시 5쪽).
    // 다시 조판해야 하는 문단(붙여넣기·생성계)에서만 이 몫이 실제로 빠져 있다.
    //
    // 줄 상자가 이미 그 여백을 담았으면 더하지 않는다. 글자 있는 host 의 조성 줄은
    // `inline_control_occupied_size_hwp` 가 `표 높이 + 바깥 여백` 으로 발행하고, 글자 없는
    // host 줄(`tac_table_host_line_metrics`)은 표 높이만 싣는다. 표의 점유 상자에서 가장 큰
    // 줄 높이를 뺀 부족분만 예산에 둔다.
    let tac_outer_margin_v_px: f64 = if crate::renderer::para_has_no_stored_line_segs(para) {
        crate::renderer::float_placement::tac_table_outer_margin_shortfall_px(
            para,
            line_heights.iter().copied().fold(0.0f64, f64::max),
            ctx.dpi(),
        )
    } else {
        0.0
    };
    let total_height = spacing_before + lines_total + spacing_after + tac_outer_margin_v_px;

    // Page fit ends at the accepted line/object occupancy. Paragraph-after
    // spacing advances a successor; it cannot push this paragraph's last line
    // onto another page by itself.
    let trailing_ls = line_spacings.last().copied().unwrap_or(0.0);
    let height_for_fit = {
        let metric = (total_height - trailing_ls - spacing_after).max(0.0);
        // [#7824] 저장 사다리의 줄 범위는 한/글이 계산한 원본 줄일 때만 상한이 된다.
        // 합성 사다리는 문단 위 간격을 포함하지 않으므로 적합성 상한으로 쓰지 않는다.
        // 문단 아래 간격은 위 metric에서 이미 한 번 제외했다.
        let authored_line_segs = para.line_segs.iter().all(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        });
        // 머리말·꼬리말·감추기 조판 부호는 본문 줄을 차지하지 않는다.
        // HWP5에서 내보낸 HWPX도 원본의 줄 위치를 보존한다. 저장 범위 대신
        // 큰 줄 상자를 다시 합산하면 본문 끝의 마지막 줄이 다음 쪽으로 밀릴 수 있다.
        let controls_preserve_body_span = para.controls.is_empty()
            || (ctx.profile().hwp5_stored_pagination_layout()
                && !ctx.profile().session_edited()
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && para.line_segs.len() > 1
                && para.controls.iter().all(|control| {
                    matches!(
                        control,
                        Control::Header(_) | Control::Footer(_) | Control::PageHide(_)
                    )
                }));
        let vpos_metric = if recomposed.is_none()
            && controls_preserve_body_span
            && authored_line_segs
            && !crate::renderer::para_has_no_stored_line_segs(para)
        {
            para.line_segs
                .first()
                .zip(para.line_segs.last())
                .and_then(|(first, last)| {
                    // 끝점만 비교하면 **문단 중간에서 리셋되는 사다리**를 놓친다.
                    // 쪽을 넘나드는 문단은 vpos 가 0 으로 돌아갔다가 다시 오르므로
                    // 첫↔끝은 증가로 보이지만 span 은 무의미하다 (#3751 · 1170000 입법역량
                    // pi=1265: 48000 →[line7 리셋]→ 62400, span 208px 인데 실제
                    // 34줄 1088px — fit 이 208 로 판정해 쪽을 863.9px 넘겼다).
                    // 사다리 전체가 단조 증가일 때만 span 을 쓴다.
                    let monotonic = para
                        .line_segs
                        .windows(2)
                        .all(|w| w[1].vertical_pos >= w[0].vertical_pos);
                    let has_progressing_vpos = para.line_segs.len() <= 1
                        || (monotonic && last.vertical_pos > first.vertical_pos);
                    if !has_progressing_vpos {
                        return None;
                    }
                    let span = last
                        .vertical_pos
                        .saturating_add(last.line_height)
                        .saturating_sub(first.vertical_pos);
                    (span > 0).then_some(hwpunit_to_px(span, ctx.dpi()))
                })
        } else {
            None
        };
        // 원본 스냅샷이 있다는 사실과 사다리가 실제로 재구성됐다는 사실은
        // 다르다. 저장 축이 그대로면 span 밖의 앞 간격을 fit에도 예약한다.
        // 실제로 정규화한 소비 축만 수용한 흐름 원점에서 시작한다.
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
        vpos_metric
            .map(|v| {
                let outside_before = if ladder_rebuilt { 0.0 } else { spacing_before };
                metric.min(outside_before + v)
            })
            .unwrap_or(metric)
    };

    // 표 없는 일반 본문에는 배치용 줄 사본을 만들지 않는다.
    let computed_host_lines = recomposed
        .as_ref()
        .or_else(|| {
            (para.stored_text_partition_is_dirty()
                || crate::renderer::para_has_no_stored_line_segs(para))
            .then_some(composed)
            .flatten()
        })
        .filter(|comp| {
            para.controls.iter().enumerate().any(|(index, control)| {
                matches!(control, Control::Table(table)
                    if is_para_topbottom_float(&table.common)
                        || comp.frame_owns_inline_table(index))
            })
        })
        .map(|comp| -> Result<Vec<_>, S::Error> {
            // 높이 보정이 줄 수를 바꾼 다른 owner의 결과를 문자 경계에 억지로 zip하지 않는다.
            if comp.lines.len() != line_heights.len() || comp.lines.len() != line_spacings.len() {
                return Ok(Vec::new());
            }
            let mut top = 0.0;
            storage.collect(comp.lines.iter().enumerate().map(|(i, line)| {
                let resolved = crate::renderer::float_placement::ParagraphHostLine {
                    char_start: line.char_start,
                    top,
                    height: line_heights[i],
                };
                top += line_heights[i] + line_spacings[i];
                resolved
            }))
        })
        .transpose()?;
    let host_composition = composed
        .filter(|comp| {
            computed_host_lines.is_some()
                && !comp.lines.is_empty()
                && comp.lines.len() == line_heights.len()
                && comp.lines.len() == line_spacings.len()
                && comp.lines.iter().enumerate().all(|(index, line)| {
                    line_heights[index] == hwpunit_to_px(line.line_height, ctx.dpi())
                        && line_spacings[index] == hwpunit_to_px(line.line_spacing, ctx.dpi())
                })
        })
        .map(|comp| {
            storage.bytes(
                std::mem::size_of::<ComposedParagraph>() + 2 * std::mem::size_of::<usize>(),
            )?;
            Ok::<_, S::Error>(std::sync::Arc::new(crate::storage::try_clone(
                comp, storage,
            )?))
        })
        .transpose()?;
    let tail_line_remaining_width = (|| -> Result<Option<f64>, S::Error> {
        if !para.controls.iter().any(|control| {
            matches!(control, Control::Table(table) if is_para_topbottom_float(&table.common))
        }) {
            return Ok(None);
        }
        let Some(comp) = composed else {
            return Ok(None);
        };
        let Some(line) = comp.lines.last() else {
            return Ok(None);
        };
        // Tabs need their resolved tab-stop positions, not font advances.
        // Do not manufacture a line miss from an unsupported measurement.
        if line.has_line_break || line.runs.iter().any(|run| run.text.contains('\t')) {
            return Ok(None);
        }
        let Some(cw) = column_width_px else {
            return Ok(None);
        };
        let Some(style) = para_style else {
            return Ok(None);
        };
        let available =
            cw - crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                style.margin_left,
                style.indent,
                comp.lines.len() - 1,
            ) - style.margin_right;
        let text_width = crate::renderer::composer::estimate_composed_line_width_with_storage(
            line, styles, storage,
        )?;
        let inline_width: f64 = comp
            .tac_controls
            .iter()
            .filter(|(position, _, _)| *position >= line.char_start)
            .map(|(_, width, _)| hwpunit_to_px(*width, ctx.dpi()))
            .sum();
        let remaining = available - text_width - inline_width;
        Ok(
            (available.is_finite() && available > 0.0 && remaining.is_finite())
                .then_some(remaining),
        )
    })()?;
    let exact_reflow_text_box = flow_spacing.is_some()
        && !known_square_band
        && !ctx.uniform_filler_ladder()
        && composed.is_some_and(|comp| {
            comp.lines.len() == line_heights.len()
                && comp.lines.len() == line_spacings.len()
                && !comp.lines.is_empty()
                && comp.lines.iter().enumerate().all(|(index, line)| {
                    line_heights[index] > 0.0
                        && line_heights[index] == hwpunit_to_px(line.line_height, ctx.dpi())
                        && line_spacings[index] == hwpunit_to_px(line.line_spacing, ctx.dpi())
                })
        });
    // 원본 줄/개체의 별도 점유가 없는 재조판 본문은 실제 줄 결과를 전달한다.
    // 측정 메트릭과 다른 구성에는 추정 여백을 제거할 근거가 없다.
    let computed_paragraph = recomposed
        .as_ref()
        .filter(|comp| {
            ((crate::renderer::para_has_no_stored_line_segs(para) && para.controls.is_empty())
                || crate::renderer::composer::is_footnote_text_host(para))
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && !comp.lines.is_empty()
                && comp.lines.len() == line_heights.len()
                && comp.lines.len() == line_spacings.len()
                && comp
                    .lines
                    .iter()
                    .zip(line_heights.iter().zip(&line_spacings))
                    .all(|(line, (&height, &spacing))| {
                        (hwpunit_to_px(line.line_height, ctx.dpi()) - height).abs()
                            <= ctx.dpi() / 7200.0
                            && (hwpunit_to_px(line.line_spacing, ctx.dpi()) - spacing).abs()
                                <= ctx.dpi() / 7200.0
                    })
        })
        .map(|value| crate::storage::try_clone(value, storage))
        .transpose()?;
    Ok(FormattedParagraph {
        stored_ladder_is_filler: ctx.uniform_filler_ladder(),
        exact_reflow_text_box,
        computed_paragraph,
        tail_line_remaining_width,
        computed_host_lines,
        host_composition,
        square_host_plan: None,
        total_height,
        line_heights,
        line_spacings,
        spacing_before,
        spacing_after,
        height_for_fit,
        tac_outer_margin_v_px,
    })
}

/// 기존 frame 재구성의 선택과 읽기 borrow 범위를 보존한다.
fn recompose_for_flow_with_storage<S: crate::storage::Storage>(
    ctx: &ParagraphFormatContext<'_>,
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    styles: &ResolvedStyleSet,
    para_style: Option<&ResolvedParaStyle>,
    column_width_px: Option<f64>,
    known_square_band: bool,
    storage: &S,
) -> Result<Option<ComposedParagraph>, S::Error> {
    // [Task #1042 Stage 6c] line_segs.empty paragraph 의 typeset/layout 측정 정합 —
    // paragraph_layout (렌더링 path) 는 Stage 6b 에서 recompose_for_cell_width 로 column
    // 기반 wrap 을 적용하지만, format_paragraph (typeset/measurement path) 는 원본
    // compose_lines fallback (CHARS_PER_LINE=45) 결과로 측정 → 두 path 의 line_count 불일치
    // 발생 (e.g. sample16 변환기 pi=417: typeset 2 lines / layout 1 line, +10.4 px gap).
    // 동일 recompose 를 typeset 측에도 적용해 paragraph height 측정 정합.
    match (composed, column_width_px) {
        (Some(c), Some(cw)) if cw > 0.0 => {
            let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
            let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
            let inner = (cw - margin_l - margin_r).max(0.0);
            // 문단 상자는 편집 경로(`DocumentCore::reflow_paragraph`)의 가용 폭과
            // 같아야 한다 — 한 문단이 어느 경로로 왔는지에 따라 다른 폭을 갖지
            // 않게 한다. 들여쓰기/내어쓰기는 이 상자 **안에서**
            // `layout_paragraph_in_frame` 의 indent_px 가 적용한다.
            // `body_for_style`, not `body`: the list-origin blocker is part of
            // the box, so a route that skips it publishes a different origin
            // for the same paragraph.
            let paragraph_box =
                crate::renderer::composer::ParagraphBox::body_for_style(cw, para_style, ctx.dpi());
            // NO_LS 와 저장분할 both go to the frame.
            if inner > 0.0 {
                let inline_table_heights = if ctx.profile().legacy_hwp3_stored_geometry() {
                    Vec::new()
                } else {
                    crate::renderer::composer::reflow_inline_table_heights_with_storage(
                        para,
                        styles,
                        ctx.dpi(),
                        storage,
                    )?
                };
                crate::renderer::composer::recompose_stored_lines_in_frame_with_known_square_band_with_storage(
                    c,
                    para,
                    paragraph_box,
                    inner,
                    styles,
                    ctx.dpi(),
                    ctx.profile().stored_geometry_policy(),
                    crate::renderer::composer::StoredRowMissPolicy::Reflow,
                    &ctx.float_carve_evidence(),
                    known_square_band,
                    ctx.profile().hwpx_stored_layout(),
                    ctx.uniform_filler_ladder(),
                    &inline_table_heights,
                    storage,
                )
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

/// 구성된 줄/저장 줄/빈 문단 경로의 기존 메트릭과 보정을 계산한다.
fn resolve_line_metrics_with_storage<S: crate::storage::Storage>(
    ctx: &ParagraphFormatContext<'_>,
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    styles: &ResolvedStyleSet,
    para_style: Option<&ResolvedParaStyle>,
    column_width_px: Option<f64>,
    storage: &S,
) -> Result<(Vec<f64>, Vec<f64>), S::Error> {
    let ls_val = para_style.map(|s| s.line_spacing).unwrap_or(160.0);
    let ls_type = para_style
        .map(|s| s.line_spacing_type)
        .unwrap_or(crate::model::style::LineSpacingType::Percent);

    // [Task #901 Stage 7] wrap zone host paragraph 의 whitespace-only line 은 height 제외.
    // paragraph_layout 의 skip_advance_empty_wrap 와 정합 — pagination 의 height 계산
    // 이 시각 렌더링과 어긋나 paragraph 11 등이 잘못 다음 페이지로 분할되는 문제 해소.
    let has_picture_shape_square_wrap = para.controls.iter().any(|c| {
        use crate::model::shape::TextWrap;
        let common_opt = match c {
            Control::Picture(pic) if !pic.common.treat_as_char => Some(&pic.common),
            Control::Shape(s) if !s.common().treat_as_char => Some(s.common()),
            _ => None,
        };
        common_opt
            .map(|cm| matches!(cm.text_wrap, TextWrap::Square))
            .unwrap_or(false)
    });
    let has_treat_as_char_picture_shape = para.controls.iter().any(|c| {
        matches!(
            c,
            Control::Picture(pic) if pic.common.treat_as_char
        ) || matches!(
            c,
            Control::Shape(shape) if shape.common().treat_as_char
        )
    });
    let (mut line_heights, mut line_spacings): (Vec<f64>, Vec<f64>) = if let Some(comp) = composed {
        let tac_offsets_px: Vec<(usize, f64, usize)> = storage.collect(
            comp.tac_controls
                .iter()
                .map(|(pos, width_hu, control_index)| {
                    (*pos, hwpunit_to_px(*width_hu, ctx.dpi()), *control_index)
                }),
        )?;
        let line_available_width_px = |line_idx: usize| {
            column_width_px.map(|cw| {
                let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                let indent = para_style.map(|s| s.indent).unwrap_or(0.0);
                let effective_margin_l =
                    crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                        margin_l, indent, line_idx,
                    );
                (cw - effective_margin_l - margin_r).max(0.0)
            })
        };
        // 해소한 들여쓰기 단위는 본문과 수식 줄이 그대로 공유한다.
        // 수식 전용이라는 이유로 저장 단위를 다시 곱하지 않는다.
        let equation_line_available_width_px = line_available_width_px;
        // [#2004] 동일 char_start 에 tac(글자처럼) 그림이 다수 앵커되어 각자 한 줄씩
        // 차지하는 "이미지 스택" 문단: tac_control_indices_for_line 의 char-range 매핑이
        // [start, next_start)=[0,0) 로 비어 중간 줄이 empty_tac_guide_line(0 높이)로 붕괴한다
        // ([860, 0.., 860] 패턴). 한글은 각 그림을 쪽당 1장씩 배치하므로 각 줄에 순서대로
        // 그림 높이를 직접 부여해 pagination 이 줄별로 쪽을 나누게 한다. 게이트를
        // (tac-그림-only + 그림수==줄수 + 전부 동일 char_start + 모든 높이>8px) 로 좁혀
        // 일반 인라인 그림/텍스트 문단 회귀를 차단한다.
        let stacked_tac_picture_heights: Option<Vec<f64>> = {
            let tacs = &comp.tac_controls;
            if para_is_treat_as_char_picture_only(para)
                && tacs.len() >= 2
                && comp.lines.len() == tacs.len()
                && comp
                    .lines
                    .iter()
                    .all(|l| l.char_start == comp.lines[0].char_start)
            {
                let hs: Vec<f64> = storage.collect(tacs.iter().map(|(_, _, ci)| {
                    para.controls
                        .get(*ci)
                        .and_then(|c| crate::renderer::tac_object_flow_height_px(c, ctx.dpi()))
                        .unwrap_or(0.0)
                }))?;
                (hs.iter().all(|h| *h > 8.0)).then_some(hs)
            } else {
                None
            }
        };
        let mut pairs = storage.vec(comp.lines.len())?;
        let mut prev_line_reserved_tac_picture_height: Option<f64> = None;
        for (line_idx, line) in comp.lines.iter().enumerate() {
            if !ctx.profile().session_edited() && !ctx.profile().hwp3_layout() {
                if let Some(height) = crate::renderer::stored_picture_guide_line_height_px(
                    para,
                    comp,
                    line_idx,
                    ctx.dpi(),
                ) {
                    storage.push(
                        &mut pairs,
                        (height, hwpunit_to_px(line.line_spacing, ctx.dpi())),
                    )?;
                    prev_line_reserved_tac_picture_height = None;
                    continue;
                }
            }
            if let Some(ref hs) = stacked_tac_picture_heights {
                let ls_px = hwpunit_to_px(line.line_spacing, ctx.dpi());
                storage.push(&mut pairs, (hs[line_idx], ls_px))?;
                prev_line_reserved_tac_picture_height = Some(hs[line_idx]);
                continue;
            }
            let runs_all_whitespace = line.runs.iter().all(|r| r.text.trim().is_empty());
            let line_has_tac_control =
                line_has_tac_control_with_storage(para, comp, line_idx, storage)?;
            // [#6972] 저장 줄 높이가 TAC 개체 하나의 흐름 높이와 같으면 그 줄은
            // 개체가 **소유한 줄**이지 빈 guide 줄이 아니다. composer 가 두 줄에
            // 같은 char_start 를 실으면 `tac_control_indices_for_line` 의 char-range
            // 매핑이 [start, start) 로 비어 `line_has_tac_control` 이 거짓이 되고,
            // 전면 크기 TAC 그림 줄(56288 1쪽: 72347HU = 964.6px)이 통째로 0 이 된다.
            // 렌더는 같은 줄을 964.6px 로 그리므로 조판만 어긋나 뒤 개체가 그림 위로
            // 올라온다. 소유 판정은 `line_owning_tac_object_height_px` 하나로 한다(#4333).
            let line_owns_tac_object = crate::renderer::line_owning_tac_object_height_px(
                para,
                hwpunit_to_px(line.line_height, ctx.dpi()),
                ctx.dpi(),
            )
            .is_some();
            let empty_tac_guide_line = runs_all_whitespace
                && !line_has_tac_control
                && !line_owns_tac_object
                && comp
                    .lines
                    .get(line_idx + 1)
                    .is_some_and(|next| next.char_start == line.char_start)
                && comp
                    .tac_controls
                    .iter()
                    .any(|(pos, _, _)| *pos == line.char_start);
            if empty_tac_guide_line {
                storage.push(&mut pairs, (0.0, 0.0))?;
                prev_line_reserved_tac_picture_height = None;
                continue;
            }
            // [#6086] 같은 vpos·다른 column_start 의 연속 저장 세그는 어울림
            // 개체가 한 줄을 좌/우로 가른 **수평 분할**이다 — 같은 시각적
            // 줄이므로 뒤 세그는 높이를 계상하지 않는다. 30098: 순서도 상자
            // 옆 빈 문단 12개가 2세그 세로 적층으로 ×2 계상되어 +288px,
            // 16쪽 vs 한글 15쪽. (#6035 의 쪽-리셋 동일-vpos 쌍은 column_start
            // /폭이 같아 이 게이트에 걸리지 않는다.)
            let horizontal_split_continuation = line_idx > 0
                && comp.lines.len() == para.line_segs.len()
                && para
                    .line_segs
                    .get(line_idx)
                    .zip(para.line_segs.get(line_idx - 1))
                    .is_some_and(|(cur, prev)| {
                        let real = |seg: &crate::model::paragraph::LineSeg| {
                            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        };
                        real(cur)
                            && real(prev)
                            && cur.vertical_pos >= 0
                            && cur.vertical_pos == prev.vertical_pos
                            && cur.column_start != prev.column_start
                    });
            if horizontal_split_continuation {
                storage.push(&mut pairs, (0.0, 0.0))?;
                prev_line_reserved_tac_picture_height = None;
                continue;
            }
            let line_owns_tac_table = comp.lines.len() == para.line_segs.len()
                && para.controls.iter().enumerate().any(|(ci, control)| {
                    matches!(control, Control::Table(table)
                        if table.common.treat_as_char && table.common.height > 0
                            && crate::renderer::layout::control_line_seg_index(para, ci) == Some(line_idx)
                            && para.line_segs.get(line_idx).is_some_and(|seg|
                                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                    && i64::from(seg.line_height) >= i64::from(table.common.height)))
                });
            // Square wrap host 의 빈 wrap guide 줄은 높이를 제외하되, 같은 줄에
            // TAC 수식/개체가 있으면 실제 콘텐츠 줄이므로 정상 advance 를 보존한다.
            if has_picture_shape_square_wrap
                && runs_all_whitespace
                && !line_has_tac_control
                // 같은 문자 위치 때문에 귀속 범위가 비어도 개체 소유 줄은 안내 줄이 아니다.
                && !line_owns_tac_object
                && !line_owns_tac_table
                && !(comp.lines.len() == para.line_segs.len()
                    && column_width_px.is_some_and(|width| {
                        crate::renderer::height_measurer::stored_empty_line_occupies_full_row(
                            para,
                            line_idx,
                            width,
                            ctx.dpi(),
                        )
                    }))
            {
                storage.push(&mut pairs, (0.0, 0.0))?;
                prev_line_reserved_tac_picture_height = None;
                continue;
            }
            let raw_lh = hwpunit_to_px(line.line_height, ctx.dpi());
            let raw_text_height = para
                .line_segs
                .get(line_idx)
                .map(|seg| hwpunit_to_px(seg.text_height, ctx.dpi()))
                .unwrap_or(0.0);
            let max_fs = crate::renderer::composed_line_max_font_size(line, para, styles);
            let text_before_picture_line = text_line_is_picture_lead_in_with_storage(
                para,
                comp,
                line_idx,
                raw_lh,
                max_fs,
                ctx.dpi(),
                storage,
            )?;
            let tac_picture_height =
                crate::renderer::line_owning_tac_object_height_px(para, raw_lh, ctx.dpi());
            let tac_picture_height = if text_before_picture_line {
                None
            } else {
                tac_picture_height.or_else(|| {
                    (has_treat_as_char_picture_shape
                        && !runs_all_whitespace
                        && max_fs > 0.0
                        && raw_lh > max_fs * 2.0)
                        .then_some(raw_lh)
                })
            };
            if runs_all_whitespace
                && tac_picture_height.is_none()
                && prev_line_reserved_tac_picture_height
                    .map(|prev| (raw_lh - prev).abs() <= 8.0)
                    .unwrap_or(false)
            {
                storage.push(&mut pairs, (0.0, 0.0))?;
                prev_line_reserved_tac_picture_height = None;
                continue;
            }
            // [#5854] 통짜 합성 사다리 문서는 저장 `line_height` 가 글자 크기보다
            // 크든 작든 실측이 아니다 — 항상 글꼴·문단 스타일로 다시 뽑는다.
            let computed_empty_host = para.controls.iter().any(|control| {
                matches!(control, Control::Table(table)
                    if crate::renderer::float_placement::computed_empty_table_host(para, table))
            });
            // [#10019] 다음 저장 줄이 전진을 입증한 한/글 저장 줄은 글자보다 작아도 합성 줄이 아니다.
            let attested_short_line = raw_lh < max_fs
                && crate::renderer::stored_line_advance_attested(para, line_idx, line.line_height);
            // 고정 줄 간격 0 이 정한 저장 줄은 누락된 줄이 아니다.
            let declared_zero_line =
                crate::renderer::fixed_zero_line_keeps_height(raw_lh, ls_type, ls_val);
            let recompute_lh = text_before_picture_line
                || (max_fs > 0.0
                    && !declared_zero_line
                    && ((raw_lh < max_fs && !attested_short_line)
                        || ctx.uniform_filler_ladder()
                        || computed_empty_host));
            let (lh, line_spacing_px) = if recompute_lh {
                // [Task #1042 Stage 6c] HWP3/HWP5 line_segs 의 (line_height=base,
                // line_spacing=extra) 의미와 정합되게 분해 — 종전 처럼 ls_val/100 전체를
                // line_height 에 baking 하고 line_spacing_px=0 으로 두면 trailing_ls 제거
                // 효과 (height_for_fit) 가 line_segs 있는 path 와 어긋남.
                use crate::model::style::LineSpacingType;
                if text_before_picture_line {
                    (max_fs.max(1.0), hwpunit_to_px(line.line_spacing, ctx.dpi()))
                } else {
                    match ls_type {
                        LineSpacingType::Percent => {
                            // [#2279] sub-100% 퍼센트 음수 gap 존중 (line_breaking 정합)
                            // 0% 는 실값이다 — line_breaking 과 같은 계약(>=)으로 맞춘다.
                            let extra = if ls_val >= 0.0 {
                                max_fs * (ls_val - 100.0) / 100.0
                            } else {
                                0.0
                            };
                            (max_fs, extra)
                        }
                        LineSpacingType::Fixed => (ls_val.max(max_fs), 0.0),
                        LineSpacingType::SpaceOnly => (max_fs, ls_val.max(0.0)),
                        LineSpacingType::Minimum => (ls_val.max(max_fs), 0.0),
                    }
                }
            } else if attested_short_line {
                (raw_lh, hwpunit_to_px(line.line_spacing, ctx.dpi()))
            } else {
                crate::renderer::corrected_line_metrics_for_source(
                    raw_lh,
                    raw_text_height,
                    hwpunit_to_px(line.line_spacing, ctx.dpi()),
                    max_fs,
                    ls_type,
                    ls_val,
                    para.controls.is_empty(),
                    crate::renderer::controls_mark_section_start(&para.controls),
                )
            };
            let extra_rows =
                crate::renderer::equation_tac_flow::compute_equation_only_tac_line_flow_with_storage(
                    Some(para),
                    comp,
                    &tac_offsets_px,
                    line_idx,
                    equation_line_available_width_px(0).unwrap_or(f64::INFINITY),
                    equation_line_available_width_px(1).unwrap_or(f64::INFINITY),
                    storage,
                )?
                .map(|flow| flow.extra_rows)
                .unwrap_or(0);
            // Pagination은 배치 cursor와 다른 예약 계약을 사용한다. 저장 사다리의
            // 짧은 text advance를 여기에도 적용하면 미주·글자처럼 취급되는 개체의
            // page budget이 줄어들어 이전 줄에 과적재된다. #6656은
            // HeightMeasurer의 fallback 측정 정합 범위이므로 typeset 예약 높이는
            // 종전 줄 상자를 유지한다.
            let flow_lh = lh + extra_rows as f64 * (lh + line_spacing_px);
            // 글자가 없는 개체 줄은 저장 사다리에서 다음 줄과 겹칠 수 있다(통계 보고서
            // 첫 문단: 조판부호 줄과 글상자 줄이 모두 lh=3403 인데 vpos 500→600). 한글은
            // 저장 vpos 차이만큼만 전진하므로 줄 상자를 통째로 쌓으면 뒤 내용이 그만큼
            // (+44px) 밀린다.
            let stored_overlap_advance =
                crate::renderer::stored_line_ladder::stored_overlap_advance_hu(
                    para,
                    line_idx,
                    comp.lines.len(),
                    runs_all_whitespace,
                )
                .and_then(|advance| i32::try_from(advance).ok())
                .map(|advance| hwpunit_to_px(advance, ctx.dpi()))
                .filter(|advance| *advance < flow_lh + line_spacing_px);
            if let Some(advance) = stored_overlap_advance {
                storage.push(&mut pairs, (advance, 0.0))?;
                prev_line_reserved_tac_picture_height = None;
                continue;
            }
            storage.push(&mut pairs, (flow_lh, line_spacing_px))?;
            prev_line_reserved_tac_picture_height = tac_picture_height;
        }
        if pairs.is_empty() {
            if let Some(metric) = empty_paragraph_fallback_line_metrics(
                para,
                styles,
                para_style,
                ctx.profile().hwp3_layout(),
            ) {
                storage.push(&mut pairs, metric)?;
            }
        }
        // [#2287] 저장 LINE_SEG 없는 빈 anchor 문단의 TAC 그림/도형 —
        // composed lines 가 비어 문단 플로우가 0 으로 붕괴하는 것을
        // 개체 폭 greedy wrap 줄 메트릭 합성으로 방지.
        if pairs.is_empty() {
            if let Some(metrics) = crate::renderer::tac_object_stack_line_metrics_with_storage(
                para,
                ctx.dpi(),
                line_available_width_px(0),
                styles,
                para_style,
                storage,
            )? {
                storage.extend(&mut pairs, metrics)?;
            }
        }
        // [#7418] 저장 줄 없는 글자처럼 취급 표 host — 표 줄의 줄간격을 잃지 않는다.
        if pairs.is_empty() {
            if let Some(metric) =
                crate::renderer::tac_table_host_line_metrics(para, ctx.dpi(), styles, para_style)
            {
                storage.push(&mut pairs, metric)?;
            }
        }
        // 저장 LINE_SEG가 전혀 없는 빈 문단도 composer는 placeholder line 하나를
        // 남길 수 있다. 그 경우 `pairs.is_empty()`만으로는 fallback에 들어가지 않아
        // 400HU(약 5.3px)로 축소된다. 한글은 이 문단을 저장 글자모양과 줄간격의
        // 완전한 줄박스로 취급하므로, placeholder 유무와 관계없이 같은 메트릭을
        // 적용해야 pagination과 SVG 렌더가 일치한다 (#3820 p81–82).
        if let Some(metric) = empty_paragraph_fallback_line_metrics(
            para,
            styles,
            para_style,
            ctx.profile().hwp3_layout(),
        ) {
            pairs.clear();
            storage.push(&mut pairs, metric)?;
        }
        storage.unzip(pairs)?
    } else if !para.line_segs.is_empty() {
        storage.unzip(para.line_segs.iter().map(|seg| {
            (
                hwpunit_to_px(seg.line_height, ctx.dpi()),
                hwpunit_to_px(seg.line_spacing, ctx.dpi()),
            )
        }))?
    } else if let Some((lh, ls)) =
        empty_paragraph_fallback_line_metrics(para, styles, para_style, ctx.profile().hwp3_layout())
    {
        (storage.collect([lh])?, storage.collect([ls])?)
    } else {
        (
            storage.collect([hwpunit_to_px(400, ctx.dpi())])?,
            storage.collect([0.0])?,
        )
    };
    if has_treat_as_char_picture_shape
        && line_heights.len() == 2
        && line_heights[0] > 80.0
        && (line_heights[0] - line_heights[1]).abs() <= 8.0
    {
        line_heights[1] = 0.0;
        line_spacings[1] = 0.0;
    }

    // [#2019 부분 완화] 부동 개체 전용 빈 앵커 문단(별지 서식): 이 경로는
    // 81쪽 산란 재발을 막기 위해 stored line_height 를 빈 문단 fallback 으로 낮춘다.
    // 다만 이것은 한글 2020/2022 정합 모델이 아니다. 일부 Paper 앵커 개체는 실제 렌더
    // extent 를 page-local pagination 에 반영해야 하며, #2019 v3 에서 이 부분을 다시
    // 풀어야 한다. 자리차지·tac=true 는 helper 에서 제외되어 예약 유지.
    // [#7840] 이 축소의 전제는 «저장 줄이 떠 있는 개체의 위치 보조값일 뿐 흐름을 밀지
    // 않는다» 이다. 원본 사다리가 다음 문단을 바로 이 줄의 `줄 높이 + 줄간격` 만큼 전진시켜
    // 두었으면 한/글은 그 줄 상자를 흐름에 실었다(1150200 1쪽: 글앞 직선 앵커 빈 문단
    // vpos 1800 → 다음 문단 4700 = 1800 + 1000 + 1900). 그 줄은 축소하지 않는다.
    // 같은 vpos 에 겹쳐 앉은 앵커들(#2019 74312 다단 구역)은 전진이 없으므로 종전대로다.
    let stored_ladder_advances_anchor_line = (ctx.profile().hwp5_stored_pagination_layout()
        || ctx.profile().hwpx_stored_layout())
        && !ctx.profile().session_edited()
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && matches!(para.line_segs.as_slice(), [line]
        if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.line_height > 0
            && line.line_spacing >= 0
            && ctx.next_stored_vpos().is_some_and(|next| {
                i64::from(next)
                    == i64::from(line.vertical_pos)
                        + i64::from(line.line_height)
                        + i64::from(line.line_spacing)
            }));
    if stored_ladder_advances_anchor_line
        && crate::renderer::layout::para_is_floating_overlay_anchor(para)
    {
        let line = &para.line_segs[0];
        line_heights = storage.collect([hwpunit_to_px(line.line_height, ctx.dpi())])?;
        line_spacings = storage.collect([hwpunit_to_px(line.line_spacing, ctx.dpi())])?;
    } else if crate::renderer::layout::para_is_floating_overlay_anchor(para) {
        let (lh, ls) = empty_paragraph_fallback_line_metrics(
            para,
            styles,
            para_style,
            ctx.profile().hwp3_layout(),
        )
        .unwrap_or((hwpunit_to_px(400, ctx.dpi()), 0.0));
        line_heights = storage.collect([lh])?;
        line_spacings = storage.collect([ls])?;
    }

    Ok((line_heights, line_spacings))
}
