//! 문단의 현재 fragment에 수용할 줄 후보를 계산한다.
//!
//! 저장 줄/각주 fit 정책은 여기서 읽기 전용으로 평가한다. 페이지 전환과 결과 적용은
//! 호출자의 책임이며, 기존 정책의 순서·상수·예외 의미는 변경하지 않는다.

use super::super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary;
use super::super::{
    is_synthetic_line_seg, line_seg_visible_bounds_px,
    para_has_only_treat_as_char_picture_or_shape, para_near_rowbreak_table,
    saved_bounds_overlap_current_flow, saved_line_clears_footnote_area,
    saved_line_is_anchored_to_current_flow, saved_line_range_fits_body_tail,
    saved_tail_fit_chain_decision, SavedTailFitChainDecision,
};
use super::metrics::FormattedParagraph;
use crate::model::paragraph::Paragraph;
use crate::model::provenance::LayoutCompatibilityProfile;

/// 한 번의 줄 스캔 동안 불변인 페이지 관측값. 각 단/쪽 전환 뒤 새로 읽는다.
pub(in crate::renderer::typeset) struct LineScanPage {
    pub profile: LayoutCompatibilityProfile,
    pub col_count: u16,
    pub body_height: f64,
    pub current_height: f64,
    pub has_items: bool,
    pub vpos_ladder_dirty: bool,
    /// 첫 항목에서 임시 유추한 원점과 구분되는 확정 저장 프레임의 축.
    pub stored_vpos_base: Option<i32>,
    pub current_footnote_height: f64,
    /// 이 쪽 첫 각주가 함께 예약하는 구분선 몫.
    pub footnote_separator_overhead: f64,
    /// 각주 사이 간격.
    pub footnote_between_notes_margin: f64,
    pub current_zone_y_offset: f64,
    pub current_bottom_fixed_exclusion: f64,
    pub next_page_stored_body_origin: Option<f64>,
    /// 이 쪽의 저장 좌표가 앞 쪽에 놓인 줄까지 세어 문단 안 되감김이 쪽 경계가 아니다.
    pub counts_lines_on_earlier_page: bool,
    /// 이 쪽이 앞 저장 쪽의 줄로 시작한다. 저장 하단은 그 줄들만큼 실제 흐름보다 위다.
    pub opens_with_previous_frame_lines: bool,
}

/// 보정 전 후보와 전체 문단 fit 재확인에 필요한 저장 꼬리 채택 증거.
pub(in crate::renderer::typeset) struct LineScanResult {
    pub end_line: usize,
    pub cumulative: f64,
    pub used_saved_tail_vpos_fit: bool,
}

/// 입력과 문단 구성 결과만 읽는다. 원본 IR과 TypesetState를 변경하지 않는다.
#[allow(clippy::too_many_arguments)]
pub(in crate::renderer::typeset) fn scan_lines(
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    cursor_line: usize,
    line_count: usize,
    avail_for_lines: f64,
    forced_page_break_line: Option<usize>,
    native_hwp5_existing_footnote_boundary: Option<NativeHwp5FootnoteBodyBoundary>,
    current_page_vpos_base: Option<i32>,
    vanished_reset_line: Option<usize>,
    is_tac_picture_stack: bool,
    page: &LineScanPage,
    dpi: f64,
) -> LineScanResult {
    // 현재 페이지에 들어갈 줄 범위 결정
    let mut cumulative = 0.0;
    let mut end_line = cursor_line;
    let mut used_saved_tail_vpos_fit = false;
    // The next source-owned page boundary is relative to this fragment.
    // After consuming the first page, later page starts in the same paragraph
    // must remain boundaries rather than becoming an ordinary zero cursor.
    let stored_page_start = (!page.profile.session_edited())
        .then(|| super::boundary::stored_page_start_line(para, line_count, cursor_line))
        .flatten();
    // [#4024] 저장 사다리 신뢰(`saved_tail_vpos_fit`)는 `li..line_count` 만 보고
    // 그때까지 쌓인 `cumulative` 를 모른다. 그래서 한 번 참이 되면 예산을 넘긴
    // 채로 남은 줄을 계속 통과시켜 초과가 단조 증가한다(1480000 pi=724: 잔여
    // 18.5px 에 6줄 통과, 초과 19.7 -> 137.0px).
    //
    // 쪽 단위 실측(무작위 대형 문서 60건): 소실 쪽의 연쇄는 전부 길이 3 이상
    // (중앙 5, 최대초과 중앙 117.2px)인데, 소실 없는 쪽은 66% 가 길이 1~2
    // (중앙 2, 최대초과 중앙 49.4px)다. 한컴 정답 36쪽을 고정하는
    // `issue_554` hwp3-sample4 의 유일한 통과도 길이 1 이다.
    let mut tail_fit_chain = 0usize;
    for li in cursor_line..line_count {
        if stored_page_start == Some(li)
            || forced_page_break_line
                .map(|break_line| li == break_line && li > cursor_line)
                .unwrap_or(false)
        {
            break;
        }
        // [Task #619] 다단 paragraph 내 vpos-reset 강제 분리.
        // line_segs[li].vertical_pos == 0 (li>0) 은 HWP 가 해당 line 을
        // 다음 단/페이지 최상단에 배치하도록 인코딩한 신호.
        // 다단 한정 적용 — 단일 단은 partial-table split 회귀 (issue #418) 차단 위해 미적용.
        //
        // [#4092] 단일 단이라도 **전면 개체 줄**은 이 신호를 존중한다. 한 문단에
        // 전면 그림이 여럿 든 형상에서, 한컴은 줄마다 reset 을 기록해 쪽마다
        // 하나씩 두는데 rhwp 는 그 신호를 버리고 한 쪽에 쌓았다(HPV 코호트
        // pi=970: 본문 895.8px 에 763~770px 짜리 줄 6개 = 4,654px, 문서 전체
        // 246쪽 ↔ 한글 235쪽).
        //
        // 조건은 문단이 아니라 **그 줄**에 건다 — 같은 문단이라도 첫 줄은
        // 199.7px 라 `is_tac_picture_stack`(모든 줄이 절반 초과)은 거짓이다.
        // #418 의 partial-table 회귀는 여기에 닿지 않는다. 이 분기는 TAC 그림/도형만
        // 남은 문단으로 한정하므로, 표·수식 등 다른 컨트롤이 섞인 문단은 배제한다.
        let tac_picture_full_page_line = para_has_only_treat_as_char_picture_or_shape(para)
            && fmt
                .line_heights
                .get(li)
                .map(|h| *h > page.body_height * 0.5)
                .unwrap_or(false);
        if (page.col_count > 1 || tac_picture_full_page_line)
            && li > cursor_line
            && para
                .line_segs
                .get(li)
                .map(|s| s.vertical_pos == 0)
                .unwrap_or(false)
        {
            break;
        }
        let content_h = fmt.line_heights[li];
        if cumulative + content_h > avail_for_lines && li > cursor_line {
            // [Task #631] HWP 권위값 더블체크
            // 누적 추정으로는 fit 실패하지만 HWP 파일 자체가 다음 줄(li+1)에
            // vpos-reset(=0) 을 인코딩한 경우, 한컴 엔진이 직접 li 까지를 현재
            // 페이지에 배치한 것이다. typeset 보수 마진(20px) 으로 인한 콘텐츠
            // 손실을 차단하기 위해 HWP 신호를 우선한다.
            // 조건: (1) 다음 줄의 vpos==0 (페이지 경계 신호)
            //       (2) 현재 줄의 hwp 좌표 vpos+lh 가 body_available 안
            let hwp_authoritative = !is_tac_picture_stack
                && !page.opens_with_previous_frame_lines
                && para.line_segs.len() == line_count
                && para
                    .line_segs
                    .get(li + 1)
                    .map(|next| next.vertical_pos == 0)
                    .unwrap_or(false)
                && para
                    .line_segs
                    .get(li)
                    .map(|cur| {
                        line_seg_visible_bounds_px(cur, current_page_vpos_base.unwrap_or(0), dpi)
                            .is_some_and(|(_, bottom)| bottom <= page.body_height)
                    })
                    .unwrap_or(false);
            let overflow = cumulative + content_h - avail_for_lines;
            // [Task #1733] 국제고속선기준 잔여 over-pagination 완화:
            // 누적 높이 drift 로는 다음 쪽으로 밀리지만, 저장 LINE_SEG 가 남은
            // tail 줄들을 모두 현재 쪽 본문 하단 안에 두고 있고 중간 vpos reset 이
            // 없으면 한컴 저장 flow 를 신뢰한다. 문단 전체/표/다단에는 적용하지 않고
            // partial paragraph split 지점에서만 작동시켜 하단 겹침 회귀를 줄인다.
            // 넘침이 사라진 되감김 뒤의 저장 자리는 저장 때의 다음 쪽 것이므로 줄 높이로만 잰다
            // (문서 #851 21쪽). 되감김이 그대로 쪽 경계이면 뒤의 경계 보정이 그 줄에서 끊는다.
            let same_saved_ladder =
                vanished_reset_line.is_none_or(|reset| !(cursor_line + 1..=li).contains(&reset));
            let saved_tail_vpos_fit = forced_page_break_line.is_none()
                && same_saved_ladder
                && para.line_segs.len() == line_count
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && para.line_segs.get(cursor_line)
                    .and_then(|seg| line_seg_visible_bounds_px(seg, current_page_vpos_base.unwrap_or(0), dpi))
                    .is_some_and(|bounds| saved_line_is_anchored_to_current_flow(
                        bounds,
                        page.current_height + if cursor_line == 0 { fmt.spacing_before } else { 0.0 },
                    ))
                && page.col_count == 1
                && para.controls.is_empty()
                && page.has_items
                && !para_near_rowbreak_table(paragraphs, para_idx)
                // [#6031] sb-누락 ladder(dirty) 의 꼬리 좌표는 배치 좌표가
                // 아니다 — 렌더 흐름은 sb 를 가산해 이미 그 아래에 있고,
                // 이 좌표로 붙든 줄은 본문 하단 밖에 그려진다(3249937 p3
                // '바.' +25.1pt). 한글 fresh 도 이 줄을 다음 쪽에 둔다.
                && !page.vpos_ladder_dirty
                // 되감김을 넘겨 줄을 더 담는 쪽에서는 되감긴 좌표가 이 쪽의 축이 아니다. 새 쪽
                // 위에서 센 작은 값이라 바닥을 넘은 줄도 본문 안에 있는 것처럼 보인다.
                && (!page.counts_lines_on_earlier_page
                    || para.line_segs[cursor_line..=li]
                    .windows(2)
                    .all(|pair| pair[1].vertical_pos >= pair[0].vertical_pos))
                && saved_line_range_fits_body_tail(
                    para,
                    li,
                    line_count,
                    // 저장 줄은 위에서 현재 흐름에 앵커됐으므로 좌표가 단 구역 안에서 센 값이다.
                    // 쪽 중간에서 시작한 구역은 남은 본문이 그만큼 짧다.
                    page.body_height - page.current_zone_y_offset,
                    current_page_vpos_base.unwrap_or(0),
                    dpi,
                );
            // HWPX의 vpos=0 reset은 일반 writer-local cursor가 아니라
            // `internal_vpos_page_break_line`이 확인한 물리 fragment 경계일 수
            // 있다. 현재 fragment의 첫 줄이 flow 앵커와 일치하면 reset 전
            // 전체는 같은 쪽 owner다. 본문 bottom을 넘었다는 계산만으로
            // 중간 tail-only 쪽을 만들지 않는다.
            let hwpx_reset_fragment_owner = forced_page_break_line.is_some_and(|break_line| {
                cursor_line < break_line
                    && li < break_line
                    && stored_body_reset_fragment_matches_current_flow(
                        page,
                        para,
                        cursor_line,
                        break_line,
                        current_page_vpos_base.unwrap_or(0),
                        if cursor_line == 0 {
                            fmt.spacing_before
                        } else {
                            0.0
                        },
                        dpi,
                    )
            });
            // 저장 경계 조회가 확정한 같은 각주 영역을 줄 배치에서도 소비한다.
            // 앞쪽 참조의 새 각주까지 포함한 높이이므로 별도 빠른 추정값으로
            // 되돌리지 않는다. 저장 원점·현재 흐름과 경계 앞의 소속을 확인한다.
            let native_hwp5_reset_tail_fits_actual_footnote_boundary = page
                .profile
                .hwp5_stored_pagination_layout()
                && page.col_count == 1
                && page.current_footnote_height > 0.0
                && page.has_items
                && native_hwp5_existing_footnote_boundary.is_some_and(|boundary| {
                    cursor_line < boundary.break_line && li < boundary.break_line
                })
                && para
                    .line_segs
                    .get(cursor_line)
                    .and_then(|seg| {
                        line_seg_visible_bounds_px(seg, current_page_vpos_base.unwrap_or(0), dpi)
                    })
                    .is_some_and(|bounds| {
                        saved_bounds_overlap_current_flow(bounds, page.current_height)
                    })
                && native_hwp5_existing_footnote_boundary.is_some_and(|boundary| {
                    saved_line_range_fits_body_tail(
                        para,
                        cursor_line,
                        li + 1,
                        (page.body_height
                            - boundary.footnote_area_height
                            - page.current_zone_y_offset
                            - page.current_bottom_fixed_exclusion)
                            .max(0.0),
                        current_page_vpos_base.unwrap_or(0),
                        dpi,
                    )
                });
            // [#4054] 각주 안전마진(40px = 3000 HWPUNIT)은 각주 영역과 본문 꼬리가
            // 겹칠 위험을 상수로 막는다. 그런데 저장 LineSeg 가 이 줄을 **각주 영역
            // 위**에 두고 있고 흐름 커서가 그 좌표보다 위에 있으면, 겹침은 rhwp·한글
            // 양쪽 기준 모두에서 실측으로 배제된다. 그 경우에만 마진 몫의 초과를
            // 통과시킨다.
            //
            // 10k 실측(판정 가능한 이른 분할 135지점): 이 마진이 최대 원인이었다 —
            // 73지점·133줄·42문서. 한글은 그 자리에 줄을 두는데 rhwp 만 다음 쪽으로
            // 밀어내며, 쪽수 지표는 뒤쪽의 저장 좌표 신뢰가 흡수해 침묵한다.
            //
            // [#7695] 저장 줄은 **이 조각의 흐름 구간** 안에 있으면 같은 좌표계다 — 조각
            // 시작(문단 시작) 부근에서 이 줄의 흐름 위치까지. 문단 시작 하나와만 대조하면
            // 흐름과 사다리가 맞을 때(드리프트 0) 조각 둘째 줄부터 늘 실패해, 각주 영역 위에
            // 저장된 줄을 안전마진 몫으로 다음 쪽에 밀었다(1130000-201300023 86쪽 pi=1065:
            // 저장 0~2째 줄이 각주 위인데 첫 줄 뒤에서 끊겨 이후 전 쪽이 한 쪽 밀림).
            let line_flow_top = page.current_height
                + if cursor_line == 0 {
                    fmt.spacing_before
                } else {
                    0.0
                }
                + cumulative;
            let saved_line_clears_footnote_area = saved_line_clears_footnote_area(
                page.current_footnote_height,
                page.col_count == 1,
                overflow,
                para.line_segs.get(li).and_then(|seg| {
                    line_seg_visible_bounds_px(seg, current_page_vpos_base.unwrap_or(0), dpi)
                }),
                page.body_height,
                page.current_height,
                line_flow_top,
            );
            // 진단은 원본 줄의 수용 근거와 실제 예약 경계를 함께 남긴다.
            if std::env::var("RHWP_DIAG_SPLIT_BUDGET").is_ok() {
                eprintln!(
                    "DIAG_LINE_FIT pi={para_idx} line={li} cursor={cursor_line} current={:.3} cumulative={cumulative:.3} content={content_h:.3} available={avail_for_lines:.3} body={:.3} notes={:.3} zone={:.3} saved_tail={saved_tail_vpos_fit} authoritative={hwp_authoritative} reset_owner={hwpx_reset_fragment_owner} note_reset={native_hwp5_reset_tail_fits_actual_footnote_boundary} note_clear={saved_line_clears_footnote_area} dirty={}",
                    page.current_height, page.body_height, page.current_footnote_height,
                    page.current_zone_y_offset, page.vpos_ladder_dirty,
                );
            }
            match saved_tail_fit_chain_decision(
                tail_fit_chain,
                saved_tail_vpos_fit,
                hwp_authoritative,
                native_hwp5_reset_tail_fits_actual_footnote_boundary,
            ) {
                SavedTailFitChainDecision::Break => break,
                SavedTailFitChainDecision::Advance => tail_fit_chain += 1,
                SavedTailFitChainDecision::NoChange => {}
            }
            if !hwp_authoritative
                && !saved_tail_vpos_fit
                && !hwpx_reset_fragment_owner
                && !native_hwp5_reset_tail_fits_actual_footnote_boundary
                && !saved_line_clears_footnote_area
            {
                break;
            }
            // [#7695] 각주 영역 위 저장 줄로 받은 줄도 저장 좌표 근거의 수용이다. 표시하지
            // 않으면 문단 전체가 이 쪽에 들어간 경우 조각 계획이 예산 초과로 보고 문단을
            // 통째로 다음 쪽에 넘긴다(스캔은 받고 계획은 거부하는 두 판정).
            used_saved_tail_vpos_fit |= saved_tail_vpos_fit
                || hwpx_reset_fragment_owner
                || native_hwp5_reset_tail_fits_actual_footnote_boundary
                || saved_line_clears_footnote_area;
        }
        cumulative += fmt.line_advance(li);
        end_line = li + 1;
    }

    LineScanResult {
        end_line,
        cumulative,
        used_saved_tail_vpos_fit,
    }
}

/// 원본 문단 내부 `vpos=0` reset은, reset 직전 fragment가 현재 flow 앵커에서
/// 시작할 때에만 다음 물리 쪽의 시작을 뜻한다. 이 경우 reset 전 줄들은 저장된
/// 현재 쪽 fragment의 owner이므로, 일반 줄 높이 예산만으로 중간 쪽으로 분리하지
/// 않는다. 본문을 밀지 않는 용지 기준 그림은 앵커 줄의 쪽 소유를 공유한다.
/// 흐름을 소비하는 개체·다단·로컬 원점 되감김은 이 계약 밖에 둔다.
pub(in crate::renderer::typeset) fn stored_body_reset_fragment_matches_current_flow(
    page: &LineScanPage,
    para: &Paragraph,
    start_line: usize,
    break_line: usize,
    current_page_vpos_base: i32,
    spacing_before: f64,
    dpi: f64,
) -> bool {
    // 개체가 보이는지와 본문 흐름을 전진시키는지는 다르다. 용지 기준의
    // 글 앞/뒤 그림은 앵커 줄의 소유 쪽에 등록되며 본문 줄의 저장 경계를 막지 않는다.
    // 문단 기준 개체와 TAC·어울림·자리차지는 별도 흐름 배치 계약을 유지한다.
    let only_bodyless_controls = !para.controls.is_empty()
        && para.controls.iter().all(|control| {
            use crate::model::{
                control::Control,
                shape::{TextWrap, VertRelTo},
            };
            let common = match control {
                Control::Field(_) | Control::Hyperlink(_) => return true,
                Control::Footnote(note) => {
                    return crate::renderer::stored_footnote_is_bodyless(note);
                }
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                _ => return false,
            };
            !common.treat_as_char
                && matches!(common.vert_rel_to, VertRelTo::Paper)
                && matches!(
                    common.text_wrap,
                    TextWrap::BehindText | TextWrap::InFrontOfText
                )
        });
    // A note or paragraph-relative floating picture whose marker belongs after
    // the stored page reset cannot change the control-free prefix's owner. Use the same codepoint space
    // as control_text_positions; LineSeg.text_start is an original UTF-16 slot.
    // Check structural ownership before deriving positions. Initial PDF paint
    // is Paper-relative and has no Footnote controls, so it cannot enter this
    // legacy suffix-owner allocation even for editable page continuations.
    let only_suffix_controls = !para.controls.is_empty()
        && para.controls.iter().all(|control| match control {
            crate::model::control::Control::Footnote(_) => true,
            crate::model::control::Control::Picture(picture) => {
                !picture.common.treat_as_char
                    && picture.common.vert_rel_to == crate::model::shape::VertRelTo::Para
            }
            _ => false,
        })
        && !para.char_offsets.is_empty()
        && para.line_segs.get(break_line).is_some_and(|line| {
            let break_char = para.utf16_pos_to_char_idx(line.text_start);
            let positions = para.control_text_positions();
            para.controls.iter().enumerate().all(|(index, _)| {
                positions
                    .get(index)
                    .is_some_and(|&position| position >= break_char)
            })
        })
        && saved_line_range_fits_body_tail(
            para,
            start_line,
            break_line,
            page.body_height
                - page.current_footnote_height
                - page.current_zone_y_offset
                - page.current_bottom_fixed_exclusion,
            current_page_vpos_base,
            dpi,
        );
    // 뒤 프레임에 표시가 있는 각주는 앞 본문 조각의 글줄 흐름을 바꾸지 않는다.
    // 문단 전체에 각주가 있다는 이유로 앞 조각의 원본 소속까지 버리지 않는다.
    // 제어 슬롯의 실제 UTF-16 줄 소속과 현재 각주 영역 위의 잉크 끝을 함께 확인한다.
    let notes_owned_by_following_frame = page.profile.hwp5_stored_pagination_layout()
        && !page.profile.session_edited()
        && !para.controls.is_empty()
        && para.controls.iter().enumerate().all(|(index, control)| {
            matches!(control, crate::model::control::Control::Footnote(_))
                && crate::renderer::composer::control_slot_line_index(para, index)
                    .is_some_and(|line| line >= break_line)
        })
        && break_line
            .checked_sub(1)
            .and_then(|line| para.line_segs.get(line))
            .and_then(|line| line_seg_visible_bounds_px(line, current_page_vpos_base, dpi))
            .is_some_and(|(_, bottom)| {
                bottom
                    <= page.body_height
                        - page.current_footnote_height
                        - page.current_zone_y_offset
                        - page.current_bottom_fixed_exclusion
            });
    // 이어지는 조각(앞 reset 줄에서 시작)은 이 문단의 저장 사다리가 이미 앞 쪽 경계로
    // 확인된 경우다. 그 조각 안에 표시가 있는 본문 각주는 그 쪽 각주 영역에 놓이므로,
    // 조각의 마지막 잉크 끝이 그 각주들을 뺀 본문 안에 있으면 다음 reset 도 쪽 경계다
    // (합성 `cont_reset_F20_L70_N4`: 23줄째 reset 뒤 조각과 그 각주, 59줄째 reset).
    let continuation_start = start_line > 0
        && para
            .line_segs
            .get(start_line)
            .is_some_and(|seg| seg.vertical_pos == 0)
        && para
            .line_segs
            .get(start_line - 1)
            .is_some_and(|seg| seg.vertical_pos > 0);
    let notes_in_prefix_fit_saved_frame = continuation_start
        && !para.controls.is_empty()
        && para
            .controls
            .iter()
            .all(|control| matches!(control, crate::model::control::Control::Footnote(_)))
        && {
            let prefix_notes: Vec<&crate::model::footnote::Footnote> = para
                .controls
                .iter()
                .enumerate()
                .filter_map(|(index, control)| match control {
                    crate::model::control::Control::Footnote(note)
                        if crate::renderer::composer::control_slot_line_index(para, index)
                            .is_some_and(|line| line >= start_line && line < break_line) =>
                    {
                        Some(note.as_ref())
                    }
                    _ => None,
                })
                .collect();
            let prefix_notes_height = if prefix_notes.is_empty() {
                0.0
            } else {
                let separator = if page.current_footnote_height > 0.0 {
                    0.0
                } else {
                    page.footnote_separator_overhead
                };
                let between = page.footnote_between_notes_margin
                    * (prefix_notes.len() - usize::from(page.current_footnote_height <= 0.0))
                        as f64;
                separator
                    + between
                    + prefix_notes
                        .iter()
                        .map(|note| {
                            crate::renderer::pagination::estimate_footnote_note_height(note, dpi)
                        })
                        .sum::<f64>()
            };
            break_line
                .checked_sub(1)
                .and_then(|line| para.line_segs.get(line))
                .and_then(|line| line_seg_visible_bounds_px(line, current_page_vpos_base, dpi))
                .is_some_and(|(_, bottom)| {
                    bottom
                        <= page.body_height
                            - page.current_footnote_height
                            - prefix_notes_height
                            - page.current_zone_y_offset
                            - page.current_bottom_fixed_exclusion
                })
        };
    // 먼저 검증된 이월 개체 상자의 하단에서 본문이 재개하는 비영 원점이다.
    // 이 경우 흐름을 밀지 않는 떠 있는 표가 있어도 앞 글줄의 소유는 보존한다.
    let stored_frame_reset = (page.profile.hwpx_stored_layout()
        || page.profile.hwp5_stored_pagination_layout())
        && para.line_segs.get(break_line).is_some_and(|line| {
            !is_synthetic_line_seg(line)
                && line.vertical_pos > 0
                && page.next_page_stored_body_origin.is_some_and(|origin| {
                    (crate::renderer::hwpunit_to_px(line.vertical_pos, dpi) - origin).abs()
                        <= dpi / 7200.0
                })
        })
        && para.controls.iter().all(|control| {
            if matches!(
                control,
                crate::model::control::Control::Field(_)
                    | crate::model::control::Control::Hyperlink(_)
            ) {
                return true;
            }
            matches!(control,
            crate::model::control::Control::Table(table)
                if !table.common.treat_as_char && table.common.allow_overlap
                    && matches!(table.common.text_wrap, crate::model::shape::TextWrap::Square
                        | crate::model::shape::TextWrap::BehindText
                        | crate::model::shape::TextWrap::InFrontOfText))
        });
    // 뒤 조각 텍스트 아래에서 그 쪽 안에 닫히는 그림은 앞 조각의 줄 소유를 바꾸지 않는다.
    // 실제 컨트롤 배치는 마지막 문단 조각에 그림을 등록하므로 같은 저장 경계를 공유한다.
    let continuation_pictures = para.line_segs.get(break_line).is_some_and(|first| {
        if first.vertical_pos != 0 {
            return false;
        }
        let mut previous_bottom = 0;
        for line in &para.line_segs[break_line..] {
            if is_synthetic_line_seg(line)
                || line.line_height <= 0
                || line.vertical_pos < previous_bottom
            {
                return false;
            }
            previous_bottom = line.vertical_pos.saturating_add(line.line_height);
        }
        para.controls
            .iter()
            .any(|control| matches!(control, crate::model::control::Control::Picture(_)))
            && para.controls.iter().all(|control| {
                use crate::model::{
                    control::Control,
                    shape::{TextWrap, VertAlign, VertRelTo},
                };
                match control {
                    Control::Field(_) | Control::Hyperlink(_) => true,
                    Control::Picture(picture) => {
                        let common = &picture.common;
                        let top = super::super::super::float_placement::signed_hwpunit(
                            common.vertical_offset,
                        );
                        let end = crate::renderer::hwpunit_to_px(
                            top.saturating_add(
                                i32::from(common.margin.top) + i32::from(common.margin.bottom),
                            ),
                            dpi,
                        ) + crate::renderer::composer::captioned_picture_height_px(
                            picture, dpi,
                        );
                        !common.treat_as_char
                            && common.flow_with_text
                            && common.vert_rel_to == VertRelTo::Para
                            && common.vert_align == VertAlign::Top
                            && common.text_wrap == TextWrap::TopAndBottom
                            && top >= previous_bottom
                            && end <= page.body_height
                    }
                    _ => false,
                }
            })
    });
    // 저장 조각과 현재 흐름의 일치가 물리 경계를 입증한다. HWP3 유래라는
    // 이유로 뒤 조각의 그림까지 요구하면 정상 본문의 쪽 재시작도 놓친다.
    if page.profile.session_edited()
        // 앞선 재조판 이력만으로 현재 저장 조각의 소유를 버리지 않는다.
        // 아래에서 현재 실제 원점과 저장 첫 줄의 일치, 편집되지 않은
        // 연속 prefix와 본문 안의 마지막 점유 끝을 함께 확인한다.
        // 재조판된 쪽의 임시 로컬 원점에 맞는다는 사실만으로 원래의
        // 물리 reset을 복원하지 않는다. 확정 프레임의 같은 축이어야 한다.
        || (page.vpos_ladder_dirty
            && page.stored_vpos_base != Some(current_page_vpos_base))
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || page.col_count != 1
        || (!para.controls.is_empty()
            && !only_bodyless_controls
            && !only_suffix_controls
            && !notes_owned_by_following_frame
            && !notes_in_prefix_fit_saved_frame
            && !stored_frame_reset
            && !continuation_pictures)
        || start_line >= break_line
        || break_line >= para.line_segs.len()
    {
        return false;
    }

    let Some(start_bounds) = para
        .line_segs
        .get(start_line)
        .filter(|seg| !is_synthetic_line_seg(seg))
        .and_then(|seg| line_seg_visible_bounds_px(seg, current_page_vpos_base, dpi))
    else {
        return false;
    };
    // 저장 줄의 top은 문단 앞 간격 뒤의 글줄 원점이다. 실제 분할 배치와
    // 같은 원점을 비교하며, 이어지는 조각은 앞 간격을 다시 소비하지 않는다.
    if !saved_line_is_anchored_to_current_flow(start_bounds, page.current_height + spacing_before) {
        return false;
    }

    // 이어지는 조각은 앞 reset 줄(vpos 0)에서 시작한다 — 그 첫 줄만 0 을 허용하고,
    // 조각 안에 다른 reset·되감김이 없어야 한다.
    let mut previous_vpos = None;
    for (offset, seg) in para.line_segs[start_line..break_line].iter().enumerate() {
        let reset_start = offset == 0 && continuation_start;
        if is_synthetic_line_seg(seg)
            || (seg.vertical_pos <= 0 && !reset_start)
            || previous_vpos.is_some_and(|previous| seg.vertical_pos <= previous)
        {
            return false;
        }
        previous_vpos = Some(seg.vertical_pos);
    }

    // An anchored start and a subsequent reset do not prove that the whole
    // prefix occupies this physical column. Close the same saved frame at its
    // last ink box before allowing it to bypass the ordinary line budget.
    let available = page.body_height
        - page.current_footnote_height
        - page.current_zone_y_offset
        - page.current_bottom_fixed_exclusion;
    if para
        .line_segs
        .get(break_line - 1)
        .and_then(|line| line_seg_visible_bounds_px(line, current_page_vpos_base, dpi))
        .is_none_or(|(_, bottom)| bottom > available)
    {
        return false;
    }

    para.line_segs.get(break_line).is_some_and(|seg| {
        !is_synthetic_line_seg(seg) && (seg.vertical_pos == 0 || stored_frame_reset)
    })
}
