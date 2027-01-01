//! 일반 표 문단에 동반된 그림·도형·수식의 기존 흐름 높이와 이월 조건 조회.
//! 원본 LineSeg 선택과 두 높이의 우선순위를 보존하며 상태를 변경하지 않는다.

use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::hwpunit_to_px;

pub(in crate::renderer::typeset) struct TableHostShapePage {
    pub has_items: bool,
    pub current_height: f64,
    /// 이 쪽 흐름 끝에 놓인 호스트 자기 줄의 줄 뒤 간격(px). 자리차지 개체의 수용 판정에서 뺀다.
    pub host_tail_line_spacing: f64,
}

#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) struct TableHostShapeFlow {
    pub tac_separate_line_h: Option<f64>,
    /// 쪽 수용 판정용 자기 줄 높이. 줄 뒤 간격은 다음 줄까지의 거리라서 쪽 끝 줄의
    /// 수용 판정에 넣지 않는다(일반 문단 `height_for_fit` 과 같은 계약, Task #359).
    pub tac_separate_line_fit_h: Option<f64>,
    pub non_tac_pushdown_h: Option<f64>,
}

pub(super) fn prepare(
    ctrl: &Control,
    para: &Paragraph,
    ctrl_idx: usize,
    dpi: f64,
    stored_owner: bool,
) -> TableHostShapeFlow {
    // Task #402: 같은 paragraph의 선행 TAC 컨트롤이 있는 TAC 그림은
    // 자기 line_seg에 위치하므로 그 line의 높이를 페이지 누적에 반영해야 함.
    // 누락 시 후속 항목이 페이지 끝을 넘어 그려져 겹침/오버플로 발생 (#402).
    let tac_separate_line: Option<(f64, f64)> = match ctrl {
        Control::Picture(p) if p.common.treat_as_char => Some(()),
        Control::Shape(s) if s.common().treat_as_char => Some(()),
        _ => None,
    }
    .and_then(|_| {
        let prior_tac_count = para
            .controls
            .iter()
            .take(ctrl_idx)
            .filter(|c| match c {
                Control::Table(t) => t.common.treat_as_char,
                Control::Picture(p) => p.common.treat_as_char,
                Control::Shape(s) => s.common().treat_as_char,
                _ => false,
            })
            .count();
        if prior_tac_count == 0 {
            return None;
        }
        let owned_line = stored_owner
            .then(|| crate::renderer::layout::control_line_seg_index(para, ctrl_idx))
            .flatten();
        if owned_line.is_some_and(|line| {
            para.controls[..ctrl_idx]
                .iter()
                .enumerate()
                .any(|(index, control)| {
                    let tac = match control {
                        Control::Table(t) => t.common.treat_as_char,
                        Control::Picture(p) => p.common.treat_as_char,
                        Control::Shape(s) => s.common().treat_as_char,
                        _ => false,
                    };
                    tac && crate::renderer::layout::control_line_seg_index(para, index)
                        == Some(line)
                })
        }) {
            return None;
        }
        para.line_segs
            .get(owned_line.unwrap_or(prior_tac_count))
            .map(|seg| {
                let lh = hwpunit_to_px(seg.line_height, dpi);
                let ls_extra = if seg.line_spacing > 0 {
                    hwpunit_to_px(seg.line_spacing, dpi)
                } else {
                    0.0
                };
                (lh + ls_extra, lh)
            })
    });
    let tac_separate_line_h = tac_separate_line.map(|(advance, _)| advance);
    let tac_separate_line_fit_h = tac_separate_line.map(|(_, fit)| fit);
    // [Issue #1156] 비-TAC 자리차지(TopAndBottom) 객체(차트 OLE 등):
    // 표와 같은 문단에 있으면 종전에는 높이/단 이동 없이 push 만 되어,
    // 한컴처럼 단 끝을 넘는 객체가 다음 단으로 이동하지 못했다.
    // 한컴: 객체가 현재 단 잔여 영역을 넘으면 다음 단 상단으로 이동.
    // (객체 점유 크기 = common 높이 80mm, spec/한컴/HWPX hp:sz 3중 일치)
    use crate::model::shape::{TextWrap, VertRelTo};
    let non_tac_pushdown_h: Option<f64> = if tac_separate_line_h.is_none() {
        match ctrl {
            Control::Picture(p)
                if !p.common.treat_as_char
                    && matches!(p.common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(p.common.vert_rel_to, VertRelTo::Para) =>
            {
                // 음수 오프셋으로 문단 위끝 위에 걸친 그림은 위끝 아래로 들어온 몫만 민다
                // (한/글 저장 줄 vpos = 오프셋 + 높이, `topbottom_picture_overhang_above_para_px`).
                topbottom_pushdown_height(&p.common, dpi).map(|height| {
                    (height - hwpunit_to_px(p.common.height as i32, dpi)
                        + crate::renderer::composer::captioned_picture_height_px(p, dpi)
                        - crate::renderer::float_placement::topbottom_picture_overhang_above_para_px(
                            &p.common, dpi,
                        ))
                    .max(0.0)
                })
            }
            Control::Shape(s)
                if !s.common().treat_as_char
                    && matches!(s.common().text_wrap, TextWrap::TopAndBottom)
                    && matches!(s.common().vert_rel_to, VertRelTo::Para) =>
            {
                let common = s.common();
                topbottom_pushdown_height(common, dpi).map(|height| {
                    let shape_height = hwpunit_to_px(common.height as i32, dpi);
                    height - shape_height
                        + crate::renderer::composer::captioned_shape_height_px(
                            shape_height,
                            &crate::renderer::composer::shape_caption_for_layout(s),
                            dpi,
                        )
                })
            }
            _ => None,
        }
    } else {
        None
    };

    TableHostShapeFlow {
        tac_separate_line_h,
        tac_separate_line_fit_h,
        non_tac_pushdown_h,
    }
}

impl TableHostShapeFlow {
    /// 앵커 줄을 민 도형의 흐름 높이를 예약한다. 자리차지 도형은 `prepare` 가 이미 예약했다.
    pub(super) fn reserve_pushing_shape(&mut self, control: &Control, dpi: f64) {
        let Control::Shape(shape) = control else {
            return;
        };
        if self.tac_separate_line_h.is_none() && self.non_tac_pushdown_h.is_none() {
            self.non_tac_pushdown_h = topbottom_pushdown_height(shape.common(), dpi);
        }
        // 저장 틀보다 크게 그려지는 도형은 저장 줄도 표시 높이만큼 민다.
        if let Some(height) = self.non_tac_pushdown_h.as_mut() {
            let grown = shape.flow_height_hu() - shape.common().height as i32;
            *height += hwpunit_to_px(grown.max(0), dpi);
        }
    }

    /// [#8435] 앵커 줄을 밀어낸 개체는 저장 사다리가 앵커 줄 자리(`origin`)를 이미
    /// 확정했다. 세로 오프셋도 그 자리 기준이므로 별도 앵커 해석 없이 상자를 만든다.
    pub(super) fn pushed_anchor_shape_frame(
        &self,
        control: &Control,
        origin: f64,
        dpi: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::renderer::float_placement::{ParagraphFloatFlow, ParagraphFloatPlacement};
        let Control::Shape(shape) = control else {
            return None;
        };
        let height = self.non_tac_pushdown_h?;
        let top = origin
            + hwpunit_to_px(
                crate::renderer::float_placement::signed_hwpunit(shape.common().vertical_offset),
                dpi,
            );
        Some(ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: origin,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: top,
            occupied_bottom: top + height,
        })
    }

    /// A sequential paragraph-relative shape owns the frame accepted before
    /// its height advances the cursor. A later saved host line can already
    /// include this exclusion band; it is not another object origin.
    pub(super) fn accepted_shape_frame(
        &self,
        control: &Control,
        origin: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::model::shape::VertAlign;
        use crate::renderer::float_placement::{ParagraphFloatFlow, ParagraphFloatPlacement};
        let Control::Shape(shape) = control else {
            return None;
        };
        let common = shape.common();
        let height = self.non_tac_pushdown_h?;
        // Nonzero offsets and bottom/center alignment need their own anchor
        // resolution, rather than substituting the sequential flow origin.
        if common.vertical_offset != 0
            || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
        {
            return None;
        }
        Some(ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: origin,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: origin,
            occupied_bottom: origin + height,
        })
    }

    /// TAC의 항목 존재 조건과 float의 단 상단 조건을 구별한다. 예산 조회도 단락 평가한다.
    pub(super) fn needs_advance(
        &self,
        page: TableHostShapePage,
        available_height: impl FnOnce() -> f64,
    ) -> bool {
        if let Some(advance_h) = self.tac_separate_line_h {
            // 자기 line이 현재 페이지에 들어가지 않으면 다음 페이지로 분할.
            // 쪽 끝 줄은 줄 높이까지만 들어가면 된다 — 저장 vpos+lh 가 본문 높이 이하인
            // 줄을 한컴은 같은 쪽에 둔다(156578788 줄1 66269+3736=70005 ≤ 70020).
            // 자기 줄 판정은 `tac_separate_line_h` 하나가 켜고 끈다(호출자가 이를 비우면
            // 수용 판정도 함께 꺼진다).
            let line_h = self.tac_separate_line_fit_h.unwrap_or(advance_h);
            page.has_items && page.current_height + line_h > available_height() + 0.5
        } else if let Some(extra) = self.non_tac_pushdown_h {
            // 비-TAC 자리차지 객체: 현재 단 잔여 부족 + 단 상단 아니면 다음 단/페이지 이동
            // 호스트 자기 줄이 이미 이 쪽 흐름 끝에 놓였으면 개체는 그 줄 위 띠를 차지하고 줄이
            // 쪽의 마지막 내용이 된다. 쪽 끝 줄의 줄 뒤 간격은 수용 판정에 넣지 않는다(위 TAC
            // 자기 줄과 같은 계약). 1490000-200800034 구역 1 문단 951: 표 18459 + 그림 20621 뒤
            // 저장 줄 64160·66320, 끝 줄 아래끝 67520 ≤ 본문 68032 — 한/글은 한 쪽에 둔다.
            let is_column_top = page.current_height < 1.0;
            !is_column_top
                && page.current_height - page.host_tail_line_spacing + extra
                    > available_height() + 0.5
        } else {
            false
        }
    }
}

/// 호스트 위쪽에서 끝나는 개체는 현재 본문 흐름의 물리 띠를 차지하지 않는다.
/// 개체의 출력 위치는 보존하며, 양수 오프셋 등 다른 앵커의 기존 처리는 유지한다.
fn topbottom_pushdown_height(common: &crate::model::shape::CommonObjAttr, dpi: f64) -> Option<f64> {
    let bottom = i64::from(crate::renderer::float_placement::signed_hwpunit(
        common.vertical_offset,
    )) + i64::from(common.height)
        + i64::from(common.margin.bottom);
    if bottom <= 0 {
        return None;
    }
    Some(hwpunit_to_px(common.height as i32, dpi) + hwpunit_to_px(common.margin.bottom as i32, dpi))
}

/// 개체의 제어 문자가 실린 저장 줄이 앞 줄보다 위(쪽 되감김)에서 시작하는가.
/// 저장 사다리가 그 줄을 다음 쪽 첫머리에 둔다는 뜻이다. 편집·합성 줄은 판정하지 않는다.
pub(in crate::renderer::typeset) fn anchor_line_rewinds_to_next_page(
    para: &Paragraph,
    ctrl_idx: usize,
) -> bool {
    if para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty {
        return false;
    }
    let Some(line) =
        crate::renderer::layout::control_line_seg_index(para, ctrl_idx).filter(|&line| line > 0)
    else {
        return false;
    };
    let (Some(prev), Some(own)) = (para.line_segs.get(line - 1), para.line_segs.get(line)) else {
        return false;
    };
    let stored = |seg: &crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    stored(prev) && stored(own) && own.vertical_pos < prev.vertical_pos
}

/// 앵커 줄이 다음 쪽으로 되감긴 문단 기준 어울림 개체를 문단이 시작한 쪽이 소유하는가.
/// 어울림 개체가 새 쪽에 있으면 저장 줄은 그 옆으로 좁아진다. 새 쪽의 뒤 줄들이 개체 자리를
/// 그대로 가로지르면 개체는 문단 위끝에서 오프셋을 재는 앞 쪽에 있다(문서 이슈 #800 3·4쪽:
/// 문단 위끝 47300 + 26899 는 용지 아래, 4쪽 줄 27660~ 은 단 전체 폭).
pub(in crate::renderer::typeset) fn square_shape_stays_with_paragraph_start(
    para: &Paragraph,
    ctrl_idx: usize,
    following: &[Paragraph],
) -> bool {
    use crate::model::shape::{HorzRelTo, TextWrap, VertAlign, VertRelTo};
    let common = match para.controls.get(ctrl_idx) {
        Some(Control::Shape(shape)) => shape.common(),
        Some(Control::Picture(picture)) => &picture.common,
        _ => return false,
    };
    let offset = i64::from(crate::renderer::float_placement::signed_hwpunit(
        common.vertical_offset,
    ));
    if common.treat_as_char
        || common.flow_with_text
        || !matches!(common.text_wrap, TextWrap::Square)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || common.vert_align != VertAlign::Top
        || !matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
        || offset < 0
        || !anchor_line_rewinds_to_next_page(para, ctrl_idx)
    {
        return false;
    }
    let Some(own) = crate::renderer::layout::control_line_seg_index(para, ctrl_idx)
        .and_then(|line| para.line_segs.get(line..))
    else {
        return false;
    };
    let top = i64::from(own[0].vertical_pos) + offset;
    let bottom = top + i64::from(common.height);
    let left = i64::from(crate::renderer::float_placement::signed_hwpunit(
        common.horizontal_offset,
    ));
    let right = left + i64::from(common.width);
    let mut previous = i64::from(own[0].vertical_pos);
    let mut crossed = false;
    let source =
        |para: &Paragraph| !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty;
    let lines = own.iter().chain(
        following
            .iter()
            .take_while(|para| source(para))
            .flat_map(|para| &para.line_segs),
    );
    for line in lines {
        let y = i64::from(line.vertical_pos);
        if y < previous
            || y >= bottom
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        {
            break;
        }
        previous = y;
        if y + i64::from(line.line_height) <= top {
            continue;
        }
        let start = i64::from(line.column_start);
        let covered = (start + i64::from(line.segment_width)).min(right) - start.max(left);
        if covered * 2 < right - left {
            return false;
        }
        crossed = true;
    }
    crossed
}

/// 글자처럼 취급한 그림·도형이 문단의 첫 줄을 혼자 차지하면 그 줄 높이(px).
pub(super) fn own_first_line_height_px(para: &Paragraph, ctrl_idx: usize, dpi: f64) -> Option<f64> {
    let inline = |control: &Control| match control {
        Control::Table(table) => table.common.treat_as_char,
        Control::Picture(picture) => picture.common.treat_as_char,
        Control::Shape(shape) => shape.common().treat_as_char,
        _ => false,
    };
    let row = |index| crate::renderer::layout::control_line_seg_index(para, index);
    if matches!(para.controls.get(ctrl_idx)?, Control::Table(_))
        || !inline(&para.controls[ctrl_idx])
        || row(ctrl_idx) != Some(0)
        || (0..para.controls.len()).any(|index| {
            index != ctrl_idx && inline(&para.controls[index]) && row(index) == Some(0)
        })
    {
        return None;
    }
    let line = para.line_segs.first()?;
    Some(hwpunit_to_px(line.line_height, dpi))
}

/// 현재 쪽이 아직 앵커 줄 **앞** 줄의 쪽인가 — 이 문단의 앞 줄 개체가 있고 앵커 줄
/// 이후의 개체는 아직 없다. 같은 줄의 다른 개체가 먼저 다음 쪽을 열었으면 그 쪽은
/// 떠나는 쪽이 아니다(156719599: 같은 줄 TAC 표가 먼저 2쪽에 놓인다).
pub(super) fn page_still_holds_lines_before_anchor(
    para_idx: usize,
    para: &Paragraph,
    ctrl_idx: usize,
    items: &[crate::renderer::pagination::PageItem],
) -> bool {
    use crate::renderer::pagination::PageItem;
    let Some(anchor_line) = crate::renderer::layout::control_line_seg_index(para, ctrl_idx) else {
        return false;
    };
    let mut before = false;
    for item in items {
        let control = match item {
            PageItem::Table {
                para_index,
                control_index,
            }
            | PageItem::PartialTable {
                para_index,
                control_index,
                ..
            }
            | PageItem::Shape {
                para_index,
                control_index,
            } if *para_index == para_idx => *control_index,
            _ => continue,
        };
        match crate::renderer::layout::control_line_seg_index(para, control) {
            Some(line) if line < anchor_line => before = true,
            _ => return false,
        }
    }
    before
}

/// 이 쪽에 놓인 문단 개체의 줄 번호.
fn page_object_lines<'a>(
    para_idx: usize,
    para: &'a Paragraph,
    items: &'a [crate::renderer::pagination::PageItem],
) -> impl Iterator<Item = usize> + 'a {
    use crate::renderer::pagination::PageItem;
    items.iter().filter_map(move |item| match item {
        PageItem::Table {
            para_index,
            control_index,
        }
        | PageItem::PartialTable {
            para_index,
            control_index,
            ..
        }
        | PageItem::Shape {
            para_index,
            control_index,
        } if *para_index == para_idx => {
            crate::renderer::layout::control_line_seg_index(para, *control_index)
        }
        _ => None,
    })
}

/// 이 쪽에 놓인 문단의 개체가 모두 첫 줄 뒤의 줄에 있는가. 앞 줄은 앞쪽에 남았다.
pub(super) fn page_holds_only_later_lines(
    para_idx: usize,
    para: &Paragraph,
    items: &[crate::renderer::pagination::PageItem],
) -> bool {
    let mut lines = page_object_lines(para_idx, para, items);
    lines.next().is_some_and(|line| line > 0) && lines.all(|line| line > 0)
}

/// `row` 앞 줄의 개체가 이 쪽에 남아 있는가.
pub(super) fn page_holds_line_before(
    para_idx: usize,
    para: &Paragraph,
    row: usize,
    items: &[crate::renderer::pagination::PageItem],
) -> bool {
    page_object_lines(para_idx, para, items).any(|line| line < row)
}

/// 개체의 제어 문자가 실린 저장 줄이 이미 이 쪽의 글줄 항목(전체·부분 문단)으로 놓였는가.
/// 그 줄의 높이는 글줄 항목이 소비했다.
pub(super) fn own_line_already_placed(
    para_idx: usize,
    para: &Paragraph,
    ctrl_idx: usize,
    items: &[crate::renderer::pagination::PageItem],
) -> bool {
    use crate::renderer::pagination::PageItem;
    let Some(line) = crate::renderer::layout::control_line_seg_index(para, ctrl_idx) else {
        return false;
    };
    items.iter().any(|item| match item {
        PageItem::PartialParagraph {
            para_index,
            start_line,
            end_line,
        } => *para_index == para_idx && (*start_line..*end_line).contains(&line),
        PageItem::FullParagraph { para_index } => *para_index == para_idx,
        _ => false,
    })
}

/// 이 쪽의 마지막 항목이 호스트 문단의 끝 줄이면 그 줄의 줄 뒤 간격(px), 아니면 0.
pub(super) fn placed_host_tail_line_spacing_px(
    para_idx: usize,
    para: &Paragraph,
    items: &[crate::renderer::pagination::PageItem],
    dpi: f64,
) -> f64 {
    use crate::renderer::pagination::PageItem;
    let ends_with_host_tail = match items.last() {
        Some(PageItem::PartialParagraph {
            para_index,
            end_line,
            ..
        }) => *para_index == para_idx && *end_line == para.line_segs.len(),
        Some(PageItem::FullParagraph { para_index }) => *para_index == para_idx,
        _ => false,
    };
    if !ends_with_host_tail {
        return 0.0;
    }
    para.line_segs
        .last()
        .filter(|seg| seg.line_spacing > 0)
        .map_or(0.0, |seg| hwpunit_to_px(seg.line_spacing, dpi))
}

/// 문단 기준(세로=문단) 비-TAC 개체의 위끝: 문단 위끝에서 세로 오프셋만큼(px). 위 정렬만 다룬다.
pub(super) fn para_offset_top_px(ctrl: &Control, dpi: f64) -> Option<f64> {
    use crate::model::shape::{VertAlign, VertRelTo};
    let common = match ctrl {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        _ => return None,
    };
    if common.treat_as_char
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
    {
        return None;
    }
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    (offset > 0).then(|| hwpunit_to_px(offset, dpi))
}

/// 이 쪽 본문 아래로 오프셋된 개체의 배치: 원점은 문단 위끝, 흐름은 현재 위치에서 더 소비하지 않는다.
pub(super) fn offpage_shape_frame(
    para_top: f64,
    offset_top: f64,
    flow_bottom: f64,
) -> crate::renderer::float_placement::ParagraphFloatPlacement {
    use crate::renderer::float_placement::{ParagraphFloatFlow, ParagraphFloatPlacement};
    ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: para_top,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: para_top + offset_top,
        occupied_bottom: flow_bottom,
    }
}

/// [#8491] 문단 기준·위 정렬·양수 세로 오프셋 비-TAC 개체가 그 문단 **자기 저장 줄들 아래**에서
/// 시작하면, 문단 위끝에서 개체 위끝까지의 거리(px)를 돌려준다.
///
/// 자리차지 개체는 자기 띠와 겹치는 줄만 그 아래로 민다. 저장 사다리의 모든 줄이 개체 띠보다
/// 위에서 끝나면 한/글은 그 줄들을 밀지 않는다(156602236 문단 14: 표 줄 0..3564 HU, 로고 상자
/// 오프셋 4138 HU → 표와 로고 모두 1쪽). 편집·합성 줄이나 쪽 되감김이 있는 사다리는 판정하지 않는다.
pub(super) fn below_own_lines_top_px(ctrl: &Control, para: &Paragraph, dpi: f64) -> Option<f64> {
    use crate::model::shape::{VertAlign, VertRelTo};
    let common = match ctrl {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        _ => return None,
    };
    if common.treat_as_char
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return None;
    }
    let offset = i64::from(crate::renderer::float_placement::signed_hwpunit(
        common.vertical_offset,
    ));
    if offset <= 0 {
        return None;
    }
    let first = para.line_segs.first()?;
    let mut prev_vpos = first.vertical_pos;
    let mut lines_bottom = 0i64;
    for seg in &para.line_segs {
        if crate::renderer::typeset::is_synthetic_line_seg(seg)
            || seg.line_height <= 0
            || seg.vertical_pos < prev_vpos
        {
            return None;
        }
        prev_vpos = seg.vertical_pos;
        lines_bottom = lines_bottom.max(
            i64::from(seg.vertical_pos) - i64::from(first.vertical_pos)
                + i64::from(seg.line_height),
        );
    }
    (offset >= lines_bottom).then(|| hwpunit_to_px(offset as i32, dpi))
}

/// 겹침을 허용한 자리차지 개체의 띠가 같은 문단에서 먼저 놓은 자리차지 표의 띠 안에 있으면,
/// 문단 위끝에서 개체 위끝까지의 거리(px)를 돌려준다.
///
/// 겹침 허용 개체는 앞 개체를 피해 내려가지 않는다. 띠도 표가 이미 차지한 높이 안이므로 본문을
/// 더 밀지 않는다. 표가 이 쪽에 통째로 놓였을 때만 같은 문단 위끝을 기준으로 견줄 수 있다.
pub(super) fn overlapped_by_placed_table_top_px(
    ctrl: &Control,
    para_idx: usize,
    para: &Paragraph,
    ctrl_idx: usize,
    placed: &[crate::renderer::pagination::PageItem],
    occupied_height_px: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    use crate::renderer::float_placement::{is_para_topbottom_float, signed_hwpunit};
    use crate::renderer::pagination::PageItem;
    let common = match ctrl {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        _ => return None,
    };
    let top = i64::from(signed_hwpunit(common.vertical_offset));
    if common.treat_as_char
        || !common.allow_overlap
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || !matches!(common.vert_align, VertAlign::Top)
        || top < 0
    {
        return None;
    }
    // 캡션이 있으면 도형의 외곽보다 더 아래까지 본문 공간을 차지할 수 있다.
    let outer_height = i64::from(common.height) + i64::from(common.margin.bottom);
    let occupied_height = i64::from(crate::renderer::px_to_hwpunit(occupied_height_px, dpi));
    let bottom = top + i64::from(common.margin.top) + outer_height.max(occupied_height);
    para.controls
        .iter()
        .enumerate()
        .take(ctrl_idx)
        .any(|(index, control)| {
            let Control::Table(table) = control else {
                return false;
            };
            let table_top = i64::from(signed_hwpunit(table.common.vertical_offset));
            is_para_topbottom_float(&table.common)
                && matches!(table.common.vert_align, VertAlign::Top)
                && (table_top..=table_top + i64::from(table.common.height)).contains(&top)
                && bottom <= table_top + i64::from(table.common.height)
                && placed.iter().any(|item| {
                    matches!(item, PageItem::Table { para_index, control_index }
                        if *para_index == para_idx && *control_index == index)
                })
        })
        .then(|| hwpunit_to_px(top as i32, dpi))
}

/// [#8491] 자기 줄들 아래 개체의 배치: 원점은 문단 위끝 + 오프셋, 흐름은 현재 위치에서 더 소비하지 않는다.
pub(super) fn below_own_lines_frame(
    para_top: f64,
    shape_top: f64,
    flow_bottom: f64,
) -> crate::renderer::float_placement::ParagraphFloatPlacement {
    use crate::renderer::float_placement::{ParagraphFloatFlow, ParagraphFloatPlacement};
    ParagraphFloatPlacement {
        flow: ParagraphFloatFlow::NextLine,
        anchor_y: para_top,
        stored_host_origin: None,
        stored_successor_line_origin: None,
        table_left: None,
        table_top: shape_top,
        occupied_bottom: flow_bottom,
    }
}

/// 저장 되감김으로 두 쪽에 나뉜 문단에서 문단 기준 자리차지 그림의 소유 쪽.
pub(in crate::renderer::typeset) enum SplitHostPicture {
    /// 문단이 시작한 쪽에 놓인다. 뒤 줄은 그림에 밀려 다음 쪽으로 갔다.
    OpeningPage,
    /// 이어진 쪽에 놓인다. 값은 그 쪽 맨 위에서 잰 그림의 기준 자리(HWPUNIT)다.
    ContinuedPage(i32),
}

/// 앵커가 첫 줄이거나 이어진 줄인 자리차지 그림이 나뉜 문단의 어느 쪽에 놓였는지 저장 줄로 가린다.
///
/// 한/글 2020 Print(문서 #608). 13쪽 끝 문단: 그림 상자 32584 + 1670 + 30941 = 65195 가 본문
/// 65197 안에 들고, 첫 줄 바로 아래에 들어갈 둘째 줄이 vpos 0 으로 되감겼다 — 그림이 줄을
/// 밀었으므로 그림은 13쪽에 있다. 8쪽 끝 문단: 그림 상자는 본문을 넘고, 뒤 문단의 첫 줄 22175 가
/// 이어진 끝 줄 2000 + 2977 + 17198 과 같다 — 그림은 9쪽 끝 줄을 기준으로 놓인다. 앵커 글자가
/// 이어진 줄에 있어도(같은 문단) 기준은 같다.
pub(in crate::renderer::typeset) fn stored_split_host_picture(
    para: &Paragraph,
    ctrl_idx: usize,
    next: Option<&Paragraph>,
    body_height: i32,
) -> Option<SplitHostPicture> {
    use crate::model::paragraph::LineSeg;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let Some(Control::Picture(picture)) = para.controls.get(ctrl_idx) else {
        return None;
    };
    let common = &picture.common;
    let offset = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    // 줄 폭을 다 채운 어울림 그림도 옆에 글이 없으므로 자리차지와 같다(9쪽 47056 = 줄 폭).
    let takes_whole_rows = common.text_wrap == TextWrap::TopAndBottom
        || (common.text_wrap == TextWrap::Square
            && para
                .line_segs
                .iter()
                .map(|line| line.segment_width)
                .max()
                .is_some_and(|row| {
                    row > 0 && i32::try_from(common.width).is_ok_and(|width| width >= row)
                }));
    if common.treat_as_char
        || !common.flow_with_text
        || !takes_whole_rows
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || picture.caption.is_some()
        || offset < 0
        || para.controls.len() != 1
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let mut resets = (1..para.line_segs.len())
        .filter(|&line| para.line_segs[line].vertical_pos < para.line_segs[line - 1].vertical_pos);
    let reset = resets.next()?;
    if resets.next().is_some() || para.line_segs[reset].vertical_pos != 0 {
        return None;
    }
    let owner_line = crate::renderer::layout::control_line_seg_index(para, ctrl_idx)?;
    if owner_line != 0 && owner_line < reset {
        return None;
    }
    let height = crate::renderer::layout::picture_flow_frame_size_hu(picture)
        .1
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let top = para.line_segs[0].vertical_pos.checked_add(offset)?;
    let bottom = top.checked_add(height)?;
    if owner_line == 0 && bottom <= body_height {
        let last = &para.line_segs[reset - 1];
        let next_top = last
            .vertical_pos
            .checked_add(last.line_height)?
            .checked_add(last.line_spacing)?;
        let next_bottom = next_top.checked_add(para.line_segs[reset].line_height)?;
        // 그림이 없었으면 되감긴 줄도 이 쪽에 들어갔고, 그 자리를 그림이 차지했다.
        return (next_bottom <= body_height && top < next_bottom && next_top < bottom)
            .then_some(SplitHostPicture::OpeningPage);
    }
    let anchor = para.line_segs.last()?.vertical_pos;
    let next = next.filter(|next| !next.stored_text_partition_is_dirty())?;
    (next.line_segs.first()?.vertical_pos == anchor.checked_add(offset)?.checked_add(height)?)
        .then_some(SplitHostPicture::ContinuedPage(anchor))
}
