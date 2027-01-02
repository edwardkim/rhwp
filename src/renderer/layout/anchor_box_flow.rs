//! Source-backed host-line and physical outer-box placement for anchored objects.

use super::{
    hwpunit_to_px, para_has_non_whitespace_text, signed_hwpunit, CommonObjAttr, Control, HorzAlign,
    HorzRelTo, Paragraph, ShapeObject, TablePageBreak, TextWrap, VertAlign, VertRelTo,
};
use crate::model::table::Table;

/// The stored host-to-next-paragraph advance proves that the vertical offset
/// addresses the physical outer box, not the painted table border. Equal outer
/// margins permit using the same inset on the horizontal axis as well.
pub(super) fn offset_table_has_stored_outer_box(
    native_hwp5_layout: bool,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
) -> bool {
    let common = &table.common;
    if !native_hwp5_layout
        || para_has_non_whitespace_text(para)
        || para.controls.len() != 1
        || !matches!(para.controls.first(), Some(Control::Table(_)))
        || common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        || !matches!(common.horz_rel_to, HorzRelTo::Column)
        || !matches!(common.horz_align, HorzAlign::Left)
        || signed_hwpunit(common.vertical_offset) <= 0
        || signed_hwpunit(common.horizontal_offset) < 0
        || signed_hwpunit(common.height) <= 0
        || !matches!(table.layout_page_break(), TablePageBreak::None)
        || table.caption.is_some()
        || table.outer_margin_top <= 0
        || table.outer_margin_top != table.outer_margin_bottom
        || table.outer_margin_top != table.outer_margin_left
        || table.outer_margin_top != table.outer_margin_right
    {
        return false;
    }
    let Some(next) = next_para else {
        return false;
    };
    if para_has_non_whitespace_text(next) || !next.controls.is_empty() {
        return false;
    }
    let stored_line = |paragraph: &Paragraph| {
        paragraph
            .line_segs
            .iter()
            .find(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && line.line_height > 0
            })
            .map(|line| line.vertical_pos)
    };
    let (Some(host_y), Some(next_y)) = (stored_line(para), stored_line(next)) else {
        return false;
    };
    let stored_advance = i64::from(next_y) - i64::from(host_y);
    let outer_advance = i64::from(signed_hwpunit(common.vertical_offset))
        + i64::from(signed_hwpunit(common.height))
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    stored_advance > 0 && (stored_advance - outer_advance).abs() <= 1
}

/// [#8688] The empty host's own stored line can carry the outer-box proof as
/// well: Hancom pushes that line below the table, so its vpos is the host top
/// (the previous paragraph's stored end) plus the physical outer box. The
/// visible table then starts one outer-top margin below the paragraph top
/// (심결제도 연구보고서 108쪽 pi=968: 800 + 1500 + 1052 + 1000 = 4352,
/// 4352 + 141 + 37329 + 141 = 41963, 한/글 2024 Print 위 괘선 191.5px).
pub(super) fn pushed_host_line_proves_outer_box(
    stored_layout: bool,
    previous: Option<(&Paragraph, f64)>,
    para: &Paragraph,
    table: &Table,
) -> bool {
    let common = &table.common;
    // 쪽 번호 위치 제어는 문단에 배치 상자를 추가하지 않는다.
    let mut objects = para
        .controls
        .iter()
        .filter(|control| !matches!(control, Control::PageNumberPos(_)));
    if !stored_layout
        || para_has_non_whitespace_text(para)
        || !matches!(objects.next(), Some(Control::Table(object)) if std::ptr::eq(object.as_ref(), table))
        || objects.next().is_some()
        || common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        // 음수 오프셋을 문단 위에서 제한한 결과도 호스트 저장 줄이 증명할 수 있다.
        || signed_hwpunit(common.vertical_offset) > 0
        || signed_hwpunit(common.height) <= 0
        || table.caption.is_some()
        || table.outer_margin_top <= 0
    {
        return false;
    }
    let Some((previous, previous_after_hu)) = previous else {
        return false;
    };
    let (Some(host), Some(last)) = (
        para.line_segs.iter().position(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.line_height > 0
        }),
        previous.line_segs.last().filter(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        }),
    ) else {
        return false;
    };
    // 구역에 계산 줄이 섞이면 읽을 때 저장 줄의 세로 위치를 표 위로 옮긴다. 표가 호스트 줄을
    // 밀었다는 증거는 파일에서 읽은 원래 위치에 남아 있다(문서 이슈 #991 4쪽: 14987 + 2400 +
    // 22917 = 40304). 두 문단의 원래 위치가 다 있을 때만 그 좌표계로 비교한다.
    let source = |paragraph: &Paragraph, line: usize| {
        paragraph
            .source_line_seg_vertical_pos
            .as_ref()
            .filter(|positions| positions.len() == paragraph.line_segs.len())
            .and_then(|positions| positions.get(line).copied())
    };
    let (host_pos, last_pos) = source(para, host)
        .zip(source(previous, previous.line_segs.len() - 1))
        .unwrap_or((para.line_segs[host].vertical_pos, last.vertical_pos));
    if host_pos <= last_pos {
        return false;
    }
    let host_top = f64::from(last_pos)
        + f64::from(last.line_height)
        + f64::from(last.line_spacing)
        + previous_after_hu;
    let outer = f64::from(signed_hwpunit(common.height))
        + f64::from(table.outer_margin_top)
        + f64::from(table.outer_margin_bottom);
    (f64::from(host_pos) - (host_top + outer)).abs() <= 1.0
}

/// 글자처럼 취급하는 표 앞에 자리차지 개체 하나가 있고, 저장 첫 줄이 그 개체의 바깥 상자
/// 바로 아래에서 시작하는가. 그러면 저장 줄 위치에 개체 높이가 이미 들어 있으므로 표는 제
/// 저장 줄에 놓인다(문서 이슈 #831 78쪽: 앞 문단 끝 26456 + 오프셋 580 + 그림 15590 = 42626).
pub(super) fn stored_lines_start_below_leading_float(
    previous: Option<(&Paragraph, f64)>,
    para: &Paragraph,
    control_index: usize,
) -> bool {
    let synth = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let [Control::Shape(_) | Control::Picture(_)] =
        para.controls.get(..control_index).unwrap_or(&[])
    else {
        return false;
    };
    let common = match &para.controls[0] {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        _ => return false,
    };
    let Some((previous, previous_after_hu)) =
        previous.filter(|(previous, _)| !previous.stored_text_partition_is_dirty())
    else {
        return false;
    };
    let (Some(first), Some(last)) = (
        para.line_segs.first().filter(|line| line.tag & synth == 0),
        previous
            .line_segs
            .last()
            .filter(|line| line.tag & synth == 0),
    ) else {
        return false;
    };
    let offset = signed_hwpunit(common.vertical_offset);
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        || offset < 0
        || signed_hwpunit(common.height) <= 0
        || first.vertical_pos <= last.vertical_pos
    {
        return false;
    }
    let float_bottom = f64::from(last.vertical_pos)
        + f64::from(last.line_height)
        + f64::from(last.line_spacing)
        + previous_after_hu
        + f64::from(offset)
        + f64::from(common.margin.top)
        + f64::from(signed_hwpunit(common.height))
        + f64::from(common.margin.bottom);
    (f64::from(first.vertical_pos) - float_bottom).abs() <= 1.0
}

/// 저장할 때 호스트 줄은 앞 쪽 끝에 남고 표만 다음 쪽을 열었으면, 되감긴 다음 문단의 첫 줄이
/// 그 쪽 위끝에서 잰 표의 바깥 상자 높이다. 지금 흐름이 그 표를 앞 쪽에 함께 놓아도 바깥 위
/// 여백은 그대로 있다(문서 이슈 #711 109쪽: 호스트 62416, 다음 문단 16248 = 283 + 15682 + 283).
pub(super) fn rewound_successor_proves_outer_box(
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> bool {
    rewound_successor_vpos_hu(para, table, next).is_some_and(|next| {
        next == i64::from(signed_hwpunit(table.common.height))
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
    })
}

/// 저장할 때 행 사이에서 나뉜 여러 행 표는 다음 문단이 끝 조각 아래에서 시작하고 개체 높이도 한
/// 조각의 높이만 적힌다. 표가 호스트와 같은 쪽에서 시작했다는 증거이며, 지금 통째로 들어가도 첫
/// 조각의 위 여백은 그대로 있다(문서 #652 40쪽: 호스트 54000, 다음 문단 18647, 한/글 괘선 =
/// 앞 문단 끝 + 141HU).
pub(super) fn row_split_successor_proves_top_margin(
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> bool {
    table.row_count > 1
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && rewound_successor_vpos_hu(para, table, next)
            .is_some_and(|next| next > i64::from(table.outer_margin_bottom))
}

/// 오프셋과 캡션이 없는 빈 호스트 자리차지 표 뒤에서 되감긴 다음 문단의 저장 첫 줄 위치.
fn rewound_successor_vpos_hu(
    para: &Paragraph,
    table: &Table,
    next: Option<&Paragraph>,
) -> Option<i64> {
    let common = &table.common;
    let stored_first = |paragraph: &Paragraph| {
        (!paragraph.stored_text_partition_is_dirty() && !paragraph.cell_format_vpos_dirty)
            .then(|| paragraph.line_segs.first())
            .flatten()
            .filter(|line| {
                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            .map(|line| i64::from(line.vertical_pos))
    };
    let (host, next) = (stored_first(para)?, next.and_then(stored_first)?);
    (!para_has_non_whitespace_text(para)
        && matches!(para.controls.as_slice(), [Control::Table(only)] if std::ptr::eq(only.as_ref(), table))
        && !common.treat_as_char
        && matches!(common.text_wrap, TextWrap::TopAndBottom)
        && matches!(common.vert_rel_to, VertRelTo::Para)
        && matches!(common.vert_align, VertAlign::Top)
        && signed_hwpunit(common.vertical_offset) == 0
        && signed_hwpunit(common.height) > 0
        && table.caption.is_none()
        && table.outer_margin_top > 0
        && next < host)
        .then_some(next)
}

/// 용지·쪽 기준 어울림 그림만 든 빈 문단 뒤에서, 다음 문단의 첫 저장 줄이 그림의 바깥 아래끝이다.
/// 저장 좌표가 이미 그림 높이를 담으므로 쪽 원점을 흐름 위치에서 다시 구하지 않는다(문서 #542).
pub(super) fn page_square_successor_starts_at_outer_bottom(
    para: &Paragraph,
    control_index: usize,
    next_para: Option<&Paragraph>,
    body_top_hu: i32,
) -> bool {
    const TOLERANCE_HU: i32 = 2;
    if para_has_non_whitespace_text(para) || para.controls.len() != 1 {
        return false;
    }
    let Some(Control::Picture(picture)) = para.controls.get(control_index) else {
        return false;
    };
    let common = &picture.common;
    if common.treat_as_char
        || !matches!(common.text_wrap, TextWrap::Square)
        || !matches!(common.vert_align, VertAlign::Top)
    {
        return false;
    }
    let reference = match common.vert_rel_to {
        VertRelTo::Paper => body_top_hu,
        VertRelTo::Page => 0,
        VertRelTo::Para => return false,
    };
    let bottom = signed_hwpunit(common.vertical_offset)
        .saturating_add(signed_hwpunit(common.height))
        .saturating_add(i32::from(common.margin.bottom))
        .saturating_sub(reference);
    let own_start = para.line_segs.first().map(|line| line.vertical_pos);
    next_para
        .and_then(|next| next.line_segs.first())
        .map(|line| line.vertical_pos)
        .zip(own_start)
        .is_some_and(|(next, own)| next > own && (next - bottom).abs() <= TOLERANCE_HU)
}
