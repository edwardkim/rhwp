//! 실제 인라인 상자의 점유 높이가 달라진 단일 저장 줄의 공통 프레임 투영.
use crate::model::{
    control::Control, paragraph::Paragraph, provenance::LayoutCompatibilityProfile, table::Table,
};
use crate::renderer::{
    height_measurer::{HeightMeasurer, MeasuredTable},
    px_to_hwpunit,
    style_resolver::ResolvedStyleSet,
};

/// 글자로 취급하는 표의 점유 높이. 저장 행을 재사용할 수 있는지와
/// 실제 행의 프레임을 새로 만든 경우를 구분한다.
pub(crate) struct InlineTableHeight {
    height_hu: i32,
    has_row_frames: bool,
}

impl InlineTableHeight {
    pub(crate) fn measured(table: &MeasuredTable, dpi: f64) -> Option<Self> {
        Some(Self {
            has_row_frames: table.row_frame_heights.is_some(),
            ..Self::height_only(table.total_height, dpi)?
        })
    }

    pub(super) fn height_only(height: f64, dpi: f64) -> Option<Self> {
        (height.is_finite() && height > 0.0).then(|| Self {
            height_hu: px_to_hwpunit(height, dpi),
            has_row_frames: false,
        })
    }
}

/// 원본의 문자·개체 주소와 가로 배치는 보존한다. 줄 높이만으로 원본의 재줄바꿈을
/// 추측하지 않으며, 여러 줄·별도 캡션·고정 줄간격은 각자의 기존 소유자에게 둔다.
pub(crate) fn normalized_host(
    source: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    profile: LayoutCompatibilityProfile,
) -> Option<Paragraph> {
    normalized_host_with_table_height(
        source,
        styles,
        profile.hwp5_stored_pagination_layout(),
        |table, index| {
            let measured = HeightMeasurer::new(dpi)
                .with_stored_geometry_policy(profile.stored_geometry_policy())
                .with_native_hwp5(profile.hwp5_stored_pagination_layout())
                .with_hwpx_stored_layout(profile.hwpx_stored_layout())
                .with_session_edited(profile.session_edited())
                .measure_table(table, 0, index, styles);
            InlineTableHeight::measured(&measured, dpi)
        },
    )
}

/// 셀의 호출자는 같은 깊이·너비·호환 정책으로 이미 사용하는 표 측정기를 전달한다.
pub(super) fn normalized_host_with_table_height(
    source: &Paragraph,
    styles: &ResolvedStyleSet,
    native_hwp5: bool,
    mut measure: impl FnMut(&Table, usize) -> Option<InlineTableHeight>,
) -> Option<Paragraph> {
    match normalized_host_with_table_height_with_storage(
        source,
        styles,
        native_hwp5,
        |table, index, _| Ok(measure(table, index)),
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
pub(crate) fn normalized_host_with_table_height_with_storage<S: crate::storage::Storage>(
    source: &Paragraph,
    styles: &ResolvedStyleSet,
    native_hwp5: bool,
    // 마지막 인자가 참이면 새 행 프레임을 확인할 수 있는 측정만 필요하다.
    mut measure: impl FnMut(&Table, usize, bool) -> Result<Option<InlineTableHeight>, S::Error>,
    storage: &S,
) -> Result<Option<Paragraph>, S::Error> {
    crate::storage::with_optional(|failure| {
        let [stored] = source.line_segs.as_slice() else {
            return None;
        };
        let style = styles.para_styles.get(source.para_shape_id as usize)?;
        if source.stored_text_partition_is_dirty()
            || source.text.contains(['\n', '\r', '\t'])
            || stored.line_height <= 0
            || stored.text_height != stored.line_height
            || stored.baseline_distance <= 0
            || stored.baseline_distance > stored.line_height
            || style.line_spacing_type != crate::model::style::LineSpacingType::Percent
            || style.vertical_alignment != 0
        {
            return None;
        }
        let mut owner = None;
        for (index, control) in source.controls.iter().enumerate() {
            if super::control_is_width_neutral_marker(control) {
                continue;
            }
            if owner.replace((index, control)).is_some() {
                return None;
            }
        }
        let (index, control) = owner?;
        let mut table_height = None;
        let mut shrunk_to_table = false;
        let height = match control {
            Control::Table(table) if table.common.treat_as_char && table.caption.is_none() => {
                let margins = i32::from(table.outer_margin_top)
                    .checked_add(i32::from(table.outer_margin_bottom))?;
                let declared = i32::try_from(table.common.height).ok()?;
                // 활성 서식보다 작은 빈 em 캐시도 표를 다시 측정해야 한다.
                let stale_empty = !table.common.size_protect
                    && table.cells.iter().any(|cell| {
                        cell.paragraphs.iter().any(|paragraph| {
                            paragraph.text.is_empty()
                                && paragraph.controls.is_empty()
                                && crate::storage::optional(
                                    super::compose_paragraph_in_context_with_storage(
                                        paragraph, styles, storage,
                                    ),
                                    failure,
                                )
                                .is_none_or(|composed| composed.frame_geometry.is_some())
                        })
                    });
                let outside_row = declared.checked_add(margins)? > stored.line_height;
                // 표와 바깥 여백만으로 닫힌 줄은 표가 재조판으로 작아질 때도
                // 새 행 합을 따른다. 별도 글자나 줄 자체의 추가 공간은 줄이지 않는다.
                let single_table = source.text.is_empty() && !outside_row;
                let changed_advances = single_table
                    && declared.checked_add(margins)? == stored.line_height
                    && crate::storage::optional(
                        super::inline_table_advances_changed(table, styles, storage),
                        failure,
                    )?;
                let merged_text = native_hwp5
                    && single_table
                    && crate::renderer::height_measurer::reflowable_merged_text_table(table);
                let owns_row = (changed_advances || merged_text)
                    && crate::renderer::float_placement::stored_complete_row_frame_heights(
                        table, styles, false, false,
                    )
                    .is_some();
                let needs_height = stale_empty || outside_row || owns_row;
                let height = if !table.common.size_protect && (needs_height || merged_text) {
                    // 줄은 실제로 그리는 표를 담는다. 행 합이 선언보다 작으면 한/글은 행
                    // 높이로 그리고 줄도 그만큼만 차지한다(`inline_control_occupied_size_hwp`
                    // 와 같은 규칙). 선언은 내용이 넘칠 때만 행에 밀려 커진다.
                    let measured =
                        crate::storage::optional(measure(table, index, !needs_height), failure)??;
                    // 저장 행의 합이 맞지 않아도 다시 줄을 나눈 셀은 새 높이를 차지한다.
                    // 개체가 없는 글자 표에서만 새 행 프레임이 그 재조판의 근거가 된다.
                    let rewrapped = merged_text && measured.has_row_frames;
                    if !needs_height && !rewrapped {
                        return None;
                    }
                    let height = measured.height_hu;
                    shrunk_to_table = owns_row && changed_advances && height < declared;
                    // 병합 셀의 줄이 늘어나면 다음 문단은 새 줄 높이만큼 내린다.
                    // 표 선언은 재측정 때 원본 격자를 검증하는 데 다시 쓴다 (#9566).
                    let keep_grid = (owns_row || rewrapped) && merged_text && !changed_advances;
                    if (height > declared && !keep_grid) || shrunk_to_table {
                        table_height = Some(u32::try_from(height).ok()?);
                    }
                    height
                } else {
                    declared
                };
                height.checked_add(margins)?
            }
            Control::Shape(shape) if shape.common().treat_as_char => {
                if crate::renderer::layout::shape_caption_for_layout(shape).is_some() {
                    return None;
                }
                // 저장 줄이 담아야 할 것은 실제 그리기에 전달하는 Common 프레임이다.
                // flow_height_hu의 흐름 상한에는 내부 그리기 좌표의 current_height도
                // 포함된다. 그 상한으로 유효한 저장 줄을 늘리면 좌표계만 큰 도형이
                // 뒤 표와 본문을 다음 쪽으로 밀어낸다.
                i32::try_from(shape.common().height)
                    .ok()?
                    .checked_add(i32::from(shape.common().margin.top))?
                    .checked_add(i32::from(shape.common().margin.bottom))?
            }
            Control::Picture(picture)
                if picture.common.treat_as_char && picture.caption.is_none() =>
            {
                super::inline_picture_size_hu(picture)
                    .1
                    .checked_add(i32::from(picture.common.margin.top))?
                    .checked_add(i32::from(picture.common.margin.bottom))?
            }
            Control::Form(form) if form.common.treat_as_char => i32::try_from(form.height)
                .ok()?
                .checked_add(i32::from(form.common.margin.top))?
                .checked_add(i32::from(form.common.margin.bottom))?,
            _ => return None,
        };
        if height <= stored.line_height && !shrunk_to_table {
            return None;
        }
        let mut projected = crate::storage::optional(storage.clone_paragraph(source), failure)?;
        // 일반 재조판도 사용하는 같은 줄 상자 생산자다. paint 전용 좌표 보정이나
        // clamp로 개체만 옮기지 않고 후속 문단도 이 프레임의 점유를 소비한다.
        super::line_breaking::set_inline_control_line_height(&mut projected.line_segs[0], height);
        if let (Some(height), Control::Table(table)) =
            (table_height, &mut projected.controls[index])
        {
            table.common.height = height;
        }
        projected.source_line_seg_vertical_pos = None;
        Some(projected)
    })
}
