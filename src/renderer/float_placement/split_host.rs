//! 재조판 호스트의 글줄 사이에 놓이는 자리차지 표의 소유·물리 상자.
use super::{
    hwpunit_to_px, is_para_topbottom_float, signed_hwpunit, Paragraph, ParagraphFloatFlow,
    ParagraphFloatPlacement, ParagraphHostLine, Table, VertAlign,
};

impl ParagraphFloatPlacement {
    pub(crate) fn split_host_prefix(self) -> Option<usize> {
        match self.flow {
            ParagraphFloatFlow::SplitHost { prefix_lines } => Some(prefix_lines),
            _ => None,
        }
    }

    /// 표 제어문자의 문자 위치와 문단 양끝 여부를 함께 구한다.
    fn split_host_control_position(
        para: &Paragraph,
        control_index: usize,
    ) -> Option<(usize, bool)> {
        if let Some(position) = Self::text_tail_control_position(para, control_index)
            .or_else(|| Self::text_head_control_position(para, control_index))
        {
            return Some((position, true));
        }
        Self::computed_inner_control_position(para, control_index).map(|position| (position, false))
    }

    /// 현재 구성에서 줄 시작은 엄격히 증가한다. 표 뒤 첫 줄의 시작보다
    /// 제어문자가 앞서면 앵커 줄까지 앞 단에서 소비했다. 경계가 같으면
    /// 앵커 줄 자체가 표 뒤에 놓인다.
    pub(crate) fn split_host_anchor_in_prefix(
        self,
        para: &Paragraph,
        control_index: usize,
        host: &crate::renderer::composer::ComposedParagraph,
    ) -> bool {
        let Some(first_tail) = self
            .split_host_prefix()
            .and_then(|prefix| host.lines.get(prefix))
        else {
            return false;
        };
        // SplitHost 생성 시 이미 확인한 제어문자의 문자 위치만 필요하다.
        para.control_text_positions()
            .get(control_index)
            .is_some_and(|&position| position < first_tail.char_start)
    }

    pub(crate) fn advances_paragraph_flow(self) -> bool {
        matches!(
            self.flow,
            ParagraphFloatFlow::NextLine | ParagraphFloatFlow::SplitHost { .. }
        )
    }

    /// 개체 소속 줄이 표와 충돌하면 앞선 글줄을 보존하고 그 줄부터 표 뒤에 잇는다.
    /// 앞 글줄이 없으면 같은 계획이 표와 호스트 전체의 소유·예산을 처리한다.
    /// 원본 저장 좌표가 아니라 현재 문자 경계·줄 상자만 소비한다.
    pub(crate) fn from_split_computed_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        table_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        let (position, at_edge) = Self::split_host_control_position(para, control_index)?;
        let text_len = para.text.chars().count();
        if !dpi.is_finite()
            || dpi <= 0.0
            || !text_origin.is_finite()
            || !table_height.is_finite()
            || table_height <= 0.0
            || !is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || table.common.allow_overlap
            || lines
                .first()
                .is_none_or(|line| line.char_start != 0 || line.top != 0.0)
            || lines.iter().any(|line| {
                !line.top.is_finite()
                    || !line.height.is_finite()
                    || line.height <= 0.0
                    || line.char_start > text_len
            })
            || lines.windows(2).any(|pair| {
                pair[1].char_start <= pair[0].char_start
                    || pair[1].top < pair[0].top + pair[0].height
            })
        {
            return None;
        }
        let prefix_lines = lines.iter().rposition(|line| line.char_start <= position)?;
        let anchor = lines.get(prefix_lines)?;
        let offset = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi);
        // 첫 줄 앞의 0/음수 앵커에는 보호할 prefix가 없다. 그 표의 기존
        // 흐름·되감김 소유자를 유지하고, 양수 오프셋의 빈 공간만 여기서 판정한다.
        if prefix_lines == 0 && offset <= 0.0 {
            return None;
        }
        let outer_top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
        let outer_bottom = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
        if outer_top < 0.0 || outer_bottom < 0.0 {
            return None;
        }
        if offset >= anchor.height {
            // 표가 앵커 줄 아래에서 시작하면 앵커 줄까지는 제자리다. 문단 기준 오프셋은
            // 제어문자가 든 줄 위에서 재고, 표 바깥 상자에 처음 걸리는 뒤 줄부터 표 아래로
            // 잇는다(#10183). 걸리는 뒤 줄이 없으면(모든 줄이 표 앞) 기존 소유 경로가 처리한다.
            return Self::split_after_anchor_line(
                prefix_lines,
                text_origin,
                lines,
                offset,
                outer_top,
                table_height,
                outer_bottom,
            );
        }
        // 글 중간 제어문자의 앵커 줄이 표와 겹치는 배치는 이 계획의 범위 밖이다.
        if !at_edge {
            return None;
        }
        let prefix_end = text_origin + anchor.top;
        let proposed_top = prefix_end + offset;
        let proposed_end = proposed_top + outer_top + table_height + outer_bottom;
        if proposed_end <= text_origin {
            return None;
        }
        // 앞 글줄이 이미 점유한 흐름 띠와 겹치는 상자만 그 띠 다음에 수용한다.
        // 단순 좌표 보정이 아니라 prefix의 실제 예약과 표 외곽 상자를 함께 닫는다.
        let outside_top = if proposed_top < prefix_end {
            prefix_end
        } else {
            proposed_top
        };
        let table_top = outside_top + outer_top;
        let occupied_bottom = table_top + table_height + outer_bottom;
        if !occupied_bottom.is_finite() {
            return None;
        }
        Some(Self {
            flow: ParagraphFloatFlow::SplitHost { prefix_lines },
            anchor_y: prefix_end,
            stored_host_origin: Some(text_origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom,
        })
    }

    /// 저장 줄이 앞 글줄 → 표 → 뒤 글줄 순서를 증언하는 통째 표의 계획.
    ///
    /// 한/글은 자리차지 표의 제어문자가 든 줄을 표 아래로 보내고 그 앞 줄은 제자리에 둔다.
    /// 앞 줄의 끝과 제어문자 줄의 저장 위치 사이가 표의 바깥 상자와 정확히 같을 때만 받는다
    /// (문서 #633 168쪽: 19570 - 1352 - (900 + 452) = 16866 = 16584 + 282). 위·아래 캡션은 그 상자에 든다.
    pub(crate) fn from_split_stored_host(
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        text_origin: f64,
        measured_height: f64,
        dpi: f64,
    ) -> Option<Self> {
        use crate::model::{control::Control, paragraph::LineSeg};
        /// 저장 좌표를 px 로 옮기며 생기는 반올림 몫(HWPUNIT).
        const ROUNDING_HU: i64 = 2;
        if !matches!(para.controls.as_slice(), [Control::Table(_)])
            || !is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || signed_hwpunit(table.common.vertical_offset) != 0
            || table.common.allow_overlap
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || !text_origin.is_finite()
            || !measured_height.is_finite()
            || !dpi.is_finite()
            || dpi <= 0.0
            || !para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}')
            || para.line_segs.iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.line_height <= 0
                    || line.line_spacing < 0
            })
        {
            return None;
        }
        let prefix_lines = crate::renderer::layout::control_line_seg_index(para, control_index)
            .filter(|&line| line > 0)?;
        let vpos = |index: usize| {
            para.line_segs
                .get(index)
                .map(|line| i64::from(super::ladder_vpos(para, index, line.vertical_pos)))
        };
        let first = vpos(0)?;
        let caption = super::stored_empty_host_frame::stored_vertical_caption_hu(table)?;
        // 앞 줄과 뒤 줄은 각각 이어져 있고 표 상자만큼의 간격은 제어문자 줄 앞에 하나만 있다.
        let outer_box = i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
            + caption;
        for index in 1..para.line_segs.len() {
            let previous = para.line_segs.get(index - 1)?;
            let start = vpos(index - 1)? + i64::from(previous.line_spacing);
            let gap = if index == prefix_lines { outer_box } else { 0 };
            let next = vpos(index)?;
            // 제어문자를 다음 줄로 보낸 줄은 그 문자의 크기를 줄 높이에 남기지만(900 → 1100),
            // 뒤 줄은 남은 글자의 높이에서 이어진다.
            let continues =
                |height: i32| (next - start - i64::from(height) - gap).abs() <= ROUNDING_HU;
            if !(continues(previous.line_height)
                || index == prefix_lines && continues(previous.text_height))
            {
                return None;
            }
        }
        // 저장 간격은 선언 상자를 증언한다. 캡션을 담은 실측 높이가 다르면 저장 순서도 근거가 아니다.
        if (measured_height * 7200.0 / dpi - (i64::from(table.common.height) + caption) as f64)
            .abs()
            > ROUNDING_HU as f64
        {
            return None;
        }
        let px = |value: i64| value as f64 * dpi / 7200.0;
        let anchor_y = text_origin + px(vpos(prefix_lines)? - first - outer_box);
        let table_top = anchor_y + px(i64::from(table.outer_margin_top));
        Some(Self {
            flow: ParagraphFloatFlow::SplitHost { prefix_lines },
            anchor_y,
            stored_host_origin: Some(text_origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: anchor_y + px(outer_box),
        })
    }

    /// 앵커 줄 아래에서 시작하는 표의 앞·뒤 글줄 계획.
    ///
    /// 한/글 Print(#10183, 결재문서본문 36414662 둘째 문단): 8줄 문단의 다섯째 줄 머리에
    /// 표 제어문자가 있고 세로 오프셋 1345 HU 다. 표는 그 줄 위 + 오프셋에 서고, 앞 다섯 줄은
    /// 제자리에 남으며, 표 띠에 걸리는 여섯째 줄부터 표 아래로 이어진다.
    fn split_after_anchor_line(
        anchor_index: usize,
        text_origin: f64,
        lines: &[ParagraphHostLine],
        offset: f64,
        outer_top: f64,
        table_height: f64,
        outer_bottom: f64,
    ) -> Option<Self> {
        let anchor = lines.get(anchor_index)?;
        let band_top = anchor.top + offset;
        let band_bottom = band_top + outer_top + table_height + outer_bottom;
        let prefix_lines = lines
            .iter()
            .enumerate()
            .skip(anchor_index + 1)
            .find(|(_, line)| line.top < band_bottom && line.top + line.height > band_top)
            .map(|(index, _)| index)?;
        let table_top = text_origin + band_top + outer_top;
        let occupied_bottom = table_top + table_height + outer_bottom;
        if !occupied_bottom.is_finite() {
            return None;
        }
        Some(Self {
            flow: ParagraphFloatFlow::SplitHost { prefix_lines },
            anchor_y: text_origin + lines[prefix_lines].top,
            stored_host_origin: Some(text_origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom,
        })
    }

    /// 계산 줄 문단의 글 중간 제어문자 위치. 강제 줄바꿈이 있어도 계산 줄의 문자 경계가
    /// 소속 줄을 정하므로 받는다. 보이는 글자가 없는 호스트는 다른 소유 경로가 처리한다.
    fn computed_inner_control_position(para: &Paragraph, control_index: usize) -> Option<usize> {
        let text_len = para.text.chars().count();
        if text_len == 0
            || para.char_offsets.len() != text_len
            || !crate::renderer::para_has_no_stored_line_segs(para)
        {
            return None;
        }
        let position = *para.control_text_positions().get(control_index)?;
        (position > 0
            && position < text_len
            && para
                .text
                .chars()
                .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{FFFC}'))
        .then_some(position)
    }
}

/// 저장 사다리가 표 띠 바로 아래에서 다시 시작한다고 적은 호스트 글줄의 번호.
///
/// 앞 글줄은 모두 표 위에 있고, 그 줄의 저장 vpos 는 `문단 위끝 + 세로 오프셋 + 바깥 여백 +
/// 캡션 + 표 높이` 와 같다(문서 이슈 #714 16쪽 문단 242: 오프셋 2240 + 여백 282 + 캡션 1080 +
/// 표 35914 = 둘째 줄 39516, 다음 문단 41616).
pub(crate) fn stored_host_line_below_table(
    para: &Paragraph,
    table: &Table,
    spacing_before_px: f64,
    dpi: f64,
) -> Option<usize> {
    use crate::model::{
        control::Control,
        paragraph::LineSeg,
        shape::{Caption, CaptionDirection},
    };
    let lines = para.line_segs.as_slice();
    let first = lines.first()?;
    let offset = signed_hwpunit(table.common.vertical_offset);
    if !matches!(para.controls.as_slice(), [Control::Table(_)])
        || lines.len() < 2
        || lines
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || table.common.allow_overlap
        || offset < first.line_height
    {
        return None;
    }
    let stacked = |caption: &Caption| {
        matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        )
    };
    let caption = match table.caption.as_ref() {
        Some(caption) if stacked(caption) => {
            crate::renderer::composer::caption_height_px(&table.caption, dpi)
                + hwpunit_to_px(i32::from(caption.spacing), dpi)
        }
        Some(_) => return None,
        None => 0.0,
    };
    let top = hwpunit_to_px(first.vertical_pos, dpi) - spacing_before_px;
    let band_top = top + hwpunit_to_px(offset, dpi);
    let band_bottom = band_top
        + caption
        + hwpunit_to_px(
            signed_hwpunit(table.common.height)
                + i32::from(table.outer_margin_top)
                + i32::from(table.outer_margin_bottom),
            dpi,
        );
    let unit = 2.0 * dpi / 7200.0;
    let tail = lines
        .iter()
        .position(|line| (hwpunit_to_px(line.vertical_pos, dpi) - band_bottom).abs() <= unit)?;
    (tail > 0
        && lines[..tail].iter().all(|line| {
            hwpunit_to_px(line.vertical_pos + line.line_height, dpi) <= band_top + unit
        }))
    .then_some(tail)
}
