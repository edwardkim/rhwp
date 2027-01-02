//! 표 호스트 문단 간격 Query. 흐름용 after와 fit용 after를 구분해 보존한다.
//! 기존 호환 조건을 이동할 뿐 새 조판 규칙이나 페이지 상태 변경을 도입하지 않는다.

use crate::model::{paragraph::Paragraph, provenance::LayoutCompatibilityProfile, table::Table};
use crate::renderer::composer::ComposedParagraph;
use crate::renderer::float_placement::{
    is_para_topbottom_float, native_empty_host_rowbreak_line_advance_hu, signed_hwpunit,
    square_float_outer_margin_top_hu, stored_empty_anchor_band_host_line_advance_hu,
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::typeset::{
    para_has_non_whitespace_text, para_is_empty_tac_table_anchor,
    para_is_empty_topbottom_table_anchor, HostSpacing,
};

pub(super) struct HostSpacingInput<'a> {
    pub(super) para: &'a Paragraph,
    pub(super) ctrl_idx: usize,
    pub(super) table: &'a Table,
    pub(super) styles: &'a ResolvedStyleSet,
    pub(super) composed: Option<&'a ComposedParagraph>,
    pub(super) prev_para: Option<&'a Paragraph>,
    pub(super) next_para: Option<&'a Paragraph>,
    pub(super) is_column_top: bool,
    pub(super) is_tac: bool,
}

pub(super) struct HostSpacingResult {
    pub(super) host_spacing: HostSpacing,
    pub(super) strict_following_plain_text_fit: bool,
}

pub(super) fn resolve(
    input: HostSpacingInput<'_>,
    dpi: f64,
    profile: impl Fn() -> LayoutCompatibilityProfile,
) -> HostSpacingResult {
    let HostSpacingInput {
        para,
        ctrl_idx,
        table,
        styles,
        composed,
        prev_para,
        next_para,
        is_column_top,
        is_tac,
    } = input;
    // [#1880] 자리차지(TopAndBottom) 판정: 종전 원시 attr 비트((attr>>21)&7==1)는
    // HWPX 파스가 table.attr 를 미채움(bit0 만 미러, section.rs:1831)이라 항상
    // false, HWP5 재파스는 원시 attr 전체(control.rs:153)라 true — 같은 IR 의
    // convert-HWP(is_hwpx_variant) 재파스에서 host_spacing.before 가 sb 를 잃어
    // defer 가드가 플립됐다(2780073 pi=2/4/6 host_before 6.7↔0.0px, 3075729
    // oracle p13→p12). 의미 필드 + 소스 게이트로 교체: native 는 비트⇔열거형
    // 전단사(shape.rs:394)로 불변, 순수 HWPX 는 종전에도 미진입으로 불변,
    // convert-HWP 만 HWPX 렌더 경로로 정합된다(#1886 origin 전달의 연장).
    let table_wrap_take_place = !profile().hwpx_stored_layout()
        && matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        );

    // host_spacing 계산 — layout과 동일한 규칙
    let para_style_id = composed
        .map(|c| c.para_style_id as usize)
        .unwrap_or(para.para_shape_id as usize);
    let para_style = styles.para_styles.get(para_style_id);
    let sb = para_style.map(|s| s.spacing_before).unwrap_or(0.0);
    let sa = para_style.map(|s| s.spacing_after).unwrap_or(0.0);

    // [#2195 stage50 실험] 자리차지(TopAndBottom) 표도 outer_margin_top 계상 —
    // 86712 구분선 표(566HU) 한글 PDF 괘선 실측: 상단 마진 7.55px 포함.
    // 절대 위치 표의 뒤 본문은 별도 PartialParagraph가 줄간격을 소비한다.
    // 표 예약에는 host 줄간격 대신 실제 바깥 여백을 사용한다.
    let absolute_table_with_post_text = !is_tac
        && matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        )
        && matches!(
            table.common.vert_rel_to,
            crate::model::shape::VertRelTo::Page | crate::model::shape::VertRelTo::Paper
        )
        && para_has_non_whitespace_text(para)
        && signed_hwpunit(table.common.vertical_offset) <= 0
        && para
            .controls
            .iter()
            .filter(|control| matches!(control, crate::model::control::Control::Table(_)))
            .count()
            == 1;
    let empty_square_outer_top = square_float_outer_margin_top_hu(table)
        .filter(|_| !crate::renderer::typeset::para_has_visible_text(para));
    let outer_top =
        if is_tac || is_para_topbottom_float(&table.common) || absolute_table_with_post_text {
            hwpunit_to_px(table.outer_margin_top as i32, dpi)
        } else {
            empty_square_outer_top.map_or(0.0, |margin| hwpunit_to_px(margin, dpi))
        };
    // [Task #1841] visible-host 자리차지(TopAndBottom) 표는 outer_margin_bottom 을
    // 후속 재개 간격에 포함한다 (layout 재개 y 가산과 대칭 — 렌더/pagination 정합).
    // 한글 실측: 표 하단→첫 줄 gap 한글 18.7pt = rhwp 10.2pt + outer_bottom 8.5pt
    // (결재문서 헤더 표 852HU 계열, 동작소방서 36385142/관악소방서 36389312).
    // 전면(모든 비-TAC) 적용은 한컴 핀 테스트(1086/1156/1692 쪽수·분할)와 충돌 —
    // 렌더 좌표가 실제로 바뀌는 visible-host float 형상으로 한정한다.
    let is_visible_host_float =
        is_para_topbottom_float(&table.common) && para_has_non_whitespace_text(para);
    // [#2195 stage58] 빈 호스트 자리차지 표의 bottom margin 은 **흐름 전용** —
    // 다음 항목 간격에는 계상(86712 구분선 7.55px, 한글 괘선 실측)하되 표 자체의
    // 페이지 적합 판정에서는 제외(trailing 간격 면제 — hwpspec 178쪽 핀 #1086).
    let is_empty_host_float =
        is_para_topbottom_float(&table.common) && !para_has_non_whitespace_text(para);
    let outer_bottom = if is_tac || is_visible_host_float || absolute_table_with_post_text {
        hwpunit_to_px(table.outer_margin_bottom as i32, dpi)
    } else if is_empty_host_float {
        hwpunit_to_px(table.outer_margin_bottom as i32, dpi)
    } else {
        0.0
    };
    // #2439: native HWP can encode a single positive-offset empty-host RowBreak table as
    // `painted table + stored empty host line advance`, followed by an ordinary signature.
    // The generic empty-anchor rule intentionally suppresses the host line spacing
    // (#1147/#1836). This narrower native signature proves that the full stored line
    // advance plus the positive visual offset is part of the flow boundary. Keep the gate
    // narrow: the broad `v_off + margin` experiment is disproven by #2097.
    let positive_empty_host_rowbreak_tail = native_empty_host_rowbreak_line_advance_hu(
        profile().hwp5_stored_pagination_layout(),
        para,
        table,
        next_para,
    )
    .or_else(|| {
        crate::renderer::float_placement::stored_page_top_empty_host_line_advance_hu(
            (profile().hwp5_stored_pagination_layout() || profile().hwpx_stored_layout())
                && !profile().session_edited(),
            para,
            table,
            next_para,
            styles,
            dpi,
        )
    })
    .map(|line_advance| {
        hwpunit_to_px(line_advance, dpi)
            + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset).max(0), dpi)
    })
    .unwrap_or(0.0);
    let strict_following_plain_text_fit = positive_empty_host_rowbreak_tail > 0.0;
    // [#2195 stage59] 빈 호스트 자리차지 표의 bottom margin fit 계상 판별:
    // 호스트가 **저장 lineseg 보유**(한컴 기계산 문서, hwpspec #1086 178쪽 핀)면
    // 저장 기하 신뢰 - fit 제외(흐름 전용). **NO_LS**(생성계, 86712 표182)는
    // 재계산 - fit 포함. #2195 의 저장 보존 vs NO_LS 재계산 원칙과 동일 축.
    let outer_bottom_flow_only = if !is_tac
        && is_empty_host_float
        && !para.line_segs.is_empty()
        && positive_empty_host_rowbreak_tail <= 0.0
    {
        outer_bottom
    } else {
        0.0
    };

    // 비-TAC 표: 호스트 문단의 trailing line_spacing도 포함
    // [Task #874 #7] 비-TAC 1×1 placeholder 표 (paras=1 text-only) 는 host
    // line_spacing 을 더하지 않는다. 한컴은 표 outer_margin_bottom 만 사용 (호스트
    // 문단 line_spacing 은 본문 라인 간 간격 의미). aift.hwp p21 표 pi=268
    // ("협업 시스템 구성도 이미지") 직후 pi=284 ("코멘트 스레드 관리...") 가
    // 9.6 px 만큼 다음 페이지로 밀려나는 문제 해결.
    let is_single_cell_placeholder = !is_tac
        && table.row_count == 1
        && table.col_count == 1
        && table.cells.len() == 1
        && table
            .cells
            .first()
            .map(|c| {
                c.paragraphs
                    .iter()
                    .all(|p| p.controls.is_empty() && p.line_segs.len() <= 1)
            })
            .unwrap_or(false);
    // [Task #1147] 빈 앵커 wrap=TopAndBottom 비-TAC 표 + 다음이 일반 문단:
    //   host_line_spacing 을 0 으로 억제한다 (빈 앵커 vpos 가 이미 갭을 인코딩해
    //   별도 가산 시 page overflow).
    // [Task #1133] 단, 다음도 빈 앵커 TopAndBottom 표이면 host_line_spacing 이
    //   표-표 사이 간격이므로 보존.
    // [Task #1836] 종전 `is_hwpx_source` 게이트 제거 — 이 억제는 렌더 경로
    //   (layout.rs suppress_empty_anchor_spacing = is_current_empty_para_float,
    //   소스 무관)와 대칭이어야 한다. HWPX 만 억제하면 typeset pagination(HWP5
    //   재파스는 미억제, host_sp +12px phantom)이 layout 렌더(소스 무관 억제,
    //   가시 위치 동일)와 어긋나 라운드트립 쪽나눔이 뒤집힌다 (seoul_0776 p2→p3
    //   1줄 이월; #1763 clamp 가 누적을 razor-thin 경계로 옮겨 노출). #1809/#1841
    //   과 동일 소스 무관화. #1147 원 케이스(HWPX)는 억제 유지되어 불변.
    // [Task #1863] 소스 무관화가 native HWP5 표-표 스택을 깨뜨리는 케이스 보정:
    //   다음 문단이 빈 TAC-표 앵커여도 #1133 과 같은 표 스택이므로 보존한다
    //   (rowbreak-problem-pages.hwp sec1 pi=2→pi=3, 1200HU 가 한컴 페이지 채움에
    //   실제 계상되는 간격 — 억제 시 p12 PartialTable 42.5px overflow).
    let is_topbottom_empty_anchor = !is_tac
        && matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        )
        && para.text.is_empty();
    let next_is_empty_table_anchor = next_para
        .map(|p| {
            let is_table_anchor =
                para_is_empty_topbottom_table_anchor(p) || para_is_empty_tac_table_anchor(p);
            // A source page reset is not a same-frame table stack. Its next
            // empty anchor belongs after this table's continuation, so it
            // cannot authenticate leading/trailing host spacing on this page.
            // Preserve the stack rule for edited/reflowed or synthetic input.
            let source_frame_reset =
                crate::renderer::stored_float_anchor::stored_anchor_successor_rewinds(
                    profile(),
                    para,
                    p,
                );
            is_table_anchor && !source_frame_reset
        })
        .unwrap_or(false);
    let suppress_empty_anchor_spacing = is_topbottom_empty_anchor && !next_is_empty_table_anchor;
    // 문단 기준 자리차지 표는 그리기에서 문단 앞 간격 이전 원점에 놓인다(layout
    // `para_y_for_table`, #6267). 앞 간격을 표 위에 남기는 빈 앵커 스택은 다음 문단도
    // 자리차지 표 앵커인 경우뿐이다 — 그리기의 스택 판정과 같은 조건이다. 다음 문단이
    // 글자처럼 취급한 표 앵커이면 표는 앞 간격 없이 놓이므로 조판도 그 원점에서 잰다.
    let next_is_empty_topbottom_table_anchor =
        next_is_empty_table_anchor && next_para.is_some_and(para_is_empty_topbottom_table_anchor);
    let sa = if sa > 0.0
        && profile().hwpx_stored_layout()
        && crate::renderer::float_placement::computed_table_host_skips_after_before_blank(
            para, table, next_para,
        ) {
        0.0
    } else {
        sa
    };
    let keeps_stack_spacing_before =
        is_topbottom_empty_anchor && next_is_empty_topbottom_table_anchor;

    // 같은 빈 호스트의 흐름 표는 각 개체의 바깥 여백을 소유하지만,
    // 호스트 줄간격은 마지막 흐름 표 뒤에서 한 번만 소비한다.
    let has_following_host_float = is_empty_host_float
        && para.controls.iter().skip(ctrl_idx + 1).any(|control| {
            matches!(control, crate::model::control::Control::Table(following)
                if is_para_topbottom_float(&following.common))
        });
    let reflow_host_tail = crate::renderer::reflow_float_host_line::trailing_advance(
        para, table, composed, styles, dpi,
    );
    // 글이 없는 문단의 어울림 표 아래 글은 표의 바깥 상자 아래끝에서 시작한다. 표에 가린 빈 줄의
    // 줄 간격은 더하지 않는다.
    let blank_square_host = crate::renderer::float_placement::blank_square_table_host(para, table);
    let host_line_spacing = if let Some(advance) = reflow_host_tail {
        advance
    } else if suppress_empty_anchor_spacing
        || blank_square_host
        || absolute_table_with_post_text
        || has_following_host_float
    {
        0.0
    } else if let Some(advance) =
        crate::renderer::float_placement::whitespace_host_line_after_float_stack_hu(para)
    {
        // 표들 아래로 밀린 host 줄은 줄간격뿐 아니라 줄 높이도 차지한다.
        hwpunit_to_px(advance, dpi)
    } else if !is_tac && !is_single_cell_placeholder {
        para.line_segs
            .last()
            .filter(|seg| seg.line_spacing > 0)
            .map(|seg| hwpunit_to_px(seg.line_spacing, dpi))
            .unwrap_or(0.0)
    } else {
        0.0
    };

    // spacing_before 조건부 적용
    // - 자리차지(text_wrap=1) 비-TAC 표: spacing_before 제외
    //   (layout에서 v_offset 기반 절대 위치로 배치)
    // - 단 상단: spacing_before 제외
    // - [Task #1147] HWPX 빈 앵커 TopAndBottom 비-TAC 표: 다음 항목이 일반 문단이면
    //   spacing_before 제외 (위 주석). 다음 항목도 표 앵커이면 HWP처럼 보존한다.
    // - [#1880] 빈 앵커 스택(다음도 표 앵커)은 자리차지 제외 분기에서도 sb 를
    //   보존한다 — 아래 #1863 보존 규칙과 동일 근거(스택 사이 간격은 한컴이
    //   실제 계상, 한글 2022 오라클 3075729 p13 = sb 보존). 판정은 #1927 에서
    //   의미 필드+소스 게이트(table_wrap_take_place)로 교체되었고, 본 예외는
    //   그 판정이 발동하는 경로(HWP5-native 파스)에 적용된다 (메인테이너 통합:
    //   PR #1927 × #1928 동일 라인 충돌 해소).
    let square_paragraph_origin =
        crate::renderer::float_placement::stored_empty_square_host_uses_paragraph_origin(
            para, table,
        );
    // 글 있는 문단의 어울림 표도 세로 오프셋을 문단 위끝에서 잰다. 문단 앞 간격은 첫 글줄의
    // 몫이다(609쪽 영농교육 보고서 62쪽: 문단 위끝 39764HU + 오프셋 12143HU = 인쇄 표 윗변).
    let square_text_paragraph_origin = !is_tac
        && matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::Square
        )
        && matches!(
            table.common.vert_rel_to,
            crate::model::shape::VertRelTo::Para
        )
        && signed_hwpunit(table.common.vertical_offset) > 0
        && crate::renderer::typeset::para_has_visible_text(para);
    // 저장 줄이 없는 HWPX에서 문단 첫 제어인 0 오프셋 표는 재조판한
    // 본문보다 먼저 흐름을 점유한다. 표 앞에는 개체의 바깥 위 여백만 둔다.
    let computed_rowbreak_precedes_text = profile().hwpx_stored_layout()
        && is_visible_host_float
        && crate::renderer::para_has_no_stored_line_segs(para)
        && table.common.flow_with_text
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && signed_hwpunit(table.common.vertical_offset) == 0
        && matches!(
            para.controls.as_slice(),
            [crate::model::control::Control::Table(_)]
        )
        && para.control_text_positions().get(ctrl_idx) == Some(&0);
    // [#9673] 앞 빈 앵커 표의 저장 사다리가 이 문단 첫 줄을 그 바깥 상자 아래끝에 두었으면 흐름은
    // 이미 이 문단 윗변(줄 − 앞 간격)에 있다. 세로 오프셋은 문단 윗변에서 재므로 앞 간격을 다시
    // 열지 않는다. layout `table_partial` 의 문단 원점 하한과 같은 판정이다.
    let closed_onto_by_previous = (profile().hwp5_stored_pagination_layout()
        || profile().hwpx_stored_layout())
        && prev_para.is_some_and(|previous| {
            previous.controls.iter().any(|control| {
                matches!(control, crate::model::control::Control::Table(previous_table)
                    if crate::renderer::stored_float_anchor::stored_empty_anchor_stack_closes_at_outer_box(
                        previous, para, previous_table,
                        spacing_before_hu(styles, previous, dpi),
                    ))
            })
        });
    // 흐름이 놓인 문단 윗변은 앞 상자 아래끝보다 앞 간격만큼 위다. 자리차지 개체의 바깥 상자는
    // 앞 개체 상자와 겹치지 않으므로, 세로 오프셋이 앞 간격보다 작으면 상자는 앞 상자 아래끝까지
    // 밀린다(배치의 `HostPlacementConstraint` 하한과 같은 양). #9673 처럼 오프셋이 앞 간격 이상이면 0 이다.
    // #8627 저장 줄이 앞 표의 바깥 아래끝에 이어지면 그림 행의
    // 첫 조각을 그 원점에서 잰다. 문단 앞 간격을 다시 예약하지 않는다.
    let stacked_picture_frame = (closed_onto_by_previous
        && profile().hwp5_stored_pagination_layout()
        && table.common.flow_with_text
        && table.common.vertical_offset == 0
        && table.row_count == 1
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && table.cells.iter().any(|cell| {
            cell.paragraphs.last().is_some_and(|p| {
                crate::renderer::float_placement::deferred_picture_band_height(p, dpi).is_some()
            })
        }))
    .then(|| {
        let height = table
            .cells
            .iter()
            .map(|cell| cell.height)
            .max()?
            .max(table.common.height);
        let margins = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
        Some(hwpunit_to_px(
            i32::try_from(height).ok()?.checked_add(margins)?,
            dpi,
        ))
    })
    .flatten();
    let closed_onto_overlap = if closed_onto_by_previous && stacked_picture_frame.is_none() {
        let spacing_before = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before);
        let offset = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset).max(0), dpi);
        (spacing_before - offset).max(0.0)
    } else {
        0.0
    };
    let inline_line_closes_float_band = is_tac
        && (profile().hwp5_stored_pagination_layout() || profile().hwpx_stored_layout())
        && !profile().session_edited()
        && crate::renderer::float_placement::stored_inline_table_line_closes_own_float_band(
            para, ctrl_idx, prev_para,
        );
    let before = if closed_onto_by_previous {
        outer_top + closed_onto_overlap
    } else if square_paragraph_origin
        || inline_line_closes_float_band
        || square_text_paragraph_origin
        || computed_rowbreak_precedes_text
        || (!is_tac && table_wrap_take_place && !keeps_stack_spacing_before)
    {
        outer_top
    } else if is_topbottom_empty_anchor && !keeps_stack_spacing_before && !is_column_top {
        outer_top
    } else {
        (if !is_column_top { sb } else { 0.0 }) + outer_top
    };
    // [#6147] layout `stored_empty_anchor_band_host_tail_px` 와 대칭 — 저장 사다리가
    // host 줄 advance 만 증언하는 빈 앵커 밴드는 그 줄을 흐름에 계상한다. `outer_bottom`
    // 은 위에서 이미 더해지므로 여기서는 줄 advance 만 얹는다.
    let stored_empty_anchor_host_line_tail = if positive_empty_host_rowbreak_tail > 0.0 {
        0.0
    } else {
        stored_empty_anchor_band_host_line_advance_hu(
            profile().hwp5_stored_pagination_layout() || profile().hwpx_stored_layout(),
            para,
            ctrl_idx,
            prev_para,
            next_para,
        )
        .or_else(|| {
            crate::renderer::float_placement::stored_empty_rowbreak_host_before_unstored_text(
                profile().hwp5_stored_pagination_layout() && !profile().session_edited(),
                para,
                table,
                prev_para,
                next_para,
                styles,
                dpi,
            )
        })
        .map(|line_advance| hwpunit_to_px(line_advance, dpi))
        .unwrap_or(0.0)
    };
    // 저장 사다리가 전체 호스트 줄 진행을 증명하면 표 스택의 기존 줄간격을
    // 그 진행량으로 대체한다. 줄간격은 LH+LS 안에 이미 포함되어 있다.
    let host_line_tail = if stored_empty_anchor_host_line_tail > 0.0 {
        stored_empty_anchor_host_line_tail
    } else {
        host_line_spacing
    };
    let closed_square_margin = (profile().hwp5_stored_pagination_layout()
        && !profile().session_edited())
    .then(|| {
        crate::renderer::float_placement::stored_empty_square_host_closing_margin(
            para, next_para, table, styles, dpi,
        )
    })
    .flatten();
    // [#9673] 다음 빈 앵커의 저장 첫 줄이 이 표의 바깥 상자 아래끝에 있으면 한/글은 뒤 줄을
    // 띠 아래끝에서 시작한다. host 뒤 간격·줄간격은 띠 안에 묻혀 흐름을 더 밀지 않는다.
    // layout 의 같은 판정(`stored_empty_anchor_stack_closes_at_outer_box`)과 대칭이다.
    let stack_closes_at_outer_box = (profile().hwp5_stored_pagination_layout()
        || profile().hwpx_stored_layout())
        && next_para.is_some_and(|next| {
            crate::renderer::stored_float_anchor::stored_empty_anchor_stack_closes_at_outer_box(
                para,
                next,
                table,
                spacing_before_hu(styles, para, dpi),
            )
        });
    // 밀린 것은 뒤 문단의 **줄**이고 그 문단 윗변은 줄에서 앞 간격만큼 위다. 흐름은 문단 윗변을
    // 가리키므로 띠 아래끝에서 뒤 문단 앞 간격을 뺀 자리에서 닫는다.
    let next_spacing_before = next_para
        .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
        .map_or(0.0, |style| style.spacing_before);
    let after = if stack_closes_at_outer_box {
        outer_bottom - next_spacing_before
    } else {
        closed_square_margin
            .unwrap_or(sa + outer_bottom + host_line_tail + positive_empty_host_rowbreak_tail)
    };
    let after_host_line_tail = if stack_closes_at_outer_box || closed_square_margin.is_some() {
        0.0
    } else {
        host_line_tail
    };
    // [#10129] 빈 호스트의 표는 문단의 마지막 내용이라 문단 뒤 간격은 뒤 내용과의 간격이다.
    // 글 문단의 적합 판정처럼 표의 적합 판정에서도 끝 간격으로 면제한다(한/글: 띠 아래끝
    // 1007.8px 가 본문 1009.1px 에 들고 뒤 문단은 다음 쪽 vpos 0 에서 시작). 글 호스트는 표
    // 뒤에 자기 글줄이 이어지므로 뒤 간격이 표의 끝 간격이 아니다(경찰대학 중간보고서 76쪽:
    // 한/글이 표를 나누고 끝 행과 호스트 글줄을 다음 쪽에 둔다).
    let trailing_spacing_after =
        if stack_closes_at_outer_box || closed_square_margin.is_some() || !is_empty_host_float {
            0.0
        } else {
            sa
        };
    let host_line_spacing = if stack_closes_at_outer_box {
        0.0
    } else {
        host_line_spacing
    };
    let host_spacing = HostSpacing {
        stacked_picture_frame,
        before,
        // 위 세 갈래 모두 단 상단에서는 바깥 위 여백만 남는다.
        column_top_before: outer_top,
        after,
        host_line_spacing,
        // 저장 원점이 없는 개체는 뒤 저장 줄로 종료 여백을 복원할 수 없다.
        // 전체 표와 같은 바깥여백을 마지막 조각 뒤 흐름에 한 번 전달한다.
        // 호스트 줄간격은 첫 조각의 계약이므로 여기서 반복하지 않는다.
        spacing_after_only: sa,
        terminal_outer_bottom_flow:
            crate::renderer::float_placement::terminal_table_outer_bottom_flow_px(table, dpi),
        after_for_fit: after - outer_bottom_flow_only - trailing_spacing_after,
        host_line_tail: after_host_line_tail,
    };

    HostSpacingResult {
        host_spacing,
        strict_following_plain_text_fit,
    }
}

/// 문단 앞 간격(HWPUNIT). 저장 첫 줄 vpos 에서 문단 윗변을 되찾는 데 쓴다.
fn spacing_before_hu(styles: &ResolvedStyleSet, para: &Paragraph, dpi: f64) -> i64 {
    styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0, |style| {
            i64::from(crate::renderer::px_to_hwpunit(style.spacing_before, dpi))
        })
}
