//! 문단 레이아웃 (인라인 표, 문단 전체/부분, composed/raw) + 번호 매기기

use super::super::composer::{
    compose_paragraph, effective_text_for_metrics, ComposedLine, ComposedParagraph, ComposedTextRun,
};
use super::super::height_measurer::MeasuredTable;
use super::super::kerning::{
    ExactFontSlot, KerningLayoutSession, KerningRunMeasurementDisposition,
};
use super::super::page_layout::LayoutRect;
use super::super::render_tree::*;
use super::super::style_resolver::ResolvedStyleSet;
use super::super::{
    format_number, hwpunit_to_px, px_to_hwpunit, AutoNumberCounter, LineStyle,
    NumberFormat as NumFmt, ShapeStyle, StrokeDash, TabStop, TextStyle,
};
use super::terminal_tracking::terminal_tracking_for_alignment;
use super::text_measurement::{
    compute_char_positions, estimate_text_width, estimate_text_width_exact,
    estimate_text_width_unrounded, extract_tab_leaders_with_extended, find_next_tab_stop,
    resolved_to_text_style,
};
use super::utils::{
    expand_numbering_format, extract_picture_transform, find_bin_data_bytes,
    picture_display_size_hu, resolve_numbering_id,
};
use super::{
    fill_background::ParagraphFillBand, CellContext, LayoutEngine, ParagraphVerticalSpacing,
};
use crate::model::bin_data::BinDataContent;
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, MarkerHead, NumberingMarker, Paragraph};

/// 전체 조판 결과와 확정된 부분 컷은 서로 다른 소유 범위다.
#[derive(Clone, Copy)]
pub(crate) enum ParagraphLineRange {
    Whole,
    Partial { start: usize, end: usize },
}

mod condense_spacing;
mod inline_char_border;
mod inline_table_context;
mod justification_spacing;
mod leading_justification;
mod leading_spaces;
mod trailing_space_fit;
use leading_spaces::{natural_leading_positions, LeadingSpaces};

mod list_marker_geometry;
mod list_marker_paint;
mod picture_bullet;
pub(crate) use list_marker_geometry::ListMarkerGeometry;
use list_marker_geometry::{
    head_marker_text_style, list_marker_geometry_for, marker_text_style, marker_text_width,
    nominal_marker_size, unreferenced_bullet_marker_style,
};
mod cross_run_tab;
pub(crate) use cross_run_tab::{resolve_last_tab_pending, PendingTab};
pub(super) mod right_tab_fields;
use crate::model::shape::{
    Caption, CaptionDirection, CommonObjAttr, HorzAlign, HorzRelTo, ShapeObject, TextWrap,
    VertRelTo,
};
use crate::model::style::{Alignment, HeadType, LineSpacingType, Numbering, UnderlineType};
use crate::model::table::Table;
use leading_justification::LeadingSpacePlan;

const CAPTION_CELL_SENTINEL: usize = 65534;

mod inline_table_geometry;
pub(crate) use inline_table_geometry::InlineTableParagraphGeometry;
mod inline_text_advance;
mod stored_textbox_frame;
mod stored_wrap_frame;
use stored_wrap_frame::full_width_line_box as stored_full_width_line_box;
mod tab_frame;
/// 이 단을 연 자기 그림 바로 아래의 줄이면 참이다. 이 줄은 단의 맨 위에서 그림 높이만큼 떨어진 것이 맞다.
/// `origin`은 단의 맨 위에 해당하는 저장 위치다.
fn line_below_opening_picture(para: &Paragraph, start_line: usize, origin: i32) -> bool {
    origin > 0
        && start_line == 0
        && para
            .line_segs
            .first()
            .zip(crate::renderer::composer::para_topbottom_object_extent(
                para,
            ))
            .is_some_and(|(line, extent)| (line.vertical_pos - origin - extent).abs() <= 8)
}

/// 분배 정렬도 다음 글자가 없는 마지막 글리프의 실제 점유 끝을 기준으로 한다.
/// 마지막 개체 앞 공백과 표시/중첩/주석 제어가 소유한 폭은 일반 글자의 자간으로
/// 해석하지 않는다. 문자열의 논리 advance와 줄 소속은 그대로 보존한다.
fn terminal_tracking_for_distribution(
    line: &ComposedLine,
    styles: &ResolvedStyleSet,
    trailing_space_limit: usize,
) -> f64 {
    let mut trailing_spaces = 0;
    for run in line.runs.iter().rev() {
        let text = run.text.trim_end_matches(' ');
        trailing_spaces += run.text.len() - text.len();
        if text.is_empty() {
            continue;
        }
        if trailing_space_limit <= trailing_spaces
            || run.char_overlap.is_some()
            || run.display_text.is_some()
            || run.footnote_marker.is_some()
            || run.inserted_control_text
            || text.ends_with(['\t', '\u{FFFC}'])
            || text.ends_with("---")
        {
            return 0.0;
        }
        // The shared query measures exactly the supplied glyph. Passing the
        // whole run would recover every authored tracking advance as though
        // it belonged after the final glyph and falsely compress fitting text.
        let Some(last) =
            unicode_segmentation::UnicodeSegmentation::graphemes(text, true).next_back()
        else {
            return 0.0;
        };
        return super::terminal_tracking::glyph_letter_spacing_advance(
            last,
            &run.text_style(styles),
        );
    }
    0.0
}

/// 저장 탭 확장 배열의 문단 전체 순번을 현재 줄 시작에서 복원한다.
fn stored_tab_index_before_line(
    composed: &ComposedParagraph,
    line: &crate::renderer::composer::ComposedLine,
) -> usize {
    if composed.tab_extended.is_empty() {
        return 0;
    }
    composed
        .lines
        .iter()
        .filter(|previous| previous.char_start < line.char_start)
        .flat_map(|previous| previous.runs.iter())
        .flat_map(|run| run.text.chars())
        .filter(|&ch| ch == '\t')
        .count()
}

/// 최종 emitted text run에서만 exact pair positions를 게시한다.
///
/// `fallback_width`는 K0의 기존 반올림·field projection·줄-말미 공백 회수 계약을
/// 그대로 보존한다. exact pair가 실제 적용된 경우에만 최종 positions의 끝값을
/// bbox/다음 run advance로 사용한다.
#[allow(clippy::too_many_arguments)]
fn emitted_run_layout_positions(
    session: &mut KerningLayoutSession<'_>,
    slot: ExactFontSlot,
    replay_text: &str,
    style: &TextStyle,
    fallback_width: f64,
    trailing_space_count: usize,
    leading_space_count: usize,
    eligible: bool,
) -> (f64, Option<Vec<f64>>) {
    let source_projection = replay_text.chars().any(|character| {
        crate::renderer::composer::single_scalar_display_char(character) != character
    });
    let leading = natural_leading_positions(replay_text, style, leading_space_count);
    let corrected_width = leading
        .as_ref()
        .map_or(fallback_width, |(_, delta)| fallback_width - delta);
    let can_kern = eligible
        && style.kerning
        && !replay_text.is_empty()
        && session.source_handle(slot).is_some();
    let recover_trailing = trailing_space_count > 0 && style.extra_word_spacing != 0.0;
    if !can_kern
        && leading.is_none()
        && !recover_trailing
        && !source_projection
        && style.space_compression.is_none()
    {
        return (fallback_width, None);
    }
    let mut base_positions = leading.as_ref().map_or_else(
        || compute_char_positions(replay_text, style),
        |(positions, _)| positions.clone(),
    );
    let scalar_count = replay_text.chars().count();
    let trailing_space_count = trailing_space_count.min(scalar_count);
    if trailing_space_count > 0 && style.extra_word_spacing != 0.0 {
        let trailing_start = scalar_count - trailing_space_count;
        for (index, position) in base_positions
            .iter_mut()
            .enumerate()
            .skip(trailing_start + 1)
        {
            *position -= style.extra_word_spacing * (index - trailing_start) as f64;
        }
    }
    if !can_kern {
        return (
            base_positions.last().copied().unwrap_or(corrected_width),
            Some(base_positions),
        );
    }

    let base_font_size = style.effective_font_size();
    let effective_font_size_px = style.script_font_size(base_font_size);
    let width_ratio = if style.ratio > 0.0 { style.ratio } else { 1.0 };
    let ordinary_replay =
        (leading.is_some() || recover_trailing || style.space_compression.is_some())
            .then(|| base_positions.clone());
    let fallback = || {
        if let Some(positions) = ordinary_replay {
            (
                positions.last().copied().unwrap_or(corrected_width),
                Some(positions),
            )
        } else {
            (fallback_width, None)
        }
    };
    let measurement = session.measure_run(
        slot,
        replay_text,
        true,
        base_positions,
        effective_font_size_px,
        width_ratio,
    );
    if measurement.disposition != KerningRunMeasurementDisposition::PairAdjusted {
        return fallback();
    }
    let Some(positions) = measurement.pair_adjusted_positions else {
        return fallback();
    };
    let Some(width) = positions.last().copied() else {
        return fallback();
    };
    if !width.is_finite() || width < 0.0 {
        return fallback();
    }
    (width, Some(positions))
}

/// Q2-D4-B 최초 lane의 문단 전체 feature detection이다. 버전이나 파일 형식은
/// 보지 않고 최종 composed surface와 현재 style capability만 판정한다.
fn horizontal_shaping_initial_lane_preflight(
    composed: &ComposedParagraph,
    para: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    start_line: usize,
    end_line: usize,
    alignment: Alignment,
    para_border_fill_id: u16,
) -> bool {
    let (Some(para), Some(context), Some(outcome)) = (
        para,
        styles.horizontal_shaping_context.as_ref(),
        composed.horizontal_shaping.as_ref(),
    ) else {
        return false;
    };
    let (Some(line), Some(final_line)) = (composed.lines.first(), outcome.lines.first()) else {
        return false;
    };
    let Some(run) = line.runs.first() else {
        return false;
    };
    let Some(target) = final_line.target_runs.first() else {
        return false;
    };
    let style = run.text_style(styles);
    let scalar_count = run.text.chars().count();
    let instance_request = target.measurement.instance_request;
    let ratio_supported = if instance_request.is_some() {
        style.ratio <= 16.0
    } else {
        style.ratio < 0.999
    };
    let request_provenance_current = instance_request.is_none_or(|provenance| {
        provenance.slot
            == crate::renderer::kerning::ExactFontSlot::new(run.char_style_id, run.lang_index)
            && provenance.request_generation == context.instance_request_generation()
    });
    let style_surface_supported = !style.bold
        && !style.italic
        && style.font_size.is_finite()
        && style.font_size > 0.0
        && style.font_size <= 4_096.0
        && style.ratio.is_finite()
        && style.ratio > 0.0
        && ratio_supported
        && style.letter_spacing.abs() <= f64::EPSILON
        && style.underline == UnderlineType::None
        && !style.strikethrough
        && style.outline_type == 0
        && style.shadow_type == 0
        && !style.emboss
        && !style.engrave
        && !style.superscript
        && !style.subscript
        && style.font_position.unwrap_or_default() == 0
        && style.emphasis_dot == 0
        && crate::model::color::char_shade(style.shade_color).is_none();
    let para_style_supported = styles
        .para_styles
        .get(composed.para_style_id as usize)
        .is_some_and(|style| {
            style.alignment == Alignment::Left
                && style.border_fill_id == 0
                && style.condense_min_space == 0
                && !style.auto_tab_right
        });
    let raw_vertical_positioning_is_zero = target
        .measurement
        .applied
        .glyphs
        .iter()
        .all(|glyph| glyph.y_offset == 0 && glyph.y_advance == 0);

    start_line == 0
        && end_line >= composed.lines.len()
        && composed.lines.len() == 1
        && line.runs.len() == 1
        && !line.has_line_break
        && line.char_start == 0
        && composed.numbering_text.is_none()
        && composed.inline_controls.is_empty()
        && composed.tac_controls.is_empty()
        && composed.footnote_positions.is_empty()
        && composed.tab_extended.is_empty()
        && para.controls.is_empty()
        && para.range_tags.is_empty()
        && para.field_ranges.is_empty()
        && para.orphan_field_ends.is_empty()
        && !para.text.chars().any(|character| {
            matches!(character, '\t' | '\n' | '\r' | '\u{fffc}') || character.is_control()
        })
        && para.text == run.text
        && !run.text.is_empty()
        && run.display_text.is_none()
        && run.char_overlap.is_none()
        && run.footnote_marker.is_none()
        && alignment == Alignment::Left
        && para_border_fill_id == 0
        && style_surface_supported
        && para_style_supported
        && outcome.lines.len() == 1
        && final_line.scalar_start == 0
        && final_line.scalar_end == scalar_count
        && final_line.target_runs.len() == 1
        && target.scalar_start == 0
        && target.scalar_end == scalar_count
        && target.measurement.code_point_count == scalar_count
        && target.measurement.registry_generation == context.registry_generation()
        && request_provenance_current
        && raw_vertical_positioning_is_zero
}

/// Mapping, exact-source certification, page attach가 모두 성공한 뒤에만
/// measurement advance를 반환한다. None이면 호출자는 K1/K0 legacy 경로를 그대로 탄다.
fn attach_horizontal_shaping_initial_lane(
    tree: &mut PageLayoutContext,
    composed: &ComposedParagraph,
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    run: &ComposedTextRun,
    node_id: NodeId,
    scalar_start: usize,
    origin_x_px: f64,
    legacy_width_px: f64,
    split_cell: bool,
) -> Option<f64> {
    let outcome = composed.horizontal_shaping.as_ref()?;
    let context = styles.horizontal_shaping_context.as_ref()?;
    let candidate = crate::renderer::shaping_composition::HorizontalShapingEmittedRunCandidate {
        node_id,
        paragraph_text: &para.text,
        emitted_text: &run.text,
        scalar_start,
        origin_x_px,
        layout_positions_present: false,
        display_projection_present: false,
        horizontal_ltr_bidi0: true,
        has_field_or_note_split: false,
        has_char_overlap: false,
        has_border_or_background: false,
        has_decoration: false,
    };

    if crate::renderer::para_has_no_stored_line_segs(para) {
        let frame_interval_count = para.line_segs.first().map_or(1, |segment| {
            usize::from(
                segment.tag & LineSeg::TAG_SINGLE_SEGMENT_LINE == LineSeg::TAG_SINGLE_SEGMENT_LINE,
            )
        });
        let transaction = crate::renderer::shaping_composition::prepare_horizontal_shaping_no_lineseg_owner_transaction(
            context,
            std::sync::Arc::clone(outcome),
            crate::renderer::shaping_composition::HorizontalShapingNoLineSegSurface {
                model_line_seg_count: 0,
                frame_interval_count,
                edit_reflow: para.stored_text_partition_is_dirty(),
                stored_prefix: scalar_start != 0,
                split_cell,
                has_inline_control: !para.controls.is_empty(),
            },
            candidate,
            crate::renderer::shaping_composition::HorizontalShapingLegacyGeometry {
                line_width_px: legacy_width_px,
                bbox_width_px: legacy_width_px,
                next_origin_x_px: origin_x_px + legacy_width_px,
            },
        )
        .ok()?;
        let publication = tree
            .publish_horizontal_shaping_no_lineseg_owner_transaction(transaction)
            .ok()?;
        debug_assert!(publication.product_published());
        debug_assert!(std::sync::Arc::ptr_eq(
            publication.line_selection_measurement(),
            publication.bbox_measurement()
        ));
        debug_assert!(std::sync::Arc::ptr_eq(
            publication.line_selection_measurement(),
            publication.next_origin_measurement()
        ));
        debug_assert!(std::sync::Arc::ptr_eq(
            publication.line_selection_measurement(),
            publication.sidecar_measurement()
        ));
        debug_assert!((publication.line_width_px() - publication.bbox_width_px()).abs() <= 1.0e-9);
        debug_assert!(
            ((publication.next_origin_x_px() - origin_x_px) - publication.line_width_px()).abs()
                <= 1.0e-9
        );
        return Some(publication.bbox_width_px());
    }

    let mapped = crate::renderer::shaping_composition::map_horizontal_shaping_emitted_run(
        outcome, candidate,
    )
    .ok()?;
    let decision = crate::renderer::shaping_composition::certify_horizontal_shaping_mapped_run(
        context, &mapped,
    )
    .ok()?;
    tree.attach_horizontal_shaping_sidecar(mapped.node_id, mapped.range, decision)
        .ok()?;
    Some(mapped.bbox_width_px)
}

/// `RHWP_LAYOUT_DEBUG=1` 로 활성화되는 layout 디버그 로깅 여부.
/// Phase 1 (#517) — 본질 정정 (#467/#491/#496) 시 결함 측정·재현 자동화에 사용.
#[inline]
pub(crate) fn layout_debug_enabled() -> bool {
    std::env::var("RHWP_LAYOUT_DEBUG")
        .map(|v| v == "1")
        .unwrap_or(false)
}

/// lineseg baseline_distance를 폰트 어센트 기준으로 보정한다.
/// CENTER 문단 수직정렬 등으로 baseline이 50% 이하로 설정된 경우,
/// 텍스트 어센트(~80%)가 줄 박스 밖으로 넘치지 않도록 보장한다.
pub(crate) fn ensure_min_baseline(raw_baseline: f64, max_font_size: f64) -> f64 {
    if max_font_size <= 0.0 {
        return raw_baseline;
    }
    let min_baseline = max_font_size * 0.8;
    raw_baseline.max(min_baseline)
}

/// 저장 TOP 정렬점에서 글자 기준선까지의 원본 어센트.
/// 줄 안의 가시 런이 모두 확인된 원본을 쓸 때만 해석한다.
fn stored_top_aligned_text_ascent(line: &ComposedLine, styles: &ResolvedStyleSet) -> Option<f64> {
    let ascent = line
        .runs
        .iter()
        .filter(|run| !run.text.trim().is_empty())
        .try_fold(0.0f64, |ascent, run| {
            let style = styles.char_styles.get(run.char_style_id as usize)?;
            let slot = run.lang_index;
            if style.superscript || style.subscript {
                return None;
            }
            let face = style
                .original_glyph_metric_face_for_lang(slot)
                .unwrap_or_else(|| style.font_family_for_lang(slot));
            let face = crate::renderer::style_resolver::primary_font_name(face);
            // HWP5 의 글꼴 유형 비트는 믿을 수 없어 비워 둔다. 함초롬 글꼴은 TTF 로만 있다.
            let ttf_only = matches!(
                face,
                "함초롬바탕" | "함초롬돋움" | "HCR Batang" | "HCR Dotum" | "HCRBatang" | "HCRDotum"
            );
            if !ttf_only && !style.source_ttf_for_lang(slot) {
                return None;
            }
            let em = crate::renderer::font_metrics_data::top_aligned_ascent_em(
                face,
                style.bold,
                style.italic,
            )?;
            Some(ascent.max(run.line_box_font_size(styles) * em))
        })?;
    (ascent > 0.0).then_some(ascent)
}

/// 저장 아래쪽 정렬점(글자 높이)에서 글자 기준선까지 올라가는 원본 디센트.
/// 줄 안의 가시 런이 모두 Print 로 확인된 글꼴일 때만 해석한다.
fn stored_bottom_aligned_text_descent(
    line: &ComposedLine,
    styles: &ResolvedStyleSet,
) -> Option<f64> {
    let descent = line
        .runs
        .iter()
        .filter(|run| !run.text.trim().is_empty())
        .try_fold(0.0f64, |descent, run| {
            let style = styles.char_styles.get(run.char_style_id as usize)?;
            let slot = run.lang_index;
            if style.superscript || style.subscript {
                return None;
            }
            let face = style
                .original_glyph_metric_face_for_lang(slot)
                .unwrap_or_else(|| style.font_family_for_lang(slot));
            let face = crate::renderer::style_resolver::primary_font_name(face);
            let em = crate::renderer::font_metrics_data::bottom_aligned_descent_em(
                face,
                style.bold,
                style.italic,
            )?;
            Some(descent.max(run.line_box_font_size(styles) * em))
        })?;
    (descent > 0.0).then_some(descent)
}

/// 인라인으로 이미 분류된 TAC 표의 줄바꿈 여부만 판단한다.
///
/// 인라인 분류 자체는 상류 게이트 `height_measurer::is_tac_table_inline_in_para`
/// (앵커 양쪽 실제 텍스트 요구, 더 엄격)가 담당하므로, 여기서는 위치·폭 조건만 본다.
fn should_wrap_middle_anchored_table(
    control_position: Option<usize>,
    text_len: usize,
    occupied_width: f64,
    table_footprint: f64,
    line_width: f64,
) -> bool {
    // [#4370] 끝 앵커(position == text_len)도 포함한다 — 본문 텍스트 뒤에 붙은
    // tac 표가 남은 줄 폭에 안 들어가면 페이지 우측 밖으로 방출되던 결함.
    control_position.is_some_and(|position| position > 0 && position <= text_len)
        && occupied_width > 1.0
        && occupied_width + table_footprint > line_width + 0.5
}

/// 둘째 줄부터의 저장 줄 가운데 이 표가 첫 요소인 줄의 번호.
///
/// 표 바로 앞 글자의 위치와 표 자신의 슬롯 위치를 저장 줄 시작과 견준다. 글자 번호만으로는
/// 「앞 줄 끝의 표」와 「새 줄을 여는 표」가 같은 자리로 보인다.
fn stored_row_started_by_table(
    para: &Paragraph,
    inline_tables: &[(usize, &crate::model::table::Table)],
    table_idx: usize,
) -> Option<usize> {
    let control = inline_tables.get(table_idx)?.0;
    let line = super::control_line_seg_index(para, control).filter(|line| *line > 0)?;
    let position = *para.control_text_positions().get(control)?;
    let previous_char = *para.char_offsets.get(position.checked_sub(1)?)?;
    (previous_char < para.line_seg_text_start(line)
        && !inline_tables[..table_idx]
            .iter()
            .any(|(earlier, _)| super::control_line_seg_index(para, *earlier) == Some(line)))
    .then_some(line)
}

/// 둘째 줄부터의 저장 줄이 시작하는 가로 위치. 줄의 남는 폭을 문단 정렬대로 앞에 둔다.
fn stored_row_start_x(alignment: Alignment, left: f64, right: f64, row_width: f64) -> f64 {
    let spare = (right - left - row_width).max(0.0);
    match alignment {
        Alignment::Center | Alignment::Distribute => left + spare / 2.0,
        Alignment::Right => left + spare,
        _ => left,
    }
}

/// 선행 inline TAC 표의 Bottom caption이 첫 저장 줄을 소유하고, 표 뒤의 첫 visible
/// 문자가 두 번째 저장 줄에서 시작하는 좁은 HWP5 계약인지 판정한다.
///
/// `LINE_SEG.text_start`는 extended control의 8 UTF-16 unit을 포함한다. 따라서 선행
/// 표 하나 뒤의 첫 글자 offset과 `line_segs[1].text_start`가 모두 8이면, visible text
/// 관점의 break index는 0이다. 일반 문단에서 index 0을 허용하면 저장 정보가 불충분한
/// control 문단까지 강제 개행할 수 있으므로 아래 구조가 모두 입증될 때만 보존한다.
fn preserves_stored_first_visible_break_after_bottom_caption_table(para: &Paragraph) -> bool {
    let Some(&first_visible_offset) = para.char_offsets.first() else {
        return false;
    };
    // [#5961] `first_visible_offset` 은 `char_offsets` 값이라 HWP5 축이다. 저장
    // `text_start` 는 출처에 따라 더 짧은 축일 수 있으므로 올려서 견준다.
    if first_visible_offset != 8
        || para.text.is_empty()
        || para.line_segs.first().map(|ls| ls.text_start) != Some(0)
        || para.line_segs.len() < 2
        || para.line_seg_text_start(1) != first_visible_offset
    {
        return false;
    }

    let control_positions = para.control_text_positions();
    let mut leading_controls = para
        .controls
        .iter()
        .enumerate()
        .filter(|(control_index, _)| control_positions.get(*control_index) == Some(&0));
    let Some((_, Control::Table(table))) = leading_controls.next() else {
        return false;
    };
    // first_visible_offset == 8은 저장 stream의 선행 extended control이 정확히 하나라는
    // 뜻이다. IR에서도 owner를 하나로 확정해 다른 co-anchored control에는 확장하지 않는다.
    if leading_controls.next().is_some() {
        return false;
    }

    let has_bottom_caption = table.caption.as_ref().is_some_and(|caption| {
        caption.direction == CaptionDirection::Bottom && !caption.paragraphs.is_empty()
    });
    let segment_width = para
        .line_segs
        .first()
        .map(|ls| ls.segment_width)
        .unwrap_or_default();

    table.common.treat_as_char
        && has_bottom_caption
        && segment_width > 0
        && crate::renderer::height_measurer::is_tac_table_inline_in_para(table, segment_width, para)
}

/// inline TAC 문단의 저장 `LINE_SEG` 시작점을 visible character index로 변환한다.
///
/// 보통 index 0은 실질적인 개행이 아니므로 제외한다. 단,
/// [`preserves_stored_first_visible_break_after_bottom_caption_table`]가 소유권을 증명하면
/// 두 번째 저장 줄의 index 0만 보존한다.
pub(super) fn inline_table_stored_line_break_char_indices(para: &Paragraph) -> Vec<usize> {
    inline_table_stored_line_breaks(para)
        .into_iter()
        .map(|(char_idx, _)| char_idx)
        .collect()
}

/// [#6181] 위와 같은 줄 나눔 목록에 **그 줄을 소유한 `line_segs` 인덱스**를 함께 준다.
///
/// `char_idx == 0` 인 저장 줄은 실질 개행이 아니라 걸러지므로, 목록의 n 번째 나눔이
/// `line_segs[n + 1]` 이라고 가정할 수 없다. 줄 상단을 저장 `vertical_pos` 로 잡으려면
/// 그 대응이 필요하다.
pub(super) fn inline_table_stored_line_breaks(para: &Paragraph) -> Vec<(usize, usize)> {
    if para.line_segs.len() <= 1 || para.char_offsets.is_empty() {
        return Vec::new();
    }

    let text_len = para.text.chars().count();
    let preserves_first_visible_break =
        preserves_stored_first_visible_break_after_bottom_caption_table(para);
    let mut indices: Vec<(usize, usize)> = Vec::new();
    for (line_index, _line_seg) in para.line_segs.iter().enumerate().skip(1) {
        // [#5961] `char_offsets` 는 HWP5 축이므로 저장 `text_start` 를 같은 자로 올린다.
        let seg_start = para.line_seg_text_start(line_index);
        let char_idx = para
            .char_offsets
            .iter()
            .position(|&offset| offset >= seg_start)
            .unwrap_or(text_len);
        let is_owned_first_visible_break =
            line_index == 1 && char_idx == 0 && preserves_first_visible_break;
        // 표만 담은 줄과 표 뒤 글자 줄은 같은 글자 위치로 투영된다. 그 글자는 뒤 줄 소유다.
        if let Some(last) = indices
            .last_mut()
            .filter(|(previous, _)| *previous == char_idx)
        {
            last.1 = line_index;
            continue;
        }
        if (char_idx > 0 || is_owned_first_visible_break)
            && char_idx <= text_len
            && indices
                .last()
                .map(|&(previous, _)| char_idx > previous)
                .unwrap_or(true)
        {
            indices.push((char_idx, line_index));
        }
    }
    indices
}

/// [#6181] 인라인 TAC 표를 품은 문단의 줄 상단은 저장 `LINE_SEG` 의 `vertical_pos` 델타가
/// 정답지다 — 첫 줄 기준 오프셋(px)을 준다.
///
/// 종전에는 첫 줄바꿈을 **표 하단**(`max_table_bottom`)에 붙였다. 표 폭 때문에 글이
/// 아래로 밀리는 형상에는 맞지만, 표가 줄 안에 들어가는(`신규` 배지 같은) 문단에서는
/// 앞 줄의 `line_height` 초과분과 `line_spacing` 을 함께 버린다.
///
/// 실측(156562368 인쇄 4쪽 para#114·#119, `lineSpacing PERCENT 120`):
///
/// ```text
/// ls[0] vertpos=24112 vertsize=1778 spacing=976
/// ls[1] vertpos=26866 vertsize=1500 spacing=976   → 델타 2754HU = 36.72px
/// rhwp 실측 20.00px (= 표 하단, 뒤 줄 vertsize 만) — 13.6px(40%) 소실
/// ```
///
/// 합성 사다리(`TAG_IMPLEMENTATION_PROPERTY`)와 전진하지 않는 값은 `None` 으로 물러나
/// 종전 추정을 그대로 쓴다.
fn inline_table_stored_line_top_offset_px(
    para: &Paragraph,
    line_index: usize,
    dpi: f64,
) -> Option<f64> {
    if line_index == 0 {
        return None;
    }
    let synth = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let first = para.line_segs.first()?;
    let seg = para.line_segs.get(line_index)?;
    if first.tag & synth != 0 || seg.tag & synth != 0 {
        return None;
    }
    let delta = seg.vertical_pos - first.vertical_pos;
    // [#4599] 사다리 델타가 이 문단 **자신의** 줄 진행량 합을 크게 넘으면, 그 초과분은
    // 문단이 아니라 이미 따로 그려진 자리차지 밴드의 공간이다. 그대로 쓰면 밴드를 두 번
    // 센다(36374873 야간방호일지 pi=4: 기대 3014HU 자리에 54302HU — 초과 51288HU=683.8px
    // 가 pi=3 소유 13x8 자리차지 표의 공간이고, 그 표는 이미 Table 항목으로 726.7px
    // 소비했다). #6181 의 표본은 델타가 진행량 합과 **정확히** 일치하므로(1778+976=2754)
    // 영향받지 않는다. 어긋나면 None 으로 물러나 종전 추정(표 하단 기준)을 쓴다.
    let own_advance: i32 = para.line_segs[..line_index]
        .iter()
        .map(|s| s.line_height.max(s.text_height) + s.line_spacing)
        .sum();
    if own_advance > 0 && delta > own_advance + own_advance / 4 {
        return None;
    }
    (delta > 0).then(|| hwpunit_to_px(delta, dpi))
}

/// 글머리표 문단의 마커 문자열. 없거나 그릴 수 없으면 `None`.
pub(super) fn bullet_marker_text(
    para_style: &crate::renderer::style_resolver::ResolvedParaStyle,
    styles: &ResolvedStyleSet,
) -> Option<(String, MarkerHead)> {
    if para_style.head_type != HeadType::Bullet {
        return None;
    }
    // Bullet: numbering_id(1-based)로 Bullet 참조
    let bullet_id = para_style.numbering_id;
    if bullet_id == 0 {
        // 0은 명시적 정의가 없는 기본 글머리표다. 리소스 검증도 이 값을
        // 배열의 첫 항목으로 해석하지 않는다. 기본 ●의 한 글자 영역과
        // 50% 본문 거리를 줄 나눔과 실제 마커 배치가 함께 소비한다.
        return Some((
            "●".to_string(),
            MarkerHead {
                attr: 1 << 3,
                width_adjust: 0,
                text_distance: 50,
                char_shape_id: u32::MAX,
                reference_width_em: None,
            },
        ));
    }
    let bullet = styles.bullets.get((bullet_id - 1) as usize)?;
    let stored_bullet_char = if para_style.checked_bullet && bullet.check_bullet_char != '\0' {
        bullet.check_bullet_char
    } else {
        bullet.bullet_char
    };
    // U+FFFF는 이미지 글머리표 표시자 — 문자 렌더링 불가, 건너뜀
    if stored_bullet_char == '\u{FFFF}' && bullet.image_bullet <= 0 {
        return None;
    }
    // PUA 문자(0xF000~0xF0FF)를 표준 Unicode로 매핑
    // HWP는 Symbol 폰트 문자를 PUA(0xF000+code)로 저장
    let bullet_ch = match if bullet.image_bullet > 0 {
        // 그림도 기존 비 ASCII 글머리표의 1em 칸과 원본 거리를 점유한다.
        '●'
    } else {
        // 확인된 암묵적 프로그램의 원 주소는 측정·paint까지 보존한다.
        // 표시 투영은 각 렌더러의 기존 공통 경로가 수행한다.
        if crate::renderer::implicit_symbol::advance_em(stored_bullet_char).is_some() {
            stored_bullet_char
        } else {
            map_pua_bullet_char(stored_bullet_char)
        }
    } {
        // [#7418] 글머리표 자리의 soft hyphen(U+00AD)은 한/글이 반각 하이픈으로 그린다
        // (`footnote-01-hwp-2020.pdf` 1쪽: 마커 8673 → 본문 10079, 14pt 에서 마커+공백
        // 1406 HWPUNIT). 본문의 soft hyphen 은 보이지 않아야 하므로 `map_pua_bullet_char`
        // 가 아니라 글머리표 문자열에서만 바꾼다. 종전에는 보이지 않는 1em 글자로 재어
        // 본문이 694 HWPUNIT 늦게 시작했다.
        '\u{00AD}' => '-',
        other => other,
    };
    // 본문과의 거리는 문자열이 아니라 마커 영역([`list_marker_geometry`])이 정한다.
    Some((
        bullet_ch.to_string(),
        MarkerHead {
            attr: bullet.attr,
            width_adjust: bullet.width_adjust,
            text_distance: bullet.text_distance,
            char_shape_id: bullet.char_shape_id,
            reference_width_em: None,
        },
    ))
}

/// 번호·개요 문단의 번호 문자열과 그 수준의 문단 머리 속성. 계수기를 한 칸 진행한다.
///
/// 배치의 계수기 경로와 문서 순서 사전 계산([`assign_numbering_markers`])이 같은 규칙을
/// 쓰도록 한 곳에 둔다.
pub(crate) fn numbering_head_text(
    para: &Paragraph,
    para_style: &crate::renderer::style_resolver::ResolvedParaStyle,
    styles: &ResolvedStyleSet,
    outline_numbering_id: u16,
    state: &mut super::NumberingState,
) -> Option<(String, MarkerHead)> {
    let numbering_id = resolve_numbering_id(
        para_style.head_type,
        para_style.numbering_id,
        outline_numbering_id,
    );
    let level = para_style.para_level;
    // [#3307] 개요 문단이 유효한 정의에 도달하지 못하면 한컴 내장
    // 기본 모양(전 수준 ^N)으로 fallback 한다. NUMBER 는 불변 —
    // 정의 없는 NUMBER 는 종전대로 번호를 그리지 않는다.
    let synthesized_default;
    let mut reference_width_em = None;
    let numbering = match numbering_id
        .checked_sub(1)
        .and_then(|i| styles.numberings.get(i as usize))
    {
        Some(n) => n,
        None if para_style.head_type == HeadType::Outline => {
            synthesized_default = crate::renderer::layout::utils::default_outline_numbering();
            // 내장 ^N은 각 수준의 한 자리 참조 형식을 예약한다. 실제 계수기의
            // 자릿수나 선택된 글꼴의 숫자·마침표 전진폭으로 영역을 바꾸지 않는다.
            reference_width_em = Some(f32::from(level.min(6) + 1));
            &synthesized_default
        }
        None => return None,
    };

    // 빈 번호도 해당 수준의 본문 거리를 점유한다. 문자열 표시와 머리 기하를
    // 함께 버리면 한컴 저장본의 빈 개요 수준에서 본문이 거리만큼 당겨진다.
    let text = state.advance_and_format(
        numbering_id,
        level,
        para.numbering_restart,
        numbering,
        super::NumberingChain::of(
            para_style.head_type,
            reference_width_em.is_none().then_some(numbering),
        ),
    );
    let level_idx = (level as usize).min(crate::model::style::NUMBERING_LEVELS - 1);
    let format_str = &numbering.level_formats[level_idx];
    let head = numbering.heads.get(level_idx).copied().unwrap_or_default();
    if reference_width_em.is_none() && head.attr & (1 << 2) == 0 {
        // 표40 bit2가 꺼진 번호는 실제 계수기의 자릿수나 비례 글꼴 폭을 예약하지 않는다.
        // 명시된 형식도 내장 개요와 같은 한 자리 참조 칸을 생산한다. 표시 문자열과
        // 마커 정렬은 실제 글리프 폭을 계속 사용하며, 본문·이어지는 줄만 이 칸을 공유한다.
        let one = [1; crate::model::style::NUMBERING_LEVELS];
        let reference = expand_numbering_format(format_str, &one, numbering, &one, level_idx);
        reference_width_em = Some(
            reference
                .chars()
                .map(|character| if character.is_ascii() { 0.5_f32 } else { 1.0 })
                .sum(),
        );
    }
    Some((
        text,
        MarkerHead {
            attr: head.attr,
            width_adjust: head.width_adjust,
            text_distance: head.text_distance,
            char_shape_id: head.char_shape_id,
            reference_width_em,
        },
    ))
}

/// 번호 형식에 수준 번호(`^N`)가 없는 문단의 머리 문자열. 글머리표처럼 쓰는 고정 문자열이라
/// 계수기 순서와 무관하다. 문서 순서 번호를 받지 않는 각주 문단이 이 값을 쓴다.
pub(crate) fn literal_numbering_head_text(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
) -> Option<(String, MarkerHead)> {
    let para_style = styles.para_styles.get(usize::from(para.para_shape_id))?;
    if para_style.head_type != HeadType::Number {
        return None;
    }
    let level = usize::from(para_style.para_level).min(crate::model::style::NUMBERING_LEVELS - 1);
    let format = para_style
        .numbering_id
        .checked_sub(1)
        .and_then(|index| styles.numberings.get(usize::from(index)))
        .map(|numbering| &numbering.level_formats[level])?;
    if format.trim().is_empty() || format.contains('^') {
        return None;
    }
    numbering_head_text(
        para,
        para_style,
        styles,
        0,
        &mut super::NumberingState::default(),
    )
}

/// 구역이 제 개요 정의(시작 번호 0)를 앞 구역의 개요에 이어 셀 때, 그 구역만 따로 센 번호와
/// 표시 번호가 달라지는 본문 개요 문단이다. [`assign_numbering_markers`] 뒤에 부른다.
pub(crate) fn outlines_renumbered_by_preceding_section(
    sections: &[crate::model::document::Section],
    styles: &ResolvedStyleSet,
) -> Vec<(usize, Vec<usize>)> {
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for (section_index, section) in sections.iter().enumerate() {
        let outline_id = section.section_def.outline_numbering_id;
        let continues = outline_id
            .checked_sub(1)
            .and_then(|index| styles.numberings.get(usize::from(index)))
            .is_some_and(|numbering| numbering.start_number == 0);
        let mut own = super::NumberingState::default();
        let mut renumbered = Vec::new();
        let mut has_outline = false;
        for (index, root) in section.paragraphs.iter().enumerate() {
            super::numbering_flow::walk(root, &mut |para| {
                let Some(style) =
                    styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .filter(|style| {
                            matches!(style.head_type, HeadType::Number | HeadType::Outline)
                        })
                else {
                    return;
                };
                if !super::numbering_flow::counts(para) {
                    return;
                }
                let alone = numbering_head_text(para, style, styles, outline_id, &mut own);
                if style.head_type != HeadType::Outline || !std::ptr::eq(para, root) {
                    return;
                }
                has_outline = true;
                if let (Some((alone, _)), NumberingMarker::Text(shown, _)) =
                    (alone, &para.numbering_marker)
                {
                    // 번호가 바뀐 제목부터 뒤 제목까지 모두 다시 줄을 나눈다.
                    if alone != *shown || !renumbered.is_empty() {
                        renumbered.push(index);
                    }
                }
            });
        }
        let first_use = has_outline && seen.insert(outline_id);
        if first_use && continues && !renumbered.is_empty() {
            found.push((section_index, renumbered));
        }
    }
    found
}

/// [#7436] 번호·개요 문단의 번호 문자열을 **문서 순서로 한 번** 계산해 문단에 둔다.
///
/// 줄 나눔은 문단 하나만 보고 줄을 채우므로 계수기를 가질 수 없다. 쪽 나누기 전에 여기서
/// 번호를 정해 두면 줄 나눔(마커 폭)과 배치(그리는 번호)가 같은 문자열을 쓴다.
///
/// 순서는 구역 → 문단 → 그 문단의 표 칸·글상자·머리말·꼬리말 문단(재귀)이다. 계수기는 구역을 넘어
/// 이어진다(배치의 쪽별 재생과 같은 연속). 빈 기본 표 앵커 문단은 배치가 계수기를 진행하지 않으므로
/// 여기서도 건너뛴다.
pub(crate) fn assign_numbering_markers(
    sections: &mut [crate::model::document::Section],
    styles: &ResolvedStyleSet,
) {
    let mut state = super::NumberingState::default();
    for section in sections {
        let outline_numbering_id = section.section_def.outline_numbering_id;
        for root in &mut section.paragraphs {
            super::numbering_flow::walk_mut(root, &mut |para| {
                para.numbering_marker = match styles.para_styles.get(para.para_shape_id as usize) {
                    Some(style) if style.head_type == HeadType::Bullet => {
                        bullet_marker_text(style, styles)
                            .map_or(NumberingMarker::Absent, |(text, head)| {
                                NumberingMarker::Text(text, head)
                            })
                    }
                    Some(style)
                        if matches!(style.head_type, HeadType::Number | HeadType::Outline)
                            && super::numbering_flow::counts(para) =>
                    {
                        match numbering_head_text(
                            para,
                            style,
                            styles,
                            outline_numbering_id,
                            &mut state,
                        ) {
                            Some((text, head)) => NumberingMarker::Text(text, head),
                            None => NumberingMarker::Absent,
                        }
                    }
                    _ => NumberingMarker::Absent,
                };
            });
        }
    }
}

/// [#7418] 목록 마커(글머리표·번호)가 문단 줄 상자에 더하는 기하(px).
///
/// 한/글은 마커 뒤에서 본문을 시작한다. 마커 **영역**은 마커 글자 폭 + 너비 보정 + 본문과의
/// 거리(글자 크기의 % 또는 HWPUNIT)이고, 자동 내어쓰기가 켜져 있으면 이어지는 줄도 첫 줄
/// 본문을 기준으로 내어 쓴다. 한/글 2024 합성 문서(글머리표 43조합: 너비 보정 −1000~3000,
/// 거리 0·50·100%, 들여쓰기 −1200·0·1000, 자동 내어쓰기 0/1, 정렬 셋)의 본문 시작을
/// 모두 재현한 규칙이다. 문단 왼쪽 여백 기준으로
///
/// | | 첫 줄 본문 | 이어지는 줄 |
/// |---|---|---|
/// | 자동 내어쓰기 | `max(영역, max(들여쓰기,0))` | 첫 줄 − 들여쓰기 |
/// | 끔 | `max(들여쓰기,0) + 영역` | `max(−들여쓰기,0)` |
///
/// 마커는 첫 줄 본문 바로 앞 영역에 그리고, 가운데·오른쪽 정렬은 영역 안에서 글자 위치만 바꾼다.
/// 영역이 마커 글자보다 좁으면 글자가 본문과 겹친 채 그리고, 영역이 0 이하면 그리지 않는다
/// (같은 합성 문서의 한/글 PDF: 보정 −1000·거리 50% 는 겹쳐 그리고, 보정 −1000·거리 0% 는 없다).
///
/// 값은 문단 들여쓰기가 이미 준 줄 시작(`paragraph_line_indent`) **위에** 얹는 양이다.
/// 줄 나눔(`layout_paragraph_in_frame`·`reflow_line_segs`)과 배치
/// (`layout_composed_paragraph_in_frame`)가 이 값 하나를 쓴다. 스타일은 배치의 마커 스타일
/// (`numbering_marker_text_style`, 문단 끝 모양)과 같은 글자모양을 상속하되 마커 문자열의 언어를 사용한다.
/// 문단의 목록 마커 기하. 글머리표는 문단 모양만으로, 번호·개요는 문서 순서로 미리 계산한
/// 번호(#7436, [`assign_numbering_markers`])로 문자열을 정한다. 아직 계산하지 않은 번호
/// 문단은 폭을 모르므로 `None` 이다.
pub(crate) fn list_marker_geometry(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
) -> Option<ListMarkerGeometry> {
    let para_style = styles.para_styles.get(para.para_shape_id as usize)?;
    let (text, head) = match para_style.head_type {
        HeadType::Bullet => bullet_marker_text(para_style, styles)?,
        HeadType::Number | HeadType::Outline => match &para.numbering_marker {
            NumberingMarker::Text(text, head) => (text.clone(), *head),
            _ => return None,
        },
        HeadType::None => return None,
    };
    let char_shape_id = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|cs| cs.char_shape_id))
        .unwrap_or(0);
    let end_id = paragraph_end_char_shape_id(para).unwrap_or(char_shape_id);
    let bullet = para_style.head_type == HeadType::Bullet;
    let style = marker_char_style(styles, head, &text, end_id, bullet)
        .unwrap_or_else(|| marker_text_style(styles, end_id, &text));
    Some(list_marker_geometry_for(
        &text,
        head,
        &style,
        nominal_marker_size(styles, head, end_id, style.font_size),
        para_style.indent,
        bullet,
    ))
}

/// 머리 모양이 글자 모양을 직접 참조하면 마커는 그 글자 모양으로 재고 그린다.
///
/// `pr-1674.hwp` 글머리표 1(Wingdings `U+F06C`, 글자 모양 26 = 10pt, 거리 30%)의 문단 본문은
/// 14pt 다. 한/글 2024 PDF 12쪽의 마커는 9.96pt 로 그려지고 영역은 1296 HWPUNIT
/// (= 1000 + 30% × 1000)이다 — 본문 글자 모양으로 재면 1820 이 되어 한 줄 문단이 두 줄로 넘친다.
/// `u32::MAX`는 참조 없음이다. 0번도 유효한 문서 글자 모양이므로 본문과 구분한다.
/// 별도 모양을 참조하지 않는 편집기·HWP3의 합성 머리는 생성 단계에서 센티널을 명시한다.
/// 참조한 글자 모양의 기준 크기가 0 이면(한/글 '본문 글자 크기 따름') 문단 끝 글자 모양 `end_id` 의
/// 크기로 그린다([`paragraph_end_char_shape_id`]).
/// 참조 없는 글머리표(`bullet`)는 [`unreferenced_bullet_marker_style`]로 끝 모양을 쓰되
/// 진하게를 적용하지 않는다. 참조 없는 번호·개요는 호출자의 끝 모양 상속을 그대로 쓴다.
fn marker_char_style(
    styles: &ResolvedStyleSet,
    head: MarkerHead,
    text: &str,
    end_id: u32,
    bullet: bool,
) -> Option<TextStyle> {
    let id = head.char_shape_id;
    if id == u32::MAX && bullet {
        return unreferenced_bullet_marker_style(styles, end_id, text);
    }
    if id == u32::MAX || (id as usize) >= styles.char_styles.len() {
        return None;
    }
    Some(head_marker_text_style(styles, id, end_id, text))
}

fn para_style_is_bullet(styles: &ResolvedStyleSet, para_style_id: usize) -> bool {
    styles
        .para_styles
        .get(para_style_id)
        .is_some_and(|style| style.head_type == HeadType::Bullet)
}

/// 문단 끝(문단 나눔 표시) 자리의 글자 모양. 한/글 12.30은 '본문 글자 크기 따름' 번호를 이 크기로
/// 그린다 — 첫 글자 20pt·끝 10pt 문단의 번호는 10pt, 첫 글자 10pt·끝 20pt 문단은 20pt 다.
fn paragraph_end_char_shape_id(para: &Paragraph) -> Option<u32> {
    para.char_shapes.last().map(|shape| shape.char_shape_id)
}

pub(super) fn paragraph_active_text_style(
    styles: &ResolvedStyleSet,
    para: Option<&Paragraph>,
    char_offset: usize,
) -> (TextStyle, Option<u32>) {
    let char_shape_id = para
        .and_then(|p| p.char_shape_id_at(char_offset))
        .or_else(|| para.and_then(|p| p.char_shapes.first().map(|cs| cs.char_shape_id)));

    if let Some(id) = char_shape_id {
        (resolved_to_text_style(styles, id, 0), Some(id))
    } else {
        (resolved_to_text_style(styles, 0, 0), None)
    }
}

/// 저장 LINE_SEG 없는 실제 빈 문단의 한컴 줄 metrics를 복원한다.
///
/// `compose_paragraph()` 는 렌더러 내부 안내용 400HU 줄을 남기지만, HWP5 원본의
/// 빈 문단 높이는 그 값이 아니라 글자 모양과 ParaShape 줄간격에서 결정된다.
/// HWP3 변환본만 기존 page-count 계약을 위해 작은 글꼴 cap을 유지한다.
pub(super) fn empty_no_lineseg_paragraph_metrics(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    hwp3_legacy_caps: bool,
    dpi: f64,
) -> Option<(f64, f64, f64)> {
    if let Some(metrics) = crate::renderer::reflow_float_host_line::neutral_anchor_metrics(
        para,
        styles,
        para_style,
        hwp3_legacy_caps,
        dpi,
    ) {
        return Some(metrics);
    }
    // typeset 쪽 empty_paragraph_fallback_line_metrics 와
    // 동일 완화 — 비자리차지(글앞/글뒤/어울림) 앵커 도형·그림만 가진 빈 문단도 한글은
    // 완전한 em 줄박스를 부여한다. 두 장부(판정·그리기)가 같은 규칙을 가져야 렌더 y 와
    // 단 경계가 일치한다.
    let controls_flow_neutral = crate::renderer::empty_host_controls_are_flow_neutral(para);
    // [#7687] 다중 자리차지 host 의 표는 줄 밖(띠)에 놓이므로 host 줄도 완전한 em 줄박스다
    // (합성 H1~H6 정본: 첫 띠 끝 + 21.3px 뒤에 다음 줄).
    let textless_coanchored_host =
        crate::renderer::float_placement::is_textless_coanchored_float_host(para);
    if !crate::renderer::is_single_blank_line_text(&para.text)
        || !(para.controls.is_empty() || controls_flow_neutral || textless_coanchored_host)
        || !para.line_segs.is_empty()
        || (para.char_count == 0 && para.controls.is_empty())
    {
        return None;
    }
    let char_shape_id = para
        .char_shape_id_at(0)
        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))?
        as usize;
    let char_style = styles.char_styles.get(char_shape_id)?;
    let font_size = char_style.font_size;
    if font_size <= 0.0 {
        return None;
    }
    if hwp3_legacy_caps {
        let small_empty_para_max_font = hwpunit_to_px(1000, dpi);
        if font_size > small_empty_para_max_font + 0.1 {
            return None;
        }
        let meaningful_empty_para_min_font = hwpunit_to_px(800, dpi);
        if !char_style.bold && font_size < meaningful_empty_para_min_font - 0.1 {
            return None;
        }
    }
    let line_spacing = para_style.map(|style| style.line_spacing).unwrap_or(160.0);
    let line_spacing_type = para_style
        .map(|style| style.line_spacing_type)
        .unwrap_or(LineSpacingType::Percent);
    // [#8582] 워드 호환 문서의 빈 문단은 끝 표지(영문 슬롯 글꼴)의 배율로 잰 크기다.
    // typeset·height_measurer 의 같은 보정과 맞춰 그리기 y 가 장부와 갈라지지 않게 한다.
    let font_size = crate::renderer::composer::word_compat_empty_paragraph_font_size(
        para,
        styles,
        line_spacing_type,
    )
    .map_or(font_size, |scaled| font_size.max(scaled));
    let (line_height, line_spacing_px) = crate::renderer::corrected_line_metrics(
        0.0,
        0.0,
        font_size,
        line_spacing_type,
        line_spacing,
    );
    Some((line_height, line_spacing_px, font_size))
}

fn numbering_marker_text_style(
    styles: &ResolvedStyleSet,
    para: Option<&Paragraph>,
    first_run: Option<&ComposedTextRun>,
    marker_text: &str,
) -> TextStyle {
    marker_text_style(
        styles,
        marker_end_char_shape_id(para, first_run),
        marker_text,
    )
}

/// 마커가 상속하는 본문 글자 모양: 문단 첫 글자, 없으면 첫 run.
fn marker_body_char_shape_id(para: Option<&Paragraph>, first_run: Option<&ComposedTextRun>) -> u32 {
    para.and_then(|p| {
        p.char_shape_id_at(0)
            .or_else(|| p.char_shapes.first().map(|shape| shape.char_shape_id))
    })
    .or_else(|| first_run.map(|run| run.char_style_id))
    .unwrap_or(0)
}

/// 별도 글자 모양 없는 머리와 '본문 글자 크기 따름' 번호의 상속 원점.
/// 독립 Print에서 본문이 12pt여도 끝 모양이 19pt면 기본 글머리표는 19pt다.
/// 문단이 없을 때만 첫 run으로 내려가며 명시한 머리 글자 모양은 별도로 우선한다.
fn marker_end_char_shape_id(para: Option<&Paragraph>, first_run: Option<&ComposedTextRun>) -> u32 {
    para.and_then(paragraph_end_char_shape_id)
        .unwrap_or_else(|| marker_body_char_shape_id(para, first_run))
}

fn para_float_horz_intersects_column(
    common: &CommonObjAttr,
    width_hu: i32,
    col_area: &LayoutRect,
    dpi: f64,
) -> bool {
    if !matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para) {
        return true;
    }

    let width_px = hwpunit_to_px(width_hu, dpi);
    let h_offset_px = hwpunit_to_px(common.horizontal_offset as i32, dpi);
    let left = match common.horz_align {
        HorzAlign::Left | HorzAlign::Inside => col_area.x + h_offset_px,
        HorzAlign::Center => col_area.x + (col_area.width - width_px) / 2.0 + h_offset_px,
        HorzAlign::Right | HorzAlign::Outside => {
            col_area.x + col_area.width - width_px - h_offset_px
        }
    };
    let right = left + width_px;

    right > col_area.x + 0.5 && left < col_area.x + col_area.width - 0.5
}

fn has_para_topbottom_float_affecting_column(
    para: Option<&Paragraph>,
    col_area: &LayoutRect,
    dpi: f64,
) -> bool {
    para.map(|p| {
        p.controls.iter().any(|ctrl| match ctrl {
            Control::Picture(pic) => {
                !pic.common.treat_as_char
                    && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(pic.common.vert_rel_to, VertRelTo::Para)
                    && {
                        let (width_hu, _) = picture_display_size_hu(pic);
                        para_float_horz_intersects_column(&pic.common, width_hu, col_area, dpi)
                    }
            }
            Control::Shape(shape) => {
                let common = shape.common();
                !common.treat_as_char
                    && matches!(common.text_wrap, TextWrap::TopAndBottom)
                    && matches!(common.vert_rel_to, VertRelTo::Para)
                    && para_float_horz_intersects_column(common, common.width as i32, col_area, dpi)
            }
            _ => false,
        })
    })
    .unwrap_or(false)
}

fn is_treat_as_char_equation_control(ctrl: Option<&Control>) -> bool {
    matches!(ctrl, Some(Control::Equation(eq)) if eq.common.treat_as_char)
}

fn is_caption_cell_context(cell_ctx: Option<&CellContext>) -> bool {
    cell_ctx
        .and_then(|ctx| ctx.path.last())
        .is_some_and(|entry| entry.cell_index == CAPTION_CELL_SENTINEL)
}

/// 저장 줄이 없는 ViewText 표-호스트의 괄호형 단위 문구는, 앞의 대량 공백 advance가
/// 아니라 표의 우측 안쪽 여백에 붙는다. 한/글은 이 문구의 끝을 `table right -
/// padding.right + outer_margin.right`에 둔다.
fn viewtext_table_suffix_label_right(
    para: Option<&Paragraph>,
    comp_line: &ComposedLine,
    x_start: f64,
    dpi: f64,
) -> Option<f64> {
    let para = para?;
    let Control::Table(table) = para.controls.first()? else {
        return None;
    };
    let line_text: String = comp_line.runs.iter().map(|run| run.text.as_str()).collect();
    if !crate::renderer::para_has_no_stored_line_segs(para)
        || !para.text.chars().next().is_some_and(char::is_whitespace)
        || !line_text.trim_start().starts_with('(')
        || !table.common.treat_as_char
        || !matches!(
            table.layout_page_break(),
            crate::model::table::TablePageBreak::RowBreak
        )
        || table.padding.left <= 0
        || table.padding.left != table.padding.right
    {
        return None;
    }
    let table_left = x_start
        + hwpunit_to_px(
            i32::from(table.padding.left) + 2 * i32::from(table.outer_margin_left),
            dpi,
        );
    Some(
        table_left + hwpunit_to_px(table.common.width as i32, dpi)
            - hwpunit_to_px(i32::from(table.padding.right), dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_right), dpi),
    )
}

/// HWP5 원본 LineSeg가 저장한 column-relative 줄 시작점을 일반 본문 줄에 적용한다.
///
/// ParaShape의 margin/indent는 재조판 기본값이고, 원본 LineSeg.column_start는 해당
/// 줄의 확정 좌표다. 다만 cs+sw가 단 너비와 같은 일반 줄에만 적용한다. 그림 어울림,
/// 표 셀, 합성 LineSeg는 각각 별도 좌표계를 사용하므로 caller가 `eligible=false`로
/// 제외해 column_start가 이중 적용되지 않게 한다.
fn stored_line_reaches_column_end(
    column_start: i32,
    segment_width: i32,
    column_width_hu: i32,
) -> bool {
    column_start > 0
        && segment_width > 0
        && column_start
            .saturating_add(segment_width)
            .saturating_sub(column_width_hu)
            .abs()
            <= 200
}

fn authoritative_stored_line_start_px(
    styled_margin_left: f64,
    line_seg: Option<&LineSeg>,
    column_width_hu: i32,
    dpi: f64,
    eligible: bool,
) -> f64 {
    let Some(line_seg) = line_seg else {
        return styled_margin_left;
    };
    let full_width_line = stored_line_reaches_column_end(
        line_seg.column_start,
        line_seg.segment_width,
        column_width_hu,
    );
    let authoritative = line_seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
    if !eligible || !authoritative || !full_width_line {
        return styled_margin_left;
    }

    styled_margin_left.max(hwpunit_to_px(line_seg.column_start, dpi))
}

/// HWP5의 저장 `column_start`를 권위로 해석할 수 있는 출처 경계.
///
/// HWP5-origin HWPX는 컨테이너만 HWPX일 뿐 저장 LINE_SEG는 HWP5 원본의 것이므로
/// 원본 HWP5와 같은 계약을 쓴다. 원본 HWPX까지 넓히면 별도 저장 계약을 침범한다.
fn uses_hwp5_stored_line_start_profile(
    profile: crate::model::provenance::LayoutCompatibilityProfile,
) -> bool {
    profile.hwp5_stored_pagination_layout()
}

fn composed_line_char_end(comp: &ComposedParagraph, line_idx: usize) -> usize {
    if let Some(next) = comp.lines.get(line_idx + 1) {
        return next.char_start;
    }
    let Some(line) = comp.lines.get(line_idx) else {
        return 0;
    };
    line.char_start
        + line
            .runs
            .iter()
            .map(|run| run.source_scalar_count())
            .sum::<usize>()
        + usize::from(line.has_line_break)
}

fn char_pos_in_line(pos: usize, start: usize, end: usize) -> bool {
    if end > start {
        pos >= start && pos < end
    } else {
        pos == start
    }
}

/// [#5727] 이 TAC 위치를 **앞선 빈 composed 줄**이 이미 소유하는가.
///
/// 저장 lineseg 가 TAC 개체에 자기 줄을 배정하면(제어문자만 담아 텍스트 범위가
/// 비는 줄) 그 빈 줄과 다음 줄의 `char_start` 가 같은 텍스트 인덱스로 붕괴한다
/// (제어문자는 `text` 에 없고 `char_offsets` 갭으로만 남는다). 이때 다음 줄이
/// 그 TAC 를 다시 집으면 개체가 다음 줄로 끌려 내려가고, 그 줄 텍스트는 개체
/// 폭만큼 오른쪽에서 시작한다 — 156732636 로고 칸 실측: `노동부` 가 저장
/// horzpos=0 인데 +172px(로고 폭)에서 시작. 빈 줄 소유 TAC 는 다음 줄 귀속에서
/// 제외한다.
fn tac_owned_by_prior_empty_line(comp: &ComposedParagraph, line_idx: usize, pos: usize) -> bool {
    if line_idx == 0 {
        return false;
    }
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    // 현재 줄이 **텍스트 줄**일 때만 적용 — 빈 줄 연쇄(빈 문단 + TAC 여러 개,
    // 59043 p12 실측)는 기존 반복-빈-줄 기제가 소유를 배정하므로 건드리지 않는다.
    if line.char_start != pos || line.runs.is_empty() {
        return false;
    }
    comp.lines
        .get(line_idx - 1)
        .is_some_and(|prev| prev.runs.is_empty() && prev.char_start == pos)
}

fn line_has_tac_control(comp: &ComposedParagraph, line_idx: usize) -> bool {
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    let start = line.char_start;
    let end = comp
        .lines
        .get(line_idx + 1)
        .map(|next| next.char_start)
        .unwrap_or(usize::MAX);
    comp.tac_controls
        .iter()
        .any(|(pos, _, _)| char_pos_in_line(*pos, start, end))
}

fn line_has_strict_tac_control(
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> bool {
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    let start = line.char_start;
    let end = composed_line_char_end(comp, line_idx);
    end > start
        && tac_offsets_px
            .iter()
            .any(|(pos, _, _)| *pos >= start && *pos < end)
}

fn line_has_strict_equation_tac_control(
    para: Option<&Paragraph>,
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> bool {
    let Some(para) = para else {
        return false;
    };
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    let start = line.char_start;
    let end = composed_line_char_end(comp, line_idx);
    end > start
        && tac_offsets_px.iter().any(|(pos, _, ci)| {
            *pos >= start && *pos < end && is_treat_as_char_equation_control(para.controls.get(*ci))
        })
}

fn line_is_leading_empty_equation_tac_guide(
    para: Option<&Paragraph>,
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> bool {
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    let Some(next) = comp.lines.get(line_idx + 1) else {
        return false;
    };
    line.runs.is_empty()
        && line.char_start == next.char_start
        && !line_has_strict_tac_control(comp, tac_offsets_px, line_idx)
        && line_has_strict_equation_tac_control(para, comp, tac_offsets_px, line_idx + 1)
}

/// [#1925 추출] `layout_empty_runs_line` 줄-스코프 스칼라 입력 묶음.
#[derive(Clone, Copy)]
struct EmptyRunsLineVars {
    alignment: crate::model::style::Alignment,
    available_width: f64,
    /// 정렬 전 본문 시작점. 목록 마커와 줄 앞 접두 영역을 개체도 공유한다.
    content_start_x: f64,
    x_start: f64,
    /// 이 줄 끝의 문서 char 좌표 (원본: char_offset)
    line_char_end: usize,
    y: f64,
    baseline: f64,
    /// 텍스트 표시용 축소 전 줄 상자의 개체 정렬 기준선.
    object_baseline: f64,
    raw_lh: f64,
    runs_all_whitespace: bool,
    max_fs: f64,
    line_spacing_px: f64,
    /// para_topbottom_line_vpos_base.is_some()
    has_topbottom_vpos_base: bool,
    is_last_line_of_para: bool,
    defer_empty_line_control_marker: bool,
    line_flow_height: f64,
    section_index: usize,
    para_index: usize,
    /// [#5727] composed 줄 인덱스 — 경계 TAC 자기-줄 판정에 사용.
    line_idx: usize,
}
/// [#2003] run 방출 루프의 줄-간 캐리오버 묶음 (Copy 스칼라 9종) — 값 전달 + 반환.
#[derive(Clone, Copy)]
struct RunEmitState {
    x: f64,
    y: f64,
    char_offset: usize,
    emitted_inline_slots: usize,
    run_char_pos: usize,
    inline_tab_cursor_render: usize,
    pending_right_tab_render: Option<PendingTab>,
    pending_right_leader_digit_render: bool,
    current_line_reserved_tac_picture_height: Option<f64>,
}

/// [#2067] TAC 그림 배치의 줄-스코프 스칼라 입력 묶음.
#[derive(Clone, Copy)]
struct TacPictureLineVars {
    run_char_pos: usize,
    x: f64,
    y: f64,
    object_baseline: f64,
    raw_lh: f64,
    section_index: usize,
    para_index: usize,
}

/// [#2067] 빈 runs 줄 TAC 수식 인라인 배치의 줄-스코프 스칼라 입력 묶음.
#[derive(Clone, Copy)]
struct EquationTacLineVars {
    line_idx: usize,
    /// 호출자가 원시 슬롯/현재 프레임으로 이 줄의 제어문을 이미 확정했다.
    owned_control_row: bool,
    /// 이 문단에서 배치하는 마지막 줄 인덱스 상한 (원본: end)
    line_end: usize,
    alignment: crate::model::style::Alignment,
    available_width: f64,
    margin_left: f64,
    effective_margin_left: f64,
    indent: f64,
    effective_col_x: f64,
    y: f64,
    baseline: f64,
    mixed_object_center: Option<f64>,
    line_height: f64,
    line_spacing_px: f64,
    col_area_y: f64,
    col_bottom: f64,
    /// 이 줄 끝의 문서 char 좌표 (원본: char_offset)
    line_char_end: usize,
    is_last_line_of_para: bool,
    defer_empty_line_control_marker: bool,
    equation_tac_extra_rows: usize,
    section_index: usize,
    para_index: usize,
}

/// [#2003] run 방출 루프의 줄-스코프 읽기 스칼라 묶음.
#[derive(Clone, Copy)]
struct RunEmitVars<'a> {
    stored_tac_assignment: bool,
    trailing_space_limit: usize,
    natural_prefix_runs: usize,
    body_field_runs: &'a [bool],
    space_compressions: Option<&'a [Option<crate::renderer::space_compression::SpaceCompression>]>,
    baseline: f64,
    /// 같은 줄의 그림·도형이 공유하는 줄 상자 기준선.
    object_baseline: f64,
    /// 저장 줄 중심과 문자 기준선이 다른 인라인 표 줄이다.
    centered_inline_table_baseline: bool,
    /// 가운데 정렬 문단의 저장 정렬점. 문자와 수식은 각 논리 상자를 이 점에 맞춘다.
    stored_equation_center: Option<f64>,
    raw_lh: f64,
    alignment: crate::model::style::Alignment,
    auto_left_tab_position: Option<f64>,
    auto_tab_right: bool,
    available_width: f64,
    text_start_offset: f64,
    end: usize,
    extra_char_sp: f64,
    extra_dash_sp: f64,
    dash_extra_by_run: Option<&'a [f64]>,
    extra_word_sp: f64,
    has_tabs: bool,
    tab_origin_shift: f64,
    horizontal_shaping_initial_lane: bool,
    is_last_line_of_para: bool,
    line_height: f64,
    line_idx: usize,
    line_spacing_px: f64,
    max_fs: f64,
    runs_all_whitespace: bool,
    start_line: usize,
    tab_width: f64,
    section_index: usize,
    para_index: usize,
}

// [#2510] 종전 `receipt_date_stamp_shift_px`(#2020) 제거 — 접수증 ㊞ 를
// "한컴 공백 0.42em" 가정으로 −21px 이동시키던 보정. 실측(무신축 래더)
// space=0.505em 균일이라 가정이 허구였고, 실체는 구 HY 테이블의 글자
// 과대폭(+20px)을 도장 위치에서만 상쇄하던 것 — #2430 실측 메트릭 교정으로
// 불필요·유해(㊞ 오라클 −15px)해져 제거. 제거+교정 시 ㊞ = 오라클 +6.2px,
// issue_2020 도장 정렬 핀 4/4 유지 (PR #2510 코멘트 5017316669 실측).

/// 한글과 영문·숫자가 직접 맞닿을 때만 한글 크기의 1/4을
/// 전진한다. 문자나 공백을 삽입하지 않아 원문 위치와 양쪽 정렬의 공백 수를 보존한다.
fn automatic_run_gap(
    left: Option<&ComposedTextRun>,
    right: &ComposedTextRun,
    para: Option<&Paragraph>,
    char_pos: usize,
    style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    styles: &ResolvedStyleSet,
) -> f64 {
    let Some(style) = style.filter(|s| s.auto_space_kr_en || s.auto_space_kr_num) else {
        return 0.0;
    };
    let Some(left) = left else {
        return 0.0;
    };
    if left.inserted_control_text || right.inserted_control_text {
        return 0.0;
    }
    let Some((a, b)) = left.text.chars().next_back().zip(right.text.chars().next()) else {
        return 0.0;
    };
    let offsets = para.map_or(&[][..], |p| p.char_offsets.as_slice());
    style.automatic_gap(a, b, offsets, char_pos, |before| {
        (if before { left } else { right }).line_box_font_size(styles)
    })
}

/// [#1925 추출] `estimate_line_run_widths` 결과 — est 사전 폭 추정 산출물.
struct LineWidthEst {
    /// 선두 공백을 따로 배치해도 같은 원문 위치에 간격을 적용한다.
    automatic_gaps: Vec<(usize, f64)>,
    /// 자동 줄바꿈 경계의 간격은 앞줄의 양쪽 정렬에서만 예약한다.
    wrap_gap: f64,
    /// 추정 종료 x (초기값 기준 누적 점유 폭 계산용)
    est_x: f64,
    /// 추정에 포함된 tac 개체 폭 합
    included_tac_width: f64,
}
fn tac_offsets_for_line(
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> Vec<(usize, f64, usize)> {
    let Some(line) = comp.lines.get(line_idx) else {
        return Vec::new();
    };
    let start = line.char_start;
    let end = composed_line_char_end(comp, line_idx);
    // [#6754] 폭이 0 인 줄은 `char_pos_in_line` 이 TAC 를 **하나만** 소유하게 한다.
    // 글자 없이 TAC 개체만 담은 **한 줄짜리** 문단은 그 개체들이 모두 같은 줄에
    // 나란히 놓이는데(저장 사다리도 같은 `vpos` 를 적는다), 그 규칙 때문에 둘째부터
    // 어느 줄에도 안 실려 그려지지 않았다 — 156585314 3쪽: 그림(pos 0)만 그려지고
    // 4×8 표(pos 1)가 사라진다.
    let single_empty_line = comp.lines.len() == 1 && end <= start;
    tac_offsets_px
        .iter()
        .copied()
        .filter(|(pos, _, _)| {
            (single_empty_line || char_pos_in_line(*pos, start, end))
                // [#5727] 앞선 빈 줄(개체 자기 줄)이 소유한 경계 TAC 는 제외
                && !tac_owned_by_prior_empty_line(comp, line_idx, *pos)
        })
        .collect()
}

/// 본문과 글상자 개체가 공유하는 가운데 정렬의 말미 공백 수용 조건.
pub(crate) fn center_alignment_excludes_trailing_space(
    alignment: Alignment,
    line: &ComposedLine,
    last_inline_object_pos: Option<usize>,
    is_last_line: bool,
    stored_geometry_source: bool,
) -> bool {
    alignment == Alignment::Center
        && (is_last_line || !stored_geometry_source || last_inline_object_pos.is_some())
        && (last_inline_object_pos.is_some()
            || line
                .runs
                .iter()
                .any(|run| run.text.chars().any(|character| character != ' ')))
}

/// 정렬 폭 산정에 사용할 줄 단위 TAC 집합.
///
/// 기본 줄 범위는 [`tac_offsets_for_line`]과 동일하게 엄격한 반열림 구간이다. 다만
/// 실제 렌더 경로(`emit_line_runs`)는 문단 마지막 run 또는 명시 줄바꿈의 마지막 run
/// 끝에 놓인 TAC를 현재 줄에 방출한다. 그 TAC를 폭 계산에서 제외하면 Center/Right
/// 정렬의 시작점만 그림 폭만큼 어긋난다 (#3257).
///
/// 다음 composed line이 정확히 같은 run 끝 위치에서 시작하면 그 TAC는 다음 줄 선두다.
/// #1219의 줄 경계 수식 중복·폭 오포함을 막기 위해 이 경우에는 추가하지 않는다.
/// [#5820 → Issue #6173] 오른쪽/가운데 정렬이 폭에서 제외할 **줄 말미 공백** 폭 (px).
///
/// 말미 공백이 서로 다른 글꼴·글자 크기의 run 경계를 넘을 수 있으므로, 전체 공백을
/// 마지막 run 의 style 로 재측정하지 않고 뒤에서부터 각 run 의 실제 style 폭을 더한다.
///
/// **[Issue #6173] 자리차지(TAC) 개체 앞 공백은 말미 공백이 아니다.** 인라인 개체는
/// run 을 쪼개지 않고 run 안 char 위치에 놓이므로 `[그림A][공백4][그림B][공백2]` 가
/// 공백 6칸짜리 run **하나**로 합성된다. run 만 보고 뒤에서 공백을 세면 그림 사이 4칸까지
/// 말미로 걷어내 오른쪽 앵커가 그만큼(26.7px) 우측으로 밀리고, 마지막 그림이 글상자
/// 우단을 넘어 잘린다(156740495 2쪽). 줄의 **마지막 개체 위치 뒤** 공백만 말미다.
///
/// - `last_inline_object_pos`: 이 줄이 소유한 TAC 개체 중 마지막 것의 절대 char 위치.
///   개체가 없으면 `None` — 종전 동작 그대로.
/// - `stop_on_underline`: 밑줄 친 말미 공백에서 멈춘다(가운데 정렬 전용 규칙). 마지막 개체에
///   바로 붙은 공백은 예외다.
/// - `measure_width`: 총 글줄 폭을 계산한 것과 같은 정밀도의 측정 함수.
pub(crate) fn trailing_space_width_after_last_inline_object(
    line: &ComposedLine,
    last_inline_object_pos: Option<usize>,
    styles: &ResolvedStyleSet,
    stop_on_underline: bool,
    measure_width: fn(&str, &TextStyle) -> f64,
) -> f64 {
    let run_chars = |r: &crate::renderer::composer::ComposedTextRun| -> usize {
        if r.inserted_control_text && r.char_overlap.is_none() {
            0
        } else if r.char_overlap.is_some() {
            let chars: Vec<char> = r.text.chars().collect();
            crate::renderer::composer::char_overlap_advance_units(&chars)
        } else {
            r.text.chars().count()
        }
    };
    let mut run_end_pos = line.char_start + line.runs.iter().map(run_chars).sum::<usize>();
    let mut width = 0.0;
    for run in line.runs.iter().rev() {
        let run_char_count = run_chars(run);
        let run_start_pos = run_end_pos.saturating_sub(run_char_count);
        // 자동번호의 원모델 공백은 치환 뒤 가시 글자다. 정렬 폭에서도 실제 표시
        // 문자열을 보고 말미 공백만 제외해야 번호가 글상자 우단 밖으로 밀리지 않는다.
        let mut trailing_spaces = effective_text_for_metrics(run)
            .chars()
            .rev()
            .take_while(|c| *c == ' ')
            .count();
        if let Some(obj_pos) = last_inline_object_pos {
            // 마지막 개체 뒤로 자른다 — 개체 자리 이전 공백은 콘텐츠다.
            let floor = obj_pos.max(run_start_pos);
            trailing_spaces = trailing_spaces.min(run_end_pos.saturating_sub(floor));
        }
        if trailing_spaces == 0 {
            break;
        }
        let ts = run.text_style(styles);
        // 마지막 개체 바로 뒤의 공백은 밑줄이 있어도 정렬 폭에 들지 않는다. 밑줄은 그 공백까지
        // 그려진다(문서 #848 18쪽: 그림 세 장과 밑줄 공백, 한/글 2020 Print 는 그림만 가운데 둔다).
        let follows_object =
            last_inline_object_pos == Some(run_end_pos.saturating_sub(trailing_spaces));
        if stop_on_underline
            && !follows_object
            && ts.underline != crate::renderer::UnderlineType::None
        {
            break;
        }
        // 글자 배치가 소비하는 비반올림 폭과 같은 값으로 빼야 공백 유무가 원점을 바꾸지 않는다.
        width += estimate_text_width_exact(&" ".repeat(trailing_spaces), &ts);
        if trailing_spaces != run_char_count {
            break;
        }
        run_end_pos = run_start_pos;
    }
    width
}

/// 마지막 개체 앞의 공백은 내부 공백이다. 개체가 없으면 기존 말미 공백 수를 제한하지 않는다.
fn trailing_space_limit_after_last_inline_object(
    line: &ComposedLine,
    last_inline_object_pos: Option<usize>,
) -> usize {
    last_inline_object_pos.map_or(usize::MAX, |pos| {
        let end = line.char_start
            + line
                .runs
                .iter()
                .map(|run| {
                    if run.char_overlap.is_some() {
                        let chars: Vec<char> = run.text.chars().collect();
                        crate::renderer::composer::char_overlap_advance_units(&chars)
                    } else {
                        run.text.chars().count()
                    }
                })
                .sum::<usize>();
        end.saturating_sub(pos)
    })
}

fn tac_offsets_for_line_width(
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> Vec<(usize, f64, usize)> {
    let mut offsets = tac_offsets_for_line(comp, tac_offsets_px, line_idx);
    let Some(line) = comp.lines.get(line_idx) else {
        return offsets;
    };
    if line.runs.is_empty() {
        return offsets;
    }

    let run_end = line.char_start
        + line
            .runs
            .iter()
            .map(|run| run.source_scalar_count())
            .sum::<usize>();
    let is_last_line = comp.lines.get(line_idx + 1).is_none();
    let next_starts_at_run_end = comp
        .lines
        .get(line_idx + 1)
        .is_some_and(|next| next.char_start == run_end);
    let emits_trailing_tac = (is_last_line || line.has_line_break) && !next_starts_at_run_end;
    if !emits_trailing_tac {
        return offsets;
    }

    for offset @ (pos, _, _) in tac_offsets_px.iter().copied() {
        if pos == run_end && !offsets.iter().any(|(_, _, ci)| *ci == offset.2) {
            offsets.push(offset);
        }
    }
    offsets
}

fn repeated_empty_tac_line_offset(
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
) -> Option<Vec<(usize, f64, usize)>> {
    let line = comp.lines.get(line_idx)?;
    if !line.runs.is_empty() {
        return None;
    }

    let start = line.char_start;
    let repeated_empty_line_count = comp
        .lines
        .iter()
        .filter(|candidate| candidate.runs.is_empty() && candidate.char_start == start)
        .count();
    if repeated_empty_line_count <= 1 {
        return None;
    }

    let line_ordinal = comp
        .lines
        .iter()
        .take(line_idx)
        .filter(|candidate| candidate.runs.is_empty() && candidate.char_start == start)
        .count();
    let line_tac_sequence = tac_offsets_px
        .iter()
        .copied()
        .filter(|(pos, _, _)| *pos >= start && *pos < start + repeated_empty_line_count)
        .collect::<Vec<_>>();

    // 텍스트 없는 HWP 문단은 LINE_SEG 여러 줄이 같은 text_start 를 가질 수 있다.
    // TAC가 빈 줄보다 적으면 앞 줄부터 하나씩만 귀속하고, 나머지 guide 줄에는
    // 이미 귀속한 개체를 되풀이해 그리지 않는다. TAC 수와 빈 줄 수가 정확히
    // 같은 기존 사례도 같은 순서 배정으로 보존된다.
    if !line_tac_sequence.is_empty() && line_tac_sequence.len() <= repeated_empty_line_count {
        // 후보가 모자란 뒤쪽 guide 줄도 `Some(vec![])`으로 명시해야 한다. `None`을
        // 반환하면 호출자가 기본 줄-범위 집합으로 되돌아가 같은 TAC를 재배정한다.
        Some(
            line_tac_sequence
                .get(line_ordinal)
                .copied()
                .into_iter()
                .collect(),
        )
    } else {
        None
    }
}

pub(super) fn note_marker_from_control(
    ctrl: Option<&Control>,
    fallback_number: u16,
) -> crate::renderer::note_marker::FormattedMarker {
    match ctrl {
        Some(Control::Footnote(footnote)) => crate::renderer::note_marker::formatted(
            &footnote.paragraphs,
            crate::model::control::AutoNumberType::Footnote,
            fallback_number,
            footnote.number_shape,
            footnote.before_decoration_letter,
            footnote.after_decoration_letter,
        ),
        Some(Control::Endnote(endnote)) => crate::renderer::note_marker::formatted(
            &endnote.paragraphs,
            crate::model::control::AutoNumberType::Endnote,
            fallback_number,
            endnote.number_shape,
            endnote.before_decoration_letter,
            endnote.after_decoration_letter,
        ),
        _ => crate::renderer::note_marker::FormattedMarker {
            text: format!("{})", fallback_number),
            language_index: 1,
        },
    }
}

pub(super) fn note_marker_text_from_control(
    ctrl: Option<&Control>,
    fallback_number: u16,
) -> String {
    note_marker_from_control(ctrl, fallback_number).text
}

fn is_leading_note_marker_rendered_as_prefix(
    para: Option<&Paragraph>,
    control_index: usize,
    line_idx: usize,
    start_line: usize,
    marker_pos: usize,
    line_char_start: usize,
) -> bool {
    line_idx == start_line
        && start_line == 0
        && marker_pos == line_char_start
        && matches!(
            para.and_then(|p| p.controls.get(control_index)),
            Some(Control::Endnote(_) | Control::Footnote(_))
        )
}

fn line_tac_picture_or_shape_height(
    para: Option<&Paragraph>,
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
    dpi: f64,
) -> Option<f64> {
    let para = para?;
    tac_offsets_for_line(comp, tac_offsets_px, line_idx)
        .iter()
        .find_map(|(_, _, ci)| {
            para.controls
                .get(*ci)
                .and_then(|ctrl| crate::renderer::tac_object_flow_height_px(ctrl, dpi))
        })
}

fn text_line_is_picture_lead_in(
    para: Option<&Paragraph>,
    comp: &ComposedParagraph,
    tac_offsets_px: &[(usize, f64, usize)],
    line_idx: usize,
    raw_lh: f64,
    max_fs: f64,
    dpi: f64,
) -> bool {
    if max_fs <= 0.0 || raw_lh <= max_fs * 2.0 {
        return false;
    }
    let Some(line) = comp.lines.get(line_idx) else {
        return false;
    };
    if line.runs.iter().all(|run| run.text.trim().is_empty())
        || line_tac_picture_or_shape_height(para, comp, tac_offsets_px, line_idx, dpi).is_some()
    {
        return false;
    }
    let Some(next) = comp.lines.get(line_idx + 1) else {
        return false;
    };
    if !next.runs.iter().all(|run| run.text.trim().is_empty()) {
        return false;
    }
    line_tac_picture_or_shape_height(para, comp, tac_offsets_px, line_idx + 1, dpi)
        .map(|height| (raw_lh - height).abs() <= 8.0)
        .unwrap_or(false)
}

fn has_treat_as_char_picture_or_shape(para: Option<&Paragraph>) -> bool {
    para.map(|para| {
        para.controls.iter().any(|ctrl| {
            matches!(
                ctrl,
                Control::Picture(pic) if pic.common.treat_as_char
            ) || matches!(
                ctrl,
                Control::Shape(shape) if shape.common().treat_as_char
            )
        })
    })
    .unwrap_or(false)
}

fn is_blank_spacer_line(
    para: Option<&Paragraph>,
    is_endnote_virtual_para: bool,
    runs_all_whitespace: bool,
    line_tac_offsets: &[(usize, f64, usize)],
) -> bool {
    if !runs_all_whitespace || !line_tac_offsets.is_empty() {
        return false;
    }
    is_endnote_virtual_para || para.map(|p| p.controls.is_empty()).unwrap_or(false)
}

fn is_equation_only_tac_line(
    para: Option<&Paragraph>,
    runs_all_whitespace: bool,
    line_tac_offsets: &[(usize, f64, usize)],
) -> bool {
    let Some(para) = para else {
        return false;
    };
    runs_all_whitespace
        && !line_tac_offsets.is_empty()
        && line_tac_offsets
            .iter()
            .all(|(_, _, ci)| is_treat_as_char_equation_control(para.controls.get(*ci)))
}

fn tac_picture_label_extra_px(
    runs_all_whitespace: bool,
    raw_line_height: f64,
    reserved_picture_height: Option<f64>,
    max_font_size: f64,
    line_spacing_px: f64,
) -> f64 {
    let Some(pic_h) = reserved_picture_height else {
        return 0.0;
    };
    if runs_all_whitespace || max_font_size <= 0.0 {
        return 0.0;
    }
    if (raw_line_height - pic_h).abs() > 4.0 || raw_line_height <= max_font_size * 2.0 {
        return 0.0;
    }
    max_font_size + line_spacing_px.max(0.0)
}

/// [#6575] TAC 개체를 baseline 에 앉힐 때 쓰는 **개체 상자 전체 높이**(px).
///
/// 종전에는 그림 높이만으로 `y + baseline - pic_h` 를 잡았다. 그런데 위/아래 캡션이
/// 붙은 그림은 저장 줄이 **그림 + 캡션 간격 + 캡션**을 통째로 예약하므로, 그림만
/// 바닥맞춤하면 캡션 높이만큼 아래로 내려간다.
///
/// 실측 `156489219` 5쪽 `pi=43`(한글 2024 오라클):
///
/// ```text
/// y=233.7  baseline=240.7  pic_h=205.7  raw_lh=283.1  caption=Bottom(spacing 850, 3문단)
///   종전:  233.7 + 240.7 - 205.7            = 268.7   (한/글 233.7 대비 +35.0px)
///   상자:  (233.7 + 240.7 - 283.1).max(233.7) = 233.7  ✔
/// ```
///
/// 상자가 baseline 보다 크면 기존 `.max(y)` 클램프가 그대로 줄 상단을 준다 — 한컴이
/// 이런 줄에서 개체를 줄 상단에 붙이는 동작과 같은 답이다.
///
/// 좌/우 캡션은 폭을 늘릴 뿐 높이를 늘리지 않으므로 세로 방향(Top/Bottom)만 센다.
fn tac_object_box_height_px(object_h: f64, caption: &Option<Caption>, dpi: f64) -> f64 {
    let Some(cap) = caption else {
        return object_h;
    };
    if !matches!(
        cap.direction,
        CaptionDirection::Top | CaptionDirection::Bottom
    ) || cap.paragraphs.is_empty()
    {
        return object_h;
    }
    let caption_h = crate::renderer::composer::caption_height_px(caption, dpi);
    if caption_h <= 0.0 {
        return object_h;
    }
    object_h + hwpunit_to_px(i32::from(cap.spacing), dpi) + caption_h
}

/// [#6603] 글자처럼 그림의 바깥 여백(px) — (왼쪽, 오른쪽, 위, 아래).
///
/// 한/글은 여백을 포함한 상자를 줄 안에 놓고 잉크를 상자의 (왼쪽 여백, 위 여백)
/// 안쪽에 그린다. 줄 안 폭과 baseline 에 앉히는 높이는 상자로 세고, ImageNode 는
/// 잉크 크기로 낸다. 실측(samples↔pdf 215문서): 사방 3.01mm 여백의 빈 문단 TAC
/// 그림이 왼쪽·양쪽 정렬에서 (−11.33, −11.22)px, 가운데 정렬에서 (0, −11.22)px
/// 어긋났다 — 가운데는 좌우 여백이 같아 x 가 상쇄된다 (hwp3-sample14-hwp5 3쪽 pi=29).
pub(crate) fn tac_picture_outer_margins_px(
    pic: &crate::model::image::Picture,
    dpi: f64,
) -> (f64, f64, f64, f64) {
    tac_object_outer_margins_px(&pic.common, dpi)
}

/// [#6606] 글자처럼 개체(그림·도형·묶음 공통)의 바깥 여백(px) — (왼쪽, 오른쪽, 위, 아래).
/// 도형도 같은 상자 규칙을 따른다: `draw-group` 의 글자처럼 묶음(좌우 3.20mm)은 자식
/// 그림 10장이 전부 왼쪽 여백만큼(−12.05px) 왼쪽에 그려졌다.
pub(crate) fn tac_object_outer_margins_px(
    common: &crate::model::shape::CommonObjAttr,
    dpi: f64,
) -> (f64, f64, f64, f64) {
    let m = &common.margin;
    (
        hwpunit_to_px(i32::from(m.left), dpi),
        hwpunit_to_px(i32::from(m.right), dpi),
        hwpunit_to_px(i32::from(m.top), dpi),
        hwpunit_to_px(i32::from(m.bottom), dpi),
    )
}

fn tac_picture_label_extra_for_line(
    _cell_ctx: Option<&CellContext>,
    runs_all_whitespace: bool,
    raw_line_height: f64,
    reserved_picture_height: Option<f64>,
    max_font_size: f64,
    line_spacing_px: f64,
) -> f64 {
    // #1352/#1486: "TAC picture + 실제 텍스트" 줄은 한컴 PDF 기준
    // picture와 텍스트가 같은 세로 위치에 놓인다. label 보정은 TAC-only 라인에만 남긴다.
    if !runs_all_whitespace {
        return 0.0;
    }
    tac_picture_label_extra_px(
        runs_all_whitespace,
        raw_line_height,
        reserved_picture_height,
        max_font_size,
        line_spacing_px,
    )
}

/// [#6844] 런 **안**에 오른쪽/가운데 탭이 있는 런의 bbox 를 **문자 위치에 맞춘다.**
///
/// `pending_right_tab_render` 는 런이 탭으로 **끝날 때**만 서므로(정렬 대상이 다음 런에
/// 있는 교차-run 형상), 한컴 목차가 흔히 쓰는 `"\t8"`(탭 + 쪽번호를 한 런에) 형상은
/// 그 경로를 안 탄다. 그런 런은 `layout_positions` 가 이미 오른쪽 정렬된 자리를 담는데
/// **bbox 폭만 `estimate_text_width` 값(탭 스톱까지)으로 남아** 글리프가 자기 상자
/// **밖**에 그려졌다.
///
/// ```text
///   30269 목차 4번째 줄   런 "\t8"  x=595.4
///     bbox   595.4 .. 673.4   (w=78.0)
///     글리프 683.9 .. 693.7   ← 상자 밖. 형제 줄들도 693.7 에서 끝난다.
/// ```
///
/// 이 런은 탭 뒤가 **가시문자로 끝나므로** 마지막 문자 경계가 곧 잉크의 끝이다. 폭을
/// 거기에 맞추면 bbox·장식·리더·문자 위치가 하나의 값을 공유한다.
///
/// 대상은 코퍼스 실측으로 좁혔다 — 우/가운데 스톱에 걸리는 **런의 마지막 탭**이고 그 런이
/// **줄의 마지막**인 형상(중간탭 9,923건 중 2,556건; 그중 998건이 글리프가 상자 밖).
///
/// ⚠ 문자 위치 자체를 옮기지는 않는다. 교차-run 경로의 `effective_pos` 변환을 그대로
/// 가져와 재정렬해 봤더니 34건이 움직였고 그중 `3142535`(별지 5 징수결정액통지서)의
/// 글자가 `x=671.4 → 1000.1` 로 **용지(793.7) 밖**으로 나갔다. 이 런들의 위치는 이미
/// 기존 기계가 정하고 있고, 그 계약은 이 이슈의 범위가 아니다.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_intra_run_right_tab(
    run_text: &str,
    full_width: f64,
    layout_positions: Option<Vec<f64>>,
    text_style: &TextStyle,
    tab_extended: &[[u16; 7]],
    inline_tab_base: usize,
    tab_stops: &[TabStop],
    tab_width: f64,
    auto_tab_right: bool,
    available_width: f64,
) -> (f64, Option<Vec<f64>>) {
    let chars: Vec<char> = run_text.chars().collect();
    let Some(tab_idx) = chars.iter().rposition(|c| *c == '\t') else {
        return (full_width, layout_positions);
    };
    if chars[tab_idx + 1..]
        .iter()
        .collect::<String>()
        .trim()
        .is_empty()
    {
        return (full_width, layout_positions);
    }
    // inline_tabs 가 LEFT 를 명시하면 대상이 아니다 (`resolve_last_tab_pending` 과 같은 규칙).
    let tab_ordinal = chars[..tab_idx].iter().filter(|c| **c == '\t').count();
    let inline_idx = inline_tab_base + tab_ordinal;
    // [#7170] 자리표는 저장 데이터가 아니다 — 위와 같은 규칙으로 건너뛴다.
    if tab_extended
        .get(inline_idx)
        .is_some_and(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext))
    {
        match ((tab_extended[inline_idx][2] >> 8) & 0xFF) as u8 {
            2 | 3 => {}
            _ => return (full_width, layout_positions),
        }
    }
    // ⚠ `layout_positions` 는 **그대로 돌려준다.** 소비자(`replay_positions_for`)는
    // `None` 이면 style 로 같은 배열을 다시 계산하므로, 여기서 채워 넣어도 값은 같지만
    // "positions 가 있는가"로 갈리는 하류 분기가 움직인다(골든 SVG clip 폭이
    // `642.5333333333334 → …35` 로 흔들렸다). 폭만 고친다.
    let ink_end = match layout_positions.as_deref() {
        Some(positions) if positions.len() == chars.len() + 1 => positions[chars.len()],
        None => {
            let computed = compute_char_positions(run_text, text_style);
            if computed.len() != chars.len() + 1 {
                return (full_width, layout_positions);
            }
            computed[chars.len()]
        }
        _ => return (full_width, layout_positions),
    };
    let before: String = chars[..tab_idx].iter().collect();
    let w_before = estimate_text_width(&before, text_style);
    let abs_before = text_style.line_x_offset + w_before;
    let tw = if tab_width > 0.0 { tab_width } else { 48.0 };
    let (_tab_pos, tab_type, _fill_type) = find_next_tab_stop(
        abs_before,
        tab_stops,
        tw,
        auto_tab_right,
        available_width,
        text_style.text_start_offset,
    );
    if tab_type != 1 && tab_type != 2 {
        return (full_width, layout_positions);
    }
    // 두 값이 실질적으로 같으면 손대지 않는다 — 부동소수 잡음으로 골든을 흔들지 않는다.
    if !ink_end.is_finite() || ink_end < 0.0 || (ink_end - full_width).abs() <= 0.05 {
        return (full_width, layout_positions);
    }
    (ink_end, layout_positions)
}

/// 우측/가운데 탭 정렬 단위의 폭(px).
///
/// 탭 직후 run(`start`)부터 `\t` 를 포함하지 않는 연속 run 들의 `estimate_text_width` 합산.
/// composer(`split_runs_by_lang` / `split_by_char_shapes`)가 char-shape·스크립트 경계로 run 을
/// 쪼개므로(예: `"Ctrl+(회색)5"` → `["Ctrl+(", "회색)", "5"]`), 탭 직후 한 개 run 폭만 쓰면
/// 나머지 run 이 탭스톱 우측으로 흘러넘친다 (Issue #842, 결함 #4).
#[allow(clippy::too_many_arguments)]
pub(crate) fn right_tab_block_width(
    runs: &[crate::renderer::composer::ComposedTextRun],
    start: usize,
    styles: &ResolvedStyleSet,
    default_tab_width: f64,
    tab_stops: &[TabStop],
    auto_tab_right: bool,
    available_width: f64,
    para: Option<&Paragraph>,
    line_start: usize,
) -> f64 {
    let mut w = 0.0;
    for r in runs.iter().skip(start) {
        if r.text.contains('\t') {
            break;
        }
        if let Some(overlap) = &r.char_overlap {
            w += crate::renderer::char_overlap::advance(&r.text, overlap, &r.text_style(styles));
            continue;
        }
        let mut ts = r.text_style(styles);
        ts.default_tab_width = default_tab_width;
        ts.tab_stops = tab_stops.to_vec();
        ts.auto_tab_right = auto_tab_right;
        ts.available_width = available_width;
        // [Task #874] text_start_offset 은 right_tab_block_width 가 측정만 하므로
        // 영향 없음 — 0 그대로.
        w += estimate_text_width_exact(effective_text_for_metrics(r), &ts);
    }
    let start_pos = line_start
        + runs
            .iter()
            .take(start)
            .map(|run| run.text.chars().count())
            .sum::<usize>();
    let end_pos = start_pos
        + runs
            .iter()
            .skip(start)
            .take_while(|run| !run.text.contains('\t'))
            .map(|run| run.text.chars().count())
            .sum::<usize>();
    w + right_tab_fields::tail_space(para, start_pos..end_pos, styles)
}

/// [Issue #6179] 오른쪽 탭 뒤에 오는 **자리차지(TAC) 개체**까지 포함한 정렬 블록 폭.
///
/// `auto_tab_right` 오른쪽 탭은 "탭 뒤 블록의 **오른쪽 변**을 우단에 맞춘다"는 뜻이고,
/// 그 되밀기 폭은 `text_measurement` 가 탭 뒤 **글자**만 재서 구한다. 그런데 run 은
/// TAC 개체 위치에서 조각으로 쪼개져 측정되므로, 탭 바로 뒤가 개체면 측정 대상 조각에
/// 남는 글자가 없어 되밀기 폭이 0 이 된다 → 개체의 **왼쪽** 변이 우단에 놓여, 개체는
/// 정확히 제 폭만큼 우측(용지 밖)으로 밀린다.
///
/// 여기서 탭 뒤 잔여 글자 폭 + 탭 뒤 TAC 개체 폭을 합해
/// `right_tab_block_width_override` 로 주입한다. 탭 뒤에 또 탭이 있으면
/// (`has_more_tabs_after`) 측정 쪽이 override 를 쓰지 않으므로 `None` 을 돌려준다.
///
/// - `run_chars`: run 전체 문자열 (조각이 아니라 run 단위 — 탭 뒤 잔여가 다음 조각에
///   있을 수 있다)
/// - `tab_rel`: run 안 마지막 탭의 문자 인덱스
/// - `run_tacs`: run 안 TAC 목록 `(rel_pos, width_px, control_index)`
fn right_tab_block_width_with_tac(
    run_chars: &[char],
    tab_rel: usize,
    run_tacs: &[(usize, f64, usize)],
    style: &TextStyle,
) -> Option<f64> {
    if run_chars[tab_rel + 1..].contains(&'\t') {
        return None;
    }
    let tac_w: f64 = run_tacs
        .iter()
        .filter(|(rel, _, _)| *rel > tab_rel)
        .map(|(_, w, _)| *w)
        .sum();
    if tac_w <= 0.0 {
        return None;
    }
    let tail: String = run_chars[tab_rel + 1..].iter().collect();
    let mut ts = style.for_text_fragment(tab_rel + 1);
    ts.right_tab_block_width_override = None;
    Some(estimate_text_width(&tail, &ts) + tac_w)
}

/// 비분배 정렬의 폭 맞춤이 함께 소비하는 실제 글줄 끝.
/// 저장 줄의 구분 공백은 잉크가 없지만 음수 자간 뒤의 마지막 글리프는
/// advance 끝을 넘어간다. 이 두 값을 서로 다른 단계에서 따로 제외하면
/// 원래 폭에 들어가는 줄까지 압축된다. 장식 공백의 점유는 그대로 남긴다.
struct VisibleTextLineMeasure {
    automatic_width: f64,
    inherited_decoration_tail: bool,
    /// 말미에서 전각 공백을 실제로 걷어냈다.
    trimmed_ideographic_tail: bool,
    runs: Vec<(String, TextStyle)>,
    char_count: usize,
}

impl VisibleTextLineMeasure {
    fn new(
        line: &ComposedLine,
        styles: &ResolvedStyleSet,
        trim_ideographic_tail: bool,
        automatic_width: f64,
    ) -> Option<Self> {
        // 개체·탭·겹침·각주 마커는 각자의 위치/축소 계약으로 측정한다.
        if line.runs.iter().any(|run| {
            run.char_overlap.is_some()
                || run.footnote_marker.is_some()
                || effective_text_for_metrics(run).contains(['\t', '\u{FFFC}'])
        }) {
            return None;
        }
        let mut runs: Vec<_> = line
            .runs
            .iter()
            .map(|run| {
                (
                    effective_text_for_metrics(run).to_owned(),
                    run.text_style(styles),
                )
            })
            .collect();
        // 같은 해소 글자 모양에서 이어진 공백만 본문의 말미다. 밑줄이
        // 같아도 글꼴·크기·자간 등이 다른 입력란은 독립 점유를 가진다.
        // 원본 ID가 달라도 동일한 글자 모양으로 나눈 run은 같은 소유다.
        // 앞쪽 필드의 표시 숫자는 그 뒤 본문과 끝 공백 사이의 서식 소유를 끊지 않는다.
        // 끝 공백 바로 앞이 필드인 경우에만 일반 본문의 장식을 상속하지 않는다.
        let visible_style = line
            .runs
            .iter()
            .rev()
            .find(|run| {
                run.inserted_control_text
                    || run.display_text.is_some()
                    || run.text.chars().any(|ch| !ch.is_whitespace())
            })
            .filter(|run| !run.inserted_control_text && run.display_text.is_none())
            .and_then(|run| styles.char_styles.get(run.char_style_id as usize));
        let mut inherited_decoration_tail = false;
        let mut trimmed_ideographic_tail = false;
        let mut coherent_tail_style = true;
        for (run, (text, style)) in line.runs.iter().zip(&mut runs).rev() {
            let painted_border = styles
                .char_styles
                .get(run.char_style_id as usize)
                .and_then(|char_style| char_style.border_fill_id.checked_sub(1))
                .and_then(|index| styles.border_styles.get(index as usize))
                .is_some_and(|border| {
                    border.fill_color.is_some()
                        || border.pattern.is_some()
                        || border.gradient.is_some()
                        || border.image_fill.is_some()
                        || border
                            .borders
                            .iter()
                            .any(|edge| edge.line_type != crate::model::style::BorderLineType::None)
                });
            let continuing_style = visible_style
                .zip(styles.char_styles.get(run.char_style_id as usize))
                .is_some_and(|(visible, current)| visible == current);
            let independent_decoration = (style.underline != crate::renderer::UnderlineType::None
                || style.strikethrough)
                && !continuing_style;
            // 글자 테두리·배경·음영도 밑줄과 같다. 같은 글자 모양에서 이어진 끝 공백은 한컴 2020
            // Print의 가운데·오른쪽 정렬에서 모두 폭에 들지 않는다(문서 #749 표지와 사방 테두리·
            // 오른쪽 선·배경·음영을 준 대조 인쇄). 다른 모양의 칸만 독립 점유로 남긴다.
            let independent_fill = !continuing_style
                && (crate::model::color::char_shade(style.shade_color).is_some() || painted_border);
            if independent_decoration || independent_fill {
                coherent_tail_style = false;
                break;
            }
            // 표 셀의 가운데·오른쪽 정렬 끝 줄에서는 전각 공백도 가시 글줄의 폭에
            // 포함하지 않는다. 밑줄이나 취소선이 그려지는 전각 공백은 남긴다.
            let trim_ideographic_space = trim_ideographic_tail
                && style.underline == crate::renderer::UnderlineType::None
                && !style.strikethrough;
            let end = text
                .trim_end_matches(|ch| ch == ' ' || (trim_ideographic_space && ch == '\u{3000}'))
                .len();
            if end != text.len() && !continuing_style {
                coherent_tail_style = false;
            }
            inherited_decoration_tail |= end != text.len()
                && continuing_style
                && (style.underline != crate::renderer::UnderlineType::None || style.strikethrough);
            trimmed_ideographic_tail |= text[end..].contains('\u{3000}');
            text.truncate(end);
            if !text.is_empty() {
                break;
            }
        }
        let char_count = runs.iter().map(|(text, _)| text.chars().count()).sum();
        // 모든 공백인 줄의 장식/흐름 계약을 정렬 대상 글자로 바꾸지 않는다.
        line.runs
            .iter()
            .any(|run| {
                effective_text_for_metrics(run)
                    .chars()
                    .any(|ch| ch != ' ' && (!trim_ideographic_tail || ch != '\u{3000}'))
            })
            .then_some(Self {
                runs,
                char_count,
                automatic_width,
                trimmed_ideographic_tail,
                inherited_decoration_tail: inherited_decoration_tail && coherent_tail_style,
            })
    }

    fn advance_width(&self, extra_char_spacing: f64) -> f64 {
        self.runs
            .iter()
            .map(|(text, style)| {
                let mut measured_style = style.clone();
                measured_style.extra_char_spacing = extra_char_spacing;
                estimate_text_width_exact(text, &measured_style)
            })
            .sum::<f64>()
            + self.automatic_width
    }

    /// 워드 호환 문단의 가운데 정렬에서는 마지막 금칙 문자와 그 앞 공백을
    /// 정렬 폭에서만 뺀다. 중간의 기호와 실제 그리는 글자의 전진폭은 그대로 둔다.
    /// 한컴 Print에서 '04 : 00', '04 : 00~', '04 : 00 ~'의 시작점은 같다.
    fn centered_word_width(&self, extra_char_spacing: f64) -> f64 {
        let width = self.width(extra_char_spacing);
        let mut runs = self.runs.iter().rev().filter(|(text, _)| !text.is_empty());
        let Some((last, style)) = runs.next() else {
            return width;
        };
        let Some(suffix) = last.chars().next_back() else {
            return width;
        };
        if suffix != '~' && !crate::renderer::composer::is_line_start_forbidden(suffix) {
            return width;
        }
        let measure = |text: &str, style: &TextStyle| {
            let mut style = style.clone();
            style.extra_char_spacing = extra_char_spacing;
            estimate_text_width_exact(text, &style)
        };
        let prefix = last.trim_end_matches(suffix).trim_end_matches(' ');
        let mut excluded = measure(&last[prefix.len()..], style);
        if !prefix.is_empty() {
            return width - excluded;
        }
        for (text, style) in runs {
            let trimmed = text.trim_end_matches(' ');
            excluded += measure(&text[trimmed.len()..], style);
            if !trimmed.is_empty() {
                return width - excluded;
            }
        }
        width
    }

    fn width(&self, extra_char_spacing: f64) -> f64 {
        let mut width = self.advance_width(extra_char_spacing);
        // 마지막 가시 글자 뒤에는 자간을 소비할 다음 글자가 없다.
        // 음수 자간은 glyph 끝을 복원하고 양수 자간은 정렬 점유에서 제외한다.
        if let Some((text, style)) = self.runs.iter().rev().find(|(text, _)| !text.is_empty()) {
            if let Some(character) = text
                .chars()
                .next_back()
                .filter(|character| *character != ' ')
            {
                let glyph = character.to_string();
                let mut measured_style = style.clone();
                measured_style.extra_char_spacing = extra_char_spacing;
                let advance = estimate_text_width_exact(&glyph, &measured_style);
                measured_style.letter_spacing = 0.0;
                measured_style.extra_char_spacing = 0.0;
                width += estimate_text_width_exact(&glyph, &measured_style) - advance;
            }
        }
        width
    }
}

/// 구형 묶음의 가운데 정렬 제목은 저장 줄의 높이를 유지하며 공백을 줄여
/// 다음 낱말을 받아들인다. 이때 마지막 음절의 음수 자간도 전진폭에 포함된다.
pub(super) fn refold_legacy_centered_textbox_title(
    paragraph: &Paragraph,
    inner_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Paragraph> {
    let style = styles.para_styles.get(paragraph.para_shape_id as usize)?;
    let available =
        super::super::composer::ParagraphBox::content_for_style(inner_width, Some(style), dpi)
            .width_px(dpi)
            - style.indent.max(0.0);
    let start = paragraph
        .char_offsets
        .binary_search(&paragraph.line_seg_text_start(1))
        .ok()?;
    if start == 0 || paragraph.text.chars().nth(start - 1)? != ' ' {
        return None;
    }
    let mut suffix = paragraph.text.chars().skip(start).peekable();
    let word_length = suffix.by_ref().take_while(|ch| !ch.is_whitespace()).count();
    if word_length == 0 || suffix.peek()?.is_whitespace() {
        return None;
    }
    let next = *paragraph.char_offsets.get(start + word_length + 1)?;
    let mut projected = paragraph.clone();
    projected.line_segs[1].text_start = next;
    let composed = super::super::composer::compose_paragraph_in_context(&projected, styles);
    let [first, _] = composed.lines.as_slice() else {
        return None;
    };
    let visible = VisibleTextLineMeasure::new(first, styles, false, 0.0)?;
    let advance = visible.advance_width(0.0);
    if advance >= visible.width(0.0) {
        return None;
    }
    let plan = LeadingSpacePlan::new(first, None);
    condense_spacing::CondensePlan::prepare(
        &plan,
        styles,
        style.condense_min_space,
        advance,
        available,
        dpi,
    )?;
    Some(projected)
}

/// 한 줄 셀의 자연 글자 원점을 안쪽 폭에 비례 배치한다. 글리프의 폭은 보존하고
/// 원래 양수였던 전진은 양수로 남겨, 서로 다른 문자 경계가 같은 캐럿으로 붕괴하지 않는다.
fn fit_cell_text_advances(line: &mut RenderNode, origin: f64, width: f64) {
    if width <= 0.0 {
        return;
    }
    let mut scale = 1.0_f64;
    for child in &line.children {
        let RenderNodeType::TextRun(run) = &child.node_type else {
            continue;
        };
        if run.char_start.is_none() {
            continue;
        }
        let offset = child.bbox.x - origin;
        let text = run.metric_or_display_text();
        let positions = run.replay_positions_for(text);
        if let Some(end) = positions
            .last()
            .map(|end| offset + end)
            .filter(|end| *end > width)
        {
            scale = scale.min(width / end);
        }
        // 자간은 글리프 윤곽을 줄이지 않는다. 각 가시 글자의 자연 폭도 함께 확보한다.
        for (ch, pair) in text.chars().zip(positions.windows(2)) {
            let start = offset + pair[0];
            let advance = pair[1] - pair[0];
            if !ch.is_whitespace() && start > 0.0 && advance < width {
                scale = scale.min((width - advance) / start);
            }
        }
    }
    if scale >= 1.0 {
        return;
    }
    let map_x = |x: f64| origin + (x - origin) * scale;
    for child in &mut line.children {
        match &mut child.node_type {
            RenderNodeType::TextRun(run) if run.char_start.is_some() => {
                if let Some(positions) = &mut run.layout_positions {
                    for x in positions {
                        *x *= scale;
                    }
                }
                run.style.cell_advance_scale = Some(scale);
                for leader in &mut run.style.tab_leaders {
                    leader.start_x *= scale;
                    leader.end_x *= scale;
                }
            }
            RenderNodeType::Rectangle(_) => {}
            RenderNodeType::Line(stroke) => {
                stroke.x1 = map_x(stroke.x1);
                stroke.x2 = map_x(stroke.x2);
            }
            _ => continue,
        }
        child.bbox.x = map_x(child.bbox.x);
        child.bbox.width *= scale;
    }
}

/// 가시 글줄 뒤의 장식 공백은 본문을 누르지 않고 남은 줄 폭을 소비한다.
///
/// 공백과 장식은 원문에 남긴다. 음영/테두리·별도 글자모양·공백 전용 줄은
/// VisibleTextLineMeasure가 제외하며, 여기서는 확정된 같은 문자 경계의 공백
/// 전진만 배분한다. Paint와 각 backend는 이 공통 위치를 그대로 재생한다.
fn fit_inherited_decoration_tail(line: &mut RenderNode) {
    let right = line.bbox.x + line.bbox.width;
    let mut tail = Vec::new();
    let mut space_start = None;
    for (index, child) in line.children.iter().enumerate().rev() {
        let RenderNodeType::TextRun(run) = &child.node_type else {
            return;
        };
        if run.display_text.is_some()
            || run.char_overlap.is_some()
            || run.is_vertical
            || run.rotation != 0.0
        {
            return;
        }
        let visible = run.text.trim_end_matches(' ');
        let prefix = visible.chars().count();
        let positions = crate::renderer::replay_positions_or_compute(
            &run.text,
            &run.style,
            run.layout_positions.as_deref(),
        )
        .into_owned();
        if positions.len() != run.text.chars().count() + 1 {
            return;
        }
        if visible.chars().any(|ch| !ch.is_whitespace()) {
            space_start = Some(child.bbox.x + positions[prefix]);
            if prefix < run.text.chars().count() {
                tail.push((index, prefix, positions));
            }
            break;
        }
        tail.push((index, prefix, positions));
    }
    let Some(start) = space_start else { return };
    let Some((last_index, _, last_positions)) = tail.first() else {
        return;
    };
    let end = line.children[*last_index].bbox.x + last_positions.last().copied().unwrap_or(0.0);
    if !start.is_finite()
        || !end.is_finite()
        || !right.is_finite()
        || start >= right
        || end <= right
    {
        return;
    }
    let scale = (right - start) / (end - start);
    for (index, prefix, mut positions) in tail {
        let child = &mut line.children[index];
        let original_x = child.bbox.x;
        let x = if prefix == 0 {
            start + (original_x - start) * scale
        } else {
            original_x
        };
        for position in &mut positions[prefix..] {
            *position = start + (original_x + *position - start) * scale - x;
        }
        child.bbox.x = x;
        child.bbox.width = positions.last().copied().unwrap_or(0.0);
        if let RenderNodeType::TextRun(run) = &mut child.node_type {
            run.layout_positions = Some(positions);
        }
    }
}

/// 글자 간격을 실제 측정 폭에 수렴시킨다.
///
/// 저장 사다리가 한 줄·안쪽 폭으로 적어 둔 칸이 자연 폭에서 안쪽 폭을 15% 넘게
/// 놓친 경우에만 쓴다. 선형 1회 `slack/N` 은 말미 글자·narrow glyph 클램프 때문에
/// 목표보다 1~2% 헐겁다. 가운데 정렬은 줄 끝 측정 결과를 재사용하고,
/// 나머지 일반 문단·일반 셀의 기존 선형 경로는 그대로 둔다.
fn converge_cell_overflow_char_spacing(
    line_plan: &LeadingSpacePlan<'_>,
    styles: &ResolvedStyleSet,
    visible_line_measure: Option<&VisibleTextLineMeasure>,
    tab_width: f64,
    total_char_count: usize,
    total_text_width: f64,
    available_width: f64,
) -> f64 {
    let spacing_count = total_char_count - line_plan.leading_spaces;
    debug_assert!(spacing_count > 0);
    let body_width = total_text_width - line_plan.natural_width(styles, tab_width);
    let avg_char_w = body_width / spacing_count as f64;
    let min_sp = -avg_char_w * 0.5;
    let mut extra = ((available_width - total_text_width) / spacing_count as f64).max(min_sp);
    for _ in 0..4 {
        let measured = visible_line_measure.map_or_else(
            || {
                line_plan
                    .line
                    .runs
                    .iter()
                    .enumerate()
                    .map(|(index, run)| {
                        let mut ts = run.text_style(styles);
                        ts.default_tab_width = tab_width;
                        ts.extra_char_spacing = line_plan.spacing(index, extra);
                        estimate_text_width(&run.text, &ts)
                    })
                    .sum()
            },
            |measure| measure.width(extra),
        );
        let delta = available_width - measured;
        if delta >= -0.05 && delta.abs() < 0.25 {
            break;
        }
        extra = (extra + delta / spacing_count as f64).max(min_sp);
    }
    extra.min(0.0)
}

/// 스타일 런이 나뉘어도 줄 시작의 같은 들여쓰기 공백 구간을 보존한다.
/// 인라인 개체가 먼저 오면 그 뒤 공백은 내부 공백이다.
fn unjustified_leading_spaces_by_run(line: &ComposedLine, limit: usize) -> Vec<usize> {
    let mut budget = limit;
    line.runs
        .iter()
        .map(|run| {
            let text = effective_text_for_metrics(run);
            let Some(source_count) = leading_spaces::source_leading_spaces(run) else {
                budget = 0;
                return 0;
            };
            let count = source_count.min(budget);
            budget -= count;
            if count < text.chars().count() {
                budget = 0;
            }
            count
        })
        .collect()
}

// 오른쪽 탭 정지는 숫자 블록의 끝이다. 리더 여백으로 정지점을 옮기지 않는다.
fn right_leader_number_origin(
    tab: &TabStop,
    has_inline_tab: bool,
    effective_margin_left: f64,
    available_width: f64,
    digit_width: f64,
) -> f64 {
    let target = if !has_inline_tab && available_width > 0.0 {
        effective_margin_left + available_width
    } else {
        tab.position
    };
    target - digit_width
}

/// 왼쪽 탭 앞의 내용을 여러 글자 모양으로 나눠도 같은 자연 전진을 보존한다.
fn fixed_tab_prefix_by_run(line: &ComposedLine, tab_count: usize) -> Vec<usize> {
    let mut remaining = line
        .runs
        .iter()
        .flat_map(|run| effective_text_for_metrics(run).chars())
        .enumerate()
        .filter(|(_, character)| *character == '\t')
        .nth(tab_count.saturating_sub(1))
        .map_or(0, |(index, _)| index + 1);
    line.runs
        .iter()
        .map(|run| {
            let count = effective_text_for_metrics(run)
                .chars()
                .count()
                .min(remaining);
            remaining -= count;
            count
        })
        .collect()
}

/// 양쪽 정렬 및 마지막 줄의 대시 복원 예산.
/// 대시는 해당 런의 자연 전진까지만 복원하고, 배분 대상 낱말 공백이 있으면 남은 폭을 소비한다.
/// 방출과 같은 정규화 런·표시 문자열을 사용하여 다른 글꼴/크기의 대시에도
/// 한 런에서 측정한 복원량을 일괄 적용하지 않는다.
fn justified_dash_restoration(
    plan: &LeadingSpacePlan<'_>,
    styles: &ResolvedStyleSet,
    tab_width: f64,
    slack: f64,
    word_slots: usize,
    trailing_spaces: usize,
    word_space_limit: Option<u8>,
) -> (f64, f64, Vec<f64>) {
    let mut capacities = Vec::with_capacity(plan.line.runs.len());
    let mut counts = Vec::with_capacity(plan.line.runs.len());
    for (index, run) in plan.line.runs.iter().enumerate() {
        let field = plan.body_field_runs.get(index).copied().unwrap_or(false);
        let chars: Vec<char> = effective_text_for_metrics(run).chars().collect();
        let mut count = 0usize;
        let mut at = 0;
        while !field && at < chars.len() {
            if chars[at] != '-' {
                at += 1;
                continue;
            }
            let start = at;
            while at < chars.len() && chars[at] == '-' {
                at += 1;
            }
            // char_width_decision의 런 내부 leader 계약과 같은 소유 범위다.
            if at - start >= 3 {
                count += at - start;
            }
        }
        let capacity = if count > 0 {
            let mut style = run.text_style(styles);
            style.default_tab_width = tab_width;
            style.extra_word_spacing = 0.0;
            style.extra_char_spacing = 0.0;
            style.extra_dash_advance = 0.0;
            let natural = estimate_text_width_exact("-", &style);
            let compressed = estimate_text_width_exact("---", &style) / 3.0;
            (natural - compressed).max(0.0)
        } else {
            0.0
        };
        capacities.push(capacity);
        counts.push(count);
    }
    let total_capacity: f64 = capacities
        .iter()
        .zip(&counts)
        .map(|(capacity, count)| capacity * *count as f64)
        .sum();
    let count: usize = counts.iter().sum();
    let compression_percent = word_space_limit.unwrap_or(0);
    if compression_percent > 0 && word_slots > 0 && count > 0 && total_capacity > slack {
        // 클램프 전 자연 대시를 복원할 때의 부족도 일반 음수 여백과 같은
        // 낱말 공백 한도로 수용한다. 대시만 짧게 만들면 전체 줄 끝은 같아도
        // 내부 낱말·리더의 원점이 달라진다. 글자 압축까지 필요하면 기존
        // 탄력 대시 배분으로 돌아가며 자연 대시 폭을 넘겨 늘리지 않는다.
        let (word, character) = justification_spacing::compress_with_space_limit(
            plan,
            styles,
            trailing_spaces,
            tab_width,
            slack - total_capacity,
            0.0,
            compression_percent,
        );
        if word < 0.0 && character.abs() <= f64::EPSILON * word.abs().max(1.0) {
            return (word, total_capacity / count as f64, capacities);
        }
    }
    let restored = slack.min(total_capacity);
    let fraction = if total_capacity > 0.0 {
        restored / total_capacity
    } else {
        0.0
    };
    let extras = capacities
        .into_iter()
        .map(|capacity| capacity * fraction)
        .collect();
    let average = if count > 0 {
        restored / count as f64
    } else {
        0.0
    };
    let word_extra = if word_slots > 0 {
        (slack - restored) / word_slots as f64
    } else {
        0.0
    };
    (word_extra, average, extras)
}

fn line_fit_width(
    width: f64,
    soft_wrap_separator: f64,
    visible: Option<&VisibleTextLineMeasure>,
    leading: &LeadingSpacePlan<'_>,
    styles: &ResolvedStyleSet,
) -> f64 {
    visible.map_or((width - soft_wrap_separator).max(0.0), |measure| {
        measure.width(0.0)
    }) + leading.field_fit_adjustment(styles)
}

#[allow(clippy::too_many_arguments)]
fn compute_line_extra_spacing_with_dash_plan(
    comp_line: &ComposedLine,
    leading_space_count: usize,
    inline_object_count: usize,
    trailing_space_limit: usize,
    leading_space_plan: &LeadingSpacePlan<'_>,
    soft_wrap_separator_width: f64,
    reserve_bullet_wrap_separator: bool,
    terminal_tracking: f64,
    unjustified_leading_spaces: &[usize],
    styles: &ResolvedStyleSet,
    visible_line_measure: Option<&VisibleTextLineMeasure>,
    alignment: Alignment,
    in_cell: bool,
    needs_justify: bool,
    justify_spaces_only: bool,
    needs_distribute: bool,
    has_tabs: bool,
    // [#9756] 줄의 탭이 모두 왼쪽 탭이다. 오른쪽·가운데·소수점 탭은 정지 위치까지의
    // 폭을 줄 폭에 넣어 재므로 넘침 판정을 믿을 수 없다(목차의 채움 탭 줄).
    left_tabs_only: bool,
    renders_synthetic_wrap_trailing_space: bool,
    suppress_cell_overflow_spacing: bool,
    converge_auto_shrink_cell: bool,
    total_char_count: usize,
    total_text_width: f64,
    available_width: f64,
    tab_width: f64,
    condense_min_space: u8,
    dash_extra_by_run: &mut Option<Vec<f64>>,
    trailing_note_slots: usize,
) -> (f64, f64, f64) {
    *dash_extra_by_run = None;
    // 글자 뒤 말미 공백은 줄 밖에 매달리므로 넘침 판정에서 뺀다. 가운데 정렬 측정은
    // 이미 빼고 잰다. 공백까지 세면 칸에 들어가는 `120,283 ` 같은 숫자를
    // 공백 폭만큼 눌렀다(정렬은 #7081 이후 공백을 빼고 한다).
    let (trailing_fit_width, trailing_fit_count) = if visible_line_measure.is_some() {
        (0.0, 0)
    } else {
        let trailing_spaces = comp_line
            .runs
            .iter()
            .flat_map(|run| run.text.chars())
            .rev()
            .take_while(|ch| *ch == ' ')
            .count()
            .min(trailing_space_limit);
        let has_visible = comp_line
            .runs
            .iter()
            .any(|run| run.text.chars().any(|ch| ch != ' '));
        match comp_line.runs.last() {
            Some(last_run) if trailing_spaces > 0 && has_visible => {
                let mut ts = last_run.text_style(styles);
                ts.default_tab_width = tab_width;
                if ts.underline != crate::renderer::UnderlineType::None || ts.strikethrough {
                    (0.0, 0)
                } else {
                    (
                        estimate_text_width_exact(&" ".repeat(trailing_spaces), &ts),
                        trailing_spaces,
                    )
                }
            }
            _ => (0.0, 0),
        }
    };
    // 자동 줄바꿈 구분 공백도 같은 말미 영역이다. 두 폭을 중복 차감하지 않는다.
    let excluded_tail_width = trailing_fit_width.max(soft_wrap_separator_width);
    let fit_width = visible_line_measure.map_or(
        (total_text_width - excluded_tail_width).max(0.0),
        |measure| measure.width(0.0),
    ) + leading_space_plan.field_fit_adjustment(styles);
    let fit_char_count = visible_line_measure
        .map_or(total_char_count - trailing_fit_count, |measure| {
            measure.char_count
        });
    // 글리프 전진의 마지막 signed 자간은 잉크 상자 밖이다. 음수이면 점유 폭을
    // 되돌리고 양수이면 뒤의 빈 간격을 제외한다. 가운데/오른쪽 정렬과 같은
    // 글리프 메트릭 질의를 사용하고 소수 폭을 정수로 반올림하지 않는다.
    let terminal_tracking = if terminal_tracking == 0.0 {
        0.0
    } else {
        terminal_tracking_for_distribution(comp_line, styles, trailing_space_limit)
    };

    // Task #352: 라인 내 dash leader (3+ 연속 '-') 글자 수 카운트.
    // visible_count 까지의 chars 에서만 카운트 (후행 공백 제외).
    let count_dash_leaders = |chars: &[char]| -> usize {
        let mut count = 0;
        let n = chars.len();
        let mut i = 0;
        while i < n {
            if chars[i] == '-' {
                let mut j = i;
                while j < n && chars[j] == '-' {
                    j += 1;
                }
                let run_len = j - i;
                if run_len >= 3 {
                    count += run_len;
                }
                i = j;
            } else {
                i += 1;
            }
        }
        count
    };

    // [#5830] 양쪽정렬 배분 대상이 아닌 줄(문단 마지막 줄·강제 줄바꿈 줄)의 dash leader.
    //
    // 종전에는 이 줄들에서 슬랙 자체가 계산되지 않아 `char_width_decision` 의 leader
    // 클램프 `min(자연폭, font_size * 0.3)` 에 머물렀다 — 한글 2022 정본 대비 폭 절반.
    //
    // 정본(86712 규제영향분석서 p34·p35, PDF 글리프 원점 실측)의 마지막 줄 규칙:
    //   - 여백이 충분하면 dash 는 **자연 폭**으로 그린다 (p35 10자·18자 런 = 8.00pt
    //     = 0.571em, 오른쪽 여백에 닿지 않고 끝난다 — 무한 신장이 아니다).
    //   - 여백이 그보다 좁으면 **여백까지만** 좁힌다 (p34 10자 런 = 7.00pt = 0.499em,
    //     끝점이 정확히 여백 x≈530pt).
    // 즉 마지막 줄에서는 leader 클램프를 **자연 폭 한도 안에서 슬랙만큼** 되돌린다.
    // needs_justify 줄의 기존 탄력 흡수(Task #352, 여백까지 확장)는 그대로다.
    //
    // 정렬이 여백까지 채우는 종류(Justify·Split)일 때만 연다 — 왼쪽/가운데 정렬의
    // 짧은 dash 는 저자가 의도한 길이일 수 있다.
    let last_line_leader_fill =
        if !needs_justify && matches!(alignment, Alignment::Justify | Alignment::Split) {
            let all_chars: Vec<char> = leading_space_plan
                .line
                .runs
                .iter()
                .flat_map(|run| effective_text_for_metrics(run).chars())
                .collect();
            let trailing_spaces = all_chars
                .iter()
                .rev()
                .take_while(|c| **c == ' ')
                .count()
                .min(trailing_space_limit);
            let visible_count = all_chars.len() - trailing_spaces;
            let leader_dashes = count_dash_leaders(&all_chars[..visible_count]);
            if leader_dashes > 0 {
                let trailing_width = if trailing_spaces > 0 {
                    if let Some(last_run) = comp_line.runs.last() {
                        let mut ts = last_run.text_style(styles);
                        ts.default_tab_width = tab_width;
                        estimate_text_width_exact(&" ".repeat(trailing_spaces), &ts)
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
                let slack = available_width - (total_text_width - trailing_width);
                // 슬랙이 없으면(이미 꽉 찬 줄) 아래 기존 분기(오버플로우 압축 등)로 흘린다.
                if slack > 0.0 {
                    // 같은 측정에서 제거된 leader 폭만 각 런에 되돌린다. 단순 0.3em과
                    // 비교하면 이미 남아 있는 저자 자간·굵기 전진까지 이중 복원한다.
                    let (_, extra, by_run) = justified_dash_restoration(
                        leading_space_plan,
                        styles,
                        tab_width,
                        slack,
                        0,
                        trailing_spaces,
                        None,
                    );
                    (extra > 0.0).then_some((extra, by_run))
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

    if needs_justify {
        // 양쪽 정렬: 후행 공백 제외한 내부 공백에 분배.
        //
        // [#5899] 공백은 **그려지는 텍스트**로 센다. `extra_word_spacing` 은
        // text_measurement 가 표시 텍스트의 공백마다 붙이므로, 모델 텍스트(`run.text`)
        // 로 세면 분모(내부 공백 수)와 실제 적용 대상이 어긋난다. 머리말/꼬리말
        // 쪽번호 필드는 #3216 규약대로 모델 1자(공백 placeholder)를 유지하고
        // `display_text` 만 번호로 바꾸므로, 모델로 세면 `… Inc.` + 공백 75개로
        // **끝나는 줄**로 보여 슬랙이 내부 공백 2개에만 나뉜다. 그 여분(262.9px)이
        // 표시 텍스트의 공백 76개 전부에 붙어 쪽번호가 종이 밖 x≈20,163px 로
        // 밀려났다. 폭(`total_text_width`)·글자수(`total_char_count`)는 이미 표시
        // 텍스트 기준이라 여기만 축이 달랐다.
        let mut spacing_chars = leading_space_plan.spacing_chars();
        // 텍스트 뒤 주석도 같은 물리 줄의 한 칸이다. 자연 폭은 공통 주석 측정에서
        // 이미 포함했으며, 여기서는 마지막 본문 글자와의 배분 경계만 추가한다.
        spacing_chars.extend(std::iter::repeat_n(
            ('\u{FFFC}', false),
            trailing_note_slots,
        ));
        let all_chars: Vec<char> = spacing_chars.iter().map(|(ch, _)| *ch).collect();
        let measured = justification_spacing::measure(
            leading_space_plan,
            styles,
            total_text_width,
            available_width,
            tab_width,
            trailing_space_limit,
            terminal_tracking,
        );
        let trailing_spaces = measured.trailing_spaces;
        let visible_count = all_chars.len() - trailing_spaces;
        // 그림 등 실제 줄 소유 개체도 가시 요소다. 텍스트가 모두 공백이라는
        // 이유로 여러 개체 사이의 배분을 막지 않는다.
        // 한 글자만 보이는 줄의 선두 공백은 문단 들여쓰기이지 낱말 사이
        // 배분 지점이 아니다. 양쪽 정렬로 그 공백을 늘리면 단독 항목 기호가
        // 오른쪽 끝으로 이동한다. 자연 폭과 저자의 공백을 보존한다.
        if all_chars[..visible_count]
            .iter()
            .filter(|ch| !ch.is_whitespace())
            .count()
            .saturating_add(inline_object_count)
            <= 1
        {
            return (0.0, 0.0, 0.0);
        }
        let leading_spaces = unjustified_leading_spaces
            .iter()
            .sum::<usize>()
            .max(leading_space_count)
            .min(visible_count);
        if leading_spaces == visible_count {
            return (0.0, 0.0, 0.0);
        }
        let fixed_visible_chars = all_chars[..leading_spaces]
            .iter()
            .filter(|c| **c != '\t')
            .count();
        let distributed_char_count = total_char_count.saturating_sub(fixed_visible_chars);
        let interior_spaces = all_chars[leading_spaces..visible_count]
            .iter()
            .filter(|c| **c == ' ')
            .count();
        let leader_dashes = count_dash_leaders(&all_chars[..visible_count]);
        // 고정한 탭 앞 구간의 대시는 남는 폭을 받지 않는다.
        let body_leader_dashes = count_dash_leaders(&all_chars[leading_spaces..visible_count]);
        // 후행 공백 폭 계산
        let trailing_width = measured.trailing_width;
        if interior_spaces > 0 {
            let spacing_char_count = total_char_count
                - leading_space_plan.leading_spaces
                - leading_space_plan.field_char_count();
            if spacing_char_count == 0 {
                return (0.0, 0.0, 0.0);
            }
            // 줄 나눔이 소비한 구분 공백은 다음 줄의 시작 오프셋과 소유를 보존하지만
            // 가시 내용의 양쪽 정렬 폭에는 포함하지 않는다. 저장 줄과 합성 줄 모두
            // 같은 내부 공백 수·말미 공백 제외 폭을 사용한다. 별도 합성 분기는
            // 한컴 Print의 같은 줄을 마지막 공백 한 칸만큼 왼쪽으로 압축했다.
            let rendered_space_slots = interior_spaces;
            let slack = measured.slack;
            if leader_dashes > 0 && slack > 0.0 {
                // 독립 Print의 혼합 줄은 대시를 자연 전진까지 복원한 뒤
                // 남은 폭을 낱말 사이에도 배분한다. 한 글꼴의 복원량을
                // 다른 런에 재적용하지 않고 같은 계획을 실제 방출에 전달한다.
                let (word_extra, dash_extra, by_run) = justified_dash_restoration(
                    leading_space_plan,
                    styles,
                    tab_width,
                    slack,
                    rendered_space_slots,
                    trailing_spaces,
                    (alignment == Alignment::Justify && !has_tabs)
                        .then_some(condense_min_space.max(20)),
                );
                *dash_extra_by_run = Some(by_run);
                (word_extra, 0.0, dash_extra)
            } else if suppress_cell_overflow_spacing && slack < 0.0 {
                // 셀 내부 폭이 글자 자연 폭보다 작아도 한컴처럼 글자를 압축하지 않는다.
                // 줄바꿈은 LINE_SEG/리플로우가 결정하고, 그린 글자는 셀 경계에서만 클리핑한다.
                (0.0, 0.0, 0.0)
            } else {
                // 탭 줄도 넘치면 같은 압축(공백 20% → 글자)을 쓴다. 탭 정지는 줄 원점
                // 기준 절대 위치라 앞 글자의 압축이 탭 뒤 원점을 옮기지 않는다(#9756).
                if alignment == Alignment::Justify && slack < 0.0 && (!has_tabs || left_tabs_only) {
                    let (word, character) = justification_spacing::compress(
                        leading_space_plan,
                        styles,
                        trailing_spaces,
                        tab_width,
                        slack,
                        (-terminal_tracking).max(0.0),
                    );
                    return (word, character, 0.0);
                }
                // 양쪽 정렬: 단어 간격 분배 (또는 음수 슬랙 시 압축)
                let raw_ews = slack / rendered_space_slots as f64;
                let space_base_w = estimate_text_width(
                    " ",
                    &resolved_to_text_style(
                        styles,
                        comp_line.runs[0].char_style_id,
                        comp_line.runs[0].lang_index,
                    ),
                );
                let min_ews = -(space_base_w * 0.5);
                let ews = raw_ews.max(min_ews);
                // [Task #2189] 저장 줄바꿈(LINE_SEG) 셀에서 대체 폰트 advance 가 한컴
                // 실폰트보다 넓으면 공백 -50% 클램프만으로는 잔여 초과가 남아 우측
                // 테두리에서 클리핑된다. 공백-없는 분기와 동일하게 잔여 음수 슬랙을
                // 자간으로 흡수한다 (narrow glyph 역진은 #229 per-char 클램프가 방어).
                let leftover = slack - ews * rendered_space_slots as f64;
                // 한계가 작동했을 때만 잔여 초과가 있다. 나눗셈 왕복의 미소 음수
                // 잔여를 자간 수렴의 근거로 삼으면 양수 낱말 여백까지 압축한다.
                let ecs = if in_cell && raw_ews < min_ews && spacing_char_count > 1 && !has_tabs {
                    let avg_char_w = (total_text_width
                        - leading_space_plan.natural_width(styles, tab_width))
                        / spacing_char_count as f64;
                    let min_ecs = -avg_char_w * 0.5;
                    let mut ecs = (leftover / spacing_char_count as f64).max(min_ecs);
                    // narrow glyph per-char 클램프가 음수 자간 기여 일부를 되돌리므로
                    // 선형 1회 분배로는 부족하다 — underflow 확장과 동일하게 실효 폭
                    // 재측정으로 수렴 반복한다.
                    let measure_with = |ecs: f64| -> f64 {
                        let mut measured = 0.0f64;
                        for (run_index, r) in leading_space_plan.line.runs.iter().enumerate() {
                            let mut ts = r.text_style(styles);
                            ts.default_tab_width = tab_width;
                            ts.extra_word_spacing = leading_space_plan.spacing(run_index, ews);
                            ts.extra_char_spacing = leading_space_plan.spacing(run_index, ecs);
                            measured += estimate_text_width(&r.text, &ts);
                        }
                        if trailing_spaces > 0 {
                            if let Some(last_run) = comp_line.runs.last() {
                                let mut ts = last_run.text_style(styles);
                                ts.default_tab_width = tab_width;
                                ts.extra_word_spacing = ews;
                                ts.extra_char_spacing = ecs;
                                measured -=
                                    estimate_text_width_exact(&" ".repeat(trailing_spaces), &ts);
                            }
                        }
                        measured - terminal_tracking
                    };
                    for _ in 0..3 {
                        let delta = available_width - measure_with(ecs);
                        if delta.abs() < 0.5 {
                            break;
                        }
                        ecs = (ecs + delta / spacing_char_count as f64).max(min_ecs);
                    }
                    ecs.min(0.0)
                } else {
                    0.0
                };
                (ews, ecs, 0.0)
            }
        } else if visible_count > 1 {
            // 내부 공백이 없는 줄도 소비한 말미 구분 공백을 가시 폭에서 제외한다.
            // 공백의 논리 advance는 보존하고 가시 글자 사이만 배분한다.
            let visible_text_width = total_text_width - trailing_width - terminal_tracking;
            let slack = available_width - visible_text_width;
            if (justify_spaces_only || alignment == Alignment::Split) && slack > 0.0 {
                // [#4516] 머리말/꼬리말 예외로만 justify 된 마지막 줄은 한컴처럼
                // **공백만** 벌린다. 공백 없는 줄(영문 문서번호 등)에 양수 slack 을
                // 자간으로 살포하면 글자가 전체 폭으로 흩어지므로 자연 폭 유지.
                (0.0, 0.0, 0.0)
            } else if body_leader_dashes > 0 && slack > 0.0 {
                (0.0, 0.0, slack / body_leader_dashes as f64)
            } else if suppress_cell_overflow_spacing && slack < 0.0 {
                // 셀의 좁은 내부 폭은 줄바꿈 기준일 뿐, 숫자/문자를 수평 압축하지 않는다.
                (0.0, 0.0, 0.0)
            } else if converge_auto_shrink_cell && slack < 0.0 {
                (
                    0.0,
                    converge_cell_overflow_char_spacing(
                        leading_space_plan,
                        styles,
                        None,
                        tab_width,
                        distributed_char_count,
                        total_text_width,
                        available_width,
                    ),
                    0.0,
                )
            } else {
                // 같은 가시 폭과 글자 수로 저장 줄·합성 줄의 배분을 정한다.
                let visible_body_count = spacing_chars[..visible_count]
                    .iter()
                    .skip(leading_spaces)
                    .filter(|(_, field)| !field)
                    .count();
                let slots = spacing_chars[..visible_count.saturating_sub(1)]
                    .iter()
                    .skip(leading_spaces)
                    .filter(|(_, field)| !field)
                    .count();
                if slots == 0 {
                    return (0.0, 0.0, 0.0);
                }
                // 구형 행 병합 셀의 저장 글머리표는 단어 뒤 구분 공백의
                // 자연 전진을 먼저 예약한다. 일반 셀은 가시 글자만 배분한다
                // (농업직업교육 한컴 Print 541쪽과 568쪽).
                let distributable = if reserve_bullet_wrap_separator && slack > 0.0 {
                    (slack - trailing_width).max(0.0)
                } else {
                    slack
                };
                let raw = distributable / slots as f64;
                let avg_char_w = (visible_text_width
                    - leading_space_plan.natural_width(styles, tab_width))
                    / visible_body_count as f64;
                let min_sp = -avg_char_w * 0.5;
                (0.0, raw.max(min_sp), 0.0)
            }
        } else {
            (0.0, 0.0, 0.0)
        }
    } else if let Some((extra_dash, by_run)) = last_line_leader_fill {
        // [#5830] 마지막 줄·강제 줄바꿈 줄의 dash leader 채움.
        *dash_extra_by_run = Some(by_run);
        (0.0, 0.0, extra_dash)
    } else if needs_distribute
        && (total_char_count > 1
            || (total_char_count == 1 && leading_space_plan.terminal_inline_object))
    {
        // [#4657] 배분 정렬: 남는 폭을 글자 **사이**(N-1곳)에 균등 분배.
        // extra_char_spacing 은 각 글자 advance 뒤에 붙으므로 마지막 glyph 의
        // 잉크 오른쪽 끝은 `W + (N-1)·extra` — N 으로 나누면 짧은 줄일수록
        // 마지막 글자가 slack/N 만큼 안쪽으로 밀려 문단마다 오른쪽 끝이
        // 어긋난다(한컴은 줄 길이와 무관하게 오른쪽 끝을 문단 폭에 맞춘다).
        // 말미 공백은 보이는 글자가 아니므로 분배 대상과 기준 폭에서 제외한다.
        let spacing_chars = if leading_space_plan
            .body_field_runs
            .iter()
            .any(|field| *field)
        {
            leading_space_plan.spacing_chars()
        } else {
            comp_line
                .runs
                .iter()
                .flat_map(|run| run.text.chars().map(|ch| (ch, false)))
                .collect()
        };
        let trailing_spaces = spacing_chars
            .iter()
            .rev()
            .take_while(|(ch, _)| *ch == ' ')
            .count()
            .min(trailing_space_limit);
        let visible_count = spacing_chars.len().saturating_sub(trailing_spaces);
        // 줄 끝의 가시 소유자가 인라인 개체이면 마지막 텍스트 뒤에도 배분 간격이
        // 있다. 그 한 칸을 빼고 계산한 몫을 모든 텍스트 전진에 적용하면 양식·그림을
        // 셀 밖으로 밀어낸다. 공통 줄 계획의 말미 개체 소유를 그대로 소비한다.
        let terminal_text = usize::from(!leading_space_plan.terminal_inline_object);
        let slots = spacing_chars[..visible_count.saturating_sub(terminal_text)]
            .iter()
            .filter(|(_, field)| !field)
            .count();
        if slots == 0 {
            (0.0, 0.0, 0.0)
        } else {
            let trailing_width = if trailing_spaces > 0 {
                if let Some(last_run) = comp_line.runs.last() {
                    let mut ts = last_run.text_style(styles);
                    ts.default_tab_width = tab_width;
                    estimate_text_width_exact(&" ".repeat(trailing_spaces), &ts)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let visible_width = total_text_width - trailing_width - terminal_tracking;
            let raw = (available_width - visible_width) / slots as f64;
            if suppress_cell_overflow_spacing && raw < 0.0 {
                (0.0, 0.0, 0.0)
            } else {
                let avg_char_w = visible_width / visible_count as f64;
                let min_sp = -avg_char_w * 0.5;
                (0.0, raw.max(min_sp), 0.0)
            }
        }
    } else if fit_width > available_width
        && fit_char_count > 1
        && has_tabs
        && left_tabs_only
        && alignment == Alignment::Justify
    {
        // [#9756] 양쪽 정렬 문단의 마지막 줄이 탭을 품고 넘치면 한/글은 줄 끝을
        // 오른쪽 여백에 맞춰 낱말 공백(20%까지)과 글자 사이를 줄인다. 배분 줄의
        // 음수 여유와 같은 압축을 쓴다.
        let (word, character) = justification_spacing::compress(
            leading_space_plan,
            styles,
            trailing_fit_count,
            tab_width,
            available_width - fit_width,
            (-terminal_tracking).max(0.0),
        );
        (word, character, 0.0)
    } else if fit_width > available_width && fit_char_count > 1 && !has_tabs {
        // 평문 말미 공백은 전진으로 남지만 앞의 가시 글자를 압축하지 않는다.
        // 본문·셀의 같은 점유 계약이며 가운데 정렬은 별도의 공통 측정을 쓴다.
        let plain_tail = if visible_line_measure.is_none() {
            trailing_space_fit::plain_trailing_width(comp_line, styles, trailing_space_limit)
        } else {
            0.0
        };
        let tail_only_overflow = plain_tail > soft_wrap_separator_width
            && fit_width - (plain_tail - soft_wrap_separator_width) <= available_width;
        if suppress_cell_overflow_spacing || tail_only_overflow {
            (0.0, 0.0, 0.0)
        } else if converge_auto_shrink_cell || visible_line_measure.is_some() {
            // [#6303] 칸 폭 자동 축소(#6196) 가 선형 slack/N 한 번이면 목표가
            // 1~2% 헐거워 긴 행 꼬리가 괘선 밖으로 나간다. 저장 한 줄이 안쪽 폭을
            // 15% 넘게 넘는 칸에서만 줄바꿈은 그대로 두고 실측 폭을 수렴시킨다.
            // 가운데 정렬 글줄은 마지막 음수 자간의 잉크 점유도 같은 측정으로
            // 확인한다. 나머지 일반 in_cell 줄에는 기존 적용 조건을 유지한다.
            (
                0.0,
                converge_cell_overflow_char_spacing(
                    leading_space_plan,
                    styles,
                    visible_line_measure,
                    tab_width,
                    // 수렴 측정은 말미 공백을 포함한 줄 전체를 잰다.
                    fit_char_count + trailing_fit_count,
                    fit_width + trailing_fit_width,
                    available_width,
                ),
                0.0,
            )
        } else {
            let raw = (available_width - fit_width) / fit_char_count as f64;
            let avg_char_w = fit_width / fit_char_count as f64;
            let min_sp = -avg_char_w * 0.5;
            (0.0, raw.max(min_sp), 0.0)
        }
    } else {
        // 작성된 자간으로 칸 안에 드는 글줄은 그 폭으로 정렬한다. 자간 없는
        // 자연 폭이 크다는 이유로 되늘리면 가운데/오른쪽 정렬의 여백을 지운다.
        (0.0, 0.0, 0.0)
    }
}

/// `한글 97 안내문` 머리말의 한컴 회사명 PUA 여섯 글자와 뒤따르는 inline
/// logo 그림은, HWPX상 `DISTRIBUTE_SPACE` 문단 하나로 저장돼 있다.
///
/// 한컴은 회사명 내부 글자에는 나눔 자간을 넣지 않고, 그 뒤 공백 하나로 logo를
/// 오른쪽에 보낸다. 일반 `DISTRIBUTE_SPACE` 규칙(모든 글자에 자간 분배)을 그대로
/// 적용하면 PUA가 공개 글꼴에서 tofu로 보일 뿐 아니라, 표준 한글로 투영한 뒤에도
/// `한 글 과 컴 퓨 터`처럼 흩어진다. header/footer 내부 문단은 원문 문단 번호를
/// 재사용하므로 호출부의 header 플래그에 의존하지 않고, 확인된 **완전한** 원문
/// 시퀀스와 정렬값만으로 좁게 판별한다.
fn is_hancom_company_pua_logo_line(comp_line: &ComposedLine, alignment: Alignment) -> bool {
    // OWPML `DISTRIBUTE_SPACE`는 parser에서 `Split`(공백에만 나눔)으로
    // 보존한다. `Distribute`는 글자마다 나눔인 별도 값이다.
    if alignment != Alignment::Split {
        return false;
    }

    let raw: String = comp_line.runs.iter().map(|run| run.text.as_str()).collect();
    let company_pua = "\u{F03EF}\u{F03F0}\u{F03F1}\u{F03F2}\u{F03F3}\u{F03F4}";
    raw == format!("{company_pua} ")
}

/// 문단 정렬이 현재 줄의 공백 폭을 끝까지 배분해야 하는지 판정한다.
///
/// `Justify`는 마지막 줄과 강제 줄바꿈 줄을 제외하지만, HWP5 `Split`
/// (HWPX `DISTRIBUTE_SPACE`, 한컴 UI의 나눔 정렬)은 문단의 마지막 줄까지
/// 공백에 배분한다. 강제 줄바꿈 줄의 기존 억제 동작은 유지한다.
fn needs_word_distribution(
    alignment: Alignment,
    is_last_line_of_para: bool,
    has_forced_break: bool,
) -> bool {
    match alignment {
        Alignment::Split => !has_forced_break,
        Alignment::Justify => !is_last_line_of_para && !has_forced_break,
        _ => false,
    }
}

/// 글줄 폭을 차지하지 않고 별도 배치가 자리를 갖는 개체의 앵커 제어문자.
/// 양쪽 정렬에서는 이 앵커도 줄 요소다 — 앵커 뒤 공백은 줄 머리 공백이 아니다(#10183).
fn is_floating_object_anchor(control: &Control) -> bool {
    match control {
        Control::Table(table) => !table.common.treat_as_char,
        Control::Picture(picture) => !picture.common.treat_as_char,
        Control::Shape(shape) => !shape.common().treat_as_char,
        _ => false,
    }
}

/// 줄 `[start, end)` 에 놓인 자리차지 개체 앵커의 글자 축 위치.
fn floating_object_anchor_positions(
    para: Option<&Paragraph>,
    range: std::ops::Range<usize>,
) -> Vec<usize> {
    para.map(|para| {
        para.controls
            .iter()
            .zip(para.control_text_positions())
            .filter(|(control, position)| {
                is_floating_object_anchor(control) && range.contains(position)
            })
            .map(|(_, position)| position)
            .collect()
    })
    .unwrap_or_default()
}

/// 양쪽 정렬 줄에서 `control_index` 개체 앞에 놓인 분배 공백의 몫(0..=1).
///
/// 분배 공백은 앞뒤에 줄 요소가 있는 공백이다. 요소는 보이는 글자, 글자처럼 취급
/// 개체와 글줄 폭을 차지하지 않는 개체(표·그림·그리기)의 앵커 제어문자다. 줄 머리
/// 공백과 줄 끝 공백은 분배하지 않는다.
///
/// 한/글 2020 Print(#10183, 36383989 pi=7 합성 변형, 표 머리글 x): 원본
/// `[자리차지 표][공백][TAC 표]` 125.7px, 자리차지 표를 뺀 `[공백][TAC 표]` 118.2px,
/// 공백을 뺀 `[자리차지 표][TAC 표]` 111.5px. 앵커 뒤 공백은 남는 폭 전부를 받고
/// (+14.2px), 앵커가 없으면 줄 머리 공백이라 자연 폭(+6.7px)에 머문다.
fn justified_space_share_before_control(
    para: &Paragraph,
    owners: &[Option<usize>],
    owner: usize,
    control_index: usize,
    range: std::ops::Range<usize>,
) -> f64 {
    let positions = para.control_text_positions();
    let Some(&target) = positions.get(control_index) else {
        return 0.0;
    };
    // 글자 i 는 경계 i 와 i+1 사이(2i+1), 개체는 경계 p(2p)에 놓인다.
    let mut elements: Vec<usize> = para
        .text
        .chars()
        .enumerate()
        .skip(range.start)
        .take(range.len())
        .filter(|(_, ch)| !ch.is_whitespace())
        .map(|(index, _)| 2 * index + 1)
        .collect();
    for (index, control) in para.controls.iter().enumerate() {
        let occupies_line_slot = is_floating_object_anchor(control)
            || match control {
                Control::Table(table) => table.common.treat_as_char,
                Control::Picture(picture) => picture.common.treat_as_char,
                Control::Shape(shape) => shape.common().treat_as_char,
                Control::Equation(equation) => equation.common.treat_as_char,
                Control::Form(form) => form.common.treat_as_char,
                _ => false,
            };
        if occupies_line_slot && owners.get(index).copied().flatten() == Some(owner) {
            if let Some(&position) = positions.get(index) {
                elements.push(2 * position);
            }
        }
    }
    let (Some(&first), Some(&last)) = (elements.iter().min(), elements.iter().max()) else {
        return 0.0;
    };
    let mut interior = 0usize;
    let mut before = 0usize;
    for (index, ch) in para
        .text
        .chars()
        .enumerate()
        .skip(range.start)
        .take(range.len())
    {
        let slot = 2 * index + 1;
        if ch == ' ' && first < slot && slot < last {
            interior += 1;
            if slot < 2 * target {
                before += 1;
            }
        }
    }
    if interior == 0 {
        0.0
    } else {
        before as f64 / interior as f64
    }
}

/// 조판부호 모드의 인라인 컨트롤 마커 하나.
struct ShapeMarkerLabel {
    /// 논리 위치(캐럿 축). `FieldMarkerType::ShapeMarker` 에 싣는다.
    position: usize,
    label: String,
    control: usize,
    /// 문단 글자 축 위치. 줄·run 의 글자 범위와 견준다.
    text_position: usize,
}

/// [Task #2067] 조판부호 모드의 인라인 컨트롤 마커 라벨 수집.
fn collect_shape_marker_labels(show_ctrl: bool, para: Option<&Paragraph>) -> Vec<ShapeMarkerLabel> {
    if show_ctrl {
        if let Some(ref pa) = para {
            let ctrl_positions = pa.logical_control_positions();
            let text_positions = pa.control_text_positions();
            pa.controls
                .iter()
                .enumerate()
                .filter_map(|(ci, ctrl)| {
                    let pos = ctrl_positions.get(ci).copied().unwrap_or(0);
                    let label = match ctrl {
                        Control::Shape(s) => Some((pos, format!("[{}]", s.shape_name()))),
                        Control::Picture(_) => Some((pos, "[그림]".to_string())),
                        Control::Table(t) if t.common.treat_as_char => {
                            Some((pos, "[표]".to_string()))
                        }
                        Control::PageHide(_) => Some((pos, "[감추기]".to_string())),
                        Control::PageNumberPos(_) => Some((pos, "[쪽 번호 위치]".to_string())),
                        Control::Header(h) => {
                            let apply = match h.apply_to {
                                crate::model::header_footer::HeaderFooterApply::Both => "양 쪽",
                                crate::model::header_footer::HeaderFooterApply::Even => "짝수 쪽",
                                crate::model::header_footer::HeaderFooterApply::Odd => "홀수 쪽",
                            };
                            Some((pos, format!("[머리말({})]", apply)))
                        }
                        Control::Footer(f) => {
                            let apply = match f.apply_to {
                                crate::model::header_footer::HeaderFooterApply::Both => "양 쪽",
                                crate::model::header_footer::HeaderFooterApply::Even => "짝수 쪽",
                                crate::model::header_footer::HeaderFooterApply::Odd => "홀수 쪽",
                            };
                            Some((pos, format!("[꼬리말({})]", apply)))
                        }
                        Control::Footnote(_) => Some((pos, "[각주]".to_string())),
                        Control::Endnote(_) => Some((pos, "[미주]".to_string())),
                        Control::NewNumber(_) => Some((pos, "[새 번호]".to_string())),
                        Control::Bookmark(bm) => Some((pos, format!("[책갈피:{}]", bm.name))),
                        _ => None,
                    };
                    label.map(|(position, label)| ShapeMarkerLabel {
                        position,
                        label,
                        control: ci,
                        text_position: text_positions.get(ci).copied().unwrap_or(position),
                    })
                })
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    }
}

/// 조판부호 모드의 인라인 컨트롤 마커(작게 줄인 파란 글자) 노드와 그 폭.
#[allow(clippy::too_many_arguments)]
fn shape_marker_node(
    tree: &mut PageLayoutContext,
    label: &str,
    base_style: TextStyle,
    position: usize,
    (x, y): (f64, f64),
    (line_height, baseline): (f64, f64),
    (para_style_id, section_index, para_index): (u16, usize, usize),
    cell_ctx: &Option<CellContext>,
) -> (RenderNode, f64) {
    let mut style = base_style;
    style.color = 0x0000FF;
    style.font_size *= 0.55;
    let width = estimate_text_width(label, &style);
    let node = RenderNode::new(
        tree.next_id(),
        RenderNodeType::TextRun(TextRunNode {
            text: label.to_string(),
            style,
            char_shape_id: None,
            para_shape_id: Some(para_style_id),
            section_index: Some(section_index),
            para_index: Some(para_index),
            char_start: None,
            cell_context: cell_ctx.clone(),
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline,
            field_marker: FieldMarkerType::ShapeMarker(position),
            layout_positions: None,
            display_text: None,
        }),
        BoundingBox::new(x, y, width, line_height),
    );
    (node, width)
}

/// [#5677] 빈 문단의 저장 `column_start` 가 그 문단 자신의 `margin_left` 와 같다고 볼
/// 허용치 (HWPUNIT, 2pt). 발행 시 기하 pitch(`snap_base_left`)가 몇 HWPUNIT 을 올릴 수
/// 있어 정확 일치를 요구하지 않는다. 진짜 어울림 배제는 이보다 훨씬 크게 벌어진다.
const EMPTY_LINE_OWN_MARGIN_TOLERANCE_HU: i32 = 200;

/// [#6761] 글자처럼 취급하는 개체가 공유 기준선 위에 두는 높이 비율(표 #7049 과 같다).
const TAC_OBJECT_ASCENT_RATIO: f64 = 0.85;

mod endnote_prefix;
pub(crate) use endnote_prefix::leading_endnote_prefix_geometry;
mod inline_picture_alignment;

impl LayoutEngine {
    /// [#8653] TAC 표만 담은 문단의 한 저장 줄을 소유한 다른 표(저장 밴드 = 그 표의 바깥
    /// 상자)의 본체 높이와 위 바깥여백(px). 소유 판정은 단일 저장 줄에서만 성립한다
    /// (`tac_band_covers_height`).
    fn tac_line_owner_frame(
        &self,
        para: &Paragraph,
        inline_tables: &[(usize, &crate::model::table::Table)],
        ctrl_idx: usize,
    ) -> Option<(f64, f64)> {
        let line = super::control_line_seg_index(para, ctrl_idx)?;
        inline_tables.iter().find_map(|(owner_ci, owner)| {
            (*owner_ci != ctrl_idx
                && super::control_line_seg_index(para, *owner_ci) == Some(line)
                && Self::tac_stored_band_is_outer_box(para, owner))
            .then(|| {
                (
                    hwpunit_to_px(owner.common.height as i32, self.dpi),
                    hwpunit_to_px(owner.outer_margin_top as i32, self.dpi),
                )
            })
        })
    }

    /// [#5729] 저장 줄 밴드가 정확히 `om_top + 선언높이 + om_bottom` 인 TAC 표는
    /// 한글이 표 상단을 **줄 상단 + om_top** 에 앉힌다 (156505870 4표 실측:
    /// 밴드 5195=283+4629+283 등 전부 일치). 종전 baseline-하단 정렬은 측정
    /// 높이 흔들림이 그대로 y 오차가 되어 이중 괘선 사이가 4.3px 벌어지고
    /// 글자가 위 괘선을 뚫었다. 밴드 증거가 없으면 None(종전 경로).
    pub(crate) fn tac_table_stored_outer_band_top(
        &self,
        para: &Paragraph,
        tbl: &crate::model::table::Table,
        measured_height_px: f64,
        current_y: f64,
    ) -> Option<f64> {
        // 편집으로 실제 셀 높이가 선언보다 커지면 재발행한 줄은 측정한 표의
        // 외곽 상자를 담는다. 선언 높이만 비교하면 공유 기준선에 불필요한
        // 아래 여백이 다시 더해져 표가 그 줄의 상단에서 내려앉는다.
        if !Self::tac_stored_band_is_captioned_outer_box(para, tbl)
            && !Self::tac_band_covers_height(
                para,
                tbl,
                i64::from(px_to_hwpunit(measured_height_px, self.dpi)),
            )
        {
            return None;
        }
        Some(current_y + hwpunit_to_px(tbl.outer_margin_top as i32, self.dpi))
    }

    /// [#5729] 호스트 줄의 저장 밴드가 정확히 `om_top + 선언높이 + om_bottom`
    /// 인가 — 참이면 한글은 표 상단을 줄 상단 + om_top 에 앉힌다.
    pub(crate) fn tac_stored_band_is_outer_box(
        para: &Paragraph,
        tbl: &crate::model::table::Table,
    ) -> bool {
        Self::tac_band_covers_height(para, tbl, i64::from(tbl.common.height.min(i32::MAX as u32)))
    }

    /// [#8149] 배치가 TAC 외곽 상단을 «줄 상단 + om_top» 에 둘지 정할 때만 쓰는 판정 — 위·아래 캡션은
    /// 표 본체와 바깥 아래 여백 사이에 놓여 저장 밴드에 포함된다(한글문서파일형식 62쪽 표 397:
    /// 9363 = 566 + 5011 + 캡션 1802 + 1984). 조판의 후속 원점 판정
    /// (`tac_stored_band_is_outer_box`)은 캡션이 섞인 줄을 표 원점으로 쓰지 않으므로 바꾸지 않는다.
    pub(crate) fn tac_stored_band_is_captioned_outer_box(
        para: &Paragraph,
        tbl: &crate::model::table::Table,
    ) -> bool {
        let declared = i64::from(tbl.common.height.min(i32::MAX as u32));
        Self::tac_band_covers_height(para, tbl, declared)
            || crate::renderer::float_placement::stored_empty_host_frame::stored_vertical_caption_hu(
                tbl,
            )
            .filter(|caption| *caption > 0)
            .is_some_and(|caption| Self::tac_band_covers_height(para, tbl, declared + caption))
    }

    /// 인라인 표 발행기는 자기 컨트롤의 줄 원점까지 알고 있다. 다중 줄에서
    /// 문단 첫머리를 줄 원점으로 재사용하지 않고 검증된 저장 전진을 더한다.
    /// 다른 호출자의 한 줄 계약은 위 공통 판정에 그대로 남긴다.
    pub(crate) fn inline_table_stored_owned_top(
        &self,
        para: &Paragraph,
        table: &Table,
        control_index: usize,
        measured_height_px: f64,
        origins: (f64, f64),
    ) -> Option<f64> {
        let (paragraph_y, current_y) = origins;
        if let Some(top) =
            self.tac_table_stored_outer_band_top(para, table, measured_height_px, current_y)
        {
            return Some(top);
        }
        if para.line_segs.len() <= 1
            || !table.common.treat_as_char
            || table.caption.is_some()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || table.outer_margin_top < 0
            || table.outer_margin_bottom < 0
            || i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom) == 0
            || !matches!(para.controls.get(control_index),
                Some(Control::Table(source)) if std::ptr::eq(source.as_ref(), table))
        {
            return None;
        }
        let index = super::control_line_seg_index(para, control_index)?;
        let line = para.line_segs.get(index)?;
        if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
            return None;
        }
        let margins = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
        let declared = i64::from(table.common.height);
        let measured = i64::from(px_to_hwpunit(measured_height_px, self.dpi));
        // 기존 한 줄 바깥 상자의 8HU 저장 양자화 허용폭과 동일한 계약이다.
        if (i64::from(line.line_height) - declared - margins).abs() > 8
            || (i64::from(line.line_height) - measured - margins).abs() > 8
        {
            return None;
        }
        let delta = if index == 0 {
            0.0
        } else {
            inline_table_stored_line_top_offset_px(para, index, self.dpi)?
        };
        Some(paragraph_y + delta + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi))
    }

    fn tac_band_covers_height(
        para: &Paragraph,
        tbl: &crate::model::table::Table,
        body_height_hu: i64,
    ) -> bool {
        let om_top_hu = i64::from(tbl.outer_margin_top);
        let om_bottom_hu = i64::from(tbl.outer_margin_bottom);
        // 저장 밴드의 등식은 한쪽 여백이 0이어도 유효하다.
        // KTX 13쪽 후행 표는 위 566HU·아래 0HU를 포함한 13058HU 밴드다.
        if om_top_hu < 0 || om_bottom_hu < 0 || om_top_hu + om_bottom_hu == 0 {
            return false;
        }
        if body_height_hu <= 0 {
            return false;
        }
        // 이 헬퍼에는 control 위치가 전달되지 않는다. 저장 밴드가 첫 줄이라는 사실만으로
        // 문단 안의 모든 TAC 표가 그 줄을 소유한다고 확대하면, 뒤 segment의 표까지
        // 줄바꿈을 건너뛰게 된다. 단일 segment에서는 그 소유 관계가 자명하고, 다중
        // segment는 control별 line-seg 조회가 가능한 별도 경로가 생길 때까지 종전 배치를
        // 유지한다.
        if para.line_segs.len() != 1 {
            return false;
        }
        let Some(ls) = para.line_segs.first() else {
            return false;
        };
        if ls.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
            return false;
        }
        (i64::from(ls.line_height) - (om_top_hu + body_height_hu + om_bottom_hu)).abs() <= 8
    }

    /// 공통 줄 계획의 첫 줄 앞에 일반 문단과 같은 글머리표·번호를 둔다. 계획은 이미 그 칸만큼
    /// 줄을 들여 놓았다.
    #[allow(clippy::too_many_arguments)]
    fn inline_flow_marker(
        &self,
        tree: &mut PageLayoutContext,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        bin_data_content: &[BinDataContent],
        source: (usize, usize),
        (x, y): (f64, f64),
        row: &crate::renderer::inline_flow::InlineFlowRow,
    ) -> Option<RenderNode> {
        let geometry = list_marker_geometry(para, styles).filter(|g| g.marker_visible)?;
        let para_style = styles.para_styles.get(para.para_shape_id as usize)?;
        let bullet = para_style.head_type == HeadType::Bullet;
        let (text, head) = match &para.numbering_marker {
            _ if bullet => bullet_marker_text(para_style, styles)?,
            NumberingMarker::Text(text, head) => (text.clone(), *head),
            _ => return None,
        };
        let end_id = paragraph_end_char_shape_id(para)
            .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))
            .unwrap_or(0);
        let style = marker_char_style(styles, head, &text, end_id, bullet)
            .unwrap_or_else(|| marker_text_style(styles, end_id, &text));
        list_marker_paint::node(
            tree,
            styles,
            Some(bin_data_content),
            list_marker_paint::MarkerPaint {
                text: &text,
                style,
                para_style_id: para.para_shape_id,
                source,
                cell_context: None,
                x: x + geometry.marker_dx_px,
                text_y: y,
                line_height: row.height,
                baseline: row.baseline,
                picture_line_bottom: y + row.height,
            },
        )
    }

    /// #6812: 측정/fit 소유자가 확정한 줄 결과를 그린다. 여기서 회피·줄바꿈을 재판정하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_inline_flow_plan(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        section_index: usize,
        para_index: usize,
        bin_data_content: &[BinDataContent],
        measured_tables: &[MeasuredTable],
        plan: &crate::renderer::inline_flow::InlineFlowPlan,
    ) {
        use crate::renderer::inline_flow::InlineFlowContent;
        if let Some(rows) = &plan.text_rows {
            let mut projected = para.clone();
            projected.line_segs = rows.clone();
            projected.hwpx_axis_shift = 0;
            if plan.stored_empty_host {
                // 실제 줄 예약만 그린다. 부동 그림·도형은 Shape 항목이 소유한다.
                projected.controls.clear();
            }
            let composed =
                crate::renderer::composer::compose_paragraph_in_context(&projected, styles);
            let composed = self
                .resolved_paragraph_head(&composed, para, styles)
                .unwrap_or(composed);
            self.layout_composed_paragraph_in_frame(
                None,
                tree,
                col_node,
                &composed,
                styles,
                col_area,
                col_area.y + plan.start,
                0,
                composed.lines.len(),
                section_index,
                para_index,
                None,
                true,
                false,
                0.0,
                Some(&projected),
                Some(bin_data_content),
                None,
                true,
                false,
                plan.text_spacing_before
                    .map(|before| ParagraphVerticalSpacing {
                        before,
                        after: styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |s| s.spacing_after),
                    }),
                None,
                None,
            );
            return;
        }
        let chars: Vec<_> = para.text.chars().collect();
        let logical_starts = crate::renderer::inline_flow::text_logical_starts(para);
        let logical_end = logical_starts[chars.len()];
        let mut paragraph_fill_bands = Vec::new();
        let first_row = plan.fragment.map_or(0, |fragment| fragment.first_row);
        let ends_paragraph = plan.fragment.is_none_or(|fragment| fragment.ends_paragraph);
        // Physical rows and per-character positions are the measurement
        // result. Preserve them in the render tree and coalesce compatible
        // adjacent characters without measuring their advances again.
        let picture_slots = std::cell::OnceCell::new();
        for (line_index, row) in plan.rows.iter().enumerate() {
            let mut line = RenderNode::new(
                tree.next_id(),
                RenderNodeType::TextLine(TextLineNode::with_para_vpos(
                    row.height,
                    row.baseline,
                    section_index,
                    para_index,
                    (first_row + line_index) as u32,
                    super::super::px_to_hwpunit(row.y, self.dpi),
                )),
                BoundingBox::new(
                    col_area.x + row.x,
                    col_area.y + row.y,
                    row.width,
                    row.height,
                ),
            );
            if first_row + line_index == 0 {
                let marker = self.inline_flow_marker(
                    tree,
                    para,
                    styles,
                    bin_data_content,
                    (section_index, para_index),
                    (col_area.x + row.x, col_area.y + row.y),
                    row,
                );
                line.children.extend(marker);
            }
            for item in &plan.boxes[row.boxes.clone()] {
                if let InlineFlowContent::Picture {
                    control,
                    margin_left,
                    margin_top,
                    ..
                } = &item.content
                {
                    let Control::Picture(picture) = &para.controls[*control] else {
                        continue;
                    };
                    let (width, height) = self.resolve_inline_picture_size(picture, col_area);
                    let data_id = picture.image_attr.bin_data_id;
                    let image = make_picture_image_node(
                        tree,
                        picture,
                        section_index,
                        para_index,
                        *control,
                        None,
                        picture.render_crop_rect(),
                        picture.crop_reference_size(),
                        data_id,
                        find_bin_data_bytes(bin_data_content, data_id),
                        BoundingBox::new(
                            col_area.x + item.x + margin_left,
                            col_area.y + item.y + margin_top,
                            width,
                            height,
                        ),
                    );
                    self.append_picture_image_node(tree, &mut line, picture, image);
                    continue;
                }
                let InlineFlowContent::Text {
                    range, style, lang, ..
                } = &item.content
                else {
                    continue;
                };
                let text: String = chars[range.clone()].iter().collect();
                let text_style = resolved_to_text_style(styles, *style, *lang);
                let x = col_area.x + item.x;
                let y = col_area.y + item.y;
                if let Some(previous) = line.children.last_mut() {
                    if let RenderNodeType::TextRun(run) = &mut previous.node_type {
                        // 메트릭 전용 개행은 문자가 없으므로 가시 런의 원점 배열에 합치지 않는다.
                        if !range.is_empty()
                            && run.style == text_style
                            && run.char_shape_id == Some(*style)
                            && run.char_start.is_some_and(|start| {
                                start + run.logical_char_count() == logical_starts[range.start]
                            })
                            && (previous.bbox.x + previous.bbox.width - x).abs() < 0.01
                            && (previous.bbox.y - y).abs() < 0.01
                        {
                            let positions = run.layout_positions.as_mut().unwrap();
                            let start = previous.bbox.width;
                            run.text.push_str(&text);
                            previous.bbox.width += item.width;
                            positions.push(start + item.width);
                            run.is_para_end = range.end == chars.len();
                            continue;
                        }
                    }
                }
                line.children.push(RenderNode::new(
                    tree.next_id(),
                    RenderNodeType::TextRun(TextRunNode {
                        text,
                        style: text_style,
                        char_shape_id: Some(*style),
                        para_shape_id: Some(para.para_shape_id),
                        section_index: Some(section_index),
                        para_index: Some(para_index),
                        char_start: Some(logical_starts[range.start]),
                        cell_context: None,
                        is_para_end: range.end == chars.len(),
                        is_line_break_end: false,
                        rotation: 0.0,
                        is_vertical: false,
                        char_overlap: None,
                        border_fill_id: styles
                            .char_styles
                            .get(*style as usize)
                            .map_or(0, |s| s.border_fill_id),
                        baseline: item.baseline,
                        field_marker: FieldMarkerType::None,
                        layout_positions: Some(if range.is_empty() {
                            vec![0.0]
                        } else {
                            vec![0.0, item.width]
                        }),
                        display_text: None,
                    }),
                    BoundingBox::new(x, y, item.width, item.height),
                ));
            }
            // 글 없이 개체로 끝나는 마지막 줄도 저장 줄 경로처럼 문단 끝 캐럿 앵커를 둔다.
            // 앵커가 없으면 저장 줄을 생략한 HWPX를 다시 열 때 개체 뒤 캐럿의 글꼴 높이를 잃는다.
            if line_index + 1 == plan.rows.len()
                && ends_paragraph
                && !line.children.iter().any(|child| {
                    matches!(&child.node_type, RenderNodeType::TextRun(run) if run.is_para_end)
                })
            {
                let (text_style, char_shape_id) =
                    paragraph_active_text_style(styles, Some(para), chars.len());
                let x = col_area.x + row.x + row.width;
                line.children.push(RenderNode::new(
                    tree.next_id(),
                    RenderNodeType::TextRun(TextRunNode {
                        text: String::new(),
                        style: text_style,
                        char_shape_id,
                        para_shape_id: Some(para.para_shape_id),
                        section_index: Some(section_index),
                        para_index: Some(para_index),
                        char_start: Some(logical_end),
                        cell_context: None,
                        is_para_end: true,
                        is_line_break_end: false,
                        rotation: 0.0,
                        is_vertical: false,
                        char_overlap: None,
                        border_fill_id: 0,
                        baseline: row.baseline,
                        field_marker: FieldMarkerType::None,
                        // 공통 계획의 런처럼 글자 원점을 둔다. 글이 없으니 시작점 하나다.
                        layout_positions: Some(vec![0.0]),
                        display_text: None,
                    }),
                    BoundingBox::new(x, col_area.y + row.y, 0.0, row.height),
                ));
            }
            // 저장 줄이 없는 HWPX는 이 경로에서 줄을 완성한다. 그림과 앞뒤 글자의
            // 장식은 재조판으로 정한 기준선·상자를 사용하고 줄 점유량은 그대로 둔다.
            if !para.controls.is_empty() {
                self.apply_line_object_underlines(
                    tree,
                    &mut line,
                    col_area.y + row.y + row.baseline,
                    para,
                    styles,
                    &picture_slots,
                );
            }
            let anchor = (!line.children.is_empty()).then_some((line.id, line.bbox.y));
            let top = col_area.y + row.y;
            let bottom = col_area.y
                + plan.rows.get(line_index + 1).map_or_else(
                    || {
                        let style = styles.para_styles.get(para.para_shape_id as usize);
                        if crate::renderer::paragraph_outline_reserves_line_spacing(
                            style.map_or(0, |s| s.border_fill_id),
                            styles,
                        ) && !style.is_some_and(|s| s.border_ignore_margin)
                        {
                            plan.end - style.map_or(0.0, |s| s.spacing_after)
                        } else {
                            row.y + row.height
                        }
                    },
                    |next| next.y.max(row.y + row.height),
                );
            paragraph_fill_bands.push(ParagraphFillBand {
                line_index: Some(line_index),
                anchor,
                top,
                bottom,
            });
            if !line.children.is_empty() {
                col_node.children.push(line);
            }
        }
        for item in &plan.boxes {
            let x = col_area.x + item.x;
            let y = col_area.y + item.y;
            match &item.content {
                InlineFlowContent::Text { .. } => {}
                InlineFlowContent::Picture { .. } | InlineFlowContent::FloatingShape { .. } => {}
                InlineFlowContent::FloatingTable {
                    control,
                    resolved_position,
                } => {
                    let Control::Table(table) = &para.controls[*control] else {
                        continue;
                    };
                    let common = &table.common;
                    let style = styles.para_styles.get(para.para_shape_id as usize);
                    let ml = hwpunit_to_px(i32::from(table.outer_margin_left), self.dpi);
                    let mr = hwpunit_to_px(i32::from(table.outer_margin_right), self.dpi);
                    let width = hwpunit_to_px(common.width as i32, self.dpi) + ml + mr;
                    let (ref_x, ref_w) =
                        if common.horz_rel_to == crate::model::shape::HorzRelTo::Para {
                            let left = style.map_or(0.0, |s| s.margin_left);
                            (
                                col_area.x + left,
                                col_area.width - left - style.map_or(0.0, |s| s.margin_right),
                            )
                        } else {
                            (col_area.x, col_area.width)
                        };
                    let offset = hwpunit_to_px(
                        super::super::float_placement::signed_hwpunit(common.horizontal_offset),
                        self.dpi,
                    );
                    let left = match common.horz_align.on_page(self.current_page_number.get()) {
                        crate::model::shape::HorzAlign::Left
                        | crate::model::shape::HorzAlign::Inside => ref_x + offset,
                        crate::model::shape::HorzAlign::Center => {
                            ref_x + (ref_w - width) / 2.0 + offset
                        }
                        _ => ref_x + ref_w - width - offset,
                    } + ml;
                    let top =
                        y + hwpunit_to_px(
                            super::super::float_placement::signed_hwpunit(common.vertical_offset),
                            self.dpi,
                        ) + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
                    let (left, top) = resolved_position
                        .map(|(left, top)| (col_area.x + left, col_area.y + top))
                        .unwrap_or((left, top));
                    let measured = measured_tables
                        .iter()
                        .find(|m| m.para_index == para_index && m.control_index == *control);
                    self.layout_table(
                        tree,
                        col_node,
                        table,
                        section_index,
                        styles,
                        0,
                        col_area,
                        top,
                        bin_data_content,
                        measured,
                        0,
                        Some((para_index, *control)),
                        Alignment::Left,
                        None,
                        0.0,
                        0.0,
                        None,
                        None,
                        Some(y),
                        None,
                        false,
                        false,
                        0.0,
                        Some((Some(left), top)),
                        Self::standalone_table_char_border_fill(Some(para), table, styles),
                    );
                }
                InlineFlowContent::Table {
                    control,
                    margin_left,
                    margin_top,
                } => {
                    let crate::model::control::Control::Table(table) = &para.controls[*control]
                    else {
                        continue;
                    };
                    let measured = measured_tables
                        .iter()
                        .find(|m| m.para_index == para_index && m.control_index == *control);
                    self.layout_table(
                        tree,
                        col_node,
                        table,
                        section_index,
                        styles,
                        0,
                        col_area,
                        y + margin_top,
                        bin_data_content,
                        measured,
                        0,
                        Some((para_index, *control)),
                        Alignment::Left,
                        None,
                        0.0,
                        0.0,
                        Some(x + margin_left),
                        None,
                        Some(col_area.y + plan.start),
                        None,
                        false,
                        false,
                        0.0,
                        None,
                        Self::standalone_table_char_border_fill(Some(para), table, styles),
                    );
                }
            }
        }
        if let Some(style) = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .filter(|style| style.border_fill_id > 0)
        {
            if let (Some(first), Some(last)) =
                (paragraph_fill_bands.first(), paragraph_fill_bands.last())
            {
                let (left, width) = self.border_box_override.get().unwrap_or({
                    if style.border_ignore_margin {
                        (
                            col_area.x + style.margin_left,
                            col_area.width - style.margin_left - style.margin_right,
                        )
                    } else {
                        (col_area.x, col_area.width)
                    }
                });
                let top = if style.border_ignore_margin {
                    first.top
                } else {
                    col_area.y + plan.start
                };
                self.para_border_ranges.borrow_mut().push((
                    style.border_fill_id,
                    left - style.border_spacing[0],
                    top,
                    width + style.border_spacing[0] + style.border_spacing[1],
                    last.bottom,
                    style.border_spacing[2],
                    style.border_spacing[3],
                    false,
                    false,
                    para_index,
                    paragraph_fill_bands,
                ));
            }
        }
    }

    /// Horizontal pen for a control on a valid saved line. Alignment uses the
    /// complete line (text on both sides and all objects), then advances only
    /// through the ordered prefix. Whole and continued cells use this result
    /// when their text compositor did not emit the inline object itself.
    pub(crate) fn stored_inline_control_pen(
        &self,
        para: &Paragraph,
        composed: &ComposedParagraph,
        control_index: usize,
        styles: &ResolvedStyleSet,
        area: &LayoutRect,
    ) -> Option<f64> {
        // [#8995] 저장 줄이 없는 재조판 문단도 composed 줄이 개체의 줄 소속과 앞 글자 폭을
        // 담으므로 같은 펜 계산을 쓴다. 그 문단을 빼면 표 앞 공백 폭이 사라져 TAC 표가 줄
        // 맨 앞에서 시작한다(공개 결재 문서 본문 칸: 공백 2칸 15px 왼쪽).
        if para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty {
            return None;
        }
        // Preserve the original PARA_TEXT axis. Projecting controls onto
        // visible characters collapses distinct objects in the same text gap
        // and can put a later-line object back after the preceding picture.
        let owners = composed.control_line_owners(para);
        let owner = (*owners.get(control_index)?)?;
        let line = composed.lines.get(owner)?;
        let positions = para.control_text_positions();
        let position = *positions.get(control_index)?;
        let mut remaining = position.checked_sub(line.char_start)?;
        let mut prefix_width = 0.0;
        let mut occupied_width = 0.0;
        let mut tab_index = stored_tab_index_before_line(composed, line);
        for run in &line.runs {
            let mut style = run.text_style(styles);
            let text = effective_text_for_metrics(run);
            // 글줄 배치와 같이 저장된 탭 전진폭을 쓴다. 기본 탭 간격으로 재면 탭 뒤 표가 그
            // 차이만큼 밀린다(문서 #755 25쪽: 저장 탭 1414HU + 표 40779HU, 오른쪽 정렬).
            if text.contains('\t') {
                style.inline_tabs = tab_frame::geometry_inline_tabs(
                    &composed.tab_extended,
                    tab_index,
                    !self.profile.get().hwp3_external_realign(),
                );
                tab_index += text.matches('\t').count();
            }
            let prefix: String = text.chars().take(remaining).collect();
            remaining = remaining.saturating_sub(prefix.chars().count());
            prefix_width += estimate_text_width(&prefix, &style);
            occupied_width += estimate_text_width(&text, &style);
        }
        let mut last_inline_object_pos = None;
        let mut inline_table_count = 0;
        let mut other_inline_object = false;
        for (index, control) in para.controls.iter().enumerate() {
            if owners.get(index).copied().flatten() != Some(owner) {
                continue;
            }
            let width = match control {
                Control::Table(table) if table.common.treat_as_char => {
                    hwpunit_to_px(table.common.width as i32, self.dpi)
                        * self.render_table_width_scale(table)
                        + hwpunit_to_px(
                            i32::from(table.outer_margin_left)
                                + i32::from(table.outer_margin_right),
                            self.dpi,
                        )
                }
                Control::Picture(picture) if picture.common.treat_as_char => {
                    hwpunit_to_px(picture.common.width as i32, self.dpi)
                        + hwpunit_to_px(
                            i32::from(picture.common.margin.left)
                                + i32::from(picture.common.margin.right),
                            self.dpi,
                        )
                }
                Control::Shape(shape) if shape.common().treat_as_char => {
                    let common = shape.common();
                    hwpunit_to_px(common.width as i32, self.dpi)
                        + hwpunit_to_px(
                            i32::from(common.margin.left) + i32::from(common.margin.right),
                            self.dpi,
                        )
                }
                Control::Equation(equation) => hwpunit_to_px(
                    crate::renderer::equation::flow_width_hwp(equation) as i32,
                    self.dpi,
                ),
                _ => continue,
            };
            if matches!(control, Control::Table(_)) {
                inline_table_count += 1;
            } else {
                other_inline_object = true;
            }
            occupied_width += width;
            last_inline_object_pos =
                Some(last_inline_object_pos.unwrap_or(0).max(positions[index]));
            if index < control_index {
                prefix_width += width;
            }
        }
        let style = styles.para_styles.get(para.para_shape_id as usize)?;
        // The ordinary text path excludes terminal alignment space, while
        // preserving space before the last object and the cursor advance.
        occupied_width -= trailing_space_width_after_last_inline_object(
            line,
            last_inline_object_pos,
            styles,
            style.alignment == Alignment::Center,
            estimate_text_width,
        );
        // 텍스트와 같은 원본 줄 소속의 들여쓰기·내어쓰기 결과를 소비한다.
        let indent = crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
            style.indent,
            owner,
            Some(para),
            composed.lines.len(),
            true,
            area.width - style.margin_left - style.margin_right,
            self.dpi,
        );
        // 이어지는 줄의 개체도 같은 줄의 글처럼 목록 마커 영역 뒤에서 시작한다. 문서 #727 7쪽
        // 한컴 2020 Print: 글머리표 문단의 둘째 줄 표가 첫 줄 본문과 같은 x(30px 안쪽)에 선다.
        let indent = indent
            + (owner > 0)
                .then(|| list_marker_geometry(para, styles))
                .flatten()
                .map_or(0.0, |geometry| geometry.rest_line_px);
        let styled_left = style.margin_left + indent;
        // [#11057] 조합된 줄에 속한 표는 저장 영역이 없어도 앞 글자 폭과
        // 문단 스타일의 유효 폭을 쓴다. 일부 저장 줄만 누락된 경우는 제외한다.
        let stored = para.line_segs.get(owner);
        if stored.is_none()
            && !crate::renderer::height_measurer::single_unstored_inline_table_host(para)
        {
            return None;
        }
        // A complete natural saved line owns its horizontal region. Paragraph
        // hanging indent is a reflow input, not a replacement for that region.
        let current_region = stored
            .filter(|_| composed.frame_owns_inline_table(control_index))
            .map(|stored| {
                let indentation = if stored.tag & LineSeg::TAG_INDENTATION != 0 {
                    style.indent.abs()
                } else {
                    0.0
                };
                (
                    hwpunit_to_px(stored.column_start, self.dpi) + indentation,
                    hwpunit_to_px(stored.segment_width, self.dpi) - indentation,
                )
            });
        // [#7840] 저장 `column_start` 가 문단 자신의 `margin_left` 로 설명되면 그 영역은
        // 여백까지만 담고 줄 들여쓰기는 담지 않는다 — 글줄은 그 위에 들여쓰기를 더해 놓인다.
        // 같은 줄의 글자처럼 취급 개체도 같은 원점을 쓴다(148738070 4쪽 내어쓰기 둘째 줄의
        // 중첩 표: 저장 cs 550HU 에서 내어쓰기 13.33px 를 빠뜨려 정본보다 13px 왼쪽).
        let stored_region = stored
            .filter(|stored| {
                stored.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && stored.column_start >= 0
                    && stored.segment_width > 0
                    && stored
                        .column_start
                        .saturating_add(stored.segment_width)
                        .saturating_add(super::super::px_to_hwpunit(style.margin_right, self.dpi))
                        .abs_diff(super::super::px_to_hwpunit(area.width, self.dpi))
                        <= 1
            })
            .map(|stored| {
                let column_start_is_own_margin = stored
                    .column_start
                    .abs_diff(super::super::px_to_hwpunit(style.margin_left, self.dpi))
                    <= EMPTY_LINE_OWN_MARGIN_TOLERANCE_HU as u32;
                let indent = if column_start_is_own_margin {
                    indent
                } else {
                    0.0
                };
                (
                    hwpunit_to_px(stored.column_start, self.dpi) + indent,
                    (hwpunit_to_px(stored.segment_width, self.dpi) - indent).max(0.0),
                )
            });
        let (left_margin, width) = current_region.or(stored_region).unwrap_or((
            styled_left,
            (area.width - styled_left - style.margin_right).max(0.0),
        ));
        // An overfull saved row of tables in an empty host cannot certify
        // a shared horizontal pen. Pagination emits those tables separately;
        // preserve the ordinary per-table alignment instead of carrying a pen
        // from a different physical row (and potentially a different page).
        if para.text.is_empty()
            && stored.is_some_and(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            && inline_table_count > 1
            && !other_inline_object
            && occupied_width > width + hwpunit_to_px(1, self.dpi)
        {
            return None;
        }
        // 줄 정보가 없으면 앞 글과 표를 합한 폭이 줄을 넘을 때 표가 다음 줄로 내려간다. 앞 글의
        // 폭은 앞 줄의 몫이므로 그 펜을 넘겨주지 않는다.
        if stored.is_none()
            && prefix_width > 0.0
            && occupied_width > width + hwpunit_to_px(1, self.dpi)
        {
            return None;
        }
        let free_width = (width - occupied_width).max(0.0);
        let alignment = match style.alignment {
            Alignment::Center | Alignment::Distribute => free_width / 2.0,
            Alignment::Right => free_width,
            Alignment::Justify | Alignment::Split
                if needs_word_distribution(
                    style.alignment,
                    owner + 1 == composed.lines.len(),
                    line.has_line_break,
                ) =>
            {
                let end = composed
                    .lines
                    .get(owner + 1)
                    .map_or(para.text.chars().count(), |next| next.char_start);
                free_width
                    * justified_space_share_before_control(
                        para,
                        &owners,
                        owner,
                        control_index,
                        line.char_start..end,
                    )
            }
            _ => 0.0,
        };
        Some(area.x + left_margin + alignment + prefix_width)
    }

    pub(crate) fn layout_inline_table_paragraph(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        y_start: f64,
        section_index: usize,
        para_index: usize,
        bin_data_content: &[BinDataContent],
        measured_tables: &[MeasuredTable],
    ) -> InlineTableParagraphGeometry {
        use crate::model::control::Control;

        // 1. 문단 스타일 조회
        let para_style_id = composed
            .map(|c| c.para_style_id as usize)
            .unwrap_or(para.para_shape_id as usize);
        let para_style = styles.para_styles.get(para_style_id);
        // 아래 배치는 줄 나눔·줄 높이·줄 간격을 줄 기록에서 읽는다. 책갈피처럼 줄 기록 없이
        // 저장되는 문단은 문서를 열 때 줄을 새로 만들고, 그 줄에는 합성 표식이 붙는다. 이 함수는
        // 합성 표식이 붙은 줄의 세로 자리를 쓰지 않으므로, 뒤 줄이 표 높이만큼 내려오지 않고 다음
        // 문단이 표에 붙는다. 지금 글과 표로 만든 줄이므로 표식을 걷어 넘긴다. 줄이 없으면 만든다.
        let own_lines = para.line_segs.iter().all(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        });
        let lined;
        let para = if !para.text.is_empty() && (own_lines || para.stored_text_partition_is_dirty())
        {
            let mut rebuilt = para.clone();
            if rebuilt.line_segs.is_empty() {
                crate::renderer::composer::reflow_line_segs(
                    &mut rebuilt,
                    crate::renderer::composer::ParagraphBox::body_for_style(
                        col_area.width,
                        para_style,
                        self.dpi,
                    ),
                    styles,
                    self.dpi,
                );
            }
            for line in &mut rebuilt.line_segs {
                line.tag &= !crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
            }
            rebuilt.stored_text_partition_dirty = false;
            lined = rebuilt;
            &lined
        } else {
            para
        };
        let margin_left = para_style.map(|s| s.margin_left).unwrap_or(0.0);
        let margin_right = para_style.map(|s| s.margin_right).unwrap_or(0.0);
        let spacing_before = crate::renderer::hwp3_variant_flow_spacing_before(
            para_style.map(|s| s.spacing_before).unwrap_or(0.0),
            self.use_hwp3_origin_flow_spacing_before.get(),
        );
        let spacing_after = para_style.map(|s| s.spacing_after).unwrap_or(0.0);
        let alignment = para_style.map(|s| s.alignment).unwrap_or(Alignment::Left);

        // 2. treat_as_char 표 목록과 폭 수집
        let inline_tables: Vec<(usize, &crate::model::table::Table)> = para
            .controls
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                if let Control::Table(t) = c {
                    if t.common.treat_as_char {
                        return Some((i, t.as_ref()));
                    }
                }
                None
            })
            .collect();
        let flow_anchor_y = y_start + spacing_before;
        let has_detached_para_object = inline_tables.iter().any(|(_, table)| {
            table
                .cells
                .iter()
                .flat_map(|cell| cell.paragraphs.iter())
                .flat_map(|p| p.controls.iter())
                .any(|ctrl| match ctrl {
                    Control::Picture(pic) => {
                        !pic.common.treat_as_char
                            && !pic.common.flow_with_text
                            && matches!(
                                pic.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            )
                            && matches!(
                                pic.common.vert_rel_to,
                                crate::model::shape::VertRelTo::Para
                            )
                    }
                    Control::Shape(shape) => {
                        let common = shape.common();
                        !common.treat_as_char
                            && !common.flow_with_text
                            && matches!(
                                common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            )
                            && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                    }
                    _ => false,
                })
        });
        let inline_table_line_shift = if has_detached_para_object {
            para.line_segs
                .first()
                .filter(|seg| seg.vertical_pos > 0)
                .map(|seg| hwpunit_to_px(seg.vertical_pos, self.dpi))
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let y = flow_anchor_y + inline_table_line_shift;
        let table_para_y = if inline_table_line_shift > 0.0 {
            Some(flow_anchor_y)
        } else {
            None
        };

        // 3. char_offsets 갭 분석으로 텍스트 세그먼트 분할
        // 확장 컨트롤은 8 UTF-16 코드 유닛을 차지
        let text_chars: Vec<char> = para.text.chars().collect();
        let metric_scope = super::super::composer::supplemental_clusters::ParagraphMetricScope::new(
            &text_chars,
            styles,
        );
        let offsets = &para.char_offsets;

        // 텍스트 세그먼트 분리: 갭이 8 이상이면 컨트롤 위치
        let mut segments: Vec<(usize, usize)> = Vec::new(); // (start_char_idx, end_char_idx)

        // 선행 컨트롤 감지: 첫 텍스트 문자 앞에 컨트롤이 있으면 빈 세그먼트 추가.
        //
        // [#6601] 종전에는 `offsets[0] / 8` 로 셌다. 그 값은 **모든** 선행 컨트롤을
        // 세므로(구역정의·단정의 등 비-인라인 포함) 실제보다 크게 나오고, 그만큼 빈
        // 세그먼트를 더 앞세워 **표와 텍스트의 순서가 뒤집힌다.**
        //
        // 실측 `36331407_결재문서본문.hwpx` pi=0:
        //
        // ```text
        // controls = [구역정의(0), 단정의(0), 표(0), 표(3)]   text = "   " (3칸)
        // offsets[0] = 24 → num_leading = 3 → 빈 세그먼트 2개
        //   배치 순서  빈 · 표0 · 빈 · 표1 · 텍스트   ← 공백 45px 이 두 표 뒤로
        //   한/글      표0 · 텍스트 · 표1            ← 공백이 두 표 사이 (33.75pt)
        // ```
        //
        // 선행 개수는 **인라인 표 중 문자 위치가 0 인 것**으로 센다.
        let control_positions_for_lead = para.control_text_positions();
        let leading_inline_tables = inline_tables
            .iter()
            .filter(|(ctrl_idx, _)| {
                control_positions_for_lead
                    .get(*ctrl_idx)
                    .is_some_and(|&position| position == 0)
            })
            .count();
        for _ in 0..leading_inline_tables {
            segments.push((0, 0)); // 빈 세그먼트 → 표가 텍스트 앞에 배치됨
        }

        let mut seg_start = 0;
        for i in 1..offsets.len() {
            // [#7344] 탭은 가시 글자이면서 원시 스트림 8유닛을 차지한다(HWP5 `0x09`,
            // HWPX `'\t'` 폭 8 — `control_text_positions` 와 같은 축). 그 stride 를 컨트롤
            // 갭으로 읽으면 탭마다 세그먼트가 갈리고, 표가 **첫 탭 바로 뒤**에 놓인다
            // (36494836 pi=2: 탭 4개 → 표 → 공백 6개 가 탭 1개 → 표 → 탭 3개+공백 이 됨).
            let prev_char_utf16_len = if text_chars[i - 1] == '\t' {
                8u32
            } else if text_chars[i - 1] >= '\u{10000}' {
                2
            } else {
                1
            };
            let gap = offsets[i] - offsets[i - 1];
            // 8유닛 슬롯에 표가 없는 갭(책갈피·누름틀 등)에서는 나누지 않는다. 나누면
            // 세그먼트와 표의 짝이 밀려 표가 앞쪽 갭 자리에 그려진다. 슬롯 없는 갭(HWP3
            // 자리표시 글자 뒤 7유닛)은 종전대로 나눈다.
            let slots_without_table = gap.saturating_sub(prev_char_utf16_len) >= 8
                && !inline_tables
                    .iter()
                    .any(|(table, _)| control_positions_for_lead.get(*table) == Some(&i));
            if gap > prev_char_utf16_len + 4 && !slots_without_table {
                segments.push((seg_start, i));
                seg_start = i;
            }
        }
        segments.push((seg_start, text_chars.len()));

        // 배치 순서: segment[0], table[0], segment[1], table[1], ...
        // 선행 컨트롤이 있으면: empty_seg, table[0], text_seg, table[1], ...

        // 4. 각 요소의 폭 계산
        // 4a. 표 폭 계산
        let table_widths: Vec<f64> = inline_tables
            .iter()
            .map(|(_, t)| {
                // col_widths로부터 table_width 계산
                let col_count = t.col_count as usize;
                let cell_spacing = hwpunit_to_px(t.cell_spacing as i32, self.dpi);
                let mut col_widths = vec![0.0f64; col_count];
                for cell in &t.cells {
                    let c = cell.col as usize;
                    let span = cell.col_span.max(1) as usize;
                    if c + span <= col_count {
                        let w = hwpunit_to_px(cell.width as i32, self.dpi);
                        if span == 1 {
                            if w > col_widths[c] {
                                col_widths[c] = w;
                            }
                        }
                    }
                }
                let total: f64 = col_widths.iter().sum::<f64>()
                    + cell_spacing * (col_count.saturating_sub(1) as f64);
                total
            })
            .collect();
        // [Issue #3396] 한글은 TAC 표를 "outMargin 포함 폭의 문자"로 배치한다 —
        // 정렬/전진 폭에는 outMargin 좌/우가 포함되고, 괘선(테두리)은
        // pen + outMargin.left 에 그려진다 (오라클 실측: 156678235 p1/p5/p7).
        let table_om_px: Vec<(f64, f64)> = inline_tables
            .iter()
            .map(|(_, t)| {
                (
                    hwpunit_to_px(t.outer_margin_left as i32, self.dpi),
                    hwpunit_to_px(t.outer_margin_right as i32, self.dpi),
                )
            })
            .collect();

        // [#7344] 저장 탭 폭. 일반 문단 경로(`text_style.inline_tabs = composed.tab_extended`)
        // 와 같이 탭마다 한/글이 저장한 전진폭(`tab_extended[k][0]`)을 쓴다. 이 경로는 문단
        // 탭 정의·줄 원점을 싣지 않은 스타일로 재므로, 저장값이 없으면 탭이 줄 원점과 무관한
        // 폴백 정지로 늘어난다(36494836 pi=2: 탭 4개가 저장 4000HU=53.3px 대신 58.8px).
        // 자리표 탭(`tab_ext_is_placeholder`)부터는 저장 폭이 없으므로 종전 계산에 맡긴다.
        let tabs_before: Vec<usize> = std::iter::once(0)
            .chain(text_chars.iter().scan(0usize, |n, &c| {
                if c == '\t' {
                    *n += 1;
                }
                Some(*n)
            }))
            .collect();
        let source_emphasis_graphemes =
            std::cell::OnceCell::<crate::renderer::emphasis::SourceGraphemes>::new();
        let with_stored_tabs = |mut ts: TextStyle, start_char: usize| -> TextStyle {
            if ts.emphasis_dot != 0 {
                source_emphasis_graphemes
                    .get_or_init(|| crate::renderer::emphasis::SourceGraphemes::new(para, styles))
                    .apply_source_style(start_char, &mut ts);
            }
            let first = tabs_before.get(start_char).copied().unwrap_or(0);
            ts.inline_tabs = para
                .tab_extended
                .iter()
                .skip(first)
                .take_while(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext))
                .copied()
                .collect();
            ts
        };

        // 4b. 텍스트 세그먼트 폭 계산
        let char_style_id = para
            .char_shapes
            .first()
            .map(|cs| cs.char_shape_id as u32)
            .unwrap_or(0);

        let mut text_advance = inline_text_advance::InlineTextAdvance::new(
            &text_chars,
            &segments,
            |ch_idx, language| {
                let utf16_pos = offsets[ch_idx];
                let style_id = para
                    .char_shapes
                    .iter()
                    .rev()
                    .find(|shape| shape.start_pos <= utf16_pos)
                    .map_or(char_style_id, |shape| shape.char_shape_id as u32);
                with_stored_tabs(
                    metric_scope.style(styles, style_id, language, ch_idx),
                    ch_idx,
                )
            },
        );
        let text_metrics = inline_table_geometry::InlineTableTextMetrics::new(
            &text_chars,
            &segments,
            |index, _language| text_advance.advance(index),
        );
        let seg_widths: Vec<f64> = segments
            .iter()
            .map(|&(start, end)| text_metrics.width(start, end))
            .collect();

        // 5. 총 폭과 정렬 계산 (TAC 표는 outMargin 좌/우 포함 폭 — Issue #3396)
        // [#6601] 정렬 폭은 **선언 폭**을 우선한다 — `table_widths` 는 열별 셀 폭
        // (`col_span == 1` max 합)이라 병합 셀이 많은 표에서 과소합산된다. 같은 함수
        // 안의 줄넘김 검사(`should_wrap_middle_anchored_table`)는 선언 폭 기반
        // `table_footprint` 를 쓰므로, 둘이 갈리면 정렬이 줄 폭을 잘못 나눠 준다.
        //
        // 실측 `36331407_결재문서본문.hwpx` pi=0 (TAC 표 2개, 한글 2024 는 나란히):
        //
        // ```text
        // table_widths = [172.96, **124.95**]      선언 폭은 33920HU = 452.3px
        // total 350.3 → Center 시작 x 가 +165.0    (실제로 필요한 건 +23.6)
        // 그 165.0 때문에 341.7 + 455.9 = 797.6 > 680.3 → 둘째 표가 줄을 넘는다
        // 선언 폭을 쓰면 176.6 + 455.9 = 632.5 < 680.3 → 한 줄에 나란히
        // ```
        //
        // `#5785` 가 `is_tac_table_inline` 에 세운 계약과 같다.
        let table_declared_widths: Vec<f64> = inline_tables
            .iter()
            .zip(table_widths.iter())
            .map(|((_, t), colsum)| {
                let declared = hwpunit_to_px(t.flow_width_hu() as i32, self.dpi);
                if declared > 0.0 {
                    declared
                } else {
                    *colsum
                }
            })
            .collect();
        // [#7344] 마지막 표 **뒤** 말미 공백은 정렬 폭이 아니다 — 일반 문단 경로의
        // `trailing_space_width_after_last_inline_object`(#6173) 와 같은 규칙이다. 표 앞·사이
        // 공백은 콘텐츠로 남긴다. 세그먼트 배치 순서는 seg[0]·표[0]·seg[1]·…이므로 표 개수와
        // 같은 번호의 세그먼트가 마지막 표 뒤 꼬리다.
        let trailing_space_after_last_table = segments
            .get(inline_tables.len())
            .filter(|_| !inline_tables.is_empty() && segments.len() == inline_tables.len() + 1)
            .map(|&(s, e)| {
                let n = text_chars[s..e]
                    .iter()
                    .rev()
                    .take_while(|c| **c == ' ')
                    .count();
                if n == 0 {
                    return 0.0;
                }
                text_metrics.width(e - n, e)
            })
            .unwrap_or(0.0);
        let total_width: f64 = seg_widths.iter().sum::<f64>() - trailing_space_after_last_table
            + table_declared_widths.iter().sum::<f64>()
            + table_om_px.iter().map(|(l, r)| l + r).sum::<f64>();
        let available_width = col_area.width - margin_left - margin_right;
        // 인라인 표와 앞 텍스트도 같은 첫 글줄의 들여쓰기를 소비한다.
        // 일반 본문·표 단독 경로와 동일하게 원본 줄의 들여쓰기 플래그와
        // 실제 줄 여유를 확인하며, 뒤 글줄의 시작 여백에는 다시 더하지 않는다.
        let first_line_indent =
            crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
                para_style.map_or(0.0, |style| style.indent),
                0,
                Some(para),
                composed.map_or(para.line_segs.len(), |comp| comp.lines.len()),
                !self.profile.get().legacy_hwp3_stored_geometry(),
                available_width,
                self.dpi,
            );
        let marker_geometry = list_marker_geometry(para, styles);
        let first_marker = marker_geometry.map_or(0.0, |geometry| geometry.first_line_px);
        let first_line_left = col_area.x + margin_left + first_line_indent + first_marker;
        let first_line_width = available_width - first_line_indent - first_marker;
        let stored_line_breaks = inline_table_stored_line_breaks(para);
        // 저장 줄 하나의 정렬 폭: 글자, 각주 번호, 그 줄에 놓인 표. 줄 끝 공백은 본문처럼
        // 빼되 표 앞 공백은 내용이다.
        let stored_row_width = |metrics: &inline_table_geometry::InlineTableTextMetrics,
                                line_index: usize,
                                start: usize,
                                end: usize|
         -> f64 {
            let mut content_end = text_chars[start..end]
                .iter()
                .rposition(|ch| !matches!(ch, ' ' | '\u{2007}' | '\n'))
                .map_or(start, |last| start + last + 1);
            let mut width = 0.0;
            for (index, (control, _)) in inline_tables.iter().enumerate() {
                if super::control_line_seg_index(para, *control) == Some(line_index) {
                    let (left, right) = table_om_px[index];
                    width += table_declared_widths[index] + left + right;
                    if let Some(&position) = control_positions_for_lead.get(*control) {
                        content_end = content_end.max(position.min(end));
                    }
                }
            }
            for &(position, number, control) in
                composed.map_or(&[][..], |comp| comp.footnote_positions.as_slice())
            {
                if (start..end).contains(&position) {
                    width += super::note_reference::reference(
                        para.controls.get(control),
                        number,
                        styles,
                        super::note_reference::control_style_id(Some(para), control, char_style_id),
                        control,
                    )
                    .width;
                }
            }
            width + metrics.width(start, content_end)
        };
        // #8480 저장 줄이 나뉘면 첫 줄에 놓인 글자와 표만으로 첫 줄을 정렬한다.
        let first_row_width = match stored_line_breaks.first() {
            Some(&(end, _)) if end > 0 => stored_row_width(&text_metrics, 0, 0, end),
            _ => total_width,
        };
        let start_x = match alignment {
            Alignment::Center | Alignment::Distribute => {
                first_line_left + (first_line_width - first_row_width).max(0.0) / 2.0
            }
            Alignment::Right => first_line_left + (first_line_width - first_row_width).max(0.0),
            // 나눔 정렬은 마지막 줄에서도 남는 폭을 공백에 나눈다. 글자 없이 공백 뒤에 표 하나만
            // 있으면 그 공백이 모두 벌어져 표가 줄 오른쪽 끝에 놓인다(한/글 2020 Print: 문서
            // #568 1쪽, 공백 다섯 칸 뒤의 안내문 표).
            Alignment::Split
                if !text_chars.is_empty()
                    && text_chars.iter().all(|ch| *ch == ' ')
                    && matches!(inline_tables.as_slice(), [(control, _)]
                        if control_positions_for_lead.get(*control) == Some(&text_chars.len())) =>
            {
                first_line_left + (first_line_width - first_row_width).max(0.0)
            }
            _ => first_line_left,
        };

        // 6. 줄 높이 계산 (line_seg 기반)
        // line_seg[0]은 표를 포함한 줄 (표 높이 반영), line_seg[1]은 텍스트 줄
        //
        // [#6078] 단, 그 순서는 **가정이 아니라 조회**여야 한다. HWP3 국세청 납세담보
        // 확인서는 반대로 저장한다 — `ls[0] lh=1300`(제목 텍스트 줄), `ls[1] lh=67616`
        // (표 줄). 0/1 을 고정하면 `￼` 자리표시 조각이 **표 줄의 baseline**(57473HU
        // =766.3px)을 텍스트 줄 높이로 받아 문단 바닥을 표 높이만큼 한 번 더 밀고,
        // 뒤 문단(용지 규격 줄)이 용지 밖(+827px)으로 나가 소실된다. 표가 실제로 속한
        // seg 는 `control_line_seg_index` 가 안다.
        //
        // 판별은 **기하**로 한다 — 표를 담을 수 있는 줄 높이를 가진 seg 가 표 줄이다.
        // (`control_line_seg_index` 는 선행 컨트롤에서 0 대신 1 을 돌려준다: 컨트롤이
        // 문자 0 이고 첫 글자 offset 이 8 이면 `p >= start_txt` 가 0 >= 0 으로 참이 된다.
        // 정책연구용역사업 중간진도보고서 pi=428 이 그 형상 — 표 h=13956 이 ls[0]
        // lh=16086 에 담기는데 seg 1(lh=1000)을 표 줄로 오인해 되레 깨진다.)
        let table_seg_index = inline_tables
            .first()
            .and_then(|(_, tbl)| {
                let need = tbl.common.height;
                para.line_segs
                    .iter()
                    .enumerate()
                    .filter(|(_, seg)| seg.line_height as u32 >= need)
                    .map(|(idx, _)| idx)
                    .next()
            })
            .unwrap_or(0);
        let text_seg_index = (0..para.line_segs.len()).find(|idx| *idx != table_seg_index);
        let table_seg = para.line_segs.get(table_seg_index);
        let text_seg = text_seg_index.and_then(|idx| para.line_segs.get(idx));

        let line_height = if let Some(ls) = table_seg {
            hwpunit_to_px(ls.line_height, self.dpi)
        } else {
            hwpunit_to_px(400, self.dpi)
        };
        let line_spacing = if let Some(ls) = table_seg {
            hwpunit_to_px(ls.line_spacing, self.dpi)
        } else {
            0.0
        };
        // 폰트 어센트 보정용: 문단 내 최대 폰트 크기
        let para_max_font_size = {
            let default_cs = para
                .char_shapes
                .first()
                .map(|cs| cs.char_shape_id as u32)
                .unwrap_or(0);
            let ts = resolved_to_text_style(styles, default_cs, 0);
            ts.effective_font_size()
        };

        // [#7018] **런이 속한 저장 줄의 baseline 을 쓴다** — 문단 단위 판정이 아니다.
        //
        // 한/글은 자리차지 표를 담는 문단을 `textpos` 로 줄로 가른다. 표가 줄 하나를 통째로
        // 가지면(`2769535` 2쪽) 그 앞 텍스트는 **자기 줄**에 앉고, 표와 같은 줄에 얹히는
        // 진짜 인라인 형상이면 표 줄에 앉는다. 어느 쪽인지는 문단 전체에 한 번 정할 값이
        // 아니라 **런마다** 그 런이 속한 줄로 정해진다 — 여러 텍스트 줄·여러 표가 있는
        // 문단에서 첫 표의 판정이 다른 줄로 번지면 안 된다 (PR #7044 검토 지적 2).
        //
        // 축: `LineSeg.textpos` 와 `para.char_offsets` 는 같은 문단 UTF-16 축이고 **컨트롤
        // 슬롯을 포함**한다(`char_offsets[i]` = `text[i]` 의 원본 UTF-16 인덱스). 그래서
        // 글자 인덱스를 `char_offsets` 로 그 축에 올려 비교한다 — `para.text` 문자만
        // 합산하면 선행 컨트롤이 있는 문단에서 어긋난다 (검토 지적 3).
        //
        // 실측(2769535 2쪽 `  마. 행정박물류` + 자리차지 표):
        //   seg[0] textpos=0  bl=1020  (13.6px)   ← 글자 줄
        //   seg[1] textpos=11 bl=13423 (179.0px)  ← 표 줄
        // 종전에는 글자 런이 179.0px 를 받아 baseline 이 605.8+179.0=784.8 에 찍혔다.
        // 한/글 2020 오라클 잉크는 605.5..620.5 이고 seg[0] 로 계산한 619.4 와 맞는다.
        let stored_line_baseline_at = |char_idx: usize| -> Option<f64> {
            if para.line_segs.len() < 2 {
                return None;
            }
            let pos = *para.char_offsets.get(char_idx)?;
            let idx = (0..para.line_segs.len())
                .rev()
                .find(|i| para.line_seg_text_start(*i) <= pos)?;
            let seg = para.line_segs.get(idx)?;
            // 첫 글자모양이 이 줄의 글자보다 크면 그 크기로 기준선을 내리지 않는다. 내리면 작은
            // 글자 줄이 줄 상자 아래로 밀려 다음 줄이나 다음 문단과 겹친다.
            let line_start = para.line_seg_text_start(idx);
            let line_end = if idx + 1 < para.line_segs.len() {
                para.line_seg_text_start(idx + 1)
            } else {
                u32::MAX
            };
            let line_max_font_size = para
                .char_shapes
                .iter()
                .enumerate()
                .filter(|(order, shape)| {
                    shape.start_pos < line_end
                        && para
                            .char_shapes
                            .get(order + 1)
                            .is_none_or(|next| next.start_pos > line_start)
                })
                .map(|(_, shape)| {
                    resolved_to_text_style(styles, shape.char_shape_id, 0).effective_font_size()
                })
                .fold(0.0, f64::max);
            Some(ensure_min_baseline(
                hwpunit_to_px(seg.baseline_distance, self.dpi),
                para_max_font_size.min(line_max_font_size),
            ))
        };
        let baseline_dist = if let Some(ls) = table_seg {
            ensure_min_baseline(
                hwpunit_to_px(ls.baseline_distance, self.dpi),
                para_max_font_size,
            )
        } else {
            line_height * 0.8
        };
        // 저장 머리말의 한 줄에 표만 있고 표가 줄 높이에 영향을 주지 않으면
        // 저장 기준선에 표 높이의 85% 지점을 맞춘다. 한/글 2020에서 같은
        // 1행 표의 호스트 줄을 1000→1400 HU로 바꾸면 괘선과 글자가 함께 내려간다.
        let header_table_baseline = match (para.controls.as_slice(), para.line_segs.as_slice()) {
            ([Control::Table(table)], [line])
                if matches!(col_node.node_type, RenderNodeType::Header)
                    && self.profile.get().hwp5_stored_pagination_layout()
                    && para.text.is_empty()
                    && !para.stored_text_partition_is_dirty()
                    && table.common.treat_as_char
                    && !table.common.affect_line_spacing
                    && table.row_count == 1
                    && table.caption.is_none()
                    && table.outer_margin_top == 0
                    && table.outer_margin_bottom == 0
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                        == 0
                    && line.baseline_distance > 0
                    && line.baseline_distance <= line.line_height =>
            {
                Some(hwpunit_to_px(line.baseline_distance, self.dpi))
            }
            _ => None,
        };
        // 텍스트 줄(표 아래) 전용 메트릭: 표 줄이 아닌 seg 가 있으면 사용
        let text_line_baseline = if let Some(ls) = text_seg {
            ensure_min_baseline(
                hwpunit_to_px(ls.baseline_distance, self.dpi),
                para_max_font_size,
            )
        } else {
            baseline_dist
        };
        let text_line_height = if let Some(ls) = text_seg {
            hwpunit_to_px(ls.line_height, self.dpi)
        } else {
            line_height
        };
        let text_line_spacing = if let Some(ls) = text_seg {
            hwpunit_to_px(ls.line_spacing, self.dpi)
        } else {
            line_spacing
        };

        // 7. 가로 배치: 텍스트 세그먼트와 표를 순차 배치
        let right_margin = col_area.x + col_area.width - margin_right;
        let line_start_x = col_area.x + margin_left;
        // 둘째 줄부터의 줄머리는 목록 머리표가 없어도 문단 내어쓰기를 따른다(07362 343쪽
        // pi=2902: 내어쓰기 -4420, 강제 줄 나눔 뒤 줄의 공백·TAC 표가 줄머리 2210 에서 시작).
        let continuation_indent =
            crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
                para_style.map_or(0.0, |style| style.indent),
                1,
                Some(para),
                composed.map_or(para.line_segs.len(), |comp| comp.lines.len()),
                !self.profile.get().legacy_hwp3_stored_geometry(),
                available_width,
                self.dpi,
            ) + marker_geometry.map_or(0.0, |geometry| geometry.rest_line_px);
        let continuation_line_start_x = line_start_x + continuation_indent;
        let table_outer_widths: Vec<(usize, f64)> = inline_tables
            .iter()
            .zip(&table_declared_widths)
            .zip(&table_om_px)
            .map(|(((index, _), width), (left, right))| (*index, width + left + right))
            .collect();
        text_advance.justify_stored_lines(
            &text_chars,
            para,
            composed,
            styles,
            &table_outer_widths,
            inline_text_advance::StoredLineFrame {
                column_x: col_area.x,
                first_x: start_x,
                continuation_x: continuation_line_start_x,
                dpi: self.dpi,
            },
            |index, language| {
                let utf16_pos = offsets[index];
                let style_id = para
                    .char_shapes
                    .iter()
                    .rev()
                    .find(|shape| shape.start_pos <= utf16_pos)
                    .map_or(char_style_id, |shape| shape.char_shape_id as u32);
                with_stored_tabs(metric_scope.style(styles, style_id, language, index), index)
            },
        );
        // HWP3의 실제 표 소속 저장 줄은 해당 글자 사이 공백 보정도 보존한다.
        // 표가 차지한 폭을 함께 세어 현재 가용 폭을 넘기는 낡은 보정은 쓰지 않는다.
        if styles.source_hwp3_native
            && alignment == Alignment::Justify
            && !para.stored_text_partition_is_dirty()
            && table_seg_index + 1 < para.line_segs.len()
        {
            let start = if table_seg_index == 0 {
                0
            } else {
                stored_line_breaks
                    .iter()
                    .find(|(_, index)| *index == table_seg_index)
                    .map_or(text_chars.len(), |(start, _)| *start)
            };
            let end = stored_line_breaks
                .iter()
                .find(|(_, index)| *index > table_seg_index)
                .map_or(text_chars.len(), |(end, _)| *end);
            if let Some((raw_start, correction)) =
                para.hwp3_saved_space_corrections.get(table_seg_index)
            {
                if table_seg.is_some_and(|line| {
                    line.text_start == *raw_start
                        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                }) && start < end
                    && !text_chars[start..end].contains(&'\t')
                {
                    let owned_width: f64 = inline_tables
                        .iter()
                        .zip(&table_declared_widths)
                        .zip(&table_om_px)
                        .filter(|(((index, _), _), _)| {
                            control_positions_for_lead
                                .get(*index)
                                .is_some_and(|position| (start..end).contains(position))
                        })
                        .map(|(((_, _), width), (left, right))| width + left + right)
                        .sum();
                    let line_left = if table_seg_index == 0 {
                        start_x
                    } else {
                        continuation_line_start_x
                    };
                    text_advance.apply_saved_table_line_spacing(
                        &text_chars,
                        start,
                        end,
                        hwpunit_to_px(i32::from(*correction) * 4, self.dpi),
                        right_margin - line_left - owned_width,
                        hwpunit_to_px(4, self.dpi),
                    );
                }
            }
        }
        let text_metrics = inline_table_geometry::InlineTableTextMetrics::new(
            &text_chars,
            &segments,
            |index, _language| text_advance.advance(index),
        );
        if let (Some(geometry), Some((text, head))) = (
            marker_geometry.filter(|geometry| geometry.marker_visible),
            composed.and_then(|comp| comp.numbering_text.as_ref()),
        ) {
            let style = marker_char_style(
                styles,
                *head,
                text,
                paragraph_end_char_shape_id(para).unwrap_or(char_style_id),
                para_style_is_bullet(styles, para_style_id as usize),
            )
            .unwrap_or_else(|| marker_text_style(styles, char_style_id, text));
            let height = para.line_segs.first().map_or(para_max_font_size, |line| {
                hwpunit_to_px(line.line_height, self.dpi)
            });
            let baseline = stored_line_baseline_at(0).unwrap_or(text_line_baseline);
            if let Some(node) = list_marker_paint::node(
                tree,
                styles,
                Some(bin_data_content),
                list_marker_paint::MarkerPaint {
                    text,
                    style,
                    para_style_id: para_style_id as u16,
                    source: (section_index, para_index),
                    cell_context: None,
                    x: start_x + geometry.marker_dx_px,
                    text_y: y,
                    line_height: height,
                    baseline,
                    picture_line_bottom: y + height,
                },
            ) {
                col_node.children.push(node);
            }
        }
        // 텍스트 줄바꿈 시 줄 높이: line_seg[0]은 표 높이를 포함하므로
        // line_seg[1]이 있으면 사용 (텍스트 줄 높이), 없으면 baseline_dist 기반
        let line_step = if let Some(ls) = text_seg {
            hwpunit_to_px(ls.line_height, self.dpi) + hwpunit_to_px(ls.line_spacing, self.dpi)
        } else if let Some(ls) = para.line_segs.first() {
            hwpunit_to_px(ls.line_height, self.dpi) + hwpunit_to_px(ls.line_spacing, self.dpi)
        } else {
            baseline_dist * 1.5
        };

        // [Task #518 Phase 2] LINE_SEG 기반 줄 나눔 위치 결정:
        // ls[1..] 의 text_start (raw UTF-16 위치, controls 포함) 를 char index 로 변환.
        // char_offsets[i] = text_chars[i] 의 원본 UTF-16 위치 → char_offsets[i] >= ts 인 첫 i 가 break.
        //
        // 이전: ctrl_gap 을 paragraph 전체 controls 합으로 over-subtract → controls 가 있는
        // paragraph 에서 saturating 0 으로 항상 break 미감지 (#496 케이스).
        // 이전: ls[1] 만 사용. 다중 줄 paragraph 에서 ls[2..] 무시 → dynamic reflow.
        let line_break_char_indices: Vec<usize> = stored_line_breaks
            .iter()
            .map(|&(char_idx, _)| char_idx)
            .collect();
        if layout_debug_enabled() {
            eprintln!(
                "  LAYOUT_BREAK_INDICES: pi={} indices={:?} (from ls[1..])",
                para_index, line_break_char_indices,
            );
        }

        let mut inline_x = start_x;
        let mut current_y = y;
        let mut table_idx = 0;
        let mut max_table_bottom = y; // 표의 최대 하단 y (표 높이를 줄 높이로 사용하기 위함)
        let mut max_table_outer_bottom = y;
        let realign_stored_row = self.profile.get().hwp3_external_realign();
        let mut stored_row = None; // `current_y` 를 상단으로 정한 저장 줄
        let mut wrapped_below_table = false; // 텍스트가 표 아래로 줄바꿈되었는지
                                             // [Task #518] 다음 break 인덱스 (line_break_char_indices 안에서)
        let mut next_break: usize = 0;
        let control_positions = para.control_text_positions();

        for (s, e) in &segments {
            // 텍스트 세그먼트 렌더링 (줄바꿈 지원)
            if *s < *e {
                let seg_text: String = text_chars[*s..*e].iter().collect();
                if !seg_text.is_empty() {
                    // 문자별로 처리하며 줄바꿈 판단
                    let run_start = *s;
                    let mut line_run_start = *s; // 현재 줄 run의 시작
                    let mut line_run_x = inline_x; // 현재 줄 run의 x 시작
                    let mut current_cs_id = {
                        let utf16_pos = offsets[*s];
                        para.char_shapes
                            .iter()
                            .rev()
                            .find(|cs| cs.start_pos <= utf16_pos)
                            .map(|cs| cs.char_shape_id as u32)
                            .unwrap_or(char_style_id)
                    };
                    // [#7702] 글자의 언어 슬롯 — composer 의 run 분할과 같은 규칙이다(중립
                    // 문자는 앞 글자 언어를 잇는다). run 은 슬롯이 바뀌는 자리에서도 끊고 그
                    // run 의 슬롯으로 잰다. 첫 글자 슬롯으로 run 전체를 재면 `(’24.)` 처럼
                    // 영문 슬롯 따옴표가 한글 슬롯 글꼴 폭으로 잡혀 다음 run 과 겹친다.
                    let mut run_lang: Option<usize> = None;

                    for ch_idx in *s..*e {
                        // 각주 마커 삽입: 현재 문자 위치에 각주가 있으면 먼저 run flush + FootnoteMarker 노드 삽입
                        if let Some(&(_, fn_num, fn_ctrl_idx)) = composed.and_then(|c| {
                            c.footnote_positions
                                .iter()
                                .find(|&&(pos, _, _)| pos == ch_idx)
                        }) {
                            // 현재까지 누적된 run 출력
                            if ch_idx > line_run_start {
                                let run_text: String =
                                    text_chars[line_run_start..ch_idx].iter().collect();
                                let run_ts = with_stored_tabs(
                                    metric_scope.style(
                                        styles,
                                        current_cs_id,
                                        text_advance.language(line_run_start),
                                        line_run_start,
                                    ),
                                    line_run_start,
                                );
                                let run_width = inline_x - line_run_x;
                                let run_bbox_h = stored_line_baseline_at(line_run_start).unwrap_or(
                                    if wrapped_below_table {
                                        text_line_baseline
                                    } else {
                                        baseline_dist
                                    },
                                );
                                let run_id = tree.next_id();
                                let run_node = RenderNode::new(
                                    run_id,
                                    RenderNodeType::TextRun(TextRunNode {
                                        text: run_text,
                                        style: run_ts,
                                        char_shape_id: Some(current_cs_id),
                                        para_shape_id: Some(para_style_id as u16),
                                        section_index: Some(section_index),
                                        para_index: Some(para_index),
                                        char_start: Some(line_run_start + table_idx),
                                        cell_context: None,
                                        is_para_end: false,
                                        is_line_break_end: false,
                                        rotation: 0.0,
                                        is_vertical: false,
                                        char_overlap: None,
                                        border_fill_id: styles
                                            .char_styles
                                            .get(current_cs_id as usize)
                                            .map(|cs| cs.border_fill_id)
                                            .unwrap_or(0),
                                        baseline: run_bbox_h,
                                        field_marker: FieldMarkerType::None,
                                        layout_positions: Some(
                                            text_advance.positions(line_run_start, ch_idx),
                                        ),
                                        display_text: None,
                                    }),
                                    BoundingBox::new(line_run_x, current_y, run_width, run_bbox_h),
                                );
                                col_node.children.push(run_node);
                                line_run_x = inline_x;
                                line_run_start = ch_idx;
                                run_lang = None;
                            }
                            let reference = super::note_reference::reference(
                                para.controls.get(fn_ctrl_idx),
                                fn_num,
                                styles,
                                super::note_reference::control_style_id(
                                    Some(para),
                                    fn_ctrl_idx,
                                    current_cs_id,
                                ),
                                fn_ctrl_idx,
                            );
                            let sup_w = reference.width;
                            let run_bbox_h =
                                stored_line_baseline_at(ch_idx).unwrap_or(if wrapped_below_table {
                                    text_line_baseline
                                } else {
                                    baseline_dist
                                });
                            super::note_reference::append(
                                tree,
                                col_node,
                                &[reference],
                                (inline_x, current_y),
                                (run_bbox_h, run_bbox_h),
                                (section_index, para_index),
                            );
                            inline_x += sup_w;
                            line_run_x = inline_x;
                        }

                        let utf16_pos = offsets[ch_idx];
                        let cs_id = para
                            .char_shapes
                            .iter()
                            .rev()
                            .find(|cs| cs.start_pos <= utf16_pos)
                            .map(|cs| cs.char_shape_id as u32)
                            .unwrap_or(char_style_id);

                        let ch = text_chars[ch_idx];
                        let (lang, ch_w) = text_metrics.at(ch_idx);
                        let ts = with_stored_tabs(
                            metric_scope.style(styles, cs_id, lang, ch_idx),
                            ch_idx,
                        );

                        // 글자모양·언어 슬롯의 실제 메트릭 변경 또는 줄바꿈 시 run을 출력
                        // [Task #518] LINE_SEG 기반 줄 나눔: ls[1..] 의 text_start 위치 모두 사용.
                        // break 가 모두 소진되거나 미존재 시 right_margin 동적 reflow 로 fallback.
                        // [#6181] 저장 나눔으로 넘어간 줄은 그 줄을 소유한 `line_segs`
                        // 인덱스를 함께 들고 간다 — 아래에서 줄 상단을 저장 `vertical_pos`
                        // 로 잡는 데 쓴다.
                        let mut stored_break_seg: Option<usize> = None;
                        let need_wrap = if next_break < line_break_char_indices.len()
                            && ch_idx >= line_break_char_indices[next_break]
                        {
                            stored_break_seg = stored_line_breaks.get(next_break).map(|&(_, s)| s);
                            next_break += 1;
                            true
                        } else if next_break < line_break_char_indices.len() {
                            // [#6180] 아직 도달하지 않은 저장 나눔이 남아 있으면 그것이 이
                            // 줄의 권위다 — 측정 폭이 한 글자 일찍 넘쳐도 접지 않는다.
                            //
                            // 156745974 7쪽 pi=94: 저장 나눔은 35 인데 rhwp 측정 폭이 34 에서
                            // 넘쳐 `안전` 의 `전` 하나가 제 줄로 떨어졌다(2줄이어야 할 문단이
                            // 3줄). 한/글은 `… 협력업체의 안전` 까지 한 줄에 담는다.
                            //
                            // 저장 나눔을 다 쓴 뒤(재래핑 구간)에는 종전대로 폭으로 접는다.
                            false
                        } else {
                            // [#7344] 줄 끝 공백은 오른쪽 여백 밖으로 매달린다 — 폭으로 줄을 접는
                            // 계기가 아니다(일반 문단 조판과 같은 규칙). 정렬 폭에서 말미 공백을
                            // 빼면 표가 여백 끝까지 붙어, 뒤 공백이 새 줄을 열고 문단 전체를 한 줄
                            // 밀었다(36414761 오른쪽 정렬 결재란: 표 + 공백 45개, +96pt).
                            ch != ' '
                                && inline_x + ch_w > right_margin + 0.5
                                && inline_x > line_start_x + 1.0
                        };
                        // 같은 char-shape도 언어별 face/크기/장평/자간을 가진다.
                        // 폭을 측정한 style과 첫 문자의 paint style이 다른 경우만
                        // 나눈다. 슬롯이 달라도 실제 style이 같으면 기존 run을 유지한다.
                        let slot_metrics_changed = ch_idx > line_run_start && {
                            let run_lang = run_lang.unwrap_or(lang);
                            let run_style =
                                metric_scope.style(styles, current_cs_id, run_lang, line_run_start);
                            ts.font_family != run_style.font_family
                                || ts.font_size != run_style.font_size
                                || ts.ratio != run_style.ratio
                                || ts.letter_spacing != run_style.letter_spacing
                                || ts.font_space_em != run_style.font_space_em
                        };
                        let cs_changed = cs_id != current_cs_id
                            || metric_scope.allows(ch_idx) != metric_scope.allows(line_run_start)
                            || slot_metrics_changed
                            || run_lang.is_some_and(|run_lang| run_lang != lang);

                        // 줄바꿈된 텍스트의 BoundingBox 높이: 표 줄 vs 텍스트 줄
                        let run_bbox_h = stored_line_baseline_at(line_run_start).unwrap_or(
                            if wrapped_below_table {
                                text_line_baseline
                            } else {
                                baseline_dist
                            },
                        );

                        if (cs_changed || need_wrap) && ch_idx > line_run_start {
                            // 누적된 run 출력
                            let run_text: String =
                                text_chars[line_run_start..ch_idx].iter().collect();
                            let run_ts = with_stored_tabs(
                                metric_scope.style(
                                    styles,
                                    current_cs_id,
                                    run_lang.unwrap_or(lang),
                                    line_run_start,
                                ),
                                line_run_start,
                            );
                            // [#7702] 글자는 `ch_w` 합으로 놓였다 — 상자도 그 전진량이다.
                            // run 을 다시 재 반올림하면 다음 run 과 몇 px 씩 겹친다.
                            let run_width = inline_x - line_run_x;

                            let run_id = tree.next_id();
                            let run_node = RenderNode::new(
                                run_id,
                                RenderNodeType::TextRun(TextRunNode {
                                    text: run_text,
                                    style: run_ts,
                                    char_shape_id: Some(current_cs_id),
                                    para_shape_id: Some(para_style_id as u16),
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    char_start: Some(line_run_start + table_idx),
                                    cell_context: None,
                                    is_para_end: false,
                                    is_line_break_end: false,
                                    rotation: 0.0,
                                    is_vertical: false,
                                    char_overlap: None,
                                    border_fill_id: styles
                                        .char_styles
                                        .get(current_cs_id as usize)
                                        .map(|cs| cs.border_fill_id)
                                        .unwrap_or(0),
                                    baseline: run_bbox_h,
                                    field_marker: FieldMarkerType::None,
                                    layout_positions: Some(
                                        text_advance.positions(line_run_start, ch_idx),
                                    ),
                                    display_text: None,
                                }),
                                BoundingBox::new(line_run_x, current_y, run_width, run_bbox_h),
                            );
                            col_node.children.push(run_node);
                            line_run_start = ch_idx;
                            line_run_x = inline_x;
                            run_lang = None;
                        }
                        if run_lang.is_none() {
                            run_lang = Some(lang);
                        }

                        if need_wrap {
                            // [#6181] 저장 사다리가 이 줄의 상단을 직접 말하면 그것이
                            // 정답지다 — 표 하단 추정보다 우선한다. 표가 줄 **안**에
                            // 들어가는 형상(`신규` 배지 같은 1×1 TAC 표)에서는 표 하단에
                            // 붙이면 앞 줄 `vertsize` 초과분과 `spacing` 을 함께 버려
                            // 둘째 줄이 첫 줄에 바짝 붙는다(156562368 인쇄 4~9쪽 25줄:
                            // 36.72px 이어야 할 전진이 20.00px).
                            let stored_top = stored_break_seg.and_then(|seg| {
                                inline_table_stored_line_top_offset_px(para, seg, self.dpi)
                            });
                            // 줄바꿈: 표 아래로 넘어가는 경우 표 하단 기준 배치
                            if let Some(offset) = stored_top {
                                current_y = y + offset;
                                wrapped_below_table = true;
                                stored_row = stored_break_seg;
                            } else if !wrapped_below_table && max_table_bottom > y {
                                // 첫 번째 줄바꿈 시 표 아래로 이동
                                // HWP: 표 너비로 인한 텍스트 오버플로우에는 줄간격 미적용
                                // (텍스트만의 오버플로우에는 줄간격 적용)
                                current_y = if realign_stored_row {
                                    max_table_outer_bottom
                                } else {
                                    max_table_bottom
                                };
                                wrapped_below_table = true;
                            } else {
                                current_y += line_step;
                            }
                            if stored_top.is_none() {
                                stored_row = None;
                            }
                            // 저장 줄이면 그 줄의 글자와 표를 함께 문단 정렬에 맞춘다.
                            let aligned_row = stored_break_seg.filter(|_| {
                                matches!(
                                    alignment,
                                    Alignment::Center | Alignment::Distribute | Alignment::Right
                                )
                            });
                            inline_x =
                                aligned_row.map_or(continuation_line_start_x, |line_index| {
                                    let row_end = stored_line_breaks
                                        .get(next_break)
                                        .map_or(text_chars.len(), |&(end, _)| end);
                                    stored_row_start_x(
                                        alignment,
                                        continuation_line_start_x,
                                        right_margin,
                                        stored_row_width(
                                            &text_metrics,
                                            line_index,
                                            ch_idx,
                                            row_end,
                                        ),
                                    )
                                });
                            line_run_x = inline_x;
                        }

                        current_cs_id = cs_id;
                        inline_x += ch_w;
                    }

                    // 남은 run의 BoundingBox 높이
                    // [#7044 검토 지적 1] 마지막 run 도 같은 줄 소속 규칙을 쓴다. 이 문단은
                    // 제목(`charPrIDRef=16`)과 후행 공백·표(`=17`)로 나뉘어, 제목은 스타일
                    // 변경 시 중간 flush 로 위 경로를 타지만 후행 공백은 이 경로로 나온다.
                    let remaining_bbox_h =
                        stored_line_baseline_at(line_run_start).unwrap_or(if wrapped_below_table {
                            text_line_baseline
                        } else {
                            baseline_dist
                        });

                    // 남은 run 출력
                    if line_run_start < *e {
                        let run_text: String = text_chars[line_run_start..*e].iter().collect();
                        let run_ts = metric_scope.style(
                            styles,
                            current_cs_id,
                            text_advance.language(line_run_start),
                            line_run_start,
                        );
                        let run_ts = with_stored_tabs(run_ts, line_run_start);
                        let run_width = inline_x - line_run_x;

                        let run_id = tree.next_id();
                        let run_node = RenderNode::new(
                            run_id,
                            RenderNodeType::TextRun(TextRunNode {
                                text: run_text,
                                style: run_ts,
                                char_shape_id: Some(current_cs_id),
                                para_shape_id: Some(para_style_id as u16),
                                section_index: Some(section_index),
                                para_index: Some(para_index),
                                char_start: Some(line_run_start + table_idx),
                                cell_context: None,
                                is_para_end: false,
                                is_line_break_end: false,
                                rotation: 0.0,
                                is_vertical: false,
                                char_overlap: None,
                                border_fill_id: styles
                                    .char_styles
                                    .get(current_cs_id as usize)
                                    .map(|cs| cs.border_fill_id)
                                    .unwrap_or(0),
                                baseline: remaining_bbox_h,
                                field_marker: FieldMarkerType::None,
                                layout_positions: Some(text_advance.positions(line_run_start, *e)),
                                display_text: None,
                            }),
                            BoundingBox::new(line_run_x, current_y, run_width, remaining_bbox_h),
                        );
                        col_node.children.push(run_node);
                    }
                }
            }

            // 텍스트 세그먼트 뒤의 표 배치
            // 표 하단 = 베이스라인 + outer_margin_bottom
            if table_idx < inline_tables.len() {
                let (ctrl_idx, tbl) = &inline_tables[table_idx];
                let mt = measured_tables
                    .iter()
                    .find(|mt| mt.para_index == para_index && mt.control_index == *ctrl_idx);
                // [#8647] 표 뒤 펜은 정렬 폭과 같은 **선언 폭**으로 전진한다(#6601·#5785 계약).
                // `table_widths`(col_span==1 셀 최댓값 합)는 병합 셀이 많은 표에서 과소합산돼
                // 같은 줄의 다음 표가 앞 표 위에 겹친다(docs#480 표0 149px → 약 30px).
                let tw = table_declared_widths[table_idx];
                let tbl_h = mt
                    .map(|m| m.total_height)
                    .unwrap_or_else(|| hwpunit_to_px(tbl.common.height as i32, self.dpi));
                let table_footprint = tw.max(
                    hwpunit_to_px(tbl.common.width as i32, self.dpi)
                        + hwpunit_to_px(
                            tbl.outer_margin_left as i32 + tbl.outer_margin_right as i32,
                            self.dpi,
                        ),
                );
                // [#7312] 저장 밴드가 `om_top + 선언높이 + om_bottom` 로 **이 표 하나를**
                // 담고 있다고 증명하면(`tac_stored_band_is_outer_box`) 중간앵커 줄바꿈을
                // 적용하지 않는다. 그 술어는 바로 아래 `tac_table_stored_outer_band_top` 의
                // 게이트이기도 하고, `#5729` 가 "참이면 한글은 표 상단을 줄 상단 + om_top 에
                // 앉힌다" 로 계약을 세운 자리다. 곧 **저장 사다리가 "이 표가 이 줄을 통째로
                // 차지한다" 고 말하는데** 폭 판정이 표를 다음 줄로 내려보내면 그 계약이
                // 무력화된다 — 내려간 `current_y` 를 그 함수가 그대로 받기 때문이다.
                //
                // 실측 `36494702_결재문서본문.hwpx` pi=2 (한/글 2022 정본 대조):
                //   저장 ls[0].lh 6896 == om_top 283 + 선언 6330 + om_bottom 283  (오차 0)
                //   occupied 294.00 + footprint 362.09 > line_w 642.53  → 줄바꿈 발동
                //   표 상단   종전 237.5 (= 140.4 + line_step 93.28 + om_top 3.77)
                //             수정 144.2 (= 140.4 + om_top 3.77)        정본 145.7
                //   표 좌단   종전  79.4 (줄 시작으로 되돌림)  수정 373.4  정본 373.9
                //   그 문단 뒤 본문 전체가 181.4px 내려가 있었다(`pi=11` 1050.3 → 868.9,
                //   정본 869.6).
                let stored_outer_top =
                    self.inline_table_stored_owned_top(para, tbl, *ctrl_idx, tbl_h, (y, current_y));
                // 표 위치를 저장 줄에서 얻었으면 가로 위치도 그 줄에서 얻는다. 표가 그 줄의
                // 첫 요소일 때 앞 줄 글자 끝의 펜을 이으면 표가 용지 밖으로 나간다.
                let stored_row_start = stored_outer_top
                    .and_then(|_| stored_row_started_by_table(para, &inline_tables, table_idx));
                let table_wrapped = should_wrap_middle_anchored_table(
                    control_positions.get(*ctrl_idx).copied(),
                    text_chars.len(),
                    inline_x - line_start_x,
                    table_footprint,
                    right_margin - line_start_x,
                ) && !Self::tac_stored_band_is_outer_box(para, tbl)
                    && stored_outer_top.is_none();
                if table_wrapped {
                    stored_row = None;
                    current_y += line_step;
                    inline_x = continuation_line_start_x;
                }
                // 표 뒤 글자가 같은 줄에 이어지면 그 줄의 나눔은 표가 이미 소비했다.
                let shares_row_with_text = stored_row_start.is_some_and(|line_index| {
                    stored_line_breaks
                        .get(next_break)
                        .is_some_and(|&(start, line)| {
                            line == line_index && control_positions.get(*ctrl_idx) == Some(&start)
                        })
                });
                if let Some(offset) = stored_row_start
                    .and_then(|line| inline_table_stored_line_top_offset_px(para, line, self.dpi))
                {
                    current_y = y + offset;
                    stored_row = stored_row_start;
                    if shares_row_with_text {
                        next_break += 1;
                    }
                }
                let (om_left, om_right) = table_om_px[table_idx];
                let om_bottom = hwpunit_to_px(tbl.outer_margin_bottom as i32, self.dpi);
                // [#8653] 한 저장 줄에 TAC 표가 둘 이상이고 그중 하나가 줄을 소유하면(저장
                // 밴드 = 그 표의 바깥 상자), 나머지 표는 소유자의 기준선에 85% 로 앉는다 —
                // 글줄 흐름 경로(`#7150`)와 같은 공통 결과다. 종전 아래 식은 동반 표의 본체
                // 하단을 `기준선 + om_bottom` 에 붙여 결재문서 오른쪽 위 결재 상자가 한컴보다
                // 6.9px 위에 놓였다(36355589: 종전 80.8 · 한컴 87.7 · 공통 식 87.7).
                let line_owner = (!table_wrapped)
                    .then(|| self.tac_line_owner_frame(para, &inline_tables, *ctrl_idx))
                    .flatten();
                let tbl_y = header_table_baseline
                    .map(|baseline| current_y + (baseline - tbl_h * 0.85).max(0.0))
                    .or(stored_outer_top)
                    .or_else(|| {
                        line_owner.map(|(owner_h, owner_om_top)| {
                            super::stored_tac_frame::companion_table_top(
                                current_y,
                                owner_h,
                                owner_om_top,
                                tbl_h,
                            )
                        })
                    })
                    .unwrap_or_else(|| {
                        let raw = current_y + baseline_dist + om_bottom - tbl_h;
                        if raw < current_y {
                            // [#3820] 베이스라인-하단 식이 줄 상단 **위로** 올라가면
                            // (표가 줄의 baseline 여유보다 크다) 그 모델은 성립하지
                            // 않는다. 종전 `.max(current_y)` 는 그때 선언된 위 바깥
                            // 여백을 조용히 버렸다. 한/글은 줄 상단 + `om_top` 에 둔다.
                            //
                            //   간장 기증자 보고서 33쪽 5행11열 (om_top=140HU)
                            //     cur_y 83.16 · base 182.31 · om_b 1.87 · tbl_h 210.75
                            //     raw 56.59 < cur_y  → 종전 83.16 / 한/글 괘선 85.03
                            //     cur_y + om_top = 85.03  (정확 일치)
                            current_y + hwpunit_to_px(tbl.outer_margin_top as i32, self.dpi)
                        } else {
                            raw
                        }
                    });
                // 저장 표가 앞 텍스트와 다른 글줄의 첫 요소라면 그 글줄의
                // 들여쓰기와 정렬을 독립적으로 소비한다. 문단 전체의 공백 폭과
                // 표 폭을 합산하면 가운데 정렬 표가 왼쪽으로 붕괴한다.
                // 저장 줄 나눔이 표 위치에서 시작하면(강제 줄바꿈 뒤 표 등) 표는 그 저장 줄의
                // 첫 요소다. 앞 줄 글자 뒤 펜을 잇지 않는다(07362 352쪽: 「사업단 규모」 뒤
                // 줄바꿈 다음 표 — 한/글은 둘째 줄 내어쓰기 위치에 둔다).
                // 글자 축의 위치만으로는 「표가 앞 줄 끝」과 구별되지 않으므로 바로 앞 글자가
                // 강제 줄바꿈인 경우만 인정한다.
                // 그 저장 줄 번호는 줄 나눔이 직접 말한다(07362 356쪽: 앞 줄 lh 도 표 높이라
                // 높이로 찾은 표 줄은 0 이 된다).
                let table_break_line = control_positions
                    .get(*ctrl_idx)
                    .filter(|&&position| {
                        position > 0 && text_chars.get(position - 1) == Some(&'\n')
                    })
                    .and_then(|&position| {
                        stored_line_breaks
                            .iter()
                            .find(|&&(char_idx, _)| char_idx == position)
                            .map(|&(_, line_index)| line_index)
                    });
                let table_break_line = table_break_line.or(stored_row_start);
                let table_line_index = table_break_line.unwrap_or(table_seg_index);
                let table_pen_x = if table_line_index > 0
                    && (table_break_line.is_some()
                        || (current_y > y + 0.5
                            && (inline_x - continuation_line_start_x).abs() < 0.5))
                {
                    let indent = para_style.map_or(0.0, |style| style.indent);
                    let line_indent =
                        crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
                            indent,
                            table_line_index,
                            Some(para),
                            para.line_segs.len(),
                            !self.profile.get().legacy_hwp3_stored_geometry(),
                            available_width,
                            self.dpi,
                        );
                    let marker =
                        marker_geometry.map_or(0.0, |geometry| geometry.line_px(table_line_index));
                    let left = line_start_x + line_indent + marker;
                    let width = (available_width - line_indent - marker).max(0.0);
                    let footprint = stored_row_start.map_or(
                        table_declared_widths[table_idx] + om_left + om_right,
                        |line| {
                            // 같은 줄에 이어지는 표와 글자도 정렬 폭에 넣는다.
                            let row_end = if shares_row_with_text {
                                stored_line_breaks
                                    .get(next_break)
                                    .map_or(text_chars.len(), |&(end, _)| end)
                            } else {
                                *e
                            };
                            stored_row_width(&text_metrics, line, *e, row_end)
                        },
                    );
                    stored_row_start_x(alignment, left, left + width, footprint)
                } else {
                    inline_x
                };

                let table_bottom = self.layout_table(
                    tree,
                    col_node,
                    tbl,
                    section_index,
                    styles,
                    0,
                    col_area,
                    tbl_y,
                    bin_data_content,
                    mt,
                    0,
                    Some((para_index, *ctrl_idx)),
                    Alignment::Left,
                    None,
                    0.0,
                    0.0,
                    Some(table_pen_x + om_left),
                    None,
                    table_para_y,
                    None,
                    false,
                    false,
                    0.0,
                    None,
                    Self::standalone_table_char_border_fill(Some(para), tbl, styles),
                );
                if table_bottom > max_table_bottom {
                    max_table_bottom = table_bottom;
                }
                max_table_outer_bottom = max_table_outer_bottom.max(table_bottom + om_bottom);

                if table_wrapped {
                    current_y = if realign_stored_row {
                        table_bottom + om_bottom
                    } else {
                        table_bottom
                    };
                    inline_x = continuation_line_start_x;
                    wrapped_below_table = true;
                } else {
                    inline_x = table_pen_x + tw + om_left + om_right;
                }
                table_idx += 1;
            }
        }

        // 후행 표 (텍스트 세그먼트보다 표가 더 많은 경우)
        while table_idx < inline_tables.len() {
            let (ctrl_idx, tbl) = &inline_tables[table_idx];
            let mt = measured_tables
                .iter()
                .find(|mt| mt.para_index == para_index && mt.control_index == *ctrl_idx);
            // [#8647] 위 중간 표와 같은 선언 폭 전진.
            let tw = table_declared_widths[table_idx];
            let (om_left, om_right) = table_om_px[table_idx];
            let tbl_h = mt
                .map(|m| m.total_height)
                .unwrap_or_else(|| hwpunit_to_px(tbl.common.height as i32, self.dpi));
            let om_bottom = hwpunit_to_px(tbl.outer_margin_bottom as i32, self.dpi);
            // [#8653] 위 중간 표와 같은 줄 소유자 기준선 규칙.
            let tbl_y = self
                .inline_table_stored_owned_top(para, tbl, *ctrl_idx, tbl_h, (y, current_y))
                .or_else(|| {
                    self.tac_line_owner_frame(para, &inline_tables, *ctrl_idx)
                        .map(|(owner_h, owner_om_top)| {
                            super::stored_tac_frame::companion_table_top(
                                current_y,
                                owner_h,
                                owner_om_top,
                                tbl_h,
                            )
                        })
                })
                .unwrap_or_else(|| (current_y + baseline_dist + om_bottom - tbl_h).max(current_y));

            let table_bottom = self.layout_table(
                tree,
                col_node,
                tbl,
                section_index,
                styles,
                0,
                col_area,
                tbl_y,
                bin_data_content,
                mt,
                0,
                Some((para_index, *ctrl_idx)),
                Alignment::Left,
                None,
                0.0,
                0.0,
                Some(inline_x + om_left),
                None,
                table_para_y,
                None,
                false,
                false,
                0.0,
                None,
                Self::standalone_table_char_border_fill(Some(para), tbl, styles),
            );
            if table_bottom > max_table_bottom {
                max_table_bottom = table_bottom;
            }
            max_table_outer_bottom = max_table_outer_bottom.max(table_bottom + om_bottom);

            inline_x += tw + om_left + om_right;
            table_idx += 1;
        }

        // 텍스트가 줄바꿈된 경우 텍스트 하단 고려
        // 줄바꿈된 텍스트는 텍스트 줄 높이 기준, 아니면 표 줄 높이 기준
        // 다만 높이와 줄간격은 문단에 하나뿐인 대표값이라, 표가 두 줄 이상에 놓이거나 줄마다 글자
        // 크기가 다르면 마지막 줄의 값이 아닐 수 있다. 마지막 줄의 상단을 저장 줄로 정했으면 그 줄의
        // 높이와 줄간격으로 끝낸다.
        let stored_last_line = stored_row.and_then(|row: usize| para.line_segs.get(row));
        let (text_line_height, last_line_height, last_line_spacing) = match stored_last_line {
            Some(seg) => {
                let height = hwpunit_to_px(seg.line_height, self.dpi);
                (height, height, hwpunit_to_px(seg.line_spacing, self.dpi))
            }
            None if wrapped_below_table => (text_line_height, text_line_height, line_spacing),
            None => (text_line_height, line_height, line_spacing),
        };
        let text_bottom = current_y + last_line_height + last_line_spacing;
        // [#4599] 저장 줄 하나가 문단 전체이고 표가 그 줄 상자(`lh`) 안에 들어가면,
        // 흐름 전진은 저장 줄 전진(`lh + ls`)이다 — 조판(`FullParagraph h`)이 이미 그
        // 값을 쓴다. 음수 줄간격이면 표 바닥이 다음 줄 위쪽과 겹치는 것이 저장 사다리
        // (`다음 vpos = vpos + lh + ls`)와 한/글 배치이며, 표 바닥까지 전진하면 뒤 본문
        // 전체가 `-ls` 만큼 내려간다(156714641 1쪽 pi1: lh 3448 = 표 2882 + 바깥여백
        // 566, ls -600 → +4.2px). 표가 줄 상자를 넘으면(낡은 저장 줄) 종전대로 표 바닥.
        let stored_single_line_owns_tables = !wrapped_below_table
            && line_spacing < 0.0
            && para.line_segs.len() == 1
            && table_seg.is_some_and(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            })
            && max_table_bottom <= y + line_height + 0.5;
        // 재정렬된 줄은 실제 개체 바깥여백을 포함한 점유 뒤에 줄간격을 잇는다.
        // 작은 원본 줄높이와 표의 보이는 바닥만 비교하면 바깥여백·줄간격이 빠진다.
        let recomputed_line_box_bottom = max_table_outer_bottom.max(current_y + last_line_height);
        let flow_bottom = if realign_stored_row {
            recomputed_line_box_bottom + last_line_spacing + spacing_after
        } else if stored_single_line_owns_tables {
            text_bottom.max(y + line_height + line_spacing) + spacing_after
        } else {
            // 표와 텍스트 중 더 큰 하단을 사용한다.
            max_table_bottom
                .max(text_bottom)
                .max(y + line_height + line_spacing)
                + spacing_after
        };
        // 일반 문단과 같은 소비자에게 실제 배치에서 계산한 점유를 전달한다.
        // 후행 줄간격·문단 간격은 흐름 전진에 남기고 줄 상자에 더하지 않는다.
        InlineTableParagraphGeometry {
            flow_bottom,
            content_bottom: max_table_bottom.max(current_y + text_line_height),
            line_box_bottom: if realign_stored_row {
                recomputed_line_box_bottom
            } else {
                max_table_bottom.max(current_y + last_line_height)
            },
        }
    }

    /// 문단 전체를 레이아웃하여 단 노드에 추가
    pub(crate) fn layout_paragraph(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        y_start: f64,
        section_index: usize,
        para_index: usize,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
    ) -> f64 {
        self.layout_paragraph_with_composition(
            tree,
            col_node,
            para,
            composed,
            styles,
            col_area,
            y_start,
            section_index,
            para_index,
            bin_data_content,
            wrap_anchor,
            None,
        )
    }

    pub(crate) fn layout_paragraph_with_composition(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        y_start: f64,
        section_index: usize,
        para_index: usize,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
        measured: Option<&ComposedParagraph>,
    ) -> f64 {
        self.layout_partial_paragraph_with_spacing_before(
            tree,
            col_node,
            para,
            composed,
            styles,
            styles.hwp3_variant && self.endnote_para_source_for(para_index).is_none(),
            col_area,
            y_start,
            ParagraphLineRange::Whole,
            section_index,
            para_index,
            bin_data_content,
            wrap_anchor,
            None,
            measured,
            measured.is_some(),
        )
    }

    /// 저장 줄이 없는 본문의 exclusion 검사도 paint와 같은 frame의 첫 줄을 쓴다.
    /// 0 높이 probe는 줄 시작이 표 위에 있다는 이유로 실제 잉크 겹침을 놓친다.
    /// 개체를 가진 문단은 해당 개체의 흐름 owner에 남긴다.
    pub(crate) fn computed_plain_text_probe_height(
        &self,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        column_width: f64,
        line_index: usize,
        known_square_band: bool,
    ) -> Option<f64> {
        // [#7680] 자리차지·글앞/글뒤 개체만 가진 host 의 글줄(표 뒤 post-text)도 평범한 글줄이다 —
        // 줄 안에 놓이는 TAC 개체·수식이 없을 때만 재조판 줄 높이로 짚는다.
        let controls_are_floats_only = para.controls.iter().all(|control| match control {
            Control::Table(table) => !table.common.treat_as_char,
            Control::Picture(picture) => !picture.common.treat_as_char,
            Control::Shape(shape) => !shape.common().treat_as_char,
            Control::Equation(_) => false,
            _ => true,
        });
        if !para.line_segs.is_empty() || !controls_are_floats_only || para.text.trim().is_empty() {
            return None;
        }
        let comp = composed?;
        let style = styles.para_styles.get(comp.para_style_id as usize);
        let inner = column_width - style.map_or(0.0, |s| s.margin_left + s.margin_right);
        let frame =
            crate::renderer::composer::ParagraphBox::body_for_style(column_width, style, self.dpi);
        let current =
            crate::renderer::composer::recompose_stored_lines_in_frame_with_known_square_band(
                comp,
                para,
                frame,
                inner,
                styles,
                self.dpi,
                self.profile.get().stored_geometry_policy(),
                crate::renderer::composer::StoredRowMissPolicy::Reflow,
                &self.body_float_carve_evidence.borrow(),
                known_square_band,
                self.profile.get().hwpx_stored_layout(),
                self.uniform_filler_ladder.get(),
                &[],
            );
        // [#7680] 프레임 재조판이 없는 host(자리차지 개체만 가진 문단)는 조합 줄의 높이로 짚는다 —
        // 줄 높이는 프레임 폭과 무관한 글자모양 값이다.
        let line = match current.as_ref() {
            Some(current) => current.lines.get(line_index)?,
            None => comp.lines.get(line_index)?,
        };
        let font_size = crate::renderer::composed_line_max_font_size(line, para, styles);
        let (height, _) = crate::renderer::corrected_line_metrics(
            hwpunit_to_px(line.line_height, self.dpi),
            hwpunit_to_px(line.line_spacing, self.dpi),
            font_size,
            style.map_or(crate::model::style::LineSpacingType::Percent, |s| {
                s.line_spacing_type
            }),
            style.map_or(160.0, |s| s.line_spacing),
        );
        (height.is_finite() && height > 0.0).then_some(height)
    }

    /// 문단 일부를 레이아웃하여 단 노드에 추가
    pub(crate) fn layout_partial_paragraph(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        hwp3_body_reflow: bool,
        col_area: &LayoutRect,
        y_start: f64,
        start_line: usize,
        end_line: usize,
        section_index: usize,
        para_index: usize,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
        measured: Option<&ComposedParagraph>,
    ) -> f64 {
        self.layout_partial_paragraph_with_spacing_before(
            tree,
            col_node,
            para,
            composed,
            styles,
            hwp3_body_reflow,
            col_area,
            y_start,
            ParagraphLineRange::Partial {
                start: start_line,
                end: end_line,
            },
            section_index,
            para_index,
            bin_data_content,
            wrap_anchor,
            None,
            measured,
            false,
        )
    }

    /// `layout_partial_paragraph` 에 측정이 확정한 첫 줄 앞 간격을 함께 넘긴다.
    /// `Some` 이면 그 값을 확정 앞 간격으로 한 번 소비하고(단 맨 위 트림·저장 vpos
    /// 판독으로 다시 정하지 않는다), 문단 뒤 간격은 마지막 줄을 포함할 때만 더한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_partial_paragraph_with_spacing_before(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        hwp3_body_reflow: bool,
        col_area: &LayoutRect,
        y_start: f64,
        line_range: ParagraphLineRange,
        section_index: usize,
        para_index: usize,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
        confirmed_spacing_before: Option<f64>,
        measured: Option<&ComposedParagraph>,
        accepted_composition: bool,
    ) -> f64 {
        let (start_line, end_line) = match line_range {
            ParagraphLineRange::Whole => {
                (0, composed.map_or(para.line_segs.len(), |c| c.lines.len()))
            }
            ParagraphLineRange::Partial { start, end } => (start, end),
        };
        if let Some(comp) = composed {
            // [Task #1042 Stage 6b] 본문 paragraph 의 line_segs.empty case 의 wrap 정합 —
            // compose_lines fallback (CHARS_PER_LINE=45 heuristic) 결과를 column inner width
            // 기반으로 re-split. cell paragraph (Stage 6a 의 height_measurer 호출) 와 동일
            // recompose path 사용.
            let recomposed: Option<ComposedParagraph> = if let Some(measured) = measured {
                // 줄 구성/메트릭은 fit 결과를 그대로 소비하고 번호 머리만 유지한다.
                let mut shared = measured.clone();
                shared.numbering_text = comp.numbering_text.clone();
                Some(shared)
            } else {
                let para_style = styles.para_styles.get(comp.para_style_id as usize);
                let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                let frame_width = if crate::renderer::para_has_no_stored_line_segs(para) {
                    crate::renderer::synthetic_wrap_column_width(
                        col_area.width,
                        margin_l,
                        wrap_anchor,
                        self.dpi,
                    )
                } else {
                    col_area.width
                };
                let column_inner_width = (frame_width - margin_l - margin_r).max(0.0);
                // 문단 상자는 편집 경로(`DocumentCore::reflow_paragraph`)의 가용 폭과
                // 같아야 한다 — 한 문단이 어느 경로로 왔는지에 따라 다른 폭을 갖지
                // 않게 한다(typeset 의 동일 산출과 맞춘다). 들여쓰기/내어쓰기는 이
                // 상자 **안에서** `layout_paragraph_in_frame` 의 indent_px 가 적용한다.
                // `body_for_style`, not `body` — see the note in `typeset.rs`.
                let paragraph_box = crate::renderer::composer::ParagraphBox::body_for_style(
                    frame_width,
                    para_style,
                    self.dpi,
                );
                // NO_LS 와 저장분할 both go to the frame: no stored record means
                // the rebuild case outright, and the frame's fill owns it.
                if !accepted_composition && column_inner_width > 0.0 {
                    crate::renderer::composer::recompose_stored_lines_in_frame_with_known_square_band(
                        comp,
                        para,
                        paragraph_box,
                        column_inner_width,
                        styles,
                        self.dpi,
                        self.profile.get().stored_geometry_policy(),
                        crate::renderer::composer::StoredRowMissPolicy::Reflow,
                        &self.body_float_carve_evidence.borrow(),
                        wrap_anchor.is_some(),
                        self.profile.get().hwpx_stored_layout(),
                        self.uniform_filler_ladder.get(),
                        &[],
                    )
                } else {
                    None
                }
            };
            let comp_ref = recomposed.as_ref().unwrap_or(comp);
            // 원본 사다리가 확정한 첫 앞 간격은 폭 재조판 뒤에도 보존한다.
            // 이월 첫 줄은 다음 저장 축의 완전한 간격 등식으로 같은 계약을 확인한다.
            let preserve_saved_page_top_spacing = recomposed.is_some()
                && self
                    .confirmed_paragraph_spacing
                    .get()
                    .is_some_and(|(owner, _)| owner == para_index)
                && start_line == 0
                && (y_start - col_area.y).abs() < 0.5
                && para.controls.is_empty()
                && (crate::renderer::para_has_no_stored_line_segs(para)
                    || (para.line_segs.len() == 1
                        && para.line_segs[0].tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0))
                && styles
                    .para_styles
                    .get(comp.para_style_id as usize)
                    .is_some_and(|style| style.spacing_before > 0.0);
            // 전체 요청은 재조판 꼬리까지 소비한다(#2284). 부분 요청은 조판이
            // 발행한 컷을 보존한다. 초기 폴백 줄 수로 두 소유 범위를 추측하지 않는다.
            let end_line_adjusted = match line_range {
                ParagraphLineRange::Whole => comp_ref.lines.len(),
                ParagraphLineRange::Partial { end, .. } => {
                    end.min(comp_ref.lines.len()).max(start_line)
                }
            };
            let vertical_spacing =
                confirmed_spacing_before
                    .filter(|_| start_line == 0)
                    .map(|before| ParagraphVerticalSpacing {
                        before,
                        after: if end_line_adjusted >= comp_ref.lines.len() {
                            styles
                                .para_styles
                                .get(comp_ref.para_style_id as usize)
                                .map_or(0.0, |s| s.spacing_after)
                                .max(0.0)
                        } else {
                            0.0
                        },
                    });
            // 저장 줄을 재사용하지 않는 것과 실제 문단 앞 간격을 생략하는 것은
            // 다르다. 일반 재조판 본문은 측정이 예약한 같은 간격을 소비한다.
            let stored_axis_spacing = self
                .page_top_axis_restart_spacing
                .take()
                .filter(|(owner, _)| *owner == para_index && start_line == 0)
                .map(|(_, spacing)| spacing);
            let flow_spacing = crate::renderer::reflow_spacing::plain_text_spacing(
                para,
                styles.para_styles.get(comp_ref.para_style_id as usize),
                start_line,
            )
            .or(stored_axis_spacing)
            .or_else(|| {
                if self.profile.get().hwp5_stored_pagination_layout()
                    && start_line == 0
                    && (y_start - col_area.y).abs() < 0.5
                {
                    crate::renderer::reflow_spacing::top_inline_equation_spacing(
                        para,
                        styles.para_styles.get(comp_ref.para_style_id as usize),
                        self.dpi,
                    )
                } else {
                    None
                }
            });
            return self.layout_composed_paragraph_in_frame(
                None,
                tree,
                col_node,
                comp_ref,
                styles,
                col_area,
                y_start,
                start_line,
                end_line_adjusted,
                section_index,
                para_index,
                None,
                // 현재 frame에서 재조판한 줄에 이전 저장 vpos를 다시 적용하지 않는다.
                accepted_composition || (recomposed.is_some() && !preserve_saved_page_top_spacing),
                false,
                0.0,
                Some(para),
                bin_data_content,
                wrap_anchor,
                false,
                // 현재 프레임이 발행한 재구성 줄의 말미 공백을 다시 배분하지 않는다.
                recomposed.is_some() && crate::renderer::para_has_no_stored_line_segs(para),
                vertical_spacing.or(flow_spacing),
                None,
                None,
            );
        }

        // ComposedParagraph 없는 경우 기존 방식 fallback
        self.layout_raw_paragraph(
            tree, col_node, para, col_area, y_start, start_line, end_line,
        )
    }

    /// ComposedParagraph를 사용한 레이아웃
    /// `is_last_cell_para`: 셀 내 마지막 문단이면 true (마지막 줄의 trailing line_spacing 제외)
    /// `suppress_column_top_vpos_fallback`: caller가 첫 줄 vpos를 이미 y에 반영한
    /// 경우 true. 글상자 내부 문단처럼 LINE_SEG.vertical_pos 기반으로 선배치한 뒤
    /// 다시 column-top fallback을 적용하면 y가 이중 보정된다.
    /// `para`: 원본 문단 (treat_as_char 이미지 인라인 렌더링에 사용)
    /// `bin_data_content`: 이미지 데이터 (treat_as_char 이미지 인라인 렌더링에 사용)
    /// [Task #2067] run 루프 종료 후, run 범위 밖(pos >= run_char_pos)의 미매칭
    /// TAC 이미지 배치. 갱신된 x 를 반환한다.
    /// HWP `treat_as_char` 그림도 일반 개체와 같이 size criterion을 해석한다.
    /// HWP5의 `PAPER`/`PAGE` 값은 HWPUNIT가 아니라 기준 영역의 1/100 % 단위다.
    /// 이 경로에서 원시 `common.width`를 HWPUNIT으로 바꾸면 42520(=425.20%) 같은
    /// 그림을 42.52 mm로 축소해 렌더한다.
    pub(crate) fn resolve_inline_picture_size(
        &self,
        picture: &crate::model::image::Picture,
        col_area: &LayoutRect,
    ) -> (f64, f64) {
        // [#10460] 표 칸 안에서 한/글은 `종이` 기준을 칸의 선언 크기로, `쪽` 기준을 칸 안 여백을
        // 뺀 크기로 잰다(한컴 2020 Print 변형 실측, `cell_object_size_frame`). 본문에서는
        // 종이와 쪽 본문 영역이다.
        if let Some(frame) = self.cell_object_size_frame.get() {
            let paper_area = LayoutRect {
                x: 0.0,
                y: 0.0,
                width: frame.paper_width,
                height: frame.paper_height,
            };
            let body_area = LayoutRect {
                x: 0.0,
                y: 0.0,
                width: frame.page_width,
                height: frame.page_height,
            };
            return self.resolve_object_size(&picture.common, col_area, &body_area, &paper_area);
        }
        let (body_x, body_y, body_w, body_h) = self.current_body_area.get();
        let body_area = if body_w > 0.0 && body_h > 0.0 {
            LayoutRect {
                x: body_x,
                y: body_y,
                width: body_w,
                height: body_h,
            }
        } else {
            *col_area
        };
        let paper_area = LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.current_paper_width.get().max(col_area.width),
            height: self.current_page_height.get().max(col_area.height),
        };

        self.resolve_object_size(&picture.common, col_area, &body_area, &paper_area)
    }

    /// 같은 줄의 그림·도형이 공유하는 기준선에서 개별 상자의 위끝을 구한다.
    /// 정규 줄 소속만 소비하여 뒤 줄의 개체를 최고 상자로 계상하지 않는다.
    /// 텍스트 런·런 중간·빈 개체 줄의 실제 발행에 같은 결과를 쓴다.
    fn inline_visual_box_top_y(
        &self,
        para: &Paragraph,
        line_tac_offsets: &[(usize, f64, usize)],
        col_area: &LayoutRect,
        y: f64,
        baseline: f64,
        box_h: f64,
    ) -> f64 {
        let tallest_box_h = line_tac_offsets
            .iter()
            .filter_map(|&(_, _, ci)| match para.controls.get(ci) {
                Some(Control::Picture(other)) => {
                    let (_, other_h) = self.resolve_inline_picture_size(other, col_area);
                    let (_, _, other_top, other_bottom) =
                        tac_picture_outer_margins_px(other, self.dpi);
                    Some(
                        tac_object_box_height_px(other_h, &other.caption, self.dpi)
                            + other_top
                            + other_bottom,
                    )
                }
                Some(Control::Shape(other)) => {
                    let other_h = hwpunit_to_px(other.flow_height_hu(), self.dpi);
                    let (_, _, other_top, other_bottom) =
                        tac_object_outer_margins_px(other.common(), self.dpi);
                    Some(
                        tac_object_box_height_px(
                            other_h,
                            &crate::renderer::composer::shape_caption_for_layout(other),
                            self.dpi,
                        ) + other_top
                            + other_bottom,
                    )
                }
                _ => None,
            })
            .fold(box_h, f64::max);
        if tallest_box_h > box_h + 0.5 {
            (y + baseline - tallest_box_h).max(y)
                + (tallest_box_h - box_h) * TAC_OBJECT_ASCENT_RATIO
        } else {
            (y + baseline - box_h).max(y)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn place_unmatched_line_tac_pictures(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        comp_line: &ComposedLine,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        bin_data_content: Option<&[BinDataContent]>,
        tac_offsets_px: &[(usize, f64, usize)],
        col_area: &LayoutRect,
        cell_ctx: Option<&CellContext>,
        reserved_tac_picture_height: &mut Option<f64>,
        v: TacPictureLineVars,
    ) -> f64 {
        let TacPictureLineVars {
            run_char_pos,
            mut x,
            y,
            object_baseline,
            raw_lh,
            section_index,
            para_index,
        } = v;
        if !comp_line.runs.is_empty() && !tac_offsets_px.is_empty() {
            if let (Some(p), Some(bdc)) = (para, bin_data_content) {
                let line_start_char = comp_line.char_start;
                let line_end_char = line_start_char
                    + comp_line
                        .runs
                        .iter()
                        .map(|r| r.source_scalar_count())
                        .sum::<usize>();
                for &(tac_pos, tac_w, tac_ci) in tac_offsets_px {
                    if tac_pos <= run_char_pos || tac_pos > line_end_char {
                        continue; // run 범위 내/끝 또는 미래 줄 TAC: 여기서 처리하지 않음
                    }
                    if let Some(ctrl) = p.controls.get(tac_ci) {
                        if let Control::Picture(pic) = ctrl {
                            let (pic_w, pic_h) = self.resolve_inline_picture_size(pic, col_area);
                            if raw_lh + 4.0 >= pic_h {
                                *reserved_tac_picture_height = Some(pic_h);
                            }
                            // [#6603] 상자(잉크 + 캡션 + 위아래 여백)를 baseline 에 앉히고
                            // 잉크는 상자의 (왼쪽, 위) 여백 안쪽에 그린다.
                            let (margin_left, _, margin_top, _) =
                                tac_picture_outer_margins_px(pic, self.dpi);
                            let img_y = self.inline_picture_top(
                                para,
                                styles,
                                tac_offsets_px,
                                y,
                                object_baseline,
                                pic,
                            ) + margin_top;
                            let bin_data_id = pic.image_attr.bin_data_id;
                            let image_data = find_bin_data_bytes(bdc, bin_data_id);
                            let crop = pic.render_crop_rect();
                            let original_size_hu = pic.crop_reference_size();
                            // [Task #1151 v7 항목 7] ImageNode 생성 helper 통합.
                            let img_node = make_picture_image_node(
                                tree,
                                pic,
                                section_index,
                                para_index,
                                tac_ci,
                                cell_ctx,
                                crop,
                                original_size_hu,
                                bin_data_id,
                                image_data,
                                BoundingBox::new(x + margin_left, img_y, pic_w, pic_h),
                            );
                            self.append_picture_image_node(tree, line_node, pic, img_node);
                            x += tac_w;
                        }
                    }
                }
            }
        }
        x
    }

    /// [Task #2067] 빈 문단(runs 없음)의 TAC 양식 개체 배치. 갱신된 x 를 반환한다.
    #[allow(clippy::too_many_arguments)]
    fn place_empty_line_tac_forms(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        comp_line: &ComposedLine,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        tac_offsets_px: &[(usize, f64, usize)],
        cell_ctx: Option<&CellContext>,
        mut x: f64,
        y: f64,
        baseline: f64,
        section_index: usize,
        para_index: usize,
    ) -> f64 {
        if comp_line.runs.is_empty() && !tac_offsets_px.is_empty() {
            if let Some(p) = para {
                for &(_tac_pos, tac_w, tac_ci) in tac_offsets_px {
                    if let Some(Control::Form(f)) = p.controls.get(tac_ci) {
                        let form_h = hwpunit_to_px(f.height as i32, self.dpi);
                        let form_y = (y + baseline - form_h).max(y);
                        let cell_location = cell_ctx.and_then(|ctx| {
                            ctx.path.first().map(|e| {
                                (
                                    ctx.parent_para_index,
                                    e.control_index,
                                    e.cell_index,
                                    e.cell_para_index,
                                )
                            })
                        });
                        let form_node = RenderNode::new(
                            tree.next_id(),
                            RenderNodeType::FormObject(FormObjectNode {
                                form_type: f.form_type,
                                caption: f.caption.clone(),
                                text: f.text.clone(),
                                display_text: FormObjectNode::form_display_text(f),
                                appearance:
                                    crate::renderer::form_appearance::FormAppearance::resolve(
                                        f,
                                        styles,
                                        p.char_shape_id_at(
                                            p.logical_control_positions()
                                                .get(tac_ci)
                                                .copied()
                                                .unwrap_or(comp_line.char_start),
                                        )
                                        .unwrap_or(0),
                                        self.dpi,
                                    ),
                                fore_color: form_color_to_css(f.fore_color),
                                back_color: form_color_to_css(f.back_color),
                                value: f.value,
                                enabled: f.enabled,
                                section_index,
                                para_index,
                                control_index: tac_ci,
                                name: f.name.clone(),
                                cell_location,
                            }),
                            BoundingBox::new(x, form_y, tac_w, form_h),
                        );
                        line_node.children.push(form_node);
                        x += tac_w;
                    }
                }
            }
        }
        x
    }

    /// [Task #2067 / 원본 Task #287] 빈 runs 줄의 TAC 수식 인라인 배치.
    /// 큰 디스플레이 수식이 자체 LINE_SEG 를 가질 때 comp_line.runs 가 비어있는데,
    /// run 루프가 돌지 않아 수식이 인라인 경로로 렌더되지 않고 shape_layout display
    /// 경로로 떨어져 col_area.y 에 고정되던 문제를 해결한다.
    #[allow(clippy::too_many_arguments)]
    fn place_empty_line_inline_equations(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        comp_line: &ComposedLine,
        composed: &ComposedParagraph,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        cell_ctx: &Option<CellContext>,
        tac_offsets_px: &[(usize, f64, usize)],
        line_tac_offsets: &[(usize, f64, usize)],
        equation_tac_line_flow: &Option<crate::renderer::equation_tac_flow::EquationTacLineFlow>,
        v: EquationTacLineVars,
    ) {
        if !comp_line.runs.is_empty() || tac_offsets_px.is_empty() {
            return;
        }
        let EquationTacLineVars {
            line_idx,
            owned_control_row,
            line_end: end,
            alignment,
            available_width,
            margin_left,
            effective_margin_left,
            indent,
            effective_col_x,
            y,
            baseline,
            mixed_object_center,
            line_height,
            line_spacing_px,
            col_area_y,
            col_bottom,
            line_char_end,
            is_last_line_of_para,
            defer_empty_line_control_marker,
            equation_tac_extra_rows,
            section_index,
            para_index,
        } = v;
        let line_start_char = comp_line.char_start;
        let line_end_char = composed
            .lines
            .get(line_idx + 1)
            .map(|l| l.char_start)
            .unwrap_or(usize::MAX);
        let tac_on_line = |k: usize, pos: usize| -> bool {
            if owned_control_row {
                true
            } else if let Some(ref flow) = equation_tac_line_flow {
                flow.row_for_tac(k).is_some()
            } else {
                pos >= line_start_char && pos < line_end_char
            }
        };
        let tac_row_for = |k: usize| -> usize {
            equation_tac_line_flow
                .as_ref()
                .and_then(|flow| flow.row_for_tac(k))
                .unwrap_or(0)
        };
        // 텍스트가 없는 수식 줄도 해당 문단의 명시적 정렬을 소비한다.
        // 단·어울림 줄의 시작은 effective_col_x에 이미 반영됐다.
        let mut row_tac_widths = vec![0.0f64; equation_tac_extra_rows + 1];
        for (k, (pos, w, _)) in tac_offsets_px.iter().enumerate() {
            if tac_on_line(k, *pos) {
                let row = tac_row_for(k).min(row_tac_widths.len() - 1);
                row_tac_widths[row] += *w;
            }
        }
        let line_tac_width: f64 = row_tac_widths.iter().sum();
        let align_offset = match alignment {
            Alignment::Center => (available_width - line_tac_width).max(0.0) / 2.0,
            Alignment::Right => (available_width - line_tac_width).max(0.0),
            Alignment::Distribute if cell_ctx.is_some() || comp_line.column_start == 0 => {
                (available_width - line_tac_width).max(0.0) / 2.0
            }
            _ => 0.0,
        };
        // Empty-run TAC-only lines still belong to the visual line flow.
        // Therefore paragraph margins and first-line/hanging indent must
        // use the same x origin as ordinary TextLine nodes.
        let row_base_x = |row: usize| -> f64 {
            // 별도 수식 줄 나눔이 없으면 일반 글줄이 확정한 원점을 그대로 쓴다.
            // HWP3 계보 보정은 별도 줄 나눔의 옛 2배 indent에만 적용한다.
            // 빈 run이라는 이유로 정상 내어쓰기·저장 플래그를 다시 계산하지 않는다.
            if equation_tac_line_flow.is_none() {
                return effective_col_x + effective_margin_left;
            }
            let visual_line_idx = equation_tac_line_flow
                .as_ref()
                .map(|flow| flow.visual_line_idx_for_row(row))
                .unwrap_or(line_idx + row);
            let row_effective_margin_left =
                crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                    margin_left,
                    indent,
                    visual_line_idx,
                );
            effective_col_x + row_effective_margin_left
        };
        let mut row_inline_x: Vec<f64> = (0..=equation_tac_extra_rows)
            .map(|row| {
                let row_width = row_tac_widths.get(row).copied().unwrap_or(0.0);
                let row_align_offset = if cell_ctx.is_some() {
                    match alignment {
                        Alignment::Center | Alignment::Distribute => {
                            (available_width - row_width).max(0.0) / 2.0
                        }
                        Alignment::Right => (available_width - row_width).max(0.0),
                        _ => 0.0,
                    }
                } else {
                    align_offset
                };
                row_base_x(row) + row_align_offset
            })
            .collect();
        let zero_endnote_boundary_result_shift = if cell_ctx.is_none()
            && self.current_endnote_zero_spacing_profile()
            && self.is_endnote_paragraph(para_index)
            && !self.endnote_para_has_same_endnote_successor(para_index)
            && line_idx + 1 >= end
            && equation_tac_extra_rows == 0
            && line_tac_offsets.len() == 1
            && comp_line.runs.is_empty()
            && y + line_height > col_bottom - 20.0
            && line_tac_offsets.iter().all(|(_, _, ci)| {
                para.is_some_and(|p| {
                    matches!(
                        p.controls.get(*ci),
                        Some(Control::Equation(eq))
                            if eq.common.treat_as_char && eq.common.height <= 1200
                    )
                })
            }) {
            // 0/0/0 미주에서는 새 미주 제목이 바로 뒤따르는 작은 결과식 tail이
            // 저장 LINE_SEG 하단에 놓이면 제목과 순서가 뒤집혀 보일 수 있다.
            // 물리 흐름은 유지하고 마지막 작은 수식 표시만 한 줄 위 결과 위치로 붙인다.
            ((line_height + line_spacing_px) * 2.0).clamp(24.0, 42.0)
        } else {
            0.0
        };
        let mut borders =
            inline_char_border::EquationBorders::for_line(para, styles, line_tac_offsets);
        for (tac_k, &(tac_pos, tac_w, tac_ci)) in tac_offsets_px.iter().enumerate() {
            if !tac_on_line(tac_k, tac_pos) {
                continue;
            }
            if let Some(p) = para {
                if let Some(Control::Equation(eq)) = p.controls.get(tac_ci) {
                    let font_size_px = hwpunit_to_px(eq.font_size as i32, self.dpi);
                    let crate::renderer::equation::PaintParts {
                        layout_box,
                        color_str,
                        svg_content,
                    } = crate::renderer::equation::paint_parts(eq, self.dpi);
                    let hwp_eq_h = hwpunit_to_px(
                        crate::renderer::equation::flow_height_hwp(eq) as i32,
                        self.dpi,
                    );
                    let eq_h = if hwp_eq_h > 0.0 {
                        hwp_eq_h
                    } else {
                        layout_box.height
                    };
                    let eq_baseline =
                        crate::renderer::equation::inline_box_ascent_px(eq, &layout_box, self.dpi);
                    let tac_row = tac_row_for(tac_k).min(row_inline_x.len() - 1);
                    let row_y = (y + tac_row as f64 * (line_height + line_spacing_px)
                        - zero_endnote_boundary_result_shift)
                        .max(col_area_y);
                    let inline_x = row_inline_x[tac_row];
                    let inline_metrics =
                        crate::renderer::equation::inline_box::horizontal_metrics(eq);
                    let content_x = inline_metrics.content_origin_x(inline_x, self.dpi);
                    let content_width = hwpunit_to_px(inline_metrics.content_width_hwp, self.dpi);
                    let eq_y = if let Some(center) = mixed_object_center {
                        row_y + center - eq_h * 0.5
                    } else {
                        row_y + baseline - eq_baseline
                    };
                    let (eq_cell_idx, eq_cell_para_idx) = if let Some(ref ctx) = cell_ctx {
                        (
                            ctx.path.first().map(|e| e.cell_index),
                            ctx.path.first().map(|e| e.cell_para_index),
                        )
                    } else {
                        (None, None)
                    };
                    let note_ref = if cell_ctx.is_none() {
                        self.note_ref_for_endnote_equation(para_index, tac_ci)
                    } else {
                        None
                    };
                    let eq_node = RenderNode::new(
                        tree.next_id(),
                        RenderNodeType::Equation(crate::renderer::render_tree::EquationNode {
                            svg_content,
                            layout_box,
                            color_str,
                            color: eq.color,
                            script: eq.script.clone(),
                            font_size: font_size_px,
                            section_index: note_ref
                                .as_ref()
                                .map(|r| r.section_index)
                                .or(Some(section_index)),
                            para_index: if let Some(ref ctx) = cell_ctx {
                                Some(ctx.parent_para_index)
                            } else {
                                Some(para_index)
                            },
                            control_index: if let Some(ref ctx) = cell_ctx {
                                ctx.path.first().map(|e| e.control_index).or(Some(tac_ci))
                            } else {
                                Some(tac_ci)
                            },
                            cell_index: eq_cell_idx,
                            cell_para_index: eq_cell_para_idx,
                            note_ref,
                        }),
                        BoundingBox::new(content_x, eq_y, content_width, eq_h),
                    );
                    line_node.children.push(eq_node);
                    tree.set_inline_shape_position(
                        section_index,
                        para_index,
                        tac_ci,
                        cell_ctx.as_ref(),
                        content_x,
                        eq_y,
                    );
                    if let Some(borders) = &mut borders {
                        borders.equation(
                            tac_ci,
                            BoundingBox::new(inline_x, row_y, tac_w, line_height),
                        );
                    }
                    row_inline_x[tac_row] += tac_w;
                } else if matches!(p.controls.get(tac_ci), Some(Control::Shape(shape)) if shape.common().treat_as_char)
                {
                    // The shape's own painter uses the same row slot. Its width
                    // still precedes any equation that follows it on this row.
                    let tac_row = tac_row_for(tac_k).min(row_inline_x.len() - 1);
                    row_inline_x[tac_row] += tac_w;
                }
            }
        }

        if let Some(borders) = borders {
            borders.finish(tree, line_node, baseline);
        }

        if defer_empty_line_control_marker
            && (is_last_line_of_para || comp_line.has_line_break)
            && !row_inline_x.is_empty()
        {
            let marker_row = row_tac_widths
                .iter()
                .enumerate()
                .rev()
                .find_map(|(row, width)| if *width > 0.0 { Some(row) } else { None })
                .unwrap_or(0)
                .min(row_inline_x.len() - 1);
            let marker_x = row_inline_x[marker_row];
            let marker_y = y + marker_row as f64 * (line_height + line_spacing_px);
            let marker_id = tree.next_id();
            let marker_style = paragraph_active_text_style(styles, para, line_char_end).0;
            let marker_node = RenderNode::new(
                marker_id,
                RenderNodeType::TextRun(TextRunNode {
                    text: String::new(),
                    style: marker_style,
                    char_shape_id: None,
                    para_shape_id: Some(composed.para_style_id),
                    section_index: Some(section_index),
                    para_index: Some(para_index),
                    char_start: None,
                    cell_context: cell_ctx.clone(),
                    is_para_end: is_last_line_of_para,
                    is_line_break_end: comp_line.has_line_break,
                    rotation: 0.0,
                    is_vertical: false,
                    char_overlap: None,
                    border_fill_id: 0,
                    baseline,
                    field_marker: FieldMarkerType::None,
                    layout_positions: None,
                    display_text: None,
                }),
                BoundingBox::new(marker_x, marker_y, 0.0, line_height),
            );
            line_node.children.push(marker_node);
        }
    }

    pub(crate) fn layout_composed_paragraph(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        composed: &ComposedParagraph,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        y_start: f64,
        start_line: usize,
        end_line: usize,
        section_index: usize,
        para_index: usize,
        cell_ctx: Option<CellContext>,
        suppress_column_top_vpos_fallback: bool,
        is_last_cell_para: bool,
        first_line_x_offset: f64,
        para: Option<&Paragraph>,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
    ) -> f64 {
        self.layout_composed_paragraph_in_frame(
            None,
            tree,
            col_node,
            composed,
            styles,
            col_area,
            y_start,
            start_line,
            end_line,
            section_index,
            para_index,
            cell_ctx,
            suppress_column_top_vpos_fallback,
            is_last_cell_para,
            first_line_x_offset,
            para,
            bin_data_content,
            wrap_anchor,
            false,
            false,
            None,
            None,
            None,
        )
    }

    pub(crate) fn layout_composed_paragraph_in_frame(
        &self,
        reflow_picture_lead: Option<super::table_inline_picture_origin::ReflowPictureLead>,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        composed: &ComposedParagraph,
        styles: &ResolvedStyleSet,
        col_area: &LayoutRect,
        y_start: f64,
        start_line: usize,
        end_line: usize,
        section_index: usize,
        para_index: usize,
        cell_ctx: Option<CellContext>,
        suppress_column_top_vpos_fallback: bool,
        is_last_cell_para: bool,
        first_line_x_offset: f64,
        para: Option<&Paragraph>,
        bin_data_content: Option<&[BinDataContent]>,
        wrap_anchor: Option<&crate::renderer::pagination::WrapAnchorRef>,
        physical_frame_rows: bool,
        computed_body_rows: bool,
        vertical_spacing: Option<ParagraphVerticalSpacing>,
        stored_cell_content_origin: Option<f64>,
        cell_owner: Option<(&crate::model::table::Table, &crate::model::table::Cell)>,
    ) -> f64 {
        // 원본이 저장한 줄은 기존 저장 줄 배치 규칙을 따른다. 편집으로 생성한
        // 줄과 HWPX로 저장하면서 줄 정보가 생략된 문단은 같은 셀 정책으로 맞춘다.
        let squeeze_reflowed_cell = cell_owner
            .is_some_and(|(_, cell)| cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE)
            && para.is_some_and(crate::renderer::para_has_no_stored_line_segs);
        // 저장 vpos가 없는 것은 첫 문단의 앞 간격이 0이라는 증거가 아니다.
        // 실제 셀의 순수 재조판 텍스트는 측정/컷 원장과 같은 flow-before를 쓴다.
        // 원본 저장 줄·개체 호스트와 호출자가 확정한 부분 프레임은 그대로 둔다.
        let vertical_spacing = vertical_spacing.or_else(|| {
            if cell_ctx
                .as_ref()
                .is_none_or(|context| context.path.is_empty())
            {
                return None;
            }
            let source = para?;
            let style = styles.para_styles.get(source.para_shape_id as usize)?;
            let before = crate::renderer::cell_paragraph_spacing::plain_text_before(
                source,
                para_index,
                style.spacing_before,
                self.dpi,
            )?;
            Some(ParagraphVerticalSpacing {
                before: if start_line == 0 {
                    before.flow_before
                } else {
                    0.0
                },
                after: if !is_last_cell_para && end_line >= composed.lines.len() {
                    style.spacing_after.max(0.0)
                } else {
                    0.0
                },
            })
        });
        // [#10555] 다른 문단의 편집만으로 저장 글줄이 전진 근거를 잃지 않는다.
        // 렌더용으로 교체한 줄과 새로 조판한 셀은 기존 글꼴 보정을 따른다.
        // 작은 저장 상자를 실제로 만난 문단에서 한 번만 원본을 확인한다.
        let original_cell = std::cell::LazyCell::new(|| {
            composed.frame_geometry.is_none()
                && para.is_some_and(|p| !p.rebuilt_source_line_frame && p.controls.is_empty())
                && cell_owner.is_some_and(|(table, cell)| {
                    cell.text_direction == 0 && self.stored_plain_text_cell_frame(table, cell)
                })
        });
        let frame_paragraph = para.map(|source| composed.paragraph_with_frame_geometry(source));
        let para = frame_paragraph.as_deref();
        let mut y = y_start;
        let end = end_line.min(composed.lines.len());
        // [#4968 R4D-1] 한 문단의 모든 최종 emitted run이 같은 registry
        // generation과 per-face parse cache를 소비한다.
        let mut kerning_layout_session = self.exact_font_layout_session();

        // 문단 스타일에서 여백 및 정렬 정보
        let para_style = styles.para_styles.get(composed.para_style_id as usize);
        let box_margin_left = para_style.map(|s| s.margin_left).unwrap_or(0.0);
        let box_margin_right = para_style.map(|s| s.margin_right).unwrap_or(0.0);
        let indent = para_style.map(|s| s.indent).unwrap_or(0.0);

        // 문단 여백은 글줄 시작에 한 번 적용한다. 테두리의 여백 포함 여부는
        // 별도의 border_ignore_margin 속성과 실제 문단/줄 점유 결과로 결정한다.
        let margin_left = box_margin_left;
        let margin_right = box_margin_right;
        let alignment = para_style
            .map(|s| s.alignment)
            .unwrap_or(Alignment::Justify);
        let stored_minimum_cell_width =
            cell_ctx.as_ref().is_some_and(|context| !context.in_textbox)
                && para.is_some_and(|source| {
                    crate::renderer::composer::stored_minimum_cell_row_width(
                        self.profile.get().stored_geometry_policy(),
                        source,
                        col_area.width,
                        para_style,
                        self.dpi,
                    )
                    .is_some()
                });
        let spacing_before = crate::renderer::hwp3_variant_flow_spacing_before(
            para_style.map(|s| s.spacing_before).unwrap_or(0.0),
            self.use_hwp3_origin_flow_spacing_before.get(),
        );
        // 확정 앞 간격의 owner 는 본문 흐름의 문단 번호다. 표 칸·글상자 안 문단은 같은
        // `para_index` 자리에 칸 안 문단 번호를 넘기므로 그 값을 소비하지 않는다
        // (문서 이슈 #607: 쪽 첫 표 host 문단 1 의 앞 간격 20px 이 칸 안 둘째 문단에 더해졌다).
        let confirmed_paragraph_spacing = self
            .confirmed_paragraph_spacing
            .get()
            .filter(|_| cell_ctx.is_none());
        let spacing_before = confirmed_paragraph_spacing
            .filter(|(owner, _)| *owner == para_index)
            .map_or(spacing_before, |(_, before)| before);
        let spacing_after = para_style.map(|s| s.spacing_after).unwrap_or(0.0);
        // [Task #874 Case 3] `<...>` 단독 paragraph 의 paragraph-level extra spacing 제거.
        // typeset.rs::format_paragraph 측 동일 제거 — solo_zone_pad (zone 전환 패딩) 만 유지.
        let tab_width =
            styles.default_tab_width(para_style.map(|s| s.default_tab_width).unwrap_or(0.0));
        let mut tab_stops = para_style.map(|s| s.tab_stops.clone()).unwrap_or_default();
        let auto_tab_right = para_style.map(|s| s.auto_tab_right).unwrap_or(false);
        let bounded_textbox_leader = cell_ctx
            .as_ref()
            .filter(|context| context.in_textbox)
            .and_then(|_| {
                tab_frame::bounded_textbox_leader(
                    composed,
                    para?,
                    &mut tab_stops,
                    col_area.width - margin_right,
                )
            });
        let composed = bounded_textbox_leader.as_ref().unwrap_or(composed);

        // [Task #489] 비-TAC Picture/Shape with wrap=Square 보유 여부.
        // 한컴은 어울림 그림이 있는 paragraph 의 LINE_SEG.cs/sw 를 그림 너비만큼 좁혀
        // 인코딩한다. 표 Square wrap (#362/#439/#463) 은 caller 가 col_area 를 좁혀
        // wrap_area 로 우회하지만, Picture/Shape 는 호스트 paragraph 와 같은 paragraph
        // 에 anchor 되므로 별도 우회 경로가 없다. 이 플래그가 true 면 줄별 루프에서
        // LINE_SEG.cs/sw 를 effective col_x/col_width 로 사용한다.
        let has_picture_shape_square_wrap = para
            .map(|p| {
                p.controls.iter().any(|c| {
                    let common_opt = match c {
                        Control::Picture(pic) if !pic.common.treat_as_char => Some(&pic.common),
                        Control::Shape(s) if !s.common().treat_as_char => Some(s.common()),
                        _ => None,
                    };
                    common_opt
                        .map(|cm| matches!(cm.text_wrap, TextWrap::Square))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false);
        let has_ole_shape_square_wrap = para
            .map(|p| {
                p.controls.iter().any(|c| {
                    matches!(
                        c,
                        Control::Shape(shape)
                            if matches!(shape.as_ref(), ShapeObject::Ole(_))
                                && !shape.common().treat_as_char
                                && matches!(shape.common().text_wrap, TextWrap::Square)
                    )
                })
            })
            .unwrap_or(false);
        // [Task #1209 Stage5] 비-TAC `자리차지(TopAndBottom)` 개체가 같은 문단에
        // 있으면 한컴은 LINE_SEG.vertical_pos 로 각 줄의 실제 흐름 위치를 저장한다.
        // 첫 줄 vpos 만 한 번 더하는 fallback 으로는 “텍스트-그림-텍스트”처럼
        // 한 문단 안에서 그림 위/아래로 흐름이 갈라지는 케이스를 처리할 수 없다.
        let has_para_topbottom_float =
            has_para_topbottom_float_affecting_column(para, col_area, self.dpi);
        let col_area_w_hu = px_to_hwpunit(col_area.width, self.dpi);

        // treat_as_char 컨트롤의 px 폭 목록 (절대 char 위치, px 폭, control_index) — 정렬 보장
        let tac_offsets_px: Vec<(usize, f64, usize)> = {
            let mut v: Vec<(usize, f64, usize)> = composed
                .tac_controls
                .iter()
                .map(|(pos, w_hu, ci)| {
                    let width = para
                        .and_then(|p| p.controls.get(*ci))
                        .and_then(|ctrl| match ctrl {
                            Control::Picture(pic) => {
                                // [#6603] 줄 안에서 차지하는 폭은 잉크 + 좌우 바깥 여백.
                                let (margin_left, margin_right, _, _) =
                                    tac_picture_outer_margins_px(pic, self.dpi);
                                Some(
                                    self.resolve_inline_picture_size(pic, col_area).0
                                        + margin_left
                                        + margin_right,
                                )
                            }
                            Control::Shape(shape) => {
                                // 줄 구성이 이미 확정한 폭에 바깥 점유량만 더한다.
                                let [left, right, _, _] =
                                    crate::renderer::composer::inline_shape_outsets_hu(shape);
                                Some(
                                    hwpunit_to_px(*w_hu, self.dpi)
                                        + hwpunit_to_px(left, self.dpi)
                                        + hwpunit_to_px(right, self.dpi),
                                )
                            }
                            Control::Equation(eq) => Some(hwpunit_to_px(
                                crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                    .occupied_width_hwp(),
                                self.dpi,
                            )),
                            _ => None,
                        })
                        .unwrap_or_else(|| hwpunit_to_px(*w_hu, self.dpi));
                    (*pos, width, *ci)
                })
                .collect();
            v.sort_by_key(|(p, _, _)| *p);
            v
        };
        // 문단 배경색: border_fill_id 조회
        let para_border_fill_id = para_style.map(|s| s.border_fill_id).unwrap_or(0);
        let para_fill_color = if para_border_fill_id > 0 {
            let idx = (para_border_fill_id as usize).saturating_sub(1);
            styles.border_styles.get(idx).and_then(|bs| bs.fill_color)
        } else {
            None
        };
        let horizontal_shaping_initial_lane = horizontal_shaping_initial_lane_preflight(
            composed,
            para,
            styles,
            start_line,
            end,
            alignment,
            para_border_fill_id,
        );

        // 문단 앞 간격 (첫 줄일 때만)
        // 단/페이지의 맨 처음 문단(column-top)은 spacing_before 를 통째 적용하면 한컴보다
        // 아래로 밀리므로 종전엔 0 으로 버렸다. 다만 섹션의 첫 문단(para_index==0, 예: 제목)은
        // 한컴 PDF 가 LINE_SEG.vertical_pos(실제 렌더한 첫 줄 흐름 위치)만큼 앞 간격을 두므로
        // (제목: spacing_before=52.9px 이지만 vertical_pos=26.5px), 그 경우 spacing_before 를
        // LINE_SEG.vertical_pos 로 상한 클램프해 적용한다. 페이지 break 후 이어진 column-top
        // (para_index>0)은 종전대로 0. (Task #853)
        let is_column_top = (y - col_area.y).abs() < 1.0;
        // [Task #1728 v2] RowBreak 셀-내 continuation 조각의 첫 가시 문단은 셀-상단이지만
        // (is_column_top) 셀-상대 인덱스>0 이라 아래 para_index==0 클램프 분기에도 못 든다.
        // 한컴은 이 첫 문단의 앞 간격(spacing_before)을 유지하므로, 토글이 켜진 이 문단만
        // column-top 이 아닌 것처럼 spacing_before 를 전량 적용한다.
        let keep_continuation_spacing_before =
            self.keep_continuation_column_top_spacing_before.get();
        // [#5601] 셀 저장-앵커 스냅 문단 — 호출자가 para_y 에서 spacing_before 를
        // 미리 뺐으므로 column-top 트림과 무관하게 전량 재가산해야 vpos 와 맞는다.
        let reapply_snap_spacing_before = self.reapply_snap_anchored_spacing_before.replace(false);
        // [#8735] 공백 host 표가 민 자기 줄은 앞 간격 없이 표 바깥 아래 여백 바로 밑에 놓인다.
        let whitespace_float_host_line = cell_ctx.is_none()
            && start_line == 0
            && self
                .whitespace_float_host_line_owner
                .take()
                .is_some_and(|owner| owner == para_index);
        if whitespace_float_host_line {
            // 앞 간격을 더하지 않는다.
        } else if let Some(spacing) = vertical_spacing {
            // 같은 선택 문단에서 확정한 앞 간격을 한 번만 소비한다.
            y += spacing.before;
        } else if start_line == 0 && spacing_before > 0.0 {
            if !is_column_top
                || keep_continuation_spacing_before
                || reapply_snap_spacing_before
                || confirmed_paragraph_spacing.is_some_and(|(owner, _)| owner == para_index)
            {
                y += spacing_before;
            } else if para_index == 0 && !suppress_column_top_vpos_fallback {
                let vpos0_px = para
                    .and_then(|p| p.line_segs.first())
                    .map(|ls| hwpunit_to_px(ls.vertical_pos, self.dpi))
                    .unwrap_or(0.0);
                y += spacing_before.min(vpos0_px.max(0.0));
            } else if !suppress_column_top_vpos_fallback {
                // [Task #1811] 쪽 상단(para_index>0) 문단도 저장 첫 줄 vpos 가 증거다 —
                // 한컴이 앞 간격을 유지한 문서는 쪽-상대 vpos ≈ spacing_before 로 저장되고
                // (task1750 샘플 p2: sb=700HU, vpos=700 — 트림 시 페이지 전체가 5pt 위로
                // 밀려 visual sweep 이중상), 트림한 문서는 vpos=0 이다. #853 의
                // para_index==0 클램프를 저장 증거 기반으로 일반화하되, 누적축 vpos
                // 인코딩(vpos ≫ sb)은 쪽-상대 증거가 아니므로 종전(트림) 유지.
                let vpos0_px = para
                    .and_then(|p| p.line_segs.first().map(|ls| (p, ls)))
                    .filter(|(_, ls)| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
                    .map(|(p, ls)| {
                        // 누락 개체 줄 보충 때문에 재사다리화한 좌표는 쪽-상대 증거가
                        // 아니다. 정규화 전에 보존한 원본 첫 줄 위치로 간격을 판독한다.
                        let source_vpos = p
                            .source_line_seg_vertical_pos
                            .as_ref()
                            .and_then(|positions| positions.first().copied())
                            .unwrap_or(ls.vertical_pos);
                        hwpunit_to_px(source_vpos, self.dpi)
                    })
                    .unwrap_or(0.0);
                if vpos0_px > 0.0 && vpos0_px <= spacing_before + 0.5 {
                    y += vpos0_px;
                } else if para.is_some_and(|p| {
                    p.line_segs
                        .first()
                        .is_some_and(|ls| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
                }) {
                    // [#7702] 저장 줄이 없어 rhwp 가 합성한 문단은 트림 여부를 판독할 저장 vpos 가
                    // 없다. 이런 문단은 한/글이 직접 조판하며, 쪽 맨 위에서도 앞 간격을 둔다
                    // (HWP5-nopassword 20쪽 제목: 앞 간격 3.8px, 한/글 2024 PDF 기준선 149.8 =
                    // 본문 위 132.3 + 3.8 + 13.6). 조판의 쪽 맞춤도 이 간격을 문단 높이에 넣는다.
                    y += spacing_before;
                }
            }
        }
        // [Task #1012] paragraph 첫 line vpos > 0 인데 spacing_before=0 으로
        // 위 블록 진입 안한 경우 (test-image.hwp page 1: TopAndBottom Picture)
        // line_seg.vpos 를 직접 y 에 가산하여 텍스트가 wrap shape 아래로
        // 위치하도록 함. wrap 메커니즘이 별도로 처리하지 못하는 case 의
        // fallback. start_line==0 + column-top + para_index==0 으로 한정.
        if start_line == 0
            && spacing_before == 0.0
            && is_column_top
            && para_index == 0
            // 개체 없는 빈 시작 줄의 양수 좌표는 절단 전 저장 사다리의 원점이다.
            // 줄 높이·간격은 그대로 소비하지만 그 원점을 빈 여백으로 다시 더하지 않는다.
            && para.is_some_and(|p| {
                !p.text.trim().is_empty()
                    || p.controls.iter().any(|control| {
                        matches!(control, Control::Picture(_) | Control::Shape(_) | Control::Equation(_) | Control::Table(_))
                    })
            })
            && !has_para_topbottom_float
            && !suppress_column_top_vpos_fallback
        {
            let vpos0_px = para
                .and_then(|p| p.line_segs.first())
                .map(|ls| hwpunit_to_px(ls.vertical_pos, self.dpi))
                .unwrap_or(0.0);
            // [편집 세션] Enter로 자란 자리차지 표의 post-text가 typeset에서 다음
            // 쪽으로 재배정된 경우, 저장 vpos는 앞 쪽 하단 좌표라 무효다 — 절대
            // 가산하면 새 쪽에서도 쪽 하단에 그려져 문구·로고가 잘린다(셀 끝
            // Enter 재현). 단 절반을 넘는 과대 vpos만 차단해 상단 여백
            // 재현(test-image.hwp 폴백 목적)은 유지한다.
            let session_stale_vpos =
                self.profile.get().session_edited() && vpos0_px > col_area.height * 0.5;
            if vpos0_px > 0.0 && !session_stale_vpos {
                y += vpos0_px;
            }
        }

        // 문단 전체에서 모든 라인의 runs가 비어있는지 확인
        // (텍스트 없이 TAC 이미지만 있는 문단)
        //
        // [Issue #1945] `start_line` 은 PartialTable/Partial 이월 경로에서 인자로
        // 전달되며 `end`(= end_line.min(lines.len())) 와 독립 계산이라, 이월 루프가
        // 조판 라인 수를 넘겨 `start_line > end`(또는 > lines.len())가 되면 직접
        // 슬라이스가 패닉했다(실문서 크래시). 아래 렌더 루프(`for line_idx in
        // start_line..end`)는 빈 범위를 안전히 처리하므로, 여기서도 `get()` 으로
        // 방어해 범위 밖이면 "가시 run 없음"(vacuously true)으로 본다.
        let all_runs_empty = composed
            .lines
            .get(start_line..end)
            .map_or(true, |slice| slice.iter().all(|l| l.runs.is_empty()));

        // [#7418] 개요 번호/글머리표 마커 기하 — 줄 나눔과 같은 정의
        // ([`list_marker_geometry`])를 쓴다. 쪽을 넘어 이어지는 조각도 이어지는 줄의
        // 시작을 같은 양만큼 옮긴다(마커는 문단 첫 줄에만 그린다).
        let marker_geometry = composed.numbering_text.as_ref().map(|(num_text, head)| {
            para.and_then(|p| list_marker_geometry(p, styles))
                .unwrap_or_else(|| {
                    let first_run = composed.lines.first().and_then(|l| l.runs.first());
                    let end_id = marker_end_char_shape_id(para, first_run);
                    let bullet = para_style_is_bullet(styles, composed.para_style_id as usize);
                    let num_style = marker_char_style(styles, *head, num_text, end_id, bullet)
                        .unwrap_or_else(|| {
                            numbering_marker_text_style(styles, para, first_run, num_text)
                        });
                    let nominal_size =
                        nominal_marker_size(styles, *head, end_id, num_style.font_size);
                    list_marker_geometry_for(
                        num_text,
                        *head,
                        &num_style,
                        nominal_size,
                        indent,
                        bullet,
                    )
                })
        });
        // 이어지는 조각은 번호를 다시 붙이지 않는다(카운터를 두 번 전진시키지 않으려고
        // `apply_paragraph_numbering` 을 첫 조각에서만 부른다). 그래도 마커 영역은 문단의
        // 속성이다 — 없으면 이어지는 줄이 영역만큼 왼쪽으로 붙는다(70833 pi=83 6행: 13쪽의
        // 이어진 두 줄이 한/글 266.7 대신 246.8). 마커는 첫 줄에만 그리므로 그리기는 불변.
        let marker_geometry = marker_geometry.or_else(|| {
            (start_line > 0)
                .then(|| para.and_then(|p| list_marker_geometry(p, styles)))
                .flatten()
        });

        let bg_insert_idx = col_node.children.len();

        // start_line까지의 누적 문자 오프셋 계산 (편집용 문서 좌표)
        let mut char_offset: usize = 0;
        let mut emitted_inline_slots = 0;
        let note_slots = crate::renderer::composer::NoteLineSlots::new(composed, para);
        let stored_tac_assignment =
            para.and_then(|p| crate::renderer::composer::composed_tac_line_assignment(p, composed));
        let tac_slots_for_line = |line_idx| {
            if let Some(assignment) = stored_tac_assignment.as_ref() {
                tac_offsets_px
                    .iter()
                    .filter(|(_, _, ci)| {
                        assignment
                            .iter()
                            .any(|(control, owner)| control == ci && *owner == line_idx)
                    })
                    .count()
            } else {
                repeated_empty_tac_line_offset(composed, &tac_offsets_px, line_idx)
                    .unwrap_or_else(|| {
                        tac_offsets_for_line_width(composed, &tac_offsets_px, line_idx)
                    })
                    .len()
            }
        };
        for li in 0..start_line.min(composed.lines.len()) {
            for run in &composed.lines[li].runs {
                char_offset += run.source_scalar_count();
            }
            // 강제 줄바꿈(\n)은 run 텍스트에서 제거되었으므로 별도 가산
            if composed.lines[li].has_line_break {
                char_offset += 1;
            }
            // 앞쪽 조각도 실제 줄 소유 TAC의 논리 칸을 같은 기준으로 이어받는다.
            let slots = tac_slots_for_line(li) + note_slots.lines[li].positions.len();
            char_offset += slots;
            emitted_inline_slots += slots;
        }

        // 첫 줄의 참조 번호도 보통 줄 안 번호와 같은 글꼴·baseline 결과를 쓴다.
        // 빈 문단도 유효한 참조 개체를 가지므로 runs의 존재에 의존하지 않는다.
        let mut endnote_marker_x_advance = 0.0f64;
        let leading_note_markers = if start_line == 0 {
            para.map(|p| {
                super::note_reference::leading(
                    p,
                    styles,
                    composed.lines.first().map_or(0, |line| line.char_start),
                )
            })
            .unwrap_or_default()
        } else {
            Vec::new()
        };
        endnote_marker_x_advance += leading_note_markers
            .iter()
            .map(|reference| reference.width)
            .sum::<f64>();

        let endnote_line_vpos_base: Option<(i32, f64)> = {
            if cell_ctx.is_none() && self.is_endnote_paragraph(para_index) && end > start_line + 1 {
                para.and_then(|p| {
                    let base_line_idx = if line_is_leading_empty_equation_tac_guide(
                        Some(p),
                        composed,
                        &tac_offsets_px,
                        start_line,
                    ) {
                        start_line + 1
                    } else {
                        start_line
                    };
                    let range = p.line_segs.get(base_line_idx..end)?;
                    if range
                        .windows(2)
                        .all(|w| w[1].vertical_pos >= w[0].vertical_pos)
                    {
                        range.first().map(|seg| (seg.vertical_pos, y))
                    } else {
                        None
                    }
                })
            } else {
                None
            }
        };
        // [#6545] 쪽을 넘어온 미주 문단 꼬리는 **첫 걸음에서만** 사다리가 뒤로 감긴다.
        //
        // HWPX 미주는 쪽 경계에서 `vertpos=0` 으로 리셋하고 그 뒤 줄들을 새 쪽 좌표계로
        // 적는다. 파서(`normalize_hwpx_note_line_vpos`, #1692)는 note 안의 `0` 을 연속줄
        // 아티팩트로 보고 `prev + line_height + line_spacing` 으로 되돌리는데, 뒤 줄들은
        // 새 좌표계 그대로라 **리셋 줄 하나만** 앞 쪽 좌표로 튄다.
        //
        //   seg9 1487426 → seg10 *1505494* → seg11 1450574 → seg12 1451926
        //                  (되돌린 값)        ← 여기서만 감김, 이후는 단조
        //
        // 그 한 걸음 때문에 위 단조 검사가 꺼지면 꼬리 **전체**가 저장 배치를 잃고
        // `line_height`(=`vertsize`) 누적으로 떨어진다. `vertsize > textheight` 인 줄에서
        // 진행량이 부풀어(2205+452 vs 900+452) 다음 문단이 수식 위에 겹친다
        // (3-09월_교육_통합_2022 23쪽).
        //
        // IR 을 고치면 미주 흐름 회계 전체가 흔들리므로(형제 문서 회귀 확인), 배치만
        // 되살린다 — 리셋 줄은 흐름대로 두고, **둘째 줄부터** 저장 델타를 쓴다. 기준 y 는
        // 그 줄에 도달했을 때의 흐름 y 라 루프 안에서 늦게 잡는다.
        let endnote_lazy_vpos_base_from: Option<usize> = {
            if endnote_line_vpos_base.is_none()
                && cell_ctx.is_none()
                && self.is_endnote_paragraph(para_index)
                && start_line > 0
                && end > start_line + 2
            {
                para.and_then(|p| {
                    let range = p.line_segs.get(start_line..end)?;
                    let backward_at_first_step = range[0].vertical_pos > range[1].vertical_pos;
                    let rest_is_monotonic = range[1..]
                        .windows(2)
                        .all(|w| w[1].vertical_pos >= w[0].vertical_pos);
                    (backward_at_first_step && rest_is_monotonic).then_some(start_line + 1)
                })
            } else {
                None
            }
        };
        let mut endnote_line_vpos_base = endnote_line_vpos_base;
        // [#7282] 다른 단에 앵커한 여러 단 걸침 자리차지 틀이 이 문단의 줄을 틀 아래로
        // 밀었는지는 저장 사다리가 말해 준다: 줄 사이 점프(다음 vpos − (vpos + 줄 높이 +
        // 줄 간격))가 이 쪽 걸침 틀의 높이(바깥 여백 포함)와 정확히 같다. 이때만 자기
        // 앵커 개체가 있는 문단과 같은 저장 vpos 배치를 쓴다.
        let has_spanning_float_frame_jump = cell_ctx.is_none()
            && !has_para_topbottom_float
            && para.is_some_and(|p| {
                let frames = self.page_spanning_float_frames.borrow();
                p.line_segs.get(start_line..end).is_some_and(|range| {
                    range.windows(2).any(|w| {
                        let height_jump = w[0]
                            .vertical_pos
                            .checked_add(w[0].line_height)
                            .and_then(|v| v.checked_add(w[0].line_spacing))
                            .and_then(|flow_end| w[1].vertical_pos.checked_sub(flow_end))
                            .is_some_and(|jump| frames.topbottom_heights.contains(&jump));
                        // 실제 Square 바깥 프레임 앞에서 끝난 줄의 다음 줄이 그 프레임
                        // 끝에서 시작한다면 저장된 세로 점프를 지킨다. 폭·높이가 같은
                        // 다른 단/다른 위치의 그림은 이 글줄을 소유하지 않는다.
                        let hu = |px| crate::renderer::px_to_hwpunit(px, self.dpi);
                        let origin = hu(col_area.y);
                        let authored =
                            crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                        let square_jump = w.iter().all(|line| line.tag & authored == 0)
                            && frames.square_exclusions.iter().any(|frame| {
                                frame.horizontal.start < hu(col_area.x + col_area.width)
                                    && hu(col_area.x) < frame.horizontal.end
                                    && origin
                                        .saturating_add(w[0].vertical_pos)
                                        .saturating_add(w[0].line_height)
                                        <= frame.vertical.start
                                    && origin.saturating_add(w[1].vertical_pos)
                                        == frame.vertical.end
                            });
                        height_jump || square_jump
                    })
                })
            });
        // 자기 문단의 자리차지 표가 문단 안 뒤 줄을 표 아래로 밀었는지도 저장 사다리가 말해
        // 준다: 줄 사이 점프의 끝이 문단 첫 줄 + 세로 오프셋 + 표 바깥 상자와 정확히 같다
        // (07612 161쪽 문단 1271: 줄1 vpos 7961 = 0 + 1392 + 141 + 6287 + 141, 한/글 2020
        // Print 도 줄1 을 표 아래에 둔다). 이때만 그림 자리차지와 같은 저장 vpos 배치를 쓴다.
        let has_own_table_band_jump = cell_ctx.is_none()
            && !has_para_topbottom_float
            && !has_spanning_float_frame_jump
            && para.is_some_and(|p| {
                let authored = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                if p.stored_text_partition_dirty
                    || p.line_segs.iter().any(|seg| seg.tag & authored != 0)
                {
                    return false;
                }
                let Some(first) = p.line_segs.first() else {
                    return false;
                };
                let bands: Vec<i64> = p
                    .controls
                    .iter()
                    .filter_map(|ctrl| match ctrl {
                        Control::Table(t)
                            if !t.common.treat_as_char
                                && matches!(t.common.text_wrap, TextWrap::TopAndBottom)
                                && matches!(t.common.vert_rel_to, VertRelTo::Para)
                                && (t.common.vertical_offset as i32) >= 0 =>
                        {
                            Some(
                                i64::from(first.vertical_pos)
                                    + i64::from(t.common.vertical_offset as i32)
                                    + i64::from(t.outer_margin_top)
                                    + i64::from(t.common.height)
                                    + i64::from(t.outer_margin_bottom),
                            )
                        }
                        _ => None,
                    })
                    .collect();
                !bands.is_empty()
                    && p.line_segs.get(start_line..end).is_some_and(|range| {
                        range.windows(2).any(|w| {
                            let flow_end = i64::from(w[0].vertical_pos)
                                + i64::from(w[0].line_height)
                                + i64::from(w[0].line_spacing);
                            let next = i64::from(w[1].vertical_pos);
                            next > flow_end && bands.contains(&next)
                        })
                    })
            });
        // 되감기지 않은 사다리는 쪽 시작 좌표만큼 단 상단에서 떨어져 있다.
        let column_vpos_base = self.unreset_column_vpos_base_hu.get();
        let para_topbottom_line_vpos_base: Option<(i32, f64)> = {
            if cell_ctx.is_none() && self.float_skipping_para.get() == Some(para_index) {
                para.and_then(|p| p.line_segs.get(start_line))
                    .map(|line| (line.vertical_pos, y))
            } else if cell_ctx.is_none()
                && (has_para_topbottom_float
                    || has_spanning_float_frame_jump
                    || has_own_table_band_jump)
            {
                para.and_then(|p| {
                    if p.stored_text_partition_dirty {
                        return None;
                    }
                    let range = p.line_segs.get(start_line..end)?;
                    // 넘쳐서 온 단의 저장 위치는 첫 줄의 저장 위치만큼 아래를 가리킨다.
                    let origin = Some(self.column_carried_origin_hu.get())
                        .filter(|&origin| {
                            column_vpos_base == 0
                                && range.iter().all(|seg| seg.vertical_pos >= origin)
                        })
                        .unwrap_or(column_vpos_base);
                    if range.iter().any(|seg| seg.vertical_pos > 0)
                        && range
                            .windows(2)
                            .all(|w| w[1].vertical_pos >= w[0].vertical_pos)
                        // vpos 는 쪽(단) 상단 기준 쪽-상대 좌표다(아래 #3637 주석).
                        // 단 높이를 유의미하게 넘는 vpos 는 앞 쪽 좌표계의 잔재다 —
                        // 셀 편집으로 커진 자리차지 표가 분할 이월된 뒤의 host 후행
                        // 줄(재현 실측: vpos 가 단 높이 초과)을 절대 스냅하면
                        // 다음 쪽 본문 밖에 그려져 하단 문구가 소실된다. 이때는
                        // 흐름 y(분할 조각 하단)로 폴백한다.
                        && range.iter().all(|seg| {
                            hwpunit_to_px(seg.vertical_pos - origin, self.dpi)
                                <= col_area.height + 60.0
                        })
                        // [편집 세션] Enter로 자란 자리차지 표의 post-text가 다음 쪽으로
                        // 재배정되면 저장 vpos(앞 쪽 하단 좌표)는 무효다 — 스냅하면 새
                        // 쪽에서도 쪽 하단에 그려져 잘린다(셀 끝 Enter 재현). 스냅
                        // 목적지가 흐름 커서보다 단 절반 이상 아래면 흐름 y 로
                        // 폴백한다. 같은 쪽 배치(괴리 소폭)는 종전 스냅을 유지한다.
                        // 반대 방향도 같다 — 목적지가 흐름보다 8px 넘게 **위**면 편집
                        // 성장 전 좌표라 앞 표에 겹친다(셀 Enter 재현: 후행 안내
                        // 문구가 저장 vpos 로 스냅돼 커진 표 하단 위에 얹힘).
                        // 8px 는 vpos_adjust 백워드 클램프와 동일.
                        && !(self.profile.get().session_edited()
                            && !line_below_opening_picture(p, start_line, origin)
                            && range.first().is_some_and(|seg| {
                                let snap_y =
                                    col_area.y + hwpunit_to_px(seg.vertical_pos - origin, self.dpi);
                                // 편집으로 옮긴 문단의 위치는 앞 쪽까지 쌓인 값이라, 한 쪽 높이보다 작아도
                                // 이 쪽의 자리가 아니다. 한 줄이 문단 위 간격보다 더 내려가면 흐름이 정한
                                // 자리를 쓴다.
                                let moved =
                                    p.stored_flow_shifted && start_line == 0 && range.len() == 1;
                                let below = if moved {
                                    spacing_before.max(0.0) + 8.0
                                } else {
                                    col_area.height * 0.5
                                };
                                snap_y > y + below || y - snap_y > 8.0
                            }))
                    {
                        // [#3637] 기준은 **단 상단**이다 (원점 0).
                        //
                        // `LINE_SEG.vertical_pos` 는 문단 기준이 아니라 쪽(단) 상단 기준
                        // 누적 절대값이다 — 같은 쪽에서 pi=5 → 13949, pi=17 → 58149 로
                        // 문단을 가로질러 단조 증가한다. 따라서 줄의 y 는
                        // `단 상단 + vpos` 이지, `흐름 커서 + vpos` 가 아니다.
                        //
                        // 종전에는 `start_line == 0` 일 때 기준 vpos 만 0 으로 두고 기준 y 는
                        // 흐름 커서(`y`)로 두어, 절대값이 커서 위에 **한 번 더** 얹혔다.
                        // 문단이 쪽 상단이면 커서≈0 이라 무해했지만, 쪽 중간 문단이면 자기
                        // vpos 만큼 아래로 밀려 쪽 밖으로 나간다.
                        //
                        // 실측 (해양 모빌리티 보도자료 pi=17):
                        //   단 상단 94.5 + vpos 775.3 = 869.8px 가 정답인데 흐름 커서
                        //   869.8 에 vpos 를 또 더해 1660px 에 그렸다. 쪽 하단 1028px 를
                        //   632px 넘겨 세 줄 93글자가 SVG·PNG 어느 경로에서도 보이지 않았다.
                        //
                        // 기준 y 를 단 상단으로 내리면 첫 줄이 개체 아래로 밀린 경우
                        // (#1459 자리차지 그림 + TAC 그림 스택)도 그 밀림이 vpos 에 이미
                        // 담겨 있어 그대로 재현된다. 첫 줄 vpos 를 기준 삼으면 그 밀림이
                        // 사라져 두 그림이 같은 y 에 겹친다 — 실제로 겪은 회귀다.
                        Some((origin, col_area.y))
                    } else {
                        None
                    }
                })
            } else {
                None
            }
        };
        let mut endnote_line_vpos_y_end: Option<f64> = None;
        let mut endnote_auto_wrap_y_end: Option<f64> = None;
        let mut prev_line_reserved_tac_picture_height: Option<f64> = None;
        // [#5711] 마지막으로 그린 줄 상자의 아래 경계. 문단 테두리의 아래 변은 이 값을
        // 따라야 한다 — 줄간격이 음수인 문단에서는 전진값 `y` 가 줄 상자 아래보다 위로
        // 올라가, 테두리가 글자를 가로지른다(3143955 제목: 줄 상자 아래 171.6px, 전진 y
        // 162.0px, 실제로 그려진 선 159.7/163.7).
        let mut first_line_box_top: Option<f64> = None;
        let mut last_line_box_bottom: Option<f64> = None;
        let mut last_line_border_bottom: Option<f64> = None;
        let mut paragraph_fill_bands = Vec::new();
        let mut last_line_consumed = false;
        // 필드 시작 제어문자는 종류와 관계없이 줄 요소다. 그 뒤 공백은 줄 머리 들여쓰기가
        // 아니라 본문 배분 공백이다(07148 하이퍼링크 ` 22.1 to`: 앞 공백과 낱말 사이에
        // 같은 19.7px씩 배분).
        let field_start_positions: Vec<_> = para
            .filter(|paragraph| {
                paragraph
                    .controls
                    .iter()
                    .any(|control| matches!(control, Control::Field(_)))
            })
            .map(|paragraph| {
                paragraph
                    .controls
                    .iter()
                    .zip(paragraph.control_text_positions())
                    .filter_map(|(control, position)| {
                        matches!(control, Control::Field(_)).then_some(position)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let source_emphasis_graphemes =
            std::cell::OnceCell::<crate::renderer::emphasis::SourceGraphemes>::new();
        // 그림 제어의 원본 위치는 같은 문단의 모든 줄이 공유한다.
        let picture_slots = std::cell::OnceCell::new();
        for line_idx in start_line..end {
            if let Some(band) = reflow_picture_lead.filter(|band| band.line == line_idx) {
                y += band.height;
            }
            let source_line_tacs;
            let tac_offsets_px = if let Some(assign) = stored_tac_assignment.as_ref() {
                source_line_tacs = tac_offsets_px
                    .iter()
                    .copied()
                    .filter(|(_, _, ci)| {
                        assign
                            .iter()
                            .any(|(control, owner)| control == ci && *owner == line_idx)
                    })
                    .collect::<Vec<_>>();
                &source_line_tacs
            } else {
                &tac_offsets_px
            };
            let comp_line = &composed.lines[line_idx];
            let mut current_line_reserved_tac_picture_height: Option<f64> = None;
            let mut endnote_used_auto_wrap_y = false;
            // [#6545] 감긴 첫 걸음을 지난 지점에서 기준을 늦게 잡는다 — 이 줄의 흐름 y 가
            // 곧 기준 y 이므로 이 줄 자신의 위치는 바뀌지 않고, 뒤 줄들만 저장 델타를 탄다.
            if endnote_line_vpos_base.is_none() && endnote_lazy_vpos_base_from == Some(line_idx) {
                endnote_line_vpos_base = para
                    .and_then(|p| p.line_segs.get(line_idx))
                    .map(|seg| (seg.vertical_pos, y));
            }
            if let (Some((base_vpos, base_y)), Some(seg)) = (
                endnote_line_vpos_base,
                para.and_then(|p| p.line_segs.get(line_idx)),
            ) {
                let vpos_y = base_y + hwpunit_to_px(seg.vertical_pos - base_vpos, self.dpi);
                if let Some(prev) = endnote_auto_wrap_y_end {
                    if prev > vpos_y + 0.5 {
                        y = prev;
                        endnote_used_auto_wrap_y = true;
                    } else {
                        y = vpos_y;
                        endnote_auto_wrap_y_end = None;
                    }
                } else {
                    y = vpos_y;
                }
            } else if let (Some((base_vpos, base_y)), Some(seg)) = (
                para_topbottom_line_vpos_base,
                para.and_then(|p| p.line_segs.get(line_idx)),
            ) {
                y = base_y + hwpunit_to_px(seg.vertical_pos - base_vpos, self.dpi);
            }

            if let Some(origin) = stored_cell_content_origin {
                if let Some(row) = para.and_then(|p| p.line_segs.get(line_idx)) {
                    y = origin + hwpunit_to_px(row.vertical_pos, self.dpi);
                }
            } else if physical_frame_rows {
                if let Some(row) = para.and_then(|p| p.line_segs.get(line_idx)) {
                    y = y_start
                        + vertical_spacing.map_or(spacing_before, |s| s.before)
                        + hwpunit_to_px(row.vertical_pos, self.dpi);
                }
            }
            // 저장 LINE_SEG 없는 실제 빈 문단은 compose의 400HU 안내 줄이 아니라
            // 원래 글자 모양과 줄간격을 사용한다. HeightMeasurer의 동일 보정과
            // 맞춰 pagination과 render의 y advance가 갈라지지 않게 한다.
            let empty_no_lineseg_metrics = if line_idx == 0 {
                para.and_then(|p| {
                    empty_no_lineseg_paragraph_metrics(
                        p,
                        styles,
                        para_style,
                        self.profile.get().hwp3_layout(),
                        self.dpi,
                    )
                })
            } else {
                None
            };

            // 최대 폰트 크기 계산 (line_height 최솟값 보정에도 사용)
            // [#7398] 줄 상자는 선언 크기다. 상대 크기(`relSz`)를 곱한 그리는 크기를
            // 쓰면 106% 문단의 줄 간격이 6% 늘어 조판(`composed_line_max_font_size`)과
            // 갈라진다.
            let mut max_fs = comp_line
                .runs
                .iter()
                .filter(|run| crate::renderer::composed_run_reserves_font_height(run))
                .map(|r| r.line_box_font_size(styles))
                .fold(0.0f64, f64::max);
            // [#8582] 워드 호환 문서의 글자 줄 한 줄 높이(px). 기준선을 그 3/4 에 둔다.
            let mut word_line_size = None;
            // 워드 호환 문서라도 저장 줄은 저장된 상자를 쓴다. 아래 한 줄 높이는 줄 정보가 없을 때의
            // 값이라, 저장 줄에 쓰면 줄 1600·간격 480이 2080·624로 커져 다음 문단이 내려간다.
            let word_stored_line = para
                .filter(|p| {
                    styles.word_compat_target
                        && !crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                })
                .and_then(|p| p.line_segs.get(line_idx))
                .filter(|seg| {
                    seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && seg.line_height > 0
                        && seg.baseline_distance > 0
                        && seg.line_height + seg.line_spacing > 0
                });
            if let Some(paragraph) = para {
                max_fs = max_fs.max(crate::renderer::composed_line_reference_font_size(
                    comp_line, paragraph, styles,
                ));
                // [#8582] 워드 호환 문서는 줄 글자 크기 자리에 한 줄 높이를 쓴다. 저장 줄 높이를
                // 쓰지 않고 글자 크기로 줄 상자를 다시 뽑는 경로(칸 문단 등)가 배율을 잃지 않게 한다.
                let line_end = comp_line.char_start
                    + comp_line
                        .runs
                        .iter()
                        .map(|run| run.text.chars().count())
                        .sum::<usize>();
                let size = crate::renderer::composer::word_compat_line_font_size(
                    paragraph,
                    styles,
                    para_style
                        .map(|style| style.line_spacing_type)
                        .unwrap_or(LineSpacingType::Percent),
                    comp_line.char_start..line_end,
                    // 문단 끝 표지 배율·보정은 줄 상자(저장·재조판 줄 높이)가 이미 담는다.
                    false,
                );
                if let Some(size) = size.filter(|_| word_stored_line.is_none()) {
                    max_fs = max_fs.max(size);
                    word_line_size = (size > 0.0).then_some(max_fs);
                }
            }
            if let Some((_, _, font_size)) = empty_no_lineseg_metrics {
                max_fs = font_size;
            }
            // [#5854] 통짜 합성 사다리 문서의 빈 문단은 조합 줄에 run 이 하나도 없어
            // 위 fold 가 0 을 준다. 조판(typeset)은 이미 `composed_line_max_font_size`
            // 로 저장 글자모양을 보조 근거로 쓰므로, 렌더도 같은 근거를 써야 두 경로의
            // 줄 진행이 갈라지지 않는다.
            let uniform_filler_ladder = self.uniform_filler_ladder.get();
            if uniform_filler_ladder && max_fs <= 0.0 {
                if let Some(p) = para {
                    max_fs = crate::renderer::composed_line_max_font_size(comp_line, p, styles);
                }
            }
            let mut line_tac_offsets = tac_offsets_for_line(composed, tac_offsets_px, line_idx);
            if let Some(offsets) =
                repeated_empty_tac_line_offset(composed, tac_offsets_px, line_idx)
            {
                line_tac_offsets = offsets;
            }
            if stored_tac_assignment.is_some() {
                line_tac_offsets = tac_offsets_px.to_vec();
            }
            let runs_all_whitespace = comp_line.runs.iter().all(|r| r.text.trim().is_empty());
            // 정렬 폭은 실제 run 방출과 같은 TAC 귀속을 쓴다. 끝 위치 TAC를 빼면
            // 그림은 그리되 Center/Right 시작점이 그림 폭만큼 우측으로 밀린다 (#3257).
            let mut line_tac_offsets_for_width =
                tac_offsets_for_line_width(composed, tac_offsets_px, line_idx);
            if stored_tac_assignment.is_some() {
                line_tac_offsets_for_width = line_tac_offsets.clone();
            }
            // 표의 그리기 전진 폭(#3396)과 정렬 폭을 맞춘다. 공통 flow_width_hu에
            // 더하면 여백을 이미 합산하는 표 전용 문단 경로에서 중복 계산된다.
            if let Some(para) = para {
                for (_, width, ci) in &mut line_tac_offsets_for_width {
                    if let Some(Control::Table(table)) = para.controls.get(*ci) {
                        *width += hwpunit_to_px(table.outer_margin_left as i32, self.dpi)
                            + hwpunit_to_px(table.outer_margin_right as i32, self.dpi);
                    }
                }
            }
            let empty_tac_guide_line = comp_line.runs.is_empty() && !line_tac_offsets.is_empty();
            // LineSeg.line_height는 HWP에서 줄간격이 이미 반영된 값.
            // PARA_LINE_SEG가 없는 폴백(400 HWPUNIT=5.333px) 등 line_height가 폰트 크기보다 작으면,
            // ParaShape의 줄간격 설정(line_spacing_type + line_spacing)으로 올바른 줄 높이를 계산한다.
            let raw_lh =
                if !self.profile.get().session_edited() && !self.profile.get().hwp3_layout() {
                    para.and_then(|p| {
                        crate::renderer::stored_picture_guide_line_height_px(
                            p, composed, line_idx, self.dpi,
                        )
                    })
                } else {
                    None
                }
                .unwrap_or_else(|| hwpunit_to_px(comp_line.line_height, self.dpi));
            let text_before_picture_line = text_line_is_picture_lead_in(
                para,
                composed,
                tac_offsets_px,
                line_idx,
                raw_lh,
                max_fs,
                self.dpi,
            );
            let ls_val = para_style.map(|s| s.line_spacing).unwrap_or(160.0);
            let ls_type = para_style
                .map(|s| s.line_spacing_type)
                .unwrap_or(LineSpacingType::Percent);
            let raw_text_height = para
                .and_then(|p| p.line_segs.get(line_idx))
                .map(|seg| hwpunit_to_px(seg.text_height, self.dpi))
                .unwrap_or(0.0);
            let use_stored_text_height = para.map(|p| p.controls.is_empty()).unwrap_or(false)
                && (self.profile.get().hwpx_stored_layout() || cell_ctx.is_none());
            let source_metrics_reflow_eligible = para
                .map(|p| crate::renderer::controls_mark_section_start(&p.controls))
                .unwrap_or(false)
                && self.profile.get().hwpx_stored_layout();
            let source_metrics_reflowed = crate::renderer::source_line_metrics_need_reflow(
                raw_lh,
                raw_text_height,
                max_fs,
                ls_type,
                ls_val,
                source_metrics_reflow_eligible,
            );
            let (line_height, line_spacing_px) = empty_no_lineseg_metrics
                .map(|(line_height, line_spacing_px, _)| (line_height, line_spacing_px))
                .unwrap_or_else(|| {
                    // [#5854] 통짜 합성 사다리는 저장 `line_height` 가 글자 크기보다
                    // 크든 작든 실측이 아니다 — 조판(typeset)과 같은 규칙으로 항상
                    // 글꼴·문단 스타일에서 다시 뽑는다.
                    if uniform_filler_ladder && max_fs > 0.0 && !text_before_picture_line {
                        return crate::renderer::corrected_line_metrics(
                            0.0, 0.0, max_fs, ls_type, ls_val,
                        );
                    }
                    // [#10019] 조판(format)과 같은 규칙: 다음 저장 줄이 전진을 입증한
                    // 한/글 저장 줄은 글자보다 작아도 저장 상자를 그대로 쓴다.
                    if !text_before_picture_line
                        && max_fs > 0.0
                        && raw_lh < max_fs
                        && para.is_some_and(|p| {
                            if !crate::renderer::stored_line_advance_attested(
                                p,
                                line_idx,
                                comp_line.line_height,
                            ) {
                                return false;
                            }
                            if !self.profile.get().session_edited() {
                                return true;
                            }
                            // 위 검증은 겹친 줄도 받는다. 편집 뒤에는 다음 줄이
                            // 저장 상자와 간격의 합만큼 정확히 전진한 경우만 쓴다.
                            let line = &p.line_segs[line_idx];
                            let next = &p.line_segs[line_idx + 1];
                            line.line_spacing == comp_line.line_spacing
                                && i64::from(next.vertical_pos) - i64::from(line.vertical_pos)
                                    == i64::from(line.line_height) + i64::from(line.line_spacing)
                                && *original_cell
                        })
                    {
                        return (raw_lh, hwpunit_to_px(comp_line.line_spacing, self.dpi));
                    }
                    if word_stored_line.is_some() {
                        return (raw_lh, hwpunit_to_px(comp_line.line_spacing, self.dpi));
                    }
                    crate::renderer::corrected_line_metrics_for_source(
                        raw_lh,
                        raw_text_height,
                        hwpunit_to_px(comp_line.line_spacing, self.dpi),
                        max_fs,
                        ls_type,
                        ls_val,
                        use_stored_text_height,
                        source_metrics_reflow_eligible,
                    )
                });
            // [#2279 진단] 줄별 pitch 분해 — 동작 불변.
            if let Ok(pat) = std::env::var("RHWP_DIAG_PITCH") {
                if para.map(|p| p.text.contains(&pat)).unwrap_or(false) {
                    eprintln!(
                        "DIAG_PITCH li={} raw_lh={:.2} raw_ls={:.2} max_fs={:.2} -> lh={:.2} ls={:.2} stored_ls_cnt={}",
                        line_idx,
                        raw_lh,
                        hwpunit_to_px(comp_line.line_spacing, self.dpi),
                        max_fs,
                        line_height,
                        line_spacing_px,
                        para.map(|p| p.line_segs.len()).unwrap_or(0),
                    );
                }
            }
            // 인라인 Shape(글상자)가 있는 줄: line_height에 Shape 높이가 포함됨
            // Shape는 별도 패스에서 para_y 기준으로 렌더링되므로,
            // 텍스트의 y와 line_height를 폰트 기반으로 보정하여 baseline 정렬
            let has_tac_shape = !tac_offsets_px.is_empty()
                && para
                    .map(|p| {
                        tac_offsets_px.iter().any(|(_, _, ci)| {
                            p.controls
                                .get(*ci)
                                .map(|c| matches!(c, Control::Shape(_)))
                                .unwrap_or(false)
                        })
                    })
                    .unwrap_or(false);
            // 도형의 흐름 높이가 저장 프레임이 아니라 `current_height` 에서 오는 줄은
            // 저장 줄 높이를 그대로 둔다 (아래 baseline 정렬 축소 제외).
            let mixed_equation_shape_line = para.is_some_and(|p| {
                line_tac_offsets.iter().any(|(_, _, ci)| {
                    matches!(p.controls.get(*ci), Some(Control::Equation(e)) if e.common.treat_as_char)
                }) && line_tac_offsets.iter().any(|(_, _, ci)| {
                    matches!(p.controls.get(*ci), Some(Control::Shape(shape)) if shape.common().treat_as_char)
                })
            });
            let empty_tac_guide_has_explicit_shape_height = empty_tac_guide_line
                && para.is_some_and(|p| {
                    line_tac_offsets.iter().any(|(_, _, ci)| {
                        p.controls.get(*ci).is_some_and(|ctrl| match ctrl {
                            Control::Shape(shape) if shape.common().treat_as_char => {
                                shape.flow_height_hu() > shape.common().height as i32
                            }
                            _ => false,
                        })
                    })
                });
            // 저장·재조판으로 확정한 줄 상자의 기준선을 개체 정렬에 보존한다.
            // 아래 본문 TAC 분기는 텍스트 표시만 축소하므로 그 결과를 큰 개체의
            // 어센트와 비교하면 개체가 앞 문단으로 올라간다.
            let stored_bl = hwpunit_to_px(comp_line.baseline_distance, self.dpi);
            // 수식 혼자 점유하는 줄은 composition에서 수식 상자의 기준선을 발행했다.
            // 텍스트 줄용 퇴화 기준선 보정은 그 줄의 예전 textHeight를 쓰지 않는다.
            let text_owns_baseline =
                !para.is_some_and(crate::renderer::composer::saved_single_equation_owns_line);
            // 구역 첫 저장 줄의 기준선은 글자 높이를 넘어도 줄 상자 안에 있을 수 있다.
            // 글자 높이와 기준선이 같은 퇴화 줄(#5825)은 기존 정렬을 유지한다.
            let valid_section_opening_baseline = line_idx == 0
                && stored_bl > raw_text_height + 0.01
                && stored_bl <= raw_lh
                && para.is_some_and(|p| crate::renderer::controls_mark_section_start(&p.controls));
            let stored_bl = if text_owns_baseline
                && raw_text_height > 0.0
                && stored_bl >= raw_text_height - 0.01
                && !valid_section_opening_baseline
            {
                raw_text_height * 0.85
            } else {
                stored_bl
            };
            // A stored top-aligned picture-only row has a genuine zero
            // baseline. The text minimum must not shift its pictures down.
            let stored_top_picture_row = !source_metrics_reflowed
                && runs_all_whitespace
                && para_style.is_some_and(|style| style.vertical_alignment == 1)
                && para.is_some_and(|p| {
                    let Some(seg) = p.line_segs.get(line_idx) else {
                        return false;
                    };
                    if crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                        || seg.baseline_distance != 0
                        || seg.line_height <= 0
                        || seg.line_height != seg.text_height
                        || line_tac_offsets_for_width.is_empty()
                    {
                        return false;
                    }
                    let mut tallest = 0i64;
                    for (_, _, ci) in &line_tac_offsets_for_width {
                        let Some(Control::Picture(pic)) = p.controls.get(*ci) else {
                            return false;
                        };
                        if pic.caption.is_some() || !pic.common.treat_as_char {
                            return false;
                        }
                        tallest = tallest.max(
                            i64::from(pic.common.height)
                                + i64::from(pic.common.margin.top)
                                + i64::from(pic.common.margin.bottom),
                        );
                    }
                    tallest == i64::from(seg.line_height)
                });
            // 위쪽 정렬 저장 줄의 정렬점 0은 글자와 함께 놓인 도형에도 줄 위 끝이다. 도형은
            // 그 점에 위 변을 맞추고, 글자는 아래에서 글꼴 어센트만큼 내려 놓는다
            // (docs#565 51쪽 한/글 2020 Print: 제목 앞 세로 막대의 위 변이 줄 위 끝).
            let stored_top_text_shape_row = !source_metrics_reflowed
                && !runs_all_whitespace
                && has_tac_shape
                && para_style.is_some_and(|style| style.vertical_alignment == 1)
                && !line_tac_offsets_for_width.is_empty()
                && para.is_some_and(|p| {
                    !crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                        && p.line_segs.get(line_idx).is_some_and(|seg| {
                            seg.baseline_distance == 0
                                && seg.line_height > 0
                                && seg.line_height == seg.text_height
                                && seg.line_height == comp_line.line_height
                        })
                        && line_tac_offsets_for_width.iter().all(|(_, _, ci)| {
                            matches!(p.controls.get(*ci), Some(Control::Shape(shape))
                            if shape.common().treat_as_char
                                && !matches!(
                                    shape.as_ref(),
                                    crate::model::shape::ShapeObject::Picture(_)
                                ))
                        })
                });
            let stored_top_text_shape_ascent = stored_top_text_shape_row
                .then(|| stored_top_aligned_text_ascent(comp_line, styles))
                .flatten();
            let object_baseline =
                if stored_top_picture_row || stored_top_text_shape_ascent.is_some() {
                    0.0
                } else {
                    ensure_min_baseline(
                        crate::renderer::corrected_line_baseline_for_source(
                            stored_bl,
                            max_fs,
                            source_metrics_reflowed,
                        ),
                        max_fs,
                    )
                };
            let (line_height, baseline) = if text_before_picture_line {
                let font_lh = max_fs.max(1.0);
                let font_bl = max_fs * 0.85;
                (font_lh, ensure_min_baseline(font_bl, max_fs))
            } else if has_tac_shape
                // 재조판한 줄은 현재 개체를 담아 계산한 상자다. 저장 guide처럼
                // 접으면 뒤의 도형 높이 바닥값이 signed 줄간격을 버린다.
                // 측정·조판이 소비한 같은 composed 높이와 간격을 유지한다.
                && !para.is_some_and(crate::renderer::para_has_no_stored_line_segs)
                // 개체만 있는 guide 줄의 접힘과 문단 높이 바닥값은 한 쌍이다.
                // 가시 글자나 공백 run이 있으면 그 줄도 기준선을 소유하므로 저장
                // line box를 font 높이로 접지 않는다. 큰 inline 도형과 글자가 같은
                // 줄에 있는 경우에도 저장 baseline이 최종 글자 위치의 기준이다.
                && empty_tac_guide_line
                && !mixed_equation_shape_line
                // 완전한 제어 전용 저장 스트림은 원시 슬롯으로 이 줄의 실제
                // 개체 소유를 확인했다. 이 줄을 guide로 접으면 측정이 예약한
                // 개체 높이를 배치가 버리고 뒤 표를 개체 위로 당긴다.
                && !(stored_tac_assignment.is_some()
                    && para.is_some_and(|p| p.text.is_empty() && p.char_offsets.is_empty()))
                && !empty_tac_guide_has_explicit_shape_height
                // [#6632] 셀 안에서는 접지 않는다. 접힌 높이를 되돌리는 바닥값
                // (`layout_column_item` 의 `para_start + max(seg_lh, shape_max_h)`)은 본문
                // 문단에만 있어서, 셀에서 접으면 다음 문단이 도형 높이만큼 위로 올라온다
                // (exam_kor 5쪽 셀: 글자+글상자 줄 lh 26.5 → 18.4, 뒤 그림 줄 8.1px 위).
                // 행 높이 측정은 저장 lh 를 믿으므로 배치도 같은 값을 써야 맞는다.
                && cell_ctx.is_none()
                // 머리말·꼬리말도 본문의 문단 높이 보정 단계를 거치지 않는다.
                // 도형만 있는 줄의 저장 높이를 다음 문단과 세로 정렬에 반영한다.
                && !matches!(col_node.node_type, RenderNodeType::Header | RenderNodeType::Footer)
                // [#8167] 글자가 있는 줄은 접지 않는다. 한/글은 글자처럼 취급한 도형이 줄을
                // 도형 높이만큼 키우고 글자를 그 줄의 기준선(도형 아래 변 높이)에 놓는다 —
                // 그림 줄과 같다(한/글 2024 Print, 글상자·사각형·그림 세 경우 같은 위치).
                // 접으면 글자가 줄 맨 위 글자 높이 자리에 남는다. 아래의 접힘 근거는 모두
                // 글자 없는 도형 전용 줄(`max_fs=0`)이다.
                && max_fs <= 0.0
                && raw_lh > max_fs * 1.5
                // 접힘을 되돌리는 바닥값은 문단 끝만 올린다. 같은 문단의 뒤 줄은
                // 접힌 줄 바로 다음에 놓여 도형 높이만큼 위로 올라오므로, 도형 전용
                // 줄이 문단의 마지막 줄일 때만 접는다.
                && line_idx + 1 == composed.lines.len()
                // 앞 쪽에서 이어 온 조각에는 그 바닥값이 없다. 접으면 다음 문단이 도형 위로
                // 올라온다(문서 #593 49쪽: 쪽 맨 위 조직도 위에 그림 제목이 겹쳤다).
                && start_line == 0
            {
                // Shape와 텍스트가 같은 줄에 있으면 Shape 높이가 line_height에 포함된다.
                // [#1842] 셀 내부에서 max_fs=0(텍스트 없는 tac-전용 줄)이면 이 보정의
                // 전제("Shape 와 텍스트의 baseline 정렬")가 성립하지 않는다 — 종전에는
                // raw_lh > 0*1.5 가 항상 참이라 font_lh=0 으로 퇴화해, 셀 내부
                // tac 묶음 전용 문단의 저장 lh(예: 3401HU)가 소실되고 후속 블록이
                // 통째로 당겨졌다 (3114781 p2 −33pt, 한글 2022 오라클 정합 확인).
                // 본문(cell_ctx 없음)에서 max_fs=0 인 도형-전용 줄이 lh=0 으로 접히는 것은
                // **의도된 짝**이다. 짝의 나머지 반쪽은 `layout_column_item` 의 TAC-Shape
                // 높이 바닥값(`renderer/layout.rs:7037-7076`,
                // `para_start + max(seg_lh, shape_max_h)`)이다 — 접힘이 줄 루프의 진행을
                // 바닥값 아래로 눌러, 문단 진행을 바닥값이 지배하게 만든다. 한컴에 맞춰진
                // 숫자는 그 바닥값(꼬리 줄간격을 포함하지 않는 값)이지 이 줄의 lh 가 아니다.
                //
                // 실측 (`samples/hwp3-sample16-hwp5.hwp` 구역0 문단71,
                // `RHWP_DEBUG_PARA_TAC` + `RHWP_DEBUG_TAC_CURSOR`):
                //   TAC_ADV    pi=71 raw_lh=130.2 lh=0.0 ls=10.4   ← 루프 내 진행은 10.4
                //   TAC_CURSOR FullPara pi=71 dy=130.2            ← 바닥값이 문 결과
                // 접힘만 없애면 루프 진행이 raw_lh+ls=140.6 으로 바닥값 130.2 를 넘어
                // 문단이 정확히 `LineSeg.line_spacing`(10.4px) 만큼 밀리고,
                // `tests/issue_1116.rs` 의 한컴 PDF 대조 핀 둘이 그만큼 깨진다.
                //
                // 보상자는 `HeightCursor::vpos_adjust` 가 **아니다** — 그 함수는 이 문단
                // 다음 항목(pi=72)에서 `lazy_base < 0` 으로 조기 반환한다
                // (`RHWP_VPOS_DEBUG` → `VPOS_CORR_SKIP: pi=72 ... lazy_base=-72`).
                // 이 자리의 옛 주석이 "reserved/skip-advance 보상 기계"를 지목해 앞선
                // 조사를 `vpos_adjust` 로 잘못 보냈다 (#4333).
                let font_lh = max_fs * 1.2; // 폰트 크기의 120%
                let font_bl = max_fs * 0.85;
                (font_lh, ensure_min_baseline(font_bl, max_fs))
            } else {
                // [#5825] 퇴화 저장 baseline 클램프 — 기계생성 통계표는 lineseg 에
                // baseline == textheight(하강부 0)를 저장한다(156673604 34쪽 표 두 개:
                // bl=1100=vertsize·spacing=0). 받침이 내려갈 자리가 없어 글자가 아래
                // 괘선을 지나간다. 한글 2022 는 이 값을 무시하고 표준 ascent 로
                // 그린다(실측 12.62px = 0.86×; 같은 문서의 정상 표 저장값도
                // 935 = 0.85×1100). 하강부가 0 인 baseline 만 0.85×textheight 로
                // 되돌리고, 정상 저장 baseline(bl < th)은 그대로 둔다.
                (line_height, object_baseline)
            };
            // 저장 기준선이 줄 상자의 중심인 인라인 표 줄은 개체 원점과
            // 문자 기준선을 구분한다. 한컴 Print에서 표 옆 글자는 그 중심에
            // 글자 상자를 맞추고, 글자 기준선은 상자 위에서 0.85em이다.
            // 한컴이 다시 저장한 900·1200 HU 대조에서 표는 고정되고 문자만
            // 크기에 비례해 움직이는 것을 확인했다.
            let centered_inline_table_baseline = !runs_all_whitespace
                && !has_tac_shape
                && !source_metrics_reflowed
                && max_fs > 0.0
                && comp_line.line_height > 0
                && comp_line.baseline_distance.saturating_mul(2) == comp_line.line_height
                && para.is_some_and(|p| {
                    !crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                        && p.line_segs.get(line_idx).is_some_and(|seg| {
                            seg.line_height == comp_line.line_height
                                && seg.baseline_distance == comp_line.baseline_distance
                        })
                        && line_tac_offsets_for_width.iter().any(|(_, _, ci)| {
                            matches!(p.controls.get(*ci), Some(Control::Table(t)) if t.common.treat_as_char)
                        })
                });
            // 가운데 정렬 저장 줄의 BL은 상자 중심이다(HWP5 표 44).
            // 같은 줄에 속한 도형·수식은 저장 정렬점을 쓰고 문자는 자기 상자
            // 위에서 0.85em의 기준선을 갖는다. 그림·표가 섞인 줄은 기존 계약을 쓴다.
            let stored_object_center = (!source_metrics_reflowed
                && para_style.is_some_and(|style| style.vertical_alignment == 2)
                && !line_tac_offsets_for_width.is_empty()
                && para.is_some_and(|p| {
                    !crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                        && p.line_segs.get(line_idx).is_some_and(|source| {
                            source.text_height > 0
                                && source.baseline_distance == source.text_height / 2
                                && source.line_height == comp_line.line_height
                                && source.baseline_distance == comp_line.baseline_distance
                        })
                }))
            .then_some(hwpunit_to_px(comp_line.baseline_distance, self.dpi));
            // Mixed inline content shares the author-selected vertical alignment.
            // For an unsaved/reflowed row, the measured line box supplies the center.
            let mixed_object_center = (mixed_equation_shape_line
                && para_style.is_some_and(|style| style.vertical_alignment == 2))
            .then(|| stored_object_center.unwrap_or(raw_lh * 0.5));
            let stored_equation_center = stored_object_center
                .filter(|_| {
                    !runs_all_whitespace
                        && !has_tac_shape
                        && max_fs > 0.0
                        && para.is_some_and(|p| {
                            line_tac_offsets_for_width.iter().all(|(_, _, ci)| {
                                matches!(p.controls.get(*ci), Some(Control::Equation(e))
                                if e.common.treat_as_char)
                            })
                        })
                })
                .or(mixed_object_center);
            let shape_only_objects = has_tac_shape
                && !line_tac_offsets_for_width.is_empty()
                && para.is_some_and(|p| {
                    line_tac_offsets_for_width.iter().all(|(_, _, ci)| {
                        matches!(p.controls.get(*ci), Some(Control::Shape(shape))
                            if shape.common().treat_as_char
                            && !matches!(shape.as_ref(), crate::model::shape::ShapeObject::Picture(_)))
                    })
                });
            // 재조판한 가운데 정렬의 텍스트·도형 줄에도 저장 줄과 같은 정렬점을
            // 적용한다. 한컴 재저장본은 줄 높이 1560HU, BL 780HU를 발행한다.
            // 구성에서 예약한 상자 중심을 쓰므로 도형 높이나 텍스트 점유는 바꾸지 않는다.
            let regenerated_shape_center = (shape_only_objects
                && para_style.is_some_and(|style| style.vertical_alignment == 2)
                && para.is_some_and(|p| {
                    crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                }))
            .then_some(raw_lh * 0.5);
            let stored_shape_center = stored_object_center
                .filter(|_| shape_only_objects)
                .or(regenerated_shape_center)
                .or(mixed_object_center);
            // [#1248] 그림만 실린 가운데 정렬 저장 줄도 같은 정렬점이다. 그림 상자는
            // 기존 개체 기준선으로 줄 상자를 채우고, 글자는 그 중심에서 0.35em 아래에
            // 기준선을 둔다(한/글 2020 Print: 버튼 그림 줄의 글자 상자가 그림 중앙).
            let stored_picture_center = stored_object_center.filter(|_| {
                !has_tac_shape
                    && para.is_some_and(|p| {
                        line_tac_offsets_for_width.iter().all(|(_, _, ci)| {
                            matches!(p.controls.get(*ci), Some(Control::Picture(picture))
                                if picture.common.treat_as_char)
                        })
                    })
            });
            // 글꼴 어센트를 모르는 줄도 도형의 위 변은 저장 줄 위 끝이다.
            let object_baseline = if stored_top_text_shape_row {
                0.0
            } else {
                stored_shape_center.unwrap_or(object_baseline)
            };
            // 한컴 2024 인쇄는 쪽 번호 등의 제어 문자에만 큰 글자 모양이 붙어
            // 저장 줄이 높아진 경우, 높이 없는 인라인 선을 실제 글자 상자의
            // 기준선에 놓고 남은 높이는 위아래에 절반씩 나눈다.
            let object_baseline = if styles.hangul2024_layout
                && !source_metrics_reflowed
                && runs_all_whitespace
                && max_fs > 0.0
                && max_fs < raw_text_height
                && para_style.is_some_and(|s| s.vertical_alignment == 0)
                && para.is_some_and(|p| {
                    matches!(p.controls.first(), Some(Control::Shape(shape))
                        if matches!(shape.as_ref(), crate::model::shape::ShapeObject::Line(_))
                            && shape.common().treat_as_char
                            && shape.common().height == 0)
                        && p.controls.len() > 1
                        && p.controls[1..].iter().all(|c| {
                            matches!(
                                c,
                                Control::PageNumberPos(_)
                                    | Control::PageHide(_)
                                    | Control::NewNumber(_)
                            )
                        })
                }) {
                max_fs * 0.85 + (raw_text_height - max_fs) * 0.5
            } else {
                object_baseline
            };
            let text_center = stored_equation_center
                .or(stored_shape_center.filter(|_| !runs_all_whitespace && max_fs > 0.0))
                .or(stored_picture_center.filter(|_| !runs_all_whitespace && max_fs > 0.0));
            let baseline = if let Some(center) = text_center {
                center + max_fs * (0.85 - 0.5)
            } else if centered_inline_table_baseline {
                baseline + max_fs * (0.85 - 0.5)
            } else {
                baseline
            };
            // [docs#1256] 문단 세로 정렬(HWP 5.0 표 44)이 글꼴 기준이 아닌 글자 줄의 저장
            // 기준선은 글자 기준선이 아니라 정렬점이다. 한/글 2020 Print 는 저장값이 발행
            // 규칙(위 0, 가운데 글자 높이/2, 아래 글자 높이)과 달라도 그 점을 그대로 쓰고,
            // 위쪽은 글꼴 어센트 아래, 가운데는 0.35em 아래(글꼴과 무관), 아래쪽은 글꼴
            // 디센트 위에 글자 기준선을 둔다. 개체가 섞인 줄은 위 기존 계약을 쓴다.
            let baseline = if !source_metrics_reflowed
                && text_center.is_none()
                && !runs_all_whitespace
                && max_fs > 0.0
                && line_tac_offsets_for_width.is_empty()
                && para.is_some_and(|p| {
                    !crate::renderer::composer::line_metrics_regenerated(p, line_idx)
                        && p.line_segs.get(line_idx).is_some_and(|source| {
                            source.line_height == comp_line.line_height
                                && source.baseline_distance == comp_line.baseline_distance
                        })
                }) {
                let point = hwpunit_to_px(comp_line.baseline_distance, self.dpi);
                match para_style.map_or(0, |style| style.vertical_alignment) {
                    1 => stored_top_aligned_text_ascent(comp_line, styles)
                        .map_or(baseline, |ascent| point + ascent),
                    2 => point + max_fs * (0.85 - 0.5),
                    3 => stored_bottom_aligned_text_descent(comp_line, styles)
                        .map_or(baseline, |descent| point - descent),
                    _ => baseline,
                }
            } else {
                baseline
            };
            let baseline = stored_top_text_shape_ascent.unwrap_or(baseline);
            // 한 줄짜리 표 셀의 TOP 기준점 0은 글자 기준선이 아니다(HWPX·HWP5 저장 줄 공통).
            // 장평과 저장 줄 상자는 보존하고 글자 기준선만 원본 어센트로 옮긴다.
            let baseline = if (self.profile.get().hwpx_stored_layout()
                || self.profile.get().hwp5_stored_pagination_layout())
                && !self.profile.get().session_edited()
                && !composed.is_caption
                && cell_ctx.as_ref().is_some_and(|cell| {
                    !cell.in_textbox
                        && cell
                            .path
                            .last()
                            .is_some_and(|entry| entry.text_direction == 0)
                })
                && para_style.is_some_and(|style| style.vertical_alignment == 1)
                && composed.lines.len() == 1
                && comp_line.baseline_distance == 0
                && para.is_some_and(|paragraph| {
                    paragraph.controls.is_empty()
                        && !crate::renderer::composer::line_metrics_regenerated(paragraph, line_idx)
                        && matches!(paragraph.line_segs.as_slice(), [line]
                            if line.baseline_distance == 0 && line.line_height > 0
                                && line.line_height == line.text_height)
                }) {
                stored_top_aligned_text_ascent(comp_line, styles).unwrap_or(baseline)
            } else {
                baseline
            };
            // [#8582] 워드 호환 문서의 글자 줄(개체 없음)은 기준선이 한 줄 높이의 3/4 이다.
            // 저장 줄은 저장 기준선을 쓰고, 100%보다 좁으면 줄 상자와 같은 비율로 준다
            // (한컴 2020 인쇄: 줄 1561·기준선 1211이 80%에서 986, 60%에서 742 HU).
            let word_text_line = line_tac_offsets_for_width.is_empty()
                && text_center.is_none()
                && empty_no_lineseg_metrics.is_none();
            let baseline = match (word_stored_line, word_line_size) {
                (Some(seg), _) if word_text_line => {
                    let height = f64::from(seg.line_height);
                    let narrow = (height + f64::from(seg.line_spacing.min(0))) / height;
                    hwpunit_to_px(seg.baseline_distance, self.dpi) * narrow
                }
                (None, Some(size)) if word_text_line => size * 0.75,
                _ => baseline,
            };
            // 기준선이 없는 옛 수식은 글줄 기준선 아래에 걸린다. 저장 줄 기준선은 수식 높이의
            // 비율(1350 × 0.85)이지만 한/글은 글자 어센트에 글을 둔다(문서 #639 64쪽: 칸 가운데
            // 271.1px, 줄 높이 18px, 글 기준선 273.6px = 줄 위끝 + 글자 크기 × 0.85).
            let baseline = if !runs_all_whitespace
                && max_fs > 0.0
                && para.is_some_and(|p| {
                    line_tac_offsets_for_width.iter().any(|&(_, _, control)| {
                        matches!(p.controls.get(control), Some(Control::Equation(equation))
                            if crate::renderer::equation::hangs_from_text_baseline(equation))
                    })
                }) {
                max_fs * 0.85
            } else {
                baseline
            };
            // 들여쓰기/내어쓰기: 문단 여백은 무조건 적용
            // - 보통(ind=0): 모든 줄 margin_left
            // - 들여쓰기(ind>0): 첫줄 margin_left+indent, 다음줄 margin_left
            // - 내어쓰기(ind<0): 첫줄 margin_left, 다음줄 margin_left+|indent|
            //
            // [Issue #6190] **저장 LINE_SEG 의 `TAG_INDENTATION`(bit 20)이 정답지다.**
            // 이 비트는 "이 줄에 들여쓰기가 적용됐다"는 한글의 줄별 기록이다. 비트가
            // 꺼진 줄에 우리가 들여쓰기를 얹으면 그 줄과, 그 문단이 호스트하는 표까지
            // 함께 밀린다(156458354 3쪽 `경 력 사 항` +68.1px, 마지막 표는 용지 밖 36px).
            //
            // 한글 통제 실험으로 확인했다 — 같은 문단의 `indent` 만 바꿔 한글로 PDF 를
            // 떠서 재면:
            //
            // | 문서 | ls[0].tag | indent 0→20445 스윕 | 한글 x |
            // |---|---|---|---|
            // | 156458354 pi=28 | `0x60000` (bit20 꺼짐) | 0 · 2000 · 6000 · 10000 · 20445 | **전부 345.60 (불변)** |
            // | 36313646 pi=2 | `0x160000` (bit20 켜짐) | 0 · 660 · 4000 · 10000 · 20445 | 352.77 → 420.89 (**정확히 indent/4 씩**) |
            //
            // 내어쓰기 문단이 `ls[0]=0x60000, ls[1..]=0x160000` 인 것도 같은 의미다 —
            // 내어쓰기는 둘째 줄부터 적용되고, 비트가 줄마다 그것을 기록한다.
            // 합성 사다리(`TAG_IMPLEMENTATION_PROPERTY`)는 이 증언이 없으므로 제외한다.
            //
            // 편집으로 줄 수가 달라진 문단은 저장 사다리가 더는 이 조판을 설명하지
            // 못한다 — 그때는 비트도 낡은 기록이다(#6204 계열). `composed.lines` 와
            // 저장 세그 수가 같을 때만 증언으로 쓴다.
            //
            // **본문 흐름 한정**이다 — 표 셀 안 문단은 한글이 들여쓰기를 적용한다
            // (오라클 7문서: 2777015 · 156548319 · 156658621 · 156428389 등 모두 셀 안
            // Center 문단이고 한글 x 가 `indent/2` 반영값과 0.0~0.4px 로 일치).
            let line_indent = if physical_frame_rows {
                // 프레임 채움이 실제 행의 첫 구간에 확정한 들여쓰기를 소비한다.
                // 합성 LineSeg도 같은 결과이며, 평탄화한 구간 번호로 재판정하지 않는다.
                para.and_then(|p| p.line_segs.get(line_idx))
                    .filter(|row| row.tag & LineSeg::TAG_INDENTATION != 0)
                    .map_or(0.0, |_| indent.abs())
            } else {
                crate::renderer::equation_tac_flow::paragraph_line_indent_for_source(
                    indent,
                    line_idx,
                    para,
                    composed.lines.len(),
                    cell_ctx.is_none(),
                    col_area.width - margin_left - margin_right,
                    self.dpi,
                )
            };
            let styled_margin_left = margin_left + line_indent;

            // [Task #489] Picture/Shape Square wrap (어울림) 시 LINE_SEG.cs/sw 적용.
            // 한컴이 인코딩한 정답값을 그대로 사용 (휴리스틱 없음).
            // 표 Square wrap 케이스는 caller 가 col_area 를 이미 wrap_area 로 좁혀
            // 호출하므로 segment_width ≈ col_area_w_hu → 조건 미발동 (회귀 차단).
            // 200 HU 임계값은 paragraph_layout 의 multi-col filter 와 동일 (페이지네이션 노이즈 제거).
            //
            // [Task #568] 인라인 TAC 표(treat_as_char=true) 가 있는 줄도 동일 처리.
            // HWP 는 인라인 TAC 표가 있는 줄의 segment_width 를 표 폭 + 잔여로 좁게
            // 인코딩한다 (wrap=TopAndBottom 영향). col_area.width 로 잡으면
            // Justify slack 이 과대 산출되어 선두 공백이 80 px/space 로 부풀어 표를
            // 우측으로 민다 (exam_science.hwp pi=61 12번 응답: +175 px 편위).
            let line_has_inline_tac_table = !tac_offsets_px.is_empty()
                && para
                    .map(|p| {
                        line_tac_offsets.iter().any(|(_, _, ci)| {
                            matches!(p.controls.get(*ci),
                            Some(Control::Table(t)) if t.common.treat_as_char)
                        })
                    })
                    .unwrap_or(false);

            // [Task #568] 임계값에 column_start 포함 — 실제 가용 line 폭은 (sw + cs).
            // 단락 들여쓰기를 LINE_SEG.column_start 로 인코딩한 paragraph 의
            // 정상 라인은 (sw + cs) ≈ col_w_hu 이므로 새 분기 미진입.
            // Picture/Shape Square wrap 은 cs=0 이라 기존 동작과 동일.
            let line_avail_hu = comp_line
                .segment_width
                .saturating_add(comp_line.column_start);
            // [Task #901] cs > 0 + sw < col_w 인 경우도 effective_col_x 적용.
            // pic2.hwp paragraph 0 의 ls[1] (cs=39123 sw=3397, avail=col_w) 같은
            // wrap zone 우측 영역 case 의 X 위치 정합 — paragraph 0 의 한글 char
            // ("우/리/나/라") 가 그림 사이/우측 좁은 영역에 그려져야 함.
            // 기존 조건 `avail < col_w - 200` 만으로는 avail == col_w 인 wrap zone
            // 라인이 분기 미진입 → col_area.x 좌측에 잘못 그려짐.
            let cs_significant = comp_line.column_start > 0
                && comp_line.segment_width > 0
                && comp_line.segment_width < col_area_w_hu;
            // [Task #1440] anchor 매칭이 없는 후속 body 문단이라도 LINE_SEG 자체가
            // 단 폭보다 확연히 좁은 wrap zone 을 보존하면 그 저장 폭을 따른다.
            // 정상 들여쓰기 계열은 cs+sw ~= col_w 이므로 제외한다.
            //
            // LineSeg cs/sw 만으로 wrap zone 을 판정하면 paragraph border 박스의 내부
            // inset도 그림 어울림으로 오인된다(#547 passage box, #1440 6쪽 지문 박스).
            // anchor 메타데이터가 없는 fallback 보정은 같은 문단 안에서 실제로 좁은 줄과
            // 넓은 줄이 섞인 precomputed picture-wrap 흐름에만 제한한다.
            let para_has_mixed_segment_widths = para
                .map(|p| {
                    let mut min_sw = i32::MAX;
                    let mut max_sw = 0;
                    for seg in p.line_segs.iter().filter(|seg| seg.segment_width > 0) {
                        min_sw = min_sw.min(seg.segment_width);
                        max_sw = max_sw.max(seg.segment_width);
                    }
                    min_sw != i32::MAX && max_sw.saturating_sub(min_sw) > 1000
                })
                .unwrap_or(false);
            let precomputed_body_wrap_line = cell_ctx.is_none()
                && para_has_mixed_segment_widths
                && comp_line.segment_width > 0
                && line_avail_hu < col_area_w_hu - 200
                && para
                    .and_then(|p| p.line_segs.get(line_idx))
                    .map(|seg| seg.is_in_wrap_zone(col_area_w_hu))
                    .unwrap_or(false);
            // [#5677] `column_start` 가 **문단 자신의 `margin_left`** 로 설명되면 그
            // 좁음의 출처는 외부 기하가 아니라 문단 여백이다. 그런 줄에 저장 기하를
            // 쓰면 `effective_col_x = col_area.x + cs` 로 여백을 한 번 먹고, 아래
            // `hwp5_stored_line_start_eligible` 이 `!uses_stored_segment_geometry` 를
            // 요구해 거짓이 되므로 `margin_left` 를 **또** 더한다.
            //
            // hwp3-sample 문단 53(빈 본문, `margin_left=18.56px`, 저장 `cs=1392HU`)이
            // 그 형상으로, 줄 좌단이 단 좌단 + **37.12px**(=2×18.56)에 놓였다.
            // `ParagraphBox::body_for_style` 의 원점 차단이 `head_type` 을 키로 잡아
            // `HeadType::None` 인 본문 문단은 빠져 있었는데, 그 주석이 스스로 적어
            // 두었듯 위험은 목록이 아니라 **비어 있음**에 있다.
            let own_margin_hu = crate::renderer::px_to_hwpunit(margin_left, self.dpi);
            let cs_is_own_margin = comp_line.column_start.abs_diff(own_margin_hu)
                <= EMPTY_LINE_OWN_MARGIN_TOLERANCE_HU as u32;
            let empty_stored_wrap_line = cell_ctx.is_none()
                && para
                    .map(|p| p.text.is_empty() && p.controls.is_empty())
                    .unwrap_or(false)
                && comp_line.column_start > 0
                && !cs_is_own_margin
                && comp_line.segment_width > 0
                && comp_line.segment_width < col_area_w_hu;
            // [#5818] 어울림(Square 계열) float 그림이 있는 **셀** 의 줄도 저장
            // cs/sw(한컴이 인코딩한 wrap 배제)를 존중한다. 종전 게이트는 전부
            // cell_ctx.is_none() 이라 셀 줄이 배제를 무시하고 셀 왼끝에서 시작해
            // 로고를 파고들었다(156599239 머리 표: 저장 cs=4037HU=53.8px, 한글
            // 실측 x=151.7 = 셀 콘텐츠 왼끝+cs ↔ rhwp 102.2). 신호는 같은 셀에
            // Square float 가 실재할 때만 켜져(#547 문단 테두리 inset 오인 차단),
            // cs>0 && sw<셀폭 인 줄에 한정한다.
            let cell_square_wrap_stored_line = cell_ctx.is_some()
                && self.cell_has_square_float.get()
                && comp_line.column_start > 0
                && comp_line.segment_width > 0
                && comp_line.segment_width < col_area_w_hu
                // 셀에 어울림 개체가 있어도 양 끝이 문단 여백과 같은 전폭 줄은
                // 배제 영역이 아니다. 저장 시작점과 여백을 두 번 더하지 않는다.
                && !para.is_some_and(|source| {
                    stored_wrap_frame::is_full_paragraph_row(
                        source,
                        line_idx,
                        comp_line.column_start,
                        comp_line.segment_width,
                        &crate::renderer::composer::ParagraphBox::content_for_style(
                            col_area.width,
                            para_style,
                            self.dpi,
                        ),
                    )
                });
            // [#6175] 문단 **전체**가 개체 옆에 들어가면 같은 문단 안에 넓은 줄이
            // 없어 `precomputed_body_wrap_line`(혼합 폭)이 발화하지 않는다. 그때는
            // 문서에 실재하는 같은 세로 band의 어울림 개체가 증거다 — 저장 행이 남긴
            // 결손 폭과 위치를 그 개체가 함께 설명하면 좁음의 출처는 외부 기하다.
            //
            // ⚠ "균일하게 좁다"만으로 켜면 문단 테두리 박스의 inset 을 어울림으로
            // 오인해 #547·#1440 핀이 깨진다(#6129 반증). 판별은 개체 폭과 세로 band 대조다 —
            // 셀의 #5818 계약("같은 셀에 Square float 실재")과 같은 원리의 본문 판.
            // 컴포저의 `stored_rows_require_external_geometry` 가 같은 증거로 저장
            // 행을 지켜 두므로, 두 층이 같은 판정을 공유한다.
            let body_square_wrap_stored_line = cell_ctx.is_none()
                && para.is_some_and(|paragraph| {
                    paragraph.line_segs.get(line_idx).is_some_and(|row| {
                        // 문단 전체가 개체 옆에 있든 아래로 이어지든 확정된 lane을 보존한다.
                        // 줄 구성과 같은 문단·어울림 개체의 폭 및 세로 구간 근거를 소비한다.
                        crate::renderer::float_placement::stored_row_lane_matches_float_carve(
                            row,
                            &paragraph.line_segs,
                            0..col_area_w_hu,
                            &self.body_float_carve_evidence.borrow(),
                            1200,
                        )
                    })
                });
            // 셀 안 TAC 줄의 저장 폭이 문단 오른쪽 여백만큼 좁으면 어울림 영역이
            // 아니라 이미 여백을 뺀 폭이다. 이를 다시 열 폭으로 쓰면 아래에서
            // 여백을 두 번 뺀다(issue_1285: 4px + 4px). 실제로 더 좁은 줄은 유지한다.
            let inline_tac_segment_is_paragraph_width = cell_ctx.is_some()
                && comp_line.column_start == 0
                && styled_margin_left == 0.0
                && margin_right > 0.0
                && comp_line
                    .segment_width
                    .abs_diff(px_to_hwpunit(col_area.width - margin_right, self.dpi))
                    <= 1;
            // NO_LS 문단의 comp_line cs/sw 는 저장 기하가 아니라 프레임 재래핑이
            // 방금 새긴 합성값이다 — cs 가 문단 자신의 margin_left 라서 저장 기하로
            // 읽으면 `col_x + cs` 로 여백을 한 번 먹고 아래 일반 여백 처리가 또
            // 더한다(#5677 과 같은 이중 적용, 2×18.3px). 저장 lineseg 가 있을 때만
            // 이 경로를 연다.
            let stored_geometry_source = para
                .map(|p| !crate::renderer::para_has_no_stored_line_segs(p))
                .unwrap_or(false);
            // [#8399] 어울림 밴드 소유자가 낸 줄(합성 줄이라도) 중 문단 상자보다 깎인 줄은 개체 바깥
            // 상자로 확정한 줄 기하다 — 그 줄의 cs/sw 가 줄 상자다. 버리면 글이 개체 밑에 깔린다.
            // 출처는 줄 모양이 아니라 표지로 가린다 — 미주·목록 상자의 합성 줄도 본문 상자보다 좁다.
            // 셀의 어울림 밴드도 같은 줄 상자를 발행한다. 합성 줄이라는 이유로
            // 셀 왼끝으로 되돌리면 이미 피한 개체 위에 글자가 다시 놓인다.
            let synthetic_band_carved_row = wrap_anchor.is_none()
                && para.is_some_and(|p| p.layout_float_band)
                && crate::renderer::composer::row_is_carved_from_box(
                    comp_line.column_start,
                    comp_line.segment_width,
                    &crate::renderer::composer::ParagraphBox::body_for_style(
                        col_area.width,
                        para_style,
                        self.dpi,
                    )
                    .effective(),
                );
            let stored_textbox_line = cell_ctx.as_ref().is_some_and(|ctx| ctx.in_textbox)
                && wrap_anchor.is_none()
                && !inline_tac_segment_is_paragraph_width
                // HWP3 원본 글상자의 파서는 실제 폭이 아닌 임시 열 폭을 만들 수 있다.
                // HWP5/HWPX의 저장 줄 폭은 글상자 내용 폭과 별도인 원본 기록이다.
                && (!self.profile.get().hwp3_native_layout()
                    || comp_line.segment_width <= col_area_w_hu)
                && stored_textbox_frame::owns_frame(para, composed, line_idx);
            // 문단 여백에서 단 오른끝까지인 저장 줄은 어울림으로 깎인 상자가 아니다.
            // 같은 문단에 Square 그림이 있어도 이 줄의 cs/sw가 문단 여백·전폭을
            // 정확히 설명하면 일반 문단 상자를 쓴다. 그림의 존재만으로 cs를 단 원점에
            // 더하면 문단 여백을 다시 적용해 본문·글머리표·탭이 함께 오른쪽으로 밀린다.
            // 실제 배제 lane은 아래의 세로 band/저장 조각 근거로 계속 보존한다.
            let stored_row_is_full_paragraph_frame = cell_ctx.is_none()
                && para.is_some_and(|source| {
                    stored_wrap_frame::is_full_paragraph_row(
                        source,
                        line_idx,
                        comp_line.column_start,
                        comp_line.segment_width,
                        &crate::renderer::composer::ParagraphBox::body_for_style(
                            col_area.width,
                            para_style,
                            self.dpi,
                        ),
                    )
                });
            let stored_row_is_own_margin_to_column_end = cell_ctx.is_none()
                && comp_line.column_start.abs_diff(own_margin_hu) <= 1
                && stored_line_reaches_column_end(
                    comp_line.column_start,
                    comp_line.segment_width,
                    col_area_w_hu,
                );
            let uses_minimum_cell_frame = stored_minimum_cell_width
                && stored_geometry_source
                && para.is_some_and(|source| {
                    source.line_segs.len() == composed.lines.len()
                        && source.line_segs.get(line_idx).is_some_and(|line| {
                            line.column_start == comp_line.column_start
                                && line.segment_width == comp_line.segment_width
                        })
                });
            let uses_stored_segment_geometry = physical_frame_rows
                || uses_minimum_cell_frame
                || stored_textbox_line
                || synthetic_band_carved_row
                || (stored_geometry_source
                    && ((has_picture_shape_square_wrap
                        && !stored_row_is_own_margin_to_column_end
                        && !stored_row_is_full_paragraph_frame)
                        || (line_has_inline_tac_table && !inline_tac_segment_is_paragraph_width)
                        || precomputed_body_wrap_line
                        || empty_stored_wrap_line
                        || body_square_wrap_stored_line
                        || cell_square_wrap_stored_line)
                    && comp_line.segment_width > 0
                    && (line_avail_hu < col_area_w_hu - 200 || cs_significant));
            let (effective_col_x, effective_col_w) = if uses_stored_segment_geometry {
                let cs_px = hwpunit_to_px(comp_line.column_start, self.dpi);
                let sw_px = hwpunit_to_px(comp_line.segment_width, self.dpi);
                (col_area.x + cs_px, sw_px)
            } else {
                (col_area.x, col_area.width)
            };
            let profile = self.profile.get();
            let hwp5_stored_line_start_eligible = cell_ctx.is_none()
                && self.is_body_flow_col_area(col_area)
                && matches!(alignment, Alignment::Justify | Alignment::Left)
                && wrap_anchor.is_none()
                && !uses_stored_segment_geometry
                && composed.numbering_text.is_none()
                && para.map(|p| p.controls.is_empty()).unwrap_or(false)
                // [#3837] rhwp 가 HWP5 원본에서 내보낸 HWPX 도 같은 계약이다 — 저장
                // LINE_SEG 가 그 HWP5 의 것이라 `column_start` 가 여전히 권위다. 이 조건이
                // 없으면 왕복만으로 들여쓴 줄이 왼쪽으로 밀린다(1370000-200800015: 저장
                // cs=22677 = 302.4px 가 무시돼 글리프 595개가 그만큼 이동).
                // 원본 HWPX 는 건드리지 않는다 — 그쪽 저장 계약은 별개 축이다.
                && uses_hwp5_stored_line_start_profile(profile);
            // 암호 HWP3의 Square-wrap Picture/Shape 저장 cs/sw는 문단 좌·우 inset까지
            // 포함한 완성 line box다. 여기서 ParaShape margin을 다시 더하거나 빼면
            // 그림과 글자 사이에 여백이 한 번 더 생기고 right edge도 불필요하게 줄어든다.
            // 일반 HWP3/HWP5의 저장 segment 계약은 다르므로 기존 여백 처리를 유지한다.
            let hwp3_password_stored_segment_line_box =
                uses_stored_segment_geometry && self.profile.get().hwp3_password_layout();
            // [#4690] 저장 cs/sw 조각이 문단 여백을 담지 못하면 여백을 적용하지 않는다.
            //
            // 이 경로의 `effective_col_x/w` 는 이미 저장 `cs`/`sw` 가 정한 줄 상자다. 그
            // 상자가 좁은데 `margin_left + line_indent + margin_right` 를 그대로 얹으면
            // 줄이 상자 오른쪽 밖에서 시작하고 폭이 음수가 된다 — 그 줄의 글자는 정상적으로
            // 그려질 수 없다(30098 p3 pi48 L1: x=721.2 폭 −1.6, 문서 전체 18줄. 저장
            // 사다리 값은 x=679.7 폭 38.4). 여백이 담기지 않는다는 것 자체가 그 조각을
            // 완성된 line box 로 읽어야 한다는 신호이므로, 암호 HWP3 경로와 같은 처리를
            // 한다.
            //
            // 이 가드는 **여백이 상자를 넘칠 때만** 발동한다. 여백이 들어가는 정상 어울림
            // 줄은 종전대로 둔다 — `line_indent` 를 이 경로에서 일괄로 빼면 wrap 텍스트가
            // 그림 영역으로 침범한다(#1230 `exam_science` pi=21). 저장 cs 가 내어쓰기를
            // 대체한다는 해석도 성립하지 않는다: 정답지 `pdf/exam_kor-2022.pdf`
            // (Hwp 2022 12.0.0.4426) p5 에서 첫/마지막 lineseg 의 cs 가 둘 다 1130 으로
            // 같은 문단인데도 한/글은 이어지는 줄을 `|indent|` 만큼 들여 그린다
            // (99.12pt ↔ 110.4pt = 132.16px ↔ 147.20px @96dpi). 즉 cs 는 그 줄의 확정
            // 시작점이 아니라 문단 왼쪽 여백이다.
            let stored_segment_line_box_cannot_hold_margins = uses_stored_segment_geometry
                && !hwp3_password_stored_segment_line_box
                && styled_margin_left + margin_right >= effective_col_w;
            // 저장 줄의 cs가 문단의 왼쪽 여백 자체이면 완성 줄 상자에 같은 여백을
            // 두 번 더하지 않는다. 셀의 cs/안쪽 여백 계약과는 구분한다 (#6706).
            // 같은 수치의 cs는 여백의 소유 증명이 아니다. 일반 본문·장식 도형의
            // 저장 좁은 줄에는 cs와 별도로 문단 여백이 적용될 수 있다.
            // 원본 UTF-16 TAC 배정이 인증한 줄 프레임 또는 실제 이 줄을 소유한
            // 인라인 표의 프레임에서만 문단 여백이 이미 소비됐다고 판단한다.
            let stored_inline_own_margin = uses_stored_segment_geometry
                && cell_ctx.is_none()
                && cs_is_own_margin
                && (stored_tac_assignment.is_some() || line_has_inline_tac_table);
            let stored_wrap_column_frame = uses_stored_segment_geometry
                && cell_ctx.is_none()
                && self.is_body_flow_col_area(col_area)
                && wrap_anchor.is_none()
                // 배제 개체는 앞 문단이 소유할 수도 있다. 현재 줄의 배제 증거와
                // 원본 전폭 줄의 좌표계 인증을 함께 쓰며 소유 문단을 추측하지 않는다.
                && (has_picture_shape_square_wrap
                    || precomputed_body_wrap_line
                    || body_square_wrap_stored_line)
                && para.is_some_and(|source| {
                    stored_wrap_frame::owns_column_row(
                        source,
                        comp_line.column_start,
                        comp_line.segment_width,
                        &crate::renderer::composer::ParagraphBox::body_for_style(
                            col_area.width,
                            para_style,
                            self.dpi,
                        ),
                    )
                });
            // 칸 안 어울림 그림 좌우로 갈라진 저장 줄은 왼쪽 줄이 문단 왼쪽 여백에서 시작한다.
            // 짝 줄의 시작이 여백과 같으면 두 줄의 시작 위치에는 이미 여백이 들어 있다.
            let cell_wrap_lane_holds_margin = cell_square_wrap_stored_line
                && own_margin_hu > 0
                && para.is_some_and(|source| {
                    let Some(row) = source.line_segs.get(line_idx) else {
                        return false;
                    };
                    let lanes = || {
                        source
                            .line_segs
                            .iter()
                            .filter(|line| line.vertical_pos == row.vertical_pos)
                    };
                    lanes().any(|line| line.column_start.abs_diff(own_margin_hu) <= 1)
                        && lanes().any(|line| line.column_start > own_margin_hu + 1)
                });
            let (effective_margin_left, effective_margin_right) = if physical_frame_rows {
                // 프레임 구간에는 문단 여백·배제가 이미 들어 있지만, 채움이
                // 별도로 차감한 들여쓰기는 글자 원점과 가용 폭에도 한 번 적용한다.
                (line_indent, 0.0)
            } else if stored_inline_own_margin
                || stored_textbox_line
                || stored_wrap_column_frame
                || cell_wrap_lane_holds_margin
            {
                // 유효한 저장 줄의 시작·폭은 완성된 프레임이다. 문단 여백을
                // 다시 적용하지 않고 별도 줄 들여쓰기만 소비한다.
                (line_indent, 0.0)
            } else if uses_minimum_cell_frame && self.profile.get().hwp3_native_layout() {
                // 최소 상자가 왼쪽 여백을 대신한다. 한컴 재저장본의 첫 줄
                // 들여쓰기 표식은 실제 칸 너비가 좁아도 유효하다.
                (if line_idx == 0 { indent.max(0.0) } else { 0.0 }, 0.0)
            } else if uses_minimum_cell_frame
                || hwp3_password_stored_segment_line_box
                || stored_segment_line_box_cannot_hold_margins
            {
                (0.0, 0.0)
            } else {
                (
                    authoritative_stored_line_start_px(
                        styled_margin_left,
                        para.and_then(|p| p.line_segs.get(line_idx)),
                        col_area_w_hu,
                        self.dpi,
                        hwp5_stored_line_start_eligible,
                    ),
                    margin_right,
                )
            };

            // [#5598] 내어쓰기가 줄 상자를 한 글자도 못 담을 만큼 먹으면 적용하지 않는다.
            //
            // 좁은 표 칸에서 문단 내어쓰기(|indent|)가 칸 안쪽 폭에 육박하면, 이어지는 줄의
            // 상자가 몇 px 로 무너져 글자가 칸 오른쪽 밖으로 밀려 나간다(2995759 `분류처우위원회
            // 심의ㆍ의결` 칸: 안쪽 폭 107.7px, indent −104.4px → 둘째 줄 상자 x=193.3 w=3.3,
            // `의결` 이 칸 밖). 한글은 같은 문단의 두 줄을 모두 칸 안쪽 폭으로 조판한다
            // (저장 LINE_SEG 두 줄 모두 cs=200 sw=8076).
            //
            // 첫 줄은 내어쓰기의 기준선이므로 건드리지 않고, 이어지는 줄에만 적용한다.
            // 본문의 명시적 첫 줄 들여쓰기는 용지 밖이어도 지정한 원점을 갖는다.
            // 셀 내어쓰기의 좁은 후속 줄을 복구하는 계약을 여기에 전파하면,
            // 재조판은 들여쓴 폭으로 줄을 나누고 paint만 들여쓰기를 취소한다.
            let effective_margin_left = if cell_ctx.is_some()
                && indent < 0.0
                && line_idx > 0
                && line_indent > 0.0
                && !physical_frame_rows
            {
                let min_line_w = max_fs.max(1.0);
                let avail = effective_col_w - effective_margin_left - effective_margin_right;
                if avail < min_line_w {
                    margin_left.min(effective_margin_left)
                } else {
                    effective_margin_left
                }
            } else {
                effective_margin_left
            };

            // 가운데 저장선을 가진 도형 줄은 글자의 기준선을 위에서 이미
            // 별도로 계산했다. 배치에서 개체 기준선에 다시 맞추지 않는다.
            let text_y = if has_tac_shape
                && !empty_tac_guide_has_explicit_shape_height
                && stored_shape_center.is_none()
                && !stored_top_text_shape_row
                && raw_lh > max_fs * 1.5
            {
                // 큰 개체의 저장 기준선과 텍스트 기준선은 같은 물리 위치다.
                // 높이 차로 하단을 맞추면 글꼴과 개체의 어센트 차이만큼 어긋난다.
                y + object_baseline - baseline
            } else {
                y
            };
            // Task #332 Stage 4b: clamp 제거. 단 하단을 초과하는 줄은 그대로 그린다
            // (시각 경계 약간 넘김 허용). 기존의 `text_y = col_bottom - line_height`
            // 클램프는 여러 overflow 줄을 같은 y 에 piling 해 글자 겹침을 만들었으나,
            // 클램프 없이 원래 y 에 그리면 piling 자체가 발생하지 않는다. 콘텐츠 손실
            // (stop drawing) 도 발생하지 않으며, drift 의 본질적 해결은 Stage 5 에서.
            let col_bottom = col_area.y + col_area.height;
            let is_body_flow_col_area = self.is_body_flow_col_area(col_area);
            let is_endnote_virtual_para = self.is_endnote_paragraph(para_index);
            // 마지막 run 끝에 실제 방출되는 TAC도 이 줄의 점유다. 정렬 폭과
            // 같은 방출 집합을 사용해야 탭 뒤 문단 끝 수식을 빈 줄로 오인해
            // 콘텐츠 하단과 다음 미주 앞 간격에서 누락하지 않는다.
            let blank_spacer_line = is_blank_spacer_line(
                para,
                is_endnote_virtual_para,
                runs_all_whitespace,
                &line_tac_offsets_for_width,
            );
            let equation_only_endnote_tail_line = is_body_flow_col_area
                && cell_ctx.is_none()
                && is_endnote_virtual_para
                && line_idx + 1 >= end
                && is_equation_only_tac_line(
                    para,
                    runs_all_whitespace,
                    &line_tac_offsets_for_width,
                );
            // [#3637] 셀 안 줄이 **쪽 본문 하단**을 넘는 경우.
            //
            // 기존 본문 전용 진단과 달리 셀의 실제 쪽 하단 초과를 집계한다.
            // 셀은 `col_area`가 셀 사각형이므로 본문 흐름 여부로 판정하지 않는다.
            //
            // 실측: 쪽 밖 글자가 있는 문서 91건 중 8건이 이 침묵 구간이었다
            // (총 2,910자, 최대 471.8px 초과). 텍스트 추출에는 남아 있어 텍스트 diff 로도
            // 안 잡히고, 진단마저 없어 관측 자체가 불가능했다.
            //
            // 기준선 두 가지가 함께 맞아야 오탐이 사라진다.
            //
            // 1. **쪽 하단** (본문 하단 아님). 본문 하단과 쪽 하단 사이는 아래 여백·꼬리말
            //    구간이라 거기 그려진 글자는 실제로 보인다. 본문 하단으로 재면 그 구간이
            //    통째로 오탐이 된다.
            // 2. 줄의 **윗변**(`text_y`). 아랫변으로 재면 마지막 줄 디센더가 경계를 스치는
            //    정상 상태까지 잡는다. 윗변이 이미 쪽 밖이면 그 줄은 **어느 부분도 그려지지
            //    않는다** — 배율·글꼴에 무관한 판정이다.
            //
            // MATCH 대조군 80건 실측: 아랫변 기준은 9건(11%) 오탐, 초과폭이 전부
            // 5.4~23.9px(줄 높이 이내)였다. 윗변으로 바꾸니 7건, 기준을 쪽 하단으로 옮겨야
            // 0 이 된다. 진짜 침묵 구간 8건은 146.0~512.0px 라 어느 기준에서도 남는다.
            if cell_ctx.is_some() && !blank_spacer_line {
                let page_h = self.current_page_height.get();
                if page_h > 0.0 && text_y > page_h + 0.5 {
                    // [#3668] stderr 진단과 같은 조건에서 집계 카운터도 올린다.
                    self.overflow_cell_lines
                        .set(self.overflow_cell_lines.get() + 1);
                    eprintln!(
                        "LAYOUT_OVERFLOW_CELL: section={} pi={} line={} y={:.1} \
                         page_bottom={:.1} overflow={:.1}px",
                        section_index,
                        para_index,
                        line_idx,
                        text_y,
                        page_h,
                        text_y - page_h,
                    );
                    if std::env::var("RHWP_DIAG_OVERFLOW_CELL").is_ok() {
                        eprintln!(
                            "DIAG_OVERFLOW_CELL_CTX: section={} pi={} line={} ctx={cell_ctx:?}",
                            section_index, para_index, line_idx,
                        );
                    }
                }
            }
            // [Task #604 R3] wrap_anchor 가 있으면 본 문단은 anchor 그림/표 옆 wrap text.
            // 각 라인의 LineSeg cs(column_start)/sw(segment_width)를 x 오프셋/너비로 적용.
            // typeset 의 wrap_around state machine 매칭 결과 (ColumnContent.wrap_anchors)
            // 가 layout 에 전달되어 본 분기가 동작.
            //
            // 저장 cs 는 그림 왼쪽 바깥 여백 + 폭 + 오른쪽 바깥 여백까지 포함한 글 시작이고
            // cs + sw 는 줄 끝이다(HWP5·HWPX 전수 실측, 한컴의 HWP3 변환본도 같다).
            // 그림 바깥 여백은 저장 줄에 이미 들어 있으므로 여기서 더하지 않는다.
            //
            // `LineSeg.sw`는 문단의 left/right margin을 포함한 source line box 폭이다.
            // 따라서 일반 stored-segment 경로와 마찬가지로 TextLine bbox의 usable width에서는
            // margin을 빼야 한다. wrap-anchor 경로가 `sw`를 그대로 override하면 hanging
            // indent가 image 쪽으로 한 번 더 돌출한다(HWP5 p127 그림 56 / p156 그림 64).
            let (line_cs_offset, line_avail_w_override) = if let Some(anchor) = wrap_anchor {
                let seg = para.and_then(|p| p.line_segs.get(line_idx));
                // NO_LS 문단은 줄별 저장 cs/sw 가 없으므로
                // 합성 anchor 의 존을 모든 줄에 적용한다.
                let (cs, sw, synthetic_zone) = match seg {
                    Some(s) => (s.column_start as i32, s.segment_width as i32, false),
                    None => {
                        // 줄 단위 배제 밴드: anchor 에 y 밴드가 실려 있으면 그
                        // 밴드와 교차하는 줄에만 감폭을 적용한다(출석부 형상 —
                        // 문단 첫 줄은 전폭, 개체 옆 줄만 회피).
                        let in_band = anchor.band_y_range.is_none_or(|(band_top, band_bottom)| {
                            // 눈금 오차(판정/렌더 장부 차)에 강하도록 줄 중심으로 판정.
                            let line_center = text_y - y_start + line_height * 0.5;
                            line_center > band_top - 2.0 && line_center < band_bottom + 2.0
                        });
                        if in_band {
                            (anchor.anchor_cs, anchor.anchor_sw, true)
                        } else {
                            (0, 0, false)
                        }
                    }
                };
                let cs_px = crate::renderer::hwpunit_to_px(cs, self.dpi);
                if synthetic_zone {
                    // 합성 배제 존: 한글의 문단 왼 여백은 **열 기준** 들여쓰기라,
                    // 개체 회피 지점이 이미 여백보다 오른쪽이면 여백은 소진된다.
                    // cs 와 margin 을 가산하면 아이콘 옆 제목이 여백만큼 한 번 더
                    // 벌어진다(재현: 아이콘 오른쪽 +3.8 이어야 할 제목이 +22.4).
                    // x 계산부(아래 bbox)가 margin 을 더하므로 여기서는 여백을
                    // 넘는 초과분만 offset 으로 남긴다.
                    let absorbed_cs = (cs_px - effective_margin_left).max(0.0);
                    // 텍스트 시작 = col + margin_l + absorbed_cs = col + max(margin_l, cs).
                    // 가용 폭은 배제 존 폭(sw)에서 시작이 cs 보다 오른쪽으로 밀린
                    // 양(max(0, margin_l - cs))과 오른 여백만 뺀다.
                    let sw_px = if sw > 0 {
                        Some(
                            (crate::renderer::hwpunit_to_px(sw.max(0), self.dpi)
                                - (effective_margin_left - cs_px).max(0.0)
                                - effective_margin_right)
                                .max(0.0),
                        )
                    } else {
                        None
                    };
                    (absorbed_cs, sw_px)
                } else if let Some((base_cs, base_end)) = anchor
                    .host_line_start
                    .map(|start| (start, cs + sw))
                    .or_else(|| para.and_then(stored_full_width_line_box))
                    .filter(|_| seg.is_some())
                {
                    // [#7548] 같은 문단의 전폭 저장 줄을 기준으로 이 줄이 얼마나 좁혀졌는지만
                    // 반영한다. 전폭 줄은 일반 경로(단 + 여백)와 같은 자리에 놓이므로, 좁혀진
                    // 줄은 그 자리에서 cs 차이만큼 들어가고 줄 끝 차이만큼 짧아진다.
                    // cs 에 여백을 다시 더하면 여백이 있는 문단에서 줄이 여백만큼 밀린다
                    // (21_언어 14쪽 pi=300: 전폭 cs=852=왼 여백, 좁힌 첫 줄 cs=3455 →
                    // +11.4px 오른쪽, 폭 −22.8px).
                    // 전폭 줄 상자는 단 + base_cs 에서 시작하고, 일반 경로는 그 줄을 단 +
                    // effective_margin_left 에 둔다. 좁힌 줄은 같은 상대 위치를 cs 만큼 옮긴
                    // 자리에서 시작해 저장 줄 상자 끝(cs + sw)에서 끝난다.
                    let _ = base_end;
                    let shift = crate::renderer::hwpunit_to_px(cs - base_cs, self.dpi);
                    let avail = crate::renderer::hwpunit_to_px((sw + base_cs).max(0), self.dpi)
                        - effective_margin_left;
                    (shift, Some(avail.max(0.0)))
                } else {
                    let sw_px = if sw > 0 {
                        Some(
                            (crate::renderer::hwpunit_to_px(sw.max(0), self.dpi)
                                - effective_margin_left
                                - effective_margin_right)
                                .max(0.0),
                        )
                    } else {
                        None
                    };
                    (cs_px, sw_px)
                }
            } else {
                (0.0, None)
            };

            first_line_box_top.get_or_insert(y);
            let line_id = tree.next_id();
            let mut line_node = RenderNode::new(
                line_id,
                RenderNodeType::TextLine({
                    let vpos = para
                        .and_then(|p| p.line_segs.get(line_idx))
                        .map(|ls| ls.vertical_pos)
                        .unwrap_or(0);
                    TextLineNode::with_para_vpos(
                        line_height,
                        baseline,
                        section_index,
                        para_index,
                        line_idx as u32,
                        vpos,
                    )
                }),
                BoundingBox::new(
                    // [Task #604 R3] wrap_anchor 가 있으면 line_cs_offset 사용 (col_area.x 기준),
                    // 아니면 Task #489 effective_col_x 사용. 두 경로 중복 적용 방지.
                    if wrap_anchor.is_some() {
                        col_area.x + effective_margin_left + line_cs_offset
                    } else {
                        effective_col_x + effective_margin_left
                    },
                    text_y,
                    line_avail_w_override.unwrap_or(
                        effective_col_w - effective_margin_left - effective_margin_right,
                    ),
                    line_height,
                ),
            );

            let inline_offset = if line_idx == start_line {
                first_line_x_offset + endnote_marker_x_advance
            } else {
                0.0
            };
            // 번호/글머리표 마커: 줄마다 마커 기하가 정한 양만큼 본문 시작을 옮기고
            // 가용폭을 줄인다 (행잉·자동 내어쓰기).
            let num_offset = if physical_frame_rows
                && para
                    .and_then(|p| p.line_segs.get(line_idx))
                    .is_some_and(|row| !row.is_first_segment())
            {
                0.0
            } else {
                marker_geometry.map_or(0.0, |g| g.line_px(line_idx))
            };
            let available_width = line_avail_w_override
                .map(|w| w - inline_offset - num_offset)
                .unwrap_or(
                    effective_col_w
                        - effective_margin_left
                        - effective_margin_right
                        - inline_offset
                        - num_offset,
                );
            // 번호·인라인 선행 요소는 줄 앞을 소비하지만 탭 정지는 단 기준이다.
            // 남은 폭과 같은 실제 줄 원점을 측정·방출에 함께 전달해야 오른쪽
            // 정지에서 마커 폭을 다시 빼거나 이미 지난 정지로 오인하지 않는다.
            let text_start_offset = line_node.bbox.x - col_area.x + inline_offset + num_offset;
            // 측정·가용폭·실제 원점은 이미 해소한 같은 들여쓰기를 한 번 소비한다.
            let equation_first_effective_margin_left =
                crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                    margin_left,
                    indent,
                    0,
                );
            let equation_continuation_effective_margin_left =
                crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                    margin_left,
                    indent,
                    1,
                );
            let equation_first_available_width = line_avail_w_override
                .map(|w| w - inline_offset - num_offset)
                .unwrap_or(
                    effective_col_w
                        - equation_first_effective_margin_left
                        - effective_margin_right
                        - inline_offset
                        - num_offset,
                );
            let equation_continuation_available_width = line_avail_w_override
                .map(|w| w - inline_offset - num_offset)
                .unwrap_or(
                    effective_col_w
                        - equation_continuation_effective_margin_left
                        - effective_margin_right
                        - inline_offset
                        - num_offset,
                );
            // 현재 줄로 이미 거른 제어문 목록에는 앞줄 정보가 없다. 여기서 다시
            // 수식 전용 문단을 채우면 매 줄을 첫 줄로 보고 내어쓰기와 소속을 잃는다.
            // 프레임/원시 슬롯 소유자는 일반 글줄이 확정한 원점과 폭을 그대로 쓴다.
            let equation_tac_line_flow = if stored_tac_assignment.is_some() {
                None
            } else {
                crate::renderer::equation_tac_flow::compute_equation_only_tac_line_flow(
                    para,
                    composed,
                    tac_offsets_px,
                    line_idx,
                    if cell_ctx.is_some() {
                        f64::INFINITY
                    } else {
                        equation_first_available_width
                    },
                    if cell_ctx.is_some() {
                        f64::INFINITY
                    } else {
                        equation_continuation_available_width
                    },
                )
            };
            let equation_tac_extra_rows = equation_tac_line_flow
                .as_ref()
                .map(|flow| flow.extra_rows)
                .unwrap_or(0);
            // [#6656] 문단 안 다음 줄까지의 전진은 저장 줄의 **글자 높이(th)** 다. 줄 상자
            // 높이(lh)는 그 줄이 품은 개체까지 덮지만, 한/글은 다음 줄을 th + ls 자리에
            // 놓고 개체가 아래 줄 공간을 침범하게 둔다. 코퍼스 전수(samples↔pdf 215문서,
            // lh≠th 인 문단 안 연속 줄): th+ls 45건 / lh+ls 1건.
            // 예) hwpctl_ParameterSetID_Item_v1.2 문단 0.7: ls[2] vpos=0 lh=1560 th=1000
            // ls=600 → ls[3] vpos=1600 (= th+ls). 한/글 3쪽 둘째 줄 89.3, rhwp 는 96.8.
            // 상자 높이(`line_height`)는 그대로 두고 전진만 줄인다.
            // 전진값은 추정하지 않고 **저장 사다리의 다음 줄 vpos 차**를 그대로 쓴다.
            // 세 가지를 함께 요구한다. ① 사다리를 다시 짜지 않은 문단일 것. ② 이 줄의 상자
            // 높이가 저장 `lh` 그대로일 것 — 재조판된 상자에 저장 전진을 섞으면 사다리도
            // 상자도 아닌 값이 된다. ③ 전진이 실제 글자(`max_fs`)를 담을 것 — HWP3 변환본
            // 처럼 낡은 값이면 다음 줄이 글자 위로 올라온다(hwp3-empty-cell 겹침 1건).
            let stored_line_advance = para.and_then(|p| {
                let seg = p.line_segs.get(line_idx)?;
                let next = p.line_segs.get(line_idx + 1)?;
                // [#6928] 줄 바닥은 **글자 높이**(`max_fs`)로 지켜 왔는데, 글자처럼 취급
                // 개체(그림·표)가 줄 높이를 정하는 줄에는 글리프가 없어 `max_fs` 가 0 이다.
                // 그래서 저장 사다리가 주는 작은 걸음이 무방비로 통과하고, 뒤 내용이 그
                // 개체 위로 포개진다 — 148769979 1쪽: 배너 그림 높이 107.1px 인 줄의
                // 저장 걸음이 2.7px 라 표·엠바고·로고가 전부 106px 위로 올라왔다.
                //
                // 그런 줄의 바닥은 개체가 정한 줄 높이 자체다. `step < line_height` 와 함께
                // 걸리므로 이 줄은 저장 걸음을 쓰지 않고 `line_height` 로 전진한다.
                // 개체의 저장 위치가 다음 줄 시작 뒤면 그 개체는 다음 줄의 것이다. 공백만 있는
                // 이 줄의 저장 높이가 개체를 덮어도 전진은 저장 걸음(글자 높이 + 간격)이다.
                let owned_by_next_line = |control_index: usize| {
                    p.line_segs.len() == composed.lines.len()
                        && next.text_start > seg.text_start
                        && p.control_utf16_positions()
                            .get(control_index)
                            .is_some_and(|position| *position >= next.text_start)
                };
                let line_has_as_char_object = composed.inline_controls.iter().any(|c| {
                    c.line_index == line_idx
                        && !owned_by_next_line(c.control_index)
                        && matches!(
                            c.control_type,
                            crate::renderer::composer::InlineControlType::Table
                                | crate::renderer::composer::InlineControlType::Shape
                        )
                });
                let flow_floor = if line_has_as_char_object {
                    max_fs.max(line_height)
                } else {
                    max_fs
                };
                crate::renderer::stored_line_flow_height(
                    seg,
                    next,
                    line_height,
                    line_spacing_px,
                    flow_floor,
                    self.dpi,
                    source_metrics_reflowed,
                )
            });
            let flow_step = stored_line_advance.unwrap_or(line_height);
            let line_flow_height =
                flow_step + equation_tac_extra_rows as f64 * (line_height + line_spacing_px);
            let mut render_line_flow_height =
                if cell_ctx.is_none() && self.is_endnote_paragraph(para_index) {
                    // 미주 lineSeg의 행 진행값이 실제 TextLine bbox보다 작으면 단일 줄 미주가
                    // 서로 겹친다. Pagination은 별도 압축 흐름을 쓰더라도 렌더 y 진행은
                    // 실제 그려진 줄 높이를 최소값으로 보존한다.
                    line_flow_height.max(max_fs).max(line_node.bbox.height)
                } else {
                    line_flow_height
                };
            let render_line_spacing_px =
                if cell_ctx.is_none() && self.is_endnote_paragraph(para_index) {
                    // 비가시 구분선/0mm 미주는 pagination과 render가 같은 압축 spacing을
                    // 써야 단 하단 클리핑이 생기지 않는다. 다만 과한 음수값은 글자 겹침을
                    // 만들 수 있으므로 실제 glyph 높이의 10% 범위로 제한한다.
                    if line_spacing_px < 0.0 {
                        line_spacing_px.max(-render_line_flow_height * 0.10)
                    } else {
                        line_spacing_px
                    }
                } else {
                    line_spacing_px
                };
            if let RenderNodeType::TextLine(text_line) = &mut line_node.node_type {
                text_line.source_flow = Some((comp_line.char_start, render_line_spacing_px));
                if equation_tac_extra_rows > 0 {
                    line_node.bbox.height = line_flow_height;
                    text_line.line_height = line_flow_height;
                }
            }

            // 텍스트 정렬을 위한 전체 줄 폭 계산 (자연 폭, 추가 간격 미포함)
            // treat_as_char 이미지 폭도 포함하여 정확한 폭 산출
            // [Task #604 Stage 2] wrap_anchor 가 있는 줄: line_cs_offset 을 est_x 기준점에
            // 포함 (line_x_offset 은 col_area.x 기준 상대좌표).
            let est_x_start = text_start_offset;
            let note_line = &note_slots.lines[line_idx];
            let line_width_est = self.estimate_line_run_widths(
                comp_line,
                composed,
                para,
                styles,
                &tab_stops,
                tab_width,
                auto_tab_right,
                &line_tac_offsets_for_width,
                text_start_offset,
                available_width,
                start_line,
                line_idx,
                est_x_start,
                &note_line.positions,
            );
            let est_x = line_width_est.est_x;
            let included_tac_width_in_est = line_width_est.included_tac_width;
            // 교차 run 탭으로 인한 역방향 이동이 있을 수 있으므로
            // est_x 차이로 정확한 점유 폭을 계산
            let mut total_text_width = (est_x - est_x_start).max(0.0);
            // TAC 이미지/Shape 폭이 est_x에 미포함된 경우 별도 추가
            // (이미지가 텍스트 끝 위치에 있으면 run 범위 필터에서 제외됨)
            //
            // [Task #1219] 줄-경계 정규 집합 line_tac_offsets 로 통일.
            // 기존 `pos <= line_end` 는 줄 끝 위치(다음 줄 선두) 수식을 포함하는
            // 동일 결함을 가졌다. line_tac_offsets 는 이미 줄-범위 집합이므로 폭만 합산.
            let total_tac_width_in_line: f64 =
                line_tac_offsets_for_width.iter().map(|(_, w, _)| w).sum();
            let missing_tac_width = (total_tac_width_in_line - included_tac_width_in_est).max(0.0);
            if missing_tac_width > 0.0 && total_text_width < total_tac_width_in_line {
                total_text_width += missing_tac_width;
            }
            // 빈 후속 lane은 같은 물리 행의 배제 영역을 표현할 뿐, 다음 글줄이 아니다.
            // 마지막 가시 segment를 일반 문단 마지막 줄처럼 정렬한다.
            // [#10325] 표 셀처럼 물리 행 경로가 아니어도 저장 줄과 조판 줄이 일대일이고
            // 뒤 줄이 모두 같은 vpos 의 빈 조각이면 같은 행이다(마포구 위촉장 서명 줄:
            // 줄 1 = 셀 안 「인」 상자 오른쪽 빈 조각, 한컴은 줄 0 을 늘리지 않는다).
            let is_last_line_of_para = end == composed.lines.len()
                && (line_idx == end - 1
                    || para.is_some_and(|p| {
                        // 저장 줄이 없거나 조판 줄보다 짧은 문단(편집 재조판 등)은 판정하지 않는다.
                        let (Some(line), Some(lanes)) = (
                            p.line_segs.get(line_idx),
                            p.line_segs.get(line_idx + 1..end),
                        ) else {
                            return false;
                        };
                        lanes
                            .iter()
                            .all(|s| s.tag & LineSeg::TAG_EMPTY_SEGMENT != 0)
                            && (physical_frame_rows
                                || (p.line_segs.len() == composed.lines.len()
                                    && lanes.iter().all(|s| s.vertical_pos == line.vertical_pos)))
                    }));

            // 정렬별 간격 분배 계산
            let has_forced_break = comp_line.has_line_break && !note_line.follows_break;
            // [#6864] 저장 줄 정보나 머리말/꼬리말 위치는 정렬 의미를 바꾸지
            // 않는다. 마지막 줄 분배가 필요한 원본은 파서가 Split으로 전달한다.
            // 다음 줄에서 각주 본문이 시작할 때 남은 첫 줄의 자동 번호는
            // 원본 한 슬롯이다. 표시한 여러 숫자 사이에는 배분할 경계가 없다.
            let lone_footnote_number = line_idx == 0
                && runs_all_whitespace
                && line_tac_offsets_for_width.is_empty()
                && note_line.positions.is_empty()
                && para.is_some_and(|paragraph| {
                    matches!(paragraph.controls.first(), Some(Control::AutoNumber(number))
                        if number.number_type == crate::model::control::AutoNumberType::Footnote)
                })
                && comp_line
                    .runs
                    .iter()
                    .filter(|run| {
                        run.display_text
                            .as_ref()
                            .is_some_and(|text| !text.trim().is_empty())
                    })
                    .count()
                    == 1;
            let needs_justify = !lone_footnote_number
                && needs_word_distribution(alignment, is_last_line_of_para, has_forced_break);
            if needs_justify {
                total_text_width += line_width_est.wrap_gap;
            }
            let needs_distribute = !lone_footnote_number && alignment == Alignment::Distribute;

            let has_tabs = comp_line.runs.iter().any(|r| r.text.contains('\t'));
            // [#9756] 이 줄의 탭이 모두 왼쪽 탭인지. 저장 탭 확장 정보가 없으면 기본 탭(왼쪽)이다.
            // 탭 확장 `ext[2]` 의 고바이트가 종류다(`inline_tab_type`).
            let line_tabs = (has_tabs && !composed.tab_extended.is_empty())
                .then(|| {
                    let start = stored_tab_index_before_line(composed, comp_line);
                    let count = comp_line
                        .runs
                        .iter()
                        .map(|run| run.text.matches('\t').count())
                        .sum::<usize>();
                    composed.tab_extended.get(start..start + count)
                })
                .flatten();
            let left_tabs_only = has_tabs
                && (composed.tab_extended.is_empty()
                    || line_tabs.is_some_and(|tabs| {
                        tabs.iter().all(|ext| {
                            matches!(super::text_measurement::inline_tab_type(ext), 0 | 1)
                        })
                    }));
            let renders_synthetic_wrap_trailing_space = !physical_frame_rows
                && !computed_body_rows
                && !is_last_line_of_para
                && para
                    .and_then(|p| p.line_segs.get(line_idx))
                    .is_some_and(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
                && comp_line
                    .runs
                    .iter()
                    .rev()
                    .find_map(|run| run.text.chars().next_back())
                    == Some(' ');
            // 자간은 **그려지는 글자**에 나눠 붙으므로 폭(`total_text_width`)과 같은
            // 텍스트로 센다. 머리말 필드처럼 모델 1자가 표시 N자면 모델로 세었을 때
            // 글자당 몫이 N배로 부풀어 글자가 흩어진다 (Task #3216).
            let total_char_count: usize = comp_line
                .runs
                .iter()
                .map(|r| {
                    effective_text_for_metrics(r)
                        .chars()
                        .filter(|c| *c != '\t')
                        .count()
                })
                .sum();
            // [Issue #6196] 저장 사다리가 이 셀 문단을 **한 줄**로, 그것도 **셀 안쪽 폭
            // 그대로** 적어 두었으면 "한글이 이 문장을 이 폭에 담았다"는 증언이다.
            // 우리 폰트 메트릭의 자연 폭이 그보다 넓다고 압축을 억제하면 문장 꼬리가
            // 칸 밖으로 나가 잘린다(156543798 4쪽 `우수 내용` 칸 9행 중 7행 소실 —
            // 자연 폭 290~331px vs 저장 줄폭 229.2px).
            let stored_single_line_fits_cell = cell_ctx.is_some()
                && composed.lines.len() == 1
                && para.is_some_and(|p| {
                    p.line_segs.len() == 1
                        && p.line_segs[0].tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                        && (hwpunit_to_px(p.line_segs[0].segment_width, self.dpi) - available_width)
                            .abs()
                            <= 2.0
                });
            // [#6389] 저장 사다리 증언의 다줄 일반화. 조합이 저장 줄 수를 그대로
            // 따랐고 모든 저장 줄폭이 셀 열폭 이내면, 한글이 이 내용을 이 폭에
            // 담았다는 증언이다 — 편람 p68 셀은 kopub/no-ttf 오라클 PDF 모두
            // 저장 줄과 문자 단위로 일치하는데, 내장 메트릭 진행폭이 실측(0.83em)
            // 보다 넓어(1.0em) 압축을 억제하면 `○` 문단 줄들이 셀 우측 테두리를
            // +72~85px 넘는다. 열폭보다 넓게 기록된 사다리(병합·재저장 안 된 낡은
            // 캐시)는 증언이 성립하지 않으므로 종전대로 억제(클리핑)한다.
            let stored_ladder_fits_frame = cell_ctx.is_some()
                && para.is_some_and(|p| {
                    !p.line_segs.is_empty()
                        && composed.lines.len() == p.line_segs.len()
                        && p.line_segs.iter().all(|seg| {
                            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                                && hwpunit_to_px(seg.segment_width, self.dpi)
                                    <= effective_col_w + 2.0
                        })
                });
            // 문단 「한 줄로 입력」은 줄을 나누지 않고 자간을 좁혀 한 줄에 담는다.
            // 한 줄로 조합된 이 문단의 넘침은 잘라낼 내용이 아니라 좁힐 대상이다.
            let line_wrap_squeeze = squeeze_reflowed_cell
                || composed.lines.len() == 1
                    && para_style.is_some_and(|style| style.line_wrap_squeeze);
            let suppress_cell_overflow_spacing = cell_ctx.is_some()
                && !line_wrap_squeeze
                && total_text_width > available_width * 1.15
                && !stored_single_line_fits_cell
                && !stored_ladder_fits_frame;
            // [#6303] 자동 축소는 저장 한 줄이 **안쪽 폭을 놓친** 칸에만 수렴한다.
            // 일반 셀·문단의 선형 slack/N 을 바꾸면 page-local hash 와 text-overlap 이
            // 흔들린다. 1.15 는 #6196 억제 임계와 같다.
            let converge_auto_shrink_cell =
                stored_single_line_fits_cell && total_text_width > available_width * 1.15;
            let is_hancom_company_pua_logo_line =
                is_hancom_company_pua_logo_line(comp_line, alignment);
            // 저장된 본문 글줄 뒤에 글자취급 표만 있는 마지막 줄이 오면,
            // 한컴 2020·2024 Print는 글줄의 원문 선두 공백에도 양쪽 정렬 여분을
            // 나눈다. 응시원서에서 숨은 선두 공백 28칸을 자연 폭으로 고정하면
            // 나머지 여분을 낱말 사이 두 칸이 모두 받아 제목 앞 단어가 밀린다.
            let justify_prefix_before_saved_table = needs_justify
                && cell_ctx.is_none()
                && profile.hwp5_stored_pagination_layout()
                && !profile.session_edited()
                && !source_metrics_reflowed
                && !has_tabs
                && line_indent == 0.0
                && line_tac_offsets_for_width.is_empty()
                && line_idx + 2 == composed.lines.len()
                && composed.lines[line_idx + 1]
                    .runs
                    .iter()
                    .all(|run| effective_text_for_metrics(run).trim().is_empty())
                && para.is_some_and(|paragraph| {
                    // inline_controls의 초기 줄 번호는 소유 증거가 아니다.
                    // 표 제어의 원본 UTF-16 위치와 다음 저장 줄 시작점을 맞춘다.
                    paragraph.line_segs.get(line_idx + 1).is_some_and(|next| {
                        paragraph
                            .controls
                            .iter()
                            .zip(paragraph.control_utf16_positions())
                            .any(|(control, position)| {
                                position == next.text_start
                                    && matches!(control, Control::Table(table) if table.common.treat_as_char)
                            })
                    })
                });

            // 생성한 soft-wrap 구분 공백과 개체/탭은 기존 소유·측정 계약을
            // 유지한다. 각주·미주 참조가 따로 배치되는 줄도 참조 폭을 포함한
            // 측정을 사용한다. 순수 비분배 정렬 줄은 가시 점유로 fit을 판정한다.
            let visible_line_measure = if (matches!(
                alignment,
                Alignment::Left | Alignment::Center | Alignment::Right
            ) || (alignment == Alignment::Justify && !needs_justify))
                && !has_tabs
                && line_tac_offsets_for_width.is_empty()
                && note_line.positions.is_empty()
            {
                let trim_ideographic_tail =
                    matches!(alignment, Alignment::Center | Alignment::Right)
                        && is_last_line_of_para
                        && cell_ctx.as_ref().is_some_and(|context| !context.in_textbox);
                VisibleTextLineMeasure::new(
                    comp_line,
                    styles,
                    trim_ideographic_tail,
                    line_width_est
                        .automatic_gaps
                        .iter()
                        .map(|(_, gap)| gap)
                        .sum(),
                )
            } else {
                None
            };
            // 누름틀 앞의 들여쓰기 공백과 누름틀 값 안의 공백은 소유 범위가 다르다.
            // 값이 공백으로 시작해도 그 공백까지 문단 접두 영역으로 제외하지 않는다.
            // 글자취급 개체와 같은 원문 scalar 경계로 배분 제외 구간을 끝낸다.
            // 들여쓰기 접두 영역은 본문 정렬의 늘림·압축 대상과 구분한다.
            // 저장 줄이 상자를 넘더라도 접두 원점을 줄이지 않고 뒤 본문의
            // 같은 분배 배열이 남은 압축을 소비한다.
            // 글줄 소유 개체/각주는 가시 문자열 바깥에도 있으므로 선행 공백의 끝을 제한한다.
            // [#10183] 자리차지 개체 앵커도 줄 요소다. 앵커 뒤 공백은 들여쓰기가 아니라
            // 본문 배분 공백이다(한/글 2020 Print, `justified_space_share_before_control`).
            let floating_anchors = floating_object_anchor_positions(
                para,
                comp_line.char_start..composed_line_char_end(composed, line_idx),
            );
            let first_owned_inline = line_tac_offsets_for_width
                .iter()
                .map(|(pos, _, _)| *pos)
                .chain(floating_anchors.iter().copied())
                .chain(composed.footnote_positions.iter().map(|(pos, _, _)| *pos))
                .chain(note_line.positions.iter().map(|(pos, _, _)| *pos))
                .chain(field_start_positions.iter().copied())
                .filter(|pos| *pos >= comp_line.char_start)
                .min();
            let mut first_inline_pos = if needs_justify
                && !is_hancom_company_pua_logo_line
                && !justify_prefix_before_saved_table
            {
                first_owned_inline
            } else {
                Some(comp_line.char_start)
            };
            let mut leading_space_plan = LeadingSpacePlan::new(comp_line, first_inline_pos)
                .with_inline_objects(&line_tac_offsets_for_width)
                .with_body_fields(para.map_or(&[], |p| p.layout_field_values.as_slice()));
            let trailing_space_limit = trailing_space_limit_after_last_inline_object(
                comp_line,
                line_tac_offsets_for_width
                    .iter()
                    .map(|(pos, _, _)| *pos)
                    .max(),
            );
            let soft_wrap_separator_width = if !is_last_line_of_para && !has_forced_break {
                trailing_space_width_after_last_inline_object(
                    comp_line,
                    line_tac_offsets_for_width
                        .iter()
                        .map(|(pos, _, _)| *pos)
                        .max(),
                    styles,
                    true,
                    estimate_text_width_exact,
                )
            } else {
                // 문단 끝·명시 개행의 작성 공백과 밑줄 친 공백은 유지한다.
                0.0
            };
            let mut dash_extra_by_run = None;
            let condense = styles
                .para_styles
                .get(composed.para_style_id as usize)
                .map_or(0, |style| style.condense_min_space);
            // 오래된 글상자 제목은 한컴 2020에서 공백을 줄여 다음 낱말을
            // 받아들인다. 글상자 밖 가운데 정렬은 기존 글리프 fit을 유지한다.
            let centered_legacy_textbox = alignment == Alignment::Center
                && cell_ctx.as_ref().is_some_and(|context| context.in_textbox)
                && !self.profile.get().session_edited()
                && self.profile.get().hwp5_stored_pagination_layout()
                && self
                    .profile
                    .get()
                    .stored_geometry_policy()
                    .stored_rows_before_hancom_2020
                && para.is_some_and(|para| para.line_segs.len() == 2)
                && !is_last_line_of_para;
            let compression = if condense > 0
                && (matches!(alignment, Alignment::Left | Alignment::Right)
                    || centered_legacy_textbox)
                && !needs_justify
                && !needs_distribute
                && !has_tabs
            {
                let candidate = LeadingSpacePlan::new(comp_line, first_owned_inline)
                    .with_inline_objects(&line_tac_offsets_for_width)
                    .with_body_fields(para.map_or(&[], |p| p.layout_field_values.as_slice()));
                let fit = if centered_legacy_textbox {
                    visible_line_measure
                        .as_ref()
                        .map_or(total_text_width - soft_wrap_separator_width, |measure| {
                            measure.advance_width(0.0)
                        })
                } else {
                    line_fit_width(
                        total_text_width,
                        soft_wrap_separator_width,
                        visible_line_measure.as_ref(),
                        &candidate,
                        styles,
                    )
                };
                let prepared = condense_spacing::CondensePlan::prepare(
                    &candidate,
                    styles,
                    condense,
                    fit,
                    available_width,
                    self.dpi,
                );
                if prepared.is_some() {
                    leading_space_plan = candidate;
                }
                prepared
            } else if alignment == Alignment::Justify
                && !needs_justify
                && !needs_distribute
                && line_tac_offsets_for_width.is_empty()
                && note_line.positions.is_empty()
                && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                && !profile.session_edited()
                && line_tabs
                    .and_then(|tabs| tabs.last())
                    .is_some_and(super::text_measurement::tab_ext_is_stored_right_leader)
            {
                condense_spacing::CondensePlan::after_right_tab(
                    &leading_space_plan,
                    total_text_width,
                    available_width,
                )
            } else {
                None
            };
            let terminal_tracking_for_fit = terminal_tracking_for_alignment(
                comp_line,
                styles,
                &line_tac_offsets_for_width,
                true,
            );
            let negative_justified_last_line = if alignment == Alignment::Justify
                && !needs_justify
                && !needs_distribute
                && !has_tabs
                && !is_hancom_company_pua_logo_line
            {
                let candidate = LeadingSpacePlan::new(comp_line, first_owned_inline)
                    .with_inline_objects(&line_tac_offsets_for_width)
                    .with_body_fields(para.map_or(&[], |p| p.layout_field_values.as_slice()));
                let terminal_tracking = if terminal_tracking_for_fit == 0.0 {
                    0.0
                } else {
                    terminal_tracking_for_distribution(comp_line, styles, trailing_space_limit)
                };
                let measured = justification_spacing::measure(
                    &candidate,
                    styles,
                    total_text_width,
                    available_width,
                    tab_width,
                    trailing_space_limit,
                    terminal_tracking,
                );
                if measured.slack < 0.0 {
                    leading_space_plan = candidate;
                    first_inline_pos = first_owned_inline;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            // 문단 마지막 줄은 양수 여백을 늘리지 않지만, 음수 여백의
            // 공백 한계·잔여 글자 사이 압축은 같은 Justify 계약을 따른다.
            // #8480 저장 줄 끝의 오른쪽 탭 뒤 내용이 다음 줄에서 시작하면
            // 탭의 남은 전진은 정렬 대상이 아니다. 앞 본문의 낱말 간격을 유지한다.
            // 줄 안에서 대상과 만나는 탭과 왼쪽 탭의 넘침 압축은 그대로 둔다.
            let ends_at_right_tab = line_tabs
                .and_then(|tabs| tabs.last())
                .is_some_and(|ext| super::text_measurement::inline_tab_type(ext) == 2)
                && comp_line
                    .runs
                    .iter()
                    .rev()
                    .map(effective_text_for_metrics)
                    .find(|text| !text.trim_end_matches([' ', '\u{2007}']).is_empty())
                    .is_some_and(TextRunNode::ends_with_alignment_tab);
            let needs_justify_spacing =
                (needs_justify && !ends_at_right_tab) || negative_justified_last_line;
            // 실제 배치할 run 분할이 확정된 뒤 같은 소유 배열을 만든다.
            let auto_left_tab_position = styles
                .para_styles
                .get(composed.para_style_id as usize)
                .filter(|style| style.auto_tab_left && style.indent < 0.0)
                .map(|style| style.margin_left - style.indent);
            let saved_left_tabs = (has_tabs
                && (needs_justify || auto_left_tab_position.is_some())
                && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                && !profile.session_edited())
            .then(|| {
                tab_frame::saved_left_tab_count(
                    para?,
                    composed,
                    comp_line,
                    line_idx,
                    stored_tab_index_before_line(composed, comp_line),
                    auto_left_tab_position.is_some(),
                )
            })
            .flatten();
            // 저장 왼쪽 탭이 있으면 정렬과 실제 배치 모두 그 전진폭을 사용한다.
            let auto_left_tab_position =
                auto_left_tab_position.filter(|_| saved_left_tabs.is_none());
            // 넘치는 줄은 탭 앞뒤를 함께 압축하는 기존 계약(#9756)을 유지한다.
            let tab_prefix_keeps_natural_width = has_tabs
                && needs_justify
                && needs_justify_spacing
                && justification_spacing::measure(
                    &leading_space_plan,
                    styles,
                    total_text_width,
                    available_width,
                    tab_width,
                    trailing_space_limit,
                    if terminal_tracking_for_fit == 0.0 {
                        0.0
                    } else {
                        terminal_tracking_for_distribution(comp_line, styles, trailing_space_limit)
                    },
                )
                .slack
                    > 0.0;
            let unjustified_leading_spaces = if let Some(tabs) = saved_left_tabs {
                fixed_tab_prefix_by_run(&leading_space_plan.line, tabs)
            } else if needs_justify_spacing && has_tabs && auto_left_tab_position.is_some() {
                fixed_tab_prefix_by_run(&leading_space_plan.line, 1)
            } else if tab_prefix_keeps_natural_width {
                // 탭 앞은 이미 탭 위치로 자리가 정해진 내용이다. 저장 줄이 없어도
                // 남는 폭은 마지막 탭 뒤 구간에만 나눈다.
                let tabs = comp_line
                    .runs
                    .iter()
                    .map(|run| effective_text_for_metrics(run).matches('\t').count())
                    .sum();
                fixed_tab_prefix_by_run(&leading_space_plan.line, tabs)
            } else if needs_justify_spacing
                && !is_hancom_company_pua_logo_line
                && !justify_prefix_before_saved_table
            {
                // Both measurement and emitted advances stop indentation at
                // the same visible owner, including a note marker outside
                // text runs. A following space belongs to body distribution.
                let first_inline_offset = first_inline_pos.map_or(usize::MAX, |position| {
                    position.saturating_sub(comp_line.char_start)
                });
                unjustified_leading_spaces_by_run(&leading_space_plan.line, first_inline_offset)
            } else {
                vec![0; leading_space_plan.line.runs.len()]
            };
            // #8123의 휴먼고딕 HWP3 원본은 한컴 2020이 현재 글꼴 전진으로
            // 저장 줄의 공백 배분을 다시 계산한다. 그 원본의 줄 나눔은 보존한다.
            let recompute_hwp3_human_gothic_spaces = styles.source_hwp3_native
                && comp_line.runs.iter().any(|run| {
                    styles
                        .char_styles
                        .get(run.char_style_id as usize)
                        .is_some_and(|style| {
                            style.font_family_for_lang(0).split(',').next() == Some("휴먼고딕")
                        })
                });
            let hwp3_saved_space = para
                .filter(|p| {
                    !recompute_hwp3_human_gothic_spaces
                        && needs_justify
                        && alignment == Alignment::Justify
                        && !p.stored_text_partition_is_dirty()
                        && !p.layout_object_projection
                        && p.layout_space_metrics.is_empty()
                            && !p.hwp3_saved_space_corrections.is_empty()
                        // 내부 낱말 공백이 없는 줄은 원본 공백 보정으로
                        // 글자 사이 배분까지 대체할 수 없다. 예를 들어 표의
                        // 한 단어가 다음 줄로 이어지면 글자 단위 정렬이 필요하다.
                        && {
                            let chars = leading_space_plan.spacing_chars();
                            let text: String = chars.iter().map(|(ch, _)| *ch).collect();
                            text.trim_matches(' ').contains(' ')
                        }
                })
                .and_then(|p| {
                    p.line_segs
                        .get(line_idx)
                        .zip(p.hwp3_saved_space_corrections.get(line_idx))
                })
                .filter(|(line, (start, _))| {
                    line.text_start == *start
                        && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                })
                .map(|(_, (_, correction))| hwpunit_to_px(i32::from(*correction) * 4, self.dpi));
            // 실제 탭 정지와 선행 공백까지 배치한 뒤 같은 문자 경계를 paint와 커서에 전달한다.
            let fit_cell_text = squeeze_reflowed_cell
                && total_text_width > available_width
                && line_tac_offsets_for_width.is_empty()
                && note_line.positions.is_empty();
            let reserve_bullet_wrap_separator = matches!(
                &col_node.node_type,
                RenderNodeType::TableCell(cell) if cell.row_span > 1
            ) && line_idx == 0
                && soft_wrap_separator_width > 0.0
                && !source_metrics_reflowed
                && profile.hwp5_stored_pagination_layout()
                && !profile.session_edited()
                && profile
                    .stored_geometry_policy()
                    .stored_rows_before_hancom_2020
                && para_style_is_bullet(styles, composed.para_style_id as usize)
                && para.is_some_and(|paragraph| {
                    !paragraph.stored_text_partition_is_dirty()
                        && paragraph.controls.is_empty()
                        && matches!(paragraph.line_segs.as_slice(), [first, next]
                            if first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
                });
            let (mut extra_word_sp, extra_char_sp, extra_dash_sp) =
                if compression.is_some() || fit_cell_text {
                    (0.0, 0.0, 0.0)
                } else if is_hancom_company_pua_logo_line {
                    // 이 줄의 trailing space는 뒤의 treat-as-char logo 그림 앞 공백이다.
                    // 회사명 자체에는 자간을 추가하지 않고 이 공백 하나가 남는 폭을 전부
                    // 흡수하게 해야 Hancom PDF의 좌측 회사명·우측 logo 배치가 유지된다.
                    ((available_width - total_text_width).max(0.0), 0.0, 0.0)
                } else if runs_all_whitespace
                    && !is_last_line_of_para
                    && !has_forced_break
                    && line_tac_offsets_for_width.is_empty()
                    && !needs_justify
                    && !needs_distribute
                {
                    // Soft wrapping can consume a row of separator spaces beyond
                    // the frame. Keep their decoration advances instead of fitting
                    // them like glyphs. Paragraph-end/forced-break spaces remain
                    // authored content and retain the normal line-fit contract.
                    (0.0, 0.0, 0.0)
                } else {
                    compute_line_extra_spacing_with_dash_plan(
                        comp_line,
                        leading_space_plan.leading_spaces,
                        line_tac_offsets_for_width
                            .iter()
                            .filter(|(_, width, _)| *width > 0.0)
                            .count()
                            + floating_anchors.len(),
                        trailing_space_limit,
                        &leading_space_plan,
                        soft_wrap_separator_width,
                        reserve_bullet_wrap_separator,
                        terminal_tracking_for_fit,
                        &unjustified_leading_spaces,
                        styles,
                        visible_line_measure.as_ref(),
                        alignment,
                        cell_ctx.is_some(),
                        needs_justify_spacing,
                        false,
                        needs_distribute,
                        has_tabs,
                        left_tabs_only,
                        renders_synthetic_wrap_trailing_space,
                        suppress_cell_overflow_spacing,
                        converge_auto_shrink_cell,
                        total_char_count,
                        total_text_width,
                        available_width,
                        tab_width,
                        condense,
                        &mut dash_extra_by_run,
                        note_line.trailing_slots,
                    )
                };
            if compression.is_none() && !is_hancom_company_pua_logo_line {
                if let Some(correction) = hwp3_saved_space {
                    // 저장 보정은 당시 글꼴 메트릭으로 계산한 값이다. 현재 줄 구성의
                    // 수용 예산을 원본 1 hunit의 양자화 범위보다 초과하면 낡은
                    // 보정을 사용하지 않고 같은 공통 측정 계획의 값을 유지한다.
                    // 허용된 저장 보정은 낱말 간격만 대체하며 대시 복원과 글자
                    // 배분은 공통 계획을 그대로 소비한다.
                    let source_quantum = hwpunit_to_px(4, self.dpi);
                    if correction <= extra_word_sp + source_quantum {
                        extra_word_sp = correction;
                    }
                }
            }

            let line_plain_text: String = comp_line.runs.iter().map(|r| r.text.as_str()).collect();
            let is_answer_sheet_number_label =
                cell_ctx.is_some() && line_plain_text.trim() == "수험번호";
            // 본문 수식-only 분배 정렬의 기존 흐름 계약을 유지한다.
            // 명시적인 가운데 정렬은 텍스트 유무와 관계없이 같은 점유 폭을 쓴다.
            let non_cell_tac_only_line = cell_ctx.is_none()
                && !line_tac_offsets_for_width.is_empty()
                && line_plain_text.trim().is_empty()
                && line_tac_offsets_for_width.iter().any(|(_, _, ci)| {
                    is_treat_as_char_equation_control(para.and_then(|p| p.controls.get(*ci)))
                });

            // 셀 overflow/underflow 분기로 자간 보정된 경우 정렬 기준 폭은 실제 렌더 폭이어야 함.
            // 특히 #1285 답안지 `수험번호` 라벨은 음수 자간으로 압축된 텍스트를 자연 폭 기준으로
            // 정렬하면 압축 후 남은 폭만큼 왼쪽에 붙는다. 일반 셀은 기존 단순 보정 경로를 유지한다.
            let effective_text_width = if let Some(compression) = &compression {
                total_text_width - compression.saving_px
            } else if is_answer_sheet_number_label
                && extra_char_sp.abs() > 0.001
                && cell_ctx.is_some()
                && !needs_justify
                && !needs_distribute
                && total_char_count > 1
                && !has_tabs
            {
                comp_line
                    .runs
                    .iter()
                    .map(|r| {
                        let mut ts = r.text_style(styles);
                        ts.default_tab_width = tab_width;
                        ts.tab_stops = tab_stops.clone();
                        ts.auto_tab_right = auto_tab_right;
                        ts.available_width = available_width;
                        ts.text_start_offset = text_start_offset;
                        ts.inline_tabs = composed.tab_extended.clone();
                        ts.extra_char_spacing = extra_char_sp;
                        if let Some(overlap) = &r.char_overlap {
                            crate::renderer::char_overlap::advance(&r.text, overlap, &ts)
                        } else {
                            estimate_text_width(effective_text_for_metrics(r), &ts)
                        }
                    })
                    .sum()
            } else if extra_char_sp > 0.0
                && cell_ctx.is_some()
                && !needs_justify
                && !needs_distribute
                && total_char_count > 1
            {
                total_text_width + extra_char_sp * total_char_count as f64
            } else {
                total_text_width
            };

            // [Task #1285] 답안지 머리말의 `수험번호` 라벨은
            // 파일상 ParaShape가 Center로 들어오더라도 한컴 출력에서는 셀 오른쪽에
            // 붙어 보인다. 기존 중앙 정렬 셀을 흔들지 않도록 해당 라벨에만 적용한다.
            let center_packed_cell_label_as_right = is_answer_sheet_number_label
                && alignment == Alignment::Center
                && !has_tabs
                && line_node.bbox.width <= 110.0
                && effective_text_width >= line_node.bbox.width * 0.75;

            let num_x_offset = num_offset;
            // [Task #604 R3] wrap_anchor 가 있으면 col_area.x + line_cs_offset 기준,
            // 아니면 effective_col_x (Task #489) 기준.
            let x_base = if wrap_anchor.is_some() {
                col_area.x + effective_margin_left + line_cs_offset
            } else {
                effective_col_x + effective_margin_left
            };
            // 한글은 셀 밖 오른쪽/가운데 정렬 폭에서 말미 공백을 제외한다
            // (needs_justify 의 후행 공백 제외와 동일 규칙). 포함하면
            // [그림+말미공백72] 꼬리말이 공백 폭(447px)만큼 왼쪽으로 이탈 —
            // 식약처 보도자료 OPEN 로고 실측(한글 x=607.3). Center 는 30213
            // 의결서 위원 서명 줄 실측(말미 공백 8칸 포함 줄만 한글 대비 43px
            // 좌측 이탈, 한글 PDF x=229.56pt 는 공백 제외 중심). 반례 셋으로
            // 한정한다: ① 셀 내부는 한글이 말미 공백을 포함해 정렬(issue_1285
            // 수험번호 TAC 우단 = 셀 inner 우단 오라클 앵커) — cell_ctx 부재.
            // ② 저장 분할의 중간 줄은 저장 정렬 폭을 유지한다. 재조판으로
            // 새로 나눈 줄은 wrapping 끝의 비가시 공백을 정렬 폭에서 제외한다.
            // 변경 이력 투영 뒤 재조판한 #5169 표제의 독립 Print가 이 계약을
            // 보이며, 저장 줄에도 적용하면 #3837 사진 안내 줄이 인장과 겹친다.
            // ③ TAC 개체 앞·사이 공백은 말미가 아니다. 마지막 개체 위치에서
            // 공백 범위를 자르므로 개체 뒤의 말미 공백만 제외한다. ④ 전부 공백인
            // 줄(밑줄 친 서명란)과 밑줄 스타일 말미 공백은 보이는 콘텐츠라
            // 유지(issue_157 직선 골든 — 제외하면 우측 클립까지 이탈).
            // [#7081] `cell_ctx.is_none()` 을 뺀다 — 칸 예외의 근거였던 `issue_1285` 는
            // **TAC 개체가 우단을 잡는 줄**이다. 마지막 개체 위치 뒤만 공백을 제외하므로
            // 개체 앞 공백과 개체 폭은 보존된다. 순수 텍스트 줄에서도
            // 한/글도 칸 안에서 말미 공백을 빼고 정렬한다(3079571 취소신청서 1쪽,
            // '신청하는' + 공백 5칸 — 한/글 대비 -15.02px = 5 × 6.008 ÷ 2).
            let center_excludes_trailing_ws = center_alignment_excludes_trailing_space(
                alignment,
                comp_line,
                line_tac_offsets_for_width
                    .iter()
                    .map(|(position, _, _)| *position)
                    .max(),
                is_last_line_of_para,
                stored_geometry_source,
            );
            // [#5820] 글상자(drawText) 안 문단은 표 셀이 아니다 — 한글은 글상자
            // 안에서도 오른쪽 정렬의 말미 공백을 제외한다(156560092 글상자:
            // [로고A][로고B][공백5] RIGHT 문단 — 한글 로고 우변 여백 4.1px,
            // 포함 시 공백 폭 32.7px 만큼 좌측 이탈).
            //
            // [#7081] 칸 예외를 **형상**으로 좁힌다. `issue_1285` 의 근거는 "셀 내부"가
            // 아니라 **TAC 개체가 우단을 잡는 줄**이다(수험번호 TAC 우단 = 셀 inner 우단).
            // 순수 텍스트 줄에서는 한/글도 칸 안에서 말미 공백을 빼고 정렬한다.
            //
            //   3030681 이의신청서 1쪽  '신청인(대표자)' + 공백 15칸, 칸 안 RIGHT
            //     한/글 가시 텍스트 끝 404.8 · rhwp 307.1 + 공백 97.5 = 404.6
            //     -> 글자가 통째로 97.56px(= 6.504 × 15) 좌측 이탈. 같은 쪽 219자의
            //        세로 편차는 0.09px 로, 어긋난 것은 이 한 줄의 가로뿐이다.
            //   3079571 취소신청서 1쪽  '신청하는' + 공백 5칸, 칸 안 CENTER
            //     -15.02px = 5 × 6.008 ÷ 2 — 가운데 정렬이라 절반만 밀린다.
            //
            // Right의 칸 내부 개체 줄 제외는 기존 검증 범위대로 유지한다.
            // Center는 마지막 개체 위치 뒤의 공백만 제외하여 개체를 정렬 폭에 남긴다.
            let right_align_excludes_trailing_ws = alignment == Alignment::Right
                && (cell_ctx.as_ref().is_none_or(|c| c.in_textbox)
                    || line_tac_offsets_for_width.is_empty());
            let trailing_ws_width =
                if right_align_excludes_trailing_ws || center_excludes_trailing_ws {
                    trailing_space_width_after_last_inline_object(
                        comp_line,
                        line_tac_offsets_for_width
                            .iter()
                            .map(|(pos, _, _)| *pos)
                            .max(),
                        styles,
                        // ④ 밑줄 친 말미 공백은 보이는 콘텐츠 — Center 는 제외 대상에서
                        // 뺀다(Right 는 기존 검증 동작 유지).
                        center_excludes_trailing_ws,
                        estimate_text_width_exact,
                    )
                } else if alignment == Alignment::Right
                    && soft_wrap_separator_width > 0.0
                    && !self.profile.get().session_edited()
                    && self.profile.get().hwp5_stored_pagination_layout()
                    && para.is_some_and(|p| {
                        line_tac_offsets_for_width.iter().any(|(_, _, ci)| {
                            matches!(p.controls.get(*ci), Some(Control::Picture(pic)) if pic.common.treat_as_char)
                        })
                    })
                    && comp_line.runs.iter().any(|run| !run.text.trim().is_empty())
                {
                    soft_wrap_separator_width
                } else {
                    0.0
                };
            let terminal_tracking_width =
                if matches!(alignment, Alignment::Center | Alignment::Right)
                    && !center_packed_cell_label_as_right
                    && !has_tabs
                    && extra_char_sp == 0.0
                {
                    terminal_tracking_for_alignment(
                        comp_line,
                        styles,
                        &line_tac_offsets_for_width,
                        center_excludes_trailing_ws || right_align_excludes_trailing_ws,
                    )
                } else {
                    0.0
                };
            let x_start = match alignment {
                Alignment::Center => {
                    let align_offset = if center_packed_cell_label_as_right {
                        (available_width - effective_text_width).max(0.0)
                    } else {
                        (available_width
                            - visible_line_measure.as_ref().map_or(
                                effective_text_width - trailing_ws_width - terminal_tracking_width,
                                |measure| {
                                    if styles.word_compat_target && is_last_line_of_para {
                                        measure.centered_word_width(extra_char_sp)
                                    } else {
                                        measure.width(extra_char_sp)
                                    }
                                },
                            ))
                        .max(0.0)
                            / 2.0
                    };
                    x_base + inline_offset + num_x_offset + align_offset
                }
                Alignment::Distribute if !needs_distribute || total_char_count <= 1 => {
                    let align_offset = if non_cell_tac_only_line {
                        0.0
                    } else {
                        (available_width - effective_text_width).max(0.0) / 2.0
                    };
                    x_base + inline_offset + num_x_offset + align_offset
                }
                Alignment::Right => {
                    // 칸 안 `0　`·`-　`처럼 전각 공백으로 끝나는 줄도 한/글은 가시 글자의
                    // 끝을 오른쪽에 맞춘다. 그 밖의 줄은 종전 폭 계산을 그대로 쓴다.
                    let occupied_width = visible_line_measure
                        .as_ref()
                        .filter(|measure| measure.trimmed_ideographic_tail)
                        .map_or(
                            effective_text_width - trailing_ws_width - terminal_tracking_width,
                            |measure| measure.width(extra_char_sp),
                        );
                    x_base
                        + inline_offset
                        + num_x_offset
                        + (available_width - occupied_width).max(0.0)
                }
                _ => x_base + inline_offset + num_x_offset, // Left, Justify, Split, Distribute(분배중)
            };

            // TextRun 노드 생성
            // 선행 공백은 x좌표 오프셋으로 처리하여 SVG 뷰어의 폰트 메트릭과 무관하게 정렬
            let mut x = x_start;

            // 기본/왼쪽 탭은 자연 줄 안에서 해소한 간격을 유지한 채 정렬한다.
            // 단의 우단·가운데를 앵커로 쓰는 탭은 기존 단 기준 원점을 사용한다.
            let tab_geometry = tab_frame::geometry_inline_tabs(
                &composed.tab_extended,
                stored_tab_index_before_line(composed, comp_line),
                !self.profile.get().hwp3_external_realign(),
            );
            let tab_origin_shift = if has_tabs
                && tab_frame::tab_frame_translates_with_line(
                    alignment,
                    auto_tab_right,
                    &tab_stops,
                    &tab_geometry,
                ) {
                x_start - (x_base + inline_offset + num_x_offset)
            } else {
                0.0
            };

            // 개요 번호/글머리표: 첫 줄에서 별도 TextRunNode로 렌더링 (char_start: None)
            if line_idx == start_line && start_line == 0 {
                if let (Some((num_text, head)), Some(geometry)) = (
                    composed.numbering_text.as_ref(),
                    marker_geometry.filter(|g| g.marker_visible),
                ) {
                    let num_style = marker_char_style(
                        styles,
                        *head,
                        num_text,
                        marker_end_char_shape_id(para, comp_line.runs.first()),
                        para_style_is_bullet(styles, composed.para_style_id as usize),
                    )
                    .unwrap_or_else(|| {
                        numbering_marker_text_style(styles, para, comp_line.runs.first(), num_text)
                    });
                    // 본문과 인라인 표 문단은 동일한 마커 발행 계약을 사용한다.
                    let num_node = list_marker_paint::node(
                        tree,
                        styles,
                        bin_data_content,
                        list_marker_paint::MarkerPaint {
                            text: num_text,
                            style: num_style,
                            para_style_id: composed.para_style_id,
                            source: (section_index, para_index),
                            cell_context: cell_ctx.clone(),
                            x: x - endnote_marker_x_advance + geometry.marker_dx_px,
                            text_y,
                            line_height,
                            baseline,
                            picture_line_bottom: y + hwpunit_to_px(comp_line.line_height, self.dpi),
                        },
                    );
                    if let Some(num_node) = num_node {
                        line_node.children.push(num_node);
                    }
                }
            }

            // 참조 번호의 baseline과 원점도 본문이 실제 소비한 최종 줄 상자를 쓴다.
            if line_idx == 0 && start_line == 0 {
                super::note_reference::append(
                    tree,
                    &mut line_node,
                    &leading_note_markers,
                    (x - endnote_marker_x_advance, text_y),
                    (line_height, baseline),
                    (section_index, para_index),
                );
            }

            // char_offset→x 매핑 (필드 마커 위치 계산용)
            let mut char_x_map: Vec<(usize, f64)> = Vec::new();
            char_x_map.push((comp_line.char_start, x));

            // 조판부호 모드: 인라인 도형 마커 위치 수집
            let show_ctrl = self.show_control_codes.get();
            // 이 줄 글자 범위의 마커만 그린다. 줄 경계 자리는 다음 줄이 갖는다.
            let line_text_end = composed.lines.get(line_idx + 1).map(|next| next.char_start);
            let shape_markers: Vec<ShapeMarkerLabel> = collect_shape_marker_labels(show_ctrl, para)
                .into_iter()
                .filter(|marker| {
                    marker.text_position >= comp_line.char_start
                        && line_text_end.is_none_or(|end| marker.text_position < end)
                })
                .collect();

            // 각주 마커 위치 수집
            let fn_positions: &[(usize, u16, usize)] = &note_line.positions;
            let mut fn_marker_inserted = vec![false; fn_positions.len()];

            let mut pending_right_tab_render: Option<PendingTab> = None;
            let mut pending_right_leader_digit_render = false;
            let mut run_char_pos = comp_line.char_start;
            // 이미 삽입한 도형 마커 추적
            let mut shape_marker_inserted = vec![false; shape_markers.len()];
            // cross-run 탭 감지용 inline_tabs(composed.tab_extended) 커서 — Task #290
            let mut inline_tab_cursor_render = stored_tab_index_before_line(composed, comp_line);
            // 측정에 사용한 줄과 같은 run 분할로 선두 공백의 소유를 재생한다.
            let emit_line = if extra_word_sp == 0.0
                && extra_char_sp == 0.0
                && dash_extra_by_run.is_none()
                && compression.is_none()
                && !negative_justified_last_line
            {
                comp_line
            } else {
                leading_space_plan.line.as_ref()
            };
            let leading_spaces = LeadingSpaces::new(emit_line, first_inline_pos);
            let emit_state = self.emit_line_runs(
                tree,
                &mut line_node,
                col_node,
                emit_line,
                &line_width_est.automatic_gaps,
                composed,
                para,
                bin_data_content,
                styles,
                &unjustified_leading_spaces,
                &cell_ctx,
                &tab_stops,
                tac_offsets_px,
                &line_tac_offsets_for_width,
                &leading_spaces,
                &shape_markers,
                fn_positions,
                &mut fn_marker_inserted,
                &mut shape_marker_inserted,
                &mut char_x_map,
                para_topbottom_line_vpos_base,
                col_area,
                &mut kerning_layout_session,
                RunEmitVars {
                    stored_tac_assignment: stored_tac_assignment.is_some(),
                    trailing_space_limit,
                    natural_prefix_runs: leading_space_plan.natural_prefix_runs,
                    body_field_runs: &leading_space_plan.body_field_runs,
                    space_compressions: compression.as_ref().map(|plan| plan.runs.as_slice()),
                    baseline,
                    object_baseline,
                    centered_inline_table_baseline,
                    stored_equation_center,
                    raw_lh,
                    alignment,
                    auto_left_tab_position,
                    auto_tab_right,
                    available_width,
                    text_start_offset,
                    end,
                    extra_char_sp,
                    extra_dash_sp,
                    dash_extra_by_run: dash_extra_by_run.as_deref(),
                    extra_word_sp,
                    has_tabs,
                    tab_origin_shift,
                    horizontal_shaping_initial_lane,
                    is_last_line_of_para,
                    line_height,
                    line_idx,
                    line_spacing_px,
                    max_fs,
                    runs_all_whitespace,
                    start_line,
                    tab_width,
                    section_index,
                    para_index,
                },
                RunEmitState {
                    x,
                    y,
                    char_offset,
                    emitted_inline_slots,
                    run_char_pos,
                    inline_tab_cursor_render,
                    pending_right_tab_render,
                    pending_right_leader_digit_render,
                    current_line_reserved_tac_picture_height,
                },
            );
            x = emit_state.x;
            y = emit_state.y;
            char_offset = emit_state.char_offset;
            emitted_inline_slots = emit_state.emitted_inline_slots;
            run_char_pos = emit_state.run_char_pos;
            inline_tab_cursor_render = emit_state.inline_tab_cursor_render;
            pending_right_tab_render = emit_state.pending_right_tab_render;
            pending_right_leader_digit_render = emit_state.pending_right_leader_digit_render;
            current_line_reserved_tac_picture_height =
                emit_state.current_line_reserved_tac_picture_height;

            if comp_line.runs.is_empty() {
                // 번호만 소유한 저장 줄을 텍스트 없는 빈 줄로 버리지 않는다.
                // 폭 계산과 같은 주석·스타일·선두 제외를 써서 이 줄에 한 번 방출한다.
                let references = super::note_reference::empty_line(
                    para,
                    styles,
                    fn_positions,
                    (line_idx == 0 && start_line == 0).then_some(comp_line.char_start),
                );
                super::note_reference::append(
                    tree,
                    &mut line_node,
                    &references,
                    (x, text_y),
                    (line_height, baseline),
                    (section_index, para_index),
                );
                x += references
                    .iter()
                    .map(|reference| reference.width)
                    .sum::<f64>();
                char_offset += references.len();
                emitted_inline_slots += references.len();
            }

            if let Some(para) = para {
                for child in &mut line_node.children {
                    if let RenderNodeType::TextRun(run) = &mut child.node_type {
                        if run.style.emphasis_dot != 0 {
                            source_emphasis_graphemes
                                .get_or_init(|| {
                                    crate::renderer::emphasis::SourceGraphemes::new(para, styles)
                                })
                                .apply(run);
                        }
                    }
                }
            }

            if let Some(label_right) =
                viewtext_table_suffix_label_right(para, comp_line, x_start, self.dpi)
            {
                for child in &mut line_node.children {
                    if let RenderNodeType::TextRun(run) = &child.node_type {
                        if run.text.starts_with('(') && run.text.trim_end().ends_with(')') {
                            child.bbox.x = label_right - child.bbox.width;
                        }
                    }
                }
            }

            // 조판부호: 텍스트 뒤에 위치한 미삽입 도형 마커 추가
            for (smi, marker) in shape_markers.iter().enumerate() {
                if !shape_marker_inserted[smi] {
                    shape_marker_inserted[smi] = true;
                    let (mn, mw) = shape_marker_node(
                        tree,
                        &marker.label,
                        resolved_to_text_style(styles, 0, 0),
                        marker.position,
                        (x, text_y),
                        (line_height, baseline),
                        (composed.para_style_id, section_index, para_index),
                        &cell_ctx,
                    );
                    line_node.children.push(mn);
                    x += mw;
                }
            }

            x = self.place_unmatched_line_tac_pictures(
                tree,
                &mut line_node,
                comp_line,
                para,
                styles,
                bin_data_content,
                &line_tac_offsets,
                col_area,
                cell_ctx.as_ref(),
                &mut current_line_reserved_tac_picture_height,
                TacPictureLineVars {
                    run_char_pos,
                    x,
                    y,
                    object_baseline,
                    raw_lh,
                    section_index,
                    para_index,
                },
            );

            x = self.place_empty_line_tac_forms(
                tree,
                &mut line_node,
                comp_line,
                para,
                styles,
                &line_tac_offsets,
                cell_ctx.as_ref(),
                x,
                y,
                baseline,
                section_index,
                para_index,
            );

            let defer_empty_line_control_marker = comp_line.runs.is_empty()
                && !tac_offsets_px.is_empty()
                && equation_tac_line_flow.is_some();

            // runs가 비어있으면 빈 TextRun 생성 (빈 셀 편집용)
            if comp_line.runs.is_empty() {
                let empty_line_slots = self.layout_empty_runs_line(
                    tree,
                    col_node,
                    &mut line_node,
                    comp_line,
                    composed,
                    para,
                    bin_data_content,
                    styles,
                    &cell_ctx,
                    &line_tac_offsets,
                    col_area,
                    EmptyRunsLineVars {
                        alignment,
                        available_width,
                        content_start_x: x_base + inline_offset + num_x_offset,
                        x_start,
                        line_char_end: char_offset,
                        y,
                        baseline,
                        object_baseline,
                        raw_lh,
                        runs_all_whitespace,
                        max_fs,
                        line_spacing_px,
                        has_topbottom_vpos_base: para_topbottom_line_vpos_base.is_some(),
                        is_last_line_of_para,
                        defer_empty_line_control_marker,
                        line_flow_height,
                        section_index,
                        para_index,
                        line_idx,
                    },
                    &mut current_line_reserved_tac_picture_height,
                );
                char_offset += empty_line_slots;
                emitted_inline_slots += empty_line_slots;
            }

            if let Some(p) = para.filter(|_| !tac_offsets_px.is_empty()) {
                // 그림만 있는 줄은 글자 기준선이 0이 될 수 있으므로 배치에 쓴 개체 기준선을 쓴다.
                let baseline_y = if comp_line.runs.is_empty() {
                    y + object_baseline
                } else {
                    text_y + baseline
                };
                self.apply_line_object_underlines(
                    tree,
                    &mut line_node,
                    baseline_y,
                    p,
                    styles,
                    &picture_slots,
                );
            }

            // [Task #287] 빈 runs 줄의 TAC 수식 인라인 처리 — #2067 추출
            self.place_empty_line_inline_equations(
                tree,
                &mut line_node,
                comp_line,
                composed,
                para,
                styles,
                &cell_ctx,
                tac_offsets_px,
                &line_tac_offsets,
                &equation_tac_line_flow,
                EquationTacLineVars {
                    line_idx,
                    owned_control_row: stored_tac_assignment.is_some(),
                    line_end: end,
                    alignment,
                    available_width,
                    margin_left,
                    effective_margin_left,
                    indent,
                    effective_col_x,
                    y,
                    baseline,
                    mixed_object_center,
                    line_height,
                    line_spacing_px,
                    col_area_y: col_area.y,
                    col_bottom,
                    line_char_end: char_offset,
                    is_last_line_of_para,
                    defer_empty_line_control_marker,
                    equation_tac_extra_rows,
                    section_index,
                    para_index,
                },
            );

            // ClickHere 필드 처리: 안내문 + 조판부호 마커 — #1925 추출
            if let Some(p) = para {
                let original_height = line_node.bbox.height;
                x += self.layout_click_here_and_bookmark_markers(
                    tree,
                    &mut line_node,
                    p,
                    comp_line,
                    &char_x_map,
                    styles,
                    composed.para_style_id,
                    section_index,
                    para_index,
                    &cell_ctx,
                    char_offset - emitted_inline_slots,
                    composed
                        .lines
                        .get(line_idx + 1)
                        .is_some_and(|next| next.char_start == char_offset - emitted_inline_slots),
                    x,
                    text_y,
                    line_height,
                    baseline,
                );
                render_line_flow_height += (line_node.bbox.height - original_height).max(0.0);
            }

            // 강제 줄바꿈(\n)이 이 줄에서 제거되었으므로 char_offset에 1을 더하여
            // 다음 줄의 TextRun.char_start가 올바른 문서 좌표를 가리키도록 한다.
            if comp_line.has_line_break {
                char_offset += 1;
            }

            let following_text_xs: Vec<f64> = line_node
                .children
                .iter()
                .filter_map(|child| {
                    if let RenderNodeType::TextRun(tr) = &child.node_type {
                        if !tr.text.trim().is_empty() {
                            return Some(child.bbox.x);
                        }
                    }
                    None
                })
                .collect();
            for child in &mut line_node.children {
                if let RenderNodeType::TextRun(tr) = &mut child.node_type {
                    if tr.style.tab_leaders.is_empty() {
                        continue;
                    }
                    let space_gap = if tr.style.font_size > 0.0 {
                        tr.style.font_size * 0.25
                    } else {
                        3.0
                    };
                    for leader in &mut tr.style.tab_leaders {
                        let abs_start = child.bbox.x + leader.start_x;
                        if let Some(next_x) = following_text_xs
                            .iter()
                            .copied()
                            .filter(|x| *x > abs_start + 0.5)
                            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                        {
                            let new_end_x = (next_x - child.bbox.x - space_gap).max(leader.start_x);
                            if new_end_x < leader.end_x {
                                leader.end_x = new_end_x;
                            }
                        }
                    }
                }
            }

            // An unused lane is structural exclusion metadata for another
            // segment of this same physical row. It owns no text node; retain
            // the row's metrics/advance below. A wholly empty row still owns
            // its intentional line box.
            let unused_frame_lane = physical_frame_rows
                && para.is_some_and(|p| {
                    p.line_segs.get(line_idx).is_some_and(|seg| {
                        seg.tag & LineSeg::TAG_EMPTY_SEGMENT != 0
                            && p.line_segs.iter().any(|other| {
                                other.vertical_pos == seg.vertical_pos
                                    && other.tag & LineSeg::TAG_EMPTY_SEGMENT == 0
                            })
                    })
                });
            // 본문 fit에서 제외한 동일 모양의 말미 공백도 원문 장식을 소유한다.
            // 남은 줄 폭은 공백 전진이 소비하고 가시 글자의 원점은 유지한다.
            // 원고지에는 별도의 격자 전진 계약이 있으므로 그 경로에 섞지 않는다.
            if para.is_none_or(|p| p.layout_cell_grid.is_none())
                && visible_line_measure
                    .as_ref()
                    .is_some_and(|measure| measure.inherited_decoration_tail)
            {
                fit_inherited_decoration_tail(&mut line_node);
            }

            if fit_cell_text {
                fit_cell_text_advances(&mut line_node, x_start, available_width);
            }

            // 원고지 구역: 글자를 칸에 놓는다. 첫 줄은 들여쓰기만큼 칸을 비운다.
            if let Some(grid) = para.and_then(|p| p.layout_cell_grid) {
                let cell_px = crate::renderer::hwpunit_to_px(grid.cell, self.dpi);
                let first_cells = if line_idx == 0 && indent > 0.0 && cell_px > 0.0 {
                    (indent / cell_px - 1e-6).ceil().max(0.0) as usize
                } else {
                    0
                };
                // 줄 상자 x는 첫 줄 들여쓰기를 담고 있어 단 왼쪽과 문단 왼쪽 여백에서 센다.
                let origin = col_area.x + margin_left;
                crate::renderer::cell_grid::place_line_runs(
                    &mut line_node,
                    grid,
                    origin,
                    col_area.width - margin_left - margin_right,
                    first_cells,
                    self.dpi,
                    &mut || tree.next_id(),
                );
            }
            let fill_anchor = (line_node.id, line_node.bbox.y);
            if !unused_frame_lane {
                col_node.children.push(line_node);
            }
            // 줄간격 적용:
            //   - 셀 내 마지막 문단의 마지막 줄: trailing line_spacing 제외
            //     (셀 높이 모델은 trailing 미포함, 셀 내부와 정합)
            //   - 그 외 모든 줄(본문 단락의 마지막 줄 포함): trailing line_spacing 가산
            //     pagination/engine.rs 의 current_height 누적(para_height = sum(lh+ls))
            //     과 정합. (Task #452: 이전 #332 의 layout-only trailing 제외 →
            //     pagination 과 1 ls drift 발생 → 회복)
            let is_cell_last_line = is_last_cell_para && line_idx + 1 >= end;
            // [Task #901 Stage 5/6] wrap zone paragraph 의 empty-runs / whitespace-only
            // line 은 y advance 건너뜀.
            // pic2.hwp paragraph 0 case: 8 line_segs (4 visible "우/리/나/라" + 4 empty
            // phantom lines for wrap zone 의 다른 column). 추가로 첫 idx=0 은 cs=24470
            // (LEFT narrow wrap zone) 의 공백 한 글자만 가짐 — 한컴 viewer 가 wrap zone
            // 좌측 영역에 텍스트 미배치한 결과. has_picture_shape_square_wrap 게이트로
            // wrap zone 호스트 paragraph 만 영향.
            if !runs_all_whitespace
                && !text_before_picture_line
                && current_line_reserved_tac_picture_height.is_none()
            {
                current_line_reserved_tac_picture_height = para.and_then(|p| {
                    crate::renderer::line_owning_tac_object_height_px(p, raw_lh, self.dpi)
                });
                if current_line_reserved_tac_picture_height.is_none()
                    && has_treat_as_char_picture_or_shape(para)
                    && max_fs > 0.0
                    && raw_lh > max_fs * 2.0
                {
                    current_line_reserved_tac_picture_height = Some(raw_lh);
                }
            }
            let tac_picture_label_extra = tac_picture_label_extra_for_line(
                cell_ctx.as_ref(),
                runs_all_whitespace,
                raw_lh,
                current_line_reserved_tac_picture_height,
                max_fs,
                line_spacing_px,
            );
            // Square wrap host 의 빈 guide 줄은 advance 를 건너뛰지만, 같은 줄에
            // TAC 수식/개체가 있으면 실제 콘텐츠 줄이므로 높이를 보존한다.
            // The preceding visible fragment deferred its advance to this row's
            // last fragment. An empty right-hand fragment must still pay it.
            let completes_visible_stored_row = cell_ctx.is_some()
                && para.is_some_and(|p| {
                    crate::renderer::height_measurer::stored_seg_is_row_fragment(p, line_idx)
                        && (0..line_idx)
                            .rev()
                            .take_while(|&idx| {
                                p.line_segs
                                    .get(idx)
                                    .zip(p.line_segs.get(line_idx))
                                    .is_some_and(|(a, b)| a.vertical_pos == b.vertical_pos)
                            })
                            .any(|idx| {
                                composed.lines.get(idx).is_some_and(|line| {
                                    line.runs.iter().any(|run| !run.text.trim().is_empty())
                                })
                            })
                });
            let skip_advance_empty_wrap = has_picture_shape_square_wrap
                && !has_ole_shape_square_wrap
                && runs_all_whitespace
                && !completes_visible_stored_row
                && !line_has_tac_control(composed, line_idx)
                && !para.is_some_and(|p| {
                    composed.lines.len() == p.line_segs.len()
                        && crate::renderer::height_measurer::stored_empty_line_occupies_full_row(
                            p,
                            line_idx,
                            col_area.width,
                            self.dpi,
                        )
                });
            // 촘촘한 미주 수식 문단에는 다음 줄과 char_start가 같은 선행
            // 퇴화 LINE_SEG가 들어오는 경우가 있다. 해당 줄 자체에는 TAC가
            // 없으며, 한컴은 첫 수식 앞에 이 안내 줄 높이를 예약하지 않는다.
            let skip_advance_empty_tac_lead = cell_ctx.is_none()
                && !tac_offsets_px.is_empty()
                && line_is_leading_empty_equation_tac_guide(
                    para,
                    composed,
                    tac_offsets_px,
                    line_idx,
                );
            // [#6545] 저장 사다리가 이 줄에 **자기 vertical_pos** 를 줬다면 앞 줄이 예약한
            // TAC 개체 높이의 유령 사본이 아니다 — 파일이 두 줄로 적어 둔 실제 줄이다.
            // 높이만 같다고 건너뛰면 수식 줄이 흐름에 0 을 내고, 뒤 문단 전체가 그
            // 한 줄만큼 위로 올라붙는다 (3-09월_교육_통합_2022 23쪽: −13.5pt).
            let stored_line_has_own_vpos = endnote_line_vpos_base.is_some()
                && para
                    .and_then(|p| {
                        let prev = p.line_segs.get(line_idx.checked_sub(1)?)?;
                        let cur = p.line_segs.get(line_idx)?;
                        Some(cur.vertical_pos != prev.vertical_pos)
                    })
                    .unwrap_or(false);
            let skip_advance_empty_tac_picture = runs_all_whitespace
                && current_line_reserved_tac_picture_height.is_none()
                && !stored_line_has_own_vpos
                && prev_line_reserved_tac_picture_height
                    .map(|pic_h| (raw_lh - pic_h).abs() <= 4.0)
                    .unwrap_or(false);
            let skip_advance_empty_line = skip_advance_empty_wrap
                || skip_advance_empty_tac_picture
                || skip_advance_empty_tac_lead;
            // RHWP_DEBUG_PARA_TAC="95,96,97" — 대상 pi 를 콤마 목록으로 지정 (빈 값/all=전체).
            if std::env::var("RHWP_DEBUG_PARA_TAC").is_ok_and(|v| {
                v.is_empty()
                    || v == "all"
                    || v.split(',').any(|t| t.trim().parse() == Ok(para_index))
            }) {
                eprintln!(
                    "  TAC_ADV pi={} line_idx={} y={:.1} raw_lh={:.1} lh={:.1} ls={:.1} label_extra={:.1} whitespace={} cur_pic={:?} prev_pic={:?} skip_wrap={} skip_pic={} skip={}",
                    para_index,
                    line_idx,
                    y,
                    raw_lh,
                    line_height,
                    line_spacing_px,
                    tac_picture_label_extra,
                    runs_all_whitespace,
                    current_line_reserved_tac_picture_height,
                    prev_line_reserved_tac_picture_height,
                    skip_advance_empty_wrap,
                    skip_advance_empty_tac_picture,
                    skip_advance_empty_line,
                );
            }
            // [Task #1046 Stage 3 Class D] 본문 문단(셀 밖)의 콘텐츠 하단(=현재 줄 텍스트
            // 바닥, trailing 줄간격/spacing_after 제외) 기록. overflow 검출이 페이지 바닥
            // 후행 줄간격을 콘텐츠 초과로 오판하지 않도록 한다(페이지네이터의 마지막 줄
            // trailing_ls 허용 #359/#404 와 정합). 매 줄 갱신 → 마지막 렌더 줄 값이 남는다.
            if cell_ctx.is_none() && !skip_advance_empty_line {
                let content_bottom = if blank_spacer_line {
                    y
                } else {
                    y + render_line_flow_height
                };
                self.last_item_content_bottom.set(content_bottom);
                if equation_only_endnote_tail_line && content_bottom > col_bottom {
                    self.last_item_endnote_equation_tail_line_box.set(true);
                }
            }
            let next_is_row_fragment = para.is_some_and(|p| {
                crate::renderer::height_measurer::stored_seg_is_row_fragment(p, line_idx + 1)
            });
            // 미주 끝의 후행 간격은 저장 줄 원점 사용 여부와 무관하다.
            // 같은 미주의 다음 줄·문단이 소유할 때만 줄간격을 소비한다.
            let trailing_line_spacing = if cell_ctx.is_none()
                && self.endnote_para_source_for(para_index).is_some()
                && line_idx + 1 >= end
                && !self.endnote_para_has_same_endnote_successor(para_index)
            {
                0.0
            } else {
                render_line_spacing_px
            };
            // 보이는 문자가 없는 완전한 저장 제어 스트림에서 앞 guide 줄과
            // 실제 개체 소유 줄이 겹칠 수 있다. 조판이 예약한 같은 저장 전진을
            // 여기서도 소비해 다음 줄의 개체 원점이 한 줄 높이만큼 틀어지지 않게 한다.
            let stored_tac_overlap_advance = (cell_ctx.is_none()
                && line_tac_offsets.is_empty()
                && stored_tac_assignment.as_ref().is_some_and(|assignment| {
                    assignment.iter().any(|(_, owner)| *owner > line_idx)
                }))
            .then(|| {
                crate::renderer::stored_line_ladder::stored_overlap_advance_hu(
                    para?,
                    line_idx,
                    composed.lines.len(),
                    runs_all_whitespace,
                )
            })
            .flatten()
            .and_then(|advance| i32::try_from(advance).ok())
            .map(|advance| hwpunit_to_px(advance, self.dpi));
            if endnote_line_vpos_base.is_some() {
                // 미주 끝의 줄 점유는 다음 미주 앞 간격과 별개다. fit 재생도
                // 실제 paint가 소비한 마지막 줄 상자를 사용한다.
                last_line_box_bottom = Some(if skip_advance_empty_line {
                    y
                } else {
                    y + render_line_flow_height
                });
                let line_bottom = if skip_advance_empty_line {
                    y
                } else {
                    y + render_line_flow_height + trailing_line_spacing + tac_picture_label_extra
                };
                let next_y = endnote_line_vpos_y_end
                    .map(|prev| prev.max(line_bottom))
                    .unwrap_or(line_bottom);
                endnote_line_vpos_y_end = Some(next_y);
                if equation_tac_extra_rows > 0 || endnote_used_auto_wrap_y {
                    endnote_auto_wrap_y_end = Some(line_bottom);
                }
                y = next_y;
            } else if is_cell_last_line && cell_ctx.is_some() {
                // 셀 정렬의 점유 높이에서 마지막 줄간격을 빼더라도 문단 테두리는
                // 원래 줄 상자와 후행 간격을 둘러싼다. paint 영역을 흐름 전진에
                // 다시 가산하지 않는다 (한컴 저장 1056+632HU 문단 테두리).
                last_line_border_bottom =
                    Some(y + line_flow_height + render_line_spacing_px.max(0.0));
                last_line_box_bottom = Some(y + line_flow_height);
                y += line_flow_height;
            } else if let Some(advance) = stored_tac_overlap_advance {
                last_line_box_bottom = Some(y + advance);
                y += advance;
            } else if skip_advance_empty_line {
                // no advance
            } else if next_is_row_fragment {
                // [#6299] 다음 줄이 이 줄의 **가로 조각**(같은 vertical_pos, 다른
                // column_start)이면 같은 물리 줄이다 — 어울림 개체 좌·우로 쪼개진 짝을
                // 세로로 쌓으면 문단이 조각 수만큼 길어져 칸 밖으로 흘러내린다
                // (156518878 1쪽 머리글 칸: 101.3 / 122.6 / 143.9 / 165.3 으로 4단
                // 적층, 마지막 줄이 칸 바닥 164.5 를 넘었다). 측정 쪽 회계와 같은
                // 계약이라 두 경로가 갈리지 않는다.
                last_line_box_bottom = Some(y + render_line_flow_height);
            } else {
                last_line_box_bottom = Some(y + render_line_flow_height);
                y += render_line_flow_height + trailing_line_spacing + tac_picture_label_extra;
            }
            if !unused_frame_lane && !skip_advance_empty_line && !next_is_row_fragment {
                let bottom = if is_cell_last_line && cell_ctx.is_some() {
                    last_line_border_bottom.unwrap_or(y)
                } else {
                    y.max(last_line_box_bottom.unwrap_or(y))
                };
                if bottom > fill_anchor.1 {
                    paragraph_fill_bands.push(ParagraphFillBand {
                        line_index: Some(super::fill_background::paragraph_fill_line_index(
                            para, line_idx,
                        )),
                        anchor: Some(fill_anchor),
                        top: fill_anchor.1,
                        bottom,
                    });
                }
            }
            prev_line_reserved_tac_picture_height = current_line_reserved_tac_picture_height;
            last_line_consumed = !skip_advance_empty_line;
        }

        // 실제 흐름 전진에 사용한 줄 상자 결과를 지연 기준 소비자에 전달한다.
        // 셀 내부 줄은 본문 항목의 결과를 덮어쓰지 않는다.
        if cell_ctx.is_none() {
            if let Some(bottom) = last_line_box_bottom {
                self.last_item_flow_line_bottom.set(bottom);
            }
        }

        // ComposedLine이 없으면 빈 TextRun 생성 (편집용). `compose_paragraph()`는
        // 빈 문단에 줄을 만들지 않을 수 있는데, 종전 400HU 고정 advance는
        // pagination의 NO_LS 빈 문단 메트릭과 달라 다음 표/문단을 위로 끌어올렸다.
        // 이 경로도 원래 글자모양·줄간격을 사용해 두 경로를 일치시킨다 (#3820 p81–82).
        if composed.lines.is_empty() && start_line == 0 {
            let (default_height, default_spacing) = para
                .and_then(|p| {
                    empty_no_lineseg_paragraph_metrics(
                        p,
                        styles,
                        para_style,
                        self.profile.get().hwp3_layout(),
                        self.dpi,
                    )
                })
                .map(|(line_height, line_spacing, font_size)| {
                    // #7032: cell measurement omits trailing spacing on its
                    // last visible empty paragraph and uses the glyph em box.
                    // Preserve body/HWP3 fallback contracts.
                    if cell_ctx.is_some() && is_last_cell_para && !self.profile.get().hwp3_layout()
                    {
                        (font_size, 0.0)
                    } else {
                        (line_height, line_spacing)
                    }
                })
                .or_else(|| {
                    // [#7062] 저장 LINE_SEG 없이 TAC(글자처럼) 개체만 앵커한 문단은
                    // 빈 문단이 아니다. 400HU(5.3px) 고정 advance 는 개체 높이를 통째로
                    // 버려 뒤 내용이 개체 한가운데 겹쳐 그려진다(156060125 2쪽: 그림
                    // 548.1..948.1 안쪽 553.4 에서 뒤 표가 시작).
                    // typeset(`format_paragraph_for_flow`)·측정(`height_measurer`)이
                    // 이미 쓰는 #2287 합성을 **같은 헬퍼·같은 가용 폭**으로 불러
                    // 세 경로의 문단 전진값을 일치시킨다. 이 폴백은 줄 노드를 하나만
                    // 만드는 자리라 합성 줄들의 높이 합을 그 한 줄에 싣는다 —
                    // 전진 총량은 두 측정 경로와 같고, 개체 자체는 별도 노드로 그려진다.
                    //
                    // [#7079] 합성 줄의 leading 은 줄 **뒤**에 남는다 — 개체 잉크는
                    // 움직이지 않는다. 한컴 engine 2020 출력을 같은 96dpi 래스터로 겹쳐
                    // 재면 정본은 앞 본문줄→도해 잉크 84px · 도해→`※` 상자 360px 인데,
                    // leading 이 없으면 뒤 거리가 350px 로 짧고 leading 을 개체 위로
                    // 올리면 앞 거리가 96px 로 벌어진다. 뒤에 두면 86/360/366 으로
                    // 세 거리가 모두 맞는다.
                    let avail = {
                        let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                        let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                        (col_area.width - margin_l - margin_r).max(0.0)
                    };
                    para.and_then(|p| {
                        crate::renderer::tac_object_stack_line_metrics(
                            p,
                            self.dpi,
                            Some(avail),
                            styles,
                            para_style,
                        )
                    })
                    .map(|metrics| {
                        crate::renderer::tac_object_stack_paragraph_fallback_metrics(&metrics)
                    })
                })
                .unwrap_or((hwpunit_to_px(400, self.dpi), 0.0));
            first_line_box_top = Some(y);
            last_line_box_bottom = Some(y + default_height);
            last_line_consumed = true;
            let line_id = tree.next_id();
            let mut line_node = RenderNode::new(
                line_id,
                RenderNodeType::TextLine(TextLineNode::with_para(
                    default_height,
                    default_height * 0.8,
                    section_index,
                    para_index,
                )),
                BoundingBox::new(col_area.x, y, col_area.width, default_height),
            );

            // 빈 문단에도 TextRun 노드를 생성하여 캐럿 위치 제공
            let run_id = tree.next_id();
            let (text_style, char_shape_id) =
                paragraph_active_text_style(styles, para, char_offset);
            let run_node = RenderNode::new(
                run_id,
                RenderNodeType::TextRun(TextRunNode {
                    text: String::new(),
                    style: text_style,
                    char_shape_id,
                    para_shape_id: Some(composed.para_style_id),
                    section_index: Some(section_index),
                    para_index: Some(para_index),
                    char_start: Some(char_offset),
                    cell_context: cell_ctx.clone(),
                    is_para_end: true,
                    is_line_break_end: false,
                    rotation: 0.0,
                    is_vertical: false,
                    char_overlap: None,
                    border_fill_id: 0,
                    baseline: default_height * 0.85,
                    field_marker: FieldMarkerType::None,
                    layout_positions: None,
                    display_text: None,
                }),
                BoundingBox::new(col_area.x, y, col_area.width, default_height),
            );
            line_node.children.push(run_node);

            if let Some(p) = para.filter(|p| !p.field_ranges.is_empty()) {
                let empty_line = ComposedLine {
                    runs: Vec::new(),
                    line_height: px_to_hwpunit(default_height, self.dpi),
                    baseline_distance: px_to_hwpunit(default_height * 0.85, self.dpi),
                    segment_width: px_to_hwpunit(col_area.width, self.dpi),
                    column_start: 0,
                    line_spacing: px_to_hwpunit(default_spacing, self.dpi),
                    has_line_break: false,
                    char_start: 0,
                };
                self.layout_click_here_and_bookmark_markers(
                    tree,
                    &mut line_node,
                    p,
                    &empty_line,
                    &[(0, col_area.x)],
                    styles,
                    composed.para_style_id,
                    section_index,
                    para_index,
                    &cell_ctx,
                    0,
                    false,
                    col_area.x,
                    y,
                    default_height,
                    default_height * 0.85,
                );
            }
            let rendered_height = line_node.bbox.height;
            last_line_box_bottom = Some(y + rendered_height);
            col_node.children.push(line_node);
            if cell_ctx.is_none() {
                self.last_item_flow_line_bottom.set(y + rendered_height);
            }
            y += rendered_height + default_spacing;
        }

        // 문단 흐름과 테두리가 동일한 뒤 간격을 소비한다. 이어지는 조각에는
        // 문단의 마지막 간격을 붙이지 않는다.
        let applied_spacing_after = if let Some(spacing) = vertical_spacing {
            spacing.after
        } else if end == composed.lines.len() {
            spacing_after.max(0.0)
        } else {
            0.0
        };
        let paragraph_flow_bottom = y + applied_spacing_after;
        if para_border_fill_id > 0 && (cell_ctx.is_none() || self.collect_cell_para_borders.get()) {
            let border_box = super::paragraph_border::paragraph_border_box(
                para_style,
                col_area,
                y_start,
                first_line_box_top.unwrap_or(y_start),
                last_line_box_bottom.unwrap_or(y),
                // 채움 여부가 아니라 ignoreMargin이 실제 줄과 문단 흐름 범위를 정한다.
                last_line_border_bottom
                    .or(last_line_box_bottom)
                    .unwrap_or(y)
                    .max(if cell_ctx.is_none() {
                        paragraph_flow_bottom
                    } else {
                        y
                    }),
                self.border_box_override.get(),
            );
            if border_box.height > 0.0 && border_box.width > 0.0 {
                // 위아래 간격은 연결 그룹의 첫/마지막 조각에서만 확장한다.
                self.para_border_ranges.borrow_mut().push((
                    para_border_fill_id,
                    border_box.x,
                    border_box.y,
                    border_box.width,
                    border_box.y + border_box.height,
                    para_style.map_or(0.0, |s| s.border_spacing[2]),
                    para_style.map_or(0.0, |s| s.border_spacing[3]),
                    start_line > 0,
                    end < composed.lines.len(),
                    para_index,
                    paragraph_fill_bands,
                ));
            }
        }
        y = paragraph_flow_bottom;

        // 셀/캡션의 줄이나 단순히 배정된 항목을 본문 문단의 소비로 승격하지 않는다.
        // 빈 본문 줄도 유효한 점유를 가질 수 있으므로 글자 유무는 조건으로 쓰지 않는다.
        if cell_ctx.is_none()
            && self.is_body_flow_col_area(col_area)
            && first_line_box_top.is_some()
        {
            let mut consumed = self.paragraph_spacing_consumed.borrow_mut();
            let entry = consumed.entry((section_index, para_index)).or_default();
            entry.0 |= start_line == 0;
            entry.1 |= end == composed.lines.len();
            entry.2 |= last_line_consumed && end == composed.lines.len();
        }

        y
    }

    /// [#2003 추출] 줄의 run 방출 루프 — TextRun/글리프/탭/밑줄/인라인 개체 방출.
    /// 줄-간 캐리오버는 `RunEmitState` 값 왕복, 읽기 스칼라는 `RunEmitVars` —
    /// 진입 destructure 로 본문 무변경 이동을 보장한다.
    #[allow(clippy::too_many_arguments)]
    fn emit_line_runs(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        col_node: &mut RenderNode,
        comp_line: &crate::renderer::composer::ComposedLine,
        automatic_gaps: &[(usize, f64)],
        composed: &ComposedParagraph,
        para: Option<&Paragraph>,
        bin_data_content: Option<&[BinDataContent]>,
        styles: &ResolvedStyleSet,
        unjustified_leading_spaces: &[usize],
        cell_ctx: &Option<CellContext>,
        tab_stops: &[TabStop],
        tac_offsets_px: &[(usize, f64, usize)],
        line_tac_offsets: &[(usize, f64, usize)],
        leading_space_ownership: &LeadingSpaces,
        shape_markers: &[ShapeMarkerLabel],
        fn_positions: &[(usize, u16, usize)],
        fn_marker_inserted: &mut [bool],
        shape_marker_inserted: &mut [bool],
        char_x_map: &mut Vec<(usize, f64)>,
        para_topbottom_line_vpos_base: Option<(i32, f64)>,
        col_area: &LayoutRect,
        kerning_layout_session: &mut KerningLayoutSession<'_>,
        vars: RunEmitVars<'_>,
        st: RunEmitState,
    ) -> RunEmitState {
        let RunEmitVars {
            stored_tac_assignment,
            trailing_space_limit,
            natural_prefix_runs,
            body_field_runs,
            space_compressions,
            baseline,
            object_baseline,
            centered_inline_table_baseline,
            stored_equation_center,
            raw_lh,
            alignment,
            auto_left_tab_position,
            auto_tab_right,
            available_width,
            text_start_offset,
            end,
            extra_char_sp,
            extra_dash_sp,
            dash_extra_by_run,
            extra_word_sp,
            has_tabs,
            tab_origin_shift,
            horizontal_shaping_initial_lane,
            is_last_line_of_para,
            line_height,
            line_idx,
            line_spacing_px,
            max_fs,
            runs_all_whitespace,
            start_line,
            tab_width,
            section_index,
            para_index,
        } = vars;
        let RunEmitState {
            mut x,
            y,
            mut char_offset,
            mut emitted_inline_slots,
            mut run_char_pos,
            mut inline_tab_cursor_render,
            mut pending_right_tab_render,
            mut pending_right_leader_digit_render,
            mut current_line_reserved_tac_picture_height,
        } = st;
        // 글자·참조 번호·글자 배경은 최종 글줄 원점을 소비한다.
        // 상태의 y는 개체 배치와 문단 흐름의 원점이므로 그대로 돌려준다.
        let text_y = line_node.bbox.y;
        let mut borders =
            inline_char_border::EquationBorders::for_line(para, styles, line_tac_offsets);
        // [#7150] 정렬·방출이 사용하는 줄별 TAC 집합에서 표 앵커를 한 번 선택한다.
        // 저장 UTF-16 줄 경계에서는 이전 줄 끝 표와 다음 줄 첫 개체가 같은 가시
        // 문자 위치에 투영된다. composed.tac_controls를 문자 구간으로 다시 나누면
        // 다른 줄의 표가 소유자로 섞인다. caller가 복원한 저장 줄 배정과 마지막
        // run 끝 TAC를 포함한 공통 집합을 그대로 소비한다.
        let line_table_owner = para.and_then(|p| {
            super::stored_tac_frame::line_table_owner(
                line_tac_offsets
                    .iter()
                    .filter_map(|(_, _, ci)| match p.controls.get(*ci) {
                        Some(Control::Table(table)) if table.common.treat_as_char => {
                            Some(table.as_ref())
                        }
                        _ => None,
                    }),
                raw_lh,
                styles,
                self.dpi,
            )
        });
        let is_last_run_of_line = |idx: usize| idx == comp_line.runs.len() - 1;
        // [#5679] 줄-말미 공백에 배정된 배분 여분(extra_word_sp) 회수분.
        // 배분 몫은 **내부 공백 수**로 나눈다(위 needs_justify 분기의
        // rendered_space_slots) — 줄-말미 공백은 est 의 effective_used 에서도
        // 빠져 있다. 그런데 char_width_decision 은 모든 ' ' 에 여분을 붙이므로,
        // 말미 공백이 여분까지 얹어 그려져 run bbox 와 x 전진이 줄 상자를
        // 여분×말미공백수 만큼 넘는다(10857 p11: '외부 평가전문위원 ' 144.0 vs
        // 줄 122.1 — 가시 글리프는 정확히 줄 끝에서 끝나고 초과 전량이 부풀린
        // 말미 공백). 자동 줄바꿈의 소비 구분 공백도 같은 소유 계약을 따른다.
        let line_trailing_space_by_run: Vec<usize> = {
            let mut counts = vec![0usize; comp_line.runs.len()];
            if extra_word_sp != 0.0 {
                let mut budget = comp_line
                    .runs
                    .iter()
                    .flat_map(|r| effective_text_for_metrics(r).chars())
                    .collect::<Vec<char>>()
                    .iter()
                    .rev()
                    .take_while(|c| **c == ' ')
                    .count()
                    .min(trailing_space_limit);
                for (ri, r) in comp_line.runs.iter().enumerate().rev() {
                    if budget == 0 {
                        break;
                    }
                    let rt = effective_text_for_metrics(r);
                    let chars_total = rt.chars().count();
                    let tail_sp = rt.chars().rev().take_while(|c| *c == ' ').count();
                    let take = tail_sp.min(budget);
                    counts[ri] = take;
                    budget -= take;
                    if take < chars_total {
                        break;
                    }
                }
            }
            counts
        };
        // 앞선 줄의 겹침 개수만 한 번 건너뛰고 control 순서대로 소비한다.
        let prior_overlaps = composed.lines[..line_idx]
            .iter()
            .flat_map(|line| &line.runs)
            .filter(|run| run.inserted_control_text && run.char_overlap.is_some())
            .count();
        let mut emitted_tac_controls = std::collections::HashSet::new();
        let mut overlap_controls = para
            .into_iter()
            .flat_map(|p| p.controls.iter().enumerate())
            .filter(|(_, control)| matches!(control, Control::CharOverlap(_) | Control::Ruby(_)))
            .skip(prior_overlaps);
        let mut gaps = automatic_gaps.iter().copied().peekable();
        for (run_idx, run) in comp_line.runs.iter().enumerate() {
            if let Some((_, gap)) = gaps.next_if(|(pos, _)| *pos == run_char_pos) {
                x += gap;
            }
            // 같은 원문 자리의 주석/겹침 순서는 모델 control 순서로 판별한다.
            let overlap_control_index = if run.inserted_control_text && run.char_overlap.is_some() {
                overlap_controls.next().map(|(index, _)| index)
            } else {
                None
            };
            // 조판부호: 이 run 시작 위치 이전의 도형 마커를 먼저 삽입
            for (smi, marker) in shape_markers.iter().enumerate() {
                if !shape_marker_inserted[smi] && marker.text_position <= run_char_pos {
                    shape_marker_inserted[smi] = true;
                    let (mn, mw) = shape_marker_node(
                        tree,
                        &marker.label,
                        run.text_style(styles),
                        marker.position,
                        (x, text_y),
                        (line_height, baseline),
                        (composed.para_style_id, section_index, para_index),
                        cell_ctx,
                    );
                    line_node.children.push(mn);
                    x += mw;
                }
            }
            let mut text_style = run.text_style(styles);
            if text_style.underline == crate::model::style::UnderlineType::Top {
                text_style.top_underline_font_size = Some(max_fs);
            }
            text_style.default_tab_width = tab_width;
            text_style.tab_stops = tab_stops.to_vec();
            text_style.auto_tab_right = auto_tab_right;
            text_style.auto_left_tab_position = auto_left_tab_position;
            text_style.available_width = available_width;
            text_style.text_start_offset = text_start_offset;
            // 저장 탭의 순번은 런과 글자 모양 경계를 넘어 이어진다.
            text_style.inline_tabs = tab_frame::geometry_inline_tabs(
                &composed.tab_extended,
                inline_tab_cursor_render,
                !self.profile.get().hwp3_external_realign(),
            );
            let mut resolved_tab_block = false;
            if pending_right_leader_digit_render {
                if run.text.trim().is_empty() {
                    pending_right_leader_digit_render = true;
                } else {
                    if run.text.trim().chars().all(|ch| ch.is_ascii_digit()) {
                        if let Some(target) = super::leader_tab::right_aligned_target(
                            &text_style,
                            !composed.tab_extended.is_empty(),
                        ) {
                            let digit_w = super::leader_tab::block_width(
                                &text_style,
                                comp_line,
                                run_idx,
                                styles,
                            );
                            x = col_area.x + target - digit_w;
                            resolved_tab_block = true;
                        }
                    }
                    pending_right_leader_digit_render = false;
                }
            }
            // 교차 run 오른쪽/가운데 탭: 이전 run이 \t로 끝났고
            // 해당 탭이 오른쪽/가운데 탭이면 이 run을 역방향으로 이동
            if let Some(pending) = pending_right_tab_render.take() {
                // [Task #279] 공백만 있는 run 은 right/center tab 정렬 단위가 아니다.
                // 한컴 목차의 장제목 케이스: "Ⅰ. 사업개요\t" + " " + "3" 으로 run 분리되며,
                // " " run 에 right tab 을 적용하면 페이지번호 "3" 이 effective_pos 보다
                // 공백 폭만큼 우측으로 밀려 소제목 정렬과 어긋난다. 공백 only run 은 정렬을
                // 건너뛰고 pending 을 다음 의미있는 run 으로 carry-over.
                if run.text.trim().is_empty() {
                    // 자동 정렬 정지는 그대로 넘기고, 저장 전진의 다음 시작에는 공백 폭을 보존한다.
                    // leader 보정은 다음 내용 런에서 원래 탭 런을 찾아 같은 끝을 소비한다.
                    x = col_area.x + pending.blank_start(x - col_area.x);
                    pending_right_tab_render =
                        Some(pending.carry_over_blank(&run.text, &text_style));
                } else {
                    text_style.line_x_offset = x - col_area.x;
                    // 측정과 같은 탭 정지를 쓴다. 리더가 있어도 명시적 정지를
                    // 셀 우단으로 덮어쓰거나 문단 왼쪽 여백을 다시 더하지 않는다.
                    // [Issue #842 #4] 탭 다음 콘텐츠가 여러 composed run 으로 쪼개진 경우
                    // (스크립트·char-shape 경계, 예 "Ctrl+(회색)5") 전체 블록 폭 기준 정렬.
                    let next_w = right_tab_block_width(
                        &comp_line.runs,
                        run_idx,
                        styles,
                        tab_width,
                        &tab_stops,
                        auto_tab_right,
                        available_width,
                        if pending.is_right_alignment() {
                            para
                        } else {
                            None
                        },
                        comp_line.char_start,
                    );
                    x = col_area.x + pending.block_start(next_w);
                    resolved_tab_block = true;
                } // end else (non-blank run)
            }
            // 명시적 cross-run 탭과 숫자 리더 fallback이 확정한 같은 끝을 소비한다.
            if resolved_tab_block {
                // [#6800] **같은 재배치가 그 탭 런의 advance 도 정한다.**
                //
                // 오른쪽/가운데 탭의 전진량은 "탭 스톱까지"가 아니라 "뒤따르는
                // 블록이 스톱에 맞도록 필요한 만큼"이다. 그런데 런 폭은
                // `estimate_text_width` 가 낸 **탭 스톱까지** 값이 그대로 남아,
                // 그 런이 뒤 런을 통째로 덮은 것처럼 보였다
                // (1192000-202100017 1쪽: `"  - 	"` 런이 x=221.8 w=496.0 인데
                //  다음 런은 x=249.1 — 468.7px 가짜 겹침으로 계수된다).
                // 잉크는 안 겹치므로 출력은 불변이지만, `text_overlap_baseline`
                // 래칫이 그 가짜 겹침을 세어 **진짜 글자겹침을 가린다.**
                //
                // 아래 leader 보정과 **같은 `x`** 를 쓴다 — 재배치가 정한 값
                // 하나로 bbox·리더 기하가 함께 정해진다. 여기서만 하므로
                // ① 이 재배치를 유발한 **논리적 끝 탭**의 런에만 닿고
                // ② 탭 뒤에 가시문자가 있는 런은 애초에 `pending` 을 세우지
                //    않으므로 대상이 아니며
                // ③ 재배치가 없는 줄의 런은 전혀 건드리지 않는다.
                if let Some(tab_run_idx) = line_node.children.iter().rposition(|n| {
                    matches!(&n.node_type, RenderNodeType::TextRun(tr) if TextRunNode::ends_with_alignment_tab(tr.display_or_text()))
                }) {
                    let tab_run_x = line_node.children[tab_run_idx].bbox.x;
                    // 탭 런과 현재 런 사이에 이미 emit 된 런(공백 only carry-over)이
                    // 있으면 그 앞까지가 이 탭의 전진량이다.
                    let end_x = line_node.children[tab_run_idx + 1..]
                        .iter()
                        .filter(|n| matches!(n.node_type, RenderNodeType::TextRun(_)))
                        .map(|n| n.bbox.x)
                        .fold(x, f64::min);
                    let width = match &mut line_node.children[tab_run_idx].node_type {
                        RenderNodeType::TextRun(run) => {
                            run.resolve_trailing_tab_end(
                                (end_x - tab_run_x).max(0.0),
                                (x - tab_run_x).max(0.0),
                            )
                        }
                        _ => None,
                    };
                    if let Some(width) = width {
                        let old_width = line_node.children[tab_run_idx].bbox.width;
                        line_node.children[tab_run_idx].bbox.width = width;
                        // 이미 생성한 같은 런의 장식도 동일한 확정 끝을 사용한다.
                        // 장식은 TextRun보다 먼저 생성되므로 tab_run_idx 앞도 순회한다.
                        // 원 PR #6801의 c7dade57c 보정 취지를 유지한다.
                        // 다른 TextRun이나 크기가 다른 개체의 상자는 수정하지 않는다.
                        for node in &mut line_node.children {
                            if !matches!(node.node_type, RenderNodeType::TextRun(_))
                                && (node.bbox.x - tab_run_x).abs() <= 0.5
                                && (node.bbox.width - old_width).abs() <= 0.5
                            {
                                node.bbox.width = (tab_run_x + width - node.bbox.x).max(0.0);
                            }
                        }
                    }
                }
                // [Task #279] 직전 run 의 leader 끝 위치를 페이지번호 시작 x 직전까지 단축.
                // 한컴은 페이지번호 폭에 따라 리더 길이가 달라지도록 조판한다 (한 자리 vs
                // 두 자리 페이지번호의 leader 끝점이 다름). cross-run RIGHT 정렬 후
                // tab_leaders 가 있는 직전 TextRun 을 거슬러 찾아 마지막 항목 end_x 를 보정.
                // 공백 only run carry-over 케이스 대비 — 가장 마지막 TextRun 이 공백 run 이고
                // leader 가 없으면 그 이전 (\t 가진 leader-bearing) TextRun 을 찾음.
                if let Some(prev_run_node) = line_node.children.iter_mut().rev().find(|n| {
                    if let RenderNodeType::TextRun(tr) = &n.node_type {
                        !tr.style.tab_leaders.is_empty()
                    } else {
                        false
                    }
                }) {
                    let prev_bbox_x = prev_run_node.bbox.x;
                    if let RenderNodeType::TextRun(prev_text_run) = &mut prev_run_node.node_type {
                        let space_gap = if text_style.font_size > 0.0 {
                            text_style.font_size * 0.25
                        } else {
                            3.0
                        };
                        for leader in &mut prev_text_run.style.tab_leaders {
                            let new_end_x = (x - prev_bbox_x - space_gap).max(leader.start_x);
                            if new_end_x < leader.end_x {
                                leader.end_x = new_end_x;
                            }
                        }
                    }
                }
            }
            text_style.line_x_offset = x - col_area.x - tab_origin_shift;
            // 분모·수렴 측정과 같은 계획의 선행 공백 런만 자연 폭으로 방출한다.
            let body_field = body_field_runs.get(run_idx).copied().unwrap_or(false);
            let fixed_spacing = run_idx < natural_prefix_runs || body_field;
            text_style.extra_word_spacing = if fixed_spacing { 0.0 } else { extra_word_sp };
            text_style.extra_char_spacing = if fixed_spacing { 0.0 } else { extra_char_sp };
            text_style.space_compression = space_compressions
                .and_then(|runs| runs.get(run_idx))
                .and_then(Clone::clone);
            text_style.extra_dash_advance = if body_field {
                0.0
            } else {
                dash_extra_by_run
                    .and_then(|extras| extras.get(run_idx))
                    .copied()
                    .unwrap_or(extra_dash_sp)
            };
            text_style.unjustified_leading_spaces = unjustified_leading_spaces[run_idx];
            super::leader_tab::apply_cross_run_width(
                &mut text_style,
                &run.text,
                comp_line,
                run_idx,
                styles,
            );
            right_tab_fields::apply_block_width(&mut text_style, comp_line, run_idx, para, styles);
            let run_border_fill_id = styles
                .char_styles
                .get(run.char_style_id as usize)
                .map(|cs| cs.border_fill_id)
                .unwrap_or(0);
            let full_width = if let Some(overlap) = &run.char_overlap {
                // 논리 한 칸의 측정과 표시가 같은 기준 글자의 전진을 소비한다.
                crate::renderer::char_overlap::advance(&run.text, overlap, &text_style)
            } else if run.display_text.is_some()
                && run.text.chars().count() == 1
                && matches!(
                    run.text.chars().next(),
                    Some('\u{0015}' | '\u{0016}' | '\u{0017}' | '\u{2007}')
                )
            {
                // 필드 marker 한 글자와 표시 문자열의 폭이 소수 px일 수 있다. 이 런은
                // 다음 조각과 분리되어 있으므로 정수 반올림을 하면 뒤의 fwSpace/텍스트
                // 앵커가 SVG 실제 glyph advance보다 앞선다 (#3216, #1100). field 런만
                // 비반올림 폭을 써서 모델 한 글자 경계와 표시 끝을 같은 좌표에 둔다.
                estimate_text_width_unrounded(effective_text_for_metrics(run), &text_style)
            } else {
                // [#7254] 배치 폭은 반올림하지 않는다 — 바로 위 field run 예외가 적어 둔
                // 사유(`#3216`·`#1100`: 정수 반올림이 뒤 앵커를 실제 glyph advance 보다
                // 앞세운다)가 일반 run 에도 그대로 적용된다. 줄 나눔은 이미 반올림하지
                // 않은 폭으로 줄을 짜므로, 여기서 반올림하면 같은 줄을 측정과 배치가 다른
                // 폭으로 소비한다.
                estimate_text_width_exact(effective_text_for_metrics(run), &text_style)
            };
            // [#5679] 줄-말미 공백의 배분 여분 회수 — 자연 폭은 유지한다(한글도
            // 말미 공백 자체는 줄 상자를 넘길 수 있다). 여분이 음수(압축)여도
            // est 가 말미 공백을 제외했으므로 동일하게 회수한다.
            let full_width =
                full_width - extra_word_sp * line_trailing_space_by_run[run_idx] as f64;
            // 각주/TAC/탭은 최종 TextRun 경계를 추가로 만든다. whole-run pair를
            // 먼저 적용하면 그 경계를 가로지르는 delta가 남으므로, sub-run
            // producer가 연결될 때까지 이 특수 run은 원자적으로 K0로 닫는다.
            // payload 겹침은 캐럿 한 칸이지만 Paragraph.text의 원문 글자는 아니다.
            // 각주/TAC 앵커와 비교하는 run_char_pos는 원문 글자 축으로 유지한다.
            let run_char_count_for_boundary = if run.inserted_control_text {
                0
            } else if run.char_overlap.is_some() {
                let chars: Vec<char> = run.text.chars().collect();
                crate::renderer::composer::char_overlap_advance_units(&chars)
            } else {
                run.text.chars().count()
            };
            let run_char_end_for_boundary = run_char_pos + run_char_count_for_boundary;
            let has_tac_boundary = tac_offsets_px.iter().any(|(position, _, _)| {
                *position >= run_char_pos && *position <= run_char_end_for_boundary
            });
            let has_note_boundary = fn_positions.iter().any(|(position, _, _)| {
                *position >= run_char_pos && *position <= run_char_end_for_boundary
            });
            let exact_replay_eligible = run.char_overlap.is_none()
                && !run
                    .text
                    .chars()
                    .any(|character| matches!(character, '\t' | '\n' | '\r'))
                && !has_tac_boundary
                && !has_note_boundary;
            let shaping_candidate = horizontal_shaping_initial_lane
                && run_idx == 0
                && run_char_pos == 0
                && char_offset == 0
                && !has_tabs
                && tac_offsets_px.is_empty()
                && fn_positions.is_empty()
                && shape_markers.is_empty()
                && run_border_fill_id == 0
                && extra_word_sp.abs() <= f64::EPSILON
                && extra_char_sp.abs() <= f64::EPSILON
                && text_style.extra_dash_advance.abs() <= f64::EPSILON;
            // NodeId를 먼저 고정하되 attach가 실패하면 같은 id로 legacy TextRun을
            // 만든다. 따라서 실패는 id hole이나 K1 suppression을 남기지 않는다.
            let reserved_shaping_run_id = shaping_candidate.then(|| tree.next_id());
            let shaping_width = reserved_shaping_run_id.and_then(|node_id| {
                para.and_then(|para| {
                    attach_horizontal_shaping_initial_lane(
                        tree,
                        composed,
                        para,
                        styles,
                        run,
                        node_id,
                        run_char_pos,
                        x,
                        full_width,
                        cell_ctx.is_some() && (start_line != 0 || end != composed.lines.len()),
                    )
                })
            });
            let (full_width, layout_positions) = if let Some(shaping_width) = shaping_width {
                (shaping_width, None)
            } else if run.char_overlap.is_some() {
                // 겹침·덧말은 논리 한 칸의 전진(테두리·기준 글자·본말 폭)을 그대로 쓴다.
                // PUA 숫자의 표시 글자(①…)를 글자마다 다시 재면 한 칸이 1.5칸이 된다.
                (full_width, None)
            } else {
                emitted_run_layout_positions(
                    kerning_layout_session,
                    ExactFontSlot::new(run.char_style_id, run.lang_index),
                    effective_text_for_metrics(run),
                    &text_style,
                    full_width,
                    line_trailing_space_by_run[run_idx],
                    leading_space_ownership.in_fragment(
                        run_idx,
                        0,
                        effective_text_for_metrics(run).chars().count(),
                    ),
                    exact_replay_eligible,
                )
            };
            // 탭 리더 계산: 탭이 포함된 run에서 채움 기호 정보 추출
            // inline_tabs를 일시 제거하여 tab_stops 기반 위치 계산과 일관되게 함
            // 탭의 주소와 저장 전진의 시작점은 같은 표시 메트릭에서 얻는다.
            // 한 글자의 옛한글이 여러 자모로 투영될 수 있다.
            let metric_text = effective_text_for_metrics(run);
            if has_tabs && run.text.contains('\t') {
                // 저장 폭이 다음 런의 시작을 정한 탭은 점끌기도 그 끝까지 채운다.
                let stored_end = cross_run_tab::stored_left_advance_owns_next_run(
                    &run.text,
                    &text_style.inline_tabs,
                ) && run.text.trim().is_empty();
                let saved_inline_tabs =
                    (!stored_end).then(|| std::mem::take(&mut text_style.inline_tabs));
                let positions = layout_positions
                    .clone()
                    .unwrap_or_else(|| compute_char_positions(metric_text, &text_style));
                if let Some(saved) = saved_inline_tabs {
                    text_style.inline_tabs = saved;
                }
                text_style.tab_leaders = extract_tab_leaders_with_extended(
                    metric_text,
                    &positions,
                    &text_style,
                    &composed.tab_extended,
                );
            }
            // [#6844] 런 안의 오른쪽/가운데 탭 — 정렬 블록이 이 런 안에서 끝나는 형상만.
            let (full_width, layout_positions) =
                if has_tabs && run.text.contains('\t') && run_idx + 1 == comp_line.runs.len() {
                    resolve_intra_run_right_tab(
                        effective_text_for_metrics(run),
                        full_width,
                        layout_positions,
                        &text_style,
                        &composed.tab_extended,
                        inline_tab_cursor_render,
                        &tab_stops,
                        tab_width,
                        auto_tab_right,
                        available_width,
                    )
                } else {
                    (full_width, layout_positions)
                };
            // 교차 run 오른쪽/가운데 탭 감지 — Task #290:
            // inline_tabs(composed.tab_extended) 가 LEFT 를 명시하면 cross-run pending 을 설정하지 않는다.
            // [Task #279] trailing 공백 (\t 뒤에 따라오는 ' ') 도 허용 — 목차 소제목의
            // 들여쓰기 문단에서 한컴이 "\t " 형태로 저장하는 케이스가 있음.
            if has_tabs && TextRunNode::ends_with_alignment_tab(&run.text) {
                let run_tab_count = run.text.chars().filter(|c| *c == '\t').count();
                if run_tab_count > 0 {
                    let last_inline_idx = run_tab_count - 1;
                    pending_right_tab_render = resolve_last_tab_pending(
                        metric_text,
                        last_inline_idx,
                        &text_style.inline_tabs,
                        &text_style,
                        &tab_stops,
                        tab_width,
                        auto_tab_right,
                        available_width,
                    );
                }
            }
            if has_tabs
                && run.text.contains('\t')
                && run
                    .text
                    .rsplit_once('\t')
                    .map(|(_, after)| after.trim().is_empty())
                    .unwrap_or(false)
                && tab_stops
                    .iter()
                    .any(|tab| tab.tab_type == 1 && tab.fill_type != 0)
                && !cross_run_tab::stored_left_advance_owns_next_run(
                    &run.text,
                    &text_style.inline_tabs,
                )
            {
                pending_right_leader_digit_render = true;
            }
            let run_char_count = if run.inserted_control_text && run.char_overlap.is_none() {
                0
            } else if run.char_overlap.is_some() {
                // 글자겹침(CharOverlap)은 HWP char_offset 공간에서 1개 위치만 차지
                let chars: Vec<char> = run.text.chars().collect();
                crate::renderer::composer::char_overlap_advance_units(&chars)
            } else {
                run.text.chars().count()
            };
            let run_char_end = run_char_pos
                + if run.inserted_control_text {
                    0
                } else {
                    run_char_count
                };
            let is_last_run = is_last_line_of_para && is_last_run_of_line(run_idx);
            let is_line_break = comp_line.has_line_break && is_last_run_of_line(run_idx);

            // treat_as_char 분기점: run 내 이미지 위치 목록 (rel_pos, width_px, control_index)
            // 마지막 run에서는 run_char_end 위치의 TAC도 포함 (문단 끝 수식/그림)
            // [Task #960] has_line_break line 의 마지막 run 도 run_char_end 위치 의 TAC
            // 포함. HWP3 의 char_offsets gap 분석으로 매핑된 control 위치가 `\n` 문자
            // 에 떨어지면 (예: 시험지 page 2 pi=117 의 cases formula at position 30 =
            // `\n` 위치), 그 line 의 chars range [start, end) 에서 end 가 `\n` 위치
            // 이므로 누락. has_line_break line 의 마지막 run 의 end position 도 TAC
            // 포함하면 line 의 정확한 위치에 inline emit.
            //
            // 다만 다음 LineSeg/ComposedLine 이 같은 char 위치에서 시작하면
            // 그 boundary TAC 는 다음 줄의 시작 글자처럼 취급해야 한다. 현재 줄에서도
            // end TAC 로 허용하면 미주 수식이 이전 줄 끝과 다음 줄 시작에 중복 emit 되어
            // 같은 수식이 겹친다.
            let next_line_starts_at_run_end = composed
                .lines
                .get(line_idx + 1)
                .is_some_and(|next| next.char_start == run_char_end);
            let allow_end_tac = (is_last_run
                || (comp_line.has_line_break && is_last_run_of_line(run_idx)))
                && !next_line_starts_at_run_end;
            let mut run_tacs: Vec<(usize, f64, usize)> = tac_offsets_px
                .iter()
                .filter(|(pos, _, ci)| {
                    !emitted_tac_controls.contains(ci)
                        && (overlap_control_index.is_some_and(|overlap| {
                            *pos == run_char_pos && *ci < overlap
                        }) || (*pos >= run_char_pos
                        && (*pos < run_char_end
                            || ((allow_end_tac
                                || (stored_tac_assignment && is_last_run_of_line(run_idx)))
                                && *pos == run_char_end))))
                        // [#5727] 저장 lineseg 가 개체에 배정한 빈 줄이 소유한 경계
                        // TAC 는 다음 줄 run 에 다시 싣지 않는다 — 실으면 개체가 이
                        // 줄로 끌려 내려오고 텍스트가 개체 폭만큼 오른쪽으로 밀린다.
                        && (stored_tac_assignment
                            || !tac_owned_by_prior_empty_line(composed, line_idx, *pos))
                })
                .map(|(pos, w, ci)| (pos - run_char_pos, *w, *ci))
                .collect();
            emitted_tac_controls.extend(run_tacs.iter().map(|(_, _, ci)| *ci));

            // run 내 각주 위치 수집 (run 내 상대 위치, 각주 번호, fn_positions 인덱스, control 인덱스)
            // 마지막 run에서는 run_char_end 위치의 각주도 포함 (문단 끝 각주)
            let is_last = is_last_run_of_line(run_idx);
            let run_fn_markers: Vec<(usize, u16, usize, usize)> = fn_positions
                .iter()
                .enumerate()
                .filter_map(|(fni, &(fpos, fnum, ctrl_idx))| {
                    if is_leading_note_marker_rendered_as_prefix(
                        para,
                        ctrl_idx,
                        line_idx,
                        start_line,
                        fpos,
                        comp_line.char_start,
                    ) {
                        // 선두 주석 번호는 첫 줄의 최종 기준선에서 FootnoteMarker로 이미 그린다.
                        // 같은 위치의 위첨자 마커를 다시 만들면 `문26)`처럼 제목이 중복된다.
                        fn_marker_inserted[fni] = true;
                        return None;
                    }
                    let relative = if let Some(overlap_index) = overlap_control_index {
                        if fpos != run_char_pos {
                            None
                        } else if ctrl_idx < overlap_index {
                            Some(0)
                        } else if is_last {
                            Some(run.text.chars().count())
                        } else {
                            None
                        }
                    } else {
                        (fpos >= run_char_pos
                            && (fpos < run_char_end || (is_last && fpos == run_char_end)))
                            .then(|| fpos - run_char_pos)
                    };
                    if fn_marker_inserted[fni] {
                        None
                    } else {
                        relative.map(|relative| (relative, fnum, fni, ctrl_idx))
                    }
                })
                .collect();
            // 조판부호: run 글자 사이에 든 마커(run 내 상대 위치, 컨트롤 번호, 마커 번호)는
            // 그 자리에서 run 을 나눠 그린다. run 앞 마커는 위에서, 끝 마커는 다음 run·줄 끝에서 그린다.
            let run_shape_marks: Vec<(usize, usize, usize)> = if run.inserted_control_text
                || run.char_overlap.is_some()
            {
                Vec::new()
            } else {
                shape_markers
                    .iter()
                    .enumerate()
                    .filter(|(smi, marker)| {
                        !shape_marker_inserted[*smi]
                            && marker.text_position > run_char_pos
                            && marker.text_position < run_char_end
                    })
                    .map(|(smi, marker)| (marker.text_position - run_char_pos, marker.control, smi))
                    .collect()
            };

            if run_tacs.is_empty() {
                // tac 없음: 기존 렌더링 경로
                // 선행 공백 분리
                let leading_spaces: String = run.text.chars().take_while(|c| *c == ' ').collect();
                let content = run.text.trim_start_matches(' ');

                // 글자 테두리/배경: bbox 계산용 run_x, run_w
                let (run_x, run_w) = if !leading_spaces.is_empty() && !content.is_empty() {
                    let leading_count = leading_spaces.chars().count();
                    if let Some(positions) = layout_positions.as_deref() {
                        let leading_end = positions.get(leading_count).copied();
                        let run_end = positions.last().copied();
                        if let (Some(leading_end), Some(run_end)) = (leading_end, run_end) {
                            (x + leading_end, run_end - leading_end)
                        } else {
                            let sw = estimate_text_width(&leading_spaces, &text_style);
                            (x + sw, estimate_text_width(content, &text_style))
                        }
                    } else {
                        let sw = estimate_text_width(&leading_spaces, &text_style);
                        (x + sw, estimate_text_width(content, &text_style))
                    }
                } else {
                    (x, full_width)
                };

                // 글자 배경도 이 줄의 실제 run 상자를 소비한다. 글자 크기나 줄이
                // 달라져도 종류를 단색으로 축소하지 않고 원래 BorderFill을 그린다.
                if let Some(bf_idx) = run_border_fill_id.checked_sub(1) {
                    line_node.children.extend(self.border_fill_background_nodes(
                        tree,
                        styles.border_styles.get(usize::from(bf_idx)),
                        BoundingBox::new(x, text_y, full_width, line_height),
                        bin_data_content.unwrap_or_default(),
                    ));
                }

                // 기준 크기가 저장 줄 높이를 차지하면 상대 크기·위치로 옮긴
                // 글리프와 별개로 음영은 줄 상자 전체를 덮는다 (#10889).
                if let Some(color) = crate::model::color::char_shade(text_style.shade_color) {
                    let covers_line = styles
                        .char_styles
                        .get(run.char_style_id as usize)
                        .is_some_and(|cs| {
                            (cs.font_size - line_height).abs() < 0.01
                                && text_style.font_size < cs.font_size
                        });
                    if covers_line
                        && full_width > 0.0
                        && text_style.font_size > 0.0
                        && !text_style.superscript
                        && !text_style.subscript
                        && text_style.bidi_layout.is_none()
                    {
                        line_node.children.push(RenderNode::new(
                            tree.next_id(),
                            RenderNodeType::Rectangle(RectangleNode::new(
                                0.0,
                                ShapeStyle {
                                    fill_color: Some(color),
                                    stroke_color: None,
                                    stroke_width: 0.0,
                                    ..Default::default()
                                },
                                None,
                            )),
                            BoundingBox::new(x, text_y, full_width, line_height),
                        ));
                        // 공통 배경을 소비하므로 백엔드의 축소 em 음영은 중복 출력하지 않는다.
                        text_style.shade_color = crate::model::color::NONE;
                    }
                }

                // 형광펜 배경 사각형 (RangeTag type=2)
                if let Some(p) = para {
                    if !p.range_tags.is_empty() {
                        let char_w = if run_char_count > 0 {
                            run_w / run_char_count as f64
                        } else {
                            0.0
                        };
                        for rt in &p.range_tags {
                            let rt_type = (rt.tag >> 24) & 0xFF;
                            if rt_type != 2 {
                                continue;
                            }
                            let rt_start = rt.start as usize;
                            let rt_end = rt.end as usize;
                            // run과 RangeTag가 겹치는 문자 범위
                            let overlap_start = rt_start.max(run_char_pos);
                            let overlap_end = rt_end.min(run_char_end);
                            if overlap_start >= overlap_end {
                                continue;
                            }
                            let hl_color = rt.tag & 0x00FFFFFF;
                            let relative_start = overlap_start - run_char_pos;
                            let relative_end = overlap_end - run_char_pos;
                            let exact_range = layout_positions.as_deref().and_then(|positions| {
                                if positions.len() != run.text.chars().count().saturating_add(1) {
                                    return None;
                                }
                                Some((
                                    *positions.get(relative_start)?,
                                    *positions.get(relative_end)?,
                                ))
                            });
                            let (hl_x, hl_w) = if let Some((start, end)) = exact_range {
                                (x + start, end - start)
                            } else {
                                (
                                    run_x + relative_start as f64 * char_w,
                                    (relative_end - relative_start) as f64 * char_w,
                                )
                            };
                            let rect_id = tree.next_id();
                            let rect_node = RenderNode::new(
                                rect_id,
                                RenderNodeType::Rectangle(RectangleNode::new(
                                    0.0,
                                    ShapeStyle {
                                        fill_color: Some(hl_color),
                                        stroke_color: None,
                                        stroke_width: 0.0,
                                        ..Default::default()
                                    },
                                    None,
                                )),
                                BoundingBox::new(hl_x, text_y, hl_w, line_height),
                            )
                            // RangeTag markpen is an editing annotation, unlike
                            // the character's shade/border-fill background above.
                            // Keep it in the source and interactive tree; the
                            // shared profile filter omits it from Print/HQ.
                            .with_editor_only();
                            line_node.children.push(rect_node);
                        }
                    }
                }

                let mut fn_split_extra = 0.0f64; // 각주 마커 삽입으로 인한 추가 폭
                let mut emitted_text_width = full_width;
                {
                    if run_fn_markers.is_empty() && run_shape_marks.is_empty() {
                        // 각주 없음: 기존 방식으로 전체 TextRun 생성
                        let run_x = x;
                        let run_id = reserved_shaping_run_id.unwrap_or_else(|| tree.next_id());
                        let run_node = RenderNode::new(
                            run_id,
                            RenderNodeType::TextRun(TextRunNode {
                                text: run.text.clone(),
                                display_text: run.display_text.clone(),
                                style: text_style,
                                char_shape_id: Some(run.char_style_id),
                                para_shape_id: Some(composed.para_style_id),
                                section_index: Some(section_index),
                                para_index: Some(para_index),
                                char_start: Some(char_offset),
                                cell_context: cell_ctx.clone(),
                                is_para_end: is_last_run,
                                is_line_break_end: is_line_break,
                                rotation: 0.0,
                                is_vertical: false,
                                char_overlap: run.char_overlap.clone(),
                                border_fill_id: run_border_fill_id,
                                baseline,
                                field_marker: FieldMarkerType::None,
                                layout_positions,
                            }),
                            BoundingBox::new(run_x, text_y, full_width, line_height),
                        );
                        line_node.children.push(run_node);
                    } else {
                        // 각주 있음: run을 각주 위치에서 분할하여 TextRun + FootnoteMarker 교차 생성
                        let run_chars: Vec<char> = run.text.chars().collect();
                        let mut seg_start = 0usize; // run 내 상대 문자 인덱스
                        let mut sub_x = x;
                        let mut sub_char_offset = char_offset;
                        emitted_text_width = 0.0;

                        let mut splits: Vec<_> = run_fn_markers
                            .iter()
                            .map(|&(rel, fnum, fni, ctrl)| (rel, ctrl, Some((fnum, fni)), None))
                            .chain(
                                run_shape_marks
                                    .iter()
                                    .map(|&(rel, ctrl, smi)| (rel, ctrl, None, Some(smi))),
                            )
                            .collect();
                        if !run_shape_marks.is_empty() {
                            splits.sort_by_key(|&(rel, ctrl, _, mark)| (rel, ctrl, mark.is_none()));
                        }
                        for &(rel_pos, ctrl_idx, note, mark) in &splits {
                            // 각주 앞 텍스트 세그먼트
                            if rel_pos > seg_start {
                                let seg_text: String =
                                    run_chars[seg_start..rel_pos].iter().collect();
                                // [#7254] 조각 폭도 반올림하지 않는다 — 조각 경계마다 반올림하면 누적된다.
                                let seg_style =
                                    text_style.for_source_text_fragment(seg_start, &run_chars);
                                let seg_display = run.display_for_model_range(seg_start, rel_pos);
                                let seg_w = estimate_text_width_exact(
                                    seg_display.as_deref().unwrap_or(&seg_text),
                                    &seg_style,
                                );
                                let (seg_w, seg_layout_positions) =
                                    if overlap_control_index.is_some() {
                                        (full_width, layout_positions.clone())
                                    } else {
                                        emitted_run_layout_positions(
                                            kerning_layout_session,
                                            ExactFontSlot::new(run.char_style_id, run.lang_index),
                                            seg_display.as_deref().unwrap_or(&seg_text),
                                            &seg_style,
                                            seg_w,
                                            0,
                                            leading_space_ownership
                                                .in_fragment(run_idx, seg_start, rel_pos),
                                            run.char_overlap.is_none()
                                                && seg_display.is_none()
                                                && !seg_text.chars().any(|character| {
                                                    matches!(character, '\t' | '\n' | '\r')
                                                }),
                                        )
                                    };
                                let seg_id = tree.next_id();
                                let seg_node = RenderNode::new(
                                    seg_id,
                                    RenderNodeType::TextRun(TextRunNode {
                                        text: seg_text,
                                        style: seg_style,
                                        char_shape_id: Some(run.char_style_id),
                                        para_shape_id: Some(composed.para_style_id),
                                        section_index: Some(section_index),
                                        para_index: Some(para_index),
                                        char_start: Some(sub_char_offset),
                                        cell_context: cell_ctx.clone(),
                                        is_para_end: false,
                                        is_line_break_end: false,
                                        rotation: 0.0,
                                        is_vertical: false,
                                        char_overlap: if overlap_control_index.is_some() {
                                            run.char_overlap.clone()
                                        } else {
                                            None
                                        },
                                        border_fill_id: run_border_fill_id,
                                        baseline,
                                        field_marker: FieldMarkerType::None,
                                        layout_positions: seg_layout_positions,
                                        display_text: seg_display,
                                    }),
                                    BoundingBox::new(sub_x, text_y, seg_w, line_height),
                                );
                                line_node.children.push(seg_node);
                                sub_x += seg_w;
                                emitted_text_width += seg_w;
                                sub_char_offset += if overlap_control_index.is_some() {
                                    run_char_count
                                } else {
                                    rel_pos - seg_start
                                };
                            }
                            if let Some(smi) = mark {
                                // 마커는 캐럿 칸을 차지하지 않고 폭만 차지한다.
                                shape_marker_inserted[smi] = true;
                                let marker = &shape_markers[smi];
                                let (mn, mw) = shape_marker_node(
                                    tree,
                                    &marker.label,
                                    run.text_style(styles),
                                    marker.position,
                                    (sub_x, text_y),
                                    (line_height, baseline),
                                    (composed.para_style_id, section_index, para_index),
                                    cell_ctx,
                                );
                                line_node.children.push(mn);
                                sub_x += mw;
                                fn_split_extra += mw;
                                seg_start = rel_pos;
                                continue;
                            }
                            let Some((fnum, fni)) = note else {
                                continue;
                            };
                            fn_marker_inserted[fni] = true;
                            let reference = super::note_reference::reference(
                                para.and_then(|p| p.controls.get(ctrl_idx)),
                                fnum,
                                styles,
                                super::note_reference::control_style_id(
                                    para,
                                    ctrl_idx,
                                    run.char_style_id,
                                ),
                                ctrl_idx,
                            );
                            let sup_w = reference.width;
                            super::note_reference::append(
                                tree,
                                line_node,
                                &[reference],
                                (sub_x, text_y),
                                (line_height, baseline),
                                (section_index, para_index),
                            );
                            sub_x += sup_w;
                            fn_split_extra += sup_w;
                            // 각주/미주도 논리 캐럿 한 칸이다. 뒤 글의 시작 주소에 포함한다.
                            sub_char_offset += 1;
                            char_offset += 1;
                            emitted_inline_slots += 1;
                            seg_start = rel_pos;
                        }
                        // 마지막 세그먼트 (각주 뒤 나머지 텍스트)
                        if seg_start < run_chars.len() {
                            let seg_text: String = run_chars[seg_start..].iter().collect();
                            // [#7254] 조각 폭도 반올림하지 않는다 — 조각 경계마다 반올림하면 누적된다.
                            let seg_style =
                                text_style.for_source_text_fragment(seg_start, &run_chars);
                            let seg_display =
                                run.display_for_model_range(seg_start, run_chars.len());
                            let seg_w = estimate_text_width_exact(
                                seg_display.as_deref().unwrap_or(&seg_text),
                                &seg_style,
                            );
                            let trailing_space_count = line_trailing_space_by_run[run_idx]
                                .min(run_chars.len().saturating_sub(seg_start));
                            let (seg_w, seg_layout_positions) = if overlap_control_index.is_some() {
                                (full_width, layout_positions.clone())
                            } else {
                                emitted_run_layout_positions(
                                    kerning_layout_session,
                                    ExactFontSlot::new(run.char_style_id, run.lang_index),
                                    seg_display.as_deref().unwrap_or(&seg_text),
                                    &seg_style,
                                    seg_w - extra_word_sp * trailing_space_count as f64,
                                    trailing_space_count,
                                    leading_space_ownership.in_fragment(
                                        run_idx,
                                        seg_start,
                                        run_chars.len(),
                                    ),
                                    run.char_overlap.is_none()
                                        && seg_display.is_none()
                                        && !seg_text.chars().any(|character| {
                                            matches!(character, '\t' | '\n' | '\r')
                                        }),
                                )
                            };
                            let seg_id = tree.next_id();
                            let seg_node = RenderNode::new(
                                seg_id,
                                RenderNodeType::TextRun(TextRunNode {
                                    text: seg_text,
                                    style: seg_style,
                                    char_shape_id: Some(run.char_style_id),
                                    para_shape_id: Some(composed.para_style_id),
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    char_start: Some(sub_char_offset),
                                    cell_context: cell_ctx.clone(),
                                    is_para_end: is_last_run,
                                    is_line_break_end: is_line_break,
                                    rotation: 0.0,
                                    is_vertical: false,
                                    char_overlap: run.char_overlap.clone(),
                                    border_fill_id: run_border_fill_id,
                                    baseline,
                                    field_marker: FieldMarkerType::None,
                                    layout_positions: seg_layout_positions,
                                    display_text: seg_display,
                                }),
                                BoundingBox::new(sub_x, text_y, seg_w, line_height),
                            );
                            line_node.children.push(seg_node);
                            emitted_text_width += seg_w;
                        } else if is_last_run {
                            // 끝 주석 뒤에도 TAC 끝과 같은 빈 문단 끝 앵커를 둔다.
                            let mut seg_style = text_style;
                            seg_style.line_x_offset = sub_x - col_area.x;
                            let anchor_id = tree.next_id();
                            line_node.children.push(RenderNode::new(
                                anchor_id,
                                RenderNodeType::TextRun(TextRunNode {
                                    text: String::new(),
                                    style: seg_style,
                                    char_shape_id: Some(run.char_style_id),
                                    para_shape_id: Some(composed.para_style_id),
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    char_start: Some(sub_char_offset),
                                    cell_context: cell_ctx.clone(),
                                    is_para_end: true,
                                    is_line_break_end: is_line_break,
                                    rotation: 0.0,
                                    is_vertical: false,
                                    char_overlap: None,
                                    border_fill_id: 0,
                                    baseline,
                                    field_marker: FieldMarkerType::None,
                                    layout_positions: None,
                                    display_text: None,
                                }),
                                BoundingBox::new(sub_x, text_y, 0.0, line_height),
                            ));
                        }
                    }
                }

                let bounds = BoundingBox::new(x, text_y, full_width, line_height);
                if let Some(borders) = &mut borders {
                    borders.push(run_border_fill_id, bounds);
                } else if run_border_fill_id > 0 {
                    inline_char_border::paint(tree, line_node, styles, run_border_fill_id, bounds);
                }

                x += emitted_text_width + fn_split_extra;
            } else {
                // tac 있음: 분기점마다 하위 텍스트 런 생성 (이미지는 layout.rs에서 별도 렌더링)
                let run_chars: Vec<char> = run.text.chars().collect();
                let mut seg_start = 0usize;
                let mut sub_char_offset = char_offset;

                // [Task #455] 외부 문단 본문 텍스트는 글상자 유무와 무관하게 항상 렌더한다.
                // 글상자(TextBox) 자체와 그 내부 텍스트("개화" 같은)는
                // shape_layout 이 inline_shape_position 을 보고 별도 패스에서 렌더하므로 중복되지 않는다.

                let mut events: Vec<_> =
                    run_tacs
                        .iter()
                        .map(|&(position, width, control)| (position, width, control, None, None))
                        .chain(
                            run_fn_markers
                                .iter()
                                .map(|&(position, number, index, control)| {
                                    (position, 0.0, control, Some((number, index)), None)
                                }),
                        )
                        .chain(run_shape_marks.iter().map(|&(position, control, smi)| {
                            (position, 0.0, control, None, Some(smi))
                        }))
                        .collect();
                // 같은 자리의 개체 마커는 그 개체 앞에 그린다.
                events.sort_by_key(|&(position, _, control, _, mark)| {
                    (position, control, mark.is_none())
                });
                for &(tac_rel, tac_w, tac_ci, note, mark) in &events {
                    // [Issue #3396] 한글은 TAC 표를 "outMargin 포함 폭의 문자"로
                    // 배치한다 — 괘선(테두리)은 pen + outMargin.left 에 그려지고,
                    // 다음 문자는 outMargin.right 뒤에서 시작한다 (오라클 실측:
                    // 156678235 JUSTIFY 표 좌측 괘선 = 흐름 x + om_l). tac_w
                    // (composer 열폭 합)는 측정 경로 공유값이라 여기 렌더 전진에서만
                    // 보정한다. 아래 표 분기에서 채워진다.
                    let mut tac_table_om = (0.0f64, 0.0f64);
                    // tac 앞 텍스트 세그먼트 렌더링
                    if seg_start < tac_rel {
                        let seg_text: String = run_chars[seg_start..tac_rel].iter().collect();
                        let mut seg_style =
                            text_style.for_source_text_fragment(seg_start, &run_chars);
                        // 상위 런의 리더를 상속하지 않고, 탭을 소유한 조각에서 다시 계산한다.
                        seg_style.tab_leaders.clear();
                        seg_style.line_x_offset = x - col_area.x - tab_origin_shift;
                        // [Issue #6179] 이 조각의 마지막 탭 뒤에 TAC 개체가 오면,
                        // 되밀기 폭에 그 개체 폭을 포함시킨다 (조각 경계로 잘려
                        // 측정 쪽에서는 보이지 않는다).
                        if auto_tab_right && seg_text.contains('\t') {
                            let tab_rel = seg_start
                                + run_chars[seg_start..tac_rel]
                                    .iter()
                                    .rposition(|c| *c == '\t')
                                    .expect("seg_text 가 탭을 포함한다");
                            seg_style.right_tab_block_width_override =
                                right_tab_block_width_with_tac(
                                    &run_chars, tab_rel, &run_tacs, &seg_style,
                                );
                        }
                        // 탭 리더 계산
                        if has_tabs && seg_text.contains('\t') {
                            let positions = compute_char_positions(&seg_text, &seg_style);
                            seg_style.tab_leaders = extract_tab_leaders_with_extended(
                                &seg_text,
                                &positions,
                                &seg_style,
                                &composed.tab_extended[inline_tab_cursor_render
                                    .saturating_add(
                                        run_chars
                                            .iter()
                                            .take(seg_start)
                                            .filter(|c| **c == '\t')
                                            .count(),
                                    )
                                    .min(composed.tab_extended.len())..],
                            );
                        }
                        // [#7254] 조각 폭도 반올림하지 않는다 — 조각 경계마다 반올림하면 누적된다.
                        let seg_display = run.display_for_model_range(seg_start, tac_rel);
                        let seg_w = estimate_text_width_exact(
                            seg_display.as_deref().unwrap_or(&seg_text),
                            &seg_style,
                        );
                        let (seg_w, seg_layout_positions) = emitted_run_layout_positions(
                            kerning_layout_session,
                            ExactFontSlot::new(run.char_style_id, run.lang_index),
                            seg_display.as_deref().unwrap_or(&seg_text),
                            &seg_style,
                            seg_w,
                            0,
                            leading_space_ownership.in_fragment(run_idx, seg_start, tac_rel),
                            run.char_overlap.is_none()
                                && seg_display.is_none()
                                && !seg_text
                                    .chars()
                                    .any(|character| matches!(character, '\t' | '\n' | '\r')),
                        );
                        let seg_char_count = tac_rel - seg_start;
                        {
                            let sub_run_id = tree.next_id();
                            let sub_run_node = RenderNode::new(
                                sub_run_id,
                                RenderNodeType::TextRun(TextRunNode {
                                    text: seg_text,
                                    style: seg_style,
                                    char_shape_id: Some(run.char_style_id),
                                    para_shape_id: Some(composed.para_style_id),
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    char_start: Some(sub_char_offset),
                                    cell_context: cell_ctx.clone(),
                                    is_para_end: false,
                                    is_line_break_end: false,
                                    rotation: 0.0,
                                    is_vertical: false,
                                    char_overlap: run.char_overlap.clone(),
                                    border_fill_id: run_border_fill_id,
                                    baseline,
                                    field_marker: FieldMarkerType::None,
                                    layout_positions: seg_layout_positions,
                                    display_text: seg_display,
                                }),
                                BoundingBox::new(x, text_y, seg_w, line_height),
                            );
                            line_node.children.push(sub_run_node);
                        }
                        if let Some(borders) = &mut borders {
                            borders.push(
                                run_border_fill_id,
                                BoundingBox::new(x, text_y, seg_w, line_height),
                            );
                        }
                        x += seg_w;
                        sub_char_offset += seg_char_count;
                    }
                    if let Some(smi) = mark {
                        shape_marker_inserted[smi] = true;
                        let marker = &shape_markers[smi];
                        let (mn, mw) = shape_marker_node(
                            tree,
                            &marker.label,
                            run.text_style(styles),
                            marker.position,
                            (x, text_y),
                            (line_height, baseline),
                            (composed.para_style_id, section_index, para_index),
                            cell_ctx,
                        );
                        line_node.children.push(mn);
                        x += mw;
                        seg_start = tac_rel;
                        continue;
                    }
                    if let Some((number, index)) = note {
                        let reference = super::note_reference::reference(
                            para.and_then(|p| p.controls.get(tac_ci)),
                            number,
                            styles,
                            super::note_reference::control_style_id(
                                para,
                                tac_ci,
                                run.char_style_id,
                            ),
                            tac_ci,
                        );
                        let width = reference.width;
                        super::note_reference::append(
                            tree,
                            line_node,
                            &[reference],
                            (x, text_y),
                            (line_height, baseline),
                            (section_index, para_index),
                        );
                        fn_marker_inserted[index] = true;
                        x += width;
                        sub_char_offset += 1;
                        char_offset += 1;
                        emitted_inline_slots += 1;
                        seg_start = tac_rel;
                        continue;
                    }
                    // 인라인 이미지 렌더링: 텍스트 흐름 순서에 맞게 이 위치에서 직접 렌더링
                    if let (Some(p), Some(bdc)) = (para, bin_data_content) {
                        if let Some(ctrl) = p.controls.get(tac_ci) {
                            if let Control::Picture(pic) = ctrl {
                                let (pic_w, pic_h) =
                                    self.resolve_inline_picture_size(pic, col_area);
                                // [#6603] 잉크는 바깥 여백 상자의 (왼쪽, 위) 안쪽에 그린다.
                                let (margin_left, _, margin_top, _) =
                                    tac_picture_outer_margins_px(pic, self.dpi);
                                // LINE_SEG vpos가 TopAndBottom 흐름 위치를 이미 담고 있으면
                                // sibling 예약 높이를 다시 더하지 않는다.
                                let sibling_reserved_px = if para_topbottom_line_vpos_base.is_some()
                                {
                                    0.0
                                } else {
                                    let raw = hwpunit_to_px(
                                        calc_sibling_topandbottom_reserved_hu(
                                            &p.controls,
                                            para_line_top_hu(p, line_idx),
                                        ),
                                        self.dpi,
                                    );
                                    // 줄 y 가 이미 형제 자리차지 예약 아래(최종 좌표)면
                                    // 이중 가산 금지 — host 문단의 꼬리 줄이 저장 vpos
                                    // 스냅으로 표 아래(쪽 하단)에 이미 놓였는데 표 높이
                                    // 를 또 더하면 tac 그림이 줄보다 예약 높이만큼 아래
                                    // (쪽 밖, #6271 실측 y=2113px > 단 하단 1115px)에
                                    // 그려져 소실된다.
                                    // 가산 결과가 단 하단을 넘는 경우도 stale
                                    // 예약(분할 이월 쪽의 통짜 가정)이므로 가산하지
                                    // 않는다.
                                    // [편집 세션] typeset 이 라인 흐름(표 아래·새 쪽
                                    // 재배정)을 이미 끝낸 상태라 저장-형상 가정의 예약
                                    // 가산이 이중이 된다 — 이월된 쪽에서 그림이 쪽
                                    // 하단 밖에 그려지던 결함(셀 끝 Enter 재현).
                                    // 흐름 y 를 그대로 신뢰한다.
                                    if self.profile.get().session_edited() {
                                        0.0
                                    } else if raw > 40.0
                                        && (y >= col_area.y + raw - 4.0
                                            || y + raw > col_area.y + col_area.height + 3.8)
                                    {
                                        0.0
                                    } else {
                                        raw
                                    }
                                };
                                if raw_lh + 4.0 >= pic_h {
                                    current_line_reserved_tac_picture_height = Some(pic_h);
                                }
                                let label_extra = tac_picture_label_extra_for_line(
                                    cell_ctx.as_ref(),
                                    runs_all_whitespace,
                                    raw_lh,
                                    current_line_reserved_tac_picture_height,
                                    max_fs,
                                    line_spacing_px,
                                );
                                let base_img_y = if label_extra > 0.0 {
                                    y + label_extra
                                } else {
                                    // [#6575] 같은 계약의 형제 경로 — 상자 전체로 맞춘다.
                                    // [#6603] 상자에는 위아래 바깥 여백도 들어간다.
                                    self.inline_picture_top(
                                        para,
                                        styles,
                                        line_tac_offsets,
                                        y,
                                        object_baseline,
                                        pic,
                                    )
                                };
                                let img_y = base_img_y + sibling_reserved_px + margin_top;
                                let img_y = img_y
                                    + self.layout_cell_inline_picture_caption(
                                        tree,
                                        col_node,
                                        pic,
                                        styles,
                                        col_area,
                                        cell_ctx.as_ref(),
                                        (x + margin_left, img_y),
                                        (pic_w, pic_h),
                                        bdc,
                                        (section_index, para_index, tac_ci),
                                    );
                                let bin_data_id = pic.image_attr.bin_data_id;
                                let image_data = find_bin_data_bytes(bdc, bin_data_id);
                                let crop = pic.render_crop_rect();
                                let original_size_hu = pic.crop_reference_size();
                                // [Task #1151 v7 항목 7] ImageNode 생성 helper 통합.
                                let img_node = make_picture_image_node(
                                    tree,
                                    pic,
                                    section_index,
                                    para_index,
                                    tac_ci,
                                    cell_ctx.as_ref(),
                                    crop,
                                    original_size_hu,
                                    bin_data_id,
                                    image_data,
                                    BoundingBox::new(x + margin_left, img_y, pic_w, pic_h),
                                );
                                self.append_picture_image_node(tree, line_node, pic, img_node);
                                // [Task #864 Stage G] inline TAC picture 의 위치 등록.
                                // layout.rs 의 TAC inline branch (line ~2906) 가
                                // already_registered 체크로 중복 emit 방지하나, 기존
                                // paragraph_layout 은 picture 에 대해 register 누락
                                // → layout.rs branch 가 또 emit 하여 동일 picture 가
                                // 두 위치 (top-aligned + baseline-aligned) 에 그려짐.
                                // HWP3 sample14 에서 caption 이 duplicate image 에 가려져
                                // 보이지 않던 결함 정정.
                                tree.set_inline_shape_position(
                                    section_index,
                                    para_index,
                                    tac_ci,
                                    cell_ctx.as_ref(),
                                    x + margin_left,
                                    img_y,
                                );
                            }
                        }
                    }
                    // 인라인 Shape(글상자) 렌더링: 텍스트 흐름 순서에 맞게 배치
                    // Shape 내부의 텍스트/테두리를 직접 렌더링하고, 별도 Shape 패스에서는 스킵
                    if let Some(p) = para {
                        if let Some(Control::Shape(shape)) = p.controls.get(tac_ci) {
                            let common = shape.common();
                            let shape_h = hwpunit_to_px(shape.flow_height_hu(), self.dpi);
                            if raw_lh + 4.0 >= shape_h {
                                current_line_reserved_tac_picture_height = Some(shape_h);
                            }
                            let label_extra = tac_picture_label_extra_for_line(
                                cell_ctx.as_ref(),
                                runs_all_whitespace,
                                raw_lh,
                                current_line_reserved_tac_picture_height,
                                max_fs,
                                line_spacing_px,
                            );
                            // [#6606] 상자(도형 + 위아래 여백)를 baseline 에 앉히고 도형은
                            // 상자의 (왼쪽, 위) 여백 안쪽에 둔다 — TAC 그림(#6603)과 같은 계약.
                            let (margin_left, _, margin_top, _) =
                                tac_object_outer_margins_px(common, self.dpi);
                            let shape_y = if label_extra > 0.0 {
                                y + label_extra + margin_top
                            } else {
                                self.inline_shape_top(
                                    para,
                                    styles,
                                    line_tac_offsets,
                                    y,
                                    object_baseline,
                                    shape,
                                    bin_data_content,
                                ) + margin_top
                            };
                            // 인라인 좌표 등록 → shape_layout.rs에서 이 Shape를 스킵
                            tree.set_inline_shape_position(
                                section_index,
                                para_index,
                                tac_ci,
                                cell_ctx.as_ref(),
                                x + margin_left,
                                shape_y,
                            );
                        }
                    }
                    // 인라인 수식: 직접 EquationNode로 렌더링
                    if let Some(p) = para {
                        if let Some(Control::Equation(eq)) = p.controls.get(tac_ci) {
                            // 수식 스크립트 → AST → 레이아웃 → SVG 조각
                            let font_size_px = hwpunit_to_px(eq.font_size as i32, self.dpi);
                            let crate::renderer::equation::PaintParts {
                                layout_box,
                                color_str,
                                svg_content,
                            } = crate::renderer::equation::paint_parts(eq, self.dpi);
                            // HWP 저장 높이를 우선 사용 (한컴 조판 결과 기준)
                            let hwp_eq_h = hwpunit_to_px(
                                crate::renderer::equation::flow_height_hwp(eq) as i32,
                                self.dpi,
                            );
                            let eq_h = if hwp_eq_h > 0.0 {
                                hwp_eq_h
                            } else {
                                layout_box.height
                            };
                            let eq_baseline = crate::renderer::equation::inline_box_ascent_px(
                                eq,
                                &layout_box,
                                self.dpi,
                            );
                            // 측정한 기준선 거리로 원점을 정한다. 저장 상자 안의 빈 높이도
                            // 기준선의 일부이므로 줄 상단 clamp로 다시 덮어쓰지 않는다.
                            let eq_y = if let Some(center) = stored_equation_center {
                                // 글자의 ascent와 수식 baseline 비율은 다르다.
                                // 수식은 같은 저장 정렬점에 자기 논리 상자의 중심을 맞춘다.
                                text_y + center - eq_h * 0.5
                            } else {
                                text_y + baseline - eq_baseline
                            };
                            let inline_metrics =
                                crate::renderer::equation::inline_box::horizontal_metrics(eq);
                            let content_x = inline_metrics.content_origin_x(x, self.dpi);
                            let content_width =
                                hwpunit_to_px(inline_metrics.content_width_hwp, self.dpi);
                            let (eq_cell_idx, eq_cell_para_idx) = if let Some(ref ctx) = cell_ctx {
                                (
                                    ctx.path.first().map(|e| e.cell_index),
                                    ctx.path.first().map(|e| e.cell_para_index),
                                )
                            } else {
                                (None, None)
                            };
                            let note_ref = if cell_ctx.is_none() {
                                self.note_ref_for_endnote_equation(para_index, tac_ci)
                            } else {
                                None
                            };
                            let eq_node = RenderNode::new(
                                tree.next_id(),
                                RenderNodeType::Equation(
                                    crate::renderer::render_tree::EquationNode {
                                        svg_content,
                                        layout_box,
                                        color_str,
                                        color: eq.color,
                                        script: eq.script.clone(),
                                        font_size: font_size_px,
                                        section_index: note_ref
                                            .as_ref()
                                            .map(|r| r.section_index)
                                            .or(Some(section_index)),
                                        para_index: if let Some(ref ctx) = cell_ctx {
                                            Some(ctx.parent_para_index)
                                        } else {
                                            Some(para_index)
                                        },
                                        control_index: if let Some(ref ctx) = cell_ctx {
                                            ctx.path
                                                .first()
                                                .map(|e| e.control_index)
                                                .or(Some(tac_ci))
                                        } else {
                                            Some(tac_ci)
                                        },
                                        cell_index: eq_cell_idx,
                                        cell_para_index: eq_cell_para_idx,
                                        note_ref,
                                    },
                                ),
                                BoundingBox::new(content_x, eq_y, content_width, eq_h),
                            );
                            line_node.children.push(eq_node);
                            if let Some(borders) = &mut borders {
                                // 양쪽 바깥 여백을 포함한 실제 칸의 전진량과 글줄 높이다.
                                borders.equation(
                                    tac_ci,
                                    BoundingBox::new(x, text_y, tac_w, line_height),
                                );
                            }
                            // 인라인 좌표 등록 → shape_layout에서 이 수식을 스킵
                            tree.set_inline_shape_position(
                                section_index,
                                para_index,
                                tac_ci,
                                cell_ctx.as_ref(),
                                content_x,
                                eq_y,
                            );
                        }
                    }
                    // 인라인 TAC 표: 텍스트 흐름 위치에 직접 렌더링
                    // 표 하단 = 베이스라인 + outer_margin_bottom
                    if let (Some(p), Some(bdc)) = (para, bin_data_content) {
                        if let Some(Control::Table(t)) = p.controls.get(tac_ci) {
                            let raw_seg_width =
                                p.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
                            let seg_width = if raw_seg_width > 0 {
                                raw_seg_width
                            } else {
                                px_to_hwpunit(col_area.width, self.dpi)
                            };
                            let should_render_inline = cell_ctx.is_some()
                                || crate::renderer::height_measurer::shares_host_text_line(p, tac_ci)
                                || crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(
                                    t, seg_width, p, Some(styles),
                                );
                            let already_rendered = tree
                                .get_inline_shape_position(
                                    section_index,
                                    para_index,
                                    tac_ci,
                                    cell_ctx.as_ref(),
                                )
                                .is_some();
                            if t.common.treat_as_char && should_render_inline {
                                // [Issue #3396] 렌더 여부와 무관하게 이 줄에서 표가
                                // 문자로 취급되면 전진 폭에 outMargin 좌/우를 포함.
                                tac_table_om = (
                                    hwpunit_to_px(t.outer_margin_left as i32, self.dpi),
                                    hwpunit_to_px(t.outer_margin_right as i32, self.dpi),
                                );
                            }
                            if t.common.treat_as_char && should_render_inline && !already_rendered {
                                let table_h = hwpunit_to_px(t.common.height as i32, self.dpi);
                                let om_top = hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                                let om_bottom =
                                    hwpunit_to_px(t.outer_margin_bottom as i32, self.dpi);
                                // [#3386] 저장 lh 가 표+상하 외곽여백을 수용하는 줄
                                // (한글이 lh = h + om 으로 저장한 표 전용 줄)은 표
                                // 상단 = 줄 상단 + om_top 이 한글 실좌표다 (156678235
                                // p5: 저장 vpos+om_top == 한글 PDF 상단, 종전 baseline
                                // 하단정렬식은 om_top 을 소실해 3.8px 상향). #2220 의
                                // stored_lh_covers_om 과 동일 술어의 px 판.
                                // [#7049] `lh = h + om` 인 **표 전용 줄**만이라는 위
                                // 계약대로 양쪽을 본다. 종전 `>=` 한쪽 판정은 밴드가
                                // 줄에 **들어가기만** 하면 발동해, 한 글줄에 높이가 다른
                                // TAC 표가 둘 이상일 때 전부 `y + om_top` 이 되어
                                // **상단이 붙었다**. 한/글은 그 표들을 기준선에 앉혀
                                // 하단을 높이차의 0.15 배로 벌린다 — 한/글 2020 실측
                                // (HWPUNIT): `36384689_…화재발생종합보고서` 높이차 4708
                                // → 하단차 707 · `issue2083_hide_fill_page` 9135 → 1366
                                // · `issue2470/36382471_masked` 3126 → 467. 종전 규칙은
                                // 이 차이를 전부 0 으로 본다.
                                //
                                // 줄 높이를 정하는 가장 높은 표는 `lh == 밴드` 라 그대로
                                // 이 분기에 남고, `#3386` 의 표본(`156678235` 4쪽: 한/글
                                // 536.69 vs rhwp 537.30)도 표가 하나뿐이라 불변이다.
                                // [#7150] 같은 줄에 여러 표가 있어도 저장 lh가 자기
                                // 높이와 상하 여백의 합이면 자기 바깥여백에 앉힌다.
                                // 동반 표는 위에서 한 번 선택한 줄별 앵커를 공유한다.
                                let stored_lh_covers_om =
                                    super::stored_tac_frame::owned_body_height(
                                        t, table_h, raw_lh, styles, self.dpi, 0.2,
                                    )
                                    .is_some();
                                let table_y = if stored_lh_covers_om {
                                    y + om_top
                                } else if let Some((owner_h, owner_om_top)) = line_table_owner {
                                    // [#7150] 소유자가 `y + owner_om_top` 에 앉으면 그 상자
                                    // 하단이 `기준선 + 0.15×owner_h` 이므로 공유 기준선은
                                    // `y + owner_om_top + 0.85×owner_h` 다. 이 표를 거기에
                                    // 앉히면 `y + owner_om_top + 0.85×(owner_h − table_h)`.
                                    // 자기 여백이 들어가지 않는 것이 실측과 맞는다
                                    // (#7049 의 `21_언어_기출`: 여백 283/283 과 0/0 인 두
                                    // 상자를 한/글이 같은 y 에 놓는다).
                                    //
                                    // 저장 기준선을 쓰던 종전 식은 소유자의 om_top 을
                                    // 잃어 줄 전체가 `0.85×(om_top+om_bottom) − om_top`
                                    // 만큼 내려앉았다 — issue2470 1쪽 결재표 1.31px.
                                    super::stored_tac_frame::companion_table_top(
                                        y,
                                        owner_h,
                                        owner_om_top,
                                        table_h,
                                    )
                                } else {
                                    // [#7049] 글자처럼 취급되는 표는 글자처럼 기준선에
                                    // 앉는다 — 높이의 85% 가 기준선 위, 15% 가 아래다.
                                    // 이 레포가 이미 쓰는 비율이다(`composer/
                                    // line_breaking.rs` 가 `baseline_distance` 를
                                    // `line_height * 0.85` 로 계산한다).
                                    //
                                    // 종전 `+ om_bottom` 은 상자 하단을 기준선 바로 밑에
                                    // 붙여, 높이가 다른 표들의 하단 간격을 좁혔다.
                                    // 한/글 2020 실측 하단차(px) — 위 술어 교정과 함께:
                                    //   issue2083  121.80 → 35.20 → **16.9** (한/글 18.22)
                                    //   issue2470   41.60 → 19.40 → ** 4.9** (한/글  6.23)
                                    //   36384689    62.80 → 22.20 → ** 8.2** (한/글  9.43)
                                    let table_baseline = if centered_inline_table_baseline {
                                        object_baseline
                                    } else {
                                        baseline
                                    };
                                    // 줄이 재어 둔 기준선은 위아래 바깥 여백을 포함한 상자의
                                    // 85% 다. 표만 85% 로 앉히면 여백의 몫만큼 내려간다.
                                    let box_h = om_top + table_h + om_bottom;
                                    (text_y + table_baseline - box_h * 0.85 + om_top).max(y)
                                };
                                // [Task #2212] 셀 안 인라인 TAC 표는 외곽 셀 경로를
                                // 확장한 2단 cell_context 로 렌더해야 경로 기반 조회
                                // (get_table_cell_bboxes_by_path 등)가 내부 셀을 찾는다.
                                // table_layout 중첩 분기(:3475)와 동일한 확장 규칙 —
                                // 내부 entry 의 cell/cp 는 layout_table 셀 루프가 채운다.
                                let (nested_depth, nested_ctx) =
                                    inline_table_context::child_context(cell_ctx.as_ref(), tac_ci);
                                self.layout_table(
                                    tree,
                                    col_node,
                                    t,
                                    section_index,
                                    styles,
                                    0,
                                    col_area,
                                    table_y,
                                    bdc,
                                    None,
                                    nested_depth,
                                    Some((para_index, tac_ci)),
                                    alignment,
                                    nested_ctx,
                                    0.0,
                                    0.0,
                                    Some(x + tac_table_om.0),
                                    None,
                                    None,
                                    None,
                                    false,
                                    false,
                                    0.0,
                                    None,
                                    Self::standalone_table_char_border_fill(Some(p), t, styles),
                                );
                                // 스킵 마커 등록 (별도 Table PageItem에서 중복 렌더 방지)
                                tree.set_inline_shape_position(
                                    section_index,
                                    para_index,
                                    tac_ci,
                                    cell_ctx.as_ref(),
                                    x + tac_table_om.0,
                                    table_y,
                                );
                            }
                        }
                    }
                    // 인라인 양식 개체 렌더링
                    if let Some(p) = para {
                        if let Some(Control::Form(f)) = p.controls.get(tac_ci) {
                            let form_h = hwpunit_to_px(f.height as i32, self.dpi);
                            let form_y = (text_y + baseline - form_h).max(y);
                            // 셀 내부인 경우 cell_location 채우기 — 빈 경로면 None
                            let cell_location = cell_ctx.as_ref().and_then(|ctx| {
                                ctx.path.first().map(|e| {
                                    (
                                        ctx.parent_para_index,
                                        e.control_index,
                                        e.cell_index,
                                        e.cell_para_index,
                                    )
                                })
                            });
                            let form_node = RenderNode::new(
                                tree.next_id(),
                                RenderNodeType::FormObject(FormObjectNode {
                                    form_type: f.form_type,
                                    caption: f.caption.clone(),
                                    text: f.text.clone(),
                                    display_text: FormObjectNode::form_display_text(f),
                                    appearance:
                                        crate::renderer::form_appearance::FormAppearance::resolve(
                                            f,
                                            styles,
                                            run.char_style_id,
                                            self.dpi,
                                        ),
                                    fore_color: form_color_to_css(f.fore_color),
                                    back_color: form_color_to_css(f.back_color),
                                    value: f.value,
                                    enabled: f.enabled,
                                    section_index,
                                    para_index,
                                    control_index: tac_ci,
                                    name: f.name.clone(),
                                    cell_location,
                                }),
                                BoundingBox::new(x, form_y, tac_w, form_h),
                            );
                            line_node.children.push(form_node);
                        }
                    }
                    // tac 폭만큼 x 전진 (+ TAC 표 outMargin 좌/우 — Issue #3396)
                    x += tac_w + tac_table_om.0 + tac_table_om.1;
                    sub_char_offset += 1;
                    // 다음 서식 런도 TAC가 차지한 논리 캐럿 한 칸을 이어받는다.
                    char_offset += 1;
                    emitted_inline_slots += 1;
                    seg_start = tac_rel;
                }

                // 마지막 tac 이후 텍스트 세그먼트 렌더링
                let remaining: String = run_chars[seg_start..].iter().collect();
                if !remaining.is_empty() {
                    let mut seg_style = text_style.for_source_text_fragment(seg_start, &run_chars);
                    // 상위 런의 리더를 상속하지 않고, 탭을 소유한 조각에서 다시 계산한다.
                    seg_style.tab_leaders.clear();
                    seg_style.line_x_offset = x - col_area.x - tab_origin_shift;
                    let seg_display = run.display_for_model_range(seg_start, run_chars.len());
                    let metric_text = crate::renderer::composer::display_projection_metric_text(
                        &remaining,
                        seg_display.as_deref().unwrap_or(&remaining),
                        run.literal_soft_hyphen,
                    );
                    // 인라인 개체를 통과한 뒤 실제 탭을 소유한 조각의 원점과
                    // 저장 전진을 함께 사용한다. 런의 시작점은 개체 앞일 수 있다.
                    if has_tabs && TextRunNode::ends_with_alignment_tab(&remaining) {
                        let tab_count = remaining.chars().filter(|c| *c == '\t').count();
                        if tab_count > 0 {
                            pending_right_tab_render = resolve_last_tab_pending(
                                metric_text,
                                tab_count - 1,
                                &seg_style.inline_tabs,
                                &seg_style,
                                &tab_stops,
                                tab_width,
                                auto_tab_right,
                                available_width,
                            );
                        }
                    }
                    if has_tabs && remaining.contains('\t') {
                        let positions = compute_char_positions(metric_text, &seg_style);
                        seg_style.tab_leaders = extract_tab_leaders_with_extended(
                            metric_text,
                            &positions,
                            &seg_style,
                            &composed.tab_extended[inline_tab_cursor_render
                                .saturating_add(
                                    run_chars
                                        .iter()
                                        .take(seg_start)
                                        .filter(|c| **c == '\t')
                                        .count(),
                                )
                                .min(composed.tab_extended.len())..],
                        );
                    }
                    let seg_w = if seg_display.is_some() {
                        estimate_text_width_exact(metric_text, &seg_style)
                    } else {
                        estimate_text_width(&remaining, &seg_style)
                    };
                    let trailing_space_count =
                        line_trailing_space_by_run[run_idx].min(remaining.chars().count());
                    let (seg_w, seg_layout_positions) = emitted_run_layout_positions(
                        kerning_layout_session,
                        ExactFontSlot::new(run.char_style_id, run.lang_index),
                        seg_display.as_deref().unwrap_or(&remaining),
                        &seg_style,
                        seg_w - extra_word_sp * trailing_space_count as f64,
                        trailing_space_count,
                        leading_space_ownership.in_fragment(run_idx, seg_start, run_chars.len()),
                        run.char_overlap.is_none()
                            && seg_display.is_none()
                            && !remaining
                                .chars()
                                .any(|character| matches!(character, '\t' | '\n' | '\r')),
                    );
                    {
                        let sub_run_id = tree.next_id();
                        let sub_run_node = RenderNode::new(
                            sub_run_id,
                            RenderNodeType::TextRun(TextRunNode {
                                text: remaining,
                                style: seg_style,
                                char_shape_id: Some(run.char_style_id),
                                para_shape_id: Some(composed.para_style_id),
                                section_index: Some(section_index),
                                para_index: Some(para_index),
                                char_start: Some(sub_char_offset),
                                cell_context: cell_ctx.clone(),
                                is_para_end: is_last_run,
                                is_line_break_end: is_line_break,
                                rotation: 0.0,
                                is_vertical: false,
                                char_overlap: run.char_overlap.clone(),
                                border_fill_id: run_border_fill_id,
                                baseline,
                                field_marker: FieldMarkerType::None,
                                layout_positions: seg_layout_positions,
                                display_text: seg_display,
                            }),
                            BoundingBox::new(x, text_y, seg_w, line_height),
                        );
                        line_node.children.push(sub_run_node);
                    }
                    if let Some(borders) = &mut borders {
                        borders.push(
                            run_border_fill_id,
                            BoundingBox::new(x, text_y, seg_w, line_height),
                        );
                    }
                    x += seg_w;
                } else if is_last_run {
                    // 마지막 run이 tac로 끝나는 경우: 빈 TextRun으로 is_para_end 표시
                    let mut seg_style = text_style.for_source_text_fragment(seg_start, &run_chars);
                    // 상위 런의 리더를 상속하지 않고, 탭을 소유한 조각에서 다시 계산한다.
                    seg_style.tab_leaders.clear();
                    seg_style.line_x_offset = x - col_area.x - tab_origin_shift;
                    let sub_run_id = tree.next_id();
                    let sub_run_node = RenderNode::new(
                        sub_run_id,
                        RenderNodeType::TextRun(TextRunNode {
                            text: String::new(),
                            style: seg_style,
                            char_shape_id: Some(run.char_style_id),
                            para_shape_id: Some(composed.para_style_id),
                            section_index: Some(section_index),
                            para_index: Some(para_index),
                            char_start: Some(sub_char_offset),
                            cell_context: cell_ctx.clone(),
                            is_para_end: true,
                            is_line_break_end: is_line_break,
                            rotation: 0.0,
                            is_vertical: false,
                            char_overlap: None,
                            border_fill_id: 0,
                            baseline,
                            field_marker: FieldMarkerType::None,
                            layout_positions: None,
                            display_text: None,
                        }),
                        BoundingBox::new(x, text_y, 0.0, line_height),
                    );
                    line_node.children.push(sub_run_node);
                }
                // x는 이미 sub-run 루프에서 갱신됨 (x += full_width 생략)
            }

            char_offset += run_char_count;
            run_char_pos = run_char_end;
            inline_tab_cursor_render += run.text.chars().filter(|c| *c == '\t').count();
            // 필드 마커는 원문 축을 쓰므로 방출한 주석·TAC 논리 칸을 제외한다.
            char_x_map.push((char_offset - emitted_inline_slots, x));
        }
        if let Some(borders) = borders {
            borders.finish(tree, line_node, baseline);
        }
        RunEmitState {
            x,
            y,
            char_offset,
            emitted_inline_slots,
            run_char_pos,
            inline_tab_cursor_render,
            pending_right_tab_render,
            pending_right_leader_digit_render,
            current_line_reserved_tac_picture_height,
        }
    }

    /// [#10202] 그림이 놓인 줄의 하강은 공유하지만, 밑줄 모양은 그림 제어가 소유한다.
    /// 앞뒤 글자와 서식이 다를 수 있으므로 가시 글자 위치로 서식을 조회하지 않는다.
    fn apply_line_object_underlines(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        baseline_y: f64,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        picture_slots: &std::cell::OnceCell<Vec<u32>>,
    ) {
        // 글자 사이·줄 끝·그림 전용 줄 모두 배치를 마친 같은 줄의 그림을 사용한다.
        // 저장 LineSeg가 없는 재조판에서도 실제 그림 끝이 줄 아래 공간을 결정한다.
        let pictures: Vec<_> = line_node
            .children
            .iter()
            .filter_map(|child| {
                let RenderNodeType::Image(image) = &child.node_type else {
                    return None;
                };
                let ci = image.control_index?;
                match para.controls.get(ci)? {
                    Control::Picture(pic) if pic.common.treat_as_char => Some((ci, child.bbox)),
                    _ => None,
                }
            })
            .collect();
        if pictures.is_empty() {
            return;
        }
        let descent = pictures
            .iter()
            .map(|(_, bbox)| bbox.y + bbox.height - baseline_y)
            .fold(0.0, f64::max);
        let slots = picture_slots.get_or_init(|| para.control_utf16_positions());
        for child in &mut line_node.children {
            if let RenderNodeType::TextRun(run) = &mut child.node_type {
                if run.style.underline == UnderlineType::Bottom {
                    run.style.underline_line_descent = Some(descent);
                }
            }
        }
        for (ci, bbox) in pictures {
            let Some(&raw) = slots.get(ci) else { continue };
            let id = crate::renderer::composer::find_active_char_shape(&para.char_shapes, raw);
            self.emit_picture_underline(
                tree,
                line_node,
                bbox,
                baseline_y,
                descent,
                resolved_to_text_style(styles, id, 0),
            );
        }
    }

    /// 표의 전부·일부 출력에서 셀이 나중에 그리는 인라인 그림도 최종 잉크 영역을 쓴다.
    /// 글줄에서 이미 그린 그림은 호출자가 배치 기록으로 제외한다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn layout_cell_inline_picture(
        &self,
        tree: &mut PageLayoutContext,
        cell_node: &mut RenderNode,
        pic: &crate::model::image::Picture,
        area: &LayoutRect,
        bin_data_content: &[BinDataContent],
        section_index: usize,
        ctrl_idx: usize,
        cell_ctx: Option<&CellContext>,
        styles: &ResolvedStyleSet,
        para: &Paragraph,
        picture_slots: &std::cell::OnceCell<Vec<u32>>,
    ) {
        let start = cell_node.children.len();
        self.layout_picture(
            tree,
            cell_node,
            pic,
            area,
            bin_data_content,
            Alignment::Left,
            Some(section_index),
            cell_ctx.map(|c| c.parent_para_index),
            Some(ctrl_idx),
            cell_ctx,
            styles,
        );
        let Some(bbox) =
            cell_node.children[start..]
                .iter()
                .find_map(|node| match &node.node_type {
                    RenderNodeType::Image(img) if img.control_index == Some(ctrl_idx) => {
                        Some(node.bbox)
                    }
                    _ => None,
                })
        else {
            return;
        };
        let slots = picture_slots.get_or_init(|| para.control_utf16_positions());
        let Some(&raw) = slots.get(ctrl_idx) else {
            return;
        };
        let id = crate::renderer::composer::find_active_char_shape(&para.char_shapes, raw);
        let alignment = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0, |s| s.vertical_alignment);
        let ascent =
            bbox.height * crate::renderer::composer::inline_picture_ascent_ratio(alignment);
        self.emit_picture_underline(
            tree,
            cell_node,
            bbox,
            bbox.y + ascent,
            bbox.height - ascent,
            resolved_to_text_style(styles, id, 0),
        );
    }

    /// 글자처럼 놓인 표도 제어 문자의 글자 모양이 아래 밑줄이면 한/글이 줄을 긋는다.
    /// 줄은 바깥여백까지의 폭(줄 영역 안)에, 표 아래 끝과 아래 바깥여백 끝의 가운데에
    /// 놓인다(한/글 2020 Print: docs 02841 11·12쪽 여백 0, 07017 39쪽 여백 141HU;
    /// docs 826 1쪽). 빈 문단의 표와 글 사이 표를 가르지 않고 표 제어의 모양만 본다.
    pub(super) fn emit_inline_table_underline(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        first_child: usize,
        para: &Paragraph,
        control_index: usize,
        area: &LayoutRect,
        styles: &ResolvedStyleSet,
    ) {
        let Some(Control::Table(table)) = para.controls.get(control_index) else {
            return;
        };
        if !table.common.treat_as_char {
            return;
        }
        let Some(&raw) = para.control_utf16_positions().get(control_index) else {
            return;
        };
        let id = crate::renderer::composer::find_active_char_shape(&para.char_shapes, raw);
        let style = resolved_to_text_style(styles, id, 0);
        if style.underline != UnderlineType::Bottom {
            return;
        }
        let Some(bbox) = parent.children.get(first_child..).and_then(|added| {
            added.iter().find_map(|node| match &node.node_type {
                RenderNodeType::Table(owner)
                    if owner.control_index == Some(control_index)
                        && owner.cell_context.is_none() =>
                {
                    Some(node.bbox)
                }
                _ => None,
            })
        }) else {
            return;
        };
        let margin = |value: i16| hwpunit_to_px(i32::from(value), self.dpi);
        let left = (bbox.x - margin(table.outer_margin_left)).max(area.x);
        let right =
            (bbox.x + bbox.width + margin(table.outer_margin_right)).min(area.x + area.width);
        let center = bbox.y + bbox.height + margin(table.outer_margin_bottom) / 2.0;
        let size = style.font_size;
        self.emit_picture_underline(
            tree,
            parent,
            BoundingBox::new(left, bbox.y, right - left, bbox.height),
            center - size * crate::renderer::text_decoration::UNDERLINE_BASELINE_RATIO,
            0.0,
            style,
        );
    }

    fn emit_picture_underline(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        bbox: BoundingBox,
        baseline_y: f64,
        descent: f64,
        mut style: TextStyle,
    ) {
        use crate::renderer::text_decoration::{
            bottom_underline_offset, bottom_underline_shift, underline_geometry,
            underline_multi_lines,
        };
        let (left, width) = (bbox.x, bbox.width);
        let size = style.font_size;
        if style.underline != UnderlineType::Bottom
            || !size.is_finite()
            || size <= 0.0
            || !width.is_finite()
            || width <= 0.0
        {
            return;
        }
        style.underline_line_descent = Some(descent);
        let mut stroke = |offset: f64, thickness: f64, dash, dash_pattern| {
            let y = baseline_y + offset;
            let line_style = LineStyle {
                color: style.underline_color,
                width: thickness,
                dash,
                dash_pattern,
                preserve_fractional_position: true,
                ..Default::default()
            };
            parent.children.push(RenderNode::new(
                tree.next_id(),
                RenderNodeType::Line(LineNode::new(left, y, left + width, y, line_style)),
                BoundingBox::new(left, y - thickness / 2.0, width, thickness),
            ));
        };
        if let Some(multi) = underline_multi_lines(style.underline_shape) {
            let shift = bottom_underline_shift(&style, size);
            for &(offset, thickness) in multi {
                stroke(
                    size * offset + shift,
                    size * thickness,
                    StrokeDash::Solid,
                    None,
                );
            }
        } else if let Some(geometry) = underline_geometry(&style, size) {
            for band in geometry.strokes {
                stroke(band.offset, band.width, StrokeDash::Solid, Some(band.dash));
            }
        } else {
            let dash = match style.underline_shape {
                6 => StrokeDash::Dot,
                _ => StrokeDash::Solid,
            };
            stroke(
                bottom_underline_offset(&style, size),
                size * 0.04,
                dash,
                None,
            );
        }
    }

    /// [#1925 추출] ClickHere 필드 처리(안내문, [누름틀 시작/끝] 조판부호 마커)와
    /// 책갈피 조판부호 마커. char_x_map 보간으로 필드 위치의 x 좌표를 계산해
    /// 마커 노드를 삽입하고, 마커 폭만큼 기존 노드를 오른쪽으로 shift 한다.
    /// 반환값 accumulated_shift 는 caller 가 라인 커서 x 에 가산한다.
    #[allow(clippy::too_many_arguments)]
    fn layout_click_here_and_bookmark_markers(
        &self,
        tree: &mut PageLayoutContext,
        line_node: &mut RenderNode,
        p: &Paragraph,
        comp_line: &crate::renderer::composer::ComposedLine,
        char_x_map: &[(usize, f64)],
        styles: &ResolvedStyleSet,
        para_style_id: u16,
        section_index: usize,
        para_index: usize,
        cell_ctx: &Option<CellContext>,
        line_char_end: usize,
        // [#6111] 다음 줄이 이 줄의 끝 문자에서 시작하는가. 그렇다면 그 경계
        // 문자에 걸린 누름틀은 **다음 줄**이 소유한다 — 같은 파일의 TAC 계약
        // (`next_line_starts_at_run_end`)과 같은 규칙이다.
        next_line_starts_at_line_end: bool,
        x: f64,
        y: f64,
        line_height: f64,
        baseline: f64,
    ) -> f64 {
        // line_char_end: 파라미터로 수령 (원본: char_offset)
        let line_char_start = comp_line.char_start;
        let active = self.active_field.borrow();
        let ctrl_codes = self.show_control_codes.get();

        // Split the visible run at the empty field's source boundary. A field
        // inserted into the middle of one style run still owns a distinct
        // insertion position, even when its source text has zero length.
        let logical_starts = crate::renderer::inline_flow::text_logical_starts(p);
        let mut boundaries: Vec<_> = p
            .field_ranges
            .iter()
            .filter_map(|range| {
                let Control::Field(field) = p.controls.get(range.control_idx)? else {
                    return None;
                };
                (field.field_type == crate::model::control::FieldType::ClickHere
                    && range.start_char_idx == range.end_char_idx
                    && range.start_char_idx >= line_char_start
                    && range.start_char_idx < line_char_end)
                    .then(|| logical_starts.get(range.start_char_idx).copied())
                    .flatten()
            })
            .collect();
        boundaries.sort_unstable();
        boundaries.dedup();
        for &boundary in &boundaries {
            let Some(index) = line_node.children.iter().position(|child| {
                matches!(&child.node_type, RenderNodeType::TextRun(run)
                    if run.char_start.is_some_and(|start| start < boundary
                        && boundary < start + run.logical_char_count())
                        && run.display_text.is_none() && run.char_overlap.is_none()
                        && !run.is_vertical && run.rotation == 0.0)
            }) else {
                continue;
            };
            let node = &mut line_node.children[index];
            let RenderNodeType::TextRun(run) = &node.node_type else {
                continue;
            };
            let start = run.char_start.expect("matched source run");
            let split = boundary - start;
            let chars: Vec<_> = run.text.chars().collect();
            let positions = run.replay_positions_for(&run.text).into_owned();
            if split >= chars.len()
                || positions.len() != chars.len() + 1
                || !(0.0..=node.bbox.width).contains(&positions[split])
            {
                continue;
            }
            let advance = positions[split];
            let mut right = node.clone();
            right.id = tree.next_id();
            right.bbox.x += advance;
            right.bbox.width -= advance;
            let RenderNodeType::TextRun(right_run) = &mut right.node_type else {
                continue;
            };
            right_run.text = chars[split..].iter().collect();
            right_run.char_start = Some(boundary);
            right_run.style = run.style.for_source_text_fragment(split, &chars);
            right_run.layout_positions =
                Some(positions[split..].iter().map(|x| x - advance).collect());
            let RenderNodeType::TextRun(left_run) = &mut node.node_type else {
                continue;
            };
            left_run.text = chars[..split].iter().collect();
            left_run.layout_positions = Some(positions[..=split].to_vec());
            left_run.is_para_end = false;
            left_run.is_line_break_end = false;
            node.bbox.width = advance;
            line_node.children.insert(index + 1, right);
        }

        // char_x_map에서 특정 char_idx에 해당하는 x 좌표를 보간 계산
        let find_x_for_char = |target: usize| -> f64 {
            if let Some(logical) = logical_starts
                .get(target)
                .filter(|logical| boundaries.contains(logical))
            {
                if let Some(node) = line_node.children.iter().find(|child| {
                    matches!(&child.node_type, RenderNodeType::TextRun(run)
                        if run.char_start == Some(*logical) && !run.text.is_empty())
                }) {
                    return node.bbox.x;
                }
            }
            for i in 0..char_x_map.len().saturating_sub(1) {
                let (c0, x0) = char_x_map[i];
                let (c1, x1) = char_x_map[i + 1];
                if target >= c0 && target <= c1 {
                    if c1 == c0 {
                        return x0;
                    }
                    let ratio = (target - c0) as f64 / (c1 - c0) as f64;
                    return x0 + ratio * (x1 - x0);
                }
            }
            char_x_map.last().map(|&(_, xv)| xv).unwrap_or(x)
        };

        // 마커 삽입 정보 수집 (오른쪽→왼쪽 순으로 shift 처리)
        struct MarkerInsert {
            marker_x: f64,
            marker_w: f64,
            node: RenderNode,
            continuation: Vec<RenderNode>,
        }
        let mut markers: Vec<MarkerInsert> = Vec::new();
        let mut guide_alignment_width = 0.0;
        // [#6111] 접힌 안내문의 둘째 조각부터는 마커 shift 대상이 아니다 —
        // shift 를 끝낸 뒤 원래 x 그대로 얹는다.
        let mut wrapped_guide_overlays: Vec<RenderNode> = Vec::new();

        for fr in &p.field_ranges {
            if let Some(Control::Field(field)) = p.controls.get(fr.control_idx) {
                if field.field_type != crate::model::control::FieldType::ClickHere {
                    continue;
                }
                let is_empty = fr.start_char_idx == fr.end_char_idx;
                // [#6111] 줄 경계 문자에 걸린 누름틀은 **다음 줄**이 소유한다.
                //
                // 줄 끝 문자는 다음 줄의 시작 문자이기도 해서, 두 줄이 같은
                // 누름틀을 각자 그렸다 — 56345 7쪽은 빈 누름틀 안내문이 두 줄에
                // 중복되고, 그중 앞 줄은 **배분 정렬된 줄의 마지막 문자**라
                // char_x_map 이 본문 우단(718.6px)을 돌려줘 안내문이 쪽 밖으로
                // 나갔다. 같은 파일의 TAC 계약(`next_line_starts_at_run_end`)과
                // 같은 규칙으로 앞 줄의 소유권을 넘긴다.
                let owns_boundary = !next_line_starts_at_line_end;
                let start_in_line = fr.start_char_idx >= line_char_start
                    && (fr.start_char_idx < line_char_end
                        || (fr.start_char_idx == line_char_end && owns_boundary));
                let end_in_line = fr.end_char_idx >= line_char_start
                    && (fr.end_char_idx < line_char_end
                        || (fr.end_char_idx == line_char_end && owns_boundary));

                if !start_in_line && !end_in_line {
                    continue;
                }

                let is_active = if let Some((af_sec, af_para, af_ctrl, ref af_cell)) = *active {
                    let host_para = cell_ctx
                        .as_ref()
                        .map_or(para_index, |ctx| ctx.parent_para_index);
                    if af_sec != section_index || af_para != host_para || af_ctrl != fr.control_idx
                    {
                        false
                    } else {
                        // cell_path 전체 일치 확인
                        match (af_cell, cell_ctx) {
                            (None, None) => true,
                            (Some(af_path), Some(ctx)) => {
                                // 중간 셀 문단까지 같아야 같은 위치의 중첩 표를 구분한다.
                                af_path.len() == ctx.path.len()
                                    && af_path.iter().zip(ctx.path.iter()).all(
                                        |(&(ac, ax, ap), entry)| {
                                            ac == entry.control_index
                                                && ax == entry.cell_index
                                                && ap == entry.cell_para_index
                                        },
                                    )
                            }
                            _ => false,
                        }
                    }
                } else {
                    false
                };

                let base_run = comp_line.runs.last().or(comp_line.runs.first());
                let base_style = if let Some(run) = base_run {
                    run.text_style(styles)
                } else {
                    paragraph_active_text_style(styles, Some(p), line_char_start).0
                };

                // [누름틀 시작] 마커 — fr.start_char_idx 위치에 삽입
                if ctrl_codes && start_in_line {
                    let mut marker_style = base_style.clone();
                    marker_style.color = 0x0066CC; // BGR: 주황색 (#CC6600)
                    marker_style.font_size *= 0.55;
                    let marker_text = "[누름틀 시작]";
                    let marker_w = estimate_text_width(marker_text, &marker_style);
                    let marker_x = find_x_for_char(fr.start_char_idx);
                    let m_id = tree.next_id();
                    let m_node = RenderNode::new(
                        m_id,
                        RenderNodeType::TextRun(TextRunNode {
                            text: marker_text.to_string(),
                            style: marker_style,
                            char_shape_id: None,
                            para_shape_id: Some(para_style_id),
                            section_index: Some(section_index),
                            para_index: Some(para_index),
                            char_start: None,
                            cell_context: cell_ctx.clone(),
                            is_para_end: false,
                            is_line_break_end: false,
                            rotation: 0.0,
                            is_vertical: false,
                            char_overlap: None,
                            border_fill_id: 0,
                            baseline,
                            field_marker: FieldMarkerType::FieldBegin,
                            layout_positions: None,
                            display_text: None,
                        }),
                        BoundingBox::new(marker_x, y, marker_w, line_height),
                    );
                    markers.push(MarkerInsert {
                        marker_x,
                        marker_w,
                        node: m_node,
                        continuation: Vec::new(),
                    });
                }

                // 빈 필드 커서 앵커: getCursorRect가 필드 시작 위치를 찾을 수 있도록
                // char_start를 설정한 zero-width 노드 삽입
                if is_empty && start_in_line {
                    let anchor_x = find_x_for_char(fr.start_char_idx);
                    let anchor_id = tree.next_id();
                    let anchor_node = RenderNode::new(
                        anchor_id,
                        RenderNodeType::TextRun(TextRunNode {
                            text: String::new(),
                            style: base_style.clone(),
                            char_shape_id: None,
                            para_shape_id: Some(para_style_id),
                            section_index: Some(section_index),
                            para_index: Some(para_index),
                            char_start: Some(fr.start_char_idx),
                            cell_context: cell_ctx.clone(),
                            is_para_end: false,
                            is_line_break_end: false,
                            rotation: 0.0,
                            is_vertical: false,
                            char_overlap: None,
                            border_fill_id: 0,
                            baseline,
                            field_marker: FieldMarkerType::None,
                            layout_positions: None,
                            display_text: None,
                        }),
                        BoundingBox::new(anchor_x, y, 0.0, line_height),
                    );
                    markers.push(MarkerInsert {
                        marker_x: anchor_x,
                        marker_w: 0.0,
                        node: anchor_node,
                        continuation: Vec::new(),
                    });
                }

                // 빈 필드 안내문 (활성 필드가 아닐 때만)
                if is_empty && !is_active && start_in_line {
                    if let Some(guide) = field.guide_text() {
                        let mut guide_style = base_style.clone();
                        guide_style.color = 0x0000FF; // BGR: 빨간색
                        guide_style.italic = true;
                        // 안내문은 [누름틀 시작] 마커 뒤에 위치
                        let guide_x = find_x_for_char(fr.start_char_idx);
                        // [#6111] 긴 안내문을 한 줄로 그리면 본문·용지 밖까지 나간다
                        // (56345 7쪽: 49자 안내문이 x 93.7 → 943.7px, 용지 폭 794).
                        // 한글 편집기는 안내문을 누름틀 줄 상자 안에서 접는다. 안내문은
                        // 흐름에 영향이 없는 편집 전용 표시라(아래 `with_editor_only`),
                        // 접힌 뒤 줄들은 순수 오버레이로 아래에 쌓는다 — 첫 조각만
                        // 마커 shift 폭에 계상한다.
                        //
                        // [#6862] **칸 안도 접는다.** `#6111` 은 "셀은 가용 폭 기준이
                        // 다르므로 종전대로 한 줄"로 남겼는데, 그 기준은 이미 손에 있다 —
                        // **이 줄의 상자**(`line_node.bbox`)가 칸 안여백까지 반영한 텍스트
                        // 상자다. 2249811 1쪽은 안내문이 전부 표 칸 안이라 그 예외가
                        // 그대로 증상이 됐다(용지 밖 352.8px).
                        //
                        // ⚠ 본문 갈래는 종전 기준(`current_body_area`)을 그대로 둔다 —
                        // `#6111` 의 확정 핀이 그 값으로 잠겨 있다.
                        let (body_x, _, body_w, _) = self.current_body_area.get();
                        let line_right = line_node.bbox.x + line_node.bbox.width;
                        // [#6862] **빈 줄에서는 안내문 자신이 그 줄의 내용이다.**
                        //
                        // 빈 누름틀 줄은 글자 폭이 0 이라 `find_x_for_char` 가 돌려주는
                        // 것은 **정렬 앵커**(가운데 정렬이면 줄 중앙)다. 안내문을 거기서
                        // 오른쪽으로 그리면 통째로 폭의 절반만큼 밀린다.
                        //
                        // ```text
                        //   칸 286.9..670.1  중앙 478.5   안내문 폭 668.0
                        //     종전 시작 478.5           = 중앙 (폭을 안 뺐다)
                        //     정상 시작 478.5 − 334.0   = 144.5
                        // ```
                        //
                        // 줄에 보이는 글자가 있으면 그 앵커는 실제 글자 자리이므로
                        // 건드리지 않는다.
                        let line_has_visible_text =
                            comp_line.runs.iter().any(|run| !run.text.trim().is_empty());
                        let guide_alignment = styles
                            .para_styles
                            .get(para_style_id as usize)
                            .map(|style| style.alignment);
                        let guide_owns_the_line = !line_has_visible_text
                            && line_node.bbox.width > 0.0
                            && matches!(
                                guide_alignment,
                                Some(Alignment::Center) | Some(Alignment::Right)
                            );
                        let wrap_limit = if guide_owns_the_line {
                            line_node.bbox.width
                        } else if cell_ctx.is_none() && body_w > 0.0 {
                            (body_x + body_w - guide_x).max(0.0)
                        } else if line_right > guide_x {
                            line_right - guide_x
                        } else {
                            0.0
                        };
                        let cell_guide_flow = cell_ctx.is_some() && self.show_editor_visuals.get();
                        let mut guide_chunks =
                            split_guide_text_to_width(guide, &guide_style, wrap_limit);
                        if cell_guide_flow && guide_chunks.len() > 1 {
                            let first = guide_chunks[0];
                            guide_chunks.truncate(1);
                            guide_chunks.extend(split_guide_text_to_width(
                                &guide[first.len()..],
                                &guide_style,
                                line_node.bbox.width,
                            ));
                        }
                        let guide_width = guide_chunks
                            .first()
                            .map(|chunk| estimate_text_width(chunk, &guide_style))
                            .unwrap_or(0.0);
                        let guide_x = if guide_owns_the_line {
                            match guide_alignment {
                                Some(Alignment::Right) => {
                                    (line_right - guide_width).max(line_node.bbox.x)
                                }
                                _ => (line_node.bbox.x
                                    + (line_node.bbox.width - guide_width) / 2.0)
                                    .max(line_node.bbox.x),
                            }
                        } else {
                            guide_x
                        };
                        let mut continuation = Vec::new();
                        for (idx, chunk) in guide_chunks.iter().enumerate().skip(1) {
                            let extra_id = tree.next_id();
                            let extra = RenderNode::new(
                                extra_id,
                                RenderNodeType::TextRun(TextRunNode {
                                    text: (*chunk).to_string(),
                                    style: guide_style.clone(),
                                    char_shape_id: None,
                                    para_shape_id: Some(para_style_id),
                                    section_index: Some(section_index),
                                    para_index: Some(para_index),
                                    char_start: None,
                                    cell_context: cell_ctx.clone(),
                                    is_para_end: false,
                                    is_line_break_end: false,
                                    rotation: 0.0,
                                    is_vertical: false,
                                    char_overlap: None,
                                    border_fill_id: 0,
                                    baseline,
                                    field_marker: FieldMarkerType::None,
                                    layout_positions: None,
                                    display_text: None,
                                }),
                                BoundingBox::new(
                                    if cell_guide_flow {
                                        line_node.bbox.x
                                    } else {
                                        guide_x
                                    },
                                    y + line_height * idx as f64,
                                    estimate_text_width(chunk, &guide_style),
                                    line_height,
                                ),
                            )
                            .with_editor_only();
                            if cell_guide_flow {
                                continuation.push(extra);
                            } else {
                                wrapped_guide_overlays.push(extra);
                            }
                        }
                        let guide = guide_chunks.first().copied().unwrap_or(guide);
                        let guide_id = tree.next_id();
                        let guide_node = RenderNode::new(
                            guide_id,
                            RenderNodeType::TextRun(TextRunNode {
                                text: guide.to_string(),
                                style: guide_style,
                                char_shape_id: None,
                                para_shape_id: Some(para_style_id),
                                section_index: Some(section_index),
                                para_index: Some(para_index),
                                char_start: None,
                                cell_context: cell_ctx.clone(),
                                is_para_end: false,
                                is_line_break_end: false,
                                rotation: 0.0,
                                is_vertical: false,
                                char_overlap: None,
                                border_fill_id: 0,
                                baseline,
                                field_marker: FieldMarkerType::None,
                                layout_positions: None,
                                display_text: None,
                            }),
                            BoundingBox::new(guide_x, y, guide_width, line_height),
                        );
                        // [#3375] 안내문은 한컴 편집 화면에서만 보이고 인쇄·PDF 에는 나가지
                        // 않는다. 그림 미지정 placeholder(#2225)와 같은 계약이라 같은
                        // `editor_only` 표시를 쓴다 — 흐름 폭에는 영향이 없으므로(별도 마커
                        // 노드) 쪽수·줄바꿈은 프로필과 무관하게 동일하다.
                        let guide_node = guide_node.with_editor_only();
                        guide_alignment_width += guide_width;
                        markers.push(MarkerInsert {
                            marker_x: guide_x,
                            marker_w: guide_width,
                            node: guide_node,
                            continuation,
                        });
                    }
                }

                // [누름틀 끝] 마커 — fr.end_char_idx 위치에 삽입
                if ctrl_codes && end_in_line {
                    let mut marker_style = base_style.clone();
                    marker_style.color = 0x0066CC; // BGR: 주황색
                    marker_style.font_size *= 0.55;
                    let marker_text = "[누름틀 끝]";
                    let marker_w = estimate_text_width(marker_text, &marker_style);
                    let marker_x = find_x_for_char(fr.end_char_idx);
                    let m_id = tree.next_id();
                    let m_node = RenderNode::new(
                        m_id,
                        RenderNodeType::TextRun(TextRunNode {
                            text: marker_text.to_string(),
                            style: marker_style,
                            char_shape_id: None,
                            para_shape_id: Some(para_style_id),
                            section_index: Some(section_index),
                            para_index: Some(para_index),
                            char_start: None,
                            cell_context: cell_ctx.clone(),
                            is_para_end: false,
                            is_line_break_end: false,
                            rotation: 0.0,
                            is_vertical: false,
                            char_overlap: None,
                            border_fill_id: 0,
                            baseline,
                            field_marker: FieldMarkerType::FieldEnd,
                            layout_positions: None,
                            display_text: None,
                        }),
                        BoundingBox::new(marker_x, y, marker_w, line_height),
                    );
                    markers.push(MarkerInsert {
                        marker_x,
                        marker_w,
                        node: m_node,
                        continuation: Vec::new(),
                    });
                }
            }
        }

        // 책갈피 조판부호 마커
        if ctrl_codes {
            let ctrl_positions = p.logical_control_positions();
            for (ci, ctrl) in p.controls.iter().enumerate() {
                if let Control::Bookmark(_bm) = ctrl {
                    let char_pos = ctrl_positions.get(ci).copied().unwrap_or(0);
                    if char_pos >= line_char_start && char_pos <= line_char_end {
                        let base_run = comp_line.runs.last().or(comp_line.runs.first());
                        let bm_base_style = if let Some(run) = base_run {
                            run.text_style(styles)
                        } else {
                            resolved_to_text_style(styles, 0, 0)
                        };
                        let mut marker_style = bm_base_style;
                        marker_style.color = 0x0000FF; // BGR: 빨간색 (#FF0000)
                        marker_style.font_size *= 0.55;
                        let marker_text = "[책갈피]".to_string();
                        let marker_w = estimate_text_width(&marker_text, &marker_style);
                        let marker_x = find_x_for_char(char_pos);
                        let m_id = tree.next_id();
                        let m_node = RenderNode::new(
                            m_id,
                            RenderNodeType::TextRun(TextRunNode {
                                text: marker_text,
                                style: marker_style,
                                char_shape_id: None,
                                para_shape_id: Some(para_style_id),
                                section_index: Some(section_index),
                                para_index: Some(para_index),
                                char_start: None,
                                cell_context: cell_ctx.clone(),
                                is_para_end: false,
                                is_line_break_end: false,
                                rotation: 0.0,
                                is_vertical: false,
                                char_overlap: None,
                                border_fill_id: 0,
                                baseline,
                                field_marker: FieldMarkerType::None,
                                layout_positions: None,
                                display_text: None,
                            }),
                            BoundingBox::new(marker_x, y, marker_w, line_height),
                        );
                        markers.push(MarkerInsert {
                            marker_x,
                            marker_w,
                            node: m_node,
                            continuation: Vec::new(),
                        });
                    }
                }
            }
        }

        // 도형 조판부호 마커는 텍스트 런 루프 내에서 직접 처리됨 (MarkerInsert 불사용)

        // 마커를 왼쪽부터 삽입하면서, 각 마커 뒤의 기존 노드와 이후 마커를 오른쪽으로 shift
        // zero-width 앵커(커서 위치용)는 shift하지 않고 원래 위치 유지
        markers.sort_by(|a, b| {
            a.marker_x
                .partial_cmp(&b.marker_x)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let aligned_visible_text = comp_line.runs.iter().any(|run| !run.text.trim().is_empty());
        let align_shift = if aligned_visible_text {
            match styles
                .para_styles
                .get(para_style_id as usize)
                .map(|style| style.alignment)
            {
                Some(Alignment::Center) => guide_alignment_width / 2.0,
                Some(Alignment::Right) => guide_alignment_width,
                _ => 0.0,
            }
        } else {
            0.0
        };
        let mut accumulated_shift = 0.0_f64;
        let mut accumulated_y = 0.0_f64;
        for marker in &mut markers {
            let mw = marker.marker_w;
            if mw == 0.0 {
                // zero-width 앵커: shift 없이 원래 위치 유지
                continue;
            }
            let shift_x = marker.marker_x + accumulated_shift;
            let previous_y = y + accumulated_y;
            let mut suffix_x = shift_x + mw;
            let mut suffix_y = previous_y;
            marker.node.bbox.x = shift_x;
            marker.node.bbox.y = previous_y;
            if !marker.continuation.is_empty() {
                for overlay in &mut marker.continuation {
                    overlay.bbox.y += accumulated_y;
                }
                let last = marker.continuation.last().expect("wrapped guide");
                suffix_x = last.bbox.x + last.bbox.width;
                suffix_y = last.bbox.y;
                tree.editor_guide_lines.insert(line_node.id);
            }
            // 안내문 자체가 한 줄에 들어가도, 이미 배치한 뒤 문장까지는
            // 들어가지 않을 수 있다. 칸 안의 편집 표시에서만 뒤 문장을
            // 다음 줄로 넘기고, 인쇄에는 원래 글자 상자를 유지한다.
            // 가운데·오른쪽 정렬은 모든 안내문이 들어간 뒤 한 번에
            // 왼쪽으로 보정한다. 중간 위치로 새 행을 예약하면 #9005처럼
            // 짧은 항목 사이의 안내문도 원래 행 높이를 바꾼다.
            if align_shift == 0.0
                && marker.node.editor_only
                && cell_ctx.is_some()
                && self.show_editor_visuals.get()
            {
                let right = line_node.bbox.x + line_node.bbox.width;
                let suffix_width = line_node
                    .children
                    .iter()
                    .filter(|child| {
                        child.bbox.x >= shift_x
                            && (child.bbox.y - previous_y).abs() < 0.5
                            && matches!(&child.node_type, RenderNodeType::TextRun(run) if !run.text.is_empty())
                    })
                    .map(|child| child.bbox.x + child.bbox.width - shift_x)
                    .fold(0.0, f64::max);
                if suffix_width > 0.0
                    && suffix_width <= line_node.bbox.width
                    && suffix_x + suffix_width > right
                {
                    suffix_x = line_node.bbox.x;
                    suffix_y += line_height;
                    tree.editor_guide_lines.insert(line_node.id);
                }
            }
            let delta_x = suffix_x - shift_x;
            let delta_y = suffix_y - previous_y;
            for child in &mut line_node.children {
                if child.bbox.x >= shift_x
                    && (accumulated_y == 0.0 || (child.bbox.y - previous_y).abs() < 0.5)
                {
                    child.print_bbox.get_or_insert(child.bbox);
                    child.bbox.x += delta_x;
                    child.bbox.y += delta_y;
                }
            }
            accumulated_shift += delta_x;
            accumulated_y += delta_y;
        }
        if accumulated_y > 0.0 {
            line_node.bbox.height += accumulated_y;
        }
        // Visible text and its guide form one screen-aligned line. Keep each
        // original print box while moving the combined line for alignment.
        if align_shift > 0.0 && accumulated_y == 0.0 {
            let shift = line_node
                .children
                .iter()
                .map(|node| node.bbox.x - line_node.bbox.x)
                .fold(align_shift, f64::min)
                .max(0.0);
            for child in &mut line_node.children {
                child.print_bbox.get_or_insert(child.bbox);
                child.bbox.x -= shift;
            }
            for marker in &mut markers {
                marker.node.bbox.x -= shift;
            }
            for overlay in &mut wrapped_guide_overlays {
                overlay.bbox.x -= shift;
            }
            accumulated_shift -= shift;
        }
        // 모든 마커 노드를 children에 추가
        for overlay in wrapped_guide_overlays {
            line_node.children.push(overlay);
        }
        for marker in markers {
            line_node.children.push(marker.node);
            line_node.children.extend(marker.continuation);
        }
        accumulated_shift
    }

    /// [#1925 추출] 정렬/탭 계산용 est 사전 폭 추정 run 패스.
    /// 렌더 노드를 만들지 않고 run 폭·탭 진행만 시뮬레이션해, 줄의 점유 폭
    /// (`est_x`)과 추정에 포함된 tac 개체 폭 합(`included_tac_width`)을 구한다.
    ///
    /// [#7254] 여기서 쓰는 폭은 실제 배치가 쓰는 폭과 같아야 한다 — 이 추정은 정렬
    /// (가운데·오른쪽·배분)의 기준 폭이다. 배치를 비반올림으로 바꾸면서 이쪽도 같이
    /// 바꾼다. 한쪽만 바꾸면 오른쪽 정렬 줄의 우단이 반올림 잔여만큼 어긋난다
    /// (`#1285` 답안지 수험번호 표).
    #[allow(clippy::too_many_arguments)]
    fn estimate_line_run_widths(
        &self,
        comp_line: &crate::renderer::composer::ComposedLine,
        composed: &ComposedParagraph,
        para: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        tab_stops: &[TabStop],
        tab_width: f64,
        auto_tab_right: bool,
        line_tac_offsets_for_width: &[(usize, f64, usize)],
        text_start_offset: f64,
        available_width: f64,
        start_line: usize,
        line_idx: usize,
        est_x_init: f64,
        fn_positions: &[(usize, u16, usize)],
    ) -> LineWidthEst {
        let mut est_x = est_x_init;
        let mut pending_right_tab_est: Option<PendingTab> = None;
        let mut pending_right_leader_digit_est = false;
        let mut run_char_pos_est = comp_line.char_start;
        let mut included_tac_width_in_est = 0.0f64;
        // cross-run 탭 감지용 inline_tabs(composed.tab_extended) 커서 — Task #290
        let mut inline_tab_cursor_est = stored_tab_index_before_line(composed, comp_line);
        let mut note_width_inserted = vec![false; fn_positions.len()];
        // 앞선 줄의 겹침 개수만 한 번 건너뛰고 control 순서대로 소비한다.
        let prior_overlaps = composed.lines[..line_idx]
            .iter()
            .flat_map(|line| &line.runs)
            .filter(|run| run.inserted_control_text && run.char_overlap.is_some())
            .count();
        let mut included_tac_controls = std::collections::HashSet::new();
        let mut overlap_controls = para
            .into_iter()
            .flat_map(|p| p.controls.iter().enumerate())
            .filter(|(_, control)| matches!(control, Control::CharOverlap(_) | Control::Ruby(_)))
            .skip(prior_overlaps);
        let mut automatic_gaps = Vec::new();
        let spacing_style = styles.para_styles.get(composed.para_style_id as usize);
        for (run_idx_est, run) in comp_line.runs.iter().enumerate() {
            let gap = automatic_run_gap(
                comp_line.runs[..run_idx_est].last(),
                run,
                para,
                run_char_pos_est,
                spacing_style,
                styles,
            );
            if gap > 0.0 {
                automatic_gaps.push((run_char_pos_est, gap));
                est_x += gap;
            }
            let overlap_control_index = if run.inserted_control_text && run.char_overlap.is_some() {
                overlap_controls.next().map(|(index, _)| index)
            } else {
                None
            };
            // 방출과 같은 원문 축으로 각주/TAC의 소속을 판별한다.
            let run_char_count_est = if run.inserted_control_text {
                0
            } else if run.char_overlap.is_some() {
                let chars: Vec<char> = run.text.chars().collect();
                crate::renderer::composer::char_overlap_advance_units(&chars)
            } else {
                run.text.chars().count()
            };
            let run_char_end_est = run_char_pos_est + run_char_count_est;
            let mut ts = run.text_style(styles);
            ts.default_tab_width = tab_width;
            ts.tab_stops = tab_stops.to_vec();
            ts.auto_tab_right = auto_tab_right;
            ts.available_width = available_width;
            ts.text_start_offset = text_start_offset;
            ts.inline_tabs = tab_frame::geometry_inline_tabs(
                &composed.tab_extended,
                inline_tab_cursor_est,
                !self.profile.get().hwp3_external_realign(),
            );
            if pending_right_leader_digit_est {
                if run.text.trim().is_empty() {
                    pending_right_leader_digit_est = true;
                } else {
                    if run.text.trim().chars().all(|ch| ch.is_ascii_digit()) {
                        if let Some(target) = super::leader_tab::right_aligned_target(
                            &ts,
                            !composed.tab_extended.is_empty(),
                        ) {
                            let digit_w =
                                super::leader_tab::block_width(&ts, comp_line, run_idx_est, styles);
                            est_x = target - digit_w;
                        }
                    }
                    pending_right_leader_digit_est = false;
                }
            }
            // 교차 run 오른쪽/가운데 탭: 이 run의 시작 위치를 역방향으로 조정
            if let Some(pending) = pending_right_tab_est.take() {
                // [Task #279] 공백만 있는 run 은 right/center tab 정렬 단위가 아니다.
                // (장제목 케이스: " " 단독 run → carry-over)
                if run.text.trim().is_empty() {
                    est_x = pending.blank_start(est_x);
                    pending_right_tab_est = Some(pending.carry_over_blank(&run.text, &ts));
                } else {
                    ts.line_x_offset = est_x;
                    // 측정도 배치도 생산자가 해소한 단 기준 탭 정지를 소비한다.
                    // [Issue #842 #4] 탭 다음 콘텐츠가 여러 composed run 으로 쪼개진 경우
                    // (스크립트·char-shape 경계) 전체 블록 폭 기준으로 정렬해야 마지막 글자가
                    // 탭스톱에 맞는다. (선행 공백 run "예 16" 케이스도 합산에 포함되어 동작 유지.)
                    let run_w = right_tab_block_width(
                        &comp_line.runs,
                        run_idx_est,
                        styles,
                        tab_width,
                        &tab_stops,
                        auto_tab_right,
                        available_width,
                        if pending.is_right_alignment() {
                            para
                        } else {
                            None
                        },
                        comp_line.char_start,
                    );
                    est_x = pending.block_start(run_w);
                }
            }
            // 겹침의 조기 반환도 같은 주석 폭을 포함하도록 먼저 계산한다.
            let mut note_width = 0.0;
            let is_last_run_est = run_idx_est + 1 == comp_line.runs.len();
            for (fni, &(fpos, fnum, ctrl_idx)) in fn_positions.iter().enumerate() {
                // [Task #1219 Stage 1b] 선두 미주 마커는 endnote_marker_x_advance
                // 가 풀사이즈 선두 마커로 렌더하고 그 폭을 inline_offset 에 이미
                // 반영했다(available_width 에서 차감). 렌더 경로는 이 미주의 인라인
                // 위첨자를 그리지 않으므로(문26 "공" x=78=선두 마커 끝), 측정에서도
                // est_x 에 위첨자 폭을 더하면 이중 계상 → 거짓 오버플로우.
                // start_line==0 의 미주(= endnote_marker_x_advance 처리 대상)는 제외.
                let is_leading_endnote_marker = is_leading_note_marker_rendered_as_prefix(
                    para,
                    ctrl_idx,
                    line_idx,
                    start_line,
                    fpos,
                    comp_line.char_start,
                );
                if is_leading_endnote_marker {
                    continue;
                }
                let in_range = if let Some(overlap_index) = overlap_control_index {
                    fpos == run_char_pos_est && (ctrl_idx < overlap_index || is_last_run_est)
                } else {
                    fpos >= run_char_pos_est
                        && (fpos < run_char_end_est
                            || (is_last_run_est && fpos == run_char_end_est))
                };
                if !note_width_inserted[fni] && in_range {
                    note_width_inserted[fni] = true;
                    note_width += super::note_reference::reference(
                        para.and_then(|p| p.controls.get(ctrl_idx)),
                        fnum,
                        styles,
                        super::note_reference::control_style_id(para, ctrl_idx, run.char_style_id),
                        ctrl_idx,
                    )
                    .width;
                }
            }
            // 글자겹침 run: PUA 다자리 숫자는 1글자 폭, 그 외는 font_size * char_count
            if let Some(overlap) = &run.char_overlap {
                if let Some(overlap_index) = overlap_control_index {
                    for &(pos, width, control) in line_tac_offsets_for_width {
                        if pos == run_char_pos_est
                            && control < overlap_index
                            && included_tac_controls.insert(control)
                        {
                            est_x += width;
                            included_tac_width_in_est += width;
                        }
                    }
                }
                let w = crate::renderer::char_overlap::advance(&run.text, overlap, &ts);
                est_x += w + note_width;
                run_char_pos_est = run_char_end_est;
                inline_tab_cursor_est += run.text.chars().filter(|c| *c == '\t').count();
                continue;
            }
            // treat_as_char 분기점 처리: run 내 tac 위치에서 이미지 폭 삽입
            // 마지막 run에서는 run_char_end 위치의 TAC도 포함
            //
            // [Task #1219] TAC 소스를 줄-경계 정규 집합 `line_tac_offsets`
            // (= tac_offsets_for_line, 렌더 경로와 동일한 `pos < 다음 줄 시작`
            // 엄격 미만 규칙)로 통일한다. 전역 tac_offsets_px 를 run 경계로
            // 재필터링하면 줄 끝 위치(== 다음 줄 선두)의 수식이 현재 줄 폭에
            // 오포함되어(문26 라인0 에 다음 줄 `a₁=b₁=1` 55px) 거짓 오버플로우
            // → 본문 한글 압축이 발생했다. line_tac_offsets 는 이미 줄-범위로
            // 필터링되어 있으므로 run 범위 필터만 적용한다.
            //
            // [Task #1285] 단, 오른쪽 정렬된 셀 안에서 `TAC 표 + 공백 + TAC 표`가
            // 같은 마지막 줄에 놓이는 경우 두 번째 TAC 표는 run 끝 위치(pos == end)에
            // 기록된다. 일반 줄 경계 판정에는 포함하지 않고, 위에서 좁게 만든
            // line_tac_offsets_for_width 에만 넣어 부모 줄 오른쪽 정렬 폭을 맞춘다.
            let run_chars_est: Vec<char> = run.text.chars().collect();
            let mut seg_start_est = 0usize;
            let is_last_run_est_tac = run_char_end_est
                >= comp_line
                    .runs
                    .iter()
                    .map(|r| r.source_scalar_count())
                    .sum::<usize>()
                    + comp_line.char_start;
            for &(tac_abs_pos, tac_w, tac_control) in
                line_tac_offsets_for_width.iter().filter(|(pos, _, _)| {
                    *pos >= run_char_pos_est
                        && (*pos < run_char_end_est
                            || (is_last_run_est_tac && *pos == run_char_end_est))
                })
            {
                if !included_tac_controls.insert(tac_control) {
                    continue;
                }
                let tac_rel = tac_abs_pos - run_char_pos_est;
                if seg_start_est < tac_rel {
                    let seg: String = run_chars_est[seg_start_est..tac_rel].iter().collect();
                    let mut seg_style = ts.for_source_text_fragment(seg_start_est, &run_chars_est);
                    seg_style.line_x_offset = est_x;
                    est_x += estimate_text_width_exact(&seg, &seg_style);
                }
                est_x += tac_w;
                included_tac_width_in_est += tac_w;
                seg_start_est = tac_rel;
            }
            // 마지막 세그먼트 처리
            let remaining_source: String = run_chars_est[seg_start_est..].iter().collect();
            let display = run.display_for_model_range(seg_start_est, run_chars_est.len());
            let remaining_est = crate::renderer::composer::display_projection_metric_text(
                &remaining_source,
                display.as_deref().unwrap_or(&remaining_source),
                run.literal_soft_hyphen,
            );
            ts = ts.for_source_text_fragment(seg_start_est, &run_chars_est);
            ts.line_x_offset = est_x;
            super::leader_tab::apply_cross_run_width(
                &mut ts,
                remaining_est,
                comp_line,
                run_idx_est,
                styles,
            );
            right_tab_fields::apply_block_width(&mut ts, comp_line, run_idx_est, para, styles);
            if !remaining_est.is_empty() {
                est_x += estimate_text_width_exact(remaining_est, &ts);
            }
            // run이 \t로 끝나면 다음 run에 오른쪽/가운데 탭 조정 필요 — Task #290:
            // inline_tabs(composed.tab_extended) 가 LEFT 를 명시하면 cross-run pending 을 설정하지 않는다.
            // [Task #279] trailing 공백 (\t 뒤에 따라오는 ' ') 도 허용 — 목차 소제목의
            // 들여쓰기 문단에서 한컴이 "\t " 형태로 저장하는 케이스가 있음.
            if TextRunNode::ends_with_alignment_tab(&run.text) {
                let pending_text = if TextRunNode::ends_with_alignment_tab(remaining_est) {
                    remaining_est
                } else {
                    &run.text
                };
                let run_tab_count = pending_text.chars().filter(|c| *c == '\t').count();
                if run_tab_count > 0 {
                    let last_inline_idx = run_tab_count - 1;
                    pending_right_tab_est = resolve_last_tab_pending(
                        pending_text,
                        last_inline_idx,
                        &ts.inline_tabs,
                        &ts,
                        &tab_stops,
                        tab_width,
                        auto_tab_right,
                        available_width,
                    );
                }
            }
            if run.text.contains('\t')
                && run
                    .text
                    .rsplit_once('\t')
                    .map(|(_, after)| after.trim().is_empty())
                    .unwrap_or(false)
                && tab_stops
                    .iter()
                    .any(|tab| tab.tab_type == 1 && tab.fill_type != 0)
                && !cross_run_tab::stored_left_advance_owns_next_run(&run.text, &ts.inline_tabs)
            {
                pending_right_leader_digit_est = true;
            }
            est_x += note_width;
            run_char_pos_est = run_char_end_est;
            inline_tab_cursor_est += run.text.chars().filter(|c| *c == '\t').count();
        }
        if comp_line.runs.is_empty() {
            est_x += super::note_reference::empty_line(
                para,
                styles,
                fn_positions,
                (line_idx == 0 && start_line == 0).then_some(comp_line.char_start),
            )
            .iter()
            .map(|reference| reference.width)
            .sum::<f64>();
        }
        // 원문에서 직접 맞닿은 쌍이 두 줄로 나뉘면 앞줄의 공백 배분에서
        // 그 간격을 뺀다. 다음 줄 첫 글자를 밀거나 원문에 공백을 추가하지 않는다.
        let wrap_gap = composed
            .lines
            .get(line_idx + 1)
            .filter(|next| !comp_line.has_line_break && next.char_start == run_char_pos_est)
            .and_then(|next| next.runs.first())
            .map_or(0.0, |right| {
                automatic_run_gap(
                    comp_line.runs.last(),
                    right,
                    para,
                    run_char_pos_est,
                    spacing_style,
                    styles,
                )
            });
        LineWidthEst {
            automatic_gaps,
            wrap_gap,
            est_x,
            included_tac_width: included_tac_width_in_est,
        }
    }

    /// [#1925 추출] runs 가 비어있는 줄 처리 — 빈 TextRun 생성(빈 셀 편집용)과
    /// 셀 외부 빈 줄의 treat_as_char 이미지/Shape 인라인 렌더링.
    #[allow(clippy::too_many_arguments)]
    fn layout_empty_runs_line(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        line_node: &mut RenderNode,
        comp_line: &crate::renderer::composer::ComposedLine,
        composed: &ComposedParagraph,
        para: Option<&Paragraph>,
        bin_data_content: Option<&[BinDataContent]>,
        styles: &ResolvedStyleSet,
        cell_ctx: &Option<CellContext>,
        line_tac_offsets: &[(usize, f64, usize)],
        col_area: &LayoutRect,
        vars: EmptyRunsLineVars,
        current_line_reserved_tac_picture_height: &mut Option<f64>,
    ) -> usize {
        let mut empty_line_mark_x = vars.x_start;
        let mut empty_line_logical_end = vars.line_char_end;
        // runs가 없는 빈 줄에서 treat_as_char 이미지 렌더링
        // 테이블 셀 내부에서는 table_layout.rs가 layout_picture로 이미 처리하므로 스킵.
        // 셀 외부에서 해당 줄 범위에 걸린 TAC만 여기서 렌더링.
        //
        // [#5727] 예외 — 저장 lineseg 가 TAC 개체에 배정한 자기 줄(빈 줄, 다음
        // 줄과 char_start 동일)은 셀 안에서도 여기서 그린다. 이 줄 소유 TAC 는
        // 다음 줄 run 귀속에서 제외되므로 여기서 그리지 않으면 개체가 사라진다.
        // 이미 등록된 개체는 건너뛰어 다른 경로와의 이중 렌더를 막는다.
        let owns_boundary_tac = composed
            .lines
            .get(vars.line_idx + 1)
            .is_some_and(|next| next.char_start == comp_line.char_start && !next.runs.is_empty());
        // A regenerated frame can publish a terminal picture-only row with no
        // visible characters. Its raw control slot owns that row just as on a
        // body line. Consume the common inline box here (including margins),
        // instead of letting the cell fallback infer an image origin again.
        let generated_picture_row = para.is_some_and(|p| {
            p.line_segs.get(vars.line_idx).is_some_and(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            }) && !line_tac_offsets.is_empty()
                && line_tac_offsets.iter().all(|(_, _, ci)| {
                    matches!(p.controls.get(*ci), Some(Control::Picture(picture))
                        if picture.common.treat_as_char && picture.caption.is_none())
                        && super::control_line_seg_index(p, *ci) == Some(vars.line_idx)
                })
        });
        // 저장 줄 하나를 차지하는 중첩 표는 칸 배치가 그 줄의 소속과 원점을
        // 소비한다. 뒤 글줄의 가시 글자 시작 위치가 같아도 빈 줄에서 다시
        // 그리지 않는다. 아래의 가로 진행과 논리적 글자 이동은 유지한다.
        let cell_owns_stored_table = owns_boundary_tac
            && !line_tac_offsets.is_empty()
            && cell_ctx.as_ref().is_some_and(|ctx| !ctx.in_textbox)
            && !self.profile.get().session_edited()
            && (self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout())
            && para.is_some_and(|p| {
                !composed.uses_reflowed_control_lines(p)
                    && crate::renderer::float_placement::stored_line_holds_inline_table(p)
            });
        let empty_line_tac_allowed = composed.is_caption
            || cell_ctx.is_none()
            || is_caption_cell_context(cell_ctx.as_ref())
            || (owns_boundary_tac && !cell_owns_stored_table)
            || generated_picture_row;
        if !line_tac_offsets.is_empty() {
            if let (Some(p), Some(bdc)) = (para, bin_data_content) {
                // TAC 이미지 전체 폭 계산 후 문단 정렬 적용
                // 그림자가 있는 그림은 번짐 범위까지가 줄 안의 상자다.
                let effect_frame = match line_tac_offsets {
                    [(_, _, ci)] if !self.profile.get().session_edited() => {
                        match p.controls.get(*ci) {
                            Some(Control::Picture(picture))
                                if cell_ctx.is_none() || picture.caption.is_none() =>
                            {
                                crate::renderer::float_placement::stored_picture_effect_frame(
                                    p, *ci, picture,
                                )
                                .map(|frame| frame.to_px(self.dpi))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let total_tac_width: f64 = line_tac_offsets.iter().map(|(_, w, _)| *w).sum::<f64>()
                    + effect_frame.map_or(0.0, |frame| frame.left + frame.right);
                let align_offset = match vars.alignment {
                    Alignment::Center | Alignment::Distribute => {
                        (vars.available_width - total_tac_width).max(0.0) / 2.0
                    }
                    Alignment::Right => (vars.available_width - total_tac_width).max(0.0),
                    _ => 0.0, // Left, Justify
                };
                let mut img_x = vars.content_start_x
                    + align_offset
                    + effect_frame.map_or(0.0, |frame| frame.left);
                for &(_, tac_w, tac_ci) in line_tac_offsets {
                    if let Some(ctrl) = p.controls.get(tac_ci) {
                        // [Issue #476] 빈 문단 + 인라인 Shape: inline_pos 등록 후 shape_layout 이 그리도록 위임.
                        // 등록하지 않으면 layout_shape 가 inline_pos=None 으로 받아 fallback 위치에 그리거나,
                        // #476 의 fallback 차단 분기로 박스가 누락된다.
                        if matches!(ctrl, Control::Equation(eq) if eq.common.treat_as_char)
                            && line_tac_offsets.iter().any(|(_, _, ci)| {
                                matches!(p.controls.get(*ci), Some(Control::Shape(shape)) if shape.common().treat_as_char)
                            })
                        {
                            // The equation is drawn in the equation pass, but
                            // its inline width must be consumed before placing the shape.
                            img_x += tac_w;
                            empty_line_mark_x = img_x;
                            empty_line_logical_end += 1;
                            continue;
                        }
                        if let Control::Shape(shape) = ctrl {
                            let common = shape.common();
                            // [#5789] 빈 run 줄은 max_fs=0 이라 vars.baseline 이 0 으로
                            // 접힌다 — TAC 개체는 글자처럼 baseline 에 앉아야 하므로
                            // 저장 줄의 baseline_distance 로 폴백한다 (3143955 이중선:
                            // 줄 상자 top 161.99 ↔ 한글 baseline 182.4, 20.4px 어긋남).
                            let baseline = if vars.object_baseline > 0.01 {
                                vars.object_baseline
                            } else {
                                hwpunit_to_px(comp_line.baseline_distance, self.dpi)
                            };
                            // [#6606] 상자(도형 + 위아래 여백)를 baseline 에 앉히고 도형은
                            // 상자의 (왼쪽, 위) 여백 안쪽에 둔다 — TAC 그림(#6603)과 같은 계약.
                            let (margin_left, _, margin_top, _) =
                                tac_object_outer_margins_px(common, self.dpi);
                            // 셀의 빈 줄도 실제 글줄이 확정한 원점과 정렬점을 등록한다.
                            // 뒤의 셀 도형 출력은 이 좌표를 소비하고 이전 문단 y를 추측하지 않는다.
                            let shape_y = self.inline_shape_top(
                                para,
                                styles,
                                line_tac_offsets,
                                vars.y,
                                baseline,
                                shape,
                                bin_data_content,
                            ) + margin_top;
                            tree.set_inline_shape_position(
                                vars.section_index,
                                vars.para_index,
                                tac_ci,
                                cell_ctx.as_ref(),
                                img_x + margin_left,
                                shape_y,
                            );
                            img_x += tac_w;
                            empty_line_mark_x = img_x;
                            empty_line_logical_end += 1;
                            continue;
                        }
                        // 셀의 그림·표는 기존 소유 경로가 출력한다. 앞 도형의 가로
                        // 줄 소속만 공유하고, 다른 개체를 여기서 중복 출력하지 않는다.
                        if !empty_line_tac_allowed {
                            if let Control::Picture(picture) = ctrl {
                                let (left, _, _, _) =
                                    tac_picture_outer_margins_px(picture, self.dpi);
                                tree.defer_picture_left(line_node, tac_ci, img_x + left);
                            }
                            img_x += tac_w;
                            empty_line_mark_x = img_x;
                            empty_line_logical_end += 1;
                            continue;
                        }
                        // [#6754] 빈 문단의 인라인 TAC **표** — 종전에는 이 루프가
                        // 그림·도형만 그리고 표는 조용히 건너뛰었다. 표가 인라인으로
                        // 분류되면 PageItem 경로도 그리지 않으므로 표가 통째로 사라진다
                        // (156585314 3쪽 4×8 표). 그림과 같은 줄에 나란히 그린다.
                        if let Control::Table(t) = ctrl {
                            if t.common.treat_as_char
                                && tree
                                    .get_inline_shape_position(
                                        vars.section_index,
                                        vars.para_index,
                                        tac_ci,
                                        cell_ctx.as_ref(),
                                    )
                                    .is_none()
                            {
                                let om_l = hwpunit_to_px(t.outer_margin_left as i32, self.dpi);
                                let om_top = hwpunit_to_px(t.outer_margin_top as i32, self.dpi);
                                let table_x = img_x + om_l;
                                let table_y = vars.y + om_top;
                                if let Some(bdc) = bin_data_content {
                                    let (nested_depth, nested_ctx) =
                                        inline_table_context::child_context(
                                            cell_ctx.as_ref(),
                                            tac_ci,
                                        );
                                    self.layout_table(
                                        tree,
                                        line_node,
                                        t,
                                        vars.section_index,
                                        styles,
                                        0,
                                        col_area,
                                        table_y,
                                        bdc,
                                        None,
                                        nested_depth,
                                        Some((vars.para_index, tac_ci)),
                                        vars.alignment,
                                        nested_ctx,
                                        0.0,
                                        0.0,
                                        Some(table_x),
                                        None,
                                        None,
                                        None,
                                        false,
                                        false,
                                        0.0,
                                        None,
                                        Self::standalone_table_char_border_fill(Some(p), t, styles),
                                    );
                                }
                                tree.set_inline_shape_position(
                                    vars.section_index,
                                    vars.para_index,
                                    tac_ci,
                                    cell_ctx.as_ref(),
                                    table_x,
                                    table_y,
                                );
                            }
                            img_x += tac_w;
                            empty_line_mark_x = img_x;
                            empty_line_logical_end += 1;
                            continue;
                        }
                        if let Control::Picture(pic) = ctrl {
                            // [#5727] 셀 안 경로는 다른 패스가 먼저 그렸을 수 있다 —
                            // 등록된 개체는 건너뛰어 이중 렌더를 막는다.
                            if cell_ctx.is_some()
                                && tree
                                    .get_inline_shape_position(
                                        vars.section_index,
                                        vars.para_index,
                                        tac_ci,
                                        cell_ctx.as_ref(),
                                    )
                                    .is_some()
                            {
                                img_x += tac_w;
                                empty_line_mark_x = img_x;
                                empty_line_logical_end += 1;
                                continue;
                            }
                            let (pic_w, pic_h) = self.resolve_inline_picture_size(pic, col_area);
                            // [#6603] 잉크는 바깥 여백 상자의 (왼쪽, 위) 안쪽에 그린다.
                            let (margin_left, _, margin_top, _) =
                                tac_picture_outer_margins_px(pic, self.dpi);
                            // LINE_SEG vpos가 TopAndBottom 흐름 위치를 이미 담고 있으면
                            // sibling 예약 높이를 다시 더하지 않는다.
                            let sibling_reserved_px = if vars.has_topbottom_vpos_base {
                                0.0
                            } else {
                                let raw = hwpunit_to_px(
                                    calc_sibling_topandbottom_reserved_hu(
                                        &p.controls,
                                        para_line_top_hu(p, vars.line_idx),
                                    ),
                                    self.dpi,
                                );
                                // 위 텍스트 줄 경로와 동일한 가드 — 편집 세션은
                                // typeset 흐름이 재배정을 끝냈으므로 예약을 가산하지
                                // 않고, 열람은 이중 가산(줄 y 가 이미 예약 아래)만
                                // 차단한다.
                                if self.profile.get().session_edited() {
                                    0.0
                                } else if raw > 40.0 && vars.y >= raw - 4.0 {
                                    0.0
                                } else {
                                    raw
                                }
                            };
                            if vars.raw_lh + 4.0 >= pic_h {
                                *current_line_reserved_tac_picture_height = Some(pic_h);
                            }
                            let label_extra = tac_picture_label_extra_for_line(
                                cell_ctx.as_ref(),
                                vars.runs_all_whitespace,
                                vars.raw_lh,
                                *current_line_reserved_tac_picture_height,
                                vars.max_fs,
                                vars.line_spacing_px,
                            );
                            let base_img_y = if let Some(frame) = effect_frame {
                                // 상자가 저장 줄 전체를 채우므로 줄 위끝에서 잰다.
                                vars.y + frame.top
                            } else if label_extra > 0.0 {
                                vars.y + label_extra
                            } else {
                                // [#6575] baseline 정렬 대상은 그림이 아니라 개체 상자 전체다.
                                // [#6603] 상자에는 위아래 바깥 여백도 들어간다.
                                self.inline_picture_top(
                                    para,
                                    styles,
                                    line_tac_offsets,
                                    vars.y,
                                    vars.object_baseline,
                                    pic,
                                )
                            };
                            let img_y = base_img_y + sibling_reserved_px + margin_top;
                            // Normalization preserves the paragraph anchor of
                            // a floating picture stack. The inline emitter and
                            // the cell fallback must publish the same origin.
                            let img_left = img_x
                                + margin_left
                                + super::table_partial::inline_para_horizontal_offset_px(
                                    &pic.common,
                                    p,
                                    self.dpi,
                                );
                            let img_y = img_y
                                + self.layout_cell_inline_picture_caption(
                                    tree,
                                    col_node,
                                    pic,
                                    styles,
                                    col_area,
                                    cell_ctx.as_ref(),
                                    (img_left, img_y),
                                    (pic_w, pic_h),
                                    bdc,
                                    (vars.section_index, vars.para_index, tac_ci),
                                );
                            let bin_data_id = pic.image_attr.bin_data_id;
                            let image_data = find_bin_data_bytes(bdc, bin_data_id);
                            let crop = pic.render_crop_rect();
                            let original_size_hu = pic.crop_reference_size();
                            // [Task #1151 v7 항목 7] ImageNode 생성 helper 통합.
                            let img_node = make_picture_image_node(
                                tree,
                                pic,
                                vars.section_index,
                                vars.para_index,
                                tac_ci,
                                cell_ctx.as_ref(),
                                crop,
                                original_size_hu,
                                bin_data_id,
                                image_data,
                                BoundingBox::new(img_left, img_y, pic_w, pic_h),
                            );
                            self.append_picture_image_node(tree, line_node, pic, img_node);
                            // [Task #418/#376] layout_shape_item 의 Task #347 분기 (빈 문단 +
                            // TAC Picture 직접 emit) 와 이중 렌더링되지 않도록 인라인 위치를
                            // 등록한다. layout_shape_item 은 등록된 경우 push 를 스킵한다.
                            tree.set_inline_shape_position(
                                vars.section_index,
                                vars.para_index,
                                tac_ci,
                                cell_ctx.as_ref(),
                                img_left,
                                img_y,
                            );
                            img_x += tac_w;
                            empty_line_mark_x = img_x;
                            empty_line_logical_end += 1;
                        }
                    }
                }
            }
        }

        let run_id = tree.next_id();
        let (text_style, char_shape_id) =
            paragraph_active_text_style(styles, para, vars.line_char_end);
        let run_node = RenderNode::new(
            run_id,
            RenderNodeType::TextRun(TextRunNode {
                text: String::new(),
                style: text_style,
                char_shape_id,
                para_shape_id: Some(composed.para_style_id),
                section_index: Some(vars.section_index),
                para_index: Some(vars.para_index),
                char_start: Some(empty_line_logical_end),
                cell_context: cell_ctx.clone(),
                is_para_end: vars.is_last_line_of_para && !vars.defer_empty_line_control_marker,
                is_line_break_end: comp_line.has_line_break
                    && !vars.defer_empty_line_control_marker,
                rotation: 0.0,
                is_vertical: false,
                char_overlap: None,
                border_fill_id: 0,
                baseline: vars.baseline,
                field_marker: FieldMarkerType::None,
                layout_positions: None,
                display_text: None,
            }),
            BoundingBox::new(
                empty_line_mark_x,
                vars.y,
                if empty_line_mark_x > vars.x_start {
                    0.0
                } else {
                    vars.available_width
                },
                vars.line_flow_height,
            ),
        );
        line_node.children.push(run_node);
        empty_line_logical_end - vars.line_char_end
    }

    /// 원본 문단 데이터로 레이아웃 (ComposedParagraph 없는 경우 fallback)
    pub(crate) fn layout_raw_paragraph(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        para: &Paragraph,
        col_area: &LayoutRect,
        y_start: f64,
        start_line: usize,
        end_line: usize,
    ) -> f64 {
        let mut y = y_start;
        let end = end_line.min(para.line_segs.len());

        for line_idx in start_line..end {
            let line_seg = &para.line_segs[line_idx];
            let line_height = hwpunit_to_px(line_seg.line_height, self.dpi);
            let baseline = ensure_min_baseline(
                hwpunit_to_px(line_seg.baseline_distance, self.dpi),
                line_height * 0.8, // fallback: 줄 높이 기반 최소 어센트
            );

            // 원래 y를 유지해 overflow 줄을 겹쳐 쌓지 않는다.
            let y_clamped = y;
            let line_id = tree.next_id();
            let mut line_node = RenderNode::new(
                line_id,
                RenderNodeType::TextLine(TextLineNode::new(line_height, baseline)),
                BoundingBox::new(col_area.x, y_clamped, col_area.width, line_height),
            );

            if !para.text.is_empty() && line_idx == start_line {
                let run_id = tree.next_id();
                let run_node = RenderNode::new(
                    run_id,
                    RenderNodeType::TextRun(TextRunNode {
                        text: para.text.clone(),
                        style: TextStyle::default(),
                        char_shape_id: None,
                        para_shape_id: None,
                        section_index: None,
                        para_index: None,
                        char_start: None,
                        cell_context: None,
                        is_para_end: line_idx == end - 1,
                        is_line_break_end: false,
                        rotation: 0.0,
                        is_vertical: false,
                        char_overlap: None,
                        border_fill_id: 0,
                        baseline: line_height * 0.85,
                        field_marker: FieldMarkerType::None,
                        layout_positions: None,
                        display_text: None,
                    }),
                    BoundingBox::new(col_area.x, y_clamped, col_area.width, line_height),
                );
                line_node.children.push(run_node);
            }

            col_node.children.push(line_node);
            // 줄간격 적용: line_height에 line_spacing 추가
            let line_spacing_px = hwpunit_to_px(line_seg.line_spacing, self.dpi);
            y += line_height + line_spacing_px;
        }

        if para.line_segs.is_empty() {
            let default_height = hwpunit_to_px(400, self.dpi);
            let line_id = tree.next_id();
            let mut line_node = RenderNode::new(
                line_id,
                RenderNodeType::TextLine(TextLineNode::new(default_height, default_height * 0.8)),
                BoundingBox::new(col_area.x, y, col_area.width, default_height),
            );

            if !para.text.is_empty() {
                let run_id = tree.next_id();
                let run_node = RenderNode::new(
                    run_id,
                    RenderNodeType::TextRun(TextRunNode {
                        text: para.text.clone(),
                        style: TextStyle::default(),
                        char_shape_id: None,
                        para_shape_id: None,
                        section_index: None,
                        para_index: None,
                        char_start: None,
                        cell_context: None,
                        is_para_end: true,
                        is_line_break_end: false,
                        rotation: 0.0,
                        is_vertical: false,
                        char_overlap: None,
                        border_fill_id: 0,
                        baseline: default_height * 0.8,
                        field_marker: FieldMarkerType::None,
                        layout_positions: None,
                        display_text: None,
                    }),
                    BoundingBox::new(col_area.x, y, col_area.width, default_height),
                );
                line_node.children.push(run_node);
            }

            col_node.children.push(line_node);
            y += default_height;
        }

        y
    }

    /// 글상자 문단과 어울림 표 host 글도 일반 문단과 같은 문단 머리를 단다. 계수기를 진행하지 않도록
    /// 글머리표와 문서 순서로 이미 확정한 번호만 붙인다.
    pub(super) fn resolved_paragraph_head(
        &self,
        composed: &ComposedParagraph,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
    ) -> Option<ComposedParagraph> {
        (para_style_is_bullet(styles, para.para_shape_id as usize)
            || matches!(para.numbering_marker, NumberingMarker::Text(..)))
        .then(|| self.apply_paragraph_numbering(Some(composed), para, styles, 0))
        .flatten()
    }

    pub(crate) fn apply_paragraph_numbering(
        &self,
        composed: Option<&ComposedParagraph>,
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        outline_numbering_id: u16,
    ) -> Option<ComposedParagraph> {
        let para_style = styles.para_styles.get(para.para_shape_id as usize)?;

        let head_text = match para_style.head_type {
            HeadType::None => return None,
            // [#7436] 문서 순서로 미리 계산한 번호가 있으면 그것을 그린다 — 줄 나눔이 같은
            // 문자열의 폭으로 줄을 채웠다. 계산 전이면(엔진 단독 사용) 종전처럼 계수기를 쓴다.
            HeadType::Outline | HeadType::Number => match &para.numbering_marker {
                NumberingMarker::Text(text, head) => (text.clone(), *head),
                NumberingMarker::Absent => return None,
                NumberingMarker::Unresolved => numbering_head_text(
                    para,
                    para_style,
                    styles,
                    outline_numbering_id,
                    &mut self.numbering_state.borrow_mut(),
                )?,
            },
            HeadType::Bullet => bullet_marker_text(para_style, styles)?,
        };

        // 번호 텍스트를 별도 필드에 저장 (첫 run에 prepend하지 않음)
        // 렌더링 시 별도 TextRunNode로 생성하여 char_offset에 영향을 주지 않는다.
        let comp = composed?;
        let mut modified = comp.clone();
        modified.numbering_text = Some(head_text);

        Some(modified)
    }
}

/// paragraph 의 sibling controls 중 `wrap=TopAndBottom` +
/// `treat_as_char=false` 인 개체가 차지하는 vertical 영역 (HWPUNIT) 합산.
///
/// 한컴 layout 정합 (`mydocs/tech/investigations/issue-1151/topandbottom_table_inline_picture_layout.md` H1):
/// 같은 paragraph 의 sibling tac picture 가 표 아래 영역에 그려지도록 picture
/// 의 y 위치 보정값을 계산한다. 예약 개체가 없으면 0 반환 (회귀 0 보장).
///
/// 합산 공식:
/// - 표: `common.height + outer_margin_top + outer_margin_bottom`
/// - 그림/도형: `common.height + common.margin.top + common.margin.bottom`
///
/// [#8168] 이 보정의 전제(#1151)는 자리차지 개체가 **이 문단의 흐름 시작**(문단 기준,
/// 세로 오프셋 0)에 놓여 그림 줄 위를 차지하는 것이다. 쪽·종이 기준 개체나 띠가 그림
/// 줄(`line_top_hu`, 문단 첫 줄 기준)보다 아래에서 시작하는 개체는 그림 줄을 밀지 않는다 —
/// 한/글 2024 는 같은 문단의 글자처럼 그림을 줄 안에 두고 위아래 글상자를 지정 위치(줄
/// 아래)에 그린다.
pub(crate) fn calc_sibling_topandbottom_reserved_hu(
    controls: &[crate::model::control::Control],
    line_top_hu: i32,
) -> i32 {
    use crate::model::control::Control;
    use crate::model::shape::{CommonObjAttr, TextWrap, VertRelTo};
    let above_line = |common: &CommonObjAttr| {
        matches!(common.vert_rel_to, VertRelTo::Para)
            && common.vertical_offset as i32 <= line_top_hu
    };
    controls
        .iter()
        .map(|c| match c {
            Control::Table(t)
                if matches!(t.common.text_wrap, TextWrap::TopAndBottom)
                    && !t.common.treat_as_char
                    && above_line(&t.common) =>
            {
                t.common.height as i32 + t.outer_margin_top as i32 + t.outer_margin_bottom as i32
            }
            Control::Picture(p)
                if matches!(p.common.text_wrap, TextWrap::TopAndBottom)
                    && !p.common.treat_as_char
                    && above_line(&p.common) =>
            {
                p.common.height as i32 + p.common.margin.top as i32 + p.common.margin.bottom as i32
            }
            Control::Shape(s)
                if matches!(s.common().text_wrap, TextWrap::TopAndBottom)
                    && !s.common().treat_as_char
                    && above_line(s.common()) =>
            {
                let common = s.common();
                common.height as i32 + common.margin.top as i32 + common.margin.bottom as i32
            }
            _ => 0,
        })
        .sum()
}

/// 문단 첫 줄 기준 `line_idx` 줄의 위끝 (HWPUNIT, 저장 줄 vpos 차).
fn para_line_top_hu(para: &Paragraph, line_idx: usize) -> i32 {
    match (para.line_segs.first(), para.line_segs.get(line_idx)) {
        (Some(first), Some(seg)) => (seg.vertical_pos - first.vertical_pos).max(0),
        _ => 0,
    }
}

/// [Task #1151 v7 항목 7] paragraph_layout 의 3 곳에서 반복되던 ImageNode 생성
/// boilerplate 통합 (cell_ctx → 3 필드 + outer paragraph idx 노출 + picture 의
/// effect/brightness/contrast/text_wrap/transform 매핑). picture_footnote 의
/// `layout_picture_full` 가 본문/머리말/꼬리말 path 의 진입점 helper 인 것과 짝.
#[allow(clippy::too_many_arguments)]
fn make_picture_image_node(
    tree: &mut PageLayoutContext,
    pic: &crate::model::image::Picture,
    section_index: usize,
    para_index: usize,
    ctrl_idx: usize,
    cell_ctx: Option<&CellContext>,
    crop: Option<(i32, i32, i32, i32)>,
    original_size_hu: Option<(u32, u32)>,
    bin_data_id: u16,
    image_data: Option<Vec<u8>>,
    bbox: BoundingBox,
) -> RenderNode {
    let (cei, cpi, otci) = cell_ctx
        .map(|c| c.last_image_indices())
        .unwrap_or((None, None, None));
    let para_for_image = cell_ctx.map(|c| c.parent_para_index).unwrap_or(para_index);
    let img_id = tree.next_id();
    let mut node = RenderNode::new(
        img_id,
        RenderNodeType::Image(ImageNode {
            section_index: Some(section_index),
            para_index: Some(para_for_image),
            control_index: Some(ctrl_idx),
            cell_index: cei,
            cell_para_index: cpi,
            outer_table_control_index: otci,
            // [Task #1161] 전체 다단계 경로 보존(스칼라는 위 innermost 투영).
            cell_context: cell_ctx.cloned(),
            crop,
            original_size_hu,
            soft_edge_radius_hu: pic.effects.soft_edge_radius,
            outer_shadow: pic.outer_shadow(),
            effect: pic.image_attr.effect,
            brightness: pic.image_attr.brightness,
            contrast: pic.image_attr.contrast,
            opacity: pic.image_attr.opacity(),
            // Inline glyphs stay in flow even if the saved object retains a
            // floating wrap mode. Otherwise a textbox fill covers its pictures.
            text_wrap: (!pic.common.treat_as_char).then_some(pic.common.text_wrap),
            transform: crate::renderer::image_geometry::picture_transform(pic),
            external_path: pic.image_attr.external_path.clone(),
            content_inset: crate::renderer::layout::utils::picture_content_inset(pic),
            pre_rotation_ratio: crate::renderer::image_geometry::picture_pre_rotation_ratio(pic),
            source_rect: crate::renderer::image_geometry::picture_source_rect(pic),
            ..ImageNode::new(bin_data_id, image_data)
        }),
        bbox,
    );
    node.source_inline_picture = pic.common.treat_as_char;
    node
}

/// [Task #1151 v9 결함 D] paragraph 의 sibling TAC picture 들의 (control_idx, width_px)
/// 시퀀스 수집 (시점순). layout_shape_item 의 가로 분배 cursor / alignment 계산용.
///
/// 한컴 native 정합: 동일 paragraph 안 sibling tac=true picture 들이 가로로 inline
/// 분배 (inline glyph 처럼). 첫 picture 시점에 전체 시퀀스 폭을 알아야 alignment
/// (center / right) 의 시작 x 가 정확히 계산되므로 pre-scan helper 가 필요.
pub(crate) fn collect_sibling_tac_picture_widths_px(
    controls: &[crate::model::control::Control],
    dpi: f64,
) -> Vec<(usize, f64)> {
    use crate::model::control::Control;
    controls
        .iter()
        .enumerate()
        .filter_map(|(ci, c)| match c {
            Control::Picture(p) if p.common.treat_as_char => {
                Some((ci, hwpunit_to_px(p.common.width as i32, dpi)))
            }
            _ => None,
        })
        .collect()
}

/// [Task #1151 v9 결함 D] paragraph 단위 inline picture 의 가로 분배 cursor 상태.
/// layout_shape_item 이 같은 paragraph 의 sibling TAC picture 들을 순서대로 처리할 때
/// HashMap<para_index, ParaInlineState> 에 보관하여 가로 누적 + line wrap 처리.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParaInlineState {
    /// 다음 picture 의 x 시작점 (paper-relative px)
    pub cursor_x: f64,
    /// 현재 line 의 y (= first picture 의 pic_y, 가로 분배 시 유지)
    pub line_top_y: f64,
    /// 현재 line 의 최대 picture height (line wrap 임계 + 다음 line advance 용)
    pub line_height: f64,
}

#[cfg(test)]
mod issue_4370_tac_table_wrap_tests {
    use super::should_wrap_middle_anchored_table;

    /// [#4370] 끝 앵커(텍스트 마지막 문자 뒤) tac 표도 남은 폭 초과 시 wrap 된다.
    #[test]
    fn end_anchored_table_wraps_when_exceeding_line_width() {
        assert!(should_wrap_middle_anchored_table(
            Some(25),
            25,
            300.0,
            480.0,
            567.0
        ));
    }

    #[test]
    fn end_anchored_table_stays_inline_when_it_fits() {
        assert!(!should_wrap_middle_anchored_table(
            Some(25),
            25,
            300.0,
            200.0,
            567.0
        ));
    }

    /// 문단 선두 앵커(position == 0)는 점유 폭이 없으므로 wrap 하지 않는다.
    #[test]
    fn leading_anchor_never_wraps() {
        assert!(!should_wrap_middle_anchored_table(
            Some(0),
            25,
            0.0,
            480.0,
            567.0
        ));
    }

    #[test]
    fn middle_anchor_wrap_preserved() {
        assert!(should_wrap_middle_anchored_table(
            Some(10),
            20,
            120.0,
            480.0,
            567.0
        ));
    }
}

#[cfg(test)]
mod issue_2809_split_alignment_tests {
    /// [Task #2067] 명시적 정렬 분배와 실제 오버플로우에 따른 여분 간격 계산.
    /// 반환 = (extra_word_sp, extra_char_sp, extra_dash_sp).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn compute_line_extra_spacing(
        comp_line: &ComposedLine,
        inline_object_count: usize,
        trailing_space_limit: usize,
        leading_space_plan: &LeadingSpacePlan<'_>,
        soft_wrap_separator_width: f64,
        terminal_tracking: f64,
        unjustified_leading_spaces: &[usize],
        styles: &ResolvedStyleSet,
        visible_line_measure: Option<&VisibleTextLineMeasure>,
        alignment: Alignment,
        in_cell: bool,
        needs_justify: bool,
        justify_spaces_only: bool,
        needs_distribute: bool,
        has_tabs: bool,
        renders_synthetic_wrap_trailing_space: bool,
        suppress_cell_overflow_spacing: bool,
        converge_auto_shrink_cell: bool,
        total_char_count: usize,
        total_text_width: f64,
        available_width: f64,
        tab_width: f64,
        trailing_note_slots: usize,
    ) -> (f64, f64, f64) {
        let mut dash_extra_by_run = None;
        compute_line_extra_spacing_with_dash_plan(
            comp_line,
            leading_space_plan.leading_spaces,
            inline_object_count,
            trailing_space_limit,
            leading_space_plan,
            soft_wrap_separator_width,
            false,
            terminal_tracking,
            unjustified_leading_spaces,
            styles,
            visible_line_measure,
            alignment,
            in_cell,
            needs_justify,
            justify_spaces_only,
            needs_distribute,
            has_tabs,
            false,
            renders_synthetic_wrap_trailing_space,
            suppress_cell_overflow_spacing,
            converge_auto_shrink_cell,
            total_char_count,
            total_text_width,
            available_width,
            tab_width,
            0,
            &mut dash_extra_by_run,
            trailing_note_slots,
        )
    }

    use super::{
        compute_line_extra_spacing_with_dash_plan, needs_word_distribution, LeadingSpacePlan,
        VisibleTextLineMeasure,
    };
    use crate::model::style::Alignment;
    use crate::renderer::composer::{ComposedLine, ComposedTextRun};
    use crate::renderer::layout::text_measurement::{estimate_text_width, resolved_to_text_style};
    use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedStyleSet};

    fn split_label_line() -> ComposedLine {
        ComposedLine {
            runs: vec![ComposedTextRun {
                text: "다 같 이".to_string(),
                ..Default::default()
            }],
            line_height: 1120,
            baseline_distance: 952,
            segment_width: 6972,
            column_start: 0,
            line_spacing: 560,
            has_line_break: false,
            char_start: 0,
        }
    }

    #[test]
    fn split_distributes_single_last_line_but_justify_does_not() {
        assert!(needs_word_distribution(Alignment::Split, true, false));
        assert!(!needs_word_distribution(Alignment::Justify, true, false));
        assert!(needs_word_distribution(Alignment::Justify, false, false));
        assert!(!needs_word_distribution(Alignment::Justify, false, true));
        assert!(!needs_word_distribution(Alignment::Split, true, true));
    }

    #[test]
    fn split_label_assigns_positive_slack_to_interior_spaces() {
        let line = split_label_line();
        let (extra_word, extra_char, extra_dash) = compute_line_extra_spacing(
            &line,
            0,
            usize::MAX,
            &LeadingSpacePlan::new(&line, None),
            0.0,
            0.0,
            &[],
            &ResolvedStyleSet::default(),
            None,
            Alignment::Split,
            true,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            5,
            30.0,
            90.0,
            40.0,
            0,
        );

        assert!((extra_word - 30.0).abs() < 0.001);
        assert_eq!(extra_char, 0.0);
        assert_eq!(extra_dash, 0.0);

        // 자동 줄바꿈에서 소비한 말미 구분자는 원문과 자연 전진만 보존한다.
        // 독립 한컴 Print와 같이 내부 공백 두 곳에만 남은 가시 폭을 배분한다.
        // 런의 명목 끝에는 배분하지 않은 말미 공백의 자연 폭이 남는다.
        let trailing_line = ComposedLine {
            runs: vec![ComposedTextRun {
                text: "다 같 이 ".to_string(),
                ..Default::default()
            }],
            ..line
        };
        let styles = ResolvedStyleSet::default();
        let text_style = resolved_to_text_style(&styles, 0, 0);
        // 실제 배치는 누적한 소수 전진을 전달한다. 정수 반올림한 호환 폭을
        // 입력하면서 소수 공백을 빼면 테스트 자체가 다른 좌표계를 섞는다.
        let natural_width = super::estimate_text_width_exact("다 같 이 ", &text_style);
        let available_width = natural_width + 60.0;
        let (extra_word, extra_char, extra_dash) = compute_line_extra_spacing(
            &trailing_line,
            0,
            usize::MAX,
            &LeadingSpacePlan::new(&trailing_line, None),
            0.0,
            0.0,
            &[],
            &styles,
            None,
            Alignment::Justify,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            6,
            natural_width,
            available_width,
            40.0,
            0,
        );
        let consumed_separator = super::estimate_text_width_exact(" ", &text_style);
        assert!((extra_word * 2.0 - (60.0 + consumed_separator)).abs() < 0.001);
        let mut distributed_style = text_style;
        distributed_style.extra_word_spacing = extra_word;
        let visible_advance = super::estimate_text_width_exact("다 같 이", &distributed_style);
        assert!((visible_advance - available_width).abs() < 0.001);
        assert_eq!(trailing_line.runs[0].text, "다 같 이 ");
        assert_eq!(extra_char, 0.0);
        assert_eq!(extra_dash, 0.0);
    }

    #[test]
    fn split_reserves_last_glyph_ink_when_letter_spacing_is_negative() {
        // 소스 자간은 글꼴별 원폭과 장치 advance로 환산된다. 선언 px를 그대로
        // 빼지 않고 실제 마지막 글리프 원점 + 자간 없는 자연 상자를 확인한다.
        for alignment in [Alignment::Justify, Alignment::Split, Alignment::Distribute] {
            for tracking in [-6.0, -1.6, 0.0, 1.6] {
                for text in ["다 같 이", "다 같 이 "] {
                    let line = ComposedLine {
                        runs: vec![ComposedTextRun {
                            text: text.into(),
                            ..Default::default()
                        }],
                        ..split_label_line()
                    };
                    let styles = ResolvedStyleSet {
                        char_styles: vec![ResolvedCharStyle {
                            font_size: 20.0,
                            letter_spacing: tracking,
                            ..Default::default()
                        }],
                        ..Default::default()
                    };
                    let mut text_style = resolved_to_text_style(&styles, 0, 0);
                    let total_text_width = super::estimate_text_width_exact(text, &text_style);
                    let (word, character, dash) = compute_line_extra_spacing(
                        &line,
                        0,
                        usize::MAX,
                        &LeadingSpacePlan::new(&line, None),
                        0.0,
                        super::terminal_tracking_for_alignment(&line, &styles, &[], true),
                        &[],
                        &styles,
                        None,
                        alignment,
                        true,
                        alignment != Alignment::Distribute,
                        false,
                        alignment == Alignment::Distribute,
                        false,
                        false,
                        false,
                        false,
                        text.chars().count(),
                        total_text_width,
                        120.0,
                        40.0,
                        0,
                    );
                    text_style.extra_word_spacing = word;
                    text_style.extra_char_spacing = character;
                    let positions = super::compute_char_positions(text, &text_style);
                    let mut natural_style = text_style.clone();
                    natural_style.letter_spacing = 0.0;
                    natural_style.extra_word_spacing = 0.0;
                    natural_style.extra_char_spacing = 0.0;
                    let glyph_end =
                        positions[4] + super::estimate_text_width_exact("이", &natural_style);
                    assert!(
                        (glyph_end - 120.0).abs() < 0.001,
                        "{alignment:?}, tracking={tracking}, {text:?}: glyph end={glyph_end}",
                    );
                    assert_eq!(dash, 0.0);
                    if alignment == Alignment::Distribute {
                        assert_eq!(word, 0.0);
                    } else {
                        assert_eq!(character, 0.0);
                    }
                }
            }
        }
        // 줄 끝에 인라인 개체가 있으면 마지막 글자 뒤 자간은 실제 다음 요소의
        // 시작 전진이다. 개체가 소유하는 끝을 마지막 글자의 상자로 대신하지 않는다.
        let line = split_label_line();
        let styles = ResolvedStyleSet {
            char_styles: vec![ResolvedCharStyle {
                font_size: 20.0,
                letter_spacing: -1.6,
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut ts = resolved_to_text_style(&styles, 0, 0);
        let natural = super::estimate_text_width_exact("다 같 이", &ts);
        let (word, character, dash) = compute_line_extra_spacing(
            &line,
            1,
            0,
            &LeadingSpacePlan::new(&line, None),
            0.0,
            0.0,
            &[],
            &styles,
            None,
            Alignment::Justify,
            true,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            5,
            natural + 24.0,
            120.0,
            40.0,
            0,
        );
        ts.extra_word_spacing = word;
        assert!((super::estimate_text_width_exact("다 같 이", &ts) + 24.0 - 120.0).abs() < 0.001);
        assert_eq!((character, dash), (0.0, 0.0));
    }

    /// [#4516] 머리말/꼬리말 예외로만 justify 된 마지막 줄: 공백 없는 영문
    /// 문서번호에 양수 slack 을 자간으로 살포하지 않는다 (자연 폭 유지).
    #[test]
    fn footer_last_line_justify_without_spaces_keeps_natural_width() {
        let line = ComposedLine {
            runs: vec![ComposedTextRun {
                text: "RVT-QI-02-03".to_string(),
                ..Default::default()
            }],
            line_height: 1120,
            baseline_distance: 952,
            segment_width: 48188,
            column_start: 0,
            line_spacing: 560,
            has_line_break: false,
            char_start: 0,
        };
        // 꼬리말 마지막 줄 예외 (justify_spaces_only = true): 분배 없음
        let (extra_word, extra_char, extra_dash) = compute_line_extra_spacing(
            &line,
            0,
            usize::MAX,
            &LeadingSpacePlan::new(&line, None),
            0.0,
            0.0,
            &[],
            &ResolvedStyleSet::default(),
            None,
            Alignment::Justify,
            false,
            true,
            true,
            false,
            false,
            false,
            false,
            false,
            12,
            62.5,
            481.8,
            40.0,
            0,
        );
        assert_eq!(extra_word, 0.0);
        assert_eq!(extra_char, 0.0);
        assert_eq!(extra_dash, 0.0);

        // 본문 중간 줄 justify (justify_spaces_only = false): 기존 자간 분배 유지
        let (_, extra_char_mid, _) = compute_line_extra_spacing(
            &line,
            0,
            usize::MAX,
            &LeadingSpacePlan::new(&line, None),
            0.0,
            0.0,
            &[],
            &ResolvedStyleSet::default(),
            None,
            Alignment::Justify,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            12,
            62.5,
            481.8,
            40.0,
            0,
        );
        assert!(extra_char_mid > 0.0);
    }
}

#[cfg(test)]
mod issue_4657_distribute_alignment_tests {
    use super::issue_2809_split_alignment_tests::compute_line_extra_spacing;
    use super::LeadingSpacePlan;
    use crate::model::style::Alignment;
    use crate::renderer::composer::{ComposedLine, ComposedTextRun};
    use crate::renderer::layout::text_measurement::{
        estimate_text_width_exact, resolved_to_text_style,
    };
    use crate::renderer::style_resolver::ResolvedStyleSet;

    fn line(text: &str) -> ComposedLine {
        ComposedLine {
            runs: vec![ComposedTextRun {
                text: text.to_string(),
                ..Default::default()
            }],
            line_height: 1120,
            baseline_distance: 952,
            segment_width: 6972,
            column_start: 0,
            line_spacing: 560,
            has_line_break: false,
            char_start: 0,
        }
    }

    fn distribute_extra(text: &str, char_count: usize, text_width: f64, avail: f64) -> f64 {
        let (extra_word, extra_char, extra_dash) = compute_line_extra_spacing(
            &line(text),
            0,
            usize::MAX,
            &LeadingSpacePlan::new(&line(text), None),
            0.0,
            0.0,
            &[],
            &ResolvedStyleSet::default(),
            None,
            Alignment::Distribute,
            false,
            false,
            false,
            true,
            false,
            false,
            false,
            false,
            char_count,
            text_width,
            avail,
            40.0,
            0,
        );
        assert_eq!(extra_word, 0.0);
        assert_eq!(extra_dash, 0.0);
        extra_char
    }

    /// 배분 정렬은 남는 폭을 글자 사이(N-1곳)에 나눠, 마지막 glyph 잉크의
    /// 오른쪽 끝(`W + (N-1)·extra`)이 줄 길이와 무관하게 문단 폭에 닿는다.
    #[test]
    fn distribute_fills_full_width_regardless_of_line_length() {
        let avail = 368.0;
        for (text, n, w) in [("문서관리번호 :", 8usize, 92.9), ("기관명 :", 5, 52.5)] {
            let extra = distribute_extra(text, n, w, avail);
            let last_ink_right = w + (n - 1) as f64 * extra;
            assert!(
                (last_ink_right - avail).abs() < 0.001,
                "{text}: 오른쪽 끝 {last_ink_right} != 문단 폭 {avail}"
            );
        }
    }

    /// 말미 공백은 배분 대상이 아니다 — 마지막 보이는 글자가 오른쪽 끝에 닿는다.
    #[test]
    fn distribute_excludes_trailing_spaces() {
        let styles = ResolvedStyleSet::default();
        let mut ts = resolved_to_text_style(&styles, 0, 0);
        ts.default_tab_width = 40.0;
        // 입력 총 폭도 실제 분수 전진을 쓰며 독립적인 오른쪽 끝 계약은 유지한다.
        let space_w = estimate_text_width_exact(" ", &ts);
        let avail = 368.0;
        let visible_w = 52.5;
        let extra = distribute_extra("기관명 : ", 6, visible_w + space_w, avail);
        let last_visible_ink_right = visible_w + 4.0 * extra;
        assert!(
            (last_visible_ink_right - avail).abs() < 0.001,
            "말미 공백 제외 후 오른쪽 끝 {last_visible_ink_right} != {avail}"
        );
    }

    /// 한 글자 + 말미 공백뿐인 줄은 분배하지 않는다 (0-division 가드).
    #[test]
    fn distribute_single_visible_char_keeps_natural_width() {
        let extra = distribute_extra("가  ", 3, 30.0, 368.0);
        assert_eq!(extra, 0.0);
    }
}

#[cfg(test)]
mod issue_3486_hancom_company_pua_alignment_tests {
    use super::is_hancom_company_pua_logo_line;
    use crate::model::style::Alignment;
    use crate::renderer::composer::{ComposedLine, ComposedTextRun};

    fn company_line(text: &str) -> ComposedLine {
        ComposedLine {
            runs: vec![ComposedTextRun {
                text: text.to_string(),
                ..Default::default()
            }],
            line_height: 1_000,
            baseline_distance: 850,
            segment_width: 42_520,
            column_start: 0,
            line_spacing: 500,
            has_line_break: false,
            char_start: 0,
        }
    }

    #[test]
    fn company_pua_logo_line_uses_its_space_not_internal_character_distribution() {
        let line = company_line("\u{F03EF}\u{F03F0}\u{F03F1}\u{F03F2}\u{F03F3}\u{F03F4} ");
        assert!(is_hancom_company_pua_logo_line(&line, Alignment::Split));
        assert!(
            !is_hancom_company_pua_logo_line(&line, Alignment::Left),
            "나눔 정렬이 아닌 문단에는 보정을 적용하면 안 됨",
        );
        assert!(
            !is_hancom_company_pua_logo_line(
                &company_line("\u{F03EF}\u{F03F0}\u{F03F1}\u{F03F2}\u{F03F3}\u{F03F4} 본문"),
                Alignment::Split,
            ),
            "회사명 뒤의 logo-gap 공백까지 일치할 때만 보정한다",
        );
    }
}

#[cfg(test)]
mod trailing_tac_width_tests {
    use super::tac_offsets_for_line_width;
    use crate::renderer::composer::{ComposedLine, ComposedParagraph, ComposedTextRun};

    fn line(text: &str, char_start: usize, has_line_break: bool) -> ComposedLine {
        ComposedLine {
            runs: vec![ComposedTextRun {
                text: text.to_string(),
                ..Default::default()
            }],
            line_height: 1_000,
            baseline_distance: 800,
            segment_width: 10_000,
            column_start: 0,
            line_spacing: 0,
            has_line_break,
            char_start,
        }
    }

    fn composed(lines: Vec<ComposedLine>) -> ComposedParagraph {
        ComposedParagraph {
            lines,
            para_style_id: 0,
            inline_controls: Vec::new(),
            numbering_text: None,
            tac_controls: Vec::new(),
            footnote_positions: Vec::new(),
            tab_extended: Vec::new(),
            is_caption: false,
            horizontal_shaping: None,
            frame_geometry: None,
        }
    }

    #[test]
    fn final_run_trailing_tac_is_included_in_alignment_width() {
        let comp = composed(vec![line("      ", 0, false)]);
        let offsets = tac_offsets_for_line_width(&comp, &[(6, 574.08, 0)], 0);

        assert_eq!(offsets, vec![(6, 574.08, 0)]);
    }

    #[test]
    fn next_line_leading_tac_is_not_back_attributed_to_previous_width() {
        let comp = composed(vec![line("A", 0, false), line("B", 1, false)]);
        let offsets = [(1, 55.0, 0)];

        assert!(tac_offsets_for_line_width(&comp, &offsets, 0).is_empty());
        assert_eq!(tac_offsets_for_line_width(&comp, &offsets, 1), offsets);
    }

    #[test]
    fn forced_break_trailing_tac_stays_with_emitting_line() {
        let comp = composed(vec![line("A", 0, true), line("B", 2, false)]);
        let offsets = [(1, 55.0, 0)];

        assert_eq!(tac_offsets_for_line_width(&comp, &offsets, 0), offsets);
        assert!(tac_offsets_for_line_width(&comp, &offsets, 1).is_empty());
    }
}

#[cfg(test)]
mod issue_1151_v3_helper_tests {
    //! Issue #1151 v3/#1459: sibling TopAndBottom 예약 높이 helper 단위 검증.
    //!
    //! 한컴 정합: wrap=TopAndBottom + tac=false 인 개체가 vertical 영역
    //! reservation 으로 합산된다. TAC 개체와 Square wrap 은 제외한다.

    use super::calc_sibling_topandbottom_reserved_hu;
    use crate::model::control::Control;
    use crate::model::image::Picture;
    use crate::model::shape::{CommonObjAttr, TextWrap, VertRelTo};
    use crate::model::table::Table;

    fn make_table(width: u32, height: u32, wrap: TextWrap, tac: bool) -> Table {
        Table {
            common: CommonObjAttr {
                width,
                height,
                text_wrap: wrap,
                treat_as_char: tac,
                vert_rel_to: VertRelTo::Para,
                ..Default::default()
            },
            outer_margin_left: 283,
            outer_margin_right: 283,
            outer_margin_top: 283,
            outer_margin_bottom: 283,
            ..Default::default()
        }
    }

    #[test]
    fn topandbottom_table_reserved_single() {
        // scenario-a-after.hwp 의 표: 13630×12498, outer_margin (top=283, bottom=283).
        // 합산 = 12498 + 283 + 283 = 13064 HU.
        let table = make_table(13630, 12498, TextWrap::TopAndBottom, false);
        let controls = vec![Control::Table(Box::new(table.clone()))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 13064);

        // [#8168] 쪽·종이 기준 위아래 개체는 문단 흐름 시작에 놓이지 않으므로 예약하지 않는다.
        let mut paper = table.clone();
        paper.common.vert_rel_to = VertRelTo::Paper;
        let controls = vec![Control::Table(Box::new(paper))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);

        // [#8168] 문단 기준이어도 띠가 그림 줄보다 아래에서 시작하면 예약하지 않는다.
        let mut below = table;
        below.common.vertical_offset = 15000;
        let controls = vec![Control::Table(Box::new(below))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);
        assert_eq!(
            calc_sibling_topandbottom_reserved_hu(&controls, 15000),
            13064
        );
    }

    #[test]
    fn topandbottom_table_reserved_none_when_no_table() {
        let controls: Vec<Control> = vec![];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);
    }

    #[test]
    fn topandbottom_table_reserved_excludes_tac_table() {
        let table = make_table(13630, 12498, TextWrap::TopAndBottom, true); // tac=true 제외
        let controls = vec![Control::Table(Box::new(table))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);
    }

    #[test]
    fn topandbottom_table_reserved_excludes_square_wrap() {
        let table = make_table(13630, 12498, TextWrap::Square, false); // wrap=Square 제외
        let controls = vec![Control::Table(Box::new(table))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);
    }

    #[test]
    fn topandbottom_reserved_includes_non_tac_picture_control() {
        let mut pic = Picture::default();
        pic.common.text_wrap = TextWrap::TopAndBottom;
        pic.common.treat_as_char = false;
        pic.common.vert_rel_to = VertRelTo::Para;
        pic.common.height = 7733;
        pic.common.margin.top = 100;
        pic.common.margin.bottom = 200;
        let controls = vec![Control::Picture(Box::new(pic))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 8033);
    }

    #[test]
    fn topandbottom_reserved_excludes_tac_picture_control() {
        let mut pic = Picture::default();
        pic.common.text_wrap = TextWrap::TopAndBottom;
        pic.common.treat_as_char = true;
        pic.common.height = 7733;
        let controls = vec![Control::Picture(Box::new(pic))];
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 0);
    }

    #[test]
    fn topandbottom_table_reserved_sums_multiple_tables() {
        let t1 = make_table(13630, 10000, TextWrap::TopAndBottom, false);
        let t2 = make_table(13630, 5000, TextWrap::TopAndBottom, false);
        let controls = vec![Control::Table(Box::new(t1)), Control::Table(Box::new(t2))];
        // (10000 + 283 + 283) + (5000 + 283 + 283) = 10566 + 5566 = 16132
        assert_eq!(calc_sibling_topandbottom_reserved_hu(&controls, 0), 16132);
    }
}

#[cfg(test)]
mod issue_1151_v9_helper_tests {
    //! [Task #1151 v9 결함 D] collect_sibling_tac_picture_widths_px helper 단위 검증.

    use super::collect_sibling_tac_picture_widths_px;
    use crate::model::control::Control;
    use crate::model::image::Picture;
    use crate::model::shape::CommonObjAttr;
    use crate::model::table::Table;

    fn make_pic(width: u32, height: u32, tac: bool) -> Picture {
        Picture {
            common: CommonObjAttr {
                width,
                height,
                treat_as_char: tac,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn empty_controls_returns_empty() {
        assert!(collect_sibling_tac_picture_widths_px(&[], 96.0).is_empty());
    }

    #[test]
    fn collects_single_tac_picture() {
        // 5670 HU @ 96 dpi = 5670 * 96 / 7200 = 75.6 px
        let controls = vec![Control::Picture(Box::new(make_pic(5670, 5670, true)))];
        let result = collect_sibling_tac_picture_widths_px(&controls, 96.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, 0);
        assert!((result[0].1 - 75.6).abs() < 0.01);
    }

    #[test]
    fn collects_multiple_tac_pictures_in_order() {
        let controls = vec![
            Control::Picture(Box::new(make_pic(3000, 3000, true))),
            Control::Picture(Box::new(make_pic(4500, 4500, true))),
        ];
        let result = collect_sibling_tac_picture_widths_px(&controls, 96.0);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, 0);
        assert_eq!(result[1].0, 1);
    }

    #[test]
    fn skips_non_tac_picture() {
        // tac=false 인 picture (floating) 는 가로 분배 대상 아님 — 제외.
        let controls = vec![
            Control::Picture(Box::new(make_pic(3000, 3000, false))),
            Control::Picture(Box::new(make_pic(4500, 4500, true))),
        ];
        let result = collect_sibling_tac_picture_widths_px(&controls, 96.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, 1); // 두 번째 (tac=true) 만
    }

    #[test]
    fn skips_table_and_other_controls() {
        // Table / Shape 는 가로 분배 대상 아님 (Picture 만).
        let controls = vec![
            Control::Table(Box::default()),
            Control::Picture(Box::new(make_pic(5670, 5670, true))),
            Control::Picture(Box::new(make_pic(5670, 5670, true))),
        ];
        let result = collect_sibling_tac_picture_widths_px(&controls, 96.0);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, 1);
        assert_eq!(result[1].0, 2);
    }

    #[test]
    fn realistic_v1_scenario_1x1_table_two_tac_pictures() {
        // 사용자 시연 정확 재현: [Table(tac=false), Pic1(tac=true), Pic2(tac=true)]
        let controls = vec![
            Control::Table(Box::default()),
            Control::Picture(Box::new(make_pic(5670, 5670, true))),
            Control::Picture(Box::new(make_pic(5670, 5670, true))),
        ];
        let result = collect_sibling_tac_picture_widths_px(&controls, 96.0);
        assert_eq!(result.len(), 2);
        let total_width: f64 = result.iter().map(|(_, w)| w).sum();
        assert!((total_width - 151.2).abs() < 0.01); // 75.6 + 75.6
    }
}

/// HWP PUA 문자를 표준 Unicode 로 매핑.
///
/// 두 영역 분기 — Task #509 정답지 매핑 표 정합:
///
/// **Basic PUA (0xF020~0xF0FF)** — Wingdings 폰트 PUA 영역.
///   기준: Wingdings 폰트 → Unicode 매핑 (alanwood.net/demos/wingdings.html).
///   HWP 글머리표는 Wingdings 폰트 문자를 PUA(0xF000+code)로 저장.
///
/// **Supplementary PUA-A (0xF02B0~0xF02FF)** — 한컴 자체 PUA 영역.
///   원문자 (①~⑳, U+2460~U+2473) 와 · (U+00B7) 등을 본 영역에 저장.
///   Task #509 의 한컴 PDF 정답지 시각 검증으로 매핑 확정.
///
/// **Supplementary PUA-A 저영역 (0xF0000~0xF00CF)** — 한컴 자체 PUA 저영역.
///   요약형 문항 화살표 등 시각 마커. Task #588 의 한컴 PDF 임베디드 폰트
///   글리프 외곽 분석 + 정답지 시각 검증으로 매핑 확정.
pub fn map_pua_bullet_char(ch: char) -> char {
    let code = ch as u32;

    // Supplementary PUA-A 저영역 — 한컴 자체 영역 (Task #588 한컴 정답지 정합)
    if (0xF0000..=0xF00CF).contains(&code) {
        return match code {
            // exam_eng.hwp p7 #40 요약형 문항 글상자 사이 화살표.
            // 한컴 PDF (HCRBatang 임베디드 폰트) 글리프 외곽 분석:
            //   stem 35% × arrowhead 100% × solid filled (1 contour, 7 pts) → ↓
            0xF003B => '\u{2193}', // ↓ DOWNWARDS ARROW
            _ => ch,
        };
    }

    // Supplementary PUA-A — 한컴 자체 영역 (Task #509 한컴 정답지 정합)
    if (0xF02B0..=0xF02FF).contains(&code) {
        return match code {
            // 캡스톤 F-1 (2026-05-16): U+F02B1~F02C4 사각 안 숫자 한컴 자체 PUA 글리프.
            // 한글 2024 복사 + PowerShell 디코딩으로 "사각 안 1" = 0xF02B1 확정.
            // 이전 표준 U+2460-U+2473 매핑 (Task #509 mel-001 영역) 은 fallback chain 효과
            // 못 받음 — 매핑 결과 표준 ① 가 1순위 폰트 (맑은 고딕 등) 의 원 안 글리프로
            // 즉시 렌더링 (글리프 단위 fallback 작동 안 함). raw PUA passthrough +
            // generic_fallback() 의 함초롬바탕 확장B 등이 PUA 영역 글리프 (사각 안) 매칭.
            // 두 대상 파일 (HWPX 스마트행정팀, HWP 공직기강) 모두 같은 PUA, 한컴 동일 글리프.
            //
            // KTX 회귀 origin — 한컴 PDF 시각 = · (Middle dot), ★ 아님
            // (작업지시자 정정 — 이전 ★ U+2605 매핑은 잘못)
            0xF02EF => '\u{00B7}', // · Middle dot
            _ => ch,
        };
    }

    // Supplementary PUA-A — 한컴 책괄호 / 예시 마커 (Task #528 exam_kor p17)
    // exam_kor p17 측정: F0854/F0855 각 33회 (책 제목 둘러싸기), F00DA 2회
    if (0xF00D0..=0xF09FF).contains(&code) {
        return match code {
            // 독립 한컴 Print의 책괄호는 흰 겹낫표다. 원본 프로그램의
            // 반각 전진은 implicit_symbol_advance_em이 별도로 소유한다.
            0xF0854 => '\u{300E}', // 『 LEFT WHITE CORNER BRACKET
            0xF0855 => '\u{300F}', // 』 RIGHT WHITE CORNER BRACKET
            // [Task #826] HWP3 한컴 PUA 그래픽 라인 (PR #753 후속 — johab.rs:65,67).
            // 한컴 함초롬 폰트는 PUA glyph 보유, rhwp-studio 번들 폰트 (오픈 라이선스)
            // 부재 → render-time substitution. 측정/렌더링 양쪽 자동 적용.
            // sample11.hwp 머리말/꼬리말 가로선 패턴 (각 85+ 회) 시각 정합.
            // 독립 Print의 원본 선 glyph는0.5em 전진·약0.042em 두께다.
            // 굵은 box drawing으로 낮추면 두께가 약 두 배가 된다.
            0xF080F => '\u{2500}', // ─ BOX DRAWINGS LIGHT HORIZONTAL
            // [Task #1692 Stage 9] HWP3 관계도 계열 선문자.
            // 한컴은 U+F0811/F0817/F081A를 자체 글리프로 이어진 선처럼 렌더한다.
            // 공개 폰트 경로에서는 .notdef 두부가 나오므로 대응 가능한 box drawing으로 낮춘다.
            0xF0811 => '\u{250C}', // ┌ BOX DRAWINGS LIGHT DOWN AND RIGHT
            // [#10524] 같은 F0811~F081B 묶음의 나머지 선문자. 한컴 2020 Print
            // (`pdf/issue10506/teacher-eval-survey-table-p19-hancom2020.pdf`)가 그린
            // Haansoft Batang 글리프 윤곽은 HBATANG `uF0812`~`uF081B` 와 같고, 원본
            // 글자 자리의 모양이 아래 box drawing 과 맞는다.
            0xF0812 => '\u{252C}', // ┬ BOX DRAWINGS LIGHT DOWN AND HORIZONTAL
            0xF0813 => '\u{2510}', // ┐ BOX DRAWINGS LIGHT DOWN AND LEFT
            0xF0814 => '\u{251C}', // ├ BOX DRAWINGS LIGHT VERTICAL AND RIGHT
            0xF0815 => '\u{253C}', // ┼ BOX DRAWINGS LIGHT VERTICAL AND HORIZONTAL
            0xF0816 => '\u{2524}', // ┤ BOX DRAWINGS LIGHT VERTICAL AND LEFT
            0xF0817 => '\u{2514}', // └ BOX DRAWINGS LIGHT UP AND RIGHT
            0xF0818 => '\u{2534}', // ┴ BOX DRAWINGS LIGHT UP AND HORIZONTAL
            0xF0819 => '\u{2518}', // ┘ BOX DRAWINGS LIGHT UP AND LEFT
            0xF081A => '\u{2500}', // ─ BOX DRAWINGS LIGHT HORIZONTAL
            0xF081B => '\u{2502}', // │ BOX DRAWINGS LIGHT VERTICAL
            // [#5793] 시각 판정 완료 — 한글 2022 는 이중 가로선(제목 밑 이중 밑줄,
            // 반각 6.66px/자)으로 그린다. ■(전각)로 두면 띠가 2배 길어져 제목을
            // 겹친다(1776332, layout-anomaly text-overlap w=213 1위). 이웃
            // 0xF0832 → ═ 와 같은 이중선 계열.
            0xF0827 => '\u{2550}', // ═ BOX DRAWINGS DOUBLE HORIZONTAL
            _ => ch,
        };
    }

    if !(0xF020..=0xF0FF).contains(&code) {
        return ch;
    }
    let w = (code - 0xF000) as u8;
    match w {
        // 도형/기호 (0x6C~0x7E)
        0x6C => '\u{25CF}', // ● Black circle
        // 원문의 빈 내부와 오른쪽 아래 그림자를 함께 보존한다(독립 한컴 Print 대조).
        0x6D => '\u{1F53E}', // 오른쪽 아래 그림자가 있는 흰 원
        0x6E => '\u{25A0}',  // ■ Black square
        0x6F => '\u{25A1}',  // □ White square
        0x70 => '\u{25A1}',  // □ (Bold white square → 근사값)
        0x71 => '\u{25A1}',  // □ (Lower right shadowed → 근사값)
        0x72 => '\u{25A1}',  // □ (Upper right shadowed → 근사값)
        0x73 => '\u{2B27}',  // ⬧ Black medium lozenge
        0x74 => '\u{29EB}',  // ⧫ Black lozenge
        0x75 => '\u{25C6}',  // ◆ Black diamond
        0x76 => '\u{2756}',  // ❖ Black diamond minus white X
        0x77 => '\u{2B25}',  // ⬥ Black medium diamond
        // 원문자 (0x80~0x95). MS 워드에서 온 ①②③ 이 이 대역으로 저장된다.
        // 웹한글기안기 인쇄는 Haan Wings 의 같은 코드로 ⓪ ①..⑩ ⓿ ❶..❿ 를 그린다.
        0x80 => '\u{24EA}', // ⓪ Circled digit zero
        0x81..=0x8A => char::from_u32(0x2460 + (w as u32 - 0x81)).unwrap_or(ch), // ①..⑩
        0x8B => '\u{24FF}', // ⓿ Negative circled digit zero
        0x8C..=0x95 => char::from_u32(0x2776 + (w as u32 - 0x8C)).unwrap_or(ch), // ❶..❿
        // 체크/별/점 (0x9E~0xAF)
        0x9E => '\u{00B7}', // · Middle dot
        0x9F => '\u{2022}', // • Bullet
        // [Task #509] 0xA0 → · U+00B7 (Middle dot) — 한컴 PDF 정답지 시각 정합.
        // ▪ U+25AA (Black small square) 영역 아님 (synam-001 사용 영역).
        0xA0 => '\u{00B7}', // · Middle dot
        // 표시·텍스트 추출용 대응이다. 실제 전진·잉크는 독립 한컴 Print의 Wingdings
        // 고리 윤곽을 implicit_symbol이 소유하며 ○ 글꼴의 가는 원으로 그리지 않는다.
        // ⚪(U+26AA)는 대체 글꼴에서 작은 점처럼 보여 점검표 표시가 달라진다.
        0xA1 => '\u{25CB}', // ○ White circle
        0xA2 => '\u{25CB}', // ○ (Heavy large circle → 근사값)
        0xA3 => '\u{25CB}', // ○ (Very heavy white circle → 근사값)
        0xA4 => '\u{25C9}', // ◉ Fisheye
        0xA5 => '\u{25CE}', // ◎ Bullseye
        0xA7 => '\u{25AA}', // ▪ Black small square
        0xA8 => '\u{25FB}', // ◻ White medium square
        0xAA => '\u{2726}', // ✦ Black four pointed star
        0xAB => '\u{2605}', // ★ Black star
        0xAC => '\u{2736}', // ✶ Six pointed black star
        0xAD => '\u{2734}', // ✴ Eight pointed black star
        0xAE => '\u{2739}', // ✹ Twelve pointed black star
        // 손 모양 (0x45~0x48)
        0x45 => '\u{261C}', // ☜ White left pointing index
        0x46 => '\u{261E}', // ☞ White right pointing index
        0x47 => '\u{261D}', // ☝ White up pointing index
        0x48 => '\u{261F}', // ☟ White down pointing index
        // 독립 한컴 Print의 Wingdings bdash2. 일반 전각 빈 상자와 구별한다.
        0xFA => '\u{1F8AD}', // 폭 2/3의 흰 화살표 몸통
        // 체크마크 (0xFB~0xFE)
        0xFB => '\u{2717}', // ✗ Ballot X (근사값)
        0xFC => '\u{2714}', // ✔ Heavy check mark
        0xFD => '\u{2612}', // ☒ Ballot box with X (근사값)
        0xFE => '\u{2611}', // ☑ Ballot box with check (근사값)
        // Wingdings circleright의 표시 문자. 전진과 윤곽은 원 주소에서 결정한다.
        0xDC => '\u{2B8A}', // ⮊ Rightwards black circled white arrow
        // 독립 한컴 2020 Print의 Wingdings barb4left 대응 문자다.
        0xE7 => '\u{1F878}', // 굵고 넓은 촉의 왼쪽 화살표
        // 화살표 (0xEF~0xF8)
        // [Task #509] 0xE8 → ➔ U+2794 (Heavy wide-headed rightwards arrow) —
        // 한컴 PDF 정답지 시각 정합. ➤ U+27A4 (Black rightwards) 와 글리프 형태
        // 차이 — 한컴은 wide-headed arrow 영역.
        0xE8 => '\u{2794}', // ➔ Heavy wide-headed rightwards arrow
        0xEF => '\u{21E6}', // ⇦ Leftwards white arrow
        0xF0 => '\u{21E8}', // ⇨ Rightwards white arrow
        0xF1 => '\u{21E7}', // ⇧ Upwards white arrow
        0xF2 => '\u{21E9}', // ⇩ Downwards white arrow
        // 기타 자주 쓰이는 기호
        0x22 => '\u{2702}', // ✂ Black scissors
        0x36 => '\u{231B}', // ⌛ Hourglass
        0x4A => '\u{263A}', // ☺ White smiling face
        0x4E => '\u{2620}', // ☠ Skull and crossbones
        0x52 => '\u{263C}', // ☼ White sun with rays
        0x54 => '\u{2744}', // ❄ Snowflake
        0x58 => '\u{2720}', // ✠ Maltese cross
        0x59 => '\u{2721}', // ✡ Star of David
        // 매핑 없는 PUA 문자는 원본 유지
        _ => ch,
    }
}

/// HWP COLORREF (0x00BBGGRR) → CSS 색상 문자열 변환
/// [#6111] 누름틀 안내문을 가용 폭에 맞춰 조각낸다.
///
/// 안내문은 흐름에 영향이 없는 편집 전용 표시라 조판 줄바꿈 경로를 타지 않는다.
/// 그래서 한 줄로 그리면 본문·용지 밖까지 나간다 — 한글 편집기가 누름틀 줄 상자
/// 안에서 접는 것과 같도록 여기서 폭 기준으로만 자른다. `limit` 이 0 이하면(폭을
/// 알 수 없는 셀 등) 자르지 않는다.
fn split_guide_text_to_width<'a>(guide: &'a str, style: &TextStyle, limit: f64) -> Vec<&'a str> {
    if limit <= 0.0 || estimate_text_width(guide, style) <= limit {
        return vec![guide];
    }
    let mut chunks = Vec::new();
    let mut rest = guide;
    while !rest.is_empty() {
        let mut end = rest.len();
        let mut cut = None;
        for (idx, _) in rest.char_indices().skip(1) {
            if estimate_text_width(&rest[..idx], style) > limit {
                end = idx;
                break;
            }
            cut = Some(idx);
        }
        // 폭 안에 들어가는 마지막 경계까지 자른다. 한 글자도 안 들어가면 한 글자.
        let take = match cut {
            Some(idx) if idx < rest.len() => idx,
            _ => end,
        };
        let take = if take == 0 {
            rest.char_indices()
                .nth(1)
                .map(|(i, _)| i)
                .unwrap_or(rest.len())
        } else {
            take
        };
        let (head, tail) = rest.split_at(take);
        chunks.push(head);
        rest = tail;
        if chunks.len() > 64 {
            chunks.push(rest);
            break;
        }
    }
    chunks
}

pub(crate) fn form_color_to_css(color: u32) -> String {
    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

#[cfg(test)]
mod pua_mapping_tests {
    use super::map_pua_bullet_char;

    #[test]
    fn supplementary_pua_a_passthrough_for_boxed_digits() {
        // 캡스톤 F-1 (2026-05-16): U+F02B1~F02C4 사각 안 숫자 한컴 자체 PUA — raw
        // passthrough (이전 ①~⑳ 표준 매핑은 fallback chain 효과 못 받아 NG). 시스템
        // 한컴 폰트 (함초롬바탕 확장B 등) 가 PUA 영역에서 사각 글리프 렌더링.
        for cp in 0xF02B1..=0xF02C4 {
            let ch = char::from_u32(cp).unwrap();
            assert_eq!(
                map_pua_bullet_char(ch),
                ch,
                "U+{:05X} should passthrough",
                cp
            );
        }
    }

    #[test]
    fn supplementary_pua_a_maps_middle_dot() {
        // [Task #509] U+F02EF → U+00B7 · Middle dot (KTX p10 표 회귀 origin)
        // 한컴 PDF 시각 정답지: dot (·) — ★ 가 아님 (작업지시자 정정)
        assert_eq!(map_pua_bullet_char('\u{F02EF}'), '\u{00B7}');
    }

    #[test]
    fn basic_pua_arrow_e8() {
        // [Task #509] U+0F0E8 → U+2794 ➔ (Heavy wide-headed rightwards arrow,
        // 한컴 PDF 정답지 시각 정합)
        assert_eq!(map_pua_bullet_char('\u{F0E8}'), '\u{2794}');
    }

    #[test]
    fn supplementary_pua_a_unmapped_returns_original() {
        // 매핑 표 외 영역은 원본 유지
        assert_eq!(map_pua_bullet_char('\u{F0500}'), '\u{F0500}');
    }

    #[test]
    fn basic_pua_outside_range_returns_original() {
        // 0xF020~0xF0FF 외 Basic PUA 는 원본 유지 (예: U+0F53A 한글 "흔")
        assert_eq!(map_pua_bullet_char('\u{F53A}'), '\u{F53A}');
    }

    #[test]
    fn supplementary_pua_a_low_range_maps_down_arrow() {
        // [Task #588] U+F003B → U+2193 ↓ (DOWNWARDS ARROW)
        // exam_eng.hwp p7 #40 요약형 문항 글상자 사이 화살표.
        // 한컴 PDF (HCRBatang) 임베디드 폰트 글리프 외곽 분석으로 확정.
        assert_eq!(map_pua_bullet_char('\u{F003B}'), '\u{2193}');
    }

    #[test]
    fn supplementary_pua_a_low_range_unmapped_returns_original() {
        // [Task #588] 0xF0000~0xF00CF 영역의 매핑 표 외 코드포인트는 원본 유지
        // (예: U+F0090 — img-start-001.hwp 1건, 별도 task 후보)
        assert_eq!(map_pua_bullet_char('\u{F0090}'), '\u{F0090}');
        assert_eq!(map_pua_bullet_char('\u{F0000}'), '\u{F0000}');
        assert_eq!(map_pua_bullet_char('\u{F00CF}'), '\u{F00CF}');
    }
}
