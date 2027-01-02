//! 줄 끝 재결합과 같은 원본 물리 프레임의 후속 원점을 함께 발행한다.
use crate::model::{
    control::Control,
    page::{ColumnDef, PageDef},
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
};
use crate::renderer::{
    composer::{
        project_current_body_box_rows, project_current_marker_geometry_rows,
        project_current_source_program_rows, project_stored_soft_wraps,
        projects_current_marker_geometry, ParagraphBox,
    },
    page_layout::PageLayoutInfo,
    px_to_hwpunit,
    style_resolver::ResolvedStyleSet,
};

// #8480 한글 2024 인쇄에서는 오른쪽 탭과 그 정렬 대상이 한 줄에 들어가면
// 이전에 저장한 탭 전진을 적용하기 전에 현재 TabDef로 줄 소속을 확정한다.
// 원본 줄과 탭 확장 정보는 보존하고, 편집과 같은 줄 구성 결과를 측정·배치에 넘긴다.
fn try_rejoin_right_tab_field<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<Paragraph>, S::Error> {
    if !styles.hangul2024_layout
        || styles.word_compat_target
        || para.tab_extended.is_empty()
        || para.stored_text_partition_is_dirty()
        || !para.controls.is_empty()
    {
        return Ok(None);
    }
    // 한 줄 상자에 담을 수 있는 본문과 정렬 대상만 다룬다. 다음 줄의 폭이나
    // 원점이 다르면 다른 단 또는 개체 회피 영역일 수 있으므로 합치지 않는다.
    let [first, tail] = para.line_segs.as_slice() else {
        return Ok(None);
    };
    if first.text_start != 0
        || first.segment_width <= 0
        || first.segment_width != tail.segment_width
        || first.column_start != tail.column_start
        || para.text.contains(['\n', '\r'])
    {
        return Ok(None);
    }
    let Some((prefix, field)) = para.text.rsplit_once('\t') else {
        return Ok(None);
    };
    let tab = prefix.chars().filter(|&c| c == '\t').count();
    if field.trim().is_empty()
        || prefix.trim().is_empty()
        || para
            .tab_extended
            .get(tab)
            .is_none_or(|ext| ext[2] >> 8 != 2)
        || para.char_offsets.get(prefix.chars().count() + 1) != Some(&tail.text_start)
    {
        return Ok(None);
    }
    let extent = box_.effective();
    if first.column_start != extent.start
        || first.segment_width != box_.width_hwp()
        || !first.is_first_segment()
        || !first.is_last_segment()
        || !tail.is_first_segment()
        || !tail.is_last_segment()
        || tail.line_height > first.line_height
        || crate::renderer::composer::stored_rows_cross_physical_frame(para)
    {
        return Ok(None);
    }
    let mut projected = storage.clone_paragraph(para)?;
    projected.invalidate_layout_inputs();
    crate::renderer::composer::try_reflow_line_segs(
        &mut projected,
        box_.clone(),
        styles,
        dpi,
        storage,
    )?;
    if projected.line_segs.len() != 1 {
        return Ok(None);
    }
    // 확정한 소속만 가져오고 저장된 첫 줄의 원점과 수직 메트릭을 지킨다.
    projected.line_segs[0] = first.clone();
    projected.source_line_seg_vertical_pos = None;
    Ok(Some(projected))
}

// 한컴 2020 인쇄에서도 휴먼명조를 TrueType으로 공급하면 굵은 한글의
// 전진이 1.05em에서 1em으로 줄어든다. 저장 원문은 유지하고 화면·인쇄
// 공통 사본에서만 표의 점유 폭을 포함해 줄 경계를 다시 구한다.
fn uses_resupplied_bold_human(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    if styles.hangul2024_layout
        || para.line_segs.len() < 2
        || para.controls.is_empty()
        || crate::renderer::composer::stored_rows_cross_physical_frame(para)
    {
        return false;
    }
    // 표 슬롯과 영문에만 지정된 굵은 글자 모양은 한글 전진에 관여하지 않는다.
    let mut chars = para.text.chars().zip(&para.char_offsets).peekable();
    for (index, run) in para.char_shapes.iter().enumerate() {
        let selected = styles
            .char_styles
            .get(run.char_shape_id as usize)
            .is_some_and(|cs| {
                cs.bold
                    && !cs.italic
                    && cs.source_hft_for_lang(0)
                    && !cs.hft_fullwidth_dot_for_lang(0)
                    && cs.font_metric_trusted_for_lang(0)
                    && matches!(
                        crate::renderer::style_resolver::primary_font_name(
                            cs.font_family_for_lang(0)
                        )
                        .trim_matches(['\'', '"']),
                        "휴먼명조" | "HumanMyeongJo"
                    )
            });
        let end = para
            .char_shapes
            .get(index + 1)
            .map_or(u32::MAX, |next| next.start_pos);
        while let Some((ch, offset)) = chars.next_if(|(_, offset)| **offset < end) {
            if selected && *offset >= run.start_pos && ('가'..='힣').contains(&ch) {
                return true;
            }
        }
    }
    false
}

/// 번호 서식이 빈 문단의 저장 줄이 놓인 실제 원점 상자. 폭은 현재 문단 상자와 같아야 한다.
fn empty_number_box(para: &Paragraph, box_: &ParagraphBox) -> Option<ParagraphBox> {
    let first = para.line_segs.first()?;
    (crate::renderer::composer::has_empty_number(para)
        && first.column_start > 0
        && first.segment_width == box_.width_hwp())
    .then(|| ParagraphBox::content(first.column_start..first.column_start + first.segment_width))
}

fn uniform_column_width(page: &PageDef, columns: &ColumnDef, dpi: f64) -> Option<f64> {
    let layout = PageLayoutInfo::from_page_def(page, columns, dpi);
    let width = layout.column_areas.first()?.width;
    // 너비가 다른 단은 현재 문단의 실제 소유 단 없이 첫 단으로 추측하지 않는다.
    layout
        .column_areas
        .iter()
        .all(|column| px_to_hwpunit(column.width, dpi) == px_to_hwpunit(width, dpi))
        .then_some(width)
}

fn line_advance_end(line: &LineSeg) -> Option<i32> {
    line.vertical_pos
        .checked_add(line.line_height)?
        .checked_add(line.line_spacing)
}

fn frame_advance(lines: &[LineSeg]) -> Option<i32> {
    line_advance_end(lines.last()?)?.checked_sub(lines.first()?.vertical_pos)
}

/// 겹쳐 그리는 개체는 보이더라도 문단 글줄의 간격을 대신 소비하지 않는다.
fn paragraph_owns_line_spacing(paragraph: &Paragraph) -> bool {
    use crate::model::shape::TextWrap;
    paragraph
        .controls
        .iter()
        .enumerate()
        .all(|(index, control)| {
            if crate::renderer::cell_control_is_text_metadata(control) {
                return true;
            }
            if let Control::Picture(picture) = control {
                if picture.common.treat_as_char {
                    let (_, height) =
                        crate::renderer::composer::inline_picture_occupied_size_hu(picture);
                    // 인라인 그림은 줄 안에서 이미 점유한다. 소유 줄이 그 높이를
                    // 담고 있으면 다음 문단의 간격을 대신 소비하는 block이 아니다.
                    return height > 0
                        && crate::renderer::layout::control_line_seg_index(paragraph, index)
                            .and_then(|line| paragraph.line_segs.get(line))
                            .is_some_and(|line| line.line_height >= height);
                }
            }
            let common = match control {
                Control::Shape(shape) => shape.common(),
                Control::Picture(picture) => &picture.common,
                Control::Table(table) => &table.common,
                _ => return false,
            };
            !common.treat_as_char
                && matches!(
                    common.text_wrap,
                    TextWrap::InFrontOfText | TextWrap::BehindText
                )
        })
}

/// 셀 선언보다 긴 정상 저장 줄들도 표 전체의 선언 상자를 정확히 닫을 수 있다.
/// 온전한 원본 격자의 실제 줄 끝·안 여백으로 닫히는 행은 짧은 셀 선언만으로
/// 낡은 캐시라고 판정하지 않는다. 쪽 재시작·병합·편집 셀은 이 인증을 갖지 않는다.
fn stored_closed_table_row_frames(
    table: &crate::model::table::Table,
) -> Option<std::collections::HashMap<u16, u32>> {
    match stored_closed_table_row_frames_with_storage(table, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn stored_closed_table_row_frames_with_storage<S: crate::storage::Storage>(
    table: &crate::model::table::Table,
    storage: &S,
) -> Result<Option<std::collections::HashMap<u16, u32>>, S::Error> {
    crate::storage::with_optional(|failure| {
        if table.common.height == 0
            || !crate::renderer::float_placement::stored_complete_column_frame(table)
        {
            return None;
        }
        let mut rows = std::collections::HashMap::<u16, u32>::new();
        for cell in &table.cells {
            if cell.row_span != 1 || cell.line_wrap != 0 {
                return None;
            }
            let padding = cell.effective_padding(&table.padding);
            if padding.top < 0 || padding.bottom < 0 {
                return None;
            }
            let ink = crate::renderer::float_placement::stored_plain_cell_ink_height(cell)?;
            let end = u32::try_from(ink)
                .ok()?
                .checked_add(padding.top as u32)?
                .checked_add(padding.bottom as u32)?;
            if !rows.contains_key(&cell.row) {
                crate::storage::optional(storage.reserve_map(&mut rows, 1), failure)?;
            }
            let height = rows.entry(cell.row).or_default();
            *height = (*height).max(cell.height).max(end);
        }
        let total = (0..table.row_count).try_fold(0_u64, |sum, row| {
            sum.checked_add(u64::from(*rows.get(&row)?))
        })?;
        let spacing = u64::try_from(table.cell_spacing)
            .ok()?
            .checked_mul(u64::from(table.row_count.saturating_sub(1)))?;
        (total.checked_add(spacing)? == u64::from(table.common.height)).then_some(rows)
    })
}

#[derive(Clone, Copy)]
struct NormalizationPolicy<'a> {
    refresh_markers: bool,
    previous_margin_styles: Option<&'a ResolvedStyleSet>,
}

pub(crate) fn normalize(
    original: &[Paragraph],
    styles: &ResolvedStyleSet,
    page: &PageDef,
    initial_columns: &ColumnDef,
    refresh_markers: bool,
    dpi: f64,
    previous_margin_styles: Option<&ResolvedStyleSet>,
) -> Option<Vec<Paragraph>> {
    match normalize_with_storage(
        original,
        styles,
        page,
        initial_columns,
        refresh_markers,
        dpi,
        previous_margin_styles,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn normalize_with_storage<S: crate::storage::Storage>(
    original: &[Paragraph],
    styles: &ResolvedStyleSet,
    page: &PageDef,
    initial_columns: &ColumnDef,
    refresh_markers: bool,
    dpi: f64,
    previous_margin_styles: Option<&ResolvedStyleSet>,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    normalize_flow_with_storage(
        original,
        styles,
        uniform_column_width(page, initial_columns, dpi),
        Some(page),
        true,
        NormalizationPolicy {
            refresh_markers,
            previous_margin_styles,
        },
        dpi,
        storage,
    )
}

/// 저장 표 높이가 칸 줄로 잰 행 높이의 합과 같을 때, 줄 구성을 바꾼 표의 행 높이 합(HU).
fn single_span_row_heights_sum(table: &crate::model::table::Table) -> Option<i64> {
    let mut rows = vec![0_i64; usize::from(table.row_count)];
    for cell in &table.cells {
        if cell.row_span != 1 {
            return None;
        }
        let padding = cell.effective_padding(&table.padding);
        let content = cell
            .paragraphs
            .last()
            .and_then(|para| para.line_segs.last())
            .map_or(0, |line| {
                i64::from(line.vertical_pos)
                    + i64::from(line.line_height)
                    + i64::from(padding.top)
                    + i64::from(padding.bottom)
            });
        let row = rows.get_mut(usize::from(cell.row))?;
        *row = (*row).max(i64::from(cell.height)).max(content);
    }
    Some(rows.iter().sum())
}

/// 숨은 안내문까지 재어 저장한 자리차지 표의 높이가 지금 줄로 얼마나 줄었는가(HU).
/// 저장 높이와 다음 문단의 원점이 모두 그 높이를 증명할 때만 답한다.
fn hidden_guide_table_shrink(
    source: &Paragraph,
    current: &Paragraph,
    next: Option<&Paragraph>,
) -> Option<i32> {
    let ([Control::Table(stored)], [Control::Table(table)]) =
        (source.controls.as_slice(), current.controls.as_slice())
    else {
        return None;
    };
    let (line, next) = (source.line_segs.first()?, next?.line_segs.first()?);
    let height = i64::from(stored.common.height);
    if stored.common.treat_as_char
        || !matches!(
            stored.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        )
        || stored.cell_spacing != 0
        || !stored.stored_size_includes_hidden_guide()
        || !source.text.trim().is_empty()
        || single_span_row_heights_sum(stored)? != height
        || i64::from(next.vertical_pos)
            != i64::from(line.vertical_pos)
                + i64::from(stored.common.vertical_offset as i32)
                + height
                + i64::from(stored.outer_margin_top)
                + i64::from(stored.outer_margin_bottom)
    {
        return None;
    }
    i32::try_from(height - single_span_row_heights_sum(table)?)
        .ok()
        .filter(|&shrink| shrink > 0)
}

/// 문단의 새 줄 구성과 뒤 문단의 원점은 같은 흐름에서 함께 발행한다.
/// 본문은 단의 폭을, 셀은 자신의 정수 내용 상자를 소유한다.
fn normalize_flow(
    original: &[Paragraph],
    styles: &ResolvedStyleSet,
    mut width: Option<f64>,
    body_page: Option<&PageDef>,
    refresh_text: bool,
    policy: NormalizationPolicy<'_>,
    dpi: f64,
) -> Option<Vec<Paragraph>> {
    match normalize_flow_with_storage(
        original,
        styles,
        width,
        body_page,
        refresh_text,
        policy,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn normalize_flow_with_storage<S: crate::storage::Storage>(
    original: &[Paragraph],
    styles: &ResolvedStyleSet,
    mut width: Option<f64>,
    body_page: Option<&PageDef>,
    refresh_text: bool,
    policy: NormalizationPolicy<'_>,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<Paragraph>>, S::Error> {
    crate::storage::with_optional(|failure| {
        let NormalizationPolicy {
            refresh_markers,
            previous_margin_styles,
        } = policy;
        // 본문 상자의 모순과 실제 문자 경계 이동이 함께 확인된 흐름만 현재
        // 문단 간격 축을 발행한다. 유효한 저장 상자는 더 적게 채워져도 유지한다.
        let mut probe_width = width;
        let mut rebuild_body_spacing = false;
        if body_page.is_some() {
            for paragraph in original {
                for control in &paragraph.controls {
                    if let (Some(page), Control::ColumnDef(columns)) = (body_page, control) {
                        probe_width = uniform_column_width(page, columns, dpi);
                    }
                }
                if let Some(width) = probe_width {
                    let style = styles.para_styles.get(paragraph.para_shape_id as usize);
                    let box_ = ParagraphBox::body_for_style(width, style, dpi);
                    if crate::storage::optional(
                        crate::renderer::composer::project_current_body_box_rows_with_storage(
                            paragraph, &box_, styles, dpi, storage,
                        ),
                        failure,
                    )?
                    .is_some()
                    {
                        rebuild_body_spacing = true;
                        break;
                    }
                }
            }
        }
        let mut shift = 0_i32;
        let mut previous_source_vpos = None;
        // 글꼴 교체로 줄 수가 바뀐 본문에서만 자동 쪽 경계를 다시 판정한다.
        // shift는 같은 저장 프레임의 증감이고, flow_base는 새로 이은 프레임의 원점이다.
        let mut reflow_end = None;
        let mut flow_base = 0_i32;
        let mut result = crate::storage::optional(storage.vec(original.len()), failure)?;
        let mut changed = false;
        for (source_index, source) in original.iter().enumerate() {
            if source.column_type != ColumnBreakType::None
                || styles
                    .para_styles
                    .get(source.para_shape_id as usize)
                    .is_some_and(|style| style.page_break_before)
            {
                shift = 0;
                flow_base = 0;
                reflow_end = None;
            }
            for control in &source.controls {
                if let (Some(page), Control::ColumnDef(columns)) = (body_page, control) {
                    width = uniform_column_width(page, columns, dpi);
                    shift = 0;
                }
            }
            if rebuild_body_spacing
                && source.column_type == ColumnBreakType::None
                && !styles
                    .para_styles
                    .get(source.para_shape_id as usize)
                    .is_some_and(|style| style.page_break_before)
            {
                if let Some(previous) = source_index.checked_sub(1).and_then(|i| original.get(i)) {
                    // 실제 개체가 소유한 간격은 이 문자 사다리로 추측하지 않는다.
                    if paragraph_owns_line_spacing(previous)
                        && paragraph_owns_line_spacing(source)
                        && !previous.stored_text_partition_is_dirty()
                        && !source.stored_text_partition_is_dirty()
                    {
                        if let Some((last, first)) =
                            previous.line_segs.last().zip(source.line_segs.first())
                        {
                            let gap = i64::from(first.vertical_pos)
                                - i64::from(last.vertical_pos)
                                - i64::from(last.line_height)
                                - i64::from(last.line_spacing);
                            let after = styles
                                .para_styles
                                .get(previous.para_shape_id as usize)
                                .map_or(0, |style| px_to_hwpunit(style.spacing_after, dpi));
                            let before = styles
                                .para_styles
                                .get(source.para_shape_id as usize)
                                .map_or(0, |style| px_to_hwpunit(style.spacing_before, dpi));
                            let declared = i64::from(after) + i64::from(before);
                            if after >= 0
                                && before >= 0
                                && gap < declared
                                && (gap == 0 || gap == i64::from(after) || gap == i64::from(before))
                                && !first.is_first_line_of_page()
                                && !first.is_first_line_of_column()
                                && first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && last.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                            {
                                shift = shift.checked_add(i32::try_from(declared - gap).ok()?)?;
                            }
                        }
                    }
                }
            }
            let mut paragraph = crate::storage::optional(storage.clone_paragraph(source), failure)?;
            for control in &mut paragraph.controls {
                let Control::Table(table) = control else {
                    continue;
                };
                let mut row_frames = std::collections::HashMap::<u16, u32>::new();
                for cell in &table.cells {
                    if cell.row_span == 1 {
                        if !row_frames.contains_key(&cell.row) {
                            crate::storage::optional(
                                storage.reserve_map(&mut row_frames, 1),
                                failure,
                            )?;
                        }
                        let height = row_frames.entry(cell.row).or_default();
                        *height = (*height).max(cell.height);
                    }
                }
                if let Some(closed) = crate::storage::optional(
                    stored_closed_table_row_frames_with_storage(table, storage),
                    failure,
                )? {
                    row_frames = closed;
                }
                if styles.hangul2024_layout && styles.stored_rows_before_hancom_2024 {
                    changed |= crate::storage::optional(
                        crate::renderer::float_placement::mark_stored_row_owners(table, storage),
                        failure,
                    )?;
                }
                for cell in &mut table.cells {
                    if cell.text_direction != 0 || cell.line_wrap != 0 {
                        continue;
                    }
                    let padding = cell.effective_padding(&table.padding);
                    let Some(inner_hu) = i32::try_from(cell.width).ok().and_then(|width| {
                        width
                            .checked_sub(i32::from(padding.left))?
                            .checked_sub(i32::from(padding.right))
                    }) else {
                        continue;
                    };
                    if inner_hu <= 0 {
                        continue;
                    }
                    // 괘선의 누적 px 좌표를 다시 빼면 정수 폭이 1HU 작아질 수 있다.
                    // 원본의 정수 길이에서 내용 폭을 계산한 뒤 기존 셀 폭 계약에 전달한다.
                    let inner = crate::renderer::composer::cell_inner_text_width(
                        crate::renderer::hwpunit_to_px(inner_hu, dpi),
                        0.0,
                        0.0,
                        dpi,
                    );
                    let frame = if cell.row_span == 1 {
                        row_frames.get(&cell.row).copied().unwrap_or(cell.height)
                    } else {
                        cell.height
                    };
                    if let Some(previous) = previous_margin_styles {
                        if let Some(projected) =
                            crate::storage::optional(crate::renderer::composer::stored_margin_context::project_cell_with_storage(
                                &cell.paragraphs,
                                inner,
                                styles,
                                previous,
                                dpi, storage,
                            ), failure)?
                        {
                            cell.paragraphs = projected;
                            changed = true;
                            continue;
                        }
                    }
                    let stale = stored_text_exceeds_frame(cell, frame, &padding);
                    if let Some(projected) = crate::storage::optional(
                        normalize_flow_with_storage(
                            &cell.paragraphs,
                            styles,
                            Some(inner),
                            None,
                            stale,
                            policy,
                            dpi,
                            storage,
                        ),
                        failure,
                    )? {
                        cell.paragraphs = projected;
                        changed = true;
                    }
                }
            }
            // 숨은 안내문의 둘째 줄이 빠져 낮아진 자리차지 표는 뒤 문단의 저장 원점도 그만큼 올린다
            // (문서 이슈 #331 31쪽: 저장 표 6,299HU, 인쇄 표 5,794HU).
            let table_shrink = body_page
                .and_then(|_| {
                    hidden_guide_table_shrink(source, &paragraph, original.get(source_index + 1))
                })
                .unwrap_or(0);
            // 개체나 빈 캐시에는 본문 줄의 전진으로 이어 갈 수 있는 축이 없다.
            if reflow_end.is_some()
                && (!source.controls.is_empty()
                    || source.line_segs.is_empty()
                    || source.stored_text_partition_is_dirty())
            {
                reflow_end = None;
                flow_base = 0;
            }
            let mut origin_changed = false;
            for line in &mut paragraph.line_segs {
                let source_vpos = line.vertical_pos;
                if line.is_first_line_of_page() || line.is_first_line_of_column() {
                    shift = 0;
                    flow_base = 0;
                    reflow_end = None;
                } else if previous_source_vpos.is_some_and(|previous| source_vpos < previous) {
                    // 단 위로 되감긴 저장 줄은 이전 조판의 자동 이월 결과다.
                    // 시작 띠가 따로 있는 줄에는 앞 단의 끝을 덧붙이지 않는다.
                    if source_vpos != 0 {
                        reflow_end = None;
                    }
                    flow_base = reflow_end.unwrap_or(0);
                    shift = 0;
                }
                previous_source_vpos = Some(source_vpos);
                line.vertical_pos = source_vpos.checked_add(shift)?.checked_add(flow_base)?;
                if reflow_end.is_some() {
                    reflow_end = Some(line_advance_end(line)?);
                }
                origin_changed |= line.vertical_pos != source_vpos;
            }
            if origin_changed {
                paragraph.layout_stored_first_origin = source
                    .layout_stored_first_origin
                    .or_else(|| {
                        source
                            .source_line_seg_vertical_pos
                            .as_ref()?
                            .first()
                            .copied()
                    })
                    .or_else(|| {
                        source
                            .line_segs
                            .first()
                            .filter(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
                            .map(|line| line.vertical_pos)
                    });
                // 원문 문자 축은 그대로지만 물리 원점은 새 프레임 소유다.
                // 이전 원점 snapshot을 남겨 같은 파생 줄을 서로 다른 축으로
                // 판정하지 않는다. 원본 document의 snapshot은 보존된다.
                paragraph.source_line_seg_vertical_pos = None;
            }
            if let Some(width) = width {
                if let Some(previous) = previous_margin_styles.filter(|_| body_page.is_some()) {
                    if let Some(projected) = crate::storage::optional(
                        crate::renderer::composer::stored_margin_context::project_body_with_storage(
                            &paragraph, width, styles, previous, dpi, storage,
                        ),
                        failure,
                    )? {
                        let old_advance = frame_advance(&paragraph.line_segs)?;
                        let new_advance = frame_advance(&projected.line_segs)?;
                        shift = shift.checked_add(new_advance.checked_sub(old_advance)?)?;
                        paragraph = projected;
                        changed = true;
                    }
                }
                let style = styles.para_styles.get(paragraph.para_shape_id as usize);
                let box_ = if body_page.is_some() {
                    ParagraphBox::body_for_style(width, style, dpi)
                } else {
                    ParagraphBox::content_for_style(width, style, dpi)
                };
                if body_page.is_some() {
                    if refresh_markers && uses_resupplied_bold_human(&paragraph, styles) {
                        changed |= crate::storage::optional(
                            crate::renderer::composer::refresh_inline_table_row_boundaries_with_storage(
                                &mut paragraph, &box_, styles, dpi, true, storage,
                            ),
                            failure,
                        )?;
                    }
                    if let Some(rejoined) = crate::storage::optional(
                        try_rejoin_right_tab_field(&paragraph, &box_, styles, dpi, storage),
                        failure,
                    )? {
                        let old = frame_advance(&paragraph.line_segs)?;
                        let new = frame_advance(&rejoined.line_segs)?;
                        shift = shift.checked_add(new.checked_sub(old)?)?;
                        paragraph = rejoined;
                        changed = true;
                    }
                }
                // 칸도 같다. 인쇄에서 숨는 안내문의 둘째 줄은 행 높이를 차지하지 않는다
                // (문서 이슈 #331 31쪽: 저장 두 줄 행 3,402HU, 인쇄 행 선언 2,897HU).
                if crate::storage::optional(
                    crate::renderer::composer::hidden_field_guide_fits_one_row(
                        &paragraph, &box_, styles, dpi, storage,
                    ),
                    failure,
                )? {
                    let old_advance = frame_advance(&paragraph.line_segs)?;
                    paragraph.line_segs.truncate(1);
                    paragraph.source_line_seg_vertical_pos = None;
                    shift = shift.checked_add(
                        frame_advance(&paragraph.line_segs)?.checked_sub(old_advance)?,
                    )?;
                    changed = true;
                }
                // 현재 측정으로 더 적은 줄에 들어간다는 사실만으로 정상 저장 줄을
                // 무효화하지 않는다. 원문 문자에 없는 목록 마커는 문서 순서에서
                // 해소한 실제 기하를 갱신해야 하며, 같은 결과가 채움·높이에 참여한다.
                let spans_physical_frames =
                    crate::renderer::composer::stored_rows_cross_physical_frame(&paragraph);
                let mut current_rows = if body_page.is_some() {
                    crate::storage::optional(
                        crate::renderer::composer::project_current_body_box_rows_with_storage(
                            &paragraph, &box_, styles, dpi, storage,
                        ),
                        failure,
                    )?
                } else {
                    None
                };
                if body_page.is_none() {
                    current_rows = crate::storage::optional(
                        crate::renderer::composer::project_missing_numbered_cell_rows_with_storage(
                            &paragraph, &box_, styles, dpi, storage,
                        ),
                        failure,
                    )?;
                }
                if current_rows.is_none() {
                    // 목록의 편집 프레임은 원점을 발행하지 않는다. 실제 저장 줄의
                    // 원점이 문단 여백과 같으면 본문과 칸 모두 그 원점을 복원한다.
                    let program_box = box_.clone().for_stored_body_rows(&paragraph);
                    current_rows = crate::storage::optional(
                        crate::renderer::composer::project_current_source_program_rows_with_storage(
                            &paragraph,
                            &program_box,
                            styles,
                            dpi,
                            storage,
                        ),
                        failure,
                    )?;
                }
                if current_rows.is_none() {
                    current_rows = crate::storage::optional(
                        crate::renderer::composer::project_current_marker_geometry_rows_with_storage(
                            &paragraph, &box_, styles, dpi, storage,
                        ),
                        failure,
                    )?;
                }
                // 그리지 않는 번호의 문단은 편집 프레임 대신 실제 저장 원점에서 다시 채운다.
                // 줄이 줄면 뒤 본문이 그 줄 자리로 이어진다(문서 #652 21~23쪽).
                let mut filled_empty_number = false;
                if let Some(origin_box) = empty_number_box(&paragraph, &box_)
                    .filter(|_| body_page.is_some() && current_rows.is_none())
                {
                    current_rows = crate::storage::optional(
                        crate::renderer::composer::project_current_marker_geometry_rows_with_storage(
                            &paragraph, &origin_box, styles, dpi, storage,
                        ),
                        failure,
                    )?;
                    filled_empty_number = current_rows
                        .as_ref()
                        .is_some_and(|(rows, _)| rows.len() < paragraph.line_segs.len());
                }
                let selected_program_rows = crate::storage::optional(
                    crate::renderer::composer::project_stored_rows_with_selected_program_with_storage(
                        &paragraph, &box_, styles, dpi, storage,
                    ),
                    failure,
                )?;
                let mut resupplied_body = filled_empty_number;
                if body_page.is_some() && selected_program_rows.is_none() && current_rows.is_none()
                {
                    current_rows = crate::storage::optional(
                        crate::renderer::composer::project_resupplied_body_rows_with_storage(
                            &paragraph, &box_, styles, dpi, storage,
                        ),
                        failure,
                    )?;
                    resupplied_body = current_rows.is_some();
                }
                let marker_rows = || {
                    if !refresh_markers
                        || !(refresh_text || spans_physical_frames)
                        || !projects_current_marker_geometry(&paragraph, &box_, styles)
                        || crate::renderer::composer::stored_fixed_bullet_keeps_rows(
                            &paragraph, &box_, styles, dpi,
                        )
                    {
                        return None;
                    }
                    let first = paragraph.line_segs[0].vertical_pos;
                    let frame = box_.frame(first);
                    crate::storage::optional(
                        crate::renderer::composer::project_stored_soft_wraps_with_storage(
                            &paragraph, &frame, styles, dpi, false, storage,
                        ),
                        failure,
                    )?
                    .map(|(mut lines, spaces)| {
                        // 마커 기하만 갱신하고 저장 줄의 소속·높이가 그대로면 저장 쪽 경계의
                        // 원점도 그대로다. 한 프레임으로 다시 쌓아 쪽 되감김을 지우면 뒤의 모든
                        // 저장 표 프레임이 무효화된다(성북구 자원순환집행계획 문단 1309: 둘째
                        // 줄 vpos 0 → 66672, 163쪽 [표 6-23] 첫 조각이 저장 프레임을 잃었다).
                        if spans_physical_frames
                            && lines.len() == paragraph.line_segs.len()
                            && lines
                                .iter()
                                .zip(&paragraph.line_segs)
                                .all(|(line, stored)| {
                                    line.text_start == stored.text_start
                                        && line.line_height == stored.line_height
                                        && line.line_spacing == stored.line_spacing
                                })
                        {
                            for (line, stored) in lines.iter_mut().zip(&paragraph.line_segs) {
                                line.vertical_pos = stored.vertical_pos;
                            }
                        }
                        (lines, spaces)
                    })
                };
                if let Some((lines, spaces)) =
                    selected_program_rows.or(current_rows).or_else(marker_rows)
                {
                    let old_advance = frame_advance(&paragraph.line_segs)?;
                    let new_advance = frame_advance(&lines)?;
                    shift = shift.checked_add(new_advance.checked_sub(old_advance)?)?;
                    paragraph.replace_line_segs_with_space_metrics(lines, spaces);
                    changed = true;
                }
                if resupplied_body || reflow_end.is_some() {
                    reflow_end = Some(line_advance_end(paragraph.line_segs.last()?)?);
                }
            }
            shift = shift.checked_sub(table_shrink)?;
            crate::storage::optional(storage.push(&mut result, paragraph), failure)?;
        }
        changed.then_some(result)
    })
}

fn stored_text_exceeds_frame(
    cell: &crate::model::table::Cell,
    frame_height: u32,
    padding: &crate::model::Padding,
) -> bool {
    if cell.dirty_flag || frame_height == 0 || frame_height > i32::MAX as u32 {
        return false;
    }
    let mut end = 0_i64;
    let mut first = true;
    for para in &cell.paragraphs {
        if !para.controls.is_empty()
            || para.column_type != ColumnBreakType::None
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return false;
        }
        for line in &para.line_segs {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.line_spacing < 0
                || i64::from(line.vertical_pos) < end
                || (!first && (line.is_first_line_of_page() || line.is_first_line_of_column()))
            {
                return false;
            }
            end = i64::from(line.vertical_pos) + i64::from(line.line_height);
            first = false;
        }
    }
    !first && end + i64::from(padding.top) + i64::from(padding.bottom) > i64::from(frame_height)
}
