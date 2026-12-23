//! 글자모양/문단모양 조회·적용 관련 native 메서드

use super::super::helpers::{
    border_line_type_to_u8_val, build_tab_def_from_json, color_ref_to_css, fill_json_values,
    json_has_border_keys, json_has_tab_keys, parse_char_shape_mods, parse_json_i16_array,
    parse_para_shape_mods,
};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::event::DocumentEvent;
use crate::renderer::composer::{
    paragraph_flow_end, recalculate_section_vpos, reflow_line_segs, restamp_indentation,
    ParagraphBox,
};
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(super) fn char_shape_mods_affect_text_flow(mods: &crate::model::style::CharShapeMods) -> bool {
    mods.base_size.is_some()
        || mods.font_ids.is_some()
        || mods.font_slot_ids.is_some()
        || mods.ratios.is_some()
        || mods.spacings.is_some()
        || mods.relative_sizes.is_some()
        || mods.char_offsets.is_some()
}

/// [#4324] `ParaShapeMods` 변경이 줄바꿈(LineSeg 재계산)에 영향을 주는지 판정한다.
/// `char_shape_mods_affect_text_flow`(:16)의 문단모양 대응물 — 형태를 그대로 따른다.
///
/// 전수 조사(reflow_line_segs/fill_lines, composer/line_breaking.rs 가 실제로 읽는
/// 입력만 기준으로 판정, #4324 보고 참고):
/// - `margin_left`/`margin_right`: 호출부가 `available_width = 폭 - margin_left -
///   margin_right`로 사용 가능 폭을 좁힌다(:25-46, reflow_cell_paragraph
///   text_editing.rs:2245-2247).
/// - `indent`: `fill_lines`의 `eff_w()`가 첫 줄(또는 이어줄) 유효 폭을 들여쓰기만큼
///   줄인다(line_breaking.rs:681-696).
/// - `english_break_unit`/`korean_break_unit`: `tokenize_paragraph`/`fill_lines`가 토큰
///   경계 자체(영어 단어/하이픈/글자, 한글 글자 단위 break 허용)를 바꾼다
///   (line_breaking.rs:360, 375, 798).
/// - `line_spacing`/`line_spacing_type`: 원래 게이트 — `reflow_line_segs`가 LineSeg별
///   `line_spacing` 값을 다시 계산하므로 유지한다.
/// - `head_type`/`numbering_id`/`para_level`: 문단 머리(글머리표·번호·개요)는 줄 앞을
///   차지해 첫 구간의 폭을 바꾸고(#7418), 한/글은 머리가 있는 문단의 첫 줄에
///   `TAG_PARAGRAPH_HEAD`(bit 21)를 단다. 다시 짜지 않으면 머리를 켜거나 끈 문단이 옛
///   비트로 저장돼 한/글이 글머리표를 그리지 않거나 남긴다.
///
/// 번호·글머리표의 종류·수준·정의 ID도 공통 목록 영역을 바꾼다.
/// 저장된 기존 줄 캐시로 내보내면 한컴이 마커 없는 배치를 재사용하므로 무효화한다.
///
/// 나머지 필드(alignment, spacing_before/after, widow_orphan,
/// keep_with_next, keep_lines, page_break_before, font_line_height, single_line,
/// auto_space_kr_en/num, vertical_align, tab_def_id, border_fill_id,
/// border_spacing, border_connect, border_ignore_margin)는 `reflow_line_segs`/
/// `fill_lines`가 읽지 않는다 — 정렬은 이미 배치된 줄 안에서의 렌더링 배분일 뿐이고,
/// 문단 테두리/배경은 레이아웃 완료 후 장식 사각형으로만 그려지며(layout.rs
/// render_para_border_groups), 문단 간격·쪽나눔 휴리스틱은 `rebuild_section`이 매번
/// 다시 계산하는 vpos/페이지네이션 단계에서 처리된다. `tab_def_id`는 현재
/// `resolve_single_para_style`이 `default_tab_width`를 4000 HWPUNIT 상수로 고정해
/// 두므로(별개 결함 가능성, 이 이슈 범위 밖) 오늘 시점 코드에서 흐름에 영향이 없다.
pub(super) fn para_shape_mods_affect_text_flow(mods: &crate::model::style::ParaShapeMods) -> bool {
    mods.line_spacing.is_some()
        || mods.line_spacing_type.is_some()
        || mods.margin_left.is_some()
        || mods.margin_right.is_some()
        || mods.indent.is_some()
        || mods.english_break_unit.is_some()
        || mods.korean_break_unit.is_some()
        || mods.head_type.is_some()
        || mods.para_level.is_some()
        || mods.numbering_id.is_some()
}

/// 명시한 줄 간격이 현재 값과 종류를 그대로 유지하면 재조판 대상에서 뺀다.
pub(super) fn omit_unchanged_line_spacing(
    mods: &mut crate::model::style::ParaShapeMods,
    current: &crate::model::style::ParaShape,
) -> bool {
    if (mods.line_spacing.is_none() && mods.line_spacing_type.is_none())
        || mods
            .line_spacing
            .is_some_and(|value| value != current.line_spacing)
        || mods
            .line_spacing_type
            .is_some_and(|value| value != current.line_spacing_type)
    {
        return false;
    }
    mods.line_spacing = None;
    mods.line_spacing_type = None;
    true
}

/// 문단 머리의 기하가 달라지면 외부 소비자의 이전 줄 배치를 재사용하지 않는다.
pub(super) fn marker_shape_changed(
    before: &crate::model::style::ParaShape,
    after: &crate::model::style::ParaShape,
) -> bool {
    before.head_type != after.head_type
        || before.para_level != after.para_level
        || before.numbering_id != after.numbering_id
}

// ID 복원도 적용과 같은 흐름 속성 및 문단 간격만 비교한다.
pub(super) fn cell_para_shape_affects_vpos(
    before: &crate::model::style::ParaShape,
    after: &crate::model::style::ParaShape,
) -> bool {
    marker_shape_changed(before, after)
        || before.line_spacing != after.line_spacing
        || before.line_spacing_type != after.line_spacing_type
        || before.margin_left != after.margin_left
        || before.margin_right != after.margin_right
        || before.indent != after.indent
        || (before.attr1 ^ after.attr1) & (0b111 << 5) != 0 // 영어·한글 줄나눔 단위
        || before.spacing_before != after.spacing_before
        || before.spacing_after != after.spacing_after
}

fn body_paragraph_box_for_para_shape(
    core: &DocumentCore,
    sec_idx: usize,
    para_shape_id: u16,
    styles: &ResolvedStyleSet,
) -> ParagraphBox {
    let Some(section) = core.document.sections.get(sec_idx) else {
        return ParagraphBox::content(0..1);
    };
    let page_def = &section.section_def.page_def;
    let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
    let layout = PageLayoutInfo::from_page_def(page_def, &column_def, core.dpi);
    let col_width = layout
        .column_areas
        .first()
        .map(|a| a.width)
        .unwrap_or(layout.body_area.width);
    let para_style = styles.para_styles.get(para_shape_id as usize);
    ParagraphBox::body_for_style(col_width, para_style, core.dpi)
}

/// [#7490] 병합 undo 로 되살린 문단에 사라졌던 문단의 메타를 돌려준다.
///
/// 새 문단은 앞 문단의 첫 줄 기록(bit 20)을 물려받는다. 돌려준 문단 모양의 들여쓰기가
/// 다르면 [`restamp_indentation`] 으로 기록도 고친다. 그대로 두면 재조판이 옛 기록을
/// "들여쓰기를 적용하지 않은 문단"으로 읽는다.
pub(super) fn restore_para_meta(
    para: &mut crate::model::paragraph::Paragraph,
    meta: crate::model::paragraph::ParaMeta,
    para_shapes: &[crate::model::style::ParaShape],
) {
    let indent = |id: u16| {
        para_shapes
            .get(usize::from(id))
            .map_or(0, |shape| shape.indent)
    };
    let (old_indent, new_indent) = (indent(para.para_shape_id), indent(meta.para_shape_id));
    para.apply_meta(meta);
    restamp_indentation(&mut para.line_segs, old_indent, new_indent);
}

// 폭 변경 재조판은 저장 줄의 vpos·tag를 이어받지 않는다. 문단 흐름을 잇는
// 텍스트 편집 경로와 달리, 새 줄을 조판기가 현재 단 안에 배치하게 한다.
fn reflow_body_paragraph_in_box(
    para: &mut crate::model::paragraph::Paragraph,
    paragraph_box: ParagraphBox,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    para.line_segs.clear();
    reflow_line_segs(para, paragraph_box, styles, dpi);
}

impl DocumentCore {
    /// 단 정의를 직접 바꾼 뒤 그 정의를 따르는 본문 범위 `[start, end)`만 다시 접는다.
    ///
    /// 각 문단에 적용되는 단 정의와 직전 페이지네이션의 소속 단 폭을 쓴다. 너비가
    /// 다른 단으로 옮겨 간 문단은 페이지네이션 후 같은 범위를 다시 호출해 새 폭으로
    /// 접을 수 있다. 범위 밖의 본문·셀·주석·머리말 저장 줄은 건드리지 않는다.
    /// 텍스트 편집 이벤트와 캐럿 저장 위치를 만들지 않으며 배치 중에는 쪽 나눔을 미룬다.
    pub fn reflow_body_paragraph_range_native(
        &mut self,
        sec_idx: usize,
        range: std::ops::Range<usize>,
    ) -> Result<(), HwpError> {
        let section = self
            .document
            .sections
            .get(sec_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)))?;
        if range.start > range.end || range.end > section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "본문 문단 범위 {}..{} 범위 초과",
                range.start, range.end
            )));
        }
        if range.is_empty() {
            return Ok(());
        }

        let styles = self.resolve_render_styles();
        let dpi = self.dpi;
        // 어느 저장 줄도 비우기 전에 모든 문단 상자를 검사한다. 문단 여백이 단 폭을
        // 넘는 요청은 기존 저장 줄을 잃거나 범위 일부만 바꾸지 않고 거절한다.
        let boxes: Vec<_> = range
            .clone()
            .map(|para_idx| {
                let column_def = Self::find_column_def_for_paragraph(&section.paragraphs, para_idx);
                let layout =
                    PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, dpi);
                let col_idx = self
                    .para_column_map
                    .get(sec_idx)
                    .and_then(|columns| columns.get(para_idx))
                    .copied()
                    .unwrap_or(0) as usize;
                let column = layout
                    .column_areas
                    .get(col_idx)
                    .unwrap_or(&layout.column_areas[0]);
                let para = &section.paragraphs[para_idx];
                let paragraph_box = ParagraphBox::body_for_style(
                    column.width,
                    styles.para_styles.get(para.para_shape_id as usize),
                    dpi,
                );
                if !paragraph_box.is_usable() {
                    return Err(HwpError::RenderError(format!(
                        "본문 문단 {}의 여백이 단 너비를 넘습니다",
                        para_idx
                    )));
                }
                Ok(paragraph_box)
            })
            .collect::<Result<_, _>>()?;
        for (para_idx, paragraph_box) in range.zip(boxes) {
            reflow_body_paragraph_in_box(
                &mut self.document.sections[sec_idx].paragraphs[para_idx],
                paragraph_box,
                &styles,
                dpi,
            );
            self.fit_cell_grid(sec_idx, para_idx, &styles);
        }
        self.refresh_section_native(sec_idx)
    }

    /// 저장 줄을 보존하며 직접 수정한 구역의 스타일·조판·렌더 캐시를 갱신한다.
    /// 단 구분선처럼 줄바꿈 폭이 그대로인 변경에 쓰며 배치 중에는 쪽 나눔을 미룬다.
    pub fn refresh_section_native(&mut self, sec_idx: usize) -> Result<(), HwpError> {
        let section = self
            .document
            .sections
            .get_mut(sec_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)))?;
        section.raw_stream = None;
        // 기존 rebuild_section과 같은 순서로 파생 상태를 갱신하되 배치는 존중한다.
        self.rebuild_resolved_styles();
        self.flush_cell_format_vpos();
        self.recompose_section(sec_idx);
        self.paginate_if_needed();
        Ok(())
    }

    /// [#7490] 문단 모양 `old_id` 와 `new_id` 의 들여쓰기(HWPUNIT).
    pub(crate) fn para_shape_indents(&self, old_id: u16, new_id: u16) -> (i32, i32) {
        let indent = |id: u16| {
            self.document
                .doc_info
                .para_shapes
                .get(usize::from(id))
                .map_or(0, |shape| shape.indent)
        };
        (indent(old_id), indent(new_id))
    }

    pub fn get_char_properties_at_native(
        &self,
        sec_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let section = self
            .document
            .sections
            .get(sec_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)))?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::RenderError(format!("문단 {} 범위 초과", para_idx)))?;
        Ok(self.build_char_properties_json(para, char_offset))
    }

    /// 셀 내부 문단의 글자 속성 조회 (네이티브)
    pub fn get_cell_char_properties_at_native(
        &self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .get_cell_paragraph_ref(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?;
        Ok(self.build_char_properties_json(para, char_offset))
    }

    /// 캐럿 위치의 문단 속성 조회 (네이티브)
    pub fn get_para_properties_at_native(
        &self,
        sec_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        let section = self
            .document
            .sections
            .get(sec_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)))?;
        let Some(para) = section.paragraphs.get(para_idx) else {
            if let Some(src) = self.virtual_endnote_para_source(sec_idx, para_idx) {
                return self.get_para_properties_in_footnote_native(
                    src.section_index,
                    src.para_index,
                    src.control_index,
                    src.note_para_index,
                );
            }
            return Err(HwpError::RenderError(format!(
                "문단 {} 범위 초과",
                para_idx
            )));
        };
        let mut json = self.build_para_properties_json(para.para_shape_id, sec_idx);

        if let Some((mode, start_num)) = self.numbering_restart_properties(sec_idx, para_idx) {
            json.pop(); // 마지막 '}' 제거
            json.push_str(&format!(
                ",\"numberingRestartMode\":{},\"numberingStartNum\":{}}}",
                mode, start_num
            ));
        }

        Ok(json)
    }

    fn virtual_endnote_para_source(
        &self,
        sec_idx: usize,
        para_idx: usize,
    ) -> Option<crate::renderer::pagination::EndnoteParaSource> {
        let body_len = self.document.sections.get(sec_idx)?.paragraphs.len();
        let local_idx = para_idx.checked_sub(body_len)?;
        self.pagination
            .get(sec_idx)?
            .endnote_para_sources
            .get(local_idx)
            // [#7860] 편집 명령은 본문 문단의 미주 주소만 받는다. 표 셀 안 미주는 제외한다.
            .filter(|src| src.cell_path.is_empty())
            .cloned()
    }

    /// 셀 내부 문단의 문단 속성 조회 (네이티브)
    pub fn get_cell_para_properties_at_native(
        &self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .get_cell_paragraph_ref(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?;
        Ok(self.build_para_properties_json(para.para_shape_id, sec_idx))
    }

    /// 글자 속성 JSON 생성 헬퍼
    pub(crate) fn build_char_properties_json(
        &self,
        para: &crate::model::paragraph::Paragraph,
        char_offset: usize,
    ) -> String {
        let char_shape_id = para.char_shape_id_at(char_offset).unwrap_or(0);
        let style = self.styles.char_styles.get(char_shape_id as usize);

        match style {
            Some(cs) => {
                use crate::model::style::UnderlineType;
                use crate::renderer::style_resolver::detect_lang_category;

                // 캐럿 위치 문자의 언어 카테고리를 판별하여 해당 폰트 반환
                let lang_index = para
                    .text
                    .chars()
                    .nth(char_offset)
                    .map(|ch| detect_lang_category(ch))
                    .unwrap_or(0);
                let font_family_raw = cs.font_family_for_lang(lang_index);
                let font_family =
                    crate::renderer::style_resolver::primary_font_name(&font_family_raw);

                let escaped_font = super::super::helpers::json_escape(font_family);
                let underline = !matches!(cs.underline, UnderlineType::None);
                let underline_type_str = match cs.underline {
                    UnderlineType::None => "None",
                    UnderlineType::Bottom => "Bottom",
                    UnderlineType::Top => "Top",
                    UnderlineType::Center => "Center",
                };

                // raw CharShape에서 추가 속성 읽기
                let raw_cs = self
                    .document
                    .doc_info
                    .char_shapes
                    .get(char_shape_id as usize);
                let base_size = raw_cs.map(|s| s.base_size).unwrap_or(1000);

                // 언어별 글꼴 이름 배열 (원본 폰트명만, 폴백 제외)
                let font_families: Vec<String> = (0..7usize)
                    .map(|i| {
                        let name = cs.font_family_for_lang(i);
                        let primary = crate::renderer::style_resolver::primary_font_name(&name);
                        super::super::helpers::json_escape(primary)
                    })
                    .collect();
                let font_families_json = format!(
                    "[{}]",
                    font_families
                        .iter()
                        .map(|f| format!("\"{}\"", f))
                        .collect::<Vec<_>>()
                        .join(",")
                );

                // 언어별 수치 배열
                let (ratios, spacings, relative_sizes, char_offsets) = match raw_cs {
                    Some(s) => (s.ratios, s.spacings, s.relative_sizes, s.char_offsets),
                    None => ([100u8; 7], [0i8; 7], [100u8; 7], [0i8; 7]),
                };
                let ratios_json = format!(
                    "[{}]",
                    ratios
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let spacings_json = format!(
                    "[{}]",
                    spacings
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let relative_sizes_json = format!(
                    "[{}]",
                    relative_sizes
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let char_offsets_json = format!(
                    "[{}]",
                    char_offsets
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );

                let (
                    shadow_type,
                    shadow_color,
                    shadow_offset_x,
                    shadow_offset_y,
                    outline_type,
                    subscript,
                    superscript,
                    shade_color,
                    emboss,
                    engrave,
                    emphasis_dot,
                    underline_shape,
                    strike_shape,
                    kerning,
                ) = match raw_cs {
                    Some(s) => (
                        s.shadow_type,
                        s.shadow_color,
                        s.shadow_offset_x,
                        s.shadow_offset_y,
                        s.outline_type,
                        s.subscript,
                        s.superscript,
                        s.shade_color,
                        s.emboss,
                        s.engrave,
                        s.emphasis_dot,
                        s.underline_shape,
                        s.strike_shape,
                        s.kerning,
                    ),
                    None => (
                        0, 0xB2B2B2, 0i8, 0i8, 0, false, false, 0xFFFFFF, false, false, 0, 0, 0,
                        false,
                    ),
                };

                // 글자 테두리/배경 정보
                let border_fill_json = self.build_char_border_fill_json(raw_cs);

                format!(
                    concat!(
                        "{{\"fontFamily\":\"{}\",\"fontSize\":{},\"bold\":{},\"italic\":{},",
                        "\"underline\":{},\"underlineType\":\"{}\",\"underlineColor\":\"{}\",",
                        "\"strikethrough\":{},\"strikeColor\":\"{}\",",
                        "\"textColor\":\"{}\",\"shadeColor\":\"{}\",",
                        "\"shadowType\":{},\"shadowColor\":\"{}\",\"shadowOffsetX\":{},\"shadowOffsetY\":{},",
                        "\"outlineType\":{},",
                        "\"subscript\":{},\"superscript\":{},",
                        "\"emboss\":{},\"engrave\":{},",
                        "\"emphasisDot\":{},\"underlineShape\":{},\"strikeShape\":{},\"kerning\":{},",
                        "\"charShapeId\":{},",
                        "\"fontFamilies\":{},",
                        "\"ratios\":{},\"spacings\":{},\"relativeSizes\":{},\"charOffsets\":{},",
                        "{}",
                        "}}"
                    ),
                    escaped_font, base_size, cs.bold, cs.italic,
                    underline, underline_type_str, color_ref_to_css(cs.underline_color),
                    cs.strikethrough, color_ref_to_css(raw_cs.map(|s| s.strike_color).unwrap_or(0)),
                    color_ref_to_css(cs.text_color), color_ref_to_css(shade_color),
                    shadow_type, color_ref_to_css(shadow_color), shadow_offset_x, shadow_offset_y,
                    outline_type,
                    subscript, superscript,
                    emboss, engrave,
                    emphasis_dot, underline_shape, strike_shape, kerning,
                    char_shape_id,
                    font_families_json,
                    ratios_json, spacings_json, relative_sizes_json, char_offsets_json,
                    border_fill_json,
                )
            }
            None => {
                format!(
                    concat!(
                        "{{\"fontFamily\":\"sans-serif\",\"fontSize\":1000,\"bold\":false,\"italic\":false,",
                        "\"underline\":false,\"underlineType\":\"None\",\"underlineColor\":\"#000000\",",
                        "\"strikethrough\":false,\"strikeColor\":\"#000000\",",
                        "\"textColor\":\"#000000\",\"shadeColor\":\"#ffffff\",",
                        "\"shadowType\":0,\"shadowColor\":\"#b2b2b2\",\"shadowOffsetX\":0,\"shadowOffsetY\":0,",
                        "\"outlineType\":0,",
                        "\"subscript\":false,\"superscript\":false,",
                        "\"emboss\":false,\"engrave\":false,",
                        "\"emphasisDot\":0,\"underlineShape\":0,\"strikeShape\":0,\"kerning\":false,",
                        "\"charShapeId\":{},",
                        "\"fontFamilies\":[\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\"],",
                        "\"ratios\":[100,100,100,100,100,100,100],\"spacings\":[0,0,0,0,0,0,0],",
                        "\"relativeSizes\":[100,100,100,100,100,100,100],\"charOffsets\":[0,0,0,0,0,0,0],",
                        "\"borderFillId\":0,",
                        "\"borderLeft\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderRight\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderTop\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderBottom\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1",
                        "}}"
                    ),
                    char_shape_id
                )
            }
        }
    }

    /// charShapeId로 직접 글자 속성 JSON을 빌드 (스타일 상세 조회용)
    pub(crate) fn build_char_properties_json_by_id(&self, char_shape_id: u16) -> String {
        let style = self.styles.char_styles.get(char_shape_id as usize);
        match style {
            Some(cs) => {
                use crate::model::style::UnderlineType;
                // 한글(0) 언어를 기본으로 사용
                let font_family_raw = cs.font_family_for_lang(0);
                let font_family =
                    crate::renderer::style_resolver::primary_font_name(&font_family_raw);
                let escaped_font = super::super::helpers::json_escape(font_family);
                let underline = !matches!(cs.underline, UnderlineType::None);
                let underline_type_str = match cs.underline {
                    UnderlineType::None => "None",
                    UnderlineType::Bottom => "Bottom",
                    UnderlineType::Top => "Top",
                    UnderlineType::Center => "Center",
                };
                let raw_cs = self
                    .document
                    .doc_info
                    .char_shapes
                    .get(char_shape_id as usize);
                let base_size = raw_cs.map(|s| s.base_size).unwrap_or(1000);
                let font_families: Vec<String> = (0..7usize)
                    .map(|i| {
                        let name = cs.font_family_for_lang(i);
                        let primary = crate::renderer::style_resolver::primary_font_name(&name);
                        super::super::helpers::json_escape(primary)
                    })
                    .collect();
                let font_families_json = format!(
                    "[{}]",
                    font_families
                        .iter()
                        .map(|f| format!("\"{}\"", f))
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let (ratios, spacings, relative_sizes, char_offsets) = match raw_cs {
                    Some(s) => (s.ratios, s.spacings, s.relative_sizes, s.char_offsets),
                    None => ([100u8; 7], [0i8; 7], [100u8; 7], [0i8; 7]),
                };
                let ratios_json = format!(
                    "[{}]",
                    ratios
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let spacings_json = format!(
                    "[{}]",
                    spacings
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let relative_sizes_json = format!(
                    "[{}]",
                    relative_sizes
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let char_offsets_json = format!(
                    "[{}]",
                    char_offsets
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                let (
                    shadow_type,
                    shadow_color,
                    shadow_offset_x,
                    shadow_offset_y,
                    outline_type,
                    subscript,
                    superscript,
                    shade_color,
                    emboss,
                    engrave,
                    emphasis_dot,
                    underline_shape,
                    strike_shape,
                    kerning,
                ) = match raw_cs {
                    Some(s) => (
                        s.shadow_type,
                        s.shadow_color,
                        s.shadow_offset_x,
                        s.shadow_offset_y,
                        s.outline_type,
                        s.subscript,
                        s.superscript,
                        s.shade_color,
                        s.emboss,
                        s.engrave,
                        s.emphasis_dot,
                        s.underline_shape,
                        s.strike_shape,
                        s.kerning,
                    ),
                    None => (
                        0, 0xB2B2B2, 0i8, 0i8, 0, false, false, 0xFFFFFF, false, false, 0, 0, 0,
                        false,
                    ),
                };
                let border_fill_json = self.build_char_border_fill_json(raw_cs);
                format!(
                    concat!(
                        "{{\"fontFamily\":\"{}\",\"fontSize\":{},\"bold\":{},\"italic\":{},",
                        "\"underline\":{},\"underlineType\":\"{}\",\"underlineColor\":\"{}\",",
                        "\"strikethrough\":{},\"strikeColor\":\"{}\",",
                        "\"textColor\":\"{}\",\"shadeColor\":\"{}\",",
                        "\"shadowType\":{},\"shadowColor\":\"{}\",\"shadowOffsetX\":{},\"shadowOffsetY\":{},",
                        "\"outlineType\":{},",
                        "\"subscript\":{},\"superscript\":{},",
                        "\"emboss\":{},\"engrave\":{},",
                        "\"emphasisDot\":{},\"underlineShape\":{},\"strikeShape\":{},\"kerning\":{},",
                        "\"charShapeId\":{},",
                        "\"fontFamilies\":{},",
                        "\"ratios\":{},\"spacings\":{},\"relativeSizes\":{},\"charOffsets\":{},",
                        "{}",
                        "}}"
                    ),
                    escaped_font, base_size, cs.bold, cs.italic,
                    underline, underline_type_str, color_ref_to_css(cs.underline_color),
                    cs.strikethrough, color_ref_to_css(raw_cs.map(|s| s.strike_color).unwrap_or(0)),
                    color_ref_to_css(cs.text_color), color_ref_to_css(shade_color),
                    shadow_type, color_ref_to_css(shadow_color), shadow_offset_x, shadow_offset_y,
                    outline_type,
                    subscript, superscript,
                    emboss, engrave,
                    emphasis_dot, underline_shape, strike_shape, kerning,
                    char_shape_id,
                    font_families_json,
                    ratios_json, spacings_json, relative_sizes_json, char_offsets_json,
                    border_fill_json,
                )
            }
            None => {
                format!(
                    concat!(
                        "{{\"fontFamily\":\"sans-serif\",\"fontSize\":1000,\"bold\":false,\"italic\":false,",
                        "\"underline\":false,\"underlineType\":\"None\",\"underlineColor\":\"#000000\",",
                        "\"strikethrough\":false,\"strikeColor\":\"#000000\",",
                        "\"textColor\":\"#000000\",\"shadeColor\":\"#ffffff\",",
                        "\"shadowType\":0,\"shadowColor\":\"#b2b2b2\",\"shadowOffsetX\":0,\"shadowOffsetY\":0,",
                        "\"outlineType\":0,",
                        "\"subscript\":false,\"superscript\":false,",
                        "\"emboss\":false,\"engrave\":false,",
                        "\"emphasisDot\":0,\"underlineShape\":0,\"strikeShape\":0,\"kerning\":false,",
                        "\"charShapeId\":{},",
                        "\"fontFamilies\":[\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\",\"sans-serif\"],",
                        "\"ratios\":[100,100,100,100,100,100,100],\"spacings\":[0,0,0,0,0,0,0],",
                        "\"relativeSizes\":[100,100,100,100,100,100,100],\"charOffsets\":[0,0,0,0,0,0,0],",
                        "\"borderFillId\":0,",
                        "\"borderLeft\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderRight\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderTop\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderBottom\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1",
                        "}}"
                    ),
                    char_shape_id
                )
            }
        }
    }

    /// 글자 테두리/배경 JSON 헬퍼 — CharShape의 border_fill_id를 참조하여 BorderFill 정보를 JSON 문자열로 반환
    pub(crate) fn build_char_border_fill_json(
        &self,
        raw_cs: Option<&crate::model::style::CharShape>,
    ) -> String {
        let bf_id = raw_cs.map(|s| s.border_fill_id).unwrap_or(0);
        if bf_id == 0 {
            return concat!(
                "\"borderFillId\":0,",
                "\"borderLeft\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderRight\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderTop\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderBottom\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1"
            ).to_string();
        }
        let bf = self
            .document
            .doc_info
            .border_fills
            .get((bf_id - 1) as usize);
        match bf {
            Some(bf) => {
                let dir_names = ["Left", "Right", "Top", "Bottom"];
                let borders_json: Vec<String> = bf.borders.iter().enumerate().map(|(i, b)| {
                    format!(
                        "\"border{}\":{{\"type\":{},\"width\":{},\"color\":\"{}\"}}",
                        dir_names[i],
                        border_line_type_to_u8_val(b.line_type),
                        b.width,
                        color_ref_to_css(b.color),
                    )
                }).collect();
                let (fill_type_str, fill_color, pat_color, pat_type) = fill_json_values(&bf.fill);
                format!(
                    "\"borderFillId\":{},{},\"fillType\":\"{}\",\"fillColor\":\"{}\",\"patternColor\":\"{}\",\"patternType\":{}",
                    bf_id,
                    borders_json.join(","),
                    fill_type_str, fill_color, pat_color, pat_type,
                )
            }
            None => {
                concat!(
                    "\"borderFillId\":0,",
                    "\"borderLeft\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderRight\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderTop\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderBottom\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1"
                ).to_string()
            }
        }
    }

    /// 문단 속성 JSON 생성 헬퍼
    pub(crate) fn build_para_properties_json(&self, para_shape_id: u16, sec_idx: usize) -> String {
        use crate::model::style::{Alignment, HeadType};
        let ps = self.styles.para_styles.get(para_shape_id as usize);

        // 탭 정의 조회
        let raw_ps = self
            .document
            .doc_info
            .para_shapes
            .get(para_shape_id as usize);
        let tab_def_id = raw_ps.map(|p| p.tab_def_id).unwrap_or(0);
        let tab_def = self.document.doc_info.tab_defs.get(tab_def_id as usize);
        let tab_auto_left = tab_def.map(|td| td.auto_tab_left).unwrap_or(false);
        let tab_auto_right = tab_def.map(|td| td.auto_tab_right).unwrap_or(false);
        let tab_stops_json = tab_def
            .map(|td| {
                td.tabs
                    .iter()
                    .map(|t| {
                        format!(
                            "{{\"position\":{},\"type\":{},\"fill\":{}}}",
                            t.position, t.tab_type, t.fill_type
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        let default_tab_spacing = self
            .document
            .sections
            .get(sec_idx)
            .map(|s| s.section_def.default_tab_spacing)
            .unwrap_or(4000);

        // 테두리/배경 조회
        let bf_id = raw_ps.map(|p| p.border_fill_id).unwrap_or(0);
        let border_spacing = raw_ps.map(|p| p.border_spacing).unwrap_or([0; 4]);
        let border_fill_json = if bf_id > 0 {
            if let Some(bf) = self
                .document
                .doc_info
                .border_fills
                .get((bf_id - 1) as usize)
            {
                let dir_names = ["Left", "Right", "Top", "Bottom"];
                let borders: Vec<String> = bf
                    .borders
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        format!(
                            "\"border{}\":{{\"type\":{},\"width\":{},\"color\":\"{}\"}}",
                            dir_names[i],
                            border_line_type_to_u8_val(b.line_type),
                            b.width,
                            color_ref_to_css(b.color),
                        )
                    })
                    .collect();
                let (fill_type_str, fill_color, pat_color, pat_type) = fill_json_values(&bf.fill);
                format!(
                    "\"borderFillId\":{},{},\"fillType\":\"{}\",\"fillColor\":\"{}\",\"patternColor\":\"{}\",\"patternType\":{}",
                    bf_id, borders.join(","), fill_type_str, fill_color, pat_color, pat_type,
                )
            } else {
                format!(
                    concat!(
                        "\"borderFillId\":0,",
                        "\"borderLeft\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderRight\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderTop\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderBottom\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1"
                    )
                )
            }
        } else {
            format!(
                concat!(
                    "\"borderFillId\":0,",
                    "\"borderLeft\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                    "\"borderRight\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                    "\"borderTop\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                    "\"borderBottom\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                    "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1"
                )
            )
        };

        // [Task #1037 + para-unit regression] dialog 표시 한컴 정합:
        // - margin/indent 는 raw_ps 직접 사용 (variant_div 미적용)
        // - HWP3 native 만 raw margin_left 가 continuation 라인 position 이므로
        //   한컴 dialog "왼쪽 여백" 을 effective first-line position 으로 보정한다.
        // - HWP5/HWPX 및 HWP3→HWP5 변환본은 raw margin_left 가 dialog 의 왼쪽 여백 의미다.
        let (raw_left_hu, raw_right_hu, raw_indent_hu) = raw_ps
            .map(|r| (r.margin_left, r.margin_right, r.indent))
            .unwrap_or((0, 0, 0));
        // parser_architecture.md §47: 공통 편집 레이어에서 header.version 직접
        // 비교를 새로 만들지 않고 layout_profile() 질의로 판정한다.
        // `version.major==3 && !hwp3_layout()` 은 hwp3_native_layout() 과 동치다:
        // native HWP3 는 format=Hwp3·hwp3_lineage=false·major=3, 변환본은
        // format=Hwp5·hwp3_lineage=true·major=5 이므로 4개 출처 모두 결과가 같다.
        let is_hwp3_native = self.document.layout_profile().hwp3_native_layout();
        let effective_left_hu = if is_hwp3_native {
            raw_left_hu + raw_indent_hu.min(0)
        } else {
            raw_left_hu
        };
        // [Issue #1172] ParaShape margin/indent 의 IR 값은 2× 스케일이다
        // (HWP5 바이너리 원본 스케일, HWPX 도 parser 의 val2x 로 통일 — header.rs).
        // 즉 1pt = 200 HWPUNIT. 한컴 편집기 정답: para-001 margin 2000 → 10.0pt.
        // dialog 표시(px→pt by frontend pxToPt)와 정합하려면 표준 hwpunit_to_px(7200/inch,
        // 1× 가정) 적용 전에 2× 스케일을 1× 로 환산(÷2)해야 한다. (종전: ÷2 누락 → 2배 표시)
        let dialog_margin_left_px = crate::renderer::hwpunit_to_px(effective_left_hu / 2, self.dpi);
        let dialog_margin_right_px = crate::renderer::hwpunit_to_px(raw_right_hu / 2, self.dpi);
        let dialog_indent_px = crate::renderer::hwpunit_to_px(raw_indent_hu / 2, self.dpi);

        match ps {
            Some(ps) => {
                let align_str = match ps.alignment {
                    Alignment::Justify => "justify",
                    Alignment::Left => "left",
                    Alignment::Right => "right",
                    Alignment::Center => "center",
                    Alignment::Distribute => "distribute",
                    Alignment::Split => "split",
                };
                let head_str = match ps.head_type {
                    HeadType::None => "None",
                    HeadType::Outline => "Outline",
                    HeadType::Number => "Number",
                    HeadType::Bullet => "Bullet",
                };
                // 원본 ParaShape에서 attr 비트 추출
                let (a1, a2) = raw_ps.map(|r| (r.attr1, r.attr2)).unwrap_or((0, 0));
                // #2777 정본: breakSetting은 attr1 16-19, autoSpacing은 attr2 4/5.
                let widow_orphan = (a1 >> 16) & 1 != 0;
                let keep_with_next = (a1 >> 17) & 1 != 0;
                let keep_lines = (a1 >> 18) & 1 != 0;
                let page_break_before = (a1 >> 19) & 1 != 0;
                let font_line_height = (a1 >> 22) & 1 != 0;
                let single_line = (a2 & 0x03) != 0;
                let auto_space_kr_en = (a2 >> 4) & 1 != 0;
                let auto_space_kr_num = (a2 >> 5) & 1 != 0;
                let vertical_align = (a1 >> 20) & 0x03;
                let english_break_unit = (a1 >> 5) & 0x03;
                let korean_break_unit = (a1 >> 7) & 0x01;
                let border_connect = (a1 >> 28) & 1 != 0;
                let border_ignore_margin = (a1 >> 29) & 1 != 0;
                let raw_lengths = raw_ps.map_or_else(String::new, |raw| {
                    format!(
                        concat!(
                            r#""marginLeftRaw":{},"marginRightRaw":{},"indentRaw":{},"#,
                            r#""spacingBeforeRaw":{},"spacingAfterRaw":{},"#
                        ),
                        raw.margin_left,
                        raw.margin_right,
                        raw.indent,
                        raw.spacing_before,
                        raw.spacing_after
                    )
                });
                let resolved_left = if is_hwp3_native {
                    ps.margin_left + ps.indent.min(0.0)
                } else {
                    ps.margin_left
                };
                format!(
                    concat!(
                        "{{\"alignment\":\"{}\",\"lineSpacing\":{:.1},\"lineSpacingType\":\"{:?}\",",
                        "\"marginLeft\":{:.1},\"marginRight\":{:.1},\"indent\":{:.1},",
                        "\"spacingBefore\":{:.1},\"spacingAfter\":{:.1},\"paraShapeId\":{},",
                        "{}\"marginLeftPx\":{},\"marginRightPx\":{},\"indentPx\":{},",
                        "\"spacingBeforePx\":{},\"spacingAfterPx\":{},",
                        "\"headType\":\"{}\",\"paraLevel\":{},\"numberingId\":{},",
                        "\"widowOrphan\":{},\"keepWithNext\":{},\"keepLines\":{},\"pageBreakBefore\":{},",
                        "\"fontLineHeight\":{},\"singleLine\":{},",
                        "\"autoSpaceKrEn\":{},\"autoSpaceKrNum\":{},\"verticalAlign\":{},",
                        "\"englishBreakUnit\":{},\"koreanBreakUnit\":{},",
                        "\"tabAutoLeft\":{},\"tabAutoRight\":{},\"tabStops\":[{}],\"defaultTabSpacing\":{},",
                        "{},\"borderSpacing\":[{},{},{},{}],",
                        "\"borderConnect\":{},\"borderIgnoreMargin\":{}}}"
                    ),
                    align_str,
                    ps.line_spacing, ps.line_spacing_type,
                    dialog_margin_left_px, dialog_margin_right_px, dialog_indent_px,
                    // spacing_before/after는 원본 HWPUNIT → px (1x) 변환 (Task #9)
                    // ResolvedParaStyle은 /2.0이 적용되어 UI 표시에 부적합
                    raw_ps.map(|r| crate::renderer::hwpunit_to_px(r.spacing_before, self.dpi)).unwrap_or(ps.spacing_before),
                    raw_ps.map(|r| crate::renderer::hwpunit_to_px(r.spacing_after, self.dpi)).unwrap_or(ps.spacing_after),
                    para_shape_id,
                    raw_lengths, resolved_left, ps.margin_right, ps.indent,
                    ps.spacing_before, ps.spacing_after,
                    head_str, ps.para_level, ps.numbering_id,
                    widow_orphan, keep_with_next, keep_lines, page_break_before,
                    font_line_height, single_line,
                    auto_space_kr_en, auto_space_kr_num, vertical_align,
                    english_break_unit, korean_break_unit,
                    tab_auto_left, tab_auto_right, tab_stops_json, default_tab_spacing,
                    border_fill_json,
                    border_spacing[0], border_spacing[1], border_spacing[2], border_spacing[3],
                    border_connect, border_ignore_margin,
                )
            }
            None => {
                format!(
                    concat!(
                        "{{\"alignment\":\"justify\",\"lineSpacing\":160.0,\"lineSpacingType\":\"Percent\",",
                        "\"marginLeft\":0.0,\"marginRight\":0.0,\"indent\":0.0,",
                        "\"spacingBefore\":0.0,\"spacingAfter\":0.0,\"paraShapeId\":{},",
                        "\"headType\":\"None\",\"paraLevel\":0,\"numberingId\":0,",
                        "\"widowOrphan\":false,\"keepWithNext\":false,\"keepLines\":false,\"pageBreakBefore\":false,",
                        "\"fontLineHeight\":false,\"singleLine\":false,",
                        "\"autoSpaceKrEn\":false,\"autoSpaceKrNum\":false,\"verticalAlign\":0,",
                        "\"englishBreakUnit\":0,\"koreanBreakUnit\":0,",
                        "\"tabAutoLeft\":false,\"tabAutoRight\":false,\"tabStops\":[],\"defaultTabSpacing\":{},",
                        "\"borderFillId\":0,",
                        "\"borderLeft\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderRight\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderTop\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"borderBottom\":{{\"type\":0,\"width\":0,\"color\":\"#000000\"}},",
                        "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1,",
                        "\"borderSpacing\":[0,0,0,0],",
                        "\"borderConnect\":false,\"borderIgnoreMargin\":false}}"
                    ),
                    para_shape_id, default_tab_spacing
                )
            }
        }
    }

    /// 글꼴 이름으로 font_id를 조회하거나 새로 생성한다 (네이티브).
    pub fn find_or_create_font_id_native(&mut self, name: &str) -> i32 {
        let font_faces = &self.document.doc_info.font_faces;

        // 한글(0번) 카테고리에서 검색
        if !font_faces.is_empty() {
            for (idx, font) in font_faces[0].iter().enumerate() {
                if font.name == name {
                    return idx as i32;
                }
            }
        }

        // 없으면 7개 전체 카테고리에 동일 이름으로 신규 등록
        let new_font = crate::model::style::Font {
            raw_data: None,
            name: name.to_string(),
            alt_type: 0,
            is_embedded: false,
            bin_item_id_ref: String::new(),
            resolved_bin_data_id: None,
            alt_name: None,
            type_info: None,
            default_name: None,
            subst_font: None,
            native_program: None,
        };

        let font_faces = &mut self.document.doc_info.font_faces;
        // font_faces가 7개 미만이면 확장
        while font_faces.len() < 7 {
            font_faces.push(Vec::new());
        }

        let new_id = font_faces[0].len();
        for lang in 0..7 {
            font_faces[lang].push(new_font.clone());
        }

        // raw_stream 보존: 7개 언어 카테고리에 FACE_NAME surgical insert
        if let Some(ref mut raw) = self.document.doc_info.raw_stream {
            let face_data = crate::serializer::doc_info::serialize_face_name(&new_font);
            let _ = crate::serializer::doc_info::surgical_insert_font_all_langs(raw, &face_data);
        }
        new_id as i32
    }

    /// 특정 언어 카테고리에서 글꼴 이름으로 ID를 찾거나, 없으면 해당 카테고리에만 등록한다.
    pub fn find_or_create_font_id_for_lang(&mut self, lang: usize, name: &str) -> i32 {
        if lang >= 7 {
            return -1;
        }
        let font_faces = &self.document.doc_info.font_faces;
        if font_faces.len() <= lang {
            return -1;
        }

        // 해당 언어 카테고리에서 검색
        for (idx, font) in font_faces[lang].iter().enumerate() {
            if font.name == name {
                return idx as i32;
            }
        }

        // 없으면 해당 카테고리에만 등록 (다른 언어 카테고리 font_faces 길이 맞추기)
        let new_font = crate::model::style::Font {
            raw_data: None,
            name: name.to_string(),
            alt_type: 0,
            is_embedded: false,
            bin_item_id_ref: String::new(),
            resolved_bin_data_id: None,
            alt_name: None,
            type_info: None,
            default_name: None,
            subst_font: None,
            native_program: None,
        };

        let font_faces = &mut self.document.doc_info.font_faces;
        while font_faces.len() < 7 {
            font_faces.push(Vec::new());
        }

        // 모든 카테고리의 길이를 맞추기 위해 전체에 등록
        let new_id = font_faces[lang].len();
        for l in 0..7 {
            if l == lang {
                font_faces[l].push(new_font.clone());
            } else {
                // 다른 카테고리에는 placeholder 등록 (길이 동기화)
                let placeholder = if !font_faces[l].is_empty() {
                    // 첫 번째 폰트를 복제 (기본 글꼴)
                    font_faces[l][0].clone()
                } else {
                    new_font.clone()
                };
                font_faces[l].push(placeholder);
            }
        }

        // raw_stream 보존
        if let Some(ref mut raw) = self.document.doc_info.raw_stream {
            let face_data = crate::serializer::doc_info::serialize_face_name(&new_font);
            let _ = crate::serializer::doc_info::surgical_insert_font_all_langs(raw, &face_data);
        }
        new_id as i32
    }

    /// 글자 서식의 `fontName`(글꼴 이름)을 언어 슬롯별 `font_ids` 로 풀어 `mods` 에 넣는다.
    ///
    /// 호출자가 글꼴 ID 를 미리 알 수 없는 경우(CLI·에이전트)를 위한 축이다. 이름이 문서에 없으면
    /// HTML 붙여넣기와 같은 `find_or_register_font_ids` 로 슬롯마다 등록하고, 등록이 일어나면
    /// DocInfo 패스스루(`raw_stream`)를 무효화해 저장본에 새 글꼴이 실리게 한다.
    /// `fontId`·`fontIds` 와 함께 주면 어느 쪽이 이길지 모호하므로 오류로 돌린다.
    pub(crate) fn resolve_font_name_mods(
        &mut self,
        mods: &mut crate::model::style::CharShapeMods,
    ) -> Result<(), HwpError> {
        let Some(name) = mods.font_name.take() else {
            return Ok(());
        };
        if mods.font_id.is_some() || mods.font_ids.is_some() || mods.font_slot_ids.is_some() {
            return Err(HwpError::RenderError(
                "fontName 은 fontId·fontIds·fontSlotIds 와 함께 쓸 수 없음".to_string(),
            ));
        }
        let before: Vec<usize> = self
            .document
            .doc_info
            .font_faces
            .iter()
            .map(|slot| slot.len())
            .collect();
        let ids = self.find_or_register_font_ids(&name).ok_or_else(|| {
            HwpError::RenderError(format!("글꼴 이름을 등록할 수 없음: {}", name.trim()))
        })?;
        let after = self
            .document
            .doc_info
            .font_faces
            .iter()
            .map(|slot| slot.len());
        if !after.eq(before.iter().copied()) {
            self.document.doc_info.raw_stream_dirty = true;
        }
        mods.font_ids = Some(ids);
        Ok(())
    }

    /// 글자 서식 적용 (네이티브) — 본문 문단
    pub fn apply_char_format_native(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        if sec_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)));
        }
        if para_idx >= self.document.sections[sec_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 {} 범위 초과",
                para_idx
            )));
        }

        let mut mods = parse_char_shape_mods(props_json);
        self.resolve_font_name_mods(&mut mods)?;
        // border/fill JSON이 있으면 BorderFill 생성/재사용하여 border_fill_id 설정
        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }
        let stored_end = paragraph_flow_end(&self.document.sections[sec_idx].paragraphs[para_idx]);
        self.apply_char_mods_to_paragraph(sec_idx, para_idx, start_offset, end_offset, &mods)?;

        // 텍스트 폭/높이에 영향을 주는 글자 모양 변경 시 LineSeg 재계산.
        // 장평/자간은 글꼴 크기처럼 줄나눔과 페이지네이션을 바꾼다.
        if char_shape_mods_affect_text_flow(&mods) {
            let styles = self.resolve_render_styles();
            let section = &self.document.sections[sec_idx];
            let page_def = &section.section_def.page_def;
            let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, self.dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);
            let para_shape_id = self.document.sections[sec_idx].paragraphs[para_idx].para_shape_id;
            let para_style = styles.para_styles.get(para_shape_id as usize);
            // 본문: 열 상자.
            let paragraph_box = ParagraphBox::body_for_style(col_width, para_style, self.dpi);
            // Preserve the saved first-row origin while replacing the composed rows.
            reflow_line_segs(
                &mut self.document.sections[sec_idx].paragraphs[para_idx],
                paragraph_box,
                &styles,
                self.dpi,
            );
            self.fit_cell_grid(sec_idx, para_idx, &styles);
            let hwp3 = self.document.layout_profile().hwp3_layout();
            recalculate_section_vpos(
                &mut self.document.sections[sec_idx].paragraphs,
                para_idx,
                None,
                stored_end,
                &styles,
                self.dpi,
                hwp3,
            );
        }

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_paragraph_deferred_in_batch(sec_idx, para_idx);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 글자 서식 ID 직접 복원 (네이티브) — 본문 문단.
    ///
    /// Undo/Redo에서는 `CharProperties` JSON을 다시 적용하지 않고, 적용 전/후
    /// `char_shape_id`를 직접 복원한다. 조회 JSON은 UI 상태 표현용 값이 섞여
    /// 있으므로 history 복원 payload로 재해석하지 않는다.
    pub fn set_char_shape_id_native(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        char_shape_id: u32,
    ) -> Result<String, HwpError> {
        if sec_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)));
        }
        if para_idx >= self.document.sections[sec_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 {} 범위 초과",
                para_idx
            )));
        }
        if char_shape_id as usize >= self.document.doc_info.char_shapes.len() {
            return Err(HwpError::RenderError(format!(
                "글자 모양 ID {} 범위 초과 (총 {}개)",
                char_shape_id,
                self.document.doc_info.char_shapes.len()
            )));
        }

        let stored_end = paragraph_flow_end(&self.document.sections[sec_idx].paragraphs[para_idx]);
        let styles = self.resolve_render_styles();
        let available_box = {
            let section = &self.document.sections[sec_idx];
            let page_def = &section.section_def.page_def;
            let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, self.dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);
            let para_shape_id = section.paragraphs[para_idx].para_shape_id;
            let para_style = styles.para_styles.get(para_shape_id as usize);
            // 본문: 열 상자.
            ParagraphBox::body_for_style(col_width, para_style, self.dpi)
        };

        {
            let para = &mut self.document.sections[sec_idx].paragraphs[para_idx];
            para.apply_char_shape_range(start_offset, end_offset, char_shape_id);
            reflow_line_segs(para, available_box, &styles, self.dpi);
        }
        self.fit_cell_grid(sec_idx, para_idx, &styles);
        let hwp3 = self.document.layout_profile().hwp3_layout();
        recalculate_section_vpos(
            &mut self.document.sections[sec_idx].paragraphs,
            para_idx,
            None,
            stored_end,
            &styles,
            self.dpi,
            hwp3,
        );

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_paragraph_deferred_in_batch(sec_idx, para_idx);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 서식 뮤테이터의 파생 재계산 꼬리 — 배치 여부에 따라 재구성·재페이지네이션을
    /// 지연하거나 즉시 전체 rebuild 로 마친다.
    ///
    /// 배치 중(`begin_batch`~`end_batch`)에는 재구성·재페이지네이션을 `end_batch_native`
    /// 의 paginate() 1회로 미루고 구역만 dirty 로 표시한다 — 셀 텍스트 편집의 지연
    /// 계약(#2424)과 같은 모양이다. 셀 문단은 composed 에 없으므로 재구성 없이 flush
    /// 시점 재처리로 충분하다(본문 문단은 `rebuild_paragraph_deferred_in_batch`).
    /// 새 서식 id 가 doc_info 에 추가됐을 수 있으므로 스타일 해석만 즉시 갱신한다
    /// (O(스타일 수) — 재조판 비용과 무관).
    /// 배치 밖에서는 종전대로 전체 rebuild 이다(#4118).
    ///
    /// 패스스루(raw_stream) 무효화는 #2724 가드가 뮤테이터 본문의 직접 토큰을 요구하므로
    /// 호출자가 하고, 이 헬퍼는 파생 상태 정리만 소유한다.
    pub(crate) fn rebuild_section_deferred_in_batch(&mut self, sec_idx: usize) {
        if self.batch_mode {
            self.rebuild_resolved_styles();
            self.styles.supplemental_metrics = self
                .canvas_metrics
                .as_ref()
                .and_then(super::super::canvas_metrics::CanvasMetricSession::active_snapshot);
            self.mark_section_dirty(sec_idx);
        } else {
            self.rebuild_section(sec_idx);
        }
    }

    /// #10826 배치는 문단 표시를 유지한 채 마지막에 표를 잰다. 개별 적용에서는
    /// 구역 전체 재조합으로 그 표시가 사라지므로 편집한 표 하나의 직전 높이를 보존한다.
    pub(super) fn rebuild_formatted_cell(&mut self, section: usize, parent: usize, control: usize) {
        let owner = if !self.batch_mode && self.pending_cell_format_vpos {
            self.tac_host_row_candidate(section, parent, control)
        } else {
            None
        };
        self.rebuild_section_deferred_in_batch(section);
        if self.sync_tac_host_rows(owner.as_slice()) {
            self.paginate();
        }
    }

    /// 본문 문단 서식 뮤테이터의 꼬리 — `rebuild_section_deferred_in_batch` 와 같되,
    /// 배치 중에는 그 문단을 바로 다시 조합한다.
    ///
    /// 본문 문단은 셀과 달리 composed 에 글자 모양 런을 들고 있다. 다시 조합하지 않으면
    /// `end_batch` 의 paginate 가 옛 런으로 재고 그린다. 배치 밖에서는 전체 rebuild 가
    /// 구역을 다시 조합하므로 따로 할 일이 없다.
    pub(crate) fn rebuild_paragraph_deferred_in_batch(&mut self, sec_idx: usize, para_idx: usize) {
        self.rebuild_section_deferred_in_batch(sec_idx);
        if self.batch_mode {
            self.recompose_paragraph(sec_idx, para_idx);
        }
    }

    /// 줄 높이·문단 간격까지 바꾸는 본문 서식의 꼬리 — `rebuild_paragraph_deferred_in_batch` 와
    /// 같되, 뒤 문단의 저장 세로 위치도 옮겨지므로 배치를 끝낼 때 구역의 기존 측정값을
    /// 재사용하지 않게 한다.
    fn rebuild_paragraph_flow_deferred_in_batch(&mut self, sec_idx: usize, para_idx: usize) {
        self.rebuild_paragraph_deferred_in_batch(sec_idx, para_idx);
        if self.batch_mode {
            if let Some(dirty) = self.dirty_paragraphs.get_mut(sec_idx) {
                *dirty = None;
            }
        }
    }

    /// 글자 서식 적용 (네이티브) — 셀 내 문단
    pub fn apply_char_format_in_cell_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        // 실패한 주소는 글꼴·테두리를 등록하기 전에 거부한다.
        let base_ids = self
            .get_cell_paragraph_ref(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?
            .char_shape_ids_in_range(start_offset, end_offset);
        let mut mods = parse_char_shape_mods(props_json);
        self.resolve_font_name_mods(&mut mods)?;
        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }

        // 선택 안의 원본 모양 각각에 속성을 병합한다.
        {
            let ids = self.document.modified_char_shape_ids(base_ids, &mods);

            // 셀 문단에 범위 적용
            let cell_para = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            cell_para.try_map_char_shape_range(start_offset, end_offset, |id| {
                ids.get(&id)
                    .copied()
                    .ok_or_else(|| HwpError::RenderError(format!("글자 모양 변환 ID {id} 누락")))
            })?;
        }

        // 텍스트 폭/높이에 영향을 주는 글자 모양 변경 시 셀 내 LineSeg 재계산.
        //
        // [자체 발견] 예전에는 여기서 페이지 본문 단(column) 폭을 셀 리플로우에 그대로
        // 썼다 — 셀 폭은 보통 그 1/3~1/5 라 텍스트가 한 줄로 뭉쳐졌다 붙었다 하며 셀
        // 경계를 넘어 그려졌다. 같은 파일의 undo 형제 set_char_shape_id_in_cell_native
        // (:1219)는 이미 reflow_cell_paragraph 로 셀/글상자/캡션 폭을 올바르게 계산해서,
        // 서식 적용(do)과 undo 사이에 눈에 보이는 비대칭이 있었다. 그 헬퍼로 통일한다.
        if char_shape_mods_affect_text_flow(&mods) {
            self.reflow_cell_paragraph(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
            self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);
            // [#7265] 리플로우가 이 문단의 줄 수·높이를 바꿨으면 **후속 문단의 사다리도**
            // 다시 세워야 한다. 종전에는 이 표시가 없어 글자 크기를 키우면 문단이 두 줄이
            // 되는데 다음 문단은 옛 vpos 에 남아 글자가 포개졌다.
            //
            // #6639 가 문단모양 경로에 세운 지연 기구를 그대로 쓴다 — 저장 RowBreak
            // 원점을 보존하고 배치 경계에서 조각마다 한 번만 돌기 때문이다. 여기서
            // 곧바로 재계산하면 그 원점 보존 계약이 깨진다.
            if let Ok(cell_para) = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            ) {
                cell_para.cell_format_vpos_dirty = true;
            }
            self.pending_cell_format_vpos = true;
        }

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, control_idx);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// `applyCharFormatInCell` 의 cellPath 변형 (중첩 표 지원).
    ///
    /// flat 변형은 controlIndex/cellIndex 를 최외곽(cellPath[0]) 축으로 받아 중첩 셀에서
    /// 바깥 셀에 서식을 적용한다. 이 변형은 path 로 최내곽 셀 문단을 해석해 적용하고,
    /// 셀별 리플로우는 rebuild_section 의 전체 재조판이 담당한다(delete_range_in_cell_by_path 동형).
    #[allow(clippy::too_many_arguments)]
    pub fn apply_char_format_in_cell_by_path(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_offset: usize,
        end_offset: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        // [#2755] 깊이 1 셀은 flat 형제가 셀 폭 리플로우(paint-only 게이팅 포함)를 담당한다.
        // `apply_char_format_in_cell_native`(:1103)는 char_shape_mods_affect_text_flow 로
        // 게이팅한 뒤에만 reflow_cell_paragraph 를 호출하므로 밑줄/색 변경은 리플로우하지 않는다.
        let story = self.is_story_path(sec_idx, parent_para_idx, path);
        if path.len() == 1 && !story {
            let (control_idx, cell_idx, cell_para_idx) = path[0];
            return self.apply_char_format_in_cell_native(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
                start_offset,
                end_offset,
                props_json,
            );
        }

        let base_ids = {
            let para = self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
            para.char_shape_ids_in_range(start_offset, end_offset)
        };
        let mut mods = parse_char_shape_mods(props_json);
        self.resolve_font_name_mods(&mut mods)?;
        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }
        let ids = self.document.modified_char_shape_ids(base_ids, &mods);
        {
            let para = self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
            para.try_map_char_shape_range(start_offset, end_offset, |id| {
                ids.get(&id)
                    .copied()
                    .ok_or_else(|| HwpError::RenderError(format!("글자 모양 변환 ID {id} 누락")))
            })?;
        }
        // [#2755] 깊이 ≥ 2 중첩 셀도 텍스트 흐름에 영향 주는 변경 시 최내곽 셀 폭으로 재래핑한다
        // (apply_char_format_in_cell_native 의 char_shape_mods_affect_text_flow 게이팅과 동형 —
        // 밑줄/색 등 paint-only 변경은 여기서도 리플로우하지 않는다).
        if char_shape_mods_affect_text_flow(&mods) {
            let inner_cpi = path.last().map(|e| e.2).unwrap_or(0);
            self.reflow_cell_paragraph_by_path(sec_idx, parent_para_idx, path, inner_cpi);
            // [#7265] 리플로우가 줄 수·높이를 바꿨으면 후속 문단 사다리도 다시 세운다.
            // #6639 의 지연 기구를 그대로 쓴다 — 저장 RowBreak 원점을 보존하고
            // 배치 경계에서 조각마다 한 번만 돈다.
            // 머리말·꼬리말과 주석 글은 셀 원점 사다리를 쓰지 않는다.
            if !story {
                self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?
                    .cell_format_vpos_dirty = true;
                self.pending_cell_format_vpos = true;
            }
        }
        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, outer_ctrl);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, outer_ctrl);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// `getCellCharPropertiesAt` 의 cellPath 변형. 커맨드는 charShapeId 만 쓰므로
    /// shape 기준 속성(build_char_properties_json_by_id)으로 충분하다.
    pub fn get_cell_char_properties_at_by_path(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let char_shape_id = {
            let para = self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
            para.char_shape_id_at(char_offset).unwrap_or(0)
        };
        Ok(self.build_char_properties_json_by_id(char_shape_id as u16))
    }

    /// `setCharShapeIdInCell` 의 cellPath 변형 (중첩 표 지원, undo용).
    #[allow(clippy::too_many_arguments)]
    pub fn set_char_shape_id_in_cell_by_path(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_offset: usize,
        end_offset: usize,
        char_shape_id: u32,
    ) -> Result<String, HwpError> {
        // [#2755] 깊이 1 셀은 flat 형제가 셀 폭 리플로우를 담당한다.
        // `set_char_shape_id_in_cell_native`(:1268)는 (복원 대상 모양의 내용을 알 수 없으므로)
        // 무조건 reflow_cell_paragraph 를 호출한다. undo 복원 경로의 do/undo 대칭을 지킨다.
        let story = self.is_story_path(sec_idx, parent_para_idx, path);
        if path.len() == 1 && !story {
            let (control_idx, cell_idx, cell_para_idx) = path[0];
            return self.set_char_shape_id_in_cell_native(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
                start_offset,
                end_offset,
                char_shape_id,
            );
        }

        if char_shape_id as usize >= self.document.doc_info.char_shapes.len() {
            return Err(HwpError::RenderError(format!(
                "글자 모양 ID {} 범위 초과 (총 {}개)",
                char_shape_id,
                self.document.doc_info.char_shapes.len()
            )));
        }
        {
            let cell_para = self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
            cell_para.apply_char_shape_range(start_offset, end_offset, char_shape_id);
        }
        // [#2755] 깊이 ≥ 2 중첩 셀도 최내곽 셀 폭으로 재래핑한다(복원 대상 모양의 내용을 알 수
        // 없으므로 flat set_char_shape_id_in_cell_native 처럼 무조건).
        let inner_cpi = path.last().map(|e| e.2).unwrap_or(0);
        self.reflow_cell_paragraph_by_path(sec_idx, parent_para_idx, path, inner_cpi);
        // [#7265] 리플로우가 줄 수·높이를 바꿨으면 후속 문단 사다리도 다시 세운다.
        // #6639 의 지연 기구를 그대로 쓴다 — 저장 RowBreak 원점을 보존하고
        // 배치 경계에서 조각마다 한 번만 돈다.
        if !story {
            self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?
                .cell_format_vpos_dirty = true;
            self.pending_cell_format_vpos = true;
        }
        let outer_ctrl = path[0].0;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, outer_ctrl);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, outer_ctrl);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 글자 서식 ID 직접 복원 (네이티브) — 셀 내 문단.
    pub fn set_char_shape_id_in_cell_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        char_shape_id: u32,
    ) -> Result<String, HwpError> {
        if char_shape_id as usize >= self.document.doc_info.char_shapes.len() {
            return Err(HwpError::RenderError(format!(
                "글자 모양 ID {} 범위 초과 (총 {}개)",
                char_shape_id,
                self.document.doc_info.char_shapes.len()
            )));
        }

        {
            let cell_para = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            cell_para.apply_char_shape_range(start_offset, end_offset, char_shape_id);
        }

        self.reflow_cell_paragraph(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        );
        // [#7265] 리플로우가 줄 수·높이를 바꿨으면 후속 문단 사다리도 다시 세운다.
        // #6639 의 지연 기구를 그대로 쓴다 — 저장 RowBreak 원점을 보존하고
        // 배치 경계에서 조각마다 한 번만 돈다.
        if let Ok(cell_para) = self.get_cell_paragraph_mut(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        ) {
            cell_para.cell_format_vpos_dirty = true;
        }
        self.pending_cell_format_vpos = true;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, control_idx);
        self.event_log.push(DocumentEvent::CharFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
            start: start_offset,
            end: end_offset,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 문단 서식 적용 (네이티브) — 본문 문단
    pub fn apply_para_format_native(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        if sec_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)));
        }
        if para_idx >= self.document.sections[sec_idx].paragraphs.len() {
            if let Some(src) = self.virtual_endnote_para_source(sec_idx, para_idx) {
                return self.apply_para_format_in_footnote_native(
                    src.section_index,
                    src.para_index,
                    src.control_index,
                    src.note_para_index,
                    props_json,
                );
            }
            return Err(HwpError::RenderError(format!(
                "문단 {} 범위 초과",
                para_idx
            )));
        }

        let mut mods = parse_para_shape_mods(props_json);

        // 탭 설정 변경 처리: TabDef 생성 → tab_def_id 세팅
        if json_has_tab_keys(props_json) {
            let base_id = self.document.sections[sec_idx].paragraphs[para_idx].para_shape_id;
            let base_tab_def_id = self
                .document
                .doc_info
                .para_shapes
                .get(base_id as usize)
                .map(|ps| ps.tab_def_id)
                .unwrap_or(0);
            let new_td = build_tab_def_from_json(
                props_json,
                base_tab_def_id,
                &self.document.doc_info.tab_defs,
            );
            let new_tab_id = self.document.find_or_create_tab_def(new_td);
            mods.tab_def_id = Some(new_tab_id);
        }

        // 테두리/배경 변경 처리: BorderFill 생성 → border_fill_id 세팅
        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }
        if let Some(arr) = parse_json_i16_array(props_json, "borderSpacing", 4) {
            mods.border_spacing = Some([arr[0], arr[1], arr[2], arr[3]]);
        }

        let base_id = self.document.sections[sec_idx].paragraphs[para_idx].para_shape_id;
        // 같은 줄 간격을 다시 지정해도 문서에서 읽은 줄 분할을 보존한다.
        let base_shape = self.document.doc_info.para_shapes.get(base_id as usize);
        let missing_base_shape = base_shape.is_none();
        let spacing_unchanged =
            base_shape.is_some_and(|shape| omit_unchanged_line_spacing(&mut mods, shape));
        if spacing_unchanged && mods == Default::default() {
            // 원본 섹션과 줄 배치는 그대로 두고 호출 결과와 이벤트 계약을 유지한다.
            self.event_log.push(DocumentEvent::ParaFormatChanged {
                section: sec_idx,
                para: para_idx,
            });
            return Ok("{\"ok\":true}".to_string());
        }
        let new_id = self.document.find_or_create_para_shape(base_id, &mods);
        let new_shape = &self.document.doc_info.para_shapes[new_id as usize];
        let marker_changed = missing_base_shape
            || marker_shape_changed(
                &self.document.doc_info.para_shapes[base_id as usize],
                new_shape,
            );
        let (mut old_indent, new_indent) = self.para_shape_indents(base_id, new_id);
        if missing_base_shape {
            old_indent = 0;
        }
        let para = &mut self.document.sections[sec_idx].paragraphs[para_idx];
        para.para_shape_id = new_id;
        restamp_indentation(&mut para.line_segs, old_indent, new_indent);
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[sec_idx].paragraphs[para_idx],
        );
        // 이전 머리 배치는 새 줄을 생산하기 전에 무효화한다.
        // 재조판 후의 bit 21·줄 분할은 유효한 저장 결과로 남긴다.
        if marker_changed {
            self.document.sections[sec_idx].paragraphs[para_idx].invalidate_layout_inputs();
        }

        // 줄바꿈에 영향을 주는 변경 시 LineSeg 재계산 (compose는 LineSeg 값을 그대로
        // 사용하므로). 줄간격뿐 아니라 여백/들여쓰기/줄나눔 단위도 사용 가능 폭·토큰
        // 경계를 바꾼다 — [#4324] para_shape_mods_affect_text_flow(:16 부근) 참고.
        if para_shape_mods_affect_text_flow(&mods) {
            let styles = self.resolve_render_styles();
            let section = &self.document.sections[sec_idx];
            let page_def = &section.section_def.page_def;
            let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, self.dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);
            let para_style = styles.para_styles.get(new_id as usize);
            // 본문: 열 상자.
            reflow_line_segs(
                &mut self.document.sections[sec_idx].paragraphs[para_idx],
                ParagraphBox::body_for_style(col_width, para_style, self.dpi),
                &styles,
                self.dpi,
            );
            self.fit_cell_grid(sec_idx, para_idx, &styles);
        }

        // 문단 간격은 줄 나눔을 바꾸지 않지만 이 문단과 뒤 문단의 저장 세로 위치를 옮긴다.
        // 다시 계산하지 않으면 편집 전 세로 위치로 그려 간격이 보이지 않는다.
        if para_shape_mods_affect_text_flow(&mods)
            || mods.spacing_before.is_some()
            || mods.spacing_after.is_some()
        {
            let styles = self.resolve_render_styles();
            let hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos_after_shape_change(
                &mut self.document.sections[sec_idx].paragraphs,
                para_idx,
                stored_end_for_reset,
                base_id,
                &styles,
                self.dpi,
                hwp3_layout,
            );
        }

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_paragraph_flow_deferred_in_batch(sec_idx, para_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 문단 서식 ID 직접 복원 (네이티브) — 본문 문단.
    ///
    /// Undo/Redo에서는 `ParaProperties` JSON을 다시 적용하지 않고, 적용 전/후
    /// `para_shape_id`를 직접 복원한다. 조회 JSON은 UI용 px 단위가 섞여 있어
    /// raw 값을 기대하는 apply parser에 재투입하면 단위가 깨질 수 있다.
    pub fn set_para_shape_id_native(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        para_shape_id: u16,
    ) -> Result<String, HwpError> {
        if sec_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!("구역 {} 범위 초과", sec_idx)));
        }
        if para_idx >= self.document.sections[sec_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 {} 범위 초과",
                para_idx
            )));
        }
        if para_shape_id as usize >= self.document.doc_info.para_shapes.len() {
            return Err(HwpError::RenderError(format!(
                "문단 모양 ID {} 범위 초과 (총 {}개)",
                para_shape_id,
                self.document.doc_info.para_shapes.len()
            )));
        }

        let old_id = self.document.sections[sec_idx].paragraphs[para_idx].para_shape_id;
        let marker_changed = marker_shape_changed(
            &self.document.doc_info.para_shapes[old_id as usize],
            &self.document.doc_info.para_shapes[para_shape_id as usize],
        );
        let styles = self.resolve_render_styles();
        let available_box = {
            let section = &self.document.sections[sec_idx];
            let page_def = &section.section_def.page_def;
            let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, self.dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);
            let para_style = styles.para_styles.get(para_shape_id as usize);
            // 본문: 열 상자.
            ParagraphBox::body_for_style(col_width, para_style, self.dpi)
        };

        let stored_end_for_reset = {
            let old_id = self.document.sections[sec_idx].paragraphs[para_idx].para_shape_id;
            let (old_indent, new_indent) = self.para_shape_indents(old_id, para_shape_id);
            let para = &mut self.document.sections[sec_idx].paragraphs[para_idx];
            let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(para);
            para.para_shape_id = para_shape_id;
            restamp_indentation(&mut para.line_segs, old_indent, new_indent);
            if marker_changed {
                para.invalidate_layout_inputs();
            }
            reflow_line_segs(para, available_box, &styles, self.dpi);
            stored_end_for_reset
        };
        self.fit_cell_grid(sec_idx, para_idx, &styles);
        // 되돌린 문단 간격도 이 문단과 뒤 문단의 저장 세로 위치에 반영한다.
        let hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_after_shape_change(
            &mut self.document.sections[sec_idx].paragraphs,
            para_idx,
            stored_end_for_reset,
            old_id,
            &styles,
            self.dpi,
            hwp3_layout,
        );

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_paragraph_flow_deferred_in_batch(sec_idx, para_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 문단 서식 적용 (네이티브) — 셀 내 문단
    pub fn apply_para_format_in_cell_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        let mut mods = parse_para_shape_mods(props_json);

        // 탭 설정 변경 처리: TabDef 생성 → tab_def_id 세팅
        if json_has_tab_keys(props_json) {
            let para = self
                .get_cell_paragraph_ref(
                    sec_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?;
            let base_tab_def_id = self
                .document
                .doc_info
                .para_shapes
                .get(para.para_shape_id as usize)
                .map(|ps| ps.tab_def_id)
                .unwrap_or(0);
            let new_td = build_tab_def_from_json(
                props_json,
                base_tab_def_id,
                &self.document.doc_info.tab_defs,
            );
            let new_tab_id = self.document.find_or_create_tab_def(new_td);
            mods.tab_def_id = Some(new_tab_id);
        }

        // 테두리/배경 변경 처리: BorderFill 생성 → border_fill_id 세팅
        if json_has_border_keys(props_json) {
            let bf_id = self.create_border_fill_from_json(props_json);
            mods.border_fill_id = Some(bf_id);
        }
        if let Some(arr) = parse_json_i16_array(props_json, "borderSpacing", 4) {
            mods.border_spacing = Some([arr[0], arr[1], arr[2], arr[3]]);
        }

        let affects_vpos;
        let marker_changed;
        {
            let para = self
                .get_cell_paragraph_ref(
                    sec_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )
                .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?;
            let base_id = para.para_shape_id;
            let base_shape = self.document.doc_info.para_shapes.get(base_id as usize);
            let missing_base_shape = base_shape.is_none();
            let spacing_unchanged =
                base_shape.is_some_and(|shape| omit_unchanged_line_spacing(&mut mods, shape));
            if spacing_unchanged && mods == Default::default() {
                self.event_log.push(DocumentEvent::ParaFormatChanged {
                    section: sec_idx,
                    para: parent_para_idx,
                });
                return Ok("{\"ok\":true}".into());
            }
            let new_id = self.document.find_or_create_para_shape(base_id, &mods);
            let new_shape = &self.document.doc_info.para_shapes[new_id as usize];
            affects_vpos = missing_base_shape
                || cell_para_shape_affects_vpos(
                    &self.document.doc_info.para_shapes[base_id as usize],
                    new_shape,
                );
            marker_changed = missing_base_shape
                || marker_shape_changed(
                    &self.document.doc_info.para_shapes[base_id as usize],
                    new_shape,
                );
            let (mut old_indent, new_indent) = self.para_shape_indents(base_id, new_id);
            if missing_base_shape {
                old_indent = 0;
            }
            self.restamp_cell_format_origin(
                (
                    sec_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                ),
                base_id,
                new_id,
            )?;

            let cell_para = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            cell_para.para_shape_id = new_id;
            restamp_indentation(&mut cell_para.line_segs, old_indent, new_indent);
            cell_para.cell_format_vpos_dirty |= affects_vpos;
            if marker_changed {
                cell_para.invalidate_layout_inputs();
            }
        }

        // 줄바꿈에 영향을 주는 변경 시 셀 내 문단 LineSeg 재계산.
        //
        // [자체 발견] apply_char_format_in_cell_native 와 동일한 결함 — 페이지 본문 단 폭을
        // 셀 리플로우에 썼다. undo 형제 set_cell_para_shape_id_native(:1538)는 이미
        // reflow_cell_paragraph 를 쓴다. 그 헬퍼로 통일해 폭 계산과 dirty 마킹을 함께 맞춘다.
        //
        // [#4324] 게이트가 줄간격만 보고 여백/들여쓰기/줄나눔 단위를 놓쳤다 — 이 값들도
        // reflow_cell_paragraph 가 계산하는 사용 가능 폭·토큰 경계에 실제로 쓰인다.
        // para_shape_mods_affect_text_flow(:16 부근)로 판정을 통일한다.
        if para_shape_mods_affect_text_flow(&mods) {
            self.reflow_cell_paragraph(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
        }

        // [#6639] 배치 중에는 셀별로 모으고, 스타일 갱신 뒤 조각마다 한 번 재배치한다.
        self.pending_cell_format_vpos |= affects_vpos;

        // 표 dirty 마킹 — measure_section_incremental이 셀 높이를 재계산하도록
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);

        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, control_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 문단 서식 ID 직접 복원 (네이티브) — 셀 내 문단.
    pub fn set_cell_para_shape_id_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        para_shape_id: u16,
    ) -> Result<String, HwpError> {
        if para_shape_id as usize >= self.document.doc_info.para_shapes.len() {
            return Err(HwpError::RenderError(format!(
                "문단 모양 ID {} 범위 초과 (총 {}개)",
                para_shape_id,
                self.document.doc_info.para_shapes.len()
            )));
        }

        let old_id = self
            .get_cell_paragraph_ref(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?
            .para_shape_id;
        let affects_vpos = self
            .document
            .doc_info
            .para_shapes
            .get(old_id as usize)
            .is_none_or(|old| {
                cell_para_shape_affects_vpos(
                    old,
                    &self.document.doc_info.para_shapes[para_shape_id as usize],
                )
            });
        let marker_changed = marker_shape_changed(
            &self.document.doc_info.para_shapes[old_id as usize],
            &self.document.doc_info.para_shapes[para_shape_id as usize],
        );
        let (old_indent, new_indent) = self.para_shape_indents(old_id, para_shape_id);
        self.restamp_cell_format_origin(
            (
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            ),
            old_id,
            para_shape_id,
        )?;
        {
            let cell_para = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            cell_para.para_shape_id = para_shape_id;
            restamp_indentation(&mut cell_para.line_segs, old_indent, new_indent);
            cell_para.cell_format_vpos_dirty |= affects_vpos;
            if marker_changed {
                cell_para.invalidate_layout_inputs();
            }
        }

        self.reflow_cell_paragraph(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        );
        self.pending_cell_format_vpos |= affects_vpos;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_formatted_cell(sec_idx, parent_para_idx, control_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 문서 내 동일 style_id를 사용하는 기존 문단의 para_shape_id를 찾는다.
    fn find_reference_para_shape_for_style(&self, style_id: usize) -> Option<u16> {
        use crate::model::control::Control;

        for section in &self.document.sections {
            for para in &section.paragraphs {
                if para.style_id as usize == style_id {
                    return Some(para.para_shape_id);
                }
                for ctrl in &para.controls {
                    if let Control::Table(t) = ctrl {
                        for cell in &t.cells {
                            for cp in &cell.paragraphs {
                                if cp.style_id as usize == style_id {
                                    return Some(cp.para_shape_id);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// 문서의 ParaShape 풀에서 동일 numbering_id·head_type이면서 target level인 것을 찾는다.
    fn find_para_shape_with_nid_and_level(
        &self,
        nid: u16,
        head_type: crate::model::style::HeadType,
        level: u8,
    ) -> Option<u16> {
        for (i, ps) in self.document.doc_info.para_shapes.iter().enumerate() {
            if ps.numbering_id == nid && ps.head_type == head_type && ps.para_level == level {
                return Some(i as u16);
            }
        }
        None
    }

    /// 스타일 이름에서 개요 수준을 추출한다. "개요 N" → Some(N-1)
    fn parse_outline_level_from_style(&self, style_id: usize) -> Option<u8> {
        let style = self.document.doc_info.styles.get(style_id)?;
        let name = style.local_name.trim();
        let rest = name.strip_prefix("개요")?.trim();
        let level_num = rest.parse::<u8>().ok()?;
        if level_num >= 1 && level_num <= 10 {
            Some(level_num - 1)
        } else {
            None
        }
    }

    /// 스타일에 맞는 ParaShape ID를 결정한다.
    ///
    /// current_psid: 현재 문단의 ParaShape ID (번호 문맥 보존용)
    ///
    /// 번호가 있는 문단의 스타일을 변경할 때 numbering_id를 보존하여
    /// 후속 문단의 번호 연속성을 유지한다.
    fn resolve_style_para_shape_id(&mut self, style_id: usize, current_psid: u16) -> u16 {
        use crate::model::style::HeadType;

        let current_ps = self
            .document
            .doc_info
            .para_shapes
            .get(current_psid as usize)
            .cloned();
        let current_head = current_ps
            .as_ref()
            .map(|ps| ps.head_type)
            .unwrap_or(HeadType::None);
        let current_nid = current_ps.as_ref().map(|ps| ps.numbering_id).unwrap_or(0);

        // ── 현재 문단이 번호/개요를 가지고 있는 경우 ──
        // numbering_id와 head_type을 보존하고 para_level만 변경
        if current_head != HeadType::None {
            // 대상 스타일의 개요 수준 결정
            let target_level = self.parse_outline_level_from_style(style_id).or_else(|| {
                // 스타일 이름에서 못 찾으면 참조 문단에서 추출
                self.find_reference_para_shape_for_style(style_id)
                    .and_then(|psid| self.document.doc_info.para_shapes.get(psid as usize))
                    .filter(|ps| ps.head_type != HeadType::None)
                    .map(|ps| ps.para_level)
            });

            if let Some(level) = target_level {
                // 같은 numbering_id·head_type에서 target level인 ParaShape 검색
                if let Some(found) =
                    self.find_para_shape_with_nid_and_level(current_nid, current_head, level)
                {
                    return found;
                }

                // 없으면 현재 ParaShape 기반으로 level + 여백 변경하여 생성
                let current_level = current_ps.as_ref().map(|ps| ps.para_level).unwrap_or(0);
                let current_margin = current_ps.as_ref().map(|ps| ps.margin_left).unwrap_or(0);
                // 수준별 여백 증감: 수준 1단계당 2000 HWPUNIT
                let margin_delta = (level as i32 - current_level as i32) * 2000;
                let new_margin = (current_margin + margin_delta).max(0);
                let mods = crate::model::style::ParaShapeMods {
                    para_level: Some(level),
                    margin_left: Some(new_margin),
                    ..Default::default()
                };
                return self.document.find_or_create_para_shape(current_psid, &mods);
            }
        }

        // ── 현재 문단에 번호가 없는 경우 (바탕글 등) ──
        // 일반 스타일은 기존 문단의 실효 ParaShape가 아니라 스타일 정의값을 따른다.
        // 참조 문단을 우선하면 직접 서식이 섞인 문단 값이 스타일 적용값으로 번질 수 있다.
        let style = match self.document.doc_info.styles.get(style_id) {
            Some(s) => s.clone(),
            None => return 0,
        };
        let base_psid = style.para_shape_id;

        // 스타일 이름에서 "개요 N" 패턴 감지
        if let Some(level) = self.parse_outline_level_from_style(style_id) {
            // Outline 문단의 numbering_id는 0 (렌더링 시 구역의 outline_numbering_id로 해석)
            let mods = crate::model::style::ParaShapeMods {
                head_type: Some(HeadType::Outline),
                para_level: Some(level),
                numbering_id: Some(0),
                ..Default::default()
            };
            return self.document.find_or_create_para_shape(base_psid, &mods);
        }

        // 일반 스타일 → 기본 ParaShape 사용
        base_psid
    }

    /// 본문 문단의 LineSeg를 현재 CharShape/ParaShape 기준으로 다시 계산한다. `previous_shape`는 이 편집
    /// 전의 문단 모양이다.
    pub(crate) fn reflow_body_paragraph(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        previous_shape: u16,
    ) {
        let para_shape_id = match self
            .document
            .sections
            .get(sec_idx)
            .and_then(|s| s.paragraphs.get(para_idx))
        {
            Some(para) => para.para_shape_id,
            None => return,
        };
        let styles = self.resolve_render_styles();
        let paragraph_box =
            body_paragraph_box_for_para_shape(self, sec_idx, para_shape_id, &styles);
        let stored_end = paragraph_flow_end(&self.document.sections[sec_idx].paragraphs[para_idx]);
        if let Some(para) = self
            .document
            .sections
            .get_mut(sec_idx)
            .and_then(|s| s.paragraphs.get_mut(para_idx))
        {
            // A style change can alter the surrounding spacing of an equation
            // without changing its stored physical row. Retain that row's
            // publishable flag only if reflow independently reconstructs it.
            use crate::model::{control::Control, paragraph::LineSeg};
            let original_equation_row = (para.text.is_empty()
                && para.line_segs.len() == 1
                && !para.stored_text_partition_is_dirty()
                && para.controls.iter().any(
                    |control| matches!(control, Control::Equation(eq) if eq.common.treat_as_char),
                )
                && para.controls.iter().all(|control| {
                    matches!(control, Control::Equation(eq) if eq.common.treat_as_char)
                        || matches!(
                            control,
                            Control::SectionDef(_) | Control::ColumnDef(_) | Control::Bookmark(_)
                        )
                }))
            .then(|| para.line_segs[0].clone());
            reflow_line_segs(para, paragraph_box, &styles, self.dpi);
            if let (Some(original), [row]) = (original_equation_row, para.line_segs.as_mut_slice())
            {
                if original.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && row.tag & !LineSeg::TAG_IMPLEMENTATION_PROPERTY == original.tag
                    && row.text_start == original.text_start
                    && row.line_height == original.line_height
                    && row.text_height == original.text_height
                    && row.baseline_distance == original.baseline_distance
                    && row.column_start == original.column_start
                    && row.segment_width == original.segment_width
                {
                    row.tag = original.tag;
                }
            }
        }
        self.fit_cell_grid(sec_idx, para_idx, &styles);
        let hwp3 = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_after_shape_change(
            &mut self.document.sections[sec_idx].paragraphs,
            para_idx,
            stored_end,
            previous_shape,
            &styles,
            self.dpi,
            hwp3,
        );
    }

    /// 구역의 본문 문단 전부를 현재 용지/단 기준으로 다시 접는다 — 쪽 설정이 바뀌어 본문
    /// 폭 자체가 달라졌을 때 쓴다.
    ///
    /// 비우기만 하고 재계산을 조판에 맡기면 안 된다. 저장 분할이 없는 문단은 조판에서
    /// NO_LS 계급이 되는데, 그 계급은 쪽 나눔에서 문단 위 간격을 0 으로 세고(typeset.rs 의
    /// `para.line_segs.is_empty()` 분기) 렌더는 그대로 그린다 — 여백을 조금만 건드려도
    /// 쪽 나눔과 그리기가 문단마다 spacing_before 만큼 어긋난다.
    ///
    /// 문단 하나짜리 `reflow_body_paragraph` 를 문단 수만큼 부르면 `resolve_styles` 와
    /// `PageLayoutInfo` 계산이 그만큼 반복된다. 둘 다 한 번만 하고 문단별 여백만 뺀다.
    ///
    /// 본문 문단만 다룬다. 표 셀은 폭의 주인이 표라서 제외하고, 머리말·꼬리말은 폭이 본문과
    /// 같지만(`header_area`/`footer_area` 가 같은 `content_left..content_right`) 여기서 건드릴
    /// 필요가 없다 — 합성 경로가 저장 분할과 무관하게 영역 폭으로 다시 접는다. 실측: 저장
    /// 분할 1줄 그대로인 꼬리말이 본문을 절반으로 좁힌 뒤에도 렌더에서 386.7px 로 본문
    /// 오른쪽 끝(396.9px) 안에 들어온다 (samples/hwp3-sample19-hwp5.hwp).
    pub(crate) fn reflow_body_paragraphs_in_section(&mut self, sec_idx: usize) {
        let styles = self.resolve_render_styles();
        let dpi = self.dpi;
        let wrap_width = self.body_wrap_width(sec_idx);
        let Some(section) = self.document.sections.get_mut(sec_idx) else {
            return;
        };
        for para in section.paragraphs.iter_mut() {
            // 영역 폭에서 그 문단의 좌우 여백을 빼는 일은
            // `ParagraphBox::body_for_style` 하나가 소유한다 — 여기서 같은 뺄셈을
            // 다시 하면 본문 상자의 주인이 둘이 된다. 폭이 남지 않는 문단은
            // 1.0px 로 바닥을 대는 대신 `reflow_line_segs` 가 거절한다.
            let paragraph_box = ParagraphBox::body_for_style(
                wrap_width,
                styles.para_styles.get(para.para_shape_id as usize),
                dpi,
            );
            para.line_segs.clear();
            reflow_line_segs(para, paragraph_box, &styles, dpi);
        }
        for para_idx in 0..self.document.sections[sec_idx].paragraphs.len() {
            self.fit_cell_grid(sec_idx, para_idx, &styles);
        }
    }

    /// 이 구역의 본문 문단이 접히는 폭 (px) — 단이 나뉘어 있으면 첫 단 폭, 아니면 본문 상자 폭.
    ///
    /// "줄 나눔을 정하는 폭"의 정의는 하나여야 한다. 저장 분할을 버릴지 판단하는 곳(쪽 설정·단
    /// 설정 변경)과 실제로 다시 접는 곳이 각자 계산하면, 제본 여백·가로세로 뒤바꿈·여백 과대
    /// 폴백 같은 규칙이 한쪽에만 반영돼 "바뀐 줄 모르고 안 접거나, 안 바뀐 걸 접는" 어긋남이
    /// 생긴다.
    pub(crate) fn body_wrap_width(&self, sec_idx: usize) -> f64 {
        let Some(section) = self.document.sections.get(sec_idx) else {
            return 0.0;
        };
        let column_def = DocumentCore::find_initial_column_def(&section.paragraphs);
        let layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, self.dpi);
        layout
            .column_areas
            .first()
            .map(|a| a.width)
            .unwrap_or(layout.body_area.width)
    }

    /// 스타일 적용 (네이티브) — 본문 문단
    pub fn apply_style_native(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        style_id: usize,
    ) -> Result<String, HwpError> {
        let style = self
            .document
            .doc_info
            .styles
            .get(style_id)
            .cloned()
            .ok_or_else(|| HwpError::RenderError(format!("스타일 {} 범위 초과", style_id)))?;
        let new_char_shape_id = style.char_shape_id as u32;

        // 현재 문단의 기존 스타일/문단 모양을 먼저 읽어서 직접 서식 여부를 판단한다.
        let (current_style_id, current_psid) = self
            .document
            .sections
            .get(sec_idx)
            .and_then(|s| s.paragraphs.get(para_idx))
            .map(|p| (p.style_id, p.para_shape_id))
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 {}/{} 범위 초과", sec_idx, para_idx))
            })?;
        let old_style = self
            .document
            .doc_info
            .styles
            .get(current_style_id as usize)
            .cloned();

        if style.style_type == 1 {
            let text_len = {
                let para = self
                    .document
                    .sections
                    .get_mut(sec_idx)
                    .and_then(|s| s.paragraphs.get_mut(para_idx))
                    .ok_or_else(|| {
                        HwpError::RenderError(format!("문단 {}/{} 범위 초과", sec_idx, para_idx))
                    })?;
                para.apply_char_shape_to_entire_text(new_char_shape_id);
                para.text.chars().count()
            };

            self.reflow_body_paragraph(sec_idx, para_idx, current_psid);
            self.document.sections[sec_idx].raw_stream = None;
            self.rebuild_paragraph_flow_deferred_in_batch(sec_idx, para_idx);
            self.event_log.push(DocumentEvent::CharFormatChanged {
                section: sec_idx,
                para: para_idx,
                start: 0,
                end: text_len,
            });
            return Ok("{\"ok\":true}".to_string());
        }

        let new_para_shape_id = match old_style.as_ref() {
            Some(old) if current_psid != old.para_shape_id => current_psid,
            _ => self.resolve_style_para_shape_id(style_id, current_psid),
        };
        let (old_indent, new_indent) = self.para_shape_indents(current_psid, new_para_shape_id);

        let para = self
            .document
            .sections
            .get_mut(sec_idx)
            .and_then(|s| s.paragraphs.get_mut(para_idx))
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 {}/{} 범위 초과", sec_idx, para_idx))
            })?;

        para.style_id = style_id as u8;
        para.para_shape_id = new_para_shape_id;
        restamp_indentation(&mut para.line_segs, old_indent, new_indent);
        if let Some(old) = old_style {
            para.replace_style_char_shape_preserving_overrides(
                old.char_shape_id as u32,
                new_char_shape_id,
            );
        } else {
            para.set_single_char_shape(new_char_shape_id);
        }

        self.reflow_body_paragraph(sec_idx, para_idx, current_psid);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_paragraph_flow_deferred_in_batch(sec_idx, para_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 스타일 적용 (네이티브) — 셀 내 문단
    pub fn apply_cell_style_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        style_id: usize,
    ) -> Result<String, HwpError> {
        let style = self
            .document
            .doc_info
            .styles
            .get(style_id)
            .cloned()
            .ok_or_else(|| HwpError::RenderError(format!("스타일 {} 범위 초과", style_id)))?;
        let new_char_shape_id = style.char_shape_id as u32;

        // 현재 셀 문단의 기존 스타일/문단 모양을 먼저 읽어서 직접 서식 여부를 판단한다.
        let (current_style_id, current_psid) = self
            .get_cell_paragraph_ref(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )
            .map(|p| (p.style_id, p.para_shape_id))
            .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?;
        let old_style = self
            .document
            .doc_info
            .styles
            .get(current_style_id as usize)
            .cloned();

        if style.style_type == 1 {
            let text_len = {
                let cell_para = self.get_cell_paragraph_mut(
                    sec_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                )?;
                cell_para.apply_char_shape_to_entire_text(new_char_shape_id);
                cell_para.cell_format_vpos_dirty = true;
                cell_para.text.chars().count()
            };

            self.reflow_cell_paragraph(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
            self.pending_cell_format_vpos = true;
            self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);
            self.document.sections[sec_idx].raw_stream = None;
            self.rebuild_section_deferred_in_batch(sec_idx);
            self.event_log.push(DocumentEvent::CharFormatChanged {
                section: sec_idx,
                para: parent_para_idx,
                start: 0,
                end: text_len,
            });
            return Ok("{\"ok\":true}".to_string());
        }

        let new_para_shape_id = match old_style.as_ref() {
            Some(old) if current_psid != old.para_shape_id => current_psid,
            _ => self.resolve_style_para_shape_id(style_id, current_psid),
        };
        let (old_indent, new_indent) = self.para_shape_indents(current_psid, new_para_shape_id);
        self.restamp_cell_format_origin(
            (
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            ),
            current_psid,
            new_para_shape_id,
        )?;

        {
            let cell_para = self.get_cell_paragraph_mut(
                sec_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            )?;
            cell_para.style_id = style_id as u8;
            cell_para.para_shape_id = new_para_shape_id;
            cell_para.cell_format_vpos_dirty = true;
            restamp_indentation(&mut cell_para.line_segs, old_indent, new_indent);
            if let Some(old) = old_style {
                cell_para.replace_style_char_shape_preserving_overrides(
                    old.char_shape_id as u32,
                    new_char_shape_id,
                );
            } else {
                cell_para.set_single_char_shape(new_char_shape_id);
            }
        }

        self.reflow_cell_paragraph(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        );
        self.pending_cell_format_vpos = true;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, control_idx);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_section_deferred_in_batch(sec_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 셀 경로가 가리키는 문단의 스타일을 조회한다 (표 안의 표 칸).
    ///
    /// 반환: JSON `{"id":N,"name":"..."}` — 평면 `getCellStyleAt` 과 같은 모양. 한 단계
    /// 경로(머리말·꼬리말 제외)는 평면과 같은 칸 해석을 쓰고, 없는 문단은 오류로 알린다.
    pub fn get_cell_style_at_by_path_native(
        &self,
        sec_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<String, HwpError> {
        let paragraph = match *path {
            [(control, cell, cell_para)]
                if !self.is_story_control(sec_idx, parent_para_idx, control) =>
            {
                self.get_cell_paragraph_ref(sec_idx, parent_para_idx, control, cell, cell_para)
                    .ok_or_else(|| HwpError::RenderError("셀 문단을 찾을 수 없음".to_string()))?
            }
            _ => self.resolve_paragraph_by_path(sec_idx, parent_para_idx, path)?,
        };
        let style_id = paragraph.style_id as usize;
        let name = self
            .document
            .doc_info
            .styles
            .get(style_id)
            .map(|s| s.local_name.as_str())
            .unwrap_or("");
        Ok(format!(
            "{{\"id\":{},\"name\":\"{}\"}}",
            style_id,
            crate::document_core::helpers::json_escape(name)
        ))
    }

    /// 스타일 적용 (네이티브) — 셀 경로의 문단 (표 안의 표 칸).
    ///
    /// 평면 [`Self::apply_cell_style_native`] 와 같은 일을 셀 경로로 한다(직접 서식 보존,
    /// 셀 첫 문단 앞 간격 원점 보정, 줄 다시 나누기, 셀 서식 세로 위치 갱신). 한 단계
    /// 경로(머리말·꼬리말 제외)는 평면 호출과 같다. 머리말·꼬리말 문단은 셀 첫 문단의 저장
    /// 줄 원점을 쓰지 않으므로 그 문단만 다시 짠다(`set_cell_para_shape_id_by_path` 와 같음).
    pub fn apply_cell_style_by_path_native(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        style_id: usize,
    ) -> Result<String, HwpError> {
        if let [(control, cell, cell_para)] = *path {
            if !self.is_story_control(sec_idx, parent_para_idx, control) {
                return self.apply_cell_style_native(
                    sec_idx,
                    parent_para_idx,
                    control,
                    cell,
                    cell_para,
                    style_id,
                );
            }
        }
        let (Some(&(outer_control, _, _)), Some(&(_, _, inner_para))) = (path.first(), path.last())
        else {
            return Err(HwpError::RenderError("빈 셀 경로".into()));
        };
        let style = self
            .document
            .doc_info
            .styles
            .get(style_id)
            .cloned()
            .ok_or_else(|| HwpError::RenderError(format!("스타일 {} 범위 초과", style_id)))?;
        let new_char_shape_id = style.char_shape_id as u32;

        // 경로 검증을 바꾸기 전에 한다. 잘못된 대상은 문서를 바꾸지 않는다.
        let (current_style_id, current_psid) = self
            .resolve_paragraph_by_path(sec_idx, parent_para_idx, path)
            .map(|p| (p.style_id, p.para_shape_id))?;
        let old_style = self
            .document
            .doc_info
            .styles
            .get(current_style_id as usize)
            .cloned();
        let story = self.is_story_path(sec_idx, parent_para_idx, path);

        if style.style_type == 1 {
            let text_len = {
                let cell_para =
                    self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
                cell_para.apply_char_shape_to_entire_text(new_char_shape_id);
                cell_para.cell_format_vpos_dirty |= !story;
                cell_para.text.chars().count()
            };

            self.reflow_cell_paragraph_by_path(sec_idx, parent_para_idx, path, inner_para);
            self.pending_cell_format_vpos |= !story;
            self.mark_cell_control_dirty(sec_idx, parent_para_idx, outer_control);
            self.document.sections[sec_idx].raw_stream = None;
            self.rebuild_section_deferred_in_batch(sec_idx);
            self.event_log.push(DocumentEvent::CharFormatChanged {
                section: sec_idx,
                para: parent_para_idx,
                start: 0,
                end: text_len,
            });
            return Ok("{\"ok\":true}".to_string());
        }

        let new_para_shape_id = match old_style.as_ref() {
            Some(old) if current_psid != old.para_shape_id => current_psid,
            _ => self.resolve_style_para_shape_id(style_id, current_psid),
        };
        let (old_indent, new_indent) = self.para_shape_indents(current_psid, new_para_shape_id);
        if !story {
            self.restamp_cell_format_origin_by_path(
                sec_idx,
                parent_para_idx,
                path,
                current_psid,
                new_para_shape_id,
            )?;
        }

        {
            let cell_para = self.get_cell_paragraph_mut_by_path(sec_idx, parent_para_idx, path)?;
            cell_para.style_id = style_id as u8;
            cell_para.para_shape_id = new_para_shape_id;
            cell_para.cell_format_vpos_dirty |= !story;
            restamp_indentation(&mut cell_para.line_segs, old_indent, new_indent);
            if let Some(old) = old_style {
                cell_para.replace_style_char_shape_preserving_overrides(
                    old.char_shape_id as u32,
                    new_char_shape_id,
                );
            } else {
                cell_para.set_single_char_shape(new_char_shape_id);
            }
        }

        self.reflow_cell_paragraph_by_path(sec_idx, parent_para_idx, path, inner_para);
        self.pending_cell_format_vpos |= !story;
        self.mark_cell_control_dirty(sec_idx, parent_para_idx, outer_control);
        self.document.sections[sec_idx].raw_stream = None;
        self.rebuild_section_deferred_in_batch(sec_idx);
        self.event_log.push(DocumentEvent::ParaFormatChanged {
            section: sec_idx,
            para: parent_para_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 본문 문단에 글자 서식 적용 헬퍼
    pub(crate) fn apply_char_mods_to_paragraph(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        mods: &crate::model::style::CharShapeMods,
    ) -> Result<(), HwpError> {
        let base_ids = self.document.sections[sec_idx].paragraphs[para_idx]
            .char_shape_ids_in_range(start_offset, end_offset);
        let ids = self.document.modified_char_shape_ids(base_ids, mods);
        self.document.sections[sec_idx].paragraphs[para_idx].try_map_char_shape_range(
            start_offset,
            end_offset,
            |id| {
                ids.get(&id)
                    .copied()
                    .ok_or_else(|| HwpError::RenderError(format!("글자 모양 변환 ID {id} 누락")))
            },
        )
    }

    /// 감추기(PageHide) 컨트롤을 현재 문단에 삽입 또는 갱신한다.
    /// flags: { hideHeader, hideFooter, hideMasterPage, hideBorder, hideFill, hidePageNum }
    pub fn set_page_hide_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        hide_header: bool,
        hide_footer: bool,
        hide_master_page: bool,
        hide_border: bool,
        hide_fill: bool,
        hide_page_num: bool,
    ) -> Result<String, crate::error::HwpError> {
        use crate::model::control::{Control, PageHide};

        if section_idx >= self.document.sections.len() {
            return Err(crate::error::HwpError::RenderError(
                "구역 범위 초과".to_string(),
            ));
        }
        if para_idx >= self.document.sections[section_idx].paragraphs.len() {
            return Err(crate::error::HwpError::RenderError(
                "문단 범위 초과".to_string(),
            ));
        }

        let all_false = !hide_header
            && !hide_footer
            && !hide_master_page
            && !hide_border
            && !hide_fill
            && !hide_page_num;

        let para = &mut self.document.sections[section_idx].paragraphs[para_idx];

        // 기존 PageHide 컨트롤 찾기
        let existing_idx = para
            .controls
            .iter()
            .position(|c| matches!(c, Control::PageHide(_)));

        if all_false {
            // 모두 false → 기존 PageHide 제거
            if let Some(idx) = existing_idx {
                // 표식의 8유닛 자리와 뒤 누름틀의 컨트롤 번호를 함께 거둔다(#9944).
                para.remove_control(idx);
                Self::remap_active_field_root_control(
                    &mut self.active_field,
                    section_idx,
                    para_idx,
                    |index| match index.cmp(&idx) {
                        std::cmp::Ordering::Less => Some(index),
                        std::cmp::Ordering::Equal => None,
                        std::cmp::Ordering::Greater => Some(index - 1),
                    },
                );
            }
        } else {
            let ph = PageHide {
                hide_header,
                hide_footer,
                hide_master_page,
                hide_border,
                hide_fill,
                hide_page_num,
            };
            if let Some(idx) = existing_idx {
                // 기존 컨트롤 갱신
                para.controls[idx] = Control::PageHide(ph);
            } else {
                // 새 표식은 문단 맨 앞(글자 위치 0)에 둔다. 컨트롤 번호는 글자 위치 0의 컨트롤
                // (구역·단 정의 따위) 뒤이고, 8유닛 자리를 첫 글 앞에 잡는다. 쪽 단위 감추기
                // 경로(`set_page_hide_on_page_native`)와 같은 방식이다(#9944).
                let insert_idx = para
                    .control_edit_positions()
                    .iter()
                    .position(|&pos| pos > 0)
                    .unwrap_or(para.controls.len());
                para.align_ctrl_data_records();
                para.controls.insert(insert_idx, Control::PageHide(ph));
                para.ctrl_data_records.insert(insert_idx, None);
                para.shift_for_inline_control_insert(insert_idx, 0);
                para.char_count += 8;
                para.control_mask |= 1u32 << 0x0015;
                para.has_para_text = true;
                self.shift_active_field_for_control_insert(section_idx, para_idx, insert_idx);
            }
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok(crate::document_core::helpers::json_ok())
    }

    /// 현재 문단의 PageHide 상태를 조회한다.
    pub fn get_page_hide_native(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, crate::error::HwpError> {
        use crate::model::control::Control;

        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| crate::error::HwpError::RenderError("구역 범위 초과".to_string()))?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| crate::error::HwpError::RenderError("문단 범위 초과".to_string()))?;

        for ctrl in &para.controls {
            if let Control::PageHide(ph) = ctrl {
                return Ok(format!(
                    "{{\"ok\":true,\"exists\":true,\"hideHeader\":{},\"hideFooter\":{},\"hideMasterPage\":{},\"hideBorder\":{},\"hideFill\":{},\"hidePageNum\":{}}}",
                    ph.hide_header, ph.hide_footer, ph.hide_master_page,
                    ph.hide_border, ph.hide_fill, ph.hide_page_num
                ));
            }
        }
        Ok("{\"ok\":true,\"exists\":false}".to_string())
    }

    /// 문서 전체 쪽 번호의 쪽에 적용되는 감추기 조판 부호를 문서 순서로 돌려준다(마지막 것이 그 쪽을
    /// 정한다). 본문 문단 시작 쪽이 아니라 조판처럼 조판 부호가 놓인 줄의 쪽을 따르므로 앞 쪽에서
    /// 이어지는 문단 가운데와 표 셀 안의 것도 찾는다.
    pub fn get_page_hides_on_page_native(
        &self,
        page: u32,
    ) -> Result<String, crate::error::HwpError> {
        use crate::model::control::Control;
        let (section_idx, sources) = self.page_hide_sources_on_page(page)?;
        let mut items = Vec::with_capacity(sources.len());
        for source in &sources {
            let para = self.page_hide_source_paragraph(section_idx, source)?;
            let Some(Control::PageHide(ph)) = para.controls.get(source.control) else {
                continue;
            };
            let path: Vec<String> = source
                .path
                .iter()
                .map(|(ci, cell, cpi)| {
                    format!(
                        "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                        ci, cell, cpi
                    )
                })
                .collect();
            items.push(format!(
                "{{\"para\":{},\"cellPath\":[{}],\"controlIdx\":{},\"hideHeader\":{},\"hideFooter\":{},\"hideMasterPage\":{},\"hideBorder\":{},\"hideFill\":{},\"hidePageNum\":{}}}",
                source.para,
                path.join(","),
                source.control,
                ph.hide_header,
                ph.hide_footer,
                ph.hide_master_page,
                ph.hide_border,
                ph.hide_fill,
                ph.hide_page_num
            ));
        }
        Ok(format!(
            "{{\"ok\":true,\"section\":{},\"hides\":[{}]}}",
            section_idx,
            items.join(",")
        ))
    }

    /// 그 쪽에 적용되는 감추기를 문서 순서로 돌려준다.
    pub(crate) fn page_hides_on_page(
        &self,
        page: u32,
    ) -> Result<Vec<&crate::model::control::PageHide>, crate::error::HwpError> {
        use crate::model::control::Control;
        let (section_idx, sources) = self.page_hide_sources_on_page(page)?;
        let mut hides = Vec::with_capacity(sources.len());
        for source in &sources {
            if let Some(Control::PageHide(hide)) = self
                .page_hide_source_paragraph(section_idx, source)?
                .controls
                .get(source.control)
            {
                hides.push(hide);
            }
        }
        Ok(hides)
    }

    /// 감추기 표식을 새로 둘 그 쪽 첫 글 자리. 그 쪽이 앞 쪽에서 이어진 표뿐이면 `None`이다.
    pub(crate) fn page_text_start(
        &self,
        page: u32,
    ) -> Result<Option<(usize, usize, usize)>, crate::error::HwpError> {
        use crate::renderer::pagination::PageItem;
        let (content, _, _) = self.find_page(page)?;
        let section_idx = content.section_index;
        let paragraphs = &self.document.sections[section_idx].paragraphs;
        for item in content.column_contents.iter().flat_map(|col| &col.items) {
            // 미주는 구역 문단 뒤의 번호를 쓴다. 본문이 아니므로 건너뛴다.
            let Some(paragraph) = paragraphs.get(item.para_index()) else {
                continue;
            };
            let start_line = match item {
                PageItem::FullParagraph { .. }
                | PageItem::Table { .. }
                | PageItem::PartialTable {
                    is_continuation: false,
                    ..
                } => 0,
                PageItem::PartialParagraph { start_line, .. } => *start_line,
                _ => continue,
            };
            let offset = if start_line == 0 {
                0
            } else {
                let Some(line) = paragraph.line_segs.get(start_line) else {
                    continue;
                };
                paragraph
                    .char_offsets
                    .iter()
                    .position(|&offset| offset >= line.text_start)
                    .unwrap_or(paragraph.char_offsets.len())
            };
            return Ok(Some((section_idx, item.para_index(), offset)));
        }
        Ok(None)
    }

    /// 한/글 12.30 쪽 > 감추기처럼 쪽의 감추기를 정한다. 그 쪽의 감추기 조판 부호를 모두 지우고, 하나라도
    /// 켜면 캐럿 자리(본문 문단 또는 `cell_path` 의 셀 문단의 `char_offset`, 글자 기준)에 새로 넣는다.
    /// 한/글도 거듭 설정하면 앞 부호를 캐럿 자리로 옮겨 그 쪽에 하나만 남긴다.
    pub fn set_page_hide_on_page_native(
        &mut self,
        page: u32,
        para_idx: usize,
        cell_path: &[(usize, usize, usize)],
        char_offset: usize,
        ph: crate::model::control::PageHide,
    ) -> Result<String, crate::error::HwpError> {
        use crate::error::HwpError;
        use crate::model::control::Control;
        let (section_idx, mut sources) = self.page_hide_sources_on_page(page)?;
        if para_idx >= self.document.sections[section_idx].paragraphs.len() {
            return Err(HwpError::RenderError("문단 범위 초과".to_string()));
        }
        // Resolve the complete destination before removing any existing page marks.
        let target = if cell_path.is_empty() {
            &self.document.sections[section_idx].paragraphs[para_idx]
        } else {
            self.resolve_paragraph_by_path(section_idx, para_idx, cell_path)?
        };
        if char_offset > target.text.chars().count() {
            return Err(HwpError::RenderError("글자 위치 범위 초과".into()));
        }
        let mut cell_path = cell_path.to_vec();
        // 한 문단 안에서 뒤 조판 부호부터 지워야 앞 컨트롤 번호가 그대로 남는다.
        sources.sort_by_key(|source| {
            let mut key = vec![source.para];
            key.extend(
                source
                    .path
                    .iter()
                    .flat_map(|&(ci, cell, cpi)| [ci, cell, cpi]),
            );
            key.push(source.control);
            std::cmp::Reverse(key)
        });
        let mut reflow: Vec<(usize, Vec<(usize, usize, usize)>)> = Vec::new();
        for source in &sources {
            self.page_hide_source_paragraph_mut(section_idx, source)?
                .remove_control(source.control);
            // 본문 문단의 조판 부호를 빼면 활성 누름틀의 뿌리 컨트롤 번호도 당긴다.
            if source.path.is_empty() {
                Self::remap_active_field_root_control(
                    &mut self.active_field,
                    section_idx,
                    source.para,
                    |index| match index.cmp(&source.control) {
                        std::cmp::Ordering::Less => Some(index),
                        std::cmp::Ordering::Equal => None,
                        std::cmp::Ordering::Greater => Some(index - 1),
                    },
                );
            }
            // 캐럿 셀 경로가 지난 문단에서 앞 컨트롤이 빠지면 경로의 표 번호를 당긴다.
            if source.para == para_idx {
                for k in 0..cell_path.len() {
                    if source.path[..] == cell_path[..k] && source.control < cell_path[k].0 {
                        cell_path[k].0 -= 1;
                    }
                }
            }
            reflow.push((source.para, source.path.clone()));
        }
        let mut inserted = None;
        let any = ph.hide_header
            || ph.hide_footer
            || ph.hide_master_page
            || ph.hide_border
            || ph.hide_fill
            || ph.hide_page_num;
        if any {
            let paragraph = if cell_path.is_empty() {
                &mut self.document.sections[section_idx].paragraphs[para_idx]
            } else {
                self.get_cell_paragraph_mut_by_path(section_idx, para_idx, &cell_path)?
            };
            let insert_idx = paragraph
                .control_edit_positions()
                .iter()
                .position(|&pos| pos > char_offset)
                .unwrap_or(paragraph.controls.len());
            paragraph.align_ctrl_data_records();
            paragraph.controls.insert(insert_idx, Control::PageHide(ph));
            paragraph.ctrl_data_records.insert(insert_idx, None);
            paragraph.shift_for_inline_control_insert(insert_idx, char_offset);
            paragraph.char_count += 8;
            paragraph.control_mask |= 1u32 << 0x0015;
            paragraph.has_para_text = true;
            if cell_path.is_empty() {
                self.shift_active_field_for_control_insert(section_idx, para_idx, insert_idx);
            }
            inserted = Some(insert_idx);
            reflow.push((para_idx, cell_path.clone()));
        }
        reflow.sort();
        reflow.dedup();
        self.document.sections[section_idx].raw_stream = None;
        for (para, path) in reflow {
            match path.last() {
                None => self.reflow_paragraph(section_idx, para),
                Some(&(_, _, cell_para)) => {
                    self.reflow_cell_paragraph_by_path(section_idx, para, &path, cell_para)
                }
            }
        }
        if let Some(control) = inserted {
            let paragraph = if cell_path.is_empty() {
                &mut self.document.sections[section_idx].paragraphs[para_idx]
            } else {
                self.get_cell_paragraph_mut_by_path(section_idx, para_idx, &cell_path)?
            };
            // 폭 없는 조판 부호가 줄 끝에 붙으면 앞 줄(앞 쪽)에 매핑된다. 캐럿이 놓인 다음 줄 첫머리에 둔다.
            if let Some(&at) = paragraph.control_utf16_positions().get(control) {
                for seg in paragraph.line_segs.iter_mut().skip(1) {
                    if seg.text_start == at + 8 {
                        seg.text_start = at;
                    }
                }
            }
        }
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        Ok(crate::document_core::helpers::json_ok())
    }

    fn page_hide_sources_on_page(
        &self,
        page: u32,
    ) -> Result<(usize, Vec<crate::renderer::page_number::PageHideSource>), crate::error::HwpError>
    {
        let mut offset = 0usize;
        for (section_idx, pr) in self.pagination.iter().enumerate() {
            let local = (page as usize).wrapping_sub(offset);
            if local < pr.pages.len() {
                let mut sources = crate::renderer::page_number::page_hide_sources(
                    &pr.pages,
                    &self.document.sections[section_idx].paragraphs,
                );
                // 한/글 12.30은 표 셀 안 감추기를 표가 처음 놓인 쪽에 적용하지만(조판), 감추기 창은
                // 조판 부호가 실제로 놓인 쪽에서 읽고 고친다. 나뉜 표의 둘째 쪽 셀에 넣은 것은 그 쪽에서 보인다.
                // 중첩 표 안의 것은 그 중첩 표가 놓인 바깥 셀 자리로 찾는다(중첩 표는 쪽을 나누지 않는다).
                for source in &mut sources {
                    let Some(&(ci, cell, cpi)) = source.path.first() else {
                        continue;
                    };
                    if !matches!(
                        self.document.sections[section_idx].paragraphs[source.para]
                            .controls
                            .get(ci),
                        Some(crate::model::control::Control::Table(_))
                    ) {
                        continue;
                    }
                    let outer = crate::renderer::page_number::PageHideSource {
                        path: source.path[..1].to_vec(),
                        control: source.path.get(1).map_or(source.control, |step| step.0),
                        ..source.clone()
                    };
                    let para = self.page_hide_source_paragraph(section_idx, &outer)?;
                    let Some(&at) =
                        crate::document_core::helpers::find_control_text_positions(para)
                            .get(outer.control)
                    else {
                        continue;
                    };
                    if let Some(&placed) = self
                        .find_pages_for_cell_position(
                            section_idx,
                            source.para,
                            ci,
                            cell,
                            Some((cpi, at)),
                        )?
                        .first()
                    {
                        source.page = (placed as usize).wrapping_sub(offset);
                    }
                }
                sources.retain(|source| source.page == local);
                return Ok((section_idx, sources));
            }
            offset += pr.pages.len();
        }
        Err(crate::error::HwpError::PageOutOfRange(page))
    }

    fn page_hide_source_paragraph(
        &self,
        section_idx: usize,
        source: &crate::renderer::page_number::PageHideSource,
    ) -> Result<&crate::model::paragraph::Paragraph, crate::error::HwpError> {
        use crate::model::control::Control;
        let missing =
            || crate::error::HwpError::RenderError("감추기 자리를 찾을 수 없습니다".to_string());
        let mut para = self.document.sections[section_idx]
            .paragraphs
            .get(source.para)
            .ok_or_else(missing)?;
        for &(ci, cell, cpi) in &source.path {
            para = match para.controls.get(ci) {
                Some(Control::Table(table)) => table
                    .cells
                    .get(cell)
                    .and_then(|cell| cell.paragraphs.get(cpi)),
                Some(Control::Shape(shape)) => {
                    crate::document_core::helpers::get_textbox_at(shape, cell)
                        .and_then(|textbox| textbox.paragraphs.get(cpi))
                }
                _ => None,
            }
            .ok_or_else(missing)?;
        }
        Ok(para)
    }

    fn page_hide_source_paragraph_mut(
        &mut self,
        section_idx: usize,
        source: &crate::renderer::page_number::PageHideSource,
    ) -> Result<&mut crate::model::paragraph::Paragraph, crate::error::HwpError> {
        if source.path.is_empty() {
            return self.document.sections[section_idx]
                .paragraphs
                .get_mut(source.para)
                .ok_or_else(|| crate::error::HwpError::RenderError("문단 범위 초과".to_string()));
        }
        self.get_cell_paragraph_mut_by_path(section_idx, source.para, &source.path)
    }

    /// 구역의 쪽 번호 매기기(`pgnp`)를 읽는다 (#7635).
    ///
    /// 한/글 쪽 번호 매기기 창처럼 구역 본문 문단의 마지막 쪽 번호 위치를 돌려준다.
    /// 구역에 없으면 `exists:false`다. 앞 구역의 것을 잇는지는 부르는 쪽이 정한다.
    pub fn get_page_number_position_native(
        &self,
        section_idx: usize,
    ) -> Result<String, crate::error::HwpError> {
        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| crate::error::HwpError::RenderError("구역 범위 초과".to_string()))?;
        Ok(match last_page_number_position(&section.paragraphs) {
            Some(pnp) => format!(
                "{{\"ok\":true,\"exists\":true,\"position\":{},\"format\":{},\"dash\":{}}}",
                pnp.position,
                pnp.format,
                pnp.dash_char != '\0'
            ),
            None => "{\"ok\":true,\"exists\":false}".to_string(),
        })
    }

    /// 구역의 쪽 번호 매기기(`pgnp`)를 정한다 (#7635).
    ///
    /// 한/글 12.30 쪽 > 쪽 번호 매기기처럼 캐럿과 상관없이 구역 본문 문단의 쪽 번호 위치를
    /// 모두 지우고, 구역 첫 문단의 구역·단 정의 바로 뒤에 하나를 넣는다. 위치 0(쪽 번호 없음)도
    /// 컨트롤로 남겨 앞 구역의 쪽 번호를 잇지 않게 한다. 창에 없는 사용자 기호와 앞·뒤 장식
    /// 문자는 지운 위치의 값을 잇는다. 줄표는 `-`(HWPX `sideChar`)다.
    pub fn set_page_number_position_native(
        &mut self,
        section_idx: usize,
        position: u8,
        format: u8,
        dash: bool,
    ) -> Result<String, crate::error::HwpError> {
        use crate::document_core::inline_control::{active_shape, insert_slot, remove_slot, Slot};
        use crate::error::HwpError;
        use crate::model::control::{Control, PageNumberPos};
        use crate::model::paragraph::CharShapeRef;
        use crate::serializer::body_text::control_stream_slots;

        if position > 10 {
            return Err(HwpError::RenderError(
                "쪽 번호 위치는 0~10이어야 합니다".to_string(),
            ));
        }
        if format > 16 {
            return Err(HwpError::RenderError(
                "번호 모양은 0~16이어야 합니다".to_string(),
            ));
        }
        let paragraphs = &self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError("구역 범위 초과".to_string()))?
            .paragraphs;
        if paragraphs.is_empty() {
            return Err(HwpError::RenderError("구역에 문단이 없습니다".to_string()));
        }
        let kept = last_page_number_position(paragraphs).cloned();
        let pnp = PageNumberPos {
            format,
            position,
            dash_char: if dash { '-' } else { '\0' },
            ..kept.unwrap_or_default()
        };

        // 지울 자리와 넣을 자리를 복제본에서 먼저 확인한다. 실패하면 문서는 그대로다.
        let is_pnp = |control: &Control| matches!(control, Control::PageNumberPos(_));
        let mut removed = Vec::new();
        for (pi, para) in paragraphs.iter().enumerate() {
            if !para.controls.iter().any(is_pnp) {
                continue;
            }
            let mut copy = para.clone();
            while let Some(ci) = copy.controls.iter().rposition(is_pnp) {
                remove_slot(&mut copy, ci)?;
                removed.push((pi, ci));
            }
        }
        let mut first = paragraphs[0].clone();
        for &(_, ci) in removed.iter().filter(|(pi, _)| *pi == 0) {
            remove_slot(&mut first, ci)?;
        }
        let leading = first
            .controls
            .iter()
            .take_while(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
            .count();
        let raw = match leading {
            0 => 0,
            n => control_stream_slots(&first)[n - 1]
                .map(|(raw, _)| raw + 8)
                .ok_or_else(|| HwpError::RenderError("구역 정의 슬롯이 없습니다".to_string()))?,
        };
        let slot = |para: &crate::model::paragraph::Paragraph| Slot {
            control: Control::PageNumberPos(pnp.clone()),
            data: None,
            shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: active_shape(para, raw),
            }],
            tags: vec![],
        };
        let checked = slot(&first);
        insert_slot(&mut first, raw, leading, checked)?;

        // 복제본과 같은 차례로 살아 있는 문단을 고쳐 표 Box 식별자와 조판 캐시를 지킨다.
        let section = &mut self.document.sections[section_idx];
        section.raw_stream = None;
        for &(pi, ci) in &removed {
            remove_slot(&mut section.paragraphs[pi], ci).expect("복제본에서 확인한 슬롯");
        }
        let first = &mut section.paragraphs[0];
        let inserted = slot(first);
        insert_slot(first, raw, leading, inserted).expect("복제본에서 확인한 자리");
        for &(pi, ci) in &removed {
            Self::remap_active_field_root_control(
                &mut self.active_field,
                section_idx,
                pi,
                |index| match index.cmp(&ci) {
                    std::cmp::Ordering::Less => Some(index),
                    std::cmp::Ordering::Equal => None,
                    std::cmp::Ordering::Greater => Some(index - 1),
                },
            );
        }
        self.shift_active_field_for_control_insert(section_idx, 0, leading);
        let mut changed: Vec<usize> = removed.iter().map(|(pi, _)| *pi).collect();
        changed.push(0);
        changed.sort_unstable();
        changed.dedup();
        for pi in changed {
            self.reflow_paragraph(section_idx, pi);
        }
        self.recompose_section(section_idx);
        // 뒤 구역은 이 구역의 쪽 번호 위치를 잇거나, 이 구역 첫 문단의 머리말·꼬리말을
        // 컨트롤 차례로 가리킨다. 옮긴 컨트롤 때문에 차례가 바뀌므로 함께 다시 짠다.
        for next in section_idx + 1..self.document.sections.len() {
            self.mark_section_dirty(next);
        }
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        // 셀·캡션 캐럿처럼 컨트롤 차례로 가리키는 주소를 부르는 쪽이 옮길 수 있게 바꾼 차례를 돌려준다.
        let removed_json: Vec<String> = removed
            .iter()
            .map(|(pi, ci)| format!("[{pi},{ci}]"))
            .collect();
        Ok(format!(
            "{{\"ok\":true,\"controlIdx\":{leading},\"removed\":[{}]}}",
            removed_json.join(",")
        ))
    }
}

/// 구역 본문 문단의 마지막 쪽 번호 위치. 조판이 구역 선언으로 쓰는 것과 같은 차례다.
fn last_page_number_position(
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> Option<&crate::model::control::PageNumberPos> {
    paragraphs.iter().rev().find_map(|para| {
        para.controls
            .iter()
            .rev()
            .find_map(|control| match control {
                crate::model::control::Control::PageNumberPos(pnp) => Some(pnp),
                _ => None,
            })
    })
}

#[cfg(test)]
mod tests {
    use super::{
        body_paragraph_box_for_para_shape, char_shape_mods_affect_text_flow,
        para_shape_mods_affect_text_flow, DocumentCore,
    };
    use crate::model::control::Control;
    use crate::model::paragraph::{CharShapeRef, Paragraph};
    use crate::model::style::{CharShapeMods, ParaShapeMods};
    use crate::model::table::{Cell, Table};

    #[test]
    fn char_ratio_and_spacing_changes_require_text_reflow() {
        let mods = CharShapeMods {
            ratios: Some([99; 7]),
            ..Default::default()
        };
        assert!(char_shape_mods_affect_text_flow(&mods));

        let mods = CharShapeMods {
            spacings: Some([-1; 7]),
            ..Default::default()
        };
        assert!(char_shape_mods_affect_text_flow(&mods));
    }

    #[test]
    fn underline_changes_preserve_text_flow_classification() {
        let mods = CharShapeMods {
            underline: Some(true),
            ..Default::default()
        };
        assert!(!char_shape_mods_affect_text_flow(&mods));
    }

    /// [#4324] margin/indent/줄나눔 단위 변경도 사용 가능 폭·토큰 경계를 바꾸므로
    /// 줄간격과 마찬가지로 리플로우가 필요하다.
    #[test]
    fn para_margin_indent_and_break_unit_changes_require_text_reflow() {
        let mods = ParaShapeMods {
            margin_left: Some(8000),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            margin_right: Some(4000),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            indent: Some(2000),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            english_break_unit: Some(1),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            korean_break_unit: Some(1),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        // 문단 머리는 줄 앞을 차지하고(#7418) 첫 줄의 bit 21 을 정한다.
        let mods = ParaShapeMods {
            head_type: Some(crate::model::style::HeadType::Number),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));
        let mods = ParaShapeMods {
            numbering_id: Some(1),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));
        let mods = ParaShapeMods {
            para_level: Some(1),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));

        // 기존에 이미 게이트하던 줄간격도 계속 포함해야 한다 (회귀 방지).
        let mods = ParaShapeMods {
            line_spacing: Some(150),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));
        let mods = ParaShapeMods {
            line_spacing_type: Some(crate::model::style::LineSpacingType::Fixed),
            ..Default::default()
        };
        assert!(para_shape_mods_affect_text_flow(&mods));
    }

    /// [#4324] 정렬/문단테두리/문단간격/쪽나눔 휴리스틱 등은 `reflow_line_segs`가
    /// 읽지 않는 입력이다 — 리플로우를 요구하면 안 된다(전수 조사 결과, 판정 근거는
    /// `para_shape_mods_affect_text_flow` 문서 주석 참고).
    #[test]
    fn para_shape_changes_without_flow_impact_do_not_require_text_reflow() {
        let mods = ParaShapeMods {
            alignment: Some(crate::model::style::Alignment::Center),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            spacing_before: Some(1000),
            spacing_after: Some(1000),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            widow_orphan: Some(true),
            keep_with_next: Some(true),
            keep_lines: Some(true),
            page_break_before: Some(true),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            border_fill_id: Some(3),
            border_spacing: Some([100, 100, 100, 100]),
            border_connect: Some(true),
            border_ignore_margin: Some(true),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));

        // tab_def_id: 현재 resolve_single_para_style이 default_tab_width를 상수로 고정해
        // 두므로(별개 결함), 오늘 시점 코드 기준으로는 흐름에 영향이 없다.
        let mods = ParaShapeMods {
            tab_def_id: Some(2),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));

        let mods = ParaShapeMods {
            font_line_height: Some(true),
            single_line: Some(true),
            auto_space_kr_en: Some(true),
            auto_space_kr_num: Some(true),
            vertical_align: Some(1),
            ..Default::default()
        };
        assert!(!para_shape_mods_affect_text_flow(&mods));
    }

    #[test]
    fn apply_char_format_in_nested_cell_by_path_preserves_outer_cell() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        if core.document.doc_info.char_shapes.is_empty() {
            // 실제 문서는 기본 글자 모양을 보유한다. 새 서식이 0번을 재사용하지 않게 맞춘다.
            core.document.doc_info.char_shapes.push(Default::default());
        }

        let inner_para = Paragraph {
            text: "INNER".to_string(),
            char_count: 5,
            char_offsets: vec![0, 1, 2, 3, 4],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            ..Default::default()
        };
        let nested_table = Table {
            cells: vec![Cell {
                paragraphs: vec![inner_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut outer_para = Paragraph {
            text: "OUTER".to_string(),
            char_count: 5,
            char_offsets: vec![0, 1, 2, 3, 4],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            ..Default::default()
        };
        outer_para
            .controls
            .push(Control::Table(Box::new(nested_table)));
        let nested_ctrl_idx = outer_para.controls.len() - 1;
        let outer_table = Table {
            cells: vec![Cell {
                paragraphs: vec![outer_para],
                ..Default::default()
            }],
            ..Default::default()
        };
        core.document.sections[0].paragraphs[0]
            .controls
            .push(Control::Table(Box::new(outer_table)));
        let outer_ctrl_idx = core.document.sections[0].paragraphs[0].controls.len() - 1;
        let path = [(outer_ctrl_idx, 0, 0), (nested_ctrl_idx, 0, 0)];

        // 안쪽 셀에만 굵게 적용한다. 바깥 셀의 글자 모양 ID는 그대로여야 한다.
        core.apply_char_format_in_cell_by_path(0, 0, &path, 0, 5, r#"{"bold":true}"#)
            .unwrap();

        let inner_shape_id = {
            let Control::Table(outer) =
                &core.document.sections[0].paragraphs[0].controls[outer_ctrl_idx]
            else {
                panic!("expected outer table");
            };
            assert_eq!(
                outer.cells[0].paragraphs[0].char_shape_id_at(0),
                Some(0),
                "바깥 셀에는 서식이 적용되면 안 된다"
            );
            let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[nested_ctrl_idx]
            else {
                panic!("expected nested table");
            };
            let inner_shape_id = inner.cells[0].paragraphs[0].char_shape_id_at(0);
            assert_ne!(
                inner_shape_id,
                Some(0),
                "안쪽 셀에는 새 글자 서식이 적용돼야 한다"
            );
            inner_shape_id
        };

        // undo가 쓰는 ByPath 복원도 안쪽 셀만 기본 글자 모양으로 되돌려야 한다.
        core.set_char_shape_id_in_cell_by_path(0, 0, &path, 0, 5, 0)
            .unwrap();

        let Control::Table(outer) =
            &core.document.sections[0].paragraphs[0].controls[outer_ctrl_idx]
        else {
            panic!("expected outer table");
        };
        assert_eq!(outer.cells[0].paragraphs[0].char_shape_id_at(0), Some(0));
        let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[nested_ctrl_idx] else {
            panic!("expected nested table");
        };
        assert_eq!(inner.cells[0].paragraphs[0].char_shape_id_at(0), Some(0));
        assert_ne!(
            inner_shape_id,
            Some(0),
            "복원 전에는 안쪽 셀만 새 ID여야 한다"
        );
    }
}

#[cfg(test)]
mod cell_reflow_width_tests {
    //! 셀 서식 적용의 리플로우 폭 회귀 테스트.
    //!
    //! apply_char_format_in_cell_native / apply_para_format_in_cell_native 는 예전에
    //! 페이지 본문 단(column) 폭으로 셀 문단을 리플로우했다 — 셀 폭은 보통 그보다 훨씬
    //! 좁아 텍스트가 한 줄로 뭉쳐졌다 셀 경계를 넘어 그려졌다. 같은 파일의 undo 형제
    //! set_char_shape_id_in_cell_native/set_cell_para_shape_id_native 는 이미
    //! reflow_cell_paragraph(셀/글상자 폭 기준)를 썼다 — do/undo 사이의 눈에 보이는 비대칭.
    //!
    //! 페이지 본문 폭(수만 HWPUNIT)과 셀 폭(200 HWPUNIT)을 극단적으로 벌려, 어떤 폰트
    //! 폭 추정치를 쓰든 "페이지 폭 사용" 과 "셀 폭 사용" 이 줄 수로 갈리게 한다.

    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::document::{Document, Section, SectionDef};
    use crate::model::page::PageDef;
    use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
    use crate::model::table::{Cell, Table};

    fn core_with_narrow_cell(text: &str) -> DocumentCore {
        // 셀 폭 200 HWPUNIT — 페이지 본문 폭(수만 HWPUNIT)의 1% 미만.
        core_with_cell(text, 200)
    }

    /// [#4324] `core_with_narrow_cell`의 셀 폭 파라미터화 버전. 200 HWPUNIT (약 2.7px)
    /// 는 어떤 텍스트든 이미 1글자/줄로 포화돼 있어 margin/indent를 더 좁혀도 줄 수가
    /// 늘어나는 걸 관찰할 여지가 없다 — margin 변화 전후 비교 테스트는 더 넓은 폭이
    /// 필요해 파라미터화한다.
    fn core_with_cell(text: &str, cell_width: u32) -> DocumentCore {
        // 참조하는 글자·문단 모양 0은 실제 정의를 가져야 한다. 빈 DocInfo에서는
        // 새 모양도 ID 0을 받아 이전 들여쓰기와 새 들여쓰기가 같은 값으로 보인다.
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native()
            .expect("기본 서식표를 가진 문서가 생성되어야 함");
        let mut doc = Document {
            doc_info: core.document.doc_info.clone(),
            ..Default::default()
        };

        let mut cell_para = Paragraph {
            text: text.to_string(),
            char_offsets: (0..text.chars().count() as u32).collect(),
            char_count: text.chars().count() as u32,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };
        cell_para.has_para_text = true;

        let mut table = Table::default();
        table.row_count = 1;
        table.col_count = 1;
        table.cells = vec![Cell {
            row: 0,
            col: 0,
            col_span: 1,
            row_span: 1,
            width: cell_width,
            paragraphs: vec![cell_para],
            ..Default::default()
        }];

        let mut para = Paragraph::default();
        para.controls.push(Control::Table(Box::new(table)));

        let mut section = Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    margin_left: 8504,
                    margin_right: 8504,
                    margin_top: 5668,
                    margin_bottom: 4252,
                    margin_header: 4252,
                    margin_footer: 4252,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        };
        section.paragraphs.push(para);
        doc.sections.push(section);

        core.set_document(doc);
        core
    }

    #[test]
    fn char_format_reflow_uses_cell_width_not_page_column_width() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell(&text);

        core.apply_char_format_in_cell_native(0, 0, 0, 0, 0, 0, 40, r#"{"fontSize":2000}"#)
            .expect("서식 적용이 성공해야 함");

        let table = match &core.document.sections[0].paragraphs[0].controls[0] {
            Control::Table(t) => t,
            _ => panic!("표 컨트롤이어야 함"),
        };
        let line_count = table.cells[0].paragraphs[0].line_segs.len();
        assert!(
            line_count > 1,
            "셀 폭(200 HWPUNIT)으로 리플로우했다면 40자가 여러 줄로 나뉘어야 함              (실제 {line_count}줄 — 페이지 본문 폭을 쓰면 1줄로 뭉친다)"
        );
    }

    /// [#2755] `applyCharFormatInCellByPath` 도 깊이 1 셀에서 셀 폭 리플로우를 해야 한다.
    ///
    /// Studio 의 `ApplyCharFormatCommand` 는 `isCell`(= 모든 셀) 조건으로 이 경로를 쓰므로
    /// 깊이 1 셀 서식이 전부 여기로 들어온다. 리플로우가 없으면 글자 폭만 넓어지고 줄
    /// 경계는 그대로라 텍스트가 셀 오른쪽 경계를 넘어 그려진다.
    #[test]
    fn char_format_by_path_reflow_uses_cell_width_not_page_column_width() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell(&text);

        core.apply_char_format_in_cell_by_path(0, 0, &[(0, 0, 0)], 0, 40, r#"{"fontSize":2000}"#)
            .expect("서식 적용이 성공해야 함");

        let table = match &core.document.sections[0].paragraphs[0].controls[0] {
            Control::Table(t) => t,
            _ => panic!("표 컨트롤이어야 함"),
        };
        let line_count = table.cells[0].paragraphs[0].line_segs.len();
        assert!(
            line_count > 1,
            "셀 폭(200 HWPUNIT)으로 리플로우했다면 40자가 여러 줄로 나뉘어야 함 \
             (실제 {line_count}줄 — 리플로우가 없으면 저장된 1줄 경계가 그대로 남는다)"
        );
    }

    /// [#2755] undo 가 쓰는 `setCharShapeIdInCellByPath` 도 같은 계약을 지켜야 한다.
    ///
    /// flat 형제 `set_char_shape_id_in_cell_native` 는 (모양 변화 내용을 알 수 없으므로)
    /// 무조건 `reflow_cell_paragraph` 를 호출한다.
    #[test]
    fn set_char_shape_id_by_path_reflow_uses_cell_width_not_page_column_width() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell(&text);
        if core.document.doc_info.char_shapes.is_empty() {
            core.document.doc_info.char_shapes.push(Default::default());
        }

        core.set_char_shape_id_in_cell_by_path(0, 0, &[(0, 0, 0)], 0, 40, 0)
            .expect("글자 모양 복원이 성공해야 함");

        let table = match &core.document.sections[0].paragraphs[0].controls[0] {
            Control::Table(t) => t,
            _ => panic!("표 컨트롤이어야 함"),
        };
        let line_count = table.cells[0].paragraphs[0].line_segs.len();
        assert!(
            line_count > 1,
            "셀 폭(200 HWPUNIT)으로 리플로우했다면 40자가 여러 줄로 나뉘어야 함 \
             (실제 {line_count}줄)"
        );
    }

    #[test]
    fn para_format_reflow_uses_cell_width_not_page_column_width() {
        let text = "A".repeat(40);
        let mut core = core_with_narrow_cell(&text);

        core.apply_para_format_in_cell_native(0, 0, 0, 0, 0, r#"{"lineSpacing":150}"#)
            .expect("서식 적용이 성공해야 함");

        let table = match &core.document.sections[0].paragraphs[0].controls[0] {
            Control::Table(t) => t,
            _ => panic!("표 컨트롤이어야 함"),
        };
        let line_count = table.cells[0].paragraphs[0].line_segs.len();
        assert!(
            line_count > 1,
            "셀 폭(200 HWPUNIT)으로 리플로우했다면 40자가 여러 줄로 나뉘어야 함              (실제 {line_count}줄 — 페이지 본문 폭을 쓰면 1줄로 뭉친다)"
        );
    }

    /// [#4324] 재현 테스트 — 여백(marginLeft) 변경 전후 줄바꿈 결과 비교.
    ///
    /// 이슈 실측 프로브와 동일한 축척을 쓴다: 셀 폭 20000 HWPUNIT(≈266.7px, 이슈의
    /// "266.1px" 실측과 정합), `marginLeft: 8000`(≈53.3px 축소, 이슈의 "212.8px" 실측과
    /// 정합). 고정폭 게이트(line_spacing만 보던 옛 조건)에서는 marginLeft 변경이
    /// `reflow_cell_paragraph`를 호출하지 않아 LineSeg 경계가 그대로 남는다 — 줄
    /// 상자만 좁아지고 글자 수는 그대로인 원본 결함을 그대로 재현한다.
    ///
    /// 먼저 `reflow_cell_paragraph`를 직접 호출해 "여백 0" 기준선을 실제로 셀 폭으로
    /// 계산한 뒤, `marginLeft` 적용 전/후의 줄 수를 비교한다.
    #[test]
    fn para_format_margin_left_change_triggers_cell_reflow_and_rewraps() {
        let text = "A".repeat(200);
        let mut core = core_with_cell(&text, 20000);

        // 기준선: 여백 0 상태에서 실제 셀 폭(20000 HWPUNIT)으로 먼저 리플로우한다.
        core.reflow_cell_paragraph(0, 0, 0, 0, 0);
        let before_lines = {
            let table = match &core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => t,
                _ => panic!("표 컨트롤이어야 함"),
            };
            table.cells[0].paragraphs[0].line_segs.len()
        };

        // 이슈 실측과 동일한 marginLeft(8000)를 적용한다 — 사용 가능 폭이 ≈53.3px 줄어든다.
        core.apply_para_format_in_cell_native(0, 0, 0, 0, 0, r#"{"marginLeft":8000}"#)
            .expect("서식 적용이 성공해야 함");
        let after_lines = {
            let table = match &core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => t,
                _ => panic!("표 컨트롤이어야 함"),
            };
            table.cells[0].paragraphs[0].line_segs.len()
        };

        assert!(
            after_lines > before_lines,
            "marginLeft 적용으로 사용 가능 폭이 줄었으면 줄 수가 늘어야 함 \
             (before={before_lines}줄, after={after_lines}줄 — 게이트가 marginLeft를 놓치면 \
             after==before로 남는다)"
        );
    }

    /// [#4324] 재현 테스트 — `indent`(들여쓰기) 변경도 marginLeft와 동일하게
    /// `fill_lines`의 유효 폭을 줄이므로 리플로우를 유발해야 한다.
    #[test]
    fn para_format_indent_change_triggers_cell_reflow_and_rewraps() {
        let text = "A".repeat(200);
        let mut core = core_with_cell(&text, 20000);

        core.reflow_cell_paragraph(0, 0, 0, 0, 0);
        let before_starts: Vec<u32> = {
            let table = match &core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => t,
                _ => panic!("표 컨트롤이어야 함"),
            };
            table.cells[0].paragraphs[0]
                .line_segs
                .iter()
                .map(|line| line.text_start)
                .collect()
        };

        // 들여쓰기는 첫 줄의 수용량을 줄인다. 뒤 줄의 남은 공간에 흡수되면 전체
        // 줄 수는 같을 수 있으므로 총 줄 수 대신 실제 첫 줄의 내용 경계를 검사한다.
        core.apply_para_format_in_cell_native(0, 0, 0, 0, 0, r#"{"indent":19000}"#)
            .expect("서식 적용이 성공해야 함");
        let after_starts: Vec<u32> = {
            let table = match &core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => t,
                _ => panic!("표 컨트롤이어야 함"),
            };
            assert_eq!(table.cells[0].paragraphs[0].text, text, "내용 보존");
            table.cells[0].paragraphs[0]
                .line_segs
                .iter()
                .map(|line| line.text_start)
                .collect()
        };

        assert!(
            after_starts.len() > 1 && before_starts.len() > 1 && after_starts[1] < before_starts[1],
            "들여쓰기 적용 뒤 첫 줄에 들어가는 내용이 줄어야 함 \
             (before={before_starts:?}, after={after_starts:?})"
        );
    }

    /// [#2755] 깊이 2 중첩 표: 바깥 표(1셀, 폭 5000) 문단 안에 안쪽 표(1셀, 폭 200 + 권위
    /// line_segs)를 둔다. path = [(outer,0,0),(inner,0,0)] 를 함께 돌려준다.
    fn core_with_nested_narrow_cell(text: &str) -> (DocumentCore, Vec<(usize, usize, usize)>) {
        let mut inner_para = Paragraph {
            text: text.to_string(),
            char_offsets: (0..text.chars().count() as u32).collect(),
            char_count: text.chars().count() as u32,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };
        inner_para.has_para_text = true;

        let inner_table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                width: 200,
                paragraphs: vec![inner_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut outer_cell_para = Paragraph::default();
        outer_cell_para
            .controls
            .push(Control::Table(Box::new(inner_table)));
        let inner_ctrl_idx = outer_cell_para.controls.len() - 1;

        let outer_table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                width: 5000,
                paragraphs: vec![outer_cell_para],
                ..Default::default()
            }],
            ..Default::default()
        };

        let mut body_para = Paragraph::default();
        body_para
            .controls
            .push(Control::Table(Box::new(outer_table)));
        let outer_ctrl_idx = body_para.controls.len() - 1;

        let mut section = Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    margin_left: 8504,
                    margin_right: 8504,
                    margin_top: 5668,
                    margin_bottom: 4252,
                    margin_header: 4252,
                    margin_footer: 4252,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        };
        section.paragraphs.push(body_para);
        let mut core = DocumentCore::new_empty();
        // flat helper와 같은 정상 서식표를 쓴다. 파생 기본 글자 모양의
        // base_size=0으로 폭 없는 글자를 만들면 중첩 셀 재래핑을 검증할 수 없다.
        core.create_blank_document_native()
            .expect("기본 서식표를 가진 문서가 생성되어야 함");
        let doc = Document {
            doc_info: core.document.doc_info.clone(),
            sections: vec![section],
            ..Default::default()
        };
        core.set_document(doc);
        let path = vec![(outer_ctrl_idx, 0, 0), (inner_ctrl_idx, 0, 0)];
        (core, path)
    }

    fn inner_cell_line_count(core: &DocumentCore, path: &[(usize, usize, usize)]) -> usize {
        let Control::Table(outer) = &core.document.sections[0].paragraphs[0].controls[path[0].0]
        else {
            panic!("바깥 표여야 함");
        };
        let Control::Table(inner) = &outer.cells[0].paragraphs[0].controls[path[1].0] else {
            panic!("안쪽 표여야 함");
        };
        inner.cells[0].paragraphs[0].line_segs.len()
    }

    /// [#2755] 깊이 2 — `applyCharFormatInCellByPath` 가 최내곽 셀 폭으로 재래핑한다.
    #[test]
    fn char_format_by_path_reflow_reaches_nested_inner_cell() {
        let (mut core, path) = core_with_nested_narrow_cell(&"A".repeat(40));

        core.apply_char_format_in_cell_by_path(0, 0, &path, 0, 40, r#"{"fontSize":2000}"#)
            .expect("서식 적용이 성공해야 함");

        let line_count = inner_cell_line_count(&core, &path);
        assert!(
            line_count > 1,
            "깊이 2 안쪽 셀 폭(200)으로 재래핑되면 40자가 여러 줄이어야 함 (실제 {line_count}줄)"
        );
    }

    /// [#2755] 깊이 2 — `setCharShapeIdInCellByPath` 도 최내곽 셀 폭으로 재래핑한다.
    #[test]
    fn set_char_shape_id_by_path_reflow_reaches_nested_inner_cell() {
        let (mut core, path) = core_with_nested_narrow_cell(&"A".repeat(40));
        if core.document.doc_info.char_shapes.is_empty() {
            core.document.doc_info.char_shapes.push(Default::default());
        }

        core.set_char_shape_id_in_cell_by_path(0, 0, &path, 0, 40, 0)
            .expect("글자 모양 복원이 성공해야 함");

        let line_count = inner_cell_line_count(&core, &path);
        assert!(
            line_count > 1,
            "깊이 2 안쪽 셀 폭(200)으로 재래핑되면 40자가 여러 줄이어야 함 (실제 {line_count}줄)"
        );
    }
}
