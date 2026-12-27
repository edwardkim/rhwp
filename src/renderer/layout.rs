//! 레이아웃 엔진 (Layout Engine)
//!
//! 페이지 분할 결과를 받아 각 요소의 정확한 위치와 크기를 계산하고
//! 렌더 트리(PageRenderTree)를 생성한다.

mod auto_number_positions;
mod decorated_tac_frame;
mod table_paint_order;
mod textless_shape_host;
use decorated_tac_frame::tac_has_only_in_front_decoration_shapes_before;
pub(crate) use decorated_tac_frame::{
    stored_empty_full_band_tac_successor_vpos_hu,
    tac_in_front_decoration_fixed_line_spacing_deduction_hu,
};

use super::composer::{
    compose_paragraph, effective_text_for_metrics, first_text_line, ComposedParagraph,
};
use super::float_placement::{
    empty_host_physical_ladder_extras_hu, empty_offset_float_deferred_text_ladder_hu,
    flanking_successor_host_advance_hu, horizontal_range, is_para_topbottom_float,
    is_textless_coanchored_float_host, native_empty_host_physical_outer_box_paint_inset,
    native_empty_host_rowbreak_line_advance_hu, native_empty_topbottom_rewind_anchor_saved_para_y,
    original_hwpx_column_rowbreak_equal_outer_margin_hu,
    para_relative_left_aligned_outer_margin_left_hu, signed_hwpunit,
    square_float_outer_margin_top_hu, square_successor_starts_beside_table,
    stored_empty_anchor_band_host_line_advance_hu, stored_empty_square_side_lane_offset_hu,
    stored_line_lane_probe, stored_relocated_picture_successor_origin,
    stored_visible_anchor_band_host_line_advance_hu, FloatLaneSet, FloatPlacementContext,
};
use super::font_metrics_data;
use super::height_cursor::HeightCursor;
use super::height_measurer::MeasuredTable;
use super::page_layout::{LayoutRect, PageLayoutInfo};
use super::pagination::{
    ColumnContent, EndnoteParaSource, FootnoteRef, FootnoteSource, PageContent, PageItem,
};
use super::render_tree::*;
pub(crate) use super::stored_page_origin::stored_first_margin_is_page_relative;
use super::style_resolver::ResolvedStyleSet;
use super::{
    format_number, hwpunit_to_px, px_to_hwpunit, ArrowStyle, AutoNumberCounter, LineStyle,
    NumberFormat as NumFmt, PathCommand, ShapeStyle, StrokeDash, TextStyle, DEFAULT_DPI,
};
use crate::model::bin_data::BinDataContent;
use crate::model::control::Control;
use crate::model::footnote::{FootnoteShape, NumberFormat};
use crate::model::header_footer::MasterPage;
use crate::model::page::{PageBorderBasis, PageBorderFill};
use crate::model::paragraph::Paragraph;
use crate::model::shape::{
    Caption, CaptionDirection, CommonObjAttr, HorzAlign, HorzRelTo, ShapeObject, TextWrap,
    VertAlign, VertRelTo,
};
use crate::model::style::{
    Alignment, BorderLine, BorderLineType, HeadType, Numbering, UnderlineType,
};
use crate::model::table::{TablePageBreak, VerticalAlign};

/// 실제 부분 문단 컷이 원본 어울림 호스트의 물리 재시작을 소유한다.
/// 통째 호스트나 일반 표 앞 텍스트는 어울림 렌더 경로가 계속 소유한다.
fn explicitly_split_stored_square_host(
    para: &Paragraph,
    start_line: usize,
    end_line: usize,
) -> bool {
    matches!(para.controls.as_slice(), [Control::Table(table)]
        if !table.common.treat_as_char && table.common.allow_overlap
            && matches!(table.common.text_wrap, TextWrap::Square))
        && !para.stored_text_partition_is_dirty()
        && para.line_segs.windows(2).enumerate().any(|(index, lines)| {
            (start_line == index + 1 || end_line == index + 1)
                && lines.iter().all(|line| {
                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                })
                && lines[1].vertical_pos > 0
                && lines[1].vertical_pos < lines[0].vertical_pos
        })
}

/// 마지막 줄에 앵커된 어울림 표 띠가 문단 글 뒤에 놓인 host 의 글줄은 문단 항목이 소유한다.
/// 조판이 같은 저장 증거(`stored_square_band_after_last_anchor_line`)로 글줄을 일반 문단으로
/// 나누고 표를 배제 상자로 기록한 결과만 받는다. 표 항목이 다른 쪽에 있으면 이 쪽의 글줄을
/// 그릴 다른 소유자가 없다.
fn square_band_host_text_in_paragraph_items(
    paragraphs: &[Paragraph],
    para_index: usize,
    page_content: &PageContent,
    placements: &std::collections::HashMap<
        (usize, usize),
        super::float_placement::ParagraphFloatPlacement,
    >,
) -> bool {
    let Some(para) = paragraphs.get(para_index) else {
        return false;
    };
    para.controls
        .iter()
        .enumerate()
        .any(|(control_index, control)| {
            let Control::Table(table) = control else {
                return false;
            };
            if crate::renderer::stored_float_anchor::stored_square_band_after_last_anchor_line(
                para,
                paragraphs.get(para_index + 1),
                table,
                control_index,
            )
            .is_none()
            {
                return false;
            }
            let table_item_on_page = page_content.column_contents.iter().any(|column| {
                column.items.iter().any(|item| {
                    matches!(item, PageItem::Table { para_index: owner, control_index: ci }
                    | PageItem::PartialTable { para_index: owner, control_index: ci, .. }
                    if *owner == para_index && *ci == control_index)
                })
            });
            let paragraph_item_on_page = page_content.column_contents.iter().any(|column| {
                column.items.iter().any(|item| {
                    matches!(item, PageItem::FullParagraph { para_index: owner }
                    | PageItem::PartialParagraph { para_index: owner, .. }
                    if *owner == para_index)
                })
            });
            paragraph_item_on_page
                && (!table_item_on_page
                    || placements
                        .get(&(para_index, control_index))
                        .is_some_and(|placement| {
                            placement.flow == super::float_placement::ParagraphFloatFlow::Exclusion
                        }))
        })
}

/// 부분 본문과 표가 같은 저장 재시작 원점을 공유하는 확정 계획인지 확인한다.
fn resolved_stored_square_fragment_in_column(
    para: &Paragraph,
    para_index: usize,
    column: &ColumnContent,
    dpi: f64,
) -> bool {
    column.items.iter().any(|item| {
        let PageItem::PartialParagraph {
            para_index: owner,
            start_line,
            end_line,
        } = item
        else {
            return false;
        };
        *owner == para_index
            && *start_line > 0
            && explicitly_split_stored_square_host(para, *start_line, *end_line)
            && para.line_segs.get(*start_line).is_some_and(|line| {
                column
                    .paragraph_float_placements
                    .iter()
                    .any(|(&(owner, _), placement)| {
                        owner == para_index
                            && placement.flow
                                == super::float_placement::ParagraphFloatFlow::Exclusion
                            && (hwpunit_to_px(line.vertical_pos, dpi) - placement.anchor_y).abs()
                                <= dpi / 7200.0
                    })
            })
    })
}

/// layout_column_item의 읽기 전용 컨텍스트 (파라미터 묶음)
struct ColumnItemCtx<'a> {
    page_content: &'a PageContent,
    paragraphs: &'a [Paragraph],
    composed: &'a [ComposedParagraph],
    styles: &'a ResolvedStyleSet,
    bin_data_content: &'a [BinDataContent],
    measured_tables: &'a [MeasuredTable],
    layout: &'a PageLayoutInfo,
    col_area: &'a LayoutRect,
    /// 현재 PageItem이 속한 활성 구역의 실제 단 수.
    ///
    /// `PageContent::column_contents`는 비어 있는 단을 flush하지 않으므로 다단
    /// 구역에서도 길이가 1일 수 있다. 단일 단 전용 보정은 구역 레이아웃의
    /// 권위값을 사용해야 한다.
    zone_column_count: usize,
    outline_numbering_id: u16,
    multi_col_width: Option<i32>,
    prev_tac_seg_applied: bool,
    wrap_around_paras: &'a [super::pagination::WrapAroundPara],
    /// [Task #604 R3] anchor ↔ wrap text 매칭 메타데이터 (typeset 출력 → layout 소비)
    wrap_anchors: &'a std::collections::HashMap<usize, super::pagination::WrapAnchorRef>,
    inline_placements:
        &'a std::collections::HashMap<(usize, usize), super::float_placement::InlineBoxPlacement>,
    inline_flow_plans: &'a std::collections::HashMap<usize, super::inline_flow::InlineFlowPlan>,
    computed_paragraphs: &'a std::collections::HashMap<usize, ComposedParagraph>,
    host_compositions: &'a std::collections::HashMap<usize, std::sync::Arc<ComposedParagraph>>,
    paragraph_float_placements: &'a std::collections::HashMap<
        (usize, usize),
        super::float_placement::ParagraphFloatPlacement,
    >,
    /// [#7330] typeset 이 확정한 자리차지 표가 민 host 첫 글줄의 남은 앞 간격.
    stored_column_top_spacings: &'a std::collections::HashMap<
        usize,
        crate::renderer::float_placement::StoredColumnTopSpacing,
    >,
    float_pushed_line_spacings:
        &'a std::collections::HashMap<usize, super::float_placement::FloatPushedFirstLine>,
}

impl ColumnItemCtx<'_> {
    /// 블록 TAC 표와 실제 방출된 독립 꼬리 줄은 하나의 문단 끝을 공유한다.
    /// Use the emitted items, including other columns, rather than control order.
    fn tac_text_tail_spacing_after(&self, para_index: usize) -> Option<f64> {
        let para = self.paragraphs.get(para_index)?;
        let comp = self.composed.get(para_index)?;
        let spacing = self
            .styles
            .para_styles
            .get(comp.para_style_id as usize)?
            .spacing_after;
        if spacing <= 0.0 {
            return None;
        }
        let items = || {
            self.page_content
                .column_contents
                .iter()
                .flat_map(|column| &column.items)
        };
        items().any(|item| {
            let PageItem::Table { para_index: owner, control_index } = item else {
                return false;
            };
            if *owner != para_index
                || !matches!(para.controls.get(*control_index), Some(Control::Table(t)) if t.common.treat_as_char)
            {
                return false;
            }
            let Some(table_line) = control_line_seg_index(para, *control_index) else {
                return false;
            };
            items().any(|item| {
                let PageItem::PartialParagraph { para_index: owner, start_line, end_line } = item else {
                    return false;
                };
                *owner == para_index && *start_line > table_line
                    && (comp.lines.get(*start_line..*end_line).is_some_and(|lines| {
                        lines.iter().any(|line| line.runs.iter().any(|run| {
                            run.text.chars().any(|c| !c.is_whitespace() && c > '\u{001F}' && c != '\u{FFFC}')
                        }))
                    }) || stored_tac_frame::independent_stored_tail(para, *start_line, *end_line))
            })
        }).then_some(spacing)
    }

    /// 블록 TAC 표의 저장 줄 뒤에 같은 문단의 글자처럼 취급 그림·도형이 뒤 저장 줄을
    /// 차지해 이 쪽에 방출됐으면, 문단 뒤 간격은 표 줄이 아니라 그 마지막 줄 뒤에 온다.
    fn tac_shape_tail_spacing_after_table(
        &self,
        para_index: usize,
        control_index: usize,
    ) -> Option<f64> {
        let para = self.paragraphs.get(para_index)?;
        let comp = self.composed.get(para_index)?;
        let spacing = self
            .styles
            .para_styles
            .get(comp.para_style_id as usize)?
            .spacing_after;
        if spacing <= 0.0 {
            return None;
        }
        if !matches!(para.controls.get(control_index), Some(Control::Table(t)) if t.common.treat_as_char)
        {
            return None;
        }
        let table_line = control_line_seg_index(para, control_index)?;
        self.page_content
            .column_contents
            .iter()
            .flat_map(|column| &column.items)
            .any(|item| {
                matches!(item, PageItem::Shape { para_index: owner, control_index: other }
                    if *owner == para_index
                        && match para.controls.get(*other) {
                            Some(Control::Picture(picture)) => picture.common.treat_as_char,
                            Some(Control::Shape(shape)) => shape.common().treat_as_char,
                            _ => false,
                        }
                        && control_line_seg_index(para, *other)
                            .is_some_and(|line| line > table_line))
            })
            .then_some(spacing)
    }
}

pub(crate) const ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU: i32 = 1984;
const SINGLE_ROW_DECLARED_TRUST_MAX_RATIO: f64 = 1.5;

/// 빈 host의 full-band TAC 표가 두 번째 저장 줄을 온전히 점유했을 때 표의 실제
/// 상단을 복원한다. 한컴은 그 줄의 `text_height`를 `표 높이 + 위·아래 outMargin`으로
/// 기록하고, 잉크를 `vertical_pos + outMargin.top`에 둔다.
///
/// 이 조건은 table PageItem 경로에서만 쓴다. 일반 인라인 표와 셀 안 표는 각자의
/// baseline/flow 계약을 유지한다.
fn stored_empty_full_band_tac_table_top(
    para: &Paragraph,
    control_index: usize,
    table: &crate::model::table::Table,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    if !para.text.trim().is_empty()
        || !table.common.treat_as_char
        || !matches!(table.common.text_wrap, TextWrap::TopAndBottom)
        || para.stored_text_partition_dirty
        || !(tac_has_only_in_front_decoration_shapes_before(para, control_index)
            // [#9016] 앞 제어 없이 제목 차례 표시만 앞 슬롯을 차지하는 문단도 표가 둘째
            // 저장 줄을 온전히 소유한다(제목 표시 줄은 글자 높이 줄, 표 줄 th = 표 + 여백).
            || (control_index == 0 && para.title_marks.iter().any(|mark| mark.char_idx == 0)))
    {
        return None;
    }

    let band_height_hu = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    if band_height_hu <= 0 {
        return None;
    }
    let synth = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let mut candidates = para.line_segs.windows(2).filter_map(|pair| {
        let previous = &pair[0];
        let current = &pair[1];
        let current_text_height = i64::from(current.text_height);
        (previous.tag & synth == 0
            && current.tag & synth == 0
            && current.vertical_pos > previous.vertical_pos
            // HWP5/HWPX rounding tolerance: 8HU = 0.11px at 96dpi.
            && (current_text_height - band_height_hu).abs() <= 8
            && i64::from(previous.text_height) * 2 < band_height_hu)
            .then_some(current.vertical_pos)
    });
    let vpos = candidates.next()?;
    // 한 표는 하나의 full-band 저장 줄만 소유한다.
    if candidates.next().is_some() {
        return None;
    }
    let stored_y = hwpunit_to_px(vpos, dpi);
    (stored_y <= col_area.height + 60.0)
        .then(|| col_area.y + stored_y + hwpunit_to_px(table.outer_margin_top as i32, dpi))
}

/// 글자 없는 host 의 저장 줄 하나에 TAC 표 하나만 있고, 그 줄의 글자 높이가 표 띠
/// (`표 높이 + 위·아래 바깥 여백`)보다 큰 경우 표 아래끝을 그 줄의 기준선에 둔다.
///
/// 줄 높이는 글자와 개체 중 큰 쪽이 정하고 개체 아래끝은 기준선에 놓인다. 개체가 줄을
/// 정한 줄은 한컴이 `text_height`를 표 띠로 저장하므로(같은 쪽의 결재 표 lh=th=7432)
/// 이 조건에 들지 않는다. 문단 글자 크기가 표보다 큰 빈 문단(36439173: 13pt 빈 줄의
/// 482HU 구분선 표, lh=th=1300·bl=1105)은 표 위끝이 `bl - 띠`만큼 내려가고 줄은 저장
/// `line_height` 를 끝까지 점유한다. 문단에 저장 줄이 여럿이면 표가 자기 줄을 홀로
/// 소유할 때 그 줄로 판정한다(36300012: 둘째 줄의 480HU 띠 표, lh=th=1300·bl=1105).
/// 반환값은 (줄 맨 위→표 띠 위끝, 줄 높이) px.
/// `measured_height_px` 를 주면 실측 표 높이가 선언 높이와 같을 때만 저장 줄을 믿는다.
fn text_dominant_empty_tac_line(
    para: &Paragraph,
    control_index: usize,
    table: &crate::model::table::Table,
    measured_height_px: Option<f64>,
    dpi: f64,
) -> Option<(f64, f64)> {
    if para_has_non_whitespace_text(para)
        || !table.common.treat_as_char
        || table.caption.is_some()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || table.common.height >= 0x8000_0000
    {
        return None;
    }
    if !matches!(para.controls.get(control_index), Some(Control::Table(_))) {
        return None;
    }
    let owner = control_line_seg_index(para, control_index)?;
    let shares_line = para.controls.iter().enumerate().any(|(index, control)| {
        // 줄이 하나뿐인 문단은 종전대로 다른 TAC 표만 줄을 나눈다고 본다.
        let inline = if para.line_segs.len() == 1 {
            matches!(control, Control::Table(t) if t.common.treat_as_char)
        } else {
            control.is_treat_as_char_object()
        };
        index != control_index && inline && control_line_seg_index(para, index) == Some(owner)
    });
    if shares_line {
        return None;
    }
    let seg = para.line_segs.get(owner)?;
    if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    let band_hu = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    let declared_px = hwpunit_to_px(table.common.height as i32, dpi);
    if band_hu <= 0
        || i64::from(seg.text_height) <= band_hu
        || i64::from(seg.baseline_distance) < band_hu
        || seg.line_height < seg.text_height
        || measured_height_px.is_some_and(|measured| (measured - declared_px).abs() > 0.5)
    {
        return None;
    }
    let lead_hu = i64::from(seg.baseline_distance) - band_hu;
    Some((
        hwpunit_to_px(lead_hu as i32, dpi),
        hwpunit_to_px(seg.line_height, dpi),
    ))
}

/// [#8507] 글자 없는 host 의 개체 줄을 rhwp 가 재조판했을 때, 표가 첫 줄이 아닌 자기 줄에
/// 놓인 만큼의 세로 오프셋. 줄 재조판은 필드 시작 뒤 줄 폭에 들지 않는 표를 다음 줄로
/// 넘기고(한/글 2020 합성 field_over19: 빈 필드 줄 1600HU 아래), 저장본이라면
/// [`stored_empty_full_band_tac_table_top`] 이 같은 줄을 저장 vpos 로 찾는다. 재조판 줄은
/// 절대 vpos 대신 같은 문단 첫 줄과의 차이만 쓴다.
fn composed_empty_host_tac_line_offset(
    para: &Paragraph,
    control_index: usize,
    dpi: f64,
) -> Option<f64> {
    if !crate::renderer::para_has_composed_object_rows(para) {
        return None;
    }
    let line = control_line_seg_index(para, control_index).filter(|line| *line > 0)?;
    let (first, owner) = (para.line_segs.first()?, para.line_segs.get(line)?);
    (owner.vertical_pos > first.vertical_pos)
        .then(|| hwpunit_to_px(owner.vertical_pos - first.vertical_pos, dpi))
}

/// 빈 host의 full-band TAC 표가 표 paint frame과 다음 문단의 시작을 같은 저장
/// `LINE_SEG`에 기록한 경우, 표 뒤 흐름의 하한을 복원한다.
///
/// `text_height`는 표의 선언 outer-box와 같고 다음 문단의 `vertical_pos`가
/// `vertical_pos + text_height + line_spacing`과 일치해야 한다. 따라서 일반 TAC의
/// 추정 spacing이 아니라 한컴이 저장한 다음 문단 top만 사용한다. 앞 장식 개체 때문에
/// 일반 TAC 후가산 경로가 소유 줄을 찾지 못하는 HWP5 full-band carrier에만 적용한다.
///
/// 앞 개체 판정은 "보이는가"가 아니라 "흐름을 전진시키는가"다. 글앞·글뒤 개체(그림·
/// 도형)는 줄을 점유하지 않으므로 소유 줄의 줄간격이 그대로 다음 문단 top에 남는다
/// (#7431 exam_eng p2 pi104: 글뒤 그림 2개 + TAC 표, 한컴 2020·2022 PDF 모두 저장
/// top을 따른다). 자리차지·어울림 개체는 별도 띠로 흐름을 밀기 때문에(#4622) 제외한다.
fn stored_empty_full_band_tac_table_flow_end(
    para: &Paragraph,
    control_index: usize,
    table: &crate::model::table::Table,
    following: &Paragraph,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    let successor =
        stored_empty_full_band_tac_successor_vpos_hu(para, control_index, table, following)?;
    let stored_y = hwpunit_to_px(successor, dpi);
    (stored_y <= col_area.height + 60.0).then_some(col_area.y + stored_y)
}

/// 저장 outer-box paint origin 보정의 layout 단계 안전문이다.
///
/// pagination 결과에 실제로 채워진 단 수가 아니라 활성 구역의 권위 단 수를
/// 사용하고, 측정 높이가 선언 높이와 일치하는 whole-table만 허용한다.
fn physical_outer_box_paint_inset_layout_gate(
    zone_column_count: usize,
    measured_total_height: Option<f64>,
    declared_height: f64,
) -> bool {
    zone_column_count == 1
        && measured_total_height.is_some_and(|measured| (measured - declared_height).abs() <= 0.5)
}

/// OWPML `NoteShapeType.noteLine.length`의 수평 길이 계약을 px로 해석한다.
///
/// 알 수 없는 음수만 손상 문서 호환을 위해 기존 1/3 폭 fallback으로 남긴다.
/// `0`의 수직 예약까지 없애는 일은 paint 길이와 별개의 pagination 계약이다.
fn note_separator_length_px(raw: i32, available_width: f64, dpi: f64) -> f64 {
    let available_width = available_width.max(0.0);
    let resolved = match raw {
        0 => 0.0,
        -1 => dpi * 5.0 / 2.54,
        -2 => dpi * 2.0 / 2.54,
        -3 => available_width / 3.0,
        -4 => available_width,
        value if value > 0 => hwpunit_to_px(value, dpi),
        _ => available_width / 3.0,
    };
    resolved.clamp(0.0, available_width)
}

/// 각주 프레임이 소유 단 또는 통합 본문의 실제 폭을 전달한다.
fn footnote_separator_length_px(raw: i32, area_width: f64, dpi: f64) -> f64 {
    note_separator_length_px(raw, area_width, dpi)
}

#[derive(Debug, Clone, Copy)]
struct TacReceiptSealLine {
    shift_px: f64,
    line_height_px: f64,
    baseline_px: f64,
    vpos_hu: i32,
    char_style_id: u32,
    lang_index: usize,
    para_style_id: u16,
    filler_count: usize,
}

#[derive(Debug, Clone, Copy)]
struct TacPostF081cLine {
    count: usize,
    baseline_px: f64,
    char_style_id: u32,
    lang_index: usize,
}

fn effective_tac_segment_width_hu(para: &Paragraph, fallback_width_hu: i32) -> i32 {
    let seg_width = para.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
    if seg_width > 0 {
        seg_width
    } else {
        fallback_width_hu.max(0)
    }
}

/// 쪽 말미 어울림 그림을 다음 물리 쪽의 시작으로 이월했는지 판별한다.
///
/// 조판은 이월 그림을 단의 첫 `Shape`로 기록하고 같은 쪽의 좁은 후속 문단에만
/// 어울림 앵커를 전달한다. 원본 호스트 문단은 이 쪽에 Full/Partial 항목으로 존재하지
/// 않는다. 이 세 가지는 일반 자리차지 항목과 구별되는 렌더러 내부 계약이다.
///
/// 현재 쪽이 실제로 소유한 후속 시작 줄이 vpos0 어울림 띠면 원래 문단 오프셋은
/// 앞 쪽에서 소비했다. 앞쪽 전폭 줄 뒤의 리셋도 PartialParagraph의 시작 컷으로
/// 소유를 확인하며, 문단 전체의 첫 줄을 이 쪽 시작으로 다시 해석하지 않는다.
fn deferred_page_start_square_picture_uses_body_top(
    col_content: &ColumnContent,
    item_ordinal: usize,
    paragraphs: &[Paragraph],
    para_index: usize,
    control_index: usize,
) -> bool {
    if item_ordinal != 0
        || col_content.items.iter().any(|item| {
            matches!(
                item,
                PageItem::FullParagraph { para_index: item_pi }
                    | PageItem::PartialParagraph { para_index: item_pi, .. }
                    if *item_pi == para_index
            )
        })
        || !col_content
            .wrap_anchors
            .values()
            .any(|anchor| anchor.anchor_para_index == para_index)
    {
        return false;
    }

    let Some(para) = paragraphs.get(para_index) else {
        return false;
    };
    let Some(Control::Picture(picture)) = para.controls.get(control_index) else {
        return false;
    };
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || !matches!(common.text_wrap, TextWrap::Square)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
    {
        return false;
    }

    col_content
        .items
        .iter()
        .find_map(|item| {
            let (successor, start_line) = match item {
                PageItem::FullParagraph { para_index, .. } => (*para_index, 0),
                PageItem::PartialParagraph {
                    para_index,
                    start_line,
                    ..
                } => (*para_index, *start_line),
                _ => return None,
            };
            if successor != para_index + 1
                || col_content.wrap_anchors.get(&successor)?.anchor_para_index != para_index
            {
                return None;
            }
            paragraphs.get(successor)?.line_segs.get(start_line)
        })
        .is_some_and(|seg| {
            seg.vertical_pos == 0
                && seg.column_start == 0
                && seg.segment_width > 0
                && (seg.segment_width as i32 - common.horizontal_offset as i32).abs() <= 200
        })
}

#[derive(Clone)]
struct PagePreviewImage {
    mime: &'static str,
    data: Vec<u8>,
}

fn para_border_is_visible(border: &BorderLine) -> bool {
    !matches!(border.line_type, BorderLineType::None)
}

fn para_border_same_stroke(a: &BorderLine, b: &BorderLine) -> bool {
    a.line_type == b.line_type && a.width == b.width && a.color == b.color
}

fn para_border_can_use_rect_stroke(
    borders: &[BorderLine; 4],
    skip_top: bool,
    skip_bottom: bool,
) -> bool {
    borders.iter().all(para_border_is_visible)
        // Rectangle stroke 는 dash 정보를 표현하지 못하므로 점선/파선 문단 테두리는
        // 면별 LineNode 경로로 보내야 한컴의 선 모양과 일치한다.
        && borders
            .iter()
            .all(|border| matches!(border.line_type, BorderLineType::Solid))
        && borders[1..]
            .iter()
            .all(|border| para_border_same_stroke(&borders[0], border))
        && !skip_top
        && !skip_bottom
}

/// [#4384] TAC 표 앞 F081C 채움줄에 한컴 서명/날인 PUA(U+F012B)가 섞여 있는지 판정한다.
///
/// 종전에는 표 셀 텍스트가 "접수증"/"Filing Receipt" 문구를 담고 있는지로 이 표가
/// 서명/날인 자리를 필요로 하는지 판정했다. 그러나 실측(`samples/복학원서.hwp`
/// 문단 16)에서 F081C 채움 안에 U+F012B 한 글자가 실제로 섞여 저장돼 있음을 확인했다
/// — 한컴이 서명/날인 자리를 만들 때 채움 문자 사이에 이 PUA 를 심어 저장하는 게
/// 원인이다(U+F012B 는 한컴이 어디서나 타원 안 '인' 한 글자로 그리는 범용 서명/날인
/// 기호, #8201). 표 제목 문구는 사용자가 언제든 편집해 사라지지만, 이 PUA 는
/// 문서가 실제로 서명/날인 자리를 저장했다는 구조적 사실 자체라 편집으로 없어지지
/// 않는다. 10,000건 실 문서 코퍼스에서 이 F081C+F012B 조합을 쓰는 문서는
/// `samples/복학원서.hwp` 계열 외에 없었다(#4384 조사) — 문구 매칭보다 좁으면 좁았지
/// 넓지 않다.
fn tac_filler_line_has_signature_marker(composed: Option<&ComposedParagraph>) -> bool {
    composed
        .and_then(|c| c.lines.first())
        .is_some_and(|line| line.runs.iter().any(|run| run.text.contains('\u{F012B}')))
}

fn tac_receipt_filler_prefix(
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    table: &crate::model::table::Table,
    control_index: usize,
    dpi: f64,
) -> Option<TacReceiptSealLine> {
    if control_index != 0
        || !table.common.treat_as_char
        || para.line_segs.len() < 2
        || !tac_filler_line_has_signature_marker(composed)
    {
        return None;
    }

    let comp = composed?;
    let first_line = comp.lines.first()?;
    let mut filler_count = 0usize;
    let mut first_style = None;
    for run in &first_line.runs {
        first_style.get_or_insert((run.char_style_id, run.lang_index));
        for ch in run.text.chars() {
            match ch {
                '\u{F081C}' => filler_count += 1,
                // [#4384] 이 문자의 존재가 위 tac_filler_line_has_signature_marker 게이트를
                // 통과시킨 실제 근거다 — filler_count 에는 넣지 않고 통과만 시킨다.
                '\u{F012B}' | '\u{FFFC}' | ' ' | '\t' | '\r' | '\n' => {}
                _ => return None,
            }
        }
    }
    if filler_count < 16 {
        return None;
    }

    let first_seg = para.line_segs.first()?;
    let table_seg = para.line_segs.get(1)?;
    let delta_hu = table_seg.vertical_pos - first_seg.vertical_pos;
    if delta_hu <= 0 {
        return None;
    }
    let shift_px = hwpunit_to_px(delta_hu, dpi);
    if shift_px < 4.0 {
        return None;
    }

    let (char_style_id, lang_index) = first_style.unwrap_or((0, 0));
    Some(TacReceiptSealLine {
        shift_px,
        line_height_px: hwpunit_to_px(first_seg.line_height, dpi),
        baseline_px: hwpunit_to_px(first_seg.baseline_distance, dpi),
        vpos_hu: first_seg.vertical_pos,
        char_style_id,
        lang_index,
        para_style_id: comp.para_style_id,
        filler_count,
    })
}

fn receipt_seal_line_text(
    filler_count: usize,
    style: &TextStyle,
    available_width: f64,
) -> (String, f64) {
    let mut side_count = (filler_count.saturating_sub(3) / 2).clamp(8, 96);
    // 가운데 기호는 원 U+F012B 그대로 둔다. 한컴 PDF 도 이 자리에 서명란과 같은
    // 타원 안 '인' 글리프를 찍으며, 측정·paint 는 합성 기호 경로가 소유한다(#8201).
    let build =
        |count: usize| -> String { format!("{}\u{F012B}{}", "-".repeat(count), "-".repeat(count)) };
    let mut text = build(side_count);
    let mut width = estimate_text_width(&text, style);

    while width > available_width && side_count > 8 {
        side_count -= 1;
        text = build(side_count);
        width = estimate_text_width(&text, style);
    }
    while width < available_width * 0.96 && side_count < 128 {
        let next = build(side_count + 1);
        let next_width = estimate_text_width(&next, style);
        if next_width > available_width {
            break;
        }
        side_count += 1;
        text = next;
        width = next_width;
    }

    (text, width)
}

fn push_tac_receipt_seal_line(
    tree: &mut PageLayoutContext,
    col_node: &mut RenderNode,
    section_index: usize,
    para_index: usize,
    line_top: f64,
    col_area: &LayoutRect,
    styles: &ResolvedStyleSet,
    seal: TacReceiptSealLine,
) {
    let mut style = resolved_to_text_style(styles, seal.char_style_id, seal.lang_index);
    style.available_width = col_area.width;
    let (text, width) = receipt_seal_line_text(seal.filler_count, &style, col_area.width);
    let line_height = seal.line_height_px.max(style.font_size * 1.2).max(1.0);
    let baseline = seal.baseline_px.max(if style.font_size > 0.0 {
        style.font_size * 0.85
    } else {
        10.0
    });
    let line_id = tree.next_id();
    let mut line_node = RenderNode::new(
        line_id,
        RenderNodeType::TextLine(TextLineNode::with_para_vpos(
            line_height,
            baseline,
            section_index,
            para_index,
            0,
            seal.vpos_hu,
        )),
        BoundingBox::new(col_area.x, line_top, col_area.width, line_height),
    );
    let run_id = tree.next_id();
    let run_node = RenderNode::new(
        run_id,
        RenderNodeType::TextRun(TextRunNode {
            text,
            style,
            char_shape_id: Some(seal.char_style_id),
            para_shape_id: Some(seal.para_style_id),
            section_index: Some(section_index),
            para_index: Some(para_index),
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        }),
        BoundingBox::new(
            col_area.x + (col_area.width - width).max(0.0) / 2.0,
            line_top,
            width.min(col_area.width),
            line_height,
        ),
    );
    line_node.children.push(run_node);
    col_node.children.push(line_node);
}

fn f081c_marker_count(chars: &[char]) -> Option<usize> {
    let count = chars.len();
    if (1..=2).contains(&count) && chars.iter().all(|ch| *ch == '\u{F081C}') {
        Some(count)
    } else {
        None
    }
}

fn tac_receipt_post_f081c_line(
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    table: &crate::model::table::Table,
    control_index: usize,
    dpi: f64,
) -> Option<TacPostF081cLine> {
    if control_index != 0
        || !table.common.treat_as_char
        || para.line_segs.len() < 2
        || !tac_filler_line_has_signature_marker(composed)
    {
        return None;
    }

    let positions = para.control_text_positions();
    let table_pos = *positions.get(control_index)?;
    let text_chars: Vec<char> = para.text.chars().collect();
    if table_pos >= text_chars.len() {
        return None;
    }
    let next_control_pos = positions
        .iter()
        .enumerate()
        .filter_map(|(ci, pos)| {
            (ci != control_index && *pos > table_pos).then_some((*pos).min(text_chars.len()))
        })
        .min()
        .unwrap_or(text_chars.len());
    let marker_chars = text_chars.get(table_pos..next_control_pos)?;
    let count = f081c_marker_count(marker_chars)?;

    let comp = composed?;
    let line = comp.lines.iter().find(|line| {
        line.char_start == table_pos
            && line
                .runs
                .iter()
                .flat_map(|run| run.text.chars())
                .eq(marker_chars.iter().copied())
    })?;
    let run = line.runs.first()?;
    Some(TacPostF081cLine {
        count,
        baseline_px: hwpunit_to_px(line.baseline_distance, dpi),
        char_style_id: run.char_style_id,
        lang_index: run.lang_index,
    })
}

#[allow(clippy::too_many_arguments)]
fn push_tac_post_f081c_line(
    tree: &mut PageLayoutContext,
    col_node: &mut RenderNode,
    section_index: usize,
    para_index: usize,
    table: &crate::model::table::Table,
    table_y_start: f64,
    col_area: &LayoutRect,
    styles: &ResolvedStyleSet,
    marker: TacPostF081cLine,
    dpi: f64,
) {
    let style = resolved_to_text_style(styles, marker.char_style_id, marker.lang_index);
    let font_size = style.effective_font_size();
    // [#5785 후속] 표 오른쪽 끝 마커 위치도 흐름 폭과 같은 규칙을 써야 한다.
    let table_width_hu: u32 = table.flow_width_hu();
    let marker_x = col_area.x + hwpunit_to_px(table_width_hu as i32, dpi);
    let width = (font_size * 0.45 * marker.count as f64).max(4.0);
    let stroke_width = (font_size * 0.055).clamp(0.5, 1.0);
    // The stored baseline belongs to the inline line box, while table_y_start
    // is the border origin after consuming the table's outer top margin.
    // Convert back to the line origin before applying a text baseline.
    let line_origin = table_y_start - hwpunit_to_px(table.outer_margin_top as i32, dpi);
    let line_y = line_origin + marker.baseline_px - font_size * 0.26;
    let mut line = LineNode::new(
        marker_x,
        line_y,
        marker_x + width,
        line_y,
        LineStyle {
            color: style.color,
            width: stroke_width,
            dash: StrokeDash::Solid,
            ..Default::default()
        },
    );
    line.section_index = Some(section_index);
    line.para_index = Some(para_index);

    let id = tree.next_id();
    let bbox = line.ink_bbox();
    col_node
        .children
        .push(RenderNode::new(id, RenderNodeType::Line(line), bbox));
}

fn table_has_detached_para_flow_object(table: &crate::model::table::Table) -> bool {
    table
        .cells
        .iter()
        .flat_map(|cell| cell.paragraphs.iter())
        .flat_map(|p| p.controls.iter())
        .any(|ctrl| match ctrl {
            Control::Picture(pic) => {
                !pic.common.treat_as_char
                    && !pic.common.flow_with_text
                    && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(pic.common.vert_rel_to, VertRelTo::Para)
            }
            Control::Shape(shape) => {
                let common = shape.common();
                !common.treat_as_char
                    && !common.flow_with_text
                    && matches!(common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(common.vert_rel_to, VertRelTo::Para)
            }
            _ => false,
        })
}

type ParaFloatLanes = std::collections::HashMap<usize, FloatLaneSet>;

#[derive(Debug, Clone, Copy)]
struct VisibleFloatExclusion {
    /// Fixed page geometry survives paragraph cursor advancement/backtracking.
    fixed_textbox: bool,
    /// visible host 문단의 양수 offset 자리차지 표가 후속 본문을 밀어내야 하는 y 구간.
    top: f64,
    bottom: f64,
    /// 이 zone 을 만든 표가 앵커된 host 문단 index. 같은 문단의 텍스트(섹션 제목)는
    /// 자기 표가 만든 zone 에 밀리면 안 된다 — 한컴은 제목을 문단 앵커(표 위)에 두고
    /// 양수 offset 표를 그 아래에 둔다. consume 시 self-owned zone 을 skip 하는 데 쓴다.
    owner_para: usize,
    /// 이 zone 을 만든 표의 컨트롤 번호. 그림·글상자가 만든 zone 은 None.
    owner_table: Option<usize>,
    /// true: 후속 본문 줄도 이 밴드를 피한다(자리차지 T&B 표).
    /// false: 본문은 옆을 흐르고, 후속 자리차지(T&B) 표만 밴드 아래로 밀린다
    /// (어울림 Square 그림, #5929).
    blocks_text: bool,
    /// 앵커 문단의 글 원점 y와 그 첫 저장 줄 vpos. 후속 문단의 저장 줄이 밴드
    /// 아래끝에서 시작하는지 같은 저장 축으로 잰다. 근거가 없으면 None.
    owner_stored_origin: Option<(f64, i32)>,
}

/// 그린 노드에서 해당 컨트롤의 페인트 bbox 를 찾는다.
fn find_painted_control_bbox(
    node: &RenderNode,
    para_index: usize,
    control_index: usize,
) -> Option<BoundingBox> {
    let hit = match &node.node_type {
        RenderNodeType::Image(img) => {
            img.para_index == Some(para_index) && img.control_index == Some(control_index)
        }
        _ => false,
    };
    if hit && node.bbox.height > 0.0 {
        return Some(node.bbox);
    }
    node.children
        .iter()
        .rev()
        .find_map(|child| find_painted_control_bbox(child, para_index, control_index))
}

/// [#5929] 어울림(Square) 그림은 본문 흐름 y 를 밀지 않지만, allowOverlap=0 이면
/// 후속 자리차지(T&B) 표는 그림과 겹치면 안 된다. 본문 텍스트는 그림 옆을 흐르므로
/// `blocks_text=false`.
fn square_picture_side_wrap_exclusion(
    para: &Paragraph,
    para_index: usize,
    control_index: usize,
    col_node: &RenderNode,
) -> Option<VisibleFloatExclusion> {
    let Control::Picture(pic) = para.controls.get(control_index)? else {
        return None;
    };
    if pic.common.treat_as_char
        || pic.common.allow_overlap
        || !matches!(pic.common.text_wrap, TextWrap::Square)
        || !matches!(pic.common.vert_rel_to, VertRelTo::Para)
    {
        return None;
    }
    let bbox = find_painted_control_bbox(col_node, para_index, control_index)?;
    if bbox.height <= 0.0 {
        return None;
    }
    Some(VisibleFloatExclusion {
        fixed_textbox: false,
        top: bbox.y,
        bottom: bbox.y + bbox.height,
        owner_para: para_index,
        owner_table: None,
        blocks_text: false,
        owner_stored_origin: None,
    })
}

fn render_node_contains_text_for_para(node: &RenderNode, para_index: usize) -> bool {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.para_index == Some(para_index) {
            return true;
        }
    }
    node.children
        .iter()
        .any(|child| render_node_contains_text_for_para(child, para_index))
}

fn insert_before_para_text(parent: &mut RenderNode, para_index: usize, mut nodes: Vec<RenderNode>) {
    if nodes.is_empty() {
        return;
    }
    if let Some(pos) = parent
        .children
        .iter()
        .position(|child| render_node_contains_text_for_para(child, para_index))
    {
        for (offset, node) in nodes.drain(..).enumerate() {
            parent.children.insert(pos + offset, node);
        }
    } else {
        parent.children.extend(nodes);
    }
}

fn page_item_is_treat_as_char_picture_only(item: &PageItem, paragraphs: &[Paragraph]) -> bool {
    let para_index = match item {
        PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph { para_index, .. }
        | PageItem::Table { para_index, .. }
        | PageItem::PartialTable { para_index, .. }
        | PageItem::Shape { para_index, .. } => *para_index,
        PageItem::EndnoteSeparator { .. } => return false,
    };
    paragraphs
        .get(para_index)
        .map(|para| {
            para.text.trim().is_empty()
                && para.controls.iter().any(|ctrl| match ctrl {
                    Control::Picture(pic) => pic.common.treat_as_char,
                    Control::Shape(shape) => shape.common().treat_as_char,
                    _ => false,
                })
        })
        .unwrap_or(false)
}

/// [#2813] 빈 host 문단의 para-relative TopAndBottom 표 스택 뒤로 이연된 앵커 줄이다.
///
/// typeset은 한글 문서순을 보존하기 위해 `Table → Table → PartialParagraph` 순서로
/// PageItem을 남긴다. 마지막 줄은 공백뿐이라 잉크·높이를 만들 필요가 없지만, 일반
/// PartialParagraph layout 경로를 태우면 표의 실제 측정 높이를 다시 더해 본문 밖에서
/// 빈 줄을 그리려 한다. 앞쪽에 같은 host의 float 표가 두 개 이상 있는 경우에만 이를
/// 식별해 item 순서는 보존하고 빈 줄의 draw/flow advance는 생략한다.
fn is_deferred_blank_para_float_stack_anchor(
    item: &PageItem,
    item_ordinal: usize,
    items: &[PageItem],
    paragraphs: &[Paragraph],
) -> bool {
    let PageItem::PartialParagraph {
        para_index,
        start_line,
        ..
    } = item
    else {
        return false;
    };
    if *start_line != 0
        || paragraphs
            .get(*para_index)
            .map(para_has_visible_text)
            .unwrap_or(true)
        // [#7687] 양수 오프셋 표를 품은 다중 자리차지 host 의 빈 줄은 첫 띠 아래에 실제로
        // 놓이는 흐름 요소다(조판이 같은 줄을 전진시킨다) — 일반 글줄 경로로 그린다.
        || paragraphs
            .get(*para_index)
            .is_some_and(is_textless_coanchored_float_host)
    {
        return false;
    }

    // 바로 앞에 연속된 표만 세어, 같은 host의 이전 표가 우연히 둘 이상 있었다는 이유로
    // 일반 빈 문단의 간격을 없애지 않는다.
    let coanchored_float_count = items[..item_ordinal]
        .iter()
        .rev()
        .take_while(|previous| {
            let PageItem::Table {
                para_index: table_para_index,
                control_index,
            } = previous
            else {
                return false;
            };
            *table_para_index == *para_index
                && paragraphs
                    .get(*table_para_index)
                    .and_then(|para| para.controls.get(*control_index))
                    .is_some_and(|control| {
                        matches!(control, Control::Table(table)
                            if is_para_topbottom_float(&table.common))
                    })
        })
        .count();

    coanchored_float_count >= 2
}

/// [#8426] 같은 단에서 비-TAC 표 항목 **뒤에** 같은 host 문단의 글줄 항목이 놓였는지.
///
/// typeset 은 host 줄이 표 아래에 있으면 `Table → PartialParagraph` 순서로 남긴다.
/// 그 조각이 줄 높이·간격을 소비하므로 표 경로는 그 줄 상자를 대체 간격으로 더하지 않는다.
/// 저장 사다리가 host 줄을 표 **아래**에 두었을 때만 해당한다 — 앞 문단 끝에서 host 줄
/// 원점까지가 표 높이 이상이어야 한다. 줄이 표 상단과 같은 자리(결재 양식 첫 문단, vpos 0)
/// 이면 조각이 줄을 다시 쌓지 않으므로 기존 간격 계약을 유지한다.
fn host_line_item_follows_table(
    page_content: &PageContent,
    paragraphs: &[Paragraph],
    para_index: usize,
    control_index: usize,
) -> bool {
    let Some(para) = paragraphs.get(para_index) else {
        return false;
    };
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return false;
    };
    let [host_line] = para.line_segs.as_slice() else {
        return false;
    };
    let previous_end = para_index
        .checked_sub(1)
        .and_then(|index| paragraphs.get(index))
        .and_then(|previous| previous.line_segs.last())
        .map_or(0, |last| {
            last.vertical_pos
                .saturating_add(last.line_height)
                .saturating_add(last.line_spacing)
        });
    let host_below_table =
        host_line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && i64::from(host_line.vertical_pos) - i64::from(previous_end)
                >= i64::from(table.common.height);
    host_below_table
        && page_content.column_contents.iter().any(|column| {
            column
                .items
                .iter()
                .position(|item| {
                    matches!(item, PageItem::Table { para_index: p, control_index: c }
                    if *p == para_index && *c == control_index)
                })
                .is_some_and(|table_at| {
                    column.items[table_at + 1..].iter().any(|item| {
                        matches!(item,
                        PageItem::PartialParagraph { para_index: p, .. }
                        | PageItem::FullParagraph { para_index: p }
                            if *p == para_index)
                    })
                })
        })
}

/// 표 경로의 단일 레벨 (표 → 셀 → 문단)
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct CellPathEntry {
    /// 문단 내 컨트롤 인덱스 (표)
    pub control_index: usize,
    /// 표의 셀 번호. 도형이면 독립 글상자는 0, 묶음은 원본 깊이 우선 글상자 번호다.
    pub cell_index: usize,
    /// 셀 내 문단 인덱스
    pub cell_para_index: usize,
    /// 텍스트 방향 (0=가로, 1=세로/영문눕힘, 2=세로/영문세움)
    pub text_direction: u8,
}

/// 표 셀 내부 문단 편집용 컨텍스트 (중첩 표 경로 지원)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CellContext {
    /// 최외곽 표를 소유한 구역 문단 인덱스
    pub parent_para_index: usize,
    /// 표 경로 (depth 1=단일 표, depth 2+=중첩 표)
    pub path: Vec<CellPathEntry>,
    /// [#5820] 글상자(drawText) 내부 문단 여부 — 표 셀과 달리 한글은 글상자
    /// 안에서도 셀 밖 규칙(오른쪽 정렬 말미 공백 제외)을 적용한다.
    pub in_textbox: bool,
}

/// [#2091] 표 컨트롤 블록 배치 결과 — early_return 은 원본의 함수 조기 return 신호.
struct TableControlOut {
    y_offset: f64,
    tac_seg_applied: bool,
    para_float_lane_info: Option<(f64, f64, f64, f64, f64, Option<f64>)>,
    early_return: Option<(f64, bool)>,
}

/// [#2091] 표 컨트롤 블록 배치의 문단-스코프 스칼라 묶음.
#[derive(Clone, Copy)]
struct TableControlVars {
    y_offset: f64,
    para_y_for_table: f64,
    tac_table_y_before: f64,
    host_text_precedes: bool,
    is_tac: bool,
    is_current_empty_para_float: bool,
    is_current_empty_square_sibling_float: bool,
    is_current_visible_para_float: bool,
    is_first_empty_para_float_control: bool,
    /// [#6032] 빈-host anchor 가 저장 vpos 로 되감겨 스냅됐는지 — 이 경우 흐름도
    /// 물리 사다리 여분(v_off+outer)을 계상해야 다음 문단이 표 위로 올라오지 않는다.
    rewind_anchor_snapped: bool,
    para_index: usize,
    control_index: usize,
}

impl CellContext {
    /// 최외곽 표의 컨트롤 인덱스 — 빈 경로면 None (HWP 변조/편집 API로 빈 경로 생성 가능).
    pub fn outermost_control(&self) -> Option<usize> {
        self.path.first().map(|e| e.control_index)
    }
    /// 최외곽 표의 셀 인덱스 — 빈 경로면 None.
    pub fn outermost_cell(&self) -> Option<usize> {
        self.path.first().map(|e| e.cell_index)
    }
    /// 최외곽 표의 셀 문단 인덱스 — 빈 경로면 None.
    pub fn outermost_cell_para(&self) -> Option<usize> {
        self.path.first().map(|e| e.cell_para_index)
    }
    /// 최내곽 레벨의 엔트리 — 빈 경로면 None.
    pub fn innermost(&self) -> Option<&CellPathEntry> {
        self.path.last()
    }
    /// 텍스트 방향 (최내곽 기준) — 빈 경로면 None.
    pub fn text_direction(&self) -> Option<u8> {
        self.innermost().map(|e| e.text_direction)
    }

    /// [#4334] 이 경로가 가리키는 **중첩 표 자신의** `(para_index, control_index)` —
    /// `layout_table`/`layout_partial_table_item` 의 `table_meta` 인자 형태 그대로다.
    /// 경로 마지막 항목이 그 중첩 표 컨트롤이고, 한 단계 바깥 항목의 `cell_para_index`
    /// 가 그 표를 담은 셀 문단이다. depth 1(최외곽 표)은 바깥 레벨이 없어 `None`.
    ///
    /// 재귀 중첩 표를 배치하는 세 곳(`table_layout.rs` 2곳, `table_partial.rs` 1곳)이
    /// `table_meta: None` 을 넘겨 `TableNode.para_index`/`control_index` 가 항상 비어
    /// 있었다 — #4334 stage3 가 실측한 "문서 위치 없는 노드" 의 주된 원인이다.
    pub fn nested_table_meta(&self) -> Option<(usize, usize)> {
        let table_entry = self.path.last()?;
        let parent_entry = self.path.get(self.path.len().checked_sub(2)?)?;
        Some((parent_entry.cell_para_index, table_entry.control_index))
    }

    /// (cell_index, cell_para_index, outer_table_control_index) — 최내곽 entry 의 3 필드.
    /// ImageNode / RectangleNode 등의 cell context 3 필드 매핑 boilerplate 통합용.
    /// path 가 비어있으면 (None, None, None).
    pub fn last_image_indices(&self) -> (Option<usize>, Option<usize>, Option<usize>) {
        match self.path.last() {
            Some(e) => (
                Some(e.cell_index),
                Some(e.cell_para_index),
                Some(e.control_index),
            ),
            None => (None, None, None),
        }
    }
}

/// [#6778] 항목이 가리키는 문단 서수.
fn page_item_para_index(item: &PageItem) -> Option<usize> {
    match item {
        PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph { para_index, .. }
        | PageItem::Table { para_index, .. }
        | PageItem::PartialTable { para_index, .. }
        | PageItem::Shape { para_index, .. } => Some(*para_index),
        PageItem::EndnoteSeparator { .. } => None,
    }
}

/// 항목이 그리는 첫 줄 서수 — 문단 중간에서 시작하는 조각만 0 이 아니다.
fn page_item_first_line(item: &PageItem) -> usize {
    match item {
        PageItem::PartialParagraph { start_line, .. } => *start_line,
        _ => 0,
    }
}

/// [#6778] 저장 사다리가 이 문단을 **개체 오른쪽 레인**에 두었는가.
///
/// 두 조건을 **모두** 요구한다. 둘 다 개체 상자와 직접 대조하므로, 폭만 우연히 맞는
/// 큰 들여쓰기 문단은 걸리지 않는다.
///
/// 1. **줄 시작이 개체의 오른쪽 경계 밖**이다 — `column_start >= object_right_hu`.
///    개체와 겹치지 않으려면 레인은 그 밖에서 시작할 수밖에 없다. 들여쓰기는 개체와
///    무관한 값이라 이 대조에서 갈린다(156757920: `cs=17626` vs 개체 우단 `17070`;
///    두 글자 들여쓰기 `≈2000` 은 통과 못 한다).
/// 2. **좁아진 폭이 개체 폭의 절반 이상**이다 — 개체가 실제로 그 줄을 밀어낸 증거.
///
/// ⚠ `column_start == 0` 인 **왼쪽 레인은 이 술어가 잡지 않는다.** 개체가 오른쪽에
/// 놓이고 글이 왼쪽으로 흐르는 형상(`#4090` 156492236: `horz=문단(26319)`, 후속
/// 문단 `cs=0`)이 여기 해당한다 — 렌더가 이미 제자리에 놓으므로 손대지 않는다.
/// 이 축이 고치는 것은 **오른쪽 레인**뿐이다.
///
/// 판정 대상은 항목이 **실제로 그리는 첫 줄**이다(`first_line`). 접두 줄만 개체 옆
/// 레인에 두고 나머지를 전폭 `PartialParagraph` 로 내보낸 문단(#4599, 156714641
/// p1 pi13 lines 7..9)에서 문단 첫 줄을 보면 전폭 꼬리를 레인으로 오판해, 흐름이
/// host 줄 높이로 되감기고 꼬리가 표·접두 줄 위에 겹쳐 그려진다.
fn stored_seg_is_side_lane(
    para: Option<&Paragraph>,
    first_line: usize,
    col_w_hu: i32,
    object_left_hu: i32,
    object_right_hu: i32,
) -> bool {
    let Some(para) = para else {
        return false;
    };
    let Some(seg) = para
        .line_segs
        .iter()
        .skip(first_line)
        .find(|s| s.tag & 0x8000_0000 == 0)
    else {
        return false;
    };
    let cs = seg.column_start as i64;
    let sw = seg.segment_width as i64;
    if sw <= 0 || cs <= 0 || object_right_hu <= 0 {
        return false;
    }
    // (1) 개체 오른쪽 경계 밖에서 시작하는가.
    if cs < object_right_hu as i64 {
        return false;
    }
    // (2) 개체 폭의 절반 이상 좁아졌는가.
    let object_w_hu = (object_right_hu - object_left_hu).max(0) as i64;
    (col_w_hu as i64 - sw) * 2 >= object_w_hu
}

fn para_has_visible_text(para: &Paragraph) -> bool {
    para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
}

/// The first empty host owns the column origin and its saved successor owns
/// the entire outer height of a paragraph-relative top/bottom table.
pub(crate) fn stored_leading_topbottom_advance(
    paragraphs: &[Paragraph],
    owner: usize,
    table: &crate::model::table::Table,
) -> Option<i32> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let para = paragraphs.get(owner)?;
    let next = paragraphs.get(owner + 1)?;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if para_has_visible_text(para)
        || para.stored_text_partition_is_dirty()
        || line.vertical_pos != 0
        || line.segment_width != 0
    {
        return None;
    }
    let common = &table.common;
    if common.treat_as_char
        || common.text_wrap != crate::model::shape::TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != crate::model::shape::VertAlign::Top
        || common.allow_overlap
        || table.caption.is_some()
    {
        return None;
    }
    let offset = signed_hwpunit(common.vertical_offset);
    let advance = i32::try_from(
        i64::from(common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
            + i64::from(offset),
    )
    .ok()?;
    if advance <= 0 {
        return None;
    }
    let witnessed = |paragraph: &Paragraph| {
        !paragraph.stored_text_partition_is_dirty()
            && paragraph
                .line_segs
                .first()
                .is_some_and(|following| following.vertical_pos == advance)
    };
    if offset == 0 && common.flow_with_text && witnessed(next) {
        return Some(advance);
    }
    // The opening header table may extend into the header band. A subsequent
    // physical column's first saved line independently proves the reserved end,
    // even when the first column's successor has been reflowed on an old save.
    if offset < 0
        && !common.flow_with_text
        && common.horz_rel_to == HorzRelTo::Column
        && common.horz_align == HorzAlign::Left
        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    {
        let boundary = paragraphs[owner + 1..]
            .iter()
            .find(|paragraph| paragraph.column_type != ColumnBreakType::None)?;
        if boundary.column_type == ColumnBreakType::Column
            && witnessed(boundary)
            && boundary.line_segs[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        {
            return Some(advance);
        }
    }
    None
}

/// [#7203] 쪽(단) 맨 위에 앉은 어울림(TAC) 표 호스트의 저장 첫 줄 `vertical_pos`(px).
///
/// `LINE_SEG.vertical_pos` 는 문단 기준이 아니라 쪽(단) 상단 기준 절대값이다. 호스트
/// 문단이 단 맨 위에 오면 흐름 커서가 곧 단 상단이므로 저장값이 그대로 위 여백이 된다.
/// 본문 문단은 `paragraph_layout` 의 column-top 계약(Task #1811)이 이 값을 싣는데, 빈
/// 앵커 문단의 TAC 표는 `PageItem::FullParagraph` 가 발행되지 않아 그 블록을 못 타고
/// 저장값이 0 으로 뭉개졌다.
///
/// 정본 `pdf/hwpctl_API_v2.4-hwp-2020.pdf` 가 두 갈래를 갈라 준다 — 쪽 맨 위에 놓인 표
/// 15건 중 저장 `vpos=500HU`(6.67px)인 8건만 정본 윗변 `142.56` 대 rhwp `136.00` 으로
/// 어긋났고(`+6.56px`, 8건 전부 같은 값), `vpos=0` 인 1건과 자리차지 6건은
/// `136.01` 대 `136.00` 으로 이미 맞았다.
///
/// 상한은 Task #1811 과 같은 계약이다 — 쪽-상대 증거인 `vpos ≤ spacing_before` 만 쓰고
/// 누적축 인코딩(`vpos ≫ spacing_before`)은 쪽-상대 증거가 아니므로 종전대로 버린다.
/// 합성 사다리(`TAG_IMPLEMENTATION_PROPERTY`)도 증거가 아니다.
fn tac_column_top_stored_vpos_px(para: &Paragraph, spacing_before: f64, dpi: f64) -> Option<f64> {
    let seg = para.line_segs.first()?;
    if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return None;
    }
    if seg.vertical_pos <= 0 {
        return None;
    }
    let vpos_px = hwpunit_to_px(seg.vertical_pos, dpi);
    (vpos_px <= spacing_before + 0.5).then_some(vpos_px)
}

pub(crate) fn para_has_non_whitespace_text(para: &Paragraph) -> bool {
    para.text
        .chars()
        .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace())
        || crate::renderer::is_unstored_whitespace_object_host(para)
}

/// [#5584] 자리차지 표 호스트 문단의 **저장 줄 전부가 표 위**인가.
///
/// 한글은 호스트 텍스트를 표의 세로 오프셋보다 앞선 저장 vpos 에 그대로 둔다
/// (00072 별표 제목: 저장 줄 3420 < 표 vertOffset 4129 → 1쪽 표 위). rhwp 는
/// RowBreak 자리차지 표의 호스트 텍스트를 마지막 조각 뒤로 미루는 계약
/// (`defer_visible_rowbreak_host_text`)을 쓰는데, 그 계약은 표 **아래**에 놓이는
/// 서명란·발신명의 호스트를 위한 것이라 이 형상에서는 제목을 마지막 쪽 표
/// 하단 밖으로 보냈다. 저장 기하가 "전 줄이 표 위"를 증언할 때만 지연을 끈다 —
/// 일부 줄만 위인 혼합 형상은 뒤 텍스트가 소실될 수 있어 제외한다.
pub(crate) fn stored_host_lines_precede_float(
    para: &Paragraph,
    table: &crate::model::table::Table,
    control_index: usize,
) -> bool {
    let v_off = signed_hwpunit(table.common.vertical_offset);
    if v_off <= 0 {
        return false;
    }
    let stored: Vec<&crate::model::paragraph::LineSeg> = para
        .line_segs
        .iter()
        .filter(|ls| ls.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    let Some(base) = stored.first().map(|ls| ls.vertical_pos) else {
        return false;
    };
    // [#6860] `v_off` 의 기준은 문단 첫 줄이 아니라 **앵커 줄**(표 제어 문자가 실린
    // 저장 줄)이다. 호스트가 한 줄이면 둘이 같아 #5584·#1686 핀은 그대로다.
    let anchor_top = stored_float_anchor_line_top(para, control_index, &stored).unwrap_or(base);
    let float_top = (anchor_top as i64 - base as i64) + v_off as i64;
    // 줄이 표 상단 **위에서 끝나야** 한다 — 표 상단이 줄 밴드 안이면 그
    // 줄은 표의 앵커 줄이지 선행 줄이 아니다(pr-1674 #1686 핀: v_off 607 <
    // 줄 높이 1200 → 안내문은 표 뒤가 정답). 00072 제목은 v_off 4129 ≥ 줄
    // 끝 1500 으로 표 위 선행 줄임이 증명된다.
    stored
        .iter()
        .all(|ls| (ls.vertical_pos as i64 - base as i64) + i64::from(ls.line_height) <= float_top)
}

/// [#6860] 자리차지 개체의 **앵커 줄** 상단 — 그 개체의 제어 문자가 실린 저장 줄이다.
///
/// 한글은 `vertOffset` 을 문단 첫 줄이 아니라 앵커 줄 기준으로 잰다. 3067979 문단 1523
/// (호스트 2줄, 표 제어 문자는 텍스트 맨 끝)의 저장 기하가 그 증거다 — 앵커 줄1 기준
/// 표 상단 32332+1256 = 33588 은 줄1 끝(33332) 바로 아래인데, 첫 줄 기준 30732+1256 =
/// 31988 은 줄0 이 끝난(31732) 뒤 줄1 이 시작(32332)하기도 전인 빈 자리다.
///
/// 제어 문자 위치를 못 구하면 `None` 을 돌려 호출부가 첫 줄로 되돌아가게 한다 — 호스트가
/// 한 줄이면 어느 쪽이든 같은 값이라 종전 계약(#5584 · #1686)은 그대로다.
pub(crate) fn stored_float_anchor_line_top(
    para: &Paragraph,
    control_index: usize,
    stored: &[&crate::model::paragraph::LineSeg],
) -> Option<i32> {
    // 줄의 `text_start` 와 같은 축(HWP5 UTF-16)으로 올려서 견준다.
    let anchor_u16 = if para.char_offsets.is_empty() {
        // [#6879] 글자가 하나도 없이 개체만 실린 문단은 `char_offsets` 가 비어 있어
        // 위 사상이 불가능하다. 이 형상에서는 인라인 개체 하나가 축을 정확히 8 유닛씩
        // 차지하므로 **앞선 인라인 개체 수 × 8** 이 곧 제어 문자 자리다
        // (156767332 pi=73: TAC 라벨 뒤 float → 8, 저장 줄1 `textpos=8` 과 일치).
        let inline_before = para
            .controls
            .iter()
            .take(control_index)
            .filter(|ctrl| {
                matches!(
                    ctrl,
                    Control::Shape(_)
                        | Control::Table(_)
                        | Control::Picture(_)
                        | Control::Equation(_)
                        | Control::Footnote(_)
                        | Control::Endnote(_)
                        | Control::AutoNumber(_)
                )
            })
            .count();
        (inline_before as u32).saturating_mul(8)
    } else {
        let char_pos = para.control_text_positions().get(control_index).copied()?;
        // 제어 문자가 텍스트 끝에 있으면 `char_offsets` 범위를 벗어나므로 마지막 글자
        // 바로 뒤로 잡는다.
        para.char_offsets
            .get(char_pos)
            .copied()
            .or_else(|| para.char_offsets.last().map(|last| last + 1))?
    };
    stored
        .iter()
        .rev()
        .find(|ls| para.line_seg_text_start_of(ls.text_start) <= anchor_u16)
        .map(|ls| ls.vertical_pos)
}

/// [#6860] 앵커 줄이 문단 첫 줄보다 아래일 때 그 **간격**(px).
///
/// `vertOffset` 의 기준점이 앵커 줄이므로 개체의 세로 원점도 그만큼 내려가야 한다.
/// 3067979 문단 1523: 앵커 줄1 이 첫 줄보다 1600HU(21.3px) 아래고, 정본도 캡션·표를
/// 딱 그만큼 아래에 그린다(정본 캡션 상단 = 둘째 줄 상단 + 16.2, 첫 괘선 = +29.7).
///
/// [`stored_host_lines_precede_float`] 이 참일 때만 돌려준다 — 그 게이트가 거짓이면
/// 호스트 줄이 개체 아래로 가는 형상이라 원점을 옮길 근거가 없다. 호스트가 한 줄이거나
/// 제어 문자가 첫 줄에 있으면 0 이므로 종전 배치가 그대로 보존된다.
pub(crate) fn stored_float_anchor_offset_px(
    para: &Paragraph,
    table: &crate::model::table::Table,
    control_index: usize,
    dpi: f64,
) -> f64 {
    hwpunit_to_px(
        stored_float_anchor_offset_hu(para, table, control_index),
        dpi,
    )
}

/// [#6860] 같은 값의 HWPUNIT 판 — 저장 사다리와 같은 축에서 견주는 호출부용.
///
/// `#6879`(typeset 의 `#5807` 판별식)는 TAC 줄 높이(HWPUNIT)와 직접 비교하므로 px 로
/// 내려갔다 오면 반올림이 섞인다.
pub(crate) fn stored_float_anchor_offset_hu(
    para: &Paragraph,
    table: &crate::model::table::Table,
    control_index: usize,
) -> i32 {
    if !stored_host_lines_precede_float(para, table, control_index) {
        return 0;
    }
    let stored: Vec<&crate::model::paragraph::LineSeg> = para
        .line_segs
        .iter()
        .filter(|ls| ls.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    let Some(base) = stored.first().map(|ls| ls.vertical_pos) else {
        return 0;
    };
    let Some(anchor_top) = stored_float_anchor_line_top(para, control_index, &stored) else {
        return 0;
    };
    (anchor_top - base).max(0)
}

/// [#8441] 앞 TAC 형제가 줄을 차지한 문단에서 자기 저장 줄에 실린 글자처럼 취급한 그림의
/// 줄 위치(문단 첫 줄 기준, HU). 같은 쪽에서 앞 줄 뒤로 이어지는 저장 줄 사다리일 때만 쓴다.
///
/// 앞 TAC 항목이 문단 원점을 진행된 흐름 y 로 갱신한 뒤 줄 높이 대조로 앞 줄 높이를 다시
/// 더하면 그림이 앞 줄만큼 두 번 내려간다(156715172 pi=47: 저장 줄1 vpos 4480 → 한컴 그림
/// 위끝 153.9px, rhwp 220.6px). 저장 사다리가 원점을 정하므로 그 이중 계상이 없다.
pub(crate) fn stored_tac_picture_line_offset_hu(
    para: &Paragraph,
    control_index: usize,
) -> Option<i32> {
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para_has_visible_text(para)
        || !has_line_taking_tac_sibling_before(para, control_index)
    {
        return None;
    }
    let line = control_line_seg_index(para, control_index).filter(|&line| line > 0)?;
    let segs = para.line_segs.get(..=line)?;
    if segs
        .iter()
        .any(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let (prev, own) = (&segs[line - 1], &segs[line]);
    // 쪽 되감김(vpos 리셋)이면 같은 쪽 사다리가 아니다.
    (own.vertical_pos >= prev.vertical_pos + prev.line_height)
        .then(|| own.vertical_pos - segs[0].vertical_pos)
}

/// [#6879] 이 float 보다 **앞에** 줄을 차지하는 TAC 형제가 있는가.
///
/// `#6879` 가 앵커 줄 기준점을 조각 경로 밖(일반 배치·흐름 예약)까지 넓힌 형상은
/// "TAC 형제가 첫 줄을 차지하고 그 **뒤에** float 이 앵커된" 문단이다
/// (156767332 pi=73: ci=0 라벨 `tac=1` → ci=1 float).
///
/// 그 형제가 없으면 원점을 내릴 근거가 없다. 제어 문자가 여러 줄짜리 본문 **끝**에
/// 실린 평범한 문단도 앵커 줄이 마지막 줄로 잡히는데, 여기서 원점을 내리면
/// `#6718` 의 `vpos == 0` 되감김이 무효가 된다 — 27469 pi=23(표 하나 · `tac=false` ·
/// 형제 없음 · 제어 문자가 126자 끝 · 저장 줄 3개 spread 5280HU = 70.4px)에서
/// 4쪽 본문이 쪽 하한을 73.6px 넘었다.
///
/// 조각 경로(`#6860`)는 이 게이트를 쓰지 않는다 — 3067979 문단 1523 은 형제가 없어도
/// 앵커 줄 기준이 정본과 맞고, 그 경로는 `#6718` 되감김과 만나지 않는다.
pub(crate) fn has_line_taking_tac_sibling_before(para: &Paragraph, control_index: usize) -> bool {
    para.controls
        .iter()
        .take(control_index)
        .any(|ctrl| ctrl.is_treat_as_char_object())
}

/// [#6879] 일반 배치·흐름 예약이 쓰는 앵커 오프셋 — TAC 형제가 있을 때만 0 이 아니다.
///
/// 두 호출부가 같은 값을 봐야 배치와 예약이 어긋나지 않으므로 게이트를 여기 한 곳에
/// 둔다. 게이트가 거짓이면 종전(문단 상단 기준) 동작 그대로다.
pub(crate) fn tac_sibling_float_anchor_offset_px(
    para: &Paragraph,
    table: &crate::model::table::Table,
    control_index: usize,
    dpi: f64,
) -> f64 {
    if !has_line_taking_tac_sibling_before(para, control_index) {
        return 0.0;
    }
    stored_float_anchor_offset_px(para, table, control_index, dpi)
}

/// [#8435] 앵커 줄을 밀어낸 자리차지 표의 바깥 상자 안 표 상단(문단 첫 줄 기준 px).
///
/// 저장 밴드가 `바깥 위 여백 + 높이 + 바깥 아래 여백` 을 소유하므로 표 상단은 앵커 줄
/// 자리 + 바깥 위 여백이다(세로 오프셋은 호출부가 더한다). 조판 예약과 layout 이 같은
/// 값을 소비한다. 형상이 아니면 `None`.
pub(crate) fn pushed_anchor_line_table_top_px(
    para: &Paragraph,
    table: &crate::model::table::Table,
    control_index: usize,
    dpi: f64,
) -> Option<f64> {
    if table.caption.is_some() || !has_line_taking_tac_sibling_before(para, control_index) {
        return None;
    }
    stored_pushed_anchor_line_offset_hu(
        para,
        &table.common,
        i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom),
        control_index,
    )
    .map(|hu| hwpunit_to_px(hu + i32::from(table.outer_margin_top), dpi))
}

/// [#8435] 앞 TAC 줄 **뒤** 줄에 앵커된 자리차지 개체가 그 앵커 줄을 자기 아래로
/// 밀어낸 저장 사다리의 개체 원점(문단 첫 줄 기준 HWPUNIT).
///
/// 한/글은 개체의 세로 기준을 앵커 줄이 놓일 자리, 곧 앞 줄의 끝
/// (`vpos + line_height + line_spacing`)으로 잡고 앵커 줄은 개체 아래로 보낸다.
/// 보도자료 끝머리의 담당 부서 TAC 표(줄0) 뒤 로고 표·글상자(줄1, `vertOffset` 0)가
/// 그 형상이다 — 156770078 문단 29: 줄0 끝 3448+780 = 4228, 줄1 vpos 8558,
/// 차이 4330 = 로고 표 바깥 여백 283 + 높이 3764 + 283. 156638890 문단 29: 줄0 끝
/// 6210+452 = 6662, 줄1 vpos 10895, 차이 4233 = 사각형 높이 4233(여백 0).
/// 한컴 2022 Print 도 두 개체를 줄0 끝 바로 아래에 그린다.
///
/// 저장 간격이 개체 상자(오프셋 + 바깥 여백 + 높이)와 **정확히** 같을 때만 그 밀림의
/// 증거로 받아들인다. 앵커가 첫 줄이거나 앞 줄이 개체 위에서 끝나는 #6860 형상
/// (앵커 줄이 밀리지 않음)은 `None` 이라 종전 기준점이 그대로다.
pub(crate) fn stored_pushed_anchor_line_offset_hu(
    para: &Paragraph,
    common: &crate::model::shape::CommonObjAttr,
    outer_margin_hu: i64,
    control_index: usize,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let v_off = i64::from(signed_hwpunit(common.vertical_offset));
    if common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || v_off < 0
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|ls| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let line = control_line_seg_index(para, control_index)?;
    let previous = para.line_segs.get(line.checked_sub(1)?)?;
    let anchor = para.line_segs.get(line)?;
    if previous.line_spacing < 0 {
        return None;
    }
    let previous_end = i64::from(previous.vertical_pos)
        + i64::from(previous.line_height)
        + i64::from(previous.line_spacing);
    let frame = v_off + outer_margin_hu + i64::from(common.height);
    if frame <= 0 || i64::from(anchor.vertical_pos) - previous_end != frame {
        return None;
    }
    i32::try_from(previous_end - i64::from(para.line_segs[0].vertical_pos)).ok()
}

/// 그림 위·아래 캡션은 그림과 함께 세로 공간을 차지한다. 좌우 캡션은 제외한다.
pub(crate) fn picture_vertical_caption_hu(picture: &crate::model::image::Picture, dpi: f64) -> i64 {
    use crate::model::shape::CaptionDirection;
    let Some(caption) = picture.caption.as_ref() else {
        return 0;
    };
    if caption.spacing < 0
        || !matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        )
    {
        return 0;
    }
    let height = crate::renderer::composer::caption_height_px(&picture.caption, dpi);
    (height * 7200.0 / dpi).round() as i64 + i64::from(caption.spacing)
}

/// [#10447] 문단 **첫 줄**에 앵커된 자리차지 개체가 그 첫 줄을 자기 아래로 민 저장
/// 사다리에서 문단 원점(쪽 좌표 HWPUNIT, 첫 줄 vpos 와 같은 축).
///
/// #8435 와 같은 한/글 규칙을 첫 줄에 적용한다 — 문단 기준 세로 오프셋은 문단 원점에서
/// 재고, 앵커 줄은 개체 상자(오프셋 + 바깥 여백 + 높이) 아래로 간다. 그래서 첫 줄 vpos 는
/// `원점 + 상자` 다. 2006 동해명칭 보고서 문단 561: 첫 줄 22110 = 원점 0 + 오프셋 4 +
/// 그림 22106(새 쪽 맨 위), 문단 474: 65896 = 원점 33097(앞 문단 끝) + 603 + 32196.
///
/// 같은 줄에 앵커된 자리차지 개체가 여럿이면 가장 큰 상자가 줄을 민다. 원점이 저장
/// 사다리 위에서 실재하는지(음수가 아님)는 호출부가 쪽·앞 문단과 대조한다. 캡션이 있는
/// 개체, 편집·재조판한 줄, 위로 당긴 개체는 증거로 쓰지 않는다.
pub(crate) fn stored_own_band_first_line_origin_hu(para: &Paragraph) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let first = para.line_segs.first()?;
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|ls| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let mut band: Option<i64> = None;
    for (index, control) in para.controls.iter().enumerate() {
        let common = match control {
            Control::Picture(picture) if picture.caption.is_none() => &picture.common,
            Control::Shape(shape)
                if crate::renderer::composer::shape_caption_for_layout(shape).is_none() =>
            {
                shape.common()
            }
            _ => continue,
        };
        if common.treat_as_char
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || control_line_seg_index(para, index) != Some(0)
        {
            continue;
        }
        // 쪽 영역 안으로 제한한 개체는 저장 오프셋이 음수여도 실제 원점보다
        // 위로 그리지 않는다. paint와 동일한 유효 오프셋으로 자체 띠를 복원한다.
        let v_off = i64::from(
            crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(common),
        );
        if v_off < 0 {
            return None;
        }
        let frame = v_off
            + i64::from(common.margin.top)
            + i64::from(common.margin.bottom)
            + i64::from(common.height);
        band = Some(band.map_or(frame, |b| b.max(frame)));
    }
    let origin = i64::from(first.vertical_pos) - band.filter(|b| *b > 0)?;
    (origin >= 0).then(|| i32::try_from(origin).ok()).flatten()
}

/// [#9396] 문단 마지막 줄에 앵커된 자리차지 개체가 **다음 문단**을 자기 아래로 민 저장
/// 사다리의 개체 원점(문단 첫 줄 기준 HWPUNIT).
///
/// #8435 와 같은 한/글 규칙이다 — 문단 기준 세로 오프셋은 앵커 줄이 놓인 자리에서 잰다.
/// 앵커 줄이 문단의 마지막 줄이면 개체 띠는 그 줄 뒤에 놓이고 다음 문단이 띠 아래로
/// 밀린다. 1660000-200700020 구역 1 문단 1211: 그림 control 은 글 415자 뒤, 마지막 줄
/// (vpos 18000)의 유일한 글자다. 다음 문단 vpos 30061 = 18000 + 오프셋 2161 + 그림 9900.
/// 한/글 2020 Print 는 그림을 이 문단 글 뒤, 다음 문단 위에 그린다.
///
/// 저장 간격이 개체 상자(오프셋 + 바깥 여백 + 높이 + 위아래 캡션)와 **정확히** 같을 때만 받아들인다.
/// 다음 문단이 사다리를 되감거나(쪽 리셋) 저장 줄이 아니면 증거가 없어 `None` 이다.
/// #6146 156583583 문단 24(줄 끝 = 다음 문단 3236, 로고 3736)는 이 형상이 아니다.
pub(crate) fn stored_band_after_last_anchor_line_offset_hu(
    para: &Paragraph,
    next: Option<&Paragraph>,
    common: &crate::model::shape::CommonObjAttr,
    dpi: f64,
    control_index: usize,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let stored = |p: &Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p
                .line_segs
                .iter()
                .any(|ls| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    };
    let v_off = i64::from(signed_hwpunit(common.vertical_offset));
    if common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || v_off < 0
        || !stored(para)
    {
        return None;
    }
    let next_first = next.filter(|n| stored(n))?.line_segs.first()?;
    let first = para.line_segs.first()?;
    let line = control_line_seg_index(para, control_index)?;
    if line + 1 != para.line_segs.len() || next_first.vertical_pos < first.vertical_pos {
        return None;
    }
    let anchor = para.line_segs.get(line)?;
    // #8483: 마지막 줄에서 다음 문단까지의 저장 간격에는 캡션과 그림 사이 간격도 들어간다.
    let caption_hu = match para.controls.get(control_index)? {
        Control::Picture(picture) => picture_vertical_caption_hu(picture, dpi),
        _ => 0,
    };
    let outer_margin_hu = i64::from(common.margin.top) + i64::from(common.margin.bottom);
    let frame = v_off + outer_margin_hu + i64::from(common.height) + caption_hu;
    if frame <= 0 || i64::from(next_first.vertical_pos) - i64::from(anchor.vertical_pos) != frame {
        return None;
    }
    i32::try_from(i64::from(anchor.vertical_pos) - i64::from(first.vertical_pos)).ok()
}

/// [#4610 · #4599 ④] 결재문서 템플릿의 공백-전용 TAC 캐리어 문단 페인트 변위.
///
/// 선행 문단이 앵커한 자리차지 표가 흐름 커서를 표 하단까지 밀어낸 뒤에 오는,
/// 공백 텍스트만으로 treat_as_char 표(문서번호란 등)를 실어 나르는 문단은 한글
/// 2022 가 첫 줄을 표 위 틈의 저장 vpos 위치에 그대로 둔다 (야간방호일지
/// 36374873 p1 pi4: 1×2 표 저장 vpos 13575 → y 256.6, 한글 PDF 실측 265.6 —
/// 종전 rhwp 는 1085 로 821px 하방). 저장 사다리가 문단 안에서 100px 이상의
/// 세그 간 간격(=저장 당시 레이아웃의 개체 밴드 증거)을 남긴 경우로 한정해
/// 렌더 y 만 저장 위치로 되돌린다 — 흐름 전진은 호출부가 보존한다. 낡은
/// 세대의 사다리(#4599 QUIET 47 의 문단 간격 누락류)는 문단-내 거대 간격을
/// 만들지 않으므로 이 게이트에 걸리지 않는다.
fn whitespace_tac_carrier_stored_paint_y(
    hwpx_stored_layout: bool,
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    col_area_y: f64,
    flow_y: f64,
    dpi: f64,
) -> Option<f64> {
    if !hwpx_stored_layout || !para_has_visible_text(para) || para_has_non_whitespace_text(para) {
        return None;
    }
    // 컨트롤은 treat_as_char 표 1개뿐이어야 한다 — float host·그림/도형 문단 제외.
    let mut tac_tables = 0usize;
    for ctrl in &para.controls {
        match ctrl {
            Control::Table(t) if t.common.treat_as_char => tac_tables += 1,
            _ => return None,
        }
    }
    if tac_tables != 1 {
        return None;
    }
    let segs = &para.line_segs;
    if segs.len() < 2
        || segs
            .iter()
            .any(|s| s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let (s0, s1) = (&segs[0], &segs[1]);
    if s0.vertical_pos < 0 {
        return None;
    }
    // 문단 내 저장 세그 간 간격 — 저장 당시 레이아웃의 개체 밴드 증거 (>100px).
    let intra_gap_hu = s1.vertical_pos as i64 - s0.vertical_pos as i64 - s0.line_height as i64;
    if intra_gap_hu < 7500 {
        return None;
    }
    // 실제 inline TAC 로 compose 되어 첫 줄에 타야 한다. 폭/줄 증거상 block 으로
    // 취급된 표는 저장 vpos 페인트 변위의 대상이 아니다.
    let comp = composed?;
    let (pos, _, _) = comp.tac_controls.first()?;
    // 공백 전용 문단이라 char/UTF-16 인덱스가 동일하다.
    // [#5961] 단 그 동일성은 두 값이 같은 축일 때만 성립한다 — `pos` 는 HWP5 축이므로
    // 저장 `text_start` 를 올려서 견준다.
    if *pos >= para.line_seg_text_start(1) as usize {
        return None;
    }
    let stored_y = col_area_y + hwpunit_to_px(s0.vertical_pos, dpi);
    let intra_gap_px = hwpunit_to_px(intra_gap_hu as i32, dpi);
    // 방향-한정: 흐름이 저장 위치보다 저장 간격 절반 이상 아래로 밀렸을 때만 되돌린다.
    if stored_y < col_area_y - 0.5 || flow_y - stored_y < intra_gap_px * 0.5 {
        return None;
    }
    Some(stored_y)
}

fn repeats_native_empty_host_rowbreak_fragment_margin(
    native_hwp5_layout: bool,
    paragraphs: &[Paragraph],
    para_index: usize,
    control_index: usize,
) -> bool {
    let Some(para) = paragraphs.get(para_index) else {
        return false;
    };
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return false;
    };
    native_empty_host_rowbreak_line_advance_hu(
        native_hwp5_layout,
        para,
        table,
        paragraphs.get(para_index + 1),
    )
    .is_some()
}

/// [#4068] 앵커 문단이 저장 조판에서도 이 단을 시작하는지 — 구역 첫 문단이거나, 저장
/// 첫 줄 vpos 가 앞 문단 마지막 줄보다 위로 되감긴다(쪽·단 경계).
///
/// 앞 쪽 끝에 앵커된 표가 자리가 모자라 이 단 맨 위로 넘어온 경우(되감김 없음)는
/// 저장 세로 오프셋은 이전 단에 속한다. 새 단에서는 그 오프셋을 버리고 바깥 위 여백을
/// 적용한다. `정책연구용역사업 중간진도보고서` 24쪽 표(`pi=344`)가 해당한다.
fn stored_anchor_starts_column(paragraphs: &[Paragraph], para_index: usize) -> bool {
    let stored_seg = |paragraph: &Paragraph, last: bool| {
        let mut segs = paragraph.line_segs.iter().filter(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        });
        if last {
            segs.next_back().map(|seg| seg.vertical_pos)
        } else {
            segs.next().map(|seg| seg.vertical_pos)
        }
    };
    let Some(prev_index) = para_index.checked_sub(1) else {
        return true;
    };
    // 문단 머리의 쪽·단·구역 나누기는 이 문단이 새 단을 연다는 저장 속성이다. 앞 문단이
    // 쪽 머리의 글자처럼 취급한 표 한 줄뿐이면 두 저장 첫 줄 vpos 가 모두 0 이라 되감김으로
    // 읽히지 않는다(수성문화재단 편람 30쪽 `pi=236`: vOff 502HU, 한/글 2020 Print 는 오프셋을
    // 적용해 테두리를 6.7px 아래에 둔다).
    if paragraphs
        .get(para_index)
        .is_some_and(|p| p.column_type != crate::model::paragraph::ColumnBreakType::None)
    {
        return true;
    }
    let (Some(host_vpos), Some(prev_vpos)) = (
        paragraphs
            .get(para_index)
            .and_then(|p| stored_seg(p, false)),
        paragraphs.get(prev_index).and_then(|p| stored_seg(p, true)),
    ) else {
        return false;
    };
    host_vpos < prev_vpos
}

/// Paint the first, unsplit form of the strict native-HWP empty-host RowBreak table at the
/// same top coordinate that `layout_partial_table` uses for its first fragment.  The ordinary
/// float lane intentionally omits outer margins (#2097); only callers that already proved the
/// narrow #2439 structural contract pass a non-zero `fragment_outer_top_px` here.
fn empty_host_float_raw_top(
    para_y: f64,
    vertical_offset_px: f64,
    fragment_outer_top_px: f64,
) -> f64 {
    (para_y + vertical_offset_px).max(para_y) + fragment_outer_top_px
}

/// [#7063] 글자 없는 자리차지 표 host 의 저장-vpos 후방 스냅을 흐름 커서로 되돌린다.
///
/// `vpos_adjust` 의 저장-vpos 스냅은 목적지에서 현재 문단의 `spacing_before` 를 미리
/// 빼고(#643), 뒤에서 그 문단을 조판할 때 다시 더해 상쇄한다. 그런데 **글자 없는
/// 자리차지 표 host** 는 조판할 글줄이 없어 그 재가산 경로를 타지 않는다(#7203). 그
/// 문단의 흐름 좌표(`para_y`)가 곧 표 윗변이 되는 이 갈래에서는 차감분이 그대로 남아
/// 표가 **앞 문단 마지막 줄 상자를 파고든다** — `hwpctl_API_v2.4` 60쪽 `pi=1465` 는 앞
/// 줄 상자 바닥 205.07 아래가 아니라 202.40 에 앉는다(`vpos_adjust` 의 ≤8px 후방 클램프는
/// 이 크기를 통과시킨다).
///
/// 한/글 정본은 이 자리에서 표 윗변을 **앞 줄 상자 바닥 + 줄간격 + 바깥여백 위**, 곧
/// 흐름 커서 + `outMargin.top` 에 둔다(정본 census 2문서 · `hwpctl_API_v2.4` 60쪽 잔차
/// 0.14px). 저장 vpos 자체는 정본보다 아래(+4.9px)라 사전 차감만 끄면 이번에는 그만큼
/// 과이동한다. 그래서 차감을 끄는 대신 **기준점을 흐름 커서로 되돌리고** 선언 바깥여백만
/// 얹는다.
///
/// 저장 사다리 증인(`native_empty_single_topbottom_table_saved_top`)이 있는 표는 이 앞
/// 갈래에서 이미 절대 좌표를 받으므로 여기 오지 않는다 — 같은 문서에서 그 갈래가 32건,
/// 이 갈래가 8건이고, 정본과 어긋나는 것은 이 갈래 쪽이다.
fn empty_float_vpos_snap_flow_top(
    para: &Paragraph,
    table: &crate::model::table::Table,
    para_y: f64,
    flow_snap_context: Option<(f64, f64)>,
    host_spacing_before_px: f64,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    if !is_para_topbottom_float(&table.common) || para_has_visible_text(para) {
        return None;
    }
    // 세로 오프셋이 있는 표는 기준점이 흐름이 아니라 그 오프셋이다 — 별개 형상이다.
    if signed_hwpunit(table.common.vertical_offset) != 0 {
        return None;
    }
    let (flow_y_before_vpos_snap, prev_content_bottom_y) = flow_snap_context?;
    if !flow_y_before_vpos_snap.is_finite() || !prev_content_bottom_y.is_finite() {
        return None;
    }
    // 단 상단에서 시작하는 조각은 이 축의 결함이 없다(정본 13/13 일치). 스냅이 흐름을
    // 끌어올린 **단 중간** 배치만 본다.
    if para_y <= col_area.y + 0.5 || flow_y_before_vpos_snap <= para_y + 0.05 {
        return None;
    }
    // ⚠ 발동 조건은 스냅의 방향이 아니라 **결함의 관측 형태**다 — 표 윗변이 직전
    // 아이템의 줄 상자 바닥보다 위에 앉는 경우만이다(정본 없이 render tree 로 판정
    // 된다). 스냅이 표를 끌어올려도 앞 줄 아래에 남는 자리는 종전 좌표가 맞는다
    // (`hwpspec.hwp` 30쪽 `pi=179`: 앞 줄 바닥 699.70 · 표 701.10 — 여기서 흐름으로
    // 되돌리면 +10.4px 밀려 뒤 내용과 겹친다).
    //
    // [#7552] 관측 형태와 별개로, 스냅이 흐름을 끌어올린 양이 **정확히 host 의 앞 간격**이면
    // 그 이동 전체가 위 사전 차감이다 — 저장 사다리의 문단 상단은 흐름 커서와 같다. 재가산
    // 경로가 없는 이 갈래에서는 같은 이유로 흐름 커서 + 바깥여백이 표 윗변이다
    // (issue1853 8쪽 pi=67: 흐름 599.09, 스냅 592.43 = 흐름 − 앞 간격 6.67, 정본 괘선 600.3).
    // 쪽 원점을 바로잡아(#7552) 종전에 기각되던 이 차감 스냅이 수용된 경우가 여기에 든다.
    let snap_is_prededuction_only = host_spacing_before_px > 0.5
        && ((flow_y_before_vpos_snap - para_y) - host_spacing_before_px).abs() <= 0.5;
    if para_y >= prev_content_bottom_y - 0.05 && !snap_is_prededuction_only {
        return None;
    }
    Some(flow_y_before_vpos_snap + hwpunit_to_px(table.outer_margin_top as i32, dpi).max(0.0))
}

fn para_line_spacing_px(para: &Paragraph, dpi: f64) -> f64 {
    para.line_segs
        .last()
        .filter(|seg| seg.line_spacing > 0)
        .map(|seg| hwpunit_to_px(seg.line_spacing, dpi))
        .unwrap_or(0.0)
}

fn has_following_non_positive_visible_float(para: &Paragraph, control_index: usize) -> bool {
    para.controls
        .iter()
        .skip(control_index + 1)
        .any(|ctrl| match ctrl {
            Control::Table(table) => {
                is_para_topbottom_float(&table.common)
                    && signed_hwpunit(table.common.vertical_offset) <= 0
            }
            _ => false,
        })
}

fn para_has_visible_inline_control(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .any(textless_shape_host::control_has_visible_inline_content)
}

/// [#6134] `control_index` 앞에 놓인 같은 문단의 비-TAC 자리차지(TopAndBottom) 개체가
/// 차지하는 밴드 높이(px, 바깥 아래 여백 포함).
///
/// 한글은 자리차지 개체를 문단 글줄 **위**에 놓는다 — 그래서 그 문단의 글줄은 밴드
/// 아래로 내려가고, 저장 lineseg 의 vpos 도 그 자리를 가리킨다. 같은 문단에 매달린
/// 다른 개체가 "문단 기준" 세로 오프셋을 쓰면 그 기준점은 문단 상단(=밴드 상단)이
/// 아니라 **그 글줄**이다. rhwp 는 문단 상단으로 잡아 로고 글상자를 담당부서 표
/// 위에 얹었다(156731730 8쪽: 로고 y 765.1, 한글 1010.7 — 표 753.7~993.0 위).
///
/// 밴드 자신(=`control_index` 이하)은 제외한다 — 자기 기준점은 문단 상단이 맞다.
///
/// 대상은 **글앞으로/글뒤로 개체**로 한정한다. 자리차지 개체끼리의 세로 쌓기는 이미
/// 자기 계약(#2097 가로-컬럼 모델)이 있어 여기서 다시 더하면 이중 계상이고, 어울림
/// (Square)은 본문 흐름과 함께 배치되는 별개 축이다.
fn preceding_topbottom_band_height_px(para: &Paragraph, control_index: usize, dpi: f64) -> f64 {
    use crate::model::shape::TextWrap;
    let current_is_overlay = para
        .controls
        .get(control_index)
        .and_then(|ctrl| match ctrl {
            Control::Table(table) => Some(&table.common),
            Control::Picture(picture) => Some(&picture.common),
            Control::Shape(shape) => Some(shape.common()),
            _ => None,
        })
        .is_some_and(|common| {
            !common.treat_as_char
                && matches!(
                    common.text_wrap,
                    TextWrap::InFrontOfText | TextWrap::BehindText
                )
                && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
        });
    if !current_is_overlay {
        return 0.0;
    }
    para.controls
        .iter()
        .take(control_index)
        .filter_map(|ctrl| match ctrl {
            Control::Table(table) => Some(&table.common),
            Control::Picture(picture) => Some(&picture.common),
            Control::Shape(shape) => Some(shape.common()),
            _ => None,
        })
        .filter(|common| is_para_topbottom_float(common))
        .map(|common| {
            hwpunit_to_px(common.height as i32, dpi)
                + hwpunit_to_px(i32::from(common.margin.bottom), dpi)
        })
        .sum()
}

/// [#6133] `control_index` 앞에 놓인 비-TAC 자리차지(TopAndBottom, vert=문단) 개체의
/// 양수 세로 오프셋이 host 글줄 높이 이상인가.
pub(super) fn host_line_fits_above_offset_float(
    para: &Paragraph,
    control_index: usize,
    dpi: f64,
) -> bool {
    let Some(line_height) = para
        .line_segs
        .iter()
        .find(|seg| seg.tag & 0x8000_0000 == 0 && seg.line_height > 0)
        .map(|seg| hwpunit_to_px(seg.line_height, dpi))
    else {
        return false;
    };
    para.controls
        .iter()
        .take(control_index)
        .filter_map(|ctrl| match ctrl {
            Control::Table(table) => Some(&table.common),
            Control::Picture(picture) => Some(&picture.common),
            Control::Shape(shape) => Some(shape.common()),
            _ => None,
        })
        .filter(|common| is_para_topbottom_float(common))
        .any(|common| {
            hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi) >= line_height - 0.5
        })
}

fn para_is_empty_topbottom_table_anchor(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para
            .controls
            .iter()
            .any(|ctrl| matches!(ctrl, Control::Table(t) if is_para_topbottom_float(&t.common)))
}

/// 이 단에 이미 그려진 흐름 글자의 최하단 y — 없으면 `None`.
///
/// 저장 사다리의 음수 줄간격(`line_spacing < 0`)은 줄 상자를 글자보다 좁게 만든다.
/// 흐름 커서는 그 좁은 상자만 전진하므로, 뒤따르는 표가 이미 그려진 글자를 물 수
/// 있다. 그때 하한으로 쓴다. 개체(그림·도형·글상자)는 절대 좌표라 흐름 하한이 될
/// 수 없어 하위 노드까지 건너뛴다.
fn painted_flow_text_bottom(node: &RenderNode) -> Option<f64> {
    fn walk(node: &RenderNode, out: &mut f64) {
        // 빈 줄의 캐럿 상자는 줄간격대로 전진하지만, 표를 피하게 할 잉크는 없다.
        if node.is_empty_text_carrier() {
            return;
        }
        match &node.node_type {
            RenderNodeType::Image(_)
            | RenderNodeType::Rectangle(_)
            | RenderNodeType::Ellipse(_)
            | RenderNodeType::Path(_)
            | RenderNodeType::Group(_)
            | RenderNodeType::TextBox => return,
            RenderNodeType::TextRun(_) => {
                *out = out.max(node.bbox.y + node.bbox.height);
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut bottom = f64::NEG_INFINITY;
    walk(node, &mut bottom);
    bottom.is_finite().then_some(bottom)
}

/// 빈 host 문단에 Para-relative Square 표 두 개가 함께 저장된 경우는 세로 block
/// 두 개가 아니라 동일한 HWP 페이지 좌표의 가로 lane이다. 이 형상은 HWP5의
/// `LINE_SEG`가 두 표의 공통 상단을 보존하므로, 일반 Square 본문-wrap과 분리한다.
fn para_is_empty_square_sibling_table_anchor(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para
            .controls
            .iter()
            .filter(|ctrl| {
                matches!(ctrl,
                    Control::Table(table)
                        if !table.common.treat_as_char
                            && matches!(table.common.text_wrap, TextWrap::Square)
                            && matches!(table.common.vert_rel_to, VertRelTo::Para)
                )
            })
            .take(2)
            .count()
            >= 2
}

/// sibling Square 표의 저장 anchor를 SVG 페이지 좌표로 변환한다. 이 HWP5 형상은
/// page base를 빼는 상대 ladder가 아니라 raw `vertical_pos`가 물리 페이지 위치다.
fn empty_square_sibling_table_saved_top(
    para: &Paragraph,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    if !para_is_empty_square_sibling_table_anchor(para) {
        return None;
    }
    let seg = para
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    let top = col_area.y + hwpunit_to_px(seg.vertical_pos, dpi);
    (top >= col_area.y && top <= col_area.y + col_area.height).then_some(top)
}

/// empty-host TopAndBottom 그림 표 또는 신뢰 가능한 1×1 표가 native HWP의 raw page vpos와 선언 높이로
/// 현재 본문 안에 완전히 들어가는 경우의 paint anchor. `TopAndBottom`만으로는
/// CellBreak/RowBreak 데이터 표도 포함하므로, 일반 block/partial-table 분할을 우회할 수
/// 있는 이 특례는 그림을 담은 1×1, 그림+caption 2×1, 또는 실측 높이를 신뢰할 수 있는
/// 단순 1×1 RowBreak 표에만 적용한다.
fn is_single_noninline_picture_table(table: &crate::model::table::Table) -> bool {
    if table.common.treat_as_char
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
    {
        return false;
    }

    let Some(cell) = table.cells.first() else {
        return false;
    };
    cell.row == 0
        && cell.col == 0
        && cell.row_span == 1
        && cell.col_span == 1
        && cell.paragraphs.len() == 1
        && cell.paragraphs.first().is_some_and(|cell_para| {
            cell_para.text.trim().is_empty()
                && cell_para.controls.len() == 1
                && matches!(
                    cell_para.controls.first(),
                    Some(Control::Picture(picture)) if !picture.common.treat_as_char
                )
        })
}

fn is_two_row_picture_caption_rowbreak_table(table: &crate::model::table::Table) -> bool {
    if table.row_count != 2
        || table.col_count != 1
        || table.cells.len() != 2
        || table
            .cells
            .iter()
            .any(|cell| cell.col != 0 || cell.row > 1 || cell.row_span != 1 || cell.col_span != 1)
    {
        return false;
    }

    let has_illustration = table.cells.iter().any(|cell| {
        cell.row == 0
            && cell.paragraphs.iter().any(|para| {
                // 표 자체가 비-TAC TopAndBottom float이면, 셀 내부의 도형/그림은
                // 글자처럼 취급돼도 그림 행의 paint 하단을 구성한다. 이 case를
                // 제외하면 묶음 Shape 다이어그램의 caption만 다음 본문과 겹친다.
                para.controls
                    .iter()
                    .any(|control| matches!(control, Control::Picture(_) | Control::Shape(_)))
            })
    });
    let has_caption_text = table
        .cells
        .iter()
        .any(|cell| cell.row == 1 && cell.paragraphs.iter().any(para_has_visible_text));
    has_illustration && has_caption_text
}

/// 일반 RowBreak 데이터 표가 raw page anchor 특례를 타지 않도록, 저장 좌표를
/// 신뢰할 수 있는 그림 표 구조만 통과시킨다.
fn is_stored_anchor_picture_table(table: &crate::model::table::Table) -> bool {
    !table.common.treat_as_char
        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        && (is_single_noninline_picture_table(table)
            || is_two_row_picture_caption_rowbreak_table(table))
}

/// 그림이 아닌 1×1 RowBreak 표도 실측 높이가 선언 객체 높이와 같은 범위면 한컴의
/// empty-host raw anchor를 따른다. 셀 내용이 크게 팽창한 표는 일반 fragment 경로로
/// 보내야 하므로, 선언 높이의 1.5배 이내만 허용한다.
fn is_single_rowbreak_table_with_trustworthy_declared_height(
    table: &crate::model::table::Table,
    effective_height: Option<f64>,
    dpi: f64,
) -> bool {
    if table.common.treat_as_char
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
    {
        return false;
    }

    let Some(cell) = table.cells.first() else {
        return false;
    };
    if cell.row != 0 || cell.col != 0 || cell.row_span != 1 || cell.col_span != 1 {
        return false;
    }

    let declared_height = hwpunit_to_px(table.common.height as i32, dpi).max(0.0);
    declared_height > 0.0
        && effective_height
            .is_some_and(|height| height <= declared_height * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO)
}

// [#7203] `stored_topbottom_object_span` · `stored_ladder_leaves_object_room` 은
// `renderer::stored_float_anchor` 가 정본이다 — 조판(typeset)과 렌더가 같은 값을 쓴다.
use crate::renderer::stored_float_anchor::{
    stored_ladder_leaves_object_room, stored_single_topbottom_top_px,
    stored_topbottom_flow_advance_hu, stored_topbottom_object_span,
};

/// empty-host TopAndBottom 그림 표가 native HWP의 raw page vpos와 선언 높이로
/// 현재 본문 안에 완전히 들어가는 경우의 paint anchor.
fn native_empty_single_topbottom_table_saved_top(
    native_hwp5_layout: bool,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    table: &crate::model::table::Table,
    effective_height: Option<f64>,
    spacing_before: f64,
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    if !native_hwp5_layout
        || para_has_visible_text(para)
        || !is_para_topbottom_float(&table.common)
        || !(is_stored_anchor_picture_table(table)
            || is_single_rowbreak_table_with_trustworthy_declared_height(
                table,
                effective_height,
                dpi,
            ))
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }
    // [#7203] 원점·수용 조건은 `stored_float_anchor` 한 곳이 정한다. 종전에는 여기와
    // typeset 이 각자 판정해, 같은 표를 두고 렌더는 저장 앵커를 쓰고 조판은 안 쓰는
    // 구간이 생겼다.
    stored_single_topbottom_top_px(
        para,
        next_para,
        table,
        col_area.height,
        dpi,
        i64::from(crate::renderer::px_to_hwpunit(spacing_before, dpi)),
    )
    .map(|top| col_area.y + top)
}

#[derive(Clone, Copy)]
pub(crate) struct NativeRowBreakOpeningFrame {
    pub(crate) top: f64,
    pub(crate) declared_height: Option<f64>,
}

/// native HWP5의 빈-host 1×1 RowBreak 표에서 cell paragraph 경계를 넘는 저장
/// vpos reset은 첫 fragment의 raw page anchor를 명시한다. cell 전체 실측 높이는
/// reset 뒤 continuation까지 합산하므로, 일반 y cursor로 그리면 첫 fragment가
/// 기존 각주 아래로 밀린다. typeset이 이 형상만 fragment scan으로 보낸 뒤, layout도
/// 같은 anchor에서 첫 조각을 paint해야 페이지네이터/렌더러 좌표가 일치한다.
pub(crate) fn native_hwp5_internal_reset_rowbreak_opening_frame(
    native_hwp5_layout: bool,
    para: &Paragraph,
    prev_para: Option<&Paragraph>,
    next_para: Option<&Paragraph>,
    table: &crate::model::table::Table,
    col_area: &LayoutRect,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<NativeRowBreakOpeningFrame> {
    if !native_hwp5_layout
        || para_has_visible_text(para)
        || !is_para_topbottom_float(&table.common)
        || table.common.treat_as_char
        || table.row_count != 1
        || table.col_count != 1
        || table.cells.len() != 1
        || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }

    let host_seg = para
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    let next_seg = next_para?
        .line_segs
        .iter()
        .find(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)?;
    // 후속 source가 위로 되감겨야 cell reset tail이 다음 physical page에 속한다.
    if next_seg.vertical_pos >= host_seg.vertical_pos {
        return None;
    }

    let mut previous_vpos = None;
    let mut has_internal_reset = false;
    for cell_para in &table.cells[0].paragraphs {
        for seg in cell_para.line_segs.iter().filter(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        }) {
            if previous_vpos.is_some_and(|previous| previous > 0 && seg.vertical_pos <= 0) {
                has_internal_reset = true;
                break;
            }
            previous_vpos = Some(seg.vertical_pos);
        }
        if has_internal_reset {
            break;
        }
    }
    if !has_internal_reset {
        return None;
    }

    // 앞 호스트에 저장된 줄 높이는 개체의 실제 흐름 끝보다 짧을 수 있다.
    // 두 원본 vpos의 차이가 앞 표 전체와 양쪽 여백의 합을 닫는 경우,
    // 그 차이는 문단 앞 간격이 아니라 앞 표가 이미 점유한 높이다.
    let follows_closed_table = prev_para.is_some_and(|previous| {
        let [Control::Table(previous_table)] = previous.controls.as_slice() else {
            return false;
        };
        !para_has_visible_text(previous)
            && !previous.stored_text_partition_is_dirty()
            && !previous.cell_format_vpos_dirty
            && matches!(previous.line_segs.as_slice(), [line]
                if line.line_height > 0
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            && !previous_table.common.treat_as_char
            && is_para_topbottom_float(&previous_table.common)
            && previous_table.common.vertical_offset == 0
            && previous_table.common.height > 0
            && previous_table.caption.is_none()
            && stored_topbottom_flow_advance_hu(previous, Some(para), previous_table).is_some()
    });
    let authenticated_first_frame = follows_closed_table
        && matches!(para.controls.as_slice(), [Control::Table(_)])
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && table.common.vertical_offset == 0
        && table.caption.is_none()
        && !table.cells[0].dirty_flag
        && table.cells[0].paragraphs.iter().all(|paragraph| {
            !paragraph.stored_text_partition_is_dirty() && !paragraph.cell_format_vpos_dirty
        });

    // [#7203] 앵커의 **저장 줄** vpos 가 아니라 **문단 상자 top** 에 건다.
    //
    // 자리차지 개체의 세로 기준은 문단 상단이고, 문단 간격(`spacing_before`)은 그 개체가
    // 아니라 뒤따르는 **줄**에 붙는다. 저장 줄 vpos 는 그 간격을 이미 지난 자리라, 그대로
    // 쓰면 조각이 간격만큼 아래로 내려간다. 같은 파일 계열의 그림 경로는 이미 이 규칙이다
    // (`float_placement.rs` 의 `anchor_y = host_y - spacing_before`).
    //
    // 한/글 정본 실측(`pdf/hwpctl_API_v2.4-hwp-2020.pdf`, 자리차지 표 44곳): 표 윗변은
    // `앞 문단 마지막 줄 바닥 + outer_margin_top` 한 값이며 앵커의 `spacing_before` 와
    // 무관하다. 간격이 0 인 문단은 이 보정이 no-op 이므로 종전 좌표가 그대로 유지된다.
    let leading_gap_hu = prev_para
        .filter(|_| !authenticated_first_frame)
        .and_then(|prev| {
            prev.line_segs
                .iter()
                .rev()
                .find(|seg| {
                    seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                })
                .map(|seg| {
                    seg.vertical_pos
                        .saturating_add(seg.line_height)
                        .saturating_add(seg.line_spacing.max(0))
                })
        })
        .map(|prev_bottom| {
            // 문단 상단은 앞 문단의 아래 간격 뒤다. 앞 문단 아래 간격을 버리면 표가 그
            // 간격만큼 위로 간다(성북구 자원순환집행계획 87쪽 [표 3-21]: 앞 문단
            // 아래 간격 800HU, 한/글 2020 Print 표 위끝이 앞 줄 바닥 + 800HU + 오프셋).
            let prev_after = prev_para
                .and_then(|prev| styles.para_styles.get(prev.para_shape_id as usize))
                .map(|style| crate::renderer::px_to_hwpunit(style.spacing_after, dpi))
                .unwrap_or(0)
                .max(0);
            host_seg
                .vertical_pos
                .saturating_sub(prev_bottom.saturating_add(prev_after))
                .max(0)
        })
        .unwrap_or(0);
    let top = col_area.y + hwpunit_to_px(host_seg.vertical_pos - leading_gap_hu, dpi);
    let declared_height = hwpunit_to_px(i32::try_from(table.common.height).ok()?, dpi);
    let bottom = top + declared_height;
    (top >= col_area.y + col_area.height * 0.5 && bottom <= col_area.y + col_area.height + 0.5)
        .then_some(NativeRowBreakOpeningFrame {
            top,
            declared_height: authenticated_first_frame.then_some(declared_height),
        })
}

/// HWP5의 본문 포함 TopAndBottom 표 중, 여러 저장 줄보다 **짧은** 양수
/// `vertical_offset`을 가진 형상은 offset의 기준이 host 본문 끝이다. 이를 para
/// 시작점에만 더하면 그림이 아직 그려지는 본문 위에 놓인다 (1351000 p13).
///
/// 반대로 offset이 host 저장 높이 이상이면 이미 host 본문 아래를 가리키므로,
/// 이를 한 번 더 본문 끝에 가산하면 표가 한 문단 높이만큼 아래로 밀린다
/// (정책연구용역… HWP/HWPX p9, pi=222). 따라서 그 경우는 일반 Para anchor
/// 경로에 맡긴다.
/// [#6614] 문단 **끝**에 오는 비인라인 TAC 표가 저장 사다리에서 **자기 줄**을 받았으면
/// 그 줄 상단에 앉힌다.
///
/// 폭이 줄 폭과 같아 `is_tac_table_inline_in_para` 가 인라인을 거부한 TAC 표는
/// `table_y_start` 사슬의 마지막 `else { y_offset }` 로 떨어져 **문단 흐름 시작**에
/// 놓인다. 문단 첫 줄보다 위다. 그래서 표가 본문 위에 겹쳐 그려진다.
///
/// 실측 — `156658611` 1쪽 담당부서 표(px @96dpi, 오라클 한/글 2020):
///
/// ```text
/// 저장 사다리  seg0..3 vpos 53839/56359/58879/61399  lh 1400/1400/1400/1500  ← 글자 줄
///              seg4    vpos 69067                    lh 3696                 ← 표 줄
/// 표           height 3130 + om_top 283 + om_bottom 283 = 3696  ← seg4 와 정확히 일치
/// rhwp 770.8 (문단 흐름 시작) vs 한/글 약 1005 — 234px 위
/// ```
///
/// 밴드(`om_top + 선언높이 + om_bottom`)가 저장 줄 높이와 일치하는 것이 판별자다
/// (#5729 가 인라인 경로에 쓰는 것과 같은 계약).
///
/// ⚠ **우연 일치를 막는 가드가 필요하다.** 소형 TAC 표는 밴드가 글자 줄 높이와
/// 우연히 같을 수 있다(`is_tac_table_inline_in_para` 의 `own_line_evidence` 가 같은
/// 이유로 전면급 30000HU 로 한정한다). 여기서는 크기 대신
/// **① 표가 문단의 유일한 TAC 표 ② 맞는 줄이 마지막 줄 ③ 그 줄이 글자 줄보다
/// 1.5배 이상 높다 ④ 흐름보다 아래 ⑤ 단 안에 들어감** 다섯으로 좁힌다.
fn tac_paragraph_tail_stored_line_top(
    stored_layout: bool,
    has_receipt_filler: bool,
    para: &Paragraph,
    table: &crate::model::table::Table,
    col_area: &LayoutRect,
    rendered_host_origin: Option<f64>,
    flow_y: f64,
    dpi: f64,
) -> Option<f64> {
    // 접수증 필러(`tac_receipt_filler_prefix`)가 있는 문단은 #2020 이 "필러 줄 다음
    // line-seg" 라는 자기 계약을 갖는다(복학원서). 그 축을 건드리지 않는다.
    if !stored_layout
        || has_receipt_filler
        || !table.common.treat_as_char
        || (!para_has_visible_text(para) && rendered_host_origin.is_none())
    {
        return None;
    }
    // ① 이 문단의 유일한 TAC 표일 때만 — 여럿이면 어느 줄이 어느 표인지 모른다.
    if para
        .controls
        .iter()
        .filter(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
        .count()
        != 1
    {
        return None;
    }
    let stored: Vec<_> = para
        .line_segs
        .iter()
        .filter(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    if stored.len() < 2 {
        return None;
    }
    // ② 표 줄은 마지막 줄이어야 한다(문단 끝의 표).
    let last = stored.last()?;
    let band_hu = table.common.height as i64
        + table.outer_margin_top as i64
        + table.outer_margin_bottom as i64;
    if (last.line_height as i64 - band_hu).abs() > 75 {
        return None;
    }
    // ③ 글자 줄보다 확실히 높아야 한다(우연 일치 배제).
    let text_line_max = stored[..stored.len() - 1]
        .iter()
        .map(|seg| seg.line_height as i64)
        .max()
        .unwrap_or(0);
    if text_line_max <= 0 || (last.line_height as i64) * 2 < text_line_max * 3 {
        return None;
    }
    // A prefix already laid out in this column establishes the paragraph's
    // local origin. Preserve the saved distance between its rows, rather than
    // reintroducing an absolute section vpos after editing or flow placement.
    let line_top = rendered_host_origin
        .map(|origin| {
            origin
                + hwpunit_to_px(
                    last.vertical_pos.saturating_sub(stored[0].vertical_pos),
                    dpi,
                )
        })
        .unwrap_or_else(|| col_area.y + hwpunit_to_px(last.vertical_pos, dpi));
    let top = line_top + hwpunit_to_px(table.outer_margin_top as i32, dpi);
    // ④ 흐름보다 위로 올리지 않는다. ⑤ 단을 넘지 않는다.
    if top < flow_y - 0.5
        || top + hwpunit_to_px(table.common.height as i32, dpi) > col_area.y + col_area.height + 1.0
    {
        return None;
    }
    Some(top)
}

fn native_multiline_visible_float_table_top(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &crate::model::table::Table,
    para_y: f64,
    dpi: f64,
) -> Option<f64> {
    if !native_hwp5_layout
        || !is_para_topbottom_float(&table.common)
        || !para_has_visible_text(para)
        || signed_hwpunit(table.common.vertical_offset) <= 0
        || para
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            != 1
    {
        return None;
    }
    let stored: Vec<_> = para
        .line_segs
        .iter()
        .filter(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    if stored.len() < 3 {
        return None;
    }
    let first = stored.first()?;
    let last = stored.last()?;
    let host_height_hu = last
        .vertical_pos
        .saturating_sub(first.vertical_pos)
        .saturating_add(last.line_height)
        .max(0);
    if signed_hwpunit(table.common.vertical_offset) >= host_height_hu {
        return None;
    }
    Some(
        para_y
            + hwpunit_to_px(host_height_hu, dpi)
            + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
            + hwpunit_to_px(table.outer_margin_top as i32, dpi),
    )
}
fn inline_equation_count(para: &Paragraph) -> usize {
    para.controls
        .iter()
        .filter(|ctrl| matches!(ctrl, Control::Equation(eq) if eq.common.treat_as_char))
        .count()
}

fn same_endnote_control(a: &EndnoteParaSource, b: &EndnoteParaSource) -> bool {
    a.same_note(b)
}

fn para_large_tac_picture_or_shape_height_px(para: &Paragraph, dpi: f64) -> Option<f64> {
    para.controls
        .iter()
        .filter_map(|ctrl| match ctrl {
            Control::Picture(pic) if pic.common.treat_as_char => Some(
                hwpunit_to_px(pic.common.height as i32, dpi)
                    .max(hwpunit_to_px(pic.shape_attr.current_height as i32, dpi)),
            ),
            Control::Shape(shape) if shape.common().treat_as_char => {
                Some(hwpunit_to_px(shape.common().height as i32, dpi))
            }
            _ => None,
        })
        .reduce(f64::max)
}

fn textless_non_tac_topbottom_object_tail_advance_px(
    para: &Paragraph,
    control_index: usize,
    dpi: f64,
) -> Option<f64> {
    if para_has_visible_text(para) {
        return None;
    }
    match para.controls.get(control_index)? {
        Control::Picture(pic)
            if !pic.common.treat_as_char
                && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                && matches!(pic.common.vert_rel_to, VertRelTo::Para) =>
        {
            para.line_segs
                .first()
                .map(|ls| hwpunit_to_px(ls.line_height + ls.line_spacing, dpi).max(0.0))
        }
        Control::Shape(shape)
            if !shape.common().treat_as_char
                && matches!(shape.common().text_wrap, TextWrap::TopAndBottom)
                && matches!(shape.common().vert_rel_to, VertRelTo::Para) =>
        {
            Some(hwpunit_to_px(shape.common().margin.bottom as i32, dpi).max(0.0))
        }
        _ => None,
    }
}

fn compact_endnote_title_gap_after_single_equation_tail(
    prev_para: &Paragraph,
    current_para: &Paragraph,
    prev_content_bottom_y: f64,
    y_offset: f64,
    prev_endnote_title_gap_px: f64,
    item_ordinal: usize,
    dpi: f64,
) -> Option<f64> {
    // 호출자가 새 문항 제목(미주 첫 문단, 소유 경계)일 때만 부른다.
    if item_ordinal > 13
        || prev_endnote_title_gap_px < 50.0
        || inline_equation_count(prev_para) != 1
    {
        return None;
    }

    let consumed_gap = y_offset - prev_content_bottom_y;
    if consumed_gap < prev_endnote_title_gap_px * 0.70 {
        return None;
    }

    let prev_seg = prev_para
        .line_segs
        .iter()
        .rev()
        .find(|seg| seg.segment_width > 0)
        .or_else(|| prev_para.line_segs.last())?;
    let current_first_vpos = current_para.line_segs.first()?.vertical_pos;
    let saved_gap_px = hwpunit_to_px(
        (current_first_vpos - (prev_seg.vertical_pos + prev_seg.line_height)).max(0),
        dpi,
    );
    if saved_gap_px >= prev_endnote_title_gap_px * 0.70
        && saved_gap_px <= prev_endnote_title_gap_px * 1.20
    {
        // 저장 vpos가 20mm급 미주 사이 간격 자체를 이미 표현하는 경계는
        // 단일 수식 tail 압축 대상으로 보지 않는다.
        return None;
    }

    // 페이지/단 첫머리로 이어진 미주 tail 뒤의 단일 수식 줄은 한컴/PDF에서
    // 20mm gap 전체를 다시 열지 않는다. 저장 vpos가 크게 튄 경우만 기본 7mm
    // 흐름 몫을 남기고, 일반 단일 수식 tail은 실제 수식 하단에 붙여 시작한다.
    let target_gap = if saved_gap_px > prev_endnote_title_gap_px * 1.50 {
        prev_endnote_title_gap_px * 0.35
    } else {
        0.0
    };
    let target_y = prev_content_bottom_y + target_gap;
    (target_y + 4.0 < y_offset).then_some(target_y)
}

/// 빈 float-host 문단의 줄 예약 여부를 **저장 사다리**로 판별한다 — 한글이 그 문서에서
/// 실제로 어떻게 했는지가 다음 문단과의 vpos 델타에 남는다(30213 9쪽 실측: 도식 앵커
/// 2560 = lh1600+gap960 전체 예약 — vert_rel_to 휴리스틱으로는 못 가르는 케이스).
/// 쪽 경계 리셋(음수 델타)·다중 lineseg·값 부재는 None 으로 물러나 휴리스틱에 맡긴다.
/// [#6524] 저장 사다리에서 이 문단이 **한 줄**일 때 그 줄의 대표 조각을 준다.
///
/// 어울림 개체를 안은 문단의 저장 줄은 개체를 피해 좌·우 띠로 쪼개져 `LINE_SEG` 조각
/// 둘로 남는다(30098 pi=36: 둘 다 `vpos=21722`·`lh=1500`·`sp=900`, `cs` 는 0 과 45305).
/// 같은 `vertical_pos` 를 공유하면서 `column_start` 가 갈라지는 조각은 **한 줄**이다
/// (#6299 술어, `height_measurer::is_same_vertpos_wrap_fragment` 와 같은 판별).
///
/// `cs` 까지 같은 쌍은 쪽 리셋·중복이라 뜻이 갈리고, 진짜 여러 줄은 stale 사다리일 수
/// 있으므로 둘 다 `None` 으로 물러난다.
pub(crate) fn stored_single_visual_line(
    para: &Paragraph,
) -> Option<&crate::model::paragraph::LineSeg> {
    let segs = para.line_segs.as_slice();
    let first = segs.first()?;
    segs[1..]
        .iter()
        .all(|other| {
            other.vertical_pos == first.vertical_pos && other.column_start != first.column_start
        })
        .then_some(first)
}

/// 다음 원본 줄이 닫는 빈 어울림 호스트의 실제 줄 공간.
/// 가시 글자가 없어도 저장 줄과 다음 줄의 간격 등식은 흐름 전진을 증명한다.
#[derive(Clone, Copy)]
pub(crate) struct StoredTextlessSquareHostLine {
    pub line_height: f64,
    pub line_spacing: f64,
    pub spacing_before: f64,
    pub spacing_after: f64,
}

impl StoredTextlessSquareHostLine {
    pub fn advance(self) -> f64 {
        self.spacing_before + self.line_height + self.line_spacing + self.spacing_after
    }
}

pub(crate) fn stored_textless_square_host_line(
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    dpi: f64,
    para_index: usize,
) -> Option<StoredTextlessSquareHostLine> {
    let host = paragraphs.get(para_index)?;
    let next = paragraphs.get(para_index + 1)?;
    if para_has_visible_text(host)
        || !crate::renderer::empty_host_controls_are_flow_neutral(host)
        || !host.controls.iter().any(|control| {
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                _ => return false,
            };
            !common.treat_as_char && common.text_wrap == TextWrap::Square
        })
    {
        return None;
    }
    let first = stored_single_visual_line(host)?;
    let successor = next.line_segs.first()?;
    let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    if first.vertical_pos < 0
        || successor.tag & synthetic != 0
        || host.line_segs.iter().any(|line| line.tag & synthetic != 0)
    {
        return None;
    }
    let height = host.line_segs.iter().map(|line| line.line_height).max()?;
    let gap = host.line_segs.iter().map(|line| line.line_spacing).max()?;
    if height <= 0 || gap < 0 {
        return None;
    }
    let style = styles.para_styles.get(host.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    let expected = i64::from(height)
        + i64::from(gap)
        + i64::from(px_to_hwpunit(style.spacing_after, dpi))
        + i64::from(px_to_hwpunit(next_style.spacing_before, dpi));
    let delta = i64::from(successor.vertical_pos) - i64::from(first.vertical_pos);
    // 한 내부 단위는 해소된 스타일의 정수 반올림만 허용한다.
    if delta <= 0 || (delta - expected).abs() > 1 {
        return None;
    }
    Some(StoredTextlessSquareHostLine {
        line_height: hwpunit_to_px(height, dpi),
        line_spacing: hwpunit_to_px(gap, dpi),
        spacing_before: style.spacing_before,
        spacing_after: style.spacing_after,
    })
}

fn textless_host_ladder_line_advance(
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    dpi: f64,
    para_index: usize,
    require_exact_signed_advance: bool,
) -> Option<bool> {
    let cur = paragraphs.get(para_index)?;
    let next = paragraphs.get(para_index + 1)?;
    if require_exact_signed_advance
        && (cur.stored_text_partition_is_dirty() || next.stored_text_partition_is_dirty())
    {
        return None;
    }
    // [#6524] 물러날 대상은 "**줄**이 여럿"이지 "**조각**이 여럿"이 아니다. 종전 술어
    // `[seg]` 는 좌·우로 쪼개진 한 줄에서도 통째로 물러나 진행량 0 을 주었고, 다음 문단이
    // 24.00pt 위로 올라와 본문 전체가 15.00pt 상승했다(30098 3쪽: `추진경과` 제목이 도표
    // 테두리와 6.01pt 겹침, 한/글은 8.70pt 여유).
    let seg = stored_single_visual_line(cur)?;
    let next_seg = next.line_segs.first()?;
    // 줄 규모는 조각들의 최대값으로 본다 — 좌·우 띠는 같은 줄이라 높이를 더하지 않는다.
    let line_region = cur
        .line_segs
        .iter()
        .map(|s| s.line_height)
        .max()
        .unwrap_or(0)
        + cur
            .line_segs
            .iter()
            .map(|s| s.line_spacing)
            .max()
            .unwrap_or(0);
    if line_region <= 0 {
        return None;
    }
    // [#7047] 저장 델타는 줄 규모만이 아니라 **문단 간격까지** 포함한다 — 호스트의
    // `문단 뒤 간격` + 다음 문단의 `문단 앞 간격` 이 그대로 실려 있다. 같은 파일 아래쪽
    // `ladder_delta_px` 주석도 "저장 델타 = sb+lh+ls 전량" 이라고 적는다.
    //
    // 임대차계약서양식(#7047) 3쪽 빈 개체 호스트 7개 전량 실측 — 델타가 정확히 이 합이다.
    //   rec#829  1720 = lh 1100 + ls 220 + sa 200 + sb 200
    //   rec#847  2120 = lh 1400 + ls 420 + sa   0 + sb 300
    //   rec#947   886 = lh  450 + ls 136 + sa   0 + sb 300
    //   rec#958   494 = lh  150 + ls  44 + sa   0 + sb 300
    //   rec#1041 1794 = lh 1150 + ls 344 + sa   0 + sb 300   (1052·1092 동형)
    //
    // 간격을 빼면 줄 높이가 작은 호스트(450·150 HU)만 `delta/expected` 가 1.51·2.55 로
    // 커져 아래 stale 가드에 걸린다. 그러면 그 문단이 흐름을 **한 픽셀도 전진시키지
    // 않아**, 뒤따르는 개체가 저장 사다리보다 그 델타만큼 위에 놓인다(11.8px·6.6px —
    // 호스트에 글자를 넣는 돌연변이로 같은 값이 그대로 복구됨). 간격을 넣으면 7개 전부
    // 비율 1.0 이 된다. stale 반례(issue_2069: 델타가 저장 피치의 2배)는 간격을 넣어도
    // 비율 ~2.0 이라 가드가 그대로 잡는다.
    let para_spacing_hu = |pi: usize, after: bool| -> i32 {
        paragraphs
            .get(pi)
            .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
            .map(|ps| {
                let px = if after {
                    ps.spacing_after
                } else {
                    ps.spacing_before
                };
                ((px * 7200.0 / dpi).round() as i32).max(0)
            })
            .unwrap_or(0)
    };
    let expected =
        line_region + para_spacing_hu(para_index, true) + para_spacing_hu(para_index + 1, false);
    if expected <= 0 {
        return None;
    }
    // 합성 lineseg(HWPX 등 vpos 전부 0) 는 사다리가 아니다 — 실값일 때만 믿는다.
    if seg.vertical_pos == 0 && next_seg.vertical_pos == 0 {
        return None;
    }
    // [#5809] reflow/편집 산물(TAG_IMPLEMENTATION_PROPERTY)도 저장 증거가 아니다 —
    // Square 호스트까지 이 사다리 질의를 넓히면서(호출부) stale 사다리가
    // 계약을 뒤집던 반증(issue_2069 편집 시나리오)을 태그로 차단한다.
    let synth = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    if cur.line_segs.iter().any(|s| s.tag & synth != 0) || next_seg.tag & synth != 0 {
        return None;
    }
    let delta = next_seg.vertical_pos - seg.vertical_pos;
    if delta < 0 {
        return None; // 쪽/단 경계 리셋 — 사다리로 판별 불가
    }
    if require_exact_signed_advance {
        // TAC의 줄 상자보다 짧은 전진은 추정 비율로 승인하지 않는다.
        // 같은 줄 메트릭·문단 간격과 다음 저장 원점이 HU 반올림 안에서 닫혀야 한다.
        return (delta > 0 && (i64::from(delta) - i64::from(expected)).abs() <= 1).then_some(true);
    }
    // [#5809] 예약 증언은 호스트 줄 규모(sb 여유 포함 1.5×)여야 한다 — 편집(Enter)
    // 으로 문단이 삽입된 stale 사다리는 델타가 여러 줄 규모로 남아(issue_2069
    // 한셀OLE: 저장 줄 피치의 2배) 예약으로 오판된다. 그 형상은 판별 불가로
    // 물러나 휴리스틱에 맡긴다.
    if delta * 2 > expected * 3 {
        return None;
    }
    if delta * 4 >= expected * 3 {
        return Some(true);
    }
    if delta * 4 <= expected {
        return Some(false);
    }
    None
}

/// [#7047] 빈 개체 host 가 **또 다른 빈 개체 host** 로 이어지는 사다리의 전진량.
///
/// 이 형상의 종전 간격은 `line_spacing` 뿐이다 — `#1133` 이 "빈 앵커 스택의 줄간격은
/// 표-표 사이 간격"이라고 보존하는 경로이고, `#6147` 의 사다리 증언은
/// `next_text_paragraph_vpos` 가 **개체를 가진 빈 다음 문단**을 제외해 이 형상에서 침묵한다.
///
/// 그런데 저장 사다리는 그 문단이 줄 상자와 문단 간격까지 전진했다고 증언한다. 임대차
/// 계약서양식(#7047) 3쪽 표 host 둘이 각각 줄간격만 전진해 아래 개체가 10.0px · 19.3px
/// 위에 놓였다(host 에 글자 한 자를 넣는 돌연변이로 같은 값이 그대로 복구됨).
///
/// ```text
///   host      저장 델타 = 줄높이 + 줄간격 + host 뒤간격 + 다음 앞간격   종전
///   rec#947         886 =   450 +  136 +   0 +  300                  136
///   rec#1041       1794 =  1150 +  344 +   0 +  300                  344
/// ```
///
/// 등식이 **1 HWPUNIT 안에서** 성립할 때만 델타를 쓴다. 사다리가 표-표 간격만 증언하는
/// 문서(`#1133` 의 원래 대상)는 등식이 깨져 종전 경로가 그대로 남는다 — 광역 규칙이 아닌
/// 문단 단위 자기 게이트다.
///
/// 반환값에서 host 의 `문단 뒤 간격` 을 뺀다 — 호출부가 그 값을 이미 `y_offset` 에
/// 더했으므로, 합이 저장 델타와 정확히 같아진다.
fn stored_empty_anchor_stack_advance_hu(
    stored_layout: bool,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    dpi: f64,
    para_index: usize,
) -> Option<i32> {
    if !stored_layout {
        return None;
    }
    let host = paragraphs.get(para_index)?;
    let next = paragraphs.get(para_index + 1)?;
    // 두 문단 모두 **글자 없는 부동 개체 전용 앵커**여야 한다.
    if !para_is_floating_anchor_without_text(host) || !para_is_floating_anchor_without_text(next) {
        return None;
    }
    let synth = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    // (vertical_pos, line_height, line_spacing) — 합성 사다리는 저장 증거가 아니다.
    let real_first = |p: &Paragraph| -> Option<(i32, i32, i32)> {
        p.line_segs
            .iter()
            .find(|s| s.tag & synth == 0 && s.line_height > 0)
            .map(|s| (s.vertical_pos, s.line_height, s.line_spacing))
    };
    let (host_vpos, host_line_height, host_line_spacing) = real_first(host)?;
    let (next_vpos, _, _) = real_first(next)?;
    let delta = next_vpos - host_vpos;
    if delta <= 0 {
        return None;
    }
    let spacing_hu = |pi: usize, after: bool| -> i32 {
        paragraphs
            .get(pi)
            .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
            .map(|ps| {
                let px = if after {
                    ps.spacing_after
                } else {
                    ps.spacing_before
                };
                ((px * 7200.0 / dpi).round() as i32).max(0)
            })
            .unwrap_or(0)
    };
    let host_spacing_after = spacing_hu(para_index, true);
    let expected = host_line_height
        + host_line_spacing.max(0)
        + host_spacing_after
        + spacing_hu(para_index + 1, false);
    if (delta - expected).abs() > 1 {
        return None;
    }
    Some((delta - host_spacing_after).max(0))
}

/// 글자가 없고 보이는 개체가 전부 비-TAC 부동 개체인 앵커 문단인가.
fn para_is_floating_anchor_without_text(para: &Paragraph) -> bool {
    if para_has_visible_text(para) {
        return false;
    }
    let mut saw_float = false;
    for control in &para.controls {
        let common = match control {
            Control::Table(table) => &table.common,
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => continue,
        };
        if common.treat_as_char {
            return false;
        }
        saw_float = true;
    }
    saw_float
}

fn textless_infront_para_host_requires_line_advance(para: &Paragraph) -> bool {
    if para_has_visible_text(para) {
        return false;
    }

    para.controls.iter().any(|ctrl| match ctrl {
        Control::Table(table) => {
            !table.common.treat_as_char
                && table.common.text_wrap == TextWrap::InFrontOfText
                && crate::renderer::empty_host_controls_are_flow_neutral(para)
        }
        Control::Picture(pic) => {
            let cm = &pic.common;
            // vert_rel_to 는 그림이 어디에 붙어 그려지는지를 정할 뿐, host 문단이
            // 흐름에서 줄을 차지하는지와는 무관하다. PAPER 앵커 그림도 한컴은
            // host 문단의 줄 진행량을 그대로 예약한다 — 저장 lineseg 실측:
            // 그림 host 문단 vertpos=57375/vertsize=1200, 다음 문단 vertpos=59295
            // (= +1920 HU, 정확히 한 줄).
            !cm.treat_as_char
                && matches!(cm.text_wrap, TextWrap::InFrontOfText)
                && matches!(cm.vert_rel_to, VertRelTo::Para | VertRelTo::Paper)
        }
        Control::Shape(shape) => {
            let cm = shape.common();
            !cm.treat_as_char
                && matches!(cm.text_wrap, TextWrap::InFrontOfText)
                && (matches!(cm.vert_rel_to, VertRelTo::Para)
                    || (matches!(cm.vert_rel_to, VertRelTo::Paper)
                        && shape.drawing().and_then(|d| d.text_box.as_ref()).is_some()))
        }
        _ => false,
    })
}

/// 저장 줄 배치가 전혀 없는 문서(기계 생성 HWPX)에서 빈 host 문단이 글 뒤로(BehindText)
/// 그림 때문에 줄을 잃지 말아야 하는가.
///
/// Why: 법제처 국가법령정보센터 HWPX 는 `linesegarray` 가 없고 첫 문단이 QR 그림(BehindText,
/// 문단 기준)만 얹은 빈 문단이다. 조판(typeset)은 이 host 의 한 줄(13.3px + 줄간격 4.0px =
/// 17.3px)을 계상하지만 페인트는 그 줄을 잃는다 — FullParagraph 경로가 BehindText host 를
/// 전진시키지 않기 때문이다. 본문 전체가 한 줄 위로 올라오고, 독립 한컴 Print PDF 는 본문이
/// 정확히 그 한 줄만큼 아래에서 시작한다.
///
/// 저장 줄 배치가 있는 문서는 저장 사다리가 host 줄의 전진 여부를 증언하므로 건드리지 않는다.
/// 저장 증거가 전혀 없을 때만(합성 줄 배치 또는 줄 배치 없음) 조판을 따른다. 그림 항목 자체는
/// 글 뒤·글 앞 모두 이미 전진한 커서를 되감지 않는다(#10170).
///
/// Pre-condition: `para` 는 `pic` 을 컨트롤로 가진 문단이다.
/// Post-condition: true 이면 FullParagraph 경로가 host 줄만큼 전진하고, 그림 항목도 그 끝에
/// 흐름 커서를 둔다.
fn textless_synthesized_host_keeps_line_for_behind_text_picture(
    para: &Paragraph,
    pic: &crate::model::image::Picture,
) -> bool {
    let common = &pic.common;
    !common.treat_as_char
        && common.text_wrap == TextWrap::BehindText
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && !para_has_visible_text(para)
        && !para_has_visible_inline_control(para)
        && crate::renderer::para_has_no_stored_line_segs(para)
}

fn paragraph_line_advance_px(
    para: &Paragraph,
    composed: Option<&ComposedParagraph>,
    dpi: f64,
) -> f64 {
    let advance_hu: i32 = composed
        .map(|comp| {
            comp.lines
                .iter()
                .map(|line| line.line_height + line.line_spacing)
                .sum()
        })
        .unwrap_or_else(|| {
            para.line_segs
                .iter()
                .map(|seg| seg.line_height + seg.line_spacing)
                .sum()
        });

    hwpunit_to_px(advance_hu.max(0), dpi)
}

fn square_wrap_table_line_anchor_y(
    para: &Paragraph,
    table: &crate::model::table::Table,
    para_y: f64,
    dpi: f64,
) -> Option<f64> {
    if table.common.treat_as_char
        || !matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::Square
        )
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || !matches!(table.common.vert_align, VertAlign::Top | VertAlign::Inside)
        || !matches!(
            table.common.horz_align,
            HorzAlign::Right | HorzAlign::Outside
        )
        || !para_has_visible_text(para)
        || para.line_segs.len() < 2
    {
        return None;
    }

    let first = para.line_segs.first()?;
    let max_width = para
        .line_segs
        .iter()
        .map(|seg| seg.segment_width)
        .max()
        .unwrap_or(0);
    if max_width <= 0 {
        return None;
    }

    let table_width = signed_hwpunit(table.common.width).max(0);
    let min_reduction = (table_width / 3).max(256);
    let anchor = para.line_segs.iter().skip(1).find(|seg| {
        if seg.vertical_pos < first.vertical_pos {
            return false;
        }
        let width_reduced =
            max_width > seg.segment_width && max_width - seg.segment_width >= min_reduction;
        let start_shifted = seg.column_start != first.column_start;
        width_reduced || start_shifted
    })?;

    Some(para_y + hwpunit_to_px(anchor.vertical_pos - first.vertical_pos, dpi))
}

pub(crate) const ENDNOTE_COLUMN_BOTTOM_BLEED_TOLERANCE_PX: f64 = 24.0;
/// [#4318] 마지막 단 split/tail 여유. 24px bleed 는 한 줄(≈12px)을 본문
/// 프레임 아래(+14px)에 통째 남긴다. 저장 vpos 수 px 보정만 허용한다.
pub(crate) const ENDNOTE_LAST_COLUMN_SPLIT_BLEED_PX: f64 = 4.0;

/// [#4318] 마지막 단에서 `added_height` 를 붙이면 본문 하단을 넘기는지.
pub(crate) fn endnote_last_column_tail_overflows_frame(
    current_height: f64,
    added_height: f64,
    available: f64,
) -> bool {
    current_height > available * 0.90
        && current_height + added_height > available + ENDNOTE_LAST_COLUMN_SPLIT_BLEED_PX
}

const ENDNOTE_COLUMN_BOTTOM_OVERFLOW_LOG_TOLERANCE_PX: f64 = 48.0;
const ENDNOTE_EQUATION_TAIL_LINE_BOX_OVERFLOW_LOG_TOLERANCE_PX: f64 = 68.0;
const ZERO_ENDNOTE_COLUMN_BOTTOM_OVERFLOW_LOG_TOLERANCE_PX: f64 = 33.0;

pub(crate) fn is_tolerated_endnote_column_bottom_bleed(
    is_endnote_flow: bool,
    content_bottom: f64,
    col_bottom: f64,
) -> bool {
    is_tolerated_endnote_column_bottom_bleed_with_limit(
        is_endnote_flow,
        content_bottom,
        col_bottom,
        ENDNOTE_COLUMN_BOTTOM_OVERFLOW_LOG_TOLERANCE_PX,
    )
}

fn is_tolerated_endnote_column_bottom_bleed_with_limit(
    is_endnote_flow: bool,
    content_bottom: f64,
    col_bottom: f64,
    log_tolerance_px: f64,
) -> bool {
    // 한컴은 compact 미주 하단에서 마지막 줄을 본문 하단보다 약간 아래,
    // 페이지 테두리 안쪽 여백에 남기기도 한다. 이 경우 줄을 다음 쪽으로
    // 넘기면 시각 분기가 틀어지므로, 작은 bleed는 page overflow로 보지 않는다.
    // 9pt 미주에서 수식/빈 TAC guide가 섞인 문단은 line box가 실제 ink보다
    // 크게 계산되어 40px대까지 내려가기도 한다. 조판 분기 기준은 기존 24px를
    // 유지하고 렌더 overflow 로그만 더 넓게 본다.
    is_endnote_flow
        && content_bottom > col_bottom
        && content_bottom <= col_bottom + log_tolerance_px
}

/// 목록 하나의 수준별 진행 상태. 계수기는 1부터 센 순번이며, 명시한 시작값은
/// 문서의 번호 정의 대신 해당 수준에만 적용한다.
#[derive(Debug, Clone, Copy, Default)]
struct NumberingProgress {
    counters: [u32; crate::model::style::NUMBERING_LEVELS],
    starts: [u32; crate::model::style::NUMBERING_LEVELS],
}

#[derive(Debug, Clone, Default)]
pub(crate) struct NumberingState {
    current_id: Option<u16>,
    current: NumberingProgress,
    /// 이전 번호 목록에 이을 때 순번과 재시작 값을 함께 복원한다.
    history: std::collections::HashMap<u16, NumberingProgress>,
}

impl NumberingState {
    fn reset(&mut self) {
        self.current_id = None;
        self.current = NumberingProgress::default();
        self.history.clear();
    }

    pub(crate) fn advance(
        &mut self,
        numbering_id: u16,
        level: u8,
        restart: Option<crate::model::paragraph::NumberingRestart>,
    ) -> [u32; crate::model::style::NUMBERING_LEVELS] {
        use crate::model::paragraph::NumberingRestart;
        let level = (level as usize).min(crate::model::style::NUMBERING_LEVELS - 1);

        if self.current_id != Some(numbering_id) {
            if let Some(prev_id) = self.current_id {
                self.history.insert(prev_id, self.current);
            }
            if let Some(saved) = self.history.get(&numbering_id).copied() {
                self.current = saved;
            } else {
                // 처음 등장하는 ID는 상위 수준을 상속하고 현재 수준부터 새로 센다.
                self.current.counters[level..].fill(0);
                self.current.starts[level..].fill(0);
            }
            self.current_id = Some(numbering_id);
        }
        if let Some(NumberingRestart::NewStart(start)) = restart {
            // 시작값을 순번에 더하면 형식 확장 때 정의의 시작값까지 중복 적용된다.
            self.current.starts[level] = start.max(1);
            self.current.counters[level] = 0;
        }
        // 실제 상위 항목에서 더 깊은 수준으로 내려갈 때만 그 사이의
        // 생략된 수준을 첫 항목으로 센다 (#8483). 목록이 하위 수준부터
        // 시작했다면 나중에 처음 등장하는 상위 항목은 여전히 첫 번호다.
        let parents = &mut self.current.counters[..level];
        if let Some(parent) = parents.iter().rposition(|&count| count != 0) {
            parents[parent + 1..].fill(1);
        }
        self.current.counters[level] += 1;
        self.current.counters[level + 1..].fill(0);
        self.current.starts[level + 1..].fill(0);
        self.current.counters
    }

    /// 사전 계산·실제 배치와 개요 탐색이 동일한 시작값으로 번호를 확장한다.
    pub(crate) fn advance_and_format(
        &mut self,
        numbering_id: u16,
        level: u8,
        restart: Option<crate::model::paragraph::NumberingRestart>,
        numbering: &crate::model::style::Numbering,
    ) -> String {
        let counters = self.advance(numbering_id, level, restart);
        let mut starts = numbering.level_start_numbers;
        for (start, explicit) in starts.iter_mut().zip(self.current.starts) {
            if explicit != 0 {
                *start = explicit;
            }
        }
        let index = usize::from(level).min(starts.len() - 1);
        expand_numbering_format(
            &numbering.level_formats[index],
            &counters,
            numbering,
            &starts,
            index,
        )
    }
}

/// 레이아웃 엔진
/// 레이아웃 검증 경고: 요소가 페이지 경계를 초과한 경우
#[derive(Debug, Clone)]
pub struct LayoutOverflow {
    /// 페이지 번호 (0-based)
    pub page_index: u32,
    /// 단 번호 (0-based)
    pub column_index: usize,
    /// 구역 인덱스 (0-based). [Task #1046] reflow hint 키 = (section_index, para_index).
    pub section_index: usize,
    /// 문단 인덱스 (구역-로컬)
    pub para_index: usize,
    /// 요소 종류
    pub item_type: &'static str,
    /// [Task #1046] 이 항목이 단의 첫 항목인가. true 면 다음 페이지로 이월해도 또 넘침
    /// (본문보다 큰 단일 항목 = page-larger) → reflow 대상 아님.
    pub is_first_in_column: bool,
    /// 요소의 실제 Y 좌표 (배치 후)
    pub element_y: f64,
    /// 단 영역 하단 Y 좌표
    pub column_bottom: f64,
    /// 초과량 (px)
    pub overflow_px: f64,
}

impl std::fmt::Display for LayoutOverflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LAYOUT_OVERFLOW: page={}, sec={}, col={}, para={}, type={}, first={}, y={:.1}, bottom={:.1}, overflow={:.1}px",
            self.page_index, self.section_index, self.column_index, self.para_index,
            self.item_type, self.is_first_in_column, self.element_y, self.column_bottom, self.overflow_px)
    }
}

/// [#4515] 같은 페이지의 최상위 표끼리 y 구간이 겹치는 레이아웃 결함 경고.
///
/// `LAYOUT_OVERFLOW` 는 본문 하단(col_bottom) **초과**만 잡는다 — 표 하단이 본문
/// 하단으로 clamp 되는 겹침(#4514)은 초과량이 0 이라 침묵한다. 겹침은 하단 초과가
/// 아니라 형제 요소의 y 구간 **중첩**이므로 별도 축으로 검출한다. 셀 안에 중첩된
/// 표는 부모 표 영역 안에 있는 것이 정상이라 비교 대상이 아니다 — 최상위(Page
/// 직계 overlay 표 + Body→Column 직계 흐름 표)만 모아 비교한다.
#[derive(Debug, Clone)]
pub struct LayoutTableOverlap {
    /// 페이지 번호 (0-based, `LayoutOverflow.page_index` 와 같은 축)
    pub page_index: u32,
    /// 구역 인덱스 (0-based)
    pub section_index: usize,
    /// 위쪽 표(y 시작이 빠른 쪽)를 소유한 문단 인덱스
    pub para_a: usize,
    /// 아래쪽 표를 소유한 문단 인덱스
    pub para_b: usize,
    /// 위쪽 표의 y 구간 (px)
    pub a_y0: f64,
    pub a_y1: f64,
    /// 아래쪽 표의 y 구간 (px)
    pub b_y0: f64,
    pub b_y1: f64,
    /// 겹침량 (px) = a_y1 - b_y0
    pub overlap_px: f64,
}

impl std::fmt::Display for LayoutTableOverlap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LAYOUT_TABLE_OVERLAP: page={}, sec={}, para_a={}, para_b={}, a={:.1}~{:.1}, b={:.1}~{:.1}, overlap={:.1}px",
            self.page_index, self.section_index, self.para_a, self.para_b,
            self.a_y0, self.a_y1, self.b_y0, self.b_y1, self.overlap_px)
    }
}

/// [#4515] 테두리 접합 오차 허용 임계 (px). 이슈 실측: 46문서/491표에서 2pt 이하는
/// 전부 인접 표의 정상 접합이었다 (예: sample1 20쪽 1.7px).
const TABLE_OVERLAP_THRESHOLD_PX: f64 = 2.0;

/// [#4515] 페이지 루트에서 최상위 표의 (para_index, y0, y1) 을 모은다.
///
/// - Page 직계 `Table` = paper/overlay z-layer 로 배치된 표 (글앞/글뒤, 용지 기준)
/// - Body → Column 직계 `Table` = 본문 흐름 표
///
/// 둘은 render tree 상 부모가 다르지만 시각적으로 같은 본문 평면을 공유하므로 한
/// 집합으로 비교한다. Cell 하위로는 내려가지 않아 중첩 표는 자연히 제외된다.
fn collect_top_level_table_spans(page_root: &RenderNode) -> Vec<(usize, f64, f64)> {
    fn push_if_table(node: &RenderNode, out: &mut Vec<(usize, f64, f64)>) {
        if !node.visible {
            return;
        }
        if let RenderNodeType::Table(tn) = &node.node_type {
            out.push((
                tn.para_index.unwrap_or(usize::MAX),
                node.bbox.y,
                node.bbox.y + node.bbox.height,
            ));
        }
    }
    let mut out = Vec::new();
    for child in &page_root.children {
        push_if_table(child, &mut out);
        if matches!(child.node_type, RenderNodeType::Body { .. }) {
            for col in &child.children {
                if !matches!(col.node_type, RenderNodeType::Column(_)) {
                    continue;
                }
                for item in &col.children {
                    push_if_table(item, &mut out);
                }
            }
        }
    }
    out
}

/// [#4515] 최상위 표 y 구간 중첩 검출. y 시작 순으로 정렬해 인접 쌍의
/// `위쪽 표 하단 - 아래쪽 표 상단 > threshold` 를 겹침으로 판정한다.
fn detect_table_overlaps(
    mut spans: Vec<(usize, f64, f64)>,
    threshold_px: f64,
) -> Vec<(usize, usize, f64, f64, f64, f64, f64)> {
    spans.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = Vec::new();
    for w in spans.windows(2) {
        let (pa, a0, a1) = w[0];
        let (pb, b0, b1) = w[1];
        let overlap = a1 - b0;
        if overlap > threshold_px {
            out.push((pa, pb, a0, a1, b0, b1, overlap));
        }
    }
    out
}

/// 어울림 문단의 마지막 TextRun에 is_para_end를 강제 설정 (↵ 표시용)
fn force_para_end_on_last_run(col_node: &mut RenderNode) {
    if let Some(line_node) = col_node.children.last_mut() {
        if let Some(run_node) = line_node.children.last_mut() {
            if let RenderNodeType::TextRun(ref mut tr) = run_node.node_type {
                tr.is_para_end = true;
            }
        }
    }
}

/// 빈 TopAndBottom 표 host 문단의 조판부호를 표 시작 위치에 직접 그린다.
fn push_empty_para_end_mark(
    tree: &mut PageLayoutContext,
    col_node: &mut RenderNode,
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    section_index: usize,
    para_index: usize,
    x: f64,
    y: f64,
    dpi: f64,
) {
    let char_shape_id = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|cs| cs.char_shape_id));
    let mut style = char_shape_id
        .map(|id| resolved_to_text_style(styles, id, 0))
        .unwrap_or_default();
    let line_height = para
        .line_segs
        .first()
        .map(|seg| hwpunit_to_px(seg.line_height, dpi))
        .unwrap_or_else(|| style.font_size.max(13.3));

    if style.font_size <= 0.0 {
        style.font_size = line_height.max(13.3);
    }
    if style.font_family.is_empty() {
        style.font_family = "바탕".to_string();
    }

    let font_size = style.font_size.max(1.0);
    let line_height = line_height.max(font_size);
    let baseline = ensure_min_baseline(font_size * 0.8, font_size);
    let line_id = tree.next_id();
    let mut line_node = RenderNode::new(
        line_id,
        RenderNodeType::TextLine(TextLineNode::new(line_height, font_size)),
        BoundingBox::new(x, y, font_size, line_height),
    );

    let run_id = tree.next_id();
    let run_node = RenderNode::new(
        run_id,
        RenderNodeType::TextRun(TextRunNode {
            text: String::new(),
            style,
            char_shape_id,
            para_shape_id: Some(para.para_shape_id),
            section_index: Some(section_index),
            para_index: Some(para_index),
            char_start: Some(0),
            cell_context: None,
            is_para_end: true,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        }),
        BoundingBox::new(x, y, 0.0, line_height),
    );
    line_node.children.push(run_node);
    col_node.children.push(line_node);
}

/// [Task #1027 Stage A] VPOS_CORR 의 보정 목표 y(end_y) 계산 + 클램프(순수).
/// 렌더러(layout)와 페이지네이터(typeset)가 동일 측정을 쓰도록 추출한 공용 함수.
///
/// vpos_end/base 로 보정 목표를 구하고, 렌더러와 동일한 자가검증을 적용한다:
/// - 본문 영역 내(`col_area_y ..= col_area_y+height`)
/// - 단계당 ≤8px 백워드(`MAX_BACKWARD_PX`)
/// - stale table-host(TopAndBottom+vert=Para Table) forward jump 가드(>100px)
///
/// 반환: `(end_y, applied)`. `applied==true` 이면 호출자는 y 를 `end_y` 로 갱신.
pub(crate) fn vpos_corrected_end_y(
    is_page_path: bool,
    col_anchor_y: f64,
    col_area_y: f64,
    col_area_height: f64,
    vpos_end: i32,
    base: i32,
    curr_sb: f64,
    y_offset: f64,
    curr_has_topbottom_para_table: bool,
    spacing_before_is_line_flow: bool,
    skip_spacing_before_prededuct: bool,
    allow_large_backward: bool,
    dpi: f64,
) -> (f64, bool) {
    // [Task #412] page_path: col_anchor_y 기준, lazy_path: col_area_y 기준.
    let anchor = if is_page_path {
        col_anchor_y
    } else {
        col_area_y
    };
    let raw_end_y = anchor + hwpunit_to_px(vpos_end - base, dpi);
    let end_y = if skip_spacing_before_prededuct {
        // HWP3-origin HWP5 변환본은 parser 단계에서 paragraph vpos에서 spacing_before를
        // 이미 분리한다. 여기서 다시 sb_N을 사전 차감하면 문단 사이 간격이 사라져
        // sample16 p3의 3mm 격자 기준보다 본문이 위로 붙는다.
        raw_end_y
    } else {
        raw_end_y - curr_sb
    }
    .max(col_area_y);
    // [Task #643] 단계당 백워드 허용폭 8px.
    const MAX_BACKWARD_PX: f64 = 8.0;
    // [Task #874 #8] stale/inflated vpos forward jump 가드.
    const MAX_TABLE_HOST_FORWARD_PX: f64 = 100.0;
    let stale_table_host_vpos =
        curr_has_topbottom_para_table && end_y > y_offset + MAX_TABLE_HOST_FORWARD_PX;
    // 저장 원점과 순차 줄 피치는 같은 물리 위치도 합산 순서에 따라 인접한
    // f64로 표현한다. 절대/단 상대 좌표에서 앞 간격 수용이 달라지지 않도록
    // 연산 규모에 따른 반올림 오차만 허용한다. 물리적인 후방 이동은 허용하지 않는다.
    let forward_roundoff = f64::EPSILON * raw_end_y.abs().max(y_offset.abs()).max(1.0) * 8.0;
    // 앞 간격을 빼기 전의 실제 첫 줄이 순차 끝 이후라면, pre-spacing
    // 커서가 되감기는 것은 내용의 후방 배치가 아니다. 뒤 문단이 그 간격을
    // 다시 소비하므로 같은 좌표계의 첫 줄로 비교한다. 개체 호스트와 간격을
    // 사전 차감하지 않는 경로에는 이 조건을 적용하지 않는다.
    let spacing_before_keeps_forward_line = !curr_has_topbottom_para_table
        && spacing_before_is_line_flow
        && !skip_spacing_before_prededuct
        && curr_sb > 0.0
        // 일반 문단이 단 맨 위에 놓이면 앞 간격은 배치에서 억제된다.
        // 그 원점으로 되감긴 커서에 차감 전 간격을 다시 더한다고 가정하면
        // 뒤 줄이 앞 글줄과 같은 위치에 놓인다. 실제로 간격을 소비하는
        // 문단 안쪽 원점에서만 첫 줄 기준의 전방 판정을 사용할 수 있다.
        && end_y > col_area_y
        && raw_end_y + forward_roundoff >= y_offset;
    let backward_ok = end_y >= y_offset - MAX_BACKWARD_PX
        || allow_large_backward
        || spacing_before_keeps_forward_line;
    let applied = end_y >= col_area_y
        && end_y <= col_area_y + col_area_height
        && backward_ok
        && !stale_table_host_vpos;
    (end_y, applied)
}

/// [Task #1027 Stage B] 문단이 vpos 보정을 무효화하는 overlay 개체를 포함하는지.
/// 글앞으로/글뒤로(InFrontOfText/BehindText) 또는 위아래(TopAndBottom)+vert=Para 인
/// 비-TAC Shape/Picture 는 vpos 에 개체 높이가 포함되어 과대하므로, 다음 항목의 vpos
/// 보정 base 산출에서 이 문단을 제외(bypass)한다. tac=true 는 LINE_SEG 에 통합되므로
/// 제외 대상 아님(#539). 렌더러·페이지네이터 공유.
/// 컨트롤이 실제로 놓인 줄 seg 인덱스 해석기 (#4531).
///
/// `control_index` 는 controls 배열 인덱스지 줄 인덱스가 아니다 — 비가시 컨트롤이
/// 끼면 어긋난다. `control_text_positions()`(텍스트-문자 좌표)와 `seg.text_start`
/// (UTF-16 유닛 좌표)를 `char_offsets` 로 같은 좌표계에 놓고 사영한다.
///
/// 텍스트와 `char_offsets`가 모두 없는 빈 TAC 캐리어는 예외다. 이 경우 컨트롤 위치는
/// 논리 1칸씩 증가하지만 HWP `LINE_SEG.text_start`는 컨트롤당 8-unit 원시 스트림을
/// 보존하므로, 그 단위로 환산해 소유 줄을 고른다.
/// An unedited HWP5 control-only paragraph can retain several physical page
/// ladders. When it mixes tables and text boxes, each object belongs to its
/// actual saved line, even when several object slots share that line.
fn stored_mixed_control_line(
    para: &Paragraph,
    control_index: usize,
    profile: crate::model::provenance::LayoutCompatibilityProfile,
) -> Option<usize> {
    if !crate::renderer::typeset::stored_control_only_reset_host(para, profile)
        || !para
            .controls
            .iter()
            .any(|control| matches!(control, Control::Table(table) if table.common.treat_as_char))
        || !para
            .controls
            .iter()
            .any(|control| matches!(control, Control::Shape(shape) if shape.common().treat_as_char))
        || !para.controls.iter().all(|control| match control {
            Control::SectionDef(_) | Control::ColumnDef(_) => true,
            Control::Table(table) => table.common.treat_as_char && table.caption.is_none(),
            Control::Shape(shape) => {
                shape.common().treat_as_char
                    && shape.drawing().is_some_and(|drawing| {
                        drawing.caption.is_none() && drawing.text_box.is_some()
                    })
            }
            _ => false,
        })
    {
        return None;
    }
    control_line_seg_index(para, control_index)
}

pub(crate) fn control_line_seg_index(para: &Paragraph, control_index: usize) -> Option<usize> {
    match control_line_seg_index_with_storage(para, control_index, &crate::storage::Unbounded) {
        Ok(v) => v,
        Err(never) => match never {},
    }
}

pub(crate) fn control_line_seg_index_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    control_index: usize,
    storage: &S,
) -> Result<Option<usize>, S::Error> {
    crate::storage::with_optional(|failure| {
        match para.line_segs.len() {
            0 => return None,
            1 => return Some(0),
            _ => {}
        }
        let positions =
            crate::storage::optional(para.try_control_text_positions(storage), failure)?;
        let p = *positions.get(control_index)?;
        if para.text.is_empty() && para.char_offsets.is_empty() {
            // [#8507] 완전 대응을 증명하지 못한 스트림(필드 범위 등)은 줄 재조판이 줄 시작을
            // 매기는 것과 같은 축 — 앞 컨트롤의 제어 슬롯과 `controls[]` 밖 슬롯 수 — 으로 센다.
            // 글자 없는 문단의 논리 위치 `p` 는 모든 컨트롤에서 0 이라, 필드 뒤 다음 줄로 넘긴
            // 표도 첫 줄에 붙었다.
            let auxiliary_slots = para.trailing_auxiliary_slots_before(control_index) as usize;
            let stream_pos = para
                .empty_control_stream_position(control_index)
                .map(|pos| pos as usize)
                .unwrap_or_else(|| {
                    para.controls[..control_index.min(para.controls.len())]
                        .iter()
                        .filter(|control| control.occupies_ctrl_char_slot())
                        .count()
                        .saturating_add(auxiliary_slots)
                        .saturating_mul(crate::model::control::CTRL_CHAR_CODE_UNITS as usize)
                        .max(p.saturating_mul(8))
                });
            // [#5961] `stream_pos` 는 컨트롤당 8유닛인 HWP5 축이므로 `text_start` 도 올린다.
            return para
                .line_segs
                .iter()
                .enumerate()
                .rev()
                .find(|(idx, _)| para.line_seg_text_start(*idx) as usize <= stream_pos)
                .map(|(idx, _)| idx)
                .or(Some(0));
        }
        // 같은 논리 문자 뒤의 서로 다른 제어 슬롯도 각자의 원시 줄을 소유한다.
        // 보이는 문자 위치로 줄 시작을 압축하면 공백 뒤 여러 표가 마지막 줄에 몰린다.
        crate::storage::optional(
            crate::renderer::composer::control_slot_line_index_with_storage(
                para,
                control_index,
                storage,
            ),
            failure,
        )?
    })
}

/// [#7702] 쪽 첫 문단이 합성 줄(`TAG_IMPLEMENTATION_PROPERTY`)로 시작하면 쪽 기준점에서
/// 뺄 문단 앞 간격(HWPUNIT). 저장 줄이 없는 문단은 한/글이 직접 조판하며 쪽 맨 위에서도
/// 앞 간격을 둔다(그리기 `paragraph_layout` 의 쪽 상단 갈래가 같은 규칙으로 간격을 둔다).
/// 기준점이 그 간격을 빼지 않으면 뒤 저장 문단의 스냅이 간격만큼 되감는다(HWP5-nopassword
/// 20쪽: 제목 앞 간격 284 HU, 뒤 저장 문단 pi=290 이 3.8px 위로). 저장 줄 경우
/// (`stored_first_margin_is_page_relative`)와 달리 명시적 쪽 나눔 문단도 포함한다 — 그 20쪽
/// 제목이 `pageBreak="1"` 문단이고, 한/글 2024 PDF 는 거기서도 앞 간격을 둔다.
/// [#8797] 한/글 저장 줄이어도 첫 vpos 가 앞 간격보다 작으면 그 vpos 는 간격을 담지 못한다.
/// 이 문단의 마지막 저장 줄 끝 + 뒤 간격 + 다음 문단 앞 간격이 다음 문단 첫 vpos 와 정확히
/// 닫히면, 원본 사다리가 계상하지 않은 양은 이 첫 문단 앞 간격뿐이다. 흐름은 그 간격을 쪽
/// 맨 위에 두므로(36392221: 제목 앞 간격 852HU, 저장 vpos 0) 같은 양을 뺀다. 원점이 그대로면
/// 뒤 단일 저장 개체 줄의 투영이 간격만큼 위로 어긋난다. 사다리가 닫히지 않으면 원본 축의
/// 의미를 알 수 없으므로 원점을 바꾸지 않는다. vpos 가 간격을 담는 경우는
/// `stored_first_margin_is_page_relative` 가 먼저 원점 0 으로 처리한다.
pub(crate) fn unstored_first_margin_hu(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> i32 {
    let Some(first) = paragraphs.get(index) else {
        return 0;
    };
    let Some(seg) = first.line_segs.first() else {
        return 0;
    };
    let style = |para: &Paragraph| styles.para_styles.get(para.para_shape_id as usize);
    let before = style(first)
        .map(|style| style.spacing_before)
        .filter(|before| *before > 0.5)
        .map(|before| px_to_hwpunit(before, dpi))
        .unwrap_or(0);
    if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return before;
    }
    if seg.vertical_pos >= before {
        return 0;
    }
    let closes_next = || -> Option<bool> {
        let next = paragraphs.get(index.checked_add(1)?)?;
        let last = first.line_segs.last()?;
        let next_seg = next.line_segs.first()?;
        let stored = |line: &crate::model::paragraph::LineSeg| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        };
        if first.stored_text_partition_is_dirty()
            || next.stored_text_partition_is_dirty()
            || first.cell_format_vpos_dirty
            || next.cell_format_vpos_dirty
            || !first.line_segs.iter().all(stored)
            || !stored(next_seg)
            || !first.line_segs.windows(2).all(|pair| {
                i64::from(pair[0].vertical_pos)
                    + i64::from(pair[0].line_height)
                    + i64::from(pair[0].line_spacing)
                    == i64::from(pair[1].vertical_pos)
            })
        {
            return Some(false);
        }
        let after = style(first).map_or(0, |style| px_to_hwpunit(style.spacing_after, dpi));
        let next_before = style(next).map_or(0, |style| px_to_hwpunit(style.spacing_before, dpi));
        Some(
            i64::from(last.vertical_pos)
                + i64::from(last.line_height)
                + i64::from(last.line_spacing)
                + i64::from(after)
                + i64::from(next_before)
                == i64::from(next_seg.vertical_pos),
        )
    };
    if closes_next().unwrap_or(false) {
        before
    } else {
        0
    }
}

/// 새 쪽으로 이월된 첫 한 줄의 간격을 다음 원본 줄의 새 축에서 확인한다.
/// 이전 축 밖에 남은 첫 vpos 자체를 새 쪽 원점으로 사용하지 않는다.
pub(crate) fn stored_carried_first_line_margin(
    first: &Paragraph,
    next: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    dpi: f64,
    body_height: f64,
) -> Option<f64> {
    let next = next?;
    if !dpi.is_finite()
        || dpi <= 0.0
        || !first.controls.is_empty()
        || !next.controls.is_empty()
        || first.line_segs.len() != 1
        || first.stored_text_partition_is_dirty()
        || next.stored_text_partition_is_dirty()
        || first.cell_format_vpos_dirty
        || next.cell_format_vpos_dirty
        || !para_has_non_whitespace_text(first)
        || !para_has_non_whitespace_text(next)
        || next.column_type != crate::model::paragraph::ColumnBreakType::None
    {
        return None;
    }
    let row = first.line_segs.first()?;
    let successor = next.line_segs.first()?;
    if row.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || next.line_segs.iter().any(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
        })
        || row.line_height <= 0
        || row.line_spacing < 0
    {
        return None;
    }
    let first_source = first
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|positions| positions.first())
        .copied()
        .unwrap_or(row.vertical_pos);
    let next_source = next
        .source_line_seg_vertical_pos
        .as_ref()
        .and_then(|positions| positions.first())
        .copied()
        .unwrap_or(successor.vertical_pos);
    let first_style = styles.para_styles.get(first.para_shape_id as usize)?;
    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
    let expected_successor = px_to_hwpunit(
        first_style.spacing_before
            + hwpunit_to_px(row.line_height.saturating_add(row.line_spacing), dpi)
            + first_style.spacing_after
            + next_style.spacing_before,
        dpi,
    );
    (first_style.spacing_before > 0.0
        && first_source > px_to_hwpunit(body_height, dpi)
        && next_source > 0
        && next_source < first_source
        && next_source.saturating_add(successor.line_height) <= px_to_hwpunit(body_height, dpi)
        && (i64::from(next_source) - i64::from(expected_successor)).abs() <= 1)
        .then_some(first_style.spacing_before)
}

/// 쪽 첫 저장 줄의 vpos가 같은 쪽의 쪽·종이 기준 어울림 표 바깥 상자 바닥과 같으면
/// 그 vpos는 쪽 원점부터의 거리다. 한/글은 쪽 위를 차지한 제목 표 아래에서 첫 줄을
/// 시작한다. 같은 쪽의 유효한 저장 사다리에서 표를 찾는다. 문단 수는 쪽 경계가
/// 아니며 명시적 쪽·단 나눔, 저장 줄의 되감김·무효화에서 탐색을 끝낸다.
/// #7699 의 상단 예약(`stored_square_top_band`)이 맡는 표는 뺀다.
pub(crate) fn stored_page_square_preserves_source_origin(
    paragraphs: &[Paragraph],
    first_index: usize,
    layout: &PageLayoutInfo,
    dpi: f64,
) -> bool {
    /// 저장 vpos와 상자 바닥이 같다고 볼 허용치(약 2px).
    const TOLERANCE_HU: i32 = 150;
    let Some(first_seg) = paragraphs
        .get(first_index)
        .and_then(|p| p.line_segs.first())
    else {
        return false;
    };
    if first_seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || first_seg.vertical_pos < 0
    {
        return false;
    }
    let paper = LayoutRect {
        x: 0.0,
        y: 0.0,
        width: layout.page_width,
        height: layout.page_height,
    };
    let frame = crate::renderer::float_placement::ObjectPlacementFrame {
        container: &layout.body_area,
        column: &layout.body_area,
        body: &layout.body_area,
        paper: &paper,
        paragraph_y: layout.body_area.y,
        alignment: crate::model::style::Alignment::Left,
        dpi,
        page_number: 0,
    };
    let body_top = px_to_hwpunit(layout.body_area.y, dpi);
    let mut previous = first_seg.vertical_pos;
    for (index, para) in paragraphs.iter().enumerate().skip(first_index) {
        if (index != first_index
            && para.column_type != crate::model::paragraph::ColumnBreakType::None)
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
            || para.line_segs.iter().any(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.line_height <= 0
            })
        {
            break;
        }
        let mut same_page = true;
        for line in &para.line_segs {
            if line.vertical_pos < previous
                || line.vertical_pos >= px_to_hwpunit(layout.body_area.height, dpi)
            {
                same_page = false;
                break;
            }
            previous = line.vertical_pos;
        }
        if !same_page {
            break;
        }
        for control in &para.controls {
            let Control::Table(table) = control else {
                continue;
            };
            let Some(exclusion) = frame.page_anchored_square_table_exclusion(table) else {
                continue;
            };
            // #7699 가 본문 위를 예약하는 상단 전폭 표는 그 예약이 첫 줄을 표 아래로
            // 내린다. 원점까지 0 으로 두면 두 번 내려간다.
            if crate::renderer::float_placement::stored_square_top_band(
                para,
                control,
                &layout.body_area,
                dpi,
            )
            .is_some()
            {
                continue;
            }
            let first_clears_bottom = first_seg.vertical_pos > TOLERANCE_HU
                && (exclusion.vertical.end - body_top - first_seg.vertical_pos).abs()
                    <= TOLERANCE_HU;
            // 첫 앵커 줄이 원점 0에 남고 다음 저장 줄이 표 아래에서 시작하는
            // 쪽도 같은 source 축을 쓴다. 쪽마다 달라지는 좌우 여백에서 앵커가
            // 옆 차선을 쓰더라도, 표를 그린 뒤 후속 줄의 원점을 다시 빼지 않는다.
            let first_is_page_origin = first_seg.vertical_pos == 0
                && paragraphs.get(index + 1).is_some_and(|next| {
                    next.column_type == crate::model::paragraph::ColumnBreakType::None
                        && !next.stored_text_partition_is_dirty()
                        && !next.cell_format_vpos_dirty
                        && next.line_segs.first().is_some_and(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                                && line.line_height > 0
                                && line.vertical_pos > first_seg.vertical_pos
                                && (i64::from(exclusion.vertical.end)
                                    - i64::from(body_top)
                                    - i64::from(line.vertical_pos))
                                .abs()
                                    <= i64::from(TOLERANCE_HU)
                        })
                });
            if first_clears_bottom || first_is_page_origin {
                return true;
            }
        }
    }
    false
}

pub(crate) fn para_has_overlay_shape(para: &Paragraph) -> bool {
    use crate::model::shape::{TextWrap, VertRelTo};
    para.controls.iter().any(|c| match c {
        Control::Shape(s) => {
            let cm = s.common();
            if cm.treat_as_char {
                return false;
            }
            matches!(cm.text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText)
                || (matches!(cm.text_wrap, TextWrap::TopAndBottom)
                    && matches!(cm.vert_rel_to, VertRelTo::Para)
                    && !cm.treat_as_char)
        }
        Control::Picture(pic) => {
            let cm = &pic.common;
            if cm.treat_as_char {
                return false;
            }
            matches!(cm.text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText)
                || (matches!(cm.text_wrap, TextWrap::TopAndBottom)
                    && matches!(cm.vert_rel_to, VertRelTo::Para))
        }
        _ => false,
    })
}

/// 표를 가진 문단의 표 가로 원점에 쓰는 host 왼쪽 여백(px).
///
/// 문단 기준 자리차지 표의 원점은 문단 상자(왼쪽 여백)이다. 첫 줄 들여쓰기·내어쓰기는
/// 표가 글줄에 참여할 때(글자처럼 취급) 그 표가 소유한 글줄에만 적용한다. 저장 LINE_SEG 의
/// `TAG_INDENTATION`(bit 20)이 꺼진 첫 줄에는 들여쓰기를 얹지 않으며(#6190), 줄 상자에
/// 들여쓰기를 얹을 자리가 모자라면 한/글은 들여쓰기를 버린다(#7816).
/// 온전한 표와 쪽을 넘어 나뉜 표의 조각이 같은 값을 소비한다(#8748).
pub(crate) fn table_host_margin_left(
    para: &Paragraph,
    control_index: usize,
    table: &crate::model::table::Table,
    composed: Option<&ComposedParagraph>,
    (margin_left, indent, margin_right): (f64, f64, f64),
    col_width: f64,
    dpi: f64,
) -> f64 {
    if !table.common.treat_as_char {
        return margin_left;
    }
    let stored_first_seg_denies_indent = para.line_segs.first().is_some_and(|seg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.tag & crate::model::paragraph::LineSeg::TAG_INDENTATION == 0
    });
    let table_owner_line = composed.and_then(|comp| {
        para.control_text_positions()
            .get(control_index)
            .and_then(|position| {
                comp.lines
                    .iter()
                    .rposition(|line| line.char_start <= *position)
            })
            .map(|index| (index, comp.lines.len()))
    });
    let line_box_width = col_width - margin_left - margin_right;
    if let Some((index, count)) = table_owner_line {
        // 표도 자신이 속한 글줄의 들여쓰기·내어쓰기와 저장 플래그를 소비한다.
        margin_left
            + crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
                indent,
                index,
                Some(para),
                count,
                true,
                line_box_width,
                dpi,
            )
    } else if indent > 0.0
        && !stored_first_seg_denies_indent
        && crate::renderer::equation_tac_flow::indent_leaves_line_room_hwp(
            crate::renderer::px_to_hwpunit(indent, dpi),
            crate::renderer::px_to_hwpunit(line_box_width, dpi),
        )
    {
        margin_left + indent
    } else {
        margin_left
    }
}

/// [#2019] 문단이 "부동 개체 전용 빈 앵커"인지 — 텍스트가 없고 모든 컨트롤이 부동
/// (자리차지 아님, tac=false) Shape/Picture/Table 인 경우.
///
/// 별지 서식(양식) 문단이 여기 해당한다: 부동 글상자·도형·표가 빈 앵커 문단에 매달려
/// Paper/Para 절대위치로 배치된다. 이 문단들을 일반 flow 로 취급하면 높이 예약 /
/// 단나누기 페이지분할 / zone 오프셋에 섹션 누적 vpos 사용이 겹쳐 페이지가 과분할된다
/// (74312 별지 서식: rhwp 81p vs 한글 18p).
///
/// 주의: 이 게이트는 81쪽 산란을 막는 부분 완화다. stored LINE_SEG vpos/line_height 를
/// 무조건 버리는 것이 한글 모델은 아니며, #2019 v3 에서는 Paper 앵커 절대 개체 extent 를
/// page-local pagination 에 반영해 PI-page/시각 정합을 별도로 해결해야 한다.
///
/// 자리차지(TopAndBottom)·tac=true 는 개체가 흐름 공간을 실제로 차지하므로 제외.
/// Shape/Picture 는 통과·글앞·글뒤만(Square 는 그림 좌우 흘림이 흔해 제외, 회귀 차단).
/// Table 은 부동 배치가 어울림(Square) 표준이므로 어울림 포함.
/// [Task #544 v2 정합] TAC picture/shape 배치 경로의 좌측 유효 margin 계산.
///
/// `paragraph_layout.rs` (커밋 a30dca73, Task #544 v2 Stage 2) 는 본문 텍스트 경로에서
/// `has_visible_stroke && border_spacing[0]==[1]==0` 조건에 `box_margin_left` 를 inner
/// padding 명목으로 한 번 더 가산하던 분기를 이중 inset 부작용으로 판단해 완전히
/// 제거했다 (`margin_left = box_margin_left` 단일 룰). 본 함수는 TAC picture/shape
/// 배치 경로가 그 규칙과 동일한 값을 쓰도록 통일한다 — border/stroke 유무는 더 이상
/// 좌측 margin 계산에 관여하지 않는다.
pub(crate) fn tac_picture_effective_margin_left(para_margin_left: f64, para_indent: f64) -> f64 {
    if para_indent > 0.0 {
        para_margin_left + para_indent
    } else {
        para_margin_left
    }
}

pub(crate) fn para_is_floating_overlay_anchor(para: &Paragraph) -> bool {
    use crate::model::shape::TextWrap;
    if !para.text.trim().is_empty() || para.controls.is_empty() {
        return false;
    }
    let shape_floating = |tac: bool, wrap: TextWrap| -> bool {
        !tac && matches!(
            wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText | TextWrap::Through
        )
    };
    para.controls.iter().all(|c| match c {
        Control::Shape(s) => shape_floating(s.common().treat_as_char, s.common().text_wrap),
        Control::Picture(pic) => shape_floating(pic.common.treat_as_char, pic.common.text_wrap),
        Control::Table(t) => {
            !t.common.treat_as_char
                && matches!(
                    t.common.text_wrap,
                    TextWrap::InFrontOfText
                        | TextWrap::BehindText
                        | TextWrap::Through
                        | TextWrap::Square
                )
        }
        _ => false,
    })
}

/// 문단 앞뒤에서 소비할 확정된 흐름 간격이다.
/// 각주처럼 별도 영역에서 선택한 문단은 측정과 배치에 같은 결과를 전달한다.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParagraphVerticalSpacing {
    pub before: f64,
    pub after: f64,
}

pub(crate) use column_resume::{ColumnRestore, ColumnResume, ColumnResumePoint};

/// [#10460] 표 칸 안 개체의 상대 크기 기준(px).
///
/// 한/글은 표 칸 안 개체의 `종이` 기준을 칸의 선언 크기로, `쪽` 기준을 칸 안 여백을 뺀 크기로
/// 잰다. 한컴 2020 Print 에서 칸(44501×60832 HU, 안 여백 510·510·141·141) 안 글자처럼 취급
/// 그림의 크기를 바꿔 확인했다: 종이 76.85% → 34199 HU, 종이 50% → 296.5px, 종이 높이 20% →
/// 162.1px, 쪽 50% → 289.8px. 저장된 현재 크기(curSz)를 다르게 적어도 같은 크기로 그린다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CellObjectSizeFrame {
    pub paper_width: f64,
    pub paper_height: f64,
    pub page_width: f64,
    pub page_height: f64,
}

/// [#10460] 칸 하나를 배치하는 동안만 `cell_object_size_frame` 을 세우고 끝나면 바깥 값을 되돌린다.
pub(crate) struct CellObjectSizeFrameGuard<'a> {
    slot: &'a std::cell::Cell<Option<CellObjectSizeFrame>>,
    previous: Option<CellObjectSizeFrame>,
}

impl Drop for CellObjectSizeFrameGuard<'_> {
    fn drop(&mut self) {
        self.slot.set(self.previous);
    }
}

pub struct LayoutEngine {
    section_column_spacing_hu: std::cell::Cell<Option<i32>>,
    /// DPI
    dpi: f64,
    /// Font selection이 확정한 slot→exact source를 layout session 수명에 공급한다.
    /// face parser는 보존하지 않고 immutable bytes만 소유해 self-reference를 피한다.
    exact_font_sources: crate::renderer::kerning::ExactFontSourceRegistry,
    /// Q3-D explicit opt-in slot request의 canonical snapshot. 공개 adapter와
    /// composer가 아직 소비하지 않으므로 product publication은 dormant다.
    horizontal_shaping_instance_requests:
        crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistry,
    /// 자동 번호 카운터
    auto_counter: std::cell::RefCell<AutoNumberCounter>,
    /// 문단 번호 상태
    numbering_state: std::cell::RefCell<NumberingState>,
    /// 투명선 표시 여부
    show_transparent_borders: std::cell::Cell<bool>,
    /// 잘림 보기: false이면 Body/셀 클립 해제
    clip_enabled: std::cell::Cell<bool>,
    /// 머리말/꼬리말 감추기 세트: (global_page_index, is_header)
    hidden_header_footer: std::cell::RefCell<std::collections::HashSet<(u32, bool)>>,
    /// [#5818] 현재 레이아웃 중인 셀에 어울림(Square 계열) float 그림/도형이 있는지.
    /// 셀 문단 줄이 저장 LINE_SEG cs/sw(wrap 배제 인코딩)를 존중할지 판정하는
    /// 셀-범위 신호 — layout_horizontal_cell_paragraphs 가 설정/복원한다.
    cell_has_square_float: std::cell::Cell<bool>,
    /// [#6175] 현재 구역의 용지/쪽 기준 어울림 개체 흐름 증거 — 본문 저장 행 admission의
    /// 외부 증거. 조판(TypesetEngine)과 같은 값을 써야 측정·페인트가 갈리지 않는다.
    body_float_carve_evidence: std::cell::RefCell<Vec<super::float_placement::FloatCarveEvidence>>,
    /// 총 쪽수 (머리말/꼬리말 필드 치환용)
    total_pages: std::cell::Cell<Option<u32>>,
    /// 현재 페이지 번호 (바탕쪽 글상자 쪽번호 치환용)
    current_page_number: std::cell::Cell<u32>,
    /// [Task #2102] 현재 렌더 중인 페이지가 소속 구역의 첫 쪽인지 여부.
    /// 쪽 배경의 **이미지 채우기**는 구역 첫 쪽에만 적용한다(한컴 실측 정합).
    /// 색/그라데이션 채우기·쪽 테두리선은 이 값과 무관하게 현행 유지.
    /// 기본값 true(=억제 없음)로 두어 렌더 경로 밖(테스트 등)의 기존 동작을 보존한다.
    current_page_is_section_first: std::cell::Cell<bool>,
    /// [#5717] 구역정의 "첫 쪽에만 테두리/배경 표시" (HWP5 flags bit 8/9,
    /// HWPX visibility SHOW_FIRST). (border, fill) 순. 기본 (false, false) =
    /// 제한 없음 — 전 쪽 적용(한글 실측: 156494214 테두리 3/3쪽).
    page_border_fill_first_page_only: std::cell::Cell<(bool, bool)>,
    /// 파일 이름 (머리말/꼬리말 필드 치환용)
    file_name: std::cell::RefCell<String>,
    /// 문단 테두리/배경 범위 수집
    /// (border_fill_id, x, y_start, width, y_end, top_inset, bottom_inset,
    ///  is_partial_start, is_partial_end, para_index)
    /// is_partial_start: 다른 컬럼/페이지에서 이어진 부분 (top edge 미렌더링)
    /// is_partial_end: 다음 컬럼/페이지로 이어지는 부분 (bottom edge 미렌더링)
    /// para_index: 본 range 가 속한 paragraph 인덱스 (Task #468: cross-column 박스 연속 검출용)
    para_border_ranges: std::cell::RefCell<
        Vec<(
            u16,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            bool,
            bool,
            usize,
            Vec<fill_background::ParagraphFillBand>,
        )>,
    >,
    /// 현재 단의 본문 글줄이 소비한 앞 간격·뒤 간격·마지막 줄간격. 항목 배정과 구분한다.
    paragraph_spacing_consumed:
        std::cell::RefCell<std::collections::HashMap<(usize, usize), (bool, bool, bool)>>,
    /// 셀 문단 큐가 본문/부모 셀과 분리된 범위 안인지 여부.
    collect_cell_para_borders: std::cell::Cell<bool>,
    /// [#10460] 지금 배치하는 표 칸의 상대 크기 기준. 칸 밖(본문·글상자)에서는 `None`.
    cell_object_size_frame: std::cell::Cell<Option<CellObjectSizeFrame>>,
    /// 문단 외곽선 box geometry override (Task #463): wrap=Square 호스트 문단의
    /// 텍스트는 좁은 wrap_area 에서 layout 되지만, 외곽선은 원래 col_area 의
    /// 전체 너비로 그려야 PDF 와 일치한다 (인라인 floating 표를 박스가 둘러쌈).
    /// `layout_wrap_around_paras` 가 호출 직전에 Some(원래 col_area.x, col_area.width)
    /// 로 설정하고, 호출 직후 None 으로 복원한다.
    border_box_override: std::cell::Cell<Option<(f64, f64)>>,
    /// 레이아웃 검증 결과: 경계 초과 목록
    layout_overflows: std::cell::RefCell<Vec<LayoutOverflow>>,
    /// [#4515] 레이아웃 검증 결과: 최상위 표 y 겹침 목록
    layout_table_overlaps: std::cell::RefCell<Vec<LayoutTableOverlap>>,
    /// [Task #1046 Stage 3 Class B/C/D] 직전 렌더한 항목(표/문단)의 실제 콘텐츠 하단(y).
    /// 표 뒤/문단 끝에 더해지는 trailing 간격(줄간격/spacing_after/outer_margin)이
    /// 포함된 y_offset 과 달리, 콘텐츠(표 행/마지막 텍스트 줄)가 실제로 점유한 마지막
    /// y 다. overflow 검출이 페이지 바닥의 후행 간격을 콘텐츠 초과로 오판하지 않도록
    /// 이 값으로 비교한다(페이지네이터의 trailing_ls 정책 #359/#404 와 정합). 항목
    /// 디스패치마다 NaN 으로 리셋되고 표/문단 렌더에서만 설정된다.
    last_item_content_bottom: std::cell::Cell<f64>,
    /// 실제 마지막 흐름 줄 상자의 끝. 빈 줄의 점유와 가시 콘텐츠를 구분한다.
    last_item_flow_line_bottom: std::cell::Cell<f64>,
    /// 직전 항목의 마지막 미주 줄이 공백 텍스트 + 수식만 가진 tail line-box 인지 여부.
    /// 이런 줄은 실제 ink보다 line box가 훨씬 커져 item overflow 로그만 남을 수 있다.
    last_item_endnote_equation_tail_line_box: std::cell::Cell<bool>,
    /// [#7418] 바로 앞 항목이 표 host 문단의 첫 줄부터 그린 글 조각이었으면
    /// (문단 번호, 문단 상단 y, 그 글의 내용 바닥).
    /// 같은 문단의 문단 기준 자리차지 표는 host 글과 겹칠 수 없을 뿐, 그 줄의 **줄간격**
    /// 띠에는 놓일 수 있다 — push-down 바닥을 흐름 y 가 아니라 이 값으로 잡는다.
    host_text_content_bottom: std::cell::Cell<Option<(usize, f64, f64)>>,
    /// 저장 사다리에서 실제 예약한 비가시 float 호스트의 줄 끝(문단 번호, y).
    stored_textless_host_end: std::cell::Cell<Option<(usize, f64)>>,
    /// [#7418] 지금 배치하는 표의 push-down 바닥(`host_text_content_bottom` 에서 온 값).
    pub(crate) table_push_floor: std::cell::Cell<Option<f64>>,
    /// 빈 줄 감추기로 높이 0 처리된 문단 인덱스 집합
    hidden_empty_paras: std::cell::RefCell<std::collections::HashSet<usize>>,
    /// [Task #1755] 지연 이월 표의 host 텍스트 줄이 typeset 에서 이월 전 쪽에
    /// PartialParagraph 로 pre-emit 된 문단 집합 — 마지막 fragment 뒤 host 렌더 억제.
    pre_emitted_host_paras: std::cell::RefCell<std::collections::HashSet<usize>>,
    /// [#10555] 앞 쪽 host 글줄 상자가 그 쪽 안에서 닫혀 넘어온 표의 문단 오프셋을 쓴 문단.
    pub(crate) offset_spent_hosts: std::cell::RefCell<std::collections::HashSet<usize>>,
    /// [#2015] pre-emit 한 host 텍스트 높이(px) — vert_offset 이중계상 보정용.
    pre_emitted_host_heights: std::cell::RefCell<std::collections::HashMap<usize, f64>>,
    /// [#7418] 같은 host 글의 내용 높이(마지막 줄간격 제외) — typeset 과 같은 값.
    pub(crate) pre_emitted_host_content_heights:
        std::cell::RefCell<std::collections::HashMap<usize, f64>>,
    /// [#5854] 현재 구역의 저장 LINE_SEG 사다리가 통짜 합성값인지 — 단 진입 시 set.
    /// 참이면 줄 metrics 를 저장값이 아니라 글꼴·문단 스타일에서 다시 뽑고,
    /// `vertical_pos` 앵커 스냅을 끈다 (조판 경로와 같은 규칙).
    uniform_filler_ladder: std::cell::Cell<bool>,
    /// 렌더용 가상 미주 문단 시작 인덱스
    endnote_para_base: std::cell::Cell<usize>,
    /// 가상 미주 문단별 원본 위치
    endnote_para_sources: std::cell::RefCell<Vec<EndnoteParaSource>>,
    /// [#7665] 미주의 첫 문단(번호 장식을 받는 문단, 조판 `ep_idx == 0`)인 렌더 문단 번호.
    /// 새 문항 제목 판정의 소유 경계 — `set_endnote_para_sources` 에서 한 번 만든다.
    endnote_note_first_paras: std::cell::RefCell<std::sync::Arc<std::collections::HashSet<usize>>>,
    endnote_tail_leading_hu:
        std::cell::RefCell<std::sync::Arc<std::collections::HashMap<usize, i32>>>,
    /// [Task #1246] 현재 섹션 미주의 between-notes 마진(HWPUNIT, 0=미적용). HeightCursor 가 미주
    /// 사이 min-gap 보정(gap 부족 시 끌어올림)에 사용한다. 섹션 렌더 셋업마다 갱신.
    endnote_between_notes_hu: std::cell::Cell<i32>,
    /// [#7470] 지금 배치 중인 단이 미주 흐름인가. 미주는 별도 조판 경로라 본문 전용 흐름 규칙
    /// (빈 host 줄의 그림 띠 흡수)을 배치에만 적용하지 않도록 가른다.
    column_is_endnote_flow: std::cell::Cell<bool>,
    /// 현재 섹션 미주의 정규화된 "구분선 위" 마진(HWPUNIT).
    endnote_separator_above_hu: std::cell::Cell<i32>,
    /// 현재 섹션 미주의 정규화된 "구분선 아래" 마진(HWPUNIT).
    endnote_separator_below_hu: std::cell::Cell<i32>,
    /// 현재 활성 필드 위치 — 안내문 렌더링 스킵용
    /// (section_idx, 본문 부모 para_idx, control_idx, cell_path)
    /// cell_path: 셀 내 필드일 경우 Some(Vec<(ctrl, cell, para)>)
    active_field:
        std::cell::RefCell<Option<(usize, usize, usize, Option<Vec<(usize, usize, usize)>>)>>,
    /// 조판부호 표시 여부
    show_control_codes: std::cell::Cell<bool>,
    show_editor_visuals: std::cell::Cell<bool>,
    /// 현재 페이지 용지 너비 (표 HorzRelTo::Paper 위치 계산용)
    current_paper_width: std::cell::Cell<f64>,
    /// 현재 용지 기준 개체 프레임의 원점. 양쪽 바탕쪽은 맞쪽 이동량을 공유한다.
    current_paper_origin_x: std::cell::Cell<f64>,
    /// 현재 페이지 본문 영역 (표 HorzRelTo::Page / VertRelTo::Page 위치 계산용)
    /// (x, y, width, height). 미설정 시 (0, 0, 0, 0) — 호출부에서 col_area로 폴백.
    current_body_area: std::cell::Cell<(f64, f64, f64, f64)>,
    /// [#8688] 현재 쪽 각주 영역의 (왼쪽 x, 오른쪽 x, 위 y). 쪽 나누기가 각주를 뺀 높이로
    /// 조각을 자르므로, 조각 상자를 쪽 아래로 고정하는 그리기도 같은 아래 끝을 쓴다.
    /// 전체 쪽 빌드의 본문 단 배치 동안에만 채우며 그 밖(프로브·조판)에서는 비어 있다.
    current_footnote_area_tops: std::cell::RefCell<Vec<(f64, f64, f64)>>,
    /// 셀 제한을 해제한 NO_LS 자식이 참조하는 외부 호스트 문단 원점.
    reflow_block_host_anchor: std::cell::Cell<Option<(f64, f64)>>,
    /// 현재 페이지의 물리 높이 (px).
    ///
    /// [#3637] 셀 안 넘침 진단의 기준선이다. 본문 하단이 아니라 **쪽 하단**이어야 한다 —
    /// 본문 하단과 쪽 하단 사이(아래 여백·꼬리말 영역)에 그려진 글자는 실제로 보이므로
    /// 결함이 아니다. 본문 하단으로 재면 그 구간이 통째로 오탐이 된다.
    current_page_height: std::cell::Cell<f64>,
    /// [#3668] `LAYOUT_OVERFLOW_CELL` 발생 줄 수 누적. 셀 안 줄의 윗변이 쪽 하단 밖
    /// = 그 줄 확정 소실. stderr 진단과 같은 조건에서만 증가하며,
    /// `take_overflow_cell_lines` 로 읽으면서 리셋한다.
    overflow_cell_lines: std::cell::Cell<u32>,
    /// HWP3-origin HWP5 변환본 여부.
    /// [#2403] 소스분기 질의 표면 — set_layout_profile 로 배선 (종전 hwp3_variant/
    /// hwpx_source Cell 2개 통합).
    profile: std::cell::Cell<crate::model::provenance::LayoutCompatibilityProfile>,
    /// HWP3 원본 및 HWP3-origin HWP5 변환본의 본문 흐름 spacing_before 보정 여부.
    use_hwp3_origin_flow_spacing_before: std::cell::Cell<bool>,
    /// [#2308] Source IR로부터 재생성되는 render-only width/TAC projection.
    /// 논리 path가 권위 key이고 이 엔진은 hot-path pointer index만 조회한다.
    render_normalization: std::cell::RefCell<
        std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    >,
    /// [Task #1728 v2] RowBreak 셀-내 continuation 조각의 첫 가시 문단에서만 set.
    /// 이 문단은 셀-상단(is_column_top)이고 셀-상대 인덱스>0 이지만, 한컴은 앞 간격
    /// (spacing_before)을 유지하므로 column-top 트림을 우회해 전량 적용한다.
    keep_continuation_column_top_spacing_before: std::cell::Cell<bool>,
    /// [#7282] 이 쪽에서 둘 이상의 단에 걸친 비-TAC 자리차지 개체들의 저장 틀 높이(HU,
    /// 높이 + 바깥 위·아래 여백). 한/글은 이 틀이 지나가는 모든 단의 줄을 틀 아래로 밀어
    /// 저장한다. 앵커가 다른 단에 있어도 문단 안 줄 사이의 저장 vpos 점프가 이 높이와
    /// 같으면 그 문단의 줄을 저장 vpos 로 놓는다.
    page_spanning_float_frames: std::cell::RefCell<shape_layout::PageSpanningFloatFrames>,
    /// [#5601] 셀 저장-앵커 스냅이 `para_y = anchored − spacing_before` 로 준비한
    /// 문단에서만 set. 스냅 계약은 composed 가 spacing_before 를 재가산하는 것인데,
    /// Center/Bottom 셀의 column-top 문단은 suppress 플래그가 그 재가산까지 막아
    /// 앞 간격이 통째로 유실된다(00451 제목 −26px). 이 토글이 켜진 문단은
    /// column-top 트림을 우회해 전량 재가산하고, 읽는 즉시 clear 된다.
    reapply_snap_anchored_spacing_before: std::cell::Cell<bool>,
    /// The first stored HWP5 body line may retain its saved top spacing after
    /// frame recomposition when it introduces a visible paragraph-float table.
    /// Set for one column item only; other page-top paragraphs keep their
    /// existing trim contract.
    page_top_float_caption_spacing_para: std::cell::Cell<Option<usize>>,
    /// 새 축으로 이어지는 첫 저장 본문의 확정 간격. 실제 owner가 한 번 소비한다.
    page_top_axis_restart_spacing: std::cell::Cell<Option<(usize, ParagraphVerticalSpacing)>>,
    /// 측정/원본 사다리가 확인한 현재 문단의 앞 간격을 한 번 소비한다.
    /// 현재 항목만 소유하며 다른 문단의 트림 계약은 유지한다.
    confirmed_paragraph_spacing: std::cell::Cell<Option<(usize, f64)>>,
    /// [#6267] 지금 배치하는 자리차지(TopAndBottom) 표의 호스트 문단이 **이미 그린
    /// 본문 텍스트를 가지고 있는지**. body_bottom 클램프 해제(#5699 J3)의 판별자다 —
    /// 하단 고정 틀(#1658/#1858)은 빈 host 라 클램프가 흐름을 넘어도 겹칠 텍스트가
    /// 없지만, 글이 있는 host 는 클램프가 곧 겹침이다.
    para_float_host_has_text: std::cell::Cell<bool>,
    /// [#8735] 지금 배치하는 문단 기준 자리차지 표의 host 가 공백 글자만 가진 문단이다.
    /// 이 표의 바깥 상자 원점은 문단 상단이고, 보이는 표 위끝은 그 아래 바깥 위 여백이다.
    para_float_host_is_whitespace: std::cell::Cell<bool>,
    /// 지금 배치하는 표의 host 문단 앞 간격(HWPUNIT). 저장 첫 줄은 문단 윗변에서 이만큼 아래라,
    /// 저장 줄로 문단 윗변을 다시 잡을 때 뺀다.
    para_float_host_spacing_before_hu: std::cell::Cell<i32>,
    /// [#8735] 공백 host 표 뒤에 이어지는 그 host 의 밀린 줄. 저장 사다리는 이 줄을
    /// 「표 아래끝 + 바깥 아래 여백」에 두므로 문단 앞 간격을 다시 더하지 않는다.
    whitespace_float_host_line_owner: std::cell::Cell<Option<usize>>,
    /// [#8735] 공백 host 에 함께 앵커한 자리차지 표들의 바깥 상자
    /// (host 문단, 문단 상단, 왼쪽, 오른쪽, 바깥 아래 끝). 가로로 겹치는 앞 표만 다음 표를 민다.
    whitespace_host_frames: std::cell::RefCell<Vec<(usize, f64, f64, f64, f64)>>,
    /// [#8735] 지금 배치하는 공백 host 표의 (문단 상단, 왼쪽, 오른쪽, 표 앞 흐름 y).
    whitespace_host_pending_frame: std::cell::Cell<Option<(f64, f64, f64, f64)>>,
    /// [#7063] 이 아이템의 (**저장-vpos 스냅 이전 흐름 커서**, **직전 아이템 내용
    /// 바닥**). 글자 없는 자리차지 표 host 는 스냅이 `spacing_before` 를 사전 차감한
    /// 자리에 그대로 앉는데(#7203 — 조판할 글줄이 없어 재가산 경로를 안 탄다), 저장
    /// 사다리 증인이 없으면 그 값이 곧 표 윗변이 되어 앞 줄 상자를 문다. 파고들기
    /// 판정과 한/글 정본의 기준점(흐름 커서)을 그 갈래에만 넘긴다.
    item_flow_snap_context: std::cell::Cell<Option<(f64, f64)>>,
    /// HWPX `Preview/PrvImage.png` 원본. HMapsi OLE처럼 일반 preview stream이 없는
    /// legacy 객체의 제한적 첫 페이지 fallback에 사용한다.
    hwpx_page_preview: std::cell::RefCell<Option<PagePreviewImage>>,
    /// [Task #1949] 셀 콘텐츠 유닛(cell_units) 메모이제이션. 거대 셀(수천 문단·중첩표)이
    /// RowBreak 로 여러 페이지에 걸칠 때, 각 페이지의 컷 판정이 같은 셀의 units 를
    /// 반복 재계산해 O(pages×cell) 로 폭증한다. cell_units 는 (cell,table,styles)의 순수
    /// 함수이고 셀 폭·콘텐츠는 렌더 중 불변이므로 셀 포인터를 키로 캐시한다. 문서
    /// 재조판(paginate) 경계에서 clear 하여 다른 IR 의 포인터 재사용을 방지한다.
    /// `Rc` 가 아니라 `Arc` 인 이유: `LayoutEngine` 은 `DocumentCore` 의 필드이고
    /// `DocumentCore` 는 `Send` 여야 한다(native 소비자가 스레드 경계 너머로 소유).
    /// [#3386] 선언 행높이 신뢰를 켤지. 조각 렌더 경로에서만 잠시 끈다.
    declared_trust_allowed: std::cell::Cell<bool>,
    /// A cursor probe may fill units before a page has set up its layout.
    /// Never carry mixed page or compatibility contexts across a pagination.
    cell_context_changed: std::cell::Cell<bool>,
    cell_units_cache: std::cell::RefCell<
        std::collections::HashMap<usize, std::sync::Arc<Vec<table_layout::CellUnit>>>,
    >,
    /// Actual row origins supplied by measurement, before fragment overrides.
    /// Saved cell frames use these origins rather than raw row minima.
    stored_frame_row_plans: std::cell::RefCell<std::collections::HashMap<usize, Vec<f64>>>,
    /// [Issue #2063] 표 단위 불변량 `has_visible_text_with_nested_table` 를 표 포인터로
    /// 캐시한다. 이 값은 (측정 대상 셀과 무관한) 표 전체 스캔 결과인데 셀별
    /// `cell_units_uncached` 안에서 계산되어 52,694 셀 표에서 O(셀²)(≈28억) 로 폭증했다.
    /// `cell_units_cache` 와 동일 조판 경계에서 clear 한다.
    table_nested_text_flag_cache: std::cell::RefCell<std::collections::HashMap<usize, bool>>,
    /// 중첩 표 본체 높이 — (표 주소, 스타일 주소) 키. `cell_units_cache` 와 같은 경계에서
    /// 비우고, 셀 편집 무효화 때는 통째로 비운다.
    nested_table_body_height_cache:
        std::cell::RefCell<std::collections::HashMap<(usize, usize), f64>>,
    /// 표를 빌린 범위에서 측정 원장 없이 푼 행 높이. 분할 컷 후보마다 같은 중첩
    /// 표를 다시 풀지 않는다. `cell_units_cache` 와 같은 경계에서 범위를 잊는다.
    table_row_heights: table_row_heights::TableRowHeightScopes,
    table_row_index_cache: table_rows::TableRowIndexCache,
    /// 셀 안에 든 표(중첩 표)의 포인터. 저장 쪽 되감김 줄간격 트림은 쪽 프레임을 소유하는
    /// 바깥 표에만 쓴다. `cell_units_cache` 와 동일 조판 경계에서 clear 한다.
    nested_table_ptrs: std::cell::RefCell<std::collections::HashSet<usize>>,
    /// [#4149] 셀 커서 fast path 프로브 차단 스캔(개요/번호 문단·AutoNumber 컨트롤
    /// 보유 여부)의 표 포인터 키 메모 — 거대 표 서브트리 재스캔 방지.
    /// `cell_units_cache` 와 동일 조판 경계에서 clear 한다.
    cursor_probe_block_cache: std::cell::RefCell<std::collections::HashMap<usize, bool>>,
    /// [#4149] Derived verdict keyed by source paragraph identity and actual
    /// cell width. This lives for the layout session and is cleared at the same
    /// source/style invalidation boundary as the other pointer-keyed caches.
    single_line_overflow_cache: super::composer::SingleLineOverflowCache,
    section_tab_key: std::cell::Cell<u64>,
    /// Issue #2214 test-only: cache miss가 실제 table-wide scan으로 이어진 횟수.
    #[cfg(test)]
    table_nested_text_flag_scan_count: std::cell::Cell<usize>,
}

mod anchor_box_flow;
mod anchored_cell_paint;
mod border_geometry;
mod border_rendering;
mod column_resume;
fn stored_blank_column_separator_bottom(
    items: &[crate::renderer::pagination::PageItem],
    paragraphs: &[Paragraph],
    col_area: &LayoutRect,
    dpi: f64,
) -> Option<f64> {
    use crate::renderer::pagination::PageItem;
    let mut previous = None;
    let mut bottom = 0_i32;
    for item in items {
        let PageItem::FullParagraph { para_index } = item else {
            return None;
        };
        let para = paragraphs.get(*para_index)?;
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        if !para.text.trim().is_empty()
            || !para.controls.is_empty()
            || para.stored_text_partition_is_dirty()
            || line.line_height <= 0
            || line.line_spacing < 0
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        {
            return None;
        }
        let source_y = para
            .source_line_seg_vertical_pos
            .as_deref()
            .and_then(|rows| rows.first())
            .copied()
            .unwrap_or(line.vertical_pos);
        if let Some((prior_y, advance)) = previous {
            if source_y < prior_y || (source_y != prior_y && source_y != advance) {
                return None;
            }
        } else if source_y != 0 {
            return None;
        }
        bottom = bottom.max(source_y.checked_add(line.line_height)?);
        previous = Some((
            source_y,
            source_y
                .checked_add(line.line_height)?
                .checked_add(line.line_spacing)?,
        ));
    }
    let bottom = col_area.y + hwpunit_to_px(bottom, dpi);
    // Only a full physical column provides the evidence required for extending
    // the separator beyond the rendered blank runs.
    (previous.is_some() && bottom >= col_area.y + col_area.height - 0.5)
        .then_some(col_area.y + col_area.height)
}

mod column_separators;
mod fill_background;
mod fixed_textbox_flow;
mod floating_equation;
mod footnote_frames;
mod footnote_marker_geometry;
mod header_footer_layout;
mod hidden_paragraph_marker;
mod nested_table_origin;
mod note_reference;
pub(crate) use note_reference::note_reference_advance;
mod note_separator;
pub(crate) mod numbering_flow;
mod paragraph_border;
mod paragraph_layout;
mod picture_border;
mod picture_footnote;
mod shape_layout;
mod stored_shape_host;
mod stored_tac_frame;
mod table_cell_content;
mod table_grid_width;
mod table_host_flow;
mod table_inline_picture_origin;
pub(crate) mod table_layout;
mod table_paragraph_cut;
pub(crate) use table_host_flow::stored_unconsumed_rowbreak_host_advance_hu;
mod kopub_symbol_metrics;
mod leader_tab;
mod paragraph_frame_widths;
mod square_host_flow;
mod table_break_border;
mod table_partial;
mod table_row_heights;
mod table_rows;
mod terminal_tracking;
mod text_measurement;
mod utils;

pub(crate) use super::composer::shape_caption_for_layout;
pub(crate) use paragraph_layout::ensure_min_baseline;
pub(crate) use paragraph_layout::leading_endnote_prefix_geometry;
pub(crate) use paragraph_layout::{assign_numbering_markers, list_marker_geometry};
pub(crate) use shape_layout::{
    normalized_multiline_inline_textbox_host_with_storage,
    normalized_single_line_inline_textbox_host,
    normalized_single_line_inline_textbox_host_with_storage,
};
pub(crate) use table_layout::border_style_has_diagonal;
pub(crate) use table_layout::CellSquareStackTextFloor;
pub(crate) use table_layout::SavedZeroOriginWitness;
pub(crate) use table_partial::cell_crosses_fragment_end;
pub(crate) use utils::extract_picture_transform;
// [#4149] 셀 커서 fast path 프로브 (document_core::queries::cursor_rect 전용)
pub(crate) use table_partial::{PartialTableCellProbe, ProbeCutPlan};
pub(crate) use terminal_tracking::glyph_letter_spacing_advance;
#[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
pub(crate) use text_measurement::borrowed_clusters;
pub(crate) use text_measurement::{
    char_width_decision, char_width_decisions_without_advances, compute_char_positions,
    compute_glyph_fit_positions, estimate_text_width, estimate_text_width_exact,
    estimate_text_width_unrounded, estimate_text_width_unrounded_with_storage,
    extract_tab_leaders_with_extended, find_next_tab_stop, hancom2024_resupplies_glyph,
    hancom_regenerated_space_width, has_hft_bold_tracking, is_cjk_char, is_halfwidth_cjk_quote,
    is_hancom2024_hcr_supplied_glyph, is_hancom_print_glyph_zero, is_ideographic_variation_pair,
    is_ideographic_variation_selector, is_orphan_ideographic_variation_selector,
    kopub_declared_space_em, kopub_space_advance_em, line_break_text_width,
    resolved_letter_spacing, resolved_to_text_style, split_into_clusters,
    trace_char_width_decisions, try_resolved_to_text_style, verified_source_projection_face,
    verified_source_projection_text, verified_source_projection_text_with_fallback,
    CharWidthDecision,
};
// [#6060] forces_halfwidth_cjk_quote 는 통합 테스트
// (tests/cases/issue_6060_cjk_quote_paint_measure_parity.rs) 에서 측정-페인트 정합을
// 직접 검증한다 — pub 노출.
pub use text_measurement::forces_halfwidth_cjk_quote;
pub use text_measurement::forces_halfwidth_punct_paint;
pub use text_measurement::{EmbeddedTextMeasurer, TextMeasurer};
// [Task #826] map_pua_bullet_char 는 통합 테스트 (tests/issue_826.rs) 에서 직접 검증
// (PUA substitution 매핑 정합) — pub 노출.
pub(crate) use border_geometry::page_border_rect;
pub(crate) use border_rendering::{border_width_to_px, create_border_line_nodes};
pub use paragraph_layout::map_pua_bullet_char;
// para_relative_float_table_lead 는 통합 테스트(tests/issue_6697_square_float_lead.rs)
// 에서 어울림 wrap 리드 계약을 직접 검증한다.
pub use table_layout::para_relative_float_table_lead;
pub(crate) use utils::{
    default_outline_numbering, drawing_to_line_style, drawing_to_shape_style,
    expand_numbering_format, find_bin_data, find_bin_data_bytes, find_bin_data_index,
    format_page_number, layout_rect_to_bbox, picture_display_size_hu, picture_flow_frame_size_hu,
    resolve_numbering_id,
};

#[cfg(test)]
mod integration_tests;
#[cfg(test)]
mod tests;

include!("layout/shape_item.inc.rs");
include!("layout/tac_picture_item.inc.rs");

impl LayoutEngine {
    /// [#10460] 표 칸의 선언 크기와 실제 안 여백으로 칸 안 개체의 상대 크기 기준을 세운다.
    pub(crate) fn enter_cell_object_size_frame(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
    ) -> CellObjectSizeFrameGuard<'_> {
        let (pad_left, pad_right, pad_top, pad_bottom) = self.resolve_cell_padding(cell, table);
        let paper_width = hwpunit_to_px(cell.width as i32, self.dpi);
        let paper_height = hwpunit_to_px(cell.height as i32, self.dpi);
        let frame = CellObjectSizeFrame {
            paper_width,
            paper_height,
            page_width: (paper_width - pad_left - pad_right).max(0.0),
            page_height: (paper_height - pad_top - pad_bottom).max(0.0),
        };
        CellObjectSizeFrameGuard {
            slot: &self.cell_object_size_frame,
            previous: self.cell_object_size_frame.replace(Some(frame)),
        }
    }

    pub fn new(dpi: f64) -> Self {
        Self {
            dpi,
            exact_font_sources: crate::renderer::kerning::ExactFontSourceRegistry::default(),
            horizontal_shaping_instance_requests:
                crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistry::default(
                ),
            auto_counter: std::cell::RefCell::new(AutoNumberCounter::new()),
            numbering_state: std::cell::RefCell::new(NumberingState::default()),
            show_transparent_borders: std::cell::Cell::new(false),
            clip_enabled: std::cell::Cell::new(true),
            hidden_header_footer: std::cell::RefCell::new(std::collections::HashSet::new()),
            cell_has_square_float: std::cell::Cell::new(false),
            body_float_carve_evidence: std::cell::RefCell::new(Vec::new()),
            section_column_spacing_hu: std::cell::Cell::new(None),
            total_pages: std::cell::Cell::new(Some(0)),
            current_page_number: std::cell::Cell::new(0),
            current_page_is_section_first: std::cell::Cell::new(true),
            page_border_fill_first_page_only: std::cell::Cell::new((false, false)),
            file_name: std::cell::RefCell::new(String::new()),
            para_border_ranges: std::cell::RefCell::new(Vec::new()),
            paragraph_spacing_consumed: std::cell::RefCell::new(std::collections::HashMap::new()),
            collect_cell_para_borders: std::cell::Cell::new(false),
            cell_object_size_frame: std::cell::Cell::new(None),
            border_box_override: std::cell::Cell::new(None),
            layout_overflows: std::cell::RefCell::new(Vec::new()),
            layout_table_overlaps: std::cell::RefCell::new(Vec::new()),
            last_item_content_bottom: std::cell::Cell::new(f64::NAN),
            last_item_flow_line_bottom: std::cell::Cell::new(f64::NAN),
            last_item_endnote_equation_tail_line_box: std::cell::Cell::new(false),
            host_text_content_bottom: std::cell::Cell::new(None),
            stored_textless_host_end: std::cell::Cell::new(None),
            table_push_floor: std::cell::Cell::new(None),
            hidden_empty_paras: std::cell::RefCell::new(std::collections::HashSet::new()),
            pre_emitted_host_paras: std::cell::RefCell::new(std::collections::HashSet::new()),
            offset_spent_hosts: std::cell::RefCell::new(std::collections::HashSet::new()),
            pre_emitted_host_heights: std::cell::RefCell::new(std::collections::HashMap::new()),
            pre_emitted_host_content_heights: std::cell::RefCell::new(
                std::collections::HashMap::new(),
            ),
            uniform_filler_ladder: std::cell::Cell::new(false),
            endnote_para_base: std::cell::Cell::new(usize::MAX),
            endnote_para_sources: std::cell::RefCell::new(Vec::new()),
            endnote_note_first_paras: Default::default(),
            endnote_tail_leading_hu: Default::default(),
            endnote_between_notes_hu: std::cell::Cell::new(0),
            column_is_endnote_flow: std::cell::Cell::new(false),
            endnote_separator_above_hu: std::cell::Cell::new(0),
            endnote_separator_below_hu: std::cell::Cell::new(0),
            active_field: std::cell::RefCell::new(None),
            show_control_codes: std::cell::Cell::new(false),
            show_editor_visuals: std::cell::Cell::new(true),
            current_paper_width: std::cell::Cell::new(0.0),
            current_paper_origin_x: std::cell::Cell::new(0.0),
            current_body_area: std::cell::Cell::new((0.0, 0.0, 0.0, 0.0)),
            current_footnote_area_tops: std::cell::RefCell::new(Vec::new()),
            reflow_block_host_anchor: std::cell::Cell::new(None),
            current_page_height: std::cell::Cell::new(0.0),
            overflow_cell_lines: std::cell::Cell::new(0),
            profile: std::cell::Cell::new(Default::default()),
            use_hwp3_origin_flow_spacing_before: std::cell::Cell::new(false),
            render_normalization: std::cell::RefCell::new(std::sync::Arc::new(
                crate::renderer::render_normalization::RenderNormalizationOverlay::default(),
            )),
            keep_continuation_column_top_spacing_before: std::cell::Cell::new(false),
            page_spanning_float_frames: std::cell::RefCell::new(Default::default()),
            reapply_snap_anchored_spacing_before: std::cell::Cell::new(false),
            page_top_float_caption_spacing_para: std::cell::Cell::new(None),
            page_top_axis_restart_spacing: std::cell::Cell::new(None),
            confirmed_paragraph_spacing: std::cell::Cell::new(None),
            para_float_host_has_text: std::cell::Cell::new(false),
            para_float_host_is_whitespace: std::cell::Cell::new(false),
            para_float_host_spacing_before_hu: std::cell::Cell::new(0),
            whitespace_float_host_line_owner: std::cell::Cell::new(None),
            whitespace_host_frames: std::cell::RefCell::new(Vec::new()),
            whitespace_host_pending_frame: std::cell::Cell::new(None),
            item_flow_snap_context: std::cell::Cell::new(None),
            hwpx_page_preview: std::cell::RefCell::new(None),
            declared_trust_allowed: std::cell::Cell::new(true),
            cell_context_changed: std::cell::Cell::new(false),
            cell_units_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            nested_table_ptrs: std::cell::RefCell::new(std::collections::HashSet::new()),
            stored_frame_row_plans: std::cell::RefCell::new(std::collections::HashMap::new()),
            table_nested_text_flag_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            nested_table_body_height_cache: std::cell::RefCell::new(
                std::collections::HashMap::new(),
            ),
            table_row_heights: Default::default(),
            table_row_index_cache: Default::default(),
            cursor_probe_block_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            single_line_overflow_cache: Default::default(),
            section_tab_key: Default::default(),
            #[cfg(test)]
            table_nested_text_flag_scan_count: std::cell::Cell::new(0),
        }
    }

    /// [Task #1949] 셀 단위 레이아웃 캐시를 비운다. 문서 재조판 등 IR 이 바뀌는
    /// 경계에서 호출해 포인터 키 재사용으로 인한 오재사용을 방지한다.
    pub fn clear_layout_caches(&self) {
        self.cell_context_changed.set(false);
        self.cell_units_cache.borrow_mut().clear();
        self.nested_table_ptrs.borrow_mut().clear();
        self.stored_frame_row_plans.borrow_mut().clear();
        self.table_nested_text_flag_cache.borrow_mut().clear();
        self.nested_table_body_height_cache.borrow_mut().clear();
        self.table_row_heights.clear();
        self.table_row_index_cache.clear();
        self.cursor_probe_block_cache.borrow_mut().clear();
        self.single_line_overflow_cache.clear();
    }

    /// 주소 키 메모와 상태가 쥔 키 가운데 현재 출처가 소유하지 않은 주소의 수.
    ///
    /// 복제한 칸·문단·표는 쓰고 나면 해제되어 같은 주소를 다른 복제본이 받는다.
    /// 그런 주소가 키로 남으면 다른 개체의 값이 읽히므로 이 수는 늘 0이어야 한다.
    pub fn memo_keys_outside_source(&self) -> usize {
        let source = self.render_normalization.borrow();
        let outside = |address: &usize| !source.owns_source_address(*address);
        self.cell_units_cache
            .borrow()
            .keys()
            .filter(|key| outside(key))
            .count()
            + self
                .table_nested_text_flag_cache
                .borrow()
                .keys()
                .filter(|key| outside(key))
                .count()
            + self
                .nested_table_body_height_cache
                .borrow()
                .keys()
                .filter(|key| outside(&key.0))
                .count()
            + self
                .cursor_probe_block_cache
                .borrow()
                .keys()
                .filter(|key| outside(key))
                .count()
            + self
                .nested_table_ptrs
                .borrow()
                .iter()
                .filter(|key| outside(key))
                .count()
            + self
                .stored_frame_row_plans
                .borrow()
                .keys()
                .filter(|key| outside(key))
                .count()
            + self.single_line_overflow_cache.keys_outside_source()
    }

    pub(crate) fn can_retain_cell_units(
        &self,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        mut body_heights: impl Iterator<Item = f64>,
    ) -> bool {
        let height = self.current_body_area.get().3;
        !self.cell_context_changed.get()
            && !self.cell_units_cache.borrow().is_empty()
            && self.profile.get() == profile
            && height > 0.0
            && body_heights.all(|h| h == height)
    }

    /// Reuse only the units of live, top-level body cells. The owner predicate
    /// and direct nested-table marks are filled alongside the units on a miss.
    /// Row plans, temporary pointers and all other layout state are discarded.
    pub(crate) fn retain_stable_cell_units<'a>(
        &self,
        tables: impl Iterator<Item = &'a crate::model::table::Table>,
    ) {
        let mut prior = self.cell_units_cache.take();
        let flags = self.table_nested_text_flag_cache.take();
        let nested = self.nested_table_ptrs.take();
        self.clear_layout_caches();
        let mut units = self.cell_units_cache.borrow_mut();
        let mut stable_flags = self.table_nested_text_flag_cache.borrow_mut();
        let mut stable_nested = self.nested_table_ptrs.borrow_mut();
        for table in tables {
            if prior.is_empty() {
                break;
            }
            let owner = std::ptr::from_ref(table) as usize;
            let Some(&flag) = flags.get(&owner) else {
                continue;
            };
            for cell in &table.cells {
                let key = std::ptr::from_ref(cell) as usize;
                let Some(cached) = prior.remove(&key) else {
                    continue;
                };
                units.insert(key, cached);
                stable_flags.insert(owner, flag);
                if !nested.is_empty() {
                    for control in cell.paragraphs.iter().flat_map(|p| &p.controls) {
                        if let Control::Table(inner) = control {
                            let key = std::ptr::from_ref(inner.as_ref()) as usize;
                            if nested.contains(&key) {
                                stable_nested.insert(key);
                            }
                        }
                    }
                }
            }
        }
    }

    /// 반환한 guard가 표·스타일 borrow와 행 높이 원장을 함께 소유한다. 이 표와 그 셀
    /// 안의 표에 대한 측정 원장 없는 행 높이 질의는 guard가 사는 동안 한 번만 푼다.
    pub(crate) fn table_row_heights_scope<'a>(
        &self,
        table: &'a crate::model::table::Table,
        styles: &'a ResolvedStyleSet,
    ) -> table_row_heights::TableRowHeights<'a> {
        self.table_row_heights.scope(table, styles)
    }

    /// 반환한 guard가 표 borrow와 행 색인을 함께 소유한다.
    pub(crate) fn table_rows_scope<'a>(
        &self,
        table: &'a crate::model::table::Table,
    ) -> table_rows::TableRows<'a> {
        self.table_row_index_cache.scope(table)
    }

    pub(crate) fn cells_starting_on_row<'a>(
        &self,
        table: &'a crate::model::table::Table,
        row: usize,
    ) -> impl Iterator<Item = &'a crate::model::table::Cell> {
        let indices = self.table_row_index_cache.lookup(table).map_or_else(
            || {
                table
                    .cells
                    .iter()
                    .enumerate()
                    .filter(|(_, cell)| usize::from(cell.row) == row)
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>()
            },
            |rows| rows.starting(row).to_vec(),
        );
        indices.into_iter().map(move |index| &table.cells[index])
    }

    pub(crate) fn spanning_cells<'a>(
        &self,
        table: &'a crate::model::table::Table,
    ) -> impl Iterator<Item = &'a crate::model::table::Cell> {
        let indices = self.table_row_index_cache.lookup(table).map_or_else(
            || {
                table
                    .cells
                    .iter()
                    .enumerate()
                    .filter(|(_, cell)| cell.row_span > 1)
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>()
            },
            |rows| rows.spanning().to_vec(),
        );
        indices.into_iter().map(move |index| &table.cells[index])
    }

    fn indexed_row_cut_cell_order(
        &self,
        table: &crate::model::table::Table,
        row: usize,
    ) -> Vec<usize> {
        self.table_row_index_cache.lookup(table).map_or_else(
            || Self::row_cut_cell_order(table, row),
            |rows| rows.single_by_column(row).to_vec(),
        )
    }

    fn indexed_stored_plain_object_row_frame_heights(
        &self,
        table: &crate::model::table::Table,
    ) -> Option<std::sync::Arc<Vec<i32>>> {
        self.table_row_index_cache.lookup(table).map_or_else(
            || {
                crate::renderer::float_placement::stored_plain_object_row_frame_heights(table)
                    .map(std::sync::Arc::new)
            },
            |rows| rows.plain_object_row_frames(),
        )
    }

    pub(crate) fn indexed_stored_row_boxes_exceed_object_frame(
        &self,
        table: &crate::model::table::Table,
    ) -> bool {
        self.table_row_index_cache.lookup(table).map_or_else(
            || Self::stored_row_boxes_exceed_object_frame(table),
            |rows| rows.row_boxes_exceed_object_frame(),
        )
    }

    fn indexed_raw_row_heights(
        &self,
        table: &crate::model::table::Table,
    ) -> std::sync::Arc<Vec<crate::model::HwpUnit>> {
        self.table_row_index_cache.lookup(table).map_or_else(
            || std::sync::Arc::new(table.get_raw_row_heights()),
            |rows| rows.raw_heights(),
        )
    }

    fn indexed_rowspan_declared_overflow_shrink(
        &self,
        table: &crate::model::table::Table,
    ) -> std::sync::Arc<Vec<crate::model::HwpUnit>> {
        self.table_row_index_cache.lookup(table).map_or_else(
            || std::sync::Arc::new(table.rowspan_declared_overflow_shrink()),
            |rows| rows.declared_shrink(),
        )
    }

    pub(crate) fn register_exact_font_source(
        &mut self,
        slot: crate::renderer::kerning::ExactFontSlot,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<
        crate::renderer::kerning::ExactFontRegistryRegistration,
        crate::renderer::kerning::ExactFontRegistryError,
    > {
        self.exact_font_sources.register(
            slot,
            crate::renderer::kerning::ExactFontSource { bytes, face_index },
        )
    }

    pub(crate) fn clear_exact_font_sources(&mut self) -> bool {
        let sources_cleared = self.exact_font_sources.clear();
        let requests_cleared = self.horizontal_shaping_instance_requests.clear();
        sources_cleared || requests_cleared
    }

    /// Q3-D internal command owner. The public native/WASM surface remains
    /// unopened until the activation matrix is approved. Validation and
    /// canonicalization complete before this mutates the request snapshot.
    #[allow(dead_code)]
    pub(crate) fn set_horizontal_shaping_instance_request_dormant(
        &mut self,
        slot: crate::renderer::kerning::ExactFontSlot,
        variations: &[crate::renderer::shaping::ShapingVariation],
    ) -> Result<
        crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistration,
        crate::renderer::shaping_context::HorizontalShapingInstanceRequestError,
    > {
        self.horizontal_shaping_instance_requests.set_verified(
            &self.exact_font_sources,
            slot,
            variations,
        )
    }

    pub(crate) fn clear_horizontal_shaping_instance_request(
        &mut self,
        slot: crate::renderer::kerning::ExactFontSlot,
    ) -> bool {
        self.horizontal_shaping_instance_requests.remove(slot)
    }

    pub(crate) fn horizontal_shaping_instance_request(
        &self,
        slot: crate::renderer::kerning::ExactFontSlot,
    ) -> Option<&[crate::renderer::shaping::ShapingVariation]> {
        self.horizontal_shaping_instance_requests
            .request_slice_for_slot(slot)
    }

    pub(crate) fn horizontal_shaping_instance_request_counts(&self) -> (usize, u64) {
        (
            self.horizontal_shaping_instance_requests.request_count(),
            self.horizontal_shaping_instance_requests.generation(),
        )
    }

    pub(crate) fn exact_font_source_handle(
        &self,
        slot: crate::renderer::kerning::ExactFontSlot,
    ) -> Option<&crate::renderer::kerning::ExactFontSourceHandle> {
        self.exact_font_sources.handle_for_slot(slot)
    }

    pub(crate) fn exact_font_source_session(
        &self,
    ) -> crate::renderer::kerning::KerningSourceSession<'_> {
        crate::renderer::kerning::KerningSourceSession::new(&self.exact_font_sources)
    }

    pub(crate) fn exact_font_layout_session(
        &self,
    ) -> crate::renderer::kerning::KerningLayoutSession<'_> {
        crate::renderer::kerning::KerningLayoutSession::new(&self.exact_font_sources)
    }

    /// HeightMeasurer, TypesetEngine, page-tree LayoutEngine, edit reflow가 한
    /// transaction에서 같은 slot/source 결정을 읽도록 immutable snapshot을 만든다.
    /// Source payload는 Arc라 복제되지 않는다.
    pub(crate) fn exact_font_measurement_context_snapshots(
        &self,
    ) -> (
        Option<std::sync::Arc<crate::renderer::kerning::KerningMeasurementContext>>,
        Option<std::sync::Arc<crate::renderer::shaping_context::HorizontalShapingContext>>,
    ) {
        if self.exact_font_sources.slot_count() == 0 {
            return (None, None);
        }
        let registry = self.exact_font_sources.clone();
        (
            Some(std::sync::Arc::new(
                crate::renderer::kerning::KerningMeasurementContext::new(registry.clone()),
            )),
            Some(std::sync::Arc::new(
                crate::renderer::shaping_context::HorizontalShapingContext::with_instance_requests(
                    registry,
                    self.horizontal_shaping_instance_requests.clone(),
                ),
            )),
        )
    }

    /// Q4-D2 vertical table-cell activation snapshot. The registry clone keeps
    /// immutable font bytes in Arc storage and cannot observe later host
    /// registration changes during the page transaction.
    pub(crate) fn vertical_shaping_context_snapshot(
        &self,
    ) -> Option<crate::renderer::shaping_vertical::VerticalShapingContext> {
        if self.exact_font_sources.slot_count() == 0 {
            None
        } else {
            Some(
                crate::renderer::shaping_vertical::VerticalShapingContext::new(
                    self.exact_font_sources.clone(),
                ),
            )
        }
    }

    pub(crate) fn exact_font_source_registry_counts(&self) -> (usize, usize, usize, u64) {
        (
            self.exact_font_sources.slot_count(),
            self.exact_font_sources.source_count(),
            self.exact_font_sources.total_source_bytes(),
            self.exact_font_sources.generation(),
        )
    }

    pub(crate) fn exact_font_source_bytes_for_resource_key(
        &self,
        key: &str,
    ) -> Option<std::sync::Arc<[u8]>> {
        let (byte_len, digest) = crate::paint::parse_font_blob_resource_key(key)?;
        if byte_len > crate::paint::MAX_PORTABLE_FONT_BLOB_BYTES {
            return None;
        }
        self.exact_font_sources
            .source_arc_matching(byte_len, |bytes| {
                crate::paint::resource_digest_hex(bytes) == digest
            })
    }

    pub(crate) fn set_render_normalization_overlay(
        &self,
        overlay: std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    ) {
        self.single_line_overflow_cache.use_source(&overlay);
        if !std::sync::Arc::ptr_eq(&self.render_normalization.borrow(), &overlay) {
            // 앞선 출처의 정규화 사본은 해제될 수 있다. 새 출처가 소유한 주소만 남긴다.
            let owned = |address: &usize| overlay.owns_source_address(*address);
            self.cell_units_cache
                .borrow_mut()
                .retain(|key, _| owned(key));
            self.table_nested_text_flag_cache
                .borrow_mut()
                .retain(|key, _| owned(key));
            self.nested_table_body_height_cache
                .borrow_mut()
                .retain(|key, _| owned(&key.0));
            self.cursor_probe_block_cache
                .borrow_mut()
                .retain(|key, _| owned(key));
            self.nested_table_ptrs.borrow_mut().retain(owned);
            self.stored_frame_row_plans
                .borrow_mut()
                .retain(|key, _| owned(key));
        }
        *self.render_normalization.borrow_mut() = overlay;
        // 재조판 표의 출처가 바뀌면 열려 있던 범위의 행 높이도 다시 푼다.
        self.table_row_heights.clear();
    }

    pub(crate) fn set_section_tab_key(&self, key: u64) {
        if self.section_tab_key.replace(key) != key {
            self.clear_layout_caches();
        }
    }

    pub(crate) fn set_section_column_spacing_hu(&self, spacing: i32) {
        if self.section_column_spacing_hu.replace(Some(spacing)) != Some(spacing) {
            self.clear_layout_caches();
        }
    }

    #[inline]
    pub(crate) fn render_table_width_scale(&self, table: &crate::model::table::Table) -> f64 {
        self.render_normalization
            .borrow()
            .nested_table_width_scale(table)
    }

    pub(crate) fn render_normalization_overlay(
        &self,
    ) -> std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay> {
        std::sync::Arc::clone(&self.render_normalization.borrow())
    }

    /// 기본 DPI(96)로 생성
    pub fn with_default_dpi() -> Self {
        Self::new(DEFAULT_DPI)
    }

    /// 레이아웃 검증 결과 조회 및 리셋
    pub fn take_overflows(&self) -> Vec<LayoutOverflow> {
        self.layout_overflows.borrow_mut().drain(..).collect()
    }

    /// [#3668] `LAYOUT_OVERFLOW_CELL` 누적 줄 수 조회 및 리셋.
    /// 페이지 렌더 경계마다 읽으면 페이지 단위 귀속이 된다.
    pub fn take_overflow_cell_lines(&self) -> u32 {
        self.overflow_cell_lines.replace(0)
    }

    /// 레이아웃 경계 초과 기록
    fn record_overflow(&self, overflow: LayoutOverflow) {
        eprintln!("{}", overflow);
        self.layout_overflows.borrow_mut().push(overflow);
    }

    /// [#4515] 최상위 표 y 겹침 검증 결과 조회 및 리셋
    pub fn take_table_overlaps(&self) -> Vec<LayoutTableOverlap> {
        self.layout_table_overlaps.borrow_mut().drain(..).collect()
    }

    /// [#4515] 최상위 표 y 겹침 기록
    fn record_table_overlap(&self, overlap: LayoutTableOverlap) {
        eprintln!("{}", overlap);
        self.layout_table_overlaps.borrow_mut().push(overlap);
    }

    pub(crate) fn is_body_flow_col_area(&self, col_area: &LayoutRect) -> bool {
        let (_, body_y, _, body_h) = self.current_body_area.get();
        body_h > 0.0 && (col_area.y - body_y).abs() < 1.0 && (col_area.height - body_h).abs() < 1.0
    }

    fn object_stable_index(para_index: usize, control_index: usize) -> u32 {
        ((para_index.min(u16::MAX as usize) as u32) << 16)
            | control_index.min(u16::MAX as usize) as u32
    }

    fn render_layer_from_common(
        common: &CommonObjAttr,
        para_index: usize,
        control_index: usize,
    ) -> RenderLayerInfo {
        RenderLayerInfo::new(
            Some(common.text_wrap),
            common.z_order,
            Self::object_stable_index(para_index, control_index),
        )
    }

    fn render_layer_from_control(
        control: &Control,
        para_index: usize,
        control_index: usize,
    ) -> Option<RenderLayerInfo> {
        match control {
            Control::Shape(shape) => Some(Self::render_layer_from_common(
                shape.common(),
                para_index,
                control_index,
            )),
            Control::Picture(picture) => Some(Self::render_layer_from_common(
                &picture.common,
                para_index,
                control_index,
            )),
            Control::Table(table) => Some(Self::render_layer_from_common(
                &table.common,
                para_index,
                control_index,
            )),
            Control::Equation(equation) => Some(Self::render_layer_from_common(
                &equation.common,
                para_index,
                control_index,
            )),
            _ => None,
        }
    }

    fn control_common_attr(control: &Control) -> Option<&CommonObjAttr> {
        match control {
            Control::Shape(shape) => Some(shape.common()),
            Control::Picture(picture) => Some(&picture.common),
            Control::Table(table) => Some(&table.common),
            Control::Equation(equation) => Some(&equation.common),
            _ => None,
        }
    }

    fn master_background_common_attr(control: &Control) -> Option<&CommonObjAttr> {
        match control {
            Control::Shape(shape) => Some(shape.common()),
            Control::Picture(picture) => Some(&picture.common),
            _ => None,
        }
    }

    fn render_layer_from_master_control(
        &self,
        control: &Control,
        para_index: usize,
        control_index: usize,
        paper_area: &LayoutRect,
        body_area: &LayoutRect,
    ) -> Option<RenderLayerInfo> {
        let common = Self::control_common_attr(control)?;
        let mut layer =
            Self::render_layer_from_common(common, para_index, control_index).for_master_page();
        if Self::master_background_common_attr(control).is_some_and(|common| {
            self.is_master_paper_background_control(common, paper_area, body_area)
        }) {
            layer.text_wrap = Some(TextWrap::BehindText);
        }
        Some(layer)
    }

    fn is_master_paper_background_control(
        &self,
        common: &CommonObjAttr,
        paper_area: &LayoutRect,
        body_area: &LayoutRect,
    ) -> bool {
        if !matches!(common.text_wrap, TextWrap::InFrontOfText) {
            return false;
        }
        if !matches!(common.horz_rel_to, HorzRelTo::Paper)
            || !matches!(common.vert_rel_to, VertRelTo::Paper)
        {
            return false;
        }

        let (width, height) = self.resolve_object_size(common, paper_area, body_area, paper_area);
        let (x, y) = self.compute_object_position(
            common,
            width,
            height,
            paper_area,
            paper_area,
            body_area,
            paper_area,
            paper_area.y,
            Alignment::Left,
        );

        let near_origin = (x - paper_area.x).abs() <= 1.0 && (y - paper_area.y).abs() <= 1.0;
        let covers_paper = width >= paper_area.width * 0.95 && height >= paper_area.height * 0.95;
        near_origin && covers_paper
    }

    fn push_layered_paper_children(
        paper_images: &mut Vec<RenderNode>,
        temp_parent: &mut RenderNode,
        layer: RenderLayerInfo,
    ) {
        for mut child in temp_parent.children.drain(..) {
            child.set_layer(layer);
            paper_images.push(child);
        }
    }

    pub(crate) fn render_layer_plane(text_wrap: Option<TextWrap>) -> u8 {
        text_wrap.map_or(2, TextWrap::paint_plane)
    }

    /// 종이 기준 렌더 노드의 정렬키 `(plane, z_order, doc_path)`.
    /// 레이아웃 쿼리(`get_page_control_layout_native`)가 컨트롤별 plane/zOrder/stableIndex 를
    /// 프런트 히트테스트에 노출할 때 재사용한다(렌더 정렬과 단일 진실 원천 유지). [Task #1280 v2]
    ///
    /// [#4334] 세 번째 원소는 더 이상 `RenderLayerInfo.stable_index`(패킹된 u32,
    /// layer 없으면 `node.id` 폴백) 가 아니라 [`crate::renderer::render_tree::doc_path_for_node`]
    /// 가 노드 자신의 필드(para/control/cell 경로)에서 직접 유도하는 [`DocPath`]다 —
    /// `next_id()` 카운터를 전혀 참조하지 않는다. layer 있는 노드와 없는 노드가 예전엔
    /// 서로 다른 수 공간(패킹된 u32 vs 카운터)을 썼지만 이제 하나의 좌표계를 공유한다.
    /// 문서 위치를 유도할 수 없는 노드는 빈 경로로 폴백한다 — 빈 배열은 사전식
    /// 비교에서 항상 최솟값이라 결정적이지만, 그런 노드끼리의 상대 순서는 여전히
    /// `paper_images`/`mp_node.children` 삽입 순서(Rust 안정 정렬)를 따른다. #4334
    /// stage3 실측(`issue_4334_stage3_document_position_coverage_precheck`)으로 이
    /// 잔여는 표/바탕쪽 picture 는 아니고(플러밍 결손 3곳을 고쳤다) 표 셀 배경/무늬
    /// 이미지 채우기(`render_cell_background`, 문서 Control 이 아니라 셀 스타일에서
    /// 파생된 순수 장식이라 애초에 독립된 문서 위치가 없음) 로 수렴한다.
    pub(crate) fn paper_node_sort_key(node: &RenderNode) -> (u8, i32, DocPath) {
        let layer = node.layer;
        let z_order = layer.map(|layer| layer.z_order).unwrap_or(0);
        let doc_path =
            crate::renderer::paint_order::document_path_for_paint(node).unwrap_or_default();

        (
            Self::render_layer_plane(layer.and_then(|layer| layer.text_wrap)),
            z_order,
            doc_path,
        )
    }

    fn sort_paper_render_nodes(paper_images: &mut [RenderNode]) {
        let keys =
            crate::renderer::paint_order::sibling_keys(paper_images, Self::paper_node_sort_key);
        paper_images.sort_by_key(|node| keys[&node.id].clone());
    }

    /// Body- and paper-anchored objects on the same overlay plane share the
    /// source z-order (#7625). Preserve each object's document address, paint
    /// parts and original body clip when moving it into the page ordering.
    fn lift_body_layered_objects(
        body: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        paragraphs: &[Paragraph],
        section_index: usize,
    ) {
        let paper_planes: Vec<_> = paper_images
            .iter()
            .filter_map(|node| node.layer)
            .filter(|layer| !layer.master_page)
            .filter_map(|layer| layer.text_wrap)
            .filter(|wrap| matches!(wrap, TextWrap::BehindText | TextWrap::InFrontOfText))
            .collect();
        if paper_planes.is_empty() {
            return;
        }
        let body_clip = match &body.node_type {
            RenderNodeType::Body { clip_rect } => *clip_rect,
            _ => None,
        };
        for column in &mut body.children {
            if !matches!(column.node_type, RenderNodeType::Column(_)) {
                continue;
            }
            let mut owners = std::collections::HashMap::new();
            let mut caption_owners = std::collections::HashMap::new();
            for child in &column.children {
                let Some((address, layer)) =
                    Self::body_object_layer(child, paragraphs, section_index)
                else {
                    continue;
                };
                if layer
                    .text_wrap
                    .is_some_and(|wrap| paper_planes.contains(&wrap))
                {
                    owners.insert(child.id, layer);
                    caption_owners.insert(address, layer);
                }
            }
            if owners.is_empty() {
                continue;
            }
            let mut kept = Vec::with_capacity(column.children.len());
            for mut child in column.children.drain(..) {
                let layer = owners
                    .get(&child.id)
                    .copied()
                    .or_else(|| match &child.node_type {
                        RenderNodeType::Rectangle(rect) if rect.picture_border => rect
                            .image_frame_owner
                            .and_then(|owner| owners.get(&owner).copied()),
                        RenderNodeType::TextLine(line) => line.caption_owner.and_then(|owner| {
                            caption_owners
                                .get(&(owner.sec_idx, owner.para_idx, owner.control_idx))
                                .copied()
                        }),
                        _ => None,
                    });
                if let Some(layer) = layer {
                    child.set_layer(layer);
                    if let Some(clip) = body_clip {
                        use crate::model::text_clip::{ClipCommand, TextClipPath};
                        let right = clip.x + clip.width;
                        let bottom = clip.y + clip.height;
                        child
                            .paint_clip
                            .get_or_insert_with(Vec::new)
                            .push(TextClipPath {
                                commands: vec![
                                    ClipCommand::Move(clip.x, clip.y),
                                    ClipCommand::Line(right, clip.y),
                                    ClipCommand::Line(right, bottom),
                                    ClipCommand::Line(clip.x, bottom),
                                    ClipCommand::Close,
                                ],
                                even_odd: false,
                            });
                    }
                    paper_images.push(child);
                } else {
                    kept.push(child);
                }
            }
            column.children = kept;
        }
    }

    fn body_object_layer(
        node: &RenderNode,
        paragraphs: &[Paragraph],
        section_index: usize,
    ) -> Option<((usize, usize, usize), RenderLayerInfo)> {
        let (node_section, para_index, control_index) = match &node.node_type {
            RenderNodeType::Image(image)
                if image.cell_context.is_none() && image.header_footer_ref.is_none() =>
            {
                (image.section_index, image.para_index?, image.control_index?)
            }
            RenderNodeType::Table(table) if table.cell_context.is_none() => {
                (table.section_index, table.para_index?, table.control_index?)
            }
            _ => return None,
        };
        if node_section.is_some_and(|section| section != section_index) {
            return None;
        }
        let control = paragraphs.get(para_index)?.controls.get(control_index)?;
        let common = Self::control_common_attr(control)?;
        if common.treat_as_char
            || !matches!(
                common.text_wrap,
                TextWrap::BehindText | TextWrap::InFrontOfText
            )
        {
            return None;
        }
        Some((
            (section_index, para_index, control_index),
            Self::render_layer_from_common(common, para_index, control_index),
        ))
    }

    /// 빈 줄 감추기 문단 집합 설정
    pub fn set_hidden_empty_paras(&self, paras: &std::collections::HashSet<usize>) {
        *self.hidden_empty_paras.borrow_mut() = paras.clone();
    }

    /// [Task #1755] 이월 전 쪽에 host 텍스트가 pre-emit 된 문단 집합 설정
    pub fn set_pre_emitted_host_paras(&self, paras: &std::collections::HashSet<usize>) {
        *self.pre_emitted_host_paras.borrow_mut() = paras.clone();
    }

    /// [#10555] 넘어온 표의 문단 오프셋을 앞 쪽 앵커에서 쓴 host 문단 집합 설정
    pub fn set_offset_spent_hosts(&self, paras: &std::collections::HashSet<usize>) {
        *self.offset_spent_hosts.borrow_mut() = paras.clone();
    }

    /// [#2015] pre-emit 된 host 텍스트 높이 맵 설정 (vert_offset 이중계상 보정용)
    pub fn set_pre_emitted_host_heights(
        &self,
        heights: &std::collections::HashMap<usize, f64>,
        content_heights: &std::collections::HashMap<usize, f64>,
    ) {
        *self.pre_emitted_host_heights.borrow_mut() = heights.clone();
        *self.pre_emitted_host_content_heights.borrow_mut() = content_heights.clone();
    }

    /// 렌더용 가상 미주 문단과 원본 Endnote 내부 문단의 매핑을 설정한다.
    pub fn set_endnote_para_sources(&self, base: usize, sources: &[EndnoteParaSource]) {
        self.endnote_para_base.set(base);
        *self.endnote_para_sources.borrow_mut() = sources.to_vec();
        *self.endnote_tail_leading_hu.borrow_mut() = std::sync::Arc::new(
            sources
                .iter()
                .enumerate()
                .filter(|(_, source)| source.tail_leading_consumed_hu > 0)
                .map(|(index, source)| (base + index, source.tail_leading_consumed_hu))
                .collect(),
        );
        *self.endnote_note_first_paras.borrow_mut() = std::sync::Arc::new(
            sources
                .iter()
                .enumerate()
                .filter(|(_, src)| src.note_para_index == 0)
                .map(|(local_idx, _)| base + local_idx)
                .collect(),
        );
    }

    /// [Task #1236] 이 미주 문단의 다음 렌더 문단이 **같은 미주(문제)** 내 연속 문단인지.
    ///
    /// 같은 미주 연속이면 다줄 미주 문단의 마지막 줄에도 trailing 줄간격을 적용해야
    /// 풀이 본문 줄간격이 균일해진다(다줄 문단 다음 줄간격이 좁아지는 #1236 증상 해소).
    /// 미주의 마지막 문단(=다음이 새 문제 = between-notes margin 적용)이면 false 를 반환해
    /// 문제-사이 간격(7mm 등) 중복 가산을 막는다.
    fn endnote_para_has_same_endnote_successor(&self, para_index: usize) -> bool {
        let base = self.endnote_para_base.get();
        let Some(local_idx) = para_index.checked_sub(base) else {
            return false;
        };
        let sources = self.endnote_para_sources.borrow();
        match (sources.get(local_idx), sources.get(local_idx + 1)) {
            (Some(cur), Some(next)) => cur.same_note(next),
            _ => false,
        }
    }

    /// [Task #1246] 현재 섹션 미주의 between-notes 마진(HU)을 설정한다(섹션 렌더 셋업마다 호출).
    /// HeightCursor 가 미주 사이 min-gap 보정에 사용. 0 = 미적용.
    pub fn set_endnote_between_notes_hu(&self, between_notes_hu: i32) {
        self.endnote_between_notes_hu.set(between_notes_hu.max(0));
    }

    /// 현재 섹션 미주의 정규화된 "미주 모양" 여백을 설정한다.
    pub fn set_endnote_shape_margins_hu(
        &self,
        separator_above_hu: i32,
        between_notes_hu: i32,
        separator_below_hu: i32,
    ) {
        self.endnote_separator_above_hu
            .set(separator_above_hu.max(0));
        self.endnote_between_notes_hu.set(between_notes_hu.max(0));
        self.endnote_separator_below_hu
            .set(separator_below_hu.max(0));
    }

    pub(crate) fn current_endnote_zero_spacing_profile(&self) -> bool {
        self.endnote_separator_above_hu.get() == 0
            && self.endnote_between_notes_hu.get() == 0
            && self.endnote_separator_below_hu.get() == 0
    }

    fn current_endnote_zero_between_large_separator_profile(&self) -> bool {
        self.endnote_between_notes_hu.get() == 0
            && self.endnote_separator_above_hu.get() > ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU
            && self.endnote_separator_below_hu.get() > ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU
    }

    /// 가상 미주는 등록된 원본 출처 범위에 속해야 한다. 큰 마커 주소만으로
    /// 판정하면 각주·글상자 등의 별도 문단 주소도 미주 조판을 타게 된다.
    fn is_endnote_paragraph(&self, para_index: usize) -> bool {
        para_index
            .checked_sub(self.endnote_para_base.get())
            .is_some_and(|local| local < self.endnote_para_sources.borrow().len())
    }

    /// [#7665] 렌더 문단이 미주의 첫 문단(새 문항 제목)인가 — 미주 소유 경계.
    /// 렌더는 이 문단 앞에 번호 장식(`문1)` 등)을 붙이므로 글자 접두사로 읽지 않는다.
    fn endnote_para_starts_note(&self, para_index: usize) -> bool {
        self.endnote_note_first_paras.borrow().contains(&para_index)
    }

    fn endnote_para_source_for(&self, para_index: usize) -> Option<EndnoteParaSource> {
        let base = self.endnote_para_base.get();
        let local_idx = para_index.checked_sub(base)?;
        self.endnote_para_sources.borrow().get(local_idx).cloned()
    }

    pub(crate) fn is_tolerated_current_endnote_bottom_bleed(
        &self,
        is_endnote_flow: bool,
        content_bottom: f64,
        col_bottom: f64,
        equation_tail_line_box: bool,
    ) -> bool {
        let log_tolerance_px = if self.current_endnote_zero_spacing_profile() {
            ZERO_ENDNOTE_COLUMN_BOTTOM_OVERFLOW_LOG_TOLERANCE_PX
        } else if equation_tail_line_box {
            ENDNOTE_EQUATION_TAIL_LINE_BOX_OVERFLOW_LOG_TOLERANCE_PX
        } else {
            ENDNOTE_COLUMN_BOTTOM_OVERFLOW_LOG_TOLERANCE_PX
        };
        is_tolerated_endnote_column_bottom_bleed_with_limit(
            is_endnote_flow,
            content_bottom,
            col_bottom,
            log_tolerance_px,
        )
    }

    fn note_ref_for_endnote_equation(
        &self,
        para_index: usize,
        inner_control_index: usize,
    ) -> Option<NoteControlRef> {
        let base = self.endnote_para_base.get();
        let local_idx = para_index.checked_sub(base)?;
        let src = self.endnote_para_sources.borrow().get(local_idx)?.clone();
        // [#7860] 편집 주소는 본문 문단의 미주 컨트롤만 표현한다. 표 셀 안 미주에
        // 표 컨트롤 주소를 내보내면 엉뚱한 개체를 가리키므로 편집 참조를 만들지 않는다.
        if !src.cell_path.is_empty() {
            return None;
        }
        Some(NoteControlRef {
            kind: "endnote".to_string(),
            section_index: src.section_index,
            para_index: src.para_index,
            control_index: src.control_index,
            note_para_index: src.note_para_index,
            inner_control_index,
        })
    }

    /// 번호 상태를 초기화한다.
    pub fn reset_numbering_state(&self) {
        self.numbering_state.borrow_mut().reset();
    }

    /// [#2403] 소스분기 프로파일 배선 — 종전 set_hwp3_variant + set_hwpx_source
    /// 통합. set_hwp3_variant 의 결합 부수효과(hwp3 변환본 → flow spacing_before
    /// 보정 동시 활성)를 그대로 승계한다; 별도 값이 필요한 호출자는 이어서
    /// set_hwp3_origin_flow_spacing_before 로 덮어쓴다 (rendering 경로 종전 순서).
    pub fn set_layout_profile(
        &self,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
    ) {
        if self.profile.get() != profile && !self.cell_units_cache.borrow().is_empty() {
            self.cell_context_changed.set(true);
        }
        self.profile.set(profile);
        self.use_hwp3_origin_flow_spacing_before
            .set(profile.hwp3_layout());
    }

    pub fn set_hwp3_origin_flow_spacing_before(&self, enabled: bool) {
        self.use_hwp3_origin_flow_spacing_before.set(enabled);
    }

    /// HWPX page preview 이미지를 렌더 fallback용으로 설정한다.
    pub fn set_hwpx_page_preview(&self, data: Option<&[u8]>) {
        *self.hwpx_page_preview.borrow_mut() = data.and_then(|bytes| {
            if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                Some(PagePreviewImage {
                    mime: "image/png",
                    data: bytes.to_vec(),
                })
            } else if bytes.starts_with(b"GIF8") {
                Some(PagePreviewImage {
                    mime: "image/gif",
                    data: bytes.to_vec(),
                })
            } else {
                None
            }
        });
    }

    /// 위 캡션이 차지한 만큼 이미지와 그 이미지 소유의 테두리를 함께 이동한다.
    fn offset_inline_image_y(
        node: &mut RenderNode,
        para_index: usize,
        control_index: usize,
        dy: f64,
    ) {
        fn image_owner(
            node: &RenderNode,
            para_index: usize,
            control_index: usize,
        ) -> Option<crate::renderer::render_tree::NodeId> {
            if let RenderNodeType::Image(img) = &node.node_type {
                if img.para_index == Some(para_index) && img.control_index == Some(control_index) {
                    return Some(node.id);
                }
            }
            node.children
                .iter()
                .find_map(|child| image_owner(child, para_index, control_index))
        }
        fn offset_frame(
            node: &mut RenderNode,
            owner: crate::renderer::render_tree::NodeId,
            dy: f64,
        ) {
            // 형제 또는 별도 줄 아래에 있는 테두리도 좌표 추정 없이 소유 ID로 찾는다.
            if node.id == owner
                || matches!(&node.node_type, RenderNodeType::Rectangle(rect)
                    if rect.image_frame_owner == Some(owner))
            {
                node.bbox.y += dy;
            }
            for child in &mut node.children {
                offset_frame(child, owner, dy);
            }
        }
        if let Some(owner) = image_owner(node, para_index, control_index) {
            offset_frame(node, owner, dy);
        }
    }

    /// 번호 카운터를 진행시킨다 (이전 페이지 문단의 번호 재계산용).
    pub fn advance_numbering(&self, numbering_id: u16, level: u8) {
        self.numbering_state
            .borrow_mut()
            .advance(numbering_id, level, None);
    }

    /// 잘림 보기 여부를 설정한다.
    pub fn set_clip_enabled(&self, enabled: bool) {
        self.clip_enabled.set(enabled);
    }

    /// 투명선 표시 여부를 설정한다.
    pub fn set_show_transparent_borders(&self, enabled: bool) {
        self.show_transparent_borders.set(enabled);
    }

    /// 머리말/꼬리말 감추기 세트를 설정한다.
    pub fn set_hidden_header_footer(&self, hidden: &std::collections::HashSet<(u32, bool)>) {
        *self.hidden_header_footer.borrow_mut() = hidden.clone();
    }

    /// 총 쪽수를 설정한다 (머리말/꼬리말 필드 치환용).
    pub fn set_total_pages(&self, total: u32) {
        self.total_pages.set(Some(total));
    }

    /// A live viewport can publish a page before the document total is known.
    pub(crate) fn set_known_total_pages(&self, total: Option<u32>) {
        self.total_pages.set(total);
    }

    /// [Task #2102] 현재 렌더 페이지가 소속 구역의 첫 쪽인지 설정한다.
    /// 쪽 배경 이미지 채우기를 구역 첫 쪽에만 적용하기 위한 페이지별 컨텍스트.
    pub fn set_current_page_is_section_first(&self, is_first: bool) {
        self.current_page_is_section_first.set(is_first);
    }

    /// [#5717] 구역정의 "첫 쪽에만 테두리/배경 표시" 플래그를 설정한다.
    /// (HWP5 flags bit 8/9, HWPX visibility SHOW_FIRST). 켜진 축은
    /// `current_page_is_section_first` 가 아닐 때 해당 쪽 테두리/배경을 그리지 않는다.
    pub fn set_page_border_fill_first_page_only(&self, border: bool, fill: bool) {
        self.page_border_fill_first_page_only.set((border, fill));
    }

    /// 파일 이름을 설정한다 (머리말/꼬리말 필드 치환용).
    pub fn set_file_name(&self, name: &str) {
        *self.file_name.borrow_mut() = name.to_string();
    }

    /// 활성 필드 설정 (안내문 렌더링 스킵용)
    pub fn set_active_field(
        &self,
        info: Option<(usize, usize, usize, Option<Vec<(usize, usize, usize)>>)>,
    ) {
        *self.active_field.borrow_mut() = info;
    }

    /// 조판부호 표시 여부 설정
    pub fn set_show_control_codes(&self, enabled: bool) {
        self.show_control_codes.set(enabled);
    }

    pub(crate) fn set_show_editor_visuals(&self, enabled: bool) {
        self.show_editor_visuals.set(enabled);
    }

    /// 자동 번호 카운터 초기화
    pub fn reset_auto_counter(&self) {
        self.auto_counter.borrow_mut().reset();
    }

    /// 페이지 분할 결과와 원본 문단으로부터 렌더 트리를 생성한다.
    ///
    /// - `paragraphs`: 본문 구역의 문단 슬라이스
    /// - `header_paragraphs`: 머리말 컨트롤이 속한 구역의 문단 슬라이스 (구역 간 상속 시 다를 수 있음)
    /// - `footer_paragraphs`: 꼬리말 컨트롤이 속한 구역의 문단 슬라이스
    pub fn build_render_tree(
        &self,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        header_paragraphs: &[Paragraph],
        footer_paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        footnote_shape: &FootnoteShape,
        bin_data_content: &[BinDataContent],
        active_master_page: Option<&MasterPage>,
        measured_tables: &[MeasuredTable],
        page_border_fill: Option<&PageBorderFill>,
        outline_numbering_id: u16,
        wrap_around_paras: &[super::pagination::WrapAroundPara],
    ) -> PageRenderTree {
        let layout = &page_content.layout;
        // 바탕쪽이 없는 페이지의 머리말도 현재 용지·본문 좌표계를 소비한다.
        self.prime_page_layout_env(layout);
        // [#6175] 본문 저장 행 admission의 외부-기하 증거 - 조판이 구역당 한 번
        // 계산하는 것과 **같은 함수·같은 입력**이라 두 경로가 갈리지 않는다.
        *self.body_float_carve_evidence.borrow_mut() =
            super::float_placement::paper_or_page_float_carve_evidence(
                paragraphs,
                super::px_to_hwpunit(layout.body_area.y, self.dpi),
            );
        let mut tree = PageRenderTree::new(
            page_content.page_index,
            layout.page_width,
            layout.page_height,
        );

        // 페이지 배경. hide_fill(쪽 배경 감추기) 시 커스텀 채우기(색/그라데이션/이미지)만
        // 숨기고 흰 종이 바탕 pageBackground 는 유지한다. 통째로 스킵하면 raster 기본 투명
        // clear 상태로 남아 export-png 가 RGB flatten 시 페이지 전체가 검게 나온다 (#2083).
        let hide_fill = page_content
            .page_hide
            .as_ref()
            .map(|ph| ph.hide_fill)
            .unwrap_or(false);
        self.build_page_background(
            &mut tree,
            layout,
            page_border_fill,
            styles,
            bin_data_content,
            hide_fill,
        );

        // 쪽 테두리선 (감추기 설정 시 건너뜀)
        let hide_border = page_content
            .page_hide
            .as_ref()
            .map(|ph| ph.hide_border)
            .unwrap_or(false);
        if !hide_border {
            self.build_page_borders(&mut tree, layout, page_border_fill, styles);
        }

        // 바탕쪽 (감추기 설정 시 건너뜀)
        let hide_master = page_content
            .page_hide
            .as_ref()
            .map(|ph| ph.hide_master_page)
            .unwrap_or(false);
        if !hide_master {
            self.build_master_page(
                &mut tree,
                active_master_page,
                layout,
                composed,
                styles,
                bin_data_content,
                page_content.section_index,
                page_content.page_number,
            );
        }

        // 머리말 (감추기 설정 시 건너뜀)
        let hide_header = page_content
            .page_hide
            .as_ref()
            .map(|ph| ph.hide_header)
            .unwrap_or(false);
        if !hide_header {
            self.build_header(
                &mut tree,
                page_content,
                header_paragraphs,
                composed,
                styles,
                layout,
                bin_data_content,
                page_border_fill,
            );
        }

        // 본문 영역 노드 (clip_rect은 콘텐츠 레이아웃 후 확정)
        let body_id = tree.next_id();
        let body_bbox = layout_rect_to_bbox(&layout.body_area);
        let mut body_node = RenderNode::new(
            body_id,
            RenderNodeType::Body {
                clip_rect: None, // 레이아웃 후 설정
            },
            body_bbox,
        );

        // 단별 콘텐츠 레이아웃
        let mut paper_images: Vec<RenderNode> = Vec::new();
        // [#8688] 본문 단을 그리는 동안에만 이 쪽 각주 영역을 노출한다.
        *self.current_footnote_area_tops.borrow_mut() =
            self.footnote_area_tops(page_content, paragraphs, footnote_shape, styles, layout);
        let body_flow_bottoms = self.build_columns(
            tree.frame_mut(),
            &mut body_node,
            &mut paper_images,
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            measured_tables,
            layout,
            outline_numbering_id,
            wrap_around_paras,
        );
        self.current_footnote_area_tops.borrow_mut().clear();

        // 단 구분선은 build_columns 내부의 emit_zone_column_separators 가 zone(또는
        // page layout 폴백)별 콘텐츠 높이로 그린다. 과거 page-level build_column_separators
        // 는 body 전체높이를 고정으로 그려 부분 페이지에서 구분선이 과도하게 길었고,
        // zone emit 과 이중 렌더되어 [Task #1333 v2] 에서 제거되었다.

        // 콘텐츠 레이아웃 후 clip_rect 확정:
        // 자식 노드(표 등)의 실제 바운딩 박스를 재귀적으로 반영하여
        // body_area보다 큰 콘텐츠(표 외곽 테두리 등)가 잘리지 않도록 함
        if self.clip_enabled.get() {
            // [#3127] clip 하방 확장은 콘텐츠 종류로 갈린다.
            //
            // - 흐름 콘텐츠(표/문단/셀 등)는 body_area 를 넘겨 배치돼도 잘리면 안 된다.
            //   (예: body 바닥 아래로 늘어난 표 마지막 셀의 용지 규격 줄
            //   `210mm×297mm(백상지 ㎡)`. 브라우저는 clip 밖도 그리지만 svg2pdf 는
            //   엄격히 잘라 PDF 에서 소실됐다.)
            // - 부동 그림/도형은 body_bottom+10 상한을 유지한다 — 대형 부동 그림이
            //   꼬리말 영역까지 clip 을 확장하던 Task #460 회귀를 막기 위해서다.
            //
            // 그래서 흐름 콘텐츠 bbox 는 상한 없이 반영하고, 부동 그림 bbox 는 상한
            // 적용분과 별도로 모아 두 결과를 합친다.
            fn is_floating_object(node: &RenderNode) -> bool {
                matches!(
                    node.node_type,
                    RenderNodeType::Image(_)
                        | RenderNodeType::Group(_)
                        | RenderNodeType::Path(_)
                        | RenderNodeType::Ellipse(_)
                        | RenderNodeType::Rectangle(_)
                        | RenderNodeType::Line(_)
                        | RenderNodeType::TextBox
                        | RenderNodeType::Placeholder(_)
                        | RenderNodeType::RawSvg(_)
                )
            }
            // clip 을 **가시** 자식 bbox 로 확장. `float_subtree` 가 참이면 그 서브트리는
            // 부동 그림으로 취급해 상한 적용 대상 clip 만 넓힌다.
            //
            // TableCell 자체가 clip이면 그 cell 밖의 자손은 현재 PageRenderTree에는
            // 존재해도 이전/다음 페이지용 연속 흐름일 뿐 paint되지 않는다. 그 tail을
            // body clip 확장에 재귀 반영하면 Canvas/WASM이 물리 쪽 밖을 재생할 수 있고,
            // SVG의 cell clip과도 의미가 달라진다(42065 RowBreak 1×1 중첩 표).
            fn expand_clip(
                flow: &mut BoundingBox,
                float: &mut BoundingBox,
                node: &RenderNode,
                float_subtree: bool,
                inside_textbox: bool,
            ) {
                // 배치 bbox는 변환 원점을 소유한다. clip만 실제 채움 경로를 포함한다.
                let mut cb = super::filled_path_bounds::including_shape_ink(node);
                // 위 밑줄·강조점은 글줄 상자 위로 그려져 첫 줄에서 본문 clip 에 잘린다.
                // 글자 상자는 캐럿/선택이 쓰므로 키우지 않고 clip 에만 잉크를 합친다.
                // 글상자 안은 글상자 자체 clip 이 자르므로 반영하지 않는다.
                if !inside_textbox {
                    if let RenderNodeType::TextRun(run) = &node.node_type {
                        for ink in [
                            super::text_decoration::raised_decoration_ink_bbox(cb, run),
                            super::char_overlap::ink_bounds(run, cb),
                            super::text_ink::zero_advance_ink_bbox(cb, run),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            let right = (cb.x + cb.width).max(ink.x + ink.width);
                            let bottom = (cb.y + cb.height).max(ink.y + ink.height);
                            cb.x = cb.x.min(ink.x);
                            cb.y = cb.y.min(ink.y);
                            cb.width = right - cb.x;
                            cb.height = bottom - cb.y;
                        }
                    }
                }
                let is_float = float_subtree || is_floating_object(node);
                let target: &mut BoundingBox = if is_float { &mut *float } else { &mut *flow };
                let child_bottom = cb.y + cb.height;
                let child_right = cb.x + cb.width;
                if child_bottom > target.y + target.height {
                    target.height = child_bottom - target.y;
                }
                if child_right > target.x + target.width {
                    target.width = child_right - target.x;
                }
                if cb.x < target.x {
                    target.width += target.x - cb.x;
                    target.x = cb.x;
                }
                if cb.y < target.y {
                    target.height += target.y - cb.y;
                    target.y = cb.y;
                }
                let clips_descendants = matches!(
                    node.node_type,
                    RenderNodeType::TableCell(ref cell) if cell.clip
                ) || matches!(node.node_type, RenderNodeType::TextBox);
                if !clips_descendants {
                    let inside_textbox =
                        inside_textbox || matches!(node.node_type, RenderNodeType::TextBox);
                    for child in &node.children {
                        expand_clip(flow, float, child, is_float, inside_textbox);
                    }
                }
            }
            let mut flow_clip = body_bbox;
            let mut float_clip = body_bbox;
            for child in &body_node.children {
                expand_clip(&mut flow_clip, &mut float_clip, child, false, false);
            }
            // [#5855] 부동 개체 clip 의 하한은 **용지 하단**이다.
            //
            // 한글은 쪽 기준으로 앉힌 개체를 본문 영역에 가두지 않는다 — 꼬리말 자리에
            // 놓인 로고 띠(156618554_petfood_press: 정답지 이미지 하단 1056.0px, 본문 하단
            // 1028.1px)가 그대로 보인다. `body_bottom + 10` 상한은 그 20.9px 를 지웠다.
            //
            // Task #460 이 이 상한으로 막으려던 것은 대형 부동 그림이 body clip 을 넓혀
            // **흐름 콘텐츠**까지 꼬리말로 새게 하는 것이었다. 그런데 #3127 이후 흐름
            // clip(`flow_clip`)은 상한 없이 따로 잡히므로, 합집합의 하단은 이미 흐름
            // 콘텐츠가 결정한다. 이 상한이 실제로 자르고 있는 것은 부동 개체 자신뿐이다.
            // 용지 밖으로는 여전히 나가지 못한다.
            let max_bottom = layout.page_height.max(body_bbox.y + body_bbox.height);
            if float_clip.y + float_clip.height > max_bottom {
                float_clip.height = max_bottom - float_clip.y;
            }
            // 두 clip 의 합집합 = 흐름 오버플로는 보존, 부동 그림은 상한 적용.
            let x0 = flow_clip.x.min(float_clip.x);
            let y0 = flow_clip.y.min(float_clip.y);
            let x1 = (flow_clip.x + flow_clip.width).max(float_clip.x + float_clip.width);
            let y1 = (flow_clip.y + flow_clip.height).max(float_clip.y + float_clip.height);
            let clip = BoundingBox {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
            };
            body_node.node_type = RenderNodeType::Body {
                clip_rect: Some(clip),
            };
        }

        Self::lift_body_layered_objects(
            &mut body_node,
            &mut paper_images,
            paragraphs,
            page_content.section_index,
        );
        tree.root.children.push(body_node);

        Self::sort_paper_render_nodes(&mut paper_images);

        // [Task #604 Stage 6] 용지 기준 개체: body 위 z-layer 로 배치 (한컴 변환 메커니즘
        // 정합). Task #1197 부터 Picture/Table/Shape 공통 layer 메타데이터로 같은
        // text-wrap/z-order 축을 보존한다.
        for img_node in paper_images {
            tree.root.children.push(img_node);
        }

        // 각주 영역
        self.build_footnote_area(
            &mut tree,
            page_content,
            paragraphs,
            footnote_shape,
            styles,
            layout,
            bin_data_content,
            &body_flow_bottoms,
        );

        // 꼬리말 + 쪽 번호 (감추기 설정 시 건너뜀)
        let hide_footer = page_content
            .page_hide
            .as_ref()
            .map(|ph| ph.hide_footer)
            .unwrap_or(false);
        let mut footer_node = if !hide_footer {
            self.build_footer(
                tree.frame_mut(),
                page_content,
                footer_paragraphs,
                composed,
                styles,
                layout,
                bin_data_content,
            )
        } else {
            let fid = tree.next_id();
            RenderNode::new(
                fid,
                RenderNodeType::Footer,
                layout_rect_to_bbox(&layout.footer_area),
            )
        };
        self.build_page_number(
            &mut tree,
            &mut footer_node,
            page_content,
            styles,
            layout,
            page_border_fill,
        );
        tree.root.children.push(footer_node);

        // [#6121] 셀 안 anchored 개체 ↔ 셀 본문 텍스트 페인트 순서 정합.
        Self::settle_cell_anchored_objects(&mut tree.root);

        // [#4515] 최상위 표 y 겹침 자가 검증. paper/overlay 표가 root 에 모두 붙은
        // 페이지 조립 완료 시점에 검사해야 글앞/글뒤 표까지 대상에 들어간다.
        for (pa, pb, a0, a1, b0, b1, overlap) in detect_table_overlaps(
            collect_top_level_table_spans(&tree.root),
            TABLE_OVERLAP_THRESHOLD_PX,
        ) {
            self.record_table_overlap(LayoutTableOverlap {
                page_index: page_content.page_index,
                section_index: page_content.section_index,
                para_a: pa,
                para_b: pb,
                a_y0: a0,
                a_y1: a1,
                b_y0: b0,
                b_y1: b1,
                overlap_px: overlap,
            });
        }

        super::out_of_range_char_size::hide_lines(&mut tree.root, styles);
        super::text_direction::resolve_page(&mut tree.root);
        super::text_decoration::resolve_page_phases(&mut tree.root);
        tree
    }

    /// 머리말/꼬리말 문단을 해당 영역에 레이아웃한다.
    /// [Task #825] `outer_section_index` + `outer_hf_ref` — 머리말/꼬리말 그림 클릭
    /// hit-test marker (Some 일 때 ImageNode 에 전파). None 이면 기존 동작 (그림 미선택).
    /// `BOTTOM` footer의 완전한 HWP5 저장 줄 grid가 갖는 첫 줄 선행 간격.
    ///
    /// 그림·자동번호가 섞인 footer는 실제 그림 상자를 줄 높이로 환산할 수 없어
    /// 일반 text-only subList 정렬을 적용할 수 없다. 다만 모든 inner 문단의 한 줄
    /// grid가 저장되어 있고 그 grid가 `textHeight` 안에 닫히면, 한컴이 첫 줄
    /// `line_spacing`을 footer 원점 뒤의 선행으로 쓰는 계약은 독립적으로 남아 있다.
    /// 이 함수는 그 좁은 경우만 허용한다.
    fn bottom_aligned_footer_grid_leading_px(
        &self,
        paragraphs: &[Paragraph],
        list_attr: u32,
        band_height_hu: u32,
    ) -> f64 {
        if (list_attr >> 21) & 0b11 != 2 || band_height_hu == 0 || paragraphs.is_empty() {
            return 0.0;
        }
        // #7333의 저장 leading은 Paper/Page 기준 그림과 쪽번호가 섞인 footer의
        // 계약이다. 도형만 든 footer에도 한 줄 grid가 있을 수 있으나 그 경우
        // 일반 footer 원점에 선행 여백을 더하면 snapshot을 이동시킨다.
        let has_picture = paragraphs.iter().any(|paragraph| {
            paragraph
                .controls
                .iter()
                .any(|control| matches!(control, Control::Picture(_)))
        });
        let has_page_number = paragraphs.iter().any(|paragraph| {
            paragraph.controls.iter().any(|control| {
                matches!(
                    control,
                    Control::AutoNumber(number)
                        if matches!(
                            number.number_type,
                            crate::model::control::AutoNumberType::Page
                                | crate::model::control::AutoNumberType::TotalPage
                        )
                )
            })
        });
        if !has_picture || !has_page_number {
            return 0.0;
        }

        let mut expected_vpos = 0_i32;
        let mut leading_hu = None;
        for paragraph in paragraphs {
            let [line] = paragraph.line_segs.as_slice() else {
                return 0.0;
            };
            if line.vertical_pos != expected_vpos || line.line_height <= 0 || line.line_spacing <= 0
            {
                return 0.0;
            }
            leading_hu.get_or_insert(line.line_spacing);
            let Some(next_vpos) = line
                .vertical_pos
                .checked_add(line.line_height)
                .and_then(|value| value.checked_add(line.line_spacing))
            else {
                return 0.0;
            };
            expected_vpos = next_vpos;
        }

        if expected_vpos > band_height_hu as i32 {
            return 0.0;
        }
        hwpunit_to_px(leading_hu.unwrap_or(0), self.dpi)
    }

    fn compose_header_footer_paragraph(
        &self,
        para: &Paragraph,
        page_number: u32,
        styles: &ResolvedStyleSet,
    ) -> ComposedParagraph {
        let mut comp = crate::renderer::composer::compose_paragraph_in_context(para, styles);
        // 번호·개요 문단은 본문처럼 번호를 그린다. 번호는 문서 순서로 미리 정해 두었다.
        // 글머리표는 한/글 인쇄본으로 확인하지 못해 그리지 않는 종전 동작을 둔다.
        let numbered_head = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| matches!(style.head_type, HeadType::Number | HeadType::Outline));
        if numbered_head {
            if let Some(numbered) = self.apply_paragraph_numbering(Some(&comp), para, styles, 0) {
                comp = numbered;
            }
        }
        self.substitute_hf_field_markers(&mut comp, page_number);
        if para.controls.iter().any(|ctrl| {
            matches!(ctrl, Control::AutoNumber(an)
                if an.number_type == crate::model::control::AutoNumberType::Page)
        }) {
            self.substitute_page_auto_numbers_in_composed(para, &mut comp, page_number);
        }
        if para.controls.iter().any(|ctrl| {
            matches!(ctrl, Control::AutoNumber(an)
                if an.number_type == crate::model::control::AutoNumberType::TotalPage)
        }) {
            self.substitute_total_page_auto_numbers_in_composed(
                para,
                &mut comp,
                self.total_pages.get(),
            );
        }
        comp
    }

    /// 머리말/꼬리말 ComposedParagraph의 필드 마커를 실제 값으로 치환한다.
    /// - `\u{0015}` → 현재 쪽번호
    /// - `\u{0016}` → 총 쪽수
    /// - `\u{0017}` → 파일 이름
    ///
    /// 치환 결과는 `run.text` 가 아니라 `display_text` 에 넣고, 마커 하나를 제 런으로
    /// 떼어낸다. `text` 가 모델과 같은 글자 수를 유지해야 `char_start` 와 같은 공간에
    /// 있고, 그래야 히트테스트가 모델 오프셋을 돌려준다 — `convert_pua_display_text`
    /// 가 세운 규약과 같다 (Task #3216).
    fn substitute_hf_field_markers(&self, comp: &mut ComposedParagraph, page_number: u32) {
        let total = self.total_pages.get();
        let file_name = self.file_name.borrow();

        let field_value = |ch: char| -> Option<String> {
            match ch {
                '\u{0015}' => Some(page_number.to_string()),
                '\u{0016}' => Some(total.map_or_else(|| "…".to_owned(), |n| n.to_string())),
                '\u{0017}' => Some(file_name.clone()),
                _ => None,
            }
        };

        for line in &mut comp.lines {
            let mut new_runs = Vec::new();
            for run in &line.runs {
                if !run.text.chars().any(|ch| field_value(ch).is_some()) {
                    new_runs.push(run.clone());
                    continue;
                }
                // 마커마다 [앞 텍스트][필드][뒤 텍스트] 로 쪼갠다. 필드 런은 모델 1자에
                // 표시값 N자라, 캐럿이 필드 안으로 들어가지 않고 앞뒤로만 놓인다.
                // 조각은 자기 글자에 맞는 표시 텍스트를 새로 갖는다. 원본 런의
                // `display_text` 는 **런 전체**에 대해 만들어진 값이라(이 함수는
                // `convert_pua_display_text` 직후에 돌아간다) 그대로 물려주면 조각이
                // 남의 글자를 그린다. 형제 `substitute_page_auto_numbers_in_composed`도
                // 원본 marker 문자열은 보존하고 해당 문단의 표시 문자열을 다시 만든다.
                let mut plain = String::new();
                let push_plain = |new_runs: &mut Vec<_>, text: String| {
                    let mut piece = run.clone();
                    piece.display_text = Self::pua_display_for(&text);
                    piece.text = text;
                    new_runs.push(piece);
                };
                for ch in run.text.chars() {
                    let Some(value) = field_value(ch) else {
                        plain.push(ch);
                        continue;
                    };
                    if !plain.is_empty() {
                        push_plain(&mut new_runs, std::mem::take(&mut plain));
                    }
                    let mut field = run.clone();
                    field.text = ch.to_string();
                    field.display_text = Some(value);
                    new_runs.push(field);
                }
                if !plain.is_empty() {
                    push_plain(&mut new_runs, plain);
                }
            }
            line.runs = new_runs;
        }
    }

    /// PUA 표시 확장이 필요한 글자가 있으면 그 표시 문자열을, 없으면 `None` 을 준다.
    ///
    /// `convert_pua_display_text` 와 같은 규칙(`expand_pua_render_text`)을 쓰되 조각
    /// 단위로 다시 만든다 — 원본 런의 값을 잘라 쓸 수 없기 때문이다(표시 길이가 모델과
    /// 다르므로 모델 인덱스로 자를 수 없다).
    fn pua_display_for(text: &str) -> Option<String> {
        let expanded = crate::renderer::composer::expand_body_render_text(text);
        (expanded != text).then_some(expanded)
    }

    /// `AutoNumber(Page)` 컨트롤의 placeholder 문자만 현재 쪽번호로 치환한다.
    ///
    /// HWPX는 `<hp:autoNum numType="PAGE">` 뒤에 `<hp:fwSpace/>` 같은 공백 텍스트를
    /// 같은 문단에 둘 수 있다. 공백 run 전체를 쪽번호로 바꾸면 짝수 머리말처럼
    /// `쪽번호 + 전각공백 + 제목` 구조에서 쪽번호가 두 번 출력될 수 있으므로,
    /// 컨트롤 placeholder 한 글자만 치환한다.
    pub(crate) fn substitute_page_auto_numbers_in_composed(
        &self,
        para: &Paragraph,
        comp: &mut ComposedParagraph,
        page_number: u32,
    ) {
        // [#6986] 총쪽수도 함께 넘겨 한 번에 치환한다 — 따로 부르면 서로를 지운다.
        self.substitute_auto_numbers_in_composed(para, comp, page_number, self.total_pages.get());
    }

    /// `AutoNumber(TotalPage)` 컨트롤의 placeholder 문자를 문서 총 쪽수로 치환한다.
    ///
    /// HWP atno 컨트롤의 번호 종류(표 144) 값 6은 "총 쪽수" 필드다. 과거엔 파서가 이
    /// 값을 인식하지 못해 Page로 폴백했고, 렌더러도 Page 치환만 수행해서 꼬리말의
    /// 총 쪽수 상자가 현재 쪽번호와 같은 값을 두 번 표시했다 (예: "3/8" 이어야 할 것이
    /// "3/3"으로 표시).
    pub(crate) fn substitute_total_page_auto_numbers_in_composed(
        &self,
        para: &Paragraph,
        comp: &mut ComposedParagraph,
        total_pages: Option<u32>,
    ) {
        // [#6986] 현재 쪽번호도 함께 넘겨 한 번에 치환한다.
        self.substitute_auto_numbers_in_composed(
            para,
            comp,
            self.current_page_number.get(),
            total_pages,
        );
    }

    /// `AutoNumber(Page)` 와 `AutoNumber(TotalPage)` 를 **한 번에** 치환한다.
    ///
    /// [#6986] 둘을 따로 치환하면 안 된다 — 같은 런에 두 자리가 있으면 뒤 치환이
    /// `display_text` 를 `run.text` 에서 다시 만들면서 앞 치환을 버린다.
    pub(crate) fn substitute_auto_numbers_in_composed(
        &self,
        para: &Paragraph,
        comp: &mut ComposedParagraph,
        page_number: u32,
        total_pages: Option<u32>,
    ) {
        let mut replacements: Vec<(usize, String)> = Vec::new();
        for (an_type, value) in [
            (
                crate::model::control::AutoNumberType::Page,
                Some(page_number),
            ),
            (
                crate::model::control::AutoNumberType::TotalPage,
                total_pages,
            ),
        ] {
            if value == Some(0) {
                continue;
            }
            // [#8697] 컨트롤의 번호 모양(표 134)과 장식 문자를 본문 쪽번호 필드와 같은
            // 규칙으로 쓴다. 종전에는 늘 아라비아 숫자여서 로마 숫자 쪽번호가 「5」로 나왔다.
            for position in Self::resolve_auto_number_placeholder_addresses(para, an_type) {
                let text = value.map_or_else(
                    || "…".to_owned(),
                    |value| match para.controls.get(position.control_index) {
                        Some(Control::AutoNumber(number)) => {
                            crate::renderer::note_marker::page_number_display(number, value)
                                .unwrap_or_else(|| value.to_string())
                        }
                        _ => value.to_string(),
                    },
                );
                replacements.push((position.source, text));
            }
        }
        if replacements.is_empty() {
            return;
        }
        replacements.sort_unstable_by_key(|(pos, _)| *pos);
        replacements.dedup_by_key(|(pos, _)| *pos);
        Self::replace_composed_chars_with_display(comp, &replacements);
    }

    pub(crate) fn resolve_auto_number_placeholder_positions(
        para: &Paragraph,
        an_type: crate::model::control::AutoNumberType,
    ) -> Vec<usize> {
        Self::resolve_auto_number_placeholder_addresses(para, an_type)
            .into_iter()
            .map(|position| position.source)
            .collect()
    }

    fn is_auto_number_placeholder_char(ch: char) -> bool {
        ch == '\u{0015}' || ch.is_whitespace()
    }

    fn is_auto_number_placeholder_at(para: &Paragraph, text_chars: &[char], idx: usize) -> bool {
        if !text_chars
            .get(idx)
            .map_or(false, |ch| Self::is_auto_number_placeholder_char(*ch))
        {
            return false;
        }

        let Some(&current) = para.char_offsets.get(idx) else {
            return false;
        };
        let next = para
            .char_offsets
            .get(idx.saturating_add(1))
            .copied()
            .unwrap_or_else(|| para.char_count.saturating_sub(1));

        next.saturating_sub(current) >= 8
    }

    fn find_auto_number_placeholder_char(
        para: &Paragraph,
        text_chars: &[char],
        search_from: usize,
    ) -> Option<usize> {
        let preferred = text_chars
            .iter()
            .enumerate()
            .skip(search_from)
            .find(|(idx, _)| Self::is_auto_number_placeholder_at(para, text_chars, *idx))
            .map(|(idx, _)| idx);

        preferred.or_else(|| {
            if !para.char_offsets.is_empty() {
                return text_chars
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(idx, ch)| {
                        *idx >= search_from && Self::is_auto_number_placeholder_char(**ch)
                    })
                    .map(|(idx, _)| idx);
            }
            text_chars
                .iter()
                .enumerate()
                .skip(search_from)
                .find(|(_, ch)| Self::is_auto_number_placeholder_char(**ch))
                .map(|(idx, _)| idx)
        })
    }

    /// AutoNumber의 모델 placeholder 한 글자를 유지한 채 표시값만 바꾼다.
    ///
    /// 같은 문단에 명시적으로 넣은 쪽번호 필드(`U+0015`)가 있어도 AutoNumber 컨트롤이
    /// 가리키는 위치만 처리해야 한다. 모든 `U+0015`를 일괄 치환하면 명시 필드의
    /// `display_text` 규약을 깨고, 필드 뒤의 캐럿이 다시 표시 문자열 공간으로 밀린다.
    ///
    /// marker와 뒤 공백을 별도 run으로 자르면 각 run의 정수 폭 반올림 때문에 SVG의
    /// 소수 glyph advance와 다음 공백의 앵커가 어긋난다. 따라서 raw `text` 전체는
    /// 그대로 두고, 그 동일 모델 run의 `display_text`만 재구성한다. 모델 길이는
    /// 보존되며 SVG는 연속 표시 문자열의 문자별 정확한 advance를 사용한다.
    /// 모델 문자 위치 → 치환 문자열 목록을 **런 단위로 한 번에** 적용한다.
    ///
    /// [#6986] 종전에는 위치 하나마다 `display_text` 를 `run.text` 에서 **새로
    /// 만들었다.** 그래서 같은 런에 치환 자리가 둘이면 뒤 치환이 앞 치환을 통째로
    /// 버렸다 — 법령 HWPX 꼬리말의
    /// `<hp:t>- </hp:t><PAGE/><hp:t> / </hp:t><TOTAL_PAGE/><hp:t> -</hp:t>` 에서
    /// `PAGE` 치환이 사라져 `- / 187 -` 로 렌더된다(v0.8.3 회귀).
    ///
    /// 위치를 모아 한 번에 재구성하면 서로를 지우지 않는다.
    fn replace_composed_chars_with_display(
        comp: &mut ComposedParagraph,
        replacements: &[(usize, String)],
    ) -> bool {
        if replacements.is_empty() {
            return false;
        }
        let mut applied = false;
        for line in &mut comp.lines {
            let mut run_start = line.char_start;
            for run_idx in 0..line.runs.len() {
                let run_len = line.runs[run_idx].text.chars().count();
                let run_end = run_start + run_len;

                let mut in_run: Vec<(usize, &str)> = replacements
                    .iter()
                    .filter(|(pos, _)| *pos >= run_start && *pos < run_end)
                    .map(|(pos, rep)| (pos - run_start, rep.as_str()))
                    .collect();
                if !in_run.is_empty() {
                    in_run.sort_unstable_by_key(|(rel, _)| *rel);
                    let chars: Vec<char> = line.runs[run_idx].text.chars().collect();
                    // 번호 자리만 든 런은 표시 숫자의 언어별 글꼴을 사용한다. 원본
                    // 공백의 한글 슬롯을 유지하면 영문 슬롯에 저장된 숫자 글꼴이
                    // 사라지고, 글상자의 오른쪽 정렬 폭까지 달라진다.
                    let replacement_lang =
                        (chars.len() == 1 && in_run.len() == 1 && in_run[0].0 == 0)
                            .then(|| in_run[0].1.chars().next())
                            .flatten()
                            .map(crate::renderer::style_resolver::detect_lang_category);
                    let mut display = String::new();
                    let mut cursor = 0usize;
                    for (rel, rep) in in_run {
                        if rel >= chars.len() {
                            continue;
                        }
                        let plain: String = chars[cursor..rel].iter().collect();
                        display
                            .push_str(&crate::renderer::composer::expand_body_render_text(&plain));
                        display.push_str(rep);
                        cursor = rel + 1;
                    }
                    let tail: String = chars[cursor.min(chars.len())..].iter().collect();
                    display.push_str(&crate::renderer::composer::expand_body_render_text(&tail));
                    // `line.runs[run_idx].text` 는 marker 를 포함한 원 모델 문자열이다.
                    // 바꾸지 않아야 char_start/offset 이 표시 자릿수에 끌려가지 않는다.
                    line.runs[run_idx].display_text = Some(display);
                    if let Some(lang) = replacement_lang {
                        line.runs[run_idx].lang_index = lang;
                    }
                    applied = true;
                }
                run_start = run_end;
            }
        }
        applied
    }

    /// 페이지 배경 노드를 생성하여 tree에 추가한다.
    fn build_page_background(
        &self,
        tree: &mut PageRenderTree,
        layout: &PageLayoutInfo,
        page_border_fill: Option<&PageBorderFill>,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        hide_fill: bool,
    ) {
        // hide_fill: 커스텀 채우기(색/그라데이션/이미지)는 억제하되 흰 종이 바탕은 유지 (#2083).
        // [#5717] 구역정의 bit9(첫 쪽에만 배경)가 켜진 구역에서는 첫 쪽이 아니면
        // 커스텀 채우기 전체를 hide_fill 과 동일하게 억제한다(흰 종이 바탕 유지).
        // 성북구 실측: 한글은 남색 배경을 1쪽에만 칠한다 — rhwp 는 172쪽 전부였다.
        let hide_fill = hide_fill
            || (self.page_border_fill_first_page_only.get().1
                && !self.current_page_is_section_first.get());
        let (page_bg_color, page_bg_gradient, page_bg_image) = if hide_fill {
            (Some(0x00FFFFFF), None, None)
        } else if let Some(pbf) = page_border_fill {
            if pbf.border_fill_id > 0 {
                let bf_idx = (pbf.border_fill_id - 1) as usize;
                if let Some(bs) = styles.border_styles.get(bf_idx) {
                    // 색·그라데이션과 같은 구역 표시 조건을 소비한다. SHOW_ALL인
                    // 이미지 배경도 미주 등 뒤쪽에 새로 생긴 쪽에 유지해야 한다.
                    let img = {
                        bs.image_fill.as_ref().and_then(|img_fill| {
                            find_bin_data_bytes(bin_data_content, img_fill.bin_data_id).map(
                                |data| {
                                    crate::renderer::image_resolver::resolve_page_background_tone(
                                        PageBackgroundImage {
                                            data,
                                            fill_mode: img_fill.fill_mode,
                                            brightness: img_fill.brightness,
                                            contrast: img_fill.contrast,
                                            effect: img_fill.effect,
                                        },
                                    )
                                },
                            )
                        })
                    };
                    (bs.fill_color.or(Some(0x00FFFFFF)), bs.gradient.clone(), img)
                } else {
                    (Some(0x00FFFFFF), None, None)
                }
            } else {
                (Some(0x00FFFFFF), None, None)
            }
        } else {
            (Some(0x00FFFFFF), None, None)
        };

        let fill_area = if hide_fill {
            0 // 종이 바탕은 페이지 전체
        } else {
            page_border_fill
                .map(|pbf| (pbf.attr >> 3) & 0x03)
                .unwrap_or(0)
        };
        let bg_bbox = match fill_area {
            1 => BoundingBox::new(
                layout.body_area.x,
                layout.body_area.y,
                layout.body_area.width,
                layout.body_area.height,
            ),
            _ => BoundingBox::new(0.0, 0.0, layout.page_width, layout.page_height),
        };

        let bg_id = tree.next_id();
        let bg_node = RenderNode::new(
            bg_id,
            RenderNodeType::PageBackground(PageBackgroundNode {
                background_color: page_bg_color,
                border_color: None,
                border_width: 0.0,
                gradient: page_bg_gradient,
                image: page_bg_image,
            }),
            bg_bbox,
        );
        tree.root.children.push(bg_node);
    }

    /// 자동 쪽번호의 최종 글자 기준선(96dpi 등의 레이아웃 좌표)이다.
    /// 꼬리말 밴드의 아래끝은 종이 높이에서 아래쪽 여백을 뺀 선이다.
    /// 밴드가 있는 경우 꼬리말 여백만 바꾼 한컴 대조군에서는 쪽번호가 이동하지 않는다.
    fn footer_page_number_y(
        &self,
        layout: &PageLayoutInfo,
        footer_area: &LayoutRect,
        style: &TextStyle,
        source_hft: bool,
        source_descent_em: Option<f64>,
    ) -> f64 {
        let font_size = style.font_size;
        let margin_footer = (layout.page_height - (footer_area.y + footer_area.height)).max(0.0);
        let band_bottom = if margin_footer > 1e-6 {
            footer_area.y + margin_footer
        } else {
            // 꼬리말 밴드가 없으면 자동 번호는 남은 아래쪽 여백의 중앙을 쓴다.
            // 뺄셈으로 복구한0의 부동소수점 오차만 허용한다.
            footer_area.y + footer_area.height / 2.0
        };
        // 글상자 상단과 기준선을 혼용하지 않고 아래끝에서 기준선 여유를 뺀다.
        band_bottom - Self::page_number_descent(style, source_hft, source_descent_em)
    }

    /// 위쪽 자동 쪽번호의 최종 글자 기준선이다. 꼬리말 쪽의 거울이다.
    /// 한컴 Print는 글자 칸(1em)의 위끝을 머리말 밴드의 위끝(위쪽 여백 선)에 두고,
    /// 머리말 밴드가 없으면 위쪽 여백의 중앙에 둔다. 위쪽 10mm·머리말 30mm는 36.12pt,
    /// 위쪽 20mm·머리말 15mm는 64.44pt, 위쪽 25mm·머리말 0mm는 43.20pt(10pt 함초롬바탕)다.
    fn header_page_number_y(
        header_area: &LayoutRect,
        style: &TextStyle,
        source_hft: bool,
        source_descent_em: Option<f64>,
    ) -> f64 {
        let band_top = if header_area.height > 1e-6 {
            header_area.y
        } else {
            header_area.y / 2.0
        };
        band_top + style.font_size - Self::page_number_descent(style, source_hft, source_descent_em)
    }

    /// 자동 쪽번호 글자 칸의 기준선 아래 여유.
    /// 독립 한컴 Print의 HFT Type3 글상자는 em=1000, yMin=-200이다.
    /// TTF의 기존 기준선 여유를 HFT에도 쓰면 자동 번호가 약 0.133em 위에 놓인다.
    /// 미수록 TTF는 기존 여유를 유지한다. SFNT 하강 메트릭이 있는 경우
    /// 측정 원본의 값을 쓰며 출력용 대체 face의 메트릭으로 바꾸지 않는다.
    fn page_number_descent(
        style: &TextStyle,
        source_hft: bool,
        source_descent_em: Option<f64>,
    ) -> f64 {
        let font_size = style.font_size;
        if source_hft {
            font_size * 0.2
        } else {
            let face = super::style_resolver::primary_font_name(
                style
                    .metric_font_family
                    .as_deref()
                    .unwrap_or(&style.font_family),
            );
            let descent_em = source_descent_em
                .or_else(|| font_metrics_data::win_descent_em(face, style.bold, style.italic));
            font_size * descent_em.unwrap_or(1.0 / 3.0)
        }
    }

    fn page_number_baseline_y(
        &self,
        layout: &PageLayoutInfo,
        page_border_fill: Option<&PageBorderFill>,
        style: &TextStyle,
        source_hft: bool,
        source_descent_em: Option<f64>,
    ) -> Option<f64> {
        let pbf = page_border_fill.filter(|p| p.border_fill_id > 0)?;
        let paper_based = matches!(pbf.basis, PageBorderBasis::PaperBased);
        if paper_based {
            return None;
        }
        // 쪽 테두리 경로도 같은 아래쪽 여백 기준선을 소비한다.
        Some(self.footer_page_number_y(
            layout,
            &layout.footer_area,
            style,
            source_hft,
            source_descent_em,
        ))
    }

    fn build_page_borders(
        &self,
        tree: &mut PageRenderTree,
        layout: &PageLayoutInfo,
        page_border_fill: Option<&PageBorderFill>,
        styles: &ResolvedStyleSet,
    ) {
        // [#5717] 구역정의 bit8(첫 쪽에만 테두리)가 켜진 구역에서는 첫 쪽이 아니면
        // 쪽 테두리를 그리지 않는다. 꺼진 문서(코퍼스 [X,1,1] 테두리 11건)는 한글도
        // 전 쪽에 그리므로 현행 유지.
        if self.page_border_fill_first_page_only.get().0
            && !self.current_page_is_section_first.get()
        {
            return;
        }
        if let Some(pbf) = page_border_fill.filter(|p| p.border_fill_id > 0) {
            let bf_idx = (pbf.border_fill_id - 1) as usize;
            if let Some(bs) = styles.border_styles.get(bf_idx) {
                // 외곽선 위치 기준: PageBorderFill.basis (PaperBased/BodyBased).
                // 회귀 history:
                //   - task877: paper_based = (attr & 0x01) != 0 — sample16 정합, 시험지 회귀
                //   - #920: paper_based = (attr & 0x01) == 0 — 시험지 정합, sample16 회귀
                //   - #952: paper_based = true 전역 — 당시 모든 sample 정합 판정
                //   - #987: bfid 정정 + attr 존중 — 변환본 logo overlap 회귀 (#1006)
                // 정답: PageBorderFill.basis 를 직접 따른다.
                // HWP3 원본은 쪽 기준(BodyBased), HWP5/HWPX는 저장된 UI 기준에 따라
                // PaperBased/BodyBased를 분리한다.
                // 또한 머리말 conditional clip 제거 (그림 이동 시 외곽선 shrink 회귀 해소),
                // 꼬리말 clip 은 유지 (페이지 번호 외곽선 안쪽 회귀 해소 — PR #1011).
                // [Task #1029] PR #1003 cherry-pick `--theirs` 충돌 해소로 본 로직이
                // PR #987 attr 비트 해석으로 revert 되어 HWP3 native (attr=0) 만
                // body-edge 로 좁아진 시각 회귀 발생 — 본 task 에서 PR #1011 상태 복원.
                let paper_based = matches!(pbf.basis, PageBorderBasis::PaperBased);
                if std::env::var("RHWP_DEBUG_PAGE_BORDER").is_ok() {
                    eprintln!(
                        "PAGE_BORDER: attr=0x{:08x} bit0={} bit1={} bit2={} paper_based={} bfid={} spacing(L={},R={},T={},B={})",
                        pbf.attr, pbf.attr & 0x01, (pbf.attr >> 1) & 0x01, (pbf.attr >> 2) & 0x01,
                        paper_based, pbf.border_fill_id,
                        pbf.spacing_left, pbf.spacing_right, pbf.spacing_top, pbf.spacing_bottom,
                    );
                }
                let borders = &bs.borders;
                let rect = page_border_rect(pbf, layout, self.dpi);
                let (bx, by, bw, bh) = (rect.x, rect.y, rect.width, rect.height);

                let top_nodes =
                    create_border_line_nodes(tree.frame_mut(), &borders[2], bx, by, bx + bw, by);
                let bottom_nodes = create_border_line_nodes(
                    tree.frame_mut(),
                    &borders[3],
                    bx,
                    by + bh,
                    bx + bw,
                    by + bh,
                );
                let left_nodes =
                    create_border_line_nodes(tree.frame_mut(), &borders[0], bx, by, bx, by + bh);
                let right_nodes = create_border_line_nodes(
                    tree.frame_mut(),
                    &borders[1],
                    bx + bw,
                    by,
                    bx + bw,
                    by + bh,
                );
                for mut n in top_nodes
                    .into_iter()
                    .chain(bottom_nodes)
                    .chain(left_nodes)
                    .chain(right_nodes)
                {
                    if let RenderNodeType::Line(line) = &mut n.node_type {
                        // 독립 Print의 용지 테두리는 최소 한 장치 픽셀의
                        // 폭을 유지하면서 원래 분수 좌표에 coverage를 나눈다.
                        // 표 격자·일반 도형의 기존 화소 중심 정렬과 구분한다.
                        line.style.preserve_fractional_position = true;
                    }
                    tree.root.children.push(n);
                }
            }
        }
    }

    fn header_table_area_from_page_border(
        &self,
        layout: &PageLayoutInfo,
        page_border_fill: Option<&PageBorderFill>,
    ) -> Option<LayoutRect> {
        let pbf = page_border_fill.filter(|p| p.border_fill_id > 0)?;
        if !matches!(pbf.basis, PageBorderBasis::PaperBased) {
            return None;
        }

        let left = hwpunit_to_px(pbf.spacing_left as i32, self.dpi);
        let right = layout.page_width - hwpunit_to_px(pbf.spacing_right as i32, self.dpi);
        if right <= left {
            return None;
        }

        let mut area = layout.header_area;
        area.x = left;
        area.width = right - left;
        Some(area)
    }

    /// 확장 바탕쪽을 기존 렌더 트리에 추가한다 (외부 호출용).
    pub(crate) fn build_master_page_into(
        &self,
        tree: &mut PageRenderTree,
        active_master_page: Option<&MasterPage>,
        layout: &PageLayoutInfo,
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        section_index: usize,
        page_number: u32,
    ) {
        self.build_master_page(
            tree,
            active_master_page,
            layout,
            composed,
            styles,
            bin_data_content,
            section_index,
            page_number,
        );
    }

    /// 바탕쪽 영역 노드를 생성하여 tree에 추가한다.
    fn build_master_page(
        &self,
        tree: &mut PageRenderTree,
        active_master_page: Option<&MasterPage>,
        layout: &PageLayoutInfo,
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        section_index: usize,
        page_number: u32,
    ) {
        if let Some(mp) = active_master_page {
            // 영역 0×0 바탕쪽은 MEMO 컨트롤 오분류 방어용 가드 — 렌더링 skip
            if mp.text_width == 0 && mp.text_height == 0 {
                return;
            }
            if !mp.paragraphs.is_empty() {
                let previous_page_number = self.current_page_number.get();
                // HWPX masterPage@pageNumber/hasNumRef is not a reliable signal to suppress
                // inline autoNum(PAGE) controls. exam_social.hwpx uses pageNumber=0 and
                // hasNumRef=0 even though the bottom master-page table contains the visible
                // page number. Header duplicate page numbers are handled at the AutoNumber
                // placeholder level instead of disabling master-page numbering wholesale.
                self.current_page_number.set(page_number);
                let mp_id = tree.next_id();
                let physical_paper_area = LayoutRect {
                    x: 0.0,
                    y: 0.0,
                    width: layout.page_width,
                    height: layout.page_height,
                };
                let paper_area = layout.master_page_paper_frame(mp);
                let body_area = &layout.body_area;
                // HWP/HWPX에서 `PAGE` 기준은 물리 용지(PAPER)가 아니라 본문 영역 기준이다.
                // 바탕쪽은 본문보다 먼저 렌더링되므로 표 위치 계산용 현재 페이지 context를
                // 여기서 명시적으로 채워야 `vertRelTo=PAGE`, `horzRelTo=PAGE`가 올바르게 동작한다.
                self.prime_page_layout_env(layout);
                self.current_paper_origin_x.set(paper_area.x);
                let mut mp_node = RenderNode::new(
                    mp_id,
                    RenderNodeType::MasterPage,
                    layout_rect_to_bbox(&physical_paper_area),
                );
                // 바탕쪽 그룹에 provenance layer 부여 (#2318): layer 없는 자식(텍스트 라인 등)이
                // 상속받아 replay plane 분류에서 BehindText 상한이 적용된다.
                mp_node.layer = Some(RenderLayerInfo::new(None, 0, 0).for_master_page());
                // 바탕쪽 문단 렌더링: 컨트롤(표/도형/그림)은 compute_object_position으로 배치,
                // 텍스트 문단은 layout_paragraph로 배치
                // Master-page plain paragraphs belong to the declared text frame,
                // whose origin is the page's body margin (as for master column
                // separators). Paper-relative objects retain paper_area below.
                let text_area = LayoutRect {
                    x: body_area.x,
                    y: body_area.y,
                    width: hwpunit_to_px(mp.text_width as i32, self.dpi),
                    height: hwpunit_to_px(mp.text_height as i32, self.dpi),
                };
                let mut mp_y_offset = text_area.y;
                for (pi, para) in mp.paragraphs.iter().enumerate() {
                    let has_controls = !para.controls.is_empty();
                    if has_controls {
                        for (ci, ctrl) in para.controls.iter().enumerate() {
                            let layer = self.render_layer_from_master_control(
                                ctrl,
                                pi,
                                ci,
                                &physical_paper_area,
                                body_area,
                            );
                            let mut temp_parent = layer.map(|_| {
                                RenderNode::new(
                                    0,
                                    RenderNodeType::MasterPage,
                                    layout_rect_to_bbox(&physical_paper_area),
                                )
                            });
                            let target_node = temp_parent.as_mut().unwrap_or(&mut mp_node);
                            match ctrl {
                                Control::Shape(_) | Control::Equation(_) => {
                                    // [바탕쪽 col_area] 바탕쪽에는 단(column)·문단 흐름이
                                    // 없다. `Para`/`Column` 기준 가로 위치는 물리 용지가
                                    // 아니라 본문 텍스트 영역을 기준으로 해석해야 한다
                                    // (한컴 정합). col_area 로 paper_area 를 그대로 넘기면
                                    // Para-Left 개체가 용지 좌단(x=0), Para-Right 개체가
                                    // 용지 우단(x=용지폭)에 붙어 좌우 여백 밖으로 튄다
                                    // (머리말 쪽번호/홀수형 상자). 세로 기준은 기존 동작을
                                    // 보존하기 위해 용지 y/height 를 유지하고, 가로(x/width)
                                    // 만 본문 영역으로 교정한다. `Paper`/`Page` 기준은
                                    // compute_object_position 에서 paper_area/body_area 를
                                    // 직접 쓰므로 이 값에 영향받지 않는다.
                                    let master_col_area = LayoutRect {
                                        x: body_area.x,
                                        y: paper_area.y,
                                        width: body_area.width,
                                        height: paper_area.height,
                                    };
                                    self.layout_shape(
                                        tree.frame_mut(),
                                        target_node,
                                        &mp.paragraphs,
                                        pi,
                                        ci,
                                        section_index,
                                        styles,
                                        &master_col_area,
                                        body_area,
                                        &paper_area,
                                        paper_area.y,
                                        Alignment::Left,
                                        bin_data_content,
                                        &std::collections::HashMap::new(),
                                        false,
                                        None,
                                    );
                                }
                                Control::Picture(pic) => {
                                    let (pic_w, pic_h) = self.resolve_object_size(
                                        &pic.common,
                                        &paper_area,
                                        body_area,
                                        &paper_area,
                                    );
                                    let (pic_x, pic_y) = self.compute_object_position(
                                        &pic.common,
                                        pic_w,
                                        pic_h,
                                        &physical_paper_area,
                                        &physical_paper_area,
                                        body_area,
                                        &paper_area,
                                        mp_y_offset,
                                        Alignment::Left,
                                    );
                                    let pic_area = super::layout::LayoutRect {
                                        x: pic_x,
                                        y: pic_y,
                                        width: pic_w,
                                        height: pic_h,
                                    };
                                    let mut positioned = (**pic).clone();
                                    positioned.common.horizontal_offset = 0;
                                    positioned.common.vertical_offset = 0;
                                    positioned.common.horz_rel_to = HorzRelTo::Para;
                                    positioned.common.vert_rel_to = VertRelTo::Para;
                                    positioned.common.horz_align = HorzAlign::Left;
                                    positioned.common.vert_align = VertAlign::Top;
                                    self.layout_picture(
                                        tree.frame_mut(),
                                        target_node,
                                        &positioned,
                                        &pic_area,
                                        bin_data_content,
                                        Alignment::Left,
                                        Some(section_index),
                                        // [#4334] 바탕쪽 문단/컨트롤 로컬 인덱스(pi/ci) — 이전에는
                                        // None 이라 stableIndex 가 next_id() 폴백에 의존했다.
                                        // Control::Table/Shape 분기(위)가 이미 이 pi/ci 를
                                        // object_stable_index 계산에 쓰던 것과 같은 값.
                                        Some(pi),
                                        Some(ci),
                                        None, // [Task #1151 v4] cell_ctx: 바탕쪽 picture 는 셀 중첩 없음
                                        styles,
                                    );
                                }
                                Control::Table(t) => {
                                    let alignment = styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map(|s| s.alignment)
                                        .unwrap_or(Alignment::Left);
                                    // 바탕쪽 표: PAPER 기준은 paper_area, PAGE 기준은 위에서 설정한
                                    // current_body_area를 통해 본문 영역으로 계산된다.
                                    self.layout_table(
                                        tree.frame_mut(),
                                        target_node,
                                        t,
                                        section_index,
                                        styles,
                                        0,
                                        &physical_paper_area,
                                        0.0,
                                        bin_data_content,
                                        None,
                                        0,
                                        Some((pi, ci)),
                                        alignment,
                                        None,
                                        0.0,
                                        0.0,
                                        None,
                                        None,
                                        None,
                                        None,
                                        false,
                                        false,
                                        0.0,
                                        None,
                                        Self::standalone_table_char_border_fill(
                                            Some(para),
                                            t,
                                            styles,
                                        ),
                                    );
                                }
                                Control::ColumnDef(definition) => {
                                    for mut line in column_separators::master_page_lines(
                                        mp, definition, layout, self.dpi,
                                    ) {
                                        line.section_index = Some(section_index);
                                        line.para_index = Some(pi);
                                        line.control_index = Some(ci);
                                        let bbox = line.ink_bbox();
                                        target_node.children.push(RenderNode::new(
                                            tree.next_id(),
                                            RenderNodeType::Line(line),
                                            bbox,
                                        ));
                                    }
                                }
                                _ => {}
                            }
                            if let (Some(layer), Some(temp_parent)) = (layer, temp_parent.as_mut())
                            {
                                Self::push_layered_paper_children(
                                    &mut mp_node.children,
                                    temp_parent,
                                    layer,
                                );
                            }
                        }
                    }
                    // 글이 있는 문단과 빈 문단은 글 영역에 vpos 기준으로 놓는다. 개체만 든 문단은
                    // 글을 그리지 않고, 글자처럼 취급한 개체가 든 문단은 위 개체 배치가 맡는다.
                    let lays_text = if has_controls {
                        !para.text.is_empty()
                            && !para.controls.iter().any(Control::is_treat_as_char_object)
                    } else {
                        true
                    };
                    if lays_text {
                        let mut comp =
                            crate::renderer::composer::compose_paragraph_in_context(para, styles);
                        self.substitute_hf_field_markers(&mut comp, page_number);
                        // 저장본은 바탕쪽 번호를 마커 대신 자동 번호 컨트롤로 읽는다.
                        self.substitute_auto_numbers_in_composed(
                            para,
                            &mut comp,
                            page_number,
                            self.total_pages.get(),
                        );
                        // 바탕쪽 탭은 레이아웃 위치 지정용이므로 탭 리더를 그리지 않음
                        comp.tab_extended.clear();
                        // LINE_SEG vpos로 문단 시작 y 결정 (빈 문단 건너뜀 보상)
                        if let Some(first_ls) = para.line_segs.first() {
                            let vpos_y =
                                text_area.y + hwpunit_to_px(first_ls.vertical_pos, self.dpi);
                            if vpos_y > mp_y_offset {
                                mp_y_offset = vpos_y;
                            }
                        }
                        mp_y_offset = self.layout_paragraph(
                            tree.frame_mut(),
                            &mut mp_node,
                            para,
                            Some(&comp),
                            styles,
                            &text_area,
                            mp_y_offset,
                            0,
                            usize::MAX - pi,
                            None,
                            None, // 바탕쪽 컨텍스트 — wrap zone 무관
                        );
                    }
                }
                // Hancom prepares master-page furniture through object order, not raw XML
                // order: text-wrap plane, zOrder, then stable source index.
                Self::sort_paper_render_nodes(&mut mp_node.children);
                if mp.page_front {
                    // 맨 위로 보내기 바탕쪽의 모든 노드를 본문 위 plane으로 보낸다.
                    fn mark_front(node: &mut RenderNode) {
                        if let Some(layer) = node.layer.as_mut().filter(|layer| layer.master_page) {
                            layer.master_front = true;
                        }
                        node.children.iter_mut().for_each(mark_front);
                    }
                    mark_front(&mut mp_node);
                }
                tree.root.children.push(mp_node);
                self.prime_page_layout_env(layout);
                self.current_page_number.set(previous_page_number);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    /// 머리말·꼬리말에 직접 놓인 부동 그림.
    ///
    /// [#6608] 머리말·꼬리말 안 개체는 그 틀(`area`)이 배치 기준이다 — 용지(`Paper`)·
    /// 쪽(`Page`) 기준도 물리 용지나 본문 영역이 아니라 틀 원점에서 오프셋을 잰다.
    /// `pic-in-head-02.hwp` 머리말 그림(`PAPER`, 오프셋 (245, 1066)HU)을 한/글은
    /// 틀 원점 (왼쪽 여백 75.6, 위 여백 37.8)px 에서 재 (78.68, 51.94)px 에 그리는데,
    /// 종전엔 용지 (0, 0) 에서 재 (3.3, 14.2)px 였다 — 6쪽 전부 쪽 여백만큼 어긋났다.
    /// 실측은 `PAPER` 만 있고 `Page` 는 같은 틀로 푼다(본문 영역은 머리말 안에서 뜻이 없다).
    fn layout_header_footer_picture(
        &self,
        tree: &mut PageLayoutContext,
        area_node: &mut RenderNode,
        pic: &crate::model::image::Picture,
        area: &LayoutRect,
        para_y: f64,
        bin_data_content: &[BinDataContent],
        outer_section_index: Option<usize>,
        inner_para_index: usize,
        inner_control_index: usize,
        outer_hf_ref: Option<crate::renderer::render_tree::HeaderFooterImageRef>,
        // [#6284] 캡션 문단 조판에 필요하다.
        styles: &ResolvedStyleSet,
    ) {
        let rotation = pic.shape_attr.rotation_angle.rem_euclid(360);
        let uses_rotated_frame = rotation != 0
            && pic.shape_attr.current_width > 0
            && pic.shape_attr.current_height > 0
            && pic.common.width > 0
            && pic.common.height > 0;
        let (pic_width_hu, pic_height_hu) = if uses_rotated_frame {
            (
                pic.shape_attr.current_width as i32,
                pic.shape_attr.current_height as i32,
            )
        } else {
            picture_display_size_hu(pic)
        };
        let frame_width = if uses_rotated_frame {
            hwpunit_to_px(pic.common.width as i32, self.dpi)
        } else {
            hwpunit_to_px(pic_width_hu, self.dpi)
        };
        let frame_height = if uses_rotated_frame {
            hwpunit_to_px(pic.common.height as i32, self.dpi)
        } else {
            hwpunit_to_px(pic_height_hu, self.dpi)
        };

        let (frame_x, frame_y) = self.compute_object_position(
            &pic.common,
            frame_width,
            frame_height,
            area,
            area,
            area,
            area,
            para_y,
            Alignment::Left,
        );
        let mut positioned = pic.clone();
        positioned.common.horizontal_offset = 0;
        positioned.common.vertical_offset = 0;
        positioned.common.horz_rel_to = HorzRelTo::Para;
        positioned.common.vert_rel_to = VertRelTo::Para;
        positioned.common.horz_align = HorzAlign::Left;
        positioned.common.vert_align = VertAlign::Top;
        let pic_container = LayoutRect {
            x: frame_x,
            y: frame_y,
            width: frame_width,
            height: frame_height,
        };
        self.layout_picture_full(
            tree,
            area_node,
            &positioned,
            &pic_container,
            bin_data_content,
            Alignment::Left,
            outer_section_index,
            Some(inner_para_index),
            Some(inner_control_index),
            outer_hf_ref,
            None,
            styles,
        );
    }

    /// 머리말 영역 노드를 생성하여 tree에 추가한다.
    fn build_header(
        &self,
        tree: &mut PageRenderTree,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        layout: &PageLayoutInfo,
        bin_data_content: &[BinDataContent],
        page_border_fill: Option<&PageBorderFill>,
    ) {
        self.current_page_number.set(page_content.page_number);
        let header_id = tree.next_id();
        let mut header_node = RenderNode::new(
            header_id,
            RenderNodeType::Header,
            layout_rect_to_bbox(&layout.header_area),
        );
        // 감추기 플래그가 설정된 페이지는 머리말 내용을 렌더링하지 않음
        let hidden = self
            .hidden_header_footer
            .borrow()
            .contains(&(page_content.page_index, true));
        if !hidden {
            if let Some(hf_ref) = &page_content.active_header {
                {
                    if let Some(ctrl) = crate::renderer::pagination::resolve_header_footer_control(
                        paragraphs, hf_ref,
                    ) {
                        if let Control::Header(header) = ctrl {
                            let header_table_area =
                                self.header_table_area_from_page_border(layout, page_border_fill);
                            // [Task #825] 머리말 그림 hit-test marker.
                            let outer_ref = crate::renderer::render_tree::HeaderFooterImageRef {
                                outer_para_index: hf_ref.para_index,
                                outer_control_index: hf_ref.control_index,
                                kind: crate::renderer::render_tree::HeaderFooterKind::Header,
                            };
                            self.layout_header_footer_paragraphs(
                                tree.frame_mut(),
                                &mut header_node,
                                &header.paragraphs,
                                composed,
                                styles,
                                &layout.header_area,
                                header_table_area.as_ref(),
                                page_content.page_index,
                                page_content.page_number,
                                bin_data_content,
                                Some(hf_ref.source_section_index),
                                Some(outer_ref),
                                true,
                                header.list_attr,
                                header.text_height,
                            );
                        }
                    }
                }
            }
        }
        // Header bbox를 자식 노드 범위까지 확장 + 셀 클리핑 해제
        // (머리말 표 셀 내 Shape가 header_area 밖에 배치될 수 있음)
        Self::expand_bbox_to_children(&mut header_node);
        Self::disable_cell_clip_recursive(&mut header_node);
        // [Task #825] 머리말 안 모든 ImageNode 에 header_footer_ref 부여 + 인덱스 정규화.
        // TAC 인라인 picture 는 layout_paragraph 경로에서 para_index = usize::MAX - i 로
        // 인코딩되어 ImageNode 에 저장되므로, 본 후처리로 inner para idx 회복.
        if let Some(hf_ref) = &page_content.active_header {
            let outer_ref = crate::renderer::render_tree::HeaderFooterImageRef {
                outer_para_index: hf_ref.para_index,
                outer_control_index: hf_ref.control_index,
                kind: crate::renderer::render_tree::HeaderFooterKind::Header,
            };
            Self::propagate_header_footer_ref(
                &mut header_node,
                &outer_ref,
                hf_ref.source_section_index,
            );
        }
        tree.root.children.push(header_node);
    }

    /// Preserve source provenance without rewriting shape layout/cache keys.
    /// Images retain their existing header/footer editing address normalization.
    fn propagate_header_footer_ref(
        node: &mut RenderNode,
        outer_ref: &crate::renderer::render_tree::HeaderFooterImageRef,
        section_index: usize,
    ) {
        node.header_footer_source = Some((section_index, outer_ref.clone()));
        // CaptionOwner currently describes body controls, not an HF subList.
        // Do not publish an internal key (or a fabricated body address) as owner.
        if let RenderNodeType::TextLine(line) = &mut node.node_type {
            line.caption_owner = None;
        }
        if let RenderNodeType::Image(img) = &mut node.node_type {
            // TAC 경로 인코딩 회복: para_index 가 MAX 근처면 usize::MAX - i 로 저장된 것.
            if let Some(pi) = img.para_index {
                if pi >= usize::MAX - 1024 {
                    img.para_index = Some(usize::MAX - pi);
                }
            }
            img.section_index = Some(section_index);
            img.header_footer_ref = Some(outer_ref.clone());
        }
        for child in node.children.iter_mut() {
            Self::propagate_header_footer_ref(child, outer_ref, section_index);
        }
    }

    /// 노드의 bbox를 자식 노드 범위까지 확장
    fn expand_bbox_to_children(node: &mut RenderNode) {
        let mut min_x = node.bbox.x;
        let mut min_y = node.bbox.y;
        let mut max_x = node.bbox.x + node.bbox.width;
        let mut max_y = node.bbox.y + node.bbox.height;
        for child in &node.children {
            min_x = min_x.min(child.bbox.x);
            min_y = min_y.min(child.bbox.y);
            max_x = max_x.max(child.bbox.x + child.bbox.width);
            max_y = max_y.max(child.bbox.y + child.bbox.height);
        }
        node.bbox.x = min_x;
        node.bbox.y = min_y;
        node.bbox.width = max_x - min_x;
        node.bbox.height = max_y - min_y;
    }

    /// 자식 노드의 TableCell clip을 재귀적으로 해제
    fn disable_cell_clip_recursive(node: &mut RenderNode) {
        if let RenderNodeType::TableCell(ref mut tc) = node.node_type {
            tc.clip = false;
        }
        for child in &mut node.children {
            Self::disable_cell_clip_recursive(child);
        }
    }

    /// 꼬리말 영역 노드를 생성하여 반환한다.
    fn build_footer(
        &self,
        tree: &mut PageLayoutContext,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        layout: &PageLayoutInfo,
        bin_data_content: &[BinDataContent],
    ) -> RenderNode {
        self.current_page_number.set(page_content.page_number);
        let footer_id = tree.next_id();
        let mut footer_node = RenderNode::new(
            footer_id,
            RenderNodeType::Footer,
            layout_rect_to_bbox(&layout.footer_area),
        );
        // 감추기 플래그가 설정된 페이지는 꼬리말 내용을 렌더링하지 않음
        let hidden = self
            .hidden_header_footer
            .borrow()
            .contains(&(page_content.page_index, false));
        // [#6186] 꼬리말 subList 의 세로 정렬.
        // LIST_HEADER `list_attr` bit 21~22 (0=위 1=가운데 2=아래) — 표 셀과 같은 규약이며
        // HWP5(`parser/control.rs`)·HWPX(`parser/hwpx/section.rs` 의 `2 << 21`) 양쪽이
        // 같은 자리에 싣는다.
        let mut footer_valign: u32 = 0;
        let mut footer_line_bottom = f64::MIN;
        if !hidden {
            if let Some(hf_ref) = &page_content.active_footer {
                {
                    if let Some(ctrl) = crate::renderer::pagination::resolve_header_footer_control(
                        paragraphs, hf_ref,
                    ) {
                        if let Control::Footer(footer) = ctrl {
                            footer_valign = (footer.list_attr >> 21) & 0x03;
                            // [Task #825] 꼬리말 그림 hit-test marker.
                            let outer_ref = crate::renderer::render_tree::HeaderFooterImageRef {
                                outer_para_index: hf_ref.para_index,
                                outer_control_index: hf_ref.control_index,
                                kind: crate::renderer::render_tree::HeaderFooterKind::Footer,
                            };
                            footer_line_bottom = self.layout_header_footer_paragraphs(
                                tree,
                                &mut footer_node,
                                &footer.paragraphs,
                                composed,
                                styles,
                                &layout.footer_area,
                                None,
                                page_content.page_index,
                                page_content.page_number,
                                bin_data_content,
                                Some(hf_ref.source_section_index),
                                Some(outer_ref),
                                false,
                                footer.list_attr,
                                footer.text_height,
                            );
                        }
                    }
                }
            }
        }
        // [#6186] 꼬리말 글을 밴드 안에서 세로 정렬한다. 종전에는 `y_offset = area.y` 로
        // 무조건 밴드 맨 위에 놓아, `vertAlign="BOTTOM"` 문서의 쪽번호가 21.8px 위에
        // 그려졌다(156755659: 겹쳐 놓인 글상자 `2 - 2` 와 두 줄로 갈라져 보인다).
        //
        // 글이 놓이는 밴드의 **아래끝은 아래쪽 여백 선**이다. `footer_area` 는 본문
        // 하단부터 **꼬리말 여백 선**까지라 아래쪽 여백만큼 더 길다(이 문서: 56.7px 대
        // 실제 37.8px — 용지 84188 / footer 2834 / bottom 4251 HU). 그 아래끝으로
        // 정렬하면 19px 더 내려간다. `margin_footer` 는 `footer_page_number_y`
        // (Task #1728)가 쓰는 것과 같은 관용구로 되찾는다.
        if footer_valign > 0 && !footer_node.children.is_empty() {
            let margin_footer =
                (layout.page_height - (layout.footer_area.y + layout.footer_area.height)).max(0.0);
            let band_bottom = layout.footer_area.y + margin_footer;
            let content_bottom = footer_node
                .children
                .iter()
                .map(|c| c.bbox.y + c.bbox.height)
                .fold(f64::MIN, f64::max)
                // 그린 글리프가 없는 공백 줄도 줄 상자를 차지한다(쪽번호 아래 띠 도형만
                // 그려진 문단의 공백 줄이 내용 아래끝이다).
                .max(footer_line_bottom);
            let slack = band_bottom - content_bottom;
            // 내용이 밴드보다 크면 종전대로 위에서 시작한다 — 위로 밀어 올리지 않는다.
            let dy = if slack > 0.0 {
                if footer_valign == 1 {
                    slack / 2.0
                } else {
                    slack
                }
            } else {
                0.0
            };
            if dy > 0.05 {
                for child in footer_node.children.iter_mut() {
                    Self::translate_subtree_y(child, dy);
                }
            }
        }
        Self::expand_bbox_to_children(&mut footer_node);
        Self::disable_cell_clip_recursive(&mut footer_node);
        // [Task #825] 꼬리말 안 모든 ImageNode 에 header_footer_ref 부여 + 인덱스 정규화.
        if let Some(hf_ref) = &page_content.active_footer {
            let outer_ref = crate::renderer::render_tree::HeaderFooterImageRef {
                outer_para_index: hf_ref.para_index,
                outer_control_index: hf_ref.control_index,
                kind: crate::renderer::render_tree::HeaderFooterKind::Footer,
            };
            Self::propagate_header_footer_ref(
                &mut footer_node,
                &outer_ref,
                hf_ref.source_section_index,
            );
        }
        footer_node
    }

    /// 쪽 번호를 렌더링한다.
    fn build_page_number(
        &self,
        tree: &mut PageRenderTree,
        footer_node: &mut RenderNode,
        page_content: &PageContent,
        styles: &ResolvedStyleSet,
        layout: &PageLayoutInfo,
        page_border_fill: Option<&PageBorderFill>,
    ) {
        // 감추기(PageHide)에서 쪽 번호 감추기가 설정되어 있으면 건너뜀
        if let Some(ref ph) = page_content.page_hide {
            if ph.hide_page_num {
                return;
            }
        }
        if let Some(pnp) = &page_content.page_number_pos {
            if pnp.position == 0 {
                return;
            }
            let page_num_text = format_page_number(
                page_content.page_number,
                pnp.format,
                pnp.prefix_char,
                pnp.suffix_char,
                pnp.dash_char,
                pnp.user_symbol,
            );
            let target_area = match pnp.position {
                1..=3 | 7 | 9 => &layout.header_area,
                _ => &layout.footer_area,
            };

            // [#3048] 스타일이 없는 pgnp 의 기본 크기는 10pt 이다. 문서에
            // `쪽 번호` 스타일이 있으면 그 글자 모양을 사용한다. 원본 PDF 의
            // #7336 쪽번호는 HCRDotum 인데, 고정 `바탕`은 폭·획·세로 위치를
            // 모두 다르게 그렸다.
            const PAGE_NUMBER_PT: f64 = 10.0;
            let page_number_style_id = styles
                .page_number_char_style_id
                .filter(|&id| styles.char_styles.get(id).is_some());
            // 쪽번호도 본문과 같은 글자모양을 소비한다. 굵게·장평·자간과
            // 선언 글꼴 메트릭을 빼면 폭 측정과 실제 glyph가 원본 계약을 잃는다.
            // 숫자·장식은 기존과 같이 영문 슬롯(1)의 스타일로 잰 뒤 그대로 칠한다.
            // HWP3의 8바이트 쪽번호 제어에는 글꼴 지정이 없다. 독립 한컴 Print의
            // 기본 생성 번호는 Haansoft Batang을 쓴다. 모호한 `바탕` 이름으로 두면
            // Windows Batang 설치 여부에 따라 다른 줄표 폭·윤곽을 선택한다.
            // 명시한 쪽번호 스타일은 그대로 우선하며 측정과 paint의 기본 소유자만 맞춘다.
            let default_font_family = if styles.source_hwp3_native {
                "Haansoft Batang"
            } else {
                "바탕"
            };
            let mut page_num_style = page_number_style_id
                .map(|id| resolved_to_text_style(styles, id as u32, 1))
                .unwrap_or_else(|| TextStyle {
                    font_family: default_font_family.to_string(),
                    font_size: PAGE_NUMBER_PT * self.dpi / 72.0,
                    ..Default::default()
                });
            if page_num_style.font_family.is_empty() {
                page_num_style.font_family = default_font_family.to_string();
            }
            if page_num_style.font_size <= 0.0 {
                page_num_style.font_size = PAGE_NUMBER_PT * self.dpi / 72.0;
            }
            let font_size = page_num_style.font_size;
            let source_descent_em = font_metrics_data::source_descent_em(
                super::style_resolver::primary_font_name(
                    page_num_style
                        .metric_font_family
                        .as_deref()
                        .unwrap_or(&page_num_style.font_family),
                ),
                page_num_style.bold,
                page_num_style.italic,
            );
            // 글줄 정보가 없는 HFT 자동 번호의 숫자·장식은 정렬에 쓴 원본
            // 전진폭으로 그린다. 본문의 저장 줄·기존 글꼴 선택에는 적용하지 않는다.
            page_num_style.fixed_glyph_advances = styles.page_number_font_is_hft;
            // 자동 번호는 저장 본문 줄의 원점을 쓰지 않고 위 target_area에서
            // 독립 배치한다. 본문 HFT의 종이 CTM을 다시 적용하지 않는다.
            page_num_style.hft_print_frame = false;
            page_num_style.source_dc_frame = false;

            // [#3048] 폭은 실제 폰트 메트릭으로 잰다. 종전 `문자수 × 크기 × 0.6` 은
            // 장식 공백이 든 `- 1 -`(5자)을 30pt 로 과대평가해(실측 24.8pt) 가운데·
            // 오른쪽 정렬 위치를 약 2pt 왼쪽으로 밀었다. 아래 TextRunNode 가 쓰는
            // 스타일과 **같은 값**으로 재야 측정과 렌더가 어긋나지 않는다.
            let text_width = estimate_text_width(&page_num_text, &page_num_style);

            let is_odd_page = page_content.page_number % 2 == 1;
            let x = match pnp.position {
                1 | 4 => target_area.x,
                3 | 6 => target_area.x + target_area.width - text_width,
                2 | 5 => target_area.x + (target_area.width - text_width) / 2.0,
                // 바깥쪽: 홀수쪽→오른쪽, 짝수쪽→왼쪽
                7 | 8 => {
                    if is_odd_page {
                        target_area.x + target_area.width - text_width
                    } else {
                        target_area.x
                    }
                }
                // 안쪽: 홀수쪽→왼쪽, 짝수쪽→오른쪽
                9 | 10 => {
                    if is_odd_page {
                        target_area.x
                    } else {
                        target_area.x + target_area.width - text_width
                    }
                }
                _ => target_area.x + (target_area.width - text_width) / 2.0,
            };

            // 자동 쪽번호는 아래쪽 여백 선·위쪽 여백 선을 기준으로 배치한다.
            let border_drawn = !page_content
                .page_hide
                .as_ref()
                .map(|ph| ph.hide_border)
                .unwrap_or(false);
            let is_footer = !matches!(pnp.position, 1..=3 | 7 | 9);
            let footer_center = if is_footer {
                self.footer_page_number_y(
                    layout,
                    target_area,
                    &page_num_style,
                    styles.page_number_font_is_hft,
                    source_descent_em,
                )
            } else {
                Self::header_page_number_y(
                    target_area,
                    &page_num_style,
                    styles.page_number_font_is_hft,
                    source_descent_em,
                )
            };
            // 본문 기준 테두리 경로도 공통 쪽번호 기준선을 사용한다.
            // 종이 기준 테두리·감추기 여부로 별도의 글자 원점을 만들지 않는다.
            let y = if is_footer {
                self.page_number_baseline_y(
                    layout,
                    page_border_fill,
                    &page_num_style,
                    styles.page_number_font_is_hft,
                    source_descent_em,
                )
                .filter(|_| border_drawn)
                .unwrap_or(footer_center)
            } else {
                footer_center
            };
            // 줄과 글자 상자는 같은 최종 기준선을 공유한다.
            // 글꼴 이름이나 각주 유무에 따른 임시 이동은 적용하지 않는다.
            let run_y = y - font_size;

            let line_id = tree.next_id();
            let mut line_node = RenderNode::new(
                line_id,
                RenderNodeType::TextLine(TextLineNode::new(font_size * 1.2, font_size)),
                BoundingBox::new(x, y - font_size, text_width, font_size * 1.2),
            );

            let run_id = tree.next_id();
            if is_footer
                && page_number_style_id.is_none()
                && !styles.source_hwp3_native
                && !self.profile.get().hangul2024_layout()
                && layout.page_height - (target_area.y + target_area.height) > 1e-6
            {
                // 꼬리말 밴드는 아래쪽 여백만큼 높다. 논리 상자와 별도로
                // Print의 글자 기준선에 필요한 원본 여백을 전달한다.
                tree.frame_mut().implicit_print_footer_number = Some((run_id, target_area.height));
            }
            let run_node = RenderNode::new(
                run_id,
                RenderNodeType::TextRun(TextRunNode {
                    text: page_num_text,
                    style: page_num_style,
                    char_shape_id: None,
                    para_shape_id: None,
                    section_index: None,
                    para_index: None,
                    char_start: None,
                    cell_context: None,
                    is_para_end: true,
                    is_line_break_end: false,
                    rotation: 0.0,
                    is_vertical: false,
                    char_overlap: None,
                    border_fill_id: 0,
                    baseline: font_size,
                    field_marker: FieldMarkerType::None,
                    layout_positions: None,
                    display_text: None,
                }),
                BoundingBox::new(x, run_y, text_width, font_size),
            );
            line_node.children.push(run_node);

            match pnp.position {
                1..=3 | 7 | 9 => tree.root.children.push(line_node),
                _ => footer_node.children.push(line_node),
            }
        }
    }

    /// 단별 콘텐츠를 레이아웃하여 body_node에 추가한다.
    #[allow(clippy::too_many_arguments)]
    fn build_columns(
        &self,
        tree: &mut PageLayoutContext,
        body_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        measured_tables: &[MeasuredTable],
        layout: &PageLayoutInfo,
        outline_numbering_id: u16,
        wrap_around_paras: &[super::pagination::WrapAroundPara],
    ) -> footnote_frames::BodyFlowBottoms {
        let mut body_flow_bottoms = footnote_frames::BodyFlowBottoms::new(layout.body_area.y);
        let mut prev_zone_y_end: f64 = 0.0;
        let mut current_zone_start_y: f64 = 0.0;
        let mut last_zone_y_offset: f64 = -1.0;
        // [Task #866 v2 Stage 3] zone 별 단 구분선 렌더용. 페이지 내 다단 zone 의 ColumnDef
        // (예: pi=2 의 2단/구분선 type=7) 를 반영하고, [Task #1333] 이후 단 구분선은
        // 이 zone emit 경로 하나에서 그린다.
        let mut prev_zone_layout_for_sep: Option<PageLayoutInfo> = None;
        let mut prev_zone_sep_y_start: f64 = 0.0;
        let mut prev_zone_sep_y_end: f64 = 0.0;
        // [Task #853/#866] 직전 zone 의 "디자인 spacing"(1단 ColumnDef 의 `간격`, 다단은 0).
        // 한컴은 zone 전환 시 (이전 zone 디자인 spacing /2)+(새 zone /2) 만큼 세로 여백을
        // 둔다(shortcut.hwp 1쪽 헤더 띠 ColumnDef 간격=10mm → 제목↔헤더 5mm, 헤더↔본문 5mm).
        // pagination 측 process_multicolumn_break 의 동작과 동일 시멘틱.
        let design_spacing_of = |para_idx: usize| -> f64 {
            paragraphs
                .get(para_idx)
                .and_then(|p| {
                    p.controls.iter().find_map(|c| match c {
                        Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 => {
                            Some(hwpunit_to_px(cd.spacing as i32, self.dpi))
                        }
                        Control::ColumnDef(_) => Some(0.0),
                        _ => None,
                    })
                })
                .unwrap_or(0.0)
        };
        let mut prev_zone_design_px: f64 = 0.0;
        let mut prev_zone_was_solo: bool = false;
        let mut prev_zone_was_multi: bool = false;
        // [Task #866 v3 Stage 1] 직전 zone 이 헤더 띠(TAC wrap=TopAndBottom 표만 보유) 였으면
        // solo_zone_pad 의 leaving 분기를 제외 (typeset.rs::leaving_is_header_band 와 동일).
        let mut prev_zone_was_header_band: bool = false;
        let mut zone_start_col_idx = 0;

        // 다단 레이아웃: body_area 전체에 걸치는 TopAndBottom 개체의 예약 높이
        // (한 단에만 할당되더라도 모든 단에 적용)
        // 단 하나짜리 영역이 위아래로 쌓인 쪽(다단 나누기로 1단 영역만 바뀐 쪽)은 단이 나란히
        // 서지 않으므로 전폭 예약 대상이 아니다. 문단 기준 표를 단 위끝에서 잰 예약이 앞
        // 본문을 표 높이만큼 밀어낸다.
        let has_side_by_side_columns = page_content
            .column_contents
            .iter()
            .any(|column| column.column_index > 0);
        let body_wide_reserved: Vec<(usize, f64)> =
            if page_content.column_contents.len() > 1 && has_side_by_side_columns {
                self.calculate_body_wide_shape_reserved(
                    paragraphs,
                    &page_content.column_contents,
                    &layout.body_area,
                )
            } else {
                Vec::new()
            };

        *self.page_spanning_float_frames.borrow_mut() =
            self.collect_page_spanning_float_frames(paragraphs, page_content, layout, styles);

        for (col_content_idx, col_content) in page_content.column_contents.iter().enumerate() {
            let zone_layout = col_content.zone_layout.as_ref().unwrap_or(layout);
            let col_idx = col_content.column_index as usize;
            let col_area_base = if col_idx < zone_layout.column_areas.len() {
                &zone_layout.column_areas[col_idx]
            } else {
                &zone_layout.body_area
            };

            let is_new_zone = (col_content.zone_y_offset - last_zone_y_offset).abs() > 0.1;
            if is_new_zone {
                prev_zone_y_end -= super::parallel_blank_tail_spacing_excess_px(
                    &page_content.column_contents[zone_start_col_idx..col_content_idx],
                    paragraphs,
                    self.dpi,
                );
                zone_start_col_idx = col_content_idx;
                // 직전 zone 의 단 구분선 emit (있다면).
                if let Some(pz) = prev_zone_layout_for_sep.take() {
                    self.emit_zone_column_separators(
                        tree,
                        body_node,
                        &pz,
                        prev_zone_sep_y_start,
                        prev_zone_sep_y_end,
                    );
                }
                // 새 zone 의 디자인 spacing = 이 zone 첫 paragraph 의 ColumnDef `간격`(1단 한정).
                let new_zone_first_para = col_content.items.first().and_then(|it| match it {
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph { para_index, .. }
                    | PageItem::Table { para_index, .. }
                    | PageItem::PartialTable { para_index, .. }
                    | PageItem::Shape { para_index, .. } => Some(*para_index),
                    PageItem::EndnoteSeparator { .. } => None,
                });
                let new_zone_design = new_zone_first_para
                    .map(|pi| design_spacing_of(pi))
                    .unwrap_or(0.0);
                // [Task #866 v2 Stage 2/4] pagination 측 solo_zone_pad 와 동일:
                //   (1) 1단/간격=0 zone 진입·이탈, (2) [단나누기] 로 시작한 새 zone → +20px.
                // [Task #874 Case 5 v4] solo_zero 인정 범위를 spacing ≤ 1mm (283 HU) 까지
                // 확장. shortcut.hwp 의 `<스타일에서>` (pi=148) 등 일부 `<...>` 소제목 zone 은
                // ColumnDef 가 1단/spacing=1mm 으로 정의되어 있어 strict == 0 검사를 통과 못
                // 했고, 결과적으로 solo_zone_pad +16 이 누락되어 페이지 4 본문 (스타일 적용
                // 등) 줄간격이 1.92 px 까지 좁아짐. typeset.rs::tac_band_extra 가 < 4.0 px 까지
                // 인정하는 것과 동일 시멘틱.
                let new_zone_is_solo_zero = new_zone_first_para
                    .and_then(|pi| {
                        paragraphs.get(pi).map(|p| {
                            p.controls.iter().any(|c| {
                                matches!(c,
                        Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing <= 283)
                            })
                        })
                    })
                    .unwrap_or(false);
                // [Task #874 Case 5 v4] solo_zero leaving 인정 범위도 1mm (3.8 px) 까지 확장.
                let prev_zone_is_solo_zero = prev_zone_design_px < 4.0 && prev_zone_was_solo;
                let column_break_new_band = new_zone_first_para
                    .and_then(|pi| paragraphs.get(pi))
                    .map(|p| p.column_type == crate::model::paragraph::ColumnBreakType::Column)
                    .unwrap_or(false);
                let new_band_is_multicol = zone_layout.column_areas.len() > 1;
                let title_exit_pad = col_content_idx.checked_sub(1).and_then(|previous| {
                    let previous_para = page_content.column_contents[previous]
                        .items
                        .last()
                        .and_then(|item| match item {
                            PageItem::FullParagraph { para_index } => paragraphs.get(*para_index),
                            _ => None,
                        })?;
                    super::solo_title_exit_pad_px(
                        previous_para,
                        paragraphs.get(new_zone_first_para?)?,
                        prev_zone_design_px,
                        new_zone_design,
                        self.dpi,
                    )
                });
                let previous_zone_para = |column_index: usize| {
                    page_content.column_contents[column_index]
                        .items
                        .last()
                        .and_then(|item| match item {
                            PageItem::FullParagraph { para_index }
                            | PageItem::Table { para_index, .. } => paragraphs.get(*para_index),
                            _ => None,
                        })
                };
                let header_entry_pad = col_content_idx.checked_sub(1).and_then(|previous| {
                    super::solo_header_gap_half_px(
                        previous_zone_para(previous)?,
                        paragraphs.get(new_zone_first_para?)?,
                        self.dpi,
                    )
                });
                let header_exit_pad = col_content_idx.checked_sub(2).and_then(|title| {
                    super::solo_header_gap_half_px(
                        previous_zone_para(title)?,
                        previous_zone_para(title + 1)?,
                        self.dpi,
                    )
                });
                let solo_zone_pad = if prev_zone_was_header_band {
                    0.0
                } else if let Some(pad) = header_entry_pad.or(header_exit_pad) {
                    pad
                } else if let Some(title_exit_pad) = title_exit_pad {
                    title_exit_pad
                } else if column_break_new_band && prev_zone_was_multi && new_band_is_multicol {
                    super::multicol_band_break_pad_px(self.dpi)
                } else if new_zone_is_solo_zero || prev_zone_is_solo_zero || column_break_new_band {
                    super::solo_zone_pad_px(
                        new_zone_is_solo_zero,
                        prev_zone_was_multi,
                        (self.profile.get().hwp5_container()
                            || self.profile.get().hwpx_container())
                        .then(|| self.section_column_spacing_hu.get())
                        .flatten(),
                        self.dpi,
                    )
                } else {
                    0.0
                };
                let owns_narrative_boundary = !self.profile.get().session_edited()
                    && (self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout())
                    && self
                        .section_column_spacing_hu
                        .get()
                        .is_some_and(|gap| gap >= 0)
                    && new_zone_first_para
                        .and_then(|index| super::inline_heading_boundary(paragraphs, index))
                        .is_some();
                let owns_shared_gap = new_zone_first_para
                    .and_then(|index| paragraphs.get(index))
                    .and_then(|next| {
                        super::shared_column_transition_gap_px(
                            prev_zone_was_solo,
                            prev_zone_design_px,
                            next,
                            self.section_column_spacing_hu.get(),
                            self.dpi,
                        )
                    })
                    .is_some();
                if col_content.zone_y_offset > 0.0 && (owns_narrative_boundary || owns_shared_gap) {
                    // 소유한 경계는 쪽 수용 단계에서 확정한 단 원점을 그대로 사용한다.
                    current_zone_start_y = zone_layout.body_area.y + col_content.zone_y_offset;
                } else if col_content.zone_y_offset > 0.0 {
                    current_zone_start_y = prev_zone_y_end
                        + prev_zone_design_px / 2.0
                        + new_zone_design / 2.0
                        + solo_zone_pad;
                } else {
                    current_zone_start_y = 0.0;
                }
                prev_zone_design_px = new_zone_design;
                // 이어진 쪽에는 ColumnDef가 없어도 실제 영역의 단수는 유지된다.
                prev_zone_was_solo = zone_layout.column_areas.len() == 1;
                prev_zone_was_multi = zone_layout.column_areas.len() >= 2;
                last_zone_y_offset = col_content.zone_y_offset;
                prev_zone_sep_y_end = 0.0;
                // 본 zone 이 다단 + 구분선 보유 시 종료 시점에 emit 하기 위해 기록.
                // [Task #1333] zone emit(emit_zone_column_separators)이 단 구분선의 단일
                // 경로다. zone_layout=None(초기 단정의·연속 페이지)은 unwrap_or(layout)로
                // page layout 을 따르며, 콘텐츠가 채워진 높이까지만 구분선을 그린다(한컴 정합).
                // 꽉 찬 페이지는 콘텐츠≈body 라 전체 높이로, 부분 페이지(섹션 끝 등)는 콘텐츠
                // 하단까지만 그려진다. body 초과분은 emit_zone_column_separators 가 캡한다.
                if zone_layout.column_areas.len() >= 2 && zone_layout.separator_type > 0 {
                    prev_zone_layout_for_sep = Some(zone_layout.clone());
                    prev_zone_sep_y_start = current_zone_start_y.max(zone_layout.body_area.y);
                    if let Some(owner) = new_zone_first_para {
                        if let Some(para) = paragraphs.get(owner) {
                            if para.controls.iter().any(|control| matches!(control,
                                Control::Table(table) if stored_leading_topbottom_advance(paragraphs, owner, table).is_some()))
                            {
                                if let Some((_, bottom)) = body_wide_reserved.iter().find(|(pi, _)| *pi == owner) {
                                    prev_zone_sep_y_start = prev_zone_sep_y_start.max(*bottom);
                                }
                            }
                        }
                    }
                } else {
                    prev_zone_layout_for_sep = None;
                }
            }

            let col_area = if current_zone_start_y > col_area_base.y {
                LayoutRect {
                    x: col_area_base.x,
                    y: current_zone_start_y,
                    width: col_area_base.width,
                    height: (col_area_base.y + col_area_base.height - current_zone_start_y)
                        .max(0.0),
                }
            } else {
                *col_area_base
            };

            let (col_node, y_offset, body_content_bottom) = self.build_single_column(
                tree,
                paper_images,
                col_content,
                page_content,
                paragraphs,
                composed,
                styles,
                bin_data_content,
                measured_tables,
                layout,
                zone_layout,
                &col_area,
                outline_numbering_id,
                wrap_around_paras,
                &body_wide_reserved,
                None,
            );

            // [Task #874 Case 5] solo-single zone (1단 ColumnDef + 1 paragraph) leaving 시
            // 마지막 paragraph 의 trailing line_spacing 을 prev_zone_y_end 에 포함하지
            // 않는다. zone 간 gap 은 design_spacing/2 + solo_zone_pad 가 담당하므로
            // trailing_ls 까지 더하면 이중 가산. 한컴 PDF 측정 (shortcut.hwp 1쪽):
            // 본문 첫 줄 top 195.3 px (Hancom) vs 210.7 px (rhwp pre) = +15.4 px
            // (≈11.5pt) 넓다. 제목 paragraph 의 trailing_ls 16 px 이 y_offset 에 포함되어
            // 다음 zone(헤더 띠 + 본문) 을 일괄 하향. zone 내부 paragraph 의 trailing_ls 는
            // 영향 없음 (y_offset 누적 자체는 유지).
            //
            // 적용 조건 (모두 만족):
            // - prev_zone_was_solo: 현재 zone 이 solo (1단 ColumnDef) — 다단 본문 zone
            //   leaving 에는 미적용 (페이지 4 "개체 모양 복사" → `<스타일에서>` 전환의
            //   본문 paragraph 줄간격이 좁아지는 사용자 피드백).
            // - last paragraph 가 TAC 헤더 띠/ `<...>` solo 가 아닐 것 — pi=81/pi=127
            //   형식의 ls=480/600 HU 는 한컴 의도 간격이므로 보존. solo 판단은
            //   진입·이탈과 같은 1mm 이하를 사용한다(pi=148의 1mm 포함).
            let last_para_idx = col_content.items.last().and_then(|it| match it {
                PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph { para_index, .. }
                | PageItem::Table { para_index, .. } => Some(*para_index),
                _ => None,
            });
            let last_para = last_para_idx.and_then(|pi| paragraphs.get(pi));
            let last_is_tac_band = last_para
                .map(|p| p.controls.iter().any(|c| matches!(c,
                    Control::Table(t) if t.common.treat_as_char
                        && matches!(t.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom))))
                .unwrap_or(false);
            let last_is_solo_text = last_para
                .map(|p| {
                    p.controls.iter().any(|c| {
                        matches!(c,
                    Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing <= 283)
                    }) && p.text.trim_start().starts_with('<')
                })
                .unwrap_or(false);
            let apply_trailing_ls_subtract =
                prev_zone_was_solo && !last_is_tac_band && !last_is_solo_text;
            let blank_band_tail = (zone_layout.column_areas.len() == 1)
                .then(|| {
                    super::blank_band::stored_blank_tail_spacing(
                        self.profile.get(),
                        &col_content.items,
                        paragraphs,
                        self.dpi,
                    )
                })
                .flatten();
            let last_para_trailing_ls = if let Some(spacing) = blank_band_tail {
                spacing
            } else if apply_trailing_ls_subtract {
                last_para
                    .and_then(|p| p.line_segs.last())
                    .map(|ls| hwpunit_to_px(ls.line_spacing, self.dpi))
                    .unwrap_or(0.0)
            } else {
                0.0
            };
            let last_para_trailing_ls =
                last_para_trailing_ls.max(super::solo_zone_trailing_spacing_px(
                    &col_content.items,
                    paragraphs,
                    zone_layout.column_areas.len(),
                    self.dpi,
                ));
            // 수용 판정과 같은 줄 구성의 내용 하단일 때만 새 텍스트 영역과 겹치는 뒤 여백을 제외한다.
            body_flow_bottoms.record(col_content.column_index, body_content_bottom);
            let closing_content_bottom = (blank_band_tail.is_none() && apply_trailing_ls_subtract)
                .then(|| {
                    let PageItem::FullParagraph { para_index } = col_content.items.last()? else {
                        return None;
                    };
                    let paragraph = paragraphs.get(*para_index)?;
                    let (_, closing_line_spacing) = super::closing_text_zone_line_metrics(
                        paragraph,
                        col_content.computed_paragraphs.get(para_index),
                        self.dpi,
                    )?;
                    let next = page_content.column_contents.get(col_content_idx + 1)?;
                    if next.zone_y_offset <= col_content.zone_y_offset {
                        return None;
                    }
                    let next_para = match next.items.first()? {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. } => *para_index,
                        _ => return None,
                    };
                    if !super::plain_text_column_zone(
                        paragraphs,
                        next_para,
                        super::declared_column_type_at(paragraphs, *para_index),
                        styles,
                    ) {
                        return None;
                    }
                    let after = styles
                        .para_styles
                        .get(paragraph.para_shape_id as usize)?
                        .spacing_after;
                    let tail = y_offset - body_content_bottom - after;
                    (tail.abs() < 1e-6 || (tail - closing_line_spacing).abs() < 1e-6)
                        .then_some(body_content_bottom)
                })
                .flatten();
            let y_offset_no_trailing = closing_content_bottom
                .unwrap_or(y_offset - last_para_trailing_ls)
                .max(0.0);

            if y_offset_no_trailing > prev_zone_y_end {
                prev_zone_y_end = y_offset_no_trailing;
            }
            // [Task #866] 헤더 띠의 저장 줄 수로 잔여 높이를 구분한다. 한 줄 표는
            // 소비한 아래 여백을 빼고, 선행 줄을 포함한 표는 그 줄이 소비한 몫을 뺀다.
            // 이전의 items 수와 band/2 추정은 같은 31.09px 띠에서도 2·3쪽 본문
            // 첫 줄을 각각 +4.59px, −8.21px 어긋나게 했다.
            prev_zone_was_header_band = false;
            if let Some(last_para_idx) = col_content.items.last().and_then(|it| match it {
                PageItem::Table { para_index, .. } => Some(*para_index),
                _ => None,
            }) {
                if let Some(p) = paragraphs.get(last_para_idx) {
                    let cd_gap_zero = if p
                        .controls
                        .iter()
                        .any(|c| matches!(c, Control::ColumnDef(_)))
                    {
                        p.controls.iter().any(|c| matches!(c,
                            Control::ColumnDef(cd) if cd.column_count.max(1) <= 1 && cd.spacing == 0))
                    } else {
                        (0..last_para_idx)
                            .rev()
                            .find_map(|i| {
                                paragraphs.get(i).and_then(|pp| {
                                    pp.controls.iter().find_map(|c| match c {
                                        Control::ColumnDef(cd) => {
                                            Some(cd.column_count.max(1) <= 1 && cd.spacing <= 283)
                                        }
                                        _ => None,
                                    })
                                })
                            })
                            .unwrap_or(false)
                    };
                    if cd_gap_zero {
                        if let Some((band, partial_tail)) =
                            p.controls.iter().find_map(|c| match c {
                                Control::Table(t)
                                    if t.common.treat_as_char
                                        && matches!(
                                            t.common.text_wrap,
                                            crate::model::shape::TextWrap::TopAndBottom
                                        ) =>
                                {
                                    Some((
                                        super::single_tac_header_tail_px(
                                            t.common.height,
                                            t.outer_margin_top,
                                            self.dpi,
                                        ),
                                        super::partial_tac_header_tail_px(
                                            t.common.height,
                                            t.outer_margin_bottom,
                                            p.line_segs.last().map_or(0, |line| line.line_spacing),
                                            self.dpi,
                                        ),
                                    ))
                                }
                                _ => None,
                            })
                        {
                            // 저장 줄이 하나면 소비한 아래 여백을 다시 예약하지 않는다. 둘 이상이면
                            // 선행 줄의 소비를 뺀 공통 잔여 높이를 조판과 같이 쓴다.
                            if p.line_segs.len() <= 1 {
                                prev_zone_y_end += band;
                            } else {
                                prev_zone_y_end += partial_tail;
                            }
                            prev_zone_was_header_band = true;
                        }
                    }
                }
            }
            // 다음 흐름의 원점에는 줄 뒤 간격을 포함하지만, 구분선은 수용한
            // 줄·표·개체의 물리 끝까지만 그린다. 빈 글줄의 상자도 점유로 보존한다.
            // Column 자체 bbox는 전체 본문 높이이므로 실제 자식의 범위를 소비한다.
            let content_bottom = col_node
                .children
                .iter()
                .map(render_subtree_bottom)
                .reduce(f64::max);
            if let Some(bottom) = content_bottom {
                prev_zone_sep_y_end = prev_zone_sep_y_end.max(bottom);
            }
            // A completely blank stored column may fill the physical frame even
            // when the editor collapses its terminal filler rows. The separator
            // follows that stored extent; a normal short column remains short.
            if zone_layout.separator_type > 0 && zone_layout.column_areas.len() > 1 {
                if let Some(bottom) = stored_blank_column_separator_bottom(
                    &col_content.items,
                    paragraphs,
                    &col_area,
                    self.dpi,
                ) {
                    prev_zone_sep_y_end = prev_zone_sep_y_end.max(bottom);
                }
            }
            body_node.children.push(col_node);
        }

        // 마지막 zone 의 단 구분선 emit.
        if let Some(pz) = prev_zone_layout_for_sep.take() {
            self.emit_zone_column_separators(
                tree,
                body_node,
                &pz,
                prev_zone_sep_y_start,
                prev_zone_sep_y_end,
            );
        }
        body_flow_bottoms
    }

    /// [Task #866 v2 Stage 3] 단일 zone 의 단 구분선을 emit.
    /// zone_layout 기준 + y 범위 인자로 단 구분선을 그린다.
    fn emit_zone_column_separators(
        &self,
        tree: &mut PageLayoutContext,
        body_node: &mut RenderNode,
        zone_layout: &PageLayoutInfo,
        y_start: f64,
        y_end: f64,
    ) {
        for line in column_separators::separator_lines(zone_layout, y_start, y_end) {
            let bbox = line.ink_bbox();
            let node = RenderNode::new(tree.next_id(), RenderNodeType::Line(line), bbox);
            body_node.children.push(node);
        }
    }

    /// 단일 단의 콘텐츠를 레이아웃한다.
    #[allow(clippy::too_many_arguments)]
    /// [Task #1363 v3 옵션 3] 미주 단의 전 items 를 scratch 로 **1회 순차 레이아웃**해 정확한
    /// 렌더 단 bottom(px, col_area 상대)을 반환한다. per-para 고립 측정 + HeightCursor 시뮬의
    /// 컨텍스트 의존·순차 상호작용(vpos forward-jump ↔ trailing) 발산을 회피한다 — 렌더
    /// 코드(`build_single_column`) 자체로 측정하므로 sim==render 가 구조적으로 보장된다.
    ///
    /// `items`/`paragraphs`/`composed` 는 호출부에서 단 items 만 추출해 **로컬 0-기반 재색인**해
    /// 전달한다. `col_area` 는 상대 프레임(`y=0`)으로 둔다. 표/그림 개체는 measured_tables/
    /// bin_data 없이 측정(미주 단은 텍스트/수식 지배 — 표 미주는 근사). numbering/overflow 등
    /// 상태는 매 호출 새 scratch 엔진이라 격리된다([[tech_endnote_overflow_nonmonotonic_gate]]).
    ///
    /// [#6574] 커서 하단과 함께 그린 글줄(`TextLine`)의 **잉크 하단**도 돌려준다. 커서 하단은
    /// 마지막 줄의 줄간격과 문단 뒤 간격까지 포함하므로, 글줄이 단 하단을 넘는지는 잉크
    /// 하단으로 판정한다. 글줄이 하나도 없으면 잉크 하단은 `None` 이다. `sources` 는 로컬
    /// 문단 순서의 미주 출처다 — 렌더는 다줄 미주 문단의 마지막 줄 줄간격을 **같은 미주의
    /// 다음 문단**이 있을 때만 싣는데(`endnote_para_has_same_endnote_successor`), 출처가
    /// 없으면 그 판정이 늘 거짓이 되어 측정이 줄간격만큼 짧아진다. `placements` 도 같은
    /// 이유로 로컬 인덱스로 옮긴 단 배치 메타데이터다(어울림 anchor·인라인·문단 float 배치).
    /// 렌더는 단을 닫을 때 받는 이 값으로 줄 폭과 개체 host 줄의 진행을 정하므로, 빠지면
    /// 측정이 렌더와 갈린다.
    pub(crate) fn measure_endnote_column_extent(
        &self,
        items: Vec<PageItem>,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        start_height: f64,
        section_index: usize,
        (separator_above_hu, between_notes_hu, separator_below_hu): (i32, i32, i32),
        (source_base, sources): (usize, &[EndnoteParaSource]),
        placements: EndnoteColumnPlacements,
        measured_tables: &[MeasuredTable],
        resume: Option<&mut ColumnResume<'_>>,
    ) -> (f64, Option<f64>) {
        // 실제 렌더 셋업(`set_endnote_shape_margins_hu`)과 같은 미주 모양 여백을 싣는다.
        // 사이 간격만 실으면 위·아래 여백이 0 으로 남아 영 여백 프로필로 오인된다.
        self.set_endnote_shape_margins_hu(separator_above_hu, between_notes_hu, separator_below_hu);
        // 로컬 paras 는 `source_base` 부터 미주 para 다(그 앞은 같은 단의 본문 para).
        // base 를 설정해 미주 vpos 정규화 경로(`endnote_line_vpos_base`: para_index >= base)를
        // 활성화한다 — 미설정 시 usize::MAX 라 정규화가 꺼져 para 의 절대 파일-vpos 가 그대로
        // 새어 단독 측정이 폭발한다(수식 para 35px→13721px). 본문 para 는 base 앞에 두어
        // 실렌더처럼 미주 출처가 없게 한다(HWP3 본문 흐름 규칙이 미주 판정에 걸린다).
        self.set_endnote_para_sources(source_base, sources);
        let layout_info = PageLayoutInfo {
            page_width: col_area.width,
            page_height: col_area.y + col_area.height,
            header_area: *col_area,
            body_area: *col_area,
            unmirrored_body_x: col_area.x,
            column_areas: vec![*col_area],
            column_direction: crate::model::page::ColumnDirection::LeftToRight,
            footnote_area: *col_area,
            footer_area: *col_area,
            dpi: self.dpi,
            separator_type: 0,
            separator_width: 0,
            separator_color: 0,
            pagination_tolerance_px: 0.0,
        };
        let col_content = ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height,
            endnote_flow: true,
            items,
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: placements.wrap_anchors,
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: placements.inline_placements,
            inline_flow_plans: placements.inline_flow_plans,
            host_compositions: placements.host_compositions,
            stored_paragraph_flow_ends: placements.stored_paragraph_flow_ends,
            stored_column_top_spacings: placements.stored_column_top_spacings,
            paragraph_float_placements: placements.paragraph_float_placements,
            float_pushed_line_spacings: placements.float_pushed_line_spacings,
            page_band_flow_starts: placements.page_band_flow_starts,
        };
        let page_content = PageContent {
            page_index: 0,
            page_number: 0,
            page_number_restarted: false,
            page_number_parity: None,
            section_index,
            layout: layout_info.clone(),
            // 렌더는 쪽의 단 내용으로 빈 float host 문단의 줄 예약을 판정한다
            // (`para_has_visible_textless_float_shape_item`). 측정 단도 같은 쪽 내용에 싣는다.
            column_contents: vec![col_content.clone()],
            active_header: None,
            active_footer: None,
            page_number_pos: None,
            page_hide: None,
            footnotes: Vec::new(),
            active_master_page: None,
            extra_master_pages: Vec::new(),
            ladder_band_tables: Vec::new(),
        };
        // [#4277] 높이 측정 전용 — paint 트리가 아니라 흐름 상태만 만든다.
        let mut frame = PageLayoutContext::new(0, col_area.width, col_area.y + col_area.height);
        let mut paper_images: Vec<RenderNode> = Vec::new();
        let (node, y_offset, _) = self.build_single_column(
            &mut frame,
            &mut paper_images,
            &col_content,
            &page_content,
            paragraphs,
            composed,
            styles,
            &[],
            measured_tables,
            &layout_info,
            &layout_info,
            col_area,
            0,
            &[],
            &[],
            resume,
        );
        // y_offset 은 col_area 절대 프레임의 단 콘텐츠 bottom. 호출부가 `current_height`
        // (=col_area.y 가 단 시작) 프레임과 정합하도록 그대로 반환한다.
        (
            y_offset,
            max_text_line_fit_bottom(&node, paragraphs, self.dpi),
        )
    }

    /// 별도 PageItem으로 방출된 TAC도 문단의 같은 줄 배경을 소유한다.
    /// bottom은 실제로 수용한 줄 계획/흐름의 끝이며 측정을 다시 하지 않는다.
    #[allow(clippy::too_many_arguments)]
    fn collect_tac_paragraph_fill(
        &self,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        col_node: &RenderNode,
        col_area: &LayoutRect,
        para_index: usize,
        control_index: usize,
        top: f64,
        bottom: f64,
        accepted_line_top: Option<f64>,
    ) {
        if let Some(ps) = styles
            .para_styles
            .get(composed.map_or(para.para_shape_id as usize, |cp| cp.para_style_id as usize))
            .filter(|ps| ps.border_fill_id > 0)
        {
            let bottom = accepted_line_top
                .and_then(|top| {
                    paragraph_border::standalone_tac_outline_end(para, ps, styles, top, self.dpi)
                })
                .map_or(bottom, |outline_end| {
                    if ps.border_ignore_margin {
                        outline_end
                    } else {
                        bottom.max(outline_end)
                    }
                });
            let line_index = composed
                .and_then(|cp| {
                    crate::renderer::composer::composed_tac_line_assignment(para, cp)
                        .and_then(|owners| {
                            owners
                                .into_iter()
                                .find(|(ci, _)| *ci == control_index)
                                .map(|(_, line)| line)
                        })
                        .or_else(|| {
                            cp.inline_controls
                                .iter()
                                .find(|owner| owner.control_index == control_index)
                                .map(|owner| owner.line_index)
                        })
                })
                .map(|index| fill_background::paragraph_fill_line_index(Some(para), index));
            let anchor = col_node.children.iter().rev().find_map(|node| {
                        matches!(&node.node_type, RenderNodeType::Table(meta)
                            if meta.para_index == Some(para_index) && meta.control_index == Some(control_index))
                            .then_some((node.id, node.bbox.y))
                    });
            let band = fill_background::ParagraphFillBand {
                line_index,
                anchor,
                top,
                bottom,
            };
            let mut ranges = self.para_border_ranges.borrow_mut();
            if let Some(range) = ranges.iter_mut().rev().find(|range| range.9 == para_index) {
                range.2 = range.2.min(top);
                range.4 = range.4.max(bottom);
                if let Some(existing) = range
                    .10
                    .iter_mut()
                    .find(|old| line_index.is_some() && old.line_index == line_index)
                {
                    existing.top = existing.top.min(band.top);
                    existing.bottom = existing.bottom.max(band.bottom);
                } else {
                    range.10.push(band);
                }
            } else if bottom > top {
                ranges.push((
                    ps.border_fill_id,
                    col_area.x,
                    top,
                    col_area.width,
                    bottom,
                    ps.border_spacing[2],
                    ps.border_spacing[3],
                    false,
                    false,
                    para_index,
                    vec![band],
                ));
            }
        }
    }

    /// 현재 단의 확정 배치·소유자·용지 문맥으로 실제 배치 경로를 재생한다.
    /// 흐름 끝과 점유 끝은 용지 좌표로 반환하며 caller가 단 상대 예산으로 변환한다.
    /// 가상 단·빈 inline 계획을 생성하면 본문 표와 미주를 함께 가진 단의
    /// 높이를 실제 출력과 다르게 재계산하므로 caller의 ColumnContent를 소비한다.
    pub(crate) fn measure_endnote_column_bottom(
        &self,
        col_content: &ColumnContent,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        between_notes_hu: i32,
        measured_tables: &[MeasuredTable],
        resume: Option<&mut ColumnResume<'_>>,
    ) -> (f64, Option<f64>) {
        self.endnote_between_notes_hu.set(between_notes_hu);
        // 원본 소유자와 본문/미주 경계는 caller가 실제 paint 문맥으로 설정한다.
        // 이를 base=0으로 덮어쓰면 본문까지 미주로 해석하고 trailing이 달라진다.
        let layout = &page_content.layout;
        let zone_layout = col_content.zone_layout.as_ref().unwrap_or(layout);
        // [#4277] 높이 측정 전용 — paint 트리가 아니라 흐름 상태만 만든다.
        let mut frame = PageLayoutContext::new(
            page_content.page_index,
            layout.page_width,
            layout.page_height,
        );
        let mut paper_images: Vec<RenderNode> = Vec::new();
        let (_node, y_offset, _) = self.build_single_column(
            &mut frame,
            &mut paper_images,
            col_content,
            page_content,
            paragraphs,
            composed,
            styles,
            &[],
            measured_tables,
            layout,
            zone_layout,
            col_area,
            0,
            &[],
            &[],
            resume,
        );
        // y_offset 은 col_area 절대 프레임의 단 콘텐츠 bottom. 호출부가 `current_height`
        // (=col_area.y 가 단 시작) 프레임과 정합하도록 그대로 반환한다.
        let occupied_bottom = [
            self.last_item_content_bottom.get(),
            self.last_item_flow_line_bottom.get(),
        ]
        .into_iter()
        .filter(|bottom| bottom.is_finite())
        .reduce(f64::max);
        (y_offset, occupied_bottom)
    }

    /// [Task #2120] 문단 테두리/배경 연속 그룹 병합 렌더링 (Task #321 v6) —
    /// 원본 무변경 통이동. stroke signature 병합 + 그룹 사각형/테두리 방출.
    #[allow(clippy::too_many_arguments)]
    fn render_para_border_groups(
        &self,
        tree: &mut PageLayoutContext,
        composed: &[ComposedParagraph],
        col_node: &mut RenderNode,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        bin_data_content: &[BinDataContent],
        background_index: usize,
    ) {
        let mut ranges = self.para_border_ranges.borrow().clone();
        let final_node_ys: std::collections::HashMap<_, _> = col_node
            .children
            .iter()
            .map(|node| (node.id, node.bbox.y))
            .collect();
        // float anchor 이동 등 줄 방출 뒤의 최종 원점을 소비한다. 높이를 다시 추측하지
        // 않고, 같은 줄 전진에서 생산한 밴드를 그 줄/개체 노드와 함께 옮긴다.
        for range in &mut ranges {
            range.10.sort_by_key(|band| band.line_index);
            let old_top = range.10.iter().map(|band| band.top).reduce(f64::min);
            let old_bottom = range.10.iter().map(|band| band.bottom).reduce(f64::max);
            for band in &mut range.10 {
                if let Some((id, origin_y)) = band.anchor {
                    if let Some(final_y) = final_node_ys.get(&id) {
                        let delta = final_y - origin_y;
                        band.top += delta;
                        band.bottom += delta;
                    }
                }
            }
            if let (Some(old_top), Some(old_bottom)) = (old_top, old_bottom) {
                let new_top = range
                    .10
                    .iter()
                    .map(|band| band.top)
                    .reduce(f64::min)
                    .unwrap();
                let new_bottom = range
                    .10
                    .iter()
                    .map(|band| band.bottom)
                    .reduce(f64::max)
                    .unwrap();
                range.2 += new_top - old_top;
                range.4 += new_bottom - old_bottom;
            }
        }
        if !ranges.is_empty() {
            // 연속 ranges 를 시각적 stroke signature 로 병합 (Task #321 v6 근본 수정).
            // bf_id 가 달라도 동일한 stroke (line_type/width/color) 면 HWP/PDF 처럼 하나의
            // 사각형으로 보이도록 병합. invisible (any_w=false) 그룹은 별개로 유지.
            use crate::model::style::BorderLineType;
            type StrokeSig = Option<(BorderLineType, u8, u32)>;
            let stroke_sig = |bf_id: u16| -> StrokeSig {
                let idx = (bf_id as usize).saturating_sub(1);
                let bs = styles.border_styles.get(idx)?;
                let top = &bs.borders[2];
                let any_w = bs
                    .borders
                    .iter()
                    .any(|b| !matches!(b.line_type, BorderLineType::None));
                if any_w {
                    Some((top.line_type, top.width, top.color))
                } else {
                    None
                }
            };
            let connects = |pi: usize| {
                composed
                    .get(pi)
                    .and_then(|p| styles.para_styles.get(p.para_style_id as usize))
                    .is_some_and(|style| style.border_connect)
            };
            // 그룹 튜플: (bf_id, x, y_start, w, y_end, top_inset, bottom_inset,
            //              is_partial_start, is_partial_end, first_para_idx, last_para_idx)
            let mut groups: Vec<(
                u16,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                bool,
                bool,
                usize,
                usize,
                Vec<usize>,
            )> = Vec::new();
            for (
                range_index,
                &(
                    bf_id,
                    x,
                    y_start,
                    w,
                    y_end,
                    top_inset,
                    bottom_inset,
                    is_partial_start,
                    is_partial_end,
                    para_idx,
                    _,
                ),
            ) in ranges.iter().enumerate()
            {
                if let Some(last) = groups.last_mut() {
                    // bf_id 가 동일하면 기존 동작과 호환 (1차 병합).
                    // 다른 bf_id 지만 동일한 visible stroke 인 경우에만 시각 병합 (None ≠ None 으로 처리).
                    let last_sig = stroke_sig(last.0);
                    let cur_sig = stroke_sig(bf_id);
                    let same_visual = if last.0 == bf_id {
                        true
                    } else {
                        last_sig.is_some() && last_sig == cur_sig
                    };
                    // 연결(bit 28)은 양쪽 문단이 모두 연결을 허용할 때만 테두리를 잇는다.
                    // 채움만 있는 문단은 연결돼도 줄간격 틈을 칠하지 않고 맞닿은 범위만 잇는다.
                    let fill_only = last_sig.is_none() && cur_sig.is_none();
                    let joined = last.10 == para_idx
                        || (connects(last.10)
                            && connects(para_idx)
                            && (!fill_only || y_start - last.4 <= 0.5));
                    if same_visual && joined && (y_start - last.4) < 30.0 {
                        last.4 = y_end;
                        last.6 = bottom_inset;
                        // 그룹의 partial_end 는 마지막 range 의 값으로 갱신.
                        // partial_start 는 첫 range 값(last.7)을 유지.
                        last.8 = is_partial_end;
                        last.11.push(range_index);
                        last.10 = para_idx; // last_para_idx 갱신
                                            // Task #463: 첫 항목이 PartialParagraph (좁은 geometry, 예: pi=50
                                            // 우측 단 시작) 이고 후속 항목이 넓은 geometry 일 때, 박스가 좁게
                                            // 굳어 후속 paragraph 가 박스 밖으로 튀어나오는 것을 방지하기 위해
                                            // merge 그룹의 x/width 를 최대 범위로 확장한다.
                        let last_right = last.1 + last.3;
                        let cur_right = x + w;
                        let new_x = last.1.min(x);
                        let new_right = last_right.max(cur_right);
                        last.1 = new_x;
                        last.3 = new_right - new_x;
                        continue;
                    }
                }
                groups.push((
                    bf_id,
                    x,
                    y_start,
                    w,
                    y_end,
                    top_inset,
                    bottom_inset,
                    is_partial_start,
                    is_partial_end,
                    para_idx,
                    para_idx,
                    vec![range_index],
                ));
            }

            // Task #468: cross-column 박스 연속 검출.
            // sequential 인접 paragraph 가 같은 stroke_sig 면 박스가 다른 컬럼/페이지로 이어진 것.
            // [Task #471] bf_id 비교가 아닌 stroke_sig 비교 — 머지(Task #321 v6)가 visual
            // stroke 기준으로 동작하므로 그룹의 g.0 bf_id 는 첫 range 의 bf_id 만 보존됨.
            // 그룹의 visual sig 와 인접 paragraph 의 visual sig 비교가 정확.
            for g in groups.iter_mut() {
                let bf_id = g.0;
                if bf_id == 0 {
                    continue;
                }
                let first_pi = g.9;
                let last_pi = g.10;
                let group_sig = stroke_sig(bf_id);
                if group_sig.is_none() {
                    continue;
                }

                let para_bf = |pi: usize| -> u16 {
                    composed
                        .get(pi)
                        .and_then(|c| styles.para_styles.get(c.para_style_id as usize))
                        .map(|s| s.border_fill_id)
                        .unwrap_or(0)
                };

                if !g.7 && first_pi > 0 && connects(first_pi - 1) && connects(first_pi) {
                    let prev_sig = stroke_sig(para_bf(first_pi - 1));
                    if prev_sig.is_some() && prev_sig == group_sig {
                        g.7 = true;
                    }
                }

                // 머리말·꼬리말 문단은 `usize::MAX - i` 를 문단 번호로 쓰므로 넘침 없이 다음을 찾는다.
                if let Some(next_pi) = last_pi
                    .checked_add(1)
                    .filter(|&next| !g.8 && connects(last_pi) && connects(next))
                {
                    let next_sig = stroke_sig(para_bf(next_pi));
                    if next_sig.is_some() && next_sig == group_sig {
                        g.8 = true;
                    }
                }
            }

            // Task #445: paragraph border 가 col_area 바닥을 넘지 않도록 클램프.
            // vpos-reset 미지원으로 paragraph 가 col_bottom 너머에 layout 될 수 있는데,
            // border 까지 따라가면 페이지/꼬리말 영역까지 침범 (예: exam_kor p8 의 1671px).
            // 텍스트 자체의 overflow 처리는 별도 이슈.
            let col_top = col_area.y;
            let col_bot = col_area.y + col_area.height;
            let is_body_column = matches!(col_node.node_type, RenderNodeType::Column(_));
            let accepted_line_boxes: std::collections::HashMap<_, _> = col_node
                .children
                .iter()
                .filter(|node| {
                    is_body_column && matches!(node.node_type, RenderNodeType::TextLine(_))
                })
                .map(|node| (node.id, node.bbox))
                .collect();
            // 수용한 본문 글줄은 생산된 후행 채움 밴드도 소유한다. 흐름 예산에서
            // 마지막 줄간격을 회수해도 그 밴드를 자르지 않는다. 외곽 테두리는 아래의
            // 물리 단 경계를 유지하며, 넘친 글줄·셀·머리말·앵커 없는 채움도 계속 자른다.
            let fill_paint_bottom = |band: &fill_background::ParagraphFillBand| {
                band.anchor
                    .and_then(|(id, _)| accepted_line_boxes.get(&id))
                    .filter(|line| line.y >= col_top && line.y + line.height <= col_bot)
                    .map_or(col_bot, |_| col_bot.max(band.bottom))
            };
            for g in groups.iter_mut() {
                if g.2 < col_top {
                    g.2 = col_top;
                }
                if g.4 > col_bot {
                    g.4 = col_bot;
                }
            }
            groups.retain(|g| g.4 > g.2);

            let mut border_nodes = Vec::new();
            let mut background_nodes = Vec::new();
            for (
                bf_id,
                x,
                y_start,
                w,
                y_end,
                top_inset,
                bottom_inset,
                is_partial_start,
                is_partial_end,
                _,
                _,
                range_indices,
            ) in groups.into_iter()
            {
                let height = y_end - y_start;
                if height <= 0.0 {
                    continue;
                }
                let idx = (bf_id as usize).saturating_sub(1);
                let border_style = styles.border_styles.get(idx);
                let borders = border_style.map(|bs| bs.borders);
                let stroke_width = borders
                    .map(|borders| {
                        borders
                            .iter()
                            .filter(|border| para_border_is_visible(border))
                            .map(|border| {
                                super::layout::border_rendering::border_width_to_px(border.width)
                            })
                            .fold(0.0, f64::max)
                    })
                    .unwrap_or(0.0);
                // [#7888] 상자 위·아래 변은 묶음 범위에서 문단 모양의 테두리 위·아래 간격만큼만
                // 넓힌다. 종전의 최소 2px 여백(Task #321 v6 의 시각 여유 추정)은 한/글 PDF 에
                // 없다 — 온새미로 NOTE 쪽·exam_kor 4·20쪽·exam_eng 8쪽 아래 변이 2.0px 아래였다.
                let top_pad = top_inset;
                let bot_pad = bottom_inset;
                // Task #469: cross-column / cross-page 로 이어진 partial 박스의 후속 부분은
                // 이전/다음 컬럼에서 이미 inset 이 적용되었으므로 여기서 다시 col_top/col_bot
                // 너머로 박스를 확장하면 안 된다 (헤더선/꼬리말선과 충돌).
                // y_start/y_end 는 L1707 에서 col_top..col_bot 으로 이미 클램프됨.
                let effective_top_pad = if is_partial_start { 0.0 } else { top_pad };
                let effective_bot_pad = if is_partial_end { 0.0 } else { bot_pad };
                let rect_y = y_start - effective_top_pad;
                let rect_h = height + effective_top_pad + effective_bot_pad;
                // Wrap inner edge 처리: partial_start 면 top, partial_end 면 bottom 미렌더링.
                let skip_top = stroke_width > 0.0 && is_partial_start;
                let skip_bottom = stroke_width > 0.0 && is_partial_end;
                let can_use_rect_stroke = borders
                    .map(|borders| para_border_can_use_rect_stroke(&borders, skip_top, skip_bottom))
                    .unwrap_or(false);
                if can_use_rect_stroke {
                    // 기존 경로: 단일 Rectangle (fill + 4면 stroke)
                    let stroke_border = borders.expect("can_use_rect_stroke requires borders")[0];
                    let rect_id = tree.next_id();
                    let rect_node = RenderNode::new(
                        rect_id,
                        RenderNodeType::Rectangle(super::render_tree::RectangleNode::new(
                            0.0,
                            super::ShapeStyle {
                                stroke_color: Some(stroke_border.color),
                                stroke_width: super::layout::border_rendering::border_width_to_px(
                                    stroke_border.width,
                                ),
                                ..Default::default()
                            },
                            None,
                        )),
                        super::render_tree::BoundingBox::new(x, rect_y, w, rect_h),
                    );
                    border_nodes.push(rect_node);
                } else {
                    // 이어받는 외곽선은 필요한 면만 그린다. 채우기는 아래 문단별 paint가 소유한다.
                    let mut push_border_line =
                        |border: &BorderLine,
                         far_side: bool,
                         x1: f64,
                         y1: f64,
                         x2: f64,
                         y2: f64| {
                            if !super::layout::border_rendering::text_border_is_drawn(border) {
                                return;
                            }
                            let nodes =
                                super::layout::border_rendering::create_box_border_line_nodes(
                                    tree, border, far_side, x1, y1, x2, y2,
                                );
                            for node in nodes {
                                border_nodes.push(node);
                            }
                        };
                    let x_left = x;
                    let x_right = x + w;
                    let y_top = rect_y;
                    let y_bot = rect_y + rect_h;
                    if let Some(borders) = borders {
                        push_border_line(&borders[0], false, x_left, y_top, x_left, y_bot);
                        push_border_line(&borders[1], true, x_right, y_top, x_right, y_bot);
                        if !skip_top {
                            push_border_line(&borders[2], false, x_left, y_top, x_right, y_top);
                        }
                        if !skip_bottom {
                            push_border_line(&borders[3], true, x_left, y_bot, x_right, y_bot);
                        }
                    }
                }
                // 테두리 연결은 채우기 소유를 합치지 않는다. 같은 그라데이션도 각
                // 물리 줄에서 재시작하며, 다음 문단의 그림/없음은 원래 정의를 소비한다.
                // 줄 상자·이어받기 원점은 수집된 실제 범위를 그대로 사용한다.
                let range_count = range_indices.len();
                for (range_order, range_index) in range_indices.into_iter().enumerate() {
                    let range = &ranges[range_index];
                    let style = range
                        .0
                        .checked_sub(1)
                        .and_then(|index| styles.border_styles.get(usize::from(index)));
                    let fallback = [fill_background::ParagraphFillBand {
                        line_index: None,
                        anchor: None,
                        top: range.2,
                        bottom: range.4,
                    }];
                    let bands = if range.10.is_empty() {
                        &fallback[..]
                    } else {
                        &range.10[..]
                    };
                    for (index, band) in bands.iter().enumerate() {
                        let first_band = index == 0;
                        let last_band = index + 1 == bands.len();
                        let top = if range_order == 0 && first_band {
                            rect_y
                        } else {
                            band.top.max(col_top)
                        };
                        let bottom = band.bottom.min(range.4).min(fill_paint_bottom(band))
                            + if range_order + 1 == range_count && last_band {
                                effective_bot_pad
                            } else {
                                0.0
                            };
                        if bottom <= top {
                            continue;
                        }
                        let mut band_nodes = self.border_fill_background_nodes(
                            tree,
                            style,
                            BoundingBox::new(range.1, top, range.3, bottom - top),
                            bin_data_content,
                        );
                        if is_body_column {
                            for node in &mut band_nodes {
                                node.paragraph_fill_owner =
                                    band.anchor.map(|(id, _)| (id, band.bottom));
                            }
                        }
                        background_nodes.extend(band_nodes);
                    }
                }
            }
            background_nodes.extend(border_nodes);
            col_node
                .children
                .splice(background_index..background_index, background_nodes);
        }
    }

    /// [#9274] host 줄이 닿지 않는 쪽·종이 기준 자리차지 표 밴드 — 조판
    /// (`typeset` 의 `page_band_below_host`)과 같은 판정이다. host 줄 위끝 `host_top`(절대 px)
    /// 에서 표가 놓인 저장 줄만큼 전진해도 밴드 위끝에 닿지 않으면 그 전진량(px)을 돌려준다.
    /// 이때 흐름은 host 에서 표 아래로 점프하지 않고, 뒤 문단은 조판이 밴드로 정한
    /// 시작(`page_band_flow_starts`)을 따른다.
    pub(crate) fn page_anchored_table_band_below_host(
        &self,
        para: &Paragraph,
        control_index: usize,
        col_area: &LayoutRect,
        host_top: f64,
    ) -> Option<f64> {
        let Some(Control::Table(table)) = para.controls.get(control_index) else {
            return None;
        };
        let (bx, by, bw, bh) = self.current_body_area.get();
        let body = LayoutRect {
            x: bx,
            y: by,
            width: bw,
            height: bh,
        };
        let paper = LayoutRect {
            x: self.current_paper_origin_x.get(),
            y: 0.0,
            width: self.current_paper_width.get(),
            height: self.current_page_height.get(),
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: col_area,
            column: col_area,
            body: &body,
            paper: &paper,
            paragraph_y: col_area.y,
            alignment: crate::model::style::Alignment::Left,
            dpi: self.dpi,
            page_number: self.current_page_number.get(),
        };
        let (top, _) = frame.page_anchored_topbottom_table_band(table)?;
        let line = control_line_seg_index(para, control_index)
            .and_then(|index| para.line_segs.get(index))
            .filter(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })?;
        super::float_placement::line_advance_above_page_table(line, host_top, top, self.dpi)
    }

    /// 페이지·바탕쪽·단 프로브가 같은 물리 용지와 본문 좌표계를 소비한다.
    fn prime_page_layout_env(&self, layout: &PageLayoutInfo) {
        self.current_paper_width.set(layout.page_width);
        self.current_paper_origin_x.set(0.0);
        self.current_page_height.set(layout.page_height);
        let ba = &layout.body_area;
        if self.current_body_area.get().3 != ba.height && !self.cell_units_cache.borrow().is_empty()
        {
            self.cell_context_changed.set(true);
        }
        self.current_body_area
            .set((ba.x, ba.y, ba.width, ba.height));
    }

    /// [#8688] 단 영역에서 이 쪽 각주 영역을 뺀 흐름의 아래 끝.
    pub(crate) fn column_flow_bottom(&self, col_area: &LayoutRect) -> f64 {
        let bottom = col_area.y + col_area.height;
        let (left, right) = (col_area.x, col_area.x + col_area.width);
        self.current_footnote_area_tops
            .borrow()
            .iter()
            .filter(|&&(x0, x1, _)| x0 < right - 0.5 && left + 0.5 < x1)
            .fold(bottom, |acc, &(_, _, top)| acc.min(top))
    }

    /// 현재 쪽의 본문 영역과 용지 영역. 칸 안 개체도 `쪽`·`종이` 기준은 칸이 아니라
    /// 이 영역에서 잰다(칸은 개체의 소유 경로일 뿐 기준 영역이 아니다).
    pub(crate) fn page_reference_rects(&self) -> (LayoutRect, LayoutRect) {
        let (x, y, width, height) = self.current_body_area.get();
        let body = LayoutRect {
            x,
            y,
            width,
            height,
        };
        let paper = LayoutRect {
            x: self.current_paper_origin_x.get(),
            y: 0.0,
            width: self.current_paper_width.get(),
            height: self.current_page_height.get(),
        };
        (body, paper)
    }

    /// 단(column) 콘텐츠 레이아웃 전에 페이지 좌표계 상태를 채운다.
    /// build_single_column 과 [#4149] 셀 커서 fast path 프로브가 공유한다 —
    /// 프로브가 전량 빌드와 동일한 좌표계(용지 폭/본문 영역)에서 동작해야
    /// cell_units 메모 등 포인터-키 캐시가 동일 값으로 채워진다.
    pub(crate) fn prime_column_layout_env(&self, layout: &PageLayoutInfo) {
        self.prime_page_layout_env(layout);

        // 문단 테두리 범위 수집 초기화
        self.para_border_ranges.borrow_mut().clear();
        self.paragraph_spacing_consumed.borrow_mut().clear();
        self.whitespace_float_host_line_owner.set(None);
        self.whitespace_host_frames.borrow_mut().clear();
        self.whitespace_host_pending_frame.set(None);
    }

    fn build_single_column(
        &self,
        tree: &mut PageLayoutContext,
        paper_images: &mut Vec<RenderNode>,
        col_content: &ColumnContent,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        measured_tables: &[MeasuredTable],
        layout: &PageLayoutInfo,
        zone_layout: &PageLayoutInfo,
        col_area: &LayoutRect,
        outline_numbering_id: u16,
        wrap_around_paras: &[super::pagination::WrapAroundPara],
        body_wide_reserved: &[(usize, f64)],
        mut resume: Option<&mut ColumnResume<'_>>,
    ) -> (RenderNode, f64, f64) {
        let col_node_id = tree.next_id();
        let mut col_node = RenderNode::new(
            col_node_id,
            RenderNodeType::Column(col_content.column_index),
            layout_rect_to_bbox(col_area),
        );
        // [#3820 Stage 72] typeset은 wrap 문단을 실제 anchor 표가 있는 column에
        // 기록한다. PaginationResult의 전역 목록은 이전 호환 필드라 현재 경로에서는
        // 비어 있다. 전역 목록만 넘기면 기록된 prefix가 layout까지 전달되지 않아
        // right-side Square 표 옆 본문이 소실된다(issue4090 p5/p7/p15/p17).
        // 전역 목록은 기존 synthetic/legacy caller의 fallback으로만 보존한다.
        let column_wrap_around_paras = if col_content.wrap_around_paras.is_empty() {
            wrap_around_paras
        } else {
            &col_content.wrap_around_paras
        };

        self.prime_column_layout_env(layout);
        self.column_is_endnote_flow.set(col_content.endnote_flow);

        // TopAndBottom 글상자/표/이미지의 앵커 문단별 예약 높이 목록
        let mut shape_reserved = self.calculate_shape_reserved_heights(
            paragraphs,
            &col_content.items,
            col_area,
            &layout.body_area,
        );
        // body_area 전체에 걸치는 개체의 예약 높이 병합 (현재 단에도 반영)
        for &(pi, bottom_y) in body_wide_reserved {
            if let Some(existing) = shape_reserved.iter_mut().find(|(p, _)| *p == pi) {
                // The witnessed opening frame has already accounted for the signed
                // offset. The local fallback must not add the lifted portion again.
                let stored_opening = paragraphs.get(pi).is_some_and(|para| {
                    para.controls.iter().any(|control| {
                        matches!(control,
                        Control::Table(table) if signed_hwpunit(table.common.vertical_offset) < 0
                            && stored_leading_topbottom_advance(paragraphs, pi, table).is_some())
                    })
                });
                if stored_opening || bottom_y > existing.1 {
                    existing.1 = bottom_y;
                }
            } else {
                shape_reserved.push((pi, bottom_y));
            }
        }
        let allow_negative_visual_start = col_content.endnote_flow
            && col_content.start_height < -0.5
            && col_content
                .items
                .first()
                .map(|item| page_item_is_treat_as_char_picture_only(item, paragraphs))
                .unwrap_or(false);
        let start_shift = if allow_negative_visual_start {
            col_content.start_height.min(0.0)
        } else {
            super::stored_page_origin::initial_column_band::for_paint(
                paragraphs,
                styles,
                self.profile.get(),
                zone_layout.column_areas.len(),
                col_content,
                page_content,
                self.dpi,
            )
        };
        let visual_col_y = col_area.y + start_shift;
        let visual_col_height = col_area.height - start_shift;
        let mut y_offset = visual_col_y;
        // 조판이 쪽 시작에 소유한 절대 개체와 본문은 같은 프레임 원점을 소비한다.
        // 뒤 호스트에서 다시 프레임 높이를 추정하거나 앞 본문을 그 위에 놓지 않는다.
        for placement in col_content.paragraph_float_placements.values() {
            if placement.flow == super::float_placement::ParagraphFloatFlow::AbsolutePageFrame {
                y_offset = y_offset.max(col_area.y + placement.occupied_bottom);
            }
        }
        // [미주 구분선 아래 여백] 구분선 직후 첫 미주 본문 y 를 구분선의 belowLine 바닥
        // (layout_endnote_separator_item 반환 new_y)으로 floor 한다. 저장 vpos 가 구분선
        // 위(문서끝 재배치된 미주)여도 구분선 아래로 내려 텍스트 가림을 막는다. 정상 vpos
        // (구역끝 미주)는 이미 new_y 이상이라 max 로 불변.
        let mut endnote_sep_body_floor: Option<f64> = None;
        // A full-width paragraph-relative table whose zero-width anchor is at
        // the column origin owns that origin. The next saved line already
        // contains the complete outer table height. Only the other columns
        // should start below this reservation; moving its own anchor to the
        // bottom would add the same band to the table's position twice.
        let stored_topbottom_owner = col_content.items.first().and_then(|first| {
            let owner = first.para_index();
            if !body_wide_reserved.iter().any(|(pi, _)| *pi == owner) {
                return None;
            }
            let para = paragraphs.get(owner)?;
            col_content.items.iter().find_map(|item| {
                let PageItem::Table {
                    para_index,
                    control_index,
                } = item
                else {
                    return None;
                };
                if *para_index != owner {
                    return None;
                }
                let Control::Table(table) = para.controls.get(*control_index)? else {
                    return None;
                };
                stored_leading_topbottom_advance(paragraphs, owner, table)
                    .map(|advance| (owner, advance))
            })
        });
        // body_area 전체에 걸치는 개체: 단 시작 y_offset을 개체 하단 아래로 초기화
        for &(owner, bottom_y) in body_wide_reserved {
            if stored_topbottom_owner.is_some_and(|(pi, _)| pi == owner) {
                continue;
            }
            if bottom_y > y_offset {
                y_offset = bottom_y;
            }
        }
        // [#5792] 앞 쪽에서 잘린 overlay 표의 잔여 행(#4568)이 이 단 상단을 차지하는
        // 형상에서는 본문 흐름이 그 아래에서 시작한다. `reserve_px` 는 typeset 이
        // 같은 값으로 예약한 높이다 — 예약이 0 인 조각(#4514 필러 형상)은 종전대로
        // 흐름을 밀지 않는다. 예약하지 않으면 본문 문단이 잔여 행과 같은 y 에서
        // 시작해 글자가 겹치고, 그 본문이 배치한 표가 잔여 행의 페인트 상한을 깎아
        // 남은 행이 통째로 사라진다.
        let overlay_top_reserve = col_content
            .overlay_continuations
            .iter()
            .map(|cont| cont.reserve_px)
            .fold(0.0_f64, f64::max);
        if overlay_top_reserve > 0.0 {
            y_offset = y_offset.max(col_area.y + overlay_top_reserve);
        }
        // [Task #901 Stage 8/10] TopAndBottom flow-around: anchor paragraph 의 text 가 picture
        // 위에 fit 가능하면 pre-jump skip, render 후 post-jump 적용.
        // (bottom_y, anchor_first_vpos) — Stage 10: vpos_lazy_base 를 anchor first vpos 로
        // 직접 설정. file vpos 가 anchor 첫 줄 vpos 기준 누적이므로, lazy_base 를 anchor
        // 첫 줄 vpos 로 두면 후속 paragraph 의 end_y = col_anchor_y + (vpos_end - first_vpos)
        // → file 의 누적 vpos 가 정확히 visual y 로 매핑됨.
        let mut pending_topbottom_post_jump: Option<(f64, i32)> = None;
        // [Task #412] vpos 보정 anchor: 첫 PageItem 이 실제 렌더링되는 y_offset.
        // body_wide_reserved 푸시 후의 y_offset 이 첫 항목의 vpos(=base) 에 대응됨.
        // 이를 anchor 로 사용해야 vpos→y 변환이 정확함 (col_area.y 는 단 영역 top
        // 으로 vpos=0 이 아니라 vpos=base 도 아닌 일반적으로 어긋난 값).
        // 첫 host 원점은 측정이 확정한 전폭 예약 계획과 같은 좌표를 소비한다.
        if let Some(plan) = col_content.items.first().and_then(|item| match item {
            PageItem::PartialParagraph {
                para_index,
                start_line: 0,
                ..
            } => col_content
                .inline_flow_plans
                .get(para_index)
                .filter(|plan| plan.stored_float_host),
            _ => None,
        }) {
            y_offset = col_area.y + plan.start;
        }
        let has_absolute_page_frame =
            col_content
                .paragraph_float_placements
                .values()
                .any(|placement| {
                    placement.flow == super::float_placement::ParagraphFloatFlow::AbsolutePageFrame
                });
        let col_anchor_y = if has_absolute_page_frame {
            visual_col_y
        } else {
            y_offset
        };

        let mut para_start_y: std::collections::HashMap<usize, f64> =
            std::collections::HashMap::new();
        let mut para_float_lanes: ParaFloatLanes = std::collections::HashMap::new();
        let mut visible_float_exclusions: Vec<VisibleFloatExclusion> = Vec::new();
        // Fixed-position textboxes do not depend on the paragraph cursor. Paint
        // them once before flow layout so following tables see their grown bounds.
        // Blank anchor paragraphs must not consume these object heights again.
        self.layout_column_shapes_pass(
            tree,
            &mut col_node,
            paper_images,
            col_content,
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            layout,
            col_area,
            &para_start_y,
            Some(&mut visible_float_exclusions),
        );
        fixed_textbox_flow::merge_fixed_bands(&mut visible_float_exclusions);
        // [Task #1151 v9 결함 D] paragraph 단위 inline picture 가로 분배 cursor state.
        // 같은 paragraph 의 sibling tac=true picture 들이 가로로 inline 분배 (한컴 native 정합).
        let mut para_inline_state: std::collections::HashMap<
            usize,
            super::layout::paragraph_layout::ParaInlineState,
        > = std::collections::HashMap::new();

        let multi_col_width = if zone_layout.column_areas.len() > 1 {
            let widths: Vec<f64> = zone_layout.column_areas.iter().map(|a| a.width).collect();
            let max_w = widths.iter().cloned().fold(0.0f64, f64::max);
            let min_w = widths.iter().cloned().fold(f64::MAX, f64::min);
            let diff_hu = ((max_w - min_w) / self.dpi * 7200.0).round() as i32;
            if diff_hu > 1000 {
                Some((col_area.width / self.dpi * 7200.0).round() as i32)
            } else {
                None
            }
        } else {
            None
        };
        let zone_column_count = zone_layout.column_areas.len();

        let col_width_hu = (col_area.width / self.dpi * 7200.0).round() as i32;
        let mut prev_tac_seg_applied = false;
        let mut tac_seg_applied_para: Option<usize> = None;
        let mut paragraph_line_box_end = super::endnote_spacing::ParagraphLineBoxEnd::default();
        let mut prev_endnote_title_gap_px = 0.0;
        let mut prev_endnote_title_gap_from_continued_partial = false;
        let mut pending_textless_equation_tail_gap_restore: Option<(EndnoteParaSource, f64)> = None;

        // 고정값 줄간격 TAC 표 병행 (Task #9): 표 하단 비교용
        let mut fix_table_start_y: f64 = 0.0;
        let mut fix_table_visual_h: f64 = 0.0;
        let mut fix_overlay_active = false;

        // vpos 보정을 위한 페이지 기준 vpos 계산
        // 페이지 첫 항목의 vpos를 기준점으로 삼아 모든 페이지에서 vpos 보정 적용
        let saved_inline_heading_page = matches!(col_content.items.first(), Some(PageItem::FullParagraph { para_index })
            if self.profile.get().hwp5_stored_pagination_layout()
                && *para_index > 0
                && paragraphs.get(*para_index).is_some_and(|para| {
                    para.line_segs.len() == 1
                        && (1..=2500).contains(&para.line_segs[0].vertical_pos)
                        && para.controls.len() == 1
                        && matches!(&para.controls[0], Control::Shape(shape) if shape.common().treat_as_char)
                        && !para_has_visible_text(para)
                })
                && paragraphs.get(*para_index - 1).and_then(|para| para.line_segs.last())
                    .is_some_and(|seg| seg.vertical_pos.saturating_add(seg.line_height) > 60_000)
                && paragraphs.get(*para_index + 1).and_then(|para| para.line_segs.first())
                    .is_some_and(|seg| seg.vertical_pos > paragraphs[*para_index].line_segs[0].vertical_pos
                        && seg.vertical_pos < 30_000));
        // 저장 HWP/HWPX 쪽은 첫 vpos가 문단 앞 간격과 정확히 같은 문단으로 시작할 수 있다.
        // 이 vpos는 쪽 원점 자체가 아니라 원점부터의 여백이다.
        // 이후 항목에 쪽 상대 vpos를 적용하기 전에 다음 저장 문단도 같은
        // 단계별 위치 관계에서 자기 앞 간격을 반영하는지 확인한다(#7406, 90쪽).
        // 명시적으로 쪽을 나누는 문단도 양쪽 문단 여백의 완전한 저장
        // 관계가 입증되면 같은 원점을 사용한다. 그 증거가 없는 경계는
        // 첫 vpos를 기준점으로 유지한다(issue1853, 10쪽).
        let stored_first_margin_is_page_relative_in_column = matches!(
            col_content.items.first(),
            Some(PageItem::FullParagraph { para_index })
                if (self.profile.get().hwpx_stored_layout()
                    || self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwp3_native_layout())
                    && !self.profile.get().session_edited()
                    && paragraphs.get(*para_index).is_some_and(|first| {
                        stored_first_margin_is_page_relative(
                            first, paragraphs.get(*para_index + 1), styles, self.dpi,
                        )
                        || (self.profile.get().hwp5_stored_pagination_layout()
                            && super::stored_page_origin::stored_first_paper_picture_is_page_relative(
                                first, paragraphs.get(*para_index + 1), styles, col_area.y, self.dpi,
                            ))
                    })
        );
        let page_square_preserves_source_origin = (self.profile.get().hwpx_stored_layout()
            || self.profile.get().hwp5_stored_pagination_layout())
            && col_content
                .items
                .first()
                .and_then(|item| match item {
                    PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                        Some(*para_index)
                    }
                    PageItem::PartialParagraph {
                        para_index,
                        start_line: 0,
                        ..
                    } => Some(*para_index),
                    _ => None,
                })
                .is_some_and(|first| {
                    stored_page_square_preserves_source_origin(paragraphs, first, layout, self.dpi)
                });
        let opening_tac_origin = (col_content.start_height == 0.0
            && !col_content.endnote_flow
            && !self.profile.get().session_edited()
            && (self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout()))
        .then(|| {
            super::float_placement::restarted_tac::accepted_column_origin(
                &col_content.items,
                &col_content.inline_placements,
                paragraphs,
                styles,
                self.dpi,
            )
        })
        .flatten();
        // 옵션으로 숨긴 쪽 시작 표식은 저장 좌표의 기준을 소유하지 않는다.
        // 다음 실제 흐름 요소를 측정과 배치의 원점 선택에 함께 사용한다.
        let first_flow_item = col_content.items.iter().find(|item| match item {
            PageItem::FullParagraph { para_index } => {
                !self.hidden_empty_paras.borrow().contains(para_index)
            }
            PageItem::Shape {
                para_index,
                control_index,
            } => !col_content
                .paragraph_float_placements
                .get(&(*para_index, *control_index))
                .is_some_and(|placement| placement.resumes_column_text_at_origin()),
            _ => true,
        });
        // 첫 문단과 표는 실제 수용에서 확정한 같은 측정 원점을 소비한다.
        let measured_first_origin = first_flow_item
            .and_then(|item| {
                let para_index = match item {
                    PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                        para_index
                    }
                    _ => return None,
                };
                col_content.paragraph_origins.get(para_index).copied()
            })
            .filter(|origin| {
                !self.profile.get().session_edited()
                    && origin.spacing_before.is_finite()
                    && origin.spacing_before >= 0.0
                    && ((origin.flow_start.abs() <= self.dpi / 7200.0
                        && (y_offset - visual_col_y - origin.flow_start).abs()
                            <= self.dpi / 7200.0)
                        || (!col_content.endnote_flow
                            && col_content.start_height == 0.0
                            && paragraphs.get(origin.paragraph_index).is_some_and(|para| {
                                let paper = LayoutRect {
                                    x: 0.0,
                                    y: 0.0,
                                    width: layout.page_width,
                                    height: layout.page_height,
                                };
                                let frame = super::float_placement::ObjectPlacementFrame {
                                    container: col_area,
                                    column: col_area,
                                    body: &layout.body_area,
                                    paper: &paper,
                                    paragraph_y: col_area.y,
                                    alignment: crate::model::style::Alignment::Left,
                                    dpi: self.dpi,
                                    page_number: self.current_page_number.get(),
                                };
                                frame
                                    .stored_topbottom_host_line_origin(para)
                                    .is_some_and(|line| {
                                        (line - origin.flow_start - origin.spacing_before).abs()
                                            <= self.dpi / 7200.0
                                    })
                            })))
            });
        if let Some(origin) = measured_first_origin {
            // 첫 빈 호스트도 실제로 수용한 자리차지 상자 뒤의 줄을 소유한다.
            // 뒤 항목에서 다시 lazy 원점을 추측하기 전에 같은 측정 원점으로 시작한다.
            y_offset = col_area.y + origin.flow_start;
        }
        let vpos_page_base_init: Option<i32> = if let Some(origin) = measured_first_origin {
            Some(origin.source_vpos_base)
        } else if has_absolute_page_frame {
            Some(0)
        } else {
            opening_tac_origin
                .map(|(_, origin)| origin)
                .or_else(|| first_flow_item
            .and_then(|item| {
                match item {
                    PageItem::FullParagraph { .. } | PageItem::PartialParagraph { .. } => {
                        super::typeset::page_item_vpos_base(item, paragraphs)
                    }
                    PageItem::Table {
                        para_index,
                        control_index,
                    } => {
                        let has_host_line = col_content.items.iter().any(|item| {
                            matches!(item,
                                PageItem::FullParagraph { para_index: owner }
                                    | PageItem::PartialParagraph { para_index: owner, start_line: 0, .. }
                                if owner == para_index)
                        });
                        crate::renderer::float_placement::stored_table_column_origin(
                            paragraphs.get(*para_index)?,
                            paragraphs.get(*para_index + 1),
                            has_host_line,
                            col_content.paragraph_float_placements.get(&(*para_index, *control_index)),
                            styles,
                            self.dpi,
                        )
                    }
                    PageItem::Shape { para_index, .. }
                        if (self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout())
                            && !self.profile.get().session_edited() =>
                    {
                        let para = paragraphs.get(*para_index)?;
                        let line = crate::renderer::float_placement::stored_overlay_host_flow_line(
                            para, paragraphs.get(*para_index + 1),
                        )?;
                        // The empty host owns a real source line even though its
                        // floating table is a Shape item with no flow advance.
                        col_content.items.iter().any(|item| {
                            matches!(item, PageItem::FullParagraph { para_index: owner } if owner == para_index)
                        }).then(|| {
                            let spacing = styles.para_styles.get(para.para_shape_id as usize)
                                .map_or(0, |style| px_to_hwpunit(style.spacing_before, self.dpi));
                            if spacing > 0 && line.vertical_pos == spacing
                                && para.controls.iter().any(|control| matches!(control, Control::Table(table)
                                    if matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)))
                            {
                                0
                            } else {
                                line.vertical_pos
                            }
                        })
                    }
                    // PartialTable/other Shape: 지연 보정 사용
                    _ => None,
                }
            })
            )
            .map(|base| {
                // 저장 HWP5의 새 쪽을 인라인 도형 제목이 열면 그 제목 자체의
                // vpos(예: 1000HU)는 쪽 원점이 아니다. 도형은 자체 좌표로 그려지고
                // 뒤따르는 본문은 쪽-상대 vpos를 그대로 따른다. 제목 vpos를
                // page_base로 빼면 뒤의 문단·표가 그만큼 위로 밀린다.
                if saved_inline_heading_page
                    || stored_first_margin_is_page_relative_in_column
                    || page_square_preserves_source_origin
                {
                    0
                } else if let Some(frame) = first_flow_item.and_then(|item| match item {
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph { para_index, start_line: 0, .. } =>
                        col_content.stored_column_top_spacings.get(para_index),
                    _ => None,
                }) {
                    frame.source_origin_hu
                } else if let Some(PageItem::FullParagraph { para_index }) = first_flow_item {
                    let margin =
                        unstored_first_margin_hu(paragraphs, *para_index, styles, self.dpi);
                    base - margin
                } else {
                    base
                }
            })
        };
        // (base=0 무차별 부여는 다쪽 분할표 연속 컬럼에서 오작동 — HeightCursor 의
        // [Task #1027 Stage C] inter-item VPOS_CORR 상태머신을 HeightCursor 로 캡슐화.
        // vpos_page_base/lazy_base, prev_layout_para, prev_item_was_partial_table(#991:
        // 분할 표 직후 첫 문단은 sequential 신뢰)를 보유하며 항목 사이 vpos 보정을 위임.
        let mut hcursor = HeightCursor::new(
            self.dpi,
            visual_col_y,
            visual_col_height,
            col_anchor_y,
            vpos_page_base_init,
            self.use_hwp3_origin_flow_spacing_before.get(),
            false,
            col_content.endnote_flow && col_content.start_height < -0.5,
            col_content.endnote_flow,
        );
        hcursor.suppress_hwpx_stale_forward = self.profile.get().hwpx_stored_layout();
        hcursor.stored_equation_reflow = self.profile.get().hwp5_container();
        // 쪽 첫 문단(제목 표 host 포함)이 제목 표 아래에서 시작하면 그 문단도 저장 위치
        // (쪽 원점 + 첫 vpos)에 둔다.
        if page_square_preserves_source_origin {
            if let Some(first_vpos) = col_content
                .items
                .first()
                .and_then(|item| match item {
                    PageItem::FullParagraph { para_index }
                    | PageItem::Table { para_index, .. }
                    | PageItem::PartialParagraph {
                        para_index,
                        start_line: 0,
                        ..
                    } => Some(*para_index),
                    _ => None,
                })
                .and_then(|first| paragraphs.get(first))
                .and_then(|para| para.line_segs.first())
                .map(|seg| seg.vertical_pos)
            {
                y_offset = y_offset.max(col_anchor_y + hwpunit_to_px(first_vpos, self.dpi));
            }
        }
        // [#5854] 통짜 합성 LINE_SEG 사다리 판정 — 본문 단에서만 갱신한다. 미주 단은
        // `paragraphs` 가 미주 전용 재색인 배열이라 구역 판정의 근거가 아니므로 본문에서
        // 정해진 값을 그대로 이어 쓴다 (조판 경로 `TypesetEngine` 과 같은 구역 단위 값).
        if !col_content.endnote_flow {
            self.uniform_filler_ladder
                .set(crate::renderer::stored_line_ladder_is_uniform_filler(
                    paragraphs, styles,
                ));
        }
        hcursor.uniform_filler_ladder = self.uniform_filler_ladder.get();
        hcursor.session_edited = self.profile.get().session_edited();
        // [Task #1246] 미주 흐름 컬럼에만 between-notes 마진(HU)을 주입 → HeightCursor 가 새 미주
        // 제목 forward 흐름의 min-gap 보정에 사용. 본문 컬럼은 0 (무영향).
        if col_content.endnote_flow {
            hcursor.endnote_between_notes_hu = self.endnote_between_notes_hu.get();
            hcursor.endnote_note_first_paras = self.endnote_note_first_paras.borrow().clone();
            hcursor.endnote_tail_leading_hu = self.endnote_tail_leading_hu.borrow().clone();
        }

        // 1차 패스: 표, 문단, 텍스트 렌더링 (글상자 제외)
        let mut square_beside_band: Option<(f64, i32, i32)> = None;
        let col_w_hu = px_to_hwpunit(col_area.width, self.dpi);
        let paragraph_last_items: std::collections::HashMap<_, _> = col_content
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| (item.para_index(), index))
            .collect();
        // #7359 p14: the page begins with one saved text line, followed by a
        // visible paragraph-float table and its caption in the next paragraph.
        // Both stored vpos steps carry their own paragraph spacing.  Restrict
        // the page-top fallback to this complete ladder shape; applying it to
        // unrelated first paragraphs grows body-overflow baselines.
        let confirmed_paragraph_spacing = (|| {
            if !self.profile.get().hwp5_stored_pagination_layout()
                || (y_offset - col_area.y).abs() >= 0.5
            {
                return None;
            }
            let (
                Some(PageItem::FullParagraph {
                    para_index: first_pi,
                }),
                Some(PageItem::Table {
                    para_index: host_pi,
                    control_index,
                }),
                Some(PageItem::PartialParagraph {
                    para_index: caption_pi,
                    start_line: 0,
                    ..
                }),
            ) = (
                col_content.items.first(),
                col_content.items.get(1),
                col_content.items.get(2),
            )
            else {
                return None;
            };
            if *host_pi != *first_pi + 1 || *caption_pi != *host_pi {
                return None;
            }
            let first = paragraphs.get(*first_pi)?;
            let host = paragraphs.get(*host_pi)?;
            let Control::Table(table) = host.controls.get(*control_index)? else {
                return None;
            };
            if !first.controls.is_empty()
                || first.line_segs.len() != 1
                || host.line_segs.len() != 1
                || !para_has_non_whitespace_text(first)
                || !para_has_non_whitespace_text(host)
                || !is_para_topbottom_float(&table.common)
                || first.line_segs[0].tag
                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                    != 0
                || host.line_segs[0].tag
                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                    != 0
            {
                return None;
            }
            let first_spacing = styles
                .para_styles
                .get(first.para_shape_id as usize)?
                .spacing_before;
            let host_spacing = styles
                .para_styles
                .get(host.para_shape_id as usize)?
                .spacing_before;
            let first_vpos = hwpunit_to_px(first.line_segs[0].vertical_pos, self.dpi);
            let host_saved_gap = hwpunit_to_px(
                host.line_segs[0].vertical_pos
                    - first.line_segs[0].vertical_pos
                    - first.line_segs[0].line_height
                    - first.line_segs[0].line_spacing,
                self.dpi,
            );
            (first_spacing > 0.5
                && host_spacing > 0.5
                && (first_vpos - first_spacing).abs() < 0.5
                && (host_saved_gap - host_spacing).abs() < 0.5)
                .then_some(*first_pi)
        })()
        .or_else(|| {
            if self.profile.get().session_edited() {
                return None;
            }
            let PageItem::FullParagraph { para_index } = col_content.items.first()? else {
                return None;
            };
            stored_carried_first_line_margin(
                paragraphs.get(*para_index)?,
                paragraphs.get(*para_index + 1),
                styles,
                self.dpi,
                col_area.height,
            )
            .map(|_| *para_index)
        })
        .and_then(|owner| {
            let before = styles
                .para_styles
                .get(paragraphs.get(owner)?.para_shape_id as usize)?
                .spacing_before;
            Some((owner, before))
        })
        .or_else(|| {
            measured_first_origin.map(|origin| (origin.paragraph_index, origin.spacing_before))
        });
        let page_top_axis_restart_spacing = (|| {
            if self.profile.get().session_edited()
                || !(self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwpx_stored_layout())
                || col_content.endnote_flow
                || (y_offset - col_area.y).abs() > f64::EPSILON
            {
                return None;
            }
            let Some(PageItem::FullParagraph { para_index: first }) = col_content.items.first()
            else {
                return None;
            };
            let next = match col_content.items.get(1)? {
                PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph {
                    para_index,
                    start_line: 0,
                    ..
                } => *para_index,
                _ => return None,
            };
            if first.checked_add(1) != Some(next) {
                return None;
            }
            crate::renderer::reflow_spacing::stored_axis_restart_spacing(
                paragraphs.get(*first)?,
                paragraphs.get(next)?,
                styles,
                self.dpi,
            )
            .map(|spacing| (*first, spacing))
        })();
        let mut deferred_paragraph_spacing = std::collections::HashMap::new();
        // [#7418] host 글 조각 기록은 같은 단 안의 바로 다음 표만 쓴다 — 앞 쪽 끝의 기록이
        // 새 쪽 첫 표로 새면 앞 쪽 좌표가 문단 상단이 된다(1480000 4구역: 칸 줄 550개가
        // 용지 밖 1.5px).
        self.host_text_content_bottom.set(None);
        // [#6574] 미주 흐름에서 마지막으로 그린 글줄의 잉크 하단. 그림·도형 항목은 이 값을
        // 남기지 않으므로(`last_item_content_bottom` 을 비운다) 새 문항 제목의 기준으로 따로 든다.
        let mut last_endnote_content_bottom_y: Option<f64> = None;
        let mut prev_item_first_child = col_node.children.len();
        // [#6574] 직전 미주 문단(인덱스, 배치 시작 y) — 같은 미주의 저장 사다리 후속 배치용.
        let mut last_endnote_para_top: Option<(usize, f64)> = None;
        // [#6574] 직전 항목이 그린 글줄(글줄 안 수식 포함) 범위 하단.
        let mut prev_item_ink_bottom_y: Option<f64> = None;
        self.stored_textless_host_end.set(None);
        // [#10177] 이어 하기. 앞 재생이 `first_item` 직전까지 놓은 상태를 되돌려 거기서부터 놓는다.
        // 반복 전 준비는 위에서 이번 입력으로 다시 했다. 되돌리는 것은 반복이 항목 사이에
        // 넘기는 상태(`ColumnFlowLocals`, 엔진의 흐름 상태, 프레임, 용지 그림)뿐이다.
        // `shape_reserved` 는 반복이 읽기만 하므로 이번 입력으로 만든 것을 그대로 쓴다.
        let first_item = match resume
            .as_deref_mut()
            .and_then(|resume| resume.restore.take())
        {
            Some(restore) => {
                // 필드를 더하면 여기서 컴파일이 멈춘다.
                let ColumnResumePoint {
                    item_ordinal: restored_at,
                    engine,
                    frame,
                    paper_images: restored_paper_images,
                    locals,
                } = restore.into_point();
                self.copy_flow_state_from(&engine);
                *tree = frame;
                *paper_images = restored_paper_images;
                // 미주 소유자에서 온 두 표는 이번 재생의 입력이다. 되돌린 뒤 다시 넣는다.
                let endnote_note_first_paras = hcursor.endnote_note_first_paras.clone();
                let endnote_tail_leading_hu = hcursor.endnote_tail_leading_hu.clone();
                column_resume::ColumnFlowLocals {
                    col_node,
                    y_offset,
                    endnote_sep_body_floor,
                    pending_topbottom_post_jump,
                    para_start_y,
                    para_float_lanes,
                    visible_float_exclusions,
                    para_inline_state,
                    prev_tac_seg_applied,
                    tac_seg_applied_para,
                    paragraph_line_box_end,
                    prev_endnote_title_gap_px,
                    prev_endnote_title_gap_from_continued_partial,
                    pending_textless_equation_tail_gap_restore,
                    fix_table_start_y,
                    fix_table_visual_h,
                    fix_overlay_active,
                    hcursor,
                    square_beside_band,
                    deferred_paragraph_spacing,
                    last_endnote_content_bottom_y,
                    prev_item_first_child,
                    last_endnote_para_top,
                    prev_item_ink_bottom_y,
                } = locals;
                hcursor.endnote_note_first_paras = endnote_note_first_paras;
                hcursor.endnote_tail_leading_hu = endnote_tail_leading_hu;
                restored_at
            }
            None => 0,
        };
        for (item_ordinal, item) in col_content.items.iter().enumerate().skip(first_item) {
            if let Some(resume) = resume.as_deref_mut() {
                if resume.capture_at == Some(item_ordinal) {
                    resume.captured = Some(ColumnResumePoint {
                        item_ordinal,
                        engine: self.snapshot_flow_state(),
                        frame: tree.clone(),
                        paper_images: paper_images.clone(),
                        locals: column_resume::ColumnFlowLocals {
                            col_node: col_node.clone(),
                            y_offset,
                            endnote_sep_body_floor,
                            pending_topbottom_post_jump,
                            para_start_y: para_start_y.clone(),
                            para_float_lanes: para_float_lanes.clone(),
                            visible_float_exclusions: visible_float_exclusions.clone(),
                            para_inline_state: para_inline_state.clone(),
                            prev_tac_seg_applied,
                            tac_seg_applied_para,
                            paragraph_line_box_end: paragraph_line_box_end.clone(),
                            prev_endnote_title_gap_px,
                            prev_endnote_title_gap_from_continued_partial,
                            pending_textless_equation_tail_gap_restore:
                                pending_textless_equation_tail_gap_restore.clone(),
                            fix_table_start_y,
                            fix_table_visual_h,
                            fix_overlay_active,
                            hcursor: hcursor.clone(),
                            square_beside_band,
                            deferred_paragraph_spacing: deferred_paragraph_spacing.clone(),
                            last_endnote_content_bottom_y,
                            prev_item_first_child,
                            last_endnote_para_top,
                            prev_item_ink_bottom_y,
                        },
                    });
                }
            }
            crate::diagnostics::perf_counters::record_column_item_layout();
            // 측정에서 전진량이 0인 이월 그림은 보이는 프레임만 그린다.
            // 실제 뒤 글줄이 확정한 단 원점과 이전 문단 상태는 그대로 둔다.
            let stored_picture_keeps_text_origin = match item {
                PageItem::Shape {
                    para_index,
                    control_index,
                } => col_content
                    .paragraph_float_placements
                    .get(&(*para_index, *control_index))
                    .is_some_and(|placement| placement.resumes_column_text_at_origin()),
                _ => false,
            };
            if matches!(item, PageItem::Shape { para_index, control_index }
                if col_content.paragraph_float_placements.get(&(*para_index, *control_index))
                    .is_some_and(|placement| matches!(placement.flow,
                        super::float_placement::ParagraphFloatFlow::AbsolutePageFrame
                        | super::float_placement::ParagraphFloatFlow::AbsoluteOverlay)))
            {
                // 별도 도형 pass가 원래 용지 기하로 그린다. 개체의 뒤 호스트를
                // 현재 본문 문단으로 기록하면 이어지는 조각의 기저가 다시 오염된다.
                continue;
            }
            self.page_top_axis_restart_spacing
                .set(if item_ordinal == 0 {
                    page_top_axis_restart_spacing
                } else {
                    None
                });
            self.page_top_float_caption_spacing_para.set(
                (item_ordinal == 0)
                    .then_some(confirmed_paragraph_spacing.map(|(owner, _)| owner))
                    .flatten(),
            );
            self.confirmed_paragraph_spacing.set(
                (item_ordinal == 0)
                    .then_some(confirmed_paragraph_spacing)
                    .flatten(),
            );
            // vpos 기반 y_offset 보정
            let item_para = match item {
                PageItem::FullParagraph { para_index } => *para_index,
                PageItem::PartialParagraph { para_index, .. } => *para_index,
                PageItem::Table { para_index, .. } => *para_index,
                PageItem::PartialTable { para_index, .. } => *para_index,
                PageItem::Shape { para_index, .. } => *para_index,
                PageItem::EndnoteSeparator {
                    margin_above,
                    margin_below,
                    ..
                } => {
                    // [미주 구분선 위치 — 한컴 정합] 직전 본문 문단 마지막 줄의 trailing
                    // 줄간격(line_spacing)은 한컴이 note 영역에 포함하지 않는다. rhwp 문단
                    // advance 는 포함하므로 그만큼 note 영역(구분선+본문)을 위로 올린다.
                    let trailing_ls_px = if *margin_above == 0 && *margin_below == 0 {
                        hwpunit_to_px(
                            super::note_separator::completed_body_tail_spacing_hu(
                                &col_content.items[..item_ordinal],
                                paragraphs,
                            ),
                            self.dpi,
                        )
                    } else {
                        col_content.items[..item_ordinal]
                            .iter()
                            .rev()
                            .find_map(|it| match it {
                                PageItem::FullParagraph { para_index }
                                | PageItem::PartialParagraph { para_index, .. } => paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.line_segs.last())
                                    .filter(|ls| ls.line_spacing > 0)
                                    .map(|ls| hwpunit_to_px(ls.line_spacing, self.dpi)),
                                _ => None,
                            })
                            .unwrap_or(0.0)
                    };
                    y_offset = (y_offset - trailing_ls_px).max(0.0);
                    let (new_y, _) = self.layout_column_item(
                        tree,
                        &mut col_node,
                        paper_images,
                        &mut para_start_y,
                        &mut deferred_paragraph_spacing,
                        &mut para_float_lanes,
                        &mut visible_float_exclusions,
                        &mut para_inline_state,
                        item,
                        page_content,
                        paragraphs,
                        composed,
                        styles,
                        bin_data_content,
                        measured_tables,
                        layout,
                        col_area,
                        zone_column_count,
                        outline_numbering_id,
                        multi_col_width,
                        y_offset,
                        prev_tac_seg_applied,
                        column_wrap_around_paras,
                        &col_content.wrap_anchors,
                        &col_content.inline_placements,
                        &col_content.inline_flow_plans,
                        &col_content.computed_paragraphs,
                        &col_content.host_compositions,
                        &col_content.paragraph_float_placements,
                        &col_content.stored_column_top_spacings,
                        &col_content.float_pushed_line_spacings,
                    );
                    y_offset = new_y;
                    endnote_sep_body_floor = Some(new_y);
                    continue;
                }
            };
            let confirmed_paragraph_origin = col_content
                .paragraph_origins
                .get(&item_para)
                .copied()
                .filter(|origin| {
                    matches!(item, PageItem::FullParagraph { .. })
                        && !self.profile.get().session_edited()
                        && (y_offset - hcursor.col_area_y - origin.flow_start).abs()
                            <= self.dpi / 7200.0
                });
            if let Some(origin) = confirmed_paragraph_origin {
                self.confirmed_paragraph_spacing
                    .set(Some((origin.paragraph_index, origin.spacing_before)));
            }

            // [#2813] 공백-only host 앵커 줄은 표 스택의 문서순을 보존하는 PageItem일
            // 뿐, 표를 측정한 뒤 다시 그 높이를 소비하는 flow 요소가 아니다. 이 줄을
            // 일반 paragraph로 layout하면 본문 하단 밖에 빈 줄을 재배치해
            // LAYOUT_OVERFLOW를 남긴다. item은 유지해 dump/selection 순서를 보존하고,
            // draw와 advance만 생략한다.
            if is_deferred_blank_para_float_stack_anchor(
                item,
                item_ordinal,
                &col_content.items,
                paragraphs,
            ) {
                continue;
            }
            // [Task #901 Stage 8/10] post-jump 적용: 직전 anchor paragraph 가 flow-around 로
            // 그림 위에 렌더된 경우 후속 paragraph 의 y_offset 을 picture bottom 으로 jump
            // + vpos_lazy_base 를 anchor first_vpos 로 set → file vpos 누적이 visual y 와 정합.
            // Shape/Table item 은 skip (vpos_lazy_base reset 회피).
            let item_is_paragraph = matches!(
                item,
                PageItem::FullParagraph { .. } | PageItem::PartialParagraph { .. }
            );
            if item_is_paragraph {
                if let Some((bottom_y, anchor_first_vpos)) = pending_topbottom_post_jump.take() {
                    // y_offset 이 bottom_y 보다 작으면 jump (예: iris Shape pre-jump 미적용 케이스)
                    if bottom_y > y_offset {
                        y_offset = bottom_y;
                    }
                    // vpos_lazy_base 는 항상 set (anchor first_vpos 기준 후속 paragraph 정합)
                    hcursor.vpos_lazy_base = Some(anchor_first_vpos);
                    hcursor.vpos_page_base = None;
                }
            }
            // TopAndBottom 글상자: 앵커 문단에 도달하면 y_offset을 글상자 하단 아래로 점프
            let mut shape_jumped = false;
            for &(anchor_pi, bottom_y) in &shape_reserved {
                // A confirmed trailing picture gap owns its band after the
                // host line. Do not let the old absolute pre-reservation
                // jump the host or its following text to the picture bottom.
                if col_content.paragraph_float_placements.get(&(anchor_pi, 0))
                    .is_some_and(|placement| placement.flow == super::float_placement::ParagraphFloatFlow::Exclusion
                        && placement.stored_host_origin.is_some()
                        && matches!(paragraphs[anchor_pi].controls.as_slice(), [Control::Picture(pic)]
                            if pic.common.text_wrap == TextWrap::TopAndBottom))
                {
                    continue;
                }
                if stored_topbottom_owner.is_some_and(|(pi, _)| pi == anchor_pi)
                    && item_para == anchor_pi
                {
                    continue;
                }
                // [#9274] host 줄이 닿지 않는 쪽·종이 기준 자리차지 표 밴드는 host 에서
                // 점프하지 않는다 — 뒤 문단은 조판이 밴드로 정한 시작을 따른다.
                let band_below_host = item_para == anchor_pi
                    && {
                        let anchor_para = &paragraphs[anchor_pi];
                        let mut tables = anchor_para
                        .controls
                        .iter()
                        .enumerate()
                        .filter(|(_, control)| {
                            matches!(control, Control::Table(t)
                                if !t.common.treat_as_char
                                    && matches!(t.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom)
                                    && !matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para))
                        })
                        .peekable();
                        tables.peek().is_some()
                            && tables.all(|(ci, _)| {
                                self.page_anchored_table_band_below_host(
                                    anchor_para,
                                    ci,
                                    col_area,
                                    y_offset,
                                )
                                .is_some()
                            })
                    };
                if band_below_host {
                    continue;
                }
                if item_para == anchor_pi && bottom_y > y_offset {
                    // [Task #901 Stage 8] flow-around 시도: anchor 의 text height 가 picture 위
                    // 영역 (col_area.y ~ picture_top_y) 에 fit 가능하면 pre-jump skip.
                    use crate::model::shape::TextWrap;
                    let anchor_para = &paragraphs[anchor_pi];
                    let picture_top_y_opt: Option<f64> =
                        anchor_para.controls.iter().find_map(|c| {
                            let common = match c {
                                Control::Picture(pic) if !pic.common.treat_as_char => {
                                    Some(&pic.common)
                                }
                                Control::Shape(s) if !s.common().treat_as_char => Some(s.common()),
                                Control::Table(t) if !t.common.treat_as_char => Some(&t.common),
                                _ => None,
                            }?;
                            if !matches!(common.text_wrap, TextWrap::TopAndBottom) {
                                return None;
                            }
                            let (_bot, top) =
                                self.calc_shape_bottom_y(c, common, col_area, &layout.body_area);
                            Some(top)
                        });
                    let text_height = composed
                        .get(anchor_pi)
                        .map(|comp| {
                            comp.lines
                                .iter()
                                .map(|line| {
                                    crate::renderer::hwpunit_to_px(
                                        line.line_height + line.line_spacing,
                                        self.dpi,
                                    )
                                })
                                .sum::<f64>()
                        })
                        .unwrap_or(f64::MAX);
                    let fits_above = picture_top_y_opt
                        .map(|top_y| text_height + 4.0 <= (top_y - y_offset))
                        .unwrap_or(false);
                    if fits_above {
                        // Stage 11: 후속 paragraph item 의 first vpos 를 peek 하여 base 직접 계산.
                        // base = next_para_vpos - (bottom_y - col_area.y) * scale^-1
                        // → end_y for next para = bottom_y (iris 직하 정합).
                        let next_para_vpos: Option<i32> = col_content
                            .items
                            .iter()
                            .skip_while(|it| match it {
                                PageItem::FullParagraph { para_index } => *para_index != anchor_pi,
                                PageItem::PartialParagraph { para_index, .. } => {
                                    *para_index != anchor_pi
                                }
                                _ => true,
                            })
                            .skip(1) // anchor item 자체 skip
                            .find_map(|it| match it {
                                PageItem::FullParagraph { para_index }
                                | PageItem::PartialParagraph { para_index, .. } => paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.line_segs.first())
                                    .map(|s| s.vertical_pos),
                                _ => None,
                            });
                        let base_for_post = if let Some(npv) = next_para_vpos {
                            let visual_diff_hu =
                                ((bottom_y - col_area.y) / self.dpi * 7200.0).round() as i32;
                            npv - visual_diff_hu
                        } else {
                            anchor_para
                                .line_segs
                                .first()
                                .map(|s| s.vertical_pos)
                                .unwrap_or(0)
                        };
                        pending_topbottom_post_jump = Some((bottom_y, base_for_post));
                    } else {
                        // [#4533 HWP3] 쪽·용지 기준 표의 배제 영역을 적용할 수 없을 때만 저장 줄 판정으로 돌아간다.
                        let tot = picture_top_y_opt.map(|top| bottom_y - top).unwrap_or(0.0);
                        let host_lh_px = anchor_para
                            .line_segs
                            .iter()
                            .find(|s| s.tag & 0x8000_0000 == 0)
                            .map(|s| hwpunit_to_px(s.line_height, self.dpi));
                        let next_gap_px = paragraphs
                            .get(anchor_pi + 1)
                            .and_then(|np| np.line_segs.first())
                            .zip(anchor_para.line_segs.first())
                            .filter(|(ns, hs)| ns.vertical_pos > hs.vertical_pos)
                            .map(|(ns, hs)| {
                                hwpunit_to_px(ns.vertical_pos - hs.vertical_pos, self.dpi)
                            });
                        let is_float_table_anchor = anchor_para.controls.iter().any(|c| {
                            matches!(c, Control::Table(t)
                            if !t.common.treat_as_char
                                && matches!(
                                    t.common.text_wrap,
                                    crate::model::shape::TextWrap::TopAndBottom
                                ))
                        });
                        let hwp3_no_reserve = (self.profile.get().hwp3_native_layout()
                            || (self.profile.get().hwp3_layout()
                                && self.profile.get().hwpx_container()))
                            && is_float_table_anchor
                            && tot > 1.0
                            && host_lh_px.is_some_and(|lh| lh < tot * 0.25)
                            && next_gap_px.is_some_and(|g| g < tot * 0.25);
                        if !hwp3_no_reserve {
                            y_offset = bottom_y;
                            shape_jumped = true;
                        }
                    }
                }
            }

            let current_is_endnote_question_title =
                col_content.endnote_flow && self.endnote_para_starts_note(item_para);
            let current_endnote_source = if col_content.endnote_flow {
                self.endnote_para_source_for(item_para)
            } else {
                None
            };
            if current_is_endnote_question_title {
                if let (Some((pending_source, delta)), Some(current_source)) = (
                    pending_textless_equation_tail_gap_restore.as_ref(),
                    current_endnote_source.as_ref(),
                ) {
                    if !same_endnote_control(pending_source, current_source) {
                        // textless equation tail 뒤 제목에서 생략한 logical gap은
                        // 해당 미주의 본문까지는 적용하지 않는다. 다음 미주 제목을
                        // 만날 때만 vpos base에 복원해 후속 문항이 같이 당겨지지
                        // 않게 한다.
                        hcursor.shift_vpos_base_for_rendered_delta(*delta);
                        pending_textless_equation_tail_gap_restore = None;
                    }
                }
            }
            let y_before_vpos = y_offset;
            let prev_item_content_bottom_y = if item_ordinal > 0 {
                let content_bottom_y = self.last_item_content_bottom.get();
                content_bottom_y.is_finite().then_some(content_bottom_y)
            } else {
                None
            };
            hcursor.prev_item_content_bottom_y = prev_item_content_bottom_y;
            if col_content.endnote_flow {
                // 자리차지(비-TAC) 그림 항목 뒤의 흐름 y 는 그림 바닥이다.
                let prev_float_shape = item_ordinal
                    .checked_sub(1)
                    .and_then(|idx| col_content.items.get(idx))
                    .and_then(|prev_item| match prev_item {
                        PageItem::Shape {
                            para_index,
                            control_index,
                        } => paragraphs.get(*para_index)?.controls.get(*control_index),
                        _ => None,
                    })
                    .is_some_and(|ctrl| match ctrl {
                        Control::Picture(pic) => !pic.common.treat_as_char,
                        Control::Shape(shape) => !shape.common().treat_as_char,
                        _ => false,
                    });
                // 직전 항목이 그린 글줄의 줄 상자 하단. `last_item_content_bottom` 은 수식만 있는
                // 줄을 빈 줄로 보아 줄 위를 남기므로 제목 간격의 기준으로 쓰지 않는다.
                let prev_item_line_bottom = col_node
                    .children
                    .get(prev_item_first_child..)
                    .and_then(|nodes| {
                        nodes
                            .iter()
                            .filter_map(max_text_line_box_bottom)
                            .reduce(f64::max)
                    });
                prev_item_ink_bottom_y = col_node
                    .children
                    .get(prev_item_first_child..)
                    .and_then(|nodes| {
                        nodes
                            .iter()
                            .filter_map(max_text_line_subtree_bottom)
                            .reduce(f64::max)
                    })
                    .or(prev_item_ink_bottom_y);
                if prev_float_shape {
                    last_endnote_content_bottom_y = Some(y_offset);
                } else if prev_item_line_bottom.is_some() {
                    last_endnote_content_bottom_y = prev_item_line_bottom;
                }
            }
            prev_item_first_child = col_node.children.len();
            hcursor.prev_item_flow_line_bottom_y = if item_ordinal > 0 {
                let bottom = self.last_item_flow_line_bottom.get();
                bottom.is_finite().then_some(bottom)
            } else {
                None
            };
            // 다음 미주 앞 간격은 빈 줄을 포함한 실제 점유 끝에서 시작한다.
            // 콘텐츠 하단은 가시 영역 검사에 남겨 두고 흐름 줄 상자와 구별한다.
            let prev_item_occupied_end_y = super::endnote_spacing::occupied_end(
                prev_item_content_bottom_y,
                hcursor.prev_item_flow_line_bottom_y,
            );
            // 저장 좌표의 되감김은 vpos 연결만 끊는다. 실제 방출한 앞 항목이
            // 완성 미주의 마지막 줄을 소유하는지는 별도로 보존한다.
            let complete_note_boundary = col_content.items[..item_ordinal]
                .last()
                .and_then(page_item_para_index)
                .zip(current_endnote_source.as_ref())
                .is_some_and(|(previous_index, current_source)| {
                    paragraphs.get(previous_index).is_some_and(|previous| {
                        super::endnote_spacing::starts_note_after_complete_tail(
                            self.endnote_para_source_for(previous_index).as_ref(),
                            current_source,
                            item,
                            &col_content.items[..item_ordinal],
                            previous_index,
                            previous.line_segs.len(),
                        )
                    })
                });
            // 같은 단의 완성 미주 경계는 실제 점유 끝과 문서 간격을 소비한다.
            // 단에 들어가지 않는 제목은 pagination의 fit 경로가 처리해야 한다.
            let owned_paragraph_origin = complete_note_boundary
                .then(|| {
                    let occupied = prev_item_occupied_end_y?;
                    let origin = super::endnote_spacing::origin_after_gap(
                        y_offset,
                        Some(occupied),
                        hcursor.remaining_endnote_gap_px(hwpunit_to_px(
                            self.endnote_between_notes_hu.get().max(0),
                            self.dpi,
                        )),
                    );
                    let head = composed.get(item_para)?.lines.first()?;
                    let spacing_before = paragraphs
                        .get(item_para)
                        .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                        .map_or(0.0, |s| s.spacing_before);
                    (origin + spacing_before + hwpunit_to_px(head.line_height, self.dpi)
                        <= col_area.y + col_area.height)
                        .then_some(origin)
                })
                .flatten();
            let stored_table_successor_origin = item_ordinal
                .checked_sub(1)
                .and_then(|previous| {
                    // 글 있는 호스트는 표 항목 뒤에 자기 글줄 항목을 둔다. 그 글줄이 표 위에서
                    // 끝났다는 증언은 조판이 같은 배치의 후속 줄 원점으로 이미 확정했다
                    // (성북구 148쪽 문단 1388 → 1389).
                    match col_content.items.get(previous)? {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. } => previous
                            .checked_sub(1)
                            .and_then(|table| col_content.items.get(table))
                            .filter(|item| {
                                matches!(item,
                                PageItem::Table { para_index: owner, .. }
                                | PageItem::PartialTable { para_index: owner, .. }
                                    if owner == para_index)
                            }),
                        item => Some(item),
                    }
                })
                .and_then(|previous| {
                    let (owner, control_index) = match previous {
                        PageItem::Table {
                            para_index,
                            control_index,
                        }
                        | PageItem::PartialTable {
                            para_index,
                            control_index,
                            ..
                        } => (para_index, control_index),
                        _ => return None,
                    };
                    let starts_paragraph = matches!(
                        item,
                        PageItem::FullParagraph { .. }
                            | PageItem::PartialParagraph { start_line: 0, .. }
                    );
                    if !starts_paragraph {
                        return None;
                    }
                    col_content
                        .paragraph_float_placements
                        .get(&(*owner, *control_index))?
                        .stored_successor_line_origin
                        .filter(|&origin| {
                            super::height_cursor::stored_frame_successor(
                                *owner, item_para, paragraphs, origin, self.dpi,
                            )
                        })
                        .map(|origin| col_area.y + origin)
                });
            hcursor.owned_origin = owned_paragraph_origin
                .map(super::height_cursor::FlowOrigin::Paragraph)
                .or_else(|| {
                    stored_table_successor_origin.map(super::height_cursor::FlowOrigin::Line)
                });
            // [#4613 · #4599 밴드-플로우] 전방 스냅 기각 판정용 — vpos_adjust 이전의 순차 흐름 위치.
            let y_before_vpos_adjust = y_offset;
            // [#4639 · #4599 ⑧] TAC-직후 보정 스킵의 예외 — 직전 TAC host 문단이 비-TAC
            // TopAndBottom Shape/Picture float 를 함께 앵커한 경우, TAC 전진은 표
            // 줄만 소비하고 그림 밴드는 흐름에 남는다(36442008 p1: 그림
            // 706.7..911.3 위로 '붙임' 절이 220.8px 겹침 — 한글 2022 캐시 PDF·저장
            // 사다리 모두 955.2 실측). 이때는 저장 사다리 보정을 허용해 후속
            // 문단이 그림 밴드 아래로 스냅되게 한다. hwpx stored layout 한정.
            let prev_tac_host_sibling_float = prev_tac_seg_applied
                && self.profile.get().hwpx_stored_layout()
                && tac_seg_applied_para
                    .or(hcursor.prev_layout_para)
                    .and_then(|pi| paragraphs.get(pi))
                    .is_some_and(|p| {
                        p.controls
                            .iter()
                            .any(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                            && p.controls.iter().any(|c| {
                                let cm = match c {
                                    Control::Shape(sh) => sh.common(),
                                    Control::Picture(pic) => &pic.common,
                                    _ => return false,
                                };
                                !cm.treat_as_char
                                    && matches!(
                                        cm.text_wrap,
                                        TextWrap::TopAndBottom | TextWrap::Square
                                    )
                                    && matches!(
                                        cm.vert_rel_to,
                                        crate::model::shape::VertRelTo::Para
                                    )
                            })
                    });
            // [편집 세션] 분할 표 조각은 typeset 이 fresh 컷으로 이 쪽 잔여에
            // 배치한 신생 아이템이다 — 저장 사다리 전방 점프로 당기면 조각이 쪽
            // 하단 밖에 그려진다(셀 Enter 재현: 조각이 쪽 하단을 수백 px 넘김).
            // 이 쪽에 선행 아이템이 있는 조각은 흐름 y 를 신뢰한다.
            let session_fresh_partial_table = self.profile.get().session_edited()
                && item_ordinal > 0
                && matches!(item, PageItem::PartialTable { .. });
            // [편집 세션] 저장 사다리의 음수 줄간격은 줄 상자를 글자보다 좁게
            // 만들어(lh > 0 · ls < 0 → 상자가 글자보다 낮음), 흐름 커서가 글자
            // 하단보다 위에 머문다. 편집으로 표가 이 쪽에 재배치되면 그 좁은
            // 상자 위치에 표를 그려 앞 문구를 문다. 한글은 재조판에서 표를
            // 글자 아래에 놓는다.
            if self.profile.get().session_edited()
                && item_ordinal > 0
                && matches!(item, PageItem::Table { .. } | PageItem::PartialTable { .. })
            {
                if let Some(text_bottom) = painted_flow_text_bottom(&col_node) {
                    if y_offset < text_bottom {
                        y_offset = text_bottom;
                    }
                }
            }
            hcursor.stored_boundary_spacing_before = 0.0;
            if !shape_jumped
                && !stored_picture_keeps_text_origin
                && !session_fresh_partial_table
                && !self.hidden_empty_paras.borrow().contains(&item_para)
                && (!prev_tac_seg_applied
                    || current_is_endnote_question_title
                    || prev_tac_host_sibling_float)
            {
                // [Task #1027 Stage C] inter-item VPOS_CORR 보정을 HeightCursor 에 위임 (동작 동일).
                // 이전 문단 overlay-shape/분할표 bypass, page/lazy base 산출, sb 차감,
                // ≤8px 백워드 클램프를 모두 캡슐화 (Stage A/B 함수 결합). 렌더러·페이지네이터 공유.
                // [#7351] continuation/이미 그린 host는 앞 간격을 다시 그리지 않는다.
                // 첫 조각이 실제 host 글줄을 그리면 그 앞 간격은 같은 원점에서 한 번 소유한다.
                let opening_host_owns_lead = match item {
                    PageItem::PartialTable { para_index, control_index, is_continuation: false, .. } => {
                        paragraphs.get(*para_index).is_some_and(|para| {
                            matches!(para.controls.get(*control_index), Some(Control::Table(table))
                                if composed.get(*para_index).is_some()
                                    && crate::renderer::float_placement::partial_table_opening_host_owns_lead(
                                        para, table, *control_index,
                                        self.pre_emitted_host_paras.borrow().contains(para_index),
                                    ))
                        })
                    }
                    _ => false,
                };
                hcursor.curr_item_is_table_fragment =
                    matches!(item, PageItem::PartialTable { .. }) && !opening_host_owns_lead;
                if let Some(start) = hcursor.bind_stored_frame_successor(
                    y_offset,
                    item_para,
                    paragraphs,
                    styles,
                    &col_content.paragraph_float_placements,
                ) {
                    y_offset = start;
                } else if !hcursor.bind_computed_paragraph_successor(
                    y_offset,
                    item_para,
                    paragraphs,
                    styles,
                    &col_content.paragraph_origins,
                ) {
                    y_offset = hcursor.vpos_adjust(y_offset, item_para, paragraphs, styles);
                }
                hcursor.curr_item_is_table_fragment = false;
            } // !shape_jumped
              // [#5699 H1] 밴드-바닥 활성 단(사다리-미계상 표를 이 단에서 교정): 저장
              // vpos 는 표 밴드를 모르는 좌표계다. 후방 스냅은 순차 흐름과 바닥 중
              // 큰 쪽 아래로 내려가지 못한다 — 바닥 상수만으로 막으면 연속 문단이
              // 같은 y 에 적층되고(9·※ 실측), 순차 흐름만으로 막으면 스냅이
              // vpos_adjust 밖 경로에서 온 아이템을 놓친다.
            if hcursor.min_flow_floor > f64::MIN {
                // 공통 저장 경계가 확정한 위 간격 뒤의 글줄 시작을 보호한다.
                // 실제 표 바닥은 유지하며 논리 문단 상단만 간격 앞에 둘 수 있다.
                let saved_empty_slot = y_before_vpos_adjust < hcursor.min_flow_floor
                    && self.profile.get().hwp5_stored_pagination_layout()
                    && !self.profile.get().session_edited()
                    && matches!(item, PageItem::FullParagraph { .. })
                    && (|| {
                        let PageItem::Table {
                            para_index,
                            control_index,
                        } = col_content.items.get(item_ordinal.checked_sub(1)?)?
                        else {
                            return None;
                        };
                        let Control::Table(table) =
                            paragraphs.get(*para_index)?.controls.get(*control_index)?
                        else {
                            return None;
                        };
                        let end = col_content
                            .inline_placements
                            .get(&(*para_index, *control_index))?
                            .advance_end?;
                        let para = paragraphs.get(item_para)?;
                        let [line] = para.line_segs.as_slice() else {
                            return None;
                        };
                        let style = styles.para_styles.get(para.para_shape_id as usize)?;
                        let paints_border_or_fill = style
                            .border_fill_id
                            .checked_sub(1)
                            .and_then(|index| styles.border_styles.get(usize::from(index)))
                            .is_some_and(|border| {
                                border.borders.iter().any(|line| {
                                    line.line_type != crate::model::style::BorderLineType::None
                                }) || border.fill_color.is_some()
                                    || border.pattern.is_some()
                                    || border.gradient.is_some()
                                    || border.image_fill.is_some()
                            });
                        (para_index.checked_add(1) == Some(item_para)
                            && table.common.treat_as_char
                            && !table.common.affect_line_spacing
                            && (col_area.y + end - y_before_vpos_adjust).abs() <= self.dpi / 7200.0
                            && para.text.is_empty()
                            && para.controls.is_empty()
                            && !para.stored_text_partition_is_dirty()
                            && line.tag
                                & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                            && line.line_height > 0
                            && line.line_height.checked_add(line.line_spacing) == Some(0)
                            && style.head_type == crate::model::style::HeadType::None
                            && !paints_border_or_fill)
                            .then_some(())
                    })()
                    .is_some();
                // 저장 TAC 전진에 붙은, 칠할 내용이 없는 0전진 줄은 상자 안에서 시작할 수 있다.
                // 실제 표의 하한은 다음 가시 문단에도 남긴다.
                let guard = if saved_empty_slot {
                    y_before_vpos_adjust
                } else {
                    y_before_vpos_adjust.max(hcursor.min_flow_floor)
                } - hcursor.stored_boundary_spacing_before;
                if y_offset < guard {
                    y_offset = guard;
                }
                if std::env::var("RHWP_5699_DBG").is_ok() {
                    eprintln!(
                        "DBG5699 pi={} y_before={:.1} y_now={:.1} floor={:.1}",
                        item_para, y_before_vpos_adjust, y_offset, hcursor.min_flow_floor
                    );
                }
            }
            // [#7696] 쪽·종이 기준 자리차지 그림·도형의 밴드가 민 문단은 측정이 확정한 시작
            // (밴드 하단)에서 그린다. 배치는 밴드를 따로 판정하지 않는다 — 측정과 배치가 같은
            // 줄 시작을 써야 쪽 넘김과 그리기가 갈라지지 않는다.
            // 표 문단도 측정(`prepare_table_paragraph_column`)이 같은 밴드로 시작을 확정한다.
            if item_is_paragraph || matches!(item, PageItem::Table { .. }) {
                if let Some(&start) = col_content.page_band_flow_starts.get(&item_para) {
                    let band_start = col_area.y + start;
                    if band_start > y_offset + 0.5 {
                        y_offset = band_start;
                    }
                }
            }
            // Empty Square sibling 표 직전의 본문은 같은 물리 페이지의 raw LINE_SEG
            // 좌표를 따른다. 일반 cursor가 앞선 표의 측정 높이만큼 늦어지면 본문이
            // 다음 pair(표 2/그림 9) 위에 그려진다. 다음 항목이 정확히 이 pair이고,
            // 저장 위치에서 현재 줄 조각 전체가 pair 상단 전에 끝나는 경우에만
            // backward snap을 허용한다.
            let next_square_sibling_top = col_content
                .items
                .iter()
                .skip(item_ordinal + 1)
                // HWP5에서는 각주가 붙은 heading/bullet과 그 다음 본문 문단 뒤에
                // sibling pair가 이어질 수 있다. 그 두 문단까지 같은 raw-vpos run으로
                // 보되, 더 먼 내용까지 끌어오지 않도록 look-ahead를 두 item으로 한정한다.
                .take(2)
                .find_map(|next| match next {
                    PageItem::Table { para_index, .. }
                        if paragraphs
                            .get(*para_index)
                            .is_some_and(para_is_empty_square_sibling_table_anchor) =>
                    {
                        paragraphs.get(*para_index).and_then(|next_para| {
                            empty_square_sibling_table_saved_top(next_para, &col_area, self.dpi)
                        })
                    }
                    _ => None,
                });
            if self.profile.get().hwp5_stored_pagination_layout()
                && item_is_paragraph
                && next_square_sibling_top.is_some()
                && paragraphs.get(item_para).is_some_and(para_has_visible_text)
            {
                let (start_line, end_line) = match item {
                    PageItem::FullParagraph { .. } => composed
                        .get(item_para)
                        .map(|comp| (0, comp.lines.len()))
                        .unwrap_or((0, 0)),
                    PageItem::PartialParagraph {
                        start_line,
                        end_line,
                        ..
                    } => (*start_line, *end_line),
                    _ => (0, 0),
                };
                let stored_top = paragraphs
                    .get(item_para)
                    .and_then(|para| {
                        para.line_segs.iter().find(|seg| {
                            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                    })
                    .map(|seg| col_area.y + hwpunit_to_px(seg.vertical_pos, self.dpi));
                let visual_height = composed
                    .get(item_para)
                    .map(|comp| {
                        let end = end_line.min(comp.lines.len());
                        (start_line.min(end)..end)
                            .map(|line_idx| {
                                let line = &comp.lines[line_idx];
                                hwpunit_to_px(line.line_height, self.dpi)
                                    + if line_idx + 1 < end {
                                        hwpunit_to_px(line.line_spacing, self.dpi)
                                    } else {
                                        0.0
                                    }
                            })
                            .sum::<f64>()
                    })
                    .unwrap_or(0.0);
                if let (Some(square_top), Some(stored_top)) = (next_square_sibling_top, stored_top)
                {
                    if stored_top + visual_height <= square_top - 0.5 && stored_top + 0.5 < y_offset
                    {
                        y_offset = stored_top;
                        // 이 특수 page-relative snap 뒤에는 기존 상대 ladder를 다음
                        // table에 재사용하지 않는다. pair 자체는 lane의 raw 좌표가 단일
                        // 진실원천이고, 후속 쪽에서 새 base가 잡힌다.
                        hcursor.vpos_page_base = None;
                        hcursor.vpos_lazy_base = None;
                    }
                }
            }
            let current_title_tail_backtracked =
                current_is_endnote_question_title && y_offset < y_before_vpos - 32.0;
            let current_large_gap_title_compacted_by_cursor = current_is_endnote_question_title
                && col_content.endnote_flow
                && self.endnote_between_notes_hu.get() > 3000
                && y_offset < y_before_vpos - 0.5;
            let current_line_height_px = paragraphs
                .get(item_para)
                .and_then(|p| p.line_segs.first())
                .map(|seg| hwpunit_to_px(seg.line_height.max(0), self.dpi))
                .unwrap_or(0.0);
            let endnote_title_direct_bottom_fit = current_is_endnote_question_title
                && col_content.endnote_flow
                && current_line_height_px > 0.0
                && y_offset + current_line_height_px > col_area.y + col_area.height + 0.5
                && y_offset <= col_area.y + col_area.height + 80.0;
            if endnote_title_direct_bottom_fit {
                // TAC/수식 직후에는 prev_tac_seg_applied 때문에 HeightCursor 보정이
                // 생략될 수 있다. 그래도 새 문항 제목 1줄이 단 하단 안쪽에 들어가면
                // 한컴/PDF처럼 제목 tail만 현재 단에 남긴다.
                y_offset = (col_area.y + col_area.height - current_line_height_px - 7.0)
                    .max(col_area.y)
                    .min(y_offset);
            }
            let endnote_title_bottom_fit_applied = current_is_endnote_question_title
                && current_line_height_px > 0.0
                && y_offset < y_before_vpos - 0.5
                && y_before_vpos + current_line_height_px > col_area.y + col_area.height + 0.5
                && y_offset + current_line_height_px <= col_area.y + col_area.height + 0.5;
            let mut compacted_equation_tail_title_gap = false;
            let compact_single_equation_tail_gap_profile = self.endnote_between_notes_hu.get() > 0
                && self.endnote_between_notes_hu.get() <= ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU;
            if compact_single_equation_tail_gap_profile
                && owned_paragraph_origin.is_none()
                && current_is_endnote_question_title
                && col_content.endnote_flow
                && !endnote_title_direct_bottom_fit
                && !endnote_title_bottom_fit_applied
            {
                if let (Some(prev_pi), Some(prev_content_bottom_y), Some(current_para)) = (
                    hcursor.prev_layout_para,
                    prev_item_content_bottom_y,
                    paragraphs.get(item_para),
                ) {
                    if let Some(prev_para) = paragraphs.get(prev_pi) {
                        if let Some(compacted_y) =
                            compact_endnote_title_gap_after_single_equation_tail(
                                prev_para,
                                current_para,
                                prev_content_bottom_y,
                                y_offset,
                                prev_endnote_title_gap_px,
                                item_ordinal,
                                self.dpi,
                            )
                        {
                            y_offset = compacted_y.max(col_area.y);
                            hcursor.vpos_page_base = None;
                            hcursor.vpos_lazy_base = None;
                            compacted_equation_tail_title_gap = true;
                        }
                    }
                }
            }
            // [Task #1355] 미주 제목 saved-vpos 점프에 의한 gap 이중계상 정정.
            // 직전 미주 콘텐츠의 trailing line-spacing 이 흐름에 "미주 사이" gap 을 이미
            // 만들었는데(flow_advance ≈ gap), 제목의 saved LINE_SEG vpos 가 직전 bottom 보다
            // 크게 점프(원본에서 단/쪽 경계를 건넌 미주)하면 vpos_adjust 가 saved 기준으로 gap
            // 을 한 번 더 더해 제목 앞 여백이 약 2배가 된다(예: p18 문30 → 문24 답안 본문 초과).
            // 이때만 제목을 흐름 위치(y_before_vpos)로 되돌려 gap 을 한 번만 남긴다.
            // saved-vpos 점프가 작은 일반 순차 미주(2022_oct q19 등)는 vpos_adjust 가 정답
            // 이므로 제외 — flow_advance 만으로는 양자 시그니처가 동일(둘 다 ≈gap)해 구분 불가,
            // saved-vpos 점프량(원본 단/쪽 경계 신호)으로 구분한다.
            if current_is_endnote_question_title
                && owned_paragraph_origin.is_none()
                && col_content.endnote_flow
                && !compacted_equation_tail_title_gap
                && !endnote_title_direct_bottom_fit
                && !endnote_title_bottom_fit_applied
                && !current_title_tail_backtracked
                && prev_endnote_title_gap_px > 0.0
                && y_offset > y_before_vpos + 4.0
            {
                let cur_first_vpos = paragraphs
                    .get(item_para)
                    .and_then(|p| p.line_segs.first())
                    .map(|s| s.vertical_pos);
                let prev_last_bottom_vpos = hcursor
                    .prev_layout_para
                    .and_then(|pi| paragraphs.get(pi))
                    .and_then(|p| p.line_segs.last())
                    .map(|s| s.vertical_pos + s.line_height);
                let saved_delta_hu = match (cur_first_vpos, prev_last_bottom_vpos) {
                    (Some(cf), Some(pb)) => cf - pb,
                    _ => 0,
                };
                // 이중계상은 직전 미주 문단이 "수식 전용(보이는 텍스트 없음)" tail 일 때만
                // 발생한다(수식 tail 의 trailing line-spacing 인플레이션 + saved-vpos 점프).
                // 직전이 텍스트 문단이면 vpos_adjust 가 정답이므로 제외(2022_sep q15,
                // 2022_oct q29 회귀 방지).
                let prev_is_textless = hcursor
                    .prev_layout_para
                    .and_then(|pi| paragraphs.get(pi))
                    .map(|p| !para_has_visible_text(p))
                    .unwrap_or(false);
                if let Some(prev_bottom) = prev_item_content_bottom_y {
                    let flow_advance = y_before_vpos - prev_bottom;
                    if prev_is_textless
                        && flow_advance >= prev_endnote_title_gap_px * 0.9
                        && flow_advance <= prev_endnote_title_gap_px * 1.25
                        && saved_delta_hu > 5000
                    {
                        y_offset = y_before_vpos;
                        hcursor.vpos_page_base = None;
                        hcursor.vpos_lazy_base = None;
                        compacted_equation_tail_title_gap = true;
                    }
                }
            }
            if current_is_endnote_question_title
                && owned_paragraph_origin.is_none()
                && col_content.endnote_flow
                && !endnote_title_direct_bottom_fit
                && !endnote_title_bottom_fit_applied
                && !compacted_equation_tail_title_gap
            {
                let section_between_notes_gap_px = hcursor.remaining_endnote_gap_px(hwpunit_to_px(
                    self.endnote_between_notes_hu.get(),
                    self.dpi,
                ));
                let zero_between_large_separator_profile =
                    self.current_endnote_zero_between_large_separator_profile();
                let effective_endnote_title_gap_px = if zero_between_large_separator_profile {
                    section_between_notes_gap_px
                } else if prev_endnote_title_gap_px >= 50.0 {
                    prev_endnote_title_gap_px
                } else {
                    section_between_notes_gap_px
                };
                let previous_item_para_index = item_ordinal
                    .checked_sub(1)
                    .and_then(|idx| col_content.items.get(idx))
                    .and_then(|prev_item| match prev_item {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. } => Some(*para_index),
                        _ => None,
                    });
                if let (Some(prev_pi), Some(prev_content_bottom_y)) = (
                    previous_item_para_index.or(hcursor.prev_layout_para),
                    prev_item_content_bottom_y,
                ) {
                    if let Some(prev_para) = paragraphs.get(prev_pi) {
                        let prev_has_textless_equation_tail = inline_equation_count(prev_para) > 0
                            && !para_has_visible_text(prev_para);
                        if prev_has_textless_equation_tail && effective_endnote_title_gap_px >= 50.0
                        {
                            let saved_head_gap_px = paragraphs
                                .get(item_para)
                                .and_then(|current_para| {
                                    let current_source = self.endnote_para_source_for(item_para)?;
                                    let prev_source = self.endnote_para_source_for(prev_pi)?;
                                    if current_source.note_para_index != 0
                                        || same_endnote_control(&current_source, &prev_source)
                                    {
                                        return None;
                                    }
                                    let is_last_column = (col_content.column_index as usize + 1)
                                        >= zone_layout.column_areas.len().max(1);
                                    let visible_separator_large_between_profile =
                                        self.endnote_between_notes_hu.get() > 3000
                                            && self.endnote_separator_above_hu.get()
                                                <= ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU
                                            && self.endnote_separator_below_hu.get()
                                                <= ENDNOTE_BETWEEN_NOTES_BASE_FLOW_HU;
                                    if !is_last_column || !visible_separator_large_between_profile {
                                        return None;
                                    }
                                    let mut saw_visible_body_before_large_tac = false;
                                    let mut current_head_has_large_tac = false;
                                    for (next_pi, next_para) in
                                        paragraphs.iter().enumerate().skip(item_para + 1).take(24)
                                    {
                                        let Some(next_source) =
                                            self.endnote_para_source_for(next_pi)
                                        else {
                                            continue;
                                        };
                                        if !(same_endnote_control(&current_source, &next_source)
                                            && next_source.note_para_index
                                                > current_source.note_para_index
                                            && next_source.note_para_index
                                                <= current_source.note_para_index + 8)
                                        {
                                            continue;
                                        }
                                        if !para_has_visible_text(next_para)
                                            && para_large_tac_picture_or_shape_height_px(
                                                next_para, self.dpi,
                                            )
                                            .is_some_and(|height| height >= 80.0)
                                            && saw_visible_body_before_large_tac
                                        {
                                            current_head_has_large_tac = true;
                                            break;
                                        }
                                        if para_has_visible_text(next_para) {
                                            saw_visible_body_before_large_tac = true;
                                        }
                                    }
                                    if !current_head_has_large_tac {
                                        return None;
                                    }
                                    let prev_seg = prev_para.line_segs.last()?;
                                    let current_first =
                                        current_para.line_segs.first()?.vertical_pos;
                                    let prev_content_bottom =
                                        prev_seg.vertical_pos + prev_seg.line_height;
                                    let saved_gap_hu = (current_first - prev_content_bottom).max(0);
                                    if saved_gap_hu <= 0 {
                                        return None;
                                    }
                                    let saved_gap_px = hwpunit_to_px(saved_gap_hu, self.dpi);
                                    (saved_gap_px >= 24.0)
                                        .then_some(saved_gap_px.min(effective_endnote_title_gap_px))
                                })
                                .unwrap_or(0.0);
                            let target_y = if saved_head_gap_px > 0.0 {
                                y_offset + saved_head_gap_px
                            } else {
                                prev_content_bottom_y + effective_endnote_title_gap_px
                            };
                            if y_offset + 1.0 < target_y {
                                let delta = target_y - y_offset;
                                y_offset = target_y;
                                hcursor.shift_vpos_base_for_rendered_delta(delta);
                                if saved_head_gap_px > 0.0 {
                                    compacted_equation_tail_title_gap = true;
                                }
                            }
                        }
                    }
                }
            }
            let compact_endnote_title_gap_already_compacted = current_is_endnote_question_title
                && (hcursor.last_compacted_endnote_title_gap || compacted_equation_tail_title_gap);
            let suppress_zero_between_large_separator_title_gap = self
                .current_endnote_zero_between_large_separator_profile()
                && prev_endnote_title_gap_px >= 50.0;
            let textless_equation_tail_gap_already_visible = current_is_endnote_question_title
                && col_content.endnote_flow
                && prev_endnote_title_gap_px > 0.0
                && !prev_endnote_title_gap_from_continued_partial
                && y_before_vpos > col_area.y + col_area.height * 0.65
                && hcursor
                    .prev_layout_para
                    .and_then(|prev_pi| {
                        let prev_para = paragraphs.get(prev_pi)?;
                        let prev_content_bottom_y = prev_item_content_bottom_y?;
                        let prev_has_textless_equation_tail = inline_equation_count(prev_para) > 0
                            && !para_has_visible_text(prev_para);
                        let required_gap_y = prev_item_occupied_end_y
                            .unwrap_or(prev_content_bottom_y)
                            + prev_endnote_title_gap_px;
                        (prev_has_textless_equation_tail && y_offset + 0.5 >= required_gap_y)
                            .then_some(())
                    })
                    .is_some();
            // 실제 앞 미주의 마지막 줄을 소유하면 섹션 설정이 간격의
            // 근거다. 저장 줄에 큰 trailing 마커가 없는 정상 저장본도 있다.
            let owned_endnote_title_gap_px = if complete_note_boundary {
                hcursor.remaining_endnote_gap_px(hwpunit_to_px(
                    self.endnote_between_notes_hu.get(),
                    self.dpi,
                ))
            } else {
                prev_endnote_title_gap_px
            };
            let should_preserve_endnote_title_gap = (current_is_endnote_question_title
                || complete_note_boundary)
                && owned_endnote_title_gap_px > 0.0
                && !endnote_title_direct_bottom_fit
                && !endnote_title_bottom_fit_applied
                && !compact_endnote_title_gap_already_compacted
                && !suppress_zero_between_large_separator_title_gap
                && !textless_equation_tail_gap_already_visible
                && !current_title_tail_backtracked
                && !current_large_gap_title_compacted_by_cursor
                && (complete_note_boundary
                    || prev_endnote_title_gap_from_continued_partial
                    || y_offset > y_before_vpos + 0.5);
            if textless_equation_tail_gap_already_visible {
                let min_y = super::endnote_spacing::origin_after_gap(
                    y_before_vpos,
                    prev_item_occupied_end_y,
                    owned_endnote_title_gap_px,
                );
                if y_offset < min_y {
                    if let Some(source) = current_endnote_source.clone() {
                        pending_textless_equation_tail_gap_restore =
                            Some((source, min_y - y_offset));
                    }
                }
            }
            if should_preserve_endnote_title_gap {
                // Compact 미주에서 다음 문제 제목이 오면 LINE_SEG의 절대 vpos가
                // 현재 쪽/단 기준과 어긋나 직전 미주 내용 뒤의 "미주 사이"
                // 간격이 사라질 수 있다. 직전 paragraph 조각의 trailing
                // line_spacing을 공통 gap으로 보존하고, 후속 항목도 같은 기준을
                // 따르도록 vpos base를 함께 이동한다.
                // 다만 단 하단부 textless equation tail은 직전 content bottom 기준
                // gap이 이미 충분한 경우가 있다. 이때 logical flow 기준으로 다시
                // 보존하면 다음 문항 영역을 침범하므로 여기서 한 번 더 얹지 않는다.
                // 이미 소비한 trailing은 실제 마지막 줄 점유 끝과 분리한다.
                // 같은 미주 사이를 현재 커서 뒤에 다시 더하지 않는다.
                let min_y = super::endnote_spacing::origin_after_gap(
                    y_before_vpos,
                    prev_item_occupied_end_y,
                    owned_endnote_title_gap_px,
                );
                if y_offset < min_y {
                    let delta = min_y - y_offset;
                    y_offset = min_y;
                    hcursor.shift_vpos_base_for_rendered_delta(delta);
                }
            }
            // [#6574] 새 미주의 첫 문단은 직전 미주의 마지막 글줄 줄 상자 하단 + 미주 사이
            // 간격에 놓인다(한컴 정본: 그림·수식 꼬리 뒤에서도 같은 값). 저장 사다리의 전방
            // 점프는 이 값보다 클 수 있어 첫 문단이 내려가고 단 하단을 넘긴다.
            // 새 미주인지는 글자 모양이 아니라 소유 경계로 정한다 — 이 문단이 미주의 첫
            // 문단이고 직전 항목이 다른 미주 컨트롤의 문단일 때만이다(조판의 단 수용 판정
            // `ep_idx == 0` 과 같은 기준). 같은 미주 안에서 「문」으로 시작하는 본문은 대상이
            // 아니다.
            let starts_new_endnote = col_content.endnote_flow
                && item_ordinal > 0
                && !matches!(item, PageItem::PartialParagraph { start_line, .. } if *start_line > 0)
                && current_endnote_source
                    .as_ref()
                    .filter(|cur| cur.note_para_index == 0)
                    .zip(
                        col_content
                            .items
                            .get(item_ordinal - 1)
                            .and_then(|prev_item| match prev_item {
                                PageItem::FullParagraph { para_index }
                                | PageItem::PartialParagraph { para_index, .. }
                                | PageItem::Shape { para_index, .. } => Some(*para_index),
                                _ => None,
                            })
                            .and_then(|pi| self.endnote_para_source_for(pi)),
                    )
                    .is_some_and(|(cur, prev)| !same_endnote_control(&prev, cur));
            if starts_new_endnote {
                if let Some(prev_bottom) = last_endnote_content_bottom_y {
                    let gap = hcursor.remaining_endnote_gap_px(hwpunit_to_px(
                        self.endnote_between_notes_hu.get(),
                        self.dpi,
                    ));
                    let target_y = prev_bottom + gap;
                    let delta = target_y - y_offset;
                    if delta > 0.05 {
                        hcursor.shift_vpos_base_for_rendered_delta(delta);
                    } else if delta < -0.05 {
                        hcursor.shift_vpos_base_for_rendered_backtrack(-delta);
                    }
                    y_offset = target_y;
                }
            }
            let current_vpos_rewinds_from_prev = hcursor
                .prev_layout_para
                .and_then(|prev_pi| {
                    Some(crate::renderer::height_cursor::paragraph_origin_rewinds(
                        paragraphs.get(prev_pi)?,
                        paragraphs.get(item_para)?,
                    ))
                })
                .unwrap_or(false);

            let next_is_endnote_question_title = col_content.endnote_flow
                && col_content
                    .items
                    .get(item_ordinal + 1)
                    .and_then(|next_item| match next_item {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. } => Some(*para_index),
                        _ => None,
                    })
                    .is_some_and(|pi| self.endnote_para_starts_note(pi));
            let same_column_tac_host = self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited()
                && matches!(item, PageItem::PartialParagraph { start_line: 1, .. })
                && crate::renderer::composer::stored_tac_host_frame(&paragraphs[item_para])
                    .is_some_and(|frame| {
                        matches!(col_content.items.first(), Some(PageItem::Table {
                            para_index, control_index,
                        }) if *para_index == item_para && *control_index == frame.control)
                            && col_content
                                .inline_placements
                                .get(&(item_para, frame.control))
                                .is_some_and(|placement| placement.y.abs() <= self.dpi / 7200.0)
                    });
            if same_column_tac_host {
                if let Some((origin, anchor)) = hcursor.stored_column_origin {
                    hcursor.vpos_page_base = Some(origin);
                    hcursor.vpos_lazy_base = None;
                    hcursor.col_anchor_y = anchor;
                }
            }
            if (matches!(
                item,
                PageItem::PartialParagraph { start_line, .. } if *start_line > 0
            ) && !next_is_endnote_question_title
                && !same_column_tac_host)
                || current_vpos_rewinds_from_prev
            {
                // 이어지는 partial paragraph는 이전 쪽/단에서 시작한 문단의 나머지다.
                // 다음 항목과의 간격은 원본 절대 vpos 차이가 아니라 현재 쪽의 순차 y를
                // 따라야 한다. 그렇지 않으면 3-09월 10쪽 첫 수식 뒤 문8)이 크게 밀린다.
                //
                // compact endnote 에서는 같은 쪽/단 안에서도 다음 미주 묶음이 낮은 vpos 로
                // 되감기는 구간이 있다(3-09월 p17/p18). 되감긴 문단을 다음 문단의 기준으로
                // 계속 쓰면 다음 줄이 위로 끌려가 겹치므로 여기서 vpos 기준을 끊는다.
                hcursor.prev_layout_para = None;
                hcursor.vpos_page_base = None;
                hcursor.vpos_lazy_base = None;
                // [#5820] 단, 쪽/단의 **첫 항목**이 이어지는 partial 이면 스냅
                // 기준(base)을 여기서 그 연속 줄의 저장 vpos 로 직접 세운다 —
                // 완전 리셋로 남기면 뒤의 lazy 역산이 빈 문단 trailing-ls bridge
                // 로 base 를 ls 만큼 낮춰 쪽 전체 스냅이 +ls 밀린다(156560092
                // 2쪽: 역산 base 67062 vs 저장 67902, 글상자 y +11.2px — 조판
                // 패스는 같은 자리에서 텍스트-연속 역산으로 67902 를 얻어 두
                // 패스가 발산했다). 순차-y 원칙(위 주석)은 유지된다 — 첫 항목의
                // 배치 y 와 저장 vpos 를 같은 자리에 놓는 base 라 partial 직후
                // 항목의 보정이 순차 y 와 일치한다.
                if item_ordinal == 0
                    || resolved_stored_square_fragment_in_column(
                        &paragraphs[item_para],
                        item_para,
                        col_content,
                        self.dpi,
                    )
                {
                    if let PageItem::PartialParagraph {
                        para_index,
                        start_line,
                        ..
                    } = item
                    {
                        if *start_line > 0 {
                            let seed = paragraphs
                                .get(*para_index)
                                .and_then(|p| p.line_segs.get(*start_line))
                                .filter(|seg| {
                                    seg.tag
                                        & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                        == 0
                                })
                                .map(|seg| {
                                    seg.vertical_pos
                                        - ((y_offset - visual_col_y) / self.dpi * 7200.0).round()
                                            as i32
                                });
                            hcursor.vpos_lazy_base = seed;
                            hcursor.seed_lazy_base_from_next_stored = seed.is_none();
                        }
                    }
                }
            } else if !stored_picture_keeps_text_origin
                && !self.hidden_empty_paras.borrow().contains(&item_para)
            {
                hcursor.prev_layout_para = Some(item_para);
                hcursor.prev_reissued_equation_rows =
                    composed.get(item_para).is_some_and(|actual| {
                        crate::renderer::composer::stored_row_projection::reissued_equation_rows(
                            &paragraphs[item_para],
                            actual,
                        )
                    });
            }

            // Percent 전환: 표 하단과 비교 (Task #9)
            if fix_overlay_active {
                let is_fixed = paragraphs
                    .get(item_para)
                    .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                    .map(|ps| ps.line_spacing_type == crate::model::style::LineSpacingType::Fixed)
                    .unwrap_or(false);
                // [Task #716] 빈 paragraph (text_len=0 또는 control 문자/object placeholder
                // 만 존재) 는 시각적으로 invisible. fix_overlay push 가 적용되어도
                // 보이는 차이가 없는 반면 y_offset 만 (table_bottom - y_offset) 만큼
                // 누적되어 forward drift 의 누적 원인이 된다 (page 1 LAYOUT_OVERFLOW
                // 의 99.3%: pi=1 +8 px + pi=3 +12 px). Task #9 의 push 의도(텍스트
                // paragraph 가 TAC 표 위에 침범하지 않도록 보호) 는 그대로 유지하고,
                // 빈 paragraph 는 push 대상에서 제외한다. fix_overlay_active 는 유지하여
                // 후속 비-empty paragraph 가 push 대상이 될 수 있게 한다.
                // [#4599 ⑨] 공백(스페이스류)만 있는 문단도 #716 의 취지("시각적으로
                // invisible — push 가 보이는 차이 없이 y_offset 드리프트만 누적")와
                // 동일하다. 36392662 p1: was_tac 아이템마다 seg0(lh 1300) 기반의
                // 과소 '표 하단'(621.0/638.3)이 재활성화되며 공백 host 줄과 공백
                // 문단을 +17.3px 씩 두 번 밀어 '나' 절이 사다리·한글 2022 PDF(627.7)
                // 보다 34.5px 아래로 밀렸다 — 공백 문단을 push 대상에서 제외하면
                // 후속 잉크 문단('나')이 627.9 로 정렬된다(실측).
                let is_empty_para = paragraphs
                    .get(item_para)
                    .map(|p| {
                        p.text.is_empty()
                            || p.text
                                .chars()
                                .all(|c| c <= '\u{001F}' || c == '\u{FFFC}' || c.is_whitespace())
                    })
                    .unwrap_or(false);
                if !is_fixed && !is_empty_para {
                    let table_bottom = fix_table_start_y + fix_table_visual_h;
                    if y_offset < table_bottom {
                        y_offset = table_bottom;
                    }
                    fix_overlay_active = false;
                }
            }

            if item_is_paragraph && !visible_float_exclusions.is_empty() {
                // 측정과 같은 판정으로 낡은 사다리의 전방 스냅을 버린다.
                let previous_line_owner = item_ordinal
                    .checked_sub(1)
                    .and_then(|idx| col_content.items.get(idx))
                    .and_then(|prev_item| match prev_item {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. } => Some(*para_index),
                        _ => None,
                    });
                if self.profile.get().hwpx_stored_layout()
                    && paragraphs.get(item_para).is_some_and(|para| {
                        crate::renderer::height_cursor::stale_snap_stays_above_band(
                            para,
                            item_para,
                            y_before_vpos_adjust,
                            y_offset,
                            visible_float_exclusions
                                .iter()
                                .filter(|zone| zone.blocks_text)
                                .map(|zone| (zone.owner_para, zone.top)),
                            previous_line_owner,
                            self.dpi,
                        )
                    })
                {
                    let delta = y_offset - y_before_vpos_adjust;
                    y_offset = y_before_vpos_adjust;
                    hcursor.shift_vpos_base_for_rendered_backtrack(delta);
                }
                visible_float_exclusions
                    .retain(|zone| zone.fixed_textbox || y_offset < zone.bottom - 0.5);
                // [Task #1794] 잉크-겹침 프로브를 HWP5 소스에도 적용 — 자리차지 표의
                // exclusion zone 과 문단 첫 줄 잉크가 겹치면 소스 포맷과 무관하게 표
                // 아래로 밀어야 한다 (seoul_0765: HWPX 직파스와 HWP5 재파스의 표 앵커
                // 95.16px 갈림). HWPX 전용 게이트는 도입 당시 blast radius 제한이었다.
                let item_probe_height = {
                    match item {
                        PageItem::FullParagraph { para_index } => paragraphs
                            .get(*para_index)
                            .and_then(|p| {
                                p.line_segs.first().map(|seg| {
                                    let line_height = if p.controls.is_empty()
                                        && seg.text_height > 0
                                        && seg.text_height < seg.line_height
                                    {
                                        seg.text_height
                                    } else {
                                        seg.line_height
                                    };
                                    // [Task #1789] line_spacing 은 겹침 판정에서 제외 —
                                    // 잉크가 zone 위에 들어가는 줄을 spacing 포함분 수 px
                                    // 겹침으로 표 아래로 밀면 한컴 저장 flow(36385142 pi8
                                    // vpos=34925 = 표 위 유지)와 어긋난다 (최대 345px).
                                    hwpunit_to_px(line_height, self.dpi)
                                })
                            })
                            .unwrap_or(0.0),
                        PageItem::PartialParagraph {
                            para_index,
                            start_line,
                            ..
                        } => paragraphs
                            .get(*para_index)
                            .and_then(|p| {
                                p.line_segs.get(*start_line).map(|seg| {
                                    let line_height = if p.controls.is_empty()
                                        && seg.text_height > 0
                                        && seg.text_height < seg.line_height
                                    {
                                        seg.text_height
                                    } else {
                                        seg.line_height
                                    };
                                    // [Task #1789] line_spacing 은 겹침 판정에서 제외 —
                                    // 잉크가 zone 위에 들어가는 줄을 spacing 포함분 수 px
                                    // 겹침으로 표 아래로 밀면 한컴 저장 flow(36385142 pi8
                                    // vpos=34925 = 표 위 유지)와 어긋난다 (최대 345px).
                                    hwpunit_to_px(line_height, self.dpi)
                                })
                            })
                            .unwrap_or(0.0),
                        _ => 0.0,
                    }
                };
                // NO_LS 본문은 저장 줄 probe가 0이다. 현재 frame에서 계산한
                // 잉크 높이를 사용하되 줄간격은 기존 계약처럼 충돌 검사에서 뺀다.
                let probe_line = match item {
                    PageItem::PartialParagraph { start_line, .. } => *start_line,
                    _ => 0,
                };
                let item_probe_height = paragraphs
                    .get(item_para)
                    .and_then(|para| {
                        self.computed_plain_text_probe_height(
                            para,
                            composed.get(item_para),
                            styles,
                            col_area.width,
                            probe_line,
                            col_content.wrap_anchors.contains_key(&item_para),
                        )
                        .or_else(|| {
                            // [#7687] 저장 줄 없는 **빈** 문단의 줄 상자도 띠에 걸리면 띠 아래로
                            // 간다(합성 H4 정본). 빈 문단 메트릭은 FullParagraph 배치와 같은 helper.
                            (crate::renderer::para_has_no_stored_line_segs(para)
                                && para.text.trim().is_empty())
                            .then(|| {
                                paragraph_layout::empty_no_lineseg_paragraph_metrics(
                                    para,
                                    styles,
                                    styles.para_styles.get(para.para_shape_id as usize),
                                    self.profile.get().hwp3_layout(),
                                    self.dpi,
                                )
                                .map(|(line_height, _, _)| line_height)
                            })
                            .flatten()
                        })
                    })
                    .unwrap_or(item_probe_height);
                let mut jump_to = y_offset;
                // [#2808] 단일 표 host 의 post-text 는 한컴에서 앵커에 남는다(#1549 유지).
                // exclusion 소비는 #2439 의 다중 co-anchored float 스택(표 2개+서명란)
                // 형상에서만 필요하므로, owner 문단의 co-anchored float 가 2개 이상일
                // 때로 한정한다 — 아니면 별지/서식류 단일 표 문서가 +1 과분할된다.
                let owner_has_coanchored_stack = paragraphs
                    .get(item_para)
                    .map(|owner| {
                        owner
                            .controls
                            .iter()
                            .filter(|control| {
                                matches!(control, Control::Table(t)
                                    if is_para_topbottom_float(&t.common))
                            })
                            .count()
                            >= 2
                    })
                    .unwrap_or(false);
                let own_table_precedes = col_content.items[..item_ordinal].iter().any(|previous| {
                    matches!(previous,
                            PageItem::Table { para_index, .. }
                                | PageItem::PartialTable { para_index, .. }
                                if *para_index == item_para)
                });
                let same_owner_table_precedes = owner_has_coanchored_stack && own_table_precedes;
                // 저장 줄 없는 host 의 첫 글줄이 자기 자리차지 표 아래에서 시작하는 형상은
                // 그 표의 exclusion 바닥에서 줄을 놓는다(typeset 과 같은 판별). 저장 줄이
                // 없어 잉크 probe 가 0 이므로 겹침 판정 대신 바닥으로 바로 보낸다.
                let owner_line_below_own_table = own_table_precedes
                    && matches!(
                        item,
                        PageItem::FullParagraph { .. }
                            | PageItem::PartialParagraph { start_line: 0, .. }
                    )
                    && paragraphs.get(item_para).is_some_and(|owner| {
                        crate::renderer::unstored_host_text_follows_topbottom_table(
                            owner, styles, self.dpi,
                        )
                    });
                // [#4613 · #4599 밴드-플로우] 잉크 없는(공백 전용·컨트롤 없음) 문단은 밴드와
                // 충돌할 잉크가 없다 — 한글 2022 는 이런 빈 줄을 자리차지 표 밴드에
                // 겹친 채 그대로 두고, 다음 잉크 줄부터 표 아래에서 재개한다
                // (36477266 p2 pi7 ' ': 한글 유지 y 425..439, 표 하단 583.2 직후
                // 4.3px 에서 pi8 재개 — PDF 실측). hwpx stored layout 한정.
                // [#7687] 저장 줄이 **있는** 문단에 한한다 — 그 예외의 근거가 저장 사다리다.
                // 저장 줄 없이 재조판하는 빈 문단은 한/글 2020 이 띠 아래로 보낸다(합성 H4 정본:
                // 넷째 빈 문단이 둘째 표 띠에 걸려 띠 아래 467.5 로, 글은 488.9).
                let item_para_inkless = self.profile.get().hwpx_stored_layout()
                    && paragraphs.get(item_para).is_some_and(|p| {
                        p.controls.is_empty()
                            && !para_has_non_whitespace_text(p)
                            && !crate::renderer::para_has_no_stored_line_segs(p)
                    });
                // [#6761] 자리차지 표 밴드 뒤 문단의 **앞 간격은 밴드 안에서 소비된다** — 첫 줄
                // top 은 `max(흐름 + 앞 간격, 밴드 하단)` 이다. 문단 layout 이 첫 줄 앞에 이
                // 간격을 더하므로 밴드로 밀 때 그만큼 덜 민다.
                //
                // 근거는 한컴 저장 사다리다. 코퍼스 HWP5 6,582건에서 "글자 있는 host 의 비-TAC
                // 자리차지 표(vert=문단, 양수 offset) 다음 문단(앞 간격 > 0)" 141곳을 재면 다음
                // 문단 vpos 가 표 바깥여백 상자 하단과 **90곳 모두 0HU 차로 같고**, 하단+앞 간격인
                // 곳은 0곳이다(나머지는 쪽을 넘는 표·캡션). `1480000-201900042` 83쪽 pi=153:
                // 저장 44518 = 표 상자 하단 44518, 정본 PDF 도 같은 자리인데 rhwp 는 20px 아래에
                // 그려 마지막 표가 본문 바닥을 넘었다. typeset 은 이미 저장 자리로 회계한다.
                // HWPX 코퍼스는 흡수 8 · 가산 4(쪽 원점 없는 연속 vpos 생성기)로 갈리므로 HWP5
                // 저장 사다리 프로필에만 적용한다.
                // [#7687] 저장 줄 없이 재조판하는 문단도 흡수한다 — 한/글 2020 Print 정본(합성
                // H6: 앞 간격 있는 문단이 둘째 표 띠 끝 467.7 에 바로 선다). 저장 줄 있는 HWPX 는
                // 생성기별로 갈려 종전대로 둔다. 조판 `apply_visible_float_exclusions_absorbing` 과 짝.
                let item_spacing_before = match item {
                    PageItem::FullParagraph { .. } => paragraphs
                        .get(item_para)
                        .and_then(|p| styles.para_styles.get(p.para_shape_id as usize))
                        .map(|s| {
                            crate::renderer::hwp3_variant_flow_spacing_before(
                                s.spacing_before,
                                self.use_hwp3_origin_flow_spacing_before.get(),
                            )
                        })
                        .unwrap_or(0.0)
                        .max(0.0),
                    _ => 0.0,
                };
                let band_absorbed_spacing_before =
                    if self.profile.get().hwp5_stored_pagination_layout()
                        || paragraphs
                            .get(item_para)
                            .is_some_and(crate::renderer::para_has_no_stored_line_segs)
                    {
                        item_spacing_before
                    } else {
                        0.0
                    };
                let mut jump_line_lead = 0.0;
                for zone in &visible_float_exclusions {
                    // [Issue #1549] 자기 문단에 앵커된 float 표는 그 문단의 텍스트(제목)를
                    // 밀어내지 않는다 — 제목은 앵커(표 위)에 남아야 한다. owner 가 다른 후속
                    // 문단은 그대로 표 아래로 밀린다.
                    // [#2439] 단, 같은 문단의 표 항목 뒤에 emit 된 post-text(서명란)는
                    // 이미 표 뒤 순서로 확정된 것이므로 자기 exclusion 도 소비해야 한다.
                    if zone.owner_para == item_para && !same_owner_table_precedes {
                        continue;
                    }
                    // [#5929] 어울림 그림 밴드는 본문 텍스트가 옆을 흐른다 — 자리차지
                    // 표만 피하면 된다 (layout_table_control_block 의 consult).
                    if !zone.blocks_text {
                        continue;
                    }
                    // 그 예외의 근거는 밴드 안에 남은 저장 줄이다. 앵커 문단의 저장 첫 줄에서
                    // 잰 이 문단의 저장 첫 줄이 이미 밴드 아래끝에서 시작하면 다른 줄과 같이
                    // 띠 아래로 보낸다 (#10183 / 36383989 pi=8: 60767−31085 = 29682HU =
                    // 표 바깥 상자 하단까지 395.76px, 한컴 2020 Print 도 표 아래).
                    // 저장 줄이 기록한 것은 첫 줄 위끝이므로 앞 간격은 밴드 안에서 소비한다
                    // (#6761 규칙). issue1853 1쪽 pi=8: 저장 줄 위끝이 표 상자 하단 바로 아래라
                    // 한/글 2024 Print 와 같이 움직이지 않는다.
                    let stored_line_below_band = item_para_inkless
                        && zone
                            .owner_stored_origin
                            .zip(paragraphs.get(item_para).and_then(|p| p.line_segs.first()))
                            .is_some_and(|((origin_y, origin_vpos), seg)| {
                                origin_y
                                    + hwpunit_to_px(seg.vertical_pos - origin_vpos, self.dpi)
                                    + 0.5
                                    >= zone.bottom
                            });
                    if item_para_inkless && !stored_line_below_band {
                        continue;
                    }
                    let starts_in_zone = jump_to + 0.5 >= zone.top && jump_to < zone.bottom;
                    let overlaps_zone = item_probe_height > 0.0
                        && jump_to < zone.top
                        && jump_to + item_probe_height > zone.top + 0.5;
                    if starts_in_zone || overlaps_zone {
                        let absorbed = if zone.fixed_textbox {
                            0.0
                        } else if stored_line_below_band {
                            item_spacing_before
                        } else {
                            band_absorbed_spacing_before
                        };
                        let target = (zone.bottom - absorbed).max(zone.top);
                        if target > jump_to {
                            jump_to = target;
                            jump_line_lead = zone.bottom - target;
                        }
                    }
                }
                if jump_to > y_offset + 0.5 {
                    let delta = jump_to - y_offset;
                    y_offset = jump_to;
                    // [#4533] 자리차지 밴드의 공간이 저장 사다리에 이미 인코딩된
                    // 문서(2135039: pi7 vpos 11535 = 밴드 포함 위치, 기대 229.4 ==
                    // 점프 결과)에서 base 를 이동하면 후속 전 문단이 밴드 높이만큼
                    // 이중 전진한다(+123.9px). 점프 결과가 사다리 기대와 일치하면
                    // 이동을 생략한다 — 사다리가 밴드를 모르는 문서(점프가 진짜
                    // 렌더-외 변위)만 종전대로 이동.
                    let ladder_encodes_jump = paragraphs
                        .get(item_para)
                        .and_then(|p| p.line_segs.first())
                        .and_then(|s| hcursor.ladder_expected_y(col_area.y, s.vertical_pos))
                        // 사다리 기대값은 첫 줄 top 이다 — 흡수한 앞 간격까지 더한 자리와 잰다.
                        .map(|exp| (exp - (jump_to + jump_line_lead)).abs() <= 6.0)
                        .unwrap_or(false);
                    if !ladder_encodes_jump {
                        hcursor.shift_vpos_base_for_rendered_delta(delta);
                    }
                }
            }

            // [#6797, #6798] 빈 host의 표가 앞 문단 float 밴드와 실제로 충돌할
            // 때만 저장 앵커로 회피한다. 원본 pi=71의 목표 top은 296.8px다.
            // host 텍스트가 있는 경우는 문단 경로가 스냅을 소유한다.
            // 이 경로는 현재 단에 들어가는 유효한 저장 좌표만 사용하며, offset
            // 배치 또는 이미 회피된 표를 다시 이동하지 않는다.
            // exclusion은 후행 형제도 소비하므로 여기서 제거하지 않는다.
            if !item_is_paragraph && !visible_float_exclusions.is_empty() {
                if let PageItem::Table {
                    para_index: table_para,
                    control_index,
                } = item
                {
                    let anchor = paragraphs.get(*table_para);
                    // [#6798] 문단 상단 기준의 zero-offset 표에만 저장 앵커를 적용한다.
                    // 바깥 여백은 위치 offset이 아니다. 원본 pi=71도 위 여백이
                    // 141 HU이므로 이를 0으로 제한하면 정상 회피까지 막는다.
                    // 다른 위치 기준, 정렬, offset은 표 배치 경로의 소유다.
                    let flow_table = anchor.and_then(|para| {
                        let Some(Control::Table(table)) = para.controls.get(*control_index) else {
                            return None;
                        };
                        (!para_has_visible_text(para)
                            && !table.common.treat_as_char
                            && table.common.vert_rel_to == crate::model::shape::VertRelTo::Para
                            && table.common.vert_align == crate::model::shape::VertAlign::Top
                            && table.common.vertical_offset == 0)
                            .then_some(table)
                    });
                    let stored_top = anchor
                        .and_then(|para| {
                            para.line_segs.iter().find(|seg| {
                                seg.tag
                                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    == 0
                            })
                        })
                        .map(|seg| col_area.y + hwpunit_to_px(seg.vertical_pos, self.dpi));
                    if let (Some(table), Some(stored_top)) = (flow_table, stored_top) {
                        let height = hwpunit_to_px(
                            table.common.height.min(i32::MAX as u32) as i32,
                            self.dpi,
                        ) + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
                            + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                        let column_bottom = col_area.y + col_area.height;
                        // 현재 페이지에 속한 완전한 표만 대상으로 한다. 범위 밖 저장
                        // 좌표를 clamp한 뒤 채택하면 잘못된 페이지 소유를 감추게 된다.
                        if stored_top.is_finite()
                            && y_offset.is_finite()
                            && height > 0.0
                            && stored_top >= col_area.y
                            && stored_top + height <= column_bottom + 0.5
                        {
                            let jump_to = visible_float_exclusions
                                .iter()
                                .filter(|zone| zone.blocks_text && zone.owner_para < *table_para)
                                // 이미 회피한 표, 또는 밴드에 닿지 않는 표는 불변이다.
                                .filter(|zone| {
                                    y_offset < zone.bottom
                                        && y_offset + height > zone.top
                                        && stored_top + 0.5 >= zone.bottom
                                })
                                .fold(y_offset, |acc, _| acc.max(stored_top));
                            if jump_to > y_offset + 0.5 {
                                y_offset = jump_to;
                            }
                        }
                    }
                }
            }

            // 문단 기준 글뒤로·글앞으로 개체는 자기 문단의 첫 줄을 따라간다. 그 줄이 저장
            // 좌표에서 앞 문단의 배제 띠 아래에서 시작하면 개체도 띠 아래에서 그린다. 개체
            // 항목은 문단 항목보다 먼저 오므로 문단의 밴드 회피만으로는 앞 흐름에 남는다
            // (36300012 1쪽 문단 1: 저장 17312 = 앞 표 바깥 상자 아래끝).
            if let PageItem::Shape {
                para_index: shape_para,
                control_index,
            } = item
            {
                let anchor = paragraphs.get(*shape_para);
                let follows_host_line = !para_start_y.contains_key(shape_para)
                    && !self.profile.get().session_edited()
                    && anchor
                        .and_then(|para| para.controls.get(*control_index))
                        .and_then(Self::control_common_attr)
                        .is_some_and(|common| {
                            !common.treat_as_char
                                && matches!(
                                    common.text_wrap,
                                    TextWrap::BehindText | TextWrap::InFrontOfText
                                )
                                && common.vert_rel_to == VertRelTo::Para
                        });
                let line = anchor
                    .filter(|para| {
                        follows_host_line
                            && !para.stored_text_partition_is_dirty()
                            && !para.cell_format_vpos_dirty
                    })
                    .and_then(|para| para.line_segs.first())
                    .filter(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    });
                if let Some(line) = line {
                    let stored_top = col_area.y + hwpunit_to_px(line.vertical_pos, self.dpi);
                    let line_height = hwpunit_to_px(line.line_height, self.dpi);
                    y_offset = visible_float_exclusions
                        .iter()
                        .filter(|zone| {
                            zone.blocks_text
                                && zone.owner_para < *shape_para
                                && y_offset < zone.bottom
                                && y_offset + line_height > zone.top + 0.5
                                && stored_top + 0.5 >= zone.bottom
                                && stored_top + line_height <= col_area.y + col_area.height + 0.5
                        })
                        .fold(y_offset, |y, zone| y.max(zone.bottom));
                }
            }

            // [#6784] 밴드를 벗어난 첫 항목 자체를 표 아래에서 그린다.
            // paint 뒤 new_y만 올리면 저장 vpos가 없는 첫 항목은 이미 겹쳐 있다.
            if let Some((bottom, lane_left_hu, lane_right_hu)) = square_beside_band {
                if !stored_seg_is_side_lane(
                    paragraphs.get(item_para),
                    page_item_first_line(item),
                    col_w_hu,
                    lane_left_hu,
                    lane_right_hu,
                ) {
                    y_offset = y_offset.max(bottom);
                    square_beside_band = None;
                }
            }

            let _dbg_tac = std::env::var("RHWP_DEBUG_TAC_CURSOR").is_ok();
            let _y_in = y_offset;
            let _item_desc = if _dbg_tac {
                match item {
                    PageItem::FullParagraph { para_index } => format!("FullPara pi={}", para_index),
                    PageItem::PartialParagraph { para_index, .. } => {
                        format!("PartialPara pi={}", para_index)
                    }
                    PageItem::Table {
                        para_index,
                        control_index,
                    } => format!("Table pi={} ci={}", para_index, control_index),
                    PageItem::PartialTable {
                        para_index,
                        control_index,
                        ..
                    } => format!("PartialTable pi={} ci={}", para_index, control_index),
                    PageItem::Shape {
                        para_index,
                        control_index,
                        ..
                    } => format!("Shape pi={} ci={}", para_index, control_index),
                    PageItem::EndnoteSeparator { .. } => "EndnoteSeparator".to_string(),
                }
            } else {
                String::new()
            };
            // [Task #1046 Stage 3 Class B] 표 콘텐츠 하단 기록을 항목마다 리셋 —
            // 표 항목 렌더에서만 설정되므로, 비-표 항목/다른 표에 stale 값이 새지 않는다.
            self.last_item_content_bottom.set(f64::NAN);
            self.last_item_flow_line_bottom.set(f64::NAN);
            self.last_item_endnote_equation_tail_line_box.set(false);
            if !matches!(item, PageItem::Table { .. }) {
                self.host_text_content_bottom.set(None);
            }
            let zero_between_shape_tail_margin_px = match item {
                PageItem::Shape {
                    para_index,
                    control_index,
                } if col_content.endnote_flow
                    && item_ordinal == 0
                    && self.current_endnote_zero_between_large_separator_profile() =>
                {
                    let current_source = self.endnote_para_source_for(*para_index);
                    let next_para_index =
                        col_content
                            .items
                            .get(item_ordinal + 1)
                            .and_then(|it| match it {
                                PageItem::FullParagraph { para_index }
                                | PageItem::PartialParagraph { para_index, .. }
                                | PageItem::Table { para_index, .. }
                                | PageItem::PartialTable { para_index, .. }
                                | PageItem::Shape { para_index, .. } => Some(*para_index),
                                PageItem::EndnoteSeparator { .. } => None,
                            });
                    let next_is_new_question = next_para_index
                        .and_then(|next_pi| {
                            let next_source = self.endnote_para_source_for(next_pi)?;
                            let current_source = current_source.as_ref()?;
                            let same_note = current_source.same_note(&next_source);
                            (next_source.note_para_index == 0 && !same_note).then_some(())
                        })
                        .is_some();
                    if next_is_new_question {
                        paragraphs
                            .get(*para_index)
                            .and_then(|para| {
                                textless_non_tac_topbottom_object_tail_advance_px(
                                    para,
                                    *control_index,
                                    self.dpi,
                                )
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    }
                }
                _ => 0.0,
            };
            // 구분선 직후 첫 미주 본문: belowLine 바닥(new_y)으로 floor.
            if let Some(floor) = endnote_sep_body_floor.take() {
                y_offset = y_offset.max(floor);
            }
            // [#5699 H1] 표 아이템의 시작 y — 아래 페인트 높이 산출용.
            // A validated stored host and its tail table share the origin fixed
            // before pagination fit. Generate text here; do not relocate a painted
            // table tree (line/path coordinates need not live in node.bbox).
            if matches!(
                item,
                PageItem::FullParagraph { .. } | PageItem::PartialParagraph { start_line: 0, .. }
            ) {
                if let Some(origin) = col_content
                    .paragraph_float_placements
                    .iter()
                    .find_map(|(&(pi, _), placement)| {
                        (pi == item_para)
                            .then_some(placement.stored_host_origin)
                            .flatten()
                    })
                    // 같은 문단의 글자처럼 취급 표가 바로 앞에서 이 host 줄을 놓았으면 흐름은 이미
                    // 그 줄 끝에 있다. 원점으로 되돌리면 표 위 틈의 후속 문단이 그 줄과 겹친다.
                    .filter(|_| {
                        !item_ordinal
                            .checked_sub(1)
                            .and_then(|previous| col_content.items.get(previous))
                            .is_some_and(|previous| {
                                matches!(previous, PageItem::Table { para_index, control_index }
                                if *para_index == item_para
                                    && matches!(
                                        paragraphs[item_para].controls.get(*control_index),
                                        Some(Control::Table(table)) if table.common.treat_as_char
                                    ))
                            })
                    })
                {
                    let spacing_before = styles
                        .para_styles
                        .get(paragraphs[item_para].para_shape_id as usize)
                        .map(|style| style.spacing_before)
                        .unwrap_or(0.0);
                    y_offset = col_area.y + origin - spacing_before;
                    // 인증한 빈 장식 호스트의 줄 축도 같은 원점에서 다시 연다.
                    // 이전 쪽에서 숨긴 안내 줄의 간격으로 lazy 기준을 역산하지 않는다.
                    let host = &paragraphs[item_para];
                    if host.text.is_empty()
                        && matches!(host.controls.as_slice(), [Control::Table(table)]
                            if !table.common.treat_as_char && matches!(table.common.text_wrap,
                                crate::model::shape::TextWrap::InFrontOfText
                                | crate::model::shape::TextWrap::BehindText))
                    {
                        if let Some(line) = host.line_segs.first().filter(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        }) {
                            hcursor.seed_stored_flow_origin(line.vertical_pos, col_area.y + origin);
                        }
                    }
                }
            }
            if matches!(
                item,
                PageItem::FullParagraph { .. } | PageItem::PartialParagraph { start_line: 0, .. }
            ) {
                let previous_is_partial_table = item_ordinal
                    .checked_sub(1)
                    .and_then(|index| col_content.items.get(index))
                    .is_some_and(|previous| {
                        matches!(previous, PageItem::PartialTable { para_index, .. } if *para_index < item_para)
                    });
                let spacing_before = styles
                    .para_styles
                    .get(paragraphs[item_para].para_shape_id as usize)
                    .map(|style| style.spacing_before)
                    .unwrap_or(0.0);
                let stored_frame_shared_spacing =
                    crate::renderer::float_placement::stored_frame_successor_shared_spacing_px(
                        &col_content.paragraph_float_placements,
                        item_para,
                        spacing_before,
                        y_offset - col_area.y,
                    );
                let stored_frame_shared_spacing = if stored_frame_shared_spacing > 0.0 {
                    stored_frame_shared_spacing
                } else {
                    crate::renderer::float_placement::stored_visible_host_successor_spacing(
                        &col_content.items[..item_ordinal],
                        paragraphs,
                        item_para,
                        spacing_before,
                        (self.profile.get().hwpx_stored_layout()
                            || self.profile.get().hwp5_stored_pagination_layout())
                            && !self.profile.get().session_edited(),
                        y_offset - col_area.y,
                        self.dpi,
                    )
                };
                // [#8149] 인증 배치가 없는 빈 host 자리차지 표 상자 뒤도 조판과 같은 소비를 한다.
                // 소비량은 상자 바닥(스냅 전 흐름 끝)에서 잰다. 저장 줄 스냅이 이미 같은 앞 간격을
                // 되돌렸으면 다시 빼지 않는다.
                let stored_frame_shared_spacing = if stored_frame_shared_spacing > 0.0 {
                    stored_frame_shared_spacing
                } else {
                    let absorbed =
                        crate::renderer::float_placement::empty_host_float_successor_absorbed_spacing_px(
                            item_ordinal
                                .checked_sub(1)
                                .and_then(|index| col_content.items.get(index)),
                            paragraphs,
                            item_para,
                            spacing_before,
                            (self.profile.get().hwpx_stored_layout()
                                || self.profile.get().hwp5_stored_pagination_layout())
                                && !self.profile.get().session_edited(),
                            self.profile.get().hwpx_container(),
                            self.profile.get().hwp5_origin_hwpx(),
                            y_offset - col_area.y,
                            self.dpi,
                        );
                    if absorbed > 0.0 {
                        (y_offset - (y_before_vpos_adjust - absorbed)).clamp(0.0, absorbed)
                    } else {
                        0.0
                    }
                };
                y_offset -= stored_frame_shared_spacing;
                let shared_spacing =
                    crate::renderer::float_placement::stored_after_partial_table_shared_spacing_px(
                        (self.profile.get().hwpx_stored_layout()
                            || self.profile.get().hwp5_stored_pagination_layout())
                            && !self.profile.get().session_edited(),
                        previous_is_partial_table,
                        &paragraphs[item_para],
                        spacing_before,
                        y_offset - col_area.y,
                        self.dpi,
                    );
                y_offset -= shared_spacing;
                let caption_shared_spacing =
                    crate::renderer::float_placement::hwpx_after_picture_caption_shared_spacing_px(
                        self.profile.get().hwpx_stored_layout()
                            && !self.profile.get().session_edited(),
                        item_para.checked_sub(1).and_then(|i| paragraphs.get(i)),
                        &paragraphs[item_para],
                        spacing_before,
                        y_offset - col_area.y,
                        self.dpi,
                    );
                y_offset -= caption_shared_spacing;
            }
            // 저장 HWPX는 떠 있는 그림의 배치 하단에 빈 문단을 정확히 놓을 수 있다.
            // 그 빈 문단의 한 줄은 그림과 뒤 캡션 사이를 구분한다.
            // 그림 호스트의 줄높이는 이미 흐름 커서에 포함되어 있으므로 다시 더하면
            // 빈 줄과 캡션, 이후 본문이 함께 밀린다(#7406, 92–93쪽).
            // 다음 문단의 저장 원점은 음수 간격을 포함한 빈 줄의 물리 전진도 소유한다.
            // 빈 글자의 표시를 숨기더라도 독립적으로 저장된 그 간격을 지우면 안 된다.
            let mut saved_picture_empty_flow_end = None;
            if self.profile.get().hwpx_stored_layout() && !self.profile.get().session_edited() {
                let picture_bottom_origin = (|| {
                    let PageItem::FullParagraph { para_index } = item else {
                        return None;
                    };
                    let PageItem::Shape {
                        para_index: host_index,
                        control_index,
                    } = col_content.items.get(item_ordinal.checked_sub(1)?)?
                    else {
                        return None;
                    };
                    if *host_index + 1 != *para_index {
                        return None;
                    }
                    let host = paragraphs.get(*host_index)?;
                    let para = paragraphs.get(*para_index)?;
                    let next = paragraphs.get(*para_index + 1)?;
                    let Control::Picture(picture) = host.controls.get(*control_index)? else {
                        return None;
                    };
                    let square_wrap = picture.common.text_wrap == TextWrap::Square;
                    if picture.common.treat_as_char
                        || !(square_wrap || picture.common.text_wrap == TextWrap::TopAndBottom)
                        || picture.caption.is_some()
                        || !para.text.trim().is_empty()
                        || !para.controls.is_empty()
                        || para.line_segs.len() != 1
                    {
                        return None;
                    }
                    let saved_line = para.line_segs.first()?;
                    let next_line = next.line_segs.first()?;
                    let saved_advance = next_line
                        .vertical_pos
                        .checked_sub(saved_line.vertical_pos)?;
                    let full_advance = saved_line
                        .line_height
                        .checked_add(saved_line.line_spacing)?;
                    if saved_line.tag
                        & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                        != 0
                        || next_line.tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            != 0
                        || saved_advance <= 0
                        || (saved_advance != saved_line.line_height
                            && saved_advance != full_advance)
                    {
                        return None;
                    }
                    let image = col_node.children.iter().rev().find_map(|node| {
                        let RenderNodeType::Image(image) = &node.node_type else {
                            return None;
                        };
                        (image.para_index == Some(*host_index)
                            && image.control_index == Some(*control_index))
                        .then_some(&node.bbox)
                    })?;
                    let image_bottom = image.y + image.height;
                    let saved_y = col_area.y
                        + hwpunit_to_px(
                            saved_line.vertical_pos - vpos_page_base_init.unwrap_or(0),
                            self.dpi,
                        );
                    let flow_end = image_bottom + hwpunit_to_px(saved_advance, self.dpi);
                    // 전체 단 폭을 덮는 어울림 그림에는 옆에 빈 줄을 놓을
                    // 자리가 없다. 원본이 그림 아래를 명시하면 그 줄의 진행을
                    // 이미지에 흡수하지 않는다 (tac-img-02.hwpx 21쪽).
                    let adjusts_flow = if square_wrap {
                        image.x <= col_area.x + 0.5
                            && image.x + image.width >= col_area.x + col_area.width - 0.5
                            && y_offset + 0.5 < image_bottom
                    } else {
                        y_offset > image_bottom + 0.5
                    };
                    ((saved_y - image_bottom).abs() <= 1.0
                        && adjusts_flow
                        && image_bottom >= col_area.y
                        && flow_end <= col_area.y + col_area.height + 0.5)
                        .then_some((image_bottom, flow_end))
                })();
                if let Some((origin, flow_end)) = picture_bottom_origin {
                    y_offset = origin;
                    saved_picture_empty_flow_end = Some(flow_end);
                }
            }
            // [#6574] 같은 미주 안에서 저장 사다리가 끊김 없이 이어지는 다음 문단(앞 문단 마지막
            // 줄 vpos + 줄 높이 + 줄간격 == 이 문단 첫 줄 vpos)은 앞 문단 시작 y + 저장 vpos 차에
            // 놓는다. 저장 사다리는 그 문서를 저장한 한컴의 배치이고, 자리차지 표·빈 그림 host
            // 뒤에서 rhwp 의 개체 기하 전진이 사다리보다 커지면(표 바깥 여백 등) 뒤 문단이 그만큼
            // 내려간다.
            let item_para_start = match item {
                PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                    Some(*para_index)
                }
                PageItem::PartialParagraph {
                    para_index,
                    start_line: 0,
                    ..
                } => Some(*para_index),
                _ => None,
            };
            // 이 문단의 저장 사다리 자리(앞 문단 기준). 겹침 하한에 막혀 그 아래에 놓이면 다음 문단은
            // 실제 y 가 아니라 이 자리를 기준으로 이어 간다 — 실제 y 를 기준으로 하면 하한이 민 차가
            // 뒤 문단마다 실린다(3-09월_교육_통합_2024-미주사이20 15쪽 pi=787→788, 한/글은 사다리 자리).
            let mut stored_ladder_anchor_y: Option<f64> = None;
            if col_content.endnote_flow {
                let raw_stored_successor_y = item_para_start
                    .zip(last_endnote_para_top)
                    .filter(|(pi, (prev_pi, _))| {
                        *pi == prev_pi + 1
                            && *prev_pi >= self.endnote_para_base.get()
                            && self.endnote_para_has_same_endnote_successor(*prev_pi)
                    })
                    .and_then(|(pi, (prev_pi, prev_top))| {
                        let prev_last = paragraphs.get(prev_pi)?.line_segs.last()?;
                        let prev_first = paragraphs.get(prev_pi)?.line_segs.first()?.vertical_pos;
                        let cur_first = paragraphs.get(pi)?.line_segs.first()?.vertical_pos;
                        let contiguous =
                            prev_last.vertical_pos + prev_last.line_height + prev_last.line_spacing;
                        ((cur_first - contiguous).abs() <= 2 && cur_first > prev_first)
                            .then(|| prev_top + hwpunit_to_px(cur_first - prev_first, self.dpi))
                    });
                // 앞 항목이 그린 글줄·개체 바닥 위로는 당기지 않는다(앞 문단을 사다리보다
                // 높게 그린 경우 겹친다).
                let stored_successor_y = raw_stored_successor_y.filter(|target_y| {
                    last_endnote_content_bottom_y.is_none_or(|bottom| *target_y + 0.5 >= bottom)
                        && prev_item_ink_bottom_y.is_none_or(|bottom| *target_y + 0.5 >= bottom)
                });
                if let Some(target_y) = stored_successor_y {
                    let delta = target_y - y_offset;
                    if delta > 0.05 {
                        hcursor.shift_vpos_base_for_rendered_delta(delta);
                    } else if delta < -0.05 {
                        hcursor.shift_vpos_base_for_rendered_backtrack(-delta);
                    }
                    y_offset = target_y;
                } else {
                    stored_ladder_anchor_y =
                        raw_stored_successor_y.filter(|target_y| *target_y < y_offset);
                }
            }
            if let Some(pi) = item_para_start {
                if last_endnote_para_top.is_none_or(|(prev_pi, _)| prev_pi != pi) {
                    last_endnote_para_top = Some((pi, stored_ladder_anchor_y.unwrap_or(y_offset)));
                }
            }
            // [#7063] 저장-vpos 스냅 이전의 흐름 커서와 직전 아이템 내용 바닥을
            // 아이템 배치에 넘긴다.
            self.item_flow_snap_context.set(
                prev_item_content_bottom_y.map(|prev_bottom| (y_before_vpos_adjust, prev_bottom)),
            );
            // 저장 되감김을 순차 흐름에 수용한 글줄은 최종 원점에서 사다리를
            // 재시작한다. 앞 단계의 임시 y나 빈 텍스트 여부로 간격 소비를 추측하지 않는다.
            if col_content.endnote_flow
                && current_vpos_rewinds_from_prev
                && !self.profile.get().session_edited()
                && matches!(
                    item,
                    PageItem::FullParagraph { .. }
                        | PageItem::PartialParagraph { start_line: 0, .. }
                )
                && !self.hidden_empty_paras.borrow().contains(&item_para)
            {
                if let Some(para) = paragraphs.get(item_para).filter(|para| {
                    !para.stored_text_partition_is_dirty()
                        && composed
                            .get(item_para)
                            .is_some_and(|actual| actual.lines.len() == para.line_segs.len())
                        && !para.controls.iter().any(|control| match control {
                            Control::Table(_) | Control::Picture(_) | Control::Shape(_) => true,
                            Control::Equation(equation) => !equation.common.treat_as_char,
                            _ => false,
                        })
                }) {
                    if let Some(first) = para.line_segs.first().filter(|first| {
                        first.line_height > 0
                            && first.tag
                                & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                    }) {
                        let spacing_before = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before);
                        hcursor
                            .seed_stored_flow_origin(first.vertical_pos, y_offset + spacing_before);
                        if std::env::var_os("RHWP_VPOS_DEBUG").is_some() {
                            eprintln!(
                                "VPOS_RESTART pi={item_para} source={} origin={:.3} base={:?}",
                                first.vertical_pos,
                                y_offset + spacing_before,
                                hcursor.vpos_lazy_base
                            );
                        }
                    }
                }
            }
            let saved_mixed_line = match item {
                PageItem::Table {
                    para_index,
                    control_index,
                }
                | PageItem::Shape {
                    para_index,
                    control_index,
                } => {
                    let para = &paragraphs[*para_index];
                    stored_mixed_control_line(para, *control_index, self.profile.get())
                        .and_then(|index| para.line_segs.get(index))
                }
                _ => None,
            };
            if let Some(line) = saved_mixed_line {
                y_offset = col_area.y + hwpunit_to_px(line.vertical_pos, self.dpi);
            }
            let item_start_y_for_band = y_offset;
            if std::env::var_os("RHWP_DIAG_FLOW_ORIGIN").is_some() {
                eprintln!(
                    "FLOW_ORIGIN sec={} pi={} before={} start={} end={:?} plans={:?}",
                    page_content.section_index,
                    item_para,
                    y_before_vpos_adjust,
                    y_offset,
                    col_content.stored_paragraph_flow_ends.get(&item_para),
                    col_content
                        .paragraph_float_placements
                        .iter()
                        .filter(|((owner, _), _)| *owner == item_para)
                        .collect::<Vec<_>>()
                );
            }
            let (mut new_y, was_tac) = self.layout_column_item(
                tree,
                &mut col_node,
                paper_images,
                &mut para_start_y,
                &mut deferred_paragraph_spacing,
                &mut para_float_lanes,
                &mut visible_float_exclusions,
                &mut para_inline_state,
                item,
                page_content,
                paragraphs,
                composed,
                styles,
                bin_data_content,
                measured_tables,
                layout,
                col_area,
                zone_column_count,
                outline_numbering_id,
                multi_col_width,
                y_offset,
                prev_tac_seg_applied,
                column_wrap_around_paras,
                &col_content.wrap_anchors,
                &col_content.inline_placements,
                &col_content.inline_flow_plans,
                &col_content.computed_paragraphs,
                &col_content.host_compositions,
                &col_content.paragraph_float_placements,
                &col_content.stored_column_top_spacings,
                &col_content.float_pushed_line_spacings,
            );
            if let PageItem::Table {
                para_index,
                control_index,
            } = item
            {
                let host = &paragraphs[*para_index];
                if self.profile.get().hwp5_stored_pagination_layout()
                    && !self.profile.get().session_edited()
                    && !host.stored_text_partition_is_dirty()
                    && host.text.is_empty()
                    && *control_index == 1
                {
                    if let (
                        [line],
                        [Control::Picture(picture), Control::Table(table)],
                        Some(next),
                    ) = (
                        host.line_segs.as_slice(),
                        host.controls.as_slice(),
                        paragraphs
                            .get(*para_index + 1)
                            .and_then(|p| p.line_segs.first()),
                    ) {
                        let common = &picture.common;
                        let (_, height) = picture_flow_frame_size_hu(picture);
                        let picture_top =
                            i64::from(line.vertical_pos) + i64::from(common.vertical_offset as i32);
                        let picture_end =
                            picture_top + i64::from(height) + i64::from(common.margin.bottom);
                        let source_end = col_area.y + hwpunit_to_px(next.vertical_pos, self.dpi);
                        if table.common.treat_as_char
                            && !common.treat_as_char
                            && common.text_wrap == TextWrap::TopAndBottom
                            && common.vert_rel_to == VertRelTo::Para
                            && common.vert_align == VertAlign::Top
                            && common.flow_with_text
                            && !common.allow_overlap
                            && (line.tag | next.tag)
                                & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                            && picture_top
                                >= i64::from(line.vertical_pos) + i64::from(line.line_height)
                            && picture_end == i64::from(next.vertical_pos)
                            && (item_start_y_for_band - source_end).abs() <= self.dpi / 7200.0
                            && (new_y
                                - source_end
                                - hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi))
                            .abs()
                                <= self.dpi / 7200.0
                        {
                            new_y = item_start_y_for_band;
                        }
                    }
                }
            }
            if let Some(line) = saved_mixed_line {
                new_y = col_area.y
                    + hwpunit_to_px(
                        line.vertical_pos
                            .saturating_add(line.line_height)
                            .saturating_add(line.line_spacing),
                        self.dpi,
                    );
            }
            // 같은 TAC 호스트가 소비한 빈 줄 상자는 뒤의 제어 방출에도 남는다.
            let is_inline_control = match item {
                PageItem::Shape { control_index, .. } => paragraphs
                    .get(item_para)
                    .and_then(|para| para.controls.get(*control_index))
                    .is_some_and(|control| match control {
                        Control::Picture(picture) => picture.common.treat_as_char,
                        Control::Shape(shape) => shape.common().treat_as_char,
                        Control::Equation(equation) => equation.common.treat_as_char,
                        _ => false,
                    }),
                _ => false,
            };
            let measured_line_bottom = self.last_item_flow_line_bottom.get();
            let owned_line_bottom =
                paragraph_line_box_end.after_item(item, is_inline_control, measured_line_bottom);
            self.last_item_flow_line_bottom
                .set(owned_line_bottom.unwrap_or(f64::NAN));
            if col_content.endnote_flow && std::env::var_os("RHWP_EN_SSOT_DEBUG").is_some() {
                eprintln!(
                    "EN_LINE_OWNER pi={item_para} inline={is_inline_control} measured={measured_line_bottom:.3} owned={owned_line_bottom:?}"
                );
            }
            // 명시적 부분 본문이 이미 줄 흐름을 소비한 확정 Exclusion 표는
            // 기하만 출력한다. 표의 시각 하단을 본문 전진으로 다시 더하지 않는다.
            if matches!(item, PageItem::Table { .. })
                && resolved_stored_square_fragment_in_column(
                    &paragraphs[item_para],
                    item_para,
                    col_content,
                    self.dpi,
                )
            {
                new_y = _y_in;
            }
            if let Some(flow_end) = saved_picture_empty_flow_end {
                new_y = flow_end;
            }
            if let PageItem::FullParagraph { para_index } = item {
                if let Some(plan) = col_content.inline_flow_plans.get(para_index) {
                    hcursor.min_flow_floor = hcursor.min_flow_floor.max(col_area.y + plan.end);
                }
            }
            if zero_between_shape_tail_margin_px > 0.0 {
                // 미주 사이 0에서 직전 미주의 마지막 수식 tail을 앞 단에 남기고
                // 비TAC 그림만 다음 단으로 넘긴 경우, 한컴은 그림 뒤 bottom margin을
                // 새 문항 앞 빈 줄처럼 소비하지 않는다.
                new_y = (new_y - zero_between_shape_tail_margin_px).max(_y_in);
            }
            if _dbg_tac {
                eprintln!(
                    "TAC_CURSOR  {} y_in={:.1} y_out={:.1} dy={:.1} was_tac={}",
                    _item_desc,
                    _y_in,
                    new_y,
                    new_y - _y_in,
                    was_tac,
                );
            }
            if col_content.endnote_flow && std::env::var("RHWP_EN_SSOT_DEBUG").is_ok() {
                eprintln!(
                    "EN_RENDER pi={} y_in_rel={:.1} y_out_rel={:.1} dy={:.1} col_h={:.1}",
                    item_para,
                    _y_in - col_area.y,
                    new_y - col_area.y,
                    new_y - _y_in,
                    col_area.height,
                );
            }
            // [#5699 H2] TopAndBottom(위·아래 어울림) 비-tac 그림/도형 Shape 아이템은
            // 단 흐름을 후퇴시키지 못한다 — Square 는 후속 텍스트가 개체 옆으로
            // 흐르도록 앵커 y 로 되돌리는 것이 정당하지만, TopAndBottom 은 텍스트가
            // 개체 아래에서만 이어지므로 후퇴는 이미 전진한 흐름(저장 앵커 줄)을
            // 지운다. 베트남노동시장1125 p75 실측: host 문단의 TopAndBottom 차트
            // Shape 아이템이 841.7→307.6 으로 흐름을 되감아 후속 문단들이 방금
            // 페인트한 표(307..549)를 관통했다.
            if new_y < _y_in {
                if let PageItem::Shape {
                    para_index,
                    control_index,
                } = item
                {
                    let topbottom_nontac = paragraphs
                        .get(*para_index)
                        .and_then(|p| p.controls.get(*control_index))
                        .is_some_and(|c| {
                            let common = match c {
                                Control::Picture(pic) => Some(&pic.common),
                                Control::Shape(shape) => Some(shape.common()),
                                Control::Equation(eq) => Some(&eq.common),
                                _ => None,
                            };
                            common.is_some_and(|cm| {
                                !cm.treat_as_char
                                    && matches!(
                                        cm.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    )
                            })
                        });
                    if topbottom_nontac {
                        if std::env::var("RHWP_5699_DBG").is_ok() {
                            eprintln!(
                                "DBG5699_H2 pi={} ci={} rewind {:.1}→{:.1} 금지",
                                para_index, control_index, _y_in, new_y
                            );
                        }
                        new_y = _y_in;
                    }
                }
            }
            // [#6888] 자기 앵커보다 **아래로 떨어진** 자리차지 개체는 흐름을 전진시키지
            // 않는다. `#409` 의 전진은 밴드가 앵커에서 시작할 때의 계약이고, 양수
            // `vertOffset` 이 밴드를 아래로 내려 놓으면 그 사이 콘텐츠는 밀릴 이유가 없다.
            // 조판과 같은 판별을 써야 `#409` 가 막으려던 desync 가 안 생긴다.
            if new_y > _y_in {
                if let PageItem::Shape {
                    para_index,
                    control_index,
                } = item
                {
                    let displaced = paragraphs.get(*para_index).is_some_and(|para| {
                        para.controls
                            .get(*control_index)
                            .and_then(|control| match control {
                                Control::Picture(pic) => Some(&pic.common),
                                Control::Shape(shape) => Some(shape.common()),
                                Control::Equation(eq) => Some(&eq.common),
                                _ => None,
                            })
                            .is_some_and(|common| {
                                crate::renderer::topbottom_float_displaced_below_following_flow(
                                    para,
                                    paragraphs.get(*para_index + 1),
                                    common,
                                    self.dpi,
                                )
                            })
                    });
                    if displaced {
                        new_y = _y_in;
                    }
                }
            }
            // [#6778] Square(어울림) 표 옆 레인 — 흐름은 host 줄만 전진한다.
            //
            // 조판(`#4090` `hangul_flowed_beside_table`)은 저장 host 줄높이가 표
            // 높이의 1/4 미만이면 표를 **세로 배제 밴드**로 잡고 흐름은 host 줄만
            // 전진시킨다. 렌더에는 그 짝이 없어 표 높이를 통째로 태웠고, 저장 사다리가
            // 옆 레인(`column_start`/`segment_width`)을 지정한 후속 문단이 **가로만**
            // 옆으로 가고 세로는 표 아래로 밀렸다(156757920 1쪽: 렌더 +202.1px,
            // 4줄이 본문·용지 밖). 되돌리려 해도 역행이 커서 vpos 스냅 가드가 기각한다.
            if let PageItem::Table {
                para_index,
                control_index,
            } = item
            {
                if let Some((advance, band_bottom, lane_left_hu, lane_right_hu)) =
                    paragraphs.get(*para_index).and_then(|para| {
                        let Some(Control::Table(t)) = para.controls.get(*control_index) else {
                            return None;
                        };
                        if t.common.treat_as_char
                            || !matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square)
                            || para_has_visible_text(para)
                        {
                            return None;
                        }
                        // 개체 상자를 **단 기준**으로 읽을 수 있을 때만 진행한다 —
                        // `column_start` 가 단 기준이라 다른 기준계와는 대조가 성립하지
                        // 않는다.
                        if !matches!(
                            t.common.horz_rel_to,
                            crate::model::shape::HorzRelTo::Column
                                | crate::model::shape::HorzRelTo::Para
                        ) {
                            return None;
                        }
                        let total =
                            hwpunit_to_px(t.common.height.min(i32::MAX as u32) as i32, self.dpi)
                                + hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                                + hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                        let host_lh = para
                            .line_segs
                            .iter()
                            .find(|s| s.tag & 0x8000_0000 == 0)
                            .map(|s| hwpunit_to_px(s.line_height, self.dpi))?;
                        let table_w_hu = t.common.width.min(i32::MAX as u32) as i32;
                        let left_hu = crate::renderer::float_placement::signed_hwpunit(
                            t.common.horizontal_offset,
                        )
                        .max(0);
                        (total > 1.0 && host_lh < total * 0.25 && table_w_hu > 0).then_some((
                            host_lh,
                            _y_in + total,
                            left_hu,
                            left_hu.saturating_add(table_w_hu),
                        ))
                    })
                {
                    // ⚠ 저장 사다리가 **다음 항목을 개체 오른쪽 레인에 두었을 때만**
                    // 발동한다. 이 한 겹이 `#4090`(156492236)을 가른다 — 그 문서는
                    // 개체가 오른쪽(`horz=문단(26319)`)이고 후속 문단이 `cs=0` 인
                    // 왼쪽 레인이라 술어를 통과하지 못한다(실측: 해당 문서의 Square
                    // 표 15곳 전부 `next_is_lane=false`). 이 겹을 빼면 그 문서의
                    // 레인과 표 아래 꼬리가 함께 위로 밀려 글자겹침이 4 → 64건이 된다.
                    let next_item = col_content.items.get(item_ordinal + 1);
                    let next_is_lane = next_item
                        .and_then(page_item_para_index)
                        .and_then(|next_pi| paragraphs.get(next_pi))
                        .is_some_and(|next| {
                            stored_seg_is_side_lane(
                                Some(next),
                                next_item.map_or(0, page_item_first_line),
                                col_w_hu,
                                lane_left_hu,
                                lane_right_hu,
                            )
                        });
                    // 렌더가 host 줄보다 많이 태웠을 때만 되돌린다. 이미 host 줄만
                    // 전진했다면 손댈 것이 없다.
                    if next_is_lane && new_y > _y_in + advance + 0.5 {
                        new_y = _y_in + advance;
                        square_beside_band = Some((band_bottom, lane_left_hu, lane_right_hu));
                    } else if let Some(stored_y) = col_content
                        .items
                        .get(item_ordinal + 1)
                        .and_then(|next| match next {
                            // [#7158] 다음 항목이 **이 표 옆에서 이미 그려진 문단의
                            // 나머지**인 경우. 위 `next_is_lane` 축(다음 항목 전체가
                            // 옆 레인)과 다르다 — 여기서는 앞줄만 옆에 놓였고 나머지는
                            // 표 아래 전폭으로 이어진다. 흐름이 표 높이를 다시 타면
                            // 같은 문단 안에서 줄이 떨어진다(156492236 9쪽 +95.5px).
                            PageItem::PartialParagraph {
                                para_index: next_pi,
                                start_line,
                                ..
                            } if *start_line > 0 => {
                                let continues_this_table =
                                    column_wrap_around_paras.iter().any(|w| {
                                        w.para_index == *next_pi
                                            && w.has_text
                                            && w.end_line == *start_line
                                            && w.table_para_index == *para_index
                                    });
                                if !continues_this_table {
                                    return None;
                                }
                                // prefix의 실제 배치 결과를 이어받는다. 단 상단에 저장
                                // 절대 vpos를 더하면 선행 여백으로 이동한 표 앵커를 잃어
                                // 첫 줄만 내려가고 suffix와 겹친다.
                                let seg = paragraphs.get(*next_pi)?.line_segs.get(*start_line)?;
                                let previous_line = u32::try_from(start_line - 1).ok()?;
                                col_node.children.iter().rev().find_map(|node| {
                                    let RenderNodeType::TextLine(line) = &node.node_type else {
                                        return None;
                                    };
                                    if line.section_index != Some(page_content.section_index)
                                        || line.para_index != Some(*next_pi)
                                        || line.line_index != Some(previous_line)
                                    {
                                        return None;
                                    }
                                    let previous_vpos = line.vpos?;
                                    let delta = seg.vertical_pos.checked_sub(previous_vpos)?;
                                    (previous_vpos >= 0 && delta >= 0)
                                        .then(|| node.bbox.y + hwpunit_to_px(delta, self.dpi))
                                })
                            }
                            _ => None,
                        })
                        .filter(|y| new_y > *y + 0.5)
                    {
                        new_y = stored_y;
                        square_beside_band = Some((band_bottom, lane_left_hu, lane_right_hu));
                    }
                }
            }
            // #6950: paragraph completion owns the union of text flow and the
            // resolved trailing object, independently of their emission order.
            // Only the final item closes the paragraph. Following paragraphs,
            // including empty ones, consume their own line advances afterwards.
            let mut owns_flow_floor = false;
            if paragraph_last_items.get(&item_para) == Some(&item_ordinal) {
                if let Some(spacing) = deferred_paragraph_spacing.remove(&item_para) {
                    new_y += spacing;
                }
                let spacing_after = paragraphs
                    .get(item_para)
                    .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                    .map_or(0.0, |style| style.spacing_after);
                let spacing_after = paragraphs.get(item_para).map_or(spacing_after, |para| {
                    super::float_placement::paragraph_float_closing_spacing_after(
                        (self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout())
                            && !self.profile.get().session_edited(),
                        para,
                        paragraphs.get(item_para + 1),
                        spacing_after,
                    )
                });
                let closed_stack_lift = ((self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwpx_stored_layout())
                    && !self.profile.get().session_edited())
                .then(|| {
                    crate::renderer::stored_float_anchor::closed_stack_paragraph_end_lift_px(
                        paragraphs.get(item_para)?,
                        paragraphs.get(item_para + 1),
                        styles,
                        self.dpi,
                    )
                })
                .flatten();
                // [#10692] 저장 그림의 끝은 앞 값을 덮는다. 한 문단의 그림이 둘 이상이면 맵 순회 순서에
                // 따라 뒤 글의 자리가 실행마다 달라지므로, 가장 아래 끝을 먼저 한 번만 적용한다.
                if let Some(end) = col_content
                    .paragraph_float_placements
                    .iter()
                    .filter(|(&(owner, _), placement)| {
                        owner == item_para
                            && matches!(
                                placement.flow,
                                super::float_placement::ParagraphFloatFlow::StoredPicture { .. }
                                    | super::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }
                            )
                    })
                    .map(|(_, placement)| {
                        placement.paragraph_end(new_y - col_area.y, spacing_after)
                    })
                    .reduce(f64::max)
                {
                    new_y = col_area.y + end;
                }
                for (&(owner, _), placement) in &col_content.paragraph_float_placements {
                    if owner == item_para
                        && matches!(
                            placement.flow,
                            super::float_placement::ParagraphFloatFlow::InlineHostPicture { .. }
                                | super::float_placement::ParagraphFloatFlow::ComputedEmptyHost { .. }
                        )
                    {
                        new_y =
                            col_area.y + placement.paragraph_end(new_y - col_area.y, spacing_after);
                    }
                    if owner == item_para
                        && matches!(
                            placement.flow,
                            super::float_placement::ParagraphFloatFlow::NextLine
                                | super::float_placement::ParagraphFloatFlow::CoanchoredTable
                                | super::float_placement::ParagraphFloatFlow::SplitHost { .. }
                                | super::float_placement::ParagraphFloatFlow::EmptyHost
                        )
                    {
                        // SplitHost는 표 뒤에도 같은 문단의 글줄이 남는다.
                        // 표 전체가 들어가도 뒤 글줄이 다음 단에서 시작하면
                        // 문단 뒤 간격은 조판과 같이 마지막 글줄에서만 소비한다.
                        let closing_spacing = if placement.split_host_prefix().is_some()
                            && matches!(
                                item,
                                PageItem::Table { .. } | PageItem::PartialTable { .. }
                            ) {
                            0.0
                        } else {
                            spacing_after
                        };
                        new_y = col_area.y
                            + placement.paragraph_end_before_successor(
                                new_y - col_area.y,
                                closing_spacing,
                                closed_stack_lift,
                            );
                        owns_flow_floor = true;
                    }
                }
                // The same saved endpoint closes pagination and paint. Adding
                // a formatted height here would count leading spacing again
                // after a partial table; leaving a trimmed cursor would let the
                // following table overlap the title.
                if multi_col_width.is_none()
                    && matches!(
                        item,
                        PageItem::FullParagraph { .. }
                            | PageItem::Shape { .. }
                            | PageItem::Table { .. }
                            | PageItem::PartialTable { .. }
                    )
                {
                    if let Some(&end) = col_content.stored_paragraph_flow_ends.get(&item_para) {
                        // fit이 수용한 단 상대 끝이다. 분할 표 뒤에는 paint의
                        // lazy 기준이 아직 없거나 다른 기준으로 재생성될 수 있다.
                        // 그 기준으로 저장 사다리를 다시 투영하지 않는다.
                        let resolved_end = col_area.y + end;
                        let closes_visible_table = matches!(item,
                            PageItem::PartialTable { is_continuation: true, end_cut, .. }
                                if end_cut.is_empty())
                            && resolved_end >= self.last_item_content_bottom.get();
                        if closes_visible_table
                            || !matches!(
                                item,
                                PageItem::Shape { .. }
                                    | PageItem::Table { .. }
                                    | PageItem::PartialTable { .. }
                            )
                            || resolved_end >= new_y
                        {
                            new_y = resolved_end;
                        }
                    }
                }
            }
            // The saved successor includes the full table placement, including
            // the signed offset. Publish its end before recording the flow floor.
            if let Some((owner, advance)) = stored_topbottom_owner {
                if owner == item_para && matches!(item, PageItem::Table { .. }) {
                    new_y = col_area.y + hwpunit_to_px(advance, self.dpi);
                }
            }
            if owns_flow_floor {
                hcursor.min_flow_floor = hcursor.min_flow_floor.max(new_y);
            }
            if std::env::var_os("RHWP_DIAG_FLOW_ORIGIN").is_some() {
                eprintln!(
                    "FLOW_END sec={} pi={} from={} to={}",
                    page_content.section_index, item_para, item_start_y_for_band, new_y
                );
            }
            y_offset = new_y;
            if was_tac {
                tac_seg_applied_para = Some(item_para);
            }
            // A TAC segment is a paragraph-level line-segment condition, not a property
            // of whichever PageItem happened to be emitted last for that paragraph.
            // PR #1088 may render a para-relative float after a TAC table; keep the
            // next-paragraph vpos guard active until we leave that host paragraph.
            prev_tac_seg_applied = was_tac || tac_seg_applied_para == Some(item_para);
            // [Task #991] 다음 반복의 vpos 보정용 — 직전 항목이 분할 표였는지 기록.
            hcursor.prev_item_was_partial_table = matches!(item, PageItem::PartialTable { .. });
            let mut next_endnote_title_gap_from_continued_partial = false;
            prev_endnote_title_gap_px = if col_content.endnote_flow {
                match item {
                    PageItem::FullParagraph { para_index } => paragraphs
                        .get(*para_index)
                        .and_then(|p| p.line_segs.last())
                        // [Task #1257] line_spacing>1000 이 주입된 between-notes 갭 마커. 직전
                        // 미주가 tall 줄(수식)로 끝나도 갭은 보존해야 하므로 line_height 제한 제거
                        // (문26 lh=2070·문29 lh=6897 케이스가 갭 0 으로 떨어지던 원인).
                        .filter(|seg| seg.line_spacing > 1000)
                        .map(|seg| hwpunit_to_px(seg.line_spacing.max(0), self.dpi))
                        .unwrap_or(0.0),
                    PageItem::PartialParagraph {
                        para_index,
                        start_line,
                        end_line,
                    } if *start_line > 0 => paragraphs
                        .get(*para_index)
                        .and_then(|p| p.line_segs.get(end_line.saturating_sub(1)))
                        .map(|seg| {
                            next_endnote_title_gap_from_continued_partial = true;
                            hwpunit_to_px(seg.line_spacing.max(0), self.dpi)
                        })
                        .unwrap_or(0.0),
                    _ => 0.0,
                }
            } else {
                0.0
            };
            prev_endnote_title_gap_from_continued_partial =
                next_endnote_title_gap_from_continued_partial;

            // 고정값 줄간격 TAC 표 병행 (Task #9)
            if was_tac {
                if let Some(para) = paragraphs.get(item_para) {
                    if let Some(seg) = para.line_segs.first() {
                        let ps = styles.para_styles.get(para.para_shape_id as usize);
                        if seg.line_spacing < 0
                            && ps.is_some_and(|s| {
                                matches!(
                                    s.line_spacing_type,
                                    crate::model::style::LineSpacingType::Fixed
                                )
                            })
                        {
                            // 고정 줄간격에서만 후속 줄의 개체 겹침을 해소한다.
                            // Percent의 음수 간격은 문서가 의도한 줄 전진이다.
                            let sa = ps.map(|s| s.spacing_after).unwrap_or(0.0);
                            fix_table_start_y = y_offset
                                - hwpunit_to_px(seg.line_height + seg.line_spacing, self.dpi)
                                    .max(0.0)
                                - sa;
                            fix_table_visual_h = hwpunit_to_px(seg.line_height, self.dpi);
                            fix_overlay_active = true;
                        }
                    }
                }
            }

            // 표/Shape 처리 후 vpos 기준점 무효화
            // 표/Shape의 LINE_SEG lh는 개체 높이를 포함하여 실제 렌더링 높이와 다르므로
            // vpos 누적이 순차 y_offset과 drift를 일으킴 → 기준점 재산출 필요
            // 예외: Para-relative float 표(vert=Para, TopAndBottom, non-TAC)는
            // 앵커 문단에 attach되므로 후속 문단의 vpos 교정 기준점을 초기화하면 안 됨.
            // 초기화하면 한컴이 Para-float 기준으로 기록한 후속 문단 vpos가 잘못된
            // lazy_base로 교정되어 앵커 y가 상승 → body_bottom clamp → LAYOUT_OVERFLOW.
            let is_table_or_shape = matches!(
                item,
                PageItem::Table { .. } | PageItem::PartialTable { .. } | PageItem::Shape { .. }
            );
            let is_para_float_table =
                if let PageItem::Table {
                    para_index,
                    control_index,
                } = item
                {
                    paragraphs
                    .get(*para_index)
                    .and_then(|p| p.controls.get(*control_index))
                    .map(|c| {
                        let Control::Table(table) = c else { return false; };
                        if !table.common.treat_as_char
                            && table.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                            && table.common.vert_rel_to == VertRelTo::Para
                        {
                            return true;
                        }
                        crate::renderer::float_placement::absolute_topbottom_table_band_bottom_px(
                            table, layout.body_area.y, layout.body_area.height,
                            self.current_page_height.get(), self.dpi,
                        ).is_some_and(|band_bottom| {
                            crate::renderer::float_placement::stored_absolute_table_host_after_band(
                                &paragraphs[*para_index],
                                paragraphs.get(*para_index + 1),
                                table, col_area.y, item_start_y_for_band, band_bottom, self.dpi,
                            )
                        })
                    })
                    .unwrap_or(false)
                } else {
                    false
                };
            // 예외 2 (#1898): 실제 텍스트 줄에 통합된 글자처럼(tac) 인라인 개체의
            // Shape 항목은 흐름에 독립 높이를 만들지 않는다(호스트 LINE_SEG 는 텍스트
            // 줄 높이, 본 항목 dy=0). 기준점을 초기화하면 다음 문단 vpos_adjust 가
            // lazy_base 재산출에서 trailing-ls bridge 를 다시 적용해, 불릿 그림 문단
            // 마다 렌더 y 가 줄간격 1회분씩 과대 전진한다 (36388711 p9: layout
            // 33.1px vs 렌더 44.8px, 한컴 32.9px). 단, 텍스트 없는 tac-전용 문단
            // (LINE_SEG lh = 개체 높이, sample16 pi=71 RFP 박스)은 종전대로 초기화 —
            // 그 lh 는 개체 높이를 포함해 vpos 누적과 순차 y 의 drift 근거가 맞다.
            let is_inline_tac_object = if let PageItem::Shape {
                para_index,
                control_index,
            } = item
            {
                paragraphs
                    .get(*para_index)
                    .map(|p| {
                        para_has_visible_text(p)
                            && p.controls
                                .get(*control_index)
                                .map(|c| match c {
                                    Control::Picture(pic) => pic.common.treat_as_char,
                                    Control::Shape(shape) => shape.common().treat_as_char,
                                    Control::Equation(eq) => eq.common.treat_as_char,
                                    _ => false,
                                })
                                .unwrap_or(false)
                    })
                    .unwrap_or(false)
            } else {
                false
            };
            let heading_shape_keeps_page_base = saved_inline_heading_page
                && matches!(item, PageItem::Shape { para_index, control_index: 0 }
                    if matches!(col_content.items.first(), Some(PageItem::FullParagraph { para_index: first }) if first == para_index));
            // 빈 수식 호스트도 실제 글줄과 뒤 간격을 이미 전진했다. 그 줄을
            // 이어받은 그리기 전용 항목은 저장 축을 다시 초기화하지 않는다.
            let equation_keeps_host_line_base = is_inline_control
                && owned_line_bottom.is_some()
                && new_y == item_start_y_for_band
                && matches!(item, PageItem::Shape { para_index, control_index }
                if matches!(
                    paragraphs[*para_index].controls.get(*control_index),
                    Some(Control::Equation(_))
                ));
            let shape_keeps_host_line_base = match item {
                PageItem::Shape {
                    para_index,
                    control_index,
                } => stored_shape_host::preserves_line_origin(
                    &paragraphs[*para_index],
                    *para_index,
                    *control_index,
                    &col_node,
                    stored_shape_host::ShapeHostFlow {
                        before: item_start_y_for_band,
                        after: new_y,
                        spacing_after: styles
                            .para_styles
                            .get(paragraphs[*para_index].para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_after),
                        dpi: self.dpi,
                        textless_host_end: self
                            .stored_textless_host_end
                            .get()
                            .filter(|(owner, _)| owner == para_index)
                            .map(|(_, end)| end),
                    },
                ),
                _ => false,
            };
            // 저장 컷이 본문을 소유하고 확정 표 원점이 그 재시작과 같으면
            // 표 뒤에도 본문 사다리의 기준을 유지한다. 후처리에서 이를 지우면
            // typeset과 다른 원점으로 뒤 문단을 다시 배치하게 된다.
            let resolved_stored_wrap_fragment = matches!(item, PageItem::Table { .. })
                && resolved_stored_square_fragment_in_column(
                    &paragraphs[item_para],
                    item_para,
                    col_content,
                    self.dpi,
                );
            let stored_overlay_host_keeps_page_base =
                (self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwpx_stored_layout())
                    && !self.profile.get().session_edited()
                    && !hcursor.uniform_filler_ladder
                    && paragraphs.get(item_para).is_some_and(|para| {
                        crate::renderer::float_placement::stored_overlay_host_flow_line(
                            para,
                            paragraphs.get(item_para + 1),
                        )
                        .is_some()
                    });
            let opening_tac_keeps_page_base = opening_tac_origin.is_some_and(|(owner, _)| {
                matches!(item, PageItem::Table { para_index, .. } if *para_index == owner)
            });
            if let Some((_, origin)) = opening_tac_origin.filter(|_| opening_tac_keeps_page_base) {
                hcursor.prev_layout_para = None;
                hcursor.vpos_page_base = Some(origin);
                hcursor.vpos_lazy_base = None;
                hcursor.stored_column_origin = Some((origin, 0.0));
            }
            // 저장 TAC 줄의 fit이 인증한 원점을 뒤 본문 paint에도 그대로 전달한다.
            let accepted_tac_frame = match item {
                PageItem::Table {
                    para_index,
                    control_index,
                } => col_content
                    .inline_placements
                    .get(&(*para_index, *control_index))
                    .and_then(|placement| placement.stored_column_frame),
                _ => None,
            };
            if let Some(frame) = accepted_tac_frame {
                hcursor.vpos_page_base = Some(frame.source_origin_hu);
                hcursor.vpos_lazy_base = None;
                // 전폭 예약 뒤의 첫 글줄 앵커는 저장 축의 0점과 다를 수 있다.
                // 수용한 쌍을 그대로 옮기며 paint의 옛 앵커와 다시 조합하지 않는다.
                hcursor.col_anchor_y = col_area.y + frame.column_anchor_y;
                hcursor.stored_column_origin = Some((frame.source_origin_hu, hcursor.col_anchor_y));
            }
            // 원본 빈 줄이 이미 소비한 공간은 그 줄의 어울림 그림을 그린 뒤에도
            // 유효하다. 장식 개체 때문에 기준을 지우면 다음 빈 줄에서 높이를 잃는다.
            let stored_square_host_keeps_page_base = matches!(item, PageItem::Shape { .. })
                && stored_textless_square_host_line(paragraphs, styles, self.dpi, item_para)
                    .is_some();
            // 첫 줄이 제목 표 아래에서 시작한 쪽은 쪽 원점이 확정돼 있다. 종이·쪽 기준 제목
            // 표는 흐름과 무관하게 놓이고, 쪽을 연 제목 표 host 의 개체 줄은 저장 위치에
            // 있으므로 그 뒤 문단도 같은 원점을 쓴다(조판과 같은 판정).
            let page_title_table_keeps_page_base = page_square_preserves_source_origin
                && (matches!(item, PageItem::Table { para_index, control_index }
                if matches!(
                    paragraphs.get(*para_index).and_then(|para| para.controls.get(*control_index)),
                    Some(Control::Table(table))
                        if !table.common.treat_as_char
                            && matches!(table.common.text_wrap, TextWrap::Square)
                            && matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
                )) || matches!(
                    (item, col_content.items.first()),
                    (
                        PageItem::Table { para_index, .. } | PageItem::Shape { para_index, .. },
                        Some(PageItem::Table { para_index: first, .. }),
                    ) if para_index == first
                ));
            // 쪽·종이 기준 자리차지 표가 호스트 줄과 다음 저장 줄 사이를 밀지 않았으면 뒤 문단은
            // 같은 쪽 원점 축의 저장 좌표를 그대로 쓴다. 기준을 지우면 앵커 줄의 전진을 잃고
            // 다음 문단이 순차 y 에서 역산한 기준으로 앞 줄만큼 올라간다(#10548).
            let page_topbottom_table_keeps_page_base = (self
                .profile
                .get()
                .hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout())
                && !self.profile.get().session_edited()
                && hcursor.vpos_page_base.is_some()
                && matches!(item, PageItem::Table { para_index, control_index }
                if matches!(
                    paragraphs.get(*para_index).and_then(|para| para.controls.get(*control_index)),
                    Some(Control::Table(table))
                        if crate::renderer::float_placement::stored_page_topbottom_table_keeps_ladder(
                            &paragraphs[*para_index], table, paragraphs.get(*para_index + 1),
                        )
                ));
            if !stored_picture_keeps_text_origin
                && !heading_shape_keeps_page_base
                && !page_topbottom_table_keeps_page_base
                && !stored_overlay_host_keeps_page_base
                && !shape_keeps_host_line_base
                && !equation_keeps_host_line_base
                && !resolved_stored_wrap_fragment
                && !opening_tac_keeps_page_base
                && accepted_tac_frame.is_none()
                && !stored_square_host_keeps_page_base
                && !page_title_table_keeps_page_base
                && (was_tac || (is_table_or_shape && !is_para_float_table && !is_inline_tac_object))
            {
                hcursor.vpos_page_base = None;
                hcursor.vpos_lazy_base = None;
            }

            // 측정이 원본 후속 줄로 확인한 전진량을 실제 paint도 소비했을 때만
            // 같은 원점을 이후 저장 줄에 연결한다. paint 차이를 스냅으로 숨기지 않는다.
            if let Some(origin) = confirmed_paragraph_origin {
                if (y_offset - hcursor.col_area_y - origin.flow_end).abs() <= self.dpi / 7200.0 {
                    hcursor.vpos_page_base = Some(origin.source_vpos_base);
                    hcursor.vpos_lazy_base = None;
                    hcursor.col_anchor_y = hcursor.col_area_y;
                    hcursor.stored_column_origin =
                        Some((origin.source_vpos_base, hcursor.col_area_y));
                }
            }

            // [#5699 H1] 저장 사다리가 자리차지 표 밴드를 계상하지 않은 자기모순
            // 문서(자치법규 서식류): 페인트된 밴드 하단을 흐름 바닥으로 고정해,
            // 후속 문단의 저장 vpos 스냅이 표 위로 되감아 겹치지 못하게 한다.
            // typeset 의 계상 교정(stored_ladder_omits_tac_band)과 같은 판별 —
            // 선언·페인트 정합 조건이 있어 발산 문서(#2237/#2148)에는 불발.
            // [#5699 H1] typeset 이 "사다리-미계상 표 밴드" 자기모순을 판별해
            // 실높이로 교정한 표(page_content.ladder_band_tables): 페인트된 밴드
            // 하단을 흐름 바닥으로 고정해, 후속 문단의 저장 vpos 스냅이 표 위로
            // 되감아 겹치지 못하게 한다. 판정은 typeset 한 곳에서만 한다 — 렌더가
            // 근사식으로 재판정하면 두 판정이 갈라져 단독 발동한다(tac-img-02 실측).
            if let PageItem::Table {
                para_index,
                control_index,
            } = item
            {
                // 음수 줄간격 표 줄은 다음 문단을 표 아래끝보다 위에서 시작시킨다. 저장 다음 줄이
                // 그 끝과 같고 흐름도 같은 곳에서 끝났으면 표 아래끝을 흐름 하한으로 쓰지 않는다
                // (문서 이슈 #267 1쪽: 15784 − 1200 = 14584 = 다음 문단).
                let line_ends_inside_table = !self.profile.get().session_edited()
                    && (self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout())
                    && paragraphs.get(*para_index).is_some_and(|para| {
                        paragraphs.get(*para_index + 1).is_some_and(|next| {
                            stored_negative_tac_line_reaches_next(
                                para,
                                *control_index,
                                next,
                                styles,
                                self.dpi,
                            )
                            .is_some_and(|advance| {
                                (y_offset
                                    - item_start_y_for_band
                                    - hwpunit_to_px(advance, self.dpi))
                                .abs()
                                    <= self.dpi / 7200.0
                            })
                        })
                    });
                if page_content
                    .ladder_band_tables
                    .contains(&(*para_index, *control_index))
                    || (!line_ends_inside_table
                        && col_content
                            .inline_placements
                            .contains_key(&(*para_index, *control_index)))
                {
                    let content_bottom = self.last_item_content_bottom.get();
                    if content_bottom.is_finite() {
                        if std::env::var("RHWP_5699_DBG").is_ok() {
                            eprintln!("DBG5699_LY pi={} floor→{:.1}", para_index, content_bottom);
                        }
                        hcursor.min_flow_floor = hcursor.min_flow_floor.max(content_bottom);
                    }
                }
            }

            // [Task #1046 Stage 1] 렌더러 항목별 y_offset 진행 로그 (페이지네이터 cur_h 대조).
            if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
                eprintln!(
                    "LAYOUT_Y: page={} sec={} ord={} pi={} y_after={:.1} (body_top={:.1})",
                    page_content.page_index,
                    page_content.section_index,
                    item_ordinal,
                    item_para,
                    y_offset,
                    col_area.y,
                );
            }

            // 자가 검증: 배치 후 y_offset이 단 영역 하단을 초과하는지 확인
            let col_bottom = col_area.y + col_area.height;
            let tolerance = 2.0; // 반올림 오차 허용 (2px)
                                 // [Task #1046 Stage 3 Class B] 표 항목은 표 뒤 trailing 간격(host 문단 줄간격/
                                 // spacing_after)이 더해진 y_offset 대신 실제 콘텐츠 하단으로 초과를 판정한다.
                                 // 페이지 바닥의 후행 간격은 다음 항목이 다음 페이지로 가므로 시각적 초과가
                                 // 아니다(문단 trailing_ls 정책 #359/#404 의 표 대응). 표가 아니거나 콘텐츠
                                 // 하단 미기록(NaN)이면 종전대로 y_offset 사용.
            let check_y = match item {
                PageItem::Table { .. }
                | PageItem::PartialTable { .. }
                | PageItem::FullParagraph { .. }
                | PageItem::PartialParagraph { .. }
                | PageItem::Shape { .. } => {
                    let cb = self.last_item_content_bottom.get();
                    if cb.is_finite() {
                        cb
                    } else {
                        y_offset
                    }
                }
                _ => y_offset,
            };
            // 마지막 continuation 직전 항목도 미주 꼬리로 본다. 작은 bottom
            // bleed는 draw overflow가 없으면 한컴식 하단 배치 허용 범위다.
            let same_endnote_successor = match item {
                PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph { para_index, .. } => {
                    self.endnote_para_has_same_endnote_successor(*para_index)
                }
                _ => false,
            };
            let is_endnote_tail_item = col_content.endnote_flow
                && (item_ordinal + 1 == col_content.items.len()
                    || (item_ordinal + 2 == col_content.items.len()
                        && current_is_endnote_question_title)
                    || (item_ordinal + 2 == col_content.items.len()
                        && matches!(
                            col_content.items.get(item_ordinal + 1),
                            Some(PageItem::PartialParagraph { .. })
                        ))
                    || same_endnote_successor);
            let is_zero_spacing_endnote_item =
                col_content.endnote_flow && self.current_endnote_zero_spacing_profile();
            let tolerated_endnote_bottom_bleed = self.is_tolerated_current_endnote_bottom_bleed(
                is_endnote_tail_item || is_zero_spacing_endnote_item,
                check_y,
                col_bottom,
                self.last_item_endnote_equation_tail_line_box.get(),
            );
            if check_y > col_bottom + tolerance && !tolerated_endnote_bottom_bleed {
                let (item_type, para_idx) = match item {
                    PageItem::FullParagraph { para_index } => ("FullParagraph", *para_index),
                    PageItem::PartialParagraph { para_index, .. } => {
                        ("PartialParagraph", *para_index)
                    }
                    PageItem::Table { para_index, .. } => ("Table", *para_index),
                    PageItem::PartialTable { para_index, .. } => ("PartialTable", *para_index),
                    PageItem::Shape { para_index, .. } => ("Shape", *para_index),
                    PageItem::EndnoteSeparator { .. } => ("EndnoteSeparator", usize::MAX),
                };
                self.record_overflow(LayoutOverflow {
                    page_index: page_content.page_index,
                    section_index: page_content.section_index,
                    column_index: col_content.column_index as usize,
                    para_index: para_idx,
                    item_type,
                    is_first_in_column: item_ordinal == 0,
                    element_y: check_y,
                    column_bottom: col_bottom,
                    overflow_px: check_y - col_bottom,
                });
            }
        }

        // 겹친 표·도형의 후처리가 덮어쓰기 전에 마지막 본문 항목의 내용 하단을 확보한다.
        let body_content_bottom = self.last_item_content_bottom.get();

        // 2차 패스: 글상자(Shape) z-order 정렬 후 렌더링
        self.layout_column_shapes_pass(
            tree,
            &mut col_node,
            paper_images,
            col_content,
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            layout,
            col_area,
            &para_start_y,
            None,
        );

        // [#4568] 앞 쪽에서 쪽 하단에 잘린 overlay 표의 잔여 행을 이 단 최상단에
        // 이어 그린다. 흐름 항목이 아니므로 1차 패스의 y_offset 에 관여하지 않고,
        // shapes pass 와 같은 z-층위에서 그린다. `layout_partial_table_item` 의
        // 연속 조각 경로(`is_continuation=true` → 제목행 반복 규약 포함)를 그대로
        // 재사용하고, 반환 y 는 버린다 — 이 조각은 흐름을 소비하지 않는다.
        if !col_content.overlay_continuations.is_empty() {
            let overlay_ctx = ColumnItemCtx {
                page_content,
                paragraphs,
                composed,
                styles,
                bin_data_content,
                measured_tables,
                layout,
                col_area,
                zone_column_count: zone_layout.column_areas.len(),
                outline_numbering_id,
                multi_col_width: None,
                prev_tac_seg_applied: false,
                wrap_around_paras: column_wrap_around_paras,
                wrap_anchors: &col_content.wrap_anchors,
                inline_placements: &col_content.inline_placements,
                inline_flow_plans: &col_content.inline_flow_plans,
                computed_paragraphs: &col_content.computed_paragraphs,
                host_compositions: &col_content.host_compositions,
                paragraph_float_placements: &col_content.paragraph_float_placements,
                stored_column_top_spacings: &col_content.stored_column_top_spacings,
                float_pushed_line_spacings: &col_content.float_pushed_line_spacings,
            };
            // 이 단에 이미 그려진 표들의 최상단 y — 잔여 행이 그 아래로 내려가면
            // #4514 가 잡은 표 겹침이 재발한다(실측: pi=158 잔여 행 727px ↔ pi=186
            // 앵커 429.7px, 겹침 375.5px). 잔여 행은 그 경계 위까지만, 행 단위로
            // 잘라 그린다. 필러 흐름이 저장 사다리와 어긋난 문서에서만 발동하는
            // 보수 가드다 — 사다리 정합 문서는 앵커가 잔여 행 아래에 온다.
            // overlay 앵커 표는 shapes pass 가 `paper_images` z-층으로 옮기므로
            // `col_node` 자식만 보면 놓친다. 이 단의 x 범위와 겹치는 것만 본다.
            let existing_table_top = col_node
                .children
                .iter()
                .chain(paper_images.iter())
                .filter(|n| matches!(n.node_type, RenderNodeType::Table(_)))
                .filter(|n| {
                    n.bbox.x < col_area.x + col_area.width && n.bbox.x + n.bbox.width > col_area.x
                })
                .map(|n| n.bbox.y)
                .filter(|y| *y > col_area.y + 1.0)
                .fold(f64::INFINITY, f64::min);
            let mut overlay_para_start_y = para_start_y.clone();
            for cont in &col_content.overlay_continuations {
                let table = paragraphs
                    .get(cont.para_index)
                    .and_then(|p| p.controls.get(cont.control_index))
                    .and_then(|c| match c {
                        Control::Table(t) => Some(t),
                        _ => None,
                    });
                let Some(table) = table else {
                    continue;
                };
                let row_count = table.row_count as usize;
                if cont.start_row >= row_count {
                    continue;
                }
                // 겹침 상한 안에 들어가는 행까지만 그린다.
                let room = existing_table_top - col_area.y;
                let mut end_row = cont.start_row;
                if room > 1.0 {
                    let mut cum = 0.0;
                    let mt = measured_tables
                        .iter()
                        .find(|m| m.para_index == cont.para_index);
                    for r in cont.start_row..row_count {
                        let rh = (r == cont.start_row)
                            .then_some(cont.start_row_height)
                            .flatten()
                            .or_else(|| mt.and_then(|m| m.row_heights.get(r)).copied())
                            .unwrap_or(0.0);
                        if cum + rh > room {
                            break;
                        }
                        cum += rh;
                        end_row = r + 1;
                    }
                }
                if end_row <= cont.start_row {
                    continue;
                }
                let _ = self.layout_partial_table_item(
                    tree,
                    &mut col_node,
                    &mut overlay_para_start_y,
                    cont.para_index,
                    cont.control_index,
                    cont.start_row,
                    end_row,
                    true,
                    &cont.start_cut,
                    &[],
                    false,
                    false,
                    false,
                    None,
                    cont.start_row_height,
                    None,
                    &[],
                    &[],
                    None,
                    &[],
                    &[],
                    false,
                    &overlay_ctx,
                    col_area.y,
                );
            }
        }

        // [#4533 ④-a] 자리차지 표 앵커 줄 재배치 — 테두리 병합 전에 수행해
        // 테두리가 이동된 줄 박스를 따라가게 한다.
        self.relocate_float_anchor_lines_below_band(
            &mut col_node,
            paragraphs,
            &col_content.paragraph_float_placements,
        );

        // 문단 테두리/배경 연속 그룹 병합 렌더링 — #2120 추출
        self.render_para_border_groups(
            tree,
            composed,
            &mut col_node,
            styles,
            col_area,
            bin_data_content,
            0,
        );

        // 글 앞·뒤 표가 이미 연 쪽의 빈 줄은 조판에서 정한 단 상대 원점에만
        // 편집용 부호를 둔다. 표 높이와 본문 흐름에는 다시 더하지 않는다.
        for wrap in &col_content.wrap_around_paras {
            let pi = wrap.para_index;
            if wrap.has_text || wrap.start_line != 0 {
                continue;
            }
            let Some(&top) = col_content.page_band_flow_starts.get(&pi) else {
                continue;
            };
            if let (Some(para), Some(comp)) = (paragraphs.get(pi), composed.get(pi)) {
                if !para.controls.is_empty() || !para.text.trim().is_empty() {
                    continue;
                }
                self.layout_hidden_paragraph_marker(
                    tree,
                    &mut col_node,
                    para,
                    &para.text,
                    comp,
                    styles,
                    col_area,
                    col_area.y + top,
                    page_content.section_index,
                    pi,
                );
            }
        }

        (col_node, y_offset, body_content_bottom)
    }

    /// [#4533 ④-a] 비-tac TopAndBottom 자리차지 표의 앵커 줄을 한글은 밴드
    /// **아래**에 둔다(상주시 20155931 실측: 앵커 줄 렌더 198.1 vs 사다리 446.6,
    /// 사이에 표 235px — dev −248.5 정확 일치 · 공작기계 156658370 동형 −226.6).
    /// rhwp 는 흐름 순서대로 줄을 밴드 위에 그린다 — 밴드·후속 문단 위치는
    /// 이미 사다리와 일치하므로 **줄 노드만** 사다리 위치로 재배치한다.
    ///
    /// 판별자는 ②판과 같은 직전-갭 서명: 직전 저장 줄 끝→호스트 vpos 갭이
    /// 표높이×0.85 이상(= 표의 공간이 앵커 줄 위에 예약됨). 목표는 다음
    /// 열-직속 줄의 **확정 y** 에서 저장 vpos 델타를 되뺀 값 — 흐름 좌표와
    /// 사다리 좌표의 페이지 오프셋을 이웃에서 직접 얻으므로 절대 vpos 환산의
    /// 다구역·다쪽 함정([[stored-ladder-is-not-a-full-page-oracle]])이 없다.
    /// 하향·발산>2px 한정(멱등) — 전면 사다리 스냅은 #3386 에서 반증됐다.
    fn relocate_float_anchor_lines_below_band(
        &self,
        col_node: &mut RenderNode,
        paragraphs: &[Paragraph],
        placements: &std::collections::HashMap<
            (usize, usize),
            super::float_placement::ParagraphFloatPlacement,
        >,
    ) {
        // HWPX 도 한글이 저장한 `<hp:linesegarray>` 사다리를 갖는 문서는 같은
        // 서명이 성립한다(영월군 21296471: 앵커 pi5 렌더 237.7 vs 사다리 562.2,
        // 사이에 표 316px — dev −324.5, 한글 2022 PDF 실측으로 방향 확정).
        // lineseg 부재·전부 0 문서는 파서가 line_segs 를 비워 아래 len==1
        // 게이트가 자연 배제한다.
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout()) {
            return;
        }
        let lines: Vec<(usize, usize, i32, f64, f64)> = col_node
            .children
            .iter()
            .enumerate()
            .filter_map(|(i, n)| match &n.node_type {
                RenderNodeType::TextLine(tl) => {
                    Some((i, tl.para_index?, tl.vpos?, n.bbox.y, tl.line_height))
                }
                _ => None,
            })
            .collect();
        for w in 0..lines.len() {
            let (child_idx, pi, vpos, y, _) = lines[w];
            if placements
                .iter()
                .any(|(&(host, _), placement)| host == pi && placement.stored_host_origin.is_some())
            {
                continue; // Already generated from the shared, pre-fit origin.
            }
            let Some(para) = paragraphs.get(pi) else {
                continue;
            };
            if para.line_segs.len() != 1 {
                continue;
            }
            if lines.iter().filter(|l| l.1 == pi).count() != 1 {
                continue;
            }
            let band_h: f64 = para
                .controls
                .iter()
                .map(|c| match c {
                    Control::Table(t)
                        if !t.common.treat_as_char
                            && matches!(
                                t.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            ) =>
                    {
                        hwpunit_to_px(t.common.height as i32, self.dpi)
                    }
                    _ => 0.0,
                })
                .sum();
            if band_h <= 0.0 {
                continue;
            }
            // 직전-끝은 **이 열에 렌더된 줄들의 저장 사다리**로만 구한다 —
            // 문단 전역을 훑으면 앞 쪽 문단들의 vpos(쪽마다 리셋)가 오염시켜
            // 다쪽 문서(공작기계 p3)에서 갭이 허상으로 쪼그라든다.
            let prev_end_px = lines[..w]
                .iter()
                .filter(|l| l.2 < vpos)
                .map(|l| hwpunit_to_px(l.2, self.dpi) + l.4)
                .fold(f64::NEG_INFINITY, f64::max);
            if !prev_end_px.is_finite() {
                continue;
            }
            let gap_before = hwpunit_to_px(vpos, self.dpi) - prev_end_px;
            if gap_before < band_h * 0.85 {
                continue;
            }
            let Some(&(_, _, next_vpos, next_y, _)) = lines.get(w + 1) else {
                continue;
            };
            if next_vpos <= vpos {
                continue;
            }
            let target = next_y - hwpunit_to_px(next_vpos - vpos, self.dpi);
            let delta = target - y;
            if delta > 2.0 {
                Self::translate_subtree_y(&mut col_node.children[child_idx], delta);
                // [#4533 ⑤-a 잔여] hwpx 는 한글이 앵커 줄 공간을 밴드 위에서
                // 소비하지 않는다 — 밴드 상단 = 문단 상단(원 앵커 줄 y) +
                // vertOffset + outMargin_top. 한글 2022 PDF 테두리 실측 3표본:
                // 영월군 +0.2 · 81240 +0.1(문단 프레임 보정 후) · 가족센터
                // +0.6px. native HWP5 는 앵커 줄 소비가 실물과 일치(상주시
                // 실측: 공통 −4.4px 바이어스뿐)하므로 제외. 단일 자리차지 표
                // 한정, 상향 이동만(멱등).
                if profile.hwpx_stored_layout() {
                    let bands: Vec<(f64, f64)> = para
                        .controls
                        .iter()
                        .filter_map(|c| match c {
                            Control::Table(t)
                                if !t.common.treat_as_char
                                    && matches!(
                                        t.common.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    ) =>
                            {
                                Some((
                                    hwpunit_to_px(t.common.vertical_offset as i32, self.dpi),
                                    hwpunit_to_px(t.common.margin.top as i32, self.dpi),
                                ))
                            }
                            _ => None,
                        })
                        .collect();
                    let table_nodes: Vec<usize> = col_node
                        .children
                        .iter()
                        .enumerate()
                        .filter_map(|(i, n)| match &n.node_type {
                            RenderNodeType::Table(t) if t.para_index == Some(pi) => Some(i),
                            _ => None,
                        })
                        .collect();
                    if let ([(off_px, margin_px)], [tbl_idx]) = (&bands[..], &table_nodes[..]) {
                        let band_shift =
                            (y + off_px + margin_px) - col_node.children[*tbl_idx].bbox.y;
                        if (-200.0..=-2.0).contains(&band_shift) {
                            Self::translate_subtree_y(&mut col_node.children[*tbl_idx], band_shift);
                        }
                    }
                }
            }
        }
    }

    /// 노드와 모든 자손의 y 를 dy 만큼 이동한다.
    fn translate_subtree_y(node: &mut RenderNode, dy: f64) {
        node.bbox.y += dy;
        Self::translate_node_payload_y(node, dy);
        for child in node.children.iter_mut() {
            Self::translate_subtree_y(child, dy);
        }
    }

    /// [#6921] `bbox` 말고 **자기 좌표**를 들고 다니는 노드의 y 도 같이 옮긴다.
    ///
    /// 백엔드는 노드마다 다른 것을 읽는다. `Rectangle`·`Ellipse`·`Image`·글자는
    /// `node.bbox` 로 그리지만, `Line` 은 `x1/y1–x2/y2` 를, `Path` 는 `commands` 의
    /// 절대 좌표를 그대로 경로로 삼는다(`svg.rs` 의 `draw_line`·`draw_path_with_gradient`).
    /// bbox 만 옮기면 그 둘은 **옮기기 전 자리에 그려지고 bbox 만 따로 논다.**
    ///
    /// 148733091 12쪽: `vertAlign` 정렬이 꼬리말을 `dy = 23.88px` 내리는데 문단 테두리
    /// 이중선의 bbox 만 `1031.8` 로 가고 방출은 `1007.92` 에 남았다. 그 자리는 아직 본문
    /// 영역(바닥 `1009.2`) 안이라 선이 본문 마지막 글줄을 가로질렀다.
    /// 한/글 정본(engine 2020)은 같은 선을 `1028.2` 에 그린다.
    fn translate_node_payload_y(node: &mut RenderNode, dy: f64) {
        node.translate_paint_clip_y(dy);
        if let Some(clip) = &mut node.print_clip_bbox {
            clip.y += dy;
        }
        match &mut node.node_type {
            RenderNodeType::Line(line) => {
                line.y1 += dy;
                line.y2 += dy;
            }
            RenderNodeType::Path(path) => {
                for cmd in path.commands.iter_mut() {
                    match cmd {
                        PathCommand::MoveTo(_, y) | PathCommand::LineTo(_, y) => *y += dy,
                        PathCommand::CurveTo(_, y1, _, y2, _, y) => {
                            *y1 += dy;
                            *y2 += dy;
                            *y += dy;
                        }
                        PathCommand::ArcTo(_, _, _, _, _, _, y) => *y += dy,
                        PathCommand::ClosePath => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// 단 내 개별 PageItem을 레이아웃한다 (1차 패스).
    /// 반환값: (새 y_offset, TAC 표 line_seg 줄간격 적용 여부)
    #[allow(clippy::too_many_arguments)]
    fn layout_column_item(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        para_start_y: &mut std::collections::HashMap<usize, f64>,
        deferred_paragraph_spacing: &mut std::collections::HashMap<usize, f64>,
        para_float_lanes: &mut ParaFloatLanes,
        visible_float_exclusions: &mut Vec<VisibleFloatExclusion>,
        // [Task #1151 v9 결함 D] sibling TAC picture 가로 분배 cursor state.
        para_inline_state: &mut std::collections::HashMap<
            usize,
            super::layout::paragraph_layout::ParaInlineState,
        >,
        item: &PageItem,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        measured_tables: &[MeasuredTable],
        layout: &PageLayoutInfo,
        col_area: &LayoutRect,
        zone_column_count: usize,
        outline_numbering_id: u16,
        multi_col_width: Option<i32>,
        mut y_offset: f64,
        prev_tac_seg_applied: bool,
        wrap_around_paras: &[super::pagination::WrapAroundPara],
        wrap_anchors: &std::collections::HashMap<usize, super::pagination::WrapAnchorRef>,
        inline_placements: &std::collections::HashMap<
            (usize, usize),
            super::float_placement::InlineBoxPlacement,
        >,
        inline_flow_plans: &std::collections::HashMap<usize, super::inline_flow::InlineFlowPlan>,
        computed_paragraphs: &std::collections::HashMap<usize, ComposedParagraph>,
        host_compositions: &std::collections::HashMap<usize, std::sync::Arc<ComposedParagraph>>,
        paragraph_float_placements: &std::collections::HashMap<
            (usize, usize),
            super::float_placement::ParagraphFloatPlacement,
        >,
        stored_column_top_spacings: &std::collections::HashMap<
            usize,
            crate::renderer::float_placement::StoredColumnTopSpacing,
        >,
        float_pushed_line_spacings: &std::collections::HashMap<
            usize,
            super::float_placement::FloatPushedFirstLine,
        >,
    ) -> (f64, bool) {
        if matches!(
            item,
            PageItem::FullParagraph { .. } | PageItem::PartialParagraph { .. }
        ) {
            self.stored_textless_host_end.set(None);
        }
        let ctx = ColumnItemCtx {
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            measured_tables,
            layout,
            col_area,
            zone_column_count,
            outline_numbering_id,
            multi_col_width,
            prev_tac_seg_applied,
            wrap_around_paras,
            wrap_anchors,
            inline_placements,
            inline_flow_plans,
            computed_paragraphs,
            host_compositions,
            paragraph_float_placements,
            stored_column_top_spacings,
            float_pushed_line_spacings,
        };
        // 배제가 확정한 첫 글줄의 원점은 빈 개체 호스트도 소비한다.
        // 일반 텍스트 분기 안에서만 적용하면 장식 개체를 가진 빈 문단이
        // 이전 커서에서 전진하고, 뒤 문단까지 표의 점유 안으로 되돌아간다.
        // 이어지는 조각·개체는 같은 문단의 첫 줄 원점을 다시 적용하지 않는다.
        let first_line_owner = match item {
            PageItem::FullParagraph { para_index }
            | PageItem::PartialParagraph {
                para_index,
                start_line: 0,
                ..
            } => Some(para_index),
            // 글자처럼 취급한 표의 줄을 계산 빈 호스트의 표 아래로 옮긴 원점도
            // 그 문단의 첫 표 항목이 한 번 소비한다(`resolve_computed_float_table_line`).
            PageItem::Table {
                para_index,
                control_index,
            } if paragraphs.get(*para_index).is_some_and(|para| {
                para.controls
                    .iter()
                    .position(|control| matches!(control, Control::Table(_)))
                    == Some(*control_index)
            }) =>
            {
                Some(para_index)
            }
            _ => None,
        };
        if let Some(origin) = first_line_owner
            .and_then(|owner| float_pushed_line_spacings.get(owner))
            .and_then(|line| line.origin)
        {
            y_offset = col_area.y + origin;
        }
        let mut applied_tac_segment = false;
        match item {
            PageItem::FullParagraph { para_index } => {
                if let Some(plan) = inline_flow_plans.get(para_index) {
                    let para = &paragraphs[*para_index];
                    self.apply_paragraph_numbering(
                        composed.get(*para_index),
                        para,
                        styles,
                        outline_numbering_id,
                    );
                    para_start_y.insert(*para_index, col_area.y + plan.start);
                    self.layout_inline_flow_plan(
                        tree,
                        col_node,
                        para,
                        styles,
                        col_area,
                        page_content.section_index,
                        *para_index,
                        bin_data_content,
                        measured_tables,
                        plan,
                    );
                    if plan.stored_empty_host {
                        self.stored_textless_host_end
                            .set(Some((*para_index, col_area.y + plan.end)));
                    }
                    return (col_area.y + plan.end, false);
                }
                let deferred_empty_float_text_anchor_y =
                    para_index.checked_sub(1).and_then(|host_index| {
                        // 저장 모양이 같아도 분할 종료 뒤 본문은 현재 조각의 흐름을 잇는다.
                        // 조판이 이 본문을 통째 표 바로 앞으로 실제 재배열한 경우에만
                        // 그때의 빈 호스트 원점을 사용한다. 계산 줄이라는 이유만으로
                        // 이전 쪽의 앵커로 되감으면 마지막 표 조각과 본문이 겹친다.
                        let deferred_here = page_content.column_contents.iter().any(|column| {
                            column.items.windows(2).any(|pair| {
                                matches!(pair,
                                    [PageItem::FullParagraph { para_index: text },
                                     PageItem::Table { para_index: host, .. }]
                                        if text == para_index && *host == host_index)
                            })
                        });
                        if !deferred_here {
                            return None;
                        }
                        let host = paragraphs.get(host_index)?;
                        let following = paragraphs.get(*para_index)?;
                        let Control::Table(table) = host.controls.first()? else {
                            return None;
                        };
                        empty_offset_float_deferred_text_ladder_hu(host, table, following).map(
                            |(vertical_pos, line_advance)| {
                                col_area.y
                                    + hwpunit_to_px(
                                        vertical_pos.saturating_add(line_advance),
                                        self.dpi,
                                    )
                            },
                        )
                    });
                if let Some(anchor_y) = deferred_empty_float_text_anchor_y {
                    // 양수 offset 빈 host 표는 본문을 표 아래로 밀어내지 않는다. 표의
                    // 저장 anchor부터 다음 계산 본문을 재개해 표 위 gap을 먼저 채운다.
                    y_offset = anchor_y;
                }
                // 조판에서 흡수한 빈 문단은 확정된 흐름 원점에 편집용 부호만 남긴다.
                if self.hidden_empty_paras.borrow().contains(para_index) {
                    if let Some(comp) = composed.get(*para_index) {
                        if let Some(para) = paragraphs.get(*para_index) {
                            para_start_y.insert(*para_index, y_offset);
                            self.layout_hidden_paragraph_marker(
                                tree,
                                col_node,
                                para,
                                &para.text,
                                comp,
                                styles,
                                col_area,
                                y_offset,
                                page_content.section_index,
                                *para_index,
                            );
                        }
                    }
                    return (y_offset, false);
                }
                if let Some(para) = paragraphs.get(*para_index) {
                    // 저장 줄 없는 빈 글앞/글뒤 표 host 는 typeset(decoration_host)이
                    // `앞간격 + em 줄 + 뒤간격` 으로 계상한다. 공백 글자가 있어도 그리지 않고
                    // 같은 메트릭으로 전진한다 — 표는 뒤 Shape 항목이 그린다.
                    if crate::renderer::para_is_unstored_empty_overlay_table_host(para) {
                        let style_id = composed
                            .get(*para_index)
                            .map(|c| c.para_style_id as usize)
                            .unwrap_or(para.para_shape_id as usize);
                        let para_style = styles.para_styles.get(style_id);
                        let metrics = crate::renderer::unstored_overlay_table_host_line_metrics(
                            para, styles, para_style,
                        );
                        if let Some((lh, ls, _)) = metrics {
                            // 앞 Shape 항목이 기록한 시작점은 앞 문단 자리차지 표의 배제
                            // 구간을 건너뛰기 전 값이다 — 이 줄이 실제로 놓이는 y 로 덮는다.
                            para_start_y.insert(*para_index, y_offset);
                            let (sb, sa) = para_style
                                .map(|st| (st.spacing_before, st.spacing_after))
                                .unwrap_or((0.0, 0.0));
                            return (y_offset + sb.max(0.0) + lh + ls + sa.max(0.0), false);
                        }
                    }
                    if let Some(shape_host) = textless_shape_host::classify(
                        page_content,
                        paragraphs,
                        styles,
                        self.dpi,
                        *para_index,
                        !self.profile.get().session_edited(),
                    ) {
                        // 빈 non-TAC 그림/도형 host 문단은 바로 뒤 Shape PageItem 이 실제
                        // 개체를 렌더한다. 여기서 layout_paragraph 를 태우면 보이지 않는
                        // 빈 줄이 저장 vpos 기준으로 페이지 밖에 기록되어 overflow 오탐이 난다.
                        para_start_y.entry(*para_index).or_insert(y_offset);
                        if shape_host.separate_inline_object {
                            // 별도 Shape 항목도 TAC의 줄 기준선은 일반 줄 배치가 정한다.
                            // 저장 사다리의 전진량과 개체의 기준선 정렬은 다른 계약이다.
                            // 좌표 등록은 공통 문단 배치를 소비하고, 뒤 흐름은 아래의
                            // 저장 전진량을 한 번만 소비한다.
                            self.layout_paragraph(
                                tree,
                                col_node,
                                para,
                                composed.get(*para_index),
                                styles,
                                col_area,
                                y_offset,
                                page_content.section_index,
                                *para_index,
                                Some(bin_data_content),
                                ctx.wrap_anchors.get(para_index),
                            );
                        }
                        // 저장 사다리가 그 문서의 진실이다 — 한글이 이 앵커 줄을 예약했는지
                        // 다음 문단 vpos 델타로 먼저 묻고, 판별 불가일 때만 vert_rel_to
                        // 휴리스틱(글앞 도장류 예약·BehindText 비예약)으로 물러난다.
                        // overlay(글앞/글뒤) 호스트가 원 대상이었고, [#5809] Square 등
                        // 흐름 상호작용 wrap 호스트도 사다리에 묻는다 — 156518601 p1:
                        // 빈 Square host 문단의 줄(29.9px)을 안 주면 typeset(사다리
                        // 스냅으로 예약)과 desync 로 본문 전체가 22.6px 위로 밀린다.
                        // 종전 반증(issue_2069 OLE enter/backspace: 편집 후 stale
                        // 사다리가 계약을 뒤집음)은 사다리 질의 함수의 합성 태그
                        // 가드(TAG_IMPLEMENTATION_PROPERTY 배제)가 차단한다 — 편집이
                        // 만든 reflow lineseg 는 저장 증거로 쓰지 않는다.
                        // 개체는 Shape 항목이 이미 소유한다. TAC 표시로 별도 출력
                        // 소유를 부정하지 않고 host 줄의 저장 전진을 확인한다.
                        let ladder_verdict = shape_host.ladder_advance;
                        // [#5929] 사다리가 **아예 없는** 문서(합성 lineseg 뿐인 기계
                        // 생성본)에서는 위 증언 경로가 통째로 침묵한다. 그때는 조판을
                        // 따라야 한다 — typeset 은 이 빈 어울림 host 문단에 제 줄을
                        // 그대로 계상한다(`dump-pages`: pi=8 h=54.1). 페인트만 0 으로
                        // 두면 뒤따르는 자리차지 표가 그 한 줄만큼 위로 올라와 그림과
                        // 겹친다(사용자 보고: 표가 이미지와 겹침).
                        //
                        // 게이트를 저장 증거 부재로 좁힌다 — 사다리가 있는 문서는
                        // #5809 의 증언 경로가 그대로 답한다(issue_2069 편집 반례 포함).
                        let no_stored_ladder_square_host = ladder_verdict.is_none()
                            && crate::renderer::para_has_no_stored_line_segs(para)
                            && para.controls.iter().any(|c| {
                                let cm = match c {
                                    Control::Picture(pic) => &pic.common,
                                    Control::Shape(shape) => shape.common(),
                                    _ => return false,
                                };
                                !cm.treat_as_char
                                    && matches!(
                                        cm.text_wrap,
                                        TextWrap::Square | TextWrap::Tight | TextWrap::Through
                                    )
                                    && matches!(cm.vert_rel_to, VertRelTo::Para)
                            });
                        // [#7905] 글 뒤로(BehindText) 그림 host 도 저장 증거가 없으면 같은 길을
                        // 간다 — typeset 은 그 줄을 계상하는데(`dump-pages`: pi=0 h=17.3) 페인트만
                        // 0 으로 두면 본문 전체가 한 줄 위로 올라온다(법제처 HWPX 첫 문단: QR 그림).
                        // 그림 항목이 흐름 커서를 되돌리지 않는 짝 규칙은 `layout_shape_item`.
                        let no_stored_ladder_behind_text_picture_host = ladder_verdict.is_none()
                            && para.controls.iter().any(|c| {
                                matches!(c, Control::Picture(pic)
                                if textless_synthesized_host_keeps_line_for_behind_text_picture(
                                    para, pic,
                                ))
                            });
                        let advance_line = ladder_verdict.unwrap_or_else(|| {
                            no_stored_ladder_square_host
                                || no_stored_ladder_behind_text_picture_host
                                || textless_infront_para_host_requires_line_advance(para)
                        });
                        if advance_line {
                            // [#5809] 사다리가 예약을 증언한 케이스는 저장 델타
                            // (다음 문단 vpos − 호스트 vpos = sb+lh+ls 전량)가 정확한
                            // 전진량이다 — lh+ls 만 주면 문단 앞 간격(sb)이 유실된다.
                            let ladder_delta_px = (ladder_verdict == Some(true))
                                .then(|| {
                                    let cur = paragraphs.get(*para_index)?;
                                    let next = paragraphs.get(*para_index + 1)?;
                                    // [#6524] 사다리 질의와 **같은 술어**를 써야 한다.
                                    // 여기만 `[seg]` 로 두면 좌·우 조각 문단이 저장 델타를
                                    // 못 받고 `paragraph_line_advance_px` 로 물러나는데,
                                    // 그 폴백은 조각 둘을 **두 줄**로 세어 24.00pt 를 더
                                    // 전진시킨다(30098 pi=36: 24.00 대신 48.00).
                                    let seg = stored_single_visual_line(cur)?;
                                    let delta =
                                        next.line_segs.first()?.vertical_pos - seg.vertical_pos;
                                    // [#8481] 저장 델타는 이 줄 위끝 → 다음 문단 첫 줄 위끝이라
                                    // 다음 문단의 앞 간격을 품고 이 문단의 앞 간격은 품지 않는다.
                                    // 흐름 커서는 문단 상단(앞 간격 전)이고 다음 문단은 제 앞
                                    // 간격을 스스로 더하므로, 두 간격이 다르면 그 차를 보정한다
                                    // (1490000-201900079 43쪽 pi=403: 앞 간격 200, 뒤 「제1절」
                                    // 문단 앞 간격 0 — 저장 7904 → 9630 = 1150 + 576).
                                    let spacing_before = |paragraph: &Paragraph| {
                                        styles
                                            .para_styles
                                            .get(paragraph.para_shape_id as usize)
                                            .map_or(0.0, |style| style.spacing_before.max(0.0))
                                    };
                                    let own_before = if y_offset > col_area.y + 0.5 {
                                        spacing_before(cur)
                                    } else {
                                        0.0
                                    };
                                    let px = hwpunit_to_px(delta, self.dpi) + own_before
                                        - spacing_before(next);
                                    (delta > 0 && px > 0.0).then_some(px)
                                })
                                .flatten();
                            let advance = ladder_delta_px.unwrap_or_else(|| {
                                let lines = paragraph_line_advance_px(
                                    para,
                                    composed.get(*para_index),
                                    self.dpi,
                                );
                                if crate::renderer::para_has_no_stored_line_segs(para) {
                                    // [#5929] 사다리가 없으면 조판이 기준이다 — typeset 은
                                    // 이 문단을 `sb + lines + sa` 로 계상한다(형제 빈 문단과
                                    // 같은 54.1px). 줄 부분만 주면 문단 앞뒤 간격(20px)이
                                    // 유실돼 표가 그만큼 위로 올라온다.
                                    let style_id = composed
                                        .get(*para_index)
                                        .map(|c| c.para_style_id as usize)
                                        .unwrap_or(para.para_shape_id as usize);
                                    let (sb, sa) = styles
                                        .para_styles
                                        .get(style_id)
                                        .map(|st| (st.spacing_before, st.spacing_after))
                                        .unwrap_or((0.0, 0.0));
                                    // typeset 은 NO_LS 빈 host 문단의 줄을 composer
                                    // placeholder(400HU≈5.3px)가 아니라 저장 글자모양의
                                    // 완전한 em 줄박스로 계상한다(빈 문단 fallback 무조건
                                    // 적용, #3820). 페인트도 같은 메트릭을 써야 두 장부가
                                    // 일치한다 — placeholder 를 그대로 세면 뒤 문단 전체가
                                    // 그 차액만큼 위로 붙는다.
                                    let line_part =
                                        paragraph_layout::empty_no_lineseg_paragraph_metrics(
                                            para,
                                            styles,
                                            styles.para_styles.get(style_id),
                                            self.profile.get().hwp3_layout(),
                                            self.dpi,
                                        )
                                        .map(|(lh, ls, _)| lh + ls)
                                        .unwrap_or(lines);
                                    line_part + sb.max(0.0) + sa.max(0.0)
                                } else {
                                    lines
                                }
                            });
                            let end = y_offset + advance;
                            if ladder_delta_px.is_some() {
                                // 빈 글자 줄도 독립된 저장 예약을 갖는다. 그림 출력 뒤
                                // 줄 존재를 재추정하지 않도록 실제 수용 끝을 전달한다.
                                self.stored_textless_host_end.set(Some((*para_index, end)));
                            }
                            return (end, false);
                        }
                        // NO_LS 문서의 Square 등 흐름
                        // 상호작용 앵커 빈 문단은 한글이 완전한 em 줄박스를 예약한다
                        // (사용안내 pi1/pi6 실측 27.7px — PrvImage 줄 좌표 대조).
                        // 위 사다리 계약(Square ladder 뒤집힘 반증)은 저장 lineseg 가
                        // 있는 문단 얘기이므로 NO_LS 한정으로만 전진을 부여한다.
                        let para_no_ls = !para.line_segs.iter().any(|seg| {
                            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        });
                        if para_no_ls {
                            let para_style_id = composed
                                .get(*para_index)
                                .map(|c| c.para_style_id as usize)
                                .unwrap_or(para.para_shape_id as usize);
                            if let Some((lh, ls, _)) =
                                paragraph_layout::empty_no_lineseg_paragraph_metrics(
                                    para,
                                    styles,
                                    styles.para_styles.get(para_style_id),
                                    self.profile.get().hwp3_layout(),
                                    self.dpi,
                                )
                            {
                                return (y_offset + lh + ls, false);
                            }
                        }
                        return (y_offset, false);
                    }

                    let seg_width = effective_tac_segment_width_hu(
                        para,
                        px_to_hwpunit(col_area.width, self.dpi),
                    );
                    let has_block_table = para.controls.iter()
                        .any(|c| matches!(c, Control::Table(t) if (!t.common.treat_as_char
                                && !crate::renderer::height_measurer::decoration_table_beside_inline_row(t, seg_width, para, styles))
                            || (t.common.treat_as_char
                                && !crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(t, seg_width, para, Some(styles)))));
                    let has_block_table = has_block_table
                        && !square_band_host_text_in_paragraph_items(
                            paragraphs,
                            *para_index,
                            page_content,
                            paragraph_float_placements,
                        );
                    if has_block_table {
                        if para_is_empty_topbottom_table_anchor(para) {
                            // 빈 기본 표 host 문단은 별도 빈 줄로 소비하지 않는다.
                            // 표 PageItem 렌더 시 같은 y에 문단부호를 얹어 한컴처럼
                            // 첫 조판부호가 표와 겹쳐 보이게 한다.
                            para_start_y.entry(*para_index).or_insert(y_offset);
                            return (y_offset, false);
                        }

                        let comp = composed.get(*para_index);
                        let para_style_id = comp
                            .map(|c| c.para_style_id as usize)
                            .unwrap_or(para.para_shape_id as usize);
                        if let Some(para_style) = styles.para_styles.get(para_style_id) {
                            // 번호 카운터 전진 (후속 문단의 번호 연속성 유지)
                            // Bullet은 카운터를 사용하지 않으므로 제외
                            if para_style.head_type == HeadType::Outline
                                || para_style.head_type == HeadType::Number
                            {
                                let nid = resolve_numbering_id(
                                    para_style.head_type,
                                    para_style.numbering_id,
                                    outline_numbering_id,
                                );
                                if nid > 0 {
                                    self.numbering_state.borrow_mut().advance(
                                        nid,
                                        para_style.para_level,
                                        para.numbering_restart,
                                    );
                                }
                            }
                            if para_style.spacing_before > 0.0 {
                                y_offset += para_style.spacing_before;
                            }
                        }
                        // 어울림 표 호스트 문단의 텍스트는 layout_wrap_around_paras에서 처리
                        let is_wrap_host = para.controls.iter().any(|c| {
                            if let Control::Table(t) = c {
                                !t.common.treat_as_char
                                    && matches!(
                                        t.common.text_wrap,
                                        crate::model::shape::TextWrap::Square
                                    )
                            } else {
                                false
                            }
                        });
                        // 블록 표/도형 외에 실제 텍스트가 있는지 확인
                        // (예: [선][선][표][표]참고문헌 → 표 아래에 텍스트 렌더링 필요)
                        let has_real_text = !is_wrap_host
                            && para
                                .text
                                .chars()
                                .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace());
                        if has_real_text {
                            if let Some(comp) = comp {
                                // 컨트롤 전용 줄(runs가 모두 제어문자)을 건너뛰고 텍스트 줄부터 렌더링
                                let text_start_line = first_text_line(comp);
                                if let Some(start_line) = text_start_line {
                                    para_start_y.insert(*para_index, y_offset);
                                    y_offset = self.layout_partial_paragraph(
                                        tree,
                                        col_node,
                                        para,
                                        Some(comp),
                                        styles,
                                        styles.hwp3_variant
                                            && self.endnote_para_source_for(*para_index).is_none(),
                                        col_area,
                                        y_offset,
                                        start_line,
                                        comp.lines.len(),
                                        page_content.section_index,
                                        *para_index,
                                        Some(bin_data_content),
                                        ctx.wrap_anchors.get(para_index),
                                        None,
                                    );
                                }
                            }
                        }
                        return (y_offset, false);
                    }

                    let has_inline_tables = para.controls.iter()
                        .any(|c| matches!(c, Control::Table(t) if t.common.treat_as_char
                            && crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(t, seg_width, para, Some(styles))));

                    // [Task #565] 인라인 표 + 다른 인라인 컨트롤(수식/treat_as_char Picture/Shape)
                    // 이 같이 있는 문단은 layout_inline_table_paragraph 가 인라인 수식 등을
                    // 처리하지 않아 shape_layout fallback (col_area.x, para_y) 으로 9개 수식이
                    // 동일 좌표에 겹친다 (exam_science.hwp 12/15/18/19번). 일반
                    // layout_paragraph 로 보내 인라인 표 + 인라인 수식이 같은 line/x 체계
                    // (run_tacs / inline_x) 로 정상 배치되도록 한다.
                    let has_other_inline_ctrls = para.controls.iter().any(|c| match c {
                        Control::Equation(_) => true,
                        Control::Picture(p) => p.common.treat_as_char,
                        Control::Shape(s) => s.common().treat_as_char,
                        _ => false,
                    });

                    // 같은 UTF-16 위치로 접힌 표 전용 줄과 뒤 글줄은 composer의 줄 소속을
                    // 그대로 소비한다. 별도 inline painter는 문단 전체를 재분할하면서
                    // 앞 글줄의 양쪽 맞춤과 표 전용 줄의 높이를 놓친다.
                    let has_composed_tac_rows = composed.get(*para_index).is_some_and(|comp| {
                        crate::renderer::composer::composed_tac_line_assignment(para, comp)
                            .is_some()
                    });
                    if has_inline_tables && !has_other_inline_ctrls && !has_composed_tac_rows {
                        // 인라인 표 문단도 번호 카운터 전진 필요
                        let numbered_comp = self.apply_paragraph_numbering(
                            composed.get(*para_index),
                            para,
                            styles,
                            outline_numbering_id,
                        );
                        let final_comp = numbered_comp.as_ref().or(composed.get(*para_index));
                        para_start_y.insert(*para_index, y_offset);
                        let para_flow_start = y_offset;
                        // [#4610 · #4599 ④] 공백-전용 TAC 캐리어 문단의 페인트 변위 —
                        // 렌더 y 만 저장 vpos 로 되돌리고 흐름 전진량은 보존한다.
                        let paint_y = whitespace_tac_carrier_stored_paint_y(
                            self.profile.get().hwpx_stored_layout(),
                            para,
                            final_comp,
                            col_area.y,
                            y_offset,
                            self.dpi,
                        )
                        .unwrap_or(y_offset);
                        let inline_geometry = self.layout_inline_table_paragraph(
                            tree,
                            col_node,
                            para,
                            final_comp,
                            styles,
                            col_area,
                            paint_y,
                            page_content.section_index,
                            *para_index,
                            bin_data_content,
                            measured_tables,
                        );
                        let inline_geometry = if paint_y < para_flow_start {
                            inline_geometry.at_flow_origin(paint_y, para_flow_start)
                        } else {
                            inline_geometry
                        };
                        self.last_item_content_bottom
                            .set(inline_geometry.content_bottom);
                        self.last_item_flow_line_bottom
                            .set(inline_geometry.line_box_bottom);
                        y_offset = inline_geometry.flow_bottom;
                        // [#4532 기전 2호] 저장 lineseg 한 줄(표를 품는 거대 lh)을
                        // 재래핑이 여러 줄로 쪼개면 줄마다 lh 를 상속해 흐름이 배로
                        // 붊(사천시 21606965: 401.1px = 사다리 206.4 의 2배). 채택된
                        // 사다리-국소식(#4531, 1551a2ff7)과 같은 구성으로 표 뒤 흐름을
                        // 다음 문단 저장 vpos 델타에 맞춘다 — 저장 seg 가 자기
                        // 레이아웃과 일치하는 문서(HWP3 변환본 등)에서는 구성상
                        // 무동작이라, 상한 캡이 issue_1892 를 깨던 함정이 없다.
                        // 개입은 재래핑 서명(조판 2줄 이상)일 때만.
                        if self.profile.get().hwp5_stored_pagination_layout() {
                            if let [seg] = para.line_segs.as_slice() {
                                let target = (seg.line_height > 0)
                                    .then(|| paragraphs.get(*para_index + 1))
                                    .flatten()
                                    .and_then(|np| {
                                        let ns = np.line_segs.first()?;
                                        let delta = ns.vertical_pos - seg.vertical_pos;
                                        if delta <= 0
                                            || delta
                                                >= seg.line_height.saturating_mul(4).max(160_000)
                                        {
                                            return None;
                                        }
                                        let sb = |id: u16| {
                                            styles
                                                .para_styles
                                                .get(id as usize)
                                                .map(|ps| ps.spacing_before.max(0.0))
                                                .unwrap_or(0.0)
                                        };
                                        Some(
                                            para_flow_start
                                                + sb(para.para_shape_id)
                                                + hwpunit_to_px(delta, self.dpi)
                                                - sb(np.para_shape_id),
                                        )
                                    });
                                // 자기일관(저장 seg == 자기 레이아웃) 문서는 target
                                // 이 현재값과 같아 무동작 — 발산했을 때만 교정된다.
                                if let Some(t) = target {
                                    if (y_offset - t).abs() > 2.0 {
                                        y_offset = t;
                                    }
                                    // 실제 저장 사다리로 다음 문단 앞 원점을 정한 경우다.
                                    // 계산한 인라인 줄 끝만 소비한 경우와 구별한다.
                                    applied_tac_segment = true;
                                }
                            }
                        }
                        // 인라인 줄의 끝은 다음 문단의 위 간격을 포함하지 않는다.
                        // 저장 원점을 적용하지 않았다면 다음 항목이 자기 간격을 소비한다.
                    } else {
                        let comp = composed.get(*para_index);
                        let numbered_comp = self.apply_paragraph_numbering(
                            comp,
                            para,
                            styles,
                            outline_numbering_id,
                        );
                        let final_comp = numbered_comp.as_ref().or(comp);

                        para_start_y.insert(*para_index, y_offset);
                        // [#4610 · #4599 ④] 공백-전용 TAC 캐리어 문단은 렌더 y 만 저장 vpos 로
                        // 되돌리고(paint 변위) 흐름 전진량은 변위 전과 동일하게 보존한다
                        // — 후속 문단(야간방호일지 pi5~7, PDF 실측 정합)은 움직이지 않는다.
                        let paint_y = whitespace_tac_carrier_stored_paint_y(
                            self.profile.get().hwpx_stored_layout(),
                            para,
                            final_comp,
                            col_area.y,
                            y_offset,
                            self.dpi,
                        )
                        .unwrap_or(y_offset);
                        let flow_end = self.layout_partial_paragraph_with_spacing_before(
                            tree,
                            col_node,
                            para,
                            final_comp,
                            styles,
                            styles.hwp3_variant
                                && self.endnote_para_source_for(*para_index).is_none(),
                            col_area,
                            paint_y,
                            paragraph_layout::ParagraphLineRange::Whole,
                            page_content.section_index,
                            *para_index,
                            Some(bin_data_content),
                            ctx.wrap_anchors.get(para_index),
                            // 분할 자리차지 표 조각 뒤 문단은 typeset 이 확정한 앞 간격을 쓴다.
                            ctx.float_pushed_line_spacings
                                .get(para_index)
                                .map(|line| line.spacing_before)
                                .or_else(|| {
                                    ctx.stored_column_top_spacings
                                        .get(para_index)
                                        .map(|frame| frame.before)
                                }),
                            ctx.computed_paragraphs.get(para_index),
                            false,
                        );
                        y_offset = if paint_y < y_offset {
                            y_offset + (flow_end - paint_y).max(0.0)
                        } else {
                            flow_end
                        };
                    }
                    // TAC Shape 높이 보정: 문단에 TAC Shape(개체묶기 등)가 있으면
                    // Shape 높이가 문단 텍스트 높이보다 클 수 있으므로 y_offset을 보정.
                    // LINE_SEG lh가 Shape+캡션+간격을 모두 포함하므로 max(Shape.height, lh)를 사용.
                    // 보정 시 원래 문단 간격(spacing_after)도 유지한다.
                    {
                        let has_tac_shape = para
                            .controls
                            .iter()
                            .any(|c| matches!(c, Control::Shape(s) if s.common().treat_as_char));
                        if has_tac_shape {
                            // LINE_SEG lh = 이미지+캡션+간격 전체 높이
                            let seg_lh: f64 = para
                                .line_segs
                                .iter()
                                .map(|seg| hwpunit_to_px(seg.line_height, self.dpi))
                                .fold(0.0f64, f64::max);
                            let shape_max_h: f64 = para
                                .controls
                                .iter()
                                .filter_map(|c| match c {
                                    Control::Shape(s) if s.common().treat_as_char => {
                                        Some(hwpunit_to_px(s.common().height as i32, self.dpi))
                                    }
                                    _ => None,
                                })
                                .fold(0.0f64, f64::max);
                            let effective_h = seg_lh.max(shape_max_h);
                            if effective_h > 0.0 {
                                let para_start = *para_start_y.get(para_index).unwrap_or(&y_offset);
                                // [#6551] `para_start` 는 **문단 앞 간격(sb) 이전** 위치다.
                                // 개체는 sb 아래에서 시작하므로 그만큼 더해야 한다. 종전에는
                                // 이를 버리고 `para_start + lh` 로 덮어써, 이 블록이
                                // `layout_paragraph` 가 이미 적용한 sb 를 되돌렸다
                                // (113424 7쪽 pi=73: 렌더 전진량 43.5에 sb 13.3이 빠져
                                // 다음 제목이 글상자 안으로 올라왔다).
                                let (sb, sa) = styles
                                    .para_styles
                                    .get(para.para_shape_id as usize)
                                    .map(|s| (s.spacing_before, s.spacing_after))
                                    .unwrap_or((0.0, 0.0));
                                // 저장 첫 줄이 앞 간격을 입증해 typeset이 보존한
                                // 프레임은 단 상단에서도 같은 값을 소비한다. 프레임이
                                // 없으면 기존 단 상단 간격 제거 계약을 유지한다.
                                let sb_applied = if para_start > col_area.y + 0.5 {
                                    sb.max(0.0)
                                } else {
                                    ctx.stored_column_top_spacings
                                        .get(para_index)
                                        .map_or(0.0, |frame| frame.before)
                                };
                                let shape_bottom = para_start + sb_applied + effective_h;
                                {
                                    // [#6665, #7406] 저장 줄 뒤의 다음 vpos가
                                    // lh + ls 전진을 증명할 때만 도형 높이 바닥값에도
                                    // 꼬리 ls를 복원한다. HWPX OLE 차트의 캡션 다음
                                    // 본문도 이 경로를 사용한다. 입증하지 못한 줄의
                                    // 바닥값 판정에는 ls를 넣지 않아 순수 개체 줄의
                                    // 기존 소유권은 유지한다.
                                    // 프레임 높이와 줄 높이의 대소 관계는 꼬리 간격의
                                    // 유효성을 결정하지 않는다. 순수 개체 줄도 다음
                                    // 저장 문단 시작이 lh + ls를 입증하면 그 간격을
                                    // 보존한다. 입증하지 않는 줄은 기존 높이만 복원한다.
                                    let profile = self.profile.get();
                                    let stored_shape_line = (profile.hwpx_stored_layout()
                                        || ((profile.hwp5_stored_pagination_layout()
                                            || profile.hwp3_layout())
                                            && !profile.hwp3_native_layout()))
                                        && para.text.chars().all(|c| {
                                            c.is_whitespace() || c <= '\u{001F}' || c == '\u{FFFC}'
                                        });
                                    let trailing_ls = match para.line_segs.as_slice() {
                                        [seg]
                                            if stored_shape_line
                                                && seg.line_height > 0
                                                && seg.line_spacing > 0
                                                && paragraphs
                                                    .get(*para_index + 1)
                                                    .and_then(|next| next.line_segs.first())
                                                    .is_some_and(|next| {
                                                        // [#8149] 사다리 경계는 `줄 + 줄간격 + 이
                                                        // 문단 아래 간격 + 다음 문단 위 간격` 이다.
                                                        // 문단 간격이 있어도 줄간격 전진은 같다
                                                        // (한글문서파일형식 21쪽 pi=140: 18340 + 15255
                                                        // + 628 + 700 + 500 = 35423).
                                                        let line_advance =
                                                            i64::from(seg.line_height)
                                                                + i64::from(seg.line_spacing);
                                                        let gap = i64::from(next.vertical_pos)
                                                            - i64::from(seg.vertical_pos);
                                                        let next_before = paragraphs
                                                            .get(*para_index + 1)
                                                            .and_then(|next_para| {
                                                                styles.para_styles.get(
                                                                    next_para.para_shape_id
                                                                        as usize,
                                                                )
                                                            })
                                                            .map_or(0, |style| {
                                                                i64::from(px_to_hwpunit(
                                                                    style.spacing_before.max(0.0),
                                                                    self.dpi,
                                                                ))
                                                            });
                                                        let own_after = i64::from(px_to_hwpunit(
                                                            sa.max(0.0),
                                                            self.dpi,
                                                        ));
                                                        gap == line_advance
                                                            || (gap
                                                                - (line_advance
                                                                    + own_after
                                                                    + next_before))
                                                                .abs()
                                                                <= 2
                                                    }) =>
                                        {
                                            hwpunit_to_px(seg.line_spacing, self.dpi)
                                        }
                                        _ => 0.0,
                                    };
                                    // 접힌 도형 전용 줄의 루프 진행은 꼬리 ls 뿐이다.
                                    // ls 가 lh 보다 크면 그 진행이 `shape_bottom` 을 넘어
                                    // 바닥값이 lh 를 잃는다. 입증된 꼬리 ls 를 포함한
                                    // 끝과 비교한다(#10865: lh 1000 · ls 1500 직선 줄).
                                    if shape_bottom + trailing_ls > y_offset {
                                        y_offset = shape_bottom + trailing_ls + sa;
                                    }
                                }
                            }
                        }
                    }
                    // 각주 위첨자: footnote_positions가 있으면 인라인으로 이미 처리됨
                    let has_inline_fn = composed
                        .get(*para_index)
                        .map(|c| !c.footnote_positions.is_empty())
                        .unwrap_or(false);
                    if !has_inline_fn {
                        self.add_footnote_superscripts(tree, col_node, para, styles);
                    }
                }
            }
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => {
                if let Some(plan) = inline_flow_plans.get(para_index).filter(|plan| {
                    plan.stored_float_host
                        && *start_line == 0
                        && plan
                            .text_rows
                            .as_ref()
                            .is_some_and(|rows| rows.len() == *end_line)
                }) {
                    let para = &paragraphs[*para_index];
                    self.apply_paragraph_numbering(
                        composed.get(*para_index),
                        para,
                        styles,
                        outline_numbering_id,
                    );
                    para_start_y.insert(*para_index, col_area.y + plan.start);
                    self.layout_inline_flow_plan(
                        tree,
                        col_node,
                        para,
                        styles,
                        col_area,
                        page_content.section_index,
                        *para_index,
                        bin_data_content,
                        measured_tables,
                        plan,
                    );
                    return (col_area.y + plan.end, false);
                }
                if let Some(para) = paragraphs.get(*para_index) {
                    // Task #318: wrap=Square 표 호스트 문단의 텍스트는
                    // layout_wrap_around_paras (자가 wrap 경로) 가 처리한다. PartialParagraph
                    // 측에서 같은 paragraph 를 layout_partial_paragraph 로 다시 호출하면
                    // 호스트 텍스트 + 인라인 수식이 중복 emit 됨 (#301 회귀).
                    // FullParagraph 경로 (`is_wrap_host` 가드, layout.rs:1639) 와 동일한 처리.
                    let is_wrap_host = para.controls.iter().any(|c| {
                        if let Control::Table(t) = c {
                            !t.common.treat_as_char
                                && matches!(
                                    t.common.text_wrap,
                                    crate::model::shape::TextWrap::Square
                                )
                        } else {
                            false
                        }
                    });
                    let explicit_stored_fragment =
                        explicitly_split_stored_square_host(para, *start_line, *end_line);
                    // 저장 줄이 없고 표 옆에 글자 띠가 없는 host(표가 단 폭을 채움)는
                    // 글자가 표 아래로 흐른다 — typeset 이 post-text 로 소유시킨 이 줄을
                    // 일반 경로로 그린다. 띠가 있으면 표 경로가 띠에 그린다.
                    let host_text_follows_table = is_wrap_host
                        && crate::renderer::no_lineseg_host_text_flows_below_square_table(
                            para,
                            px_to_hwpunit(col_area.width, self.dpi),
                        );
                    let host_text_follows_coanchored_square = para.controls.last().is_some_and(|control| {
                        matches!(control, Control::Table(table) if crate::renderer::float_placement::stored_coanchored_square_suffix(para, table))
                    });
                    if is_wrap_host
                        && !explicit_stored_fragment
                        && !host_text_follows_table
                        && !host_text_follows_coanchored_square
                        && !square_band_host_text_in_paragraph_items(
                            paragraphs,
                            *para_index,
                            page_content,
                            paragraph_float_placements,
                        )
                    {
                        return (y_offset, false);
                    }

                    let accepted_composition = ctx.host_compositions.get(para_index);
                    let source_comp = accepted_composition
                        .map(std::sync::Arc::as_ref)
                        .or_else(|| composed.get(*para_index));
                    // TAC 블록 표 문단의 post-text PP: 텍스트가 공백만이면 건너뜀
                    // (Table PageItem에서 이미 y_offset이 결정됨)
                    if prev_tac_seg_applied {
                        let seg_width = effective_tac_segment_width_hu(
                            para,
                            px_to_hwpunit(col_area.width, self.dpi),
                        );
                        let is_tac_block = |c: &Control| {
                            matches!(c, Control::Table(t) if t.common.treat_as_char
                                && !crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(
                                    t, seg_width, para, Some(styles)))
                        };
                        let has_tac_block = para.controls.iter().any(is_tac_block);
                        // [#9517] 이 조각의 줄이 모두 이 문단의 첫 블록 표 줄보다 앞이면 표 앞
                        // prefix 줄이다(쪽 나눔이 `owned_tac_prefix_rows` 로 높이를 예약해 내보냄).
                        // 직전 항목이 다른 문단의 TAC 였다는 이유로 그 줄의 전진을 버리지 않는다.
                        let pre_table_prefix = para
                            .controls
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| is_tac_block(c))
                            .filter_map(|(ci, _)| control_line_seg_index(para, ci))
                            .min()
                            .is_some_and(|first_table_line| *end_line <= first_table_line);
                        if has_tac_block && !pre_table_prefix {
                            let pp_text_only_ws = if let Some(comp) = source_comp {
                                // 쪽 나눔이 정한 줄 범위가 현재 조합 줄 수보다 길 수 있다. 남은 줄만 본다.
                                let end = (*end_line).min(comp.lines.len());
                                let start = (*start_line).min(end);
                                comp.lines[start..end].iter().all(|line| {
                                    line.runs.iter().all(|r| {
                                        r.text.chars().all(|c| {
                                            c.is_whitespace() || c <= '\u{001F}' || c == '\u{FFFC}'
                                        })
                                    })
                                })
                            } else {
                                false
                            };
                            // 가시 글자가 없어도 표와 다른 저장 줄은 자기 높이·간격을 소유한다.
                            // 실제 TAC 소유 줄의 끝 뒤에서 시작하는 원본 꼬리는 표 밴드의 사본이 아니다.
                            let independent_stored_tail = stored_tac_frame::independent_stored_tail(
                                para,
                                *start_line,
                                *end_line,
                            );
                            // 저장 줄이 없는 host도 프레임이 표와 꼬리 기준 문자를
                            // 서로 다른 물리 줄에 배정했으면 그 줄의 전진을 보존한다.
                            // 같은 가시 char_start를 가진다는 이유로 표 줄과 합치지 않는다.
                            let independent_composed_tail = accepted_composition.is_some_and(|comp| {
                                comp.lines.get(*start_line..*end_line)
                                    .is_some_and(|lines| !lines.is_empty() && lines.iter().all(|line| line.line_height > 0))
                                    && comp.control_line_indices(para).is_some_and(|owners| {
                                        para.controls.iter().enumerate().all(|(ci, control)| {
                                            !matches!(control, Control::Table(table) if table.common.treat_as_char)
                                                || (comp.frame_owns_inline_table(ci)
                                                    && owners.get(ci).is_some_and(|owner| *owner < *start_line))
                                        })
                                    })
                            });
                            if pp_text_only_ws
                                && !independent_stored_tail
                                && !independent_composed_tail
                            {
                                // 같은 개체 줄의 공백 캐리어는 이미 소비한 표 높이를 더하지 않는다.
                                return (y_offset, true);
                            }
                        }
                    }
                    // 번호 카운터는 첫 조각에서만 전진한다. 글머리는 카운터가 없으므로
                    // 이어지는 조각에도 같은 마커 폭을 전달해 본문 내어쓰기를 유지한다.
                    // 마커를 실제로 그리는지는 start_line을 받은 배치 경로가 결정한다.
                    let continuation_bullet = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .is_some_and(|style| style.head_type == HeadType::Bullet);
                    let comp = if *start_line == 0 || continuation_bullet {
                        let numbered = self.apply_paragraph_numbering(
                            source_comp,
                            para,
                            styles,
                            outline_numbering_id,
                        );
                        // numbered가 있으면 composed 업데이트는 불가하므로
                        // layout_partial_paragraph에 직접 전달
                        numbered.or_else(|| source_comp.cloned())
                    } else {
                        source_comp.cloned()
                    };
                    // [Issue #677] 같은 paragraph 의 TAC 표를 선행한 PP 는 y_offset 이
                    // 이미 표 바닥까지 누적된 상태로 진입한다. 그러나 HWP IR 는 line 1 의
                    // lh 에 표 높이를 인코딩 (table 가 line 1 안의 인라인 객체) 하므로
                    // PP 의 y 를 LineSeg.vpos 정합 위치로 리셋하지 않으면 표 높이만큼
                    // 이중 누적 (LAYOUT_OVERFLOW). 조건 가드 3개로 좁게 발동:
                    //   1) start_line > 0 (문단 첫 PP 미적용)
                    //   2) para 가 TAC 표 보유 (treat_as_char=true)
                    //   3) para_start_y 등록 (Table item 선행 처리됨 → 같은 column)
                    let pp_y_in = if *start_line > 0
                        && para
                            .controls
                            .iter()
                            .any(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                        && para_start_y.contains_key(para_index)
                    {
                        if let (Some(seg), Some(seg0), Some(para_top)) = (
                            para.line_segs.get(*start_line),
                            para.line_segs.first(),
                            para_start_y.get(para_index).copied(),
                        ) {
                            // [#5700] 되감긴 꼬리(저장 vpos 가 첫 줄보다 작음 — 한글이
                            // 표 뒤에서 쪽을 끊은 흔적)에는 이 리셋을 적용하지 않는다.
                            // 델타가 음수라 PP 가 문단 시작 위(쪽 상단·심하면 쪽 밖
                            // 음수 y)로 튀어 그리기 순서가 역전된다(해양경찰청 p139:
                            // pi759 꼬리 y 1004.9→100.1 로 리셋되어 앞 문단 위에
                            // 그려짐 · 문화예술산업 p327: y −421). 순차 흐름(표 바닥)
                            // 을 유지한다 — #677 의 이중 누적 방지는 정방향 델타
                            // 케이스에만 해당한다.
                            if seg.vertical_pos >= seg0.vertical_pos {
                                // 표 다음 줄은 이미 측정·배치한 표의 흐름 끝을 기준으로
                                // 저장 줄 사이의 간격만 이어받는다. 문단 시작에서 저장
                                // vpos를 다시 적용하면 내용에 따라 커진 표 안으로 되감긴다.
                                // 표와 같은 줄의 텍스트는 #677의 저장 앵커를 유지한다.
                                let preceding_table_line = prev_tac_seg_applied
                                    .then(|| {
                                        para.controls.iter().enumerate().find_map(|(ci, c)| {
                                            if !matches!(c, Control::Table(t) if t.common.treat_as_char)
                                            {
                                                return None;
                                            }
                                            let line = control_line_seg_index(para, ci)?;
                                            (line + 1 == *start_line)
                                                .then(|| para.line_segs.get(line))
                                                .flatten()
                                        })
                                    })
                                    .flatten();
                                if let Some(host) = preceding_table_line {
                                    let stored_end = i64::from(host.vertical_pos)
                                        + i64::from(host.line_height)
                                        + i64::from(host.line_spacing);
                                    let gap = i64::from(seg.vertical_pos) - stored_end;
                                    y_offset + gap as f64 * self.dpi / 7200.0
                                } else {
                                    para_top
                                        + hwpunit_to_px(
                                            seg.vertical_pos - seg0.vertical_pos,
                                            self.dpi,
                                        )
                                }
                            } else {
                                y_offset
                            }
                        } else {
                            y_offset
                        }
                    } else {
                        y_offset
                    };
                    // 문단 첫 부분을 먼저 그린 경우 뒤 개체의 문단 기준점은
                    // 그 글줄의 원점이다. 소비한 줄 끝으로 앵커를 새로 만들지 않는다.
                    if *start_line == 0 {
                        para_start_y.entry(*para_index).or_insert(pp_y_in);
                    }
                    // [#7330] 같은 문단의 자리차지 표가 민 첫 글줄은 typeset 이 확정한 남은
                    // 앞 간격(문단 상단에서 잰 앞 간격 중 표 점유 끝 위에 남는 몫)만 소비한다.
                    let float_pushed_spacing_before = (*start_line == 0)
                        .then(|| {
                            ctx.float_pushed_line_spacings
                                .get(para_index)
                                .map(|line| line.spacing_before)
                                .or_else(|| {
                                    ctx.stored_column_top_spacings
                                        .get(para_index)
                                        .map(|frame| frame.before)
                                })
                        })
                        .flatten();
                    // [#9698] 저장 되감김으로 넘긴 통째 표 아래의 호스트 꼬리 줄도 같은 계약이다.
                    // typeset 이 표 바깥 아래 여백을 확정 앞 간격으로 넘긴다. 문단 중간 줄이라
                    // 문단 앞 간격 자리가 없으므로 그 줄의 시작 위치에 더한다.
                    let tail_push = (*start_line > 0
                        && page_content.column_contents.iter().any(|cc| {
                            cc.items.iter().any(|it| {
                                matches!(it, PageItem::Table { para_index: pi, .. }
                                    | PageItem::PartialTable {
                                        para_index: pi,
                                        is_continuation: true,
                                        ..
                                    }
                                    if *pi == *para_index)
                            })
                        }))
                    .then(|| ctx.float_pushed_line_spacings.get(para_index))
                    .flatten()
                    .map_or(0.0, |line| line.spacing_before.max(0.0));
                    let pp_y_in = pp_y_in + tail_push;
                    // 표 아래로 밀린 호스트 글줄(typeset 이 넘긴 표의 확정 원점을 남긴 경우)은 그
                    // 표 바깥 상자 아래에서 시작한다. 표 항목이 흐름을 전진시키지 않아도 글줄이
                    // 표 위에 겹치지 않게 같은 확정 결과를 하한으로 쓴다(07612 59쪽 문단 318).
                    let pp_y_in = page_content
                        .column_contents
                        .iter()
                        .flat_map(|cc| cc.items.iter())
                        .find_map(|it| match it {
                            PageItem::Table {
                                para_index: pi,
                                control_index,
                            } if *pi == *para_index => ctx
                                .paragraph_float_placements
                                .get(&(*para_index, *control_index))
                                .filter(|placement| {
                                    placement.flow
                                        == super::float_placement::ParagraphFloatFlow::NextLine
                                })
                                .zip(ctx.float_pushed_line_spacings.get(para_index))
                                .map(|(placement, pushed)| {
                                    col_area.y + placement.occupied_bottom
                                        - pushed.spacing_before.max(0.0)
                                        + if *start_line > 0 {
                                            pushed.spacing_before.max(0.0)
                                        } else {
                                            0.0
                                        }
                                }),
                            _ => None,
                        })
                        .map_or(pp_y_in, |floor| pp_y_in.max(floor));
                    let fragment_start = col_node.children.len();
                    let pp_y_out = self.layout_partial_paragraph_with_spacing_before(
                        tree,
                        col_node,
                        para,
                        comp.as_ref(),
                        styles,
                        styles.hwp3_variant && self.endnote_para_source_for(*para_index).is_none(),
                        col_area,
                        pp_y_in,
                        paragraph_layout::ParagraphLineRange::Partial {
                            start: *start_line,
                            end: *end_line,
                        },
                        page_content.section_index,
                        *para_index,
                        Some(bin_data_content),
                        ctx.wrap_anchors.get(para_index),
                        float_pushed_spacing_before,
                        ctx.computed_paragraphs.get(para_index),
                        accepted_composition.is_some(),
                    );
                    finish_partial_paragraph_pictures(
                        col_node,
                        fragment_start,
                        para,
                        page_content.section_index,
                        *para_index,
                    );
                    // The last text fragment need not end the paragraph: another
                    // object can follow it, or the table can extend below its text.
                    // Remove the text's after-spacing before merging occupied flow;
                    // the existing last-item owner adds it once after every item.
                    let deferred_spacing = comp
                        .as_ref()
                        .filter(|c| *end_line >= c.lines.len())
                        .and_then(|_| ctx.tac_text_tail_spacing_after(*para_index))
                        .unwrap_or(0.0);
                    if deferred_spacing > 0.0 {
                        deferred_paragraph_spacing.insert(*para_index, deferred_spacing);
                    }
                    y_offset = y_offset.max(pp_y_out - deferred_spacing);
                    let content_bottom = self.last_item_content_bottom.get();
                    if *start_line == 0 && content_bottom.is_finite() {
                        self.host_text_content_bottom.set(Some((
                            *para_index,
                            pp_y_in,
                            content_bottom,
                        )));
                    }
                }
            }
            PageItem::Table {
                para_index,
                control_index,
            } => {
                let host_text = self
                    .host_text_content_bottom
                    .take()
                    .filter(|(host, _, _)| host == para_index);
                if let Some((_, para_top, _)) = host_text {
                    // host 글이 표 앞 항목으로 그려졌으면 문단 기준 오프셋의 기준점은 그
                    // 글을 그리기 **전**의 문단 상단이다(FullParagraph 경로가 남기는 값과 같다).
                    para_start_y.entry(*para_index).or_insert(para_top);
                }
                self.table_push_floor
                    .set(host_text.map(|(_, _, bottom)| bottom));
                let out = self.layout_table_item(
                    tree,
                    col_node,
                    paper_images,
                    para_start_y,
                    para_float_lanes,
                    visible_float_exclusions,
                    *para_index,
                    *control_index,
                    &ctx,
                    y_offset,
                );
                self.table_push_floor.set(None);
                self.para_float_host_is_whitespace.set(false);
                self.para_float_host_spacing_before_hu.set(0);
                // 뒤 저장 줄의 그림·도형은 자기 줄만 전진한다. 표 줄에서 뺀 문단 뒤
                // 간격은 문단의 마지막 항목 뒤에 한 번 더한다.
                if let Some(spacing) =
                    ctx.tac_shape_tail_spacing_after_table(*para_index, *control_index)
                {
                    deferred_paragraph_spacing.insert(*para_index, spacing);
                }
                return out;
            }
            PageItem::PartialTable {
                para_index,
                control_index,
                start_row,
                end_row,
                is_continuation,
                start_cut,
                end_cut,
                is_block_split,
                start_cut_is_block,
                row_cursor_is_nested,
                end_row_height_override,
                start_row_height_override,
                remaining_child_row,
                straddle_row_relief,
                straddle_page_bands,
                fragment_row_heights,
                fragment_block_frames,
                nested_row_trims,
                end_row_owns_stored_frame,
            } => {
                y_offset = self.layout_partial_table_item(
                    tree,
                    col_node,
                    para_start_y,
                    *para_index,
                    *control_index,
                    *start_row,
                    *end_row,
                    *is_continuation,
                    start_cut,
                    end_cut,
                    *is_block_split,
                    *start_cut_is_block,
                    *row_cursor_is_nested,
                    *end_row_height_override,
                    *start_row_height_override,
                    remaining_child_row.as_deref().copied(),
                    straddle_row_relief,
                    straddle_page_bands,
                    fragment_row_heights.as_deref(),
                    fragment_block_frames,
                    crate::renderer::pagination::NestedRowTrims::slice(nested_row_trims),
                    *end_row_owns_stored_frame,
                    &ctx,
                    y_offset,
                );
            }
            PageItem::Shape {
                para_index,
                control_index,
            } => {
                y_offset = self.layout_shape_item(
                    tree,
                    col_node,
                    paper_images,
                    para_start_y,
                    para_inline_state,
                    *para_index,
                    *control_index,
                    &ctx,
                    y_offset,
                );
                // [#5929] 어울림 그림은 흐름 y 를 되돌리므로, 후속 T&B 표가
                // 그림 페인트 bbox 를 피할 수 있게 exclusion 을 남긴다.
                if let Some(para) = ctx.paragraphs.get(*para_index) {
                    if let Some(placement) = ctx.paragraph_float_placements
                        .get(&(*para_index, *control_index))
                        .filter(|placement| placement.flow == super::float_placement::ParagraphFloatFlow::Exclusion
                            && placement.stored_host_origin.is_some()
                            && matches!(para.controls.get(*control_index), Some(Control::Picture(pic))
                                if pic.common.text_wrap == TextWrap::TopAndBottom))
                    {
                        if let Some(bbox) = find_painted_control_bbox(col_node, *para_index, *control_index) {
                            let Control::Picture(pic) = &para.controls[*control_index] else {
                                unreachable!("confirmed picture placement");
                            };
                            let top = bbox.y - hwpunit_to_px(i32::from(pic.common.margin.top), self.dpi);
                            visible_float_exclusions.push(VisibleFloatExclusion {
                                fixed_textbox: false,
                                top,
                                bottom: top + placement.occupied_bottom - placement.table_top,
                                owner_para: *para_index,
                                owner_table: None,
                                blocks_text: true,
                                owner_stored_origin: None,
                            });
                        }
                    }
                    if let Some(zone) = square_picture_side_wrap_exclusion(
                        para,
                        *para_index,
                        *control_index,
                        col_node,
                    ) {
                        visible_float_exclusions.push(zone);
                    }
                }
            }
            PageItem::EndnoteSeparator {
                flow_origin,
                separator_length,
                margin_above,
                margin_below,
                line_type,
                line_width,
                color,
            } => {
                if let Some(origin) = flow_origin {
                    y_offset = ctx.col_area.y + origin;
                }
                y_offset = self.layout_endnote_separator_item(
                    tree,
                    col_node,
                    ctx.col_area,
                    y_offset,
                    *separator_length,
                    *margin_above,
                    *margin_below,
                    *line_type,
                    *line_width,
                    *color,
                );
            }
        }
        (y_offset, applied_tac_segment)
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_endnote_separator_item(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        col_area: &LayoutRect,
        y_offset: f64,
        separator_length: i32,
        margin_above: i16,
        margin_below: i16,
        line_type: u8,
        line_width_raw: u8,
        color: crate::model::ColorRef,
    ) -> f64 {
        let geometry = super::note_separator::NoteSeparatorGeometry::new(
            margin_above as i32,
            margin_below as i32,
            line_type != 0 && line_width_raw != 0,
            line_width_raw,
            self.dpi,
        );
        let center_y = y_offset + geometry.center_offset;
        if geometry.width > 0.0 && super::note_separator::has_ink(color) {
            let sep_length = note_separator_length_px(separator_length, col_area.width, self.dpi);
            let border = crate::model::style::BorderLine {
                line_type: border_rendering::border_line_type_from_code(line_type),
                width: line_width_raw,
                color,
            };
            col_node
                .children
                .extend(border_rendering::create_border_line_nodes(
                    tree,
                    &border,
                    col_area.x,
                    center_y,
                    col_area.x + sep_length,
                    center_y,
                ));
        }
        y_offset + geometry.advance
    }

    /// [Task #2091] 표 컨트롤(anchor/TAC/float) 블록 배치 — 원본 무변경 통이동.
    /// 원본의 함수 조기 return 은 `TableControlOut::early_return` 으로 반환.
    #[allow(clippy::too_many_arguments)]
    fn layout_table_control_block(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        para_start_y: &mut std::collections::HashMap<usize, f64>,
        para_float_lanes: &mut ParaFloatLanes,
        visible_float_exclusions: &mut Vec<VisibleFloatExclusion>,
        ctx: &ColumnItemCtx,
        para: &Paragraph,
        v: TableControlVars,
    ) -> TableControlOut {
        let ColumnItemCtx {
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            measured_tables,
            layout,
            col_area,
            zone_column_count,
            outline_numbering_id,
            multi_col_width,
            prev_tac_seg_applied,
            wrap_around_paras,
            wrap_anchors,
            ..
        } = ctx;
        let TableControlVars {
            mut y_offset,
            para_y_for_table,
            mut tac_table_y_before,
            host_text_precedes,
            is_tac,
            is_current_empty_para_float,
            is_current_empty_square_sibling_float,
            is_current_visible_para_float,
            is_first_empty_para_float_control,
            rewind_anchor_snapped,
            para_index,
            control_index,
        } = v;
        let inline_placement = ctx
            .inline_placements
            .get(&(para_index, control_index))
            .filter(|_| is_tac);
        let flow_placement = inline_placement.filter(|placement| placement.owns_vertical_frame());
        let mut tac_seg_applied = false;
        let mut para_float_lane_info: Option<(f64, f64, f64, f64, f64, Option<f64>)> = None;
        if let Some(Control::Table(t)) = para.controls.get(control_index) {
            if let Some(placement) = flow_placement {
                // metadata는 여백 포함 줄의 pen이다. inline_x_override가 있는 표 paint는
                // 호출자가 여백을 소비한 테두리 좌표를 받으므로 여기서 한 번 변환한다.
                y_offset =
                    col_area.y + placement.y + hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                tac_table_y_before = y_offset;
            }
            let raw_mt = measured_tables
                .iter()
                .find(|mt| mt.para_index == para_index && mt.control_index == control_index);
            // format·저장과 같은 닫힌 행 프레임을 실제 paint에도 전달한다.
            // 본문 셀의 가로 편집만으로 미변경 공동 앵커의 끝 행을 다시 늘리지 않는다.
            let closed_coanchored_mt = (self.profile.get().hwp5_stored_pagination_layout()
                && !self.render_normalization.borrow().table_text_reflowed(t)
                && super::float_placement::stored_inline_host_has_separate_float_frame(para, t))
            .then(|| {
                raw_mt.and_then(|measured| {
                    super::height_measurer::fit_measured_table_declared_tail_to_declared_height(
                        measured, t, self.dpi,
                    )
                })
            })
            .flatten();
            let raw_mt = closed_coanchored_mt.as_ref().or(raw_mt);
            let fitted_visible_mt = if is_current_visible_para_float {
                raw_mt.map(|measured| {
                    if self.profile.get().session_edited()
                        || super::height_measurer::measured_table_has_grown_text_row(
                            measured, t, self.dpi,
                        )
                    {
                        measured.clone()
                    } else {
                        // Original float rows use the same closing-frame plan
                        // as pagination, including hosts with caption text.
                        super::typeset::fit_measured_for_host(
                            para,
                            paragraphs.get(para_index + 1),
                            t,
                            Some(measured),
                            self.dpi,
                            styles,
                            || self.profile.get(),
                        )
                        .unwrap_or_else(|| measured.clone())
                    }
                })
            } else {
                None
            };
            let mt = fitted_visible_mt.as_ref().or(raw_mt);
            let declared_height = hwpunit_to_px(signed_hwpunit(t.common.height), self.dpi);
            // 확정 표 원점은 위여백을 이미 소비했다. 같은 계획이 없는 저장 표만
            // 기존 출력 보정을 적용하며, 아래 흐름 끝에서도 그 보정만 되돌린다.
            let physical_outer_box_paint_inset = !ctx
                .paragraph_float_placements
                .contains_key(&(para_index, control_index))
                && physical_outer_box_paint_inset_layout_gate(
                    *zone_column_count,
                    mt.map(|measured| measured.total_height),
                    declared_height,
                )
                && is_current_empty_para_float
                && (native_empty_host_physical_outer_box_paint_inset(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    para,
                    t,
                    paragraphs.get(para_index + 1),
                ) || anchor_box_flow::offset_table_has_stored_outer_box(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    para,
                    t,
                    paragraphs.get(para_index + 1),
                ) || anchor_box_flow::pushed_host_line_proves_outer_box(
                    // HWPX 저장 줄도 같은 등식으로 바깥 상자를 증명한다. 다른 문단의 편집은
                    // 이 문단의 저장 줄을 바꾸지 않으므로 표가 움직이지 않는다.
                    self.profile.get().hwp5_stored_pagination_layout()
                        || (self.profile.get().hwpx_stored_layout()
                            && !para.stored_text_partition_is_dirty()),
                    para_index
                        .checked_sub(1)
                        .and_then(|index| paragraphs.get(index))
                        .map(|previous| {
                            let after_px = styles
                                .para_styles
                                .get(previous.para_shape_id as usize)
                                .map(|style| style.spacing_after)
                                .unwrap_or(0.0);
                            (
                                previous,
                                after_px * crate::renderer::HWPUNIT_PER_INCH / self.dpi,
                            )
                        }),
                    para,
                    t,
                ) || (self.profile.get().hwp5_stored_pagination_layout()
                    && !self.profile.get().session_edited()
                    && !self.render_normalization.borrow().table_text_reflowed(t)
                    // 앞 문단이 같은 쪽에 있을 때다. 단 맨 위의 표는 아래 단 윗변 보정이 맡는다.
                    && para_index.checked_sub(1).is_some_and(|previous| {
                        page_content.column_contents.iter().any(|column| {
                            column.items.iter().any(|item| item.para_index() == previous)
                        })
                    })
                    && anchor_box_flow::rewound_successor_proves_outer_box(
                        para,
                        t,
                        paragraphs.get(para_index + 1),
                    )));
            let physical_outer_box_paint_inset_y = if physical_outer_box_paint_inset {
                hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
            } else {
                0.0
            };
            let para_style = styles.para_styles.get(para.para_shape_id as usize);
            let alignment = para_style.map(|s| s.alignment).unwrap_or(Alignment::Left);
            let margin_left = para_style.map(|s| s.margin_left).unwrap_or(0.0);
            let indent = para_style.map(|s| s.indent).unwrap_or(0.0);
            let margin_right = para_style.map(|s| s.margin_right).unwrap_or(0.0);
            let effective_margin = table_host_margin_left(
                para,
                control_index,
                t,
                composed.get(para_index),
                (margin_left, indent, margin_right),
                col_area.width,
                self.dpi,
            );
            // 여백·이동이 반영된 표 원점과 원래 문단 앵커를 구분한다.
            let _host_scope =
                self.reflow_block_host_scope(true, col_area.x + effective_margin, para_y_for_table);
            let table_y_before = y_offset;
            let tbl_is_square = matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square);
            // [#4533 ⑥] '위 예약' Square float — 저장 사다리가 표 공간을
            // 앵커 **위**에 예약(직전 문단 저장 끝→호스트 vpos 갭 ≈ 표높이)한
            // 문서는 한글이 표를 그 공간에, 앵커 줄을 아래에 둔다(아세안
            // 156454300 실측: 갭 182.3 vs 표 188.1 — rhwp 는 표를 앵커 뒤에
            // 그리고 +201 전진해 시각·흐름 모두 반대였고, typeset 은 밴드
            // 비예약이라 조판·렌더 desync). 판별자는 ④-a 직전-갭 계보.
            let square_reserved_above_gap: Option<f64> = (|| {
                if !self.profile.get().hwp5_stored_pagination_layout()
                    || !tbl_is_square
                    || t.common.treat_as_char
                    || para_has_non_whitespace_text(para)
                    || para_index == 0
                {
                    return None;
                }
                let tot = hwpunit_to_px(t.common.height as i32, self.dpi);
                let host_lh = para
                    .line_segs
                    .iter()
                    .find(|sg| sg.tag & 0x8000_0000 == 0)
                    .map(|sg| hwpunit_to_px(sg.line_height, self.dpi))?;
                let ps = paragraphs.get(para_index - 1)?.line_segs.last()?;
                let hs = para.line_segs.first()?;
                if hs.vertical_pos <= ps.vertical_pos + ps.line_height {
                    return None;
                }
                let gap = hwpunit_to_px(
                    hs.vertical_pos - (ps.vertical_pos + ps.line_height),
                    self.dpi,
                );
                (tot > 1.0 && gap >= tot * 0.85 && host_lh < tot * 0.25).then_some(gap)
            })();
            // インラインTAC表: paragraph_layoutで計算された位置を使用
            let inline_pos = if is_tac {
                tree.get_inline_shape_position(
                    page_content.section_index,
                    para_index,
                    control_index,
                    None,
                )
            } else {
                None
            };
            // [Task #1470 Stage 2] paragraph_layout가 인라인 TAC 표를 이미
            // 렌더하고 좌표를 등록한 경우, PageItem 표 경로에서는 본문 흐름
            // advance만 보존하고 같은 컨트롤을 다시 그리지 않는다.
            let tac_already_rendered_inline = is_tac && inline_pos.is_some();
            let table_note_references = if is_tac
                && inline_pos.is_none()
                && flow_placement.is_none()
                && para.text.is_empty()
            {
                note_reference::before_table(para, styles, control_index)
            } else {
                Vec::new()
            };
            let note_advance: f64 = table_note_references
                .iter()
                .map(|reference| reference.width)
                .sum();
            // 저장 줄 없는 빈 host 의 전폭 어울림 표: typeset 과 같은 helper 로 표 상단과
            // 표 아래 host 줄을 정한다.
            let empty_square_host_geometry = (!is_tac && tbl_is_square)
                .then(|| {
                    crate::renderer::unstored_empty_square_table_host_geometry_px(
                        para,
                        t,
                        col_area.width,
                        styles,
                        styles.para_styles.get(para.para_shape_id as usize),
                        self.dpi,
                    )
                })
                .flatten();
            let stored_column_square_margin = (self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited())
            .then(|| {
                crate::renderer::float_placement::stored_column_square_table_outer_margin_left_hu(
                    para,
                    t,
                    super::px_to_hwpunit(col_area.width, self.dpi),
                )
            })
            .flatten();
            let tbl_inline_x = if let Some((ix, _)) = inline_pos {
                Some(ix)
            } else if let Some(left) = stored_column_square_margin {
                // 비-TAC 인라인 원점은 layout_table에서 저장 가로 오프셋을 더한다.
                Some(col_area.x + hwpunit_to_px(left, self.dpi))
            } else if empty_square_host_geometry.is_some()
                && matches!(t.common.horz_rel_to, crate::model::shape::HorzRelTo::Column)
            {
                // 왼쪽 정렬 오프셋은 바깥여백 상자의 왼끝이다(#6887 과 같은 규칙, 단 기준).
                Some(col_area.x + hwpunit_to_px(t.outer_margin_left as i32, self.dpi))
            } else if !is_tac
                && tbl_is_square
                && matches!(t.common.horz_rel_to, crate::model::shape::HorzRelTo::Para)
            {
                // [Issue #480 / #590] horz_rel_to=Para 인 Square wrap 표만 paragraph 영역
                // (col_area + margin) 기준으로 정렬. horz_rel_to=Column/Page/Paper 는
                // compute_table_x_position 의 기본 분기에서 명세대로 처리한다.
                // (Task #295: halign=Right 표가 좌측에 잘못 배치되는 문제 수정)
                let tbl_w = hwpunit_to_px(t.common.width as i32, self.dpi);
                let area_x = col_area.x + effective_margin;
                let area_w = (col_area.width - effective_margin - margin_right).max(0.0);
                // [#6887] 왼쪽 정렬 어울림 표의 저장 `horzOffset` 은 **바깥 여백
                // 상자**의 왼끝을 가리킨다 — 표 자신의 왼끝은 거기서
                // `outMargin.left` 만큼 안쪽이다. 바로 위 TAC 분기(`base_x`)와
                // 개체 경로(`shape_layout::form_object_origin`)는 이미 이 여백을
                // 싣고 있고 어울림 표 경로만 빠져 있었다. 오른쪽·가운데 정렬은
                // 기준 폭 산식이 달라(`area_w`) 실측 근거가 나올 때까지 둔다.
                let om_l = para_relative_left_aligned_outer_margin_left_hu(t)
                    .map(|hu| hwpunit_to_px(hu, self.dpi))
                    .unwrap_or(0.0);
                let x = match t.common.horz_align.on_page(self.current_page_number.get()) {
                    crate::model::shape::HorzAlign::Right
                    | crate::model::shape::HorzAlign::Outside => area_x + (area_w - tbl_w).max(0.0),
                    crate::model::shape::HorzAlign::Center => {
                        area_x + (area_w - tbl_w).max(0.0) / 2.0
                    }
                    _ => area_x + om_l,
                };
                Some(x)
            } else if let Some(pen) = is_tac
                .then(|| {
                    composed.get(para_index).and_then(|composed| {
                        self.stored_inline_control_pen(
                            para,
                            composed,
                            control_index,
                            styles,
                            col_area,
                        )
                    })
                })
                .flatten()
            {
                // 호스트 본문을 그리지 않아도 저장 줄 전체의 정렬 결과를 쓴다.
                // pen은 바깥여백 전이므로 괘선 원점으로 한 번만 전진한다.
                Some(pen + hwpunit_to_px(t.outer_margin_left as i32, self.dpi))
            } else if is_tac {
                // TAC 문단에 PageItem::FullParagraph 가 발행되지 않아
                // paragraph_layout 가 호출되지 않는 케이스(선행 공백만 있는 TAC 표 등):
                // composed.lines[0] 의 runs 에서 TAC 이전 텍스트 폭을 직접
                // 합산해 표 x 좌표에 반영한다. inline_shape_position 미세팅 상태에서
                // 기본값 col_area.x(body_left) 으로 붕괴되는 현상 방지.
                // [Issue #842 #2] 문단이 여러 줄이고 line 0 에 *실제 텍스트*(필러/공백/
                // 오브젝트마커가 아닌 가시 글자)가 있으면 — 예: line 0 = "파일" 텍스트 +
                // line 1 = 자체 줄의 헤더 바 표 — 표는 line 0 텍스트 *다음* 이 아니라
                // 자체 줄 좌측에서 시작하므로 leading = 0. line 0 이 HWP TAC 필러(U+F081C)/
                // 공백뿐인 경우(예: 복학원서.hwp pi=16, 한컴이 표 폭만큼 필러를 채워
                // 줄바꿈시킨 케이스)는 종전대로 compute_tac_leading_width 사용.
                // "실제 텍스트" 판정은 alphanumeric(한글 음절·라틴·숫자·한자 등 Letter/Number)
                // 만 인정 — HWP TAC 필러(U+F081C 등 PUA), 공백, 오브젝트마커는 PUA/공백이라
                // 자동 제외된다 (복학원서.hwp pi=16 line 0 = U+F081C/U+F012B 필러 99개 → 제외).
                let line0_has_real_text = composed
                    .get(para_index)
                    .map(|c| {
                        c.lines.len() > 1
                            && c.lines
                                .first()
                                .map(|l0| {
                                    l0.runs
                                        .iter()
                                        .any(|r| r.text.chars().any(|ch| ch.is_alphanumeric()))
                                })
                                .unwrap_or(false)
                    })
                    .unwrap_or(false);
                // [Issue #6167] 저장 사다리가 표에 자기 줄(`horzpos=0`)을 줬으면 앞 줄의
                // 공백은 표의 x 가 아니다. 113424 38쪽 `[별지 제5호 서식]` 표는 앞 공백
                // 18자(120.0px)만큼 밀려 본문 우단 83.6px·용지 8.0px 밖으로 잘렸다 —
                // 한글 2020·2024 모두 표를 좌단(75.32)에 둔다.
                let stored_own_line = paragraphs
                    .get(para_index)
                    .is_some_and(|p| stored_ladder_gives_tac_table_its_own_line(p, control_index));
                // 합성 줄도 개행으로 결정된 자기 줄의 머리 공백을 소유한다.
                // 앞 제목 줄의 유무로 그 공백을 버리거나 셀 padding으로 대신하지 않는다.
                let computed_own_line = crate::renderer::para_has_no_stored_line_segs(para)
                    && composed.get(para_index).is_some_and(|comp| {
                        let position = para.control_text_positions().get(control_index).copied();
                        position.is_some_and(|position| {
                            comp.lines
                                .iter()
                                .rposition(|line| line.char_start <= position)
                                .is_some_and(|index| {
                                    index > 0
                                        && comp.lines[index - 1].has_line_break
                                        && para
                                            .text
                                            .chars()
                                            .take(comp.lines[index].char_start)
                                            .last()
                                            == Some('\n')
                                })
                        })
                    });
                // 저장 줄이 소유한 실제 공백은 첫 줄 본문의 존재와 무관하다.
                // 필러 축과 구분해 같은 줄의 전진량과 표 바깥 여백을 함께 소비한다.
                let stored_whitespace_prefix = !crate::renderer::para_has_no_stored_line_segs(para)
                    && composed.get(para_index).is_some_and(|comp| {
                        let position =
                            crate::renderer::composer::find_render_inline_control_positions(para)
                                .get(control_index)
                                .copied();
                        position.is_some_and(|position| {
                            comp.lines
                                .iter()
                                .rfind(|line| line.char_start <= position)
                                .is_some_and(|line| {
                                    line.char_start < position
                                        && para
                                            .text
                                            .chars()
                                            .skip(line.char_start)
                                            .take(position - line.char_start)
                                            .all(|ch| ch == ' ')
                                })
                        })
                    });
                let leading = if (line0_has_real_text
                    && !computed_own_line
                    && !stored_whitespace_prefix)
                    || stored_own_line
                {
                    0.0
                } else {
                    composed
                        .get(para_index)
                        .map(|c| {
                            // [#6298] 블록 취급 표의 문단 내 char 위치 — `tac_controls`
                            // 와 같은 좌표계(`find_render_inline_control_positions`)로
                            // 뽑아야 정지점이 어긋나지 않는다.
                            let block_pos = paragraphs.get(para_index).and_then(|p| {
                                crate::renderer::composer::find_render_inline_control_positions(p)
                                    .get(control_index)
                                    .copied()
                            });
                            compute_tac_leading_width(c, control_index, styles, block_pos, None)
                        })
                        .unwrap_or(0.0)
                };
                let leading = leading + note_advance;
                // [#6737] leading 을 실었을 때 표가 단 오른쪽을 **한 글자 이상** 넘으면
                // 그 leading 은 실제가 아니다 — 한컴은 그런 표를 다음 줄 좌단에 둔다.
                //
                // `stored_own_line` 만으로는 못 걸러진다. 그 판정은 표의 **문자 축**
                // 위치와 저장 `text_start`(**HWP5 축**)를 견주는데, 앞에 확장 컨트롤이
                // 있으면 컨트롤 하나당 8 유닛씩 벌어져 영원히 거짓이 된다
                // (156487948 pi=0: 문자 40 vs 저장 72 — 그림 2개 때문에 32 차이).
                // `#6167` 이 그 술어를 세울 때 쓴 문서는 선행 컨트롤이 없어 두 축이
                // 우연히 겹쳤을 뿐이다.
                //
                // 축 환산 대신 **기하**로 막는다. 156487948: leading 392.0 + 표 635.5
                // = 1027.5 가 단폭 642.5 를 385px 넘겨, 표 오른쪽 절반과 셀 4개가
                // 용지 밖으로 나가 70자가 사라졌다.
                //
                // ⚠ 여유 한 글자(16px)는 필러 기반 leading 을 지키기 위한 것이다 —
                // `복학원서.hwp`(#677 골든)는 leading 5.13px + 표 642.5 로 단폭을
                // 5.1px 만 넘는데, 그 축은 `#1195` 한컴 실측으로 보정된 별도 축이다.
                const TAC_LEADING_OVERHANG_TOLERANCE_PX: f64 = 16.0;
                let leading = {
                    let tbl_w = hwpunit_to_px(t.common.width as i32, self.dpi);
                    let avail = (col_area.width - effective_margin - margin_right).max(0.0);
                    if leading > 0.0 && leading + tbl_w > avail + TAC_LEADING_OVERHANG_TOLERANCE_PX
                    {
                        0.0
                    } else {
                        leading
                    }
                };
                // [Issue #3396] 한글은 TAC 표를 "문자"로 취급해 advance =
                // outMargin.left + 표폭 + outMargin.right 로 잡고, 괘선(테두리)은
                // pen + outMargin.left 에 그린다 (오라클 실측: 156678235 p1 JUSTIFY
                // 표 좌측 괘선 = col_x + om_l, p5 RIGHT 표 우측 괘선 =
                // 우측 여백 - om_r, 표+여백이 단폭을 넘어도 클램프 없음).
                // 선행 폭은 소유 줄의 글자 전진만 포함한다. 공백/필러 폭에 표의
                // 바깥 여백이 이미 들어 있다고 간주하지 않고 개체 여백을 별도로 더한다.
                let om_l = hwpunit_to_px(t.outer_margin_left as i32, self.dpi);
                let om_r = hwpunit_to_px(t.outer_margin_right as i32, self.dpi);
                let base_x = col_area.x + effective_margin + leading + om_l;
                // [Issue #291] ParaShape align 반영:
                // TAC 표가 inline_shape_position 미설정 상태에서 단/문단 좌측에
                // 붙어버리는 회귀를 막는다. ParaShape align=Right 인 경우 표를
                // 단의 우측 끝 - 표 폭 - margin_right 위치로 이동시켜 한컴과 일치.
                // align=Center 도 동일 원리로 처리.
                let aligned_x = match para_style.map(|s| s.alignment) {
                    Some(crate::model::style::Alignment::Right) => {
                        let tbl_w = hwpunit_to_px(t.common.width as i32, self.dpi);
                        let avail_right = col_area.x + col_area.width - margin_right;
                        (avail_right - om_r - tbl_w).max(base_x)
                    }
                    Some(crate::model::style::Alignment::Center) => {
                        let tbl_w = hwpunit_to_px(t.common.width as i32, self.dpi);
                        // 공백도 표 앞에서 줄 폭을 소비한다. 선행 전진량과 표의
                        // 여백 상자를 함께 가운데 정렬한 뒤 표의 pen으로 전진한다.
                        let line_width =
                            (col_area.width - effective_margin - margin_right).max(0.0);
                        let row_width = leading + om_l + tbl_w + om_r;
                        let center = col_area.x
                            + effective_margin
                            + (line_width - row_width) / 2.0
                            + leading
                            + om_l;
                        center.max(base_x)
                    }
                    _ => base_x,
                };
                if std::env::var("RHWP_DIAG_TACX").is_ok() {
                    eprintln!(
                        "DIAG_TACX pi={} ci={} align={:?} base_x={:.2} aligned_x={:.2} tblw={:.2} om_l={} om_r={} col_x={:.2} col_w={:.2} eff_ml={:.2} mr={:.2} leading={:.2}",
                        para_index,
                        control_index,
                        alignment,
                        base_x,
                        aligned_x,
                        hwpunit_to_px(t.common.width as i32, self.dpi),
                        t.outer_margin_left,
                        t.outer_margin_right,
                        col_area.x,
                        col_area.width,
                        effective_margin,
                        margin_right,
                        leading,
                    );
                }
                Some(aligned_x)
            } else {
                None
            };
            let tbl_inline_x = inline_placement
                .filter(|placement| {
                    placement.resolved_x || placement.stored_horizontal_pen.is_some()
                })
                .map(|placement| {
                    col_area.x
                        + placement.stored_horizontal_pen.unwrap_or(placement.x)
                        + hwpunit_to_px(t.outer_margin_left as i32, self.dpi)
                })
                .or(tbl_inline_x);
            let tac_detached_line_shift =
                if is_tac && inline_pos.is_none() && table_has_detached_para_flow_object(t) {
                    para.line_segs
                        .first()
                        .filter(|seg| seg.vertical_pos > 0)
                        .map(|seg| hwpunit_to_px(seg.vertical_pos, self.dpi))
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
            let table_visual_height = mt
                .map(|m| m.total_height)
                .filter(|h| *h > 0.0)
                .unwrap_or_else(|| hwpunit_to_px(t.common.height as i32, self.dpi));
            let tac_receipt_seal_line = if is_tac && inline_pos.is_none() {
                tac_receipt_filler_prefix(
                    para,
                    composed.get(para_index),
                    t,
                    control_index,
                    self.dpi,
                )
            } else {
                None
            };
            let tac_post_f081c_line = if is_tac && inline_pos.is_none() {
                tac_receipt_post_f081c_line(
                    para,
                    composed.get(para_index),
                    t,
                    control_index,
                    self.dpi,
                )
            } else {
                None
            };
            // [#2019 v3] 빈 앵커에 매달린 Paper/Page 기준 Square 표는 본문 flow 표가
            // 아니라 페이지 절대좌표 부동 표다. 표 자체는 선언 y 에 그리되, 뒤따르는
            // 문단을 표 아래로 밀지 않는다.
            // [#7548] 쪽·종이 기준 어울림 표는 host 문단에 본문이 있어도 절대 위치다.
            // 한/글 36295751: 표 상단 = 본문 상단 + vertOffset(PAGE = 본문 영역),
            // host·뒤 문단은 표 위로 흐르고 표는 흐름을 밀지 않는다.
            let paper_page_square_empty_top = if !is_tac
                && tbl_is_square
                && matches!(
                    t.common.vert_rel_to,
                    crate::model::shape::VertRelTo::Paper | crate::model::shape::VertRelTo::Page
                ) {
                let v_off = hwpunit_to_px(signed_hwpunit(t.common.vertical_offset), self.dpi);
                let (ref_y, ref_h) = match t.common.vert_rel_to {
                    crate::model::shape::VertRelTo::Page => {
                        (layout.body_area.y, layout.body_area.height)
                    }
                    _ => (0.0, layout.page_height),
                };
                let om_top =
                    if matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Paper) {
                        hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                    } else {
                        0.0
                    };
                let om_bottom =
                    if matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Paper) {
                        hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                    } else {
                        0.0
                    };
                Some(match t.common.vert_align {
                    crate::model::shape::VertAlign::Top
                    | crate::model::shape::VertAlign::Inside => ref_y + v_off + om_top,
                    crate::model::shape::VertAlign::Center => {
                        ref_y + (ref_h - table_visual_height) / 2.0 + v_off
                    }
                    crate::model::shape::VertAlign::Bottom
                    | crate::model::shape::VertAlign::Outside => {
                        ref_y + ref_h - table_visual_height - v_off - om_bottom
                    }
                })
            } else {
                None
            };
            // vert=Paper로 body_area 위에 배치되는 표
            // 본문 영역 외부(머리말/꼬리말 자리)에 그려지는 페이지/페이퍼 앵커 TopAndBottom 표는
            // 본문 흐름의 y_offset을 진행시키지 않고 out-of-flow로 paper_images에 렌더한다.
            // (Task #295: vert=Page valign=Bottom 푸터 표가 좌단 y_offset을 본문 하단으로
            //  끌어올려 후속 콘텐츠를 깨뜨리는 문제 수정 — Paper만 다루던 기존 분기를 Page까지 확장)
            let renders_outside_body = !is_tac
                && matches!(
                    t.common.vert_rel_to,
                    crate::model::shape::VertRelTo::Paper | crate::model::shape::VertRelTo::Page
                )
                && matches!(
                    t.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && {
                    let tbl_h = hwpunit_to_px(t.common.height as i32, self.dpi);
                    let v_off = hwpunit_to_px(t.common.vertical_offset as i32, self.dpi);
                    let tbl_y = match t.common.vert_align {
                        crate::model::shape::VertAlign::Top
                        | crate::model::shape::VertAlign::Inside => v_off,
                        crate::model::shape::VertAlign::Center => {
                            (layout.page_height - tbl_h) / 2.0 + v_off
                        }
                        crate::model::shape::VertAlign::Bottom
                        | crate::model::shape::VertAlign::Outside => {
                            layout.page_height - tbl_h - v_off
                        }
                    };
                    // 표 상단이 본문 위(머리말)이거나, 표 하단이 본문 아래(꼬리말)에 걸치는 경우
                    let body_bottom = layout.body_area.y + layout.body_area.height;
                    tbl_y < layout.body_area.y || tbl_y + tbl_h > body_bottom
                };
            // [#4068] 단 맨 위 문단 기준 자리차지 표의 테두리 원점 보정(px, 아래 폴백 갈래에서만).
            let mut column_top_outer_box_inset_y = 0.0f64;
            if is_current_empty_para_float && !renders_outside_body {
                let width_px = hwpunit_to_px(signed_hwpunit(t.common.width), self.dpi);
                if width_px > 0.0 {
                    let placement_ctx = FloatPlacementContext::new(**col_area)
                        .with_body_area(layout.body_area)
                        .with_paper_width(layout.page_width)
                        .with_host_margins(effective_margin, margin_right);
                    let (x_start, x_end) =
                        horizontal_range(&t.common, width_px, placement_ctx, self.dpi);
                    let v_offset_px =
                        hwpunit_to_px(signed_hwpunit(t.common.vertical_offset), self.dpi);
                    let fragment_outer_top_px = native_empty_host_rowbreak_line_advance_hu(
                        self.profile.get().hwp5_stored_pagination_layout(),
                        para,
                        t,
                        paragraphs.get(para_index + 1),
                    )
                    .map(|_| hwpunit_to_px(t.outer_margin_top as i32, self.dpi))
                    .unwrap_or_else(|| {
                        // HWPX 의 위 여백을 출력 보정이 이미 맡았으면 원점에 다시 더하지 않는다.
                        if physical_outer_box_paint_inset
                            && self.profile.get().hwpx_stored_layout()
                        {
                            return 0.0;
                        }
                        // 저장 줄이 표·그림 바깥 상자 스택 끝에 있으면 표는 제 위 여백 아래다.
                        if (self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout())
                            && !self.profile.get().session_edited()
                            && !para.stored_text_partition_is_dirty()
                            && signed_hwpunit(t.common.vertical_offset) == 0
                            && crate::renderer::float_placement::stored_empty_host_table_picture_stack_reaches_line(
                                para,
                                para_index.checked_sub(1).and_then(|i| paragraphs.get(i)),
                            )
                        {
                            return hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                        }
                        // rhwp가 HWP5에서 내보낸 HWPX의 비분할 빈-host 표는
                        // 저장 HWPX 줄 배치 계약을 쓰지 않는다. 측정이 예약한
                        // outer_top을 실제 첫 표 원점에도 소비한다. 저장 top이나
                        // 별도 flow snap이 있으면 아래 raw_top 선택에서 우선한다.
                        // 한컴 2020 #7265 셀 서식 편집본: 본문 132.3px,
                        // 표 테두리 136.0px = 본문 + 283HU.
                        if self.profile.get().hwp5_origin_hwpx()
                            && !is_current_empty_square_sibling_float
                            && is_para_topbottom_float(&t.common)
                            && matches!(t.layout_page_break(), TablePageBreak::None)
                        {
                            return hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                        }
                        // [#6378] 원본 HWPX 는 HWP5 RowBreak helper 가 꺼져
                        // outMargin.top 이 빈 host 상단에 안 실린다. 같은
                        // 문서 HWP 는 y 가 3.8px 아래(283HU)다. 모든 T&B
                        // 빈 host 에 더하면 #1133 연속 표 간격이 줄어든다.
                        if crate::renderer::float_placement::offset_float_before_inline_line_hu(
                            para,
                            paragraphs.get(para_index + 1),
                            self.dpi,
                        )
                        .is_some()
                        {
                            return hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                        }
                        original_hwpx_column_rowbreak_equal_outer_margin_hu(
                            !self.profile.get().hwp5_stored_pagination_layout(),
                            t,
                        )
                        .map(|hu| hwpunit_to_px(hu, self.dpi))
                        .unwrap_or(0.0)
                    });
                    // 앞 문단 끝 + 표 바깥 상자 = host 저장 줄이면 표는 앞 문단 끝에 있고 host 줄은
                    // 그 아래다(조판 `empty_float` 과 같은 판정). 오프셋이 0 이하인 형상은 #8688
                    // `pushed_host_line_proves_outer_box` 가 바깥 위 여백을 그리기 보정으로 더하므로
                    // 원점은 바깥 상자 위끝(본체 윗변 − 위 여백)으로 준다. 본체 윗변을 주면 위 여백이
                    // 두 번 든다(심결제도 보고서 102쪽 pi=943, 07362 5쪽 pi=24).
                    let pushed_host_top = (!is_current_empty_square_sibling_float
                        && self.profile.get().hwp5_stored_pagination_layout()
                        && !self.profile.get().session_edited()
                        && !self.render_normalization.borrow().table_text_reflowed(t))
                    .then(|| {
                        let prev = para_index.checked_sub(1).and_then(|i| paragraphs.get(i));
                        let prev_spacing_after_hu = prev
                            .and_then(|prev| styles.para_styles.get(prev.para_shape_id as usize))
                            .map_or(0, |style| {
                                super::px_to_hwpunit(style.spacing_after, self.dpi)
                            });
                        crate::renderer::stored_float_anchor::stored_pushed_host_float_top_hu(
                            prev,
                            prev_spacing_after_hu,
                            para,
                            t,
                        )
                    })
                    .flatten()
                    .map(|top| {
                        col_area.y + hwpunit_to_px(top as i32, self.dpi)
                            - physical_outer_box_paint_inset_y
                    });
                    let stored_top = pushed_host_top.or_else(|| {
                        (!is_current_empty_square_sibling_float)
                            .then(|| {
                                native_empty_single_topbottom_table_saved_top(
                                    self.profile.get().hwp5_stored_pagination_layout(),
                                    para,
                                    paragraphs.get(para_index + 1),
                                    t,
                                    mt.map(|measured| measured.total_height),
                                    styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map_or(0.0, |style| style.spacing_before),
                                    col_area,
                                    self.dpi,
                                )
                            })
                            .flatten()
                    });
                    // 완전한 세로 저장 상자가 닫힌 작은 HWPX 표도 같은
                    // 바깥 위 여백을 그린다. 배치 계획이 없는 whole float는
                    // native-only 폴백 대신 원본 앞·뒤 줄의 공통 Query를 소비한다.
                    let stored_top = stored_top.or_else(|| {
                        if self.profile.get().session_edited()
                            || !(self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                            || self.render_normalization.borrow().table_text_reflowed(t)
                        {
                            return None;
                        }
                        let spacing_before = styles.para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before);
                        crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_stored_ladder_host(
                            para, paragraphs.get(para_index + 1)?, t,
                            // 단 맨 위 문단의 y 는 앞 간격을 더하기 전 문단 윗변이다. 간격을
                            // 빼면 원점이 단 밖으로 나간다.
                            (para_y_for_table - col_area.y - spacing_before).max(0.0),
                            spacing_before,
                            mt.map_or(declared_height, |measured| measured.total_height),
                            // 조판이 정한 배치가 없을 때의 출력 폴백이다. 앞 간격 흡수 판정(#8149)은
                            // 조판(`entry.rs`)이 앞 항목으로 정하므로 여기서는 종전대로 받는다.
                            true,
                            self.dpi,).map(|placement| col_area.y + placement.table_top)
                    });
                    let stored_flow_advance = stored_top.and_then(|_| {
                        stored_topbottom_flow_advance_hu(para, paragraphs.get(para_index + 1), t)
                            .map(|height| hwpunit_to_px(height as i32, self.dpi))
                    });
                    let mut flow_snap_flow_base: Option<f64> = None;
                    let raw_top = if let Some(placement) = ctx
                        .paragraph_float_placements
                        .get(&(para_index, control_index))
                    {
                        col_area.y + placement.table_top
                    } else if is_current_empty_square_sibling_float {
                        // 이 pair는 같은 저장 LINE_SEG의 page-relative 좌표를 공유한다.
                        // 현재 흐름 y를 쓰면 첫 표 아래에 둘째 표를 수직으로 쌓아
                        // 본문·각주를 침범한다.
                        empty_square_sibling_table_saved_top(para, col_area, self.dpi)
                            .unwrap_or_else(|| {
                                empty_host_float_raw_top(
                                    para_y_for_table,
                                    v_offset_px,
                                    fragment_outer_top_px,
                                )
                            })
                    } else if let Some(stored_top) = stored_top {
                        stored_top
                    } else if let Some(flow_top) = empty_float_vpos_snap_flow_top(
                        para,
                        t,
                        para_y_for_table,
                        self.item_flow_snap_context.get(),
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before.max(0.0)),
                        col_area,
                        self.dpi,
                    ) {
                        // [#7552] 표를 흐름 커서 기준으로 되돌렸으면 표 뒤 흐름도 같은 커서에서
                        // 잇는다. 스냅된 문단 y 를 기준으로 남기면 되돌린 양(앞 간격 + 바깥 위
                        // 여백)만큼 뒤 내용이 표 쪽으로 당겨진다(hwpspec 28쪽 pi=167 → 168).
                        flow_snap_flow_base =
                            self.item_flow_snap_context.get().map(|(flow, _)| flow);
                        flow_top
                    } else {
                        // [#4068] 문단 기준 자리차지 표의 세로 오프셋은 바깥 여백 상자의 윗변을
                        // 가리킨다 — 테두리는 그 아래 `outMargin.top` 에 선다. 흐름은 이미 바깥
                        // 상자를 예약하므로(`pic-in-table-with-toggle` 저장 다음 줄 vpos 39354 =
                        // 283 + 38788 + 283) 그림 원점만 옮긴다.
                        //
                        // ⚠ 단 맨 위 앵커로 한정한다. 앵커가 앞 내용 아래면 `para_y` 가 이미
                        // 앞 줄의 줄간격·저장 스냅을 소비해 정본과 맞고(hwpspec 쪽 중간 표
                        // 36건이 그대로 맞음), 여기서 더하면 두 번 든다. 흐름 커서(`raw_top`)
                        // 를 올리면 `compute_table_y_position` 의 #6598 저장 앵커 갈래가 깨어나
                        // 저장 vpos 까지 한 번 더 얹으므로(hwpspec 18쪽 103.6 → 117.8, 정본
                        // 111.16) 커서가 아니라 paint inset 으로 넣는다.
                        //
                        // 앞 쪽에 앵커된 표가 자리가 모자라 이 단 맨 위로 넘어왔으면(저장 vpos
                        // 되감김 없음) 한/글은 세로 오프셋을 버리고 단 윗변 + 바깥 여백에 둔다
                        // (`정책연구용역사업 중간진도보고서` 24쪽 `pi=344`: vOff 560HU 인데 정본
                        // 그림 88.8 = 본문 83.2 + 283HU + 칸 여백 141HU).
                        if !is_current_empty_square_sibling_float
                            && is_para_topbottom_float(&t.common)
                            && t.outer_margin_top > 0
                            && fragment_outer_top_px == 0.0
                            && (para_y_for_table - col_area.y).abs() < 0.5
                            // 앞 문단이 같은 쪽에 있으면 앵커는 단 맨 위가 아니다 — `para_y` 만
                            // 칼럼 상단으로 들어온 #6598 형상은 저장 앵커 갈래가 맡는다.
                            && !para_index.checked_sub(1).is_some_and(|prev_index| {
                                page_content.column_contents.iter().any(|column| {
                                    column.items.iter().any(|item| item.para_index() == prev_index)
                                })
                            })
                        {
                            let outer_top_px = hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                            column_top_outer_box_inset_y =
                                if stored_anchor_starts_column(paragraphs, para_index) {
                                    outer_top_px
                                } else {
                                    outer_top_px - v_offset_px.max(0.0)
                                };
                        }
                        // 문단 위로 올라가는 음수 세로 오프셋은 문단 윗변에서 멈춘다. 그
                        // 자리는 오프셋 0 과 같은 바깥 여백 상자의 윗변이라 테두리는
                        // `outMargin.top` 아래에 선다. 조판은 이 여백을 표 점유에 이미
                        // 예약하므로(`host_sp`) 출력도 같은 원점을 쓴다. 오프셋 0·양수
                        // 표는 조판 배치(`paragraph_float_placements`)가 이 여백을 소비하고,
                        // 음수 오프셋만 그 배치에서 빠져 이 폴백에 온다.
                        // mode4 최종보고서 2024 Print 425쪽 `pi=588`(vOff −4092HU): 정본 테두리
                        // 220px = 문단 218.99 + 141HU. 112쪽 `pi=705`(−3267HU)도 640 = 639.47 + 141HU
                        // 의 같은 차이다. 저장 줄이 바깥 상자를 증명해 출력 inset
                        // (`physical_outer_box_paint_inset`)이 이미 위 여백을 더하는 표는
                        // 한 번만 더한다(심결제도 연구보고서 77쪽 `pi=704`: 한/글 2024 Print
                        // 괘선 254.75px = 앵커 + 141HU 한 번).
                        // Original HWPX may declare an automatic (zero) table height.
                        // Its empty stored host reserves the outer margin in the measured
                        // flow, but has no complete saved box to supply the paint origin.
                        // Keep the flow cursor and inset only the physical table.
                        if self.profile.get().hwpx_stored_layout()
                            && !self.profile.get().session_edited()
                            && !physical_outer_box_paint_inset
                            && fragment_outer_top_px == 0.0
                            && column_top_outer_box_inset_y == 0.0
                            && v_offset_px >= 0.0
                            && t.common.height == 0
                            && t.layout_page_break() == TablePageBreak::RowBreak
                            && is_para_topbottom_float(&t.common)
                            && para.controls.len() == 1
                            && para.line_segs.len() == 1
                        {
                            column_top_outer_box_inset_y =
                                hwpunit_to_px(i32::from(t.outer_margin_top), self.dpi);
                        }
                        let clamped_offset_outer_top_px = if v_offset_px < 0.0
                            && fragment_outer_top_px == 0.0
                            && column_top_outer_box_inset_y == 0.0
                            && !physical_outer_box_paint_inset
                            && is_para_topbottom_float(&t.common)
                        {
                            hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                        } else {
                            0.0
                        };
                        empty_host_float_raw_top(
                            para_y_for_table,
                            v_offset_px,
                            fragment_outer_top_px + clamped_offset_outer_top_px,
                        )
                    };
                    let lane_top = para_float_lanes
                        .entry(para_index)
                        .or_default()
                        .pushed_top(x_start, x_end, raw_top);
                    // 앞선 형제 표 lane 에 밀렸으면 앵커가 단 맨 위가 아니다.
                    if (lane_top - raw_top).abs() >= 0.01 {
                        column_top_outer_box_inset_y = 0.0;
                    }
                    para_float_lane_info = Some((
                        x_start,
                        x_end,
                        raw_top,
                        lane_top,
                        flow_snap_flow_base.unwrap_or(y_offset),
                        stored_flow_advance,
                    ));
                }
            }
            let mut table_visual_shift = 0.0;
            let mut table_y_end = y_offset;
            let next_lane = paragraphs
                .get(para_index + 1)
                .and_then(stored_line_lane_probe);
            // 어울림 표 옆 차선에서 뒤 문단이 시작하면 흐름은 표 높이로 전진하지 않는다.
            // 조판(typeset)과 같은 저장 차선 판정을 소비한다.
            let successor_starts_beside_table =
                square_successor_starts_beside_table(para, next_lane, t);
            // 뒤 문단이 표 상자 양옆 차선에서 host 줄 바로 다음에 이어지면 host 줄의 저장
            // 전진량이 흐름의 끝이다(조판과 같은 판정). host 의 같은 줄 조각들을 줄마다 다시
            // 더하지 않는다.
            let flanking_host_advance_hu = flanking_successor_host_advance_hu(para, next_lane, t);
            let below_square = ctx
                .paragraph_float_placements
                .get(&(para_index, control_index))
                .and_then(|placement| match placement.flow {
                    super::float_placement::ParagraphFloatFlow::StoredBelowSquare {
                        line_advance,
                    } => Some((col_area.y + placement.occupied_bottom, line_advance)),
                    _ => None,
                });
            if renders_outside_body {
                let tmp_id = tree.next_id();
                let mut tmp_node = RenderNode::new(
                    tmp_id,
                    RenderNodeType::Column(0),
                    layout_rect_to_bbox(&layout.body_area),
                );
                let _table_y_end = self.layout_table(
                    tree,
                    &mut tmp_node,
                    t,
                    page_content.section_index,
                    styles,
                    *outline_numbering_id,
                    &layout.body_area,
                    y_offset,
                    bin_data_content,
                    mt,
                    0,
                    Some((para_index, control_index)),
                    alignment,
                    None,
                    effective_margin,
                    margin_right,
                    tbl_inline_x,
                    None,
                    Some(para_y_for_table),
                    None,
                    false,
                    false,
                    0.0,
                    None,
                    Self::standalone_table_char_border_fill(Some(para), t, styles),
                );
                let layer = Self::render_layer_from_common(&t.common, para_index, control_index);
                Self::push_layered_paper_children(paper_images, &mut tmp_node, layer);
                // 종이 기준 떠 있는 개체는 본문 밖에 그리지만, 다음 저장 글줄이
                // 호스트 줄의 끝과 뒤 간격의 합에서 시작하면
                // 그 호스트 줄은 본문 흐름에 남는다.
                if self.profile.get().hwpx_stored_layout()
                    && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Paper)
                    && !para_has_visible_text(para)
                {
                    if let Some(end) = crate::renderer::float_placement::stored_host_line_end_hu(
                        para,
                        paragraphs.get(para_index + 1),
                    ) {
                        y_offset = y_offset.max(col_area.y + hwpunit_to_px(end, self.dpi));
                    }
                }
            } else {
                let square_anchor_y = if !is_tac && tbl_is_square {
                    square_wrap_table_line_anchor_y(para, t, para_y_for_table, self.dpi)
                } else {
                    None
                };
                // In a witnessed column-relative side lane, the stored vertical
                // offset names the outside edge; the visible frame starts after
                // the top margin, just like its horizontal origin (#9432).
                let visible_square_offset_hu = signed_hwpunit(t.common.vertical_offset)
                    .saturating_add(
                        if t.common.horz_rel_to == HorzRelTo::Column
                            && super::text_anchor_square_table_left_strip(
                                para,
                                paragraphs.get(para_index + 1),
                            )
                            .is_some()
                        {
                            square_float_outer_margin_top_hu(t).unwrap_or(0)
                        } else if para_has_non_whitespace_text(para)
                            && signed_hwpunit(t.common.vertical_offset) > 0
                        {
                            // 문단 기준 양수 오프셋은 바깥 상자의 위끝까지다. 나뉜 표의 첫 조각
                            // (`para_square_first_fragment_outer_top_px`)과 같은 기준이다.
                            i32::from(t.outer_margin_top).max(0)
                        } else {
                            0
                        },
                    );
                let visible_outer_top_px = if is_current_visible_para_float {
                    hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                } else {
                    0.0
                };
                let has_preceding_coanchored_float = is_current_visible_para_float
                    && para.controls.iter().take(control_index).any(|control| {
                        matches!(control, Control::Table(previous)
                            if is_para_topbottom_float(&previous.common))
                    });
                let profile = self.profile.get();
                let issue2439_visible_host_stack = profile.hwp5_stored_pagination_layout()
                    && page_content.column_contents.len() == 1
                    && is_current_visible_para_float
                    // [#7687] 글자 없는 다중 자리차지 host 는 양수 오프셋 표를 흐름에 싣지
                    // 않는다(조판의 같은 가드와 짝). 서명문 host 전용이다.
                    && para_has_non_whitespace_text(para)
                    && signed_hwpunit(t.common.vertical_offset) > 0
                    && has_preceding_coanchored_float
                    && para
                        .controls
                        .iter()
                        .filter(|control| matches!(control, Control::Table(_)))
                        .count()
                        == 2
                    && para.line_segs.iter().any(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    });
                let table_y_start = if let Some(placement) = ctx
                    .paragraph_float_placements
                    .get(&(para_index, control_index))
                {
                    // typeset의 확정 결과에는 앵커와 바깥 여백이 이미 포함된다.
                    // legacy 호스트 높이/제목/앵커 보정을 다시 실행하지 않는다.
                    col_area.y + placement.table_top
                } else if let Some(placement) = flow_placement {
                    // 수용한 줄 pen이 표 원점의 소유자다. 뒤의 저장 줄·회피·캡션
                    // 폴백이 같은 원점을 다시 해석하지 않도록 이 경로에서 확정한다.
                    col_area.y + placement.y + hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                } else {
                    let table_y_start =
                        if let Some((_, _, _, lane_top, _, _)) = para_float_lane_info {
                            lane_top
                        } else if let Some(g) = square_reserved_above_gap {
                            // 예약 공간 상단 — 앵커(현재 흐름 y)에서 사다리 갭만큼 위.
                            (y_offset - g).max(col_area.y)
                        } else if let Some(abs_y) = paper_page_square_empty_top {
                            abs_y
                        } else if let Some((_, iy)) = inline_pos {
                            iy
                        } else if let Some(stored_host_bottom_top) =
                            native_multiline_visible_float_table_top(
                                self.profile.get().hwp5_stored_pagination_layout(),
                                para,
                                t,
                                para_y_for_table,
                                self.dpi,
                            )
                        {
                            stored_host_bottom_top
                        } else if is_current_visible_para_float {
                            let v_off =
                                hwpunit_to_px(signed_hwpunit(t.common.vertical_offset), self.dpi);
                            if self.profile.get().hwpx_stored_layout() && v_off <= 0.0 {
                                let flow_at_para_start =
                                    (table_y_before - para_y_for_table).abs() < 0.5;
                                table_y_before
                                    + if flow_at_para_start {
                                        visible_outer_top_px
                                    } else {
                                        0.0
                                    }
                                    + v_off.max(0.0)
                            } else if v_off < 0.0 {
                                para_y_for_table + visible_outer_top_px + v_off
                            } else {
                                para_y_for_table
                            }
                        } else if let Some(anchor_y) = square_anchor_y {
                            table_visual_shift = (anchor_y - y_offset).max(0.0);
                            anchor_y
                        } else if !is_tac
                            && tbl_is_square
                            && matches!(t.common.vert_rel_to, VertRelTo::Para)
                            && para_has_visible_text(para)
                            && signed_hwpunit(t.common.vertical_offset) > 0
                        {
                            // [#5566] 가시 텍스트 host 에 앵커된 어울림(Square) 표의 문단 기준
                            // 양수 세로 오프셋. 종전에는 이 형상이 어느 분기에도 안 걸려
                            // 폴백(y_offset = 앵커 줄 상단)으로 떨어져 표가 host 첫 줄 텍스트
                            // 위에 얹혔다(가로 오프셋은 tbl_inline_x 로 적용돼 세로만 소실 —
                            // 20180108093532000 8쪽, 10k 영향 64문서). 빈 host 는 위의
                            // para_float_lane 경로가, 저장 사다리 신호가 있는 우측 다줄 wrap 은
                            // square_anchor_y 가 이미 정합 처리하므로 여기 오지 않는다.
                            // 음수 오프셋은 실측이 없어 종전(무시) 동작을 유지한다.
                            para_y_for_table + hwpunit_to_px(visible_square_offset_hu, self.dpi)
                        } else if tac_detached_line_shift > 0.0 {
                            y_offset + tac_detached_line_shift
                        // The typesetter's inline placement already includes the
                        // local row origin. A saved section vpos must not replace
                        // it after the prefix has been positioned in that row.
                        } else if let Some(tail_top) = flow_placement
                            .is_none()
                            .then(|| {
                                tac_paragraph_tail_stored_line_top(
                                    self.profile.get().hwpx_stored_layout()
                                        || self.profile.get().hwp5_stored_pagination_layout(),
                                    tac_receipt_seal_line.is_some(),
                                    para,
                                    t,
                                    col_area,
                                    self.table_push_floor.get().map(|_| para_y_for_table),
                                    y_offset,
                                    self.dpi,
                                )
                            })
                            .flatten()
                        {
                            tail_top
                        } else if let Some((table_top, _)) = empty_square_host_geometry {
                            // 빈 host 전폭 어울림 표의 상단은 typeset 이 흐름에 예약한
                            // `세로 오프셋 + 위 바깥여백` 아래다.
                            y_offset + table_top
                        } else if let Some(om_top) = square_float_outer_margin_top_hu(t)
                            .filter(|_| !para_has_visible_text(para))
                        {
                            // [#7287] **빈 host** 어울림 자리차지 표에는 전용 갈래가 없어 여기
                            // 폴백까지 떨어졌고, 그래서 위쪽 바깥여백을 아무도 내지 않았다.
                            // 저장 앵커 경로도 `compute_table_y_position` 의 절대 배치 분기도
                            // 모두 자리차지(T&B) 전용이다. 흐름 위치에서 그 여백만큼 넣는다.
                            //
                            // 가시 host 는 제외한다 — 그쪽은 host 줄의 흐름이 이미 자리를
                            // 정한다. `hwp_table_test-m.hwp` 1쪽 표(가시 host·`vOff>0`)는
                            // 정본 250.77 에 대해 251.0 으로 이미 맞고, 여백을 더하면 벗어난다.
                            // 뒤 문단이 표 상자 양옆 차선을 흐르는 host 는 흐름이 host 줄만
                            // 전진하고 표는 저장 세로 오프셋의 배타 상자로 남는다(조판이 같은
                            // 상자를 띠로 등록한다).
                            let stored_offset_hu = if flanking_host_advance_hu.is_some() {
                                signed_hwpunit(t.common.vertical_offset)
                            } else {
                                stored_empty_square_side_lane_offset_hu(profile, para, next_lane, t)
                                    .unwrap_or(0)
                            };
                            let stored_offset_px = hwpunit_to_px(stored_offset_hu, self.dpi);
                            y_offset + stored_offset_px + hwpunit_to_px(om_top, self.dpi)
                        } else {
                            y_offset
                        };
                    // [Issue #1535] visible-host co-anchored float 표도 문단(아래 visible_float_exclusions
                    // 소비부)과 동일하게 선행 float 표가 점유한 세로 영역을 벗어나 배치되어야 한다.
                    // 표 배치는 기존에 exclusion 을 push 만 하고 consult 하지 않아, 연속 문단의
                    // float 표가 앞 문단 float 표 위에 겹쳐 그려졌다. 표의 자연 상단
                    // (para_y + outer_margin + v_offset, = compute_table_y_position 의 raw_y)이
                    // 활성 exclusion 영역 안에서 시작하면 그 영역 하단으로 내려 시작점을 끌어올린다.
                    // compute_table_y_position 이 raw_y.max(y_start) 로 클램프하므로 table_y_start
                    // (= y_start)를 올리면 표가 해당 영역 아래로 밀린다.
                    let table_y_start = if is_para_topbottom_float(&t.common)
                        && !visible_float_exclusions.is_empty()
                    {
                        let v_off =
                            hwpunit_to_px(signed_hwpunit(t.common.vertical_offset), self.dpi);
                        // 빈-host float 은 base table_y_start(=흐름 위치)가 곧 자연 상단이고,
                        // visible host 는 para_y+outer+v_off 가 자연 상단이다. 둘 중 큰 값을
                        // 자연 상단으로 보아 선행 exclusion 밴드 안에서 시작하면 그 하단으로 내린다.
                        let natural_top = table_y_start
                            .max(para_y_for_table + visible_outer_top_px + v_off.max(0.0));
                        let table_height = mt
                            .map(|measured| measured.total_height)
                            .unwrap_or_else(|| hwpunit_to_px(t.common.height as i32, self.dpi));
                        let mut floor = table_y_start;
                        for zone in visible_float_exclusions.iter() {
                            // Fixed textboxes use a full-height intersection probe below.
                            if zone.fixed_textbox {
                                continue;
                            }
                            // [#8516] 같은 host 의 앞 표와 가로로 겹치지 않는 공동 앵커 표는 그
                            // 표의 밴드로 내려가지 않고 자기 오프셋에 나란히 놓인다(조판과 짝).
                            if zone.owner_para == para_index
                                && is_textless_coanchored_float_host(para)
                                && !crate::renderer::float_placement::coanchored_float_overlaps_preceding_horizontally(
                                    para,
                                    control_index,
                                )
                            {
                                continue;
                            }
                            // [#10691] 띠 위에서 시작해 띠를 가로지르는 다른 문단의 표도 내린다.
                            // 내려간 표는 자기 offset 을 버리고 띠에 붙는다.
                            let crosses_zone = zone.owner_para != para_index
                                && zone
                                    .owner_table
                                    .and_then(|control| {
                                        paragraphs.get(zone.owner_para)?.controls.get(control)
                                    })
                                    .is_some_and(|owner| {
                                        matches!(owner, Control::Table(owner)
                                            if crate::renderer::float_placement::float_table_crosses_band(
                                                t, owner, natural_top, table_height, zone.top,
                                            ))
                                    });
                            if crosses_zone {
                                floor = floor.max(zone.bottom);
                            } else if natural_top + 0.5 >= zone.top && natural_top < zone.bottom {
                                // 빈-host(text 없는) float 은 자기 offset 이 선행 exclusion 에
                                // 흡수되어 표끼리 붙는다. zone 하단 아래로 그 offset 만큼 띄워
                                // 복원한다(한컴: 표-표 간격 = 후행 표 offset). visible host 는
                                // part 3(host-title-line)이 간격을 처리하므로 여기선 zone 하단만.
                                let restore = if is_current_visible_para_float {
                                    if issue2439_visible_host_stack && zone.owner_para == para_index
                                    {
                                        // #2439: 같은 저장 host의 후행 표가 선행 표 아래로
                                        // 밀려나도 자신의 outer-top은 사라지지 않는다.
                                        visible_outer_top_px
                                    } else {
                                        0.0
                                    }
                                } else if !zone.blocks_text {
                                    // [#5929] 어울림 그림 아래 자리차지 표는 바깥 위 여백을
                                    // 유지한다(한컴: 표가 그림 바닥에 붙지 않음).
                                    visible_outer_top_px.max(v_off.max(0.0))
                                } else {
                                    v_off.max(0.0)
                                };
                                floor = floor.max(zone.bottom + restore);
                            }
                        }
                        let gap = if is_current_visible_para_float {
                            0.0
                        } else {
                            v_off.max(0.0)
                        };
                        fixed_textbox_flow::table_floor(
                            visible_float_exclusions,
                            natural_top.max(floor),
                            table_height,
                            gap,
                        )
                        .map_or(floor, |fixed_floor| floor.max(fixed_floor))
                    } else {
                        table_y_start
                    };
                    // [#7203] 단 맨 위 어울림(TAC) 표는 호스트의 저장 첫 줄 `vertical_pos`
                    // 만큼 아래다. 흐름 커서가 곧 단 상단이라 그 저장값이 위 여백인데,
                    // 빈 앵커 문단은 `paragraph_layout` 을 타지 않아 Task #1811 의
                    // column-top vpos 계약을 못 받고 0 으로 뭉개졌다.
                    // typeset의 확정 줄 상자에는 이미 이 원점이 있으므로 다시 더하지 않는다.
                    let table_y_start = if is_tac
                        && inline_pos.is_none()
                        && flow_placement.is_none()
                        // #8480 같은 문단의 앞 글줄이 단 위쪽 간격을 이미 소비했다.
                        && !host_text_precedes
                        && (self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout())
                        && (para_y_for_table - col_area.y).abs() < 1.0
                    {
                        let spacing_before = para_style.map(|st| st.spacing_before).unwrap_or(0.0);
                        table_y_start
                            + tac_column_top_stored_vpos_px(para, spacing_before, self.dpi)
                                .unwrap_or(0.0)
                    } else {
                        table_y_start
                    };
                    // [#6104] 자리차지(vert=Para) 표 밴드는 후속 TAC 제목 상자에도 적용돼야
                    // 한다. 문단 경로의 exclusion 소비는 FullParagraph 만 보고, TAC 표는
                    // PageItem::Table 로 따로 그려져 선행 표 데이터 행 위에 올라탔다
                    // (36483048 4쪽: 제목 상자 498.4..534.8 ↔ 표1 459.6..531.2). 이미
                    // 그린 선행 owner 밴드만 피하므로 앵커 예약 이중 계상(#4090)은 없다.
                    let table_y_start = if is_tac && !visible_float_exclusions.is_empty() {
                        let tac_h = hwpunit_to_px(t.common.height as i32, self.dpi);
                        let mut floor = table_y_start;
                        for zone in visible_float_exclusions.iter() {
                            if !zone.blocks_text || zone.owner_para >= para_index {
                                continue;
                            }
                            let starts_in_zone = floor + 0.5 >= zone.top && floor < zone.bottom;
                            let overlaps_zone =
                                tac_h > 0.0 && floor < zone.top && floor + tac_h > zone.top + 0.5;
                            if starts_in_zone || overlaps_zone {
                                floor = floor.max(zone.bottom);
                            }
                        }
                        floor
                    } else {
                        table_y_start
                    };
                    // [Issue #1549] visible-host 의 양수 offset float 표는 host 텍스트(섹션 제목)가
                    // line 0 으로 그려지는 줄 *아래*에 와야 한다(한컴: 제목 위, 표 아래). 제목과 표는
                    // 같은 문단 앵커를 공유하고 선행 float exclusion 으로 함께 같은 y 까지 밀리므로,
                    // 작은 offset 은 흡수되어 둘이 겹친다. 제목이 그려지는 위치(선행 exclusion 아래로
                    // 밀린 para 흐름) + 제목 줄높이 아래로 표를 내려 겹침을 막는다. 큰 offset 으로 표가
                    // 이미 더 아래면 max 라 영향 없다. 글 없는 공동 앵커도 위의 배제 경로를
                    // 공유하지만, 실제 제목은 없으므로 이 줄 높이 예약은 적용하지 않는다.
                    let table_y_start = if is_current_visible_para_float
                        && para_has_non_whitespace_text(para)
                        && signed_hwpunit(t.common.vertical_offset) > 0
                        && !crate::renderer::float_placement::visible_host_text_flows_below_offset_float(
                            para,
                            t,
                            paragraphs
                                .get(para_index + 1)
                                .and_then(|next| next.line_segs.first())
                                .map(|seg| seg.vertical_pos),
                            px_to_hwpunit(
                                para_style.map_or(0.0, |style| style.spacing_after),
                                self.dpi,
                            ),
                        )
                    {
                        let host_line_px = para
                            .line_segs
                            .first()
                            .map(|s| hwpunit_to_px(s.line_height, self.dpi))
                            .unwrap_or(0.0);
                        // [Task #2711 v2] title_flow_y 는 선행 float exclusion 으로 이미
                        // 밀려난 `table_y_start`(위 exclusion 보정 블록의 결과)를 기준으로
                        // 삼아야 한다. 종전에는 미보정 `para_y_for_table`에서 다시 자체
                        // exclusion 루프를 돌렸는데, 이 루프의 판정 조건(오프셋/outer 미포함
                        // 원시 좌표)이 위 exclusion 보정 블록의 판정 조건과 달라 같은 zone을
                        // 못 잡는 경우가 있었다 — 그 결과 candidate(title_flow_y+host_line_px+
                        // outer)가 이미 밀려난 table_y_start보다 작게 나와 max()가 밀려난 값을
                        // 그대로 선택해 host-title 줄 예약분이 사라지고, 그 줄(예: "7. [필수]")과
                        // 표 첫 줄이 같은 y 에 겹쳐 그려졌다 (synam-001.hwp p30 "7. [필수]" 행).
                        // #2439의 같은 문단 2표 저장 형상은 host 텍스트가 두 표 뒤에서
                        // 재개되는 별도 계약이다. 이 경로까지 이미 밀린 표 좌표를 기준으로
                        // 삼으면 host 텍스트가 후행 표 위에 남으므로 기존 문단 흐름 기준을
                        // 유지하고, 일반 visible-host float에서만 실제 표 시작점을 기준으로
                        // host 한 줄을 예약한다.
                        let mut title_flow_y = if has_preceding_coanchored_float {
                            para_y_for_table
                        } else {
                            table_y_start
                        };
                        for zone in visible_float_exclusions.iter() {
                            if title_flow_y + 0.5 >= zone.top && title_flow_y < zone.bottom {
                                title_flow_y = title_flow_y.max(zone.bottom);
                            }
                        }
                        table_y_start.max(title_flow_y + host_line_px + visible_outer_top_px)
                    } else {
                        table_y_start
                    };
                    if let Some(seal_line) = tac_receipt_seal_line {
                        let line_top = table_y_start;
                        push_tac_receipt_seal_line(
                            tree,
                            col_node,
                            page_content.section_index,
                            para_index,
                            line_top,
                            col_area,
                            styles,
                            seal_line,
                        );
                        table_y_start + seal_line.shift_px
                    } else {
                        table_y_start
                    }
                };
                let allow_para_top_bleed =
                    is_current_visible_para_float && signed_hwpunit(t.common.vertical_offset) < 0;
                // 이월된 빈 RowBreak 그림 표의 stale negative picture offset은 native
                // HWP5와 original HWPX 모두 outer host의 저장 vpos가 있어야만 정확히
                // page-local top으로 정규화할 수 있다. nested/header/footer 호출은 아래
                // 인자 경로에서 계속 None으로 제한된다 (#3738).
                let outer_host_stored_vpos_hu =
                    if self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout()
                    {
                        para.line_segs
                            .iter()
                            .find(|seg| {
                                seg.tag
                                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    == 0
                            })
                            .map(|seg| seg.vertical_pos)
                    } else {
                        None
                    };
                let text_dominant_tac_line = (is_tac
                    && inline_pos.is_none()
                    && flow_placement.is_none()
                    && !self.profile.get().session_edited()
                    && (self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout()))
                .then(|| {
                    text_dominant_empty_tac_line(
                        para,
                        control_index,
                        t,
                        mt.map(|measured| measured.total_height),
                        self.dpi,
                    )
                })
                .flatten();
                let table_y_start = if is_tac && inline_pos.is_none() && flow_placement.is_none() {
                    // 확정된 줄 원점에는 그 줄까지의 오프셋이 이미 포함되어 있다.
                    stored_empty_full_band_tac_table_top(para, control_index, t, col_area, self.dpi)
                        .or_else(|| {
                            composed_empty_host_tac_line_offset(para, control_index, self.dpi)
                                .map(|offset| table_y_start + offset)
                        })
                        .or_else(|| text_dominant_tac_line.map(|(lead, _)| table_y_start + lead))
                        .unwrap_or(table_y_start)
                } else {
                    table_y_start
                };
                let table_y_start =
                    stored_mixed_control_line(para, control_index, self.profile.get())
                        .and_then(|index| para.line_segs.get(index))
                        .map(|line| {
                            col_area.y
                                + hwpunit_to_px(
                                    line.vertical_pos
                                        .saturating_add(i32::from(t.outer_margin_top)),
                                    self.dpi,
                                )
                        })
                        .unwrap_or(table_y_start);
                if !table_note_references.is_empty() {
                    if let Some(seg) = control_line_seg_index(para, control_index)
                        .and_then(|index| para.line_segs.get(index))
                    {
                        note_reference::append(
                            tree,
                            col_node,
                            &table_note_references,
                            (
                                tbl_inline_x.unwrap_or(col_area.x + effective_margin)
                                    - hwpunit_to_px(t.outer_margin_left as i32, self.dpi)
                                    - note_advance,
                                table_y_start - hwpunit_to_px(t.outer_margin_top as i32, self.dpi),
                            ),
                            (
                                hwpunit_to_px(seg.line_height, self.dpi),
                                hwpunit_to_px(seg.baseline_distance, self.dpi),
                            ),
                            (page_content.section_index, para_index),
                        );
                    }
                }
                let table_visual_end = if tac_already_rendered_inline {
                    table_y_start + table_visual_height
                } else {
                    self.layout_table(
                        tree,
                        col_node,
                        t,
                        page_content.section_index,
                        styles,
                        *outline_numbering_id,
                        col_area,
                        table_y_start,
                        bin_data_content,
                        mt,
                        0,
                        Some((para_index, control_index)),
                        alignment,
                        None,
                        effective_margin,
                        margin_right,
                        tbl_inline_x,
                        None,
                        Some(para_y_for_table + visible_outer_top_px),
                        outer_host_stored_vpos_hu,
                        allow_para_top_bleed,
                        false,
                        if physical_outer_box_paint_inset {
                            physical_outer_box_paint_inset_y
                        } else {
                            column_top_outer_box_inset_y
                        },
                        ctx.paragraph_float_placements
                            .get(&(para_index, control_index))
                            .map(|p| {
                                (
                                    p.table_left.map(|left| col_area.x + left),
                                    col_area.y + p.table_top,
                                )
                            }),
                        Self::standalone_table_char_border_fill(Some(para), t, styles),
                    )
                };
                // [#4068] 단 맨 위 테두리 보정은 표 실물만 옮긴다 — 뒤 문단은 저장 흐름이
                // 바깥 상자를 이미 계상하므로 흐름 끝에서 되돌린다(hwpspec 35·44·46쪽 다음 표가
                // 정본 그대로). 단, 같은 host 의 다른 표는 이 표 실물 아래에 쌓인다
                // (`rowbreak-problem-pages` 13쪽: 컨트롤 순서상 앞인 TAC 띠(`ci=0`)가 표(`ci=1`)
                // 뒤에 놓이고, 정본에서 표 아랫변 + 바깥 여백 아래다).
                let column_top_outer_box_inset_y = if physical_outer_box_paint_inset {
                    0.0
                } else {
                    column_top_outer_box_inset_y
                };
                let host_stacks_following_table =
                    para.controls.iter().enumerate().any(|(index, control)| {
                        index != control_index && matches!(control, Control::Table(_))
                    });
                let table_flow_end = table_visual_end
                    - physical_outer_box_paint_inset_y
                    - if host_stacks_following_table {
                        0.0
                    } else {
                        column_top_outer_box_inset_y
                    };
                if is_tac {
                    let marker_x = tbl_inline_x.unwrap_or(col_area.x + effective_margin);
                    tree.set_inline_shape_position(
                        page_content.section_index,
                        para_index,
                        control_index,
                        None,
                        marker_x,
                        table_y_start,
                    );
                }
                if let Some(marker_line) = tac_post_f081c_line {
                    push_tac_post_f081c_line(
                        tree,
                        col_node,
                        page_content.section_index,
                        para_index,
                        t,
                        table_y_start,
                        col_area,
                        styles,
                        marker_line,
                        self.dpi,
                    );
                }
                if is_first_empty_para_float_control && !is_tac {
                    let marker_x = tbl_inline_x.unwrap_or(col_area.x + effective_margin);
                    // FullParagraph에서 빈 줄 진행을 생략한 대신, 표와 같은 줄에
                    // host 문단부호를 렌더링한다. 표 뒤 빈 문단은 그대로 남아
                    // 아래쪽 탈출 위치를 제공한다.
                    push_empty_para_end_mark(
                        tree,
                        col_node,
                        para,
                        styles,
                        page_content.section_index,
                        para_index,
                        marker_x,
                        table_y_start + column_top_outer_box_inset_y,
                        self.dpi,
                    );
                }
                table_y_end = table_visual_end;
                // [Task #1841] 자리차지(TopAndBottom) 표 아래에서 host 본문이 재개될 때
                // 표의 바깥 여백 bottom 을 띄운다 (한글 실측: 표 하단→첫 줄 gap =
                // rhwp 10.2pt + outer_bottom 8.5pt = 한글 18.7pt, 결재문서 헤더 표
                // 852HU 계열 — 동작소방서 36385142/관악소방서 36389312).
                let visible_outer_bottom_px = if is_current_visible_para_float {
                    hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                } else {
                    0.0
                };
                // Native HWP5's empty 1×1 RowBreak host has a separate flow
                // box from its minimum painted cell box.  The former layout
                // branch advanced only to `table_visual_end`; a run of 1300HU
                // anchors therefore used the 21.1px padded paint height and
                // discarded the 566HU outer margins, instead of consuming the
                // declared 17.3px height plus both margins (76076 p33). Keep
                // this source contract deliberately narrower than generic
                // empty floats: Square sibling lanes and stored HWPX layout
                // have separate coordinate contracts.
                let empty_reflow_flow_end =
                    (crate::renderer::float_placement::empty_table_host_uses_shared_formatted_box(
                        para,
                        t,
                        ctx.paragraph_float_placements
                            .get(&(para_index, control_index)),
                    ) || (is_current_empty_para_float
                        && is_para_topbottom_float(&t.common)
                        && ctx
                            .paragraph_float_placements
                            .get(&(para_index, control_index))
                            .is_some_and(|placement| {
                                placement.flow
                                    == super::float_placement::ParagraphFloatFlow::NextLine
                            })))
                    .then(|| {
                        ctx.paragraph_float_placements
                            .get(&(para_index, control_index))
                            .map(|placement| col_area.y + placement.occupied_bottom)
                    })
                    .flatten();
                let empty_rowbreak_flow_end = if let Some(end) = empty_reflow_flow_end {
                    // The resolved box has already consumed its outer top.
                    // Its accepted bottom also owns the host's after-space.
                    Some(end)
                } else if self.profile.get().hwp5_stored_pagination_layout()
                    && is_current_empty_para_float
                    && !is_current_empty_square_sibling_float
                    && is_para_topbottom_float(&t.common)
                    && matches!(t.layout_page_break(), TablePageBreak::RowBreak)
                    && t.row_count == 1
                    && t.col_count == 1
                    && t.cells.len() == 1
                {
                    let declared_height_px = hwpunit_to_px(t.common.height as i32, self.dpi);
                    let outer_top_px = hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                    let outer_bottom_px = hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                    Some(
                        (table_y_start + declared_height_px + outer_top_px + outer_bottom_px)
                            .max(table_visual_end - column_top_outer_box_inset_y + outer_bottom_px),
                    )
                } else {
                    None
                };
                // [#9274] host 줄이 닿지 않는 쪽·종이 기준 자리차지 표는 밴드다 — 흐름은 표가
                // 놓인 host 줄만큼만 전진한다(조판 `page_band_below_host` 와 같은 전진량).
                // 조판은 host 줄 전진을 문단의 첫·마지막 배치 표일 때만 쓴다(`order.rs`
                // first/last_placed_table). 쪽 기준 표는 흐름에 참여하는 다른 표가 있으면
                // 첫 배치 표가 아니고, 둘 이상이면 첫·마지막을 겸하지 못한다. 이때 밴드는
                // 흐름을 내리지 않고, host 줄은 그 줄을 소유한 표(TAC 줄 등)가 소비한다.
                let sole_placed_table = para
                    .controls
                    .iter()
                    .filter(|c| matches!(c, Control::Table(_)))
                    .count()
                    == 1;
                let page_band_below_host = if is_tac {
                    None
                } else {
                    self.page_anchored_table_band_below_host(
                        para,
                        control_index,
                        &col_area,
                        table_y_before,
                    )
                };
                y_offset = if let Some((host_top, line_advance)) = below_square {
                    host_top + line_advance
                } else if let Some(line_advance) = page_band_below_host {
                    // 이연된 host 줄(#2813)은 표 뒤 자기 항목으로 흐름을 전진한다.
                    let host_line_item_follows = page_content.column_contents.iter().any(|cc| {
                        cc.items
                            .iter()
                            .skip_while(|item| {
                                !matches!(item, PageItem::Table { para_index: p, control_index: c }
                                    if *p == para_index && *c == control_index)
                            })
                            .any(|item| {
                                matches!(item,
                                    PageItem::PartialParagraph { para_index: p, .. }
                                    | PageItem::FullParagraph { para_index: p }
                                    if *p == para_index)
                            })
                    });
                    if !host_line_item_follows {
                        // host 줄 전진(줄높이 + 줄간격)이 끝 줄간격을 포함한다. 표 뒤 간격
                        // 경로가 같은 줄간격을 다시 더하지 않는다.
                        self.paragraph_spacing_consumed
                            .borrow_mut()
                            .entry((page_content.section_index, para_index))
                            .or_default()
                            .2 = true;
                    }
                    table_y_before
                        + if host_line_item_follows || !sole_placed_table {
                            0.0
                        } else {
                            line_advance
                        }
                } else if is_current_visible_para_float {
                    // 오프셋 안에 글줄이 들어가지 않는 host 는 표 아래에서 글을 잇는다.
                    let mut flow_y = if let Some(placement) = ctx
                        .paragraph_float_placements
                        .get(&(para_index, control_index))
                        .filter(|placement| {
                            placement.split_host_prefix().is_some()
                                || placement.flow
                                    == super::float_placement::ParagraphFloatFlow::CoanchoredTable
                                || (issue2439_visible_host_stack
                                    && placement.flow
                                        == super::float_placement::ParagraphFloatFlow::Exclusion)
                        })
                    {
                        // 앞줄·표·뒤줄 또는 같은 앵커의 흐름 표를 수용한 하단을 쓴다.
                        // 양수 오프셋의 과거 제목 앵커로 다시 되돌리지 않는다.
                        col_area.y + placement.occupied_bottom
                    } else if signed_hwpunit(t.common.vertical_offset) > 0
                        && !crate::renderer::float_placement::visible_host_text_flows_below_offset_float(
                            para,
                            t,
                            paragraphs
                                .get(para_index + 1)
                                .and_then(|next| next.line_segs.first())
                                .map(|seg| seg.vertical_pos),
                            px_to_hwpunit(
                                para_style.map_or(0.0, |style| style.spacing_after),
                                self.dpi,
                            ),
                        )
                    {
                        if issue2439_visible_host_stack {
                            // 연속한 두 표 뒤 호스트 글줄은 바깥 아래 여백에서 시작한다.
                            // 자기 줄간격은 글줄을 배치할 때 한 번 소비한다.
                            table_visual_end + visible_outer_bottom_px
                        } else {
                            table_y_before
                        }
                    } else if self.profile.get().hwpx_stored_layout() {
                        let following_non_positive =
                            has_following_non_positive_visible_float(para, control_index);
                        let inter_float_gap = if following_non_positive {
                            para_line_spacing_px(para, self.dpi)
                        } else {
                            0.0
                        };
                        table_visual_end + inter_float_gap + visible_outer_bottom_px
                    } else {
                        table_y_before.max(table_visual_end + visible_outer_bottom_px)
                    };
                    // [#6312] 글이 있는 host 는 위 분기가 표 밴드만 소비하고 자기
                    // 글줄(lh+ls)을 버린다. 저장 사다리가 그 줄만 증언하고, 표 **뒤**
                    // 같은 문단 텍스트가 흐름을 이미 소비하지 않을 때만 밴드 아래에
                    // 계상한다 — 표 높이는 다시 더하지 않는다(#4090). 표 **앞**
                    // pre-text 는 밴드와 별개라 이 줄을 대체하지 않는다.
                    let host_post_text_exists = {
                        let mut seen_this_table = false;
                        let mut found = false;
                        for cc in &page_content.column_contents {
                            for item in &cc.items {
                                match item {
                                    PageItem::Table {
                                        para_index: item_para,
                                        control_index: item_ctrl,
                                    } if *item_para == para_index
                                        && *item_ctrl == control_index =>
                                    {
                                        seen_this_table = true;
                                    }
                                    PageItem::PartialParagraph {
                                        para_index: item_para,
                                        ..
                                    }
                                    | PageItem::FullParagraph {
                                        para_index: item_para,
                                    } if *item_para == para_index && seen_this_table => {
                                        found = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        found
                    };
                    if !host_post_text_exists {
                        if let Some(line_advance) = stored_visible_anchor_band_host_line_advance_hu(
                            self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout(),
                            para,
                            control_index,
                            paragraphs.get(para_index + 1),
                        ) {
                            flow_y += hwpunit_to_px(line_advance, self.dpi);
                        }
                    }
                    flow_y
                } else if paper_page_square_empty_top.is_some() {
                    table_y_before
                } else if let Some(placement) = ctx
                    .paragraph_float_placements
                    .get(&(para_index, control_index))
                    .filter(|_| {
                        square_band_host_text_in_paragraph_items(
                            paragraphs,
                            para_index,
                            page_content,
                            ctx.paragraph_float_placements,
                        )
                    })
                {
                    // 글 뒤에 놓인 어울림 표 띠는 바깥 아래 여백까지가 조판이 예약한 끝이다.
                    table_y_before.max(col_area.y + placement.occupied_bottom)
                } else if let Some(host_advance_hu) = flanking_host_advance_hu {
                    // 뒤 문단이 표 상자 양옆 차선에서 host 줄 바로 다음에 이어진다(조판과 같은
                    // 판정). 흐름은 host 줄만큼만 전진한다.
                    table_y_before + hwpunit_to_px(host_advance_hu, self.dpi)
                } else if successor_starts_beside_table {
                    // 표 원점 이동은 개체의 배타 영역이다. 표 옆 후속 줄의 흐름을
                    // 표 높이로 덮어쓰기 전에 같은 저장 차선 결과를 소비한다.
                    table_y_before
                } else if table_visual_shift > 0.0 {
                    (table_visual_end - table_visual_shift).max(table_y_before)
                } else if {
                    // [#4533 HWP3] 쪽·용지 기준 표의 배제 영역을 적용할 수 없을 때만 저장 줄 판정으로 돌아간다.
                    let host_lh_px = para
                        .line_segs
                        .iter()
                        .find(|s| s.tag & 0x8000_0000 == 0)
                        .map(|s| hwpunit_to_px(s.line_height, self.dpi));
                    let next_gap_px = paragraphs
                        .get(para_index + 1)
                        .and_then(|np| np.line_segs.first())
                        .zip(para.line_segs.first())
                        .filter(|(ns, hs)| ns.vertical_pos > hs.vertical_pos)
                        .map(|(ns, hs)| hwpunit_to_px(ns.vertical_pos - hs.vertical_pos, self.dpi));
                    let tot = table_visual_end - table_y_before;
                    (self.profile.get().hwp3_native_layout()
                        || (self.profile.get().hwp3_layout()
                            && self.profile.get().hwpx_container()))
                        && !t.common.treat_as_char
                        && matches!(
                            t.common.text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && tot > 1.0
                        && host_lh_px.is_some_and(|lh| lh < tot * 0.25)
                        && next_gap_px.is_some_and(|g| g < tot * 0.25)
                } {
                    table_y_before
                } else if square_reserved_above_gap.is_some() {
                    // [#4533 ⑥] 표는 예약 공간(앵커 위)에 이미 놓였다 — 흐름은
                    // 전진하지 않는다(앵커·후속 문단이 사다리 위치 유지).
                    table_y_before
                } else if empty_square_host_geometry.is_some() {
                    // typeset 과 같이 아래 바깥여백까지 흐름을 전진한다.
                    table_flow_end + hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                } else if !is_tac
                    && tbl_is_square
                    && matches!(t.common.vert_rel_to, VertRelTo::Para)
                    && para_has_non_whitespace_text(para)
                    && signed_hwpunit(t.common.vertical_offset) > 0
                {
                    // 글 있는 문단의 어울림 표도 바깥 상자 아래끝에서 뒤 문단을 잇는다. 저장 줄이
                    // 이를 적는다: 156619225 8쪽 뒤 문단 16398 = 표 아래끝 16258 + 바깥 아래 140.
                    table_flow_end + hwpunit_to_px(i32::from(t.outer_margin_bottom), self.dpi)
                } else {
                    empty_rowbreak_flow_end.unwrap_or(table_flow_end)
                };
                let signed_vertical_offset = signed_hwpunit(t.common.vertical_offset);
                let zero_offset_has_following_coanchored_float = signed_vertical_offset == 0
                    && para.controls.iter().skip(control_index + 1).any(|control| {
                        matches!(control, Control::Table(following)
                            if is_para_topbottom_float(&following.common))
                    });
                if is_current_visible_para_float
                    && (signed_vertical_offset > 0 || zero_offset_has_following_coanchored_float)
                    && table_visual_height > 0.0
                {
                    let table_visual_top = table_visual_end - table_visual_height;
                    if table_visual_end > table_visual_top + 0.5 {
                        // [#2439] offset=0 인 첫 co-anchored 표도 후행 float 가 있으면
                        // exclusion 을 남겨야 한다. 그렇지 않으면 후행 양수-offset 표의
                        // 자연 상단이 첫 표 안에 있어도 #1535 충돌 회피가 보지 못해 두
                        // 표가 겹친다. 단독 zero-offset 표는 기존 flow 누적만 유지한다.
                        // exclusion 하단을 표의 outer_margin_bottom 만큼 늘려, 다음 섹션
                        // 제목(이 zone 을 consult)이 표 아래로 그 여백만큼 띄워지게 한다
                        // (한컴: 섹션 표와 다음 섹션 제목 사이 간격 = 표 아래 외곽여백).
                        let margin_bottom_px =
                            hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                        let placement = ctx
                            .paragraph_float_placements
                            .get(&(para_index, control_index));
                        visible_float_exclusions.push(VisibleFloatExclusion {
                            fixed_textbox: false,
                            top: placement.map_or(table_visual_top, |p| {
                                col_area.y + p.exclusion_top(t, self.dpi)
                            }),
                            bottom: placement.map_or(table_visual_end + margin_bottom_px, |p| {
                                col_area.y + p.occupied_bottom
                            }),
                            owner_para: para_index,
                            owner_table: Some(control_index),
                            blocks_text: true,
                            owner_stored_origin: placement
                                .and_then(|p| p.stored_host_origin)
                                .zip(para.line_segs.first().map(|seg| seg.vertical_pos))
                                .map(|(origin, vpos)| (col_area.y + origin, vpos)),
                        });
                    }
                }
            }
            // [Task #1046 Stage 3 Class B] 표 실제 콘텐츠 하단 기록 — 이후 더해지는
            // 표 뒤 trailing 간격(tac 줄간격/표 아래 간격)을 제외한 값. overflow 검출이
            // 페이지 바닥의 후행 간격을 콘텐츠 초과로 오판하지 않도록 한다.
            self.last_item_content_bottom.set(table_y_end);
            // [Task #1046 Stage 3 Class B 진단] 통째 표 렌더 분해 — 표 시작/끝,
            // para 시작, host before. 동작 불변(게이트).
            if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
                eprintln!(
                    "WHOLE_TABLE_Y: pi={} sec={} tac={} table_y_start={:.1} table_y_end={:.1} table_h={:.1} para_y={:.1} table_y_before={:.1}",
                    para_index, page_content.section_index, is_tac,
                    if let Some((_, iy)) = inline_pos { iy } else { table_y_before },
                    table_y_end,
                    table_y_end - (if let Some((_, iy)) = inline_pos { iy } else { table_y_before }),
                    para_y_for_table, table_y_before,
                );
            }
            // 저장 줄 계획의 pen/advance는 typeset과 동일하다. 표 하단에서 gap을
            // 다시 추측하거나 위아래 여백을 후가산하지 않는다.
            if let Some((placement, end)) = flow_placement
                .and_then(|placement| placement.advance_end.map(|end| (placement, end)))
            {
                self.collect_tac_paragraph_fill(
                    para,
                    composed.get(para_index),
                    styles,
                    col_node,
                    col_area,
                    para_index,
                    control_index,
                    para_y_for_table,
                    col_area.y + end,
                    (!self.profile.get().session_edited()).then_some(col_area.y + placement.y),
                );
                return TableControlOut {
                    y_offset: col_area.y + end,
                    tac_seg_applied: true,
                    para_float_lane_info,
                    early_return: Some((col_area.y + end, true)),
                };
            }
            // ── TAC 표: 줄간격 처리 ──
            // layout_table 반환값(표 하단)에 line_spacing을 더하여 다음 표 시작 y 결정
            if is_tac {
                // [#4531] control_index 를 seg 인덱스로 그대로 쓰면 비가시 컨트롤
                // (secd/cold/책갈피)이 낀 문단에서 어긋난다('hwpdf cycle#3' 폴백이
                // 알던 그 함정 — 규제영향분석서 코호트의 근인). 컨트롤의 텍스트 위치를
                // seg.text_start 경계(char_offsets 로 같은 좌표계 환산)에 사영해 실제
                // 줄 seg 를 찾는다. 해석 불가 시 기존 값 유지.
                // HWPX 계산-lineseg 는 저장 사다리가 아니라 이 사영이 성립하지 않는다
                // — hwp5 네이티브 프로파일에서만 교정한다(56734607.hwpx 신규 회귀 실측).
                // 원본 HWPX 의 저장 줄도 같은 사다리다. 합성 줄이 섞이지 않은 문단만
                // 사영한다(#8969: 앞 글줄 + 표 두 줄 문단에서 첫 표가 둘째 표 줄을 보고
                // 줄간격을 잃었다).
                let stored_hwpx_ladder = self.profile.get().hwpx_stored_layout()
                    && !para.line_segs.is_empty()
                    && para.line_segs.iter().all(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    });
                let seg_idx =
                    if self.profile.get().hwp5_stored_pagination_layout() || stored_hwpx_ladder {
                        control_line_seg_index(para, control_index).unwrap_or(control_index)
                    } else {
                        control_index
                    };
                let tac_count_total = para
                    .controls
                    .iter()
                    .filter(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                    .count();
                let tac_idx_current = para
                    .controls
                    .iter()
                    .take(control_index + 1)
                    .filter(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                    .count();
                // TAC 표 사이에 non-TAC 표가 있는지 확인
                let has_non_tac_between = para
                    .controls
                    .iter()
                    .skip(control_index + 1)
                    .take_while(|c| !matches!(c, Control::Table(t) if t.common.treat_as_char))
                    .any(|c| matches!(c, Control::Table(t) if !t.common.treat_as_char));
                if tac_idx_current < tac_count_total && !has_non_tac_between {
                    // 다음 TAC가 있으면: vpos 차이분만 추가 (= line_spacing)
                    // 이후 tac_seg_applied 경로의 line_spacing 추가를 스킵하기 위해
                    // 여기서 직접 return (spacing_after/line_spacing 이중 적용 방지)
                    if let (Some(seg), Some(next_seg)) =
                        (para.line_segs.get(seg_idx), para.line_segs.get(seg_idx + 1))
                    {
                        let gap = next_seg
                            .vertical_pos
                            .saturating_sub(seg.vertical_pos.saturating_add(seg.line_height));
                        // 두 표가 각자의 저장 줄을 정확히 소유하면 그 줄 높이는 위·아래
                        // 바깥 여백을 담는다. 같은 문단의 다음 TAC 표는 넘겨받은 y 를 그대로
                        // 원점으로 쓰므로, 이 표의 아래 여백과 다음 표의 위 여백까지 넘긴다
                        // (#8969, 36400485 2쪽: 둘째 표가 저장 줄보다 5.6px 위).
                        let next_owned_margin_top =
                            crate::renderer::composer::stored_owned_tac_line(para, control_index)
                                .filter(|&(owner, _)| owner == seg_idx)
                                .and_then(|_| {
                                    para.controls
                                .iter()
                                .enumerate()
                                .skip(control_index + 1)
                                .find(|(_, c)| {
                                    matches!(c, Control::Table(next) if next.common.treat_as_char)
                                })
                                })
                                .and_then(|(next_index, next)| {
                                    let Control::Table(next) = next else {
                                        return None;
                                    };
                                    crate::renderer::composer::stored_owned_tac_line(
                                        para, next_index,
                                    )
                                    .filter(|&(owner, _)| owner == seg_idx + 1)
                                    .map(|_| next.outer_margin_top)
                                });
                        let owned_margins = next_owned_margin_top.map_or(0, |next_top| {
                            i32::from(t.outer_margin_bottom) + i32::from(next_top)
                        });
                        y_offset += hwpunit_to_px(gap + owned_margins, self.dpi);
                    }
                    return TableControlOut {
                        y_offset,
                        tac_seg_applied,
                        para_float_lane_info,
                        early_return: Some((y_offset, true)),
                    };
                } else {
                    // 마지막 TAC: line_end 보정 (vpos 기반)
                    // 표 실제 하단을 상한으로 clamp (ls는 이후 TAC seg handling에서 추가)
                    if let Some(seg) = para.line_segs.get(seg_idx) {
                        let line_end = para_y_for_table
                            + hwpunit_to_px(seg.vertical_pos + seg.line_height, self.dpi);
                        // 글앞/글뒤(overlay) + tac 표: 표 시각은 종이층 절대 배치라
                        // table_y_end 가 흐름을 따라오지 않는다. tac 는 앵커 줄에 통합되고
                        // (#539) 한글도 그 줄 높이만큼 전진한다(148720174 2쪽 사다리:
                        // 표 43940 + th 7348 + gap 400 = 다음 문단 51688 실측). clamp 와
                        // max_correction 이 이 전진을 막아 후속 문단이 표 위로 91px
                        // 겹치던 결함 — overlay tac 는 앵커 줄 top + 저장 줄 높이로 전진한다
                        // (line_end 의 seg.vertical_pos 는 누적 vpos 라 여기선 못 쓴다).
                        let overlay_tac = matches!(
                            t.common.text_wrap,
                            crate::model::shape::TextWrap::InFrontOfText
                                | crate::model::shape::TextWrap::BehindText
                        );
                        // 저장 소유 줄과 실제 표 외곽이 같은 프레임으로 닫혔다.
                        // 표 pen은 문단 앞 간격과 위 바깥여백을 이미 소비했다.
                        // 문단 원점에서 인증하면 앞 간격이 있는 정상 프레임도 거부한다.
                        // 이 하단을 사다리 target으로 다시 키우면 이미 소비한 상하
                        // 바깥여백을 중복한다. 줄간격과 아래 여백은 뒤 경로가 한 번 소비한다.
                        let owned_stored_tac_frame = !overlay_tac
                            && !self.profile.get().session_edited()
                            && !para.stored_text_partition_is_dirty()
                            && !para.cell_format_vpos_dirty
                            && !para_has_non_whitespace_text(para)
                            && para.line_segs.len() == 1
                            && seg.tag
                                & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                            && t.caption.is_none()
                            && t.common.height < 0x8000_0000
                            && i64::from(seg.line_height)
                                == i64::from(t.common.height)
                                    + i64::from(t.outer_margin_top)
                                    + i64::from(t.outer_margin_bottom)
                            && (table_y_end
                                - table_y_before
                                - hwpunit_to_px(t.common.height as i32, self.dpi))
                            .abs()
                                <= self.dpi / 7200.0;
                        if owned_stored_tac_frame {
                            y_offset = table_y_end;
                        } else if overlay_tac {
                            // 저장 lh(th)는 **외곽여백 상·하를 이미 포함**한다(#521 정의
                            // lh = om_top + cell_h + om_bottom; 민간위탁 실측 13045 =
                            // 285 + 12480 + 280). 흐름에는 om_top 이 선가산되고 #521 이
                            // om_bottom 을 후가산하므로 그대로 두면 표당 om 상하합만큼
                            // 밀린다(#4531 코호트 ① +7.6px/표 실측). 기준을 선가산 전
                            // (para_y)으로 되돌리고 om_bottom 을 선공제해 순전진을
                            // **sb + th + ls** 로 맞춘다 — 사다리 vpos 는 다음 문단의
                            // sb 까지 포함하므로 호스트 문단의 sb 는 살려야 한다
                            // (1차 시도에서 base 롤백이 sb 까지 지워 규제영향분석서
                            // 코호트가 반증: 심의소위 실측 33210 = th 30250 + gap 960
                            // + host sb 2000). 다중 seg 호스트(표 앞 자기 줄 보유)는
                            // para_y 가 앵커 줄 top 이 아니므로 기존 기준을 유지한다.
                            let om_px = hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                            let ls_px = hwpunit_to_px(seg.line_spacing.max(0), self.dpi);
                            // **사다리-국소 판별자**: sb 를 사다리가 품는지(심의소위) 안
                            // 품는지(민간위탁 p6)는 같은 문서 안에서도 갈린다 — 스타일로
                            // 추정하지 않고, 다음 문단 저장 vpos 와의 델타에서 "다음
                            // 문단이 스스로 더할 style-sb"와 이 분기 뒤의 사후가산
                            // (ls·om_bottom)만 빼서 목표를 구성한다. 구성상 다음 줄
                            // top == 호스트 줄 top + 사다리 델타가 되어 관습과 무관하게
                            // 정확하다. 되돌아감·값 부재는 th 기반 기본식으로 폴백.
                            let ladder_target =
                                if !self.profile.get().hwp5_stored_pagination_layout() {
                                    None
                                } else {
                                    // 앵커 줄 뒤에 같은 문단의 줄이 남아 있으면 그 줄이 사다리의
                                    // 다음 칸이다. 다음 문단까지의 델타는 남은 줄을 이미 품어
                                    // 뒤에서 그 줄을 배치할 때 한 번 더 전진한다(#10861).
                                    para.line_segs
                                        .get(seg_idx + 1)
                                        .map(|ns| (0.0, ns))
                                        .or_else(|| {
                                            paragraphs.get(para_index + 1).and_then(|np| {
                                                np.line_segs.first().map(|ns| {
                                                    let next_sb = styles
                                                        .para_styles
                                                        .get(np.para_shape_id as usize)
                                                        .map(|ps| ps.spacing_before.max(0.0))
                                                        .unwrap_or(0.0);
                                                    (next_sb, ns)
                                                })
                                            })
                                        })
                                        .filter(|(_, ns)| {
                                            ns.vertical_pos > seg.vertical_pos
                                                && ns.vertical_pos - seg.vertical_pos
                                                    < seg.line_height.saturating_mul(4).max(160_000)
                                        })
                                        .map(|(next_sb, ns)| {
                                            let om_top_px =
                                                hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                                            tac_table_y_before - om_top_px.max(0.0)
                                                + hwpunit_to_px(
                                                    ns.vertical_pos - seg.vertical_pos,
                                                    self.dpi,
                                                )
                                                - next_sb
                                                - ls_px
                                                - om_px.max(0.0)
                                        })
                                };
                            if let Some(target) = ladder_target {
                                // 사다리 신뢰 시 방향 무관 직접 설정 — 표 시각 전진이
                                // 사다리보다 컸던 것이 바로 결함이므로 상향 가드를 두면
                                // 교정이 무력화된다(민간위탁 실측).
                                y_offset = target;
                            } else {
                                let base = if para.line_segs.len() == 1 {
                                    para_y_for_table
                                } else {
                                    tac_table_y_before
                                };
                                let anchor_line_end = base
                                    + hwpunit_to_px(seg.line_height, self.dpi)
                                    - om_px.max(0.0);
                                if anchor_line_end > y_offset {
                                    y_offset = anchor_line_end;
                                }
                            }
                        } else if let Some((_, line_height)) = (inline_pos.is_none()
                            && flow_placement.is_none()
                            && !self.profile.get().session_edited()
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout()))
                        .then(|| {
                            text_dominant_empty_tac_line(para, control_index, t, None, self.dpi)
                        })
                        .flatten()
                        .filter(|(lead, _)| {
                            (table_y_end
                                - tac_table_y_before
                                - lead
                                - hwpunit_to_px(t.common.height as i32, self.dpi))
                            .abs()
                                <= 0.5
                        }) {
                            // 글자 높이가 정한 줄은 표 아래끝이 아니라 저장 줄 끝까지 점유한다.
                            // 줄간격은 뒤의 TAC 줄 처리가 한 번 더한다. 저장 줄 높이는 위·아래
                            // 바깥 여백을 이미 담으므로 선가산한 위 여백과 뒤에서 더할 아래
                            // 여백(#521)을 뺀다.
                            y_offset = tac_table_y_before + line_height
                                - hwpunit_to_px(
                                    i32::from(t.outer_margin_top)
                                        + i32::from(t.outer_margin_bottom),
                                    self.dpi,
                                );
                        } else {
                            let clamped = line_end.min(table_y_end);
                            let max_correction =
                                hwpunit_to_px(seg.line_spacing * 2 + 1000, self.dpi);
                            if clamped > y_offset && (clamped - y_offset) <= max_correction {
                                y_offset = clamped;
                            }
                            // [#4533 HWP3] 서식 코호트(영월군 20099369·채권조서
                            // 20117321 등 5+건): 저장 앵커 lh(1000u)가 표(397px)를
                            // 안 품는 tac 표에서 typeset 은 저장 스텝(#2373)을
                            // 따르는데 layout 만 렌더 표높이로 전진해 조판·렌더가
                            // 갈라진다 — 영월군 실측 typeset diff 0.0 vs layout
                            // +388, 후속 38줄이 typeset 예산 밖(쪽 밖)으로. 저장
                            // 델타가 정상이고 발산 >2px 면 사다리 스텝으로 맞춘다.
                            // HWP5 는 같은 식이 2중 반증(여가부·규제영향분석서
                            // 코호트 — 한글이 문서별 반대 진실)이라 HWP3 계보
                            // (직파싱 + 변환본 — 왕복 등식 유지) 한정. ls 는 이후 TAC seg handling 이 후가산하므로
                            // 선공제한다.
                            // 변환본(HWP3→HWPX/HWP5, /RhwpHwp3Origin 마커 =
                            // hwp3_layout)도 같은 스텝을 밟아야 render-diff 왕복
                            // 등식이 성립한다(hwp3-sample p7 14.9px OVER 실측).
                            // 자기일관 변환본(1892 계열)은 발산 0 이라 무동작.
                            // 외부 재정렬의 저장 원점은 실제 표 줄을 소유하지 않는다.
                            if !self.profile.get().hwp3_external_realign()
                                && (self.profile.get().hwp3_native_layout()
                                    || self.profile.get().hwp3_layout())
                                && hwpunit_to_px(seg.line_height, self.dpi) < table_visual_height
                            {
                                if let Some((np, ns)) = paragraphs
                                    .get(para_index + 1)
                                    .and_then(|np| np.line_segs.first().map(|ns| (np, ns)))
                                    .filter(|(_, ns)| {
                                        ns.vertical_pos > seg.vertical_pos
                                            && ns.vertical_pos - seg.vertical_pos
                                                < seg.line_height.saturating_mul(4).max(160_000)
                                    })
                                {
                                    let ls_px = hwpunit_to_px(seg.line_spacing.max(0), self.dpi);
                                    // 다음 문단이 스스로 더할 style-sb 는 사다리
                                    // 델타에 이미 들어 있으므로 선공제한다(채택된
                                    // ③식과 동일 구성 — 누락 시 서식27 계열이
                                    // +15~19px 잔여로 신규 2건 발생 실측).
                                    let next_sb = styles
                                        .para_styles
                                        .get(np.para_shape_id as usize)
                                        .map(|ps| ps.spacing_before.max(0.0))
                                        .unwrap_or(0.0);
                                    // 저장 줄이 단일 표의 바깥 상자를 소유하면 사다리의
                                    // 원점은 테두리가 아니라 여백 전 pen이다. 선가산한
                                    // 위 여백과 아래에서 후가산할 아래 여백을 제외해야
                                    // 측정의 lh+ls와 실제 전진이 같은 줄을 한 번 소비한다.
                                    let owned_outer_line =
                                        matches!(para.controls.as_slice(), [Control::Table(_)])
                                            && crate::renderer::composer::stored_first_tac_line(
                                                para,
                                            )
                                            .is_some_and(|owned| std::ptr::eq(owned, seg));
                                    let pending_outer_margins =
                                        hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                                            .max(0.0)
                                            + if flow_placement.is_some() || owned_outer_line {
                                                hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                                                    .max(0.0)
                                            } else {
                                                0.0
                                            };
                                    let target = tac_table_y_before
                                        + hwpunit_to_px(
                                            ns.vertical_pos - seg.vertical_pos,
                                            self.dpi,
                                        )
                                        - ls_px
                                        - next_sb
                                        - pending_outer_margins;
                                    if owned_outer_line || (y_offset - target).abs() > 2.0 {
                                        y_offset = target;
                                    }
                                }
                            }
                        }
                    }
                }
                tac_seg_applied = true;
            }
            // ── 어울림 문단 렌더링 ──
            // 후속 wrap 문단이 없어도 호스트 본문이 표 옆에 wrap되어야 하므로
            // wrap_around_paras 비어 있어도 호출 (Task #295: pi=27 자가 wrap 누락 수정)
            let split_host_text_owned_by_fragments = page_content.column_contents.iter().any(|column| {
                column.items.iter().any(|item| {
                    matches!(item, PageItem::PartialParagraph { para_index: owner, start_line, end_line }
                        if *owner == para_index
                            && explicitly_split_stored_square_host(para, *start_line, *end_line))
                })
            }) || square_band_host_text_in_paragraph_items(
                paragraphs,
                para_index,
                page_content,
                ctx.paragraph_float_placements,
            );
            // host 글은 문단이 열린 쪽에 한 번 그린다. 먼저 선언된 어울림 표의 시작이 이 쪽에
            // 없으면 문단은 앞 쪽에서 열렸고 글도 거기에 그려졌다.
            let host_opened_on_earlier_page = para.controls[..control_index]
                .iter()
                .enumerate()
                .any(|(index, control)| {
                    matches!(control, Control::Table(earlier)
                        if !earlier.common.treat_as_char
                            && matches!(earlier.common.text_wrap, TextWrap::Square)
                            && matches!(earlier.common.vert_rel_to, VertRelTo::Para))
                        && !page_content
                            .column_contents
                            .iter()
                            .flat_map(|column| &column.items)
                            .any(|item| match item {
                                PageItem::Table {
                                    para_index: owner,
                                    control_index: ci,
                                } => *owner == para_index && *ci == index,
                                PageItem::PartialTable {
                                    para_index: owner,
                                    control_index: ci,
                                    is_continuation,
                                    ..
                                } => *owner == para_index && *ci == index && !is_continuation,
                                _ => false,
                            })
                });
            let split_host_text_owned_by_fragments =
                split_host_text_owned_by_fragments || host_opened_on_earlier_page;
            let table_is_square =
                matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square);
            if !is_tac && table_is_square {
                // 저장 줄이 없는 host 는 첫 줄 cs/sw 가 없어 띠 폭이 0 이 된다 —
                // 표 기하로 띠를 도출한다(typeset 흐름 전진과 같은 helper).
                let no_lineseg_band = crate::renderer::no_lineseg_square_table_host_band(
                    para,
                    px_to_hwpunit(col_area.width, self.dpi),
                );
                let (wrap_cs, wrap_sw) = no_lineseg_band.unwrap_or_else(|| {
                    para.line_segs
                        .first()
                        .map_or((0, 0), |s| (s.column_start, s.segment_width))
                });
                // 저장 줄도 띠도 없으면 host 글자는 표 아래 post-text 로 그린다(위 PartialParagraph).
                // 쪽·종이 기준 표의 host 글자는 표 아래로 가지 않으므로(#7548) 저장 host 와
                // 같이 여기서 그린다 — typeset 의 표 앞 글자 분류와 같은 판정.
                let paint_host_text_in_band = no_lineseg_band.is_some()
                    || para.line_segs.iter().any(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    })
                    || (crate::renderer::is_no_lineseg_visible_text_host(para)
                        && !crate::renderer::no_lineseg_host_text_flows_below_square_table(
                            para,
                            px_to_hwpunit(col_area.width, self.dpi),
                        ));
                let wrap_text_x = col_area.x + hwpunit_to_px(wrap_cs, self.dpi);
                let wrap_text_width = hwpunit_to_px(wrap_sw, self.dpi);
                // [Task #1745] 텍스트 혼합 anchor: 후속 어울림 문단 띠는 표 geometry 로.
                //
                // [#3820 Stage 72] 빈 host의 우측 Square 표는 host LINE_SEG가 전폭인
                // 반면 다음 문단이 표 왼쪽 띠를 저장한다. typeset은 이미 같은 helper로
                // 해당 문단을 WrapAroundPara로 흡수하므로, layout도 동일한 strip을 써야
                // 한다. 여기서 host의 전폭을 fallback으로 쓰면 prefix가 표 옆이 아닌
                // 전폭 compose 경로에 남아 paint되지 않는다(issue4090 p5/p7/p15/p17).
                let strip = crate::renderer::stored_empty_square_successor_strip(
                    para,
                    paragraphs.get(para_index + 1),
                    px_to_hwpunit(col_area.width, self.dpi),
                )
                // 조판(`post_flow`)과 같은 순서로 글자 있는 host 의 표 왼쪽 띠를 쓴다.
                .or_else(|| {
                    crate::renderer::text_anchor_square_table_left_strip(
                        para,
                        paragraphs.get(para_index + 1),
                    )
                })
                .or_else(|| crate::renderer::text_anchor_square_table_strip(para))
                .or_else(|| {
                    crate::renderer::empty_host_square_table_left_strip(
                        para,
                        px_to_hwpunit(col_area.width, self.dpi),
                    )
                })
                .or(no_lineseg_band);
                let (strip_x, strip_width) = strip
                    .map(|(cs, sw)| {
                        (
                            col_area.x + hwpunit_to_px(cs, self.dpi),
                            hwpunit_to_px(sw, self.dpi),
                        )
                    })
                    .unwrap_or((wrap_text_x, wrap_text_width));
                // 문단 테두리는 실제 출력한 표 조각의 오른쪽 끝을 소비한다.
                let tbl_x_right = paragraph_border::rendered_table_right_edge(
                    col_node,
                    page_content.section_index,
                    para_index,
                    control_index,
                );
                let host_plan = ctx
                    .inline_flow_plans
                    .get(&para_index)
                    .filter(|plan| plan.square_host_control == Some(control_index));
                if let Some(plan) = host_plan {
                    self.layout_inline_flow_plan(
                        tree,
                        col_node,
                        para,
                        styles,
                        col_area,
                        page_content.section_index,
                        para_index,
                        bin_data_content,
                        measured_tables,
                        plan,
                    );
                    // A Square object owns an exclusion, while this cursor
                    // follows the shared host text rows, including successors
                    // that can continue beside the object.
                    y_offset = col_area.y + plan.end;
                }
                // The column reserve already includes the stored title origin.
                // The host is painted here (not by its PartialParagraph item),
                // so do not consume its spacing before a second time.
                let stored_host_origin = (*zone_column_count > 1)
                    .then(|| {
                        super::float_placement::stored_square_top_band(
                            para,
                            &para.controls[control_index],
                            &layout.body_area,
                            self.dpi,
                        )
                        .filter(|bottom| {
                            para.line_segs.first().is_some_and(|line| {
                                line.vertical_pos
                                    == px_to_hwpunit(bottom - layout.body_area.y, self.dpi)
                            })
                        })
                    })
                    .flatten();
                let host_flow_end = self.layout_wrap_around_paras(
                    tree,
                    col_node,
                    paragraphs,
                    composed,
                    styles,
                    col_area,
                    page_content.section_index,
                    para_index,
                    wrap_around_paras,
                    stored_host_origin
                        .unwrap_or_else(|| below_square.map_or(table_y_before, |(top, _)| top)),
                    stored_host_origin.map(|_| 0.0),
                    // 표 옆 차선의 흐름 커서는 표 위끝에 머문다. 옆 문단 범위는 표 아래끝이다.
                    if successor_starts_beside_table {
                        y_offset.max(table_y_end)
                    } else {
                        y_offset
                    },
                    wrap_text_x,
                    wrap_text_width,
                    strip_x,
                    strip_width,
                    host_plan.is_none()
                        && !split_host_text_owned_by_fragments
                        && paint_host_text_in_band,
                    0.0,
                    bin_data_content,
                    tbl_x_right,
                );
                if let Some(end) = host_flow_end
                    .filter(|_| flanking_host_advance_hu.is_none() && below_square.is_none())
                {
                    // 점유 하단과 다음 흐름 끝은 다르다. 실제 글줄이 소비한
                    // 마지막 줄간격·문단 뒤 간격을 재계산하거나 다시 더하지 않는다.
                    y_offset = y_offset.max(end);
                }
                // [#1218] 어울림(Square) 호스트 본문이 표보다 길면 커서를 본문 하단까지
                // 전진시킨다. 그렇지 않으면 다음 단락이 표 하단(=현재 y_offset)에서 시작해
                // 표보다 아래로 내려온 본문 줄과 겹친다(3-09월_교육_통합_2023 4쪽 문26).
                // 본문 ≤ 표 인 기존 다수 케이스는 host_text_bottom ≤ y_offset 이라 불변.
                if let Some(comp) = composed.get(para_index).filter(|_| {
                    host_flow_end.is_none()
                        && host_plan.is_none()
                        && !split_host_text_owned_by_fragments
                        && flanking_host_advance_hu.is_none()
                        && below_square.is_none()
                }) {
                    let mut text_h = 0.0;
                    let mut last_ls = 0.0;
                    for line in &comp.lines {
                        let lh = hwpunit_to_px(line.line_height, self.dpi);
                        let ls = hwpunit_to_px(line.line_spacing, self.dpi);
                        text_h += lh + ls;
                        last_ls = ls;
                    }
                    // 마지막 줄의 trailing line_spacing 은 본문 하단에서 제외(height_for_fit 정합).
                    let host_text_bottom = table_y_before + (text_h - last_ls).max(0.0);
                    if host_text_bottom > y_offset {
                        y_offset = host_text_bottom;
                    }
                }
                if flanking_host_advance_hu.is_some() || below_square.is_some() {
                    // host 줄의 저장 전진량은 줄간격까지 지난 다음 흐름 원점이다. 표 뒤 간격
                    // 경로가 host 의 끝 줄간격·문단 뒤 간격을 다시 더하지 않는다.
                    let mut consumed = self.paragraph_spacing_consumed.borrow_mut();
                    let entry = consumed
                        .entry((page_content.section_index, para_index))
                        .or_default();
                    entry.1 = true;
                    entry.2 = true;
                }
                // [#6128] host 뿐 아니라 **뒤따르는 어울림 문단**도 표보다 아래까지
                // 내려올 수 있다. 그 문단들은 저장 vpos 로 배치되는데(아래 띠 경로),
                // 흐름은 표 바닥에서 멈춰 다음 일반 문단이 그 줄 위에 겹쳐 그려졌다
                // (156653004 4쪽: "산·학·관 관계자 400명 내외*" 둘째 줄 위에
                // "* 대통령실 …"). 조판(typeset)은 같은 계약을
                // `extend_square_band_to_source_bottom` 으로 이미 갖고 있다 —
                // 페인트도 같은 저장 좌표로 흐름을 끌어올린다.
                if let Some(wrap_bottom) = Self::square_wrap_paras_source_bottom(
                    paragraphs,
                    wrap_around_paras,
                    para_index,
                    self.dpi,
                ) {
                    let wrap_text_bottom = table_y_before + wrap_bottom;
                    if wrap_text_bottom > y_offset {
                        y_offset = wrap_text_bottom;
                        // 띠 문단의 저장 줄 끝은 마지막 줄간격과 문단 경계 간격까지 지난
                        // 다음 흐름 원점이다. host 의 뒤 간격·끝 줄간격을 다시 더하지 않는다.
                        let mut consumed = self.paragraph_spacing_consumed.borrow_mut();
                        let entry = consumed
                            .entry((page_content.section_index, para_index))
                            .or_default();
                        entry.1 = true;
                        entry.2 = true;
                    }
                }
            }
        }
        // [#5701] 자리차지(TopAndBottom) 표 host 의 저장 사다리가 문단 **내부**
        // 에서 되감기면(법무부 연구용역보고서 p76 pi485: 63298→21050 — 한글이
        // 표 뒤에서 쪽을 끊은 흔적) vpos-델타 기반 흐름 전진이 0 으로 붕괴해,
        // 표가 430px 를 페인트하고도 y 가 쪽 상단에 남아 후속 문단(pi486)이
        // 표 위에 겹쳐 그려진다(r=1.00 이중 페인트). 페인트된 콘텐츠 하단을
        // 흐름 하한으로 삼는다 — 되감긴 host 한정이라 정상 자리차지 표의
        // 전진 회계는 불변이다.
        if matches!(
            para.controls.get(control_index),
            Some(Control::Table(tbl))
                if !tbl.common.treat_as_char
                    && matches!(
                        tbl.common.text_wrap,
                        crate::model::shape::TextWrap::TopAndBottom
                    )
        ) && para
            .line_segs
            .iter()
            .filter(|s| s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            .map(|s| s.vertical_pos)
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| w[1] < w[0] && w[0] > 5000)
        {
            let painted_bottom = self.last_item_content_bottom.get();
            if painted_bottom.is_finite() && painted_bottom > y_offset {
                y_offset = painted_bottom;
            }
        }
        if std::env::var("RHWP_DIAG_5701").is_ok() {
            eprintln!(
                "DIAG5701_TBL_EXIT pi={} y_out={:.1} content_bottom={:.1}",
                para_index,
                y_offset,
                self.last_item_content_bottom.get(),
            );
        }
        TableControlOut {
            y_offset,
            tac_seg_applied,
            para_float_lane_info,
            early_return: None,
        }
    }

    /// Table PageItem 레이아웃 (layout_column_item에서 분리)
    #[allow(clippy::too_many_arguments)]
    fn layout_table_item(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        para_start_y: &mut std::collections::HashMap<usize, f64>,
        para_float_lanes: &mut ParaFloatLanes,
        visible_float_exclusions: &mut Vec<VisibleFloatExclusion>,
        para_index: usize,
        control_index: usize,
        ctx: &ColumnItemCtx,
        mut y_offset: f64,
    ) -> (f64, bool) {
        let ColumnItemCtx {
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            measured_tables,
            layout,
            col_area,
            outline_numbering_id,
            multi_col_width,
            prev_tac_seg_applied,
            wrap_around_paras,
            wrap_anchors,
            ..
        } = ctx;
        // 표 앵커 문단의 y 위치 등록
        // TAC 표: 이전 TAC가 y_offset을 진행시킨 경우 갱신 (같은 문단 TAC+블록 구조)
        // 비-TAC 표: 문단 시작 y를 유지 (각 표가 독립적으로 vert offset 기준 배치)
        let is_current_tac = paragraphs
            .get(para_index)
            .and_then(|p| p.controls.get(control_index))
            .map(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
            .unwrap_or(false);
        let is_current_empty_square_sibling_float = paragraphs
            .get(para_index)
            .is_some_and(para_is_empty_square_sibling_table_anchor);
        let tac_line_fits_above_offset_float = paragraphs
            .get(para_index)
            .is_some_and(|para| host_line_fits_above_offset_float(para, control_index, self.dpi));
        let deferred_empty_float_anchor_y = paragraphs.get(para_index).and_then(|host| {
            host.controls
                .get(control_index)
                .and_then(|control| match control {
                    Control::Table(table)
                        if paragraphs.get(para_index + 1).is_some_and(|following| {
                            empty_offset_float_deferred_text_ladder_hu(host, table, following)
                                .is_some()
                        }) =>
                    {
                        host.line_segs
                            .iter()
                            .find(|seg| {
                                seg.tag
                                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    == 0
                            })
                            .map(|seg| col_area.y + hwpunit_to_px(seg.vertical_pos, self.dpi))
                    }
                    _ => None,
                })
        });
        // #7333: 글앞 장식 도형 뒤의 TAC 화면표는 도형이 붙은 첫 저장 줄이 아니라
        // 표 제어문자가 놓인 줄의 `vpos`에서 시작한다. 앞선 글앞 도형은 첫 저장 줄을
        // 기준으로 별도 배치하므로 문단 원점(`para_start_y`)은 그대로 두고 표만
        // 소유 줄로 내린다. 표 줄이 실제 table frame을 품는 경우에만 채택해 #4622의
        // 가시 개체 이중 가산 반증을 피한다.
        let tac_in_front_decoration_line_shift = paragraphs.get(para_index).and_then(|para| {
            let Control::Table(table) = para.controls.get(control_index)? else {
                return None;
            };
            if !self.profile.get().hwp5_stored_pagination_layout()
                || !table.common.treat_as_char
                || !tac_has_only_in_front_decoration_shapes_before(para, control_index)
            {
                return None;
            }
            // 저장 줄 차이는 문단 원점에서 표 줄까지의 거리다. 같은 문단의 앞 글줄을 이 쪽에서
            // 이미 그렸으면 흐름이 그 줄만큼 전진해 표 줄 위에 있으므로 다시 더하지 않는다
            // (05037 1쪽 문단 7: 「…귀하」 줄 뒤 표 줄 — 한/글 2020 Print 표 위끝 = 저장 줄
            // 18367 + 바깥 위 283, 거리를 두 번 더하면 18.3px 아래).
            let owned_line = control_line_seg_index(para, control_index)?;
            let host_text_drawn = page_content.column_contents.iter().any(|cc| {
                cc.items.iter().any(|item| {
                    matches!(item, PageItem::PartialParagraph { para_index: pi, start_line: 0, end_line }
                        if *pi == para_index && *end_line == owned_line)
                })
            });
            if host_text_drawn {
                return None;
            }
            let first = para.line_segs.first()?;
            let owned = para
                .line_segs
                .get(control_line_seg_index(para, control_index)?)?;
            if owned.line_height < signed_hwpunit(table.common.height) {
                return None;
            }
            let delta_hu = owned
                .vertical_pos
                .saturating_sub(first.vertical_pos)
                .saturating_sub(table.outer_margin_top as i32);
            (delta_hu > 0).then(|| hwpunit_to_px(delta_hu as i32, self.dpi))
        });
        if is_current_tac {
            if let Some(start) = para_start_y.get(&para_index) {
                if let Some(distance) = paragraphs.get(para_index).and_then(|para| {
                    crate::renderer::float_placement::offset_float_before_inline_line_hu(
                        para,
                        paragraphs.get(para_index + 1),
                        self.dpi,
                    )
                }) {
                    y_offset = y_offset.max(start + hwpunit_to_px(distance, self.dpi));
                }
            }
        }
        // 머리 표 아래에 저장된 host 줄의 글자처럼 취급한 표는 조판과 같은 저장 줄 위끝에서 시작한다.
        // 앞 표의 pen 은 표의 바깥 아래 여백을 지나지 않는다.
        if is_current_tac
            && para_start_y
                .get(&para_index)
                .is_some_and(|start| (start - col_area.y).abs() <= 0.5)
        {
            if let Some(top) = paragraphs.get(para_index).and_then(|para| {
                crate::renderer::float_placement::stored_inline_host_line_top_below_float(
                    para,
                    paragraphs.get(para_index + 1),
                )
            }) {
                y_offset = y_offset.max(col_area.y + hwpunit_to_px(top, self.dpi));
            }
        }
        let y_offset_before_tac_in_front_decoration_shift = y_offset;
        if let Some(shift) = tac_in_front_decoration_line_shift {
            y_offset += shift;
        }
        if let Some(anchor_y) = deferred_empty_float_anchor_y {
            // typeset가 다음 계산 본문을 표보다 먼저 배치해도 표는 host의 저장 anchor에
            // 남겨야 한다. 그렇지 않으면 표까지 본문 높이만큼 함께 아래로 이동한다.
            para_start_y.insert(para_index, anchor_y);
        } else if let Some(existing_y) = para_start_y.get(&para_index) {
            // 앞 호스트 조각의 문단 원점은 뒤 개체 줄의 pen과 별개다.
            // 확정한 줄 프레임은 표 배치가 직접 소비하며 공동 앵커를 다시 쓰지 않는다.
            if tac_in_front_decoration_line_shift.is_none()
                && is_current_tac
                && !ctx
                    .inline_placements
                    .get(&(para_index, control_index))
                    .is_some_and(|placement| placement.owns_vertical_frame())
                && self.table_push_floor.get().is_none()
                && y_offset > *existing_y + 1.0
                && !tac_line_fits_above_offset_float
            {
                para_start_y.insert(para_index, y_offset);
            }
        } else {
            // 조판이 이 표의 host 줄 원점을 확정했으면 문단 원점은 그 줄 위에서 이 문단의 문단 앞
            // 간격을 뺀 자리다. 앞 문단의 문단 뒤 간격을 아직 더하지 않은 흐름 위치를 같은 문단의
            // 다른 개체의 기준으로 남기지 않는다.
            let confirmed_host_origin = ctx
                .paragraph_float_placements
                .get(&(para_index, control_index))
                .and_then(|placement| placement.stored_host_origin)
                .map(|origin| {
                    let spacing_before = paragraphs
                        .get(para_index)
                        .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                        .map_or(0.0, |style| style.spacing_before);
                    col_area.y + origin - spacing_before
                });
            para_start_y.insert(
                para_index,
                tac_in_front_decoration_line_shift
                    .map(|_| y_offset_before_tac_in_front_decoration_shift)
                    .or(confirmed_host_origin)
                    .unwrap_or(y_offset),
            );
        }
        let mut para_y_for_table = *para_start_y.get(&para_index).unwrap_or(&y_offset);
        if let Some(shift) = tac_in_front_decoration_line_shift {
            para_y_for_table += shift;
        }
        if let Some(para) = paragraphs.get(para_index) {
            let is_tac = para
                .controls
                .get(control_index)
                .map(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                .unwrap_or(false);
            let is_current_empty_topbottom_float = para
                .controls
                .get(control_index)
                .map(|c| {
                    matches!(
                        c,
                        Control::Table(t)
                            if is_para_topbottom_float(&t.common)
                                && !para_has_visible_text(para)
                                // [#7687] 양수 오프셋 표를 품은 글자 없는 다중 자리차지 host 는
                                // lane 적층이 아니라 아래 visible-host 공동 앵커 경로로 간다.
                                && !is_textless_coanchored_float_host(para)
                    )
                })
                .unwrap_or(false);
            // Empty Para-relative Square sibling 표도 같은 높이를 공유하는 부동 lane이지만,
            // 일반 TopAndBottom empty anchor와는 저장 좌표 해석이 다르다. 아래 lane
            // 경로에는 함께 넣고 raw top/flow bottom에서만 별도로 처리한다.
            let is_current_empty_para_float =
                is_current_empty_topbottom_float || is_current_empty_square_sibling_float;
            // [#6032] 직전 쪽 말미 anchor 의 표가 이 쪽으로 흘러넘친 뒤의 빈-host
            // 자리차지 anchor 는 저장 vpos 로 되감긴다. 흐름이 저장 anchor 보다 소폭
            // 아래로 표류했으면 원천(para_y/y_offset)에서 되감아야 lane·exclusion·
            // layout_table 이 파생하는 좌표가 전부 함께 정렬된다.
            let mut rewind_anchor_snapped = false;
            if is_current_empty_topbottom_float && !is_current_empty_square_sibling_float {
                if let Some(Control::Table(t)) = para.controls.get(control_index) {
                    if let Some(saved_para_y) = native_empty_topbottom_rewind_anchor_saved_para_y(
                        self.profile.get().hwp5_stored_pagination_layout(),
                        para_index
                            .checked_sub(1)
                            .and_then(|prev_index| paragraphs.get(prev_index)),
                        para,
                        paragraphs.get(para_index + 1),
                        t,
                        para_y_for_table,
                        col_area,
                        self.dpi,
                    ) {
                        y_offset -= para_y_for_table - saved_para_y;
                        para_y_for_table = saved_para_y;
                        para_start_y.insert(para_index, saved_para_y);
                        rewind_anchor_snapped = true;
                    }
                }
            }
            // [#6879] float 의 세로 기준점은 문단 상단이 아니라 **앵커 줄**(그 개체의
            // 제어 문자가 실린 저장 줄)이다. 앞선 TAC 형제가 첫 줄을 차지한 문단에서
            // 이것을 안 옮기면 float 이 그 줄 위로 올라가 겹친다 (156767332 pi=73:
            // 라벨 98.2..138.4 vs float 128.0). 앵커가 첫 줄이면 0 이라 종전과 같다.
            if let Some(placement) = ctx
                .paragraph_float_placements
                .get(&(para_index, control_index))
            {
                para_y_for_table = col_area.y + placement.anchor_y;
            } else if let Some(Control::Table(t)) = para.controls.get(control_index) {
                // [#8435] 앵커 줄을 밀어낸 표는 그 줄 자리 + 바깥 위 여백에서 시작한다.
                // 문단 기준 자리차지 표의 y 계산은 바깥 위 여백을 더하지 않으므로 여기서 함께 옮긴다.
                let anchor_offset =
                    pushed_anchor_line_table_top_px(para, t, control_index, self.dpi)
                        .unwrap_or_else(|| {
                            tac_sibling_float_anchor_offset_px(para, t, control_index, self.dpi)
                        });
                if anchor_offset > 0.0 {
                    para_y_for_table += anchor_offset;
                }
            }
            // [#7687] 글자 없는 host 라도 자리차지 표가 둘 이상이고 양수 오프셋 표가 있으면 글 있는
            // host 와 같은 공동 앵커 모델이다 — 조판 `place_table_with_text` 의 같은 술어와 짝.
            let is_textless_coanchored_host = is_textless_coanchored_float_host(para);
            let is_current_visible_para_float = para
                .controls
                .get(control_index)
                .map(|c| {
                    matches!(
                        c,
                        Control::Table(t)
                            if is_para_topbottom_float(&t.common)
                                && (para_has_non_whitespace_text(para)
                                    || is_textless_coanchored_host)
                    )
                })
                .unwrap_or(false);
            self.para_float_host_has_text
                .set(is_current_visible_para_float);
            self.para_float_host_spacing_before_hu.set(
                styles
                    .para_styles
                    .get(para.para_shape_id as usize)
                    .map_or(0, |style| {
                        super::px_to_hwpunit(style.spacing_before.max(0.0), self.dpi)
                    }),
            );
            // [#8735] 공백만 있는 host 의 문단 기준 자리차지 표. 빈 host(글자 없음)도 글 host
            // (공백 아닌 글자)도 아니어서 아래 「표 위 간격」의 마지막 갈래가 문단 앞 간격을
            // 흐름에 더했고, 그 흐름이 표의 push-down 바닥(`y_start`)이 되어 표가 앞 간격만큼
            // 내려갔다. 문단 기준 자리차지 개체의 원점은 문단 상단이며 앞 간격은 표가 민
            // 글줄에 붙는다(#7203·#7330; 1741000-202200045 7쪽: 한/글 표 위끝 208.4, 종전
            // 226.4). 분류 자체(빈/글 host)는 바꾸지 않는다 — 공백 host 를 글 host 경로로
            // 보내면 캡션·오프셋 처리까지 바뀌어 다른 문서가 후퇴한다.
            let is_current_whitespace_para_float = para.controls.get(control_index).is_some_and(
                |c| matches!(c, Control::Table(t) if is_para_topbottom_float(&t.common)),
            ) && para_has_visible_text(para)
                && !para_has_non_whitespace_text(para)
                // 공동 앵커 host 는 바깥 위 여백을 문단 원점에 이미 더했고 배제 띠가 아래 여백을
                // 가진다. 공백 host 규칙까지 타면 두 여백이 한 번씩 더 든다(36300012 1쪽:
                // 한/글 표 위 괘선 147.3px = 본문 94.5 + (3843 + 138)HU, 종전 +138HU).
                && !is_current_visible_para_float;
            self.para_float_host_is_whitespace
                .set(is_current_whitespace_para_float);
            // [#8735] 같은 공백 host 의 표들은 문단 상단을 공통 원점으로 쓰고, 가로로 겹치는
            // 앞 표의 바깥 아래 끝만 push 바닥이 된다. 저장 사다리는 겹치는 표만 쌓는다 —
            // 156564488 1쪽(가로 겹침 셋): 16381 = 3560 + 3363 + 9458, 1190000-200700032 1쪽
            // (나란한 둘): 5527 = 141 + 5245 + 141(앞 표만).
            self.whitespace_host_pending_frame.set(None);
            if is_current_whitespace_para_float {
                if let Some(Control::Table(t)) = para.controls.get(control_index) {
                    let width_px = hwpunit_to_px(signed_hwpunit(t.common.width), self.dpi);
                    let placement_ctx =
                        super::float_placement::FloatPlacementContext::new(**col_area)
                            .with_body_area(layout.body_area)
                            .with_paper_width(layout.page_width);
                    let (left, right) = super::float_placement::horizontal_range(
                        &t.common,
                        width_px,
                        placement_ctx,
                        self.dpi,
                    );
                    let mut frames = self.whitespace_host_frames.borrow_mut();
                    frames.retain(|frame| frame.0 == para_index);
                    // host 자기 줄이 표보다 먼저 배치된 경우에도 그 줄은 표가 미는 줄이지 표의
                    // 바닥이 아니다(1130000-200400010 1쪽: 줄 4090 = 375 + 283 + 3149 + 283).
                    let para_top = frames.first().map(|frame| frame.1).unwrap_or_else(|| {
                        para_start_y
                            .get(&para_index)
                            .copied()
                            .filter(|top| *top <= y_offset)
                            .unwrap_or(y_offset)
                    });
                    let flow_before = y_offset;
                    // 공백 글줄 자체와 달리, 같은 호스트에 먼저 놓인 인라인 표는
                    // 자리차지 표를 밀 수 있다. 쪽 나누기가 확정한 줄 끝을 재사용한다.
                    let inline_floors = col_node.children.iter().filter_map(|node| {
                        let RenderNodeType::Table(placed) = &node.node_type else {
                            return None;
                        };
                        let index = placed.control_index?;
                        if t.common.allow_overlap
                            || placed.para_index != Some(para_index)
                            || index >= control_index
                            || right <= node.bbox.x + 0.5
                            || left >= node.bbox.x + node.bbox.width - 0.5
                        {
                            return None;
                        }
                        let Control::Table(earlier) = para.controls.get(index)? else {
                            return None;
                        };
                        if !earlier.common.treat_as_char {
                            return None;
                        }
                        ctx.inline_placements
                            .get(&(para_index, index))?
                            .advance_end
                            .map(|end| col_area.y + end)
                    });
                    y_offset = frames
                        .iter()
                        .filter(|frame| right > frame.2 + 0.5 && left < frame.3 - 0.5)
                        .map(|frame| frame.4)
                        .chain(inline_floors)
                        .fold(para_top, f64::max);
                    self.whitespace_host_pending_frame.set(Some((
                        para_top,
                        left,
                        right,
                        flow_before,
                    )));
                }
            }
            let is_first_empty_para_float_control = is_current_empty_para_float
                && para.controls.iter().position(|c| {
                    matches!(
                        c,
                        Control::Table(t)
                            if (is_para_topbottom_float(&t.common)
                                || (!t.common.treat_as_char
                                    && matches!(t.common.text_wrap, TextWrap::Square)
                                    && matches!(t.common.vert_rel_to, VertRelTo::Para)))
                                && !para_has_visible_text(para)
                    )
                }) == Some(control_index);
            let relocated_next_flow_top =
                para.controls
                    .get(control_index)
                    .and_then(|control| match control {
                        Control::Table(table) => stored_relocated_picture_successor_origin(
                            self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout(),
                            para,
                            table,
                            paragraphs.get(para_index + 1),
                            self.dpi,
                        )
                        .filter(|origin| *origin <= col_area.height)
                        .map(|origin| col_area.y + origin),
                        _ => None,
                    });
            // 오프셋 부동 개체가 먼저 흐름을 전진했어도 호스트 글줄은 문단
            // 원점에 남는다. 원점을 먼저 복원하고, 그 줄이 소유한 문단 위
            // 간격과 표 바깥여백은 아래에서 한 번 적용한다. 간격을 적용한
            // 뒤 되돌리면 부동 개체가 아직 배치되지 않은 경우에도 지워진다.
            let tac_above_offset_float_flow =
                (is_tac && tac_line_fits_above_offset_float && y_offset > para_y_for_table + 1.0)
                    .then_some(y_offset);
            if tac_above_offset_float_flow.is_some() {
                y_offset = para_y_for_table;
            }
            // [#6184] 이 가드는 **현재 쪽**의 항목만 훑는다. typeset 이 host 줄을
            // 이월 전 쪽에 pre-emit 한 경우(`pre_emit_visible_rowbreak_host_text`)
            // 그 항목은 앞 쪽에 있어 여기서 안 보이고, 같은 줄이 두 쪽에 그려진다
            // (156489124 pi=324: 12쪽 1030.3 과 13쪽 75.6). pre-emit 기록은 쪽을
            // 넘어 남으므로 함께 본다 — 분할 표 경로의 `host_pre_emitted` 가드와
            // 같은 계약을 통짜 표 경로에도 둔다.
            let computed_host_owns_fragments = ctx
                .paragraph_float_placements
                .get(&(para_index, control_index))
                .is_some_and(|placement| placement.split_host_prefix().is_some());
            let host_text_has_own_item = computed_host_owns_fragments || self
                .pre_emitted_host_paras
                .borrow()
                .contains(&para_index)
                || page_content.column_contents.iter().any(|cc| {
                    cc.items.iter().any(|it| {
                        matches!(it, PageItem::PartialParagraph { para_index: pi, .. } if *pi == para_index)
                    })
                });
            // 항목이 있어도 Square 호스트처럼 실제 글줄 흐름이 생략될 수 있다.
            // 앞뒤 간격은 실제 paragraph layout이 반환한 소비 결과로 각각 판단한다.
            let (host_before_consumed, _, _) = self
                .paragraph_spacing_consumed
                .borrow()
                .get(&(page_content.section_index, para_index))
                .copied()
                .unwrap_or_default();
            let mut host_text_precedes = false;
            // ── 표 위 간격 ──
            {
                let comp = composed.get(para_index);
                let ps_id = comp
                    .map(|c| c.para_style_id as usize)
                    .unwrap_or(para.para_shape_id as usize);
                let is_column_top = (y_offset - col_area.y).abs() < 1.0;
                if is_tac {
                    if !prev_tac_seg_applied {
                        let outer_margin_top_px =
                            if let Some(Control::Table(t)) = para.controls.get(control_index) {
                                hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                            } else {
                                0.0
                            };
                        // [#7679] 같은 문단의 글줄이 이 쪽에서 표 줄보다 먼저 놓였으면 문단 앞
                        // 간격은 그 글줄이 이미 소비했다. 표 줄은 문단 안의 다음 줄이라 앞 간격을
                        // 다시 받지 않고, 앞 글줄에서 표 줄까지의 전진은 저장 줄 사다리를 따른다
                        // (36388027 1쪽: 첫 줄 lh 1400·ls 720 인데 표 줄은 1920HU 아래 — 정본도
                        // 첫 글줄 상단 + 25.6 + 바깥 위 여백 3.8 = 29.0px 에 표를 둔다).
                        let host_text_line_count =
                            control_line_seg_index(para, control_index).unwrap_or(0);
                        host_text_precedes = host_text_line_count > 0
                            && page_content.column_contents.iter().any(|cc| {
                                cc.items.iter().any(|it| {
                                    matches!(it, PageItem::PartialParagraph {
                                        para_index: pi, start_line: 0, end_line,
                                    } if *pi == para_index && *end_line == host_text_line_count)
                                })
                            });
                        // [#8778] 앞 줄 항목 없이 표가 자기 문단 원점에 놓이는데 저장 사다리가 표
                        // 줄을 문단 첫 줄 아래에 두었으면(누름틀 시작만 든 줄 등), 표는 그 저장 줄
                        // 차이만큼 아래다. 조판은 그 줄 전진을 이미 문단 높이에 셌다 — 쪽 맨 위
                        // 문단에서는 저장 vpos 로 표 줄을 잡아 줄 앞 항목이 없어 그 차이를 잃었다.
                        if !host_text_precedes
                            && host_text_line_count > 0
                            && para_start_y
                                .get(&para_index)
                                .is_some_and(|start| (*start - y_offset).abs() < 0.5)
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                        {
                            // 앞 줄에 글자처럼 놓인 개체가 있으면 그 줄은 표 줄과 같은 흐름 줄 상자를
                            // 쓰므로 저장 줄 차이로 표를 내리지 않는다.
                            let prefix_has_inline_object =
                                para.controls.iter().enumerate().any(|(ci, control)| {
                                    let inline = match control {
                                        Control::Table(t) => t.common.treat_as_char,
                                        Control::Picture(p) => p.common.treat_as_char,
                                        Control::Shape(s) => s.common().treat_as_char,
                                        Control::Equation(e) => e.common.treat_as_char,
                                        _ => false,
                                    };
                                    inline
                                        && control_line_seg_index(para, ci)
                                            .is_some_and(|line| line < host_text_line_count)
                                });
                            // 앞 줄에 보이는 글자가 있으면 그 줄은 문단 글줄 배치가 그리고 전진한다
                            // (합성 날인선 filler 등). 이 보정은 그리지 않는 줄(빈칸·누름틀 시작뿐)의
                            // 자리만 잇는다.
                            let prefix_has_visible_text =
                                composed.get(para_index).is_some_and(|comp| {
                                    comp.lines.iter().take(host_text_line_count).any(|line| {
                                        line.runs.iter().any(|run| {
                                            run.text.chars().any(|c| {
                                                c > '\u{001F}'
                                                    && c != '\u{FFFC}'
                                                    && !c.is_whitespace()
                                            })
                                        })
                                    })
                                });
                            // 표 높이를 담은 저장 줄이 앞 줄에 있으면 그 줄이 표 자신의 줄이다 —
                            // 컨트롤 줄 귀속이 뒤 개체 줄로 밀린 경우라 앞 줄 차이는 없다.
                            let table_height_hu = match para.controls.get(control_index) {
                                Some(Control::Table(t)) => t.common.height as i32,
                                _ => 0,
                            };
                            let prefix_holds_table_row = table_height_hu > 0
                                && para.line_segs[..host_text_line_count]
                                    .iter()
                                    .any(|seg| seg.text_height >= table_height_hu);
                            // 저장 사다리는 재계산 전 원본 vpos 로 읽는다(재계산은 쪽 리셋을 지운다).
                            let source_vpos = |p: &Paragraph, line: usize| {
                                p.source_line_seg_vertical_pos
                                    .as_ref()
                                    .and_then(|v| v.get(line).copied())
                                    .or_else(|| p.line_segs.get(line).map(|s| s.vertical_pos))
                            };
                            let rows: Option<Vec<i32>> = (0..=host_text_line_count)
                                .map(|line| source_vpos(para, line))
                                .collect();
                            let table_seg = &para.line_segs[host_text_line_count];
                            let offset = rows.as_ref().and_then(|rows| {
                                let synthetic = para.line_segs[..=host_text_line_count]
                                    .iter()
                                    .any(|seg| seg.tag & 0x8000_0000 != 0);
                                // 저장 쪽 리셋이 앞 줄과 표 줄 사이에 있으면 앞 줄은 앞 쪽에 남았다.
                                let increasing = rows.windows(2).all(|w| w[1] > w[0]);
                                let offset = rows[host_text_line_count] - rows[0];
                                // 리셋이 표 줄 뒤(다음 문단 앞)에 있을 때, 다음 문단 첫 줄에서 표 줄
                                // 전진을 뺀 값이 0 이상이면 표 줄은 다음 문단과 같은 새 쪽에 있고 그 값이
                                // 쪽 안 위치다. 그 위치가 앞 줄 차이보다 위면 표 줄만 새 쪽 맨 위로
                                // 넘어갔고 앞 줄은 앞 쪽에 남았다. 음수면 표 줄은 앞 줄과 같은 쪽에서
                                // 끝나고 다음 문단부터 새 쪽이다.
                                let table_row_on_prefix_page = paragraphs
                                    .get(para_index + 1)
                                    .and_then(|next| source_vpos(next, 0))
                                    .filter(|next| *next < rows[host_text_line_count])
                                    .is_none_or(|next| {
                                        let table_top =
                                            next - (table_seg.line_height + table_seg.line_spacing);
                                        table_top < 0 || table_top >= offset
                                    });
                                (!prefix_has_inline_object
                                    && !prefix_has_visible_text
                                    && !prefix_holds_table_row
                                    && !synthetic
                                    && increasing
                                    && table_row_on_prefix_page)
                                    .then_some(offset)
                            });
                            if let (Some(offset), Some(rows)) = (offset, rows.as_ref()) {
                                // 표 줄은 흐름 원점에서 앞 줄 차이만큼 아래다. 다만 저장 첫 줄의 쪽 안
                                // 위치가 흐름과 맞으면(#6598 과 같은 4px) 표 줄의 저장 위치가 상한이다 —
                                // 앞 줄 자리를 앞 개체(떠 있는 표 등)가 정해 흐름 원점이 저장보다 아래면
                                // 차이를 더한 위치가 저장 표 줄을 지나친다.
                                let para_start = y_offset;
                                y_offset += hwpunit_to_px(offset, self.dpi);
                                let stored_first = col_area.y + hwpunit_to_px(rows[0], self.dpi);
                                if (stored_first - para_start).abs() <= 4.0 {
                                    y_offset = y_offset.min(
                                        col_area.y
                                            + hwpunit_to_px(rows[host_text_line_count], self.dpi),
                                    );
                                }
                            }
                        }
                        if host_text_precedes
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                        {
                            let segs = &para.line_segs[..=host_text_line_count];
                            let stored_ok = segs
                                .iter()
                                .all(|seg| seg.tag & 0x8000_0000 == 0 && seg.line_height > 0)
                                && segs
                                    .windows(2)
                                    .all(|w| w[1].vertical_pos > w[0].vertical_pos);
                            if stored_ok {
                                let stored = hwpunit_to_px(
                                    segs[host_text_line_count].vertical_pos - segs[0].vertical_pos,
                                    self.dpi,
                                );
                                // 흐른 양은 앞 PartialParagraph 가 실제로 그린 줄 전진이다. 저장
                                // `line_height` 는 줄 밖 개체(글앞 표 등)의 높이를 담을 수 있어
                                // 그린 줄 높이와 다르다(09142 pi=4: lh 25325, 글자 높이 1100).
                                let drawn_lines = composed
                                    .get(para_index)
                                    .and_then(|comp| comp.lines.get(..host_text_line_count));
                                let flowed: f64 = match drawn_lines {
                                    Some(lines) => lines
                                        .iter()
                                        .map(|line| {
                                            hwpunit_to_px(
                                                line.line_height + line.line_spacing,
                                                self.dpi,
                                            )
                                        })
                                        .sum(),
                                    None => segs[..host_text_line_count]
                                        .iter()
                                        .map(|seg| {
                                            hwpunit_to_px(
                                                seg.line_height + seg.line_spacing,
                                                self.dpi,
                                            )
                                        })
                                        .sum(),
                                };
                                let correction = stored - flowed;
                                // 저장 사다리와 흐름이 줄 하나 넘게 갈리면 다른 축이다.
                                let one_line = hwpunit_to_px(segs[0].line_height, self.dpi);
                                if correction.abs() <= one_line {
                                    y_offset += correction;
                                }
                            }
                        }
                        if !is_column_top && !host_text_precedes {
                            let spacing_before = styles
                                .para_styles
                                .get(ps_id)
                                .map(|ps| ps.spacing_before)
                                .unwrap_or(0.0);
                            if spacing_before > 0.0 {
                                y_offset += spacing_before;
                            }
                        }
                        if outer_margin_top_px > 0.0 {
                            y_offset += outer_margin_top_px;
                        }
                    } else if let Some(Control::Table(t)) = para.controls.get(control_index) {
                        // [#5729] 직전 TAC 의 저장 seg 로 흐름이 전진해 왔어도, 이
                        // 표의 저장 밴드가 정확히 om_top+선언높이+om_bottom 이면
                        // 표 상단 앞의 om_top 은 그 밴드 몫이다 — 건너뛰면 표가
                        // 3.8px 위로 앉아 직전 표 괘선과 4.2px 겹친다 (156505870
                        // 연달은 자리차지 표 4개 중 2~4번째, 한글 이중 괘선 간격
                        // 0.4px vs rhwp 4.3px).
                        // 글줄이 뒤따르는 여러 줄 문단은 표 컨트롤이 속한 첫 저장 줄로 같은
                        // 밴드를 확인한다(04347 신청서 문단 3: 6439 = 283 + 5873 + 283).
                        let owns_first_line_band = control_line_seg_index(para, control_index)
                            == Some(0)
                            && self
                                .inline_table_stored_owned_top(
                                    para,
                                    t,
                                    control_index,
                                    measured_tables
                                        .iter()
                                        .find(|m| {
                                            m.para_index == para_index
                                                && m.control_index == control_index
                                        })
                                        .map_or_else(
                                            || hwpunit_to_px(t.common.height as i32, self.dpi),
                                            |m| m.total_height,
                                        ),
                                    (y_offset, y_offset),
                                )
                                .is_some();
                        // 앞 줄의 TAC 표가 넘긴 y 는 이 표 줄의 위끝이다. 글자 높이가 정한
                        // 줄은 위 바깥 여백까지 그 줄 안에 두므로 첫 줄 표와 같은 원점으로 맞춘다.
                        let owns_text_dominant_line = !self.profile.get().session_edited()
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                            && text_dominant_empty_tac_line(para, control_index, t, None, self.dpi)
                                .is_some();
                        if Self::tac_stored_band_is_captioned_outer_box(para, t)
                            || owns_first_line_band
                            || owns_text_dominant_line
                            || crate::renderer::para_has_no_stored_line_segs(para)
                        {
                            y_offset += hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                        }
                        // [#5809 실측②] 직전 TAC 의 seg 전진은 줄 간격까지만 담는다.
                        // **문단이 바뀌는** TAC-모순(treat_as_char + 자리차지) 빈 host
                        // 표는 자기 문단의 위 간격(sb)을 여기서 받아야 한다 — 건너뛰면
                        // 표가 저장 사다리보다 sb 만큼 위에 앉는다. 156518601 실측:
                        // 5쪽 그림 표(sb 20px)가 한글·저장 사다리(간격 28px = ls 8 +
                        // sb 20) 대비 19.8px 위, 9쪽 연속 host 4개(sb 6.7px)는 표당
                        // ~sb 씩 계단 누적. 같은 문단 안의 후속 TAC(vpos 델타 전진이
                        // 간격을 이미 담음)와 구분하기 위해 첫 컨트롤로 한정한다.
                        // [#8149] HWP5 저장본도 같다 — 저장 사다리가 앞 TAC host 뒤에 이 문단의 위
                        // 간격을 둔다(한글문서파일형식 25쪽 pi=166→167: 5438 + 15368 + 600 + 500 =
                        // 21906). 조판은 이 간격을 이미 전진에 넣으므로 배치만 빠뜨려 표마다
                        // 6.67px 씩 위로 누적됐다.
                        if control_index == 0
                            && !is_column_top
                            && (self.profile.get().hwpx_stored_layout()
                                || self.profile.get().hwp5_stored_pagination_layout()
                                || crate::renderer::para_has_no_stored_line_segs(para))
                            && t.common.treat_as_char
                            && matches!(
                                t.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            )
                            && !para_has_non_whitespace_text(para)
                        {
                            let spacing_before = styles
                                .para_styles
                                .get(ps_id)
                                .map(|ps| ps.spacing_before.max(0.0))
                                .unwrap_or(0.0);
                            if spacing_before > 0.0 {
                                y_offset += spacing_before;
                                if std::env::var("RHWP_DIAG_TAC").is_ok() {
                                    eprintln!(
                                        "DIAG_PAINT_SB pi={} sb={:.1} y={:.1}",
                                        para_index, spacing_before, y_offset,
                                    );
                                }
                            }
                        }
                    }
                } else if !is_current_empty_para_float
                    && !is_current_visible_para_float
                    && !is_current_whitespace_para_float
                    && !host_before_consumed
                    // 폭0의 저장 어울림 앵커는 독립 글줄이 아니다. 표는
                    // 문단 앞 간격 이전 원점에서 바깥 여백을 한 번 소비한다.
                    && !matches!(para.controls.get(control_index), Some(Control::Table(table))
                        if crate::renderer::float_placement::stored_empty_square_host_uses_paragraph_origin(para, table))
                    // [#8836] 쪽·용지 기준 자리차지 표도 흐름 커서로 놓이지 않는다. 여기서 더한
                    // 앞 간격은 host 글줄만 밀고, 그 글줄의 배치가 앞 간격을 다시 소비한다 —
                    // 위 #6267 과 같은 이중 계상이다(표가 민 첫 줄은 조판이 확정한 남은 앞 간격).
                    && !matches!(
                        para.controls.get(control_index),
                        Some(Control::Table(table))
                            if crate::renderer::float_placement::is_absolute_topbottom_float_text_host(
                                para, table,
                            )
                    )
                {
                    // [#6267] 자리차지(para-float) 표는 흐름을 소비하지 않고
                    // compute_table_y_position 이 sb 이전 앵커(para_y_for_table)로
                    // 따로 앉힌다. 그러므로 여기서 y_offset 에 더한 sb 는 표에는
                    // 닿지 않고 **호스트 문단 텍스트만** 밀어내는데, 그 텍스트를 그리는
                    // layout_composed_paragraph 는 (!is_column_top 이면) sb 를 다시
                    // 가산한다 — 이중 계상이다. 156726353 1쪽 문단 8: 저장 사다리 대비
                    // 문단 5~7 은 +75.6px 인데 문단 8 만 +91.6px(=sb 16.0px)로 튀어
                    // 자리차지 표와 18pt 겹쳤다.
                    if let Some(ps) = styles.para_styles.get(ps_id) {
                        if ps.spacing_before > 0.0 && !is_column_top {
                            y_offset += ps.spacing_before;
                        }
                    }
                }
            }
            // ── 호스트 문단 텍스트 렌더링 ──
            // [편집 세션] host 텍스트가 typeset 에서 다음 쪽 PartialParagraph 로
            // 재배정되면 이 쪽 items 에는 없다 — 저장-형상용 fallback 이 그걸 "미배치"로
            // 오인해 이 쪽에 한 번 더 그리면 문구·로고가 두 쪽에 중복된다(셀 끝
            // Enter 재현). 편집 세션은 PP 아이템 배정이 진실이므로 끈다.
            let host_text_follows_coanchored_square = para.controls.last().is_some_and(|control| {
                matches!(control, Control::Table(table) if crate::renderer::float_placement::stored_coanchored_square_suffix(para, table))
            });
            if !is_tac
                && !host_text_has_own_item
                && !host_text_follows_coanchored_square
                && !self.profile.get().session_edited()
            {
                let host_is_not_square =
                    if let Some(Control::Table(ht)) = para.controls.get(control_index) {
                        !matches!(ht.common.text_wrap, crate::model::shape::TextWrap::Square)
                    } else {
                        true
                    };
                if host_is_not_square {
                    let has_real_text =
                        para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                    if has_real_text {
                        if let Some(comp) = composed.get(para_index) {
                            let text_start_line = comp.lines.iter().position(|line| {
                                line.runs.iter().any(|r| {
                                    r.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                                })
                            });
                            if let Some(start_line) = text_start_line {
                                let text_end_line = comp
                                    .lines
                                    .iter()
                                    .rposition(|line| {
                                        line.runs.iter().any(|r| {
                                            r.text
                                                .chars()
                                                .any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                                        })
                                    })
                                    .map(|i| i + 1)
                                    .unwrap_or(comp.lines.len());
                                // [#8715] 표를 품은 문단의 글 줄도 문단 머리(번호·글머리표)를 단다. 한/글 2020 Print:
                                // 상주시 별표 1쪽 「1. 요양시설·공생 …」. 마커는 첫 줄 조각에서만 그린다.
                                let numbered = self.apply_paragraph_numbering(
                                    Some(comp),
                                    para,
                                    styles,
                                    *outline_numbering_id,
                                );
                                let comp = numbered.as_ref().unwrap_or(comp);
                                para_start_y.insert(para_index, y_offset);
                                let _text_y_end = self.layout_partial_paragraph(
                                    tree,
                                    col_node,
                                    para,
                                    Some(comp),
                                    styles,
                                    styles.hwp3_variant
                                        && self.endnote_para_source_for(para_index).is_none(),
                                    col_area,
                                    y_offset,
                                    start_line,
                                    text_end_line,
                                    page_content.section_index,
                                    para_index,
                                    Some(bin_data_content),
                                    wrap_anchors.get(&para_index),
                                    None,
                                );
                            }
                        }
                    }
                }
            }
            // ── 표 레이아웃 ──
            let tac_table_y_before = y_offset; // Task #9: 표 렌더 전 y 보존
            let table_ctl_out = self.layout_table_control_block(
                tree,
                col_node,
                paper_images,
                para_start_y,
                para_float_lanes,
                visible_float_exclusions,
                ctx,
                para,
                TableControlVars {
                    y_offset,
                    para_y_for_table,
                    tac_table_y_before,
                    is_tac,
                    host_text_precedes,
                    is_current_empty_para_float,
                    is_current_empty_square_sibling_float,
                    is_current_visible_para_float,
                    is_first_empty_para_float_control,
                    rewind_anchor_snapped,
                    para_index,
                    control_index,
                },
            );
            y_offset = table_ctl_out.y_offset;
            if let Some(restore) = tac_above_offset_float_flow {
                y_offset = restore.max(y_offset);
            }
            let tac_seg_applied = table_ctl_out.tac_seg_applied;
            let para_float_lane_info = table_ctl_out.para_float_lane_info;
            if let Some(ret) = table_ctl_out.early_return {
                return ret;
            }
            // Square 호스트는 위의 표 배치 안에서 실제 글줄을 그리며 소비 장부를
            // 갱신한다. 배치 전 사본으로 뒤 간격을 판단하면 마지막 줄간격을 중복한다.
            // 앞 간격은 앞서 판단했고, 뒤쪽은 방금 완료한 배치의 결과를 읽는다.
            let (_, host_after_consumed, host_trailing_consumed) = self
                .paragraph_spacing_consumed
                .borrow()
                .get(&(page_content.section_index, para_index))
                .copied()
                .unwrap_or_default();
            // ── 표 아래 간격 ──
            // out-of-flow로 그려진 표(머리말/꼬리말 자리)는 본문 흐름 간격을 추가하지 않는다.
            let is_outside_body = if let Some(Control::Table(t)) = para.controls.get(control_index)
            {
                !t.common.treat_as_char
                    && matches!(
                        t.common.vert_rel_to,
                        crate::model::shape::VertRelTo::Paper
                            | crate::model::shape::VertRelTo::Page
                    )
                    && matches!(
                        t.common.text_wrap,
                        crate::model::shape::TextWrap::TopAndBottom
                    )
                    && {
                        let tbl_h = hwpunit_to_px(t.common.height as i32, self.dpi);
                        let v_off = hwpunit_to_px(t.common.vertical_offset as i32, self.dpi);
                        let tbl_y = match t.common.vert_align {
                            crate::model::shape::VertAlign::Top
                            | crate::model::shape::VertAlign::Inside => v_off,
                            crate::model::shape::VertAlign::Center => {
                                (layout.page_height - tbl_h) / 2.0 + v_off
                            }
                            crate::model::shape::VertAlign::Bottom
                            | crate::model::shape::VertAlign::Outside => {
                                layout.page_height - tbl_h - v_off
                            }
                        };
                        let body_bottom = layout.body_area.y + layout.body_area.height;
                        tbl_y < layout.body_area.y || tbl_y + tbl_h > body_bottom
                    }
                    // [#9055] 쪽 기준 띠 안에 저장 줄을 둔 빈 host 는 띠 아래의 독립 줄을 가진다
                    // (조판의 `page_band_pushed_empty_host_line` 과 같은 판정). 그 줄의 전진은
                    // 본문 흐름이 소유한다.
                    && crate::renderer::float_placement::page_band_pushed_empty_host_line(
                        para,
                        paragraphs.get(para_index + 1),
                        t,
                        layout.body_area.y,
                        layout.body_area.height,
                        layout.page_height,
                        self.dpi,
                    )
                    .is_none()
            } else {
                false
            };
            // [#8735] 공백 host 의 표 뒤에는 host 자기 줄(PartialParagraph)이 이어진다. 저장
            // 사다리는 그 줄을 「표 아래끝 + 바깥 아래 여백」에 둔다(6500000-201700118 58쪽:
            // 42327 = 35080 + 1417 + 5264 + 566). 표를 줄처럼 보고 뒤 간격·줄간격을 더하지 않는다.
            let closed_square_margin = (self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited())
            .then(|| {
                para.controls.get(control_index).and_then(|control| {
                    let Control::Table(table) = control else {
                        return None;
                    };
                    crate::renderer::float_placement::stored_empty_square_host_closing_margin(
                        para,
                        paragraphs.get(para_index + 1),
                        table,
                        styles,
                        self.dpi,
                    )
                })
            })
            .flatten();
            if let Some(margin) = closed_square_margin {
                y_offset += margin;
            } else if is_current_whitespace_para_float && !tac_seg_applied && !is_outside_body {
                if let Some(Control::Table(t)) = para.controls.get(control_index) {
                    y_offset += hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                }
                self.whitespace_float_host_line_owner.set(Some(para_index));
                if let Some((para_top, left, right, flow_before)) =
                    self.whitespace_host_pending_frame.take()
                {
                    let mut frames = self.whitespace_host_frames.borrow_mut();
                    frames.retain(|frame| frame.0 == para_index);
                    frames.push((para_index, para_top, left, right, y_offset));
                    // host 줄은 모든 표 아래로 밀린다. 이미 그린 앞 흐름도 되돌리지 않는다.
                    y_offset = frames
                        .iter()
                        .map(|frame| frame.4)
                        .fold(y_offset.max(flow_before), f64::max);
                }
            } else if !tac_seg_applied && !is_outside_body && !is_current_visible_para_float {
                let comp = composed.get(para_index);
                let para_style_id = comp
                    .map(|c| c.para_style_id as usize)
                    .unwrap_or(para.para_shape_id as usize);
                // [#9673] 저장 사다리가 다음 빈 앵커 첫 줄을 이 표의 바깥 상자 아래끝에 두었으면
                // host 뒤 간격·줄간격은 띠 안에 묻힌다(조판 `host_spacing` 과 같은 판정).
                let stack_closes_at_outer_box = !is_tac
                    && (self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout())
                    && !self.profile.get().session_edited()
                    && matches!(
                        (para.controls.get(control_index), paragraphs.get(para_index + 1)),
                        (Some(Control::Table(table)), Some(next))
                            if crate::renderer::stored_float_anchor::stored_empty_anchor_stack_closes_at_outer_box(
                                para, next, table,
                                styles.para_styles.get(para.para_shape_id as usize).map_or(0, |style| {
                                    i64::from(crate::renderer::px_to_hwpunit(style.spacing_before, self.dpi))
                                }),
                            )
                    );
                let blank_successor_starts_at_table_end = self.profile.get().hwpx_stored_layout()
                    && matches!(
                        para.controls.get(control_index),
                        Some(Control::Table(table))
                            if crate::renderer::float_placement::computed_table_host_skips_after_before_blank(
                                para, table, paragraphs.get(para_index + 1),
                            )
                    );
                if let Some(para_style) = styles.para_styles.get(para_style_id) {
                    if para_style.spacing_after > 0.0
                        && !stack_closes_at_outer_box
                        && !blank_successor_starts_at_table_end
                        && (is_tac || !host_after_consumed)
                        && ctx.tac_text_tail_spacing_after(para_index).is_none()
                        && ctx
                            .tac_shape_tail_spacing_after_table(para_index, control_index)
                            .is_none()
                    {
                        y_offset += para_style.spacing_after;
                    }
                }
                // [Task #1147 v2] 빈 앵커 TopAndBottom 비-TAC 표는 다음
                // 항목이 일반 문단일 때 host_line_spacing=0 으로 맞춘다. 단, [Task
                // #1133] 다음 항목도 빈 앵커 TopAndBottom 표이면 해당 line_spacing 이
                // 표-표 사이 간격이므로 HWP처럼 보존한다.
                let next_is_empty_topbottom_table_anchor = paragraphs
                    .get(para_index + 1)
                    .is_some_and(|next| {
                        para_is_empty_topbottom_table_anchor(next)
                            && !(self.profile.get().hwp5_stored_pagination_layout()
                                && !self.profile.get().session_edited()
                                && crate::renderer::stored_float_anchor::stored_anchor_successor_rewinds(
                                    para, next,
                                ))
                    });
                let suppress_empty_anchor_spacing =
                    is_current_empty_para_float && !next_is_empty_topbottom_table_anchor;
                let reflow_host_tail = para.controls.get(control_index).and_then(|control| {
                    let Control::Table(table) = control else {
                        return None;
                    };
                    crate::renderer::reflow_float_host_line::trailing_advance(
                        para, table, comp, styles, self.dpi,
                    )
                });
                // [#8426] 비-TAC 표 뒤의 host 저장 줄을 typeset 이 별도 문단 조각으로 남겼으면 그 조각이
                // 자기 줄 높이·간격을 소비한다. 아래 '줄간격 ≤ 0 이면 줄 높이' 대체 간격은 그 줄
                // 상자 자체이므로 같은 줄을 한 번 더 세게 된다(30396 9쪽: 공백 host 줄 lh 1300·
                // ls -132 → 표 뒤 17.3px + 조각 15.6px). 양수 줄간격은 기존 계약대로 둔다.
                let host_line_item_follows = !is_tac
                    && host_line_item_follows_table(
                        page_content,
                        paragraphs,
                        para_index,
                        control_index,
                    );
                if let Some(seg) = para
                    .line_segs
                    .last()
                    .filter(|_| is_tac || !host_trailing_consumed)
                {
                    // [#4533 ⑥] 위-예약 Square 판별 재계산(렌더 함수와 동일식) —
                    // 앵커·후속 문단 vpos 동일(붕괴 사다리)이라 후행 간격도 0.
                    let square_reserved_above = (|| {
                        let Some(Control::Table(tb)) = para.controls.get(control_index) else {
                            return false;
                        };
                        if !self.profile.get().hwp5_stored_pagination_layout()
                            || tb.common.treat_as_char
                            || !matches!(tb.common.text_wrap, crate::model::shape::TextWrap::Square)
                            || para_has_non_whitespace_text(para)
                            || para_index == 0
                        {
                            return false;
                        }
                        let tot = hwpunit_to_px(tb.common.height as i32, self.dpi);
                        let Some(host_lh) = para
                            .line_segs
                            .iter()
                            .find(|sg| sg.tag & 0x8000_0000 == 0)
                            .map(|sg| hwpunit_to_px(sg.line_height, self.dpi))
                        else {
                            return false;
                        };
                        let (Some(ps), Some(hs)) = (
                            paragraphs
                                .get(para_index - 1)
                                .and_then(|pp| pp.line_segs.last()),
                            para.line_segs.first(),
                        ) else {
                            return false;
                        };
                        if hs.vertical_pos <= ps.vertical_pos + ps.line_height {
                            return false;
                        }
                        let gap = hwpunit_to_px(
                            hs.vertical_pos - (ps.vertical_pos + ps.line_height),
                            self.dpi,
                        );
                        tot > 1.0 && gap >= tot * 0.85 && host_lh < tot * 0.25
                    })();
                    // [#7047] 빈 개체 host 가 **또 다른 빈 개체 host** 로 이어지는 사다리.
                    //
                    // 그 형상에서 종전 간격은 `line_spacing` 뿐인데(#1133 의 표-표 간격),
                    // 저장 사다리는 `줄높이 + 줄간격 + host 뒤간격 + 다음 앞간격` 전량을
                    // 증언한다. 임대차계약서양식 3쪽 실측 — 표 host 둘이 각각 줄간격만
                    // 전진해 아래 개체가 10.0px · 19.3px 위에 놓였다.
                    //
                    // ```text
                    //   rec#947   저장 델타  886 =  450 + 136 + 0 + 300     rhwp 136 뿐
                    //   rec#1041  저장 델타 1794 = 1150 + 344 + 0 + 300     rhwp 344 뿐
                    // ```
                    //
                    // 등식이 **1 HWPUNIT 안에서** 성립할 때만 델타를 쓴다 — 사다리가
                    // 표-표 간격만 증언하는 문서(#1133 원래 대상)는 등식이 깨져 종전
                    // 경로가 그대로 유지된다. 자기 게이트라 광역 규칙이 아니다.
                    let stored_anchor_stack_gap = stored_empty_anchor_stack_advance_hu(
                        self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout(),
                        paragraphs,
                        styles,
                        self.dpi,
                        para_index,
                    );
                    // [#8554] 쪽·용지 기준 자리차지 표는 host 줄과 따로 놓인다. 빈 host 줄이
                    // 저장 자리에서 그 표 띠에 걸려 띠 아래로 밀렸으면 그 줄은
                    // 표가 대신한 줄이 아니라 띠 아래의 독립 줄이다 — 줄높이와 줄간격을 모두
                    // 전진한다(조판 `pre_lines_h` 와 같은 값). 2913671 별지 1쪽: 표 띠 아래끝
                    // 298.0 + 34.7 = 한컴 「2.」 332.7, 종전 줄간격만 315.3.
                    let host_line_below_absolute_band = !is_tac
                        && !para_has_visible_text(para)
                        && para.line_segs.len() == 1
                        && match para.controls.get(control_index) {
                            Some(Control::Table(table)) => {
                                crate::renderer::float_placement::absolute_topbottom_table_band_bottom_px(
                                    table,
                                    layout.body_area.y,
                                    layout.body_area.height,
                                    self.current_page_height.get(),
                                    self.dpi,
                                )
                                .is_some_and(|band_bottom| {
                                    // 저장 host 줄 위끝이 띠 아래끝 위(띠에 걸림)이고, 이 항목이
                                    // 띠 아래끝에서 시작해야 「밀린 줄」이다. 저장 위치부터 띠 아래인
                                    // 줄은 사다리 자리 그대로라 이 규칙의 대상이 아니다.
                                    let stored_top = col_area.y
                                        + hwpunit_to_px(seg.vertical_pos, self.dpi);
                                    // [#8481] 저장 줄이 띠 아래끝에 놓였어도 다음 문단의 저장 첫 줄이
                                    // 「띠 아래끝 + 줄높이 + 줄간격」이면 같은 독립 줄이다(조판과 같은 판정).
                                    // 흐름이 이미 띠 아래끝을 지나 host 줄높이를 전진했으면(표지 host,
                                    // 1790387 1쪽) 남은 것은 줄간격뿐이라 흐름이 아직 띠 아래끝에
                                    // 있을 때만 적용한다.
                                    crate::renderer::float_placement::stored_absolute_table_host_after_band(
                                        para,
                                        paragraphs.get(para_index + 1),
                                        table,
                                        col_area.y,
                                        tac_table_y_before,
                                        band_bottom,
                                        self.dpi,
                                    ) && (y_offset - tac_table_y_before).abs() <= 0.5
                                    || ((stored_top + 0.5 < band_bottom
                                        || ((y_offset - band_bottom).abs() <= 0.5
                                            && crate::renderer::float_placement::page_band_pushed_empty_host_line(
                                                para,
                                                paragraphs.get(para_index + 1),
                                                table,
                                                layout.body_area.y,
                                                layout.body_area.height,
                                                self.current_page_height.get(),
                                                self.dpi,
                                            )
                                            .is_some()))
                                        && tac_table_y_before + 0.5 >= band_bottom)
                                })
                            }
                            _ => false,
                        };
                    // 띠에 걸리지 않고 표 위에 남은 host 줄은 표 아래 흐름을 차지하지 않는다.
                    let host_line_above_absolute_band = !is_tac
                        && !self.profile.get().session_edited()
                        && matches!(
                            para.controls.get(control_index),
                            Some(Control::Table(table))
                                if crate::renderer::float_placement::page_band_leaves_empty_host_line_above(
                                    para,
                                    paragraphs.get(para_index + 1),
                                    table,
                                    layout.body_area.y,
                                    layout.body_area.height,
                                    self.current_page_height.get(),
                                    self.dpi,
                                )
                        );
                    let gap = if stack_closes_at_outer_box || host_line_above_absolute_band {
                        0
                    } else if square_reserved_above {
                        // [#4533 ⑥] 위-예약 Square: 앵커·후속 문단 vpos 가 동일
                        // (붕괴 사다리) — 후행 간격도 사다리가 0 으로 증언한다.
                        0
                    } else if host_line_below_absolute_band {
                        seg.line_height.max(0) + seg.line_spacing.max(0)
                    } else if let Some(ladder_gap) = stored_anchor_stack_gap {
                        ladder_gap
                    } else if suppress_empty_anchor_spacing {
                        0
                    } else if is_current_empty_para_float {
                        seg.line_spacing.max(0)
                    } else if seg.line_spacing > 0 {
                        seg.line_spacing
                    } else if host_line_item_follows {
                        0
                    } else {
                        seg.line_height
                    };
                    // [#6900] **사다리가 다음 문단을 이미 표 하단에 두면 더 띄우지 않는다.**
                    //
                    // 이 간격은 표 뒤 host 앵커 줄의 후행 간격이다. 그런데 앵커 줄의
                    // 사다리(`lh`)가 **앞선 TAC 표 한 장만** 덮고 뒤따르는 비-TAC 표는
                    // 덮지 않는 문단이 있다. 그런 문단에서는 표 하단이 이미 사다리가
                    // 지목한 다음 문단 자리까지 내려와 있어서, 여기서 간격을 더하면
                    // 후속 문단이 통째로 그만큼 밀린다(156521182 4쪽: 출처 줄이 본문을
                    // 13.4px 넘어 사라짐).
                    //
                    // ```text
                    //   pi=30 seg0  vpos 0      lh 45.3   ← 첫 TAC 표만 덮는다
                    //   표 하단(그린 값)          977.4
                    //   pi=31 저장 vpos 64803  → 977.4    ← 사다리가 표 하단을 지목
                    //   종전                     977.4 + 14.9(seg.line_spacing) = 992.3
                    // ```
                    //
                    // 다음 문단의 저장 vpos 를 이 문단의 사다리 기준점으로 환산한다.
                    // 중복 간격이라는 증거는 그 위치가 현재 표 하단과 일치하는 것이다.
                    // 표 하단보다 훨씬 위인 저장 위치는 재배치 또는 표 높이 변화일 수
                    // 있으므로 간격을 없애는 근거로 쓰지 않는다. 기존 0.5px 환산 오차만
                    // 양방향으로 허용하며, 근거가 불충분하면 종전 간격을 유지한다.
                    //
                    // [#8567] 어울림 표가 뒤 문단을 표 옆 띠로 흡수했으면 흐름상 다음 문단은
                    // 마지막 흡수 문단 뒤다. 띠 끝(`square_wrap_paras_source_bottom`)이 이미
                    // 그 문단의 저장 위치까지 흐름을 옮겼으므로 같은 사다리 판정을 그 문단으로 한다.
                    let ladder_next_index =
                        Self::square_wrap_flow_successor(wrap_around_paras, para_index)
                            .unwrap_or(para_index + 1);
                    let ladder_already_at_flow = self.profile.get().hwp5_stored_pagination_layout()
                        && para
                            .line_segs
                            .first()
                            .zip(
                                paragraphs
                                    .get(ladder_next_index)
                                    .and_then(|next| next.line_segs.first()),
                            )
                            .is_some_and(|(host_first, next_first)| {
                                // 되감김(다음 쪽으로 넘어간 문단)은 기준점이 달라 못 쓴다.
                                let next_ladder_y = para_y_for_table
                                    - hwpunit_to_px(host_first.vertical_pos, self.dpi)
                                    + hwpunit_to_px(next_first.vertical_pos, self.dpi);
                                next_first.vertical_pos > host_first.vertical_pos
                                    && (next_ladder_y - y_offset).abs() <= 0.5
                            });
                    if let Some(advance) = reflow_host_tail {
                        y_offset += advance;
                    } else if gap > 0 && !ladder_already_at_flow {
                        y_offset += hwpunit_to_px(gap, self.dpi);
                    }
                    // [#9673] 밀린 것은 뒤 문단의 줄이다. 흐름(문단 윗변)은 띠 아래끝에서 뒤 문단
                    // 앞 간격만큼 위에서 닫는다(조판 `host_spacing` 과 같은 값).
                    if stack_closes_at_outer_box {
                        if let Some(next_style) = paragraphs
                            .get(para_index + 1)
                            .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
                        {
                            y_offset -= next_style.spacing_before;
                        }
                    }
                } else if let Some(advance) = reflow_host_tail {
                    y_offset += advance;
                }
            }
            if let Some((x_start, x_end, raw_top, lane_top, global_y_before, stored_flow_advance)) =
                para_float_lane_info
            {
                let reserved_height = (y_offset - lane_top).max(0.0);
                let lanes = para_float_lanes.entry(para_index).or_default();
                lanes.place(
                    Some(control_index),
                    x_start,
                    x_end,
                    raw_top,
                    reserved_height,
                );
                let single_positive_empty_float_before_plain_text = para
                    .controls
                    .get(control_index)
                    .and_then(|control| match control {
                        Control::Table(table) => native_empty_host_rowbreak_line_advance_hu(
                            self.profile.get().hwp5_stored_pagination_layout(),
                            para,
                            table,
                            paragraphs.get(para_index + 1),
                        )
                        .map(|line_advance| (table.as_ref(), line_advance)),
                        _ => None,
                    });
                // [#6147] #2439 의 특수형이 아닌 빈 앵커 밴드도 저장 사다리가
                // host 줄 advance 만 증언하면 그 줄을 흐름에 계상한다.
                let stored_empty_anchor_band_host_tail_px =
                    (single_positive_empty_float_before_plain_text.is_none())
                        .then(|| {
                            stored_empty_anchor_band_host_line_advance_hu(
                                self.profile.get().hwp5_stored_pagination_layout()
                                    || self.profile.get().hwpx_stored_layout(),
                                para,
                                control_index,
                                paragraphs.get(para_index + 1),
                            )
                            .or_else(|| {
                                let Control::Table(table) = para.controls.get(control_index)? else {return None;};
                                crate::renderer::float_placement::stored_empty_rowbreak_host_before_unstored_text(
                                    self.profile.get().hwp5_stored_pagination_layout() && !self.profile.get().session_edited(),
                                    para, table, para_index.checked_sub(1).and_then(|i| paragraphs.get(i)),
                                    paragraphs.get(para_index + 1), styles, self.dpi,
                                )
                            })
                            .map(|line_advance| {
                                let outer_bottom = match para.controls.get(control_index) {
                                    Some(Control::Table(table)) => table.outer_margin_bottom as i32,
                                    Some(Control::Picture(picture)) => {
                                        i32::from(picture.common.margin.bottom)
                                    }
                                    Some(Control::Shape(shape)) => {
                                        i32::from(shape.common().margin.bottom)
                                    }
                                    _ => 0,
                                };
                                hwpunit_to_px(line_advance, self.dpi)
                                    + hwpunit_to_px(outer_bottom, self.dpi)
                            })
                        })
                        .flatten();
                let deferred_empty_offset_float_bottom = deferred_empty_float_anchor_y.map(|_| {
                    let outer_bottom = para
                        .controls
                        .get(control_index)
                        .and_then(|control| match control {
                            Control::Table(table) => Some(table.outer_margin_bottom as i32),
                            _ => None,
                        })
                        .unwrap_or(0);
                    lanes.max_bottom() + hwpunit_to_px(outer_bottom, self.dpi)
                });
                let lane_flow_bottom = if let Some(placement) = ctx
                    .paragraph_float_placements
                    .get(&(para_index, control_index))
                {
                    // 같은 수용 프레임이 실제 배치 원점과 흐름 끝을 함께 소유한다.
                    // 뒤의 앵커·호스트 꼬리 분기가 이 끝점을 덮어쓰지 않아야 한다.
                    col_area.y
                        + if matches!(
                            placement.flow,
                            super::float_placement::ParagraphFloatFlow::ComputedEmptyHost { .. }
                        ) {
                            placement.paragraph_end(global_y_before - col_area.y, 0.0)
                        } else {
                            placement.occupied_bottom
                        }
                } else if let Some(bottom) = deferred_empty_offset_float_bottom {
                    // 생성 본문을 먼저 gap에 배치한 뒤에는 offset을 뺀 예약 높이가 아니라
                    // 실제 표 하단과 바깥 아래 여백까지 흐름을 진행해야 다음 문단이 표와
                    // 겹치지 않는다.
                    bottom
                } else if let Some((table, line_advance)) =
                    single_positive_empty_float_before_plain_text
                {
                    // #2439: a single empty-host TopAndBottom float followed by an ordinary
                    // text paragraph must clear the table's painted lane. `global + reserved`
                    // below deliberately omits the visual vertical offset; using it here put
                    // the signature line inside the table by exactly that offset.
                    let stored_rowbreak_host_tail = hwpunit_to_px(line_advance, self.dpi)
                        + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                    lanes.max_bottom() + stored_rowbreak_host_tail
                } else if let Some(host_tail) = stored_empty_anchor_band_host_tail_px {
                    // [#6147] 저장 사다리가 host 줄 advance 만 증언하는 빈 앵커 밴드는
                    // 그 줄 상자를 개체 아래에 실제로 차지한다 — #2439 와 같은 꼬리
                    // (줄 advance + 바깥 아래 여백)를 페인트 lane 하단에 얹는다.
                    lanes.max_bottom() + host_tail
                } else if is_current_empty_square_sibling_float {
                    // 두 Square 표는 x lane이 겹치지 않으면 같은 raw top을 사용한다.
                    // 첫 표의 전역 cursor를 둘째 표의 base로 더하지 않아야 가로 pair가
                    // 다시 세로로 누적되지 않는다.
                    lanes.max_bottom()
                } else if is_current_empty_para_float {
                    let is_native_picture_caption_float =
                        self.profile.get().hwp5_stored_pagination_layout()
                            && para.controls.get(control_index).is_some_and(|control| {
                                matches!(control, Control::Table(table)
                                    if is_two_row_picture_caption_rowbreak_table(table)
                                        && signed_hwpunit(table.common.vertical_offset) > 0)
                            });
                    // Empty-anchor TopAndBottom tables can encode a visual
                    // vertical offset separately from the flow height measured
                    // by pagination. Keep the table painted at lane_top, but
                    // advance following items by the reserved table height only.
                    //
                    // 단, native HWP의 2행 그림+caption RowBreak 표는 caption 행까지
                    // 표의 실제 paint 영역이다. 표 뒤에 빈 guide 문단이 끼고 그 다음
                    // 본문이 과거 vpos로 되감기는 형상에서는 `global + reserved`가
                    // 양수 vertical offset만큼 caption 하단보다 위에 남는다. 그 상태로
                    // 후속 본문을 배치하면 caption과 겹친다(정책연구 p182, pi=1904).
                    // 이 구조만 lane의 물리 하단을 flow floor로 삼는다. 일반 empty
                    // float의 offset-only 예약 계약은 그대로 유지한다.
                    //
                    // [#5870] 저장 사다리가 물리 공식(v_off + outer_top + 표높이 +
                    // outer_bottom)과 정확히 일치하는 문단은 한글이 그 합만큼 흐름을
                    // 전진시킨 증거이므로 여분을 마저 계상한다 — 아니면 다음 빈-host
                    // float 가 그만큼 위로 올라와 겹친다(10645 40쪽 결재란 19.7px 침범).
                    // typeset 의 place_table_with_text 흐름 가산과 대칭. 광역 규칙이
                    // 아닌 문단 단위 증거 게이트인 근거는 helper 주석(#2097 반증)에.
                    // [#6032] anchor 가 저장 vpos 로 되감겨 스냅된 문단은 "후속이
                    // 텍스트면 저장 vpos 재고정으로 무결" 전제가 깨진다(후속 문단
                    // 재고정이 발동하지 않는 형상) — 사다리 정확일치 증거가 있으면
                    // 후속이 일반 텍스트여도 여분을 계상한다.
                    let physical_ladder_extras_px =
                        ((self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout())
                            && (rewind_anchor_snapped
                                || paragraphs
                                    .get(para_index + 1)
                                    .is_some_and(para_is_empty_topbottom_table_anchor))
                            && para
                                .controls
                                .iter()
                                .filter(|control| matches!(control, Control::Table(_)))
                                .count()
                                == 1)
                            .then(|| {
                                let host_vpos = para
                                    .line_segs
                                    .iter()
                                    .find(|seg| seg.tag & 0x8000_0000 == 0)
                                    .map(|seg| seg.vertical_pos)?;
                                let next_vpos = paragraphs
                                    .get(para_index + 1)?
                                    .line_segs
                                    .iter()
                                    .find(|seg| seg.tag & 0x8000_0000 == 0)
                                    .map(|seg| seg.vertical_pos)?;
                                match para.controls.get(control_index)? {
                                    Control::Table(table) => empty_host_physical_ladder_extras_hu(
                                        table, host_vpos, next_vpos,
                                    )
                                    .map(|extras_hu| hwpunit_to_px(extras_hu as i32, self.dpi)),
                                    _ => None,
                                }
                            })
                            .flatten();
                    // 저장 사다리가 전체 흐름 상자를 증명한 경우에는 그 높이가
                    // 예약량이다. 앞 표 때문에 저장 원점과 paint 원점이 달라져도
                    // 두 원점의 차이를 높이에 더하지 않는다. 테두리 원점만 알려진
                    // 앵커는 기존 offset/예약 계약으로 처리한다.
                    if let Some(advance) = stored_flow_advance {
                        global_y_before + advance
                    } else if is_native_picture_caption_float {
                        lanes.max_bottom()
                    } else {
                        global_y_before + reserved_height + physical_ladder_extras_px.unwrap_or(0.0)
                    }
                } else {
                    lanes.max_bottom()
                };
                y_offset = global_y_before.max(lane_flow_bottom);
            }
            if tac_seg_applied {
                // [hwpdf cycle#3 — 폴백 한정] control_index 는 컨트롤 배열 인덱스지 줄
                // 인덱스가 아니다. 표 앞 비가시 컨트롤(SectionDef/ColumnDef/책갈피 등)은
                // 줄 seg 를 만들지 않아 get(control_index)=None 이 되며, 이때는 표가 곧
                // 호스트 줄이므로 마지막(=유일) seg 의 줄간격을 적용해야 후속 본문이
                // 위로 당겨지지 않는다.
                //
                // 단, 표 앞에 가시 개체(그림/그리기/표)가 있으면 그 개체들은 별도
                // 경로로 배치되고 다음 문단 위치가 파일 lineseg(vpos=lh+sp 포함)로 이미
                // 확정되므로, 여기서 줄간격을 다시 더하면 이중 적용된다(test_521: 이메일
                // 박스 TAC 표 앞 그림 2개 → 한컴 간격은 호스트 줄간격 제외, gap≈20px).
                // → 폴백은 표 앞 컨트롤이 전부 비가시일 때로 한정한다.
                // 용지·쪽 기준 글 앞/뒤(InFrontOfText·BehindText) 비-TAC 개체는 host 줄과 무관한
                // 겹침 장식이라 다음 문단 위치를 확정하지 않는다 — 표 줄의 줄간격(음수 포함)을
                // 버릴 근거가 아니다(36369627 1쪽: 용지 기준 글앞 직선 뒤 TAC 표 줄 ls −252,
                // 저장 다음 문단 16018 = 16270 − 252). 문단 기준 글앞 도형은 host 줄에 묶여
                // 종전 계약을 따른다(aaaaaa 13쪽 pi=206: 저장 46326 = 13680 + 32546 + 100,
                // ls −1100 미적용).
                let only_invisible_before_tac = para.controls
                    [..control_index.min(para.controls.len())]
                    .iter()
                    .all(|c| {
                        let overlay = |common: &crate::model::shape::CommonObjAttr| {
                            !common.treat_as_char
                                && matches!(
                                    common.text_wrap,
                                    TextWrap::InFrontOfText | TextWrap::BehindText
                                )
                                && matches!(
                                    common.vert_rel_to,
                                    crate::model::shape::VertRelTo::Paper
                                        | crate::model::shape::VertRelTo::Page
                                )
                        };
                        match c {
                            Control::Shape(shape) => overlay(shape.common()),
                            Control::Picture(picture) => overlay(&picture.common),
                            Control::Table(_) => false,
                            _ => true,
                        }
                    });
                // [#4622 · #4599 ⑦] control_index 를 seg 인덱스로 쓰는 폴백은 표 앞에 자기
                // 줄이 있는 문단에서 어긋난다 — 36392662 p1 pi7: seg0(공백 줄,
                // lh=1300·ls=-1300)을 표 줄로 오인해 아래 음수-ls 리셋이 advance=0
                // 으로 흐름을 문단 시작에 되돌렸고, 후속 '나' 절이 6×6 표 위에 77px
                // 겹쳤다(한글 2022 PDF·저장 사다리 모두 표 아래 627.7 실측 — 표 줄은
                // seg1, lh=13377=표+여백). #4531 이 native 한정으로 도입한 앵커 사영
                // (control_line_seg_index)을 **전 세그 저장-태그** hwpx 사다리로
                // 확장한다 — 종전 hwpx 제외 근거(56734607 계산-lineseg 회귀)는 저장
                // 태그 검사로 배제된다.
                let all_segs_stored = !para.line_segs.is_empty()
                    && para.line_segs.iter().all(|s| {
                        s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    });
                // 사영 채택은 그 seg 가 실제 표 줄이라는 기하 증거(lh ≥ 표 선언 높이)
                // 가 있을 때만 — 무증거 사영은 body 전체를 +10px 급 과전진시키는
                // 반증(156556059 p3, 쪽번호 앵커 실측)이 나왔다.
                // 표 앞 가시 개체(그림/도형/표) 보유 문단은 test_521 계약(이중 가산
                // 방지, host_seg=None)을 유지한다 — 사영이 이를 우회하면 ls 가 재가산
                // 된다(156556059 p3 pi40: TAC 앞 Shape, +10.4px 반증 실측).
                // HWP5와 그 marker HWPX도 컨트롤 번호와 저장 줄 번호가 다르다.
                // 앞 텍스트 줄의 음수 줄간격으로 표 뒤 흐름을 되돌리지 않도록,
                // 표 높이를 담은 실제 소속 줄을 같은 사영으로 고른다.
                // 용지 고정 그림과 글 앞/뒤 중첩 표는 host 줄의 흐름을 소유하지 않는다. 원본
                // 표 줄과 다음 줄이 정확히 이어지는 경우에는 그 장식 때문에
                // 표의 후행 간격을 버리지 않는다. 흐름을 전진시키는 문단 상대 개체는 기존
                // 이중 가산 방지 계약을 그대로 따른다.
                let has_only_flow_neutral_decorations_before_tac = para.controls
                    [..control_index.min(para.controls.len())]
                    .iter()
                    .all(|control| match control {
                        Control::Picture(picture) => {
                            !picture.common.treat_as_char
                                && picture.common.vert_rel_to
                                    == crate::model::shape::VertRelTo::Paper
                        }
                        Control::Table(table) => {
                            crate::renderer::float_placement::nested_table_is_overlay(table)
                        }
                        Control::Shape(_) => false,
                        _ => true,
                    });
                let continuous_stored_table_line =
                    self.profile.get().hwp5_stored_pagination_layout()
                        && has_only_flow_neutral_decorations_before_tac
                        && control_line_seg_index(para, control_index)
                            .and_then(|index| para.line_segs.get(index))
                            .is_some_and(|seg| {
                                crate::renderer::composer::tac_next_line_full_spacing(
                                    para,
                                    paragraphs.get(para_index + 1),
                                    styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map_or(0.0, |shape| shape.spacing_after),
                                    paragraphs
                                        .get(para_index + 1)
                                        .and_then(|next| {
                                            styles.para_styles.get(next.para_shape_id as usize)
                                        })
                                        .map_or(0.0, |shape| shape.spacing_before),
                                    seg,
                                    self.profile.get(),
                                    self.dpi,
                                )
                            });
                // 같은 저장 줄에 앵커된 비-TAC 어울림 도형은 별도 글줄을
                // 소비하지 않는다. 그림·다른 표·TAC 도형은 기존 별도 점유
                // 경로를 유지한다. 가시 여부 대신 원시 슬롯의 줄 소속을 본다.
                let shared_row_float_before_tac = control_line_seg_index(para, control_index)
                    .is_some_and(|owner| {
                        para.controls[..control_index.min(para.controls.len())]
                            .iter()
                            .enumerate()
                            .all(|(index, control)| match control {
                                Control::Shape(shape) => {
                                    !shape.common().treat_as_char
                                        && matches!(
                                            shape.common().text_wrap,
                                            crate::model::shape::TextWrap::Square
                                        )
                                        && control_line_seg_index(para, index) == Some(owner)
                                }
                                Control::Table(_) | Control::Picture(_) | Control::Equation(_) => {
                                    false
                                }
                                _ => true,
                            })
                    });
                // [#8418] 앞 가시 개체가 모두 표보다 앞 저장 줄에 있으면 표 줄을 공유하지
                // 않는다. test_521 의 이중 가산 방지는 같은 줄의 개체가 다음 문단 위치를
                // 이미 확정할 때의 계약이다 — 앞 줄의 도형 때문에 이 표 줄의 줄간격을
                // 버리면 뒤 본문이 그만큼 당겨진다(30269 p12: 도형 두 개는 줄 0, 소제목
                // 표는 줄 1 → ls 1352HU 누락, 조판은 이미 같은 간격을 수용).
                // 음수 간격은 별도로 저장 원점의 연속성을 확인한다.
                // 글앞 도형 뒤 표는 제외한다(aaaaaa p21, ls -1100).
                // 앞 개체는 글자처럼 취급되어 자기 저장 줄 안에서만 흐름을 소비해야 한다.
                // 비-TAC 개체는 스스로 흐름을 밀 수 있어 test_521 계약을 그대로 따른다
                // (젠더폭력 보고서 p111: 자리차지 그림 + 2줄 뒤 TAC 표 반례).
                let all_visible_on_earlier_lines = control_line_seg_index(para, control_index)
                    .is_some_and(|owner| {
                        para.controls[..control_index.min(para.controls.len())]
                            .iter()
                            .enumerate()
                            .all(|(index, control)| {
                                let treat_as_char = match control {
                                    Control::Table(table) => table.common.treat_as_char,
                                    Control::Picture(picture) => picture.common.treat_as_char,
                                    Control::Shape(shape) => shape.common().treat_as_char,
                                    _ => return true,
                                };
                                treat_as_char
                                    && control_line_seg_index(para, index)
                                        .is_some_and(|line| line < owner)
                            })
                    });

                // 표 줄이 되감겨 새 쪽을 열면 앞 줄의 개체는 모두 앞 쪽에 남는다. 이 쪽의 다음 문단
                // 위치를 정할 개체가 없으므로 이 표 줄의 줄간격을 그대로 소비한다(보도자료 붙임
                // 제목 표: 줄 0 = 65677, 줄 1 = 0, 다음 문단 3949 = 3297 + 652, 문서 이슈 #196).
                // 글자처럼 취급하지 않는 개체는 이 줄의 높이에도 다음 문단 위치에도 들어 있지 않다.
                let earlier_objects_stay_on_previous_page =
                    control_line_seg_index(para, control_index).is_some_and(|owner| {
                        let (Some(line), Some(before)) = (
                            para.line_segs.get(owner),
                            owner
                                .checked_sub(1)
                                .and_then(|index| para.line_segs.get(index)),
                        ) else {
                            return false;
                        };
                        line.vertical_pos < before.vertical_pos
                            && para.controls[..control_index.min(para.controls.len())]
                                .iter()
                                .enumerate()
                                .all(|(index, control)| {
                                    !matches!(
                                        control,
                                        Control::Table(_) | Control::Picture(_) | Control::Shape(_)
                                    ) || !match control {
                                        Control::Table(table) => table.common.treat_as_char,
                                        Control::Picture(picture) => picture.common.treat_as_char,
                                        Control::Shape(shape) => shape.common().treat_as_char,
                                        _ => false,
                                    } || control_line_seg_index(para, index)
                                        .is_some_and(|line| line < owner)
                                })
                            && paragraphs
                                .get(para_index + 1)
                                .and_then(|next| next.line_segs.first())
                                .is_some_and(|next| {
                                    next.vertical_pos
                                        == line.vertical_pos + line.line_height + line.line_spacing
                                })
                    });
                let visible_before_tac_on_earlier_lines = (all_visible_on_earlier_lines
                    || earlier_objects_stay_on_previous_page)
                    && control_line_seg_index(para, control_index).is_some_and(|owner| {
                        owner > 0
                            && para
                                .line_segs
                                .get(owner)
                                .is_some_and(|seg| seg.line_spacing > 0)
                    });
                // [#10233] 저장 사다리가 머리 자리차지 표 상자를 host 첫 줄 위에서 닫았고
                // (`stored_inline_host_line_top_below_float`) 이 표 줄이 그 뒤 줄이면, 앞 표는
                // 표 줄을 공유하지 않는다. test_521 의 같은 줄 이중 가산 계약의 대상이 아니며
                // 조판도 이 줄간격을 흐름에 싣는다 — 버리면 다음 문단이 그만큼 당겨진다
                // (36306566 1쪽: 표 줄 ls 780HU = 10.4px).
                let float_box_closed_above_tac_line = control_line_seg_index(para, control_index)
                    .is_some_and(|owner| owner > 0)
                    && crate::renderer::float_placement::stored_inline_host_line_top_below_float(
                        para,
                        paragraphs.get(para_index + 1),
                    )
                    .is_some();
                // #10762. 음수 간격도 표가 독립 저장 줄을 소유하고 뒤 문단까지
                // 저장 원점이 정확히 이어지면 같은 줄 상자에서 한 번만 전진한다.
                // 앞 자리차지 표의 하단이 첫 저장 줄 원점인 경우도 앞 표는
                // 이 줄의 소유자가 아니다. 실제 줄 상자의 닫힘을 따로 확인한다.
                let float_before_signed_line = self.profile.get().hwpx_stored_layout()
                    && para.line_segs.len() == 1
                    && para.line_segs[0].line_spacing < 0
                    && crate::renderer::float_placement::stored_inline_host_line_top_below_float(
                        para,
                        paragraphs.get(para_index + 1),
                    )
                    .is_some_and(|height| height > 0);
                let signed_line = if self.profile.get().hwpx_stored_layout()
                    && all_segs_stored
                    && (all_visible_on_earlier_lines || float_before_signed_line)
                    && !para.cell_format_vpos_dirty
                    && !para.controls[..control_index]
                        .iter()
                        .any(|control| matches!(control, Control::Equation(_) | Control::Form(_)))
                {
                    paragraphs.get(para_index + 1).and_then(|next| {
                        closed_negative_tac_line(para, control_index, next, styles, self.dpi)
                    })
                } else {
                    None
                };
                let projected_seg = if (self.profile.get().hwp5_stored_pagination_layout()
                    || (self.profile.get().hwpx_stored_layout() && all_segs_stored))
                    && (only_invisible_before_tac
                        || continuous_stored_table_line
                        || shared_row_float_before_tac
                        || visible_before_tac_on_earlier_lines
                        || float_box_closed_above_tac_line)
                {
                    let table_h = para.controls.get(control_index).and_then(|c| match c {
                        Control::Table(t) if t.common.height < 0x8000_0000 => {
                            Some(t.common.height as i64)
                        }
                        _ => None,
                    });
                    control_line_seg_index(para, control_index)
                        .and_then(|idx| para.line_segs.get(idx))
                        .filter(|seg| table_h.is_some_and(|h| i64::from(seg.line_height) >= h))
                } else {
                    None
                };
                let host_seg = signed_line
                    .map(|(owner, _)| &para.line_segs[owner])
                    .or(projected_seg)
                    .or_else(|| para.line_segs.get(control_index))
                    .or_else(|| {
                        if only_invisible_before_tac {
                            para.line_segs.last()
                        } else {
                            None
                        }
                    });
                // [Task #2220] 저장 host lh 가 표 outer_margin 을 포함하는 증거
                // (lh ≥ 표 선언높이 + om 상하합, 주보 p1: 24700 = 22996 + 852×2).
                // 이 경우 저장 lh 기반 advance 는 문단 줄 상단(para_y) 기준이어야
                // 하며, om_top 선가산분·om_bottom 후가산(#521)을 겹치면 om 상하합
                // (1704HU=22.7px)만큼 후속 본문이 밀려 단 하단이 절단된다.
                let mut stored_lh_covers_om = false;
                let ps_id_for_ls = composed
                    .get(para_index)
                    .map(|c| c.para_style_id as usize)
                    .unwrap_or(para.para_shape_id as usize);
                let fresh_tac_metric = crate::renderer::tac_table_affect_line_spacing_metrics(
                    para,
                    self.dpi,
                    styles,
                    styles.para_styles.get(ps_id_for_ls),
                );
                if let Some((_, leading)) = fresh_tac_metric {
                    y_offset += leading;
                } else if let Some(seg) = host_seg {
                    if seg.line_spacing > 0 {
                        let native_stored_layout =
                            self.profile.get().hwp5_stored_pagination_layout()
                                && !self.profile.get().session_edited();
                        y_offset += if crate::renderer::composer::tac_next_line_full_spacing(
                            para,
                            paragraphs.get(para_index + 1),
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |shape| shape.spacing_after),
                            paragraphs
                                .get(para_index + 1)
                                .and_then(|next| {
                                    styles.para_styles.get(next.para_shape_id as usize)
                                })
                                .map_or(0.0, |shape| shape.spacing_before),
                            seg,
                            self.profile.get(),
                            self.dpi,
                        ) {
                            hwpunit_to_px(seg.line_spacing, self.dpi)
                        } else {
                            crate::renderer::composer::tac_host_trailing_spacing_at_boundary(
                                para,
                                paragraphs.get(para_index + 1),
                                control_index,
                                seg,
                                self.profile.get().hwpx_stored_layout(),
                                native_stored_layout,
                                !self.profile.get().hangul2024_layout(),
                                self.dpi,
                            )
                        };
                        // 조판(place_table_with_text)과 같이 표 줄 뒤 컨트롤 전용 저장 줄의
                        // 줄 상자를 쌓는다.
                        let single_tac = para
                            .controls
                            .iter()
                            .filter(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                            .count()
                            == 1;
                        let seg_line =
                            control_line_seg_index(para, control_index).filter(|&line| {
                                para.line_segs
                                    .get(line)
                                    .is_some_and(|table_line| std::ptr::eq(table_line, seg))
                            });
                        if let Some(table_line) = seg_line.filter(|_| single_tac) {
                            if let Some(tail) =
                                crate::renderer::tac_host_control_only_tail_hu(para, table_line)
                            {
                                y_offset += hwpunit_to_px(tail, self.dpi);
                            }
                        }
                    } else if seg.line_spacing < 0 {
                        // 음수 ls (Fixed 줄간격 TAC 표): y를 문단 advance로 리셋 (Task #9)
                        // 표 렌더 높이가 아닌, 일반 문단과 동일한 lh+ls advance 사용
                        let advance =
                            hwpunit_to_px(seg.line_height + seg.line_spacing, self.dpi).max(0.0);
                        stored_lh_covers_om = matches!(
                            para.controls.get(control_index),
                            Some(Control::Table(t))
                                if t.common.height < 0x8000_0000
                                    && i64::from(seg.line_height)
                                        >= t.common.height as i64
                                            + t.outer_margin_top as i64
                                            + t.outer_margin_bottom as i64
                                            - 10
                                    && t.outer_margin_top as i64 + t.outer_margin_bottom as i64 > 0
                        );
                        // 저장 줄 전진은 줄 윗변부터 잰다. 단 위끝 문단이라도 저장 첫 줄 vpos 가
                        // 자기 앞 간격과 같으면(쪽 원점 0 + 앞 간격) 표는 그 앞 간격 아래에 놓였다 —
                        // 조판 상한(`tac_reconcile`)과 같은 증거로 그 몫을 원점에 넣는다.
                        // [#9479] 02634 첫 문단 4×5 표: vpos 500 = 앞 간격, lh 16866 ls −1300.
                        // [#8483] 바깥 여백은 부호가 있는 값이다. 합이 양수가 아니어도
                        // 측정과 같은 저장 줄·캡션·후속 문단의 전진 등식이 성립하면
                        // 표가 그 줄을 소유하며 앞 간격도 줄 위끝에 포함된다.
                        let stored_column_top_spacing_before = if (para_y_for_table - col_area.y).abs() < 1.0
                            && (self.profile.get().hwpx_stored_layout()
                                || self.profile.get().hwp5_stored_pagination_layout())
                            && !self.profile.get().session_edited()
                            && crate::renderer::stored_page_origin::stored_first_margin_is_page_relative(
                                para,
                                paragraphs.get(para_index + 1),
                                styles,
                                self.dpi,
                            ) {
                            stored_lh_covers_om |= paragraphs.get(para_index + 1).is_some_and(|next| {
                                crate::renderer::float_placement::stored_tac_line_successor_advance(
                                    para, control_index, next, styles, self.dpi,
                                )
                                .is_some()
                            });
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before.max(0.0))
                        } else {
                            0.0
                        };
                        y_offset = if stored_lh_covers_om {
                            // [#8481] 표를 그린 줄 위끝이 문단 상단 + 앞 간격이면 저장 줄 전진도
                            // 그 줄 위끝에서 잰다. 조판(`place_table_with_text`)은 앞 간격을 더한
                            // 줄 위끝에서 lh+ls 를 전진한다(저장 사다리: 1490000-201900079 구역 3
                            // pi=1 vpos 3252 → pi=2 vpos 5352 = 2264 − 564 + 뒤 400, 앞 간격 3000).
                            let spacing_before = styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |shape| shape.spacing_before);
                            let drawn_line_top = match para.controls.get(control_index) {
                                Some(Control::Table(t)) => {
                                    tac_table_y_before
                                        - hwpunit_to_px(t.outer_margin_top as i32, self.dpi)
                                }
                                _ => para_y_for_table,
                            };
                            let line_top = if signed_line
                                .is_some_and(|(owner, _)| owner > 0 || float_before_signed_line)
                                || (spacing_before > 0.0
                                    && (drawn_line_top - para_y_for_table - spacing_before).abs()
                                        <= 0.5)
                            {
                                drawn_line_top
                            } else {
                                para_y_for_table + stored_column_top_spacing_before
                            };
                            line_top + advance
                        } else {
                            tac_table_y_before + advance
                        };
                        if let Some((_, tail)) = signed_line {
                            y_offset += hwpunit_to_px(tail, self.dpi);
                        }
                    }
                } else if crate::renderer::para_has_no_stored_line_segs(para) {
                    // [#5788] 저장 lineseg 가 없는(기계생성) 문서는 앵커 줄의 trailing
                    // line_spacing 을 실을 seg 가 없어 표 아래 문단이 그만큼 붙는다
                    // (3190263: 표 19개 × −9.2px 누적으로 8쪽 vs 한글 9쪽; 한글 계산
                    // 조판은 앵커 줄간격을 더한다). 문단 스타일의 퍼센트 줄간격을
                    // 앵커 글꼴 크기로 환산해 보충한다 — 저장 lineseg 보유 문서
                    // (#1116 핀 계열)는 위 경로 그대로라 불변.
                    let font_size = para
                        .char_shapes
                        .first()
                        .and_then(|cs| styles.char_styles.get(cs.char_shape_id as usize))
                        .map(|c| c.font_size)
                        .unwrap_or(0.0);
                    if let Some(ps) = styles.para_styles.get(ps_id_for_ls) {
                        use crate::model::style::LineSpacingType;
                        let extra = match ps.line_spacing_type {
                            LineSpacingType::Percent if ps.line_spacing > 100.0 => {
                                font_size * (ps.line_spacing - 100.0) / 100.0
                            }
                            LineSpacingType::SpaceOnly => ps.line_spacing.max(0.0),
                            _ => 0.0,
                        };
                        if extra > 0.0 {
                            y_offset += extra;
                        }
                    }
                }
                let comp = composed.get(para_index);
                let ps_id = comp
                    .map(|c| c.para_style_id as usize)
                    .unwrap_or(para.para_shape_id as usize);
                // A visible same-paragraph tail transfers after-spacing to the
                // paragraph's last emitted item, not merely its last text fragment.
                // Whitespace-only tails are skipped above and do not own completion.
                if let Some(ps) = styles.para_styles.get(ps_id) {
                    if ps.spacing_after > 0.0
                        && ctx.tac_text_tail_spacing_after(para_index).is_none()
                        && ctx
                            .tac_shape_tail_spacing_after_table(para_index, control_index)
                            .is_none()
                    {
                        y_offset += ps.spacing_after;
                    }
                }
                // [Task #521] TAC 표 outer_margin_bottom 적용 (한컴 명세 정합).
                // layout_partial_table_item:2642-2647 와 동일 처리. lh = cell_h +
                // outer_margin_bottom 으로 한컴이 정의하므로, layout_table 가
                // cell_h 만 advance 한 후 outer_margin_bottom 을 별도 적용해야
                // 다음 paragraph 가 정합 (exam_eng p2 18번 ① 위치 -8 px shortfall).
                let outer_margin_bottom_px =
                    if let Some(Control::Table(t)) = para.controls.get(control_index) {
                        hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                    } else {
                        0.0
                    };
                // [Task #2220] 저장 lh 가 om 을 포함한 advance 를 썼으면 om_bottom
                // 은 이미 반영됨 — #521 후가산은 그 외 경로에만 적용.
                if outer_margin_bottom_px > 0.0 && !stored_lh_covers_om {
                    y_offset += outer_margin_bottom_px;
                }
                // 앞선 글앞 장식 도형은 호스트 줄의 흐름에 참여하지 않아 `host_seg`를
                // 의도적으로 비운다. 그 경우 물리 표 상자를 포함한 실제 소유 줄의
                // 음수 Fixed 줄간격도 누락된다. 표 paint와 outer margin은 위에서 이미
                // 반영했으므로, 뒤 문단의 흐름에만 이 저장 간격을 더한다(#7333 p13,
                // p16~21). 양수 간격 및 일반 가시 개체 조합은 기존 분기를 유지한다.
                if self.profile.get().hwp5_stored_pagination_layout() {
                    if let Some(deduction_hu) =
                        tac_in_front_decoration_fixed_line_spacing_deduction_hu(para, control_index)
                    {
                        y_offset -= hwpunit_to_px(deduction_hu, self.dpi);
                    }
                    // Full-band 빈 TAC carrier는 표의 paint origin과 다음 문단 top을
                    // 같은 저장 LINE_SEG 사다리에 기록한다. 앞 InFrontOfText 장식이
                    // host_seg의 일반 후가산을 막아도, 이 정확한 등식이 성립하면
                    // 다음 문단의 저장 top보다 흐름이 위에 남아서는 안 된다(#7333
                    // p14·p22·p23·p33). 계산된 일반 TAC 흐름이 이미 더 아래면 유지한다.
                    if let Some(stored_flow_end) =
                        para.controls
                            .get(control_index)
                            .and_then(|control| match control {
                                Control::Table(table) => {
                                    paragraphs.get(para_index + 1).and_then(|following| {
                                        stored_empty_full_band_tac_table_flow_end(
                                            para,
                                            control_index,
                                            table,
                                            following,
                                            col_area,
                                            self.dpi,
                                        )
                                    })
                                }
                                _ => None,
                            })
                    {
                        y_offset = y_offset.max(stored_flow_end);
                    }
                }
                self.collect_tac_paragraph_fill(
                    para,
                    composed.get(para_index),
                    styles,
                    col_node,
                    col_area,
                    para_index,
                    control_index,
                    para_y_for_table,
                    y_offset,
                    None,
                );
                return (y_offset, true);
            }
            // ── 같은 문단의 인라인 TAC 표 렌더링 ──
            if !is_tac {
                let seg_width =
                    effective_tac_segment_width_hu(para, px_to_hwpunit(col_area.width, self.dpi));
                for (ci, ctrl) in para.controls.iter().enumerate() {
                    if ci == control_index {
                        continue;
                    }
                    // [#7330] 조판기가 이 TAC 표를 같은 쪽의 독립 항목(`PageItem::Table`)으로
                    // 이미 내보냈으면 그 항목이 그린다. 여기서 또 그리면 같은 자리에 두 번
                    // 칠한다 — 36374873 결재란 3×4(pi=3 ci=1): render tree 에 같은 bbox 의
                    // Table 둘, 글자 겹침 10건. 독립 항목이 없는 문단(공백만 앞선 TAC 등)은
                    // 종전대로 이 경로가 그린다.
                    let emitted_as_own_item = page_content.column_contents.iter().any(|cc| {
                        cc.items.iter().any(|it| {
                            matches!(it, PageItem::Table { para_index: pi, control_index: c, .. }
                                if *pi == para_index && *c == ci)
                        })
                    });
                    if emitted_as_own_item {
                        continue;
                    }
                    if let Control::Table(inline_t) = ctrl {
                        if inline_t.common.treat_as_char
                            && crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(
                                inline_t,
                                seg_width,
                                para,
                                Some(styles),
                            )
                        {
                            let mt = measured_tables
                                .iter()
                                .find(|m| m.para_index == para_index && m.control_index == ci);
                            let alignment = composed
                                .get(para_index)
                                .map(|c| {
                                    styles
                                        .para_styles
                                        .get(c.para_style_id as usize)
                                        .map(|s| s.alignment)
                                        .unwrap_or(Alignment::Left)
                                })
                                .unwrap_or(Alignment::Left);
                            // paragraph_layout에서 계산된 인라인 좌표 사용
                            let inline_pos = tree.get_inline_shape_position(
                                page_content.section_index,
                                para_index,
                                ci,
                                None,
                            );
                            let (inline_x, inline_y) = if let Some((ix, iy)) = inline_pos {
                                (Some(ix), iy)
                            } else {
                                (None, para_y_for_table)
                            };
                            let tac_new_y = self.layout_table(
                                tree,
                                col_node,
                                inline_t,
                                page_content.section_index,
                                styles,
                                *outline_numbering_id,
                                col_area,
                                inline_y,
                                bin_data_content,
                                mt,
                                0,
                                Some((para_index, ci)),
                                alignment,
                                None,
                                0.0,
                                0.0,
                                inline_x,
                                None,
                                None,
                                None,
                                false,
                                false,
                                0.0,
                                None,
                                Self::standalone_table_char_border_fill(
                                    Some(para),
                                    inline_t,
                                    styles,
                                ),
                            );
                            y_offset = y_offset.max(tac_new_y);
                        }
                    }
                }
            }
            // 이월 표의 paint frame/cell height는 유지한다. 단, HWP5가 다음 문단에
            // 새 page-local LINE_SEG anchor를 저장한 좁은 형상에서는 stale cell bottom을
            // 후속 문단 flow로 소비하지 않는다.
            if let Some(next_flow_top) = relocated_next_flow_top {
                y_offset = next_flow_top;
            }
        }
        // A complete stored object frame owns the successor's line origin.
        // Consume that same accepted result after painting; generic empty-host
        // line advances above must not replace it with a separate cursor.
        // 글줄이 표 앞에 놓인 글 있는 호스트는 표 뒤에 자기 글줄 항목을 그린다. 그 글줄은 앵커
        // 자리에 놓이므로, 후속 줄 원점은 글줄 항목 뒤에 다음 문단이 소비한다(성북구 148쪽
        // 문단 1388: 제목 줄은 표 위, 다음 문단은 표 아래끝).
        let host_text_drawn_after = paragraphs.get(para_index).is_some_and(|host| {
            para_has_visible_text(host)
                && matches!(host.controls.get(control_index), Some(Control::Table(table))
                    if stored_host_lines_precede_float(host, table, control_index))
        });
        if let Some(origin) = ctx
            .paragraph_float_placements
            .get(&(para_index, control_index))
            .and_then(|placement| placement.stored_successor_line_origin)
            .filter(|_| !host_text_drawn_after)
        {
            // 뒤 문단이 문단 기준 표의 host 이면 흐름은 그 줄이 아니라 문단 윗변을 가리킨다
            // (조판 `prepare_block_table_entry` 와 같은 값).
            let successor_lift = (!self.profile.get().session_edited())
                .then(|| {
                    let host = paragraphs.get(para_index)?;
                    let Control::Table(table) = host.controls.get(control_index)? else {
                        return None;
                    };
                    crate::renderer::stored_float_anchor::closed_stack_successor_lift_px(
                        host,
                        paragraphs.get(para_index + 1)?,
                        table,
                        styles,
                        self.dpi,
                    )
                })
                .flatten()
                .unwrap_or(0.0);
            y_offset = col_area.y + origin - successor_lift;
        }
        (y_offset, false)
    }

    /// 어울림 배치 표 옆에 빈 리턴 문단을 렌더링
    /// 표는 왼쪽, 문단(하드 리턴)은 오른쪽에 배치
    /// `table_content_offset`: 현재 페이지에서 표시되는 표 콘텐츠의
    /// 어울림 배치 표 옆 문단 렌더링 (텍스트 문단 + 빈 리턴 ↵ 마크)
    ///
    /// table_content_offset: 분할 표에서 이전 페이지에 표시된 행 높이 합 (px)
    #[allow(clippy::too_many_arguments)]
    /// PartialTable PageItem 레이아웃 (layout_column_item에서 분리)
    #[allow(clippy::too_many_arguments)]
    fn layout_partial_table_item(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para_start_y: &mut std::collections::HashMap<usize, f64>,
        para_index: usize,
        control_index: usize,
        start_row: usize,
        end_row: usize,
        is_continuation: bool,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        row_cursor_is_nested: bool,
        end_row_height_override: Option<f64>,
        start_row_height_override: Option<f64>,
        remaining_child_row: Option<(usize, f64)>,
        straddle_row_relief: &[(usize, f64)],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        fragment_row_heights: Option<&[f64]>,
        fragment_block_frames: &[(usize, usize)],
        nested_row_trims: &[crate::renderer::pagination::NestedRowTrim],
        end_row_owns_stored_frame: bool,
        ctx: &ColumnItemCtx,
        mut y_offset: f64,
    ) -> f64 {
        let ColumnItemCtx {
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            measured_tables,
            col_area,
            outline_numbering_id,
            multi_col_width,
            wrap_around_paras,
            wrap_anchors,
            ..
        } = ctx;
        let computed_fragment_frame = ctx
            .paragraph_float_placements
            .get(&(para_index, control_index))
            .is_some_and(|placement| placement.split_host_prefix().is_some());
        let defer_visible_rowbreak_host_text = paragraphs.get(para_index).and_then(|para| {
            para.controls
                .get(control_index)
                .and_then(|ctrl| match ctrl {
                    Control::Table(t)
                        if crate::renderer::float_placement::partial_table_defers_visible_host(
                            para,
                            t,
                            control_index,
                        ) =>
                    {
                        Some(t.row_count as usize)
                    }
                    _ => None,
                })
        });
        // [Task #1755] typeset 이 host 텍스트 줄을 이월 전 쪽에 PartialParagraph 로
        // pre-emit 한 문단은 fragment 쪽 host 렌더(첫 부분/마지막 뒤 모두)를 억제한다.
        let host_pre_emitted = self.pre_emitted_host_paras.borrow().contains(&para_index);
        // [#7677] typeset 이 마지막 조각 뒤 host 글줄을 이 쪽에 `PartialParagraph` 로 예약했으면
        // (`post_emit_visible_rowbreak_host_text`) 그 항목이 그 줄을 그린다 — 조각 끝에서 문단을
        // 새로 시작하듯 앞 간격을 다시 더하는 지연 렌더를 하지 않는다.
        let host_item_emitted = page_content.column_contents.iter().any(|cc| {
            cc.items.iter().any(|item| {
                matches!(item, PageItem::PartialParagraph { para_index: pi, .. } if *pi == para_index)
            })
        });
        let render_deferred_rowbreak_host_text_after = !computed_fragment_frame
            && !host_pre_emitted
            && !host_item_emitted
            && defer_visible_rowbreak_host_text.is_some_and(|row_count| {
                is_continuation && end_cut.is_empty() && end_row >= row_count
            });
        // ── 분할 표 첫 부분: 호스트 문단 텍스트 렌더링 ──
        let opening_host_owns_lead = !computed_fragment_frame
            && paragraphs.get(para_index).is_some_and(|para| {
                matches!(para.controls.get(control_index), Some(Control::Table(table))
                if crate::renderer::float_placement::partial_table_opening_host_owns_lead(
                    para, table, control_index, host_pre_emitted,
                )
                    // 위쪽 어울림 표가 이 쪽에 이미 놓였으면 그 표가 host 글을 그렸다.
                    && !(matches!(table.common.text_wrap, TextWrap::Square)
                        && para.controls.iter().enumerate().any(|(index, control)| {
                            index != control_index
                                && matches!(control, Control::Table(sibling)
                                    if !sibling.common.treat_as_char
                                        && matches!(sibling.common.text_wrap, TextWrap::Square)
                                        && matches!(sibling.common.vert_rel_to, VertRelTo::Para)
                                        && signed_hwpunit(sibling.common.vertical_offset)
                                            < signed_hwpunit(table.common.vertical_offset))
                                && page_content
                                    .column_contents
                                    .iter()
                                    .flat_map(|column| &column.items)
                                    .any(|item| matches!(item, PageItem::Table { para_index: owner, control_index: ci }
                                        if *owner == para_index && *ci == index))
                        })))
            });
        if !is_continuation && opening_host_owns_lead {
            if let Some(para) = paragraphs.get(para_index) {
                let is_tac = para
                    .controls
                    .get(control_index)
                    .map(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                    .unwrap_or(false);
                if !is_tac {
                    let has_real_text =
                        para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                    if has_real_text {
                        if let Some(comp) = composed.get(para_index) {
                            let text_start_line = comp.lines.iter().position(|line| {
                                line.runs.iter().any(|r| {
                                    r.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                                })
                            });
                            if let Some(start_line) = text_start_line {
                                let text_end_line = comp
                                    .lines
                                    .iter()
                                    .rposition(|line| {
                                        line.runs.iter().any(|r| {
                                            r.text
                                                .chars()
                                                .any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                                        })
                                    })
                                    .map(|i| i + 1)
                                    .unwrap_or(comp.lines.len());
                                // [#6860] 자리차지 개체의 세로 원점은 문단 상단이 아니라 **앵커 줄** 상단이다.
                                // 호스트 줄을 표 위에 그리는 이 경로에서 원점을 옮기지 않으면 앞 줄이 캡션과
                                // 겹친다 (3067979: 줄 517.3/538.7 vs 캡션 534.1 — 20.8px 겹침).
                                let anchor_offset = match para.controls.get(control_index) {
                                    Some(Control::Table(t)) => stored_float_anchor_offset_px(
                                        para,
                                        t,
                                        control_index,
                                        self.dpi,
                                    ),
                                    _ => 0.0,
                                };
                                // 첫 줄이 아닌 앵커 줄의 위끝은 문단 앞 간격 아래다. 이 원점은 문단
                                // 위끝이라 앞 간격을 함께 더한다 — 조판 예산(`vert_offset_overhead`)과
                                // 같은 규칙이다(성북구 자원순환집행계획 138쪽 문단 1304 [표 6-8]).
                                let anchor_offset = if anchor_offset > 0.0 {
                                    anchor_offset
                                        + styles
                                            .para_styles
                                            .get(para.para_shape_id as usize)
                                            .map_or(0.0, |style| style.spacing_before.max(0.0))
                                } else {
                                    anchor_offset
                                };
                                // [#8715] 표를 품은 문단의 글 줄도 문단 머리(번호·글머리표)를 단다. 한/글 2020 Print:
                                // 상주시 별표 1쪽 「1. 요양시설·공생 …」. 마커는 첫 줄 조각에서만 그린다.
                                let numbered = self.apply_paragraph_numbering(
                                    Some(comp),
                                    para,
                                    styles,
                                    *outline_numbering_id,
                                );
                                let comp = numbered.as_ref().unwrap_or(comp);
                                para_start_y.insert(para_index, y_offset + anchor_offset);
                                let _text_y_end = self.layout_partial_paragraph(
                                    tree,
                                    col_node,
                                    para,
                                    Some(comp),
                                    styles,
                                    styles.hwp3_variant
                                        && self.endnote_para_source_for(para_index).is_none(),
                                    col_area,
                                    y_offset,
                                    start_line,
                                    text_end_line,
                                    page_content.section_index,
                                    para_index,
                                    Some(bin_data_content),
                                    wrap_anchors.get(&para_index),
                                    None,
                                );
                            }
                        }
                    }
                }
            }
        }
        let (pt_margin_left, pt_margin_right) = if let Some(para) = paragraphs.get(para_index) {
            let ps = styles.para_styles.get(para.para_shape_id as usize);
            let ml = ps.map(|s| s.margin_left).unwrap_or(0.0);
            let ind = ps.map(|s| s.indent).unwrap_or(0.0);
            let mr = ps.map(|s| s.margin_right).unwrap_or(0.0);
            // 나뉜 조각도 온전한 표와 같은 host 여백을 쓴다. 문단 기준 자리차지 표의
            // 원점은 문단 상자이며 첫 줄 들여쓰기는 표가 소유한 글줄에만 적용된다.
            let ml = match para.controls.get(control_index) {
                Some(Control::Table(table)) => table_host_margin_left(
                    para,
                    control_index,
                    table,
                    composed.get(para_index),
                    (ml, ind, mr),
                    col_area.width,
                    self.dpi,
                ),
                _ => tac_picture_effective_margin_left(ml, ind),
            };
            (ml, mr)
        } else {
            (0.0, 0.0)
        };
        let pt_mt = measured_tables
            .iter()
            .find(|mt| mt.para_index == para_index && mt.control_index == control_index);
        let fragment_measurement = pt_mt
            .filter(|_| fragment_row_heights.is_some() || !nested_row_trims.is_empty())
            .map(|measured| {
                let mut measured = measured.clone();
                if let Some(rows) = fragment_row_heights {
                    measured.row_heights = rows.to_vec();
                    measured.fragment_block_frames = fragment_block_frames.to_vec();
                }
                measured.nested_row_trims = nested_row_trims.to_vec();
                measured
            });
        let pt_mt = fragment_measurement.as_ref().or(pt_mt);
        let repeat_fragment_outer_margin = computed_fragment_frame || paragraphs
            .get(para_index)
            .map(|para| {
                if repeats_native_empty_host_rowbreak_fragment_margin(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    paragraphs,
                    para_index,
                    control_index,
                ) {
                    return true;
                }
                match para.controls.get(control_index) {
                    Some(Control::Table(table)) => {
                        crate::renderer::float_placement::stored_empty_offset_rowbreak_fragment_repeats_outer_margin(
                            self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                            para, table,
                        ) || crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                            self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                            para,
                            table,
                        )
                    }
                    _ => false,
                }
            })
            .unwrap_or(false);
        // 비-TAC 자리차지 표에서 vert offset이 있으면 문단 시작 y 전달.
        // layout_partial_table 내부에서 vert_offset을 적용하므로 이중 적용 방지.
        // [Task #712] HwpUnit=u32 이라 `vertical_offset > 0` 가드는 음수 비트표현
        // (예: -1796 HU = 4294965500u32) 도 통과시킴. signed 비교로 정정.
        let pt_y_start = if let Some(para) = paragraphs.get(para_index) {
            if let Some(Control::Table(t)) = para.controls.get(control_index) {
                if !is_continuation {
                    if let Some(stored_top) = native_hwp5_internal_reset_rowbreak_opening_frame(
                        self.profile.get().hwp5_stored_pagination_layout(),
                        para,
                        para_index.checked_sub(1).and_then(|i| paragraphs.get(i)),
                        paragraphs.get(para_index + 1),
                        t,
                        col_area,
                        styles,
                        self.dpi,
                    )
                    .map(|frame| frame.top)
                    .or_else(|| {
                        self.native_text_frame_first_fragment_saved_top(
                            para,
                            para_index.checked_sub(1).and_then(|i| paragraphs.get(i)),
                            t,
                            col_area,
                            styles,
                        )
                    }) {
                        stored_top
                    } else if crate::renderer::float_placement::stored_coanchored_square_suffix(
                        para, t,
                    ) || (!t.common.treat_as_char
                        && matches!(
                            t.common.text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                        && (t.common.vertical_offset as i32) > 0)
                    {
                        para_start_y.get(&para_index).copied().unwrap_or(y_offset)
                    } else {
                        y_offset
                    }
                } else if !t.common.treat_as_char
                    && matches!(
                        t.common.text_wrap,
                        crate::model::shape::TextWrap::TopAndBottom
                    )
                    && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                    && (t.common.vertical_offset as i32) > 0
                {
                    para_start_y.get(&para_index).copied().unwrap_or(y_offset)
                } else {
                    y_offset
                }
            } else {
                y_offset
            }
        } else {
            y_offset
        };
        let pt_y_before = y_offset;
        y_offset = self.layout_partial_table(
            tree,
            col_node,
            paragraphs,
            para_index,
            control_index,
            page_content.section_index,
            styles,
            *outline_numbering_id,
            col_area,
            pt_y_start,
            bin_data_content,
            start_row,
            end_row,
            is_continuation,
            start_cut,
            end_cut,
            is_block_split,
            start_cut_is_block,
            row_cursor_is_nested,
            end_row_owns_stored_frame,
            computed_fragment_frame,
            end_row_height_override,
            start_row_height_override,
            remaining_child_row,
            straddle_row_relief,
            straddle_page_bands,
            pt_margin_left,
            pt_margin_right,
            pt_mt,
            None,
            false,
            None,
            ctx.paragraph_float_placements
                .get(&(para_index, control_index))
                .map(|p| col_area.y + p.table_top),
            ctx.paragraph_float_placements
                .get(&(para_index, control_index))
                .and_then(|p| p.table_left)
                .map(|left| col_area.x + left),
            crate::renderer::float_placement::preceding_control_flow_bottom_px(
                ctx.paragraph_float_placements,
                ctx.inline_placements,
                para_index,
            )
            .map(|bottom| col_area.y + bottom),
        );
        if render_deferred_rowbreak_host_text_after {
            if let Some(para) = paragraphs.get(para_index) {
                let has_real_text = para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                if has_real_text {
                    if let Some(comp) = composed.get(para_index) {
                        let text_start_line = comp.lines.iter().position(|line| {
                            line.runs
                                .iter()
                                .any(|r| r.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}'))
                        });
                        if let Some(start_line) = text_start_line {
                            let text_end_line = comp
                                .lines
                                .iter()
                                .rposition(|line| {
                                    line.runs.iter().any(|r| {
                                        r.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                                    })
                                })
                                .map(|i| i + 1)
                                .unwrap_or(comp.lines.len());
                            // [#8715] 표를 품은 문단의 글 줄도 문단 머리(번호·글머리표)를 단다. 한/글 2020 Print:
                            // 상주시 별표 1쪽 「1. 요양시설·공생 …」. 마커는 첫 줄 조각에서만 그린다.
                            let numbered = self.apply_paragraph_numbering(
                                Some(comp),
                                para,
                                styles,
                                *outline_numbering_id,
                            );
                            let comp = numbered.as_ref().unwrap_or(comp);
                            para_start_y.insert(para_index, y_offset);
                            y_offset = self.layout_partial_paragraph(
                                tree,
                                col_node,
                                para,
                                Some(comp),
                                styles,
                                styles.hwp3_variant
                                    && self.endnote_para_source_for(para_index).is_none(),
                                col_area,
                                y_offset,
                                start_line,
                                text_end_line,
                                page_content.section_index,
                                para_index,
                                Some(bin_data_content),
                                wrap_anchors.get(&para_index),
                                None,
                            );
                        }
                    }
                }
            }
        }
        // [Task #1046 Stage 3 Class B/C] 분할 표 실제 콘텐츠 하단 기록 — 이후 더해지는
        // spacing_after/outer_margin_bottom(표 뒤 trailing 간격) 제외. overflow 검출이
        // 페이지 바닥의 후행 간격을 콘텐츠 초과로 오판하지 않도록 한다.
        self.last_item_content_bottom.set(y_offset);
        let mut computed_fragment_flow_end_consumed = false;
        let mut resolved_fragment_flow_end_consumed = false;
        if let Some(para) = paragraphs.get(para_index) {
            if let Some(Control::Table(table)) = para.controls.get(control_index) {
                let opens =
                    crate::renderer::float_placement::column_rowbreak_fragment_opens_outer_top(
                        self.profile.get().hwpx_stored_layout(),
                        (self.profile.get().hwpx_stored_layout()
                            || self.profile.get().hwp5_stored_pagination_layout())
                        .then_some(para),
                        table,
                        false,
                        0,
                        &[],
                        true,
                    );
                // 계산된 SplitHost는 첫 조각부터 조판이 수용한 높이와 해당
                // 조각의 바깥 여백을 소유한다. 문단 끝은 뒤 글줄에서 닫힌다.
                if computed_fragment_frame
                    || crate::renderer::float_placement::column_rowbreak_caption_outer_spacing_px(
                        opens, para, table, self.dpi,
                    ) > 0.0
                    || (is_continuation
                        && end_cut.is_empty()
                        && end_row >= table.row_count as usize
                        && (!para_has_visible_text(para)
                            // [#9479] host 글이 모두 표 위에서 끝나 앞 쪽에 있고 조판이 저장
                            // 종료식으로 꼬리 조각 상자를 예약했으면, 흐름 끝은 그 상자 끝이다.
                            // 조판(`fragment/emit.rs`)과 같이 실제 재개 컷이 저장 쪽 프레임을
                            // 여는 경우에만 종료식이 꼬리 조각을 소유한다. 한 줄 앞에서 나뉜
                            // 조각(07281 122쪽: 저장 되감김 유닛 5, 실제 컷 4)은 조판이 예약하지
                            // 않았으므로 배치도 아래 여백을 더하지 않는다.
                            || (crate::renderer::float_placement::host_text_precedes_table(
                                para, table,
                            ) && matches!(start_cut, [unit] if *unit > 0
                                && table.cells.first().is_some_and(|cell| {
                                    self.cell_unit_opens_stored_page_frame(
                                        cell, table, styles, *unit,
                                    )
                                }))
                                && paragraphs.get(para_index + 1).is_some_and(|next| {
                                crate::renderer::float_placement::stored_single_cell_closing_frame_bottom(
                                    para, next, table, self.dpi,
                                )
                                .is_some()
                            }))
                            // 끝 조각 뒤 host 글줄이 조각 아래 흐름을 확정 앞 간격으로 가져갔으면
                            // (아래 `host_line_owns_trailing_flow`) 점유 끝을 여기서 다시 쓰지 않는다.
                            || (!(host_item_emitted
                                && ctx.float_pushed_line_spacings.contains_key(&para_index))
                                && ctx
                                    .paragraph_float_placements
                                    .get(&(para_index, control_index))
                                    .is_some_and(|placement| placement.advances_paragraph_flow()))))
                {
                    if let Some(placement) = ctx
                        .paragraph_float_placements
                        .get(&(para_index, control_index))
                    {
                        // 결정된 캡션 프레임의 원점과 흐름 끝을 함께 사용한다.
                        // 종료 여백은 표 내용이 아닌 뒤 흐름에 속한다.
                        y_offset = col_area.y + placement.occupied_bottom;
                        computed_fragment_flow_end_consumed = computed_fragment_frame;
                        resolved_fragment_flow_end_consumed = true;
                    }
                }
            }
            let comp = composed.get(para_index);
            let para_style_id = comp
                .map(|c| c.para_style_id as usize)
                .unwrap_or(para.para_shape_id as usize);
            let is_tac = para
                .controls
                .get(control_index)
                .map(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
                .unwrap_or(false);
            let source_terminal_gap = if is_continuation && !is_tac {
                para.controls
                    .get(control_index)
                    .and_then(|control| match control {
                        Control::Table(table)
                            if end_row >= table.row_count as usize
                                && (end_cut.is_empty()
                                    || (!is_block_split
                                        && !start_cut_is_block
                                        && !row_cursor_is_nested
                                        && end_row_height_override.is_none()
                                        && self.row_cut_units_exhausted(
                                            table,
                                            (table.row_count as usize).checked_sub(1)?,
                                            end_cut,
                                            styles,
                                        ))) =>
                        {
                            let next = paragraphs.get(para_index + 1)?;
                            let outer_bottom = if repeat_fragment_outer_margin
                                && !computed_fragment_flow_end_consumed
                            {
                                hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi)
                            } else {
                                0.0
                            };
                            let accepted = ctx
                                .paragraph_float_placements
                                .get(&(para_index, control_index))
                                .and_then(|placement| placement.stored_successor_line_origin)
                                .and_then(|line| {
                                    let before = styles
                                        .para_styles
                                        .get(next.para_shape_id as usize)?
                                        .spacing_before;
                                    Some(col_area.y + line - before - y_offset - outer_bottom)
                                });
                            accepted
                                .or_else(|| {
                                    self.native_text_frame_terminal_successor_gap(
                                        para,
                                        next,
                                        table,
                                        col_area,
                                        y_offset + outer_bottom,
                                        styles,
                                    )
                                })
                                .or_else(|| {
                                    // [#8688] 조판(#9060)과 같이, 아직 조각 하단에 들지 않은
                                    // 바깥 아래 여백 아래에서 뒤 문단의 저장 줄이 시작하면 그
                                    // 여백을 조각 하단으로 보고 전진량에 함께 넣는다. 심결제도
                                    // 보고서 106쪽 pi=955 vpos 41894 = 이어받은 조각 + 바깥 위·아래
                                    // 141HU. 호스트 문단 뒤 간격은 앵커 쪽 글줄의 몫이다.
                                    let flow_outer =
                                        hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                                    (outer_bottom == 0.0 && flow_outer > 0.0)
                                        .then(|| {
                                            self.native_text_frame_terminal_successor_gap(
                                                para,
                                                next,
                                                table,
                                                col_area,
                                                y_offset + flow_outer,
                                                styles,
                                            )
                                        })
                                        .flatten()
                                        .map(|gap| gap + flow_outer)
                                })
                        }
                        _ => None,
                    })
            } else {
                None
            };
            // [#8468] 끝 조각 뒤 host 글줄을 typeset 이 이 쪽 `PartialParagraph` 로 예약하고
            // 조각 하단 아래 흐름(`host_push`)을 그 첫 줄의 확정 앞 간격으로 기록했으면,
            // 배치는 조각 하단에서 다시 시작해 그 앞 간격만 한 번 더한다. 여기서 문단 뒤 간격·
            // 종료 간격·바깥 아래 여백을 또 더하면 같은 흐름을 두 번 센다(경찰대학 중간보고서
            // 97쪽: 정본 조각 하단 +1.2px, 이중 가산 +25.6px — 본문이 각주 영역과 겹쳤다).
            let host_line_owns_trailing_flow = is_continuation
                && !is_tac
                && host_item_emitted
                && ctx.float_pushed_line_spacings.contains_key(&para_index)
                && end_cut.is_empty()
                && para
                    .controls
                    .get(control_index)
                    .is_some_and(|control| matches!(control, Control::Table(table) if end_row >= table.row_count as usize));
            if let Some(para_style) = styles
                .para_styles
                .get(para_style_id)
                .filter(|_| !host_line_owns_trailing_flow)
            {
                if is_tac {
                    if para_style.spacing_after > 0.0 {
                        y_offset += para_style.spacing_after;
                    }
                    let outer_margin_bottom_px =
                        if let Some(Control::Table(t)) = para.controls.get(control_index) {
                            hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi)
                        } else {
                            0.0
                        };
                    if outer_margin_bottom_px > 0.0 {
                        y_offset += outer_margin_bottom_px;
                    }
                } else {
                    // 조판(`fragment/emit.rs`)과 같은 판정: host 줄이 표가 시작한 쪽에 남은
                    // 빈 host 의 문단 뒤 간격은 끝 조각 뒤에 다시 오지 않는다.
                    let host_after_stays_on_head_page = is_continuation
                        && self.profile.get().hwp5_stored_pagination_layout()
                        && !self.profile.get().session_edited()
                        && matches!(para.controls.get(control_index), Some(Control::Table(table))
                        if crate::renderer::stored_float_anchor::stored_empty_host_line_not_after_split_tail(
                            para,
                            paragraphs.get(para_index + 1),
                            table,
                            px_to_hwpunit(para_style.spacing_after, self.dpi),
                        ));
                    let host_after_stays_on_head_page = host_after_stays_on_head_page
                        || (is_continuation
                            && self.profile.get().hwpx_stored_layout()
                            && !self.profile.get().session_edited()
                            && crate::renderer::float_placement::split_hwpx_heading_owns_after(
                                para,
                                paragraphs.get(para_index + 1),
                                paragraphs.get(para_index + 2),
                                (para_style.spacing_before, para_style.spacing_after),
                                self.dpi,
                            ));
                    if let Some(gap) = source_terminal_gap {
                        y_offset += gap;
                    } else if para_style.spacing_after > 0.0
                        && !host_after_stays_on_head_page
                        && !computed_fragment_flow_end_consumed
                    {
                        // 계산된 SplitHost 프레임은 표 아래 같은 문단의 글줄로 이어진다.
                        // 조판과 같이 문단 뒤 간격은 그 마지막 글줄에서만 소비한다.
                        y_offset += para_style.spacing_after;
                    }
                }
            }
            // #2439: typeset reserves this margin for every proven native-HWP RowBreak
            // fragment.  Keep it outside `last_item_content_bottom`: it is trailing flow, not
            // painted content, and therefore must not trigger an overflow report.
            if !is_tac
                && !host_line_owns_trailing_flow
                && repeat_fragment_outer_margin
                && !computed_fragment_flow_end_consumed
            {
                if let Some(Control::Table(table)) = para.controls.get(control_index) {
                    y_offset += hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                }
            }

            // 마지막 조각의 종료 여백은 조판이 이미 흐름으로 예약했다.
            // 반복 여백·확정 placement·저장 후속 원점이 소비한 경우는 제외하고,
            // 일반 자리차지 표의 끝에서도 같은 여백을 딱 한 번 전달한다.
            // 표 선과 overflow 판정에 쓰는 내용 하단은 늘리지 않는다.
            if is_continuation
                && end_cut.is_empty()
                && !host_line_owns_trailing_flow
                && !repeat_fragment_outer_margin
                && !resolved_fragment_flow_end_consumed
                && source_terminal_gap.is_none()
                && !self.profile.get().session_edited()
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
            {
                if let Some(Control::Table(table)) = para.controls.get(control_index) {
                    if end_row >= table.row_count as usize {
                        let margin =
                            crate::renderer::float_placement::terminal_table_outer_bottom_flow_px(
                                table, self.dpi,
                            );
                        // 종료 경로가 이미 소비한 여백은 다시 더하지 않는다.
                        // 실제 뒤 저장 줄이 같은 단 축에서 정확히 남은 여백을
                        // 증명할 때만 누락된 전진을 복원한다.
                        let stored_successor = paragraphs
                            .get(para_index + 1)
                            .filter(|next| {
                                !next.stored_text_partition_is_dirty()
                                    && !next.cell_format_vpos_dirty
                            })
                            .and_then(|next| {
                                let line = next.line_segs.first()?;
                                if line.tag
                                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    != 0
                                    || line.vertical_pos < 0
                                    || line.line_height <= 0
                                {
                                    return None;
                                }
                                let before = styles
                                    .para_styles
                                    .get(next.para_shape_id as usize)?
                                    .spacing_before;
                                Some(
                                    col_area.y + hwpunit_to_px(line.vertical_pos, self.dpi)
                                        - before,
                                )
                            });
                        if margin > 0.0
                            && stored_successor.is_some_and(|target| {
                                let expected = y_offset + margin;
                                // 단 원점과 물리 여백을 각각 픽셀로 변환하면서 생긴
                                // 오차로 정확히 1 HWPUNIT인 경계를 탈락시키지 않는다.
                                let roundoff =
                                    f64::EPSILON * target.abs().max(expected.abs()).max(1.0) * 8.0;
                                (target - expected).abs() <= hwpunit_to_px(1, self.dpi) + roundoff
                            })
                        {
                            y_offset += margin;
                        }
                    }
                }
            }

            // 저장 호스트 줄은 표 외곽이 아닌 마지막 조각 뒤의 흐름 공간이다.
            // 분할 조판이 예약한 같은 전진량을 실제 다음 문단 원점에 소비한다.
            if end_cut.is_empty() && !host_line_owns_trailing_flow {
                if let Some(Control::Table(table)) = para.controls.get(control_index) {
                    if end_row >= table.row_count as usize {
                        if let Some(advance) = stored_unconsumed_rowbreak_host_advance_hu(
                            self.profile.get().hwp5_stored_pagination_layout(),
                            para,
                            table,
                            para_index
                                .checked_sub(1)
                                .and_then(|prev| paragraphs.get(prev)),
                            paragraphs.get(para_index + 1),
                            host_pre_emitted,
                            is_continuation,
                            styles
                                .para_styles
                                .get(para_style_id)
                                .map_or(0, |style| px_to_hwpunit(style.spacing_after, self.dpi)),
                        ) {
                            y_offset += hwpunit_to_px(advance, self.dpi);
                        }
                    }
                }
            }

            // The terminal nested child owns the visible table bbox, while its saved
            // empty host Enter owns only the following flow advance. Typeset records
            // the same value on the terminal continuation; consume it here after
            // `last_item_content_bottom` so it cannot enlarge the table border.
            if is_continuation && end_cut.is_empty() && source_terminal_gap.is_none() {
                if let Some(Control::Table(table)) = para.controls.get(control_index) {
                    if end_row >= table.row_count as usize {
                        y_offset += table_layout::native_terminal_child_host_line_spacing(
                            self.profile.get().hwp5_stored_pagination_layout(),
                            self.render_normalization
                                .borrow()
                                .table_text_reflowed(table),
                            table,
                            self.dpi,
                        );
                        y_offset +=
                            self.saved_single_cell_terminal_host_spacing_px(table, para, styles);
                    }
                }
            }
        }
        // ── 분할 표: 어울림 문단 렌더링 ──
        if let Some(para) = paragraphs.get(para_index) {
            if let Some(Control::Table(t)) = para.controls.get(control_index) {
                let pt_is_tac = t.common.treat_as_char;
                let pt_is_square =
                    matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square);
                if !pt_is_tac && pt_is_square && !wrap_around_paras.is_empty() {
                    let wrap_cs = para.line_segs.first().map(|s| s.column_start).unwrap_or(0);
                    let wrap_sw = para.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
                    let wrap_text_x = col_area.x + hwpunit_to_px(wrap_cs, self.dpi);
                    let wrap_text_width = hwpunit_to_px(wrap_sw, self.dpi);
                    // [Task #1745] 텍스트 혼합 anchor: 후속 어울림 문단 띠는 표 geometry 로,
                    // 호스트 텍스트는 이미 "분할 표 첫 부분" 경로에서 렌더됨 → 이중 렌더 방지.
                    // 조판(`post_flow`)과 같이 글자 있는 host 의 표 왼쪽 띠도 띠로 본다. 띠가
                    // 있으면 host 글은 분할 표 첫 부분 경로가 이미 그렸다(07362 62쪽 문단 204).
                    let strip = crate::renderer::text_anchor_square_table_left_strip(
                        para,
                        paragraphs.get(para_index + 1),
                    )
                    .or_else(|| crate::renderer::text_anchor_square_table_strip(para))
                    .or_else(|| {
                        crate::renderer::empty_host_square_table_left_strip(
                            para,
                            px_to_hwpunit(col_area.width, self.dpi),
                        )
                    });
                    let (strip_x, strip_width) = strip
                        .map(|(cs, sw)| {
                            (
                                col_area.x + hwpunit_to_px(cs, self.dpi),
                                hwpunit_to_px(sw, self.dpi),
                            )
                        })
                        .unwrap_or((wrap_text_x, wrap_text_width));
                    let content_offset = if let Some(mt) = pt_mt {
                        mt.range_height(0, start_row)
                    } else {
                        0.0
                    };
                    let tbl_x_right = paragraph_border::rendered_table_right_edge(
                        col_node,
                        page_content.section_index,
                        para_index,
                        control_index,
                    );
                    let host_flow_end = self.layout_wrap_around_paras(
                        tree,
                        col_node,
                        paragraphs,
                        composed,
                        styles,
                        col_area,
                        page_content.section_index,
                        para_index,
                        wrap_around_paras,
                        pt_y_before,
                        None,
                        y_offset,
                        wrap_text_x,
                        wrap_text_width,
                        strip_x,
                        strip_width,
                        strip.is_none(),
                        content_offset,
                        bin_data_content,
                        tbl_x_right,
                    );
                    if let Some(end) = host_flow_end {
                        y_offset = y_offset.max(end);
                    }
                }
            }
        }
        y_offset
    }

    #[allow(clippy::too_many_arguments)]
    /// [#6128] Square 어울림 표에 딸린 문단들이 저장 좌표에서 표 앵커보다
    /// 얼마나 아래까지 내려오는지(px). 조판의
    /// `extend_square_band_to_source_bottom` 과 같은 식이다 — 그쪽은 흐름 예산,
    /// 이쪽은 페인트 커서를 같은 값으로 맞춘다.
    fn square_wrap_paras_source_bottom(
        paragraphs: &[Paragraph],
        wrap_around_paras: &[super::pagination::WrapAroundPara],
        table_para_index: usize,
        dpi: f64,
    ) -> Option<f64> {
        let anchor_top = paragraphs
            .get(table_para_index)?
            .line_segs
            .iter()
            .find(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })?
            .vertical_pos;
        let mut bottom: Option<i32> = None;
        for wp in wrap_around_paras
            .iter()
            .filter(|wp| wp.table_para_index == table_para_index && wp.has_text)
        {
            let Some(para) = paragraphs.get(wp.para_index) else {
                continue;
            };
            // 띠에 흡수된 줄 범위만 띠 바닥을 정한다. 같은 문단의 뒤 줄이 전체 폭으로
            // 이어지면 그 줄은 띠 아래 일반 흐름이다.
            let para_bottom = para
                .line_segs
                .iter()
                .enumerate()
                .filter(|(index, _)| *index >= wp.start_line && *index < wp.end_line)
                .map(|(_, seg)| seg)
                .filter(|seg| {
                    seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                })
                .map(|seg| {
                    seg.vertical_pos
                        .saturating_add(seg.line_height)
                        .saturating_add(seg.line_spacing)
                })
                .max();
            if let Some(para_bottom) = para_bottom {
                bottom = Some(bottom.map_or(para_bottom, |best: i32| best.max(para_bottom)));
            }
        }
        let bottom = bottom?;
        (bottom > anchor_top).then(|| hwpunit_to_px(bottom - anchor_top, dpi))
    }

    /// [#8567] Square 어울림 표가 바로 뒤 문단들을 **통째로** 표 옆 띠에 흡수했을 때,
    /// 흐름상 다음 문단(마지막 흡수 문단 바로 뒤)의 인덱스. 흡수가 없거나, 뒤 문단의
    /// 앞 줄만 흡수(접두 흡수 — 나머지 줄이 같은 문단의 흐름으로 이어진다)했거나,
    /// 흡수 문단이 host 뒤에 연속하지 않으면 `None` 이다.
    fn square_wrap_flow_successor(
        wrap_around_paras: &[super::pagination::WrapAroundPara],
        table_para_index: usize,
    ) -> Option<usize> {
        let mut next = table_para_index + 1;
        for wp in wrap_around_paras
            .iter()
            .filter(|wp| wp.table_para_index == table_para_index)
        {
            if wp.para_index != next || wp.start_line != 0 || wp.end_line != usize::MAX {
                return None;
            }
            next += 1;
        }
        (next > table_para_index + 1).then_some(next)
    }

    /// 글상자(Shape) 2차 패스: z-order 정렬 후 렌더링.
    #[allow(clippy::too_many_arguments)]
    fn layout_column_shapes_pass(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        col_content: &ColumnContent,
        page_content: &PageContent,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        layout: &PageLayoutInfo,
        col_area: &LayoutRect,
        para_start_y: &std::collections::HashMap<usize, f64>,
        mut fixed_exclusions: Option<&mut Vec<VisibleFloatExclusion>>,
    ) {
        let mut shape_render_items: Vec<(i32, usize, usize, f64, Alignment)> = Vec::new();
        for item in &col_content.items {
            if let PageItem::Shape {
                para_index,
                control_index,
            } = item
            {
                let accepted_shape_origin = col_content
                    .paragraph_float_placements
                    .get(&(*para_index, *control_index))
                    .filter(|frame| {
                        frame.flow == super::float_placement::ParagraphFloatFlow::NextLine
                            && paragraphs
                                .get(*para_index)
                                .and_then(|para| para.controls.get(*control_index))
                                .is_some_and(|control| {
                                    matches!(control, Control::Shape(_))
                                        || (matches!(control, Control::Table(_))
                                            && frame.stored_host_origin.is_some())
                                })
                    })
                    .map(|frame| col_area.y + frame.anchor_y);
                let ordinary_para_y = accepted_shape_origin
                    .or_else(|| para_start_y.get(para_index).copied())
                    .unwrap_or(col_area.y);
                // 단을 넘긴 OLE는 조판이 확정한 호스트 앵커를 전달한다.
                // 도형 배치가 공통 프레임에서 offset·위 여백을 한 번 소비한다.
                let deferred_ole_origin = paragraphs
                    .get(*para_index)
                    .and_then(|para| para.controls.get(*control_index))
                    .and_then(|control| match control {
                        // [#8660] 다음 쪽 맨 위로 넘긴 비-OLE 도형도 조판이 확정한 앵커를 쓴다.
                        Control::Shape(shape)
                            if matches!(shape.as_ref(), ShapeObject::Ole(_))
                                || !shape.common().treat_as_char =>
                        {
                            col_content
                                .paragraph_float_placements
                                .get(&(*para_index, *control_index))
                                .filter(|placement| {
                                    matches!(
                                        placement.flow,
                                        crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture { .. }
                                    )
                                })
                                .map(|placement| col_area.y + placement.anchor_y)
                        }
                        _ => None,
                    });
                // 원본 한 줄의 장식 표는 앞/뒤 컨트롤 순서와 무관하게 같은
                // 확정 inline pen을 앵커로 쓴다. 진행 끝으로 갱신된 문단 y는
                // 해당 줄의 장식 원점이 아니다. 재조판·다줄·복수 소유자는 제외한다.
                let shared_inline_origin = (!self.profile.get().session_edited())
                    .then(|| {
                        let para = paragraphs.get(*para_index)?;
                        let [line] = para.line_segs.as_slice() else {
                            return None;
                        };
                        let Control::Table(decoration) = para.controls.get(*control_index)? else {
                            return None;
                        };
                        if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            != 0
                            || para.stored_text_partition_is_dirty()
                            || para.cell_format_vpos_dirty
                            || decoration.common.treat_as_char
                            || decoration.common.flow_with_text
                            || !matches!(
                                decoration.common.text_wrap,
                                crate::model::shape::TextWrap::InFrontOfText
                                    | crate::model::shape::TextWrap::BehindText
                            )
                        {
                            return None;
                        }
                        let mut owners =
                            para.controls
                                .iter()
                                .enumerate()
                                .filter_map(|(index, control)| {
                                    let Control::Table(table) = control else {
                                        return None;
                                    };
                                    if !table.common.treat_as_char {
                                        return None;
                                    }
                                    col_content
                                        .inline_placements
                                        .get(&(*para_index, index))
                                        .filter(|placement| placement.owns_vertical_frame())
                                });
                        let pen = owners.next()?;
                        owners.next().is_none().then_some(col_area.y + pen.y)
                    })
                    .flatten();
                let para_y = deferred_ole_origin
                    .or(shared_inline_origin)
                    .unwrap_or(ordinary_para_y);
                // [#6134] 같은 문단에 앞선 자리차지(TopAndBottom) 개체가 있으면 문단의
                // 글줄은 그 밴드 **아래**로 내려간다. "문단 기준" 세로 오프셋을 가진
                // 뒤 개체의 기준점도 문단 상단(=밴드 상단)이 아니라 그 글줄이다.
                let para_y = para_y
                    + paragraphs
                        .get(*para_index)
                        .map(|para| {
                            preceding_topbottom_band_height_px(para, *control_index, self.dpi)
                        })
                        .unwrap_or(0.0);
                let comp = composed.get(*para_index);
                let para_style_id = if let Some(para) = paragraphs.get(*para_index) {
                    comp.map(|c| c.para_style_id as usize)
                        .unwrap_or(para.para_shape_id as usize)
                } else {
                    0
                };
                let alignment = styles
                    .para_styles
                    .get(para_style_id)
                    .map(|s| s.alignment)
                    .unwrap_or(Alignment::Left);
                let z_order = paragraphs
                    .get(*para_index)
                    .and_then(|p| p.controls.get(*control_index))
                    .map(|ctrl| match ctrl {
                        Control::Shape(shape) => shape.z_order(),
                        Control::Table(table) => table.common.z_order,
                        Control::Form(form) => form.common.z_order,
                        Control::Equation(eq) if !eq.common.treat_as_char => eq.common.z_order,
                        _ => 0,
                    })
                    .unwrap_or(0);
                shape_render_items.push((z_order, *para_index, *control_index, para_y, alignment));
            }
        }
        shape_render_items.sort_by_key(|item| item.0);

        let overflow_map = self.scan_textbox_overflow(paragraphs, &shape_render_items);

        for (_, para_index, control_index, para_y, alignment) in shape_render_items {
            let ctrl = paragraphs
                .get(para_index)
                .and_then(|p| p.controls.get(control_index));
            let fixed_textbox = ctrl.is_some_and(fixed_textbox_flow::is_fixed_flow_textbox);
            if fixed_textbox != fixed_exclusions.is_some() {
                continue;
            }
            let is_paper_based = ctrl
                .map(|ctrl| {
                    let common = match ctrl {
                        Control::Shape(s) => Some(s.common()),
                        Control::Table(t) => Some(&t.common),
                        // [#6266] 양식 개체도 용지/쪽 기준 배치를 가질 수 있다.
                        Control::Form(f) => Some(&f.common),
                        Control::Equation(eq) => Some(&eq.common),
                        _ => None,
                    };
                    common
                        .map(|c| {
                            matches!(c.horz_rel_to, HorzRelTo::Paper | HorzRelTo::Page)
                                || matches!(c.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
                        })
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            // Explicit foreground and background planes are page-wide. Anchors still
            // determine coordinates, but cannot split objects into different paint passes.
            let explicit_text_plane = ctrl
                .filter(|ctrl| matches!(ctrl, Control::Shape(_) | Control::Equation(_)))
                .and_then(Self::control_common_attr)
                .is_some_and(|common| {
                    !common.treat_as_char
                        && matches!(
                            common.text_wrap,
                            TextWrap::BehindText | TextWrap::InFrontOfText
                        )
                });
            let is_table_control = ctrl
                .map(|c| matches!(c, Control::Table(_)))
                .unwrap_or(false);
            let is_tac_picture_shape = matches!(
                ctrl,
                Some(Control::Shape(shape))
                    if shape.common().treat_as_char
                        && matches!(shape.as_ref(), ShapeObject::Picture(_))
            );

            let paper_area = LayoutRect {
                x: 0.0,
                y: 0.0,
                width: layout.page_width,
                height: layout.page_height,
            };

            let stored_frame_origin = col_content
                .paragraph_float_placements
                .get(&(para_index, control_index))
                .filter(|placement| {
                    matches!(
                        placement.flow,
                        super::float_placement::ParagraphFloatFlow::AbsolutePageFrame
                            | super::float_placement::ParagraphFloatFlow::AbsoluteOverlay
                    )
                })
                .and_then(|placement| {
                    placement
                        .table_left
                        .map(|left| (left, col_area.y + placement.table_top))
                });
            if is_table_control {
                // InFrontOfText/BehindText 표: paper 기준 절대 위치에 렌더링
                if let Some(Control::Table(table)) = paragraphs
                    .get(para_index)
                    .and_then(|p| p.controls.get(control_index))
                {
                    let (margin_left, margin_right) = paragraphs
                        .get(para_index)
                        .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                        .map_or((0.0, 0.0), |style| (style.margin_left, style.margin_right));
                    let mut temp_parent = RenderNode::new(
                        tree.next_id(),
                        RenderNodeType::Column(0),
                        BoundingBox::new(0.0, 0.0, layout.page_width, layout.page_height),
                    );
                    // [#4568] 잔여 행을 다음 쪽에 넘긴 표는 앵커 쪽에서 그 행을 그리지
                    // 않는다. 넘긴 행까지 전부 그리면(bleed) 시각적으로는 쪽 경계에서
                    // 클립되지만 render tree 에 쪽 밖 줄이 남아
                    // `overflow_cell_baseline` 래칫에 계상된다. 컷의 권위는 typeset 이다
                    // — 여기서 재계산하면 다음 쪽 페인트와 어긋나 행이 소실되거나
                    // 중복될 수 있다.
                    let source_cut = col_content
                        .overlay_cuts
                        .iter()
                        .find(|(pi, ci, _)| *pi == para_index && *ci == control_index)
                        .map(|(_, _, cut)| cut);
                    if let Some(cut) = source_cut.filter(|cut| cut.end_row_height.is_some()) {
                        self.layout_partial_table(
                            tree,
                            &mut temp_parent,
                            paragraphs,
                            para_index,
                            control_index,
                            page_content.section_index,
                            styles,
                            0,
                            col_area,
                            para_y,
                            bin_data_content,
                            0,
                            cut.end_row,
                            false,
                            &[],
                            &cut.end_cut,
                            false,
                            false,
                            false,
                            cut.owns_stored_frame,
                            false,
                            cut.end_row_height,
                            None,
                            None,
                            &[],
                            &[],
                            margin_left,
                            margin_right,
                            None,
                            None,
                            false,
                            None,
                            None,
                            None,
                            None,
                        );
                    } else {
                        let overlay_cut =
                            source_cut.map(|cut| super::layout::table_layout::NestedTableSplit {
                                start_row: 0,
                                end_row: cut.end_row,
                                // 이 쪽에 통째로 남긴 넘친 행은 본문 아래끝에서 자른다.
                                visible_height: cut.body_clip.unwrap_or(0.0),
                                flow_height: 0.0,
                                offset_within_start: 0.0,
                                content_offset: 0.0,
                                force_source_start_cut: false,
                                preserve_source_cut_origin: false,
                                terminal: false,
                                row_growth: Vec::new(),
                                recursive_cut: None,
                            });
                        self.layout_table(
                            tree,
                            &mut temp_parent,
                            table,
                            page_content.section_index,
                            styles,
                            0,
                            col_area,
                            para_y,
                            bin_data_content,
                            None,
                            0,
                            Some((para_index, control_index)),
                            alignment,
                            None,
                            margin_left,
                            margin_right,
                            None,
                            overlay_cut.as_ref(),
                            None,
                            None,
                            false,
                            false,
                            0.0,
                            None,
                            Self::standalone_table_char_border_fill(
                                paragraphs.get(para_index),
                                table,
                                styles,
                            ),
                        );
                    }
                    let layer =
                        Self::render_layer_from_common(&table.common, para_index, control_index);
                    Self::push_layered_paper_children(paper_images, &mut temp_parent, layer);
                }
            } else if is_tac_picture_shape {
                let mut temp_parent = RenderNode::new(
                    tree.next_id(),
                    RenderNodeType::Column(0),
                    col_node.bbox.clone(),
                );
                if let (Some(para), Some(Control::Shape(shape))) =
                    (paragraphs.get(para_index), ctrl)
                {
                    let common = shape.common();
                    let comp = composed.get(para_index);
                    let base_x =
                        self.compute_tac_pic_x(para, comp, styles, col_area, control_index);
                    let inline_x =
                        base_x + hwpunit_to_px(signed_hwpunit(common.horizontal_offset), self.dpi);
                    let shape_h = hwpunit_to_px(shape.flow_height_hu(), self.dpi);
                    let inline_y = self
                        .compute_tac_picture_shape_y(para, comp, styles, para_y, shape_h)
                        + hwpunit_to_px(signed_hwpunit(common.vertical_offset), self.dpi);
                    // comp 줄 누적은 통짜 배치 가정이다 — host 표가 분할 이월된
                    // 쪽에서는 표 줄 전체 높이가 누적되어 y 가 단 밖으로 나간다
                    // (재현 문서 A 셀 Enter: 로고 1196px > 단 하단). 그때는 텍스트
                    // 줄 렌더가 실제 줄 위치로 등록해 둔 기존 좌표를 존중한다.
                    let stale_computed = inline_y > col_area.y + col_area.height + 60.0
                        && tree
                            .get_inline_shape_position(
                                page_content.section_index,
                                para_index,
                                control_index,
                                None,
                            )
                            .is_some();
                    if !stale_computed {
                        tree.set_inline_shape_position(
                            page_content.section_index,
                            para_index,
                            control_index,
                            None,
                            inline_x,
                            inline_y,
                        );
                    }
                }
                self.layout_shape(
                    tree,
                    &mut temp_parent,
                    paragraphs,
                    para_index,
                    control_index,
                    page_content.section_index,
                    styles,
                    col_area,
                    &layout.body_area,
                    &paper_area,
                    para_y,
                    alignment,
                    bin_data_content,
                    &overflow_map,
                    false,
                    None,
                );
                insert_before_para_text(
                    col_node,
                    para_index,
                    temp_parent.children.drain(..).collect(),
                );
            } else if is_paper_based || explicit_text_plane {
                let mut temp_parent = RenderNode::new(
                    tree.next_id(),
                    RenderNodeType::Column(0),
                    BoundingBox::new(0.0, 0.0, layout.page_width, layout.page_height),
                );
                self.layout_shape(
                    tree,
                    &mut temp_parent,
                    paragraphs,
                    para_index,
                    control_index,
                    page_content.section_index,
                    styles,
                    col_area,
                    &layout.body_area,
                    &paper_area,
                    para_y,
                    alignment,
                    bin_data_content,
                    &overflow_map,
                    false,
                    if is_paper_based {
                        stored_frame_origin
                    } else {
                        None
                    },
                );
                if let (Some(exclusions), Some(Control::Shape(shape))) =
                    (fixed_exclusions.as_deref_mut(), ctrl)
                {
                    fixed_textbox_flow::reserve_painted_bounds(
                        exclusions,
                        &temp_parent,
                        shape.common(),
                        para_index,
                        col_area,
                        self.dpi,
                    );
                }
                if let Some(layer) = ctrl.and_then(|ctrl| match ctrl {
                    Control::Shape(shape) => Some(Self::render_layer_from_common(
                        shape.common(),
                        para_index,
                        control_index,
                    )),
                    Control::Table(table) => Some(Self::render_layer_from_common(
                        &table.common,
                        para_index,
                        control_index,
                    )),
                    Control::Form(form) => Some(Self::render_layer_from_common(
                        &form.common,
                        para_index,
                        control_index,
                    )),
                    _ => None,
                }) {
                    Self::push_layered_paper_children(paper_images, &mut temp_parent, layer);
                } else {
                    paper_images.append(&mut temp_parent.children);
                }
            } else {
                let first_child = col_node.children.len();
                self.layout_shape(
                    tree,
                    col_node,
                    paragraphs,
                    para_index,
                    control_index,
                    page_content.section_index,
                    styles,
                    col_area,
                    &layout.body_area,
                    &paper_area,
                    para_y,
                    alignment,
                    bin_data_content,
                    &overflow_map,
                    false,
                    stored_frame_origin,
                );
                // Keep the column's geometry and clipping. Its paint order uses
                // the same layer metadata for floating shapes and equations.
                if let Some(Control::Shape(shape)) = ctrl {
                    let common = shape.common();
                    if !common.treat_as_char && common.text_wrap == TextWrap::Square {
                        let layer =
                            Self::render_layer_from_common(common, para_index, control_index);
                        for child in &mut col_node.children[first_child..] {
                            child.set_layer(layer);
                        }
                    }
                }
            }
            // [Task #525] 비-TAC Picture/Shape Square wrap 의 어울림 문단 렌더링은
            // layout_shape_item:3106 (PageItem::Shape 처리 시) 에서 수행. 본 패스에서
            // 별도 호출은 동일 paragraph 의 wrap-around 텍스트가 두 다른 col_w 정렬로
            // distinct x 위치에 중복 emit 되어 (광범위 시각 결함, 7 샘플 37 페이지 영향)
            // 제거. Task #604 Stage 2 의 wrap_anchors 메타데이터 채널로 FullParagraph
            // path 가 cs offset 을 정확히 적용하므로 별도 호출 불필요.
        }
    }

    /// `Control::Shape(ShapeObject::Picture)` 형태의 글자처럼 취급 그림은
    /// paragraph_layout 이 직접 ImageNode 를 만들지 않고 shape pass 에서 그린다.
    /// 한컴은 라벨 텍스트와 그림 높이가 같은 LINE_SEG에 있을 때 라벨 한 줄을 먼저
    /// 배치한 뒤 그림을 아래에 둔다. raw line y 그대로 배치하면 라벨이 그림에 가려진다.
    fn compute_tac_picture_shape_y(
        &self,
        _para: &Paragraph,
        comp: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        para_y: f64,
        shape_height_px: f64,
    ) -> f64 {
        let Some(comp) = comp else {
            return para_y;
        };
        let mut offset_y = 0.0;
        for line in &comp.lines {
            let raw_lh = hwpunit_to_px(line.line_height, self.dpi);
            let line_spacing_px = hwpunit_to_px(line.line_spacing, self.dpi);
            let max_fs = line
                .runs
                .iter()
                .map(|r| r.line_box_font_size(styles))
                .fold(0.0f64, f64::max);
            if (raw_lh - shape_height_px).abs() <= 4.0 && raw_lh > max_fs * 2.0 {
                let runs_all_whitespace = line.runs.iter().all(|r| r.text.trim().is_empty());
                let label_extra = if !runs_all_whitespace {
                    max_fs + line_spacing_px.max(0.0)
                } else {
                    0.0
                };
                return para_y + offset_y + label_extra;
            }
            offset_y += raw_lh + line_spacing_px;
        }
        para_y
    }

    /// treat_as_char 이미지의 x 좌표를 텍스트 위치 기반으로 계산한다.
    ///
    /// h_offset=0인 HWP 파일에서 올바른 인라인 이미지 위치를 결정하기 위해
    /// 문단의 텍스트 시뮬레이션으로 해당 제어 문자 위치의 x를 계산한다.
    fn compute_tac_pic_x(
        &self,
        para: &Paragraph,
        comp: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        control_index: usize,
    ) -> f64 {
        let positions = para.control_text_positions();
        let ctrl_text_pos = positions.get(control_index).copied().unwrap_or(0);

        // margin_left를 미리 계산 (text_pos=0 early return에도 사용)
        let para_style_id_for_ml = comp.map(|c| c.para_style_id as usize).unwrap_or(0);
        let margin_left = styles
            .para_styles
            .get(para_style_id_for_ml)
            .map(|s| s.margin_left)
            .unwrap_or(0.0);
        // x_base: 텍스트가 시작되는 절대 x 위치 (문단 첫 글자 위치)
        let x_base = col_area.x + margin_left;

        // text_pos=0 이면 문단 첫 글자 위치(margin_left 포함)에서 시작
        if ctrl_text_pos == 0 {
            return x_base;
        }

        let comp = match comp {
            Some(c) => c,
            None => return x_base,
        };
        let para_style = styles.para_styles.get(comp.para_style_id as usize);
        let tab_width =
            styles.default_tab_width(para_style.map(|s| s.default_tab_width).unwrap_or(48.0));
        let tab_stops = para_style.map(|s| s.tab_stops.clone()).unwrap_or_default();
        let auto_tab_right = para_style.map(|s| s.auto_tab_right).unwrap_or(false);
        let available_width = col_area.width - margin_left;

        // ctrl_text_pos 이전에 있는 treat_as_char 컨트롤(text_pos > 0)의 너비 목록
        let mut preceding_tac: Vec<(usize, f64)> = para
            .controls
            .iter()
            .enumerate()
            .filter_map(|(ci, ctrl)| {
                if ci >= control_index {
                    return None;
                }
                let tp = positions.get(ci).copied().unwrap_or(0);
                if tp == 0 || tp >= ctrl_text_pos {
                    return None;
                }
                let w = match ctrl {
                    Control::Picture(p) if p.common.treat_as_char => {
                        hwpunit_to_px(p.common.width as i32, self.dpi)
                    }
                    Control::Shape(s) if s.common().treat_as_char => {
                        hwpunit_to_px(s.common().width as i32, self.dpi)
                    }
                    _ => return None,
                };
                Some((tp, w))
            })
            .collect();
        preceding_tac.sort_by_key(|(tp, _)| *tp);

        // 첫 번째 줄의 텍스트 런을 순회하며 ctrl_text_pos까지의 x 누적
        let first_line = match comp.lines.first() {
            Some(l) => l,
            None => return x_base,
        };

        let mut est_x = 0.0f64; // x_base로부터의 상대 오프셋
        let mut char_idx: usize = 0;
        let mut tac_pos = 0usize;

        'outer: for run in &first_line.runs {
            let mut ts = run.text_style(styles);
            ts.default_tab_width = tab_width;
            ts.tab_stops = tab_stops.clone();
            ts.auto_tab_right = auto_tab_right;
            ts.available_width = available_width;

            for ch in run.text.chars() {
                // 현재 char_idx 위치에 삽입된 preceding tac 컨트롤 너비 추가
                while tac_pos < preceding_tac.len() && preceding_tac[tac_pos].0 <= char_idx {
                    est_x += preceding_tac[tac_pos].1;
                    tac_pos += 1;
                }
                if char_idx >= ctrl_text_pos {
                    break 'outer;
                }
                ts.line_x_offset = est_x;
                if ch == '\t' {
                    let (tp, _, _) = find_next_tab_stop(
                        est_x,
                        &ts.tab_stops,
                        ts.default_tab_width,
                        ts.auto_tab_right,
                        ts.available_width,
                        ts.text_start_offset,
                    );
                    est_x = tp;
                } else {
                    // [Task #555] PUA 옛한글 char 은 자모 시퀀스 폭으로 측정.
                    use super::pua_oldhangul::map_pua_old_hangul;
                    let metric_str: String = if let Some(jamos) = map_pua_old_hangul(ch) {
                        jamos.iter().copied().collect()
                    } else {
                        ch.to_string()
                    };
                    est_x += estimate_text_width(&metric_str, &ts);
                }
                char_idx += 1;
            }
        }

        x_base + est_x
    }
}

/// 문단의 마지막 줄을 표 하나가 소유하고 줄간격이 음수일 때, 그 줄 끝(`높이 + 줄간격`)이 다음
/// 문단의 저장 첫 줄에 정확히 닿으면 그 전진량(HWPUNIT)을 돌려준다.
fn stored_negative_tac_line_reaches_next(
    para: &Paragraph,
    control_index: usize,
    next: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let (owner, line) = crate::renderer::composer::stored_owned_tac_line(para, control_index)?;
    let first = next.line_segs.first()?;
    let advance = line.line_height.checked_add(line.line_spacing)?;
    let spacing = |para: &Paragraph| styles.para_styles.get(para.para_shape_id as usize);
    let gap = spacing(para)?.spacing_after + spacing(next)?.spacing_before;
    (owner + 1 == para.line_segs.len()
        && line.line_spacing < 0
        && advance > 0
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && i64::from(line.vertical_pos)
            + i64::from(advance)
            + i64::from(crate::renderer::px_to_hwpunit(gap, dpi))
            == i64::from(first.vertical_pos))
    .then_some(advance)
}

// #10762. 표의 저장 줄과 제어 전용 꼬리 줄이 후속 문단까지 이어지는
// 경우만 허용한다. 같은 줄의 다른 개체, 재조판 줄과 새 쪽은 제외한다.
fn closed_negative_tac_line(
    para: &Paragraph,
    control_index: usize,
    next: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<(usize, i32)> {
    let (owner, seg) = crate::renderer::composer::stored_owned_tac_line(para, control_index)?;
    let first = next.line_segs.first()?;
    if seg.line_spacing >= 0
        || seg.line_height.checked_add(seg.line_spacing)? <= 0
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || first.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !para.line_segs[..=owner].windows(2).all(|pair| {
            i64::from(pair[0].vertical_pos)
                + i64::from(pair[0].line_height)
                + i64::from(pair[0].line_spacing)
                == i64::from(pair[1].vertical_pos)
        })
    {
        return None;
    }
    let tail = if owner + 1 == para.line_segs.len() {
        0
    } else {
        crate::renderer::tac_host_control_only_tail_hu(para, owner)?
    };
    let after = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_after;
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    let end = i64::from(seg.vertical_pos)
        + i64::from(seg.line_height)
        + i64::from(seg.line_spacing)
        + i64::from(tail)
        + i64::from(crate::renderer::px_to_hwpunit(after + before, dpi));
    (end == i64::from(first.vertical_pos)).then_some((owner, tail))
}

/// 안에 있고, `#1195` 로 보정된 leading 축이 그대로 유효하다.
/// TAC 표 앞의 선행 텍스트(주로 공백) 폭을 계산한다.
///
/// `composed.lines[0]` 의 runs 중 target TAC 이전 문자 범위의 폭을 합산.
/// TAC 문단에 `PageItem::FullParagraph` 가 발행되지 않아 `paragraph_layout`
/// 가 호출되지 않는 경우(선행 공백만 있는 TAC 표 등)에 `layout_table_item`
/// 에서 표 inline x 좌표를 복원하기 위해 사용한다.
/// [Issue #6167] 저장 사다리가 자리차지(TAC) 표에 **자기 줄**을 준 문단인지.
///
/// 한글이 `linesegarray` 에 `textpos = 표의 char 위치` · `horzpos = 0` 인 줄을 적어
/// 두었다면, 그 표는 **그 줄 머리**에서 시작한다 — 앞 줄에 있던 공백은 표의 x 에
/// 실리지 않는다. 이 증거가 없으면 종전대로 선행 텍스트 폭을 leading 으로 쓴다.
///
/// **통제군(`samples/복학원서.hwp` pi=16)** 과 값으로 갈린다:
///
/// | | 표 char 위치 | `ls[1].text_start` | 판정 |
/// |---|---|---|---|
/// | 113424 pi=441 | 18 | **18** (`col_start=0`) | 자기 줄 → leading 0 |
/// | 복학원서 pi=16 | 99 | 198 | 표가 `ls[0]` **안** → 종전 leading |
///
/// 복학원서는 한컴이 표 폭만큼 필러(U+F081C)를 채워 줄바꿈시킨 형상이라 표가 첫 줄
fn stored_ladder_gives_tac_table_its_own_line(para: &Paragraph, control_index: usize) -> bool {
    let Some(&ctrl_pos) = para.control_text_positions().get(control_index) else {
        return false;
    };
    para.line_segs.iter().enumerate().skip(1).any(|(idx, seg)| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && seg.column_start == 0
            && para.line_seg_text_start(idx) as usize == ctrl_pos
    })
}

pub(crate) fn compute_tac_leading_width(
    composed: &ComposedParagraph,
    target_control_index: usize,
    styles: &ResolvedStyleSet,
    // [#6298] 블록 취급 TAC 표의 문단 내 char 위치. `composed.tac_controls` 에 없는
    // 표(폭이 줄폭에 육박해 인라인으로 안 세는 표)도 **자기 앞** 텍스트까지만
    // leading 으로 세게 하는 정지점이다.
    block_tac_char_pos: Option<usize>,
    source_owner: Option<usize>,
) -> f64 {
    let target_position = composed
        .tac_controls
        .iter()
        .find(|(_, _, ci)| *ci == target_control_index)
        .map(|(position, _, _)| *position)
        .or(block_tac_char_pos);
    let owner_line = source_owner
        .and_then(|owner| composed.lines.get(owner))
        .or_else(|| {
            target_position
                .and_then(|position| {
                    composed
                        .lines
                        .iter()
                        .rfind(|line| line.char_start <= position)
                })
                .or_else(|| composed.lines.first())
        });
    let Some(first_line) = owner_line else {
        return 0.0;
    };

    // target TAC 이 composed.tac_controls 에 있으면 해당 위치까지 합산.
    // 없으면(블록 취급: 너비 ≥ 90% seg_width 등 is_tac_table_inline 이 false 인 경우)
    // 선행 텍스트는 line 0 전체로 간주하고 모든 run 폭 합산.
    let tac_pos_opt = composed
        .tac_controls
        .iter()
        .find(|(_, _, ci)| *ci == target_control_index)
        .map(|(pos, _, _)| *pos);

    // [SBS 제출서류 표 오른쪽 밀림] 블록 취급 TAC 표(tac_pos_opt=None) 앞 텍스트가
    // 탭(U+0009)뿐이면 그 폭을 leading 으로 합산하지 않는다. 스페이스는 일반 문자
    // 처럼 고정폭 없이 실측 폭만큼 흐름에 남는 반면(Task #146 v3 text-align.hwp
    // 문단 0.2 — 스페이스 4개 실측 leading 36.8px, 아래 단위 테스트로 고정),
    // 탭은 "다음 탭 위치로 점프"라는 그리드 스냅 의미라 뒤에 오는 내용이 곧바로
    // 자기 줄을 차지하는 block 표일 때는 그 점프 목표 자체가 무의미해진다 — 한글도
    // 이런 표를 자기 줄 좌단에 그린다. SBS미디어넷 참여기업 모집공고 10쪽 "제출서류"
    // 표(문단 텍스트가 탭 한 글자뿐)가 탭 폭만큼 밀려 용지 오른쪽 끝을 넘어가던
    // 결함의 근본 원인 — `복학원서.hwp` pi=16(PUA 필러 U+F081C 기반 leading)이나
    // 스페이스 기반 leading 은 이 조건에 해당하지 않아 그대로 보존된다.
    if tac_pos_opt.is_none() {
        let only_tabs = first_line
            .runs
            .iter()
            .flat_map(|run| run.text.chars())
            .all(|ch| ch == '\t');
        if only_tabs {
            return 0.0;
        }
    }

    let mut char_pos = first_line.char_start;
    let mut width = 0.0;
    for run in &first_line.runs {
        let run_len = run.text.chars().count();
        let style = run.text_style(styles);
        // [Task #555] PUA 옛한글 변환 후 폰트 매트릭스는 자모 시퀀스 기준.
        let effective_full = effective_text_for_metrics(run);
        match tac_pos_opt {
            Some(tac_pos) if char_pos + run_len <= tac_pos => {
                width += estimate_text_width(effective_full, &style);
                char_pos += run_len;
            }
            Some(tac_pos) if char_pos < tac_pos => {
                let partial_len = tac_pos - char_pos;
                // partial 추출은 run.text 기준 (인덱싱 불변성). 이후 PUA 변환 적용.
                let partial: String = run.text.chars().take(partial_len).collect();
                let partial_display: String = partial
                    .chars()
                    .flat_map(|ch| {
                        use super::pua_oldhangul::map_pua_old_hangul;
                        if let Some(jamos) = map_pua_old_hangul(ch) {
                            jamos.iter().copied().collect::<Vec<_>>()
                        } else {
                            vec![ch]
                        }
                    })
                    .collect();
                width += estimate_text_width(&partial_display, &style);
                break;
            }
            Some(_) => break,
            None => {
                // [#6298] block 취급 TAC 도 **표 앞** 텍스트만 leading 이다.
                //
                // 종전에는 줄 0 의 run 을 전부 합산해, 표 **뒤**에 붙은 공백까지
                // 표의 x 로 실렸다 — 그래서 같은 선언의 두 표가 어긋나고(156586318
                // 12쪽: 58.10 vs 70.94pt) 공백을 표 앞에 두나 뒤에 두나 결과가 같은
                // "순서 무관"이 나왔다. leading 은 정의상 **앞**에 있는 것이므로,
                // 표 위치를 알 수 있으면 거기서 멈춘다.
                match block_tac_char_pos {
                    Some(stop) if char_pos >= stop => break,
                    Some(stop) if char_pos + run_len > stop => {
                        let partial_len = stop - char_pos;
                        let partial: String = run.text.chars().take(partial_len).collect();
                        let partial_display: String = partial
                            .chars()
                            .flat_map(|ch| {
                                use super::pua_oldhangul::map_pua_old_hangul;
                                if let Some(jamos) = map_pua_old_hangul(ch) {
                                    jamos.iter().copied().collect::<Vec<_>>()
                                } else {
                                    vec![ch]
                                }
                            })
                            .collect();
                        width += estimate_text_width(&partial_display, &style);
                        break;
                    }
                    _ => {
                        width += estimate_text_width(effective_full, &style);
                        char_pos += run_len;
                    }
                }
            }
        }
    }
    width
}

/// [#6574] 조판 중 scratch 미주 단 측정에 싣는 단 배치 메타데이터(로컬 문단 인덱스).
/// 실제 렌더는 단을 닫을 때 같은 값을 `ColumnContent` 로 받는다.
#[derive(Default, Clone)]
pub(crate) struct EndnoteColumnPlacements {
    pub(crate) host_compositions:
        std::collections::HashMap<usize, std::sync::Arc<ComposedParagraph>>,
    pub(crate) stored_paragraph_flow_ends: std::collections::HashMap<usize, f64>,
    pub(crate) stored_column_top_spacings:
        std::collections::HashMap<usize, crate::renderer::float_placement::StoredColumnTopSpacing>,
    pub(crate) wrap_anchors:
        std::collections::HashMap<usize, crate::renderer::pagination::WrapAnchorRef>,
    pub(crate) inline_placements: std::collections::HashMap<
        (usize, usize),
        crate::renderer::float_placement::InlineBoxPlacement,
    >,
    pub(crate) inline_flow_plans:
        std::collections::HashMap<usize, crate::renderer::inline_flow::InlineFlowPlan>,
    pub(crate) paragraph_float_placements: std::collections::HashMap<
        (usize, usize),
        crate::renderer::float_placement::ParagraphFloatPlacement,
    >,
    pub(crate) float_pushed_line_spacings:
        std::collections::HashMap<usize, super::float_placement::FloatPushedFirstLine>,
    pub(crate) page_band_flow_starts: std::collections::HashMap<usize, f64>,
}

/// [#6574] 한/글 글자 상자에서 기준선 위가 차지하는 비율. 글자 상자는 기준선 위 85% ·
/// 아래 15% 로 나뉜다(저장 줄 기준선 = 0.85 × 줄 높이, 글자처럼 취급 개체의
/// `TAC_OBJECT_ASCENT_RATIO` 와 같은 규약).
const HWP_CHAR_BOX_ASCENT_RATIO: f64 = 0.85;

/// [#6574] 단 하단 수용 판정용 글줄 점유 하단의 최댓값. 글줄의 점유는 저장 줄의 글자
/// 상자다 — 줄 위 + 기준선 + 글자 높이의 15%(글자 상자는 기준선 위 85% · 아래 15%). 저장
/// 글자 높이는 그 줄에 놓인 가장 큰 요소의 높이라 글자처럼 취급하는 수식·그림도 이 안에
/// 든다(미주 표본 HWP 18문서 전수: 인라인 개체 상자 높이가 저장 글자 높이를 넘는 줄 0). 개체를
/// 그린 상자는 기준선 정렬로 글자 상자와 1px 안팎 어긋나므로 따로 재지 않는다 — 한/글은
/// 수식 잉크가 단 하단을 0.4px 넘는 줄도 같은 단에 둔다(3-11월_실전_통합_2024-구분선위9
/// 미주사이8구분선아래7 17쪽 왼쪽 단 끝 줄: 글자 상자 하단 1092.0 · 수식 하단 1092.7 · 단 하단
/// 1092.3, 정본도 같은 단).
/// 줄 상자(줄 위 + 줄 높이)보다 아래로는 재지 않는다. 보통 줄은 글자 상자가 줄 상자와 같다.
/// 저장 줄 높이는 같은 문단 뒤 줄의 큰 수식 높이를 앞 줄에 싣기도 해 줄 상자가 실제 점유보다
/// 클 수 있다(3-09월_교육_통합_2023 16쪽 pi=845 첫 줄: 줄 높이 2696, 글자 높이 900 — 한/글은
/// 글자 하단 1084.6px 로 단 하단에 둔다). 글자 상자는 줄 위보다 올라가지 않으므로 저장
/// 기준선이 글자 높이의 85% 보다 작으면(0 으로 저장된 줄이 있다) 85% 로 읽는다. 저장 줄 정보가
/// 없거나 표 칸 안 글줄(칸 문단 번호를 써 이 목록과 맞지 않는다)은 줄 상자로 잰다.
fn max_text_line_fit_bottom(node: &RenderNode, paragraphs: &[Paragraph], dpi: f64) -> Option<f64> {
    fn walk(node: &RenderNode, paragraphs: &[Paragraph], dpi: f64, in_table: bool) -> Option<f64> {
        let in_table = in_table || matches!(node.node_type, RenderNodeType::Table(_));
        let own = match &node.node_type {
            RenderNodeType::TextLine(line) => {
                let box_bottom = node.bbox.y + line.line_height.min(node.bbox.height);
                let stored_text_bottom = (!in_table)
                    .then(|| {
                        let seg = paragraphs
                            .get(line.para_index?)?
                            .line_segs
                            .get(line.line_index? as usize)?;
                        (seg.text_height > 0).then(|| {
                            let text_height = seg.text_height as f64;
                            let baseline = (seg.baseline_distance as f64)
                                .max(text_height * HWP_CHAR_BOX_ASCENT_RATIO);
                            let descent = text_height * (1.0 - HWP_CHAR_BOX_ASCENT_RATIO);
                            node.bbox.y + hwpunit_to_px((baseline + descent).round() as i32, dpi)
                        })
                    })
                    .flatten();
                Some(stored_text_bottom.map_or(box_bottom, |bottom| bottom.min(box_bottom)))
            }
            _ => None,
        };
        node.children
            .iter()
            .filter_map(|child| walk(child, paragraphs, dpi, in_table))
            .chain(own)
            .reduce(f64::max)
    }
    walk(node, paragraphs, dpi, false)
}

/// [#6574] 렌더 트리에서 글줄(`TextLine`) 줄 상자(줄 위 + 줄 높이) 하단의 최댓값. 수식·그림
/// 자식이 TextLine bbox 를 줄 높이보다 키워도 한컴은 줄 상자를 글줄의 자리로 쓴다(단 하단
/// 수용, 다음 문항 제목 간격의 기준).
fn max_text_line_box_bottom(node: &RenderNode) -> Option<f64> {
    let own = match &node.node_type {
        RenderNodeType::TextLine(line) => {
            Some(node.bbox.y + line.line_height.min(node.bbox.height))
        }
        _ => None,
    };
    node.children
        .iter()
        .filter_map(max_text_line_box_bottom)
        .chain(own)
        .reduce(f64::max)
}

/// [#6574] 노드와 그 하위 노드가 차지한 범위 하단의 최댓값. 뒤 문단을 앞으로 당길 때
/// 앞 항목이 그린 글줄·수식·개체와 겹치지 않게 하는 하한으로 쓴다.
fn render_subtree_bottom(node: &RenderNode) -> f64 {
    node.children
        .iter()
        .map(render_subtree_bottom)
        .fold(node.bbox.y + node.bbox.height, f64::max)
}

/// [#6574] 글줄(`TextLine`) 하위(수식 등 글줄 안 개체 포함)가 그린 범위 하단의 최댓값.
/// 글줄 밖 개체(어울림 그림 등)는 뒤 문단이 옆으로 흐를 수 있으므로 넣지 않는다.
fn max_text_line_subtree_bottom(node: &RenderNode) -> Option<f64> {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        return Some(render_subtree_bottom(node));
    }
    node.children
        .iter()
        .filter_map(max_text_line_subtree_bottom)
        .reduce(f64::max)
}
