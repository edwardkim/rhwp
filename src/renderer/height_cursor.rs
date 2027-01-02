//! [Task #1027 Stage C] 공유 측정 커서 (페이지네이터 ↔ 렌더러 y-advance 정합).
//!
//! 렌더러(`layout.rs build_single_column`)의 컬럼 단위 inter-item VPOS_CORR
//! 상태머신을 캡슐화한다. 한 컬럼을 흐르는 동안의 vpos 기준점(page_base/
//! lazy_base)과 직전 항목 추적 상태를 보유하며, 항목 사이의 vpos 보정(Stage A
//! `vpos_corrected_end_y` + Stage B `para_has_overlay_shape` 결합)을 적용한다.
//!
//! Stage C: 렌더러가 이 커서에 위임(무동작). Stage D 에서 페이지네이터(typeset)
//! 가 동일 커서로 height-only 패스를 수행하여 두 측정 공간을 일치시킨다.
//!
//! 보유 상태(렌더러 build_single_column 로컬과 1:1):
//! - `vpos_page_base` / `vpos_lazy_base`: vpos→y 변환 기준점 (#412).
//! - `prev_layout_para`: 직전에 배치한 문단 인덱스.
//! - `prev_item_was_partial_table`: 직전 항목이 분할 표였는지 (#991).
//!
//! 기하 상수: `dpi`, `col_area_y/height`, `col_anchor_y`.

#[path = "height_cursor_origin.rs"]
mod origin;
pub(crate) use origin::FlowOrigin;

use super::layout::{control_line_seg_index, para_has_overlay_shape, vpos_corrected_end_y};
use super::style_resolver::ResolvedStyleSet;
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{TextWrap, VertRelTo};
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::PageItem;

/// 한 문단 안에서 마지막으로 새 저장 프레임을 시작한 줄.
pub(crate) fn last_stored_restart(paragraph: &Paragraph) -> Option<&LineSeg> {
    paragraph
        .line_segs
        .windows(2)
        .rev()
        .find(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
        .map(|pair| &pair[1])
}

/// A lower saved origin starts a different local ladder. Once its owner has
/// been placed, the preceding ladder cannot anchor the following paragraph.
pub(crate) fn paragraph_origin_rewinds(previous: &Paragraph, current: &Paragraph) -> bool {
    // 문단이 여러 쪽을 소유하면 첫 줄은 이미 지난 프레임에 속한다.
    // 실제로 끝낸 마지막 저장 프레임의 원점과 후속 문단을 비교한다.
    let previous_origin = last_stored_restart(previous).or_else(|| previous.line_segs.first());
    previous_origin
        .zip(current.line_segs.first())
        .is_some_and(|(before, after)| after.vertical_pos < before.vertical_pos)
}

/// A rebuilt continuous ladder omits a source paragraph-before band. Such a
/// boundary cannot restore spacing removed from its predecessor's flow advance.
/// Pagination and paint must both keep the accepted flow origin at this boundary.
pub(crate) fn rebuilt_ladder_omits_spacing_before(
    previous: &Paragraph,
    current: &Paragraph,
    spacing_before: f64,
    dpi: f64,
) -> bool {
    let Some(last) = previous.line_segs.last() else {
        return false;
    };
    let Some(first) = current.line_segs.first() else {
        return false;
    };
    spacing_before > 0.0
        && last.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && i64::from(first.vertical_pos)
            == i64::from(last.vertical_pos)
                + i64::from(last.line_height)
                + i64::from(last.line_spacing)
        && !previous.stored_text_partition_is_dirty()
        && !previous.cell_format_vpos_dirty
        && !current.stored_text_partition_is_dirty()
        && !current.cell_format_vpos_dirty
        && previous
            .source_line_seg_vertical_pos
            .as_ref()
            .and_then(|v| v.last())
            .zip(
                current
                    .source_line_seg_vertical_pos
                    .as_ref()
                    .and_then(|v| v.first()),
            )
            .is_some_and(|(previous, next)| {
                i64::from(*next)
                    - i64::from(*previous)
                    - i64::from(last.line_height)
                    - i64::from(last.line_spacing)
                    == (spacing_before * 7200.0 / dpi).round() as i64
            })
}

/// [#7874] 저장 사다리가 앞 문단의 아래 간격만 담지 않은 경계.
///
/// 한/글 저장 사다리의 문단 경계는 `다음 첫 줄 = 앞 마지막 줄 끝 + 앞 아래 간격 + 뒤 위
/// 간격` 이다. 이 중 아래 간격 항만 빠진 경계(`다음 첫 줄 = 앞 끝 + 뒤 위 간격`)에서도 한/글은
/// 앞 문단의 아래 간격을 둔다(합성 `samples/issue7874` 한/글 2024 Print: 1600 + 568HU 피치).
/// 이 경계의 저장 위치는 아래 간격만큼 낡았으므로, 앞 문단 흐름에서 깎은 간격을 복원하지
/// 못하고 그 간격만큼 앞선 흐름을 되감을 근거도 아니다. 조판(트림 복원 판정)과 배치(후방
/// 스냅)가 같은 판정을 쓴다. 위 간격까지 빠진 경계는 이 등식의 사례가 아니다 — 위 간격
/// 누락의 계약(`rebuilt_ladder_omits_spacing_before`·`#6031`)을 따른다.
pub(crate) fn stored_ladder_omits_spacing_after(
    previous: &Paragraph,
    current: &Paragraph,
    spacing_after: f64,
    spacing_before: f64,
    dpi: f64,
) -> bool {
    let Some(last) = previous.line_segs.last() else {
        return false;
    };
    let Some(first) = current.line_segs.first() else {
        return false;
    };
    spacing_after > 0.5
        && last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && i64::from(first.vertical_pos)
            == i64::from(last.vertical_pos)
                + i64::from(last.line_height)
                + i64::from(last.line_spacing)
                + (spacing_before.max(0.0) * 7200.0 / dpi).round() as i64
        && !previous.stored_text_partition_is_dirty()
        && !previous.cell_format_vpos_dirty
        && !current.stored_text_partition_is_dirty()
        && !current.cell_format_vpos_dirty
}

/// 위끝 근처의 되감김은 정상 쪽 경계다. 본문 첫 줄의 위 간격은 이 값에 못 미친다.
const PAGE_TOP_HU: i32 = 5000;

/// `index` 문단의 저장 줄이 쪽 맨 위가 아닌 자리로 되감긴 사다리에 있으면 그 첫 문단 번호.
///
/// 이어진 글 문단 사이에서 위치가 뒤로 가는데 그 자리가 본문 위끝도 아니면, 뒤 줄들은 다른
/// 배치에서 남은 값이다. 그 사다리는 이 쪽에 없는 앞부분을 센다. 개체나 쪽·단 나눔, 다시 만든
/// 줄이 사이에 있으면 판정하지 않는다.
pub(crate) fn displaced_ladder_start(paragraphs: &[Paragraph], index: usize) -> Option<usize> {
    /// 한 쪽에 놓이는 문단 수를 넘겨 거슬러 가지 않는다(누적 좌표 문서의 반복 비용).
    const MAX_PARAGRAPHS: usize = 256;
    let plain = |para: &Paragraph| {
        para.column_type == crate::model::paragraph::ColumnBreakType::None
            && para.controls.is_empty()
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && !para.line_segs.is_empty()
            && para.line_segs.iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.vertical_pos > 0
            })
            && para
                .line_segs
                .windows(2)
                .all(|pair| pair[0].vertical_pos < pair[1].vertical_pos)
    };
    let ladder = paragraphs.get(..=index)?;
    if !plain(ladder.last()?) {
        return None;
    }
    for start in (1..=index).rev().take(MAX_PARAGRAPHS) {
        let (previous, current) = (&ladder[start - 1], &ladder[start]);
        if !plain(previous) {
            return None;
        }
        let first = current.line_segs.first()?.vertical_pos;
        if first < previous.line_segs.last()?.vertical_pos {
            return (first > PAGE_TOP_HU).then_some(start);
        }
    }
    None
}

/// 이월 저장 상자(`stored_successor_line_origin`)의 재시작 줄을 소유하는 문단인가.
///
/// host 바로 다음 문단이거나, 사이 문단이 모두 개체 없는 빈 문단(앞 쪽에 남은 줄)이고
/// 이 문단 첫 줄의 저장 vpos 가 바깥 상자 아래끝과 같다(새 쪽 사다리의 재시작).
/// [#8997] 1490000-201400162 s2: pi105 빈 줄은 앞 쪽, pi106 vpos 9916 = 상자 높이.
pub(crate) fn stored_frame_successor(
    owner: usize,
    item_para: usize,
    paragraphs: &[Paragraph],
    origin: f64,
    dpi: f64,
) -> bool {
    if owner.checked_add(1) == Some(item_para) {
        return true;
    }
    owner < item_para
        && paragraphs.get(owner + 1..item_para).is_some_and(|between| {
            between
                .iter()
                .all(|p| p.controls.is_empty() && !super::layout::para_has_non_whitespace_text(p))
        })
        && paragraphs
            .get(item_para)
            .and_then(|p| p.line_segs.first())
            .is_some_and(|line| {
                i64::from(line.vertical_pos) == (origin * 7200.0 / dpi).round() as i64
            })
}

fn para_has_visible_text(para: &Paragraph) -> bool {
    para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
}

/// 앞 표 하단보다 이른 다음 문단 원점이 음수 줄 간격으로 설명되는지 확인한다.
/// 두 표의 저장 줄이 각각 바깥 여백까지 소유하고, 마지막 전진이 뒤 원점과
/// 일치해야 한다. 표가 실측에서 자라거나 더 앞선 개체의 하한이 남으면 거절한다.
/// 저장 원점은 앞 문단의 뒤 간격과 뒤 문단의 앞 간격을 모두 담는다. 흐름은 앞 문단을
/// 닫을 때 뒤 간격까지만 더하므로 `painted_excess_hu` 에는 뒤 간격만 들어 있다.
pub(crate) fn stored_inline_table_boundary(
    previous: &Paragraph,
    previous_control: usize,
    current: &Paragraph,
    current_control: usize,
    painted_excess_hu: i32,
    previous_spacing_after_hu: i32,
    current_spacing_before_hu: i32,
) -> bool {
    let Some(last) = previous.line_segs.last() else {
        return false;
    };
    let Some(first) = current.line_segs.first() else {
        return false;
    };
    // 문단 간격은 px 로 해소된 값이라 HWPUNIT 으로 되돌릴 때의 반올림 1 단위만 허용한다.
    let closing_advance = i64::from(last.line_spacing) + i64::from(previous_spacing_after_hu);
    let stored_gap =
        i64::from(first.vertical_pos) - i64::from(last.vertical_pos) - i64::from(last.line_height);
    if painted_excess_hu <= 0
        || last.line_spacing >= 0
        || first.vertical_pos <= last.vertical_pos
        || (stored_gap - closing_advance - i64::from(current_spacing_before_hu)).abs() > 1
        || current.column_type != crate::model::paragraph::ColumnBreakType::None
    {
        return false;
    }
    let owns_line = |para: &Paragraph, control: usize, index: usize| {
        let Control::Table(table) = para.controls.get(control)? else {
            return None;
        };
        let line = para.line_segs.get(index)?;
        (!para_has_visible_text(para)
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && control_line_seg_index(para, control) == Some(index)
            && table.common.treat_as_char
            && table.caption.is_none()
            && table.common.height > 0
            && i64::from(line.line_height)
                == i64::from(table.common.height)
                    + i64::from(table.outer_margin_top)
                    + i64::from(table.outer_margin_bottom))
        .then_some(i64::from(table.outer_margin_bottom))
    };
    owns_line(previous, previous_control, previous.line_segs.len() - 1)
        .is_some_and(|bottom| (bottom + closing_advance + i64::from(painted_excess_hu)).abs() <= 1)
        && owns_line(current, current_control, 0).is_some()
}

/// 글 앞뒤 장식과 인라인 개체가 같은 문단에 있어도, 마지막 저장 줄이
/// 인라인 개체의 상자를 소유하면 뒤 문단의 저장 사다리를 이어갈 수 있다.
fn stored_inline_tail_closes_before_successor(
    previous: &Paragraph,
    current: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<()> {
    let authored = |para: &Paragraph| {
        !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && para.line_segs.iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.line_height > 0
            })
            && para
                .source_line_seg_vertical_pos
                .as_ref()
                .is_none_or(|source| {
                    source
                        .iter()
                        .copied()
                        .eq(para.line_segs.iter().map(|line| line.vertical_pos))
                })
    };
    if !authored(previous)
        || !authored(current)
        || !current.controls.is_empty()
        || current.column_type != crate::model::paragraph::ColumnBreakType::None
    {
        return None;
    }
    let last_index = previous.line_segs.len().checked_sub(1)?;
    let last = &previous.line_segs[last_index];
    let first = current.line_segs.first()?;
    let mut inline_height = None;
    for (index, control) in previous.controls.iter().enumerate() {
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => return None,
        };
        if common.treat_as_char {
            if inline_height.is_some() || control_line_seg_index(previous, index)? != last_index {
                return None;
            }
            inline_height = Some(
                i64::from(common.height)
                    + i64::from(common.margin.top)
                    + i64::from(common.margin.bottom),
            );
        } else if !matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        ) {
            return None;
        }
    }
    let after = styles
        .para_styles
        .get(previous.para_shape_id as usize)?
        .spacing_after;
    let before = styles
        .para_styles
        .get(current.para_shape_id as usize)?
        .spacing_before;
    let boundary_gap = i64::from(first.vertical_pos)
        - i64::from(last.vertical_pos)
        - i64::from(last.line_height)
        - i64::from(last.line_spacing);
    let within_stored_margins = [before.max(after), before + after]
        .into_iter()
        .any(|spacing| (boundary_gap - i64::from(super::px_to_hwpunit(spacing, dpi))).abs() <= 1);
    (i64::from(last.line_height) == inline_height?
        && last.line_height == last.text_height
        && last.line_spacing >= 0
        && boundary_gap >= 0
        && within_stored_margins)
        .then_some(())
}

fn para_is_treat_as_char_equation_only(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para
            .controls
            .iter()
            .any(|ctrl| matches!(ctrl, Control::Equation(eq) if eq.common.treat_as_char))
}

fn para_has_equation_only(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para
            .controls
            .iter()
            .any(|ctrl| matches!(ctrl, Control::Equation(_)))
}

/// [#4626] 빈 텍스트 판정은 `para_has_visible_text` 하나로 통일한다.
///
/// 종전의 `text.trim().is_empty()` 는 개체 대체 문자(`\u{FFFC}`)를 공백으로 보지
/// 않아, **도형만 있는 문단의 표준형(`text == "\u{FFFC}"`)** 에서 `typeset.rs` 의
/// 동명 술어와 반대 답을 냈다. 바로 위 형제 술어
/// (`para_is_treat_as_char_equation_only`)는 이미 `para_has_visible_text` 를 쓴다 —
/// 이 함수만 예외였다.
fn para_is_treat_as_char_picture_only(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para.controls.iter().any(|ctrl| match ctrl {
            Control::Picture(pic) => pic.common.treat_as_char,
            Control::Shape(shape) => shape.common().treat_as_char,
            _ => false,
        })
}

fn para_has_treat_as_char_table(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .any(|ctrl| matches!(ctrl, Control::Table(table) if table.common.treat_as_char))
}

fn compact_between_notes_gap_px(raw_gap_hu: i32, dpi: f64, use_pagination_gap: bool) -> f64 {
    if raw_gap_hu <= 0 {
        return 10.0;
    }
    let effective_hu = if use_pagination_gap {
        let extra = (raw_gap_hu - 1984).max(0);
        if extra > 0 {
            extra * 3 / 4
        } else {
            raw_gap_hu
        }
    } else {
        raw_gap_hu
    };
    hwpunit_to_px(effective_hu, dpi)
}

#[derive(Clone)]
pub(crate) struct HeightCursor {
    /// DPI (px/inch).
    pub dpi: f64,
    /// 단 영역 top y (px). lazy_path anchor.
    pub col_area_y: f64,
    /// 단 영역 높이 (px). 본문내 클램프 상한 산출.
    pub col_area_height: f64,
    /// body_wide_reserved 푸시 적용 후 첫 항목 y (px). page_path anchor (#412).
    pub col_anchor_y: f64,
    /// 페이지 기준 vpos. 첫 PageItem 이 명확한 vpos 를 가질 때 (#412).
    pub vpos_page_base: Option<i32>,
    /// 지연 기준 vpos. 첫 PageItem 이 신뢰 불가할 때 sequential y 에서 역산 (#412).
    pub vpos_lazy_base: Option<i32>,
    /// 처음 확정한 저장 단 원점. TAC 뒤 활성 기준이 지워져도 독립 대조에 보존한다.
    pub stored_column_origin: Option<(i32, f64)>,
    /// 단을 연 이어받은 표의 끝을 측정이 배치보다 위로 본 단. 순차 흐름이 저장 자리와
    /// 어긋나 있으므로 새로 넓힌 연속 판정으로 그 차이를 확정하지 않는다.
    pub opening_table_end_is_short: bool,
    /// 단 원점을 세우지 못한 쪽에서 첫 문단의 줄 자리로 잰 원점. 편집으로 함께 옮긴 문단끼리는 저장
    /// 위치가 한 흐름이라, 그 문단이 원점과 흐름에 모두 맞을 때만 쓴다.
    pub moved_column_origin: Option<(i32, f64)>,
    /// 앞 쪽에서 넘어온 그림 바로 아래에서 단의 글을 여는, 편집으로 옮긴 문단과 그 첫 줄의 화면 위치.
    pub below_carried_picture: Option<(usize, f64)>,
    /// 단이 앞 쪽에서 이어진 표 조각으로 시작한다.
    pub column_continues_table: bool,
    /// native HWP5 의 저장 vpos 는 쪽 상대 절대 좌표 —
    /// page_base 가 소거된 상황에서도 lazy 역산(부정확 기준) 대신 base=0 페이지
    /// 경로를 쓴다 (재현 문서 C pi4: lazy 2748 로 저장 958 대신 921 에 그려져
    /// 꽃 장식과 겹치던 실측).
    /// 직전 배치 문단 인덱스.
    pub prev_layout_para: Option<usize>,
    /// 직전 항목이 분할 표(PartialTable)였는지 (#991).
    pub prev_item_was_partial_table: bool,
    /// HWP3-origin 흐름에서는 vpos 보정에서 spacing_before 사전 차감을 생략한다(#1116).
    pub skip_spacing_before_prededuct: bool,
    /// 미주 흐름에서는 LINE_SEG vpos 가 같은 단 안에서 크게 되감길 수 있다.
    pub allow_vpos_rewind: bool,
    /// 미주 단은 하단부에서 뒤로 크게 되감을 수 있다.
    pub allow_start_height_backtrack: bool,
    /// 미주 흐름의 큰 forward vpos 점프는 단/쪽 재배치 흔적일 수 있어 순차 배치를 유지한다.
    pub suppress_large_forward_jump: bool,
    /// HWPX 원본의 일부 LINE_SEG vpos 는 이전 쪽/단 조판 좌표가 남아 페이지 상단 본문을
    /// 과도하게 아래로 밀 수 있다. 원본 IR은 보존하고 조판 커서에서만 제한적으로 접는다.
    pub suppress_hwpx_stale_forward: bool,
    /// 현재 문단의 저장 forward 원점을 거절했다. 뒤 개체의 저장 줄 단축도
    /// 이 결정을 소비하며 첫 원점의 인증만으로 같은 좌표를 되살리지 않는다.
    pub rejected_stored_forward_origin: Option<i32>,
    /// [#8845] 저장 줄 없는 문단 뒤의 낡은 전방 저장 원점을 거절하고 기준을 옮겼다.
    /// 그 뒤 단의 저장 사다리는 옮긴 기준으로만 읽는다 — 단 첫 표가 세운 옛 기준
    /// (`stored_table_column_base`)으로 다시 재면 거절한 간격이 개체 줄에서 되살아난다.
    pub rebased_after_unstored_forward: bool,
    /// HWP5 컨테이너의 변환 계보도 유효 저장 줄을 가질 수 있다. 재측정된
    /// 수식 줄의 실제 전진은 다음 저장 원점에서 낡은 높이로 되돌리지 않는다.
    pub stored_equation_reflow: bool,
    /// 실제 구성 결과가 직전 문단의 저장 수식 줄 전진을 갱신했다는 소비 기록.
    pub prev_reissued_equation_rows: bool,
    /// [#5854] 저장 LINE_SEG 사다리가 통짜 합성값인 문서 — `vertical_pos` 가 실측
    /// 조판 좌표가 아니므로 앵커 스냅 자체를 끈다. 켜 두면 글꼴로 다시 뽑은 줄
    /// 진행을 매 항목마다 그 상수 사다리로 되돌려 놓는다.
    pub uniform_filler_ladder: bool,
    /// [Task #1246] 현재 섹션 미주의 between-notes 마진(HU, 0=미적용). 새 미주 제목이 forward
    /// 흐름에서 이 마진보다 작은 간격을 가지면(다줄 풀이 끝 trailing 누락=문22) 끌어올린다.
    /// 생성자는 0 으로 두고 호출자(build_single_column)가 미주 흐름 컬럼에서만 설정한다.
    pub endnote_between_notes_hu: i32,
    /// 렌더러가 기록한 직전 항목의 실제 콘텐츠 하단(px). trailing 줄간격을 실제
    /// 콘텐츠 하단으로 오인하는 compact 미주 경계에서 공통 gap 기준으로 사용한다.
    pub prev_item_content_bottom_y: Option<f64>,
    /// 직전 실제 흐름 줄 상자의 끝. 빈 줄도 포함하며 trailing 간격은 제외한다.
    pub prev_item_flow_line_bottom_y: Option<f64>,
    /// 같은 단의 실제 점유·간격 또는 확정 개체 프레임이 소유한 후속 문단 원점.
    /// 측정과 배치의 공통 결과이며 낡은 저장 사다리보다 우선한다.
    pub(crate) owned_origin: Option<FlowOrigin>,
    /// 직전 `vpos_adjust`에서 새 미주 제목 gap을 저장 end_y보다 위로 compact했는지.
    pub(crate) last_compacted_endnote_title_gap: bool,
    /// [#5699 H1] 저장 사다리가 자리차지 표 밴드를 계상하지 않은 문서에서, 흐름이
    /// 페인트된 표 밴드 위로 되감기지 못하게 하는 바닥(절대 y px). 기본 `f64::MIN`
    /// = 비활성. 표 아이템 배치 후 자기모순 판별이 참일 때만 호출자가 올린다.
    pub min_flow_floor: f64,
    /// 현재 저장 경계가 이미 소유한 문단 위 간격. 표 바닥 보호는 논리 문단
    /// 시작에 이 값을 더한 실제 글줄 시작을 대조한다. 매 경계에서 초기화한다.
    pub stored_boundary_spacing_before: f64,
    /// [#6753] 직전 문단이 `#2279 ①` 트림으로 흐름에서 **빼고 전진한 `spacing_before`**(px).
    ///
    /// lazy 기준 역산은 sequential `y_offset` 을 사다리 좌표에 맞대어 기준점을 구하는데,
    /// 그 `y_offset` 에는 트림분이 빠져 있다. 그대로 역산하면 **트림된 `sb` 가 기준점에
    /// 그대로 실려** 그 쪽 전체 좌표계가 그만큼 어긋난다.
    ///
    /// `27469` 5쪽 실측 — `pi=26` 이 `sb 40.00px`(3000 HU)을 트림당한 뒤 `pi=27` 에서 역산:
    ///
    /// ```text
    ///   현행   16560 − (11962 + 1600) = 2998 HU   ← 트림된 sb 그 자체
    ///   되돌림 16560 − (14962 + 1600) =   −2 HU   → 0 (페인트가 실제로 쓰는 기준)
    /// ```
    ///
    /// 0 이면 종전과 완전히 같은 경로다(트림이 없었거나 sb 몫이 아닐 때).
    pub trimmed_prev_spacing_before_px: f64,
    /// [편집 세션] 저장 사다리의 전방 점프가 쪽 말미(하단 15%)로 향하면 기각한다.
    /// 편집으로 앞 내용이 밀린 뒤의 저장 좌표는 이 쪽의 물리 상태와 무관해,
    /// 점프하면 후속 분할 조각이 쪽 밖으로 밀린다(셀 Enter 재현).
    pub session_edited: bool,
    /// [#7351] 이번 항목이 **표 조각**(`PageItem::PartialTable`)인가. 조각은 host 문단의 앞
    /// 간격을 그리는 문단 경로를 타지 않으므로 `vpos_corrected_end_y` 의 `sb_N` 사전 차감
    /// 대상이 아니다. layout 만 세운다.
    pub curr_item_is_table_fragment: bool,
    /// [#7665] 미주 흐름에서 **미주의 첫 문단**(렌더가 번호 장식을 붙이는 문단, 조판 `ep_idx == 0`)
    /// 인 전역 문단 번호. 새 문항 제목 판정은 이 소유 경계로 한다 — 첫 문단이 「문」 으로
    /// 시작하는지(번호 장식 `문1)` 의 대리값)로 읽으면 같은 미주 안 `문서…` 본문도 제목이 된다.
    /// 미주 흐름 단에서만 호출자가 채운다.
    pub endnote_note_first_paras: std::sync::Arc<std::collections::HashSet<usize>>,
    pub endnote_tail_leading_hu: std::sync::Arc<std::collections::HashMap<usize, i32>>,
    /// [#7702] 쪽/단 첫 항목인 이어지는 부분 문단의 연속 줄이 합성 줄이라 #5820 의 기준을
    /// 그 줄에서 세우지 못했다. 다음 저장 문단이 자기 실제 흐름 위치로 기준을 세운다.
    pub seed_lazy_base_from_next_stored: bool,
    /// [#8843] 이 커서가 합성 줄 뒤 저장 앞 점프를 거절하고 옮긴 기준축 양(HU, 누적).
    /// 저장 TAC 의 단 첫 표 축도 같은 양만큼 옮겨야 거절한 빈자리를 되살리지 않는다.
    pub synthetic_forward_rejected_hu: i32,
    /// 저장 위치를 따라 흐름보다 내려 놓은 마지막 문단과 그 거리(px).
    pub accepted_forward: Option<(usize, f64)>,
}

#[path = "height_cursor_lazy_base.rs"]
mod lazy_base_rounding;
#[path = "height_cursor_saved_boundary.rs"]
mod saved_boundary;

/// 단의 첫 항목이 앞 쪽에서 이어진 표 조각인가.
pub(crate) fn continues_table(first: Option<&PageItem>) -> bool {
    matches!(
        first,
        Some(PageItem::PartialTable {
            is_continuation: true,
            ..
        })
    )
}

/// 앞 문단 끝과 개체 상자 높이를 더한 값과 저장 글줄 위치의 반올림 차이.
const OWN_BAND_ROUNDING_HU: i32 = 8;

/// 첫 줄이 `앞 문단 끝 + 아래 간격 + 자기 개체 띠`에 저장된 문단의 띠 높이(px).
fn own_band_after_previous(
    paragraphs: &[Paragraph],
    item_para: usize,
    prev_vpos_end: i32,
    prev_spacing_after: f64,
    dpi: f64,
) -> Option<f64> {
    let para = paragraphs.get(item_para)?;
    let origin = crate::renderer::layout::stored_own_band_first_line_origin_hu(para)?;
    let expected = prev_vpos_end + crate::renderer::px_to_hwpunit(prev_spacing_after, dpi);
    ((origin - expected).abs() <= OWN_BAND_ROUNDING_HU)
        .then(|| hwpunit_to_px(para.line_segs[0].vertical_pos - origin, dpi))
}

/// 단 첫 문단의 첫 줄에서 문단 위 간격을 뺀 저장 위치와 그 화면 위치. 파일에 줄이 없던 문단도 잰다.
pub(crate) fn moved_column_origin(
    first: Option<&PageItem>,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    anchor: f64,
    dpi: f64,
) -> Option<(i32, f64)> {
    let (PageItem::FullParagraph { para_index }
    | PageItem::Table { para_index, .. }
    | PageItem::PartialParagraph {
        para_index,
        start_line: 0,
        ..
    }) = first?
    else {
        return None;
    };
    // 첫 줄이 자기 그림 아래에 있으면 쪽 맨 위에 놓인 것은 줄이 아니라 그림이다.
    if let Some(top) = crate::renderer::composer::shifted_picture_top(paragraphs, *para_index) {
        return Some((top, anchor));
    }
    let para = paragraphs.get(*para_index)?;
    let spacing = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    let line = para.line_segs.first()?.vertical_pos;
    Some((
        line.saturating_sub(crate::renderer::px_to_hwpunit(spacing, dpi)),
        anchor,
    ))
}

impl HeightCursor {
    /// fit이 발행한 내용 합집합은 그대로 두고 이미 소비한 빈 간격만 제외한다.
    pub(crate) fn remaining_endnote_gap_px(&self, gap: f64) -> f64 {
        let consumed = self
            .prev_layout_para
            .and_then(|index| self.endnote_tail_leading_hu.get(&index))
            .copied()
            .unwrap_or(0);
        (gap - hwpunit_to_px(consumed, self.dpi)).max(0.0)
    }
    /// [#7665] 미주 흐름 문단이 미주의 첫 문단(새 문항 제목)인가 — 소유 경계.
    fn starts_endnote(&self, para_index: usize) -> bool {
        self.endnote_note_first_paras.contains(&para_index)
    }

    /// 컬럼 진입 시 생성. `vpos_page_base` 초기값은 호출자가 첫 PageItem 에서 산출.
    pub(crate) fn new(
        dpi: f64,
        col_area_y: f64,
        col_area_height: f64,
        col_anchor_y: f64,
        vpos_page_base: Option<i32>,
        skip_spacing_before_prededuct: bool,
        allow_vpos_rewind: bool,
        allow_start_height_backtrack: bool,
        suppress_large_forward_jump: bool,
    ) -> Self {
        HeightCursor {
            dpi,
            col_area_y,
            col_area_height,
            col_anchor_y,
            vpos_page_base,
            vpos_lazy_base: None,
            stored_column_origin: vpos_page_base.map(|base| (base, col_anchor_y)),
            opening_table_end_is_short: false,
            moved_column_origin: None,
            below_carried_picture: None,
            column_continues_table: false,
            prev_layout_para: None,
            prev_item_was_partial_table: false,
            skip_spacing_before_prededuct,
            allow_vpos_rewind,
            allow_start_height_backtrack,
            suppress_large_forward_jump,
            suppress_hwpx_stale_forward: false,
            rejected_stored_forward_origin: None,
            rebased_after_unstored_forward: false,
            stored_equation_reflow: false,
            prev_reissued_equation_rows: false,
            uniform_filler_ladder: false,
            endnote_between_notes_hu: 0,
            prev_item_content_bottom_y: None,
            prev_item_flow_line_bottom_y: None,
            owned_origin: None,
            last_compacted_endnote_title_gap: false,
            min_flow_floor: f64::MIN,
            stored_boundary_spacing_before: 0.0,
            trimmed_prev_spacing_before_px: 0.0,
            session_edited: false,
            curr_item_is_table_fragment: false,
            endnote_note_first_paras: Default::default(),
            endnote_tail_leading_hu: Default::default(),
            seed_lazy_base_from_next_stored: false,
            synthetic_forward_rejected_hu: 0,
            accepted_forward: None,
        }
    }

    /// 유효한 저장 글줄을 실제로 수용한 원점에서 뒤 사다리를 재시작한다.
    /// 줄간격을 이미 소비한 흐름을 lazy 역산으로 다시 전진시키지 않는다.
    pub(crate) fn seed_stored_flow_origin(&mut self, vertical_pos: i32, line_origin: f64) {
        let base =
            vertical_pos - crate::renderer::px_to_hwpunit(line_origin - self.col_area_y, self.dpi);
        self.vpos_page_base = None;
        self.vpos_lazy_base = Some(base);
        self.stored_column_origin = Some((base, self.col_area_y));
    }

    /// 완전 개체 프레임이 확정한 뒤 저장 줄을 현재 좌표축에 연결한다.
    /// 원본·정규화 줄 좌표는 각 입력의 값으로 변환하되 같은 실제 종료량을
    /// 소비한다. 이전 호스트의 줄간격이나 lazy 역산을 이 경계에 반복하지 않는다.
    ///
    /// 반환값은 연결한 문단의 시작 y 다. 상자 아래끝은 첫 줄 원점이므로 문단 시작은
    /// 그 앞 간격만큼 위다 — 문단 배치가 앞 간격을 더해 첫 줄이 저장 기준(base)과 같은
    /// 자리에 놓인다([#8997] 1490000-201400162 s2 pi106: 앞 간격 2500HU, 저장 줄 9916
    /// = 상자 높이).
    pub(crate) fn bind_stored_frame_successor(
        &mut self,
        y_offset: f64,
        item_para: usize,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        placements: &std::collections::HashMap<
            (usize, usize),
            super::float_placement::ParagraphFloatPlacement,
        >,
    ) -> Option<f64> {
        if self.session_edited
            || self.uniform_filler_ladder
            || !self.dpi.is_finite()
            || self.dpi <= 0.0
        {
            return None;
        }
        let para = paragraphs.get(item_para)?;
        let line = para.line_segs.first()?;
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
        {
            return None;
        }
        let spacing_before = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before);
        if !spacing_before.is_finite() || spacing_before < 0.0 {
            return None;
        }
        let unit = self.dpi / 7200.0;
        let origin = placements.iter().find_map(|(&(owner, _), placement)| {
            let origin = placement.stored_successor_line_origin?;
            (stored_frame_successor(owner, item_para, paragraphs, origin, self.dpi)
                && placement.flow == super::float_placement::ParagraphFloatFlow::NextLine
                && origin.is_finite()
                && (origin - placement.occupied_bottom).abs() <= unit
                && (y_offset - self.col_area_y - origin).abs() <= unit)
                .then_some(origin)
        });
        let origin = origin?;
        let base = line.vertical_pos - (origin * 7200.0 / self.dpi).round() as i32;
        self.col_anchor_y = self.col_area_y;
        self.vpos_page_base = Some(base);
        self.vpos_lazy_base = None;
        self.stored_column_origin = Some((base, self.col_area_y));
        self.stored_boundary_spacing_before = spacing_before;
        Some(y_offset - spacing_before)
    }

    /// 후속 원본 줄이 확인한 재조판 소비 끝을 같은 단의 저장 축으로 잇는다.
    /// 논리 문단 시작과 앞 간격 뒤 글줄 원점을 혼동해 새 base를 만들지 않는다.
    pub(crate) fn bind_computed_paragraph_successor(
        &mut self,
        y_offset: f64,
        item_para: usize,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        origins: &std::collections::HashMap<usize, super::pagination::ParagraphOrigin>,
    ) -> bool {
        if self.session_edited
            || self.uniform_filler_ladder
            || self.curr_item_is_table_fragment
            || self.prev_item_was_partial_table
        {
            return false;
        }
        let Some(previous) = self.prev_layout_para else {
            return false;
        };
        if previous.checked_add(1) != Some(item_para) {
            return false;
        }
        let Some(origin) = origins.get(&previous) else {
            return false;
        };
        let Some(para) = paragraphs.get(item_para) else {
            return false;
        };
        let Some(line) = para.line_segs.first() else {
            return false;
        };
        let Some(style) = styles.para_styles.get(para.para_shape_id as usize) else {
            return false;
        };
        let source = para
            .source_line_seg_vertical_pos
            .as_ref()
            .and_then(|positions| positions.first())
            .copied()
            .unwrap_or(line.vertical_pos);
        let unit = self.dpi / 7200.0;
        let flow_end_y = self.col_area_y + origin.flow_end;
        let source_y = self.col_area_y + hwpunit_to_px(source, self.dpi);
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
            || !unit.is_finite()
            || unit <= 0.0
            || !y_offset.is_finite()
            || !flow_end_y.is_finite()
            || origin.paragraph_index != previous
            || !style.spacing_before.is_finite()
            || style.spacing_before < 0.0
            || (y_offset - flow_end_y).abs() > unit
            || (source_y - flow_end_y - style.spacing_before).abs() > unit
            || line.vertical_pos.checked_sub(source) != Some(origin.source_vpos_base)
        {
            return false;
        }
        self.vpos_page_base = Some(origin.source_vpos_base);
        self.vpos_lazy_base = None;
        self.col_anchor_y = self.col_area_y;
        self.stored_column_origin = Some((origin.source_vpos_base, self.col_area_y));
        self.stored_boundary_spacing_before = style.spacing_before;
        true
    }

    /// 항목 배치 직전, vpos 기반 y_offset 보정을 적용한다.
    ///
    /// 렌더러 `build_single_column` 의 inter-item VPOS_CORR 블록과 동작 동일.
    /// 보정이 적용되면 보정된 y, 아니면 입력 `y_offset` 을 그대로 반환한다.
    /// `vpos_lazy_base` 는 지연 산출 시 갱신된다.
    ///
    /// 호출자는 `!shape_jumped && !prev_tac_seg_applied` 가드 안에서 호출한다.
    pub(crate) fn vpos_adjust(
        &mut self,
        y_offset: f64,
        item_para: usize,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
    ) -> f64 {
        // [#8845] 앞 문단의 줄이 저장되지 않은(파서가 계산한) 줄이면, 이 문단에서 다시 세운
        // 기준은 저장 당시 글이 아닌 현재 흐름에 맞춘 것이다. 기준이 바뀌었다면 그 사이의
        // 저장 간격은 옛 글의 몫이고, 단 첫 표가 세운 옛 기준(`stored_table_column_base`)도
        // 더는 이 사다리를 대표하지 않는다. 어느 갈래가 기준을 다시 세웠는지와 무관하게
        // 한 곳에서 기록한다.
        let unstored_prev = self
            .prev_layout_para
            .filter(|prev| *prev != item_para)
            .and_then(|prev| paragraphs.get(prev))
            .and_then(|prev| prev.line_segs.last())
            .is_some_and(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            });
        let base_before = self.vpos_page_base.or(self.vpos_lazy_base);
        let result = self.vpos_adjust_inner(y_offset, item_para, paragraphs, styles);
        if unstored_prev && self.vpos_page_base.or(self.vpos_lazy_base) != base_before {
            self.rebased_after_unstored_forward = true;
        }
        result
    }

    /// 편집으로 옮긴 빈 문단이 글줄을 자기 그림 위에 두면 다음 문단의 첫 줄은 문단 위 간격 없이 그림 바로
    /// 아래에 저장된다. 그 줄이 흐름의 끝과 같은 자리이면 문단 시작을 위 간격만큼 올려 돌려준다.
    fn first_line_below_own_picture(
        &self,
        y_offset: f64,
        item_para: usize,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let (origin, anchor) = self.moved_column_origin?;
        let host = paragraphs.get(item_para.checked_sub(1)?)?;
        let para = paragraphs.get(item_para)?;
        if !host.stored_flow_shifted
            || !para.stored_flow_shifted
            || !matches!(host.controls.as_slice(), [Control::Picture(picture)]
                if crate::renderer::float_placement::is_para_topbottom_float(&picture.common))
        {
            return None;
        }
        let spacing_before = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before);
        let line = para.line_segs.first()?.vertical_pos;
        let line_top = anchor + hwpunit_to_px(line.saturating_sub(origin), self.dpi);
        (spacing_before > 0.0 && (line_top - y_offset).abs() <= 0.5)
            .then_some(line_top - spacing_before)
    }

    fn vpos_adjust_inner(
        &mut self,
        y_offset: f64,
        item_para: usize,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
    ) -> f64 {
        self.last_compacted_endnote_title_gap = false;
        self.stored_boundary_spacing_before = 0.0;
        self.rejected_stored_forward_origin = None;
        if let Some(owned) = self.owned_origin.take() {
            let origin = owned.y();
            // 측정과 배치가 확인한 점유 경계에는 임의 완충을 추가하지 않는다.
            // 뒤 문단도 이 실제 원점을 이어받도록 현재 저장 기준을 함께 연결한다.
            if let Some(first) = paragraphs.get(item_para).and_then(|p| p.line_segs.first()) {
                let spacing_before = paragraphs
                    .get(item_para)
                    .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                    .map_or(0.0, |s| s.spacing_before);
                let anchor = if self.vpos_page_base.is_some() {
                    self.col_anchor_y
                } else {
                    self.col_area_y
                };
                let base = first.vertical_pos
                    - crate::renderer::px_to_hwpunit(
                        owned.first_line_y(spacing_before) - anchor,
                        self.dpi,
                    );
                if self.vpos_page_base.is_some() {
                    self.vpos_page_base = Some(base);
                } else {
                    self.vpos_lazy_base = Some(base);
                }
                // 문단 배치는 반환값(문단 시작) 뒤에 앞 간격을 더한다. 줄 원점이면 그 앞
                // 간격만큼 앞에서 시작해야 첫 줄이 위 기준(base)과 같은 자리에 놓인다
                // ([#8997] 이월 표 뒤 재시작 문단 pi106: 앞 간격 2500HU, 저장 줄 = 상자 아래끝).
                return owned.first_line_y(spacing_before) - spacing_before;
            }
            return origin;
        }
        // [#5854] 통짜 합성 사다리는 조판 좌표가 아니다 — 스냅 근거로 쓰지 않는다.
        if self.uniform_filler_ladder {
            return y_offset;
        }
        // 넘어온 그림 바로 아래 첫 줄은 문단 위 간격 없이 시작한다. 배치가 그 간격을 다시 더하므로 미리 뺀다.
        if let Some((_, line_top)) = self
            .below_carried_picture
            .filter(|&(para, _)| para == item_para)
        {
            let spacing_before = paragraphs
                .get(item_para)
                .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                .map_or(0.0, |style| style.spacing_before);
            return line_top - spacing_before;
        }
        if let Some(start) =
            self.first_line_below_own_picture(y_offset, item_para, paragraphs, styles)
        {
            // 뒤 문단도 같은 기준에서 저장 위치로 놓는다.
            if let Some((origin, anchor)) = self.moved_column_origin {
                self.vpos_page_base = Some(origin);
                self.vpos_lazy_base = None;
                self.col_anchor_y = anchor;
            }
            return start;
        }
        let Some(prev_pi) = self.prev_layout_para else {
            // [#7702] #5820 확장 — 연속 줄이 합성이면 첫 저장 문단에서 기준을 세운다. 세우지
            // 않으면 다음 문단이 이 문단 끝에서 기준을 거꾸로 재는데, 그 역산식은 끝 줄간격·
            // 아래 간격을 트림한 조판 흐름을 전제해 그리기 흐름에서는 그만큼 아래로 밀린다
            // (HWP5-nopassword 15쪽 pi=215: 1168 HU = 15.6px). 조판은 같은 자리에서 앞 합성
            // 문단의 연속 사다리로 같은 기준을 얻는다.
            if self.seed_lazy_base_from_next_stored {
                if let Some(seg) = paragraphs
                    .get(item_para)
                    .and_then(|para| para.line_segs.first())
                    .filter(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    })
                {
                    self.seed_lazy_base_from_next_stored = false;
                    let delta_hu =
                        ((y_offset - self.col_area_y) / self.dpi * 7200.0).round() as i32;
                    let base = seg.vertical_pos - delta_hu;
                    if base >= 0 {
                        self.vpos_lazy_base = Some(base);
                    }
                }
            }
            return y_offset;
        };
        // 표시는 리셋 바로 뒤 한 문단에만 유효하다.
        self.seed_lazy_base_from_next_stored = false;
        if item_para == prev_pi {
            return y_offset;
        }
        // 같은 프레임에 이미 수용한 빈 줄 뒤의 저장 reset은 새 쪽이 아니다.
        // 원래 빈 줄을 단 원점으로 삼았다는 증거가 있을 때만, 뒤 저장 사다리를
        // 실제로 이어받은 원점에서 다시 시작한다. 측정과 paint가 같은 조회를 쓴다.
        if self.rebase_after_empty_prefix(y_offset, item_para, prev_pi, paragraphs) {
            return y_offset;
        }
        // 글앞으로/글뒤로/위아래 Shape·Picture 가 있는 문단: vpos 에 개체 높이 포함 → bypass
        // (#409, #1027 Stage B). 분할 표 직후 첫 문단도 sequential 신뢰 (#991).
        let Some(prev_para) = paragraphs.get(prev_pi) else {
            return y_offset;
        };
        let prev_has_overlay_shape = para_has_overlay_shape(prev_para);
        if prev_has_overlay_shape
            && !self.prev_item_was_partial_table
            && !self.session_edited
            && prev_pi.checked_add(1) == Some(item_para)
        {
            if let (Some((base, anchor)), Some(current)) =
                (self.stored_column_origin, paragraphs.get(item_para))
            {
                if stored_inline_tail_closes_before_successor(prev_para, current, styles, self.dpi)
                    .is_some()
                {
                    let last = prev_para.line_segs.last().unwrap();
                    let first = &current.line_segs[0];
                    let spacing_before = if self.skip_spacing_before_prededuct {
                        0.0
                    } else {
                        styles.para_styles[current.para_shape_id as usize].spacing_before
                    };
                    let line_top =
                        anchor + hwpunit_to_px(first.vertical_pos.saturating_sub(base), self.dpi);
                    let start = line_top - spacing_before;
                    if last.vertical_pos >= base
                        && start >= y_offset
                        && start >= self.col_area_y
                        && line_top + hwpunit_to_px(first.line_height, self.dpi)
                            <= self.col_area_y + self.col_area_height
                    {
                        // 장식의 페인트 항목이 활성 기준을 비워도, 이미 확정한
                        // 단의 원점과 두 저장 줄의 경계는 그대로 이어진다.
                        self.vpos_page_base = Some(base);
                        self.vpos_lazy_base = None;
                        self.col_anchor_y = anchor;
                        self.stored_boundary_spacing_before = spacing_before;
                        return start;
                    }
                }
            }
        }
        if prev_has_overlay_shape || self.prev_item_was_partial_table {
            // 분할 자리차지 표의 이어지는 조각 뒤 첫 문단은 저장 첫 줄이 조각 점유 끝(앞 간격을
            // 조각 안에서 소비한 자리)이다. 그 줄로 단의 사다리 기준을 세워, 빈 문단 뒤
            // trailing 줄간격 bridge 가 다음 문단을 한 줄간격 더 내리지 않게 한다.
            if self.prev_item_was_partial_table
                && self.vpos_page_base.is_none()
                && !self.session_edited
            {
                if let (Some(host), Some(para)) =
                    (paragraphs.get(prev_pi), paragraphs.get(item_para))
                {
                    let spacing_before = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before);
                    // 저장 첫 줄이 조각 점유 끝에 있는 문단 기준 표 host 는 문단 상단(저장 첫 줄 −
                    // 문단 위 간격)에서 시작한다. 표의 세로 오프셋이 그 상단에서 재진다.
                    if let Some(lift) =
                        crate::renderer::float_placement::split_successor_float_host_origin_lift(
                            para,
                            y_offset - self.col_area_y,
                            spacing_before,
                            self.dpi,
                        )
                    {
                        if let Some(first) = para.line_segs.first() {
                            self.vpos_lazy_base = Some(
                                first.vertical_pos
                                    - crate::renderer::px_to_hwpunit(
                                        y_offset - self.col_area_y,
                                        self.dpi,
                                    ),
                            );
                        }
                        return y_offset - lift;
                    }
                    if let (Some(first), Some(spacing)) = (
                        para.line_segs.first().filter(|seg| {
                            seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && !para.stored_text_partition_is_dirty()
                                && !para.cell_format_vpos_dirty
                        }),
                        crate::renderer::float_placement::split_float_successor_spacing_before(
                            host,
                            para,
                            self.col_area_y,
                            spacing_before,
                            y_offset,
                        )
                        .or_else(|| {
                            if !self.suppress_hwpx_stale_forward
                                || self.session_edited
                                || prev_pi + 1 != item_para
                            {
                                return None;
                            }
                            crate::renderer::float_placement::split_hwpx_blank_successor_spacing(
                                host,
                                para,
                                paragraphs.get(item_para + 1)?,
                                self.col_area_y,
                                (
                                    spacing_before,
                                    styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)?
                                        .spacing_after,
                                ),
                                y_offset,
                                self.dpi,
                            )
                        }),
                    ) {
                        let line_top = y_offset + spacing;
                        self.vpos_lazy_base = Some(
                            first.vertical_pos
                                - crate::renderer::px_to_hwpunit(
                                    line_top - self.col_area_y,
                                    self.dpi,
                                ),
                        );
                        // 문단 기준 개체의 원점은 문단 상단(저장 첫 줄 − 문단 위 간격)이다.
                        // 앞 간격을 조각 안에서 소비한 줄에 표가 걸리면 표의 세로 오프셋은 그
                        // 줄이 아니라 앞 간격만큼 위인 문단 상단에서 잰다([#8735] 2차 중간보고서
                        // pi826: 조각 끝 = 저장 줄 17616, 한/글 표 윗변 = 17616 − 1000 + 1089 + 283,
                        // pi1826: 같은 식으로 13048 − 1000 + 1668 + 283).
                        if crate::renderer::float_placement::para_relative_float_table_host(para) {
                            return line_top - spacing_before.max(0.0);
                        }
                    }
                }
            }
            return y_offset;
        }
        // A floating picture does not consume the host's text advance. The
        // saved successor can nevertheless certify that its line is below the
        // complete picture. Reconstructing a new lazy origin from that empty
        // host's cursor loses the original column frame (and lifts captions
        // into the picture). Pagination and paint retain the same source frame.
        if !self.session_edited {
            if let (Some((base, origin)), Some(current)) =
                (self.stored_column_origin, paragraphs.get(item_para))
            {
                let authored = |p: &Paragraph| {
                    !p.stored_text_partition_is_dirty()
                        && !p.cell_format_vpos_dirty
                        && p.source_line_seg_vertical_pos
                            .as_ref()
                            .is_none_or(|source| {
                                source
                                    .iter()
                                    .copied()
                                    .eq(p.line_segs.iter().map(|s| s.vertical_pos))
                            })
                        && p.line_segs.iter().all(|s| {
                            s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && s.line_height > 0
                        })
                };
                if let ([host], Some(next), [Control::Picture(picture)]) = (
                    prev_para.line_segs.as_slice(),
                    current.line_segs.first(),
                    prev_para.controls.as_slice(),
                ) {
                    let common = &picture.common;
                    let (_, height) = super::layout::picture_flow_frame_size_hu(picture);
                    let picture_end = i64::from(host.vertical_pos)
                        + i64::from(common.vertical_offset as i32)
                        + i64::from(height);
                    if !para_has_visible_text(prev_para)
                        && authored(prev_para)
                        && authored(current)
                        && host.segment_width == 0
                        && next.segment_width > 0
                        && !common.treat_as_char
                        && common.text_wrap == TextWrap::Square
                        && common.vert_rel_to == VertRelTo::Para
                        && common.vert_align == crate::model::shape::VertAlign::Top
                        && common.flow_with_text
                        && !common.allow_overlap
                        && height > 0
                        && host.vertical_pos >= base
                        && i64::from(next.vertical_pos) >= picture_end
                        && current.column_type == crate::model::paragraph::ColumnBreakType::None
                        && origin + hwpunit_to_px(next.vertical_pos - base, self.dpi)
                            <= self.col_area_y + self.col_area_height
                    {
                        self.vpos_page_base = Some(base);
                        self.vpos_lazy_base = None;
                        self.col_anchor_y = origin;
                    }
                }
            }
        }
        // An empty explicit page-break paragraph consumes its real line box,
        // but its zero stored cursor does not locate the successor's saved
        // coordinate frame. Establish that frame from the first text line's
        // accepted origin, including its paragraph-before band. This also
        // handles stored text coordinates which include the paper top margin.
        if self.suppress_hwpx_stale_forward
            && !self.session_edited
            && (matches!(
                prev_para.column_type,
                crate::model::paragraph::ColumnBreakType::Page
                    | crate::model::paragraph::ColumnBreakType::Column
            ) || matches!(prev_para.line_segs.as_slice(), [line] if line.line_height <= 0))
            && prev_para.text.trim().is_empty()
            && prev_para
                .controls
                .iter()
                .all(|control| matches!(control, Control::ColumnDef(_) | Control::Bookmark(_)))
            && !prev_para.stored_text_partition_is_dirty()
            && !prev_para.cell_format_vpos_dirty
        {
            if let ([previous], Some(current)) =
                (prev_para.line_segs.as_slice(), paragraphs.get(item_para))
            {
                if let Some(first) = current.line_segs.first() {
                    let previous_style = styles.para_styles.get(prev_para.para_shape_id as usize);
                    let font_size = prev_para
                        .char_shape_id_at(0)
                        .and_then(|id| styles.char_styles.get(id as usize))
                        .map_or(0.0, |style| style.font_size);
                    let (previous_height, previous_spacing) =
                        crate::renderer::corrected_line_metrics(
                            hwpunit_to_px(previous.line_height, self.dpi),
                            hwpunit_to_px(previous.line_spacing, self.dpi),
                            font_size,
                            previous_style
                                .map_or(crate::model::style::LineSpacingType::Percent, |s| {
                                    s.line_spacing_type
                                }),
                            previous_style.map_or(160.0, |s| s.line_spacing),
                        );
                    let previous_advance = previous_height
                        + previous_spacing
                        + previous_style.map_or(0.0, |s| s.spacing_before + s.spacing_after);
                    if previous.vertical_pos == 0
                        && previous_height > 0.0
                        && previous.line_spacing >= 0
                        && previous.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && first.vertical_pos > 0
                        && first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && current.controls.is_empty()
                        && para_has_visible_text(current)
                        && !current.stored_text_partition_is_dirty()
                        && !current.cell_format_vpos_dirty
                        && current
                            .source_line_seg_vertical_pos
                            .as_ref()
                            .is_none_or(|source| source.first() == Some(&first.vertical_pos))
                        && y_offset >= self.col_area_y
                        && (prev_para
                            .controls
                            .iter()
                            .any(|control| matches!(control, Control::ColumnDef(_)))
                            || (y_offset - self.col_area_y - previous_advance).abs()
                                <= self.dpi / 7200.0)
                    {
                        let before = styles
                            .para_styles
                            .get(current.para_shape_id as usize)
                            .map_or(0.0, |s| s.spacing_before);
                        self.vpos_page_base = Some(
                            first.vertical_pos
                                - crate::renderer::px_to_hwpunit(
                                    y_offset + before - self.col_area_y,
                                    self.dpi,
                                ),
                        );
                        self.vpos_lazy_base = None;
                        return y_offset;
                    }
                }
            }
        }
        // 이월 첫 줄의 이전 축과 후속 본문의 새 축을 같은 저장 간격 등식으로 잇는다.
        // 현재 커서도 그 첫 줄의 실제 전진량과 같아야 새 쪽의 경계다.
        if !self.session_edited && !self.allow_vpos_rewind && !self.allow_start_height_backtrack {
            if let Some(current) = paragraphs.get(item_para) {
                if let Some(before) = super::layout::stored_carried_first_line_margin(
                    prev_para,
                    Some(current),
                    styles,
                    self.dpi,
                    self.col_area_height,
                ) {
                    let previous_row = &prev_para.line_segs[0];
                    let after = styles
                        .para_styles
                        .get(prev_para.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_after);
                    let consumed = before
                        + hwpunit_to_px(
                            previous_row
                                .line_height
                                .saturating_add(previous_row.line_spacing),
                            self.dpi,
                        )
                        + after;
                    if (y_offset - self.col_area_y - consumed).abs() <= self.dpi / 7200.0 {
                        let first = &current.line_segs[0];
                        let source = current
                            .source_line_seg_vertical_pos
                            .as_ref()
                            .and_then(|positions| positions.first())
                            .copied()
                            .unwrap_or(first.vertical_pos);
                        let before = styles
                            .para_styles
                            .get(current.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before);
                        let base = first.vertical_pos.saturating_sub(source);
                        self.vpos_page_base = Some(base);
                        self.vpos_lazy_base = None;
                        self.col_anchor_y = self.col_area_y;
                        self.stored_column_origin = Some((base, self.col_area_y));
                        self.stored_boundary_spacing_before = before;
                        return self.col_area_y + hwpunit_to_px(source, self.dpi) - before;
                    }
                }
            }
        }
        // 수식 부분 재조판으로 바뀐 높이를 연속된 옛 저장 사다리가 복원하지 않게 한다.
        // 단/쪽 리셋이나 실제 저장 gap은 아래 기존 경로가 소유한다.
        if !self.session_edited
            && (((self.suppress_hwpx_stale_forward || self.stored_equation_reflow)
                && self.prev_reissued_equation_rows)
                || (self.suppress_hwpx_stale_forward
                    && crate::renderer::composer::uses_remeasured_equation_frame(prev_para)))
        {
            if let Some((previous, current)) = prev_para.line_segs.last().zip(
                paragraphs
                    .get(item_para)
                    .and_then(|para| para.line_segs.first()),
            ) {
                let previous_end = previous
                    .vertical_pos
                    .saturating_add(previous.line_height)
                    .saturating_add(previous.line_spacing);
                if current.vertical_pos > previous.vertical_pos
                    && current.vertical_pos == previous_end
                {
                    let anchor = if self.vpos_page_base.is_some() {
                        self.col_anchor_y
                    } else {
                        self.col_area_y
                    };
                    let base = current.vertical_pos
                        - crate::renderer::px_to_hwpunit(y_offset - anchor, self.dpi);
                    if self.vpos_page_base.is_some() {
                        self.vpos_page_base = Some(base);
                    } else {
                        self.vpos_lazy_base = Some(base);
                    }
                    return y_offset;
                }
            }
        }
        // 재조판한 일반 본문은 이미 소비한 실제 줄 끝에서 이어진다.
        // 합성 vpos에는 문단 앞 간격이나 이전 재조판의 높이가 반영되지 않을 수
        // 있으므로 저장 절대 원점처럼 다시 적용하지 않는다. 그 뒤의 저장 빈 줄도
        // 자체 줄 높이·간격만 소비하며, 옛 절대 위치를 빈 공간으로 추가하지 않는다.
        // 필드·링크 표식은 글줄에 상자를 더하지 않으므로 표식만 든 문단도 일반 본문이다.
        if let Some(para) = paragraphs
            .get(item_para)
            .filter(|para| crate::renderer::cell_paragraph_has_only_text_metadata(para))
        {
            if crate::renderer::para_has_no_stored_line_segs(para) {
                return y_offset;
            }
            if para.text.is_empty()
                && prev_para.controls.is_empty()
                && crate::renderer::para_has_no_stored_line_segs(prev_para)
            {
                if let Some(seg) = para.line_segs.first() {
                    // 앞 본문은 새 줄 수를 소비했다. 저장 vpos는 빈 줄 상자의
                    // 시작이며, 호출자가 이 뒤에 소비하는 문단 앞 간격도 포함한다.
                    // 간격 적용 전의 y에 연결하면 뒤 저장 줄이 그 간격만큼 되감긴다.
                    let spacing_before = crate::renderer::hwp3_variant_flow_spacing_before(
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before),
                        self.skip_spacing_before_prededuct,
                    );
                    let anchor = if self.vpos_page_base.is_some() {
                        self.col_anchor_y
                    } else {
                        self.col_area_y
                    };
                    let base = seg.vertical_pos
                        - crate::renderer::px_to_hwpunit(
                            y_offset + spacing_before - anchor,
                            self.dpi,
                        );
                    if self.vpos_page_base.is_some() {
                        self.vpos_page_base = Some(base);
                    } else {
                        self.vpos_lazy_base = Some(base);
                    }
                }
                return y_offset;
            }
        }
        // Task #332 Stage 5: width 검증을 가드 조건으로 약화, 마지막 유효 segment 사용.
        let prev_seg = prev_para
            .line_segs
            .iter()
            .rev()
            .find(|ls| ls.segment_width > 0)
            .or_else(|| prev_para.line_segs.last());
        let Some(seg) = prev_seg else {
            return y_offset;
        };
        // [Task #1811] 합성 seg(원본 linesegarray 부재 — reflow/컨버터 생성,
        // TAG_IMPLEMENTATION_PROPERTY)는 저장 증거가 아니다. **전방(forward)** 보정
        // 근거로 쓰면 구세션 저장 flow 위치로 과대 전진해(+9.6px) 후속 분할 표 예산이
        // 부족해진다 (saved_bounds_cumulative_page_break p4 컷 [2]→[3] 결손).
        // 단, 되감기는 허용한다(sequential 이 앞서 나갔을 때의 재동기화). 판정은 최종
        // result 산출 후 방향으로 한다 (함수 끝 합성 전방 차단).
        let synthetic_prev_seg =
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
        // 저장 줄 없는 직선 띠의 앵커·충돌 전진은 공통 재조판 결과가 소유한다.
        // 그 전진을 반영하기 전의 합성 vpos로 되감으면, 뒤 띠마다 앞에서 확보한
        // 공간이 사라진다. 실제 저장 사다리의 재동기화 계약은 그대로 둔다.
        if synthetic_prev_seg
            && paragraphs.get(item_para).is_some_and(|current| {
                super::reflow_float_host_line::hwp_topbottom_band_host_metrics(
                    current,
                    styles,
                    styles.para_styles.get(current.para_shape_id as usize),
                    self.dpi,
                )
                .is_some()
            })
        {
            return y_offset;
        }
        // 분할 표 뒤 빈 줄의 저장 위치는 이전 본문 프레임 밖에 남을 수 있다.
        // 그 줄의 높이·간격은 이미 소비했으므로, 다음 본문이 원래 프레임 안으로
        // 돌아오면 옛 빈 줄 위치로 지연 기준을 역산하지 않는다. 현재 원본 위치와
        // 누적 위치의 차이로 같은 프레임을 예약·배치 커서에 함께 확정한다.
        let returned_body_origin = (|| {
            let current = paragraphs.get(item_para)?;
            let first = current.line_segs.first()?;
            let previous_source = prev_para
                .source_line_seg_vertical_pos
                .as_ref()
                .and_then(|positions| positions.last())
                .copied()
                .unwrap_or(seg.vertical_pos);
            let current_source = current
                .source_line_seg_vertical_pos
                .as_ref()
                .and_then(|positions| positions.first())
                .copied()
                .unwrap_or(first.vertical_pos);
            let body_height = crate::renderer::px_to_hwpunit(self.col_area_height, self.dpi);
            let spacing_before = if self.skip_spacing_before_prededuct {
                0.0
            } else {
                styles
                    .para_styles
                    .get(current.para_shape_id as usize)?
                    .spacing_before
            };
            let body_y = self.col_area_y + hwpunit_to_px(current_source, self.dpi);
            let valid = !self.session_edited
                && !self.allow_vpos_rewind
                && !self.allow_start_height_backtrack
                && !self.suppress_large_forward_jump
                && !synthetic_prev_seg
                && !prev_para.stored_text_partition_dirty
                && !current.stored_text_partition_dirty
                && prev_para.controls.is_empty()
                && prev_para.text.trim().is_empty()
                && prev_para.line_segs.len() == 1
                && seg.line_height > 0
                && current.controls.is_empty()
                && !current.text.trim().is_empty()
                && current.column_type == crate::model::paragraph::ColumnBreakType::None
                && current.line_segs.iter().all(|line| {
                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && line.line_height > 0
                })
                && previous_source > body_height
                && current_source > first.line_height
                && current_source < previous_source
                && current_source.saturating_add(first.line_height) <= body_height
                // 원본 위치가 이미 소비한 흐름을 침범하면 저장 원점으로 복구하지 않는다.
                && body_y - spacing_before >= y_offset;
            valid.then(|| {
                first
                    .vertical_pos
                    .checked_sub(current_source)
                    .map(|base| (base, body_y - spacing_before, spacing_before))
            })?
        })();
        if let Some((base, body_y, spacing_before)) = returned_body_origin {
            self.vpos_page_base = Some(base);
            self.vpos_lazy_base = None;
            self.col_anchor_y = self.col_area_y;
            self.stored_column_origin = Some((base, self.col_area_y));
            self.stored_boundary_spacing_before = spacing_before;
            return body_y;
        }
        if seg.vertical_pos == 0 && prev_pi > 0 {
            // 중간 문단의 로컬 0은 쪽 원점이 아니다. 다만 현재 저장 원점과
            // 한 줄의 실제 소비 범위가 같은 프레임을 확인하면 그 줄의
            // 후행 간격을 다음 원본 글줄에서 복원할 수 있다.
            let follows_stored_zero_origin = (|| {
                let current = paragraphs.get(item_para)?;
                // [#10447] 첫 줄이 자기 개체 아래로 밀린 문단의 원점.
                let own_band_origin =
                    crate::renderer::layout::stored_own_band_first_line_origin_hu(current);
                // 아직 원점을 세우지 않은 단에서는 vpos 0 인 앞 줄이 단 위끝에서 시작해
                // 지금 흐름이 그 줄 끝에 있다는 것이 원점 0 의 증거다. 아래 등식
                // (`y_offset` = 단 위끝 + 앞 줄 끝)이 그것을 확인한다.
                let (base, anchor) = self
                    .vpos_page_base
                    .map(|base| (base, self.col_anchor_y))
                    .or_else(|| self.vpos_lazy_base.map(|base| (base, self.col_area_y)))
                    .or_else(|| own_band_origin.map(|_| (0, self.col_area_y)))?;
                let first = current.line_segs.first()?;
                let previous_style = styles.para_styles.get(prev_para.para_shape_id as usize)?;
                let current_style = styles.para_styles.get(current.para_shape_id as usize)?;
                let ink_end = anchor + hwpunit_to_px(seg.line_height, self.dpi);
                // [#10447] 첫 줄이 자기 자리차지 개체 아래로 밀린 문단은 그 개체 상자를 뺀
                // 원점이 앞 줄의 끝과 맞닿는다(2006 동해명칭 보고서 문단 474: 65896 =
                // 앞 TAC 그림 줄 끝 33097 + 603 + 32196).
                let current_origin = own_band_origin.unwrap_or(first.vertical_pos);
                let stored_next = anchor + hwpunit_to_px(current_origin, self.dpi);
                // 글자처럼 취급한 개체만 가진 앞 줄은 그 개체를 줄 높이에 담는다.
                let previous_line_owns_controls =
                    prev_para.controls.iter().all(|control| match control {
                        Control::Picture(picture) => picture.common.treat_as_char,
                        Control::Shape(shape) => shape.common().treat_as_char,
                        _ => false,
                    });
                let previous_end =
                    hwpunit_to_px(seg.line_height.saturating_add(seg.line_spacing), self.dpi)
                        + previous_style.spacing_after
                        + current_style.spacing_before;
                Some(
                    base == 0
                        && !self.session_edited
                        && !synthetic_prev_seg
                        && prev_para.line_segs.len() == 1
                        && (prev_para.controls.is_empty()
                            || (own_band_origin.is_some() && previous_line_owns_controls))
                        && (current.controls.is_empty() || own_band_origin.is_some())
                        && current.column_type == crate::model::paragraph::ColumnBreakType::None
                        && first.tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                        && seg.line_height > 0
                        && previous_style.spacing_before.abs() < 0.1
                        && first.vertical_pos > 0
                        && (stored_next - anchor - previous_end).abs() < 0.1
                        && anchor + hwpunit_to_px(first.vertical_pos, self.dpi)
                            <= self.col_area_y + self.col_area_height
                        && y_offset + 0.1 >= ink_end
                        && y_offset <= stored_next - current_style.spacing_before + 0.1,
                )
            })()
            .unwrap_or(false);
            // 명시적 새 쪽의 절대 위치 Square 앵커는 중간 문단의 로컬 0이
            // 아니다. 쪽 원점이 이미 0으로 인증됐으면 옆 차선의 앵커 줄 뒤
            // 저장 줄도 그 축을 소비한다. 측정과 paint가 같은 판정을 쓴다.
            let follows_page_square_origin = self.vpos_page_base == Some(0)
                && matches!(prev_para.column_type,
                    crate::model::paragraph::ColumnBreakType::Page
                        | crate::model::paragraph::ColumnBreakType::Column)
                && !synthetic_prev_seg
                && !prev_para.stored_text_partition_is_dirty()
                && !prev_para.cell_format_vpos_dirty
                && prev_para.controls.iter().any(|control| {
                    matches!(control, Control::Table(table)
                        if (!table.common.treat_as_char
                            && table.common.text_wrap == TextWrap::Square
                            && matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper))
                            // [#10548] 쪽 기준 자리차지 표가 앵커 줄과 다음 저장 줄 사이를
                            // 밀지 않았으면 그 줄 뒤 저장 줄도 같은 쪽 원점 축이다.
                            || crate::renderer::float_placement::stored_page_topbottom_table_keeps_ladder(
                                prev_para,
                                table,
                                paragraphs.get(item_para),
                            ))
                })
                && paragraphs.get(item_para).is_some_and(|current| {
                    current.column_type == crate::model::paragraph::ColumnBreakType::None
                        && !current.stored_text_partition_is_dirty()
                        && !current.cell_format_vpos_dirty
                        && current.line_segs.first().is_some_and(|first| {
                            first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && first.line_height > 0
                                && first.vertical_pos > 0
                                && self.col_anchor_y + hwpunit_to_px(first.vertical_pos, self.dpi)
                                    <= self.col_area_y + self.col_area_height
                        })
                });
            if !follows_stored_zero_origin && !follows_page_square_origin {
                return y_offset;
            }
        }
        let prev_vpos_end = seg
            .vertical_pos
            .saturating_add(seg.line_height)
            .saturating_add(seg.line_spacing);
        let curr_first_vpos = paragraphs
            .get(item_para)
            .and_then(|p| p.line_segs.first())
            .map(|ls| ls.vertical_pos);
        // 앞 문단의 저장 좌표가 이 단 높이 밖이면 그 줄은 앞 쪽 좌표계에 남은 값이다
        // (분할 표 뒤 빈 문단이 표 시작 쪽의 vpos 를 갖는 경우). 되감긴 현재 문단의
        // 기준을 그 값에서 역산하지 않고 순차 흐름을 따른다(1480000 44쪽: pi=264
        // vpos 72003 > 단 높이 71153HU, pi=265 를 trailing 간격만큼 더 내리지 않는다).
        let col_height_hu = (self.col_area_height * 7200.0 / self.dpi).round() as i32;
        if !self.session_edited
            && prev_para.controls.is_empty()
            && !para_has_visible_text(prev_para)
            && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.vertical_pos > col_height_hu
            && curr_first_vpos.is_some_and(|curr| curr < seg.vertical_pos)
        {
            return y_offset;
        }
        if self.stored_column_origin.is_some_and(|(base, _)| {
            paragraphs
                .get(item_para)
                .and_then(|para| para.line_segs.first())
                .is_some_and(|first| {
                    first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && first.vertical_pos < base
                })
        }) {
            // This owner starts a new source axis inside the accepted physical
            // column. The preceding axis must not restore a stale tail here.
            self.vpos_page_base = None;
            self.vpos_lazy_base = None;
            self.stored_column_origin = None;
            return y_offset;
        }
        // 합성 줄 뒤의 수용 위치가 원본 첫 줄과 이미 일치하면, 재구성 vpos를
        // 옛 단 축으로 읽어 되당기지 않는다. 측정과 배치는 같은 기준을 이어받는다.
        if synthetic_prev_seg && !self.session_edited && !self.skip_spacing_before_prededuct {
            if let Some(base) = paragraphs.get(item_para).and_then(|current| {
                origin::source_aligned_rebuilt_base(
                    prev_para,
                    current,
                    styles,
                    self.stored_column_origin?,
                    y_offset,
                    self.dpi,
                )
            }) {
                if self.vpos_page_base.is_some() {
                    self.vpos_page_base = Some(base);
                } else {
                    self.vpos_lazy_base = Some(base);
                }
                return y_offset;
            }
        }
        // 저장 줄이 없는 글자취급 그림의 합성 시작이 앞 저장 글줄 끝과 같으면
        // 그 합성 좌표에는 그림 문단의 위 간격이 아직 담겨 있지 않다.
        // 이 경우 간격을 미리 빼면 실제 배치가 더하는 같은 간격과 상쇄된다.
        let inline_host_without_stored_anchor = !synthetic_prev_seg
            && curr_first_vpos.is_none_or(|origin| origin == prev_vpos_end)
            && paragraphs.get(item_para).is_some_and(|para| {
                para.line_segs.first().is_none_or(|line| {
                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                }) && !para.controls.is_empty()
                    && para.controls.iter().all(|control| {
                        matches!(control, Control::Picture(picture) if picture.common.treat_as_char)
                    })
            });
        let prev_has_text = prev_para
            .text
            .chars()
            .any(|c| c > '\u{001F}' && c != '\u{FFFC}');
        let prev_is_empty_float_table_host = !prev_has_text
            && prev_para.controls.iter().any(|c| {
                matches!(c, Control::Table(t)
                    if !t.common.treat_as_char
                        && matches!(t.common.text_wrap, TextWrap::TopAndBottom))
            });
        let stored_gap_exists = matches!(curr_first_vpos, Some(v) if v > prev_vpos_end);
        // 쪽 기준과 지연 기준이 같은 저장 경계를 먼저 생산한다.
        if prev_is_empty_float_table_host && stored_gap_exists {
            // 표가 이미 소비한 끝과 원본 글줄 시작이 같으면 이 글줄의
            // 위 간격은 저장 시작에 포함돼 있다. 뒤의 연속 저장 사다리도
            // 확인하여 실제 배치가 다시 더하는 간격을 한 번만 소비한다.
            let stored_margin_origin = paragraphs.get(item_para).and_then(|para| {
                let first = para.line_segs.first()?;
                let last = para.line_segs.last()?;
                let next = paragraphs.get(item_para + 1)?;
                let next_first = next.line_segs.first()?;
                let style = styles.para_styles.get(para.para_shape_id as usize)?;
                let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
                let (base, anchor) = self
                    .vpos_page_base
                    .map(|base| (base, self.col_anchor_y))
                    .or_else(|| self.vpos_lazy_base.map(|base| (base, self.col_area_y)))
                    .unwrap_or((0, self.col_area_y));
                let stored_start_y = anchor + hwpunit_to_px(first.vertical_pos - base, self.dpi);
                let stored_step = hwpunit_to_px(
                    next_first.vertical_pos
                        - last.vertical_pos
                        - last.line_height
                        - last.line_spacing,
                    self.dpi,
                );
                (!self.session_edited
                    && !self.skip_spacing_before_prededuct
                    && !synthetic_prev_seg
                    && para.controls.is_empty()
                    && next.controls.is_empty()
                    && next.column_type == crate::model::paragraph::ColumnBreakType::None
                    && [first, last, next_first].iter().all(|line| {
                        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                    })
                    && style.spacing_before > 0.0
                    && y_offset - style.spacing_before >= self.col_area_y
                    && stored_start_y <= self.col_area_y + self.col_area_height
                    && (stored_start_y - y_offset).abs() < 0.1
                    && (stored_step - style.spacing_after - next_style.spacing_before).abs() < 0.1)
                    .then_some(style.spacing_before)
            });
            if let Some(spacing_before) = stored_margin_origin {
                if self.vpos_page_base.is_none() && self.vpos_lazy_base.is_none() {
                    self.vpos_lazy_base = Some(0);
                }
                self.stored_boundary_spacing_before = spacing_before;
                return y_offset - spacing_before;
            }
        }
        // [Task #412] page_base / lazy_base 경로 분리.
        let (base, is_page_path) = if let Some(b) = self.vpos_page_base {
            (b, true)
        } else if let Some(b) = self.vpos_lazy_base {
            (b, false)
        } else {
            // [Task #1022 v2] trailing-ls 보정의 조건부 복원 (upstream stream/devel 정합).
            // 컬럼이 vpos 0 에서 시작해 sequential 이 IR 을 정확히 추적(drift 0)하면
            // +trailing_ls 는 over-correction(lazy_base 음수 → 표 overflow, exam_kor p5).
            // 그러나 컬럼이 vpos 0 이 아닌 곳에서 시작(상단 박스/도형 뒤 본문, footnote-01 p1)
            // 하면 trailing_ls bridge 가 필요. 게이트: 보정 lazy_base ≥ 0 이면 보정 적용.
            // [Task #1049] 직전이 실텍스트 본문 문단이고 vpos 가 연속
            // (curr_first_vpos == prev_vpos_end)이면, 그 문단의 trailing 줄간격이 이미
            // 연속 vpos 흐름·sequential y 에 포함되어 있으므로 trailing-ls bridge 를 끈다
            // (인라인 TAC 리셋 직후 +trailing_ls 가 12.8px 과대 전진을 일으키는 회귀 차단).
            // - curr_first_vpos 가 prev_vpos_end 초과(gap: top-box 후 본문·footnote-01 p1)
            //   또는 미상이면 종전대로 bridge 적용(#1022 v2).
            // - 직전이 빈 문단이면 렌더러의 빈줄 높이 억제로 trailing_ls 가 sequential y 에
            //   반영되지 않을 수 있어 bridge 유지(복학원서 page1: 빈 문단 뒤 폼 표).
            // [#2243] 직전 문단이 **빈 앵커 자리차지(TopAndBottom, 비-TAC) 표 host** 면
            // prev_end→curr 저장 vpos 갭은 표의 흐름 공간 인코딩이다. sequential y 는
            // 표 소비를 이미 포함하므로 lazy 역산이 이 갭을 재가산하면 표 높이만큼
            // 이중 계상된다 (36382819 pi=31: lazy_base 역산 +12971HU → 페이지3
            // +184.9px → 4쪽 sliver, 한글 3쪽). 보정 없이 sequential 을 신뢰한다.
            // page_base 경로(절대 좌표)는 정상 동작하므로 lazy 역산 한정.
            // 전방 재가산 형상(저장 갭 존재 = curr_v0 > prev_end)만 차단 — 갭이
            // 없으면 정상 lazy 역산을 유지해 sequential 과대의 역방향 보정을
            // 살린다 (156631374: 무차별 차단 시 1→2쪽 회귀).
            if prev_is_empty_float_table_host && stored_gap_exists {
                return y_offset;
            }
            // [Issue #1898] 직전 문단이 "실텍스트 + 인라인(tac) 그림 호스트" 이면, 저장
            // vpos gap 이 현재 문단 spacing_before 이하일 때 연속으로 본다. 이 gap 은 sb
            // 인코딩이며 sb 는 vpos_corrected_end_y 가 별도로 사전 차감하므로 이미 계상된
            // 정상 전진이다. tac 그림 PageItem 이 vpos base 를 리셋한 직후 이 gap 을
            // 불연속으로 오판해 +trailing_ls bridge 를 더하면 그림 문단 뒤 줄 전진이
            // gap 1회분(+11.7px) 과대해진다 (36388711 p9 참고자료: 렌더 44.8px vs
            // layout/한컴 33.1px — 기전 1). 시그니처를 tac 그림 텍스트 호스트 직후로
            // 한정해 일반 lazy 재역산의 bridge 는 종전 유지 (rowbreak-problem-pages
            // 쪽나눔 무회귀). HWP3-origin 변환본(sb 사전 차감 생략 경로)도 종전 유지.
            let prev_has_tac_picture = prev_para
                .controls
                .iter()
                .any(|c| matches!(c, Control::Picture(p) if p.common.treat_as_char));
            let prev_is_tac_picture_text_host = prev_has_text && prev_has_tac_picture;
            let prev_is_tac_picture_only =
                prev_has_tac_picture && para_is_treat_as_char_picture_only(prev_para);
            // 재구성 전의 두 저장 글줄이 같은 본문 프레임 안에 있고 경계
            // 차이가 현재 문단 위 간격과 정확히 같으면, 앞줄 trailing 은 이미
            // 순차 커서에 소비됐다. 재구성한 누적 vpos만으로 판단하지 않는다.
            let curr_is_plain_stored = self.suppress_hwpx_stale_forward
                && !self.session_edited
                && !synthetic_prev_seg
                && prev_para.controls.is_empty()
                && paragraphs.get(item_para).is_some_and(|para| {
                    para.controls.is_empty()
                        && para.line_segs.first().is_some_and(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                        && prev_para
                            .source_line_seg_vertical_pos
                            .as_ref()
                            .and_then(|positions| positions.last())
                            .zip(
                                para.source_line_seg_vertical_pos
                                    .as_ref()
                                    .and_then(|positions| positions.first()),
                            )
                            .is_some_and(|(prev_source, curr_source)| {
                                let prev_end = prev_source
                                    .saturating_add(seg.line_height)
                                    .saturating_add(seg.line_spacing);
                                let before = styles
                                    .para_styles
                                    .get(para.para_shape_id as usize)
                                    .map(|ps| {
                                        (ps.spacing_before * 7200.0 / self.dpi).round() as i32
                                    })
                                    .unwrap_or(0);
                                let body_hu =
                                    (self.col_area_height * 7200.0 / self.dpi).round() as i32;
                                before > 0
                                    && prev_end > 0
                                    && *curr_source <= body_hu
                                    && *curr_source == prev_end.saturating_add(before)
                            })
                });
            let curr_sb_hu = if self.skip_spacing_before_prededuct
                || !(prev_is_tac_picture_text_host
                    || prev_is_tac_picture_only
                    || curr_is_plain_stored)
            {
                0
            } else {
                paragraphs
                    .get(item_para)
                    .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                    .map(|ps| ((ps.spacing_before * 7200.0 / self.dpi).round() as i32).max(0))
                    .unwrap_or(0)
            };
            let vpos_continuous =
                matches!(curr_first_vpos, Some(v) if v <= prev_vpos_end + curr_sb_hu);
            // 저장 HWPX의 글자취급 그림만 든 문단도 그림 높이와 trailing
            // 줄간격을 순차 커서가 이미 소비한다. 다음 저장 시작이 그 끝 또는
            // 다음 문단 앞 간격까지 이어지면 같은 간격을 lazy 기준에 재가산하지 않는다.
            // 앞 간격은 아래 저장 원점 조회가 사전 차감하고 실제 문단 배치가 한 번 더한다.
            let picture_spent_trailing = self.suppress_hwpx_stale_forward
                && !synthetic_prev_seg
                && prev_is_tac_picture_only
                && matches!(curr_first_vpos,
                    Some(v) if v >= prev_vpos_end && v <= prev_vpos_end.saturating_add(curr_sb_hu));
            // 실제 직전 점유 끝과 순차 커서가 저장 줄간격만큼 떨어져 있으면
            // 그 간격은 이미 소비됐다. 빈 글줄도 공간을 소유하므로 텍스트 유무로
            // 이 소비를 부정하지 않는다. 비연속·합성 경로와 옮기지 않은 편집 문단은 기존 bridge를 쓴다.
            // 다음 문단의 앞 간격은 줄을 놓을 때 한 번 더하므로 저장 경계가 꼭 그만큼 벌어져도
            // 연속이다(문서 #851 26쪽: 7332 + 1050 + 860 + 앞 간격 200 = 9442).
            let before_hu = paragraphs
                .get(item_para)
                .filter(|para| {
                    !self.skip_spacing_before_prededuct
                        && !self.opening_table_end_is_short
                        && para.controls.is_empty()
                })
                .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                .map_or(0, |style| {
                    (style.spacing_before * 7200.0 / self.dpi).round() as i32
                })
                .max(0);
            // 편집으로 옮긴 글줄의 저장 위치는 앞 문단 끝에 이어 다시 적은 값이라, 앞 글줄이 새로 만든 것이어도
            // 같은 축에 있다.
            let moved_line = paragraphs
                .get(item_para)
                .is_some_and(|para| para.stored_flow_shifted);
            let rendered_spent_trailing = (moved_line
                || (!self.session_edited && !synthetic_prev_seg))
                && curr_first_vpos.is_some_and(|first| {
                    first == prev_vpos_end || first == prev_vpos_end.saturating_add(before_hu)
                })
                && paragraphs
                    .get(item_para)
                    .and_then(|p| p.line_segs.first())
                    .is_some_and(|s| {
                        s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    })
                // 이미 확정한 단 원점이 있으면 그 축과도 소비가 일치해야 한다.
                // 원점이 없는 표 뒤에서는 아래의 실제 줄 하단·순차 끝과 연속 저장
                // 줄이 상대 원점을 증명한다. 소비된 trailing을 다시 더해 역산하지 않는다.
                && self.stored_column_origin.is_none_or(|(base, anchor)| {
                    let expected = anchor + hwpunit_to_px(prev_vpos_end - base, self.dpi);
                    (y_offset - expected).abs() < 0.1
                })
                && self.prev_item_flow_line_bottom_y.is_some_and(|bottom| {
                    let gap = y_offset - bottom;
                    let stored_gap = hwpunit_to_px(seg.line_spacing.max(0), self.dpi);
                    stored_gap > 0.0 && (gap - stored_gap).abs() < 0.1
                });
            let trailing_ls_hu = if (vpos_continuous && prev_has_text)
                || picture_spent_trailing
                || rendered_spent_trailing
            {
                0
            } else {
                paragraphs
                    .get(prev_pi)
                    .and_then(|p| p.line_segs.last())
                    .map(|s| s.line_spacing.max(0))
                    .unwrap_or(0)
            };
            // [#6753] 역산 기준을 **트림 이전의 흐름 위치**로 맞춘다.
            //
            // `y_offset` 은 직전 문단이 `#2279 ①` 트림으로 `sb` 를 빼고 전진한 결과다.
            // 그대로 역산하면 그 `sb` 가 기준점에 실려 쪽 전체가 그만큼 위로 쏠린다
            // (`27469` 5쪽: 기준 2998 HU = 트림된 40.00px, 이후 모든 문단이
            // `px(vpos − 2998) − sb` 로 놓여 페인트보다 40px 위에서 적합 판정된다).
            //
            // 트림이 없었으면 `trimmed_prev_spacing_before_px == 0.0` 이라 종전과 같은 식이다.
            let untrimmed_y_offset = y_offset + self.trimmed_prev_spacing_before_px;
            let y_delta_hu =
                ((untrimmed_y_offset - self.col_area_y) / self.dpi * 7200.0).round() as i32;
            let lazy_base_corrected = prev_vpos_end - (y_delta_hu + trailing_ls_hu);
            // 수용한 단 원점 축에서 현재 흐름이 이 문단의 저장 첫 줄 위치와 이미
            // 일치하면, 앞 문단의 줄간격·아래 간격은 그 위치까지 모두 소비됐다.
            // 표 뒤에서 기준점만 비워진 경우 같은 축을 이어 쓰고, 소비한 간격을
            // 기준에서 다시 빼지 않는다. 비표시 컨트롤이 함께 있어도 같다. 글자 문단은
            // 실제 줄 하단이 간격 소비를 증언하므로 이 규칙을 쓰지 않는다(아래
            // rendered_spent_trailing 경로). 앞 문단의 아래 간격은
            // 저장 줄 끝과 다음 저장 시작 사이에 들어간다(36300012 3쪽 표 문단: 500HU).
            // 편집으로 앞 문단과 함께 옮긴 문단도 그 자리가 앞 문단 끝에 이은 값이라 같은 축이다.
            let moved_together = prev_para.stored_flow_shifted
                && item_para == prev_pi + 1
                && paragraphs
                    .get(item_para)
                    .is_some_and(|para| para.stored_flow_shifted);
            let accepted_axis_base = ((moved_together
                || (self.suppress_hwpx_stale_forward
                    && !self.session_edited
                    && para_has_treat_as_char_table(prev_para)))
                && !synthetic_prev_seg
                && !self.prev_item_was_partial_table
                && self.trimmed_prev_spacing_before_px.abs() < 0.1
                && !prev_para.stored_text_partition_is_dirty()
                && !prev_para.cell_format_vpos_dirty
                && paragraphs.get(item_para).is_some_and(|para| {
                    !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && para.line_segs.first().is_some_and(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                }))
            .then_some(curr_first_vpos)
            .flatten()
            .and_then(|start| {
                // 저장 위치에는 문단 위 간격이 들어 있고, 흐름은 그 간격을 아직 더하지 않았다.
                let spacing_before = paragraphs
                    .get(item_para)
                    .filter(|_| moved_together)
                    .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                    .map_or(0, |style| {
                        crate::renderer::px_to_hwpunit(style.spacing_before, self.dpi)
                    });
                let start = start - spacing_before;
                let gap = start - prev_vpos_end;
                let spacing_after = styles
                    .para_styles
                    .get(prev_para.para_shape_id as usize)
                    .map_or(0, |style| {
                        (style.spacing_after * 7200.0 / self.dpi).round() as i32
                    });
                // 단 첫 문단의 줄이 자기 그림 아래에 있으면 저장 기준과 옮긴 기준이 다르다.
                [
                    self.stored_column_origin,
                    self.moved_column_origin.filter(|_| moved_together),
                ]
                .into_iter()
                .flatten()
                .find_map(|(origin, anchor)| {
                    let flow_is_at = |vpos: i32| {
                        let expected = anchor + hwpunit_to_px(vpos - origin, self.dpi);
                        (y_offset - expected).abs() < 0.1
                    };
                    if (gap == 0 || (gap - spacing_after).abs() <= 1) && flow_is_at(start) {
                        Some(start - y_delta_hu)
                    } else if moved_together && gap > 0 && flow_is_at(prev_vpos_end) {
                        // 앞 문단의 글줄 아래에 표가 있으면 뒤 문단은 표 끝에 저장되고, 흐름은 아직 앞 문단
                        // 마지막 줄의 줄간격 끝에 있다. 이미 쓴 그 줄간격을 다시 빼지 않는다.
                        Some(prev_vpos_end - y_delta_hu)
                    } else {
                        None
                    }
                })
            });
            // 앞 쪽에서 이어진 표로 시작한 단에는 기준 원점이 없다. 편집으로 함께 옮긴 문단은 앞 문단 끝에
            // 이어 적었으므로, 흐름이 그 끝에 와 있으면 이미 쓴 줄간격을 다시 빼지 않는다.
            let accepted_axis_base = accepted_axis_base.or_else(|| {
                let bottom = self.prev_item_flow_line_bottom_y?;
                let spent = y_offset - bottom;
                (moved_together
                    && self.column_continues_table
                    && self.stored_column_origin.is_none()
                    && !synthetic_prev_seg
                    && !self.prev_item_was_partial_table
                    && curr_first_vpos == Some(prev_vpos_end)
                    && seg.line_spacing > 0
                    && (spent - hwpunit_to_px(seg.line_spacing, self.dpi)).abs() < 0.1)
                    .then_some(prev_vpos_end - y_delta_hu)
            });
            // 누적 HWPX 좌표와 원본의 쪽 내부 좌표가 동일한 차이로
            // 이어지고 현재 흐름도 원본 시작점에 도착했다면, 빈 줄의
            // 후행 간격을 역산 기준에서 다시 빼지 않는다.
            let source_continuous_base = (self.suppress_hwpx_stale_forward
                && !self.session_edited
                && !synthetic_prev_seg
                && !prev_has_text
                && !prev_para.stored_text_partition_is_dirty()
                && !prev_para.cell_format_vpos_dirty
                && vpos_continuous)
                .then(|| {
                    let curr_para = paragraphs.get(item_para)?;
                    if curr_para.stored_text_partition_is_dirty() || curr_para.cell_format_vpos_dirty {
                        return None;
                    }
                    let curr_model = curr_para.line_segs.first()?;
                    // 스냅샷은 구역의 vpos를 재계산할 때만 생긴다. 재계산하지
                    // 않은 정상 저장 줄은 현재 좌표가 원본 좌표다. 합성 줄은
                    // 위/아래 tag 검사로, 편집 좌표는 dirty 검사로 제외한다.
                    // 비어 있는 스냅샷을 정상 원본으로 대체하지 않는다.
                    let prev_source = match &prev_para.source_line_seg_vertical_pos {
                        Some(source) => *source.last()?,
                        None => seg.vertical_pos,
                    };
                    let curr_source = match &curr_para.source_line_seg_vertical_pos {
                        Some(source) => *source.first()?,
                        None => curr_model.vertical_pos,
                    };
                    let base = curr_model.vertical_pos.checked_sub(curr_source)?;
                    // Zero is a valid unchanged source coordinate transform,
                    // including the plain line after a continued table. Its
                    // already consumed spacing does not need a second bridge.
                    let source_is_continuous = base >= 0
                        && prev_source
                            .saturating_add(seg.line_height)
                            .saturating_add(seg.line_spacing)
                            == curr_source
                        && seg.vertical_pos.checked_sub(prev_source) == Some(base)
                        && curr_model.tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0;
                    if !source_is_continuous {
                        return None;
                    }
                    // 개체 없는 유효한 빈 글줄은 높이와 후행 간격을 이미 소비했다.
                    // 분할 표 뒤의 상대 원점도 실제 수용한 끝에 연결하며, 원본의
                    // 절대 쪽 위치로 강제 이동하거나 간격을 다시 더하지 않는다.
                    // Ownership of this plain line's advance is independent
                    // of whether the successor anchors an object.
                    let plain_line_consumed = prev_para.controls.is_empty()
                        && prev_para.line_segs.len() == 1
                        && seg.line_height > 0
                        // 저장 좌표의 연속성은 실제 간격 소비의 증거가 아니다.
                        // 측정/배치가 수용한 줄 상자 끝과 확정 원점이 모두 같은
                        // 간격을 증언할 때만 후행 bridge를 제거한다.
                        && rendered_spent_trailing;
                    if std::env::var("RHWP_VPOS_DEBUG").is_ok() {
                        eprintln!(
                            "VPOS_SOURCE_CONTINUOUS: pi={} prev_pi={} prev_snapshot={} curr_snapshot={} source_base={} plain_line_consumed={}",
                            item_para, prev_pi,
                            prev_para.source_line_seg_vertical_pos.is_some(),
                            curr_para.source_line_seg_vertical_pos.is_some(),
                            base, plain_line_consumed,
                        );
                    }
                    // A complete inline table can clear the active lazy/page
                    // base even though its physical end still agrees with the
                    // previously accepted column axis. In that case its
                    // trailing spacing is already included in the cursor.
                    let whole_table_consumed = !self.prev_item_was_partial_table
                        && prev_para.line_segs.len() == 1
                        && matches!(prev_para.controls.as_slice(), [Control::Table(table)]
                            if table.common.treat_as_char && table.caption.is_none())
                        && self.stored_column_origin.is_some_and(|(origin, anchor)| {
                            let expected = anchor + hwpunit_to_px(prev_vpos_end - origin, self.dpi);
                            (y_offset - expected).abs() < 0.1
                        });
                    if plain_line_consumed || whole_table_consumed {
                        Some(prev_vpos_end - y_delta_hu)
                    } else {
                        let matches_source_page =
                            (y_offset - self.col_area_y - hwpunit_to_px(curr_source, self.dpi))
                                .abs()
                                < 0.1;
                        if matches_source_page && self.stored_column_origin.is_none() {
                            // 원본 쪽 좌표와 실제 흐름이 같은 자리에서 만났다. 이 축은 뒤의
                            // 글자취급 표가 활성 기준을 비워도 유효하므로 단 원점으로 남긴다.
                            self.stored_column_origin = Some((base, self.col_area_y));
                        }
                        matches_source_page.then_some(base)
                    }
                })
                .flatten();
            // [#7702] 그리기 흐름이 앞 문단 마지막 줄 뒤에서 «끝 줄간격 + 아래 간격» 을 실제로
            // 소비했으면(흐름 위치 − 줄 바닥이 그 합과 같으면), 그 바닥을 사다리의 같은 자리
            // (그 줄의 `vpos + 줄 높이`)에 맞대 기준을 세운다. 아래 역산식은 그 간격을 트림한
            // 조판 흐름을 전제해, 간격이 든 그리기에서는 기준이 낮아져 다음 문단이 내려간다
            // (HWP5-nopassword 3쪽 표 뒤 빈 문단 → 제목: 1168 HU = 15.6px). 끝 줄간격만 소비한
            // 경우는 위 `rendered_spent_trailing` 이, 소비 증거가 없으면 종전 식이 맡는다.
            let prev_spacing_after_px = styles
                .para_styles
                .get(prev_para.para_shape_id as usize)
                .map(|style| style.spacing_after)
                .unwrap_or(0.0);
            let flow_bottom_base = self
                .prev_item_flow_line_bottom_y
                // 음수 줄간격(줄이 겹치는 문단)은 흐름이 그 간격을 어떻게 소비했는지 이 등식으로
                // 판독할 수 없다 — 종전 식에 맡긴다(issue7333 aaaaaa 35쪽).
                .filter(|bottom| {
                    // 앞 문단의 사다리가 rhwp 가 다시 세운 좌표일 때만 쓴다(합성 줄이거나, 로드
                    // 재구성이 원본 vpos 를 옮겨 적은 저장 줄). 한/글 원본 사다리를 그대로 쓰는
                    // 문단은 옛 줄 나눔을 담을 수 있어 흐름과 맞대지 않는다(1790387 67쪽: 저장
                    // 5줄, 한/글 출력 4줄 그림 문단 뒤 문단이 26.4px 밀림).
                    let rebuilt_ladder = synthetic_prev_seg
                        || moved_together
                        || prev_para
                            .source_line_seg_vertical_pos
                            .as_ref()
                            .and_then(|source| source.first())
                            .zip(prev_para.line_segs.first())
                            .is_some_and(|(source, model)| *source != model.vertical_pos);
                    // 쪽 안에서 어긋난 사다리는 이 쪽의 앞부분을 세지 않으므로 쪽 기준이 없다. 그
                    // 뒤의 빈 한 줄 문단은 달라질 줄 나눔이 없어 원본 좌표도 흐름과 맞댈 수
                    // 있다(#10986). 앞 쪽에서 이어진 표로 시작한 쪽도 저장 위치가 흐름보다 한참
                    // 아래면 쪽 기준이 아니다.
                    let below_page_flow = || {
                        let line_bottom = i64::from(seg.vertical_pos) + i64::from(seg.line_height);
                        let flow = i64::from(crate::renderer::px_to_hwpunit(
                            bottom - self.col_area_y,
                            self.dpi,
                        ));
                        self.column_continues_table && line_bottom - flow > i64::from(PAGE_TOP_HU)
                    };
                    let blank_line_in_displaced_ladder = !prev_has_text
                        && !self.session_edited
                        && prev_para.line_segs.len() == 1
                        && (below_page_flow()
                            || displaced_ladder_start(paragraphs, prev_pi).is_some());
                    (rebuilt_ladder || blank_line_in_displaced_ladder)
                        && prev_para.controls.is_empty()
                        && prev_spacing_after_px > 0.5
                        && seg.line_spacing >= 0
                })
                .filter(|bottom| {
                    let spent = y_offset - bottom;
                    let stored =
                        hwpunit_to_px(seg.line_spacing.max(0), self.dpi) + prev_spacing_after_px;
                    (spent - stored).abs() < 0.1
                })
                .map(|bottom| {
                    seg.vertical_pos.saturating_add(seg.line_height)
                        - ((bottom - self.col_area_y) / self.dpi * 7200.0).round() as i32
                });
            let lazy_base = accepted_axis_base
                .or(source_continuous_base)
                .or(flow_bottom_base)
                .unwrap_or_else(|| {
                    lazy_base_rounding::resolve_lazy_base(
                        prev_vpos_end,
                        y_delta_hu,
                        trailing_ls_hu,
                        self.trimmed_prev_spacing_before_px,
                    )
                });
            if lazy_base < 0 {
                // 역산 무효(자리차지 표 등): 이전 개체 높이가 sequential y 에 이미
                // 반영된 상태다. 여기서 vpos 보정을 적용하면 단 상단으로 되감겨
                // 본문 표와 뒤따르는 미주가 겹친다.
                if std::env::var("RHWP_VPOS_DEBUG").is_ok() {
                    eprintln!(
                        "VPOS_CORR_SKIP: pi={} prev_pi={} y_in={:.2} prev_vpos_end={} lazy_base_corrected={} lazy_base={}",
                        item_para, prev_pi, y_offset, prev_vpos_end, lazy_base_corrected, lazy_base,
                    );
                }
                // 쪽 기준은 없어도 첫 줄이 앞 문단 끝에서 자기 그림만큼 내려가 있으면 그 거리는
                // 그림 높이다. 버리면 그림이 앞 글 위에 그려진다(문서 이슈 #785 341쪽).
                if let Some(band) = own_band_after_previous(
                    paragraphs,
                    item_para,
                    prev_vpos_end,
                    prev_spacing_after_px,
                    self.dpi,
                )
                .filter(|band| {
                    // 현재 위치가 저장 사다리보다 그림 높이 이상 아래면 띠는 이미 더해졌다
                    // (문서 이슈 #785 385쪽: 역산 기준 −15453, 그림 띠 15053). 저장 줄은 문단 앞
                    // 간격을 띠에 흡수하므로 그만큼 덜 내려가 있어도 같다.
                    let absorbed = paragraphs
                        .get(item_para)
                        .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                        .map_or(0.0, |style| style.spacing_before.max(0.0));
                    let band = crate::renderer::px_to_hwpunit(*band - absorbed, self.dpi);
                    item_para == prev_pi + 1
                        && !self.session_edited
                        && lazy_base + band > OWN_BAND_ROUNDING_HU
                }) {
                    return y_offset + band;
                }
                let compact_endnote_question_title = self.suppress_large_forward_jump
                    && self.starts_endnote(item_para)
                    && seg.line_spacing > 1000;
                let compact_zero_gap_endnote_title_boundary = self.suppress_large_forward_jump
                    && self.endnote_between_notes_hu == 0
                    && self.starts_endnote(item_para)
                    && seg.line_spacing > 0
                    && seg.line_spacing <= 800;
                if compact_zero_gap_endnote_title_boundary {
                    // 0/0/0 미주에서 lazy_base 역산이 무효가 되는 페이지/단 시작부는
                    // 순차 y가 직전 문단 trailing line_spacing까지 포함한다. 한컴은
                    // 미주 사이 0mm 경계에서는 그 trailing gap을 다음 제목 앞 간격으로
                    // 쓰지 않으므로 한 줄 gap만 접어 문항별 +6px 누적 drift를 막는다.
                    let prev_line_spacing_px = (seg.line_spacing.max(0) as f64) / 7200.0 * self.dpi;
                    let compacted_y = y_offset - prev_line_spacing_px;
                    if compacted_y >= self.col_area_y && y_offset - compacted_y <= 12.0 {
                        return compacted_y;
                    }
                }
                if compact_endnote_question_title
                    && y_offset > self.col_area_y + self.col_area_height * 0.85
                {
                    let prev_line_spacing_px = (seg.line_spacing.max(0) as f64) / 7200.0 * self.dpi;
                    let prev_content_bottom_y = y_offset - prev_line_spacing_px;
                    let capped_y = prev_content_bottom_y + 10.0;
                    if capped_y < y_offset
                        && y_offset - capped_y <= 24.0
                        && capped_y >= self.col_area_y
                    {
                        return capped_y;
                    }
                }
                return y_offset;
            } else {
                self.vpos_lazy_base = Some(lazy_base);
                (lazy_base, false)
            }
        };
        // [Task #874 #8] stale table-host(TopAndBottom+vert=Para) 판정.
        let curr_has_topbottom_para_table = paragraphs
            .get(item_para)
            .map(|p| {
                p.controls.iter().any(|c| {
                    matches!(c, Control::Table(t)
                        if !t.common.treat_as_char
                        && matches!(t.common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(t.common.vert_rel_to, VertRelTo::Para))
                })
            })
            .unwrap_or(false);
        // 표 host spacing과 본문 글줄의 앞 간격은 같은 소비가 아니다.
        // TAC 표 host도 본문 앞 간격이 재적용된다는 증거로 쓰지 않는다.
        let spacing_before_is_line_flow = paragraphs.get(item_para).is_some_and(|para| {
            !para
                .controls
                .iter()
                .any(|control| matches!(control, Control::Table(_)))
        });
        // [#7351] 표 조각은 host 문단의 앞 간격을 그리지 않는다 — 사전 차감하면 조각이 그 앞
        // 간격만큼 위로 붙는다(issue2004_cell_image_stack 4쪽: 정본 표 위 괘선 127.84,
        // 쪽 저장 기준점(#7345)을 고친 뒤 차감 스냅이 수용되면 121.1).
        let curr_sb = if self.curr_item_is_table_fragment {
            0.0
        } else {
            paragraphs
                .get(item_para)
                .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                .map(|ps| ps.spacing_before)
                .unwrap_or(0.0)
        };
        // 이전 축의 기준보다 작은 저장 좌표는 그 기준으로 외삽하지 않는다.
        // 이미 소비한 흐름과 현재 앞 간격에서 새 첫 줄 원점을 확정한다.
        // 미주의 의도된 되감김과 편집/개체 경로는 이 일반 본문 계약과 다르다.
        if !self.allow_vpos_rewind && !self.session_edited {
            if let Some(current) = paragraphs.get(item_para) {
                if let Some(first) = saved_boundary::restart_below_origin(prev_para, current, base)
                {
                    self.seed_stored_flow_origin(first, y_offset + curr_sb);
                    return y_offset;
                }
            }
        }
        // 단일 셀 그림 프레임의 호스트 vpos는 앞 글줄 끝에서 정확히
        // 문단 앞 간격만큼 전진한 값으로 저장될 수 있다. 여기에는 표 높이가 없다.
        // 앞 글줄 끝을 기준으로 잡고 간격을 다시 빼면 첫 조각이
        // 흐름 원점 위로 올라간다(issue2004, 4쪽).
        // 같은 수치 간격을 가진 텍스트 표는 기존의 보수적인 호스트 규칙을 사용한다.
        // 그렇지 않으면 issue1853의 10쪽 마지막 글줄이 본문 아래로 내려간다.
        let one_cell_picture_frame = paragraphs.get(item_para).is_some_and(|para| {
            para.controls.iter().any(|control| match control {
                Control::Table(table) => {
                    table.row_count == 1
                        && table.col_count == 1
                        && table.cells.len() == 1
                        && table.cells[0].paragraphs.iter().any(|cell_para| {
                            cell_para
                                .controls
                                .iter()
                                .any(|control| matches!(control, Control::Picture(_)))
                        })
                }
                _ => false,
            })
        });
        let table_host_only_before_gap = self.suppress_hwpx_stale_forward
            && !self.session_edited
            && curr_has_topbottom_para_table
            && one_cell_picture_frame
            && curr_sb > 0.0
            && curr_first_vpos.is_some_and(|v| {
                v == prev_vpos_end.saturating_add((curr_sb * 7200.0 / self.dpi).round() as i32)
            });
        // 가시 본문 뒤 빈 표 호스트의 좌표가 앞 줄 끝과 두 문단 간격의 합이면
        // 그 좌표에는 표 높이가 들어 있지 않다. 표라는 이유로 앞 줄 끝을 쓰면
        // 앞 문단 뒤 간격과 현재 앞 간격을 함께 버린다. 저장 줄이 편집되었거나
        // 직전 개체가 높이를 소비하는 경우에는 이 등식을 배치 근거로 쓰지 않는다.
        let table_host_only_paragraph_gap = self.suppress_hwpx_stale_forward
            && !self.session_edited
            && curr_has_topbottom_para_table
            && !synthetic_prev_seg
            && curr_sb > 0.0
            && para_has_visible_text(prev_para)
            && prev_para.controls.is_empty()
            && !prev_para.stored_text_partition_dirty
            && prev_para.line_segs.iter().all(|line| {
                line.line_height > 0
                    && line.line_spacing >= 0
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            && prev_para.line_segs.windows(2).all(|pair| {
                pair[1].vertical_pos
                    == pair[0].vertical_pos + pair[0].line_height + pair[0].line_spacing
            })
            && paragraphs.get(item_para).is_some_and(|para| {
                !para_has_visible_text(para)
                    && !para.stored_text_partition_dirty
                    && para.line_segs.len() == 1
                    && para.line_segs[0].tag
                        & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                        == 0
                    && para.controls.len() == 1
                    && matches!(&para.controls[0], Control::Table(table)
                        if !table.common.treat_as_char
                            && table.common.vertical_offset == 0
                            && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
                            && matches!(table.common.vert_rel_to, VertRelTo::Para))
            })
            && styles
                .para_styles
                .get(prev_para.para_shape_id as usize)
                .is_some_and(|style| {
                    style.spacing_after > 0.0
                        && curr_first_vpos.is_some_and(|v| {
                            v == prev_vpos_end.saturating_add(
                                ((style.spacing_after + curr_sb) * 7200.0 / self.dpi).round()
                                    as i32,
                            )
                        })
                });
        // [#7552] 앞 문단도 빈 자리차지 표 host 면 그 host 줄 끝은 앞 표의 내용 끝이 아니다.
        // 이때 저장 사다리는 현재 host 줄을 **문단 상단**에 두고 표 바깥 상자를 그 뒤에
        // 예약한다(다음 문단 vpos − 현재 vpos ≥ 바깥 상자). 앞 간격은 앞 표의 아래 여백·캡션
        // 띠에 흡수되어 사다리에 들어 있지 않다 — 정본 괘선 = 줄 vpos + 바깥 위 여백
        // (hwpspec 28쪽 pi=168 447.4, 50쪽 pi=328 858.2). 줄이 표 아래에 저장된 host
        // (PR #1088 hwp-multi-001)는 다음 문단까지 상자가 들어가지 않아 여기 오지 않는다.
        let empty_topbottom_host = |para: &crate::model::paragraph::Paragraph| -> Option<i64> {
            if para_has_visible_text(para) || para.controls.len() != 1 {
                return None;
            }
            match &para.controls[0] {
                Control::Table(table)
                    if !table.common.treat_as_char
                        && table.common.vertical_offset == 0
                        && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
                        && matches!(table.common.vert_rel_to, VertRelTo::Para)
                        && table.common.height <= i32::MAX as u32 =>
                {
                    Some(
                        i64::from(table.common.height)
                            + i64::from(table.outer_margin_top)
                            + i64::from(table.outer_margin_bottom),
                    )
                }
                _ => None,
            }
        };
        let table_host_line_is_top_after_table_host = !self.session_edited
            && !synthetic_prev_seg
            && empty_topbottom_host(prev_para).is_some()
            && paragraphs.get(item_para).is_some_and(|para| {
                let Some(outer_box) = empty_topbottom_host(para) else {
                    return false;
                };
                let (Some(line), Some(next)) = (
                    para.line_segs.first(),
                    paragraphs
                        .get(item_para + 1)
                        .and_then(|next| next.line_segs.first()),
                ) else {
                    return false;
                };
                let stored = |seg: &crate::model::paragraph::LineSeg| {
                    seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                };
                stored(line)
                    && stored(next)
                    && para.line_segs.len() == 1
                    && line.vertical_pos > seg.vertical_pos
                    && i64::from(next.vertical_pos) - i64::from(line.vertical_pos) >= outer_box
            });
        // [Task #412] 현재 paragraph first vpos 우선(spacing_after 인코딩), reset 시 fallback.
        //
        // 단, 현재 문단이 para-relative TopAndBottom 표의 host 이면 first_vpos 가 표
        // 예약 높이를 포함할 수 있다. 그 값을 inter-item 목표 y 로 쓰면 표 높이만큼
        // 빈 공간을 만든 뒤 표를 다시 배치하게 된다(PR #1088 hwp-multi-001 pi=14).
        // 이 경우에는 직전 문단의 line-seg 끝만 신뢰하고, 표 위치/높이는 Table
        // PageItem 렌더 단계에서 반영한다.
        let vpos_rewind = matches!(curr_first_vpos, Some(v) if v < seg.vertical_pos);
        let curr_tac_picture_only = paragraphs
            .get(item_para)
            .map(para_is_treat_as_char_picture_only)
            .unwrap_or(false);
        let prev_has_visible_text = paragraphs
            .get(prev_pi)
            .map(para_has_visible_text)
            .unwrap_or(false);
        let compact_endnote_tac_picture_rewind = self.suppress_large_forward_jump
            && vpos_rewind
            && curr_tac_picture_only
            && !prev_has_visible_text;
        let compact_endnote_bottom_rewind = self.suppress_large_forward_jump
            && vpos_rewind
            && y_offset > self.col_area_y + self.col_area_height * 0.75;
        let vpos_end = match curr_first_vpos {
            Some(v)
                if (self.allow_vpos_rewind
                    || compact_endnote_bottom_rewind
                    || compact_endnote_tac_picture_rewind)
                    && vpos_rewind =>
            {
                v
            }
            Some(v)
                if v > seg.vertical_pos
                    && (!curr_has_topbottom_para_table
                        || table_host_only_before_gap
                        || table_host_only_paragraph_gap
                        || table_host_line_is_top_after_table_host) =>
            {
                v
            }
            _ => prev_vpos_end,
        };
        // [#7351] 자리차지 표 호스트는 첫 줄 vpos 대신 앞 줄 끝(`prev_vpos_end`)을 쓴다 — 저장
        // 사다리에서 그 값은 이미 현재 문단의 앞 간격 **앞**(문단 상단)이다. 글자 있는 호스트의
        // 표는 문단 상단 + 세로 오프셋에 놓이고 앞 간격을 다시 더하는 경로가 없으므로, 스냅이
        // 수용된 목표에서 앞 간격을 사전 차감하면 표가 그만큼 위로 간다(쪽 저장 기준점(#7345)을
        // 쪽 원점으로 고치면 종전에 기각되던 차감 스냅이 수용된다 — `issue_6797` 의 오프셋 표가
        // 574.8 → 568.1). 수용 여부(≤8px 후방 클램프 등)는 종전
        // 목표로 판정해 바꾸지 않고, 수용된 목표만 문단 상단으로 되돌린다 — 이미 흐름이 밴드
        // 아래에 둔 표를 저장 앵커로 다시 끌어올리지 않는다(#6798).
        //
        // 글자 없고 세로 오프셋도 없는 호스트는 `#7063`(`layout.rs`
        // `empty_float_vpos_snap_flow_top`)이 흐름 커서 + 바깥여백으로 맞추는 계약을 이미
        // 갖고 있어 그 갈래를 바꾸지 않는다. 오프셋이 있는 표는 그 계약 밖이고 문단 상단 +
        // 오프셋이 기준이다.
        let vpos_end_is_table_host_top = vpos_end == prev_vpos_end
            && curr_first_vpos != Some(prev_vpos_end)
            && curr_has_topbottom_para_table
            && paragraphs.get(item_para).is_some_and(|para| {
                para_has_visible_text(para)
                    || para.controls.iter().any(|c| {
                        matches!(c, Control::Table(t)
                            if !t.common.treat_as_char
                                && matches!(t.common.text_wrap, TextWrap::TopAndBottom)
                                && matches!(t.common.vert_rel_to, VertRelTo::Para)
                                && t.common.vertical_offset != 0)
                    })
            });
        // 표 host 의 목표를 앞 줄 끝(`prev_vpos_end`)으로 잡았으면 그 위치는 앞 문단의 아래
        // 간격 **앞**이다. 문단 상단은 앞 문단 아래 간격 뒤에서 시작한다 — 한/글은 그 간격을 두고
        // 문단 기준 표를 놓는다(07362 397쪽 pi=3298: 앞 끝 24264 + 아래 300 + 위 1200 = host
        // 25764, 위 캡션 표 윗변 = 24264 + 300 + 141). 앞 줄 끝으로 되감으면 표가 아래 간격만큼
        // 위로 간다.
        // 줄을 저장하지 않은 문단도 앞 줄 끝을 목표로 삼으므로 같은 아래 간격을 더한다(문서 #523
        // 92쪽: 그림을 둔 `= 1차 효과:` 문단은 저장 줄이 없고, 두 문단 뒤의 저장 줄 62414 가
        // 앞 끝 45316 + 아래 300 + 두 문단의 높이 15798 + 위 1000 이다).
        let unlined_current = !self.session_edited
            && paragraphs
                .get(item_para)
                .is_some_and(|para| para.line_segs.is_empty());
        // 글줄은 다음 쪽으로 넘어가고 자리차지 그림·도형만 이 쪽에 남은 문단도 원점은 앞 문단의
        // 아래 간격 뒤다(문서 이슈 #785 9쪽: 앞 줄 끝 33000 + 400, 묶음 윗변 604.9px).
        let curr_object_precedes_next_page_text = paragraphs.get(item_para).is_some_and(|para| {
            para.controls.iter().any(|control| {
                let common = match control {
                    Control::Picture(picture) => &picture.common,
                    Control::Shape(shape) => shape.common(),
                    _ => return false,
                };
                !common.treat_as_char
                    && matches!(common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(common.vert_rel_to, VertRelTo::Para)
            })
        });
        let vpos_end = if vpos_end == prev_vpos_end
            && curr_first_vpos != Some(prev_vpos_end)
            && (curr_has_topbottom_para_table
                || unlined_current
                || (vpos_rewind && curr_object_precedes_next_page_text))
            && !synthetic_prev_seg
        {
            let prev_after_hu = styles
                .para_styles
                .get(prev_para.para_shape_id as usize)
                .map_or(0, |style| {
                    (style.spacing_after.max(0.0) * 7200.0 / self.dpi).round() as i32
                });
            vpos_end.saturating_add(prev_after_hu)
        } else {
            vpos_end
        };
        // [Task #643] sb_N 사전 차감 대상 (vpos_corrected_end_y 내부에서 차감).
        // [Task #1027 Stage A] 공유 클램프 함수.
        let allow_large_backward = (self.allow_vpos_rewind && vpos_rewind)
            || (self.allow_start_height_backtrack
                && y_offset > self.col_area_y + self.col_area_height * 0.75)
            || compact_endnote_bottom_rewind
            || compact_endnote_tac_picture_rewind;
        // [#7702] 로드 재구성 사다리도 문단 앞 간격을 담는다(`document.rs` 재구성이 `앞 아래 +
        // 뒤 위` 를 더한다). 그래서 합성 줄 사이도 저장 줄처럼 앞 간격을 미리 빼고 스냅한다 —
        // 빼지 않으면 앞 간격이 스냅 목표와 배치에 두 번 들어간다(issue5929 어울림 앵커 문단).
        // Section reflow can preserve the original source origins while
        // rebuilding a continuous cursor without paragraph-before spacing.
        // If the source gap equals that declared spacing and the rebuilt gap
        // is zero, the spacing has not yet been consumed. Paint adds it once;
        // prededucting it here would cancel it (also for an inline shape host).
        let rebuilt_before_not_consumed = !self.session_edited
            && !self.curr_item_is_table_fragment
            && paragraphs.get(item_para).is_some_and(|current| {
                rebuilt_ladder_omits_spacing_before(prev_para, current, curr_sb, self.dpi)
            });
        // 줄 전체를 채운 인라인 그림이 자기 위 간격에서 다시 시작하면 그 간격은
        // 새 단의 첫 줄에 속한다. 되감긴 첫 줄 대신 쓴 앞 줄 끝에서는 빼지 않는다.
        // 일반 제목이나 저장 위치가 어긋난 그림은 되감김만으로 새 단을 열지 않는다(#10877).
        let inline_box_after_rewind = vpos_rewind
            && vpos_end == prev_vpos_end
            && curr_tac_picture_only
            && spacing_before_is_line_flow
            && crate::renderer::float_placement::stored_column_top_spacing_before(
                paragraphs, item_para, curr_sb, styles, self.dpi,
            )
            .is_some();
        let skip_prededuct = self.skip_spacing_before_prededuct
            || inline_box_after_rewind
            || rebuilt_before_not_consumed
            || inline_host_without_stored_anchor
            || table_host_line_is_top_after_table_host;
        // This rebuilt axis omits paragraph-before bands already consumed by
        // preceding flow items. Its absolute origin therefore cannot snap the
        // current item. The accepted previous item's end owns the origin;
        // current paragraph-before spacing will be added by its placement.
        // [#7874] 저장 사다리가 앞 문단의 아래 간격만 빼먹은 경계(다음 문단 첫 줄 = 앞 문단
        // 마지막 줄 끝 + 위 간격)에서, 흐름이 그 아래 간격만큼 앞서 있는 것은 드리프트가 아니라
        // 간격을 소비한 것이다. 한/글은 그 간격을 둔다(HWP5-nopassword 2024 PDF: 1600 + 568HU).
        // 8px 이내라는 이유로 낡은 저장 위치로 되감지 않는다.
        let stored_after_not_consumed = !self.session_edited
            && styles
                .para_styles
                .get(prev_para.para_shape_id as usize)
                .is_some_and(|style| {
                    let prev_after = style.spacing_after;
                    if !paragraphs.get(item_para).is_some_and(|current| {
                        stored_ladder_omits_spacing_after(
                            prev_para, current, prev_after, curr_sb, self.dpi,
                        )
                    }) {
                        return false;
                    }
                    let backward = y_offset
                        - (if is_page_path {
                            self.col_anchor_y
                        } else {
                            self.col_area_y
                        } + hwpunit_to_px(vpos_end - base, self.dpi)
                            - if skip_prededuct { 0.0 } else { curr_sb });
                    prev_after > 0.5 && (backward - prev_after).abs() <= 1.0
                });
        let (end_y, applied) = if rebuilt_before_not_consumed || stored_after_not_consumed {
            (y_offset, false)
        } else {
            vpos_corrected_end_y(
                is_page_path,
                self.col_anchor_y,
                self.col_area_y,
                self.col_area_height,
                vpos_end,
                base,
                curr_sb,
                y_offset,
                curr_has_topbottom_para_table,
                spacing_before_is_line_flow,
                skip_prededuct,
                allow_large_backward,
                self.dpi,
            )
        };
        // 수용된 목표만 앞 간격 차감 없는 문단 상단으로 바꾼다(차감 뒤 단 상단 clamp 가 걸린
        // 목표에 앞 간격을 더하면 문단 상단을 넘으므로 같은 공용 함수로 다시 구한다).
        let end_y = if applied && vpos_end_is_table_host_top && !skip_prededuct {
            let (paragraph_top_y, _) = vpos_corrected_end_y(
                is_page_path,
                self.col_anchor_y,
                self.col_area_y,
                self.col_area_height,
                vpos_end,
                base,
                curr_sb,
                y_offset,
                curr_has_topbottom_para_table,
                spacing_before_is_line_flow,
                true,
                allow_large_backward,
                self.dpi,
            );
            if paragraph_top_y <= self.col_area_y + self.col_area_height {
                paragraph_top_y
            } else {
                end_y
            }
        } else {
            end_y
        };
        let prev_line_spacing_px = (seg.line_spacing.max(0) as f64) / 7200.0 * self.dpi;
        let prev_content_bottom_y = y_offset - prev_line_spacing_px;
        let measured_prev_content_bottom_y =
            self.prev_item_content_bottom_y.filter(|y| y.is_finite());
        let measured_prev_occupied_end_y = super::endnote_spacing::occupied_end(
            measured_prev_content_bottom_y,
            self.prev_item_flow_line_bottom_y,
        );
        let prev_content_floor_y = measured_prev_content_bottom_y
            .map(|bottom| bottom.max(prev_content_bottom_y))
            .unwrap_or(prev_content_bottom_y);
        let follows_tall_inline_item = self.suppress_large_forward_jump && seg.line_height > 1500;
        let current_is_compact_endnote_title =
            self.suppress_large_forward_jump && self.starts_endnote(item_para);
        let prev_line_carries_note_gap = seg.line_spacing > 1000;
        let compact_endnote_question_title =
            current_is_compact_endnote_title && prev_line_carries_note_gap;
        let bottom_new_note_gap_cap = if self.suppress_large_forward_jump
            && end_y <= self.col_area_y + self.col_area_height
            && (y_offset > self.col_area_y + self.col_area_height * 0.75
                || compact_endnote_question_title)
        {
            let preserved_gap_y = if compact_endnote_question_title && follows_tall_inline_item {
                // compact 미주의 display 수식 뒤 새 문항 제목은 저장 trailing
                // line_spacing 전체 뒤가 아니라 실제 보이는 수식 하단 뒤의 "미주 사이"
                // 공통 간격에 맞춘다.
                // 렌더러가 실제 콘텐츠 하단을 제공하면 그 값을 공통 기준으로 삼고,
                // height-only 경로처럼 값이 없으면 기존 LINE_SEG 추정값으로 폴백한다.
                let content_bottom_y = measured_prev_occupied_end_y
                    .map(|y| y.max(prev_content_bottom_y))
                    .unwrap_or(prev_content_bottom_y);
                let gap_px = self.remaining_endnote_gap_px(compact_between_notes_gap_px(
                    self.endnote_between_notes_hu,
                    self.dpi,
                    prev_para.text.trim().is_empty()
                        || para_is_treat_as_char_equation_only(prev_para),
                ));
                content_bottom_y + gap_px
            } else if y_offset > self.col_area_y + self.col_area_height * 0.75
                || prev_para.text.trim().is_empty()
            {
                // Empty paragraphs before the next compact endnote title already carry the
                // visual spacer. Adding the mid-column buffer again pushes later notes down.
                y_offset + prev_line_spacing_px
            } else if prev_para.line_segs.len() > 1 && self.endnote_between_notes_hu <= 2500 {
                // 기본 미주 다줄 tail 뒤 새 문항은 single-line tail보다 완충이 작다.
                // 큰 40px buffer를 쓰면 2023-09 p19 문29처럼 뒤 풀이가 frame 밖으로 밀린다.
                y_offset + prev_line_spacing_px + 18.0
            } else {
                y_offset + prev_line_spacing_px + 40.0
            };
            if compact_endnote_question_title && follows_tall_inline_item {
                Some(preserved_gap_y)
            } else {
                Some(preserved_gap_y.min(end_y))
            }
        } else {
            None
        };
        let compact_endnote_new_note_jump = self.suppress_large_forward_jump
            && compact_endnote_question_title
            && (seg.line_height > 1500 || bottom_new_note_gap_cap.is_some())
            && end_y > y_offset + 32.0
            && end_y < y_offset + 120.0;
        let compact_endnote_stale_note_gap = self.suppress_large_forward_jump
            && !is_page_path
            && compact_endnote_question_title
            && !follows_tall_inline_item
            && y_offset <= self.col_area_y + self.col_area_height * 0.75
            && end_y > y_offset + 200.0
            && prev_line_spacing_px > 0.0;
        let compact_endnote_top_stale_note_gap = compact_endnote_stale_note_gap
            && y_offset <= self.col_area_y + self.col_area_height * 0.08;
        let stale_note_gap_y =
            compact_endnote_stale_note_gap.then_some(if compact_endnote_top_stale_note_gap {
                y_offset
            } else {
                super::endnote_spacing::origin_after_gap(
                    y_offset,
                    measured_prev_occupied_end_y,
                    prev_line_spacing_px,
                )
            });
        let compact_endnote_tac_picture_gap = self.suppress_large_forward_jump
            && !is_page_path
            && end_y > y_offset
            && end_y <= y_offset + 12.0
            && (paragraphs
                .get(prev_pi)
                .map(para_is_treat_as_char_picture_only)
                .unwrap_or(false)
                || paragraphs
                    .get(item_para)
                    .map(para_is_treat_as_char_picture_only)
                    .unwrap_or(false));
        let follows_endnote_title =
            self.suppress_large_forward_jump && self.starts_endnote(prev_pi);
        let current_is_endnote_title =
            self.suppress_large_forward_jump && self.starts_endnote(item_para);
        // page-path compact 미주 하단의 새 문항 제목은 저장 vpos가 이미
        // 제목/다음 본문을 분리하는 경우가 있다. 기존 95% 꼬리 조건은
        // 2022-09 p17 문29처럼 하단 1줄 차이에서 제목만 아래로 눌러
        // 다음 본문과 겹치게 만들었으므로 page-path 제목만 90%부터 허용한다.
        let title_bottom_threshold = if is_page_path { 0.90 } else { 0.95 };
        let compact_endnote_title_bottom_backtrack = current_is_endnote_title
            && !vpos_rewind
            && !prev_para.text.trim().is_empty()
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height * title_bottom_threshold
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset - end_y <= 32.0;
        // [Task #1302] curr 첫 줄 stored vpos 가 prev 한 줄 정상 전진(lh+ls) 이상을 인코딩하는
        // **breakable 비제목 텍스트** 연속 문단은 overlap tail 이 아니라 정상 연속이다. 이때
        // page_base drift 로 end_y 가 위로 보여도(end_y < y_offset) page_tail backtrack 으로
        // y_offset(=trailing 포함 정답)을 깎으면 같은 미주 연속 문단이 컬럼 하단에서 줄간격이
        // 좁아진다(3-11월 18쪽 pi=852→853). 텍스트는 컬럼/쪽으로 넘길 수 있어 frame-fit 이
        // 불필요하다. 반면 문항 제목은 title-bottom 보정 계열의 기존 PDF 핀(#1284)을 따라야
        // 하고, 수식-only tail(#1274)은 atomic 이라 frame 안에 맞춰야 하므로 제외하고 종전대로
        // backtrack 한다.
        let curr_is_equation_only_tail = paragraphs
            .get(item_para)
            .map(para_is_treat_as_char_equation_only)
            .unwrap_or(false);
        let curr_first_full_advance = !current_is_endnote_title
            && !curr_is_equation_only_tail
            && matches!(
                curr_first_vpos,
                Some(v) if v - seg.vertical_pos >= seg.line_height.saturating_add(seg.line_spacing)
            );
        let compact_endnote_page_tail_backtrack = self.suppress_large_forward_jump
            && is_page_path
            && !vpos_rewind
            && !follows_tall_inline_item
            && !curr_first_full_advance
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height * 0.95
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset - end_y <= 32.0;
        let current_has_visible_text = paragraphs
            .get(item_para)
            .map(para_has_visible_text)
            .unwrap_or(false);
        let current_looks_like_numbered_note = paragraphs
            .get(item_para)
            .map(|p| {
                let text = p.text.trim_start();
                let digit_len = text
                    .as_bytes()
                    .iter()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
                (1..=3).contains(&digit_len) && text.as_bytes().get(digit_len) == Some(&b')')
            })
            .unwrap_or(false);
        let current_is_tac_table_host = paragraphs
            .get(item_para)
            .map(para_has_treat_as_char_table)
            .unwrap_or(false);
        let compact_endnote_title_body_stale_forward = self.suppress_large_forward_jump
            && !is_page_path
            && follows_endnote_title
            && !current_is_endnote_title
            && !vpos_rewind
            && current_has_visible_text
            && end_y > y_offset + 32.0
            && end_y < y_offset + 120.0
            && y_offset > self.col_area_y + 1.0;
        // 연속된 저장 경계에서는 y_offset이 제목의 줄·간격을 이미 소비했다.
        // 오래된 절대 원점의 drift를 별도 제목 간격으로 다시 더하지 않는다.
        let title_body_gap = if paragraphs
            .get(item_para)
            .is_some_and(|current| saved_boundary::continuous(prev_para, current))
        {
            0.0
        } else {
            prev_line_spacing_px.max(10.0).min(18.0)
        };
        let title_body_gap_y =
            compact_endnote_title_body_stale_forward.then_some(y_offset + title_body_gap);
        let compact_endnote_text_after_tall_tail_backtrack = self.suppress_large_forward_jump
            && is_page_path
            && !vpos_rewind
            && follows_tall_inline_item
            && current_has_visible_text
            && !current_is_endnote_title
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset - end_y <= 32.0;
        let compact_endnote_text_after_lazy_tall_equation_floor = self.suppress_large_forward_jump
            && !is_page_path
            && !vpos_rewind
            && follows_tall_inline_item
            && current_has_visible_text
            && !current_is_endnote_title
            && para_has_equation_only(prev_para)
            && y_offset <= self.col_area_y + self.col_area_height - 80.0;
        let compact_endnote_deep_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && !vpos_rewind
            && !follows_endnote_title
            && !follows_tall_inline_item
            && !(compact_endnote_question_title && prev_para.text.trim().is_empty())
            && end_y < y_offset - 8.0
            && end_y >= prev_content_bottom_y
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && y_offset - end_y <= 80.0;
        let compact_endnote_single_line_tail_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && !vpos_rewind
            && follows_endnote_title
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height
            && end_y <= self.col_area_y + self.col_area_height
            && end_y >= prev_content_bottom_y
            && y_offset - end_y <= 32.0;
        let current_line_advance_px = paragraphs
            .get(item_para)
            .and_then(|p| p.line_segs.first())
            .map(|s| {
                hwpunit_to_px(
                    (s.line_height.saturating_add(s.line_spacing)).max(0),
                    self.dpi,
                )
            })
            .unwrap_or(0.0);
        let compact_endnote_page_no_separator_tail_pullup = self.suppress_large_forward_jump
            && is_page_path
            && current_has_visible_text
            && current_looks_like_numbered_note
            && !curr_is_equation_only_tail
            && seg.line_spacing < 0
            && current_line_advance_px <= 14.5
            && end_y < y_offset - 6.0
            && y_offset - end_y <= 18.0
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset > self.col_area_y + self.col_area_height - 80.0;
        let current_line_height_px = paragraphs
            .get(item_para)
            .and_then(|p| p.line_segs.first())
            .map(|s| hwpunit_to_px(s.line_height.max(0), self.dpi))
            .unwrap_or(current_line_advance_px);
        let col_bottom = self.col_area_y + self.col_area_height;
        let compact_endnote_question_title_bottom_fit = self.suppress_large_forward_jump
            && current_is_endnote_title
            && !vpos_rewind
            && current_line_height_px > 0.0
            && y_offset + current_line_height_px > col_bottom + 0.5
            && y_offset <= col_bottom + 80.0
            && prev_content_bottom_y < col_bottom;
        let compact_endnote_question_title_tail_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && prev_para.text.trim().is_empty()
            && end_y < y_offset - 32.0
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && y_offset <= col_bottom
            && y_offset - end_y <= 96.0;
        let compact_endnote_question_title_tail_soft_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && follows_tall_inline_item
            && prev_para.text.trim().is_empty()
            && end_y < y_offset - 20.0
            && end_y >= y_offset - 32.0
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && y_offset <= col_bottom;
        let compact_endnote_question_title_after_tall_tail_backtrack = self
            .suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && follows_tall_inline_item
            && !prev_para.text.trim().is_empty()
            && end_y < y_offset - 32.0
            && y_offset > self.col_area_y + self.col_area_height * 0.84
            && y_offset <= col_bottom
            && y_offset - end_y <= 120.0;
        let compact_endnote_question_title_after_tall_mid_backtrack = self
            .suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && follows_tall_inline_item
            && seg.line_height <= 3600
            && (!prev_para.text.trim().is_empty() || para_has_equation_only(prev_para))
            && end_y < y_offset - 32.0
            && y_offset > self.col_area_y + self.col_area_height * 0.50
            && y_offset <= self.col_area_y + self.col_area_height * 0.75
            && y_offset - end_y <= 96.0
            && self.endnote_between_notes_hu <= 2500;
        let compact_endnote_question_title_after_tall_regular_gap = self
            .suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && follows_tall_inline_item
            && compact_endnote_new_note_jump
            && !prev_para.text.trim().is_empty()
            && !para_is_treat_as_char_equation_only(prev_para)
            && self.endnote_between_notes_hu <= 2500
            && y_offset <= self.col_area_y + self.col_area_height * 0.45;
        let compact_endnote_question_title_after_tall_upper_flow = self.suppress_large_forward_jump
            && current_is_endnote_title
            && !vpos_rewind
            && follows_tall_inline_item
            && !prev_para.text.trim().is_empty()
            && end_y > y_offset + 8.0
            && end_y - y_offset <= 48.0
            && !compact_endnote_new_note_jump
            && y_offset <= self.col_area_y + self.col_area_height * 0.35;
        let compact_endnote_zero_gap_title_forward = self.suppress_large_forward_jump
            && current_is_endnote_title
            && !vpos_rewind
            && self.endnote_between_notes_hu == 0
            && !prev_para.text.trim().is_empty()
            && seg.line_spacing <= 800
            && end_y > y_offset + 18.0
            && end_y <= y_offset + 96.0
            && (!follows_tall_inline_item || !prev_para.text.trim().is_empty())
            && y_offset <= self.col_area_y + self.col_area_height * 0.35;
        let compact_endnote_title_tail_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && !vpos_rewind
            && follows_endnote_title
            && paragraphs
                .get(item_para)
                .map(|p| p.line_segs.len() >= 3)
                .unwrap_or(false)
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && y_offset - end_y <= 80.0;
        // Compact endnote LINE_SEG sometimes encodes a saved visual gap inside
        // the previous line spacing. In the active mid-column flow it is safe
        // to honor that backward target when it stays below the previous
        // visible content bottom; near the column tail, the configured endnote
        // note-gap must remain authoritative.
        let compact_endnote_safe_vpos_backtrack = self.suppress_large_forward_jump
            && !vpos_rewind
            && !(current_is_endnote_title && self.endnote_between_notes_hu > 3000)
            && end_y < y_offset - 8.0
            && end_y >= prev_content_bottom_y
            && end_y <= self.col_area_y + self.col_area_height
            && y_offset <= self.col_area_y + self.col_area_height * 0.75;
        let stale_forward = self.suppress_large_forward_jump && end_y > y_offset + 100.0;
        let prev_is_initial_empty_reset = prev_pi == 0
            && seg.vertical_pos == 0
            && !prev_has_visible_text
            && prev_para.text.trim().is_empty()
            && y_offset <= self.col_area_y + 48.0;
        let current_vpos_far_from_prev =
            matches!(curr_first_vpos, Some(v) if v - prev_vpos_end > 3200);
        let previous_has_stale_hwpx_line_metrics = self.suppress_hwpx_stale_forward
            && crate::renderer::paragraph_source_line_metrics_need_reflow(
                prev_para, styles, self.dpi,
            );
        let hwpx_page_start_stale_forward = self.suppress_hwpx_stale_forward
            && is_page_path
            && applied
            && !vpos_rewind
            && y_offset <= self.col_area_y + 96.0
            && end_y > y_offset + 48.0
            && ((prev_is_initial_empty_reset
                && current_has_visible_text
                && current_vpos_far_from_prev)
                || (current_is_tac_table_host && end_y > y_offset + 180.0)
                // 손상된 단일 줄의 저장 높이가 이후 문단의 절대 vpos까지 밀어 둔
                // HWPX는 순차 조판 위치를 유지한다. 그렇지 않으면 앞 줄을 재조판해도
                // 다음 문단에서 동일한 빈 공간이 다시 복원된다.
                || (previous_has_stale_hwpx_line_metrics && current_has_visible_text));
        if hwpx_page_start_stale_forward {
            self.rejected_stored_forward_origin = curr_first_vpos;
        }
        let compact_endnote_large_gap_body_stale_forward = self.suppress_large_forward_jump
            && !is_page_path
            && !vpos_rewind
            && self.endnote_between_notes_hu > 3000
            && current_has_visible_text
            && !current_is_endnote_title
            && end_y > y_offset + 80.0
            && end_y < y_offset + 140.0
            && y_offset > self.col_area_y + self.col_area_height * 0.55
            && y_offset < self.col_area_y + self.col_area_height * 0.80;
        let compact_endnote_page_title_body_stale_forward = self.suppress_large_forward_jump
            && is_page_path
            && !vpos_rewind
            && self.endnote_between_notes_hu > 3000
            && follows_endnote_title
            && !current_is_endnote_title
            && current_has_visible_text
            && end_y > y_offset + 32.0
            && end_y < y_offset + 120.0
            && y_offset <= self.col_area_y + self.col_area_height * 0.25;
        let compact_endnote_page_title_mid_stale_gap = self.suppress_large_forward_jump
            && is_page_path
            && !vpos_rewind
            && stale_forward
            && current_is_endnote_title
            && self.endnote_between_notes_hu > 0
            && self.endnote_between_notes_hu <= 2500
            && seg.line_spacing >= self.endnote_between_notes_hu
            && y_offset > self.col_area_y + self.col_area_height * 0.55
            && y_offset <= self.col_area_y + self.col_area_height * 0.85;
        let compact_endnote_page_title_default_mid_gap = self.suppress_large_forward_jump
            && is_page_path
            && !vpos_rewind
            && current_is_endnote_title
            && self.endnote_between_notes_hu > 0
            && self.endnote_between_notes_hu <= 2500
            && seg.line_spacing > 0
            && seg.line_spacing < self.endnote_between_notes_hu
            && end_y > y_offset + 48.0
            && end_y <= y_offset + 120.0
            && y_offset > self.col_area_y + self.col_area_height * 0.35
            && y_offset <= self.col_area_y + self.col_area_height * 0.55;
        let compact_endnote_large_empty_spacer_collapse = self.suppress_large_forward_jump
            && !is_page_path
            && stale_forward
            && current_is_endnote_title
            && !vpos_rewind
            && self.endnote_between_notes_hu > 3000
            && seg.line_spacing >= self.endnote_between_notes_hu
            && prev_para.line_segs.len() == 1
            && prev_para.text.trim().is_empty()
            && prev_para.controls.is_empty()
            && y_offset > self.col_area_y + self.col_area_height * 0.75;
        let compact_endnote_large_between_title_tail_backtrack = self.suppress_large_forward_jump
            && !is_page_path
            && current_is_endnote_title
            && !vpos_rewind
            && self.endnote_between_notes_hu > 3000
            && seg.line_spacing >= self.endnote_between_notes_hu
            && end_y < y_offset - 8.0
            && y_offset > self.col_area_y + self.col_area_height * 0.80
            && end_y <= col_bottom
            && end_y >= prev_content_floor_y
            && y_offset - end_y <= 36.0;
        let compact_no_separator_large_title_tail_gap = self.suppress_large_forward_jump
            && !is_page_path
            && stale_forward
            && current_is_endnote_title
            && !vpos_rewind
            && self.endnote_between_notes_hu > 3000
            && seg.line_spacing >= self.endnote_between_notes_hu
            && !prev_para.text.trim().is_empty()
            && !follows_tall_inline_item
            && y_offset > self.col_area_y + self.col_area_height * 0.90
            && y_offset <= col_bottom;
        let compact_endnote_zero_gap_text_floor = self.suppress_large_forward_jump
            && is_page_path
            && self.endnote_between_notes_hu == 0
            && !current_is_endnote_title
            && current_has_visible_text
            && current_looks_like_numbered_note
            && !curr_is_equation_only_tail
            && measured_prev_content_bottom_y.is_some()
            && end_y < prev_content_floor_y - 0.25
            && y_offset >= prev_content_floor_y
            && y_offset - end_y <= 24.0;
        if compact_endnote_stale_note_gap
            || compact_endnote_title_body_stale_forward
            || compact_endnote_large_gap_body_stale_forward
            || compact_endnote_page_title_body_stale_forward
            || compact_endnote_page_title_mid_stale_gap
            || compact_no_separator_large_title_tail_gap
            || hwpx_page_start_stale_forward
            || (applied && (compact_endnote_new_note_jump || compact_endnote_tac_picture_gap))
        {
            // Compact endnote flow encodes visual gaps in absolute vpos.
            // Suppressed gaps must also move the vpos base, otherwise the next
            // line restores the skipped gap.
            let rendered_y = if let Some(y) = title_body_gap_y {
                y
            } else if compact_endnote_page_title_body_stale_forward {
                // 구분선 없는 큰 미주 block의 page-path에서도 문항 제목 뒤
                // 본문 첫 줄 vpos가 미주 사이만큼 stale-forward로 남는 경우가
                // 있다. 제목 자체는 한컴 위치와 맞으므로 본문부터 순차 gap에
                // 붙이고 후속 vpos 기준도 함께 당긴다.
                y_offset + title_body_gap
            } else if compact_endnote_page_title_mid_stale_gap {
                // 보이는 구분선 + compact 미주의 page-path 중하단 제목은 저장
                // vpos가 이전 미주 사이를 한 번 더 포함한 채 stale-forward로
                // 남을 수 있다. 제목을 현재 단 순차 위치에서 note gap 한 번만
                // 접고, 뒤따르는 같은 미주 본문도 같은 base를 쓰게 한다.
                y_offset - prev_line_spacing_px
            } else if compact_endnote_large_gap_body_stale_forward {
                y_offset
            } else if compact_no_separator_large_title_tail_gap {
                // 구분선 없는 큰 미주 block의 마지막 단에서 새 문항 제목은
                // 저장된 20mm gap 전체보다 조금 위에 놓인다. 직전 풀이의
                // line spacing이 이미 시각 gap을 만들었으므로 약 1/4만 접고,
                // 뒤따르는 같은 미주 본문도 같은 기준으로 흐르게 한다.
                // 제목 문단은 paragraph layout에서 spacing_before가 다시 더해지므로
                // 커서 기준 y에서는 그만큼 미리 빼야 실제 첫 줄이 목표 gap에 놓인다.
                y_offset - prev_line_spacing_px * 0.25 - curr_sb
            } else if hwpx_page_start_stale_forward {
                y_offset
            } else if compact_endnote_new_note_jump {
                bottom_new_note_gap_cap.unwrap_or(y_offset)
            } else if let Some(y) = stale_note_gap_y {
                y
            } else {
                y_offset
            };
            let base_delta_hu = ((end_y - rendered_y) / self.dpi * 7200.0).round() as i32;
            if base_delta_hu != 0 {
                if is_page_path {
                    self.vpos_page_base = Some(base + base_delta_hu);
                } else {
                    self.vpos_lazy_base = Some(base + base_delta_hu);
                }
            }
        }
        let mut result = if compact_endnote_title_bottom_backtrack {
            // 저장 vpos가 제목 top만 frame 안쪽으로 맞추는 경우가 있어,
            // page-tail이 아닌 제목+첫줄 보존 케이스에서는 작은 하단 여유를 둔다.
            let title_tail_pad = if compact_endnote_page_tail_backtrack {
                0.0
            } else {
                4.0
            };
            (end_y - title_tail_pad)
                .max(prev_content_bottom_y)
                .max(self.col_area_y)
        } else if compact_endnote_question_title_tail_backtrack {
            // 빈 spacer 뒤 새 문항 제목은 저장 line_spacing 전체가 아니라
            // 한컴처럼 하단 tail 1줄만 앞 단에 남긴다.
            (y_offset - (y_offset - end_y).min(50.0))
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_question_title_tail_soft_backtrack {
            // 직전 수식 tail 보정으로 hard backtrack 임계값 바로 위에 놓인
            // 제목은 순차 y를 그대로 쓰면 한컴보다 약 1줄 낮아진다.
            // 저장 end_y 전체가 아니라 작은 폭만 당겨 tail과 제목 간격을 맞춘다.
            (y_offset - (y_offset - end_y).min(10.0))
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_question_title_after_tall_tail_backtrack {
            // 하단부 큰 수식/inline 뒤 새 문항 제목은 저장 vpos 전체를 따르면
            // 앞 문항과 겹친다. 한컴처럼 제한적으로만 당겨 뒤 풀이 줄이
            // frame 안에 들어갈 공간을 확보한다.
            let strong_tall_tail_backtrack = measured_prev_content_bottom_y.is_some()
                && prev_line_carries_note_gap
                && seg.line_height >= 2000
                && y_offset - end_y > 80.0;
            let backtrack_limit = if strong_tall_tail_backtrack {
                56.0
            } else {
                30.0
            };
            let prev_floor_pad = if strong_tall_tail_backtrack {
                40.0
            } else {
                12.0
            };
            (y_offset - (y_offset - end_y).min(backtrack_limit) - curr_sb)
                .max(prev_content_bottom_y - curr_sb - prev_floor_pad)
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_question_title_after_tall_mid_backtrack {
            // 중단 하단의 큰 수식 line 뒤 문항 제목은 저장 vpos가 한컴보다
            // 약 한 줄 아래로 밀린 케이스가 있다. 전체 end_y까지 당기면 앞
            // 풀이와 붙으므로, 수식 바닥 기준을 침범하지 않는 선에서만 제한한다.
            (y_offset - (y_offset - end_y).min(41.0) - curr_sb)
                .max(prev_content_bottom_y - curr_sb + 10.0)
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_question_title_after_tall_regular_gap {
            // 기본 7mm compact 미주에서 텍스트가 섞인 큰 수식 line 뒤 문항 제목은
            // 저장된 미주 사이 전체가 아니라 보이는 line bottom 뒤 짧은 gap에 붙는다.
            let target =
                measured_prev_content_bottom_y.unwrap_or(prev_content_bottom_y) + 10.0 - curr_sb;
            if measured_prev_content_bottom_y.is_some() {
                target.max(self.col_area_y)
            } else {
                target.max(self.col_area_y).min(y_offset)
            }
        } else if compact_endnote_question_title_after_tall_upper_flow {
            // 단 상단/중단의 큰 수식 tail 뒤 새 문항 제목은 순차 흐름이 이미
            // PDF/Hancom 위치와 맞는 경우가 있다. 이때 저장 vpos forward를 따르면
            // 같은 단의 뒤 문항까지 누적되어 마지막 풀이 줄이 frame 밖으로 밀린다.
            y_offset
        } else if compact_endnote_zero_gap_title_forward {
            // 구분선 위/미주 사이/구분선 아래가 모두 0에 가까운 미주는 새 문항
            // 제목 앞 저장 vpos gap이 이전 단 재배치 흔적으로 남을 수 있다.
            // 한컴처럼 직전 tail 바로 다음 순차 위치를 따르고, 후속 문항도 같은
            // 기준으로 흐르도록 아래에서 vpos base를 함께 옮긴다.
            y_offset
        } else if compact_endnote_large_empty_spacer_collapse {
            // 큰 미주 사이 문서의 단 하단에서 빈 spacer 문단이 이미 한 줄 높이를
            // 만들었는데, 주입된 line_spacing까지 그대로 소비하면 다음 문항 제목이
            // 한컴/PDF보다 한 note 간격만큼 내려간다. 빈 줄은 유지하고 주입된
            // "미주 사이" trailing만 접어 현재 단의 문항 흐름을 맞춘다.
            (y_offset - prev_line_spacing_px - 4.0)
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_large_between_title_tail_backtrack {
            // 보이는 구분선 + 큰 "미주 사이"에서 직전 spacer의 주입 gap과
            // 저장 vpos가 동시에 존재하면 단 하단 제목/본문이 한 줄가량 내려간다.
            // 저장 vpos가 직전 콘텐츠 바닥을 침범하지 않고 frame 안쪽을 가리키는
            // 경우에는 그 위치를 공통 기준으로 삼아 뒤 본문도 함께 끌어올린다.
            end_y.max(prev_content_floor_y).min(y_offset)
        } else if compact_no_separator_large_title_tail_gap {
            (y_offset - prev_line_spacing_px * 0.25 - curr_sb)
                .max(prev_content_floor_y)
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_zero_gap_text_floor {
            // 0mm 미주의 일반 텍스트 연속 문단은 저장 vpos가 실제 렌더 하단보다
            // 위를 가리키는 경우가 있다. 제목/수식 tail 특수 보정이 아닌 일반
            // 텍스트에서는 직전 TextLine bbox 하단을 최소 시작점으로 보존한다.
            prev_content_floor_y.max(self.col_area_y).min(y_offset)
        } else if hwpx_page_start_stale_forward {
            y_offset
        } else if compact_endnote_large_gap_body_stale_forward {
            // 큰 미주 사이 문서의 본문 중간 텍스트는 저장 vpos가 이전 제목/수식
            // 그룹의 절대 위치 흔적으로 남아 순차 y보다 한 note 간격 이상 앞으로
            // 튈 수 있다. 이 경우 한컴처럼 순차 흐름을 유지하고 base만 보정한다.
            y_offset
        } else if compact_endnote_page_title_body_stale_forward {
            // page-path에서 새 문항 제목은 이미 올바른 tail 위치에 있고, 바로
            // 뒤 본문만 stale-forward vpos로 내려간 경우다. 본문은 제목 뒤
            // 순차 gap으로 붙이고 base를 옮겨 다음 풀이도 같은 기준을 따른다.
            y_offset + title_body_gap
        } else if compact_endnote_page_title_mid_stale_gap {
            // 보이는 구분선 + compact 미주의 중하단 제목은 저장 vpos의
            // stale-forward 간격을 한컴처럼 한 note gap만 접어 배치한다.
            (y_offset - prev_line_spacing_px)
                .max(prev_content_floor_y)
                .max(self.col_area_y)
                .min(y_offset)
        } else if compact_endnote_page_title_default_mid_gap {
            // 직전 줄이 기본 lineSpacing만 들고 있는 page-path 중단 제목은
            // 저장 vpos forward를 그대로 쓰면 `미주 사이`가 과대해진다.
            // 순차 y 뒤에 공식 미주 사이에서 이미 소비된 lineSpacing만 뺀
            // gap을 보존해 한컴/PDF의 중단 제목 위치에 맞춘다.
            let target_gap =
                hwpunit_to_px(self.endnote_between_notes_hu, self.dpi) - prev_line_spacing_px;
            (y_offset + target_gap.max(0.0))
                .max(prev_content_floor_y)
                .max(self.col_area_y)
                .min(end_y)
        } else if compact_endnote_page_tail_backtrack {
            // page-path 하단 tail은 frame 안에 남기기 위해 저장 vpos를 따르되,
            // 이전 텍스트 line의 실제 하단을 깊게 침범하면 문20처럼 본문/수식이
            // 겹친다. 이전 line 하단보다 위로 올라가지 않게 한다.
            end_y.max(prev_content_bottom_y).min(y_offset)
        } else if compact_endnote_text_after_tall_tail_backtrack {
            let mut prev_floor = measured_prev_content_bottom_y
                .map(|y| y + 0.25)
                .unwrap_or(prev_content_bottom_y);
            if para_has_equation_only(prev_para) {
                let inferred_extra =
                    hwpunit_to_px((seg.line_height - seg.line_spacing).max(0), self.dpi).min(1.8);
                let equation_line_floor = prev_content_bottom_y + inferred_extra;
                prev_floor = prev_floor.max(equation_line_floor);
            }
            end_y.max(prev_floor).min(y_offset)
        } else if compact_endnote_question_title_bottom_fit {
            // 큰 미주 사이 문서에서는 새 문항 제목 1줄만 단 하단에 남기고
            // 본문은 다음 단으로 넘기는 저장본이 있다. 이때 stale-forward vpos는
            // 버리되, 순차 y가 frame을 조금 넘으면 제목 visual line-height만큼
            // 하단 안쪽으로 당겨 한컴/PDF처럼 제목 tail을 보존한다. 제목 바로
            // 다음 첫 줄까지 하단 frame에 걸리는 케이스가 있어 여유를 조금 둔다. 반환값은
            // paragraph top이므로 layout에서 다시 더해지는 spacing_before를 뺀다.
            if self.endnote_between_notes_hu == 0
                && para_has_equation_only(prev_para)
                && prev_content_bottom_y > col_bottom - 24.0
            {
                // 0mm 미주에서 작은 equation-only 결과식 바로 뒤 제목은 내부 여유를
                // 더 빼면 결과식과 같은 줄처럼 붙는다. 순차 y를 유지하면 제목의
                // 실제 visual line은 frame 안쪽에서 결과식 뒤에 놓인다.
                y_offset
            } else {
                (col_bottom - current_line_height_px - 11.0 - curr_sb)
                    .max(prev_content_bottom_y - curr_sb - 4.0)
                    .max(self.col_area_y)
                    .min(y_offset)
            }
        } else if compact_endnote_page_no_separator_tail_pullup {
            // 렌더용 lineSeg를 위로 당긴 page-path 한 줄 tail은 저장 end_y가
            // 의도한 위치다. 여기서 순차 y_offset을 고르면 127~129 같은 마지막
            // 번호 묶음이 frame 아래로 잘린다.
            end_y.max(self.col_area_y).min(y_offset)
        } else if compact_endnote_single_line_tail_backtrack {
            end_y
        } else if compact_endnote_title_tail_backtrack {
            // 제목 다음 본문을 너무 위로 당기면 제목 bbox와 첫 줄이 겹친다.
            // 저장 vpos backtrack은 존중하되, 직전 제목의 실제 하단 아래에서만
            // 시작하도록 제한한다.
            let capped = y_offset - (y_offset - end_y).min(16.0);
            let floor = measured_prev_content_bottom_y
                .map(|y| y + 2.0)
                .unwrap_or(self.col_area_y);
            capped.max(floor).min(y_offset)
        } else if let Some(y) = title_body_gap_y {
            y
        } else if self.suppress_large_forward_jump && vpos_rewind && end_y < prev_content_floor_y {
            // compact 미주의 vpos rewind가 직전 줄의 실제 콘텐츠 하단을 침범하면
            // 저장 vpos가 같은 단의 재배치 흔적으로 남은 것이다. 이 경우 순차 y를
            // 유지해야 문항 tail 본문이나 TAC 그림이 앞줄 위로 겹치지 않는다.
            y_offset
        } else if (applied || compact_endnote_deep_backtrack || compact_endnote_safe_vpos_backtrack)
            && !stale_forward
            && !compact_endnote_new_note_jump
            && !compact_endnote_tac_picture_gap
        {
            end_y
        } else if compact_endnote_new_note_jump {
            bottom_new_note_gap_cap.unwrap_or(y_offset)
        } else if let Some(y) = stale_note_gap_y {
            y
        } else {
            y_offset
        };
        // [#6550] 새 문항 제목을 **직전 미주의 콘텐츠 하단 위**로 스냅하면 앞 풀이의
        // 마지막 줄과 겹친다(2023-09 18쪽 문26: 흐름 1044.3 → 저장 1035.9, 앞 줄 하단
        // 1043.9 — `overlap 142.51×11.63px` + `text-overlap` 7건).
        //
        // 저장 vpos 를 따르는 보정들은 프레임 맞춤이 목적이지 겹침 허가가 아니다. 흐름이
        // 이미 앞 콘텐츠 아래에 있을 때만(= 되감김이 아니라 스냅이 만든 침범일 때만)
        // 바닥을 둔다. 흐름 자체가 위에 있으면 종전대로 둔다 — 그건 다른 축이다.
        //
        // ⚠ 범위는 **기본 「미주 사이」(≤1984HU) + 보통 높이 tail** 로만 좁힌다.
        //   · 큰 미주 사이(5669HU)는 spacer 가 만든 trailing y 를 일부러 접는다
        //     (`..._large_empty_spacer_collapses_trailing_gap_at_bottom`)
        //   · 큰 수식/inline tail(lh>1500) 뒤 제목은 제한 폭 backtrack 이 계약이다
        //     (`..._question_title_after_tall_tail_limited_backtrack`, #1284 PDF 핀)
        if self.suppress_large_forward_jump
            && current_is_endnote_title
            && !follows_tall_inline_item
            && self.endnote_between_notes_hu > 0
            && self.endnote_between_notes_hu <= super::layout::ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU
            && result < prev_content_floor_y
            && y_offset >= prev_content_floor_y
        {
            result = prev_content_floor_y.min(y_offset);
        }
        if compact_endnote_zero_gap_text_floor && result > end_y + 0.5 {
            self.shift_vpos_base_for_rendered_delta(result - end_y);
        }
        if compact_endnote_text_after_lazy_tall_equation_floor {
            let stored_continuous = curr_first_vpos == Some(prev_vpos_end)
                && !prev_para.stored_text_partition_is_dirty()
                && seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && paragraphs.get(item_para).is_some_and(|paragraph| {
                    !paragraph.stored_text_partition_is_dirty()
                        && paragraph.line_segs.first().is_some_and(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                });
            if let Some(bottom) = measured_prev_content_bottom_y.filter(|_| stored_continuous) {
                // 저장 다음 원점이 실제 수식 줄+간격의 끝과 연속이면 그 점유
                // 결과를 소비한다. 수식 높이의 임의 비율을 빈 밴드로 더하지 않는다.
                result = result.max(bottom);
            } else {
                let inferred_extra =
                    hwpunit_to_px((seg.line_height - seg.line_spacing).max(0), self.dpi) * 0.4;
                result = result.max(prev_content_bottom_y + inferred_extra + 0.25);
            }
        }
        let compact_endnote_zero_gap_title_boundary_applied = if self.suppress_large_forward_jump
            && current_is_endnote_title
            && self.endnote_between_notes_hu == 0
            && !vpos_rewind
            && seg.line_spacing > 0
            && seg.line_spacing <= 800
            && (result - y_offset).abs() <= 0.5
            && !compact_endnote_zero_gap_title_forward
            && !compact_endnote_title_bottom_backtrack
            && !compact_endnote_question_title_bottom_fit
            && !compact_endnote_question_title_tail_backtrack
            && !compact_endnote_question_title_tail_soft_backtrack
            && !compact_endnote_question_title_after_tall_tail_backtrack
            && !compact_endnote_question_title_after_tall_mid_backtrack
            && !compact_endnote_question_title_after_tall_regular_gap
            && !compact_endnote_question_title_after_tall_upper_flow
        {
            // 0/0/0 미주의 새 문항 경계에서는 저장 vpos가 직전 문단의
            // trailing line_spacing을 포함한 연속값으로 기록될 수 있다. 미주
            // 사이가 0mm이면 한컴은 이 trailing을 다음 문항 제목 앞 공백으로
            // 쓰지 않으므로, 실제 콘텐츠 하단을 침범하지 않는 범위에서 한
            // 줄 gap을 접고 후속 vpos 기준도 함께 이동한다.
            let compacted = (result - prev_line_spacing_px)
                .max(prev_content_floor_y)
                .max(self.col_area_y);
            if compacted < result - 0.5 {
                result = compacted;
                true
            } else {
                false
            }
        } else {
            false
        };
        if (compact_endnote_title_bottom_backtrack
            || compact_endnote_question_title_after_tall_regular_gap
            || compact_endnote_question_title_after_tall_upper_flow
            || compact_endnote_zero_gap_title_forward
            || compact_endnote_zero_gap_title_boundary_applied
            || compact_endnote_page_title_default_mid_gap)
            && result < end_y - 0.5
        {
            let base_delta_hu = ((end_y - result) / self.dpi * 7200.0).round() as i32;
            if base_delta_hu != 0 {
                if is_page_path {
                    self.vpos_page_base = Some(base + base_delta_hu);
                } else {
                    self.vpos_lazy_base = Some(base + base_delta_hu);
                }
            }
        }
        if compact_endnote_question_title_after_tall_mid_backtrack && result > end_y + 0.5 {
            let base_delta_hu = ((end_y - result) / self.dpi * 7200.0).round() as i32;
            if base_delta_hu != 0 {
                if is_page_path {
                    self.vpos_page_base = Some(base + base_delta_hu);
                } else {
                    self.vpos_lazy_base = Some(base + base_delta_hu);
                }
            }
        }
        self.last_compacted_endnote_title_gap = compact_endnote_new_note_jump
            && bottom_new_note_gap_cap
                .map(|cap| end_y - cap > 8.0)
                .unwrap_or(false)
            || compact_no_separator_large_title_tail_gap;
        if std::env::var("RHWP_VPOS_DEBUG").is_ok() {
            if current_is_endnote_title {
                eprintln!(
                    "VPOS_NOTE_GAP pi={} gap_hu={} prev_content={:?} prev_flow={:?} gap_cap={:?} tall={} carries_gap={} title_regular={} title_upper={} page_mid={} page_default={}",
                    item_para, self.endnote_between_notes_hu, measured_prev_content_bottom_y,
                    self.prev_item_flow_line_bottom_y, bottom_new_note_gap_cap,
                    follows_tall_inline_item, prev_line_carries_note_gap,
                    compact_endnote_question_title_after_tall_regular_gap,
                    compact_endnote_question_title_after_tall_upper_flow,
                    compact_endnote_page_title_mid_stale_gap,
                    compact_endnote_page_title_default_mid_gap,
                );
            }
            let path = if is_page_path { "page" } else { "lazy" };
            eprintln!(
                "VPOS_CORR: path={} pi={} prev_pi={} prev_vpos={} prev_lh={} prev_ls={} vpos_end={} base={} col_y={:.17} y_in={:.17} end_y={:.17} result={:.17} stale_forward={} large_gap_body_stale={} current_title={} title_bottom={} page_tail={} single_tail={} zero_gap_title={} compact_new_note={} compact_stale_note_gap={} compact_tac_pic_gap={} compact_bottom_rewind={} compact_deep_backtrack={} compact_safe_backtrack={} applied={}",
                path, item_para, prev_pi, seg.vertical_pos, seg.line_height, seg.line_spacing,
                vpos_end, base, self.col_area_y, y_offset, end_y, result, stale_forward,
                compact_endnote_large_gap_body_stale_forward, current_is_endnote_title, compact_endnote_title_bottom_backtrack,
                compact_endnote_page_tail_backtrack,
                compact_endnote_single_line_tail_backtrack,
                compact_endnote_zero_gap_title_forward,
                compact_endnote_new_note_jump, compact_endnote_stale_note_gap,
                compact_endnote_tac_picture_gap, compact_endnote_bottom_rewind,
                compact_endnote_deep_backtrack, compact_endnote_safe_vpos_backtrack,
                (applied || compact_endnote_deep_backtrack || compact_endnote_safe_vpos_backtrack) && !stale_forward && !compact_endnote_new_note_jump && !compact_endnote_tac_picture_gap,
            );
        }
        let prev_is_multiline = prev_para.line_segs.len() > 1;
        let stored_gap_px = result - y_offset;
        // [Task #1256/#1261] 단일 줄 prev(빈 separator)로 끝나는 미주 제목 경계: y_offset 은
        // typeset 이 주입한 between-notes trailing 을 이미 포함한다. applied/
        // safe_vpos_backtrack 이 그보다 위로 당기는 경우뿐 아니라, page-path vpos 가 소폭
        // 아래로 미는 경우도 y_offset 을 유지해야 한다. 그렇지 않으면 `미주 사이`가 두 번
        // 적용되어 다음 제목들이 아래로 누적 밀린다(미주사이20 p10 문10→문12 overflow).
        // 기준을 y_offset 으로 유지하고, 차이만큼 활성 vpos base 를 이동해 후속 미주 항목이
        // 동일 기준을 따르게 한다. 다줄 prev(문22)는 y_offset 이 between-notes 를 못 가지는
        // 별개 경로라 아래 #1246 rescue(+prev_ls)가 담당.
        let injected_between_notes =
            self.endnote_between_notes_hu > 0 && seg.line_spacing >= self.endnote_between_notes_hu;
        // 실제 마지막 줄 점유 뒤의 간격이 순차 흐름에 이미 예약됐으면,
        // 새 미주 저장 원점의 전방 이동으로 같은 간격을 다시 소비하지 않는다.
        let measured_gap_already_reserved = measured_prev_occupied_end_y.is_some_and(|bottom| {
            super::endnote_spacing::gap_is_reserved(y_offset, bottom, prev_line_spacing_px)
        });
        let legacy_single_line_gap_keep = !compact_endnote_question_title_tail_backtrack
            && !compact_endnote_question_title_tail_soft_backtrack
            && !compact_endnote_question_title_after_tall_tail_backtrack
            && !compact_endnote_question_title_after_tall_mid_backtrack
            && !compact_endnote_question_title_after_tall_regular_gap
            && !compact_endnote_title_bottom_backtrack
            && !compact_endnote_large_empty_spacer_collapse
            && !compact_endnote_large_between_title_tail_backtrack
            && !compact_no_separator_large_title_tail_gap
            && !prev_is_multiline
            && (stored_gap_px < -0.5
                || (stored_gap_px > 0.5
                    && (self.endnote_between_notes_hu > 3000 || measured_gap_already_reserved)));
        if injected_between_notes
            && compact_endnote_question_title
            && !vpos_rewind
            && (measured_gap_already_reserved || legacy_single_line_gap_keep)
        {
            // 실제 점유 뒤에 설정 간격이 이미 있으면 하단 backtrack도 그
            // 간격을 없앨 근거가 아니다. fit과 paint가 같은 순차 원점을 쓴다.
            // 최종 제목 원점을 보존할 때 기준은 기존 저장 목표 end_y다.
            // 중간 result에 더한 gap 보정은 이 반환에서 쓰지 않으므로,
            // 그것을 기준으로 base를 덮어쓰면 뒤 본문의 상대 간격이 줄어든다.
            let delta_hu = ((end_y - y_offset) / self.dpi * 7200.0).round() as i32;
            if delta_hu != 0 {
                if is_page_path {
                    self.vpos_page_base = Some(base + delta_hu);
                } else {
                    self.vpos_lazy_base = Some(base + delta_hu);
                }
            }
            return y_offset;
        }
        // [Task #1246] 미주 사이 min-gap: 새 미주 제목이 forward 흐름인데 between-notes 간격을
        // 확보하지 못하면(다줄 풀이로 끝나는 미주 → 직전 다줄 문단 마지막 줄 trailing 이 render
        // 에서 누락 → gap≈0, 문22) 직전 줄간격(주입된 between_notes)만큼 끌어올린다.
        // - 다줄 prev 한정: 단일줄 prev 는 위 #1256 분기가 y_offset(주입 7mm 포함) 유지로 처리.
        // - 이미 충분한 간격(result >= y_offset + prev_ls, 3-09월 문15 등)은 무변경(max 의미).
        // - backtrack/rewind 류(result < y_offset)는 위 분기가 의도 선택한 값이므로 제외.
        // #1238 render-클램프가 침범하던 #1209 safe-vpos-backtrack 과 양립(여기선 forward 만).
        // 핵심: stored vpos 가 gap 을 거의 안 주는 경우(≈0)만 보정한다. 다줄 풀이로 끝나는 미주의
        // 마지막 줄 trailing 이 render 에서 누락되어 gap≈0 이 된 케이스(문22)가 대상.
        // stored vpos 가 의도적으로 작은 gap(예: 문13 ~12px)을 인코딩한 경우는 존중(over-lift 방지).
        if self.endnote_between_notes_hu > 0
            && compact_endnote_question_title
            && !vpos_rewind
            && prev_is_multiline
            && (-0.5..4.0).contains(&stored_gap_px)
        {
            return y_offset + prev_line_spacing_px;
        }
        // [Task #1811] 합성 seg(구현 속성 bit31) 뒤의 저장 vpos 는 **전방 이동의 근거가
        // 아니다**. 되감기(result < y_offset)는 sequential 이 앞서 나갔을 때의 재동기화로
        // 허용한다.
        //
        // 종전 v2 는 48px 넘는 전방 점프를 "구조적 재앵커"로 허용했다(seoul_1006 HWP↔HWPX
        // 왕복 쪽나눔 수렴 근거). 그러나 합성 줄 문단은 저장 당시와 내용·줄 수가 달라졌다는
        // 표지이고(가림 처리한 결재문서는 가린 문단에 bit31 을 달고 줄 수가 줄어든다), 그
        // 뒤 문단의 저장 vpos 는 옛 줄 수로 잰 좌표다. 한/글은 이 간격을 재현하지 않는다 —
        // 정본 PDF 대조 240문서에서 크기 제한을 없애면 개선 3쪽(53.5→0.7, 240.9→3.2,
        // 295.0→7.2px)·악화 0, 36457457 은 8→7쪽으로 한/글 쪽수와 같아진다.
        if synthetic_prev_seg && result > y_offset + 0.5 {
            // A shape-only row revalidated in its saved frame is already in the rebuilt
            // body axis. If paint has yet to consume that row, the shifted saved successor
            // can account for its advance on the same page without rebasing the ladder.
            let follows_revalidated_inline_row = is_page_path
                && !self.session_edited
                && prev_para.source_terminal_inline_shape_line.is_some()
                && item_para == prev_pi + 1
                && result - y_offset
                    <= hwpunit_to_px(seg.line_height.saturating_add(seg.line_spacing), self.dpi)
                        + self.dpi / 7200.0
                && paragraphs.get(item_para).is_some_and(|current| {
                    current.column_type == crate::model::paragraph::ColumnBreakType::None
                        && !current.stored_text_partition_is_dirty()
                        && current.line_segs.first().is_some_and(|first| {
                            first.vertical_pos == vpos_end
                                && first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && current
                                    .source_line_seg_vertical_pos
                                    .as_ref()
                                    .and_then(|source| source.first())
                                    .is_some_and(|&original| original < first.vertical_pos)
                        })
                });
            // 문단이 자기 그림 아래에 글줄을 두면 그 간격은 옛 줄 수가 남긴 것이 아니라 그림 높이다.
            // 버리면 그림이 흐름에서 자리를 차지하지 않아 뒤 내용이 쪽을 넘긴다.
            let holds_own_band = item_para == prev_pi + 1
                && paragraphs
                    .get(item_para)
                    .and_then(crate::renderer::layout::stored_own_band_first_line_origin_hu)
                    .is_some_and(|origin| (origin - prev_vpos_end).abs() <= OWN_BAND_ROUNDING_HU);
            if follows_revalidated_inline_row || holds_own_band {
                return result;
            }
            // 거부한 합성 줄의 원점을 다음 저장 문단으로 넘기지 않는다.
            // 현재 줄은 실제 흐름에 남았으므로 같은 사다리의 후속 상대 좌표도
            // 이 원점에서 이어져야 한다. 커서만 되돌리면 다음 저장 줄에서
            // 방금 거부한 전방 간격이 다시 적용된다.
            self.shift_vpos_base_for_rendered_backtrack(result - y_offset);
            self.synthetic_forward_rejected_hu +=
                ((result - y_offset) / self.dpi * 7200.0).round().max(0.0) as i32;
            if std::env::var("RHWP_VPOS_DEBUG").is_ok() {
                eprintln!(
                    "VPOS_SYNTH_FWD_SKIP: pi={} prev_pi={} y_in={:.2} result={:.2}",
                    item_para, prev_pi, y_offset, result,
                );
            }
            return y_offset;
        }
        // [편집 세션] 전방 점프 목적지가 쪽 말미(하단 15%)면 낡은 저장 좌표다 —
        // fresh 흐름을 유지한다. 같은 쪽 소폭 재동기화(상단·중단)는 종전대로.
        // 앞 문단에 바로 이어 적힌 자리는 낡은 좌표가 아닐 수 있다. 함께 옮겼거나, 앞 문단에서 덜어 둔 줄간격만큼만
        // 내려가거나, 앞 문단도 흐름에서 같은 거리만큼 내려왔으면 받아들인다. 버리면 그 거리가 흐름에서 사라져
        // 넘치는 줄이 이 쪽에 남거나 앞줄과 겹친다.
        let forward = result - y_offset;
        let moved_together = prev_para.stored_flow_shifted
            && paragraphs
                .get(item_para)
                .is_some_and(|para| para.stored_flow_shifted);
        let trailing_only = prev_para.line_segs.last().is_some_and(|line| {
            forward <= crate::renderer::hwpunit_to_px(line.line_spacing.max(0) + 2, self.dpi)
        });
        let same_as_previous = self
            .accepted_forward
            .is_some_and(|(para, accepted)| para == prev_pi && (forward - accepted).abs() <= 0.5);
        let continues_previous = item_para == prev_pi + 1
            && curr_first_vpos.is_some_and(|start| {
                let spacing = |index: usize| {
                    paragraphs
                        .get(index)
                        .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                };
                let gap = spacing(prev_pi).map_or(0.0, |style| style.spacing_after)
                    + spacing(item_para).map_or(0.0, |style| style.spacing_before);
                let gap = crate::renderer::px_to_hwpunit(gap, self.dpi);
                // 자기 그림 아래에 놓인 글줄은 앞 문단 끝에서 그 그림만큼 내려간다.
                let below_own_object = paragraphs
                    .get(item_para)
                    .and_then(crate::renderer::composer::para_topbottom_object_extent)
                    .filter(|&extent| extent > gap)
                    .is_some_and(|extent| (start - prev_vpos_end - extent).abs() <= 2);
                // 편집으로 옮긴 글줄이 꼭 그림 아래에 있으면 앞 문단이 옮겨지지 않았어도 지금 자리다.
                let moved = paragraphs
                    .get(item_para)
                    .is_some_and(|para| para.stored_flow_shifted);
                (moved && below_own_object)
                    || (moved_together || trailing_only || same_as_previous)
                        && (below_own_object || (start - prev_vpos_end - gap).abs() <= 2)
            });
        if self.session_edited
            && !continues_previous
            && result > y_offset
            && result > self.col_area_y + self.col_area_height * 0.85
        {
            return y_offset;
        }
        self.accepted_forward = Some((item_para, forward));
        result
    }

    fn rebase_after_empty_prefix(
        &mut self,
        y: f64,
        current: usize,
        previous: usize,
        paragraphs: &[Paragraph],
    ) -> bool {
        let Some(para) = paragraphs.get(current) else {
            return false;
        };
        if current != previous + 1
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || para
                .line_segs
                .first()
                .is_none_or(|seg| seg.vertical_pos != 0)
            || y <= self.col_anchor_y
        {
            return false;
        }
        let Some(origin) = self
            .stored_column_origin
            .map(|(raw, _)| raw)
            .or(self.vpos_page_base)
            .or(self.vpos_lazy_base)
            .filter(|raw| *raw > 0)
        else {
            return false;
        };
        let begins_at_empty = paragraphs[..current]
            .iter()
            .rev()
            .take_while(|p| {
                p.text.is_empty()
                    && p.controls.is_empty()
                    && p.column_type == crate::model::paragraph::ColumnBreakType::None
            })
            .any(|p| {
                p.line_segs
                    .first()
                    .is_some_and(|seg| seg.vertical_pos == origin)
            });
        if !begins_at_empty {
            return false;
        }
        let offset = crate::renderer::px_to_hwpunit(y - self.col_anchor_y, self.dpi);
        self.vpos_page_base = Some(-offset);
        self.vpos_lazy_base = None;
        true
    }

    /// 활성 base 로 사영한 저장-사다리 기대 y. 렌더 점프가 사다리에 이미
    /// 인코딩된 공간인지(기준점 이동 불필요) 가리는 데 쓴다 (#4533 2135039).
    pub(crate) fn ladder_expected_y(&self, col_y: f64, first_vpos: i32) -> Option<f64> {
        let base = self.vpos_page_base.or(self.vpos_lazy_base)?;
        Some(col_y + hwpunit_to_px(first_vpos - base, self.dpi))
    }

    /// 이미 계산된 vpos 기준 y보다 실제 렌더 y를 아래로 밀었을 때, 후속 항목도
    /// 같은 시각 기준을 따르도록 활성 vpos base를 반대로 이동한다.
    pub(crate) fn shift_vpos_base_for_rendered_delta(&mut self, delta_px: f64) {
        if delta_px <= 0.0 {
            return;
        }
        let delta_hu = (delta_px / self.dpi * 7200.0).round() as i32;
        if delta_hu <= 0 {
            return;
        }
        if let Some(base) = self.vpos_page_base {
            self.vpos_page_base = Some(base - delta_hu);
        } else if let Some(base) = self.vpos_lazy_base {
            self.vpos_lazy_base = Some(base - delta_hu);
        }
    }

    /// [#4613 · #4599 밴드-플로우] 렌더가 저장 사다리보다 `delta_px` 만큼 **뒤로**(위로) 배치된
    /// 경우의 역보정 — 낡은 사다리 전방 스냅을 기각해 줄을 자리차지 표 위 틈에 남길 때,
    /// 후속 문단의 사다리 목표가 함께 위로 이동해야 상대 간격이 유지된다.
    /// `shift_vpos_base_for_rendered_delta`(전방 밀림, base 감소)의 대칭이다.
    pub(crate) fn shift_vpos_base_for_rendered_backtrack(&mut self, delta_px: f64) {
        if delta_px <= 0.0 {
            return;
        }
        let delta_hu = (delta_px / self.dpi * 7200.0).round() as i32;
        if delta_hu <= 0 {
            return;
        }
        if let Some(base) = self.vpos_page_base {
            self.vpos_page_base = Some(base + delta_hu);
        } else if let Some(base) = self.vpos_lazy_base {
            self.vpos_lazy_base = Some(base + delta_hu);
        }
    }
}

/// [#4613 · #4599 밴드-플로우] 낡은 사다리의 전방 스냅을 기각하고 줄을 자리차지 표 위 틈에
/// 남기는가. 측정과 배치가 이 판정 하나를 소비한다.
///
/// 한글 2022 는 자리차지 표 위 틈에 들어가는 줄을 틈에 두는데, 구세대 한글이 저장한 사다리는
/// 그 줄을 표 아래에 둔 채다(36477266 p2: pi5 저장 Δv=259px = 표 아래, PDF y=369 = 표 위 틈).
/// 순차 흐름에서 줄 전체가 표 위에 들어가는 단일 줄 문단을 사다리가 밴드 안/아래로 보내면 스냅을
/// 버린다. 빈 줄도 틈에 남는다 — 36483048 5쪽은 표 앞 빈 줄과 「□ 제출양식」 줄을 모두 표 위
/// 틈에 둔다. 빈 줄을 빼면 그 줄이 표 아래로 점프하고 뒤 줄까지 끌려간다.
///
/// 틈이 비어 있다는 증거로 직전 항목이 밴드 소유 문단의 줄이어야 한다. 쪽 위처럼 틈을 이미 다른
/// 항목이 차지한 형상에서 기각하면 줄이 그 위에 겹친다(36425171 p4 pi17).
///
/// `bands` 는 본문을 막는 밴드의 `(소유 문단, 위끝)` 이고 `previous_line_owner` 는 직전 글줄
/// 항목의 문단이다. 좌표는 `flow_y`·`snapped_y`·`bands` 가 같은 축이면 된다.
pub(crate) fn stale_snap_stays_above_band(
    para: &Paragraph,
    item_para: usize,
    flow_y: f64,
    snapped_y: f64,
    bands: impl Iterator<Item = (usize, f64)>,
    previous_line_owner: Option<usize>,
    dpi: f64,
) -> bool {
    /// 이 값 이하의 스냅은 사다리 재동기화이지 밴드 건너뛰기가 아니다.
    const MIN_FORWARD_SNAP_PX: f64 = 8.0;
    if snapped_y <= flow_y + MIN_FORWARD_SNAP_PX {
        return false;
    }
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    if line.line_height <= 0 {
        return false;
    }
    let line_height = hwpunit_to_px(line.line_height, dpi);
    let Some(previous_line_owner) = previous_line_owner else {
        return false;
    };
    bands.into_iter().any(|(owner, top)| {
        owner < item_para
            && owner == previous_line_owner
            && flow_y + line_height <= top + 0.5
            && snapped_y + 0.5 >= top
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::LineSeg;
    use crate::renderer::style_resolver::ResolvedParaStyle;

    /// [#4626] 글자처럼 취급하는 도형 하나만 든 문단.
    fn tac_shape_para(text: &str) -> Paragraph {
        use crate::model::shape::{RectangleShape, ShapeObject};
        let mut rect = RectangleShape::default();
        rect.common.treat_as_char = true;
        Paragraph {
            text: text.to_string(),
            controls: vec![Control::Shape(Box::new(ShapeObject::Rectangle(rect)))],
            ..Default::default()
        }
    }

    /// 도형만 있는 문단의 **표준형**은 `text == "\u{FFFC}"` 다. 종전 판정은
    /// `trim()` 이 개체 대체 문자를 공백으로 보지 않아 여기서 `false` 를 냈고,
    /// `typeset.rs` 의 동명 술어(`true`)와 정면으로 어긋났다.
    #[test]
    fn object_replacement_only_para_is_treat_as_char_picture_only() {
        assert!(
            para_is_treat_as_char_picture_only(&tac_shape_para("\u{FFFC}")),
            "개체 대체 문자만 있는 문단을 도형 전용으로 보지 않았다"
        );
    }

    /// 같은 파일의 형제 술어와 같은 답을 내야 한다 — 빈 텍스트 판정의 단일 정의.
    #[test]
    fn empty_and_control_only_paras_agree_with_visible_text_helper() {
        for text in ["", "\u{FFFC}", "\u{FFFC}\u{FFFC}", "\u{000D}"] {
            let para = tac_shape_para(text);
            assert_eq!(
                para_is_treat_as_char_picture_only(&para),
                !para_has_visible_text(&para),
                "text={text:?} 에서 빈 텍스트 판정이 갈렸다"
            );
        }
    }

    /// 실제 글자가 있으면 도형 전용이 아니다.
    #[test]
    fn para_with_real_text_is_not_treat_as_char_picture_only() {
        assert!(!para_is_treat_as_char_picture_only(&tac_shape_para("가")));
        assert!(!para_is_treat_as_char_picture_only(&tac_shape_para(
            "\u{FFFC}가"
        )));
    }

    /// 도형이 없으면 텍스트가 비어도 도형 전용이 아니다.
    #[test]
    fn para_without_treat_as_char_shape_is_not_picture_only() {
        let para = Paragraph {
            text: "\u{FFFC}".to_string(),
            ..Default::default()
        };
        assert!(!para_is_treat_as_char_picture_only(&para));
    }

    // DPI=96 → 75 HWPUNIT = 1px (1 inch = 7200 HU = 96px). 손계산 정합용.
    const DPI: f64 = 96.0;
    const COL_Y: f64 = 100.0;
    const COL_H: f64 = 900.0;

    fn para(para_shape_id: u16, vpos: i32, lh: i32, ls: i32, seg_w: i32) -> Paragraph {
        Paragraph {
            para_shape_id,
            line_segs: vec![LineSeg {
                vertical_pos: vpos,
                line_height: lh,
                line_spacing: ls,
                segment_width: seg_w,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn styles(spacing_before: f64) -> ResolvedStyleSet {
        ResolvedStyleSet {
            hwp3_variant: false,
            hft_ascii_halfwidth: false,
            para_styles: vec![ResolvedParaStyle {
                spacing_before,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn cursor(page_base: Option<i32>) -> HeightCursor {
        HeightCursor::new(
            DPI, COL_Y, COL_H, COL_Y, page_base, false, false, false, false,
        )
    }

    fn hwp3_origin_cursor(page_base: Option<i32>) -> HeightCursor {
        HeightCursor::new(
            DPI, COL_Y, COL_H, COL_Y, page_base, true, false, false, false,
        )
    }

    /// 미주 첫 문단(새 문항 제목)으로 표시한다 — 렌더의 `endnote_note_first_paras` 와 같은 소유 경계.
    fn mark_note_first(c: &mut HeightCursor, para_index: usize) {
        std::sync::Arc::make_mut(&mut c.endnote_note_first_paras).insert(para_index);
    }

    fn compact_endnote_cursor(page_base: Option<i32>) -> HeightCursor {
        HeightCursor::new(
            DPI, COL_Y, COL_H, COL_Y, page_base, false, false, false, true,
        )
    }

    /// 직전 문단이 없으면 보정하지 않는다.
    #[test]
    fn no_prev_para_passthrough() {
        let mut c = cursor(Some(0));
        let ps = vec![para(0, 2000, 1000, 0, 5000)];
        assert_eq!(c.vpos_adjust(90.0, 0, &ps, &styles(0.0)), 90.0);
    }

    /// 같은 문단(item==prev)이면 보정하지 않는다.
    #[test]
    fn same_para_passthrough() {
        let mut c = cursor(Some(0));
        c.prev_layout_para = Some(1);
        let ps = vec![para(0, 1000, 1000, 0, 5000), para(0, 2000, 1000, 0, 5000)];
        assert_eq!(c.vpos_adjust(123.0, 1, &ps, &styles(0.0)), 123.0);
    }

    /// 직전 항목이 분할 표였으면(#991) sequential 신뢰 — 보정 안 함.
    #[test]
    fn partial_table_bypass() {
        let mut c = cursor(Some(0));
        c.prev_layout_para = Some(0);
        c.prev_item_was_partial_table = true;
        let ps = vec![para(0, 1000, 1000, 0, 5000), para(0, 2000, 1000, 0, 5000)];
        assert_eq!(c.vpos_adjust(90.0, 1, &ps, &styles(0.0)), 90.0);
    }

    /// 직전 문단의 마지막 seg vpos==0(reset, prev_pi>0)이면 보정 안 함.
    #[test]
    fn vpos_reset_bypass() {
        let mut c = cursor(Some(0));
        c.prev_layout_para = Some(2);
        let ps = vec![
            para(0, 0, 0, 0, 0),
            para(0, 0, 0, 0, 0),
            para(0, 0, 1000, 0, 5000), // prev seg vpos==0, prev_pi=2>0
        ];
        // item_para=1: get(1)=일반. prev=2 의 seg.vpos==0 → bypass.
        assert_eq!(c.vpos_adjust(90.0, 1, &ps, &styles(0.0)), 90.0);
    }

    /// page_path: end_y = col_anchor_y + (vpos_end - base)*scale, 백워드 허용 내 적용.
    #[test]
    fn page_path_applied() {
        let mut c = cursor(Some(0)); // base=0, page_path
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 1000, 1000, 0, 5000), // prev: vpos_end=2000
            para(0, 2000, 1000, 0, 5000), // curr first vpos=2000 > 1000 → vpos_end=2000
        ];
        // raw_end_y = 100 + (2000-0)/75 = 126.6667, sb=0
        let got = c.vpos_adjust(90.0, 1, &ps, &styles(0.0));
        assert!((got - (100.0 + 2000.0 / 75.0)).abs() < 1e-6, "got={got}");
    }

    /// page_path + sb 사전 차감(#643): end_y 에서 spacing_before(px) 만큼 당겨짐.
    #[test]
    fn page_path_sb_prededuct() {
        let mut c = cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![para(0, 1000, 1000, 0, 5000), para(0, 2000, 1000, 0, 5000)];
        // curr_sb=10px → end_y = max(126.6667 - 10, col_y=100) = 116.6667
        let got = c.vpos_adjust(90.0, 1, &ps, &styles(10.0));
        assert!(
            (got - (100.0 + 2000.0 / 75.0 - 10.0)).abs() < 1e-6,
            "got={got}"
        );
    }

    /// HWP3-origin 흐름에서는 #1116 p3 3mm 격자 정합을 위해 sb 사전 차감을 생략한다.
    #[test]
    fn hwp3_origin_page_path_keeps_spacing_before_in_vpos() {
        let mut c = hwp3_origin_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![para(0, 1000, 1000, 0, 5000), para(0, 2000, 1000, 0, 5000)];
        let got = c.vpos_adjust(90.0, 1, &ps, &styles(10.0));
        assert!((got - (100.0 + 2000.0 / 75.0)).abs() < 1e-6, "got={got}");
    }

    /// lazy_path: page_base 없음 → sequential y 에서 lazy_base 역산, 이후 적용.
    #[test]
    fn lazy_path_applied_and_base_set() {
        let mut c = cursor(None); // page_base/lazy_base 모두 None
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 1000, 1000, 0, 5000), // prev_vpos_end=2000
            para(0, 2200, 1000, 0, 5000), // curr vpos=2200>1000 → vpos_end=2200
        ];
        // y_in=120: y_delta_hu=(120-100)*75=1500, lazy_base=2000-1500=500
        // anchor=col_y=100 (lazy): raw_end_y=100+(2200-500)/75=122.6667
        let got = c.vpos_adjust(120.0, 1, &ps, &styles(0.0));
        assert_eq!(c.vpos_lazy_base, Some(500));
        assert!((got - (100.0 + 1700.0 / 75.0)).abs() < 1e-6, "got={got}");

        // 실제 점유 끝116px와 순차 위치124px가 저장 간격8px 소비를 입증한다.
        let mut c = cursor(None);
        c.suppress_hwpx_stale_forward = true;
        c.prev_layout_para = Some(0);
        c.prev_item_flow_line_bottom_y = Some(116.0);
        c.stored_column_origin = Some((800, COL_Y));
        let ps = vec![para(0, 1000, 1000, 600, 5000), para(0, 2600, 1000, 0, 5000)];
        let got = c.vpos_adjust(124.0, 1, &ps, &styles(0.0));
        assert_eq!(c.vpos_lazy_base, Some(800));
        assert!((got - 124.0).abs() < 1e-6);

        // 실제 저장 줄에서 소비·연속성 근거가 없으면 누락 간격 bridge를 유지한다.
        // 합성 줄은 절대 저장 좌표가 아니다. #6101의 전체 시각 대조로 확인한
        // 재조판→저장 빈 줄 및 재조판 본문의 순차 흐름을 따로 검증한다.
        for case in 0..8 {
            let mut c = cursor(None);
            c.suppress_hwpx_stale_forward = true;
            c.prev_layout_para = Some(0);
            c.prev_item_flow_line_bottom_y = Some(116.0);
            c.stored_column_origin = Some((800, COL_Y));
            let mut ps = vec![para(0, 1000, 1000, 600, 5000), para(0, 2600, 1000, 0, 5000)];
            match case {
                0 => c.prev_item_flow_line_bottom_y = None,
                1 => c.prev_item_flow_line_bottom_y = Some(123.0),
                2 => ps[1].line_segs[0].vertical_pos = 2700,
                3 => ps[0].line_segs[0].tag |= LineSeg::TAG_IMPLEMENTATION_PROPERTY,
                4 => ps[1].line_segs[0].tag |= LineSeg::TAG_IMPLEMENTATION_PROPERTY,
                5 => c.session_edited = true,
                6 => c.stored_column_origin = None,
                7 => c.stored_column_origin = Some((500, COL_Y)),
                _ => unreachable!(),
            }
            let got = c.vpos_adjust(124.0, 1, &ps, &styles(0.0));
            let expected = match case {
                // 저장 빈 줄 2600HU를 현재 124px에 연결한다:
                // 2600-(124-100)*75=800HU. 합성 이전 줄의 간격은 더하지 않는다.
                3 => Some(800),
                // 현재 줄도 재조판이면 저장 기준을 만들지 않고 실제 흐름을 유지한다.
                4 => None,
                // 단 원점이 없어도 실제 줄 하단과 연속 줄이 이미 소비한 600HU를
                // 증명한다. 2600 - (124 - 100) * 75 = 800HU의 상대 기준이다.
                6 => Some(800),
                _ => Some(200),
            };
            assert_eq!(c.vpos_lazy_base, expected, "저장/재조판 경로{case}");
            if matches!(case, 3 | 4 | 6) {
                assert!((got - 124.0).abs() < 1e-6, "순차 흐름 경로{case}: {got}");
            }
        }
    }

    /// 백워드 클램프: end_y 가 y_offset-8px 미만이면 보정 거부(원 y 유지).
    #[test]
    fn backward_clamp_rejected() {
        let mut c = cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 50, 1000, 0, 5000),
            para(0, 100, 1000, 0, 5000), // curr vpos=100 → end_y≈101.33
        ];
        // y_in=500: end_y=100+100/75=101.33 < 500-8=492 → 미적용
        assert_eq!(c.vpos_adjust(500.0, 1, &ps, &styles(0.0)), 500.0);
    }

    /// Compact 미주 하단 rewind가 직전 콘텐츠 하단을 침범하지 않으면 저장 vpos를 존중한다.
    #[test]
    fn compact_endnote_bottom_rewind_uses_current_vpos_when_safe() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 55350, 900, 12000, 5000), // prev_content_bottom≈690, rewind → y=700
            para(0, 45000, 900, 0, 5000),     // rewind → y=700
        ];

        let got = c.vpos_adjust(850.0, 1, &ps, &styles(0.0));
        assert!((got - 700.0).abs() < 1e-6, "got={got}");
    }

    /// Compact 미주 하단 rewind가 직전 콘텐츠 하단 위로 올라가면 순차 y를 유지한다.
    #[test]
    fn compact_endnote_bottom_rewind_skips_when_crossing_previous_content() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 55350, 900, 0, 5000), // prev_content_bottom=y_offset
            para(0, 45000, 900, 0, 5000), // rewind → y=700, but crosses previous content
        ];

        let got = c.vpos_adjust(850.0, 1, &ps, &styles(0.0));
        assert!((got - 850.0).abs() < 1e-6, "got={got}");
    }

    /// 같은 compact 미주 되감김이라도 단 하단부가 아니면 기존 순차 흐름을 유지한다.
    #[test]
    fn compact_endnote_rewind_above_bottom_keeps_previous_vpos() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 44100, 900, 0, 5000), // prev_vpos_end=45000 → y=700
            para(0, 37500, 900, 0, 5000), // rewind → y=600, but above bottom band
        ];

        let got = c.vpos_adjust(700.0, 1, &ps, &styles(0.0));
        assert!((got - 700.0).abs() < 1e-6, "got={got}");
    }

    /// Compact 미주 하단에서 reset 없는 VPOS 후퇴가 80px 이내면 overflow 완화를 위해 적용한다.
    #[test]
    fn compact_endnote_deep_backtrack_uses_vpos_near_column_bottom() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 71900, 900, 6000, 5000), // prev_vpos_end=78800; spacing 안에서만 backtrack 허용
            para(0, 71950, 900, 0, 5000),    // curr advances, but VPOS target is behind y
        ];

        let got = c.vpos_adjust(980.0, 1, &ps, &styles(0.0));
        assert!(
            (got - (100.0 + (71950.0 - 6800.0) / 75.0)).abs() < 1e-6,
            "got={got}"
        );
    }

    /// Page-base가 이미 확정된 흐름에서는 같은 보정이 직전 줄과 겹칠 수 있어 적용하지 않는다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_page_path() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![para(0, 65000, 2700, 0, 5000), para(0, 66000, 900, 0, 5000)];

        let got = c.vpos_adjust(1005.0, 1, &ps, &styles(0.0));
        assert!((got - 1005.0).abs() < 1e-6, "got={got}");
    }

    /// 수식처럼 tall inline 항목 뒤에서는 되감김이 수식 bbox와 다음 문단을 겹치게 만든다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_after_tall_line() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let ps = vec![para(0, 70100, 2200, 0, 5000), para(0, 70150, 900, 0, 5000)];

        let got = c.vpos_adjust(1030.0, 1, &ps, &styles(0.0));
        assert!((got - 1030.0).abs() < 1e-6, "got={got}");
    }

    /// 새 미주 제목은 미주 사이 간격을 보존해야 하므로 deep backtrack 대상이 아니다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_new_note_title() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![para(0, 70100, 900, 0, 5000), para(0, 70150, 900, 0, 5000)];
        ps[1].text = "문11)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(1030.0, 1, &ps, &styles(0.0));
        assert!((got - 1030.0).abs() < 1e-6, "got={got}");
    }

    /// 실텍스트 뒤에서 직전 문단의 line spacing 안으로만 당겨지는 새 미주 제목은
    /// 하단 overflow 완화를 위해 허용한다.
    #[test]
    fn compact_endnote_deep_backtrack_allows_safe_new_note_title() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 70100, 900, 6000, 5000),
            para(0, 76100, 900, 0, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문30)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(980.0, 1, &ps, &styles(0.0));
        assert!(got < 980.0, "got={got}");
    }

    /// page-path 하단의 새 미주 제목도 저장 vpos가 32px 이내 위쪽을 가리키면
    /// 제목을 그 위치 근처로 되돌리되, 첫 본문 line과 겹치지 않도록 4px 여유를 둔다.
    #[test]
    fn compact_endnote_page_path_title_bottom_backtrack_allows_safe_title() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 61000, 2070, 1984, 5000),
            para(0, 62000, 900, 452, 5000),
        ];
        ps[0].text = "구하는 확률은".to_string();
        ps[1].text = "문29)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(946.0, 1, &ps, &styles(0.0));
        let expected = 100.0 + 62000.0 / 75.0 - 4.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// page-path 하단 tail backtrack은 frame 안에 남아야 하지만 직전 줄의
    /// 실제 콘텐츠 하단을 깊게 침범하면 문20처럼 본문 line과 다음 수식 line이 겹친다.
    #[test]
    fn compact_endnote_page_tail_backtrack_keeps_previous_content_bottom() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 65000, 900, 452, 5000),
            para(0, 66000, 900, 452, 5000),
        ];

        let got = c.vpos_adjust(1000.0, 1, &ps, &styles(0.0));
        let expected = 1000.0 - 452.0 / 75.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// page-path 하단에서 tall inline 뒤의 일반 텍스트도 저장 vpos가 안전한
    /// 위치를 가리키면 직전 콘텐츠 하단까지 당겨 뒤 수식 line의 공간을 만든다.
    #[test]
    fn compact_endnote_page_tail_text_after_tall_line_backtracks_to_previous_bottom() {
        let mut c = compact_endnote_cursor(Some(0));
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 65000, 1650, 452, 5000),
            para(0, 66000, 900, 452, 5000),
        ];
        ps[1].text = "이므로 삼차식".to_string();

        let got = c.vpos_adjust(1000.0, 1, &ps, &styles(0.0));
        let expected = 1000.0 - 452.0 / 75.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 빈 spacer 문단 뒤의 새 미주 제목은 빈 문단이 만든 간격을 다시 되감으면 안 된다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_title_after_empty_spacer() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 70100, 900, 6000, 5000),
            para(0, 70150, 900, 0, 5000),
        ];
        ps[1].text = "문23)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(980.0, 1, &ps, &styles(0.0));

        assert!((got - 980.0).abs() < 1e-6, "got={got}");
    }

    /// 큰 미주 사이가 빈 spacer의 trailing line_spacing에 주입되어 있고 단 하단에서
    /// 다음 문항 제목의 저장 vpos가 stale-forward이면, 빈 줄 높이는 유지하되
    /// 주입된 trailing만 접어 한컴/PDF의 문항 흐름을 따른다.
    #[test]
    fn compact_endnote_large_empty_spacer_collapses_trailing_gap_at_bottom() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(622_317);
        c.endnote_between_notes_hu = 5669;
        let prev = para(0, 681_069, 900, 5669, 5000);
        let mut curr = para(0, 706_832, 900, 452, 5000);
        curr.text = "문23)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 961.65;
        let got = c.vpos_adjust(y_offset, 1, &[prev, curr], &styles(0.0));
        let expected = y_offset - 5669.0 / 75.0 - 4.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 보이는 구분선 + 큰 미주 사이에서 단 하단의 새 문항 제목은 직전 spacer가
    /// 만든 trailing y를 무조건 유지하지 않는다. 저장 vpos가 frame 안쪽이고
    /// 직전 콘텐츠 바닥을 침범하지 않으면 그 위치를 따라 제목/본문 전체를 올린다.
    #[test]
    fn compact_endnote_large_between_title_tail_uses_saved_vpos_at_bottom() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(0);
        c.endnote_between_notes_hu = 5669;
        let prev = para(0, 57_000, 900, 5669, 5000);
        let mut curr = para(0, 62_250, 900, 452, 5000);
        curr.text = "문16)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(950.0, 1, &[prev, curr], &styles(0.0));
        let expected = 930.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 기본 미주 사이 간격을 가진 새 문제 제목이 단 중간에서 과도하게 전진하면
    /// 뒤쪽 TAC 그림/문단이 단 하단을 넘는다. 제목 자체는 유지하되 저장된 간격에
    /// 완충분만 더해 forward jump를 제한한다.
    #[test]
    fn compact_endnote_question_title_caps_large_forward_gap() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 100000, 900, 1984, 5000),
            para(0, 108025, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문29)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(650.0, 1, &ps, &styles(0.0));
        let expected = 650.0 + 1984.0 / 75.0 + 40.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 미주 사이가 0인 문서의 새 문항 제목은 저장 vpos의 큰 제목 gap을
    /// 그대로 쓰지 않고 직전 문단 뒤의 순차 위치를 따른다.
    #[test]
    fn compact_endnote_zero_between_question_title_caps_forward_gap() {
        let mut c = compact_endnote_cursor(Some(100000));
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 101000, 900, 452, 5000),
            para(0, 106000, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문29)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(120.0, 1, &ps, &styles(0.0));

        assert!((got - 120.0).abs() < 1e-6, "got={got}");
    }

    /// 단 중간의 새 미주 제목에서 저장 VPOS가 페이지 하단 근처까지 크게 튀면
    /// 그 절대 위치는 버리되 직전 문단의 미주 사이 간격만 보존한다.
    #[test]
    fn compact_endnote_question_title_preserves_spacing_on_stale_forward_jump() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 100000, 900, 1984, 5000),
            para(0, 150000, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문22)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(450.0, 1, &ps, &styles(0.0));
        let expected = 450.0 + 1984.0 / 75.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 단 상단에 가까운 새 미주 제목은 순차 y가 이미 한컴/PDF 위치이므로
    /// stale-forward 저장 vpos를 버리되 미주 사이 line spacing을 한 번 더 넣지 않는다.
    #[test]
    fn compact_endnote_question_title_top_stale_forward_keeps_sequential_y() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(719467);
        let mut ps = vec![
            para(0, 722803, 900, 1984, 5000),
            para(0, 742719, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문23)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 147.19;
        let end_y = COL_Y + (742719.0 - 719467.0) / 75.0;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        let expected_base = 719467 + ((end_y - y_offset) / DPI * 7200.0).round() as i32;

        assert!(
            (got - y_offset).abs() < 1e-6,
            "got={got}, expected={y_offset}"
        );
        assert_eq!(c.vpos_lazy_base, Some(expected_base));
    }

    /// 빈 문단이 새 미주 제목 앞의 시각 간격을 이미 만들었다면 추가 40px 완충은 넣지 않는다.
    #[test]
    fn compact_endnote_question_title_after_empty_spacer_keeps_stored_gap_only() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 100000, 900, 1984, 5000),
            para(0, 108025, 900, 452, 5000),
        ];
        ps[1].text = "문19)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(650.0, 1, &ps, &styles(0.0));
        let expected = 650.0 + 1984.0 / 75.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 기본 미주 다줄 tail 뒤 새 문항 제목은 single-line tail보다 작은 buffer를 쓴다.
    #[test]
    fn compact_endnote_question_title_caps_multiline_tail_with_smaller_gap() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(1091323);
        let mut prev = para(0, 1130344, 900, 0, 5000);
        prev.line_segs.push(LineSeg {
            vertical_pos: 1132866,
            line_height: 900,
            line_spacing: 1984,
            segment_width: 5000,
            ..Default::default()
        });
        prev.text = " ( ㉡)".to_string();
        let mut curr = para(0, 1140848, 900, 452, 5000);
        curr.text = "문29)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 656.61;
        let got = c.vpos_adjust(y_offset, 1, &[prev, curr], &styles(0.0));
        let expected = y_offset + 1984.0 / 7200.0 * DPI + 18.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 큰 디스플레이 수식 줄 뒤 새 문제 제목은 trailing 줄간격 전체 뒤가 아니라
    /// 보이는 수식 바닥 직후로 붙는다.
    #[test]
    fn compact_endnote_question_title_after_tall_line_uses_content_bottom_gap() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 100000, 2690, 1984, 5000),
            para(0, 109174, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문13)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(500.0, 1, &ps, &styles(0.0));
        let expected = 500.0 - 1984.0 / 75.0 + 10.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 렌더러가 실제 콘텐츠 하단을 제공하면 display 수식 뒤 제목은 그 하단 아래로 배치한다.
    #[test]
    fn compact_endnote_question_title_after_tall_line_uses_rendered_content_bottom_gap() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.prev_item_content_bottom_y = Some(500.0);
        let mut ps = vec![
            para(0, 100000, 2690, 1984, 5000),
            para(0, 109174, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문8)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(500.0, 1, &ps, &styles(0.0));
        let expected = 510.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 설정된 미주 사이 값이 있으면 display 수식 하단 뒤에 그 공통 간격을 적용한다.
    #[test]
    fn compact_endnote_question_title_after_tall_line_uses_between_notes_gap() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.prev_item_content_bottom_y = Some(500.0);
        c.endnote_between_notes_hu = 5669; // 20mm
        let mut ps = vec![
            para(0, 100000, 2690, 1984, 5000),
            para(0, 109174, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문8)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(500.0, 1, &ps, &styles(0.0));
        let expected = 500.0 + 5669.0 / 75.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 기본 7mm 미주 상단에서 텍스트가 섞인 큰 수식 line 뒤 새 문항은
    /// line_spacing 전체가 아니라 보이는 line bottom 뒤 짧은 gap으로 붙는다.
    #[test]
    fn compact_endnote_question_title_after_tall_regular_gap_uses_line_bottom() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(171940);
        c.endnote_between_notes_hu = 1984;
        let mut ps = vec![
            para(0, 193919, 2690, 1984, 5000),
            para(0, 199704, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문13)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 419.63;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        let expected = y_offset - (1984.0 / 7200.0 * DPI) + 10.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 중단 하단의 큰 수식 line 뒤 문항 제목은 한컴처럼 한 줄가량만 당기고,
    /// 후속 문항이 저장 vpos와 다시 충돌하지 않도록 lazy base도 함께 이동한다.
    #[test]
    fn compact_endnote_question_title_after_tall_mid_backtrack_shifts_lazy_base() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(736951);
        c.endnote_between_notes_hu = 1984;
        let mut ps = vec![
            para(0, 771046, 2395, 1984, 5000),
            para(0, 773893, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문26)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 639.45;
        let end_y = COL_Y + (773893.0 - 736951.0) / 75.0;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        let expected = (y_offset - 41.0).max(y_offset - 1984.0 / 75.0 + 10.0);
        let expected_base = 736951 + ((end_y - expected) / DPI * 7200.0).round() as i32;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
        assert_eq!(c.vpos_lazy_base, Some(expected_base));
    }

    /// 수식 tail 보정 직후의 제목이 hard backtrack 임계값보다 작게 남으면
    /// 순차 y를 그대로 두지 않고 작은 폭만 당겨 한컴의 하단 제목 위치에 맞춘다.
    #[test]
    fn compact_endnote_question_title_tail_soft_backtrack_after_equation_tail() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(100000);
        let mut ps = vec![
            para(0, 135000, 3240, 1984, 5000),
            para(0, 164586, 900, 452, 5000),
        ];
        ps[1].text = "문27)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 990.0;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        let expected = 980.0;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 단 하단의 큰 수식/inline 뒤 새 문항 제목은 저장 vpos 전체가 아니라
    /// 제한 폭만 당겨 뒤 풀이 줄이 frame 안에 들어가게 한다.
    #[test]
    fn compact_endnote_question_title_after_tall_tail_limited_backtrack() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(615940);
        let mut ps = vec![
            para(0, 672236, 2295, 1984, 5000),
            para(0, 674983, 900, 452, 5000),
        ];
        ps[0].text = "에서".to_string();
        ps[1].text = "문25)".to_string();
        mark_note_first(&mut c, 1);

        let got = c.vpos_adjust(969.89, 1, &ps, &styles(30.0));
        let expected = 909.89;

        assert!(
            (got - expected).abs() < 1e-6,
            "got={got}, expected={expected}"
        );
    }

    /// 단 상단 큰 수식 tail 뒤 새 문항 제목은 순차 흐름이 PDF 위치와 맞으면
    /// 저장 vpos forward를 버리고 후속 미주 base도 같은 폭으로 당긴다.
    #[test]
    fn compact_endnote_question_title_after_tall_upper_flow_keeps_sequential_y() {
        let mut c = compact_endnote_cursor(Some(984738));
        c.prev_layout_para = Some(0);
        let mut ps = vec![
            para(0, 989379, 2070, 1984, 5000),
            para(0, 994892, 900, 452, 5000),
        ];
        ps[0].text = "따라서".to_string();
        ps[1].text = "문28)".to_string();
        mark_note_first(&mut c, 1);

        let y_offset = 216.0;
        let end_y = COL_Y + (994892.0 - 984738.0) / 7200.0 * DPI;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        let expected_base = 984738 + ((end_y - y_offset) / DPI * 7200.0).round() as i32;

        assert!(
            (got - y_offset).abs() < 1e-6,
            "got={got}, expected={y_offset}"
        );
        assert_eq!(c.vpos_page_base, Some(expected_base));
    }

    /// 새 미주 제목 바로 다음 문단도 제목 위로 되감기면 미주 사이 간격과 제목이 깨진다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_after_note_title() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![para(0, 70100, 900, 0, 5000), para(0, 70150, 900, 0, 5000)];
        ps[0].text = "문11)".to_string();
        mark_note_first(&mut c, 0);

        let got = c.vpos_adjust(1030.0, 1, &ps, &styles(0.0));
        assert!((got - 1030.0).abs() < 1e-6, "got={got}");
    }

    /// 제목 직후의 다줄 꼬리 문단은 하단 overflow를 막기 위해 제한적으로만 당긴다.
    #[test]
    fn compact_endnote_limited_backtrack_after_note_title_tail() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let mut ps = vec![para(0, 70100, 900, 0, 5000), para(0, 70150, 900, 0, 5000)];
        ps[0].text = "문27)".to_string();
        mark_note_first(&mut c, 0);
        ps[1].line_segs.push(LineSeg {
            vertical_pos: 71502,
            line_height: 900,
            text_height: 900,
            baseline_distance: 765,
            line_spacing: 452,
            column_start: 0,
            segment_width: 5000,
            text_start: 0,
            tag: 0,
        });
        ps[1].line_segs.push(LineSeg {
            vertical_pos: 72854,
            line_height: 900,
            text_height: 900,
            baseline_distance: 765,
            line_spacing: 452,
            column_start: 0,
            segment_width: 5000,
            text_start: 0,
            tag: 0,
        });

        let got = c.vpos_adjust(1030.0, 1, &ps, &styles(0.0));
        assert!(got < 1030.0, "got={got}");
        assert!(got >= 1014.0, "backtrack must stay capped: got={got}");
    }

    /// 되감긴 목표가 직전 줄 내용 하단보다 위이면 overflow보다 겹침 위험이 크다.
    #[test]
    fn compact_endnote_deep_backtrack_skips_if_it_crosses_previous_content() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let ps = vec![para(0, 70100, 900, 452, 5000), para(0, 70150, 900, 0, 5000)];

        let got = c.vpos_adjust(1030.0, 1, &ps, &styles(0.0));
        assert!((got - 1030.0).abs() < 1e-6, "got={got}");
    }

    /// 앞선 TAC 표 높이 때문에 lazy base 역산이 음수가 되면 되감김 보정을 건너뛴다.
    #[test]
    fn invalid_lazy_base_skips_backtrack_after_tall_object() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 18177, 900, 452, 5000), // prev_vpos_end=19529
            para(0, 19529, 900, 452, 5000),
        ];

        let got = c.vpos_adjust(361.37, 1, &ps, &styles(0.0));
        assert!((got - 361.37).abs() < 1e-6, "got={got}");
        assert_eq!(c.vpos_lazy_base, None);
    }

    /// VPOS가 하단부에서 크게 되감길 때(8px 이상)에도 보정이 적용되면
    /// 반환 y 자체가 새 기준이므로 page base는 추가로 움직이지 않는다.
    #[test]
    fn backward_correction_keeps_page_base() {
        let mut c = HeightCursor::new(DPI, COL_Y, COL_H, COL_Y, Some(0), false, true, true, false);
        c.prev_layout_para = Some(0);
        let ps = vec![
            para(0, 1000, 1000, 0, 5000), // prev end: 1100
            para(0, 200, 1000, 0, 5000),  // vpos rewind candidate
        ];

        let got = c.vpos_adjust(780.0, 1, &ps, &styles(0.0));
        let expected_end_y = 100.0 + 200.0 / 75.0;

        assert!((got - expected_end_y).abs() < 1e-6, "got={got}");
        assert_eq!(c.vpos_page_base, Some(0));
    }

    fn multiline_prev_with_injected_gap() -> Paragraph {
        // 다줄(2 seg) 미주 문단, 마지막 seg ls=1984(typeset 가 주입한 between-notes).
        let mut p = para(0, 1000, 900, 0, 5000);
        p.line_segs.push(LineSeg {
            vertical_pos: 1900,
            line_height: 900,
            line_spacing: 1984,
            segment_width: 5000,
            ..Default::default()
        });
        p
    }

    /// [Task #1246] 다줄 풀이로 끝나는 미주 다음 제목이 stored vpos gap≈0(마지막 줄 trailing
    /// 누락=문22)이면 between-notes(직전 주입 줄간격)만큼 끌어올린다.
    #[test]
    fn compact_endnote_min_gap_lifts_zero_gap_question_title() {
        let mut c = compact_endnote_cursor(Some(0));
        c.endnote_between_notes_hu = 1984;
        c.prev_layout_para = Some(0);
        let mut curr = para(0, 2800, 900, 0, 5000); // prev 내용 바닥(1900+900) → stored gap≈0
        curr.text = "문11)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![multiline_prev_with_injected_gap(), curr];
        let y_in = 100.0 + 2800.0 / 75.0; // page_path end_y 와 동일 → stored gap 0
        let got = c.vpos_adjust(y_in, 1, &ps, &styles(0.0));
        let expected = y_in + 1984.0 / 75.0;
        assert!(
            (got - expected).abs() < 1e-6,
            "got={got} expected={expected}"
        );
    }

    /// stored vpos 가 의도적 gap(>4px)을 인코딩하면 over-lift 하지 않는다(문13 류 backtrack/소gap).
    #[test]
    fn compact_endnote_min_gap_respects_existing_vpos_gap() {
        let mut c = compact_endnote_cursor(Some(0));
        c.endnote_between_notes_hu = 1984;
        c.prev_layout_para = Some(0);
        let mut curr = para(0, 3550, 900, 0, 5000); // 2800 + 750(=10px) → stored gap 10px
        curr.text = "문13)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![multiline_prev_with_injected_gap(), curr];
        let y_in = 100.0 + 2800.0 / 75.0;
        let got = c.vpos_adjust(y_in, 1, &ps, &styles(0.0));
        let expected_end = 100.0 + 3550.0 / 75.0; // 보정 없이 vpos 위치 유지
        assert!(
            (got - expected_end).abs() < 1e-6,
            "got={got} expected={expected_end}"
        );
    }

    /// 단일줄 prev 는 trailing 이 이미 sequential y 에 포함되므로 min-gap 보정 대상이 아니다.
    #[test]
    fn compact_endnote_min_gap_skips_single_line_prev() {
        let mut c = compact_endnote_cursor(Some(0));
        c.endnote_between_notes_hu = 1984;
        c.prev_layout_para = Some(0);
        let prev = para(0, 1900, 900, 1984, 5000); // 단일줄, ls=1984
        let mut curr = para(0, 2800, 900, 0, 5000);
        curr.text = "문11)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![prev, curr];
        let y_in = 100.0 + 2800.0 / 75.0;
        let got = c.vpos_adjust(y_in, 1, &ps, &styles(0.0));
        // 단일줄 prev → 보정 없음 (stored gap 0 이어도 lift 안 함)
        assert!((got - y_in).abs() < 1e-6, "got={got} expected={y_in}");
    }

    /// 단일줄 prev 뒤 stale forward vpos가 크게 튀어도, sequential y가 이미
    /// PDF 위치와 맞으면 미주 사이를 추가로 넣지 않는다.
    #[test]
    fn compact_endnote_stale_gap_skips_single_line_prev() {
        let mut c = compact_endnote_cursor(None);
        c.prev_layout_para = Some(0);
        c.vpos_lazy_base = Some(946616);
        let mut prev = para(0, 1011363, 1035, 1984, 5000);
        let mut curr = para(0, 1012850, 900, 452, 5000);
        prev.text = "따라서 이다.".to_string();
        curr.text = "문24)".to_string();
        mark_note_first(&mut c, 1);

        let y_in = 831.44;
        let got = c.vpos_adjust(y_in, 1, &[prev, curr], &styles(0.0));

        assert!((got - y_in).abs() < 1e-6, "got={got} expected={y_in}");
    }

    /// 0mm 미주 일반 텍스트 연속 문단은 저장 vpos가 직전 렌더 bbox 하단보다 위를
    /// 가리켜도 실제 콘텐츠 하단 아래에서 시작해야 글자 겹침이 생기지 않는다.
    #[test]
    fn compact_endnote_zero_gap_text_keeps_previous_content_floor() {
        let mut c = compact_endnote_cursor(Some(1000));
        c.endnote_between_notes_hu = 0;
        c.prev_layout_para = Some(0);
        c.prev_item_content_bottom_y = Some(115.0);

        let mut prev = para(0, 1000, 800, 160, 5000);
        prev.text = "202) 무력한 과거의 삶".to_string();
        let mut curr = para(0, 1960, 800, 160, 5000);
        curr.text = "203) 현실에 정면으로 맞서는 삶".to_string();

        let y_offset = 118.0;
        let got = c.vpos_adjust(y_offset, 1, &[prev, curr], &styles(0.0));
        let expected_floor = y_offset - 160.0 / 75.0;
        assert!(
            (got - expected_floor).abs() < 1e-6,
            "got={got} expected={expected_floor}"
        );

        let end_y = COL_Y + (1960.0 - 1000.0) / 75.0;
        let expected_base = 1000 - (((got - end_y) / DPI * 7200.0).round() as i32);
        assert_eq!(
            c.vpos_page_base,
            Some(expected_base),
            "내린 만큼 vpos base를 이동해야 후속 문단이 다시 당겨지지 않음"
        );
    }

    /// [Task #1256] 단일 줄 prev(빈 separator, ls=between_notes)로 끝나는 미주 제목 경계에서
    /// safe_vpos_backtrack 이 end_y(주입 7mm 미포함)로 cram 하면, y_offset(7mm 포함)을 유지하고
    /// 내린 만큼 vpos base 를 이동한다.
    #[test]
    fn compact_endnote_between_notes_singleline_prev_keeps_gap_and_shifts_base() {
        let mut c = compact_endnote_cursor(Some(0)); // page_path, base=0
        c.endnote_between_notes_hu = 1984;
        c.prev_layout_para = Some(0);
        let prev = para(0, 1900, 900, 1984, 5000); // 단일줄 빈 separator, ls=1984(주입 7mm)
        let mut curr = para(0, 2800, 900, 0, 5000);
        curr.text = "문7)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![prev, curr];
        // end_y = 100 + 2800/75 = 137.333. y_offset=160 → safe_backtrack(end_y<y_offset-8,
        // end_y>=prev_content_bottom=160-1984/75=133.55, mid-column) 발동 → 베이스라인 cram.
        let y_offset = 160.0;
        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));
        assert!(
            (got - y_offset).abs() < 1e-6,
            "y_offset(7mm 포함) 유지해야 함: got={got}"
        );
        // 제목을 (160 - 137.333)px 내렸으므로 page base 가 그만큼 음수로 이동.
        let end_y = 100.0 + 2800.0 / 75.0;
        let expected_base = -(((y_offset - end_y) / DPI * 7200.0).round() as i32);
        assert_eq!(
            c.vpos_page_base,
            Some(expected_base),
            "내린 만큼 vpos base 이동해야 후속 항목 desync 방지"
        );
    }

    /// [Task #1261] 단일 줄 prev의 between-notes gap이 이미 y_offset에 있으면,
    /// page-path vpos가 제목을 소폭 아래로 밀어도 gap을 한 번 더 더하지 않는다.
    #[test]
    fn compact_endnote_between_notes_singleline_prev_ignores_small_forward_vpos() {
        let mut c = compact_endnote_cursor(Some(0));
        c.endnote_between_notes_hu = 5669;
        c.prev_layout_para = Some(0);
        let prev = para(0, 1900, 900, 5669, 5000);
        let mut curr = para(0, 3550, 900, 0, 5000); // y_offset보다 10px 아래 저장 vpos
        curr.text = "문10)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![prev, curr];
        let y_offset = 100.0 + 2800.0 / 75.0;

        let got = c.vpos_adjust(y_offset, 1, &ps, &styles(0.0));

        assert!(
            (got - y_offset).abs() < 1e-6,
            "이미 주입된 미주 사이 y_offset을 유지해야 함: got={got}, expected={y_offset}"
        );
        let end_y = 100.0 + 3550.0 / 75.0;
        let expected_base = ((end_y - y_offset) / DPI * 7200.0).round() as i32;
        assert_eq!(
            c.vpos_page_base,
            Some(expected_base),
            "올린 만큼 vpos base 이동해야 후속 제목이 다시 밀리지 않음"
        );
    }

    /// [Task #1256] 자연 trailing(ls < between_notes)인 단일 줄 prev 는 injected_between_notes
    /// 가 아니므로 위 보정 대상이 아니다(backtrack 결과 그대로, base 무이동).
    #[test]
    fn compact_endnote_between_notes_skips_natural_trailing_prev() {
        let mut c = compact_endnote_cursor(Some(0));
        c.endnote_between_notes_hu = 1984;
        c.prev_layout_para = Some(0);
        let prev = para(0, 1900, 900, 180, 5000); // 자연 trailing(180 < 1984)
        let mut curr = para(0, 2800, 900, 0, 5000);
        curr.text = "문7)".to_string();
        mark_note_first(&mut c, 1);
        let ps = vec![prev, curr];
        let base_before = c.vpos_page_base;
        let got = c.vpos_adjust(160.0, 1, &ps, &styles(0.0));
        // injected_between_notes=false → #1256 분기 미발동. base 무변경.
        assert_eq!(c.vpos_page_base, base_before, "base 무이동");
        // 보정 분기를 타지 않으므로 y_offset 유지(cram 아님) 또는 backtrack — 핵심은 base 무이동.
        let _ = got;
    }

    /// [#4613 · #4599 밴드-플로우] 후방 배치 역보정은 base 를 delta 만큼 늘려(전방 밀림 보정의
    /// 대칭) 후속 문단의 사다리 목표를 함께 위로 이동시킨다.
    #[test]
    fn backtrack_shift_raises_vpos_base_symmetrically() {
        let mut c = cursor(Some(6000));
        c.shift_vpos_base_for_rendered_delta(10.0); // 전방 10px → base -750
        assert_eq!(c.vpos_page_base, Some(5250));
        c.shift_vpos_base_for_rendered_backtrack(10.0); // 후방 10px → base +750 복원
        assert_eq!(c.vpos_page_base, Some(6000));
        // 0 이하 무동작
        c.shift_vpos_base_for_rendered_backtrack(0.0);
        c.shift_vpos_base_for_rendered_backtrack(-3.0);
        assert_eq!(c.vpos_page_base, Some(6000));
    }
}
