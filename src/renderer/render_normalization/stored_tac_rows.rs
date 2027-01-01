//! Recover missing rows for a saved, control-only paragraph of full-width TAC tables.
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::storage::Storage;

fn missing_rows(paragraph: &Paragraph) -> Option<impl Iterator<Item = LineSeg> + '_> {
    let [first] = paragraph.line_segs.as_slice() else {
        return None;
    };
    if paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || !paragraph.text.is_empty()
        || !paragraph.char_offsets.is_empty()
        || !paragraph.title_marks.is_empty()
        || !paragraph.field_ranges.is_empty()
        || !paragraph.orphan_field_ends.is_empty()
        || paragraph.char_count
            != u32::try_from(paragraph.controls.len())
                .ok()?
                .checked_mul(8)?
                .checked_add(1)?
        || first.text_start != 0
        || first.line_height <= 0
        || first.text_height != first.line_height
        || first.line_spacing < 0
        || first.segment_width <= 0
        || first.column_start != 0
    {
        return None;
    }
    let mut first_table = None;
    let mut previous_width = None;
    for (index, control) in paragraph.controls.iter().enumerate() {
        match control {
            Control::SectionDef(_) | Control::ColumnDef(_) if first_table.is_none() => {}
            Control::Table(table) if table.common.treat_as_char && table.caption.is_none() => {
                let width = i64::from(table.common.width)
                    + i64::from(table.outer_margin_left)
                    + i64::from(table.outer_margin_right);
                let height = i64::from(table.common.height)
                    + i64::from(table.outer_margin_top)
                    + i64::from(table.outer_margin_bottom);
                if width <= 0
                    || width > i64::from(first.segment_width)
                    || height != i64::from(first.line_height)
                    || previous_width
                        .is_some_and(|previous| previous + width <= i64::from(first.segment_width))
                {
                    return None;
                }
                first_table.get_or_insert(index);
                previous_width = Some(width);
            }
            _ => return None,
        }
    }
    let start = first_table? + 1;
    if start == paragraph.controls.len() {
        return None;
    }
    let advance = first.line_height.checked_add(first.line_spacing)?;
    first
        .vertical_pos
        .checked_add(advance.checked_mul(i32::try_from(paragraph.controls.len() - start).ok()?)?)?;
    Some((start..paragraph.controls.len()).map(move |index| {
        let mut line = first.clone();
        // This is a complete eight-unit control stream. The original HWPX
        // row axis can be ambiguous until there is a second row.
        line.text_start = index as u32 * 8;
        line.vertical_pos += advance * (index - start + 1) as i32;
        line.tag &= !(LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN);
        line
    }))
}

/// 병합 칸이 행 전체를 덮는 표는 일부 행의 독립 선언이 없다. 원래 글줄과
/// 칸들의 최소 경계가 같은 높이를 가리킬 때만 더 작은 개체 높이를 보정한다.
fn sparse_host_height(paragraph: &Paragraph) -> Option<u32> {
    let [Control::Table(table)] = paragraph.controls.as_slice() else {
        return None;
    };
    let [line] = paragraph.line_segs.as_slice() else {
        return None;
    };
    if !table.common.treat_as_char
        || table.common.size_protect
        || table.caption.is_some()
        || !paragraph.text.is_empty()
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || line.text_height != line.line_height
        || table.outer_margin_top != 0
        || table.outer_margin_bottom != 0
    {
        return None;
    }
    let height = u32::try_from(line.line_height).ok()?;
    if height <= table.common.height || table.common.height == 0 {
        return None;
    }
    crate::renderer::float_placement::sparse_text_rows_at_height(table, height)?;
    Some(height)
}

/// The first row proves the outer height and gap for each identically tall
/// table. Each adjacent pair exceeds the stored width. Supply just the absent
/// row partitions to layout; the original document remains the save source.
pub(crate) fn normalize_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    if !paragraphs.iter().any(|paragraph| {
        missing_rows(paragraph).is_some() || sparse_host_height(paragraph).is_some()
    }) {
        return Ok(None);
    }
    let mut projected = storage.vec(paragraphs.len())?;
    for paragraph in paragraphs {
        let mut copy = storage.clone_paragraph(paragraph)?;
        if let Some(height) = sparse_host_height(paragraph) {
            if let [Control::Table(table)] = copy.controls.as_mut_slice() {
                table.common.height = height;
            }
        }
        if let Some(rows) = missing_rows(paragraph) {
            for row in rows {
                storage.push(&mut copy.line_segs, row)?;
            }
            copy.hwpx_axis_shift = 0;
            copy.source_line_seg_vertical_pos = None;
        }
        storage.push(&mut projected, copy)?;
    }
    Ok(Some(projected))
}

/// Hancom 2020 refreshes the font-height spacing of an old stored captioned
/// TAC host. Its object and caption retain their stored frame while the next
/// text row advances according to the paragraph-end font height.
fn caption_host_spacing(
    paragraph: &Paragraph,
    info: &crate::model::document::DocInfo,
) -> Option<i32> {
    use crate::model::style::LineSpacingType;
    let [line] = paragraph.line_segs.as_slice() else {
        return None;
    };
    // 캡션 있는 표뿐 아니라 그림도 같은 호스트 줄 간격을 새로 잡는다(문서 #725 183쪽).
    let (common, captioned) = match paragraph.controls.as_slice() {
        [Control::Table(table)] => (&table.common, table.caption.is_some()),
        [Control::Picture(picture)] => (&picture.common, picture.caption.is_some()),
        _ => return None,
    };
    let style = info.para_shapes.get(paragraph.para_shape_id as usize)?;
    let char_shape = info
        .char_shapes
        .get(paragraph.char_shapes.last()?.char_shape_id as usize)?;
    if paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || paragraph.text != " "
        || paragraph.char_count != 10
        || !common.treat_as_char
        || !captioned
        || style.attr1 & (1 << 22) == 0
        || style.line_spacing_type != LineSpacingType::Percent
        || style.line_spacing <= 100
        || style.spacing_before != 0
        || style.spacing_after != 0
        || char_shape.relative_sizes != [100; 7]
        || char_shape.base_size <= 0
        || line.line_height <= char_shape.base_size
        || line.line_height != line.text_height
    {
        return None;
    }
    let nominal = i64::from(char_shape.base_size) * i64::from(style.line_spacing - 100);
    let old = (nominal + 50) / 100;
    if (i64::from(line.line_spacing) - old).abs() > 2 {
        return None;
    }
    // The Hancom 2020 re-save gives 468 HU and 936 HU for independently
    // measured 13pt hosts at 130% and 160%; the old nominal gaps are 392/780.
    let new_spacing = i32::try_from((nominal * 6 + 250) / 500).ok()?;
    (new_spacing > line.line_spacing).then_some(new_spacing)
}

/// 현재 크기가 0인 HWPX 인라인 벡터 도형이 글줄 간격에 참여하지 않는데도
/// 저장된 간격이 같은 문단 모양의 앞뒤 본문보다 긴 경우만 보정한다.
/// 앞뒤의 실측 간격이 호스트 글꼴과 문단의 비율로 계산한 값과 모두 일치해야 한다.
pub(crate) fn excess_inline_shape_spacing_hu(
    paragraphs: &[Paragraph],
    index: usize,
    info: &crate::model::document::DocInfo,
) -> Option<i32> {
    let para = paragraphs.get(index)?;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if para.controls.is_empty()
        || line.line_spacing <= 0
        || line.line_height <= 0
        || line.text_height != line.line_height
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !para.controls.iter().all(|control| {
            let Control::Shape(shape) = control else {
                return false;
            };
            let attr = shape.shape_attr();
            let common = shape.common();
            matches!(
                shape.as_ref(),
                crate::model::shape::ShapeObject::Group(_)
                    | crate::model::shape::ShapeObject::Polygon(_)
            ) && attr.current_width_was_zero
                && attr.current_height_was_zero
                && common.treat_as_char
                && !common.flow_with_text
                && !common.affect_line_spacing
                && common.margin.top == 0
                && common.margin.bottom == 0
                && common.height > 0
                && common.height <= line.line_height as u32
        })
    {
        return None;
    }
    let style = info.para_shapes.get(para.para_shape_id as usize)?;
    if style.line_spacing_type != crate::model::style::LineSpacingType::Percent
        || style.line_spacing <= 100
        || style.spacing_before != 0
        || style.spacing_after != 0
    {
        return None;
    }
    let mut base = 0;
    for run in &para.char_shapes {
        let font = info.char_shapes.get(run.char_shape_id as usize)?;
        if font.relative_sizes != [100; 7] {
            return None;
        }
        base = base.max(font.base_size);
    }
    let nominal = i64::from(base) * i64::from(style.line_spacing - 100);
    let wanted = i32::try_from((nominal + 50) / 100).ok()?;
    if wanted <= 0 || wanted >= line.line_spacing {
        return None;
    }
    let before = paragraphs.get(index.checked_sub(1)?)?;
    let after = paragraphs.get(index + 1)?;
    for neighbor in [before, after] {
        let [row] = neighbor.line_segs.as_slice() else {
            return None;
        };
        if neighbor.para_shape_id != para.para_shape_id
            || !neighbor.controls.is_empty()
            || row.line_spacing != wanted
            || row.segment_width != line.segment_width
            || row.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        {
            return None;
        }
    }
    let contiguous = |a: &LineSeg, b: &LineSeg| {
        a.vertical_pos
            .checked_add(a.line_height)?
            .checked_add(a.line_spacing)
            .filter(|end| *end == b.vertical_pos)
    };
    contiguous(&before.line_segs[0], line)?;
    contiguous(line, &after.line_segs[0])?;
    Some(wanted)
}

/// #10858 줄간격에 참여하는 인라인 묶음이 줄 전체를 차지해도 저장 간격만
/// 글꼴 기준으로 남을 수 있다. 묶음 높이와 저장 줄이 일치할 때만 복원한다.
pub(crate) fn inline_group_spacing(
    para: &Paragraph,
    info: &crate::model::document::DocInfo,
) -> Option<i32> {
    let [Control::Shape(shape)] = para.controls.as_slice() else {
        return None;
    };
    let crate::model::shape::ShapeObject::Group(group) = shape.as_ref() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let common = &group.common;
    if !common.treat_as_char
        || !common.affect_line_spacing
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height != i32::try_from(common.height).ok()?
        || line.baseline_distance != line.line_height
        || line.text_height != line.line_height
    {
        return None;
    }
    let style = info.para_shapes.get(para.para_shape_id as usize)?;
    let font = info
        .char_shapes
        .get(para.char_shapes.last()?.char_shape_id as usize)?;
    if style.line_spacing_type != crate::model::style::LineSpacingType::Percent
        || style.line_spacing <= 100
        || font.base_size <= 0
        || line.line_height <= font.base_size
    {
        return None;
    }
    // 백분율 간격은 본문 줄 계산과 같은 4 HU 눈금에 맞춘다.
    let gap = |height: i32| {
        let n = i64::from(height) * i64::from(style.line_spacing - 100);
        i32::try_from((n + 200) / 400 * 4).ok()
    };
    if line.line_spacing != gap(font.base_size)? {
        return None;
    }
    gap(line.line_height)
}

pub(crate) fn normalize_caption_spacing_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    info: &crate::model::document::DocInfo,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    normalize_spacing_with_storage(paragraphs, |_, p| caption_host_spacing(p, info), storage)
}

/// 저장 문서는 유지한 채 조판용 사본에서만 인라인 개체가 있는 줄의 간격과 후속 원점을 함께 옮긴다.
/// 저장 좌표가 새로 시작하는 쪽이나 단에는 앞쪽의 보정량을 넘기지 않는다.
pub(crate) fn normalize_spacing_with_storage<S: Storage>(
    paragraphs: &[Paragraph],
    spacing_for: impl Fn(usize, &Paragraph) -> Option<i32>,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    if !paragraphs
        .iter()
        .enumerate()
        .any(|(index, paragraph)| spacing_for(index, paragraph).is_some())
    {
        return Ok(None);
    }
    let mut projected = storage.vec(paragraphs.len())?;
    let mut shift = 0i32;
    let mut previous = None;
    for (index, paragraph) in paragraphs.iter().enumerate() {
        let mut copy = storage.clone_paragraph(paragraph)?;
        if paragraph.line_segs.is_empty()
            || paragraph.column_type != crate::model::paragraph::ColumnBreakType::None
        {
            shift = 0;
            previous = None;
        }
        for line in &mut copy.line_segs {
            let raw = line.vertical_pos;
            if previous.is_some_and(|prev| raw < prev)
                || line.tag & (LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN)
                    != 0
            {
                shift = 0;
            }
            previous = Some(raw);
            if shift != 0 {
                line.vertical_pos = raw.saturating_add(shift);
                copy.source_line_seg_vertical_pos = None;
            }
        }
        if let Some(spacing) = spacing_for(index, paragraph) {
            shift = shift.saturating_add(spacing - copy.line_segs[0].line_spacing);
            copy.line_segs[0].line_spacing = spacing;
            copy.source_line_seg_vertical_pos = None;
        }
        storage.push(&mut projected, copy)?;
    }
    Ok(Some(projected))
}
