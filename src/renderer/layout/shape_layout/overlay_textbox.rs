//! 흐름을 밀지 않는 글상자의 현재 글줄과 두 안 여백이 소유하는 최소 상자.

use crate::model::shape::{ShapeObject, SizeCriterion, TextWrap, VertAlign, VertRelTo};
use crate::model::table::VerticalAlign;
use crate::renderer::composer::{
    compose_paragraph_in_context, paragraph_flow_end, recalculate_section_vpos, reflow_line_segs,
    ParagraphBox,
};
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::{hwpunit_to_px, px_to_hwpunit};

pub(super) struct PreparedTextBox {
    pub(super) shape: ShapeObject,
    pub(super) height: f64,
}

/// 열린 문서에서 복원한 글줄이 차지하는 본체 높이. 원래 줄바꿈을 유지하며
/// 글줄 끝과 아래 안 여백까지 사각형 테두리와 인쇄 클립을 함께 늘린다.
pub(super) fn refreshed_line_box_height(shape: &ShapeObject, dpi: f64) -> Option<f64> {
    if shape.common().size_protect {
        return None;
    }
    refreshed_line_box_content_height(shape, dpi)
}

fn refreshed_line_box_content_height(shape: &ShapeObject, dpi: f64) -> Option<f64> {
    let text_box = shape.drawing()?.text_box.as_ref()?;
    text_box.font_line_heights_refreshed.then_some(())?;
    line_box_content_height_hu(shape).map(|height| hwpunit_to_px(height, dpi))
}

/// 재저장된 글상자는 CTRL_HEADER에 이전 크기를 남길 수 있다. 저장한
/// 글줄과 안 여백이 현재 요소 높이에 들어가고 종축 배율도 그 높이를
/// 가리키면 테두리와 클립에 현재 높이를 사용한다. 글줄은 이미 저장된 좌표를 쓴다.
///
/// [#9422] 한/글이 저장한 HWPX 는 바뀌지 않은 축의 현재 크기를 `curSz width="0"` 으로
/// 적는다. 파서가 그 축을 원래 폭으로 채우므로(#2017 `current_width_was_zero` 는 재직렬화용
/// 표지) 폭이 그대로라는 사실은 위 원래·현재·선언 폭 비교가 이미 판정한다. 높이는 저장된
/// 현재 높이만 증언이 되므로 `current_height_was_zero` 는 계속 거절한다.
pub(super) fn saved_line_box_height(shape: &ShapeObject, dpi: f64) -> Option<f64> {
    let common = shape.common();
    let attr = shape.shape_attr();
    if common.size_protect
        || common.width_criterion != SizeCriterion::Absolute
        || common.width == 0
        || common.height == 0
        || attr.group_level != 0
        || attr.rotation_angle != 0
        || attr.horz_flip
        || attr.vert_flip
        || attr.original_width != common.width
        || attr.current_width != common.width
        || attr.original_height != common.height
        || attr.current_height <= common.height
        || attr.current_height_was_zero
        || attr.render_sx != 1.0
        || attr.render_tx != 0.0
        || attr.render_ty != 0.0
        || !attr.has_saved_affine_geometry()
    {
        return None;
    }
    let height = line_box_content_height_hu(shape)?;
    let current = i32::try_from(attr.current_height).ok()?;
    let matrix_height = attr.render_sy * f64::from(attr.original_height);
    (height == current && (matrix_height - f64::from(current)).abs() <= 0.5)
        .then(|| hwpunit_to_px(current, dpi))
}

/// 여러 문단 글상자의 저장 글줄 끝과 위·아래 안 여백이 저장된 현재 높이와 같고 그 높이가
/// 선언 프레임보다 크면, 한/글은 상자를 현재 높이로 그린다. 저장 글줄이 그 높이를
/// 소유한다는 증언이 있을 때만 쓰며, 글줄이 프레임 안에 들어가면 현재 높이가 더 커도
/// 프레임을 유지한다(편람 HWPX 8쪽: 프레임 3908HU = 글줄 2208 + 안 여백 1700, 현재 5265HU).
/// 한 문단 상자는 `saved_line_box_height`(#9415)가 맡는다.
/// 현재 높이는 `초기 높이 × 세로 배율` 을 정수로 저장한 값이라 1HU 반올림 차이를 허용한다
/// (울산교육 행정서비스헌장 1쪽: 글줄 끝 63289 + 안 여백 566 = 63855, 현재 63854).
pub(super) fn saved_paragraphs_box_height(shape: &ShapeObject, dpi: f64) -> Option<f64> {
    let ShapeObject::Rectangle(rect) = shape else {
        return None;
    };
    let common = shape.common();
    let text_box = rect.drawing.text_box.as_ref()?;
    let attr = &rect.drawing.shape_attr;
    if common.treat_as_char
        || common.size_protect
        || common.height_criterion != SizeCriterion::Absolute
        || common.height == 0
        || text_box.paragraphs.len() < 2
        || attr.group_level != 0
        || attr.rotation_angle != 0
        || attr.horz_flip
        || attr.vert_flip
        || attr.render_b != 0.0
        || attr.render_c != 0.0
        || attr.current_height_was_zero
        || text_box.vertical_align != VerticalAlign::Top
        || text_box.list_attr & 0x07 != 0
        || text_box.paint_clip.is_some()
        || text_box.paragraphs.iter().any(|para| {
            para.line_segs.is_empty()
                || para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
        })
    {
        return None;
    }
    let mut lines = text_box
        .paragraphs
        .iter()
        .flat_map(|para| para.line_segs.iter());
    let first = lines.next()?;
    if first.vertical_pos != 0 {
        return None;
    }
    let mut previous = first.vertical_pos;
    let mut content_end = first.vertical_pos.saturating_add(first.line_height);
    for line in lines {
        if line.vertical_pos <= previous {
            return None;
        }
        previous = line.vertical_pos;
        content_end = content_end.max(line.vertical_pos.saturating_add(line.line_height));
    }
    let content = content_end
        .checked_add(i32::from(text_box.margin_top) + i32::from(text_box.margin_bottom))?;
    let current = i32::try_from(attr.signed_current_height_hu().unsigned_abs()).ok()?;
    (current > common.height as i32 && (content - current).abs() <= 1)
        .then(|| hwpunit_to_px(current, dpi))
}

fn line_box_content_height_hu(shape: &ShapeObject) -> Option<i32> {
    let ShapeObject::Rectangle(rect) = shape else {
        return None;
    };
    let common = shape.common();
    let text_box = rect.drawing.text_box.as_ref()?;
    let attr = &rect.drawing.shape_attr;
    let [paragraph] = text_box.paragraphs.as_slice() else {
        return None;
    };
    if common.treat_as_char
        || common.height_criterion != SizeCriterion::Absolute
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.text_wrap != TextWrap::InFrontOfText
        || attr.render_b != 0.0
        || attr.render_c != 0.0
        || text_box.vertical_align != VerticalAlign::Top
        || text_box.list_attr & 0x07 != 0
        || text_box.paint_clip.is_some()
        || !paragraph.controls.is_empty()
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
    {
        return None;
    }
    if paragraph.line_segs.first()?.vertical_pos != 0
        || paragraph
            .line_segs
            .windows(2)
            .any(|lines| lines[1].vertical_pos <= lines[0].vertical_pos)
    {
        return None;
    }
    let content_end = paragraph
        .line_segs
        .iter()
        .map(|line| line.vertical_pos.saturating_add(line.line_height))
        .max()?;
    content_end.checked_add(i32::from(text_box.margin_top) + i32::from(text_box.margin_bottom))
}

/// 내용이 선언 상자를 넘으면 현재 문단 프레임으로 높이와 그릴 글줄을 함께 만든다.
/// 원본 도형·저장 줄은 변경하지 않는다. 자리차지·인라인·변환된 상자는 각 흐름과
/// 아핀 프레임의 소유를 유지하며, 이 경로는 흐름 없는 가로 글상자만 담당한다.
pub(super) fn prepare(
    shape: &ShapeObject,
    width: f64,
    height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<PreparedTextBox> {
    let common = shape.common();
    let text_box = shape.drawing()?.text_box.as_ref()?;
    if common.treat_as_char
        || !matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
        || text_box.list_attr & 0x07 != 0
        || text_box.paint_clip.is_some()
        || text_box
            .paragraphs
            .iter()
            .any(|para| !para.controls.is_empty())
    {
        return None;
    }
    let horizontal_margin = i32::from(text_box.margin_left) + i32::from(text_box.margin_right);
    let vertical_margin = i32::from(text_box.margin_top) + i32::from(text_box.margin_bottom);
    let inner_width = width - hwpunit_to_px(horizontal_margin, dpi);
    if !inner_width.is_finite() || inner_width <= 0.0 || !height.is_finite() {
        return None;
    }
    if let Some(required) = refreshed_line_box_content_height(shape, dpi) {
        if required <= height {
            return None;
        }
        let mut prepared = shape.clone();
        let paragraph = &mut prepared.drawing_mut()?.text_box.as_mut()?.paragraphs[0];
        super::textbox_reflow::refold_preserving_row_geometry(paragraph, inner_width, styles, dpi);
        return Some(PreparedTextBox {
            shape: prepared,
            height: if common.size_protect {
                height
            } else {
                required
            },
        });
    }
    if common.size_protect {
        return None;
    }
    // 온전한 저장 글줄이 현재 글자 높이·안 여백과 함께 들어가면 높이
    // 확장의 이유가 없다. 가로 재조판의 추정 폭으로 새 줄을 만든 뒤 그
    // 높이를 원본 넘침이라고 판정하면 PDF의 위치 지정 낱말까지 분해된다.
    let origin = super::textbox_vpos_origin_hu(common, false).filter(|origin| {
        text_box
            .paragraphs
            .iter()
            .find_map(|para| para.line_segs.first())
            .is_some_and(|line| line.vertical_pos >= *origin)
    });
    let stored_content_fits = text_box.paragraphs.iter().all(|para| {
        if para.line_segs.is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
        {
            return false;
        }
        let composed = compose_paragraph_in_context(para, styles);
        composed.lines.len() == para.line_segs.len()
            && composed
                .lines
                .iter()
                .zip(&para.line_segs)
                .all(|(line, source)| {
                    let font_height = line
                        .runs
                        .iter()
                        .filter_map(|run| styles.char_styles.get(run.char_style_id as usize))
                        .map(|style| px_to_hwpunit(style.font_size, dpi))
                        .max()
                        .unwrap_or(0);
                    source.line_height > 0
                        && super::normalize_textbox_vpos_hu(source.vertical_pos, origin)
                            .saturating_add(source.line_height.max(font_height))
                            .saturating_add(vertical_margin)
                            <= px_to_hwpunit(height, dpi)
                })
    });
    if stored_content_fits {
        return None;
    }
    let mut paragraphs = text_box.paragraphs.clone();
    for index in 0..paragraphs.len() {
        let old_end = paragraph_flow_end(&paragraphs[index]);
        let style = styles
            .para_styles
            .get(paragraphs[index].para_shape_id as usize);
        let frame = ParagraphBox::content_for_style(inner_width, style, dpi);
        if !frame.is_usable() {
            return None;
        }
        reflow_line_segs(&mut paragraphs[index], frame, styles, dpi);
        if paragraph_flow_end(&paragraphs[index]) != old_end {
            recalculate_section_vpos(&mut paragraphs, index, None, old_end, styles, dpi, false);
        }
    }
    // 마지막 글줄 뒤의 줄간격은 상자 내용이 아니다. 앞선 줄간격·문단 간격은
    // 공통 재조판의 vpos에 이미 포함되어 있다. 빈 글줄도 발행된 상자로 센다.
    // 저장 줄이 쪽 좌표를 소유하면 paint와 같은 원점을 뺀다. 쪽에서 잰
    // 오프셋을 상자 내용 높이로 더하거나 뒤쪽 줄만 재기저화하지 않는다.
    let origin = super::textbox_vpos_origin_hu(common, false).filter(|origin| {
        paragraphs
            .iter()
            .find_map(|paragraph| paragraph.line_segs.first())
            .map(|line| line.vertical_pos >= *origin)
            .unwrap_or(false)
    });
    let content_end = paragraphs
        .iter()
        .flat_map(|para| &para.line_segs)
        .map(|line| {
            super::normalize_textbox_vpos_hu(line.vertical_pos, origin)
                .saturating_add(line.line_height)
        })
        .max()?;
    let required = content_end.checked_add(vertical_margin)?;
    if required <= px_to_hwpunit(height, dpi) {
        return None;
    }
    let mut prepared = shape.clone();
    prepared.drawing_mut()?.text_box.as_mut()?.paragraphs = paragraphs;
    Some(PreparedTextBox {
        shape: prepared,
        height: hwpunit_to_px(required, dpi),
    })
}

/// 용지 기준 글상자의 저장 줄도 용지 좌표일 때 렌더용 사본만 상자 안으로 옮긴다.
/// 첫 줄의 높이가 상자 안에 있으면 세로 오프셋만으로는 안 여백과 구분할 수 없다.
/// 세로 원점이 모호하면 두 축 모두 넘침이 확인되고 보정한 모든 줄이 상자에 들어와야 한다.
pub(super) fn localize_paper_lines(
    common: &crate::model::shape::CommonObjAttr,
    drawing: &crate::model::shape::DrawingObjAttr,
    vertical_origin: Option<i32>,
) -> Option<Vec<crate::model::paragraph::Paragraph>> {
    use crate::model::shape::{HorzAlign, HorzRelTo};
    use crate::renderer::float_placement::signed_hwpunit;
    let text_box = drawing.text_box.as_ref()?;
    if common.treat_as_char
        || common.vert_rel_to != VertRelTo::Paper
        || common.horz_rel_to != HorzRelTo::Paper
        || common.horz_align != HorzAlign::Left
        || common.width_criterion != SizeCriterion::Absolute
        || drawing.shape_attr.group_level != 0
        || drawing.shape_attr.rotation_angle != 0
        || text_box.list_attr & 0x07 != 0
        || text_box.margin_left != 0
        || text_box.margin_right != 0
    {
        return None;
    }
    let left = signed_hwpunit(common.horizontal_offset);
    let top = signed_hwpunit(common.vertical_offset);
    let width = i32::try_from(common.width).ok()?;
    let height = i32::try_from(common.height).ok()?;
    let first = text_box.paragraphs.first()?.line_segs.first()?;
    if left <= 0
        || top <= 0
        || first.vertical_pos != top
        || (vertical_origin.is_some() && first.column_start != left)
        || first.column_start.checked_add(first.segment_width)? <= width
    {
        return None;
    }
    // 기존 세로 보정이 없는 높은 글상자는 양쪽 원점과 줄 범위를 함께 확인한다.
    let localize_y = vertical_origin.is_none();
    if localize_y
        && (top >= height
            || common.vert_align != VertAlign::Top
            || common.height_criterion != SizeCriterion::Absolute
            || text_box.vertical_align != VerticalAlign::Top
            || text_box.margin_top != 0
            || text_box.margin_bottom != 0)
    {
        return None;
    }
    let mut touches_left = false;
    let mut past_bottom = false;
    for paragraph in &text_box.paragraphs {
        if paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || !paragraph.controls.is_empty()
            || paragraph.line_segs.is_empty()
        {
            return None;
        }
        for line in &paragraph.line_segs {
            if line.vertical_pos < top
                || line.column_start < left
                || line.segment_width <= 0
                || line.segment_width > width
            {
                return None;
            }
            // 첫 줄이 상자의 용지 좌표와 일치하고 세로 좌표가 상자 높이 밖이면
            // 뒤의 들여쓴 줄은 시작점과 폭이 각각 유효한지 본다. 저장 폭에는
            // 들여쓰기가 반영되지 않아 오른쪽 끝이 상자 밖일 수 있다.
            let x = line.column_start - left;
            if x >= width
                || (localize_y
                    && (line.segment_width > width - x || line.vertical_pos - top >= height))
            {
                return None;
            }
            touches_left |= line.column_start == left;
            past_bottom |= line.vertical_pos >= height;
        }
    }
    // 들여쓴 첫 줄 뒤에 왼쪽 끝을 쓰는 줄이 올 수도 있다.
    if !touches_left || (localize_y && !past_bottom) {
        return None;
    }
    let mut paragraphs = text_box.paragraphs.clone();
    for line in paragraphs.iter_mut().flat_map(|p| &mut p.line_segs) {
        line.column_start -= left;
        if localize_y {
            line.vertical_pos -= top;
        }
    }
    Some(paragraphs)
}

/// 문단마다 한 줄인 용지 좌표 글상자는 저장 폭이 해당 줄의 옛 잉크
/// 폭이다. 대체 글꼴이 더 넓으면 상자 오른쪽 경계까지 먼저 소비한다.
/// 새 줄은 저장 줄 높이만큼만 다음 문단의 원점을 민다.
pub(super) fn fit_paper_text(
    paragraphs: &mut [crate::model::paragraph::Paragraph],
    styles: &ResolvedStyleSet,
    width: i32,
    dpi: f64,
) -> i32 {
    use crate::renderer::layout::estimate_text_width_exact;
    if paragraphs
        .iter()
        .any(|p| p.line_segs.len() != 1 || p.text.contains(['\r', '\n', '\t']))
    {
        return 0;
    }
    let mut shift = 0i32;
    for p in paragraphs {
        let seg = &mut p.line_segs[0];
        seg.vertical_pos = seg.vertical_pos.saturating_add(shift);
        if seg.text_start != 0
            || seg.line_spacing != 0
            || seg.baseline_distance != seg.text_height
            || seg.text_height != seg.line_height
            || seg.line_height <= 0
            || seg.column_start < 0
            || seg.column_start >= width
            || !(p.text.contains("---") || p.text.contains('\u{a0}'))
            || !styles
                .para_styles
                .get(p.para_shape_id as usize)
                .is_some_and(|s| {
                    s.alignment == crate::model::style::Alignment::Left && s.indent == 0.0
                })
        {
            continue;
        }
        let available = width - seg.column_start;
        let limit = hwpunit_to_px(available, dpi);
        let comp = compose_paragraph_in_context(p, styles);
        let [line] = comp.lines.as_slice() else {
            continue;
        };
        if !line.runs.iter().any(|run| {
            let style = run.text_style(styles);
            style.metric_font_family.as_deref() == Some("Haansoft Batang")
                && (run.text.contains("---") || run.text.contains('\u{a0}'))
        }) {
            continue;
        }
        // 대시 리더를 줄 나눔용 폭으로 압축하면 자연 폭이 넘친 사실을
        // 잃는다. 글꼴의 단일 하이픈 전진으로 같은 문자의 반복을 잰다.
        let mut advances = Vec::new();
        for run in &line.runs {
            let style = run.text_style(styles);
            let hyphen = estimate_text_width_exact("-", &style);
            let pos = crate::renderer::layout::compute_char_positions(&run.text, &style);
            for (c, w) in run.text.chars().zip(pos.windows(2)) {
                advances.push((c, if c == '-' { hyphen } else { w[1] - w[0] }));
            }
        }
        if !advances.iter().map(|a| a.0).eq(p.text.chars()) {
            continue;
        }
        let mut x = 0.0;
        let overflow = advances.iter().position(|(_, w)| {
            x += w;
            x > limit
        });
        let seg = &mut p.line_segs[0];
        let Some(mut at) = overflow else {
            if x > hwpunit_to_px(seg.segment_width, dpi) {
                seg.segment_width = available;
            }
            continue;
        };
        // 번호와 본문 사이의 묶음 빈칸은 영문 글꼴의 공백보다 넓을 수
        // 있다. 이 빈칸 안에서 마지막 리더만 넘치면 줄 맞춤에 맡긴다.
        // 빈칸이 없는 연속 대시는 이 여유를 사용할 수 없다.
        if at + 1 == advances.len()
            && p.text.ends_with("---")
            && advances
                .iter()
                .any(|&(c, w)| c == '\u{a0}' && x - limit < w)
        {
            seg.segment_width = available;
            continue;
        }
        // 온전한 대시 묶음이 다음 줄에 들어가면 묶음 앞에서 끊는다.
        // 묶음 자체가 한 줄보다 길 때만 문자 경계에서 나눈다.
        if advances[at].0 == '-' {
            let start = advances[..at]
                .iter()
                .rposition(|(c, _)| *c != '-')
                .map_or(0, |i| i + 1);
            if start > 0 && advances[start..].iter().map(|a| a.1).sum::<f64>() <= limit {
                at = start;
            }
        }
        if at == 0 || advances[at..].iter().map(|a| a.1).sum::<f64>() > limit {
            continue;
        }
        let Some(&offset) = p.char_offsets.get(at) else {
            continue;
        };
        seg.segment_width = available;
        let mut tail = seg.clone();
        tail.text_start = offset;
        tail.vertical_pos = seg.vertical_pos.saturating_add(seg.line_height);
        shift = shift.saturating_add(seg.line_height);
        p.line_segs.push(tail);
    }
    shift
}

/// 용지 좌표로 확인한 글상자의 렌더용 줄에만 적용한다. #10833 인쇄본에서
/// 기준선이 줄 맨 아래인 한 줄 문단은 글꼴보다 큰 저장 상자에 맞춰 글자를
/// 내리지 않는다. #5825의 하강부 복원은 유지하되 글자의 어센트를 사용한다.
pub(super) fn restore_paper_baselines(
    common: &crate::model::shape::CommonObjAttr,
    drawing: &crate::model::shape::DrawingObjAttr,
    composed: &mut [crate::renderer::composer::ComposedParagraph],
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let Some(text_box) = drawing.text_box.as_ref() else {
        return;
    };
    let attr = &drawing.shape_attr;
    // 가로 여백과 회전·묶음은 localize_paper_lines에서 이미 제외했다.
    if common.text_wrap != TextWrap::Through
        || common.vert_align != VertAlign::Top
        || common.height_criterion != SizeCriterion::Absolute
        || text_box.vertical_align != VerticalAlign::Top
        || text_box.margin_top != 0
        || text_box.margin_bottom != 0
        || text_box.paint_clip.is_some()
        || attr.horz_flip
        || attr.vert_flip
        || attr.has_saved_affine_geometry()
        || attr.original_width != attr.current_width
        || attr.original_height != attr.current_height
        || styles.word_compat_target
    {
        return;
    }
    for (para, layout) in text_box.paragraphs.iter().zip(composed) {
        let [stored] = para.line_segs.as_slice() else {
            continue;
        };
        if layout.lines.len() > 1 && !para.text.contains("---") && !para.text.contains('\u{a0}') {
            continue;
        }
        for line in &mut layout.lines {
            let Some(style) = styles.para_styles.get(para.para_shape_id as usize) else {
                continue;
            };
            if style.vertical_alignment != 0
                || crate::renderer::composer::line_metrics_regenerated(para, 0)
                || stored.baseline_distance != stored.text_height
                || stored.text_height != stored.line_height
                || line.baseline_distance != stored.baseline_distance
                || line.line_height != stored.line_height
                || para.text.trim().is_empty()
            {
                continue;
            }
            let font = crate::renderer::composed_line_max_font_size(line, para, styles);
            if font > 0.0 {
                let metrics = crate::renderer::composer::frame_metrics_for_line(
                    font,
                    font,
                    style.line_spacing_type,
                    style.line_spacing,
                    dpi,
                );
                if metrics.text_height < stored.text_height {
                    line.baseline_distance = metrics.baseline_distance;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::localize_paper_lines;
    use crate::model::paragraph::{LineSeg, Paragraph};
    use crate::model::shape::{CommonObjAttr, DrawingObjAttr, SizeCriterion, TextBox};

    #[test]
    fn paper_baselines_keep_normal_and_transformed_rows_unchanged() {
        use crate::model::paragraph::CharShapeRef;
        use crate::model::shape::TextWrap;
        use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedStyleSet};

        let common = CommonObjAttr {
            text_wrap: TextWrap::Through,
            ..Default::default()
        };
        let mut styles = ResolvedStyleSet::default();
        styles.para_styles.push(Default::default());
        styles.char_styles.push(ResolvedCharStyle {
            font_family: "Arial".into(),
            font_families: vec!["Arial".into(); 7],
            font_size: 16.0,
            ..Default::default()
        });
        let mut drawing = DrawingObjAttr {
            text_box: Some(TextBox {
                paragraphs: vec![Paragraph {
                    char_count: 2,
                    text: "가".into(),
                    char_offsets: vec![0],
                    char_shapes: vec![CharShapeRef {
                        start_pos: 0,
                        char_shape_id: 0,
                    }],
                    line_segs: vec![LineSeg {
                        line_height: 1500,
                        text_height: 1500,
                        baseline_distance: 1500,
                        segment_width: 3000,
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };
        let baseline = |drawing: &DrawingObjAttr| {
            let source = &drawing.text_box.as_ref().unwrap().paragraphs[0];
            let mut layout = [super::compose_paragraph_in_context(source, &styles)];
            super::restore_paper_baselines(&common, drawing, &mut layout, &styles, 96.0);
            assert_eq!(layout[0].lines[0].line_height, 1500);
            layout[0].lines[0].baseline_distance
        };
        // 16px는 96dpi에서 1200HU다. 원본 상자와 줄 높이는 유지한다.
        assert_eq!(baseline(&drawing), 1020);
        assert_eq!(
            drawing.text_box.as_ref().unwrap().paragraphs[0].line_segs[0].baseline_distance,
            1500
        );
        drawing.shape_attr.vert_flip = true;
        assert_eq!(baseline(&drawing), 1500);
        drawing.shape_attr.vert_flip = false;
        drawing.shape_attr.raw_rendering.push(1);
        drawing.shape_attr.render_sy = 2.0;
        assert_eq!(baseline(&drawing), 1500);
        drawing.shape_attr.render_sy = 1.0;
        drawing.text_box.as_mut().unwrap().margin_top = 100;
        assert_eq!(baseline(&drawing), 1500);
        drawing.text_box.as_mut().unwrap().margin_top = 0;
        drawing.text_box.as_mut().unwrap().paragraphs[0].line_segs[0].baseline_distance = 1100;
        assert_eq!(baseline(&drawing), 1100);
    }

    #[test]
    fn paper_lines_keep_indent_without_rebasing_local_or_mixed_coordinates() {
        let common = CommonObjAttr {
            horizontal_offset: 2000,
            vertical_offset: 4000,
            width: 3000,
            width_criterion: SizeCriterion::Absolute,
            ..Default::default()
        };
        let line = |column_start, vertical_pos, segment_width| LineSeg {
            column_start,
            vertical_pos,
            segment_width,
            ..Default::default()
        };
        let mut drawing = DrawingObjAttr {
            text_box: Some(TextBox {
                paragraphs: vec![Paragraph {
                    line_segs: vec![line(2000, 4000, 2000), line(2400, 4600, 1500)],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };
        let local = localize_paper_lines(&common, &drawing, Some(4000)).unwrap();
        assert_eq!(local[0].line_segs[0].column_start, 0);
        assert_eq!(local[0].line_segs[1].column_start, 400);
        assert_eq!(local[0].line_segs[1].vertical_pos, 4600);
        assert!(localize_paper_lines(&common, &drawing, None).is_none());
        let original = &mut drawing.text_box.as_mut().unwrap().paragraphs[0].line_segs;
        assert_eq!(original[0].column_start, 2000);
        original[1].column_start = 400;
        assert!(localize_paper_lines(&common, &drawing, Some(4000)).is_none());
        drawing.text_box.as_mut().unwrap().paragraphs[0].line_segs = vec![line(2000, 4000, 1000)];
        assert!(localize_paper_lines(&common, &drawing, Some(4000)).is_none());
    }

    #[test]
    fn anchored_paper_lines_allow_an_indented_segment_to_overhang() {
        let common = CommonObjAttr {
            horizontal_offset: 2000,
            vertical_offset: 4000,
            width: 3000,
            height: 1000,
            ..Default::default()
        };
        let drawing = |start, width| DrawingObjAttr {
            text_box: Some(TextBox {
                paragraphs: vec![Paragraph {
                    line_segs: vec![
                        LineSeg {
                            column_start: 2000,
                            vertical_pos: 4000,
                            segment_width: 2000,
                            ..Default::default()
                        },
                        LineSeg {
                            column_start: start,
                            vertical_pos: 4600,
                            segment_width: width,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };
        let source = drawing(2400, 2700);
        let localized = localize_paper_lines(&common, &source, Some(4000)).unwrap();
        let row = &localized[0].line_segs[1];
        assert_eq!((row.column_start, row.segment_width), (400, 2700));
        for invalid in [drawing(5000, 300), drawing(2400, 3001)] {
            assert!(localize_paper_lines(&common, &invalid, Some(4000)).is_none());
        }
    }

    #[test]
    fn tall_paper_box_requires_evidence_on_both_axes_and_keeps_indent() {
        let common = CommonObjAttr {
            horizontal_offset: 2000,
            vertical_offset: 1200,
            width: 3000,
            height: 2000,
            ..Default::default()
        };
        let line = |column_start, vertical_pos| LineSeg {
            column_start,
            vertical_pos,
            segment_width: 2000,
            line_height: 300,
            ..Default::default()
        };
        let drawing = |second| DrawingObjAttr {
            text_box: Some(TextBox {
                paragraphs: vec![Paragraph {
                    line_segs: vec![line(2300, 1200), second],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };
        let source = drawing(line(2000, 2300));
        let localized = localize_paper_lines(&common, &source, None).unwrap();
        let rows = &localized[0].line_segs;
        assert_eq!((rows[0].column_start, rows[0].vertical_pos), (300, 0));
        assert_eq!((rows[1].column_start, rows[1].vertical_pos), (0, 1100));
        let inline = CommonObjAttr {
            treat_as_char: true,
            ..common.clone()
        };
        assert!(localize_paper_lines(&inline, &source, None).is_none());
        let saved = &source.text_box.as_ref().unwrap().paragraphs[0].line_segs;
        assert_eq!((saved[0].column_start, saved[0].vertical_pos), (2300, 1200));
        // 안 여백으로도 해석할 수 있거나 한 축만 용지 기준인 경우는 유지한다.
        for second in [
            line(2000, 1600),
            line(0, 2300),
            line(2000, 600),
            line(2000, 3300),
            line(2300, 2300),
        ] {
            assert!(localize_paper_lines(&common, &drawing(second), None).is_none());
        }
    }
}
