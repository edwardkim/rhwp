//! 저장 줄이 없는 인라인 호스트를 측정·배치의 같은 프레임에 연결한다.

use super::{line_breaking, Control, Paragraph};
use crate::model::paragraph::LineSeg;
use crate::renderer::layout_frame::ParagraphBox;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// #10790. 도형 뒤 첫 글자와 개체를 한 토큰으로 저장한 행만 다시 확인한다.
/// 실제 슬롯을 채워도 첫 글자가 같은 줄에 들어가면 저장 줄을 보존한다.
pub(crate) fn reflow_overfull_leading_inline_shape(
    para: &mut Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    let [Control::Shape(shape)] = para.controls.as_slice() else {
        return false;
    };
    let Some(index) = super::control_slot_line_index(para, 0) else {
        return false;
    };
    let [first, second, ..] = &para.line_segs[index..] else {
        return false;
    };
    let extent = paragraph_box.effective();
    if !shape.common().treat_as_char
        || super::shape_caption_for_layout(shape).is_some()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || first.vertical_pos < 0
        || first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !paragraph_box.origin_is_derivable()
        || first.column_start != extent.start
        || first.segment_width != extent.end - extent.start
    {
        return false;
    }
    let offset = para.control_text_positions()[0];
    let Some(&text_start) = para.char_offsets.get(offset) else {
        return false;
    };
    if first.text_start != para.control_utf16_positions()[0]
        || para.char_offsets.get(offset + 1) != Some(&second.text_start)
    {
        return false;
    }
    let mut input = para.clone();
    input.line_segs.clear();
    let mut frame = paragraph_box.frame(para.line_segs[0].vertical_pos);
    let Some(rows) = line_breaking::layout_paragraph_in_frame(&input, &mut frame, styles, dpi)
    else {
        return false;
    };
    let Some(next) = rows.get(index + 1) else {
        return false;
    };
    if next.text_start != text_start
        || rows[..=index]
            .iter()
            .zip(&para.line_segs)
            .any(|(new, old)| new.text_start != old.text_start)
    {
        return false;
    }
    para.replace_line_segs_with_space_metrics(rows, frame.project_space_metrics());
    true
}

/// Recheck the horizontal fit of a stored single line ending in an inline shape.
/// Use the same frame that lays out the uncached inline slot. Other shapes and
/// multi-line, narrowed, or synthetic rows keep their established frame owners.
pub(crate) fn reflow_overfull_terminal_inline_shape(
    para: &mut Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    let [stored] = para.line_segs.as_slice() else {
        return false;
    };
    let [Control::Shape(shape)] = para.controls.as_slice() else {
        return false;
    };
    let extent = paragraph_box.effective();
    if !shape.common().treat_as_char
        || super::shape_caption_for_layout(shape).is_some()
        || para.text.trim().is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || stored.text_start != 0
        || stored.line_height <= 0
        // Only revisit width when the saved line already accommodates the
        // shape's full vertical flow box. Otherwise the stored line owns
        // vertical placement, even when the drawing extends beyond it.
        || line_breaking::tac_shape_box_hu(shape).1 > stored.line_height
        || stored.vertical_pos < 0
        || stored.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !paragraph_box.origin_is_derivable()
        || stored.column_start != extent.start
        || stored.segment_width != extent.end.saturating_sub(extent.start)
        || para.control_text_positions()[0] != para.text.chars().count()
    {
        return false;
    }
    let shape_start = para.control_utf16_positions()[0];
    let mut input = para.clone();
    input.line_segs.clear();
    let mut frame = paragraph_box.frame(stored.vertical_pos);
    let Some(rows) = line_breaking::layout_paragraph_in_frame(&input, &mut frame, styles, dpi)
    else {
        return false;
    };
    if !matches!(rows.as_slice(), [_, last] if last.text_start == shape_start) {
        return false;
    }
    let mut source_line = stored.clone();
    if let Some([source_vertical_pos]) = para.source_line_seg_vertical_pos.as_deref() {
        source_line.vertical_pos = *source_vertical_pos;
    }
    para.replace_line_segs_with_space_metrics(rows, frame.project_space_metrics());
    para.source_terminal_inline_shape_line = Some(Box::new(source_line));
    true
}

/// A saved one-row TAC table host cannot also own a visible prefix that
/// forces the table into another row. Recheck using the same edit reflow as
/// a user who inserts that prefix in Studio.
pub(crate) fn reflow_overfull_terminal_inline_table(
    para: &mut Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    let [stored] = para.line_segs.as_slice() else {
        return false;
    };
    let [Control::Table(table)] = para.controls.as_slice() else {
        return false;
    };
    let extent = paragraph_box.effective();
    if !table.common.treat_as_char
        || table.caption.is_some()
        || para.text.trim().is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || stored.text_start != 0
        || stored.line_height <= 0
        || stored.vertical_pos < 0
        || stored.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !paragraph_box.origin_is_derivable()
        || stored.column_start != extent.start
        || (stored.segment_width - extent.end.saturating_sub(extent.start)).abs() > 4
        || para.control_text_positions()[0] != para.text.chars().count()
    {
        return false;
    }
    let table_start = para.control_utf16_positions()[0];
    let mut trial = para.clone();
    trial.invalidate_layout_inputs();
    line_breaking::reflow_line_segs(&mut trial, paragraph_box.clone(), styles, dpi);
    if trial.line_segs.len() <= 1
        || trial
            .line_segs
            .last()
            .is_none_or(|line| line.text_start != table_start)
    {
        return false;
    }
    *para = trial;
    true
}

/// 한/글이 여는 순간 다른 부호로 바꾸는 옛 기호가 본문에 있는가.
///
/// 5.0.1.6 전 문서의 0xA000 대 기호는 한 단위에서 두 단위짜리 평면 15 문자로 바뀐다. 글자
/// 단위가 늘어난 문단의 저장 줄 시작은 더는 그 글을 가리키지 않아, 한/글은 줄을 다시 나눈다
/// (문서 이슈 #655 22·23쪽: 네모 숫자로 시작하는 아홉 문단만 저장 줄과 다른 곳에서 넘어간다).
pub(crate) fn converts_legacy_body_symbol(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    styles.legacy_body_symbols
        && crate::model::provenance::body_chars(&para.text, true)
            .zip(para.text.chars())
            .any(|(converted, source)| converted != source)
}

/// 표나 도형이 글자처럼 놓인 양쪽 정렬 문단에서 줄에 들어가는 글자를 개체의 바깥 폭까지 포함해 다시 확인한다.
/// 같은 본문 폭에서 줄 수와 표 소속이 유지될 때만 가로 경계를 교체한다.
pub(crate) fn refresh_inline_table_row_boundaries(
    para: &mut Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    match refresh_inline_table_row_boundaries_with_storage(
        para,
        paragraph_box,
        styles,
        dpi,
        false,
        &crate::storage::Unbounded,
    ) {
        Ok(changed) => changed,
        Err(never) => match never {},
    }
}

pub(crate) fn refresh_inline_table_row_boundaries_with_storage<S: crate::storage::Storage>(
    para: &mut Paragraph,
    paragraph_box: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    only_narrowed: bool,
    storage: &S,
) -> Result<bool, S::Error> {
    use crate::model::style::Alignment;

    let extent = paragraph_box.effective();
    if para.line_segs.len() < 2
        || !paragraph_box.origin_is_derivable()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.hwpx_axis_shift != 0
        || styles.source_hwp3_native
        || para.text.contains(['\t', '\n'])
        || !styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| style.alignment == Alignment::Justify)
        || (para.controls.is_empty() && !converts_legacy_body_symbol(para, styles))
        || !para.controls.iter().all(|control| match control {
            Control::Table(table) => table.common.treat_as_char && table.caption.is_none(),
            // 글머리 상자로 쓴 도형도 표와 같은 한 칸의 폭만 차지한다
            // (문서 이슈 #279 9쪽: 문단 머리의 묶음 개체와 굵은 휴먼명조).
            Control::Shape(shape) => {
                shape.common().treat_as_char && super::shape_caption_for_layout(shape).is_none()
            }
            _ => false,
        })
        || para.line_segs.iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.column_start != extent.start
                || line.segment_width != extent.end - extent.start
        })
        || para
            .line_segs
            .windows(2)
            .any(|pair| pair[0].vertical_pos >= pair[1].vertical_pos)
    {
        return Ok(false);
    }
    let mut input = storage.clone_paragraph(para)?;
    input.line_segs.clear();
    let mut frame = paragraph_box.frame(para.line_segs[0].vertical_pos);
    let Some(rows) = line_breaking::layout_paragraph_in_frame_with_storage(
        &input, &mut frame, styles, dpi, storage,
    )?
    else {
        return Ok(false);
    };
    if rows.len() != para.line_segs.len()
        || rows
            .iter()
            .zip(&para.line_segs)
            .all(|(new, old)| new.text_start == old.text_start)
        || para
            .control_utf16_positions_with_storage(storage)?
            .iter()
            .any(|slot| {
                let owner =
                    |lines: &[LineSeg]| lines.partition_point(|line| line.text_start <= *slot);
                owner(&rows) != owner(&para.line_segs)
            })
    {
        return Ok(false);
    }
    // `only_narrowed` 는 굵은 휴먼명조의 전진이 저장 때보다 좁아져 다음 글자가 앞 줄에 더 드는 문단이다.
    // 처음 달라지는 경계가 저장보다 앞이면 저장한 줄이 넘친다는 뜻이므로 전진이 좁아진 결과가 아니다.
    // 한컴 2020 Print도 그런 문단은 저장한 줄을 그대로 쓴다(문서 #268 19·20쪽 `35.8%(1,171건)로`).
    // 호환 세대를 되돌릴 때는 현재 줄이 저장한 줄이 아니므로 이 비교를 하지 않는다.
    if only_narrowed
        && rows
            .iter()
            .zip(&para.line_segs)
            .find(|(new, old)| new.text_start != old.text_start)
            .is_some_and(|(new, old)| new.text_start < old.text_start)
    {
        return Ok(false);
    }
    // 표가 한 개라면 줄 앞의 표만 이 경로에 속한다. 문장 중간에 이미
    // 자리 잡은 표의 다음 단어를 다시 끌어오면 저장된 줄의 간격이 흔들린다.
    // 도형은 개수와 관계없이 문단 머리의 글머리 상자만 이 경로에 속한다. 문장 사이에 놓인 수식 개체
    // 일곱 개가 있는 문단은 한컴 2020 Print에서 저장한 줄 경계를 그대로 쓴다(문서 #875 73쪽).
    if para.controls.len() == 1
        || para
            .controls
            .iter()
            .any(|control| matches!(control, Control::Shape(_)))
    {
        for prefix in para.try_control_text_positions(storage)? {
            if para
                .text
                .chars()
                .take(prefix)
                .filter(|ch| !ch.is_whitespace())
                .count()
                > 1
            {
                return Ok(false);
            }
        }
    }
    // 줄 끝 공백이 어느 줄에 붙는지는 저장한 대로 둔다. 겹친 공백(고정폭 빈칸 포함)을 다음 줄 머리로
    // 옮기면 양쪽 정렬의 시작이 한 칸 밀린다(구미시 공공근로 공고 5쪽 `지역공동체  일자리`).
    let blank_between = |a: u32, b: u32| {
        let (from, to) = (a.min(b), a.max(b));
        let at = |utf16: u32| para.char_offsets.partition_point(|&offset| offset < utf16);
        para.text
            .chars()
            .skip(at(from))
            .take(at(to) - at(from))
            .all(|ch| matches!(ch, ' ' | '\u{2007}' | '\u{00A0}'))
    };
    let starts: Vec<_> = rows
        .iter()
        .zip(&para.line_segs)
        .map(|(new, old)| {
            if blank_between(new.text_start, old.text_start) {
                old.text_start
            } else {
                new.text_start
            }
        })
        .collect();
    // 저장한 세로 치수와 쪽 경계는 그대로 둔다.
    let mut changed = false;
    for (stored, start) in para.line_segs.iter_mut().zip(starts) {
        changed |= stored.text_start != start;
        stored.text_start = start;
    }
    Ok(changed)
}

pub(super) fn supports_uncached_inline_host(para: &Paragraph) -> bool {
    if !crate::renderer::para_has_no_stored_line_segs(para) {
        return false;
    }
    if supports_uncached_inline_shape_host(para) {
        return true;
    }
    let mut has_inline_object = false;
    for control in &para.controls {
        match control {
            Control::Equation(equation) if equation.common.treat_as_char => {
                has_inline_object = true;
            }
            Control::Picture(picture) if picture.common.treat_as_char => {
                has_inline_object = true;
            }
            marker if line_breaking::control_is_width_neutral_marker(marker) => {}
            // 줄 폭을 바꾸지 않는 부동 그림·도형은 자기 상자만 부동 개체 소유자가 배치한다.
            // 사양하면 같은 문단의 글자처럼 개체가 이 프레임의 줄 높이를 잃는다(#8271).
            float if line_breaking::control_is_line_width_neutral_float_object(float) => {}
            // 어울림 도형은 줄이 아예 없을 때만 받는다. 구현 태그 줄이 있으면 밴드 소유자
            // (`layout_picture_band`)가 깎은 줄이다 — 밴드 없는 이 프레임이 다시 채우면 전폭이
            // 된다(#8399).
            shape
                if para.line_segs.is_empty()
                    && line_breaking::control_is_float_shape_beside_text(shape) => {}
            // 표·폭을 바꾸는 부동 개체·중첩 흐름은 각각의 기존 소유권 계약을 따른다.
            _ => return false,
        }
    }
    has_inline_object
}

/// 저장 줄 없는 도형은 표·그림·수식과 같은 인라인 토큰으로 줄에 속한다.
/// 별도 캡션이나 배제 밴드가 있는 개체는 기존 소유자에게 둔다.
pub(super) fn supports_uncached_inline_shape_host(para: &Paragraph) -> bool {
    para.line_segs.is_empty() && supports_inline_shape_frame_controls(para)
}

/// 편집에서는 이전 줄을 버린 뒤 같은 개체 슬롯을 다시 채운다.
pub(super) fn supports_inline_shape_frame_controls(para: &Paragraph) -> bool {
    let mut has_inline_shape = false;
    for control in &para.controls {
        match control {
            Control::Shape(shape)
                if shape.common().treat_as_char
                    && super::shape_caption_for_layout(shape).is_none() =>
            {
                has_inline_shape = true;
            }
            Control::Table(table) if table.common.treat_as_char && table.caption.is_none() => {}
            Control::Picture(picture)
                if picture.common.treat_as_char && picture.caption.is_none() => {}
            Control::Equation(equation) if equation.common.treat_as_char => {}
            marker if line_breaking::control_is_width_neutral_marker(marker) => {}
            float if line_breaking::control_is_line_width_neutral_float_object(float) => {}
            _ => return false,
        }
    }
    has_inline_shape
}
