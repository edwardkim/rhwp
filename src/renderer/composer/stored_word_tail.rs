//! 현재 프레임에서 이어 붙일 수 있는 저장된 마지막 자동 줄바꿈.

use super::{
    line_breaking, utf16_range_to_text_range, ComposedParagraph, ResolvedStyleSet, SpaceMetric,
};
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::renderer::layout_frame::{LayoutFrame, ParagraphBox};

/// 원문 문자 밖의 목록 마커는 현재 해소한 기하로 줄 구성을 갱신한다.
/// 본문과 셀이 같은 가로 상자 인증과 마커 소유 판정을 소비한다.
pub(crate) fn projects_current_marker_geometry(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
) -> bool {
    stored_rows_match_paragraph_box(para, box_)
        && crate::renderer::layout::list_marker_geometry(para, styles)
            .is_some_and(|marker| marker.marker_visible || has_empty_number(para))
}

/// 번호 서식이 빈 수준의 번호 문단이다. 한/글 Print는 그리지 않는 번호의 본문 거리를 비우지
/// 않으므로, 그 거리만큼 첫 줄을 좁혀 저장한 줄도 다시 채운다(문서 #652 문단 301: 저장 다섯 줄
/// 38자·인쇄 네 줄 40자, 같은 문서의 줄이 다른 문단 57개가 모두 이 문단이다).
pub(crate) fn has_empty_number(para: &Paragraph) -> bool {
    matches!(
        &para.numbering_marker,
        crate::model::paragraph::NumberingMarker::Text(text, _) if text.is_empty()
    )
}

/// 번호·개요 머리 문단이고 보이는 글자의 폭을 모두 아는가.
fn refills_numbered_text(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    use crate::model::style::HeadType;
    styles
        .para_styles
        .get(para.para_shape_id as usize)
        .is_some_and(|style| matches!(style.head_type, HeadType::Number | HeadType::Outline))
        && visible_text_has_metrics(para, styles)
}

/// 보이는 글자의 글꼴마다 폭 자료가 있는가. 자료가 없으면 어림 폭으로 다시 채운 줄보다
/// 저장 줄이 한/글에 가깝다.
fn visible_text_has_metrics(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    use crate::renderer::style_resolver::{detect_lang_category, primary_font_name};
    let mut runs = para.char_shapes.iter().peekable();
    let mut shape = runs.peek().map_or(0, |run| run.char_shape_id);
    let mut checked = None;
    para.text
        .chars()
        .zip(&para.char_offsets)
        .filter(|(ch, _)| !ch.is_whitespace())
        .all(|(ch, offset)| {
            while let Some(run) = runs.next_if(|run| run.start_pos <= *offset) {
                shape = run.char_shape_id;
            }
            let key = (shape, detect_lang_category(ch));
            if checked == Some(key) {
                return true;
            }
            checked = Some(key);
            styles.char_styles.get(shape as usize).is_some_and(|style| {
                let face =
                    primary_font_name(style.font_family_for_lang(key.1)).trim_matches(['\'', '"']);
                crate::renderer::layout::kopub_declared_space_em(face).is_some()
                    || crate::renderer::font_metrics_data::find_metric_decision(
                        face,
                        style.bold,
                        style.italic,
                    )
                    .is_some()
            })
        })
}

/// 각주 참조 번호는 채움이 그 폭을 재므로 다시 채우는 본문에 남아 있어도 된다.
fn has_only_text_and_footnotes(para: &Paragraph) -> bool {
    use crate::model::control::Control;
    para.controls.iter().all(|control| {
        matches!(control, Control::Footnote(_))
            || crate::renderer::cell_control_is_text_metadata(control)
    })
}

/// 원본과 같은 가로 상자에서 고정 글머리표 칸과 저장 줄 높이가 일치한다.
pub(crate) fn stored_fixed_bullet_keeps_rows(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> bool {
    stored_rows_match_paragraph_box(para, box_)
        && crate::renderer::layout::list_marker_geometry(para, styles).is_some_and(|marker| {
            marker.uses_fixed_bullet_cell
                && para.line_segs[0].line_height
                    >= (marker.line_font_size_px * 7200.0 / dpi).round() as i32
        })
}

/// 현재 번호·글머리표의 크기와 본문 시작을 공통 채움에 함께 반영한다.
/// 줄 수가 같아도 마커 뒤의 문자 소속은 바뀔 수 있다. 가로 캐시만 갱신할
/// 때에는 같은 높이의 원본 물리 줄 슬롯을 보존한다.
pub(crate) fn project_current_marker_geometry_rows(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)> {
    match project_current_marker_geometry_rows_with_storage(
        para,
        box_,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
pub(crate) fn project_current_marker_geometry_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    crate::storage::with_optional(|failure| {
        // 빈 번호의 거리는 첫 줄에서만 사라지지만 한/글은 그 문단을 끝까지 다시 채운다. 첫 줄이 같은
        // 자리에서 끝나도 뒤 줄은 저장 경계와 갈린다(문서 #652 문단 317: 셋째 줄 저장 40자·인쇄 41자).
        let empty_number = has_empty_number(para);
        let numbered_note = styles.stored_rows_before_hancom_2024
            && line_breaking::supports_numbered_note_text_frame(para);
        if !projects_current_marker_geometry(para, box_, styles)
            || !(crate::renderer::cell_paragraph_has_only_text_metadata(para)
                || numbered_note
                || (empty_number && has_only_text_and_footnotes(para)))
            || para.text.chars().any(char::is_control)
            || para.stored_text_partition_is_dirty()
            || para
                .line_segs
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            return None;
        }
        let marker = crate::renderer::layout::list_marker_geometry(para, styles)?;
        let minimum_height = if empty_number {
            0
        } else {
            (marker.line_font_size_px * 7200.0 / dpi).round() as i32
        };
        let first = para.line_segs.first()?;
        let marker_changes_height = first.line_height < minimum_height;
        // 이전 인쇄 세대에서 글머리 기호의 전진이 바뀌면 내어쓰기 영역도 바뀐다.
        // 첫 줄 경계가 같아도 뒤 줄은 다시 채운다. 쪽·단을 건널 때에는 같은 수와
        // 높이의 저장 줄에 새 문자 경계만 옮겨 원래 프레임을 보존한다.
        // 번호와 개요 머리의 글자는 저장하지 않으므로 열 때 다시 만들고, 첫 줄이 같아도 그 문단을
        // 끝까지 다시 채운다(문서 #618 153쪽: 저장 열다섯 줄, 인쇄 열여섯 줄). 글머리표는 저장 줄을 쓴다.
        let changed_advance = empty_number
            || (styles.stored_rows_before_hancom_2024 && marker.advance_changed)
            || refills_numbered_text(para, styles);
        let spans_frames = super::stored_row_fragments::crosses_physical_frame(para);
        if spans_frames && (marker_changes_height || !changed_advance) {
            return None;
        }
        // 문서가 글머리표 칸을 지정했고 그 높이도 이미 포함했다면
        // 원래 가로 상자에서 저장한 줄 경계를 같은 칸으로 다시 계산할 이유가 없다.
        if !marker_changes_height && (marker.uses_fixed_bullet_cell || para.line_segs.len() < 2) {
            return None;
        }
        let mut frame = box_.frame(first.vertical_pos);
        let mut rows = if numbered_note {
            crate::storage::optional(
                line_breaking::layout_numbered_note_in_frame_with_storage(
                    para, &mut frame, styles, dpi, storage,
                ),
                failure,
            )??
        } else {
            crate::storage::optional(
                line_breaking::layout_paragraph_in_frame_with_storage(
                    para, &mut frame, styles, dpi, storage,
                ),
                failure,
            )??
        };
        let same_line_count = rows.len() == para.line_segs.len();
        let changed_partition = !same_line_count
            || rows
                .iter()
                .zip(&para.line_segs)
                .any(|(fresh, stored)| fresh.text_start != stored.text_start);
        // 마커는 자기 줄(첫 줄)에서 본문 시작을 정한다. 첫 줄 경계를 저장 줄이 그대로 재현하면
        // 저장 줄은 현재 마커 기하를 이미 담았다 — 뒤 줄에서만 갈리는 경계는 마커가 아니라
        // 글자 폭(대체 글꼴)의 차이이므로 저장 분할을 유지한다(성북구 자원순환집행계획
        // 156쪽 문단 1456: 저장 [0,38,77,117,..] 대 현재 [0,38,77,115,..], 휴먼명조 대체).
        let marker_row_reproduced = rows
            .get(1)
            .zip(para.line_segs.get(1))
            .is_some_and(|(fresh, stored)| fresh.text_start == stored.text_start);
        // 한컴 구버전에서 재저장한 번호·미주 문단은 같은 물리 줄의
        // 문자 소속만 달라질 수 있다. 수식 줄의 저장 높이/간격은 그대로 보존한다.
        if numbered_note {
            if !same_line_count
                || !changed_partition
                || spans_frames
                || rows.iter().zip(&para.line_segs).any(|(fresh, stored)| {
                    fresh.line_height > stored.line_height
                        || fresh.text_start < para.line_seg_text_start_of(stored.text_start)
                })
            {
                return None;
            }
            for (fresh, stored) in rows.iter_mut().zip(&para.line_segs) {
                let text_start = fresh.text_start;
                *fresh = stored.clone();
                fresh.text_start = text_start;
            }
        } else if !marker_changes_height {
            if !changed_partition
                || (marker_row_reproduced && !changed_advance)
                || (spans_frames && !same_line_count && !empty_number)
                || rows.iter().zip(&para.line_segs).any(|(fresh, stored)| {
                    fresh.line_height != stored.line_height
                        || fresh.line_spacing != stored.line_spacing
                })
            {
                return None;
            }
            // 같은 수·높이의 슬롯에서 문자 경계만 새 마커 기하로 옮긴다.
            // 원본 프레임 원점과 명시적 쪽/단 경계를 재래핑의 부산물로 바꾸지 않는다.
            if same_line_count {
                for (fresh, stored) in rows.iter_mut().zip(&para.line_segs) {
                    let text_start = fresh.text_start;
                    *fresh = stored.clone();
                    fresh.text_start = text_start;
                }
            }
        }
        if rows
            .first()
            .is_some_and(|row| row.line_height >= minimum_height)
        {
            Some((
                rows,
                crate::storage::optional(
                    frame.try_project_space_metrics_since(0, storage),
                    failure,
                )?,
            ))
        } else {
            None
        }
    })
}

/// 현재 문단 상자와 같은 원본 가로 프레임인지 인증한다.
pub(super) fn stored_rows_match_paragraph_box(para: &Paragraph, box_: &ParagraphBox) -> bool {
    let extent = box_.effective();
    // 셀의 문단 여백 경로는 실제 폭을 유지하고, 저장 줄의 오른쪽 끝은
    // content_width_px와 같은 4 HWPUNIT 격자에 놓인다. 격자에서 접힌
    // 잔여를 다른 상자로 오인하지 않으며 실제 채움 폭은 바꾸지 않는다.
    let stored_right = extent.end
        - extent
            .end
            .rem_euclid(crate::renderer::layout_frame::COLUMN_WIDTH_QUANTUM_HWP);
    box_.is_usable()
        && !para.line_segs.is_empty()
        && para.line_segs.iter().all(|line| {
            line.is_first_segment()
                && line.is_last_segment()
                && line.column_start == extent.start
                && (line.segment_width == extent.end - extent.start
                    || line.segment_width == stored_right - extent.start)
        })
}

/// 본문의 해소 가능한 여백 원점보다 앞에 놓인 저장 줄은 같은 상자가 아니다.
/// 목록의 내어쓰기나 유효한 저장 원점을 버리지 않고, 같은 폭의 모순된
/// 상자에서 현재 채움이 실제 문자 경계를 옮기는 경우만 다시 발행한다.
pub(crate) fn project_current_body_box_rows(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)> {
    match project_current_body_box_rows_with_storage(
        para,
        box_,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
/// 미기입 필드의 안내문이 사라진 뒤 보이는 글자 없이 남은 줄 상자를 확인한다.
/// 실제 폭에서 한 줄에 들어가면 저장한 첫 줄 메트릭을 유지할 수 있다.
pub(crate) fn hidden_field_guide_fits_one_row<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    if para.line_segs.len() < 2
        || !box_.is_usable()
        || !para.stored_rows_include_hidden_guide()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || !para
            .text
            .chars()
            .all(|ch| ch.is_whitespace() && !ch.is_control())
        || !crate::renderer::cell_paragraph_has_only_text_metadata(para)
    {
        return Ok(false);
    }
    let first = &para.line_segs[0];
    if first.text_start != 0
        || first.vertical_pos < 0
        || first.segment_width <= 0
        || para.line_segs.iter().any(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || !line.is_first_segment()
                || !line.is_last_segment()
                || line.line_height <= 0
                || line.line_spacing < 0
                || line.column_start != first.column_start
                || line.segment_width != first.segment_width
        })
        || para.line_segs.windows(2).any(|pair| {
            let [previous, next] = pair else {
                unreachable!();
            };
            next.is_first_line_of_page()
                || next.is_first_line_of_column()
                || previous.text_start >= next.text_start
                || i64::from(previous.vertical_pos)
                    + i64::from(previous.line_height)
                    + i64::from(previous.line_spacing)
                    != i64::from(next.vertical_pos)
        })
    {
        return Ok(false);
    }
    let mut frame = box_.frame(first.vertical_pos);
    let rows = line_breaking::layout_paragraph_in_frame_with_storage(
        para, &mut frame, styles, dpi, storage,
    )?;
    Ok(rows.is_some_and(|rows| rows.len() == 1))
}

pub(crate) fn project_current_body_box_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    crate::storage::with_optional(|failure| {
        let style = styles.para_styles.get(para.para_shape_id as usize)?;
        let extent = box_.effective();
        if style.head_type != crate::model::style::HeadType::None
            || !box_.is_usable()
            || extent.start <= 0
            || para.line_segs.len() < 2
            || !crate::renderer::cell_paragraph_has_only_text_metadata(para)
            || para.text.chars().any(char::is_control)
            || !para.line_segs.iter().all(|line| {
                line.is_first_segment()
                    && line.is_last_segment()
                    && line.column_start < extent.start
                    && line.segment_width == extent.end - extent.start
            })
            || para.line_segs.windows(2).any(|pair| {
                pair[1].vertical_pos <= pair[0].vertical_pos
                    || pair[1].is_first_line_of_page()
                    || pair[1].is_first_line_of_column()
            })
        {
            return None;
        }
        crate::storage::optional(
            project_stored_rows_with_storage(
                para,
                &box_.frame(para.line_segs[0].vertical_pos),
                styles,
                dpi,
                false,
                true,
                storage,
            ),
            failure,
        )?
    })
}

/// 대체 글꼴로 본문 줄 수가 달라지면 바뀐 줄과 뒤 문단의 원점을 함께 갱신한다.
/// 줄이 다른 단·쪽에 걸치면 두 원점의 차이는 한 문단의 전진이 아니다.
pub(crate) fn project_resupplied_body_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    if !styles.hangul2024_layout
        || !styles.stored_rows_before_hancom_2024
        || para.line_segs.len() < 2
        || !para.controls.is_empty()
        || para.text.chars().any(char::is_control)
        || !stored_rows_match_paragraph_box(para, box_)
        || super::stored_row_fragments::crosses_physical_frame(para)
    {
        return Ok(None);
    }
    let composed = super::compose_paragraph_in_context_with_storage(para, styles, storage)?;
    if !super::stored_advances_changed(&composed, styles, storage)? {
        return Ok(None);
    }
    let frame = box_.frame(para.line_segs[0].vertical_pos);
    let projected =
        project_stored_rows_with_storage(para, &frame, styles, dpi, false, true, storage)?;
    Ok(projected.filter(|(rows, _)| rows.len() != para.line_segs.len()))
}

/// 원본 TTF로 잰 같은 상자에서 저장 경계가 본문을 먼저 끊었는지 확인한다.
/// 줄 수 감소나 글꼴 이름만으로 캐시를 버리지 않는다. 대체 선언과 달리 원본
/// 프로그램을 실제 측정에 사용하고, 새 채움이 그 경계의 글자를 앞줄에 보존해야 한다.
pub(crate) fn project_current_source_program_rows(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)> {
    match project_current_source_program_rows_with_storage(
        para,
        box_,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// 대체 프로그램을 명시했고 원래 프로그램의 cmap 결측이 확인된 글자만
/// 저장 줄을 다시 나눌 근거로 쓴다. 표시용 폴백은 줄을 무효화하지 않는다.
pub(crate) fn has_scoped_natural_runs(
    composed: &super::ComposedParagraph,
    styles: &ResolvedStyleSet,
) -> bool {
    has_scoped_natural_lines(&composed.lines, styles)
}

fn has_scoped_natural_lines(lines: &[super::ComposedLine], styles: &ResolvedStyleSet) -> bool {
    use crate::renderer::style_resolver::SourceProgramRowOwner;
    lines.iter().flat_map(|line| &line.runs).any(|run| {
        if run.text.trim().is_empty() {
            return false;
        }
        if matches!(
            styles
                .source_program_projection_slots
                .get(&(run.char_style_id, run.lang_index)),
            Some(
                SourceProgramRowOwner::ScopedNaturalReplacement
                    | SourceProgramRowOwner::MissingTrueTypeReplacement
            )
        ) {
            return true;
        }
        let Some(cs) = styles.char_styles.get(run.char_style_id as usize) else {
            return false;
        };
        if !styles.hangul2024_layout || !cs.glyph_fallback_advance_explicit_for_lang(run.lang_index)
        {
            return false;
        }
        let family = cs.font_family_for_lang(run.lang_index);
        run.text.chars().any(|ch| {
            // 자동 공급한 결측 기호 하나로 앞줄까지 다시 나누지 않는다.
            // 명시적 프로그램 교체는 위에서, 다른 결측은 글자별로 검사한다.
            if run.lang_index == 5
                && !cs.bold
                && !cs.italic
                && cs.font_families_natural_program_metrics.get(run.lang_index) != Some(&true)
                && cs.batang_substitutes[run.lang_index].preserves_stored_rows(ch)
            {
                return false;
            }
            crate::renderer::font_metrics_data::verified_named_program_has_glyph(
                family, cs.bold, cs.italic, ch,
            ) == Some(false)
        })
    })
}

/// 번호 문단의 실제 원본 TTF가 없으면 현재 대체 프로그램으로 셀의
/// 줄 소속과 높이를 함께 다시 계산한다. 원본 문서의 저장 줄은 보존한다.
pub(crate) fn project_missing_numbered_cell_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    use crate::model::style::HeadType;
    use crate::renderer::style_resolver::SourceProgramRowOwner;
    if !para.char_shapes.iter().any(|shape| {
        (0..crate::renderer::style_resolver::LANG_COUNT).any(|lang| {
            matches!(
                styles
                    .source_program_projection_slots
                    .get(&(shape.char_shape_id, lang)),
                Some(SourceProgramRowOwner::MissingTrueTypeReplacement)
            )
        })
    }) || !box_.is_usable()
        || box_.line_wrap_squeeze()
        || para.line_segs.is_empty()
        || para.stored_text_partition_is_dirty()
        || super::stored_row_fragments::crosses_physical_frame(para)
        || !crate::renderer::cell_paragraph_has_only_text_metadata(para)
        || !styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| matches!(style.head_type, HeadType::Number | HeadType::Outline))
    {
        return Ok(None);
    }
    let composed = super::compose_paragraph_in_context_with_storage(para, styles, storage)?;
    if !composed
        .lines
        .iter()
        .flat_map(|line| &line.runs)
        .any(|run| {
            matches!(
                styles
                    .source_program_projection_slots
                    .get(&(run.char_style_id, run.lang_index)),
                Some(SourceProgramRowOwner::MissingTrueTypeReplacement)
            )
        })
    {
        return Ok(None);
    }
    let mut fresh = storage.clone_paragraph(para)?;
    fresh.replace_line_segs(Vec::new());
    let mut frame = box_.frame(para.line_segs[0].vertical_pos);
    let Some(rows) = line_breaking::layout_paragraph_in_frame_with_storage(
        &fresh, &mut frame, styles, dpi, storage,
    )?
    else {
        return Ok(None);
    };
    if rows == para.line_segs {
        return Ok(None);
    }
    Ok(Some((
        rows,
        frame.try_project_space_metrics_since(0, storage)?,
    )))
}

/// 후보 글꼴의 줄 구성은 저장 정보 검증에만 사용하고 실제 배치에는 전달하지 않는다.
fn reproduces_stored_rows<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    let mut trial = crate::storage::try_clone(frame, storage)?;
    let rows = line_breaking::layout_paragraph_in_frame_with_storage(
        para, &mut trial, styles, dpi, storage,
    )?;
    Ok(rows.is_some_and(|rows| {
        rows.len() == para.line_segs.len()
            && rows
                .iter()
                .enumerate()
                .all(|(i, row)| row.text_start == para.line_seg_text_start(i))
    }))
}

pub(crate) fn project_current_source_program_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    box_: &ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    crate::storage::with_optional(|failure| {
        let trace = std::env::var("RHWP_DIAG_SOURCE_ROWS").is_ok_and(|filter| {
            filter == "all"
                || filter
                    .split(',')
                    .any(|value| value.parse().ok() == Some(para.para_shape_id))
        });
        let legacy_bold = para.line_segs.len() > 1
            && para.char_shapes.iter().any(|shape| {
                styles
                    .char_styles
                    .get(shape.char_shape_id as usize)
                    .is_some_and(|cs| {
                        cs.legacy_bold_candidate
                            && (!cs.source_hft_for_lang(0) || para.controls.is_empty())
                    })
            });
        if !legacy_bold
            && styles.source_program_projection_slots.is_empty()
            && !(styles.hangul2024_layout
                && para.char_shapes.iter().any(|shape| {
                    styles
                        .char_styles
                        .get(shape.char_shape_id as usize)
                        .is_some_and(|cs| {
                            cs.font_families_glyph_fallback_advance_explicit
                                .contains(&true)
                        })
                }))
        {
            if trace {
                eprintln!("SOURCE_ROWS shape={} no_slots", para.para_shape_id);
            }
            return None;
        }
        // 각주 참조는 본문 폭을 사용하지만 각주 내용은 별도 프레임이 소유한다.
        // 명시적으로 교체한 프로그램과 동일한 물리 줄 수가 확인될 때만 갱신한다.
        let footnote_host = line_breaking::is_footnote_text_host(para);
        if !stored_rows_match_paragraph_box(para, box_)
            || !(crate::renderer::cell_paragraph_has_only_text_metadata(para) || footnote_host)
            || para.text.chars().any(char::is_control)
        {
            if trace {
                eprintln!(
                    "SOURCE_ROWS shape={} guard box={} metadata={} control_text={}",
                    para.para_shape_id,
                    stored_rows_match_paragraph_box(para, box_),
                    crate::renderer::cell_paragraph_has_only_text_metadata(para),
                    para.text.chars().any(char::is_control)
                );
            }
            return None;
        }
        let composed = crate::storage::optional(
            super::compose_paragraph_in_context_with_storage(para, styles, storage),
            failure,
        )?;
        use crate::renderer::style_resolver::SourceProgramRowOwner;
        if has_scoped_natural_runs(&composed, styles) {
            // 선택한 프로그램의 전진으로 같은 물리 줄 안에서 문자 경계만 갱신한다.
            // 명시적 줄·쪽·단과 저장 줄의 높이·기준선은 원래 소유자에 남긴다.
            // 세로 위치가 되감긴 자동 쪽 나눔에서도 같은 폭의 줄은 글자를
            // 주고받는다. 쪽·단 시작 표식이 있으면 기존 경계를 보존한다.
            if para.line_segs.len() < 2
                || para
                    .line_segs
                    .iter()
                    .skip(1)
                    .any(|line| line.is_first_line_of_page() || line.is_first_line_of_column())
            {
                return None;
            }
            let frame = box_.frame(para.line_segs[0].vertical_pos);
            let (mut rows, mut spaces) = crate::storage::optional(
                project_stored_rows_with_storage(para, &frame, styles, dpi, false, true, storage),
                failure,
            )??;
            if rows.len() != para.line_segs.len()
                || rows.len() != composed.lines.len()
                || rows.len() != spaces.len()
            {
                return None;
            }
            let note_positions = if footnote_host {
                crate::storage::optional(
                    para.control_utf16_positions_with_storage(storage),
                    failure,
                )?
            } else {
                Vec::new()
            };
            // 새 줄과 저장 줄이 같은 원문 위치에서 다시 시작하면 앞줄의 글꼴
            // 대체는 그 뒤의 채움에 영향을 주지 않는다. 두 공통 경계 사이에서만
            // 글자의 이월·회수를 함께 반영하고 나머지는 저장 공백 폭까지 보존한다.
            let mut start = 0;
            let mut changed = false;
            for end in 1..=rows.len() {
                if end < rows.len() && rows[end].text_start != para.line_seg_text_start(end) {
                    continue;
                }
                // #10522 181쪽의 `다.244)`는 한/글 Print의 같은 줄에 속한다.
                // 글꼴 대체가 문장 끝만 앞줄로 끌어 오고 각주 제어를 새 줄의
                // 첫 위치에 남겼다면 그 채움은 저장된 참조의 소속을 보존하지 못한다.
                let detaches_note = !note_positions.is_empty()
                    && (start + 1..end).any(|row| {
                        let boundary = rows[row].text_start;
                        boundary != para.line_seg_text_start(row)
                            && !para
                                .line_segs
                                .iter()
                                .enumerate()
                                .any(|(index, _)| para.line_seg_text_start(index) == boundary)
                            && para.controls.iter().zip(&note_positions).any(
                                |(control, position)| {
                                    matches!(control, crate::model::control::Control::Footnote(_))
                                        && *position == boundary
                                },
                            )
                    });
                let project = end > start + 1
                    && !detaches_note
                    && has_scoped_natural_lines(&composed.lines[start..end], styles);
                changed |= project;
                for i in start..end {
                    let text_start = rows[i].text_start;
                    rows[i] = para.line_segs[i].clone();
                    if project {
                        rows[i].text_start = text_start;
                    } else {
                        spaces[i] = (rows[i].text_start, para.line_space_metric(i));
                    }
                }
                start = end;
            }
            return changed.then_some((rows, spaces));
        }
        // 문서 이슈 #1185. 현재 글꼴로 더 들어가는 사실만으로 줄을 합치지
        // 않는다. 이전 굵기 전진이 모든 저장 경계를 재현해야 한다.
        if legacy_bold && !footnote_host && !super::stored_rows_cross_physical_frame(para) {
            let frame = box_.frame(para.line_segs[0].vertical_pos);
            if let Some(current) = crate::storage::optional(
                project_stored_rows_with_storage(para, &frame, styles, dpi, false, true, storage),
                failure,
            )? {
                let mut previous =
                    crate::storage::optional(crate::storage::try_clone(styles, storage), failure)?;
                for cs in &mut previous.char_styles {
                    cs.replay_hangul_bold = cs.legacy_bold_candidate;
                }
                if crate::storage::optional(
                    reproduces_stored_rows(para, &frame, &previous, dpi, storage),
                    failure,
                )? {
                    return Some(current);
                }
            }
        }
        if footnote_host || styles.source_program_projection_slots.is_empty() {
            return None;
        }
        let mut fallbacks = crate::storage::optional(storage.vec(0), failure)?;
        let mut saw_declared_program = false;
        for run in composed.lines.iter().flat_map(|line| &line.runs) {
            if run.text.chars().all(char::is_whitespace) {
                let original = styles.char_styles.get(run.char_style_id as usize)?;
                let primary = super::super::style_resolver::primary_font_name(
                    original.font_family_for_lang(run.lang_index),
                );
                if !original.font_metric_trusted_for_lang(run.lang_index)
                    && crate::renderer::layout::verified_source_projection_face(
                        primary,
                        original.bold,
                        original.italic,
                    )
                    && !crate::renderer::layout::verified_source_projection_text(
                        primary,
                        original.bold,
                        original.italic,
                        &run.text,
                    )
                {
                    return None;
                }
                continue;
            }
            let Some(owner) = styles
                .source_program_projection_slots
                .get(&(run.char_style_id, run.lang_index))
            else {
                if trace {
                    eprintln!(
                        "SOURCE_ROWS shape={} missing_slot cs={} lang={} inserted={}",
                        para.para_shape_id,
                        run.char_style_id,
                        run.lang_index,
                        run.inserted_control_text
                    );
                }
                return None;
            };
            if run.inserted_control_text {
                if trace {
                    eprintln!(
                        "SOURCE_ROWS shape={} inserted_control cs={} lang={}",
                        para.para_shape_id, run.char_style_id, run.lang_index
                    );
                }
                return None;
            }
            let original = styles.char_styles.get(run.char_style_id as usize)?;
            if !original.font_metric_trusted_for_lang(run.lang_index)
                && !crate::renderer::layout::verified_source_projection_text(
                    super::super::style_resolver::primary_font_name(
                        original.font_family_for_lang(run.lang_index),
                    ),
                    original.bold,
                    original.italic,
                    &run.text,
                )
            {
                let actual_style = crate::storage::optional(
                    crate::renderer::layout::try_resolved_to_text_style(
                        styles,
                        run.char_style_id,
                        run.lang_index,
                        storage,
                    ),
                    failure,
                )?;
                if !crate::renderer::layout::verified_source_projection_text_with_fallback(
                    &actual_style,
                    &run.text,
                ) {
                    if trace {
                        eprintln!(
                            "SOURCE_ROWS shape={} unverified_glyph cs={} lang={}",
                            para.para_shape_id, run.char_style_id, run.lang_index
                        );
                    }
                    return None;
                }
            }
            match owner {
                crate::renderer::style_resolver::SourceProgramRowOwner::DeclaredTrueType => {
                    saw_declared_program = true;
                }
                crate::renderer::style_resolver::SourceProgramRowOwner::StoredFallback(
                    fallback,
                ) => {
                    crate::storage::optional(
                        storage.push(&mut fallbacks, (run.char_style_id, fallback.as_ref())),
                        failure,
                    )?;
                }
                SourceProgramRowOwner::ScopedNaturalReplacement
                | SourceProgramRowOwner::MissingTrueTypeReplacement => return None,
            }
        }
        if fallbacks.is_empty() && !saw_declared_program {
            return None;
        }
        let first = para.line_segs.first()?.vertical_pos;
        let frame = box_.frame(first);
        // 대체 선언이 있다는 사실이나 현재 글자가 한 자 더 들어간다는 사실은
        // 저장 줄이 다른 프로그램의 캐시라는 증거가 아니다. 문서가 지정한 대체
        // 프로그램이 같은 상자에서 저장 줄 전체를 재현하는지 먼저 확인한다.
        // 명시적 HWPX TTF는 앞서 선택한 동적 줄 정책이 소유한다. 유형이 불명확한
        // 슬롯이 섞이면 기존 대체 프로그램의 전체 줄 재현 인증을 그대로 요구한다.
        if !fallbacks.is_empty() {
            let mut fallback_styles =
                crate::storage::optional(crate::storage::try_clone(styles, storage), failure)?;
            fallback_styles.source_program_projection_slots = Default::default();
            for (id, fallback) in fallbacks {
                *fallback_styles.char_styles.get_mut(id as usize)? = crate::storage::optional(
                    crate::storage::try_clone(fallback, storage),
                    failure,
                )?;
            }
            if !crate::storage::optional(
                reproduces_stored_rows(para, &frame, &fallback_styles, dpi, storage),
                failure,
            )? {
                return None;
            }
        }
        if trace {
            let rows = crate::storage::optional(
                line_breaking::layout_paragraph_in_frame_with_storage(
                    para,
                    &mut crate::storage::optional(
                        crate::storage::try_clone(&frame, storage),
                        failure,
                    )?,
                    styles,
                    dpi,
                    storage,
                ),
                failure,
            )??;
            eprintln!(
                "SOURCE_ROWS shape={} declared={saw_declared_program} source={:?} fresh={:?}",
                para.para_shape_id,
                para.line_segs
                    .iter()
                    .map(|l| l.text_start)
                    .collect::<Vec<_>>(),
                rows.iter().map(|l| l.text_start).collect::<Vec<_>>()
            );
        }
        let projected = crate::storage::optional(
            project_stored_rows_with_storage(para, &frame, styles, dpi, false, true, storage),
            failure,
        )?;
        if trace {
            eprintln!(
                "SOURCE_ROWS shape={} projected={:?}",
                para.para_shape_id,
                projected.as_ref().map(|(rows, _)| rows.len())
            );
        }
        projected
    })
}

/// 앞선 물리 경계가 없는 마지막 자동 어절의 캐시 원점 되감김인가.
/// 명시적 쪽/단과 다른 가로 상자는 실제 프레임 소유자로 남긴다.
pub(super) fn has_unmarked_final_word_rewind(para: &Paragraph) -> bool {
    match has_unmarked_final_word_rewind_with_storage(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn has_unmarked_final_word_rewind_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<bool, S::Error> {
    Ok({
        let Some((last, prefix)) = para.line_segs.split_last() else {
            return Ok(false);
        };
        let Some(previous) = prefix.last() else {
            return Ok(false);
        };
        let chars: Vec<_> = storage.collect(para.text.chars())?;
        let (start, _) = utf16_range_to_text_range(
            &para.char_offsets,
            para.line_seg_text_start(para.line_segs.len() - 1),
            u32::MAX,
            chars.len(),
        );
        start > 0
            && start < chars.len()
            && chars[start - 1].is_alphanumeric()
            && chars[start].is_alphanumeric()
            && !last.is_first_line_of_page()
            && !last.is_first_line_of_column()
            && last.vertical_pos >= 0
            && last.vertical_pos < previous.vertical_pos
            && last.column_start == previous.column_start
            && last.segment_width > 0
            && last.segment_width == previous.segment_width
            && !prefix.windows(2).any(|pair| {
                pair[1].is_first_line_of_page()
                    || pair[1].is_first_line_of_column()
                    || pair[1].vertical_pos < pair[0].vertical_pos
            })
    })
}

/// 저장 run과 현재 채움이 서로 다른 공백 전진을 사용하면 줄 분할도 재검토해야 한다.
/// 같은 공백 메트릭의 정상 본문은 더 적은 줄로 들어간다는 이유만으로 무효화하지 않는다.
pub(super) fn regenerated_spaces_change_metrics(
    composed: &ComposedParagraph,
    styles: &ResolvedStyleSet,
    metric: SpaceMetric,
) -> bool {
    match regenerated_spaces_change_metrics_with_storage(
        composed,
        styles,
        metric,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn regenerated_spaces_change_metrics_with_storage<S: crate::storage::Storage>(
    composed: &ComposedParagraph,
    styles: &ResolvedStyleSet,
    metric: SpaceMetric,
    storage: &S,
) -> Result<bool, S::Error> {
    Ok({
        for run in composed.lines.iter().flat_map(|line| &line.runs) {
            if !run.text.contains(' ') {
                continue;
            }
            let stored = run.try_text_style(styles, storage)?;
            let mut regenerated = crate::storage::try_clone(&stored, storage)?;
            metric.apply_to_style(&mut regenerated);
            let advance = |style: &crate::renderer::TextStyle| {
                crate::renderer::layout::estimate_text_width_unrounded(" ", style)
            };
            if (advance(&stored) - advance(&regenerated)).abs() > f64::EPSILON {
                return Ok(true);
            }
        }
        false
    })
}

/// 저장된 마지막 줄이 앞줄의 영숫자·한글 어절 중간에서 시작하는지 확인한다.
/// 명시적 개행·실제 쪽/단 경계·어울림 상자의 경계는 재조판으로 합치지 않는다.
/// 완결된 마지막 어절은 그대로 보존하며, 같은 번호 마커·스타일·가용 폭을 쓰는
/// 프레임이 더 적은 줄로 수용할 때만 낡은 자동 줄 경계를 재검토한다.
pub(super) fn can_rejoin_stored_word_tail(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
) -> bool {
    match can_rejoin_stored_word_tail_with_storage(
        para,
        frame,
        styles,
        dpi,
        supported_inline_picture,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn can_rejoin_stored_word_tail_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
    storage: &S,
) -> Result<bool, S::Error> {
    Ok({
        if para.line_segs.len() < 2 {
            return Ok(false);
        }
        let chars: Vec<_> = storage.collect(para.text.chars())?;
        let (start, _) = utf16_range_to_text_range(
            &para.char_offsets,
            para.line_seg_text_start(para.line_segs.len() - 1),
            u32::MAX,
            chars.len(),
        );
        // 어절을 자른 경계인지는 앞줄 끝과 마지막 줄 첫 글자로 판단한다.
        // 같은 줄 뒤의 다른 어절·문장부호는 이 경계의 소속을 바꾸지 않는다.
        // 실제 줄 수 감소는 그 뒤 내용까지 포함한 동일 프레임 조판으로 확인한다.
        if start == 0
            || start >= chars.len()
            || !chars[start - 1].is_alphanumeric()
            || !chars[start].is_alphanumeric()
        {
            return Ok(false);
        }
        project_stored_soft_wraps_with_storage(
            para,
            frame,
            styles,
            dpi,
            supported_inline_picture,
            storage,
        )?
        .is_some()
    })
}

/// 같은 frame에서 자동 줄을 다시 구성한다. 줄 수 감소는 캐시 무효화 근거가 아니다.
/// 호출자는 현재 마커 기하·공백 메트릭 등 갱신 이유와 후속 축 소유를 먼저 확인한다.
pub(crate) fn project_stored_soft_wraps(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
) -> Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)> {
    match project_stored_soft_wraps_with_storage(
        para,
        frame,
        styles,
        dpi,
        supported_inline_picture,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
pub(crate) fn project_stored_soft_wraps_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    project_stored_rows_with_storage(
        para,
        frame,
        styles,
        dpi,
        supported_inline_picture,
        false,
        storage,
    )
}

fn project_stored_rows(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
    refresh_physical_cache: bool,
) -> Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)> {
    match project_stored_rows_with_storage(
        para,
        frame,
        styles,
        dpi,
        supported_inline_picture,
        refresh_physical_cache,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn project_stored_rows_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    frame: &LayoutFrame,
    styles: &ResolvedStyleSet,
    dpi: f64,
    supported_inline_picture: bool,
    refresh_physical_cache: bool,
    storage: &S,
) -> Result<Option<(Vec<LineSeg>, Vec<(u32, SpaceMetric)>)>, S::Error> {
    crate::storage::with_optional(|failure| {
        if let Some(projected) = crate::storage::optional(
            super::stored_marker_frames::project_with_storage(para, frame, styles, dpi, storage),
            failure,
        )? {
            return Some(projected);
        }
        if para.line_segs.len() < 2
            || (!para.controls.is_empty()
                && !supported_inline_picture
                && !(refresh_physical_cache
                    && (crate::renderer::cell_paragraph_has_only_text_metadata(para)
                        || line_breaking::is_footnote_text_host(para))))
            || para.text.contains('\n')
            || para.stored_text_partition_is_dirty()
            || (!refresh_physical_cache
                && super::stored_row_fragments::crosses_physical_frame(para)
                && !crate::storage::optional(
                    has_unmarked_final_word_rewind_with_storage(para, storage),
                    failure,
                )?)
            || frame.models_exclusions()
            || para
                .line_segs
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            return None;
        }
        let last = para.line_segs.last()?;
        let previous = &para.line_segs[para.line_segs.len() - 2];
        if !refresh_physical_cache
            && (last.is_first_line_of_page()
        || last.is_first_line_of_column()
        || last.vertical_pos == previous.vertical_pos
        // 같은 가로 상자의 저장 캐시 되감김은 명시적 쪽 경계와 구분한다.
        || (last.vertical_pos < previous.vertical_pos
            && (last.vertical_pos < 0
                || last.column_start != previous.column_start
                || last.segment_width <= 0
                || last.segment_width != previous.segment_width)))
        {
            return None;
        }
        let count = para.text.chars().count();
        let (last_start, _) = utf16_range_to_text_range(
            &para.char_offsets,
            para.line_seg_text_start(para.line_segs.len() - 1),
            u32::MAX,
            count,
        );
        // 빈 문단·마지막 빈 예약 행의 물리 점유를 자동 어절 줄로 바꾸지 않는다.
        if last_start == 0
            || last_start >= count
            || !para
                .text
                .chars()
                .skip(last_start)
                .any(|ch| !ch.is_whitespace())
        {
            return None;
        }
        let mut probe =
            crate::storage::optional(crate::storage::try_clone(frame, storage), failure)?;
        // 채움은 새 줄을 만들지만 원본의 줄별 들여쓰기 기록도 소비한다. 저장 줄을
        // 비워 입력의 근거까지 없애면 명시적으로 꺼진 들여쓰기가 다시 적용된다.
        let rows = crate::storage::optional(
            line_breaking::layout_paragraph_in_frame_with_storage(
                para, &mut probe, styles, dpi, storage,
            ),
            failure,
        )??;
        if refresh_physical_cache {
            let cached = crate::storage::optional(
                super::compose_paragraph_in_context_with_storage(para, styles, storage),
                failure,
            )?;
            let chars = crate::storage::optional(storage.collect(para.text.chars()), failure)?;
            let source_index = |position| {
                utf16_range_to_text_range(&para.char_offsets, position, u32::MAX, chars.len()).0
            };
            let fresh_starts = crate::storage::optional(
                storage.collect(rows.iter().map(|line| source_index(line.text_start))),
                failure,
            )?;
            // 다른 프로그램으로 저장한 캐시는 어절 안뿐 아니라 어절 사이에서도
            // 너무 일찍 끝날 수 있다. 다음 저장 줄의 실제 첫 글자가 새 채움의
            // 앞줄에 들어가는지 확인한다. 후행 공백만 이동한 차이는 근거가 아니다.
            // 문자 줄을 다시 발행하면 캐시의 쪽/단 플래그도 다시 사용하지 않는다.
            // 명시적 본문 개행은 이 경로에 들어오기 전에 보존한다.
            // #8480 명시한 대체 글꼴이 더 넓으면 앞줄 마지막 글자가 다음 줄로
            // 밀리기도 한다. 같은 물리 줄 수에서 공백이 아닌 글자의 소속을 양방향으로
            // 확인한다. 일반 저장 캐시의 앞줄 회수 규칙은 그대로 둔다.
            let scoped =
                rows.len() == para.line_segs.len() && has_scoped_natural_runs(&cached, styles);
            let cached_content_boundary_moves = (1..para.line_segs.len()).any(|index| {
                let start = source_index(para.line_seg_text_start(index));
                let next_ink = chars
                    .iter()
                    .enumerate()
                    .skip(start)
                    .find(|(_, ch)| !ch.is_whitespace())
                    .map(|(index, _)| index);
                let pulled = next_ink.is_some_and(|next| {
                    fresh_starts.partition_point(|&fresh| fresh <= next) < index + 1
                });
                let pushed = scoped
                    && chars
                        .get(fresh_starts[index]..start)
                        .is_some_and(|moved| moved.iter().any(|ch| !ch.is_whitespace()));
                start > 0
                    && (pulled || pushed)
                    && !cached
                        .lines
                        .get(index - 1)
                        .is_some_and(|line| line.has_line_break)
            });
            return if cached_content_boundary_moves {
                Some((
                    rows,
                    crate::storage::optional(
                        probe.try_project_space_metrics_since(0, storage),
                        failure,
                    )?,
                ))
            } else {
                None
            };
        }
        // 마지막 자동 어절의 가짜 프레임 원점은 줄 수가 같아도 복원한다.
        // 일반 저장 줄은 같은 줄 수라는 이유만으로 다시 구성하지 않는다.
        if rows.len() < para.line_segs.len()
            || (rows.len() == para.line_segs.len()
                && crate::storage::optional(
                    has_unmarked_final_word_rewind_with_storage(para, storage),
                    failure,
                )?)
        {
            Some((
                rows,
                crate::storage::optional(
                    probe.try_project_space_metrics_since(0, storage),
                    failure,
                )?,
            ))
        } else {
            None
        }
    })
}
