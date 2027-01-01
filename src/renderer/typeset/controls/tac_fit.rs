//! 일반 TAC 표 문단의 배치 전 수용 판단.
//! 줄 상자·실측·저장 경계의 기존 선택 순서를 보존하고 상태 쓰기는 조정자에 맡긴다.

use super::super::paragraph::metrics::FormattedParagraph;
use super::super::{
    line_seg_visible_bounds_px, saved_table_bounds_fit_at_flow_tail, stored_tac_table_frame_height,
};
use super::tac_flow::TacFlowQuery;
use crate::model::{
    control::Control, paragraph::Paragraph, provenance::LayoutCompatibilityProfile,
};
use crate::renderer::{height_measurer::MeasuredTable, hwpunit_to_px, pagination::PageItem};

pub(in crate::renderer::typeset) struct TacFitPage<'a> {
    pub empty_prefix_consumed_reset: bool,
    pub profile: LayoutCompatibilityProfile,
    pub current_height: f64,
    pub base_column_height: f64,
    pub vpos_page_base: Option<i32>,
    pub vpos_lazy_base: Option<i32>,
    pub vpos_col_anchor: f64,
    pub current_items: &'a [PageItem],
    /// 앞 문단이 이 쪽 맨 위로 넘긴 개체가 차지한 자리. 단을 닫을 때 항목이 되므로
    /// `current_items`에는 아직 없다.
    pub carried_frame: bool,
    /// 흐름을 쓰지 않은 단. 새 단과 같으므로 표를 넘길 까닭이 없다.
    pub column_is_unspent: bool,
}

pub(in crate::renderer::typeset) struct TacFitPlan {
    pub tac_count: usize,
    pub has_tac: bool,
    // 뒤쪽 저장 높이 cap도 동일한 편집 후 실측 결과를 소비한다.
    pub measured_tac_floor: Option<f64>,
    pub advance_before_place: bool,
}

/// 가용 높이(진단 포함)는 원래 저장 경계/최종 fit 위치에서만 조회한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare<S: crate::storage::Storage>(
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    measured_tables: &[MeasuredTable],
    page: TacFitPage<'_>,
    available_height: impl Fn() -> f64,
    flow: TacFlowQuery<'_>,
    storage: &S,
) -> Result<TacFitPlan, S::Error> {
    let dpi = flow.dpi();
    // TAC 표 카운트 및 플러시 판단
    let tac_count = para
        .controls
        .iter()
        .filter(|c| matches!(c, Control::Table(t) if flow.is_effective_tac_table(para, t, fmt)))
        .count();

    let has_tac = tac_count > 0;
    let first_line_tac_height = if tac_count == 1 && fmt.line_heights.len() > 1 {
        para.controls.iter().find_map(|ctrl| match ctrl {
            Control::Table(t)
                if flow.is_effective_tac_table(para, t, fmt)
                    && flow.tac_table_line_index(para, t, fmt) == Some(0) =>
            {
                Some(
                    fmt.line_heights
                        .first()
                        .copied()
                        .unwrap_or_else(|| fmt.line_advance(0)),
                )
            }
            _ => None,
        })
    } else {
        None
    };
    // 셀 편집 또는 저장 줄 없는 셀 텍스트로 TAC 표가 자라면 저장 줄높이(표 선언 인코딩)
    // 기반 fit 은 과소가 된다 — 실측(mt)을 하한으로 써야 넘친 표가 pre-flush
    // 로 새 쪽에 간다(셀 Enter 재현: 실측이 선언 fit 으로 1쪽에 남아 하단이
    // 잘림). 저장 bounds 특례도 성장 표에는 무효다(저장 좌표는 편집 전 형상).
    let measured_tac_floor = has_tac
        .then(|| {
            para.controls.iter().enumerate().find_map(|(ci, ctrl)| {
                let Control::Table(t) = ctrl else { return None };
                let measured = measured_tables.iter().find(|measured| {
                    measured.para_index == para_idx && measured.control_index == ci
                })?;
                if !flow.is_effective_tac_table(para, t, fmt)
                    || !(flow.session_edited()
                        || flow.single_tac_line_has_current_cell_rows(
                            para,
                            t,
                            fmt,
                            tac_count,
                            &measured.cells,
                        ))
                {
                    return None;
                }
                let declared = hwpunit_to_px(t.common.height as i32, dpi);
                let tolerance = if flow.session_edited() { 8.0 } else { 0.5 };
                (measured.total_height > declared + tolerance).then_some(measured.total_height)
            })
        })
        .flatten();
    // 실제 TAC 배치가 사용하는 소유 줄 상자는 바깥여백을 이미 포함한다.
    // pre-flush에서 fmt와 여백을 다시 더하면 실제로 들어가는 표를 먼저 이월한다.
    let owned_single_tac_frame =
        (page.profile.hwpx_stored_layout() && tac_count == 1 && fmt.line_heights.len() == 1)
            .then(|| {
                para.controls.iter().enumerate().find_map(|(ci, control)| {
                    let Control::Table(table) = control else {
                        return None;
                    };
                    let height = crate::renderer::composer::owned_rowbreak_tac_height(para, ci)
                        .filter(|height| {
                            i64::from(*height)
                                >= i64::from(table.common.height)
                                    + i64::from(table.outer_margin_top)
                                    + i64::from(table.outer_margin_bottom)
                        })?;
                    let line_height = hwpunit_to_px(height, dpi);
                    let measured = measured_tables.iter().find(|measured| {
                        measured.para_index == para_idx && measured.control_index == ci
                    });
                    Some(measured.map_or(line_height, |measured| {
                        flow.current_single_tac_line_height(
                            para,
                            table,
                            fmt,
                            tac_count,
                            &measured.cells,
                            measured.total_height,
                            line_height,
                        )
                    }))
                })
            })
            .flatten();
    let height_for_fit = if let Some(height) = owned_single_tac_frame {
        let base = height + fmt.spacing_before;
        measured_tac_floor.map_or(base, |grown| base.max(grown))
    } else if has_tac {
        // 글자처럼 취급되는 표는 **바깥 여백(위·아래)까지 쪽 예산을 차지**한다.
        // 한컴 저장 lineseg 의 vertsize 가 `표 선언높이 + outMargin.top + outMargin.bottom`
        // 이다(본 문서 TAC 개체 18/18 일치, 2248+283+283=2814). 이 항이 빠져 쪽마다
        // 566 HU 씩 덜 쌓였고, 소제목 표가 앞 쪽 바닥에 남아 이후 쪽이 통째로 밀렸다.
        // 소유 줄이 상하 여백까지 담는 경로는 위에서 한 번만 계상한다.
        // 그 증거가 없는 저장 줄은 기존 수용 판정의 여백 보충을 유지한다.
        let tac_outer_margin_px: f64 = para
            .controls
            .iter()
            .filter_map(|ctrl| match ctrl {
                Control::Table(t) if flow.is_effective_tac_table(para, t, fmt) => {
                    Some(crate::renderer::hwpunit_to_px(
                        i32::from(t.common.margin.top) + i32::from(t.common.margin.bottom),
                        dpi,
                    ))
                }
                _ => None,
            })
            .fold(0.0f64, f64::max);
        // 저장 줄 없는 문단의 `height_for_fit` 은 바깥 여백을 이미 다 담는다. 글자 있는 host 의
        // 조성 줄은 `표 높이 + 바깥 여백` 으로 발행되고, 글자 없는 host 줄의 부족분은 format 이
        // `tac_outer_margin_v_px` 로 더했다. 여기서 또 더하면 쪽 끝에 들어가는 표를 다음 쪽으로 민다.
        let base = match first_line_tac_height {
            Some(line) => line + tac_outer_margin_px,
            None if crate::renderer::para_has_no_stored_line_segs(para) => fmt.height_for_fit,
            None => fmt.height_for_fit - fmt.tac_outer_margin_v_px + tac_outer_margin_px,
        };
        measured_tac_floor.map_or(base, |grown| base.max(grown))
    } else {
        fmt.total_height
    };
    // 빈 줄 이월 뒤에 소비한 reset은 현재 단의 원점이 아니다.
    // 앞줄의 실제 점유를 뺀 저장 하단으로 표 이월을 다시 취소하지 않는다.
    let saved_single_tac_bottom_fits = if !page.empty_prefix_consumed_reset
        && has_tac
        && tac_count <= 1
        && measured_tac_floor.is_none()
    {
        para.controls
            .iter()
            .find_map(|ctrl| match ctrl {
                Control::Table(table) if flow.is_effective_tac_table(para, table, fmt) => Some((
                    flow.tac_table_line_index(para, table, fmt).unwrap_or(0),
                    stored_tac_table_frame_height(table, dpi, height_for_fit),
                )),
                _ => None,
            })
            .and_then(|(line_idx, frame_height)| {
                para.line_segs.get(line_idx).and_then(|seg| {
                    line_seg_visible_bounds_px(seg, page.vpos_page_base.unwrap_or(0), dpi)
                        .map(|bounds| (bounds, frame_height))
                })
            })
            .is_some_and(|(bounds, frame_height)| {
                saved_table_bounds_fit_at_flow_tail(
                    bounds,
                    page.current_height,
                    available_height(),
                    frame_height,
                )
            })
    } else {
        false
    };
    // [#2311] 단일 TAC 표가 후행 줄(ctrl 1:1 lineseg, vpos==0 저장 리셋)에 있고
    // 선행 줄이 전부 TAC 그림/도형이면, 표는 아래 #1152 intra-para reset 가드가
    // 자체적으로 새 쪽 이동한다. 이때 pre-flush 를 문단 전체 높이로 판정하면
    // 잔여 공간에 들어가는 선행 전면 그림까지 통째로 밀려 한글 대비 +1쪽씩
    // 벌어진다 (10k r15 156744475: 붙임 포스터+차기 붙임 헤더 표 문단 ×2 →
    // rhwp 5쪽 vs 한글 3쪽, 저장 ls[0] vpos=5435 는 같은 쪽 배치를 명시).
    // 리셋 이전 줄들의 높이만 fit 기준으로 삼는다.
    // [#8997] 표의 줄은 컨트롤 순번이 아니라 표가 실린 저장 줄로 찾는다. 쪽 번호 위치·머리말·
    // 감추기처럼 줄을 차지하지 않는 컨트롤이 표 앞에 있어도 같은 문단이다(1543000-202100035
    // s0 pi11: 컨트롤 [그림 TAC, 쪽번호위치, 머리말, 감추기, 표 TAC], 저장 줄 0 vpos 42652 로고 ·
    // 줄 1 vpos 0 목차 표. 한컴 Print 1쪽 아래에 로고, 2쪽에 목차 표).
    // 리셋 앞 줄에 앵커된 문단 기준 개체(글자처럼 취급하지 않은 그림·도형)도 그 줄과 함께
    // 앞 쪽에 남는다. 저장 줄 0 이 리셋 앞에 있으면 한컴은 개체를 그 줄의 쪽에 두므로
    // 개체가 흐름에서 차지하는 아래끝(오프셋 + 높이 + 바깥 여백)만 fit 에 더한다
    // (156746464: 줄 0 vpos 68684 의 문단 기준 자리차지 로고 3163HU, 줄 1 vpos 0 의 표 TAC.
    // 한컴 2024 Print 1쪽 아래에 로고, 2쪽에 표). 쪽·종이 기준 개체는 문단 위치와 무관해
    // 묶지 않는다.
    let prefix_object_bottom = |common: &crate::model::shape::CommonObjAttr| -> Option<f64> {
        if common.treat_as_char {
            return Some(0.0);
        }
        if !matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para) {
            return None;
        }
        let occupies_flow = matches!(
            common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
                | crate::model::shape::TextWrap::Square
                | crate::model::shape::TextWrap::Tight
                | crate::model::shape::TextWrap::Through
        );
        Some(if occupies_flow {
            hwpunit_to_px(
                crate::renderer::float_placement::signed_hwpunit(common.vertical_offset)
                    .max(0)
                    .saturating_add(i32::from(common.margin.top))
                    .saturating_add(common.height as i32)
                    .saturating_add(i32::from(common.margin.bottom)),
                dpi,
            )
        } else {
            0.0
        })
    };
    let pre_reset_height_for_fit =
        if has_tac && tac_count == 1 && first_line_tac_height.is_none() && para.text.is_empty() {
            para.controls
                .iter()
                .enumerate()
                .find_map(|(index, c)| match c {
                    Control::Table(t) if flow.is_effective_tac_table(para, t, fmt) => flow
                        .tac_table_line_index(para, t, fmt)
                        .map(|line| (index, line)),
                    _ => None,
                })
                .filter(|&(_, line)| {
                    line > 0
                        && line <= fmt.line_heights.len()
                        && para.line_segs.get(line).map(|s| s.vertical_pos) == Some(0)
                })
                .and_then(|(ti, line)| {
                    para.controls[..ti]
                        .iter()
                        .try_fold(0.0f64, |bottom, c| match c {
                            Control::Picture(p) => {
                                prefix_object_bottom(&p.common).map(|b| bottom.max(b))
                            }
                            Control::Shape(s) => {
                                prefix_object_bottom(s.common()).map(|b| bottom.max(b))
                            }
                            Control::Table(_) | Control::Equation(_) | Control::Form(_) => None,
                            _ => Some(bottom),
                        })
                        // 쪽 끝 줄은 줄 높이까지만 들어가면 된다. 리셋 앞 마지막 줄의 줄간격은 세지 않는다.
                        .map(|object_bottom| {
                            fmt.line_content_height(0..line, 0.0).max(object_bottom)
                        })
                })
        } else {
            None
        };
    let height_for_fit = pre_reset_height_for_fit.unwrap_or(height_for_fit);

    // 넘치면 flush (단일 TAC 표만)
    // Ordinary prefix rows can remain in this column while the following TAC
    // row moves as a whole. Let typeset_tac_table consume those rows before
    // advancing, rather than moving the whole paragraph during pre-fit.
    let prefix_fits_separately = para.controls.iter().any(|ctrl| {
        let Control::Table(table) = ctrl else {
            return false;
        };
        flow.tac_table_line_index(para, table, fmt)
            .filter(|&owner| {
                crate::renderer::composer::owned_tac_prefix_rows(para, owner)
                    || super::super::terminal_tac_visible_prefix(para, owner)
                    || super::super::stored_terminal_tac_reset_prefix(
                        para,
                        owner,
                        page.profile,
                        page.current_height,
                        page.vpos_page_base.or(page.vpos_lazy_base),
                        page.vpos_col_anchor,
                        fmt.spacing_before,
                        dpi,
                    )
                    || super::table_entry::composed_object_rows_before(para, owner)
            })
            .is_some_and(|owner| {
                page.current_height + fmt.line_content_height(0..owner, 0.0) <= available_height()
            })
    });
    let advance_before_place = page.current_height + height_for_fit > available_height()
        && (!page.current_items.is_empty() || page.carried_frame)
        && !page.column_is_unspent
        && has_tac
        && tac_count <= 1
        && !saved_single_tac_bottom_fits
        && !prefix_fits_separately
        // 앞서 배치되는 분할 표는 현재 단의 잔여 공간을 먼저 사용한다.
        // 뒤 TAC의 높이로 host 전체를 이월하면 첫 조각의 쪽 소유를 잃는다.
        && !super::order::for_paragraph_with_storage(
            para,
            fmt,
            flow,
            page.base_column_height,
            false,
            &[],
            storage,
        )?
            .first_placed_table
            .is_some_and(|index| {
                matches!(&para.controls[index], Control::Table(table)
                    if super::super::is_para_topbottom_float(&table.common)
                        && table.common.flow_with_text
                        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak)
            });
    Ok(TacFitPlan {
        tac_count,
        has_tac,
        measured_tac_floor,
        advance_before_place,
    })
}
