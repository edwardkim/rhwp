//! 분할 셀의 TAC 그림 보완 경로가 실제 문단 원점과 저장 줄의 점유 간격을 소비한다.

use super::{Paragraph, RenderNode, RenderNodeType};

/// The cut ledger supplies the same exclusion height to text and picture placement.
#[derive(Clone, Copy)]
pub(crate) struct ReflowPictureLead {
    pub(super) control: usize,
    pub(super) line: usize,
    pub(super) height: f64,
    pub(super) inset: f64,
}

impl ReflowPictureLead {
    pub(super) fn picture_top(
        self,
        cell: &RenderNode,
        section: usize,
        para: usize,
        flow_end: f64,
    ) -> f64 {
        rendered_line_origin(cell, section, para, self.line)
            .map_or(flow_end, |bottom| bottom - self.height)
            + self.inset
    }
}

/// 오른쪽 정렬된 그림만 있는 저장 줄의 오른쪽 경계를 반환한다.
pub(super) fn picture_only_saved_right_edge(
    para: &Paragraph,
    cell_inner_width: f64,
    margin_right: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::{control::Control, paragraph::LineSeg};
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if !picture.common.treat_as_char
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.segment_width <= 0
        || margin_right <= 0.0
    {
        return None;
    }
    let end = line.column_start.checked_add(line.segment_width)?;
    let edge = crate::renderer::hwpunit_to_px(end, dpi);
    let unit = crate::renderer::hwpunit_to_px(1, dpi);
    // 저장 줄 폭과 문단 여백이 같은 물리 경계를 가리킬 때만 쓴다.
    ((cell_inner_width - edge - margin_right).abs() <= unit).then_some(edge)
}

pub(super) fn rendered_picture_paragraph_origin(
    cell_node: &RenderNode,
    para: &Paragraph,
    section_index: usize,
    para_index: usize,
) -> Option<f64> {
    if crate::renderer::para_has_no_stored_line_segs(para) {
        return None;
    }
    // 빈 안내 글줄의 작은 상자는 TAC 그림이 차지하는 저장 줄 높이가 아니다.
    // 첫 저장 줄에서 문단 앞 간격을 반영한 시작점만 얻는다. 이후 그림의 줄 간격은
    // 기존 LINE_SEG 점유 슬롯을 유지한다. 첫 줄이 없는 이어받기 조각은 원점을 추측하지 않는다.
    rendered_line_origin(cell_node, section_index, para_index, 0)
}

/// 이 조각이 그린 그 줄의 위끝. 앞 줄이 앞 쪽에 남은 이어받기 조각에서는 저장 vpos 가 쪽마다 새로
/// 시작하므로 첫 줄과의 차이로 둘째 줄의 자리를 구할 수 없다.
pub(super) fn rendered_picture_line_origin(
    cell_node: &RenderNode,
    section_index: usize,
    para_index: usize,
    line_index: usize,
) -> Option<f64> {
    rendered_line_origin(cell_node, section_index, para_index, 0)
        .is_none()
        .then(|| rendered_line_origin(cell_node, section_index, para_index, line_index))
        .flatten()
}

/// 글 뒤/앞 그림의 control이 소유한 줄을 실제 조판 결과에서 찾는다.
/// 명시적 개행 뒤의 그림을 문단 첫 줄로 되돌리지 않는다. overlay는 흐름을 밀지 않는다.
pub(super) fn rendered_overlay_picture_origin(
    cell_node: &RenderNode,
    para: &Paragraph,
    control_index: usize,
    section_index: usize,
    para_index: usize,
    paragraph_anchor_y: f64,
) -> Option<f64> {
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let Control::Picture(picture) = para.controls.get(control_index)? else {
        return None;
    };
    if picture.common.treat_as_char
        || picture.common.vert_rel_to != VertRelTo::Para
        || !matches!(
            picture.common.vert_align,
            VertAlign::Top | VertAlign::Inside
        )
        || !matches!(
            picture.common.text_wrap,
            TextWrap::BehindText | TextWrap::InFrontOfText
        )
        || para.stored_text_partition_is_dirty()
    {
        return None;
    }
    let owner =
        *crate::renderer::float_placement::stored_control_line_indices(para)?.get(control_index)?;
    // 그림의 PARA 기준 원점은 문단 앵커다. 첫 줄의 셀 내 위치까지 더하면
    // 문단 상단과 첫 글줄 사이 여백을 그림에 중복 적용한다. 소유 줄의
    // 첫 줄 대비 이동량만 기존 문단 앵커에 반영한다.
    let first = rendered_line_origin(cell_node, section_index, para_index, 0)?;
    let owned = rendered_line_origin(cell_node, section_index, para_index, owner)?;
    Some(paragraph_anchor_y + owned - first)
}

fn rendered_line_origin(
    cell_node: &RenderNode,
    section_index: usize,
    para_index: usize,
    line_index: usize,
) -> Option<f64> {
    let line_index = u32::try_from(line_index).ok()?;
    cell_node.children.iter().find_map(|node| {
        let RenderNodeType::TextLine(line) = &node.node_type else {
            return None;
        };
        (line.section_index == Some(section_index)
            && line.para_index == Some(para_index)
            && line.line_index == Some(line_index))
        .then_some(node.bbox.y)
    })
}

/// 저장 줄이 그림과 위아래 바깥 여백을 함께 담으면 그 여백(HWPUNIT)을 돌려준다.
///
/// 한/글은 여백을 포함한 상자를 줄에 앉히고 그림을 위 여백 안쪽에 그린다(#6603의 본문
/// 규칙과 같다). 줄 상자가 여백을 담지 않으면 저장 조판이 여백을 세지 않은 것이다.
pub(super) fn stored_line_picture_margins(
    para: &Paragraph,
    line_index: usize,
    picture: &crate::model::image::Picture,
) -> Option<(i32, i32)> {
    use crate::model::paragraph::LineSeg;
    let line = para.line_segs.get(line_index)?;
    let (top, bottom) = (
        i32::from(picture.common.margin.top),
        i32::from(picture.common.margin.bottom),
    );
    let outer = i64::from(picture.common.height) + i64::from(top) + i64::from(bottom);
    (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && picture.caption.is_none()
        && (top != 0 || bottom != 0)
        && outer <= i64::from(line.text_height))
    .then_some((top, bottom))
}

/// 글자처럼 취급한 그림이 저장 줄의 위끝에서 내려앉는 거리(px).
///
/// 한/글은 줄보다 낮은 그림을 줄의 기준선 비율에 맞춰 앉힌다. 줄을 채운 그림은 위끝에서
/// 시작한다. 통째로 놓인 표와 쪽을 넘긴 표의 칸이 같은 값을 쓴다(문서 #28 4쪽).
pub(super) fn stored_line_picture_drop(
    para: &Paragraph,
    line_index: usize,
    picture: &crate::model::image::Picture,
    drawn_height: f64,
    dpi: f64,
) -> f64 {
    use crate::model::paragraph::LineSeg;
    use crate::renderer::hwpunit_to_px;
    let Some(line) = para.line_segs.get(line_index) else {
        return 0.0;
    };
    let stored_margins = stored_line_picture_margins(para, line_index, picture);
    let seated = stored_margins.is_some()
        || (picture.common.margin.top == 0 && picture.common.margin.bottom == 0);
    let outer = stored_margins.map_or(0.0, |(top, bottom)| {
        hwpunit_to_px(top, dpi) + hwpunit_to_px(bottom, dpi)
    });
    if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || picture.caption.is_some()
        || !seated
        || line.text_height <= 0
        || line.baseline_distance <= 0
        || line.baseline_distance > line.text_height
    {
        return 0.0;
    }
    let text_height = hwpunit_to_px(line.text_height, dpi);
    let declared = hwpunit_to_px(picture.common.height as i32, dpi);
    if (text_height - (declared + outer)).abs() <= 4.0 {
        return 0.0;
    }
    hwpunit_to_px(line.baseline_distance, dpi)
        * (1.0 - (drawn_height + outer) / text_height).max(0.0)
}

/// 글자 없는 문단의 글자처럼 취급한 그림을 저장 줄이 모두 닫는가.
///
/// 그림마다 바깥 상자(그림 + 위아래 여백)와 높이가 같은 저장 줄이 있어야 한다. 캡션은 줄이 세지
/// 않을 수 있어 제외한다.
pub(super) fn stored_lines_close_inline_pictures(para: &Paragraph) -> bool {
    use crate::model::control::Control;
    para.text.trim().is_empty()
        && para.controls.iter().all(|control| match control {
            Control::Picture(picture) => {
                let outer = i64::from(picture.common.height)
                    + i64::from(picture.common.margin.top)
                    + i64::from(picture.common.margin.bottom);
                picture.common.treat_as_char
                    && picture.caption.is_none()
                    && para
                        .line_segs
                        .iter()
                        .any(|line| i64::from(line.line_height) == outer)
            }
            other => crate::renderer::cell_control_is_text_metadata(other),
        })
}
