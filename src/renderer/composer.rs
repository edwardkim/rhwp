//! 문서 구조 구성 (Document Composition)
//!
//! 문단의 텍스트를 줄 단위로 분할하고, 각 줄 내에서
//! CharShapeRef 경계에 따라 다중 TextRun으로 분할한다.
//! 인라인 컨트롤(표/도형) 삽입 위치를 식별한다.

use super::layout::{
    control_line_seg_index, estimate_text_width, estimate_text_width_unrounded,
    hancom_regenerated_space_width, map_pua_bullet_char, resolved_to_text_style,
};
use super::style_resolver::{detect_lang_category, ResolvedStyleSet};
use super::{hwpunit_to_px, px_to_hwpunit, TextStyle};
use crate::model::control::Control;
use crate::model::document::Section;
pub use crate::model::paragraph::SpaceMetric;
use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
use crate::model::shape::{Caption, CaptionDirection, ShapeObject};
use crate::renderer::layout_frame::LayoutFrame;
pub use crate::renderer::layout_frame::ParagraphBox;

mod caption_paragraph;
mod object_host_tail;
pub(crate) use object_host_tail::{composed_object_tail, composed_tac_row};
mod frame_geometry;
pub(crate) use caption_paragraph::{
    compose_caption_paragraph, compose_caption_paragraph_with_storage,
};
mod inline_table_frame;
mod nested_table_frames;
mod vertical_cell_lines;
pub(crate) use inline_table_frame::{
    inline_table_needs_reflow_measurement, inline_table_needs_reflow_measurement_with_storage,
    inline_table_width_cache_is_stale, inline_table_width_cache_is_stale_with_storage,
    measured_reflow_inline_table, measured_reflow_inline_table_with_storage,
    reflow_inline_table_heights, reflow_inline_table_heights_with_storage,
};
pub(crate) use nested_table_frames::{
    recompose_cell_lines_with_nested_tables, recompose_cell_lines_with_nested_tables_with_storage,
    table_cells_have_no_stored_lines,
};
pub(crate) use vertical_cell_lines::compose_vertical_cell_lines;
mod inline_frame_admission;
pub(crate) use inline_frame_admission::{
    converts_legacy_body_symbol, reflow_overfull_leading_inline_shape,
    reflow_overfull_terminal_inline_shape, reflow_overfull_terminal_inline_table,
    refresh_inline_table_row_boundaries, refresh_inline_table_row_boundaries_with_storage,
};
mod inline_picture_metrics;
mod resolved_fields;
pub(crate) mod stored_margin_context;
mod stored_marker_frames;
mod stored_tac_host_frame;
mod stored_word_tail;
pub(crate) use inline_picture_metrics::{
    inline_picture_ascent_ratio, inline_picture_occupied_size_hu, inline_picture_size_hu,
};
pub(crate) use line_breaking::inline_control_size_hwp;
pub(crate) use stored_tac_host_frame::stored_tac_host_frame;
pub(crate) use stored_word_tail::{
    has_empty_number, has_scoped_natural_runs, hidden_field_guide_fits_one_row,
};
pub(crate) use stored_word_tail::{
    project_current_body_box_rows, project_current_body_box_rows_with_storage,
    project_current_marker_geometry_rows, project_current_marker_geometry_rows_with_storage,
    project_current_source_program_rows, project_current_source_program_rows_with_storage,
    project_missing_numbered_cell_rows_with_storage, project_resupplied_body_rows_with_storage,
    project_stored_soft_wraps, project_stored_soft_wraps_with_storage,
    projects_current_marker_geometry, stored_fixed_bullet_keeps_rows,
};
mod note_line_slots;
mod punctuation_slots;
pub(crate) use note_line_slots::NoteLineSlots;

/// 글자겹침(CharOverlap) 렌더링 정보
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CharOverlapInfo {
    /// 테두리 타입 (0=없음, 1=원, 2=반전원, 3=사각형, 4=반전사각형)
    pub border_type: u8,
    /// 내부 글자 크기의 부호 있는 10% 단계 (0=원래 크기)
    pub inner_char_size: i8,
    /// 원문 컨트롤의 문자별 스타일과 펼침. 폰트 인코딩 PUA는 별도 계약을 쓴다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<Box<super::char_overlap::Composition>>,
    /// 겹침 프레임은 보존하되 구성 글자의 잉크를 출력하지 않는다.
    #[serde(skip)]
    pub empty_ink: bool,
}
crate::storage::clone_fields!(CharOverlapInfo, {border_type, inner_char_size, composition, empty_ink});

/// 구성된 텍스트 런 (줄 내 동일 스타일 + 동일 언어 구간)
#[derive(Debug, Clone, Default)]
pub struct ComposedTextRun {
    /// 리터럴 소프트 하이픈의 표시 투영은 원문 글자 메트릭을 유지한다.
    pub literal_soft_hyphen: bool,
    /// 원문 U+2007 리터럴의 숫자 폭 공백 계약이다.
    pub literal_figure_space: bool,
    /// 이 런의 묶음 빈칸이 제어문자가 아닌 원문 U+00A0 글자이다.
    pub literal_nb_space: bool,
    /// 혼자 남은 하위 서로게이트에서 온 `□` 이다. 그리되 전진하지 않는다.
    pub unpaired_low_surrogate: bool,
    /// 텍스트 조각
    pub text: String,
    /// 글자 스타일 ID (ResolvedStyleSet.char_styles 인덱스)
    pub char_style_id: u32,
    /// 언어 카테고리 (0=한국어, 1=영어, 2=한자, 3=일본어, 4=기타, 5=기호, 6=사용자)
    pub lang_index: usize,
    /// 중립 공백의 반각 전진을 소유한 원래 언어. 표시·자간 슬롯과 구분한다.
    pub neutral_space_origin: Option<usize>,
    /// 글자겹침 정보 (CharOverlap 컨트롤에서 생성된 런인 경우)
    pub char_overlap: Option<CharOverlapInfo>,
    /// 각주/미주 마커 (Some이면 위첨자로 렌더링, 텍스트 흐름에 포함)
    pub footnote_marker: Option<u16>,
    /// PUA 옛한글 변환 후 표시 텍스트 (Some 이면 렌더러는 본 필드 사용).
    /// `text` 는 IR 와 동일하게 PUA char 1글자로 보존하여 char_offsets /
    /// char_start / line_chars 등 인덱싱 불변성을 유지한다 (Task #528).
    pub display_text: Option<String>,
    /// Logical paragraph grapheme membership, not a font/style heuristic.
    pub supplemental_metrics_blocked: bool,
    /// Text inserted from a control payload, not a scalar span of Paragraph.text.
    pub inserted_control_text: bool,
    /// 공백 폭의 출처는 run 분할 뒤에도 줄 채움 결과를 따른다.
    pub space_metric: SpaceMetric,
    /// 새 줄 구성의 글자 메트릭 출처. 저장 줄의 원래 전진과 구분한다.
    pub regenerated_font_metrics: bool,
}
crate::storage::clone_fields!(ComposedTextRun, {literal_soft_hyphen, literal_figure_space, literal_nb_space, unpaired_low_surrogate, text, char_style_id, lang_index, neutral_space_origin, char_overlap, footnote_marker, display_text, supplemental_metrics_blocked, inserted_control_text, space_metric, regenerated_font_metrics});

impl ComposedTextRun {
    /// Copy owned text through the caller's storage policy; metadata is scalar.
    fn try_clone<S: crate::storage::Storage>(&self, storage: &S) -> Result<Self, S::Error> {
        crate::storage::try_clone(self, storage)
    }
    /// 원문 scalar가 없는 control 표제는 뒤 본문의 문자 좌표를 전진시키지 않는다.
    pub(crate) fn source_scalar_count(&self) -> usize {
        if self.inserted_control_text && self.char_overlap.is_none() {
            0
        } else {
            self.text.chars().count()
        }
    }

    pub(crate) fn text_style(&self, styles: &ResolvedStyleSet) -> TextStyle {
        match self.try_text_style(styles, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }
    pub(crate) fn try_text_style<S: crate::storage::Storage>(
        &self,
        styles: &ResolvedStyleSet,
        storage: &S,
    ) -> Result<TextStyle, S::Error> {
        let mut style = super::layout::try_resolved_to_text_style(
            styles,
            self.char_style_id,
            self.lang_index,
            storage,
        )?;
        if let Some(origin) = self.neutral_space_origin {
            punctuation_slots::apply_space_origin(&mut style, styles, self.char_style_id, origin);
        }
        if mapped_symbol_fonts::owns_mapped_symbol_font(self) {
            // 표시 기호 한 글자만 실제 프로그램을 선택한다. 본문과 IR의 글꼴은 보존한다.
            let mut family = storage.string(MAPPED_SYMBOL_FONT)?;
            storage.push_char(&mut family, ',')?;
            storage.push_str(&mut family, &style.font_family)?;
            style.font_family = family;
        }
        if self.supplemental_metrics_blocked {
            style.supplemental_metrics = None;
        }
        conjoining_jamo::apply_font(self, &mut style);
        self.space_metric.apply_to_style(&mut style);
        style.regenerated_font_metrics = self.regenerated_font_metrics;
        style.literal_figure_space = self.literal_figure_space;
        style.unpaired_low_surrogate = self.unpaired_low_surrogate;
        style.literal_soft_hyphen = self.literal_soft_hyphen;
        if self.footnote_marker.is_some() {
            style.script_metrics = super::script_metrics::ScriptMetricsContract::NoteReference;
            style.superscript = true;
            style.subscript = false;
        }
        if self.literal_figure_space {
            style.literal_figure_space_em =
                styles.literal_figure_space_em(self.char_style_id, self.lang_index);
        }
        if self.literal_nb_space {
            style.literal_nb_space_em = styles.literal_nb_space_em(self.char_style_id);
        }
        Ok(style)
    }

    /// 줄 상자를 정하는 글자 크기(px). 글자 모양의 **선언 크기**다.
    ///
    /// [#7398] 언어별 상대 크기(`relSz`)는 글리프 폭과 그리는 크기에만 곱한다
    /// ([`Self::text_style`]). 한/글은 줄 상자를 기준 크기로 둔다 — `exam_eng.hwp`
    /// 의 라틴 106% 문단도 저장 `LINE_SEG` 가 `lh = th = 1150`(기준 크기)이다.
    /// 조판의 `composed_line_max_font_size` 와 같은 값을 소비해야 측정과 배치의
    /// 줄 진행이 갈라지지 않는다.
    pub(crate) fn line_box_font_size(&self, styles: &ResolvedStyleSet) -> f64 {
        styles
            .char_styles
            .get(self.char_style_id as usize)
            .map(|style| style.font_size)
            .filter(|size| *size > 0.0)
            .unwrap_or(12.0)
    }
}

mod auto_number_projection;
mod conjoining_jamo;
pub(crate) use auto_number_projection::keep_label_out_of_symbol_slot;
pub(crate) use auto_number_projection::project as project_auto_numbers;
pub(crate) use auto_number_projection::project_caption as project_caption_auto_numbers;
pub(crate) use conjoining_jamo::{
    project_stored_rows_with_selected_program,
    project_stored_rows_with_selected_program_with_storage,
};
mod equation_line_metrics;
pub(crate) use equation_line_metrics::saved_single_equation_owns_line;
mod mapped_symbol_fonts;
pub(crate) use mapped_symbol_fonts::MAPPED_SYMBOL_FONT;
mod stored_row_fragments;
mod text_metric_origin;
mod wrapped_right_tab;
pub(crate) use stored_row_fragments::crosses_physical_frame as stored_rows_cross_physical_frame;
pub(crate) use text_metric_origin::regenerated_row as line_metrics_regenerated;
pub(crate) mod stored_row_projection;
pub(crate) mod supplemental_clusters;

/// 구성된 줄 (LineSeg 기반)
#[derive(Debug, Clone)]
pub struct ComposedLine {
    /// 스타일별 텍스트 런 목록
    pub runs: Vec<ComposedTextRun>,
    /// 원본 LineSeg (높이, 베이스라인 등)
    pub line_height: i32,
    /// 베이스라인 거리
    pub baseline_distance: i32,
    /// 세그먼트 폭
    pub segment_width: i32,
    /// 컬럼 시작 위치
    pub column_start: i32,
    /// 줄간격 (LineSeg.line_spacing)
    pub line_spacing: i32,
    /// 강제 줄 바꿈(\n, Shift+Enter)으로 끝나는 줄인지 여부
    pub has_line_break: bool,
    /// 이 줄의 첫 문자가 para.text 내에서 갖는 절대 char 인덱스
    pub char_start: usize,
}
crate::storage::clone_fields!(ComposedLine, {runs, line_height, baseline_distance, segment_width, column_start, line_spacing, has_line_break, char_start});

/// 인라인 컨트롤 종류
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InlineControlType {
    /// 표
    Table,
    /// 도형/그림
    Shape,
    /// 기타 (구역정의, 단정의 등)
    Other,
}
crate::storage::clone_copy!(InlineControlType);

/// 인라인 컨트롤 위치 정보
#[derive(Debug, Clone)]
pub struct InlineControl {
    /// 삽입될 줄 인덱스
    pub line_index: usize,
    /// Paragraph.controls 내 인덱스
    pub control_index: usize,
    /// 컨트롤 종류
    pub control_type: InlineControlType,
}
crate::storage::clone_fields!(InlineControl, {line_index, control_index, control_type});

/// 구성된 문단
#[derive(Debug, Clone)]
pub struct ComposedParagraph {
    /// 캡션은 셀 주소를 쓰지만 셀 배치 후처리가 없으므로 스스로 글줄의 그림을 그린다.
    pub(crate) is_caption: bool,
    /// 줄별 텍스트
    pub lines: Vec<ComposedLine>,
    /// 문단 스타일 ID
    pub para_style_id: u16,
    /// 인라인 컨트롤 위치 목록
    pub inline_controls: Vec<InlineControl>,
    /// 개요 번호/글머리표 등 문단 머리 텍스트 (렌더링 전용)
    /// 문서 좌표 char_offset에 포함되지 않으며 별도 TextRunNode로 렌더링된다.
    /// 문단 머리 속성은 마커 영역(본문과의 거리·너비 보정·자동 내어쓰기)을 정한다.
    pub numbering_text: Option<(String, crate::model::paragraph::MarkerHead)>,
    /// treat_as_char 컨트롤의 텍스트 위치와 HWPUNIT 너비 목록
    /// (para.text 내 절대 char 인덱스, 폭 HWPUNIT, para.controls 내 인덱스)
    pub tac_controls: Vec<(usize, i32, usize)>,
    /// 각주/미주 위치: (텍스트 내 char 인덱스, 번호, para.controls 내 인덱스)
    pub footnote_positions: Vec<(usize, u16, usize)>,
    /// 탭 확장 데이터 (HWP tab_extended / HWPX 인라인 탭)
    /// ext[0]=width, ext[1]=leader/fill_type, ext[2]=tab_type
    pub tab_extended: Vec<[u16; 7]>,
    /// 재조판 프레임이 발행한 줄 좌표와 공백 규칙. 원본 모델은 그대로 보존한다.
    pub(crate) frame_geometry: Option<std::sync::Arc<frame_geometry::FrameGeometry>>,
    /// Q2-C에서 qualified된 dormant shaping 결과. D1은 수명만 composition
    /// owner로 넘기며 line breaking·layout·paint는 아직 이 값을 소비하지 않는다.
    pub(crate) horizontal_shaping:
        Option<std::sync::Arc<crate::renderer::shaping_paragraph::HorizontalShapingLineOutcome>>,
}
crate::storage::clone_fields!(ComposedParagraph, {is_caption, lines, para_style_id, inline_controls, numbering_text, tac_controls, footnote_positions, tab_extended, frame_geometry, horizontal_shaping});

/// Renderer-session cache for the expensive stored single-line overflow probe.
///
/// Paragraph identity is valid only until the owning layout session clears its
/// caches. The concrete cell width completes the key; source/style mutations
/// clear the session cache instead of reaching into the source model.
/// 복제한 칸의 문단은 쓰고 나면 해제되므로 원본이 소유한 문단만 키로 받는다.
#[derive(Default)]
pub(crate) struct SingleLineOverflowCache {
    section_tab_key: std::cell::Cell<u64>,
    entries: std::cell::RefCell<std::collections::HashMap<(usize, u32), bool>>,
    source: std::cell::RefCell<
        std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    >,
}

impl SingleLineOverflowCache {
    /// 키로 받을 문단의 소유자를 정한다. 소유자가 바뀌면 앞선 판정은 버린다.
    pub(crate) fn use_source(
        &self,
        overlay: &std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    ) {
        if !std::sync::Arc::ptr_eq(&self.source.borrow(), overlay) {
            *self.source.borrow_mut() = std::sync::Arc::clone(overlay);
            self.clear();
        }
    }

    fn use_section_tab_key(&self, key: u64) {
        if self.section_tab_key.replace(key) != key {
            self.clear();
        }
    }

    #[inline]
    fn get(&self, para: &Paragraph, width_key: u32) -> Option<bool> {
        self.entries
            .borrow()
            .get(&(para as *const Paragraph as usize, width_key))
            .copied()
    }

    #[inline]
    fn insert(&self, para: &Paragraph, width_key: u32, overflowed: bool) {
        match self.insert_with_storage(para, width_key, overflowed, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn insert_with_storage<S: crate::storage::Storage>(
        &self,
        para: &Paragraph,
        width_key: u32,
        overflowed: bool,
        storage: &S,
    ) -> Result<(), S::Error> {
        if self.source.borrow().owns_source(para) {
            let mut entries = self.entries.borrow_mut();
            let key = (para as *const Paragraph as usize, width_key);
            if !entries.contains_key(&key) {
                storage.reserve_map(&mut entries, 1)?;
            }
            entries.insert(key, overflowed);
        }
        Ok(())
    }

    pub(crate) fn clear(&self) {
        self.entries.borrow_mut().clear();
    }

    pub(crate) fn keys_outside_source(&self) -> usize {
        let source = self.source.borrow();
        let entries = self.entries.borrow();
        entries
            .keys()
            .filter(|key| !source.owns_source_address(key.0))
            .count()
    }
}

// 같은 composer 모듈 범위의 source를 책임 경계별로 보존한다.
include!("composer/composition.inc.rs");
include!("composer/stored_tac_display.inc.rs");
include!("composer/stored_lines_runs.inc.rs");
include!("composer/inline_control_projection.inc.rs");
include!("composer/reflow_helpers.inc.rs");
include!("composer/stored_cell_reflow.inc.rs");
include!("composer/cell_line_breaking.inc.rs");
include!("composer/pua_surface.inc.rs");

mod empty_line_metrics;
pub(crate) mod inline_box_rows;
mod line_breaking;
pub(crate) use line_breaking::{composed_line_text_starts, try_reflow_line_segs};
pub(crate) use line_breaking::{
    condense_space_budget_for_px, overflowing_space_cut, whole_space_savings_hwp,
};

mod picture_anchor_projection;
pub(crate) use line_breaking::{
    can_break_after_text_token, control_is_line_content_marker, control_is_square_float_object,
    control_is_width_neutral_marker, frame_metrics_for_line, inline_control_occupied_size_hwp,
    is_footnote_text_host, line_flow_advance_hu, paragraph_end_font_size_px,
    supports_inline_note_host, text_word_ranges, text_word_ranges_with_storage,
    unstored_bordered_empty_row, word_compat_empty_paragraph_font_size, word_compat_line_font_size,
};
pub mod lineseg_compare;

pub(crate) use line_breaking::{
    control_owns_body_band, is_line_end_forbidden, is_line_start_forbidden,
    layout_container_picture_band, layout_paragraph_in_frame,
    layout_paragraph_in_frame_with_storage, layout_picture_anchor_in_frame, layout_picture_band,
    own_object_lead, page_opening_table_lead, para_topbottom_object_extent, paragraph_flow_end,
    recalculate_section_vpos, recalculate_section_vpos_after_shape_change,
    recalculate_section_vpos_with_start, reflow_line_segs, reflow_line_segs_after_cell_split,
    reflow_line_segs_after_cell_text_edit, reflow_line_segs_from,
    reflow_line_segs_in_stored_section, restamp_indentation, row_is_carved_from_box,
    section_body_height, shifted_picture_top, stored_object_lead,
    supports_picture_band_frame_controls, tokenize_paragraph, BreakToken, SectionReflowStart,
    StoredRowMissPolicy,
};

#[cfg(test)]
mod lineseg_compare_tests;
#[cfg(test)]
mod re_sample_gen;
#[cfg(test)]
mod tests;

/// 공유 프레임이 저장 수식 메트릭을 실제 부분 재조판하는 경로인지 판별한다.
pub(crate) fn uses_remeasured_equation_frame(para: &Paragraph) -> bool {
    line_breaking::remeasured_equation_start_row(para).is_some()
        && line_breaking::supports_cached_body_frame_controls(para)
        && !para.stored_text_partition_is_dirty()
}
