//! 렌더링/페이지 정보/구성/페이지네이션/페이지 트리 관련 native 메서드

#[path = "rendering_metafile_fonts.rs"]
mod metafile_fonts;
#[path = "rendering_metafile_resources.rs"]
mod metafile_resources;

use super::super::helpers::color_ref_to_css;
use crate::document_core::{
    header_footer_apply_from_u8, DeferredPaginationJobState, DeferredPaginationStepResult,
    DeferredPaginationTargetStatus, DocumentCore, PendingPaginationJob, PrintSolidFillPrefix,
};
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::document::{Document, Section};
use crate::model::header_footer::HeaderFooterApply;
use crate::model::page::{ColumnDef, PageAreas};
use crate::model::paragraph::{ColumnBreakType, Paragraph};
use crate::model::style::Alignment;
use crate::paint::input_cost::{descendants_bytes, layer_bytes, page_bytes};
use crate::paint::{
    resolve_embedded_font_face_index, EmbeddedFontFace, LayerBuilder, LayerOutputOptions,
    PageLayerTree, RenderProfile,
};
use crate::renderer::canvas::CanvasRenderer;
use crate::renderer::composer::{
    compose_paragraph, compose_paragraph_with_horizontal_shaping,
    compose_section_with_horizontal_shaping, ComposedParagraph,
};
use crate::renderer::height_measurer::{HeightMeasurer, MeasuredSection, MeasuredTable};
use crate::renderer::html::HtmlRenderer;
use crate::renderer::kerning::{
    ExactFontRegistryRegistration, ExactFontSlot, MAX_KERNING_REGISTRY_SLOTS,
};
use crate::renderer::layer_renderer::LayerRenderer;
use crate::renderer::layout::{estimate_text_width_exact, CellContext};
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::pagination::{
    HeaderFooterRef, MasterPageRef, PageContent, PaginationResult, Paginator,
};
use crate::renderer::render_tree::{
    BoundingBox, FieldMarkerType, PageRenderTree, RenderNode, RenderNodeType, TextRunNode,
};
use crate::renderer::svg::SvgRenderer;
use crate::renderer::svg_layer::SvgLayerRenderer;
use crate::renderer::typeset::TypesetEngine;
use crate::renderer::TextStyle;
use std::fmt::Write as _;
use std::sync::Arc;

const MAX_EMBEDDED_FONT_BYTES: usize = 32 * 1024 * 1024;
const MAX_EMBEDDED_FONT_BYTES_PER_PAGE: usize = 64 * 1024 * 1024;
const FOCUSED_PAGE_REPAINT_PAD: f64 = 3.0;
const LAYER_PROFILE_MASK: u16 = 0b11 << 5;
// JSON 옵션의 비트 7·8 다음이다. Direct PDF의 그림 전송만 다른 Print 변형을 구분한다.
const LAYER_PDF_PICTURES: u16 = 1 << 9;

fn layer_profile_bits(profile: RenderProfile) -> u16 {
    let bits = match profile {
        RenderProfile::FastPreview => 0,
        RenderProfile::Screen => 1,
        RenderProfile::Print => 2,
        RenderProfile::HighQuality => 3,
    };
    bits << 5
}

#[derive(Debug)]
pub(crate) struct FocusedPageTreePatch {
    pub(crate) page_index: u32,
    pub(crate) dirty_rect: BoundingBox,
    /// 이 패치에서 실제로 삽입한 첫 글자의 평면 셀 조회 결과.
    pub(crate) start_rect_json: Option<String>,
}

fn focused_partial_repaint_alignment_is_safe(
    alignment: Alignment,
    is_last_line: bool,
    has_line_break: bool,
) -> bool {
    alignment == Alignment::Left
        || (alignment == Alignment::Justify && is_last_line && !has_line_break)
}

/// 고정 dirty rect 밖으로 잉크/장식이 나가거나 cached run spacing을 재계산해야 하는
/// 스타일은 부분 repaint에서 제외한다. 이 경로는 plain horizontal text 전용이다.
fn focused_partial_repaint_style_is_safe(style: &TextStyle) -> bool {
    style.right_tab_block_width_override.is_none()
        && style.tab_leaders.is_empty()
        && style.inline_tabs.is_empty()
        && style.extra_word_spacing.abs() <= 0.001
        && style.extra_char_spacing.abs() <= 0.001
        && style.extra_dash_advance.abs() <= 0.001
        && style.letter_spacing >= -0.01
        && style.outline_type == 0
        && style.shadow_type == 0
        && !style.emboss
        && !style.engrave
        && !style.superscript
        && !style.subscript
        && style.emphasis_dot == 0
        && matches!(style.underline, crate::model::style::UnderlineType::None)
        && !style.strikethrough
}

/// [#3137 Stage 4] stable tail edit가 재사용할 수 있는 캐시된 마지막 TextLine 정보.
///
/// 페이지/셀 원점과 줄 bbox는 Stage 3의 same-line signature가 보존한다. 여기서는
/// 기존 line의 plain TextRun 자식만 교체하고 표/페이지 구조는 그대로 둔다.
#[derive(Clone)]
struct CachedFocusedTailLine {
    page_index: usize,
    cell_bbox: Option<BoundingBox>,
    line_node_id: u32,
    line_bbox: BoundingBox,
    run_x: f64,
    run_y: f64,
    run_height: f64,
    baseline: f64,
    column_x: f64,
    layout_style: TextStyle,
    cell_context: CellContext,
}

fn focused_flat_cell_context_matches(
    context: &CellContext,
    parent_para_idx: usize,
    control_idx: usize,
    cell_idx: usize,
    cell_para_idx: usize,
) -> bool {
    if context.parent_para_index != parent_para_idx || context.path.len() != 1 {
        return false;
    }
    let entry = &context.path[0];
    entry.control_index == control_idx
        && entry.cell_index == cell_idx
        && entry.cell_para_index == cell_para_idx
        && entry.text_direction == 0
}

#[allow(clippy::too_many_arguments)]
fn collect_cached_focused_tail_lines(
    node: &RenderNode,
    cell_bbox: Option<&BoundingBox>,
    page_index: usize,
    section_idx: usize,
    parent_para_idx: usize,
    control_idx: usize,
    cell_idx: usize,
    cell_para_idx: usize,
    line_index: usize,
    line_start: usize,
    old_text_len: usize,
    output: &mut Vec<CachedFocusedTailLine>,
) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        let line_identity_matches = line.section_index == Some(section_idx)
            && line.para_index == Some(cell_para_idx)
            && line.line_index == Some(line_index as u32);
        if line_identity_matches && !node.children.is_empty() {
            let mut expected_char_start = line_start;
            let mut expected_x: Option<f64> = None;
            let mut first_run: Option<(&RenderNode, &TextRunNode)> = None;
            let mut valid = true;

            for (index, child) in node.children.iter().enumerate() {
                let RenderNodeType::TextRun(run) = &child.node_type else {
                    valid = false;
                    break;
                };
                let context_matches = run.cell_context.as_ref().is_some_and(|context| {
                    focused_flat_cell_context_matches(
                        context,
                        parent_para_idx,
                        control_idx,
                        cell_idx,
                        cell_para_idx,
                    )
                });
                if !context_matches
                    || run.section_index != Some(section_idx)
                    || run.para_index != Some(cell_para_idx)
                    || run.char_start != Some(expected_char_start)
                    || run.display_text.is_some()
                    || run.char_overlap.is_some()
                    || run.field_marker != FieldMarkerType::None
                    || run.is_line_break_end
                    || run.is_vertical
                    || run.rotation.abs() > 0.001
                    || !focused_partial_repaint_style_is_safe(&run.style)
                    || !child.visible
                    || child.editor_only
                    || child.layer.is_some()
                    || !child.children.is_empty()
                {
                    valid = false;
                    break;
                }
                if index + 1 == node.children.len() {
                    if !run.is_para_end {
                        valid = false;
                        break;
                    }
                } else if run.is_para_end {
                    valid = false;
                    break;
                }
                if let Some(x) = expected_x {
                    if (child.bbox.x - x).abs() > 0.051 {
                        valid = false;
                        break;
                    }
                }
                expected_x = Some(child.bbox.x + child.bbox.width);
                expected_char_start += run.text.chars().count();
                first_run.get_or_insert((child, run));
            }

            if valid && expected_char_start == old_text_len {
                if let Some((child, run)) = first_run {
                    let column_x = child.bbox.x - run.style.line_x_offset;
                    if child.bbox.x.is_finite()
                        && child.bbox.y.is_finite()
                        && child.bbox.height.is_finite()
                        && run.baseline.is_finite()
                        && column_x.is_finite()
                        && run.style.available_width.is_finite()
                        && run.style.available_width > 0.0
                    {
                        output.push(CachedFocusedTailLine {
                            page_index,
                            cell_bbox: cell_bbox.copied(),
                            line_node_id: node.id,
                            line_bbox: node.bbox,
                            run_x: child.bbox.x,
                            run_y: child.bbox.y,
                            run_height: child.bbox.height,
                            baseline: run.baseline,
                            column_x,
                            layout_style: run.style.clone(),
                            cell_context: run
                                .cell_context
                                .clone()
                                .expect("검증된 focused cell context"),
                        });
                    }
                }
            }
        }
    }

    // 이미 탐색하는 경로의 셀 경계를 함께 보존한다. 조합 시작점을 위해
    // 패치한 뒤 쪽 트리를 처음부터 다시 순회하지 않는다.
    let cell_bbox = match &node.node_type {
        RenderNodeType::TableCell(cell) => {
            (cell.model_cell_index == Some(cell_idx as u32)).then_some(&node.bbox)
        }
        _ => cell_bbox,
    };
    for child in &node.children {
        collect_cached_focused_tail_lines(
            child,
            cell_bbox,
            page_index,
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            line_index,
            line_start,
            old_text_len,
            output,
        );
    }
}

fn find_render_node_mut(node: &mut RenderNode, node_id: u32) -> Option<&mut RenderNode> {
    if node.id == node_id {
        return Some(node);
    }
    for child in &mut node.children {
        if let Some(found) = find_render_node_mut(child, node_id) {
            return Some(found);
        }
    }
    None
}

/// 문단 본문과 수식 script를 컨트롤 문자 위치에 직접 합친다.
///
/// 렌더 트리를 거치지 않는 텍스트 표면(Markdown 표 셀, `export-structure`)이 수식을
/// 버리지 않도록 하는 공용 조립기다 — 일반 본문 Markdown과 같은 수식 보존 계약이다.
/// [#3413] `export-structure` 가 `para.text` 를 그대로 써 수식이 통째로 빠지던 문제를
/// 같은 계약으로 닫기 위해 `pub(crate)` 로 올렸다.
pub(crate) fn paragraph_text_with_equations(para: &Paragraph) -> String {
    let text: Vec<char> = para.text.chars().collect();
    let control_positions = para.control_text_positions();
    let mut equations: Vec<(usize, &str)> = para
        .controls
        .iter()
        .enumerate()
        .filter_map(|(control_index, control)| match control {
            Control::Equation(equation) if !equation.script.trim().is_empty() => Some((
                control_positions
                    .get(control_index)
                    .copied()
                    .unwrap_or(text.len())
                    .min(text.len()),
                equation.script.trim(),
            )),
            _ => None,
        })
        .collect();
    equations.sort_by_key(|(position, _)| *position);

    let mut output = String::new();
    let mut equation_index = 0usize;
    for position in 0..=text.len() {
        while equation_index < equations.len() && equations[equation_index].0 == position {
            let script = equations[equation_index].1;
            if !output.is_empty() && !output.chars().last().is_some_and(char::is_whitespace) {
                output.push(' ');
            }
            output.push_str(script);
            if position < text.len() && !text[position].is_whitespace() {
                output.push(' ');
            }
            equation_index += 1;
        }
        if let Some(ch) = text.get(position) {
            output.push(*ch);
        }
    }
    output
}

/// 동일 문서의 조판, 레이어, 메타파일과 SVG가 내장 글꼴 원본을 공유한다.
/// BinData 세대 교체나 공개 IR 가변 접근 때 비운다. 실패는 보관하지 않는다.
#[derive(Default)]
pub(crate) struct EmbeddedFontCache {
    entries: std::cell::RefCell<EmbeddedFontEntries>,
}

#[derive(Default)]
struct EmbeddedFontEntries {
    bytes: std::collections::HashMap<(u16, usize), Arc<[u8]>>,
    size: usize,
}

impl EmbeddedFontCache {
    fn load_bounded(
        &self,
        contents: &[crate::model::bin_data::BinDataContent],
        font_ids: &[u16],
        per_font_limit: usize,
        page_limit: usize,
    ) -> std::collections::HashMap<u16, Arc<[u8]>> {
        let mut bytes_by_id = std::collections::HashMap::new();
        let mut attempted_ids = std::collections::HashSet::new();
        let mut loaded_bytes = 0usize;

        for &font_id in font_ids {
            if !attempted_ids.insert(font_id) {
                continue;
            }
            let remaining = page_limit.saturating_sub(loaded_bytes);
            let load_limit = per_font_limit.min(remaining);
            if load_limit == 0 {
                break;
            }
            // OLE 정규화 전의 길이 제한도 같을 때만 같은 결과를 쓴다.
            let key = (font_id, load_limit);
            let cached = self.entries.borrow().bytes.get(&key).cloned();
            let bytes = if let Some(bytes) = cached {
                bytes
            } else {
                let Some(content) = contents.iter().find(|content| content.id == font_id) else {
                    continue;
                };
                // 예약·취소 확인이 필요한 컨테이너와 외부 가변 리졸버는 매번 읽는다.
                let reusable = match &content.data {
                    crate::model::bin_data::BinDataBytes::Lazy { resolver, .. } => {
                        resolver.allows_document_cache()
                    }
                    crate::model::bin_data::BinDataBytes::Loaded(_) => true,
                };
                let Some(bytes) = content
                    .data
                    .load_limited_shared(load_limit)
                    .filter(|bytes| !bytes.is_empty())
                else {
                    continue;
                };
                let mut cache = self.entries.borrow_mut();
                if reusable
                    && cache.bytes.len() < 256
                    && cache.size + bytes.len() <= MAX_EMBEDDED_FONT_BYTES_PER_PAGE
                {
                    if let std::collections::hash_map::Entry::Vacant(entry) = cache.bytes.entry(key)
                    {
                        entry.insert(Arc::clone(&bytes));
                        cache.size += bytes.len();
                    }
                }
                bytes
            };
            loaded_bytes = loaded_bytes.saturating_add(bytes.len());
            bytes_by_id.insert(font_id, bytes);
        }

        bytes_by_id
    }
}

fn collect_exact_font_slots_from_paragraphs(
    paragraphs: &[Paragraph],
    slots: &mut std::collections::HashSet<ExactFontSlot>,
    remaining_work_units: &mut usize,
    depth: usize,
) {
    collect_exact_font_slots_from_paragraphs_selected(
        paragraphs,
        slots,
        remaining_work_units,
        depth,
        ExactFontSlotSelection::All,
    );
}

/// 기존 글꼴 슬롯 순회의 자원·소유 경계를 공유하는 실제 소비자 선택이다.
#[derive(Clone, Copy)]
pub(crate) enum ExactFontSlotSelection<'a> {
    All,
    NativePua(&'a crate::renderer::style_resolver::ResolvedStyleSet),
    MissingAlphabeticMetric(&'a crate::renderer::style_resolver::ResolvedStyleSet),
    LiteralFigureSpace,
    Tab(&'a crate::model::document::DocInfo),
    Shadow(
        &'a crate::model::document::DocInfo,
        &'a std::cell::RefCell<
            std::collections::HashMap<ExactFontSlot, std::collections::BTreeSet<char>>,
        >,
    ),
}

fn is_extended_alphabetic_metric_candidate(ch: char) -> bool {
    matches!(ch, '\u{0100}'..='\u{024F}' | '\u{0370}'..='\u{052F}' | '\u{1E00}'..='\u{1FFF}')
        && ch.is_alphabetic()
}

pub(crate) fn collect_exact_font_slots_from_paragraphs_selected(
    paragraphs: &[Paragraph],
    slots: &mut std::collections::HashSet<ExactFontSlot>,
    remaining_work_units: &mut usize,
    depth: usize,
    selection: ExactFontSlotSelection<'_>,
) {
    const MAX_EXACT_FONT_TRAVERSAL_DEPTH: usize = 128;
    if depth > MAX_EXACT_FONT_TRAVERSAL_DEPTH
        || slots.len() >= MAX_KERNING_REGISTRY_SLOTS
        || *remaining_work_units == 0
    {
        return;
    }
    for paragraph in paragraphs {
        if *remaining_work_units == 0 {
            return;
        }
        *remaining_work_units -= 1;
        let has_selected_runs = match selection {
            ExactFontSlotSelection::MissingAlphabeticMetric(_) => paragraph
                .text
                .chars()
                .any(is_extended_alphabetic_metric_candidate),
            ExactFontSlotSelection::Tab(info) => {
                paragraph.text.contains('\t')
                    && (paragraph
                        .tab_extended
                        .iter()
                        .any(|extension| extension[2] & 0xff == 3)
                        || info
                            .para_shapes
                            .get(paragraph.para_shape_id as usize)
                            .and_then(|style| info.tab_defs.get(style.tab_def_id as usize))
                            .is_some_and(|definition| {
                                definition.tabs.iter().any(|tab| tab.fill_type == 3)
                            }))
            }
            _ => true,
        };
        if has_selected_runs {
            let composed = match selection {
                ExactFontSlotSelection::NativePua(styles) if styles.legacy_body_symbols => {
                    crate::renderer::composer::compose_paragraph_in_context(paragraph, styles)
                }
                _ => compose_paragraph(paragraph),
            };
            for run in composed.lines.iter().flat_map(|line| &line.runs) {
                if *remaining_work_units == 0 {
                    return;
                }
                *remaining_work_units -= 1;
                let effect_text = run.display_text.as_deref().unwrap_or(&run.text);
                let has_text = match selection {
                    ExactFontSlotSelection::Shadow(_, _) => !effect_text.is_empty(),
                    _ => !run.text.is_empty(),
                };
                if has_text
                    && match selection {
                        ExactFontSlotSelection::All => true,
                        ExactFontSlotSelection::NativePua(_) => run.text.chars().any(|ch| {
                            crate::renderer::native_pua_fonts::SUPPORTED_SYMBOLS.contains(&ch)
                        }),
                        ExactFontSlotSelection::MissingAlphabeticMetric(styles) => styles
                            .char_styles
                            .get(run.char_style_id as usize)
                            .is_some_and(|style| {
                                if !style.source_ttf_for_lang(run.lang_index) {
                                    return false;
                                }
                                let family = style
                                    .metric_face_for_lang(run.lang_index)
                                    .unwrap_or_else(|| style.font_family_for_lang(run.lang_index));
                                let primary = family.split(',').next().unwrap_or(family).trim();
                                let metric = crate::renderer::font_metrics_data::find_metric(
                                    primary,
                                    style.bold,
                                    style.italic,
                                );
                                run.text.chars().any(|ch| {
                                    // The legacy metric tables omit extended Latin, Greek and Cyrillic.
                                    // Ask for the original program only when the actual run needs an omitted letter.
                                    is_extended_alphabetic_metric_candidate(ch)
                                        && metric.as_ref().is_none_or(|found| {
                                            found.metric.get_width(ch).is_none()
                                        })
                                })
                            }),
                        ExactFontSlotSelection::LiteralFigureSpace => run.literal_figure_space,
                        ExactFontSlotSelection::Tab(_) => run.text.contains('\t'),
                        ExactFontSlotSelection::Shadow(info, _) => info
                            .char_shapes
                            .get(run.char_style_id as usize)
                            .is_some_and(|style| style.shadow_type == 2),
                    }
                {
                    let slot = ExactFontSlot::new(run.char_style_id, run.lang_index);
                    slots.insert(slot);
                    if let ExactFontSlotSelection::Shadow(_, usage) = selection {
                        let mut usage = usage.borrow_mut();
                        let glyphs = usage.entry(slot).or_default();
                        for character in effect_text.chars() {
                            if *remaining_work_units == 0 {
                                return;
                            }
                            *remaining_work_units -= 1;
                            if !crate::renderer::text_glyph_visibility::is_nonprinting_character(
                                character,
                            ) {
                                glyphs.insert(character);
                                if glyphs.len() > crate::paint::MAX_PORTABLE_GLYPHS_PER_RUN {
                                    *remaining_work_units = 0;
                                    return;
                                }
                            }
                        }
                    }
                    if slots.len() >= MAX_KERNING_REGISTRY_SLOTS {
                        return;
                    }
                }
            }
        }
        for control in &paragraph.controls {
            if *remaining_work_units == 0 {
                return;
            }
            *remaining_work_units -= 1;
            match control {
                Control::Table(table) => {
                    if let Some(caption) = &table.caption {
                        collect_exact_font_slots_from_paragraphs_selected(
                            &caption.paragraphs,
                            slots,
                            remaining_work_units,
                            depth + 1,
                            selection,
                        );
                    }
                    for cell in &table.cells {
                        collect_exact_font_slots_from_paragraphs_selected(
                            &cell.paragraphs,
                            slots,
                            remaining_work_units,
                            depth + 1,
                            selection,
                        );
                    }
                }
                Control::Shape(shape) => collect_exact_font_slots_from_shape_selected(
                    shape,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                ),
                Control::Picture(picture) => {
                    if let Some(caption) = &picture.caption {
                        collect_exact_font_slots_from_paragraphs_selected(
                            &caption.paragraphs,
                            slots,
                            remaining_work_units,
                            depth + 1,
                            selection,
                        );
                    }
                }
                Control::Header(header) => collect_exact_font_slots_from_paragraphs_selected(
                    &header.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                ),
                Control::Footer(footer) => collect_exact_font_slots_from_paragraphs_selected(
                    &footer.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                ),
                Control::Footnote(note) => collect_exact_font_slots_from_paragraphs_selected(
                    &note.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                ),
                Control::Endnote(note) => collect_exact_font_slots_from_paragraphs_selected(
                    &note.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                ),
                Control::HiddenComment(comment) => {
                    collect_exact_font_slots_from_paragraphs_selected(
                        &comment.paragraphs,
                        slots,
                        remaining_work_units,
                        depth + 1,
                        selection,
                    )
                }
                Control::Field(field) if !field.memo_paragraphs.is_empty() => {
                    collect_exact_font_slots_from_paragraphs_selected(
                        &field.memo_paragraphs,
                        slots,
                        remaining_work_units,
                        depth + 1,
                        selection,
                    )
                }
                _ => {}
            }
            if slots.len() >= MAX_KERNING_REGISTRY_SLOTS {
                return;
            }
        }
    }
}

fn collect_exact_font_slots_from_shape_selected(
    shape: &crate::model::shape::ShapeObject,
    slots: &mut std::collections::HashSet<ExactFontSlot>,
    remaining_work_units: &mut usize,
    depth: usize,
    selection: ExactFontSlotSelection<'_>,
) {
    if depth > 128 || slots.len() >= MAX_KERNING_REGISTRY_SLOTS || *remaining_work_units == 0 {
        return;
    }
    *remaining_work_units -= 1;
    if let Some(drawing) = shape.drawing() {
        if let Some(text_box) = &drawing.text_box {
            collect_exact_font_slots_from_paragraphs_selected(
                &text_box.paragraphs,
                slots,
                remaining_work_units,
                depth + 1,
                selection,
            );
        }
        if let Some(caption) = &drawing.caption {
            collect_exact_font_slots_from_paragraphs_selected(
                &caption.paragraphs,
                slots,
                remaining_work_units,
                depth + 1,
                selection,
            );
        }
    }
    match shape {
        crate::model::shape::ShapeObject::Group(group) => {
            if let Some(caption) = &group.caption {
                collect_exact_font_slots_from_paragraphs_selected(
                    &caption.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                );
            }
            for child in &group.children {
                collect_exact_font_slots_from_shape_selected(
                    child,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                );
            }
        }
        crate::model::shape::ShapeObject::Picture(picture) => {
            if let Some(caption) = &picture.caption {
                collect_exact_font_slots_from_paragraphs_selected(
                    &caption.paragraphs,
                    slots,
                    remaining_work_units,
                    depth + 1,
                    selection,
                );
            }
        }
        _ => {}
    }
}

// ── [#2004] 부동 전면 이미지 스택 → 인라인 재분류 (render-전용, 원본 무손상) ──

/// Compose a projected paragraph using the same rule for eager and viewport layout.
fn compose_normalized_line<S: crate::storage::Storage>(
    paragraph: &Paragraph,
    source: Option<&ComposedParagraph>,
    kind: crate::document_core::NormalizedComposition,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    storage: &S,
) -> Result<ComposedParagraph, S::Error> {
    use crate::document_core::NormalizedComposition;
    if matches!(kind, NormalizedComposition::Source) {
        if let Some(source) = source {
            return crate::storage::try_clone(source, storage);
        }
    }
    let mut composed = crate::renderer::composer::compose_paragraph_in_context_with_storage(
        paragraph, styles, storage,
    )?;
    let pictures = composed.tac_controls.len();
    // [#2004] HWP5 may store a single line for several stacked pictures.
    if matches!(kind, NormalizedComposition::FloatingStack)
        && pictures >= 2
        && composed.lines.len() != pictures
        && !composed.lines.is_empty()
    {
        let template = &composed.lines[0];
        let mut lines = storage.vec(pictures)?;
        for (_, _, control) in &composed.tac_controls {
            let height = paragraph
                .controls
                .get(*control)
                .and_then(floating_stack_picture_common)
                .map_or(template.line_height, |common| common.height as i32);
            let mut line = crate::storage::try_clone(template, storage)?;
            line.runs.clear();
            line.char_start = 0;
            line.line_height = height;
            line.has_line_break = false;
            storage.push(&mut lines, line)?;
        }
        composed.lines = lines;
    }
    Ok(composed)
}

/// 부동(tac=false) 그림/그림-도형의 공통 속성(읽기).
fn floating_stack_picture_common(ctrl: &Control) -> Option<&crate::model::shape::CommonObjAttr> {
    match ctrl {
        Control::Picture(pic) => Some(&pic.common),
        Control::Shape(shape) => match shape.as_ref() {
            crate::model::shape::ShapeObject::Picture(p) => Some(&p.common),
            _ => None,
        },
        _ => None,
    }
}

/// 동일 위치·겹침불허·전면급 부동 그림 스택의 폭·높이 범위.
///
/// 모든 control이 비-TAC Square 그림/그림-도형이고, 가시 텍스트가 없으며, 세로 offset이
/// 그림 높이 하나 안에서 겹칠 때만 반환한다. 본문 정규화와 #1995 낱장 배치 억제가 같은
/// 저장 형상을 판정하도록 이 조건을 한 곳에 둔다.
fn floating_image_stack_extents(para: &Paragraph, min_height_hu: i32) -> Option<(i32, i32)> {
    use crate::model::shape::{HorzAlign, TextWrap, VertAlign};

    fn horizontal_start_twice(offset: i64, size: i64, align: HorzAlign) -> i64 {
        match align {
            HorzAlign::Left | HorzAlign::Inside => offset.saturating_mul(2),
            HorzAlign::Center => offset.saturating_mul(2).saturating_sub(size),
            HorzAlign::Right | HorzAlign::Outside => offset
                .saturating_mul(-2)
                .saturating_sub(size.saturating_mul(2)),
        }
    }

    fn vertical_start_twice(offset: i64, size: i64, align: VertAlign) -> i64 {
        match align {
            VertAlign::Top | VertAlign::Inside => offset.saturating_mul(2),
            VertAlign::Center => offset.saturating_mul(2).saturating_sub(size),
            VertAlign::Bottom | VertAlign::Outside => offset
                .saturating_mul(-2)
                .saturating_sub(size.saturating_mul(2)),
        }
    }
    if para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}') {
        return None;
    }
    if para.controls.is_empty() {
        return None;
    }
    let mut count = 0usize;
    let mut common_frame = None;
    let mut overlap_left = i64::MIN;
    let mut overlap_right = i64::MAX;
    let mut overlap_top = i64::MIN;
    let mut overlap_bottom = i64::MAX;
    let mut min_pic_h = i32::MAX;
    let mut min_pic_w = i32::MAX;
    let mut max_pic_h = i32::MIN;
    for ctrl in &para.controls {
        let common = floating_stack_picture_common(ctrl)?;
        if common.treat_as_char
            || !matches!(common.text_wrap, TextWrap::Square)
            || common.allow_overlap
            || (common.height as i32) < min_height_hu
        {
            return None;
        }
        let frame = (
            common.horz_rel_to,
            common.horz_align,
            common.width_criterion,
            common.vert_rel_to,
            common.vert_align,
            common.height_criterion,
        );
        if let Some(expected) = common_frame {
            if frame != expected {
                return None;
            }
        } else {
            common_frame = Some(frame);
        }

        // Compare alignment-relative physical origins in doubled HWPUNIT so
        // center alignment retains half-size terms without rounding. The
        // shared frame origin cancels only after alignment is applied.
        let width = i64::from(common.width);
        let height = i64::from(common.height);
        let left = horizontal_start_twice(
            i64::from(common.horizontal_offset as i32),
            width,
            common.horz_align,
        );
        let top = vertical_start_twice(
            i64::from(common.vertical_offset as i32),
            height,
            common.vert_align,
        );
        let right = left.saturating_add(width.saturating_mul(2));
        let bottom = top.saturating_add(height.saturating_mul(2));
        overlap_left = overlap_left.max(left);
        overlap_right = overlap_right.min(right);
        overlap_top = overlap_top.max(top);
        overlap_bottom = overlap_bottom.min(bottom);
        min_pic_h = min_pic_h.min(common.height as i32);
        min_pic_w = min_pic_w.min(common.width as i32);
        max_pic_h = max_pic_h.max(common.height as i32);
        count += 1;
    }
    // A touching edge has zero overlap and is an ordinary adjacent layout.
    // Keep the inequalities strict on both axes so the compatibility rewrite
    // cannot invent flow at either horizontal or vertical boundaries.
    (count >= 2 && overlap_left < overlap_right && overlap_top < overlap_bottom)
        .then_some((min_pic_w, max_pic_h))
}

/// 한 문단이 "동일 위치·겹침불허·전면급 부동 그림 다수" 스택인지.
/// 한글은 이런 그림을 쪽당 1장씩 배치하지만 rhwp 는 앵커 쪽에 겹쳐 그린다(#2004 부동 변종).
/// 게이트를 좁혀(모든 컨트롤이 tac=false·Square·overlap=false·전면급 그림 + 같은 기준틀의
/// 2D 교집합 + 개수≥2 + 가시 텍스트 없음) 일반 부동개체 문단 오검출을 차단한다.
fn para_is_floating_image_stack(para: &Paragraph, min_height_hu: i32) -> bool {
    floating_image_stack_extents(para, min_height_hu).is_some()
}

/// [#4770] 본문 그림 스택이 "앵커 쪽에 겹친 채 남는" 저장 형상인지.
///
/// 두 조건이 함께 성립해야 한다:
/// 1. 저장 첫 줄이 그림 폭 이상 오른쪽에서 시작(cs ≥ min 그림 폭) — 저작 한글이
///    빈 줄을 Square 배제로 그림 **옆에** 끼운 흔적.
/// 2. 첫 그림이 앵커 위치의 본문 하단에 물리적으로 들어감(저장 vpos + max 그림
///    높이 ≤ 본문 하단 절대 좌표) — 들어가지 않으면 한글은 겹침불허 캐스케이드로 낱장 분산한다.
///
/// HPV 코호트 s2/pi1007(그림 24장 150×212mm, cs=42520·vpos=5040, 한글 1쪽)은 둘 다
/// 성립 → 스택 유지. #2004 본문 96장(cs=0·vpos=53602, 한글 96쪽)과 셀 스택 픽스처
/// (cs-옆끼임이나 그림 h≈65k 가 잔여에 안 들어감, 한글 8쪽)는 성립하지 않아 기존
/// 낱장 분산이 보존된다. **셀 내부 스택에는 적용하지 않는다** — 컨테이너가 쪽이
/// 아니라 셀이라 잔여 판정의 기준이 다르다.
///
/// `vertical_pos`는 페이지 상단 기준 절대 좌표이므로 `body_bottom_hu`와 비교해야 한다.
/// 이 계약은 본문 정규화와 typeset의 #1995 낱장 배치 억제가 함께 사용한다.
pub(crate) fn body_pile_stays_on_anchor_page(
    para: &Paragraph,
    min_height_hu: i32,
    body_bottom_hu: i32,
) -> bool {
    let Some((min_pic_w, max_pic_h)) = floating_image_stack_extents(para, min_height_hu) else {
        return false;
    };
    para.line_segs.first().is_some_and(|seg| {
        seg.column_start >= min_pic_w
            && seg.vertical_pos.saturating_add(max_pic_h) <= body_bottom_hu
    })
}

/// 문단의 그림/그림-도형을 인라인(tac=true)으로 재분류(정규화본에만 적용, 원본 무손상).
fn reclassify_floating_pictures_inline(para: &mut Paragraph) {
    for ctrl in para.controls.iter_mut() {
        match ctrl {
            Control::Picture(pic) => pic.common.treat_as_char = true,
            Control::Shape(shape) => {
                if let crate::model::shape::ShapeObject::Picture(p) = shape.as_mut() {
                    p.common.treat_as_char = true;
                }
            }
            _ => {}
        }
    }
}

/// Find widthless source records within an entirely unplaced HWPX section.
/// Keep the source IR; only its shared render copy takes the no-cache path.
fn has_widthless_stored_rows(para: &Paragraph) -> bool {
    (!para.line_segs.is_empty()
        && para.line_segs.iter().all(|seg| {
            seg.segment_width <= 0
                && seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        }))
        || para.controls.iter().any(|control| match control {
            Control::Table(table) => {
                table
                    .cells
                    .iter()
                    .any(|cell| cell.paragraphs.iter().any(has_widthless_stored_rows))
                    || table.caption.as_ref().is_some_and(|caption| {
                        caption.paragraphs.iter().any(has_widthless_stored_rows)
                    })
            }
            _ => false,
        })
}

/// A missing width alone does not invalidate an otherwise placed vertical
/// ladder. Only an entirely unplaced source snapshot has no geometry to keep.
fn section_has_unplaced_stored_rows(paragraphs: &[Paragraph]) -> bool {
    fn unplaced(para: &Paragraph, found: &mut bool) -> bool {
        para.line_segs.iter().all(|seg| {
            if seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
                return true;
            }
            *found = true;
            seg.segment_width <= 0 && seg.column_start == 0 && seg.vertical_pos == 0
        }) && para.controls.iter().all(|control| match control {
            Control::Table(table) => {
                table
                    .cells
                    .iter()
                    .all(|cell| cell.paragraphs.iter().all(|p| unplaced(p, found)))
                    && table
                        .caption
                        .as_ref()
                        .is_none_or(|caption| caption.paragraphs.iter().all(|p| unplaced(p, found)))
            }
            _ => true,
        })
    }
    let mut found = false;
    paragraphs.iter().all(|para| unplaced(para, &mut found)) && found
}

/// 같은 저장 프레임에서 이어지는 다음 문단의 첫 저장 줄 위치. 단·쪽 나눔이면 없다.
fn next_frame_vpos(paragraphs: &[Paragraph], index: usize) -> Option<i32> {
    let next = paragraphs.get(index.checked_add(1)?)?;
    matches!(next.column_type, ColumnBreakType::None)
        .then(|| next.line_segs.first().map(|line| line.vertical_pos))
        .flatten()
}

fn discard_widthless_rows_for_render(para: &mut Paragraph) {
    if !para.line_segs.is_empty()
        && para.line_segs.iter().all(|seg| {
            seg.segment_width <= 0
                && seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
    {
        para.replace_line_segs_with_space_metrics(Vec::new(), Vec::new());
    }
    for control in &mut para.controls {
        if let Control::Table(table) = control {
            for cell in &mut table.cells {
                for child in &mut cell.paragraphs {
                    discard_widthless_rows_for_render(child);
                }
            }
            if let Some(caption) = &mut table.caption {
                for child in &mut caption.paragraphs {
                    discard_widthless_rows_for_render(child);
                }
            }
        }
    }
}

/// [#2004] 문단이 품은 표의 셀에서 부동 이미지 스택을 "이미지 1장짜리 inline 문단 N개"로
/// 분할·재분류한다(정규화본 전용, 원본 무손상). 156714340: 1×1 부동 표 셀에 전면 Square
/// 이미지 5장 스택. 부동 이미지는 셀 앵커 절대배치라 겹치고, flow 에 없어 intra-cell
/// 분할이 못 나눈다 → inline 문단 단위로 나눠 셀 흐름 유닛이 되게 한다. 변경 시 true.
fn reclassify_cell_floating_stacks(para: &mut Paragraph, min_height_hu: i32) -> bool {
    let mut changed = false;
    for ctrl in para.controls.iter_mut() {
        if let Control::Table(table) = ctrl {
            for cell in table.cells.iter_mut() {
                if !cell
                    .paragraphs
                    .iter()
                    .any(|p| para_is_floating_image_stack(p, min_height_hu))
                {
                    continue;
                }
                let mut new_paras: Vec<Paragraph> = Vec::with_capacity(cell.paragraphs.len());
                for cell_para in cell.paragraphs.drain(..) {
                    if para_is_floating_image_stack(&cell_para, min_height_hu) {
                        // [#2004 Stage1] 분할 문단에 이미지 높이를 담은 합성 line_seg 를
                        // 부여한다. line_segs 를 비우면 셀 composition 이 placeholder
                        // 1줄(400HWPU)로 붕괴해 셀 측정이 스택 총높이를 못 본다(3차 실증).
                        // raw_lh(이미지 높이) ≥ font size 라 corrected_line_height 가
                        // 줄간격 팽창 없이 그대로 반영한다.
                        use crate::model::paragraph::LineSeg;
                        let template = cell_para.line_segs.first().cloned().unwrap_or_default();
                        let mut cum_vpos = template.vertical_pos;
                        for img_ctrl in &cell_para.controls {
                            let mut sp = cell_para.clone();
                            sp.controls = vec![img_ctrl.clone()];
                            let img_h = floating_stack_picture_common(img_ctrl)
                                .map(|cm| cm.height as i32)
                                .unwrap_or(template.line_height);
                            sp.publish_object_projection(vec![LineSeg {
                                text_start: 0,
                                vertical_pos: cum_vpos,
                                line_height: img_h,
                                text_height: img_h,
                                baseline_distance: img_h,
                                line_spacing: 0,
                                column_start: 0,
                                segment_width: template.segment_width,
                                // 이 줄은 원문 inline 문단이 아니라 부동 그림 스택을
                                // 분리하면서 만든 합성 산출물이다. 후속 layout이 원문
                                // inline 그림과 구분할 수 있도록 provenance를 남긴다.
                                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE
                                    | LineSeg::TAG_IMPLEMENTATION_PROPERTY,
                            }]);
                            cum_vpos = cum_vpos.saturating_add(img_h);
                            reclassify_floating_pictures_inline(&mut sp);
                            new_paras.push(sp);
                        }
                        changed = true;
                    } else {
                        new_paras.push(cell_para);
                    }
                }
                cell.paragraphs = new_paras;
            }
        }
    }
    changed
}

fn uses_hwp3_origin_page_tolerance(document: &Document) -> bool {
    let total_paragraphs: usize = document.sections.iter().map(|s| s.paragraphs.len()).sum();
    if total_paragraphs <= 50 {
        return false;
    }

    let para_shape_ratio = document.doc_info.para_shapes.len() as f64 / total_paragraphs as f64;
    let char_shape_ratio = document.doc_info.char_shapes.len() as f64 / total_paragraphs as f64;
    para_shape_ratio < 0.05 && char_shape_ratio < 0.15
}

pub(crate) fn uses_hwp3_origin_flow_spacing_before(document: &Document) -> bool {
    // HWP5 parser는 저장 간격과 vpos를 그대로 보존한다. 저장 vpos에 담긴
    // 앞 간격은 HeightCursor가 사전 차감하고 실제 문단 배치가 한 번 더한다.
    // 역사적 계보 때문에 그 차감을 생략하면 저장 간격을 다시 소비한다.
    // 기존 HWP5-origin HWPX의 좌표 계약은 별도로 유지한다.
    let profile = document.layout_profile();
    profile.hwp3_origin_flow_spacing_before() && profile.hwpx_container()
}

fn should_insert_hwp3_title_filler_page(
    hwp3_origin_page_tolerance: bool,
    section_index: usize,
    section: &Section,
    carry_last_page_number: u32,
) -> bool {
    if !hwp3_origin_page_tolerance
        || section_index == 0
        || carry_last_page_number == 0
        || carry_last_page_number.is_multiple_of(2)
    {
        return false;
    }

    let Some(first_para) = section.paragraphs.first() else {
        return false;
    };

    let title_section_flags = section.section_def.flags & 0x3 == 0x3
        || first_para.controls.iter().any(|control| {
            matches!(
                control,
                Control::SectionDef(section_def) if section_def.flags & 0x3 == 0x3
            )
        });
    let has_first_page_hide = first_para.controls.iter().any(|control| {
        matches!(
            control,
            Control::PageHide(hide) if hide.hide_header && hide.hide_page_num
        )
    });
    let (width, height) = section.section_def.page_def.layout_stored_size();
    let min_width = u64::from(width) * 9 / 10;
    let min_height = u64::from(height) * 9 / 10;
    let has_full_page_figure = first_para.controls.iter().any(|control| {
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => return false,
        };
        !common.treat_as_char
            && u64::from(common.width) >= min_width
            && u64::from(common.height) >= min_height
    });
    let has_early_explicit_page_break = section.paragraphs.iter().take(40).any(|para| {
        matches!(
            para.column_type,
            ColumnBreakType::Page | ColumnBreakType::Section
        )
    });

    title_section_flags
        && has_first_page_hide
        && has_full_page_figure
        && has_early_explicit_page_break
}

fn insert_hwp3_title_filler_page(result: &mut PaginationResult, section_index: usize) {
    let Some(first_page) = result.pages.first() else {
        return;
    };

    let blank = PageContent {
        page_index: 0,
        page_number: 1,
        page_number_restarted: false,
        page_number_parity: None,
        section_index,
        layout: first_page.layout.clone(),
        column_contents: Vec::new(),
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    for (page_idx, page) in result.pages.iter_mut().enumerate() {
        page.page_index = (page_idx + 1) as u32;
        page.page_number = page.page_number.saturating_add(1);
    }
    result.pages.insert(0, blank);
}

fn assign_master_pages_for_section(
    result: &mut PaginationResult,
    section_index: usize,
    section: &Section,
    carry_master_odd: &Option<MasterPageRef>,
    carry_master_even: &Option<MasterPageRef>,
) {
    use crate::model::header_footer::HeaderFooterApply;

    for page in &mut result.pages {
        page.active_master_page = None;
        page.extra_master_pages.clear();
    }

    let mps = &section.section_def.master_pages;
    // 바탕쪽이 없는 구역은 앞 구역의 바탕쪽을 잇는다. 한/글은 구역을 나눈 뒤 바탕쪽을
    // 따로 만들지 않은 구역에도 앞 구역의 바탕쪽을 그린다(한/글 2024 가 저장한 HWPX 도 그
    // 구역의 `masterPageCnt` 가 0 이다). 종전에는 여기서 끝나, 첫 구역에만 바탕쪽을 둔
    // 문서의 나머지 구역 모든 쪽에서 쪽 아래 띠와 쪽 번호가 빠졌다. 아래 선택은 이 구역
    // 바탕쪽이 없으면 이미 carry 로 넘어가고, 첫 쪽 감추기도 그대로 따른다.
    if mps.is_empty() && carry_master_odd.is_none() && carry_master_even.is_none() {
        return;
    }

    let base_mp_indices: Vec<usize> = mps
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.is_extension)
        .map(|(i, _)| i)
        .collect();
    let mp_both = base_mp_indices
        .iter()
        .copied()
        .find(|&i| mps[i].apply_to == HeaderFooterApply::Both);
    let mp_odd = base_mp_indices
        .iter()
        .copied()
        .find(|&i| mps[i].apply_to == HeaderFooterApply::Odd);
    let mp_even = base_mp_indices
        .iter()
        .copied()
        .find(|&i| mps[i].apply_to == HeaderFooterApply::Even);
    let ext_mp_indices: Vec<usize> = mps
        .iter()
        .enumerate()
        .filter(|(_, m)| m.is_extension)
        .map(|(i, _)| i)
        .collect();

    let section_page_count = result.pages.len();
    for (page_idx_in_section, page) in result.pages.iter_mut().enumerate() {
        let is_last = page_idx_in_section + 1 == section_page_count;
        let is_first_page = page_idx_in_section == 0;

        if is_first_page && section.section_def.hide_master_page {
            continue;
        }

        // 한컴 12.30은 쪽 홀짝에 맞는 바탕쪽(없으면 양 쪽, 없으면 앞 구역에서 이어 온 것)만 그린다.
        // 짝수 쪽 바탕쪽 하나만 둔 구역의 홀수 쪽에는 바탕쪽이 없다(한컴 인쇄로 확인).
        let selected = if page.page_number % 2 == 1 {
            mp_odd
                .or(mp_both)
                .map(|mi| MasterPageRef {
                    section_index,
                    master_page_index: mi,
                })
                .or_else(|| carry_master_odd.clone())
        } else {
            mp_even
                .or(mp_both)
                .map(|mi| MasterPageRef {
                    section_index,
                    master_page_index: mi,
                })
                .or_else(|| carry_master_even.clone())
        };
        page.active_master_page = selected;

        // 임의 쪽과 마지막 쪽은 별도 범위다. 표시 쪽 번호의 재시작과 구분하여 구역 안 물리 위치로
        // 지정 대상을 고른다. 한컴 12.30은 구역 마지막 쪽 바탕쪽이 있으면 그 쪽에 그것만 쓰고 같은 쪽을
        // 지정한 임의 쪽 바탕쪽은 그리지 않는다. 겹치게 하기면 기본 바탕쪽 위에 더 그리고, 아니면
        // 기본 바탕쪽 대신 그린다(한컴 12.30 인쇄로 확인).
        let extension = |last: bool| {
            ext_mp_indices.iter().rev().copied().find(|&index| {
                match mps[index].optional_page_number {
                    None => last,
                    Some(number) => !last && usize::from(number) == page_idx_in_section + 1,
                }
            })
        };
        let chosen = if is_last { extension(true) } else { None }.or_else(|| extension(false));
        if let Some(index) = chosen {
            let master_ref = MasterPageRef {
                section_index,
                master_page_index: index,
            };
            if !mps[index].overlap || mps[index].replace_base {
                page.active_master_page = Some(master_ref);
            } else {
                page.extra_master_pages = vec![master_ref];
            }
        }
    }
}

/// 구역에서 사용하지 않은 홀짝 슬롯도 정의 순서대로 다음 구역에 넘긴다.
/// 캐시된 쪽의 활성 참조만 읽으면 홀수 한 쪽 구역의 Even 정의가 사라진다.
/// 최초 조판과 뒤 구역만 편집한 재조판이 같은 수집·자원 정책을 소비한다.
fn update_header_footer_carry_from_section<S: crate::storage::Storage>(
    section_index: usize,
    section: &Section,
    header_odd: &mut Option<HeaderFooterRef>,
    header_even: &mut Option<HeaderFooterRef>,
    footer_odd: &mut Option<HeaderFooterRef>,
    footer_even: &mut Option<HeaderFooterRef>,
    storage: &S,
) -> Result<(), S::Error> {
    let (entries, _) = crate::renderer::pagination::collect_header_footer_controls_with_storage(
        &section.paragraphs,
        section_index,
        storage,
    )?;
    for (_, reference, is_header, apply_to) in entries {
        let (odd, even) = if is_header {
            (&mut *header_odd, &mut *header_even)
        } else {
            (&mut *footer_odd, &mut *footer_even)
        };
        match apply_to {
            HeaderFooterApply::Both => {
                *odd = Some(crate::storage::try_clone(&reference, storage)?);
                *even = Some(reference);
            }
            HeaderFooterApply::Odd => *odd = Some(reference),
            HeaderFooterApply::Even => *even = Some(reference),
        }
    }
    Ok(())
}

fn update_master_page_carry_from_section(
    section_index: usize,
    section: &Section,
    carry_master_odd: &mut Option<MasterPageRef>,
    carry_master_even: &mut Option<MasterPageRef>,
) {
    use crate::model::header_footer::HeaderFooterApply;

    for (master_page_index, master_page) in section.section_def.master_pages.iter().enumerate() {
        if master_page.is_extension {
            continue;
        }
        let master_ref = MasterPageRef {
            section_index,
            master_page_index,
        };
        match master_page.apply_to {
            HeaderFooterApply::Both => {
                *carry_master_odd = Some(master_ref.clone());
                *carry_master_even = Some(master_ref);
            }
            HeaderFooterApply::Odd => *carry_master_odd = Some(master_ref),
            HeaderFooterApply::Even => *carry_master_even = Some(master_ref),
        }
    }
}

fn apply_page_number_layouts_for_section(result: &mut PaginationResult, section: &Section) {
    let page_def = &section.section_def.page_def;
    for page in &mut result.pages {
        page.layout
            .apply_page_number_margins(page_def, page.page_number);
        for column in &mut page.column_contents {
            if let Some(zone_layout) = &mut column.zone_layout {
                zone_layout.apply_page_number_margins(page_def, page.page_number);
            }
        }
    }
}

impl DocumentCore {
    /// Exact registry의 한 immutable snapshot에서 W9와 Q2-B contexts를 함께
    /// 만든다. 둘 중 하나만 남는 부분 갱신은 허용하지 않는다.
    pub(crate) fn refresh_exact_font_measurement_contexts(&mut self) {
        let (kerning, shaping) = self
            .layout_engine
            .exact_font_measurement_context_snapshots();
        self.styles.kerning_measurement_context = kerning;
        self.styles.horizontal_shaping_context = shaping;
    }

    fn ensure_exact_font_measurement_contexts(&mut self) {
        let generation = self.layout_engine.exact_font_source_registry_counts().3;
        let slot_count = self.layout_engine.exact_font_source_registry_counts().0;
        let (instance_request_count, instance_request_generation) = self
            .layout_engine
            .horizontal_shaping_instance_request_counts();
        let current = self
            .styles
            .kerning_measurement_context
            .as_ref()
            .zip(self.styles.horizontal_shaping_context.as_ref())
            .is_some_and(|(kerning, shaping)| {
                kerning.registry_generation() == generation
                    && shaping.registry_generation() == generation
                    && shaping.instance_request_generation() == instance_request_generation
                    && shaping.instance_request_count() == instance_request_count
            });
        if (slot_count == 0
            && (self.styles.kerning_measurement_context.is_some()
                || self.styles.horizontal_shaping_context.is_some()))
            || (slot_count > 0 && !current)
        {
            self.refresh_exact_font_measurement_contexts();
        }
    }

    pub(crate) fn recompose_all_with_horizontal_shaping(&mut self) {
        match self.try_recompose_all_with_horizontal_shaping(&crate::storage::Unbounded) {
            Ok(()) => (),
            Err(never) => match never {},
        }
    }

    pub(crate) fn try_recompose_all_with_horizontal_shaping<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if self.viewport_layout.is_some() {
            self.composed.clear();
            self.composed
                .resize_with(self.document.sections.len(), Vec::new);
            return Ok(());
        }
        let mut sections = storage.vec(self.document.sections.len())?;
        for section in &self.document.sections {
            sections.push(
                crate::renderer::composer::try_compose_section_with_horizontal_shaping(
                    section,
                    &self.styles,
                    storage,
                )?,
            );
        }
        storage.bytes(0)?;
        self.composed = sections;
        Ok(())
    }

    /// 현재 문서에서 실제 텍스트 run이 참조하는 embedded face만 exact slot registry에
    /// 선등록한다. 개별 32 MiB·문서 layout owner 총 64 MiB 상한은 기존 page lowering과
    /// 동일하며, 초과·손상 source는 추측 없이 등록하지 않는다.
    pub(crate) fn rebuild_embedded_exact_font_sources(&mut self) {
        self.layout_engine.clear_exact_font_sources();
        self.styles.kerning_measurement_context = None;
        self.styles.horizontal_shaping_context = None;
        let has_embedded_source = self
            .document
            .doc_info
            .font_faces
            .iter()
            .flatten()
            .any(|font| {
                (font.is_embedded && font.resolved_bin_data_id.is_some())
                    || font.subst_font.as_ref().is_some_and(|substitute| {
                        substitute.is_embedded && substitute.resolved_bin_data_id.is_some()
                    })
            });
        if !has_embedded_source {
            return;
        }

        let mut slot_set = std::collections::HashSet::new();
        let mut remaining_work_units = 1_000_000usize;
        for section in &self.document.sections {
            collect_exact_font_slots_from_paragraphs(
                &section.paragraphs,
                &mut slot_set,
                &mut remaining_work_units,
                0,
            );
            for master_page in &section.section_def.master_pages {
                collect_exact_font_slots_from_paragraphs(
                    &master_page.paragraphs,
                    &mut slot_set,
                    &mut remaining_work_units,
                    0,
                );
            }
        }
        let mut slots = slot_set.into_iter().collect::<Vec<_>>();
        slots.sort_by_key(|slot| (slot.char_shape_id, slot.language_index));

        let mut embedded_font_ids = Vec::new();
        for slot in &slots {
            let Some(font_id) = self
                .document
                .doc_info
                .char_shapes
                .get(slot.char_shape_id as usize)
                .and_then(|shape| shape.font_ids.get(slot.language_index))
                .copied()
            else {
                continue;
            };
            let Some(font) = self
                .document
                .doc_info
                .font_faces
                .get(slot.language_index)
                .and_then(|fonts| fonts.get(font_id as usize))
            else {
                continue;
            };
            if font.is_embedded {
                if let Some(bin_data_id) = font.resolved_bin_data_id {
                    embedded_font_ids.push(bin_data_id);
                }
            }
            if let Some(bin_data_id) = font
                .subst_font
                .as_ref()
                .filter(|substitute| substitute.is_embedded)
                .and_then(|substitute| substitute.resolved_bin_data_id)
            {
                embedded_font_ids.push(bin_data_id);
            }
        }
        let font_bytes_by_id = self.embedded_font_cache.load_bounded(
            &self.document.bin_data_content,
            &embedded_font_ids,
            MAX_EMBEDDED_FONT_BYTES,
            MAX_EMBEDDED_FONT_BYTES_PER_PAGE,
        );

        for slot in slots {
            let Some(font_id) = self
                .document
                .doc_info
                .char_shapes
                .get(slot.char_shape_id as usize)
                .and_then(|shape| shape.font_ids.get(slot.language_index))
                .copied()
            else {
                continue;
            };
            let Some(font) = self
                .document
                .doc_info
                .font_faces
                .get(slot.language_index)
                .and_then(|fonts| fonts.get(font_id as usize))
            else {
                continue;
            };

            let primary = font
                .is_embedded
                .then_some(font.resolved_bin_data_id)
                .flatten()
                .and_then(|bin_data_id| {
                    let bytes = font_bytes_by_id.get(&bin_data_id)?;
                    let face_index = resolve_embedded_font_face_index(bytes, &font.name, None)?;
                    Some((&bytes[..], face_index))
                });
            let substitute = font
                .subst_font
                .as_ref()
                .filter(|substitute| substitute.is_embedded)
                .and_then(|substitute| {
                    let bin_data_id = substitute.resolved_bin_data_id?;
                    let bytes = font_bytes_by_id.get(&bin_data_id)?;
                    let face_index =
                        resolve_embedded_font_face_index(bytes, substitute.face.as_str(), None)?;
                    Some((&bytes[..], face_index))
                });
            let Some((bytes, face_index)) = primary.or(substitute) else {
                continue;
            };
            match self
                .layout_engine
                .register_exact_font_source(slot, bytes, face_index)
            {
                Ok(ExactFontRegistryRegistration::Registered)
                | Ok(ExactFontRegistryRegistration::AlreadyRegistered) => {}
                Err(_) => {
                    // Registry 상한·충돌은 fail-closed다. 문서 로드는 유지하고 해당 slot의
                    // kerning source만 없는 상태로 둔다.
                }
            }
        }
        self.refresh_exact_font_measurement_contexts();
    }

    /// 페이지 렌더 트리를 생성하여 반환한다 (native bridge / 외부 렌더러용).
    pub fn build_page_render_tree(&self, page_num: u32) -> Result<PageRenderTree, HwpError> {
        self.require_portable_metrics()?;
        let tree = self.build_page_tree(page_num)?;
        let _overflows = self.layout_engine.take_overflows();
        Ok(tree)
    }

    /// 페이지 레이어 트리를 생성하여 반환한다 (native bridge / backend replay용).
    pub fn build_page_layer_tree(&self, page_num: u32) -> Result<PageLayerTree, HwpError> {
        self.build_page_layer_tree_with_profile(page_num, RenderProfile::Screen)
    }

    pub fn build_page_layer_tree_with_profile(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<PageLayerTree, HwpError> {
        self.build_page_layer_tree_shared_with_profile(page_num, profile)
            .map(|tree| tree.as_ref().clone())
    }

    /// 같은 페이지·출력 profile의 immutable layer tree를 공유한다.
    ///
    /// 캐시 무효화 이후에도 반환한 tree는 해당 시점의 snapshot으로 유효하다.
    /// 호출자가 보유한 `Arc`의 수명은 내부 캐시의 최근 변형 4개 제한과 독립적이다.
    pub fn build_page_layer_tree_shared_with_profile(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<Arc<PageLayerTree>, HwpError> {
        self.require_portable_metrics()?;
        self.build_canvas_page_layer_tree_shared_with_profile(page_num, profile)
    }

    /// Canvas2D-only replay entry. Its caller owns the browser font generation;
    /// portable/native replay must use the guarded generic entry above.
    pub fn build_canvas_page_layer_tree_with_profile(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<PageLayerTree, HwpError> {
        self.build_canvas_page_layer_tree_shared_with_profile(page_num, profile)
            .map(|tree| tree.as_ref().clone())
    }

    pub(in crate::document_core) fn with_profile_page_tree<T>(
        &self,
        page_num: u32,
        profile: RenderProfile,
        read: impl FnOnce(&PageRenderTree) -> Result<T, HwpError>,
    ) -> Result<T, HwpError> {
        let tree = if profile.shows_editor_visuals() {
            self.shared_page_tree_cached(page_num)?
        } else {
            self.shared_print_page_tree(page_num, true)?
        };
        read(&tree)
    }

    /// Print와 HighQuality는 편집 표시를 제외한 같은 트리를 쓴다. 앞쪽의 인쇄
    /// 순서를 계산할 때도 이 슬롯을 읽되, 글꼴 조회와 레이어 생성 사이에 요청 쪽을 밀어내지 않는다.
    fn shared_print_page_tree(
        &self,
        page_num: u32,
        remember: bool,
    ) -> Result<Arc<PageRenderTree>, HwpError> {
        if !self.show_control_codes && self.show_pictures {
            let screen = self.shared_page_tree_cached(page_num)?;
            if screen.frame.editor_guide_lines.is_empty() {
                return Ok(screen);
            }
        }
        if let Some((cached, tree)) = self.print_page_tree_cache.borrow().as_ref() {
            if *cached == page_num {
                return Ok(Arc::clone(tree));
            }
        }
        let result = self.build_page_tree_with_header_footer_override(page_num, None, false);
        self.layout_engine.set_show_editor_visuals(true);
        self.layout_engine
            .set_show_control_codes(self.show_control_codes);
        let tree = Arc::new(result?);
        if remember {
            *self.print_page_tree_cache.borrow_mut() = Some((page_num, Arc::clone(&tree)));
        }
        Ok(tree)
    }

    pub(crate) fn build_canvas_page_layer_tree_shared_with_profile(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<Arc<PageLayerTree>, HwpError> {
        self.build_page_layer_tree_with_paint_fonts(page_num, profile, None)
    }

    /// Direct PDF에 기록할 layer tree. 큰 그림을 인쇄 전송용 띠로 나누지 않고, 투명 PNG를 600dpi
    /// 이진 마스크로 바꾸지 않는다. 나머지는 같은 profile의 공유 tree와 같다.
    ///
    /// 인쇄 profile의 일반 tree를 PDF로 기록하면 띠 경계가 PDF 뷰어에서 밝은 선으로 보인다.
    pub fn build_page_layer_tree_for_direct_pdf(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<Arc<PageLayerTree>, HwpError> {
        self.require_portable_metrics()?;
        self.build_page_layer_tree_variant(page_num, profile, None, true)
    }

    fn print_alpha_order_before(&self, page: u32) -> Result<u8, HwpError> {
        if self.print_alpha_prefix.borrow().is_empty() {
            self.print_alpha_prefix.borrow_mut().push(0);
        }
        loop {
            let (previous, order) = {
                let prefix = self.print_alpha_prefix.borrow();
                if let Some(&order) = prefix.get(page as usize) {
                    return Ok(order);
                }
                (prefix.len() - 1, prefix.last().copied().unwrap_or(0))
            };
            let tree = self.shared_print_page_tree(previous as u32, false)?;
            let (count, _) = LayerBuilder::page_print_alpha_count(&tree);
            self.print_alpha_prefix
                .borrow_mut()
                .push(order.wrapping_add(count));
        }
    }

    fn print_solid_fill_before(&self, page: u32) -> Result<bool, HwpError> {
        let next = match self.print_solid_fill_prefix.get() {
            PrintSolidFillPrefix::FirstFillOn(first) => return Ok(first < page),
            PrintSolidFillPrefix::NoFillBefore(next) => next,
        };
        for previous in next..page {
            let tree = self.shared_print_page_tree(previous, false)?;
            let filled =
                LayerBuilder::node_has_print_solid_fill(&tree.root, self.hangul2024_compat);
            if filled {
                self.print_solid_fill_prefix
                    .set(PrintSolidFillPrefix::FirstFillOn(previous));
                return Ok(true);
            }
            self.print_solid_fill_prefix
                .set(PrintSolidFillPrefix::NoFillBefore(previous + 1));
        }
        Ok(false)
    }

    fn invalidate_print_solid_fill_from(&self, page: u32) {
        let next = match self.print_solid_fill_prefix.get() {
            PrintSolidFillPrefix::NoFillBefore(next) => next.min(page),
            PrintSolidFillPrefix::FirstFillOn(first) if first >= page => page,
            PrintSolidFillPrefix::FirstFillOn(_) => return,
        };
        self.print_solid_fill_prefix
            .set(PrintSolidFillPrefix::NoFillBefore(next));
    }

    pub(super) fn build_page_layer_tree_with_paint_fonts(
        &self,
        page_num: u32,
        profile: RenderProfile,
        supplied_fonts: Option<&crate::paint::metafile_fonts::MetafileFonts>,
    ) -> Result<Arc<PageLayerTree>, HwpError> {
        self.build_page_layer_tree_variant(page_num, profile, supplied_fonts, false)
    }

    fn build_page_layer_tree_variant(
        &self,
        page_num: u32,
        profile: RenderProfile,
        supplied_fonts: Option<&crate::paint::metafile_fonts::MetafileFonts>,
        pdf_pictures: bool,
    ) -> Result<Arc<PageLayerTree>, HwpError> {
        // 그림의 전송 방식은 Print에서만 갈린다. 다른 profile은 공유 tree를 그대로 쓴다.
        let pdf_pictures = pdf_pictures && profile == RenderProfile::Print;
        // Canvas 화면의 보충 폭은 인쇄 조판의 정본이 아니다. SVG·Native와
        // 마찬가지로 호출자가 전체 인쇄 쪽수 조회 전에 portable로 전환해야 한다.
        if profile == RenderProfile::Print {
            self.require_portable_metrics()?;
        }
        // 앞쪽 Print 이력을 읽기 전에 요청한 쪽 자체의 범위를 확인한다.
        // 잘못된 요청의 오류를 중간 페이지 번호로 바꾸지 않는다.
        let (print_page, _, _) = self.find_page(page_num)?;
        let print_footer = self
            .print_job_context
            .as_ref()
            .filter(|_| profile == RenderProfile::Print && self.document.print_auto_footer())
            .and_then(|job| {
                let section = self.document.sections.get(print_page.section_index)?;
                let layout = &print_page.layout;
                let bottom_margin =
                    f64::from(section.section_def.page_def.margin_bottom) * self.dpi / 7200.0;
                Some(crate::paint::automatic_print_footer::AutomaticPrintFooter {
                    file_name: job.file_name(),
                    local_date_time: job.local_date_time(),
                    page_number: print_page.page_number,
                    page_count: self.page_count(),
                    left: layout.body_area.x,
                    right: layout.body_area.x + layout.body_area.width,
                    bottom_margin_top: layout.page_height - bottom_margin,
                })
            });
        let _overflows = self.layout_engine.take_overflows();
        let idx = page_num as usize;
        // Print의 fill 이후 device CTM 정밀도는 문서 paint 순서의 상태다.
        // 임의 쪽부터 요청해도 앞쪽 source fill의 유무가 같아야 한다.
        let hangul2024_print = self.hangul2024_compat;
        let prior_print_solid_fill =
            profile == RenderProfile::Print && self.print_solid_fill_before(page_num)?;
        let fingerprint = self
            .layer_output_options_fingerprint(profile, crate::paint::LayerJsonOptions::default())
            | if pdf_pictures { LAYER_PDF_PICTURES } else { 0 };
        // Native가 빌린 쪽별 공급은 문서에 등록한 글꼴 세대와 다르다.
        if supplied_fonts.is_none() {
            if let Some(tree) = self
                .page_layer_tree_cache
                .borrow()
                .get_variant(idx, fingerprint)
            {
                return Ok(tree);
            }
        }
        let show_editor_visuals = profile.shows_editor_visuals();
        let output_options = LayerOutputOptions {
            show_paragraph_marks: show_editor_visuals && self.show_paragraph_marks,
            show_control_codes: show_editor_visuals && self.show_control_codes,
            show_transparent_borders: show_editor_visuals && self.show_transparent_borders,
            clip_enabled: self.clip_enabled,
            debug_overlay: show_editor_visuals && self.debug_overlay,
        };
        let layer_tree = self.with_profile_page_tree(page_num, profile, |tree| {
            let prior_print_alpha_order = if profile == RenderProfile::Print
                && page_num != 0
                && LayerBuilder::page_print_alpha_count(tree).1
            {
                self.print_alpha_order_before(page_num)?
            } else {
                0
            };
            let mut used_font_slots = Vec::new();
            let mut nodes = vec![&tree.root];
            while let Some(node) = nodes.pop() {
                if !node.visible {
                    continue;
                }
                nodes.extend(node.children.iter());
                let crate::renderer::render_tree::RenderNodeType::TextRun(run) = &node.node_type
                else {
                    continue;
                };
                let mut characters = run.text.chars();
                let (Some(character), None, Some(char_shape_id)) =
                    (characters.next(), characters.next(), run.char_shape_id)
                else {
                    continue;
                };
                let language_index =
                    crate::renderer::style_resolver::detect_lang_category(character);
                let slot = (char_shape_id, language_index);
                if !used_font_slots.contains(&slot) {
                    used_font_slots.push(slot);
                }
            }

            let mut embedded_font_ids = Vec::new();
            for &(char_shape_id, language_index) in &used_font_slots {
                let Some(font_id) = self
                    .document
                    .doc_info
                    .char_shapes
                    .get(char_shape_id as usize)
                    .and_then(|shape| shape.font_ids.get(language_index))
                    .copied()
                else {
                    continue;
                };
                let Some(font) = self
                    .document
                    .doc_info
                    .font_faces
                    .get(language_index)
                    .and_then(|fonts| fonts.get(font_id as usize))
                else {
                    continue;
                };
                if font.is_embedded {
                    if let Some(bin_data_id) = font.resolved_bin_data_id {
                        embedded_font_ids.push(bin_data_id);
                    }
                }
                if let Some(bin_data_id) = font
                    .subst_font
                    .as_ref()
                    .filter(|substitute| substitute.is_embedded)
                    .and_then(|substitute| substitute.resolved_bin_data_id)
                {
                    embedded_font_ids.push(bin_data_id);
                }
            }
            let font_bytes_by_id = self.embedded_font_cache.load_bounded(
                &self.document.bin_data_content,
                &embedded_font_ids,
                MAX_EMBEDDED_FONT_BYTES,
                MAX_EMBEDDED_FONT_BYTES_PER_PAGE,
            );
            let mut resolved_fonts = Vec::new();
            for (char_shape_id, language_index) in used_font_slots {
                let Some(font_id) = self
                    .document
                    .doc_info
                    .char_shapes
                    .get(char_shape_id as usize)
                    .and_then(|shape| shape.font_ids.get(language_index))
                    .copied()
                else {
                    continue;
                };
                let Some(font) = self
                    .document
                    .doc_info
                    .font_faces
                    .get(language_index)
                    .and_then(|fonts| fonts.get(font_id as usize))
                else {
                    continue;
                };

                let mut resolved = None;
                if font.is_embedded {
                    if let Some(bin_data_id) = font.resolved_bin_data_id {
                        if let Some(bytes) = font_bytes_by_id.get(&bin_data_id) {
                            resolved = resolve_embedded_font_face_index(bytes, &font.name, None)
                                .map(|face_index| (bin_data_id, None, face_index));
                        }
                    }
                }
                if resolved.is_none() {
                    if let Some(substitute) = font
                        .subst_font
                        .as_ref()
                        .filter(|substitute| substitute.is_embedded)
                    {
                        if let Some(bin_data_id) = substitute.resolved_bin_data_id {
                            if let Some(bytes) = font_bytes_by_id.get(&bin_data_id) {
                                resolved = resolve_embedded_font_face_index(
                                    bytes,
                                    substitute.face.as_str(),
                                    None,
                                )
                                .map(|face_index| {
                                    (bin_data_id, Some(substitute.face.as_str()), face_index)
                                });
                            }
                        }
                    }
                }
                if let Some((bin_data_id, alternate_family, face_index)) = resolved {
                    resolved_fonts.push((
                        char_shape_id,
                        language_index,
                        font.name.as_str(),
                        alternate_family,
                        bin_data_id,
                        face_index,
                    ));
                }
            }
            let embedded_fonts = resolved_fonts
                .iter()
                .filter_map(
                    |&(
                        char_shape_id,
                        language_index,
                        family,
                        alternate_family,
                        bin_data_id,
                        face_index,
                    )| {
                        Some(EmbeddedFontFace {
                            char_shape_id,
                            language_index,
                            family,
                            alternate_family,
                            bytes: &font_bytes_by_id.get(&bin_data_id)?[..],
                            face_index,
                        })
                    },
                )
                .collect::<Vec<_>>();
            // 2020 호환 경로는 참조 장치를 보존한다. 2024 Print는 EMF를
            // 래스터 장치에서 재생하므로 최종 레이아웃 단위의 픽셀을 전달한다.
            let metafile_pixel = self.hangul2024_compat.then_some(
                self.dpi
                    / if profile == RenderProfile::Print {
                        crate::paint::metafile::HANCOM_2024_PRINT_DEVICE_DPI
                    } else {
                        crate::renderer::DEFAULT_DPI
                    },
            );
            let paint_fonts = supplied_fonts.unwrap_or(&self.metafile_fonts);
            let mut builder = LayerBuilder::new(profile)
                .with_layout_dpi(self.dpi)
                .with_metafile_fonts(&if profile == RenderProfile::Print
                    && (crate::paint::metafile::has_wmf(&tree.root)
                        || crate::paint::text_shadow::needs_font_metrics(&tree.root)
                        || crate::paint::dot_leader::needs_font_program(&tree.root))
                {
                    metafile_fonts::with_document_fonts(
                        paint_fonts,
                        &self.document,
                        &self.embedded_font_cache,
                    )
                } else {
                    paint_fonts.clone()
                })
                .with_metafile_catalogue(
                    if !self.hangul2024_compat
                        && profile == RenderProfile::Print
                        && crate::paint::metafile::has_wmf(&tree.root)
                    {
                        metafile_resources::catalogue(&self.document, &self.pagination)
                    } else {
                        None
                    },
                )
                .with_metafile_device_pixel_width(metafile_pixel)
                .with_hancom2024_print_bitmap(self.hangul2024_compat)
                .with_print_png_rgb555(self.print_png_rgb555)
                .with_print_bmp_full_color(self.print_bmp_full_color)
                .with_print_jpeg_full_color(self.print_jpeg_full_color)
                .with_fill_only_hairline_picture_borders(
                    self.print_job_context
                        .as_ref()
                        .is_some_and(|job| job.fill_only_hairline_picture_borders),
                )
                .with_output_options(output_options)
                .with_bin_data_epoch(self.bin_data_epoch)
                .with_prior_print_solid_fill(prior_print_solid_fill)
                .with_prior_print_alpha_order(prior_print_alpha_order)
                .with_hangul2024_print(hangul2024_print)
                .with_print_crop_marks(self.document.print_crop_marks())
                .with_print_zoom(self.document.print_zoom())
                .with_pdf_pictures(pdf_pictures);
            Ok(builder.build_with_print_footer(
                tree,
                &embedded_fonts,
                print_footer,
                Some(&self.image_resource_pool),
            ))
        })?;
        let layer_tree = Arc::new(layer_tree);
        if supplied_fonts.is_none() {
            self.page_layer_tree_cache.borrow_mut().insert_variant(
                idx,
                fingerprint,
                &layer_tree,
                layer_bytes(&layer_tree),
            );
        }
        Ok(layer_tree)
    }

    /// 바이너리 데이터를 0-based `bin_data_content` 인덱스로 반환한다.
    /// [Task #2263] 지연 로딩 도입으로 바이트를 빌려줄 수 없어 소유값을 반환한다.
    /// [#2550] 압축 해제 상한 초과(deflate bomb 포함)는 항목 없음과 같은 `None` 이다.
    pub fn get_bin_data(&self, index: usize) -> Option<Vec<u8>> {
        // 공개 계약은 소유 `Vec` 이다 — 호출부가 WASM 경계로 넘긴다.
        self.document.bin_data_content.get(index).and_then(|b| {
            b.data
                .load_limited(crate::model::bin_data::MAX_BIN_DATA_BYTES)
        })
    }

    /// [#3668] 직전 렌더에서 발생한 `LAYOUT_OVERFLOW_CELL` 줄 수를 읽고 리셋한다.
    /// 페이지 렌더 직후 호출하면 그 페이지 귀속 카운트가 된다.
    pub fn take_overflow_cell_lines(&self) -> u32 {
        self.layout_engine.take_overflow_cell_lines()
    }

    /// [#4515] 직전 렌더에서 발생한 최상위 표 y 겹침(`LAYOUT_TABLE_OVERLAP`) 목록을
    /// 읽고 리셋한다. 페이지 렌더 직후 호출하면 그 페이지 귀속 목록이 된다.
    pub fn take_table_overlaps(&self) -> Vec<crate::renderer::layout::LayoutTableOverlap> {
        self.layout_engine.take_table_overlaps()
    }

    /// Production SVG entry point. Screen-profile paint decisions are built once in
    /// `PageLayerTree` and replayed by the SVG backend, matching the Studio renderer boundary.
    pub fn render_page_svg_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.render_page_svg_layer_native(page_num)
    }

    /// Compatibility/diagnostic backend for comparing pre-paint SVG behavior during migration.
    /// Production routing must not call this function implicitly or through an environment flag.
    pub fn render_page_svg_legacy_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.require_portable_metrics()?;
        let tree = self.build_page_tree(page_num)?;
        let _overflows = self.layout_engine.take_overflows();
        let mut renderer = SvgRenderer::new();
        renderer.source_font_coverage = self.legacy_font_outlines.pua_coverage.clone();
        renderer.show_paragraph_marks = self.show_paragraph_marks;
        renderer.show_control_codes = self.show_control_codes;
        renderer.debug_overlay = self.debug_overlay;
        renderer.annotate_metric_font = self.annotate_metric_font;
        renderer.render_tree(&tree);
        Ok(renderer.output().to_string())
    }

    pub fn render_page_svg_layer_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.render_page_svg_layer_with_profile_native(page_num, RenderProfile::Screen)
    }

    pub fn render_page_svg_layer_with_profile_native(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<String, HwpError> {
        let layer_tree = self.build_page_layer_tree_shared_with_profile(page_num, profile)?;
        self.render_layer_tree_svg(&layer_tree)
    }

    fn render_layer_tree_svg(&self, layer_tree: &PageLayerTree) -> Result<String, HwpError> {
        let coverage = self.legacy_font_outlines.pua_coverage.clone();
        self.render_layer_tree_svg_with_limit(layer_tree, coverage, None, false)
    }

    /// 호환 PDF의 중간 SVG. 화면과 잉크는 같고 낱말 사이 공백을 글자층에 남긴다.
    #[cfg(not(target_arch = "wasm32"))]
    fn render_layer_tree_svg_for_pdf(
        &self,
        layer_tree: &PageLayerTree,
        coverage: &crate::renderer::pua_glyph::FontCoverage,
    ) -> Result<String, HwpError> {
        self.render_layer_tree_svg_with_limit(layer_tree, coverage.clone(), None, true)
    }

    pub(crate) fn render_page_svg_bounded(
        &self,
        page: u32,
        maximum: usize,
        reservation: std::sync::Arc<dyn crate::storage::Reservation>,
    ) -> Result<String, HwpError> {
        let tree = self.build_page_layer_tree_shared_with_profile(page, RenderProfile::Screen)?;
        let coverage = self.legacy_font_outlines.pua_coverage.clone();
        self.render_layer_tree_svg_with_limit(&tree, coverage, Some((maximum, reservation)), false)
    }

    fn render_layer_tree_svg_with_limit(
        &self,
        layer_tree: &PageLayerTree,
        coverage: crate::renderer::pua_glyph::FontCoverage,
        limit: Option<(usize, std::sync::Arc<dyn crate::storage::Reservation>)>,
        pdf_text_layer: bool,
    ) -> Result<String, HwpError> {
        let profile = layer_tree.profile;

        let mut renderer = SvgLayerRenderer::new();
        renderer.inner_mut().source_font_coverage = coverage;
        let embedded_fonts = self.collect_embedded_font_bytes_by_name();
        for (family, bytes) in &embedded_fonts {
            let svg = renderer.inner_mut();
            let _registration = svg.source_font_coverage.register(family, bytes, 0);
            #[cfg(target_arch = "wasm32")]
            if _registration.is_ok()
                && crate::renderer::equation::hancom_glyphs::source_family(family).is_some()
            {
                svg.embedded_equation_fonts.insert(family.clone());
            }
        }
        if let Some((maximum, reservation)) = limit {
            renderer.inner_mut().bound_output(maximum, reservation);
        }
        // WASM에서도 문서 내장 face 사용량을 수집한다. 실제 CSS 생성은 아래의
        // embedded-only 경로가 담당하므로 시스템 font file I/O는 발생하지 않는다.
        renderer.inner_mut().font_embed_mode = crate::renderer::svg::FontEmbedMode::Style;
        renderer.inner_mut().annotate_metric_font = self.annotate_metric_font;
        renderer.inner_mut().pdf_text_layer = pdf_text_layer;
        renderer.render_page(layer_tree)?;

        // [#2524/#3126] print/profile SVG도 브라우저가 문서 내장 폰트를 직접
        // 해석할 수 있게 원본 font bytes를 data URI로 포함한다. Layer SVG가
        // TextRun fallback을 재생하더라도 Blink에서 두부(□)가 되지 않는다.
        let style_css = crate::renderer::svg::embedded_font_style_from_sources(
            renderer.inner(),
            &embedded_fonts,
        );
        if !style_css.is_empty() {
            let insert = crate::renderer::svg::svg_font_style_element(&style_css);
            renderer.inner_mut().insert_output_style(&insert);
        }
        let mut svg = renderer.inner_mut().take_checked_output()?;
        if !profile.shows_editor_visuals() {
            let links = self
                .hyperlinks_in_layer_tree(&layer_tree)?
                .into_iter()
                .map(|link| crate::renderer::hyperlinks::PdfLink {
                    uri: link.uri,
                    rect: link.rect,
                })
                .collect::<Vec<_>>();
            crate::renderer::hyperlinks::append_svg_links(&mut svg, &links);
        }
        Ok(svg)
    }

    /// PDF export for one page, implemented as the current compatibility path:
    /// SVG render output -> svg2pdf.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_page_pdf_native(&self, page_num: u32) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_native(&[page_num])
    }

    /// PDF export for an explicit 0-based page selection.
    ///
    /// This keeps PDF as a native/export API surface rather than a WASM render path.
    /// The implementation intentionally reuses the SVG compatibility output until a
    /// direct/vector PDF backend is introduced.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_pages_pdf_native(&self, page_nums: &[u32]) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_native_with_options(
            page_nums,
            &crate::renderer::pdf::PdfExportOptions::default(),
        )
    }

    /// PDF export for an explicit 0-based page selection with font options.
    ///
    /// [#7076] 프로필을 안 받는 이 갈래도 **`Print`** 로 그린다 — PDF 는 인쇄 등가
    /// 출력이다. 종전에는 `render_page_svg_native`(= layer 경로 `Screen`)를 불러
    /// `#3375` 의 `editor_only` 억제가 스위치 미점화로 무력했고, 값 없는 누름틀
    /// 안내문이 공식 별지 서식의 빈칸에 그대로 인쇄됐다. 바로 아래 direct 백엔드
    /// (`render_pages_pdf_direct_native*`)는 처음부터 모든 층이 `Print` 였다 —
    /// 두 백엔드의 계약을 같게 맞춘다. 화면용 PDF 가 필요하면
    /// `render_pages_pdf_native_with_profile_and_options` 에 `Screen` 을 명시한다.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_pages_pdf_native_with_options(
        &self,
        page_nums: &[u32],
        options: &crate::renderer::pdf::PdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_native_with_profile_and_options(
            page_nums,
            RenderProfile::Print,
            options,
        )
    }

    /// PDF export using the layered SVG compatibility path for an explicit output profile.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_pages_pdf_native_with_profile_and_options(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::PdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_native_with_report(page_nums, profile, options)
            .map(|export| export.bytes)
    }

    /// SVG compatibility PDF and the outcome of each requested page.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_pages_pdf_native_with_report(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::PdfExportOptions,
    ) -> Result<crate::renderer::pdf::SvgPdfExport, HwpError> {
        self.render_pages_pdf_native_with_fontdb(page_nums, profile, options, None)
    }

    /// Export selected pages with a caller-owned reusable font inventory.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_pages_pdf_native_with_context(
        &self,
        page_nums: &[u32],
        context: &crate::renderer::pdf::PdfExportContext,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_native_with_fontdb(
            page_nums,
            RenderProfile::Print,
            context.options(),
            Some(context.fontdb()),
        )
        .map(|export| export.bytes)
    }

    /// #6757. 준비 관측에는 PDF가 없고, 완료 관측은 반환한 PDF의 SHA-256에 결속된다.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn observe_pdf_fonts_native(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::PdfExportOptions,
        prepare: bool,
    ) -> Result<(Option<Vec<u8>>, serde_json::Value), HwpError> {
        use crate::renderer::pdf::{self, font_observation::Observer};
        if page_nums.is_empty() || !options.embed_text {
            return Err(HwpError::RenderError(
                "글꼴 관측에는 호환 PDF의 텍스트 임베딩이 필요합니다.".into(),
            ));
        }
        let traces = page_nums
            .iter()
            .map(|&page| self.pdf_layout_trace(page, profile))
            .collect::<Result<Vec<_>, _>>()?;
        let mut observer = Observer::new(traces);
        let context = pdf::PdfExportContext::new(options.clone());
        let mut coverage = self.legacy_font_outlines.pua_coverage.clone();
        pdf::register_legacy_equation_face(context.fontdb(), &mut coverage);
        let mut svgs = Vec::with_capacity(page_nums.len());
        let mut links = Vec::with_capacity(page_nums.len());
        let mut destinations = Vec::with_capacity(page_nums.len());
        for &page in page_nums {
            let tree = self.build_page_layer_tree_shared_with_profile(page, profile)?;
            svgs.push(self.render_layer_tree_svg_for_pdf(&tree, &coverage)?);
            if !prepare {
                links.push(self.pdf_links_in_layer_tree(&tree)?);
                destinations.push(self.bookmarks_in_layer_tree(&tree)?);
            }
        }
        let bytes = if prepare {
            observer
                .prepare(&svgs, &context)
                .map_err(HwpError::RenderError)?;
            None
        } else {
            let export = pdf::svgs_to_pdf_annotations_impl(
                &svgs,
                &links,
                options,
                pdf::svg2pdf_to_chunk,
                &destinations,
                &self.pdf_outline_for_pages(page_nums),
                Some(context.fontdb()),
                Some(&mut observer),
            )
            .map_err(HwpError::RenderError)?;
            Some(export.bytes)
        };
        let result = observer
            .finish(bytes.as_deref())
            .map_err(HwpError::RenderError)?;
        Ok((bytes, result))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn render_pages_pdf_native_with_fontdb(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::PdfExportOptions,
        fontdb: Option<&std::sync::Arc<usvg::fontdb::Database>>,
    ) -> Result<crate::renderer::pdf::SvgPdfExport, HwpError> {
        if page_nums.is_empty() {
            return Err(HwpError::RenderError(
                "PDF export requires at least one page".to_string(),
            ));
        }

        use crate::renderer::pdf::{SvgPdfPages, PDF_FONT_SNAPSHOT_BYTES};

        // Validate the entire selection before starting PDF conversion.
        for &page in page_nums {
            self.find_page(page)?;
        }

        let mut pages = SvgPdfPages::new(page_nums.len(), options, fontdb);
        // 중간 SVG와 PDF 변환이 같은 글꼴 모음에서 구형 수식 글리프를 고른다.
        let mut coverage = self.legacy_font_outlines.pua_coverage.clone();
        crate::renderer::pdf::register_legacy_equation_face(pages.fontdb(), &mut coverage);
        // Keep the working set of short or reordered selections available for reuse.
        let one_pass =
            page_nums.len() >= 64 && page_nums.windows(2).all(|pair| pair[0] + 1 == pair[1]);
        // Avoid concurrent file-backed font copies until a font is cached.
        if one_pass && !options.font_paths.is_empty() {
            pages.enable_text_workers();
        }
        let mut released = 0usize;
        let mut page_links = Vec::with_capacity(page_nums.len());
        let mut destinations = Vec::with_capacity(page_nums.len());
        for &page_num in page_nums {
            let tree = self.build_page_layer_tree_shared_with_profile(page_num, profile)?;
            // Print may consult the previous tree for paint order. Release it only
            // after building its successor, without invalidating page generations.
            let before = released;
            if one_pass && page_num != page_nums[0] {
                let previous = (page_num - 1) as usize;
                released = released
                    .saturating_add(self.page_tree_cache.borrow_mut().evict_bytes(previous));
                released = released.saturating_add(
                    self.page_layer_tree_cache
                        .borrow_mut()
                        .evict_bytes(previous),
                );
            }
            // Offer a single snapshot only once the evictions cover its cost.
            let snapshot_font =
                before < PDF_FONT_SNAPSHOT_BYTES && released >= PDF_FONT_SNAPSHOT_BYTES;
            let svg = self.render_layer_tree_svg_for_pdf(&tree, &coverage)?;
            destinations.push(self.bookmarks_in_layer_tree(&tree)?);
            page_links.push(self.pdf_links_in_layer_tree(&tree)?);
            drop(tree);
            pages
                .queue_document_page(svg, snapshot_font)
                .map_err(HwpError::RenderError)?;
        }
        let outline = self.pdf_outline_for_pages(page_nums);
        pages
            .finish(&page_links, &destinations, &outline)
            .map_err(HwpError::RenderError)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn pdf_outline_for_pages(
        &self,
        page_nums: &[u32],
    ) -> Vec<crate::renderer::pdf::PdfOutlineEntry> {
        let mut first_selection = std::collections::HashMap::new();
        for (index, &page) in page_nums.iter().enumerate() {
            first_selection.entry(page).or_insert(index);
        }
        self.outline_navigation()
            .outline
            .into_iter()
            .map(|entry| {
                let request_index = entry
                    .page
                    .checked_sub(1)
                    .and_then(|page| first_selection.get(&page).copied());
                let title = format!("{} {}", entry.number, entry.title)
                    .trim()
                    .to_owned();
                crate::renderer::pdf::PdfOutlineEntry {
                    title,
                    level: entry.level,
                    request_index,
                    #[cfg(feature = "native-skia")]
                    section: entry.section,
                    #[cfg(feature = "native-skia")]
                    paragraph: entry.paragraph,
                    #[cfg(feature = "native-skia")]
                    cell_path: entry.cell.map(|cell| {
                        cell.cell_path
                            .into_iter()
                            .map(|step| (step.control_index, step.cell_index, step.cell_para_index))
                            .collect()
                    }),
                }
            })
            .collect()
    }

    /// PDF export for the full document.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_document_pdf_native(&self) -> Result<Vec<u8>, HwpError> {
        let pages: Vec<u32> = (0..self.page_count()).collect();
        self.render_pages_pdf_native(&pages)
    }

    /// PDF export for the full document with font options.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_document_pdf_native_with_options(
        &self,
        options: &crate::renderer::pdf::PdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        let pages: Vec<u32> = (0..self.page_count()).collect();
        self.render_pages_pdf_native_with_options(&pages, options)
    }

    /// Direct PageLayerTree PDF export for one page.
    ///
    /// This opt-in backend requires `native-skia`. The default print profile
    /// excludes editor-only overlays from exported documents.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_pdf_direct_native(&self, page_num: u32) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_direct_native(&[page_num])
    }

    /// Direct PageLayerTree PDF export for an explicit 0-based page selection.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_pages_pdf_direct_native(&self, page_nums: &[u32]) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_direct_native_with_profile_and_options(
            page_nums,
            RenderProfile::Print,
            &crate::renderer::pdf::DirectPdfExportOptions::default(),
        )
    }

    /// Direct PageLayerTree PDF export with native Skia recording options.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_pages_pdf_direct_native_with_options(
        &self,
        page_nums: &[u32],
        options: &crate::renderer::pdf::DirectPdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_direct_native_with_profile_and_options(
            page_nums,
            RenderProfile::Print,
            options,
        )
    }

    /// Direct PageLayerTree PDF export with an explicit output profile.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_pages_pdf_direct_native_with_profile_and_options(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::DirectPdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_pages_pdf_direct_with_source_diagnostic(
            page_nums,
            profile,
            options,
            |_, _, error| error,
            |failure| HwpError::RenderError(failure.to_string()),
        )
    }

    /// Direct PDF export with structured source-page diagnostics.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_pages_pdf_direct_native_with_diagnostics(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::DirectPdfExportOptions,
    ) -> Result<Vec<u8>, crate::renderer::pdf::DirectPdfFailure> {
        use crate::renderer::pdf::{DirectPdfFailure, DirectPdfFailureStage};
        self.render_pages_pdf_direct_with_source_diagnostic(
            page_nums,
            profile,
            options,
            |index, page, error| {
                DirectPdfFailure::new(DirectPdfFailureStage::LayerTree, error.to_string())
                    .with_page(index, Some(page))
            },
            std::convert::identity,
        )
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    fn render_pages_pdf_direct_with_source_diagnostic<E>(
        &self,
        page_nums: &[u32],
        profile: RenderProfile,
        options: &crate::renderer::pdf::DirectPdfExportOptions,
        page_error: impl Fn(usize, u32, HwpError) -> E,
        export_error: impl Fn(crate::renderer::pdf::DirectPdfFailure) -> E,
    ) -> Result<Vec<u8>, E> {
        let mut layer_trees = Vec::with_capacity(page_nums.len());
        let mut page_links = Vec::with_capacity(page_nums.len());
        let mut destinations = Vec::with_capacity(page_nums.len());
        let mut tags = options
            .wants_tags()
            .then(|| super::page_text::PdfStructureBuilder::new(self, profile));
        for (index, &page_num) in page_nums.iter().enumerate() {
            let prepare_error = |error| page_error(index, page_num, error);
            let tree = self
                .build_page_layer_tree_for_direct_pdf(page_num, profile)
                .map_err(prepare_error)?;
            destinations.push(self.bookmarks_in_layer_tree(&tree).map_err(prepare_error)?);
            let links = self.pdf_links_in_layer_tree(&tree).map_err(prepare_error)?;
            if let Some(tags) = &mut tags {
                tags.page(page_num, &links).map_err(prepare_error)?;
            }
            page_links.push(links);
            layer_trees.push(tree);
        }
        let outline = self.pdf_outline_for_pages(page_nums);
        let structure = tags.map(|tags| {
            let structure = tags.finish(&outline, &destinations);
            let omitted = &structure.omissions;
            if options.pdf_ua {
                // 빠진 것이 있으면 기록기가 이유를 모아 거절한다.
                return structure;
            }
            if omitted.undescribed > 0 {
                eprintln!(
                    "경고: 설명이 없는 그림·수식 등 {}개에는 PDF 태그를 붙이지 못했습니다.",
                    omitted.undescribed
                );
            }
            if omitted.limited_pages > 0 {
                eprintln!(
                    "경고: 내용이 너무 많은 {}쪽은 PDF 태그가 일부 빠졌습니다.",
                    omitted.limited_pages
                );
            }
            structure
        });
        crate::renderer::pdf::layer_trees_to_pdf_with_document_navigation(
            &layer_trees,
            &page_links,
            crate::renderer::pdf::DirectPdfNavigation {
                destinations: &destinations,
                outline: &outline,
                source_pages: page_nums,
                structure: structure.as_ref(),
            },
            options,
        )
        .map_err(export_error)
    }

    /// Direct PageLayerTree PDF export for the full document.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_document_pdf_direct_native(&self) -> Result<Vec<u8>, HwpError> {
        self.render_document_pdf_direct_native_with_options(
            &crate::renderer::pdf::DirectPdfExportOptions::default(),
        )
    }

    /// Direct PageLayerTree PDF export for the full document with recording options.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_document_pdf_direct_native_with_options(
        &self,
        options: &crate::renderer::pdf::DirectPdfExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        let pages: Vec<u32> = (0..self.page_count()).collect();
        self.render_pages_pdf_direct_native_with_options(&pages, options)
    }

    /// [#2524] 문서 임베디드(BinData) 폰트를 face명 → 원본 bytes 로 수집한다.
    ///
    /// SVG `@font-face` 직접 임베딩용. 미설치 임베디드 폰트(bitmap 등)가
    /// `local()` 폴백으로 chrome 두부가 되던 문제 해소. 동일 face 명이 여러
    /// 언어 슬롯에 있으면 첫 항목만 담는다.
    fn collect_embedded_font_bytes_by_name(&self) -> std::collections::HashMap<String, Arc<[u8]>> {
        let mut ids = Vec::new();
        let mut name_id: Vec<(String, u16)> = Vec::new();
        for fonts in &self.document.doc_info.font_faces {
            for font in fonts {
                if font.is_embedded {
                    if let Some(id) = font.resolved_bin_data_id {
                        ids.push(id);
                        name_id.push((font.name.clone(), id));
                    }
                }
            }
        }
        if ids.is_empty() {
            return std::collections::HashMap::new();
        }
        let bytes_by_id = self.embedded_font_cache.load_bounded(
            &self.document.bin_data_content,
            &ids,
            MAX_EMBEDDED_FONT_BYTES,
            MAX_EMBEDDED_FONT_BYTES_PER_PAGE,
        );
        let mut map = std::collections::HashMap::new();
        // CSS와 글리프 검사 모두 수식 face 이름의 대소문자를 구별하지 않는다.
        // 이름이 겹치면 문서 순서상 첫 프로그램을 두 경로에서 함께 사용한다.
        #[cfg(target_arch = "wasm32")]
        let mut equation_families = std::collections::HashSet::new();
        for (name, id) in name_id {
            if let Some(bytes) = bytes_by_id.get(&id) {
                #[cfg(target_arch = "wasm32")]
                if let Some(key) = crate::renderer::equation::hancom_glyphs::source_family(&name) {
                    if !equation_families.insert(key) {
                        continue;
                    }
                }
                map.entry(name).or_insert_with(|| bytes.clone());
            }
        }
        map
    }

    /// SVG 렌더링 (폰트 임베딩 옵션 포함)
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_page_svg_with_fonts(
        &self,
        page_num: u32,
        font_embed_mode: crate::renderer::svg::FontEmbedMode,
        font_paths: &[std::path::PathBuf],
    ) -> Result<String, HwpError> {
        self.render_page_svg_with_fonts_and_profile(
            page_num,
            font_embed_mode,
            font_paths,
            RenderProfile::Screen,
        )
    }

    /// 글꼴을 공급하면서 출력 프로필에 따른 편집 전용 표시를 판정한다.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_page_svg_with_fonts_and_profile(
        &self,
        page_num: u32,
        font_embed_mode: crate::renderer::svg::FontEmbedMode,
        font_paths: &[std::path::PathBuf],
        profile: RenderProfile,
    ) -> Result<String, HwpError> {
        let tree = self.build_page_layer_tree_shared_with_profile(page_num, profile)?;
        let mut renderer = SvgLayerRenderer::new();
        renderer.inner_mut().source_font_coverage = self.legacy_font_outlines.pua_coverage.clone();
        let embedded_fonts = self.collect_embedded_font_bytes_by_name();
        for (family, bytes) in &embedded_fonts {
            let _ = renderer
                .inner_mut()
                .source_font_coverage
                .register(family, bytes, 0);
        }
        renderer.inner_mut().font_embed_mode = font_embed_mode;
        renderer.inner_mut().font_paths = font_paths.to_vec();
        renderer.inner_mut().annotate_metric_font = self.annotate_metric_font;
        renderer.render_page(&tree)?;

        // 폰트 임베딩 후처리
        let mut svg = renderer.output().to_string();
        if font_embed_mode != crate::renderer::svg::FontEmbedMode::None {
            // [#2524] 문서 임베디드(BinData) 폰트를 face명 → bytes 로 수집해
            // @font-face 직접 임베딩에 쓴다(미설치 임베디드 폰트 chrome 두부 해소).
            let style_css = crate::renderer::svg::font_style_from_sources(
                renderer.inner(),
                font_paths,
                &embedded_fonts,
            );
            if !style_css.is_empty() {
                // <svg ...> 직후에 <style> 삽입
                if let Some(pos) = svg.find('>') {
                    let insert = crate::renderer::svg::svg_font_style_element(&style_css);
                    svg.insert_str(pos + 1, &insert);
                }
            }
        }
        Ok(svg)
    }

    /// HTML 렌더링 (네이티브 에러 타입)
    pub fn render_page_html_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.require_portable_metrics()?;
        let tree = self.build_page_tree(page_num)?;
        let _overflows = self.layout_engine.take_overflows();
        let mut renderer = HtmlRenderer::new();
        renderer.show_paragraph_marks = self.show_paragraph_marks;
        renderer.show_control_codes = self.show_control_codes;
        renderer.render_tree(&tree);
        Ok(renderer.output().to_string())
    }

    /// Canvas 렌더링 (네이티브 에러 타입)
    pub fn render_page_canvas_native(&self, page_num: u32) -> Result<u32, HwpError> {
        let tree =
            self.build_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        let mut renderer = CanvasRenderer::new();
        renderer.render_page(&tree)?;
        Ok(renderer.command_count() as u32)
    }

    pub fn render_page_canvas_legacy_native(&self, page_num: u32) -> Result<u32, HwpError> {
        self.require_portable_metrics()?;
        let tree = self.build_page_tree(page_num)?;
        let _overflows = self.layout_engine.take_overflows();
        let mut renderer = CanvasRenderer::new();
        renderer.render_tree(&tree);
        Ok(renderer.command_count() as u32)
    }

    pub fn get_viewport_page_font_families_native(
        &self,
        page_num: u32,
    ) -> Result<String, HwpError> {
        let tree =
            self.build_canvas_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        let fonts = crate::renderer::canvaskit_policy::collect_page_font_families(&tree);
        serde_json::to_string(&fonts).map_err(|error| HwpError::RenderError(error.to_string()))
    }

    pub fn get_canvaskit_replay_plan_native(
        &self,
        page_num: u32,
        mode: &str,
    ) -> Result<String, HwpError> {
        self.get_canvaskit_replay_plan_with_profile_native(page_num, mode, RenderProfile::Screen)
    }

    pub fn get_canvaskit_replay_plan_with_profile_native(
        &self,
        page_num: u32,
        mode: &str,
        profile: RenderProfile,
    ) -> Result<String, HwpError> {
        use crate::renderer::canvaskit_policy::{
            analyze_canvaskit_replay_plan, CanvasKitReplayMode,
        };

        let mode = CanvasKitReplayMode::from_str(mode).ok_or_else(|| {
            HwpError::RenderError(format!(
                "지원하지 않는 CanvasKit replay mode입니다: {mode}. allowed modes: default, compat"
            ))
        })?;
        let tree = self.build_page_layer_tree_shared_with_profile(page_num, profile)?;
        let plan = analyze_canvaskit_replay_plan(&tree, mode);
        serde_json::to_string(&plan).map_err(|error| {
            HwpError::RenderError(format!(
                "CanvasKit replay plan JSON 직렬화에 실패했습니다: {error}"
            ))
        })
    }

    pub fn get_canvaskit_document_preflight_native(
        &self,
        mode: &str,
        profile: RenderProfile,
    ) -> Result<String, HwpError> {
        use crate::renderer::canvaskit_policy::{
            analyze_canvaskit_document_pages, estimate_canvaskit_page_lowering_work,
            CanvasKitBoundedWorkCount, CanvasKitDocumentPreflightLimits, CanvasKitReplayMode,
        };

        let mode = CanvasKitReplayMode::from_str(mode).ok_or_else(|| {
            HwpError::RenderError(format!(
                "지원하지 않는 CanvasKit replay mode입니다: {mode}. allowed modes: default, compat"
            ))
        })?;
        let preflight = analyze_canvaskit_document_pages(
            self.page_count(),
            mode,
            profile,
            CanvasKitDocumentPreflightLimits::FIXED,
            |page_index, remaining_work_units| -> Result<_, HwpError> {
                let prelower_work = self.with_page_tree_cached(page_index, |tree| {
                    Ok(estimate_canvaskit_page_lowering_work(
                        tree,
                        remaining_work_units,
                    ))
                })?;
                let CanvasKitBoundedWorkCount::Complete(prelower_work_units) = prelower_work else {
                    return Ok(None);
                };
                let tree = self.build_page_layer_tree_shared_with_profile(page_index, profile)?;
                Ok(Some((tree, prelower_work_units)))
            },
        );
        serde_json::to_string(&preflight).map_err(|error| {
            HwpError::RenderError(format!(
                "CanvasKit document preflight JSON 직렬화에 실패했습니다: {error}"
            ))
        })
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_png_native(&self, page_num: u32) -> Result<Vec<u8>, HwpError> {
        use crate::renderer::layer_renderer::LayerRasterRenderer;
        use crate::renderer::skia::SkiaLayerRenderer;

        let layer_tree =
            self.build_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        SkiaLayerRenderer::new().render_png(&layer_tree)
    }

    /// PNG와 같은 조판·replay를 요청 픽셀 너비로 래스터화한다 (쪽 번호는 0부터).
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_pixels_native_at_width(
        &self,
        page_num: u32,
        width: u32,
        profile: RenderProfile,
        font_paths: &[std::path::PathBuf],
    ) -> Result<crate::renderer::raster_pixels::RasterPixels, HwpError> {
        let tree = self.build_page_layer_tree_shared_with_profile(page_num, profile)?;
        crate::renderer::skia::SkiaLayerRenderer::new()
            .with_font_paths(font_paths)
            .render_pixels_at_width(&tree, width, Default::default())
    }

    /// 사용자 지정 폰트 경로를 포함한 PNG 렌더링. SVG 의 `--font-path` 와 동일 패턴.
    /// ttfs 디렉토리의 한컴 전용 폰트 (HY견명조 등) 가 시스템 fontconfig 에 없을 때 사용.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_png_native_with_fonts(
        &self,
        page_num: u32,
        font_paths: &[std::path::PathBuf],
    ) -> Result<Vec<u8>, HwpError> {
        use crate::renderer::layer_renderer::LayerRasterRenderer;
        use crate::renderer::skia::SkiaLayerRenderer;

        let layer_tree =
            self.build_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        SkiaLayerRenderer::new()
            .with_font_paths(font_paths)
            .render_png(&layer_tree)
    }

    /// 옵션 (scale / max-dimension / VLM 프리셋 / font_paths) 적용 PNG 렌더링.
    /// AI 파이프라인 + VLM (Vision-Language Model) 연동 사용 사례용.
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_png_native_with_export_options(
        &self,
        page_num: u32,
        options: &PngExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        self.render_page_png_native_with_profile_and_export_options(
            page_num,
            RenderProfile::Screen,
            options,
        )
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    pub fn render_page_png_native_with_profile_and_export_options(
        &self,
        page_num: u32,
        profile: RenderProfile,
        options: &PngExportOptions,
    ) -> Result<Vec<u8>, HwpError> {
        super::png_export::NativePngExporter::new(profile, options.clone())
            .render_page(self, page_num)
    }
}

/// PNG 바이트에 pHYs chunk 를 삽입한다 (IHDR 직후, 첫 IDAT 직전).
/// pHYs chunk: 4-byte X ppm + 4-byte Y ppm + 1-byte unit(1=meter).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn inject_png_phys(png: Vec<u8>, dpi: f64) -> Vec<u8> {
    const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    const IHDR_DATA_LEN: usize = 13;

    let ppm = (dpi / 0.0254).round() as u32;
    if png.len() < 8 || png[..8] != PNG_SIGNATURE {
        return png;
    }
    let pos = 8; // signature 이후
    if pos + 8 > png.len() {
        return png;
    }
    let ihdr_len =
        u32::from_be_bytes([png[pos], png[pos + 1], png[pos + 2], png[pos + 3]]) as usize;
    if ihdr_len != IHDR_DATA_LEN || &png[pos + 4..pos + 8] != b"IHDR" {
        return png;
    }
    let Some(ihdr_end) = pos.checked_add(4 + 4 + ihdr_len + 4) else {
        return png;
    };
    if ihdr_end > png.len() {
        return png;
    }

    // pHYs chunk 구성 (9 bytes data)
    let mut phys_data = Vec::with_capacity(9);
    phys_data.extend_from_slice(&ppm.to_be_bytes()); // X pixels per unit
    phys_data.extend_from_slice(&ppm.to_be_bytes()); // Y pixels per unit
    phys_data.push(1); // unit = meter

    let phys_type = b"pHYs";
    let mut phys_chunk = Vec::with_capacity(4 + 4 + 9 + 4);
    phys_chunk.extend_from_slice(&(9u32).to_be_bytes()); // length
    phys_chunk.extend_from_slice(phys_type);
    phys_chunk.extend_from_slice(&phys_data);
    // CRC: type + data
    let mut crc_input = Vec::with_capacity(4 + 9);
    crc_input.extend_from_slice(phys_type);
    crc_input.extend_from_slice(&phys_data);
    let crc = png_crc32(&crc_input);
    phys_chunk.extend_from_slice(&crc.to_be_bytes());

    let mut result = Vec::with_capacity(png.len() + phys_chunk.len());
    result.extend_from_slice(&png[..ihdr_end]);
    result.extend_from_slice(&phys_chunk);
    result.extend_from_slice(&png[ihdr_end..]);
    result
}

#[cfg(not(target_arch = "wasm32"))]
fn png_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

/// PNG 내보내기 옵션 (export-png CLI / API 통합).
///
/// AI 파이프라인 + VLM (Vision-Language Model) 연동 사용 사례용.
/// `vlm_target` 프리셋 → `max_dimension` → `scale` 순으로 우선순위.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Default)]
pub struct PngExportOptions {
    /// 명시 배율 (scale). None 이면 max_dimension 기반 자동 계산.
    pub scale: Option<f64>,
    /// 한 변 최대 픽셀 (longest edge). VLM 입력 한도용.
    pub max_dimension: Option<i32>,
    /// VLM 프리셋. Claude / 향후 GPT-4V / Gemini / Qwen-VL / LLaVA 확장 (이슈 #613).
    pub vlm_target: Option<VlmTarget>,
    /// DPI 메타데이터. PNG pHYs chunk 에 기록. 실제 래스터 픽셀 수에 영향 없음.
    /// `scale` 미지정 시 `scale = dpi / 96.0` 자동 계산.
    pub dpi: Option<f64>,
    /// 사용자 지정 폰트 디렉토리 (ttfs 등). SVG 의 `--font-path` 와 동일.
    pub font_paths: Vec<std::path::PathBuf>,
}

/// VLM (Vision-Language Model) 입력 사양 프리셋.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VlmTarget {
    /// Claude Vision (Anthropic): longest edge ≤1568 px, ≤1.15 MP.
    Claude,
    /// GPT-4V low detail (OpenAI): 512×512 고정.
    Gpt4vLow,
    /// GPT-4V high detail (OpenAI): 768×2000 tile 기반.
    Gpt4vHigh,
    /// Gemini (Google): longest edge ≤3072 px.
    Gemini,
    /// Qwen-VL (Alibaba): longest edge ≤2240 px, 28×28 patch 기반.
    QwenVl,
    /// LLaVA / 기타 OSS (CLIP backbone): longest edge ≤672 px.
    Llava,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl VlmTarget {
    /// (longest_edge, max_pixels) 한도 반환.
    pub fn constraints(&self) -> (i32, u64) {
        match self {
            VlmTarget::Claude => (1568, 1_150_000),
            VlmTarget::Gpt4vLow => (512, 262_144),
            VlmTarget::Gpt4vHigh => (2000, 1_536_000),
            VlmTarget::Gemini => (3072, 9_437_184),
            VlmTarget::QwenVl => (2240, 5_017_600),
            VlmTarget::Llava => (672, 451_584),
        }
    }

    /// CLI 옵션 문자열 → VlmTarget 변환.
    /// 하이픈/밑줄 정규화 후 매칭. `gpt4v`/`qwen` 등 축약 별칭도 허용.
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().replace('-', "_").as_str() {
            "claude" => Some(VlmTarget::Claude),
            "gpt4v_low" => Some(VlmTarget::Gpt4vLow),
            "gpt4v_high" | "gpt4v" => Some(VlmTarget::Gpt4vHigh),
            "gemini" => Some(VlmTarget::Gemini),
            "qwen_vl" | "qwen" => Some(VlmTarget::QwenVl),
            "llava" => Some(VlmTarget::Llava),
            _ => None,
        }
    }

    pub fn all_names() -> &'static str {
        "claude, gpt4v-low, gpt4v-high (또는 gpt4v), gemini, qwen-vl (또는 qwen), llava"
    }
}

impl DocumentCore {
    pub fn get_page_layer_tree_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.get_page_layer_tree_with_profile_native(page_num, RenderProfile::Screen)
    }

    pub fn get_page_layer_tree_with_profile_native(
        &self,
        page_num: u32,
        profile: RenderProfile,
    ) -> Result<String, HwpError> {
        self.get_page_layer_tree_with_options_native(
            page_num,
            profile,
            crate::paint::LayerJsonOptions::default(),
        )
    }

    /// [Task #3315] `options` 로 그림 base64 생략을 켤 수 있는 레이어 트리 JSON.
    ///
    /// 생략본과 종전 JSON 은 **서로 다른 캐시 변형**이다 — 같은 슬롯을 쓰면 한쪽 소비자가
    /// 다른 쪽 모양을 받는다. 그래서 아래 지문에 생략 여부를 함께 접는다.
    pub fn get_page_layer_tree_with_options_native(
        &self,
        page_num: u32,
        profile: RenderProfile,
        options: crate::paint::LayerJsonOptions,
    ) -> Result<String, HwpError> {
        self.require_portable_metrics()?;
        self.get_canvas_page_layer_tree_with_options_native(page_num, profile, options)
    }

    /// Geometry for the selected Canvas2D layout, not a portable export.
    pub fn get_canvas_page_layer_tree_with_options_native(
        &self,
        page_num: u32,
        profile: RenderProfile,
        options: crate::paint::LayerJsonOptions,
    ) -> Result<String, HwpError> {
        // [Task #2222] 직렬화 JSON 캐시 — 트리 캐시(#2227 with_page_tree_cached)가
        // 있어도 1MB 급 재직렬화가 renderPage 마다 렌더 비용과 맞먹게 반복된다
        // (주보 p2 실측: 15.2ms/회, JSON 1.05MB). 출력옵션 지문이 다르면 미스.
        let idx = page_num as usize;
        let fp = self.layer_output_options_fingerprint(profile, options);
        if let Some(json) = self.layer_tree_json_cache.borrow().get_variant(idx, fp) {
            return Ok(json);
        }
        let json = self
            .build_canvas_page_layer_tree_shared_with_profile(page_num, profile)?
            .to_json_with_options(options);
        self.layer_tree_json_cache
            .borrow_mut()
            .insert_variant(idx, fp, &json, json.len());
        Ok(json)
    }

    /// Only small, keyed Screen JSON entries participate in the Studio object cache.
    #[cfg(feature = "wasm-api")]
    pub(crate) fn screen_layer_tree_serial(&self, page: u32, omit_font_bytes: bool) -> Option<u64> {
        let options = crate::paint::LayerJsonOptions {
            omit_image_bytes: true,
            omit_font_bytes,
        };
        let fp = self.layer_output_options_fingerprint(RenderProfile::Screen, options);
        self.layer_tree_json_cache
            .borrow()
            .variant_serial(page as usize, fp, 2 * 1024 * 1024)
    }

    /// [Task #2222] 레이어 출력옵션 5종과 profile의 비트 지문 — JSON 캐시 키.
    /// [Task #3315/#4969] 그림·font 바이트 생략 여부를 서로 다른 비트에 함께 접는다.
    fn layer_output_options_fingerprint(
        &self,
        profile: RenderProfile,
        options: crate::paint::LayerJsonOptions,
    ) -> u16 {
        u16::from(self.show_paragraph_marks)
            | (u16::from(self.show_control_codes) << 1)
            | (u16::from(self.show_transparent_borders) << 2)
            | (u16::from(self.clip_enabled) << 3)
            | (u16::from(self.debug_overlay) << 4)
            | layer_profile_bits(profile)
            | (u16::from(options.omit_image_bytes) << 7)
            | (u16::from(options.omit_font_bytes) << 8)
    }

    /// 페이지가 그리는 그림들의 신원 키만 작은 JSON 으로 반환한다 (Task #3315).
    ///
    /// `{"keys":["bin:0:1:src", ...]}` 형태이며, 등장 순서를 보존한다. 소비자는 이 목록을
    /// 서명으로 삼아 "그림이 그대로면 앞서 만든 디코드 결과를 재사용"할 수 있다 — 그러려고
    /// 수 MB 짜리 레이어 트리 JSON 을 다시 받아 정규식으로 훑을 이유가 없다.
    ///
    /// 안정된 신원이 없는 그림(`bin_data_id == 0`)은 목록에서 빠지는 대신 `null` 로 자리를
    /// 남기고 `cacheable:false`를 반환한다. 소비자는 이런 페이지의 prefetch 서명을 저장하지
    /// 않아야 하므로, 키를 만들 수 없는 합성 그림이 바뀌어도 이전 decode를 재사용하지 않는다.
    pub fn get_page_source_image_keys_native(&self, page_num: u32) -> Result<String, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        fn collect(node: &RenderNode, epoch: u32, out: &mut Vec<Option<String>>) {
            // LayerBuilder와 같은 pre-order/visibility 계약을 써야 compact API와 JSON의
            // 키 순서가 같다. Screen profile은 editor-only 노드도 표시한다.
            if !node.visible {
                return;
            }
            if let RenderNodeType::Image(image) = &node.node_type {
                if image.data.is_some() {
                    out.push(crate::paint::source_image_key(epoch, image));
                }
            }
            for child in &node.children {
                collect(child, epoch, out);
            }
        }

        let mut keys = Vec::new();
        self.with_page_tree_cached(page_num, |tree| {
            collect(&tree.root, self.bin_data_epoch, &mut keys);
            Ok(())
        })?;

        let cacheable = keys.iter().all(Option::is_some);
        let mut buf = format!("{{\"cacheable\":{cacheable},\"keys\":[");
        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                buf.push(',');
            }
            match key {
                Some(key) => {
                    buf.push('"');
                    buf.push_str(&crate::document_core::helpers::json_escape(key));
                    buf.push('"');
                }
                None => buf.push_str("null"),
            }
        }
        buf.push_str("]}");
        Ok(buf)
    }

    /// 그림 신원 키로 그 op 이 내보내는 바이트와 mime 을 되돌려준다 (Task #3315).
    ///
    /// `get_page_layer_tree_with_options_native` 가 base64 를 생략했을 때 소비자가 바이트를
    /// 받는 경로다. 반환값은 인라인 base64 가 담고 있던 것과 **같은 바이트여야** 하므로 변환은
    /// JSON 경로와 같은 `emitted_image_bytes` 를 쓴다 — 사본을 두면 두 경로가 갈라진다.
    ///
    /// 키의 epoch 가 현재 문서 세대와 다르면 `None` 이다. 스냅샷 복원처럼 id→바이트 대응이
    /// 깨지는 연산 뒤에 옛 키로 물어본 경우이므로, 낡은 바이트를 주는 대신 소비자가 트리를
    /// 다시 받게 한다.
    ///
    /// 세션에 삽입한 그림은 `load_shared()` 가 같은 할당을 돌려주지만(#3411), 파일에서 읽은
    /// `Loaded` 바이트는 여기서 한 벌 복사된다. 이 조회는 페이지의 그림이 바뀔 때만 불리므로
    /// 키 입력마다 도는 경로가 아니다.
    pub fn get_source_image_bytes_native(&self, key: &str) -> Option<(&'static str, Vec<u8>)> {
        let (epoch, bin_data_id, variant) = crate::paint::parse_source_image_key(key)?;
        if epoch != self.bin_data_epoch {
            return None;
        }
        let content =
            crate::renderer::layout::find_bin_data(&self.document.bin_data_content, bin_data_id)?;
        // [#2550] 상한 초과는 레이아웃이 이미 placeholder 로 그린 항목이라 바이트도 없다.
        let data = content
            .data
            .load_limited_shared(crate::model::bin_data::MAX_BIN_DATA_BYTES)?;
        let (mime, bytes) =
            crate::renderer::image_resolver::emitted_source_image_bytes(&data, variant);
        Some((mime, bytes.into_owned()))
    }

    /// Portable font resource key로 현재 document generation의 exact source bytes를 받는다.
    ///
    /// key의 길이·BLAKE3 digest와 registry owner를 다시 대조한다. 등록되지 않았거나 오래된
    /// key, 비정규 표기, 32 MiB 상한 초과는 모두 `None`으로 닫힌다.
    pub fn get_source_font_bytes_native(&self, key: &str) -> Option<Vec<u8>> {
        self.layout_engine
            .exact_font_source_bytes_for_resource_key(key)
            .map(|bytes| bytes.to_vec())
    }

    /// 본문(flow) 그림의 **배치 정보만** 작은 JSON 으로 반환한다 (Task #3315).
    ///
    /// studio 는 flow 그림을 DOM `<img>` 로 내보내려고 편집마다 전체 레이어 트리 JSON 을
    /// 받아 왔다(`getFlowImagePaintOps`). 그림 1장이 4.77MB 면 그 JSON 이 6.6MB 라, 경계
    /// 복사와 `JSON.parse` 만으로 키 입력당 20 ms 가 나갔다.
    ///
    /// 캐시로는 풀 수 없는 문제다 — 본문이 흐르면 그림 bbox 가 움직이므로 그림이 그대로여도
    /// 결과가 달라진다. 그래서 캐시가 아니라 **질의를 좁힌다**: 바이트를 빼고 bbox·clip·
    /// 효과·신원 키만 준다. 바이트는 `get_source_image_bytes_native(key)` 로 그림이 바뀔 때만
    /// 따로 받는다.
    ///
    /// `clip` 은 조상 `ClipRect` 를 교차해 접은 값이다. 소비자가 트리 없이도 같은 잘림을
    /// 재현할 수 있어야 하므로, 계보를 넘기는 대신 결과만 준다. 조상 clip 이 있으면 그것이
    /// bbox 를 줄이든 아니든 **언제나** 싣는다 — 무엇을 자를지는 소비자의 판정이고, 생산자가
    /// 그 판정을 복제하면 갈라진다. 조상 clip 이 아예 없으면 필드도 없다.
    ///
    /// 그림이 clip 과 전혀 겹치지 않으면 보이지 않으므로 목록에서 빠진다.
    ///
    /// `sourceImageKey` 를 낼 수 없는 그림(`bin_data_id == 0` 합성 그림)이 하나라도 있으면
    /// `cacheable:false` 다 — 소비자는 그 페이지에 한해 종전의 전체 트리 경로로 되돌아가야
    /// 한다. 키가 없으면 바이트를 받을 방법이 없기 때문이다.
    pub fn get_page_flow_image_ops_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.require_portable_metrics()?;
        self.get_canvas_page_flow_image_ops_native(page_num)
    }

    /// Canvas2D screen query using the currently selected layout.
    pub fn get_canvas_page_flow_image_ops_native(&self, page_num: u32) -> Result<String, HwpError> {
        use crate::paint::{
            paint_op_replay_plane_with_layer, LayerNode, LayerNodeKind, PaintOp, PaintReplayPlane,
        };
        use crate::renderer::render_tree::{BoundingBox, RenderLayerInfo};

        fn intersect(first: Option<BoundingBox>, second: BoundingBox) -> Option<BoundingBox> {
            let Some(first) = first else {
                return Some(second);
            };
            let left = first.x.max(second.x);
            let top = first.y.max(second.y);
            let right = (first.x + first.width).min(second.x + second.width);
            let bottom = (first.y + first.height).min(second.y + second.height);
            if right <= left || bottom <= top {
                return None;
            }
            Some(BoundingBox {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            })
        }

        fn write_bbox(buf: &mut String, bbox: BoundingBox) {
            let _ = write!(
                buf,
                "{{\"x\":{:.3},\"y\":{:.3},\"width\":{:.3},\"height\":{:.3}}}",
                bbox.x, bbox.y, bbox.width, bbox.height
            );
        }

        struct Collector {
            images: String,
            epoch: u32,
            cacheable: bool,
        }

        impl Collector {
            fn visit(
                &mut self,
                node: &LayerNode,
                inherited_layer: Option<RenderLayerInfo>,
                clip: Option<BoundingBox>,
            ) {
                let active_layer = node.layer.or(inherited_layer);
                match &node.kind {
                    LayerNodeKind::Group { children, .. } => {
                        for child in children {
                            self.visit(child, active_layer, clip);
                        }
                    }
                    LayerNodeKind::ClipPath { child, .. } => {
                        self.cacheable = false;
                        self.visit(child, active_layer, clip);
                    }
                    LayerNodeKind::ClipRect {
                        child,
                        clip: node_clip,
                        ..
                    } => {
                        // 교차가 비면 이 아래는 전부 보이지 않는다 — 내려가지 않는다.
                        if let Some(next) = intersect(clip, *node_clip) {
                            self.visit(child, active_layer, Some(next));
                        }
                    }
                    LayerNodeKind::Leaf { ops } => {
                        for op in ops {
                            let PaintOp::Image {
                                bbox,
                                image,
                                resolved,
                            } = op
                            else {
                                continue;
                            };
                            if paint_op_replay_plane_with_layer(op, active_layer)
                                != PaintReplayPlane::Flow
                            {
                                continue;
                            }
                            let Some(data) = image.data.as_deref() else {
                                continue;
                            };
                            // 보이는 영역이 없으면 소비자가 그릴 것도 없다. 교차 결과는 가시성
                            // 판정에만 쓰고, 직렬화에는 canonical 한 조상 clip 을 그대로 넘긴다.
                            let image_clip = if let Some(source_clip) = image.source_clip_bbox(bbox)
                            {
                                let Some(clip) = intersect(clip, source_clip) else {
                                    continue;
                                };
                                Some(clip)
                            } else {
                                clip
                            };
                            if intersect(image_clip, op.visual_bounds()).is_none() {
                                continue;
                            }
                            let key = crate::paint::resources::source_image_key_for_payload(
                                self.epoch,
                                image,
                                resolved.as_deref(),
                            );
                            if key.is_none() {
                                self.cacheable = false;
                            }
                            // [#7193] 그리는 자리는 틀에서 그림 안쪽 여백을 뺀 사각형이다.
                            self.write_image(
                                image.paint_bbox(bbox),
                                image.transformed_paint_bbox(bbox),
                                image_clip,
                                image.source_clip_path(bbox),
                                image,
                                resolved.as_deref(),
                                data,
                                key,
                            );
                        }
                    }
                }
            }

            fn write_image(
                &mut self,
                bbox: BoundingBox,
                paint_bbox: BoundingBox,
                clip: Option<BoundingBox>,
                source_clip_path: Option<[[f64; 2]; 4]>,
                image: &crate::renderer::render_tree::ImageNode,
                resolved: Option<&crate::paint::ResolvedImagePayload>,
                data: &[u8],
                key: Option<String>,
            ) {
                let buf = &mut self.images;
                if !buf.is_empty() {
                    buf.push(',');
                }
                buf.push_str("{\"bbox\":");
                write_bbox(buf, bbox);
                buf.push_str(",\"imagePaintBBox\":");
                write_bbox(buf, paint_bbox);
                if image.pre_rotation_ratio.is_some() || image.source_rect.is_some() {
                    buf.push_str(",\"paintBbox\":");
                    write_bbox(buf, paint_bbox);
                }
                // 조상 clip 이 있으면 **언제나** 싣는다. 교차한 값을 그대로 주고, 그것으로 무엇을
                // 할지는 소비자가 정한다.
                //
                // 이 자리에 "bbox 를 줄일 때만 싣기" 를 두면 소비자의 판정 조건을 흉내 내는
                // 것이고, 그 흉내는 이미 틀렸다 — 회전 그림은 clip 이 bbox 를 다 덮어도 wrapper
                // 로 모서리를 잘라야 한다(`page-renderer.ts` 의 `rotation !== 0` 분기). 생산자가
                // 소비자 조건을 복제하면 그 조건이 바뀔 때 두 생산자가 조용히 갈라진다.
                if let Some(clip) = clip {
                    buf.push_str(",\"clip\":");
                    write_bbox(buf, clip);
                }
                if let Some(path) = source_clip_path {
                    buf.push_str(",\"paintClipPath\":");
                    buf.push_str(&serde_json::to_string(&path).unwrap());
                }
                let mime = crate::renderer::image_resolver::emitted_image_mime(
                    data,
                    resolved,
                    crate::renderer::image_resolver::is_watermark_image(image),
                );
                let _ = write!(buf, ",\"mime\":\"{}\"", mime);
                match key {
                    Some(key) => {
                        let _ = write!(
                            buf,
                            ",\"sourceImageKey\":\"{}\"",
                            crate::document_core::helpers::json_escape(&key)
                        );
                    }
                    None => buf.push_str(",\"sourceImageKey\":null"),
                }
                if let Some(interpolate) = image
                    .data
                    .as_deref()
                    .and_then(crate::renderer::image_resolver::png_sampling::interpolation)
                {
                    let _ = write!(
                        buf,
                        ",\"imageInterpolation\":\"{}\"",
                        if interpolate { "linear" } else { "nearest" }
                    );
                }
                if let Some((left, top, right, bottom)) = image.crop {
                    let _ = write!(
                        buf,
                        ",\"crop\":{{\"left\":{},\"top\":{},\"right\":{},\"bottom\":{}}}",
                        left, top, right, bottom
                    );
                }
                if let Some((width, height)) = image.original_size_hu {
                    let _ = write!(buf, ",\"originalSizeHu\":[{},{}]", width, height);
                }
                let (effect, brightness, contrast) =
                    crate::renderer::image_resolver::resolved_image_effects(image, resolved);
                // 효과는 값으로 넘긴다 — CSS filter 조립은 studio 의 `composeImageFilter` 가
                // `web_canvas.rs::compose_image_filter` 와 맞춰 두었으므로 여기서 되풀이하지 않는다.
                let _ = write!(
                    buf,
                    ",\"effect\":\"{}\",\"brightness\":{},\"contrast\":{}",
                    match effect {
                        crate::model::image::ImageEffect::RealPic => "realPic",
                        crate::model::image::ImageEffect::GrayScale => "grayScale",
                        crate::model::image::ImageEffect::BlackWhite => "blackWhite",
                        crate::model::image::ImageEffect::Pattern8x8 => "pattern8x8",
                    },
                    brightness,
                    contrast
                );
                if matches!(
                    resolved.map(|payload| payload.kind),
                    Some(crate::paint::ResolvedImageKind::BakedWatermark)
                ) {
                    buf.push_str(",\"bakedWatermark\":true");
                }
                let _ = write!(
                    buf,
                    ",\"transform\":{{\"rotation\":{:.3},\"horzFlip\":{},\"vertFlip\":{}}}}}",
                    image.transform.rotation, image.transform.horz_flip, image.transform.vert_flip
                );
            }
        }

        let tree =
            self.build_canvas_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        let mut collector = Collector {
            images: String::new(),
            epoch: self.bin_data_epoch,
            cacheable: true,
        };
        collector.visit(&tree.root, None, None);

        Ok(format!(
            "{{\"cacheable\":{},\"images\":[{}]}}",
            collector.cacheable, collector.images
        ))
    }

    /// 페이지 overlay 이미지와 replay-plane summary만 작은 JSON으로 반환한다.
    ///
    /// Studio는 BehindText/InFrontOfText 그림 overlay 계산을 위해 전체 PageLayerTree JSON을
    /// 파싱할 필요가 없다. 특히 그림이 본문 layer에만 있는 페이지에서는 빈 overlay 배열과
    /// imageCount/rawSvgCount/flowImageCount/flowRawSvgCount/hasBehind/hasFront만
    /// 반환하여 입력 중 대용량 JSON 직렬화/파싱을 피한다.
    ///
    /// [#5763] `flowStaticOccluded` 는 flow 그림 밑에 불투명 채우기가 깔려 있어 flow-static
    /// 분리가 그림을 지우는 페이지 표시다 — 소비자는 이 값이 참이면 분리하지 않는다.
    pub fn get_page_overlay_images_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.require_portable_metrics()?;
        self.get_canvas_page_overlay_images_native(page_num)
    }

    /// Canvas2D screen query using the currently selected layout.
    pub fn get_canvas_page_overlay_images_native(&self, page_num: u32) -> Result<String, HwpError> {
        use crate::model::image::ImageEffect;
        use crate::model::shape::TextWrap;
        use crate::paint::{
            paint_op_replay_plane_with_layer, FlowStaticOcclusion, LayerNode, LayerNodeKind,
            PaintOp, PaintReplayPlane, ResolvedImageKind, ResolvedImagePayload,
        };
        use crate::renderer::render_tree::RenderLayerInfo;
        use crate::renderer::render_tree::{BoundingBox, ImageNode};

        fn effect_str(value: ImageEffect) -> &'static str {
            match value {
                ImageEffect::RealPic => "realPic",
                ImageEffect::GrayScale => "grayScale",
                ImageEffect::BlackWhite => "blackWhite",
                ImageEffect::Pattern8x8 => "pattern8x8",
            }
        }

        fn wrap_str(value: TextWrap) -> &'static str {
            match value {
                TextWrap::BehindText => "behindText",
                TextWrap::InFrontOfText => "inFrontOfText",
                _ => "flow",
            }
        }

        fn write_json_str(buf: &mut String, value: &str) {
            buf.push('"');
            buf.push_str(&crate::document_core::helpers::json_escape(value));
            buf.push('"');
        }

        fn write_bbox(buf: &mut String, bbox: BoundingBox) {
            let _ = write!(
                buf,
                "{{\"x\":{:.3},\"y\":{:.3},\"width\":{:.3},\"height\":{:.3}}}",
                bbox.x, bbox.y, bbox.width, bbox.height
            );
        }

        fn write_overlay_image(
            buf: &mut String,
            bbox: BoundingBox,
            image: &ImageNode,
            resolved: Option<&ResolvedImagePayload>,
            wrap: TextWrap,
        ) {
            if !buf.is_empty() {
                buf.push(',');
            }

            let mut mime = "application/octet-stream";
            // base64 인코딩은 emit 시점에 버퍼로 직접 흘린다 — 수 MB 중간 String 을
            // 만들지 않는다 (Task #3315).
            let mut image_bytes: Option<std::borrow::Cow<[u8]>> = None;
            let mut baked_watermark = false;
            if let Some(payload) = resolved {
                mime = payload.mime;
                image_bytes = Some(std::borrow::Cow::Borrowed(&payload.data[..]));
                baked_watermark = matches!(payload.kind, ResolvedImageKind::BakedWatermark);
            } else if let Some(data) = &image.data {
                let detected = crate::renderer::svg::detect_image_mime_type(data);
                let (final_mime, final_data): (&str, std::borrow::Cow<[u8]>) =
                    if detected == "image/x-pcx" {
                        match crate::renderer::svg::pcx_bytes_to_png_bytes(data) {
                            Some(png) => ("image/png", std::borrow::Cow::Owned(png)),
                            None => (detected, std::borrow::Cow::Borrowed(&data[..])),
                        }
                    } else if detected == "image/bmp" {
                        match crate::renderer::svg::bmp_bytes_to_png_bytes(data) {
                            Some(png) => ("image/png", std::borrow::Cow::Owned(png)),
                            None => (detected, std::borrow::Cow::Borrowed(&data[..])),
                        }
                    } else if detected == "image/tiff" {
                        match crate::renderer::svg::tiff_bytes_to_png_bytes(data) {
                            Some(png) => ("image/png", std::borrow::Cow::Owned(png)),
                            None => (detected, std::borrow::Cow::Borrowed(&data[..])),
                        }
                    } else if detected == "application/postscript" {
                        match crate::renderer::image_resolver::eps_renderable_bytes(data) {
                            Some((m, bytes)) => (m, std::borrow::Cow::Owned(bytes)),
                            None => (detected, std::borrow::Cow::Borrowed(&data[..])),
                        }
                    } else {
                        (detected, std::borrow::Cow::Borrowed(&data[..]))
                    };
                mime = final_mime;
                image_bytes = Some(final_data);
            }

            buf.push('{');
            buf.push_str("\"bbox\":");
            // [#7193] 그리는 자리 — 틀에서 그림 안쪽 여백을 뺀 사각형.
            write_bbox(buf, image.paint_bbox(&bbox));
            buf.push_str(",\"imagePaintBBox\":");
            write_bbox(
                buf,
                image
                    .transform
                    .effective_image_bbox(&image.paint_bbox(&bbox)),
            );
            buf.push_str(",\"mime\":");
            write_json_str(buf, mime);
            buf.push_str(",\"base64\":");
            crate::document_core::helpers::write_json_base64(
                buf,
                image_bytes.as_deref().unwrap_or(&[]),
            );
            buf.push_str(",\"effect\":");
            write_json_str(buf, effect_str(image.effect));
            let _ = write!(
                buf,
                ",\"brightness\":{},\"contrast\":{},\"wrap\":",
                image.brightness, image.contrast
            );
            write_json_str(buf, wrap_str(wrap));
            let opacity = image.opacity.clamp(0.0, 1.0);
            if opacity < 1.0 {
                let _ = write!(buf, ",\"opacity\":{:.6}", opacity);
            }

            if let Some((left, top, right, bottom)) = image.crop {
                let _ = write!(
                    buf,
                    ",\"crop\":{{\"left\":{},\"top\":{},\"right\":{},\"bottom\":{}}}",
                    left, top, right, bottom
                );
            }

            let attr = crate::model::image::ImageAttr {
                brightness: image.brightness,
                contrast: image.contrast,
                effect: image.effect,
                bin_data_id: image.bin_data_id,
                transparency: 0,
                external_path: None,
            };
            if let Some(preset) = attr.watermark_preset() {
                let _ = write!(buf, ",\"watermark\":{{\"preset\":\"{}\"}}", preset);
            }
            if baked_watermark {
                buf.push_str(",\"bakedWatermark\":true");
            }

            let _ = write!(
                buf,
                ",\"transform\":{{\"rotation\":{:.3},\"horzFlip\":{},\"vertFlip\":{}}}}}",
                image.transform.rotation, image.transform.horz_flip, image.transform.vert_flip
            );
        }

        #[allow(clippy::too_many_arguments)]
        fn collect(
            node: &LayerNode,
            behind: &mut String,
            front: &mut String,
            image_count: &mut usize,
            raw_svg_count: &mut usize,
            flow_image_count: &mut usize,
            flow_raw_svg_count: &mut usize,
            has_behind: &mut bool,
            has_front: &mut bool,
            occlusion: &mut FlowStaticOcclusion,
            page_background: &mut Option<(Option<String>, bool)>,
            inherited_layer: Option<RenderLayerInfo>,
        ) {
            let active_layer = node.layer.or(inherited_layer);
            match &node.kind {
                LayerNodeKind::Group { children, .. } => {
                    for child in children {
                        collect(
                            child,
                            behind,
                            front,
                            image_count,
                            raw_svg_count,
                            flow_image_count,
                            flow_raw_svg_count,
                            has_behind,
                            has_front,
                            occlusion,
                            page_background,
                            active_layer,
                        );
                    }
                }
                LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                    collect(
                        child,
                        behind,
                        front,
                        image_count,
                        raw_svg_count,
                        flow_image_count,
                        flow_raw_svg_count,
                        has_behind,
                        has_front,
                        occlusion,
                        page_background,
                        active_layer,
                    )
                }
                LayerNodeKind::Leaf { ops } => {
                    for op in ops {
                        let plane = paint_op_replay_plane_with_layer(op, active_layer);
                        match plane {
                            PaintReplayPlane::BehindText => *has_behind = true,
                            PaintReplayPlane::InFrontOfText => *has_front = true,
                            _ => {}
                        }
                        // [#5763] flow-static 분리 가능 여부는 paint 순서에 달렸다 —
                        // 여기서 순서대로 먹인다.
                        occlusion.observe(plane, op);
                        // [#5780] DOM flow 그림 갈래는 canvas 대신 DIV 라 Background
                        // plane 을 실을 자리가 없다 — 쪽 배경을 요약으로 넘겨 소비자가
                        // DIV 배경(단색) 또는 canvas 폴백(그라데이션/이미지)을 고른다.
                        if let PaintOp::PageBackground { background, .. } = op {
                            if page_background.is_none() {
                                let css = background
                                    .background_color
                                    .map(crate::document_core::helpers::color_ref_to_css);
                                let complex =
                                    background.gradient.is_some() || background.image.is_some();
                                *page_background = Some((css, complex));
                            }
                        }
                        match op {
                            PaintOp::Image {
                                bbox,
                                image,
                                resolved,
                            } => {
                                *image_count += 1;
                                match plane {
                                    PaintReplayPlane::BehindText => {
                                        write_overlay_image(
                                            behind,
                                            *bbox,
                                            image,
                                            resolved.as_deref(),
                                            TextWrap::BehindText,
                                        );
                                    }
                                    PaintReplayPlane::InFrontOfText => {
                                        write_overlay_image(
                                            front,
                                            *bbox,
                                            image,
                                            resolved.as_deref(),
                                            TextWrap::InFrontOfText,
                                        );
                                    }
                                    PaintReplayPlane::Flow | PaintReplayPlane::Background => {
                                        *flow_image_count += 1;
                                    }
                                }
                            }
                            // OLE/차트 미리보기 등은 RawSvg 로 emit 되며 web_canvas 의 draw_image
                            // 경로(IMAGE_CACHE 비동기 디코드)를 그대로 탄다. scheduleReRender 재시도
                            // 발화를 위해 별도 rawSvgCount 로 노출한다.
                            PaintOp::RawSvg { .. } => {
                                *raw_svg_count += 1;
                                if plane == PaintReplayPlane::Flow {
                                    *flow_raw_svg_count += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        let tree =
            self.build_canvas_page_layer_tree_shared_with_profile(page_num, RenderProfile::Screen)?;
        let mut behind = String::new();
        let mut front = String::new();
        let mut image_count = 0usize;
        let mut raw_svg_count = 0usize;
        let mut flow_image_count = 0usize;
        let mut flow_raw_svg_count = 0usize;
        let mut has_behind = false;
        let mut has_front = false;
        let mut occlusion = FlowStaticOcclusion::default();
        let mut page_background: Option<(Option<String>, bool)> = None;
        collect(
            &tree.root,
            &mut behind,
            &mut front,
            &mut image_count,
            &mut raw_svg_count,
            &mut flow_image_count,
            &mut flow_raw_svg_count,
            &mut has_behind,
            &mut has_front,
            &mut occlusion,
            &mut page_background,
            None,
        );

        // [#5780] 쪽 배경 요약: 단색이면 css 문자열, 그라데이션/이미지 배경이면
        // complex 플래그 — DOM flow 그림 갈래가 배경을 잃지 않게 한다.
        let (page_background_css, page_background_complex) = match &page_background {
            Some((css, complex)) => (css.clone(), *complex),
            None => (None, false),
        };
        let page_background_css_json = match &page_background_css {
            Some(css) => format!("\"{}\"", crate::document_core::helpers::json_escape(css)),
            None => "null".to_string(),
        };

        Ok(format!(
            "{{\"behind\":[{}],\"front\":[{}],\"imageCount\":{},\"rawSvgCount\":{},\"flowImageCount\":{},\"flowRawSvgCount\":{},\"flowStaticOccluded\":{},\"hasBehind\":{},\"hasFront\":{},\"pageBackgroundCss\":{},\"pageBackgroundComplex\":{}}}",
            behind,
            front,
            image_count,
            raw_svg_count,
            flow_image_count,
            flow_raw_svg_count,
            occlusion.occluded(),
            has_behind,
            has_front,
            page_background_css_json,
            page_background_complex
        ))
    }

    /// 페이지 정보 (네이티브 에러 타입)
    pub fn get_page_info_native(&self, page_num: u32) -> Result<String, HwpError> {
        let (page, _, _) = self.find_page(page_num)?;
        let mut json = String::new();
        self.write_page_info_json(page_num as usize, page, &mut json);
        Ok(json)
    }

    /// 모든 쪽을 구역 순서대로 방문한다. 매 쪽의 구역을 다시 탐색하지 않는다.
    pub fn get_all_page_info_native(&self) -> String {
        let mut json = String::from("[");
        for (index, page) in self
            .pagination
            .iter()
            .flat_map(|section| &section.pages)
            .enumerate()
        {
            if index > 0 {
                json.push(',');
            }
            self.write_page_info_json(index, page, &mut json);
        }
        json.push(']');
        json
    }

    fn write_page_info_json(
        &self,
        physical_index: usize,
        page_content: &PageContent,
        json: &mut String,
    ) {
        use crate::renderer::hwpunit_to_px;
        use crate::renderer::layout::page_border_rect;
        // 표시 크기도 실제 Print paint와 같은 종이 producer를 소비한다.
        // 별도 레이어 트리·그림·글꼴을 만들지 않고 원본 편집 정보는 유지한다.
        let (print_width, print_height) = crate::paint::paper_viewport::PagePaintContext::new(
            crate::paint::RenderProfile::Print,
            page_content.layout.page_width,
            page_content.layout.page_height,
        )
        .output_size();
        let sec_idx = page_content.section_index;
        let section_def = &self.document.sections[sec_idx].section_def;
        let page_def = &section_def.page_def;
        let page_border_fill = &section_def.page_border_fill;
        let ml = hwpunit_to_px(page_def.margin_left as i32, self.dpi);
        let mr = hwpunit_to_px(page_def.margin_right as i32, self.dpi);
        let mt = hwpunit_to_px(page_def.margin_top as i32, self.dpi);
        let mb = hwpunit_to_px(page_def.margin_bottom as i32, self.dpi);
        let mh = hwpunit_to_px(page_def.margin_header as i32, self.dpi);
        let mf = hwpunit_to_px(page_def.margin_footer as i32, self.dpi);
        // [#4971] 위 여섯은 PageDef 원본 값이다. 실제 본문 상자는 제본 여백이 더해지고
        // 맞쪽 제본의 짝수 쪽에서는 좌우가 뒤바뀌므로(model/page.rs), 그리기·히트테스트가
        // 쓸 값은 해석된 결과여야 한다. 규칙이 사는 곳은 PageAreas 하나뿐이므로 여기서
        // 다시 유도하지 않고 그대로 물어본다.
        let areas = PageAreas::from_page_def_for_page(page_def, page_content.page_number);
        let body_left = hwpunit_to_px(areas.body_area.left, self.dpi);
        let body_right = hwpunit_to_px(areas.body_area.right, self.dpi);
        let header_x = hwpunit_to_px(areas.header_area.left, self.dpi);
        let header_y = hwpunit_to_px(areas.header_area.top, self.dpi);
        let header_width = hwpunit_to_px(areas.header_area.width(), self.dpi);
        let header_height = hwpunit_to_px(areas.header_area.height(), self.dpi);
        let footer_x = hwpunit_to_px(areas.footer_area.left, self.dpi);
        let footer_y = hwpunit_to_px(areas.footer_area.top, self.dpi);
        let footer_width = hwpunit_to_px(areas.footer_area.width(), self.dpi);
        let footer_height = hwpunit_to_px(areas.footer_area.height(), self.dpi);
        // 본문 경계를 다시 PageDef 필드로 되돌리려면(눈금자 핀 드래그) 두 가지가 더 필요하다:
        // 제본 여백은 왼쪽 경계에만 더해지고, 맞쪽 제본의 짝수 쪽은 좌우가 뒤바뀐다.
        let gutter = hwpunit_to_px(page_def.margin_gutter as i32, self.dpi);
        let binding_mirrored = page_def.binding == crate::model::page::BindingMethod::DuplexSided
            && page_content.page_number != 0
            && page_content.page_number.is_multiple_of(2);
        let border_rect = page_border_rect(page_border_fill, &page_content.layout, self.dpi);
        let (page_border_left, page_border_right, page_border_top, page_border_bottom) = (
            border_rect.x,
            page_content.layout.page_width - border_rect.x - border_rect.width,
            border_rect.y,
            page_content.layout.page_height - border_rect.y - border_rect.height,
        );
        // 단별 영역 정보
        let cols_json: String = page_content
            .layout
            .column_areas
            .iter()
            .map(|ca| format!("{{\"x\":{:.1},\"width\":{:.1}}}", ca.x, ca.width))
            .collect::<Vec<_>>()
            .join(",");
        write!(
            json,
            "{{\"pageIndex\":{},\"pageNumber\":{},\"width\":{:.1},\"height\":{:.1},\"sectionIndex\":{},\
            \"printSize\":{{\"width\":{print_width},\"height\":{print_height}}},\
            \"marginLeft\":{:.1},\"marginRight\":{:.1},\"marginTop\":{:.1},\"marginBottom\":{:.1},\
            \"marginHeader\":{:.1},\"marginFooter\":{:.1},\
            \"headerArea\":{{\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}},\
            \"footerArea\":{{\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}},\
            \"bodyLeft\":{:.1},\"bodyRight\":{:.1},\"marginGutter\":{:.1},\
            \"bindingMirrored\":{},\
            \"pageBorderLeft\":{:.1},\"pageBorderRight\":{:.1},\"pageBorderTop\":{:.1},\"pageBorderBottom\":{:.1},\
            \"columns\":[{}]}}",
            physical_index,
            // 문서가 매기는 쪽번호 — `쪽 > 새 번호로 시작`(NewNumber)을 반영한 값이다.
            // 물리 순번(pageIndex + 1)과 다를 수 있고, 상태 표시줄·인쇄물이 보여야 할 숫자는 이쪽이다.
            page_content.page_number,
            page_content.layout.page_width,
            page_content.layout.page_height,
            page_content.section_index,
            ml,
            mr,
            mt,
            mb,
            mh,
            mf,
            header_x,
            header_y,
            header_width,
            header_height,
            footer_x,
            footer_y,
            footer_width,
            footer_height,
            body_left,
            body_right,
            gutter,
            binding_mirrored,
            page_border_left,
            page_border_right,
            page_border_top,
            page_border_bottom,
            cols_json,
        )
        .expect("writing page info to a String");
    }

    /// 구역 정의(SectionDef)를 JSON으로 반환 (네이티브 에러 타입)
    pub fn get_section_def_native(&self, section_idx: usize) -> Result<String, HwpError> {
        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let sd = &section.section_def;
        Ok(format!(
            "{{\"pageNum\":{},\"pageNumType\":{},\"pictureNum\":{},\"tableNum\":{},\"equationNum\":{},\
            \"columnSpacing\":{},\"defaultTabSpacing\":{},\
            \"hideHeader\":{},\"hideFooter\":{},\"hideMasterPage\":{},\
            \"hideBorder\":{},\"hideFill\":{},\"hideEmptyLine\":{},\
            \"outlineNumberingId\":{},\"lineGrid\":{},\"charGrid\":{},\"wonggojiFormat\":{}}}",
            sd.page_num, sd.page_num_type,
            sd.picture_num, sd.table_num, sd.equation_num,
            sd.column_spacing, sd.default_tab_spacing,
            sd.hide_header, sd.hide_footer, sd.hide_master_page,
            sd.hide_border, sd.hide_fill, sd.hide_empty_line,
            sd.outline_numbering_id,
            sd.line_grid, sd.char_grid, sd.wonggoji_format(),
        ))
    }

    /// 단일 구역의 SectionDef 필드를 JSON에서 업데이트 (재조판 없이)
    fn apply_section_def_json(&mut self, section_idx: usize, json: &str) -> Result<(), HwpError> {
        use super::super::helpers::{json_bool, json_i16, json_u16, json_u32, json_u8};

        // 개요 번호 모양은 문서의 번호 정의(1부터)를 가리킨다. 0은 정의 없이 개요 수준만 쓴다.
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct OutlineNumberingProps {
            outline_numbering_id: Option<u16>,
        }
        let outline_numbering_id = serde_json::from_str::<OutlineNumberingProps>(json)
            .map_err(|error| HwpError::RenderError(format!("구역 개요 번호 JSON 오류: {error}")))?
            .outline_numbering_id;
        if let Some(id) = outline_numbering_id {
            if usize::from(id) > self.document.doc_info.numberings.len() {
                return Err(HwpError::RenderError(format!("개요 번호 정의 {} 없음", id)));
            }
        }
        let section = self
            .document
            .sections
            .get_mut(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let sd = &mut section.section_def;
        if let Some(id) = outline_numbering_id {
            sd.outline_numbering_id = id;
        }

        if let Some(v) = json_u16(json, "pageNum") {
            sd.page_num = v;
        }
        if let Some(v) = json_u8(json, "pageNumType") {
            sd.page_num_type = v;
        }
        if let Some(v) = json_u16(json, "pictureNum") {
            sd.picture_num = v;
        }
        if let Some(v) = json_u16(json, "tableNum") {
            sd.table_num = v;
        }
        if let Some(v) = json_u16(json, "equationNum") {
            sd.equation_num = v;
        }
        if let Some(v) = json_i16(json, "columnSpacing") {
            sd.column_spacing = v;
        }
        if let Some(v) = json_u32(json, "defaultTabSpacing") {
            sd.default_tab_spacing = v;
        }
        if let Some(v) = json_bool(json, "hideHeader") {
            sd.hide_header = v;
        }
        if let Some(v) = json_bool(json, "hideFooter") {
            sd.hide_footer = v;
        }
        if let Some(v) = json_bool(json, "hideMasterPage") {
            sd.hide_master_page = v;
        }
        if let Some(v) = json_bool(json, "hideBorder") {
            sd.hide_border = v;
        }
        if let Some(v) = json_bool(json, "hideFill") {
            sd.hide_fill = v;
        }
        if let Some(v) = json_bool(json, "hideEmptyLine") {
            sd.hide_empty_line = v;
        }
        // 원고지: 줄 격자·글자 격자(HWPUNIT, 0은 끔)와 원고지 정서법(flags bit 22).
        if let Some(v) = json_i16(json, "lineGrid") {
            sd.line_grid = v;
        }
        if let Some(v) = json_i16(json, "charGrid") {
            sd.char_grid = v;
        }
        if let Some(v) = json_bool(json, "wonggojiFormat") {
            sd.set_wonggoji_format(v);
        }

        // flags 비트플래그 재구성 (파서와 동일한 비트 위치)
        let flags = &mut sd.flags;
        fn set_bit(flags: &mut u32, mask: u32, val: bool) {
            if val {
                *flags |= mask;
            } else {
                *flags &= !mask;
            }
        }
        set_bit(flags, 0x0001, sd.hide_header); // bit 0
        set_bit(flags, 0x0002, sd.hide_footer); // bit 1
        set_bit(flags, 0x0004, sd.hide_master_page); // bit 2 (HWP5 스펙, 첫쪽 바탕쪽 감춤)
        set_bit(flags, 0x0008, sd.hide_border); // bit 3
        set_bit(flags, 0x0010, sd.hide_fill); // bit 4
        set_bit(flags, 0x00080000, sd.hide_empty_line); // bit 19
                                                        // bit 20-21: 쪽 번호 종류
        *flags &= !0x00300000; // clear bits 20-21
        *flags |=
            (u32::from(crate::model::document::hwp_page_num_type(sd.page_num_type)) & 0x03) << 20;

        // paragraphs[0]의 Control::SectionDef에도 동기화
        let updated_sd = section.section_def.clone();
        if let Some(para) = section.paragraphs.get_mut(0) {
            for ctrl in &mut para.controls {
                if let Control::SectionDef(ref mut s) = ctrl {
                    s.page_num = updated_sd.page_num;
                    s.page_num_type = updated_sd.page_num_type;
                    s.picture_num = updated_sd.picture_num;
                    s.table_num = updated_sd.table_num;
                    s.equation_num = updated_sd.equation_num;
                    s.column_spacing = updated_sd.column_spacing;
                    s.default_tab_spacing = updated_sd.default_tab_spacing;
                    s.hide_header = updated_sd.hide_header;
                    s.hide_footer = updated_sd.hide_footer;
                    s.hide_master_page = updated_sd.hide_master_page;
                    s.hide_border = updated_sd.hide_border;
                    s.hide_fill = updated_sd.hide_fill;
                    s.hide_empty_line = updated_sd.hide_empty_line;
                    s.outline_numbering_id = updated_sd.outline_numbering_id;
                    s.line_grid = updated_sd.line_grid;
                    s.char_grid = updated_sd.char_grid;
                    s.flags = updated_sd.flags;
                    break;
                }
            }
        }

        // raw_stream 무효화
        section.raw_stream = None;
        Ok(())
    }

    /// 재조판 + 재페이지네이션 수행
    fn recompose_and_paginate(&mut self) -> u32 {
        self.rebuild_embedded_exact_font_sources();
        self.recompose_all_with_horizontal_shaping();
        self.mark_all_sections_dirty();
        self.paginate();
        self.page_count()
    }

    /// 구역 정의(SectionDef)를 변경하고 재페이지네이션 (네이티브 에러 타입)
    pub fn set_section_def_native(
        &mut self,
        section_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        let grid_before = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.section_def.cell_grid());
        self.apply_section_def_json(section_idx, json)?;
        Self::renumber_objects_for_section_def(&mut self.document, json);
        // 구역 기본 탭은 composition/측정/배치가 현재 SectionDef에서 읽는다.
        // 공통 문단·글꼴 스타일을 다시 해소할 필요가 없다.
        self.refit_cell_grid(section_idx, grid_before);
        let page_count = self.recompose_and_paginate();
        Ok(format!("{{\"ok\":true,\"pageCount\":{}}}", page_count))
    }

    /// 구역의 그림·표·수식 시작 번호가 바뀌면 캡션 번호를 문서 순서로 다시 매긴다.
    /// 한컴 12.30은 시작 번호를 준 구역의 첫 개체부터 그 번호로 매기고 뒤 개체는 잇는다.
    fn renumber_objects_for_section_def(
        document: &mut crate::model::document::Document,
        json: &str,
    ) {
        if ["pictureNum", "tableNum", "equationNum"]
            .iter()
            .any(|key| super::super::helpers::json_u16(json, key).is_some())
        {
            crate::parser::assign_auto_numbers(document);
        }
    }

    /// 원고지 격자가 바뀐 구역의 문단 줄을 새 칸 수로 다시 나누고 문단 세로 위치를 처음부터 잇는다.
    fn refit_cell_grid(
        &mut self,
        section_idx: usize,
        grid_before: Option<crate::model::paragraph::CellGrid>,
    ) {
        if self.document.sections[section_idx].section_def.cell_grid() == grid_before {
            return;
        }
        let count = self.document.sections[section_idx].paragraphs.len();
        for para_idx in 0..count {
            self.reflow_paragraph(section_idx, para_idx);
        }
        let hwp3_layout = self.document.layout_profile().hwp3_layout();
        // 모든 문단을 새로 짰으므로 옛 세로 위치의 쪽 첫 줄 신호는 없다.
        crate::renderer::composer::recalculate_section_vpos(
            &mut self.document.sections[section_idx].paragraphs,
            0,
            Some(0..count),
            None,
            &self.styles,
            self.dpi,
            hwp3_layout,
        );
    }

    /// 모든 구역의 SectionDef를 일괄 변경하고 재페이지네이션 (네이티브 에러 타입)
    pub fn set_section_def_all_native(&mut self, json: &str) -> Result<String, HwpError> {
        let count = self.document.sections.len();
        let grids_before: Vec<_> = self
            .document
            .sections
            .iter()
            .map(|section| section.section_def.cell_grid())
            .collect();
        for idx in 0..count {
            self.apply_section_def_json(idx, json)?;
        }
        Self::renumber_objects_for_section_def(&mut self.document, json);
        for (idx, grid_before) in grids_before.into_iter().enumerate() {
            self.refit_cell_grid(idx, grid_before);
        }
        let page_count = self.recompose_and_paginate();
        Ok(format!("{{\"ok\":true,\"pageCount\":{}}}", page_count))
    }

    /// 구역의 쪽 테두리/배경 설정을 JSON으로 반환한다.
    pub fn get_page_border_fill_native(&self, section_idx: usize) -> Result<String, HwpError> {
        use crate::document_core::helpers::{
            border_line_type_to_u8_val, color_ref_to_css, fill_json_values,
        };
        use crate::model::page::PageBorderUiBasis;

        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let pbf = &section.section_def.page_border_fill;
        let basis = match pbf.ui_basis {
            PageBorderUiBasis::Paper => "paper",
            PageBorderUiBasis::Page => "page",
        };
        let fill_area = match (pbf.attr >> 3) & 0x03 {
            1 => "page",
            2 => "border",
            _ => "paper",
        };
        let mut border_json = concat!(
            "\"borderLeft\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
            "\"borderRight\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
            "\"borderTop\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
            "\"borderBottom\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
            "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1"
        )
        .to_string();

        if pbf.border_fill_id > 0 {
            if let Some(bf) = self
                .document
                .doc_info
                .border_fills
                .get((pbf.border_fill_id - 1) as usize)
            {
                let dir_names = ["Left", "Right", "Top", "Bottom"];
                let borders = bf
                    .borders
                    .iter()
                    .enumerate()
                    .map(|(idx, border)| {
                        format!(
                            "\"border{}\":{{\"type\":{},\"width\":{},\"color\":\"{}\"}}",
                            dir_names[idx],
                            border_line_type_to_u8_val(border.line_type),
                            border.width,
                            color_ref_to_css(border.color)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let (fill_type, fill_color, pattern_color, pattern_type) =
                    fill_json_values(&bf.fill);
                border_json = format!(
                    "{},\"fillType\":\"{}\",\"fillColor\":\"{}\",\"patternColor\":\"{}\",\"patternType\":{}",
                    borders, fill_type, fill_color, pattern_color, pattern_type
                );
            }
        }

        Ok(format!(
            "{{\"attr\":{},\"basis\":\"{}\",\"spacingLeft\":{},\"spacingRight\":{},\"spacingTop\":{},\"spacingBottom\":{},\
            \"borderFillId\":{},\"headerInside\":{},\"footerInside\":{},\"fillArea\":\"{}\",\
            \"hideBorder\":{},\"hideFill\":{},{} }}",
            pbf.attr,
            basis,
            pbf.spacing_left,
            pbf.spacing_right,
            pbf.spacing_top,
            pbf.spacing_bottom,
            pbf.border_fill_id,
            (pbf.attr & 0x02) != 0,
            (pbf.attr & 0x04) != 0,
            fill_area,
            section.section_def.hide_border,
            section.section_def.hide_fill,
            border_json,
        ))
    }

    /// 구역의 쪽 테두리/배경 설정을 JSON에서 업데이트하고 재조판한다.
    pub fn set_page_border_fill_native(
        &mut self,
        section_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        use crate::document_core::helpers::{json_bool, json_i16, json_str, json_u32};
        use crate::model::page::{PageBorderBasis, PageBorderUiBasis};

        let border_fill_id = self.create_border_fill_from_json(json);
        let section = self
            .document
            .sections
            .get_mut(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let sd = &mut section.section_def;
        let pbf = &mut sd.page_border_fill;

        if let Some(v) = json_i16(json, "spacingLeft") {
            pbf.spacing_left = v;
        }
        if let Some(v) = json_i16(json, "spacingRight") {
            pbf.spacing_right = v;
        }
        if let Some(v) = json_i16(json, "spacingTop") {
            pbf.spacing_top = v;
        }
        if let Some(v) = json_i16(json, "spacingBottom") {
            pbf.spacing_bottom = v;
        }

        let mut attr = pbf.attr;
        if let Some(basis) = json_str(json, "basis") {
            if basis == "paper" {
                pbf.ui_basis = PageBorderUiBasis::Paper;
                pbf.basis = PageBorderBasis::PaperBased;
                attr &= !0x01;
            } else {
                pbf.ui_basis = PageBorderUiBasis::Page;
                pbf.basis = PageBorderBasis::BodyBased;
                attr |= 0x01;
            }
        }
        if let Some(v) = json_bool(json, "headerInside") {
            if v {
                attr |= 0x02;
            } else {
                attr &= !0x02;
            }
        }
        if let Some(v) = json_bool(json, "footerInside") {
            if v {
                attr |= 0x04;
            } else {
                attr &= !0x04;
            }
        }
        if let Some(area) = json_str(json, "fillArea") {
            attr &= !(0x03 << 3);
            attr |= match area.as_str() {
                "page" => 0x01 << 3,
                "border" => 0x02 << 3,
                _ => 0,
            };
        }
        pbf.attr = attr;
        pbf.border_fill_id = border_fill_id;

        let apply_page = json_str(json, "applyPage").unwrap_or_else(|| "all".to_string());
        let hide_first = apply_page == "exceptFirst";
        if let Some(v) = json_bool(json, "hideBorder") {
            sd.hide_border = v;
        } else {
            sd.hide_border = hide_first;
        }
        if let Some(v) = json_bool(json, "hideFill") {
            sd.hide_fill = v;
        } else {
            sd.hide_fill = hide_first;
        }

        if let Some(value) = json_bool(json, "firstPageBorder") {
            sd.first_page_border = value;
            sd.flags = (sd.flags & !0x0100) | (u32::from(value) << 8);
        }
        if let Some(value) = json_bool(json, "firstPageFill") {
            sd.first_page_fill = value;
            sd.flags = (sd.flags & !0x0200) | (u32::from(value) << 9);
        }
        let flags = &mut sd.flags;
        if pbf.ui_basis == PageBorderUiBasis::Page {
            pbf.attr |= 0x01;
        } else {
            pbf.attr &= !0x01;
        }
        if sd.hide_border {
            *flags |= 0x0008;
        } else {
            *flags &= !0x0008;
        }
        if sd.hide_fill {
            *flags |= 0x0010;
        } else {
            *flags &= !0x0010;
        }
        if let Some(raw) = json_u32(json, "attr") {
            pbf.attr = (pbf.attr & 0x0000_001f) | (raw & !0x0000_001f);
        }

        let updated_sd = sd.clone();
        if let Some(para) = section.paragraphs.get_mut(0) {
            for ctrl in &mut para.controls {
                if let Control::SectionDef(ref mut ctrl_sd) = ctrl {
                    ctrl_sd.page_border_fill = updated_sd.page_border_fill.clone();
                    ctrl_sd.hide_border = updated_sd.hide_border;
                    ctrl_sd.hide_fill = updated_sd.hide_fill;
                    ctrl_sd.first_page_border = updated_sd.first_page_border;
                    ctrl_sd.first_page_fill = updated_sd.first_page_fill;
                    ctrl_sd.flags = updated_sd.flags;
                    break;
                }
            }
        }

        section.raw_stream = None;
        let page_count = self.recompose_and_paginate();
        Ok(format!("{{\"ok\":true,\"pageCount\":{}}}", page_count))
    }

    /// 구역의 용지 설정(PageDef)을 HWPUNIT 원본값으로 반환 (네이티브 에러 타입)
    pub fn get_page_def_native(&self, section_idx: usize) -> Result<String, HwpError> {
        let section = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        let pd = &section.section_def.page_def;
        let binding: u8 = match pd.binding {
            crate::model::page::BindingMethod::SingleSided => 0,
            crate::model::page::BindingMethod::DuplexSided => 1,
            crate::model::page::BindingMethod::TopFlip => 2,
        };
        Ok(format!(
            "{{\"width\":{},\"height\":{},\
            \"marginLeft\":{},\"marginRight\":{},\"marginTop\":{},\"marginBottom\":{},\
            \"marginHeader\":{},\"marginFooter\":{},\"marginGutter\":{},\
            \"landscape\":{},\"binding\":{}}}",
            pd.width,
            pd.height,
            pd.margin_left,
            pd.margin_right,
            pd.margin_top,
            pd.margin_bottom,
            pd.margin_header,
            pd.margin_footer,
            pd.margin_gutter,
            pd.landscape,
            binding,
        ))
    }

    /// 구역의 용지 설정(PageDef)을 변경하고 재페이지네이션 (네이티브 에러 타입)
    pub fn set_page_def_native(
        &mut self,
        section_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        use crate::model::page::BindingMethod;

        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 {} 범위 초과",
                section_idx
            )));
        }
        // 저장 line_segs 가 계산된 전제는 "본문이 접히는 폭"이다. 바뀌었는지는 아래에서
        // 같은 함수로 다시 재어 비교한다 — 필드를 손으로 나열하면 용지 높이처럼 줄바꿈과
        // 무관한 필드가 섞여 쓸데없이 전 구역을 다시 접고, 제본 여백·가로세로 뒤바꿈 규칙이
        // 두 벌이 된다.
        let wrap_width_before = self.body_wrap_width(section_idx);
        let section = &mut self.document.sections[section_idx];
        use super::super::helpers::{json_bool, json_u32};

        let apply_page_patch = |pd: &mut crate::model::page::PageDef| {
            if let Some(v) = json_u32(json, "width") {
                pd.width = v;
            }
            if let Some(v) = json_u32(json, "height") {
                pd.height = v;
            }
            if let Some(v) = json_u32(json, "marginLeft") {
                pd.margin_left = v;
            }
            if let Some(v) = json_u32(json, "marginRight") {
                pd.margin_right = v;
            }
            if let Some(v) = json_u32(json, "marginTop") {
                pd.margin_top = v;
            }
            if let Some(v) = json_u32(json, "marginBottom") {
                pd.margin_bottom = v;
            }
            if let Some(v) = json_u32(json, "marginHeader") {
                pd.margin_header = v;
            }
            if let Some(v) = json_u32(json, "marginFooter") {
                pd.margin_footer = v;
            }
            if let Some(v) = json_u32(json, "marginGutter") {
                pd.margin_gutter = v;
            }
            if let Some(v) = json_bool(json, "landscape") {
                pd.landscape = v;
            }
            if let Some(v) = json_u32(json, "binding") {
                pd.binding = match v {
                    1 => BindingMethod::DuplexSided,
                    2 => BindingMethod::TopFlip,
                    _ => BindingMethod::SingleSided,
                };
            }

            // FIX 1: attr 비트플래그 재구성 (bit 0 = landscape, bit 1-2 = binding)
            pd.attr = (pd.attr & !0x07)
                | (if pd.landscape { 1 } else { 0 })
                | (match pd.binding {
                    BindingMethod::SingleSided => 0u32,
                    BindingMethod::DuplexSided => 1u32 << 1,
                    BindingMethod::TopFlip => 2u32 << 1,
                });
        };
        apply_page_patch(&mut section.section_def.page_def);

        // Every source section definition in this section owns its saved
        // page settings. Apply the same patch and preserve unspecified values.
        for para in &mut section.paragraphs {
            for ctrl in &mut para.controls {
                if let Control::SectionDef(ref mut sd) = ctrl {
                    apply_page_patch(&mut sd.page_def);
                }
            }
        }

        // FIX 3: raw_stream 무효화 → 직렬화 시 모델에서 재구성
        section.raw_stream = None;

        // [#4956] 본문 가로 상자가 바뀌었으면 이 구역 본문을 새 폭으로 다시 접는다.
        //
        // 저장 분할은 파일이 기록해 둔 "이 용지 폭에서의 줄 나눔"이다. 본문 폭이 바뀌면 그
        // 전제가 깨지는데, 본문 재래핑 게이트(`paragraph_layout`/`typeset`/`height_measurer`
        // 의 `para.line_segs.is_empty()`)는 저장 분할이 있으면 무조건 신뢰한다 — 그래서 여백만
        // 바꾸면 줄은 그대로 두고 글자만 눌러 짜여 본문 밖으로 넘쳤다(실측: 본문 폭 657.7→438.6
        // 인데 3쪽 텍스트가 x 709.6 까지, run 수 109 불변).
        //
        // 비우기만 하고 재계산을 조판에 맡기지 않는다. 저장 분할이 없는 문단은 NO_LS 계급이
        // 되고, 그 계급은 쪽 나눔에서 문단 위 간격을 0 으로 세는데(typeset.rs) 렌더는 그대로
        // 그려, 여백을 조금만 건드려도 쪽 나눔과 그리기가 문단마다 spacing_before 만큼
        // 어긋난다. reflow_body_paragraphs_in_section 은 비우고 곧바로 다시 접어 그 계급에
        // 머무르지 않게 한다.
        //
        // 범위는 이 구역의 본문 문단뿐이다 — 표 셀 폭은 용지 여백이 아니라 표 자신이 정하므로
        // 셀 문단의 저장 분할은 여전히 유효하다.
        let wrap_changed = self.body_wrap_width(section_idx) != wrap_width_before;
        if wrap_changed {
            self.reflow_body_paragraphs_in_section(section_idx);
        }

        // 재조판 + 재페이지네이션
        self.recompose_all_with_horizontal_shaping();
        self.mark_all_sections_dirty();
        self.paginate();
        // 각주 영역 폭도 본문 폭을 따르므로 이미 있는 각주를 새 폭으로 다시 나눈다.
        if wrap_changed {
            self.reflow_body_footnotes(section_idx);
        }

        let page_count = self.page_count();
        Ok(format!("{{\"ok\":true,\"pageCount\":{}}}", page_count))
    }

    /// 텍스트 레이아웃 정보 (네이티브 에러 타입)
    pub fn get_page_text_layout_native(&self, page_num: u32) -> Result<String, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        let tree = self.build_page_tree(page_num)?;

        // 렌더 트리에서 TextRun 노드를 재귀적으로 수집
        fn collect_text_runs(node: &RenderNode, runs: &mut Vec<String>) {
            if let RenderNodeType::TextRun(ref text_run) = node.node_type {
                let positions = text_run.replay_positions_for(&text_run.text);
                let char_x: Vec<String> = positions.iter().map(|v| format!("{:.1}", v)).collect();

                let escaped_text = super::super::helpers::json_escape(&text_run.text);

                // 표시 문자열은 모델 오프셋과 별도 공간이다 (#7909).
                // 기존 text/charX/charStart 계약은 그대로 두고, 표시가 있는 런에만
                // renderer와 같은 run-relative 경계를 함께 내보낸다.
                let display_info = if let Some(display) = &text_run.display_text {
                    let display_x: Vec<String> = text_run
                        .replay_positions_for(display)
                        .iter()
                        .map(|v| format!("{:.1}", v))
                        .collect();
                    format!(
                        ",\"displayText\":\"{}\",\"displayCharX\":[{}]",
                        super::super::helpers::json_escape(display),
                        display_x.join(","),
                    )
                } else {
                    String::new()
                };

                // 문서 좌표 (편집용)
                let doc_coords = match (
                    text_run.section_index,
                    text_run.para_index,
                    text_run.char_start,
                ) {
                    (Some(si), Some(pi), Some(cs)) => {
                        format!(",\"secIdx\":{},\"paraIdx\":{},\"charStart\":{}", si, pi, cs)
                    }
                    _ => String::new(),
                };

                // 표 셀 식별 정보 (편집용)
                let cell_coords = if let Some(ref ctx) = text_run.cell_context {
                    let outer = &ctx.path[0];
                    let path_entries: Vec<String> = ctx
                        .path
                        .iter()
                        .map(|e| {
                            format!(
                                "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                                e.control_index, e.cell_index, e.cell_para_index
                            )
                        })
                        .collect();
                    format!(",\"parentParaIdx\":{},\"controlIdx\":{},\"cellIdx\":{},\"cellParaIdx\":{},\"cellPath\":[{}]",
                        ctx.parent_para_index, outer.control_index, outer.cell_index, outer.cell_para_index,
                        path_entries.join(","))
                } else {
                    String::new()
                };

                let escaped_font = super::super::helpers::json_escape(&text_run.style.font_family);
                let font_info = format!(
                    ",\"fontFamily\":\"{}\",\"fontSize\":{:.1},\"bold\":{},\"italic\":{},\"ratio\":{:.2},\"letterSpacing\":{:.1}",
                    escaped_font,
                    text_run.style.font_size,
                    text_run.style.bold,
                    text_run.style.italic,
                    text_run.style.ratio,
                    text_run.style.letter_spacing,
                );

                // 서식 툴바용 추가 속성
                let format_info = format!(
                    ",\"underline\":{},\"strikethrough\":{},\"textColor\":\"{}\"",
                    !matches!(
                        text_run.style.underline,
                        crate::model::style::UnderlineType::None
                    ),
                    text_run.style.strikethrough,
                    color_ref_to_css(text_run.style.color),
                );

                // 글자/문단 모양 ID (서식 툴바용)
                let shape_ids = match (text_run.char_shape_id, text_run.para_shape_id) {
                    (Some(csid), Some(psid)) => {
                        format!(",\"charShapeId\":{},\"paraShapeId\":{}", csid, psid)
                    }
                    (Some(csid), None) => format!(",\"charShapeId\":{}", csid),
                    (None, Some(psid)) => format!(",\"paraShapeId\":{}", psid),
                    _ => String::new(),
                };

                runs.push(format!(
                    "{{\"text\":\"{}\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"charX\":[{}]{}{}{}{}{}{}}}",
                    escaped_text,
                    node.bbox.x,
                    node.bbox.y,
                    node.bbox.width,
                    node.bbox.height,
                    char_x.join(","),
                    font_info,
                    format_info,
                    shape_ids,
                    doc_coords,
                    cell_coords,
                    display_info,
                ));
            }
            for child in &node.children {
                collect_text_runs(child, runs);
            }
        }

        let mut runs = Vec::new();
        collect_text_runs(&tree.root, &mut runs);

        Ok(format!("{{\"runs\":[{}]}}", runs.join(",")))
    }

    /// [#4694] 셀/글상자 안 OLE·묶음의 컨테이너 문맥 방출 — Image 방출(#1151/#1161)과
    /// 동형. 이것이 비면 studio 선택 ref 가 본문 직속과 구분 불가한 3좌표로 떨어져,
    /// 같은 문단에 앵커된 다른 차트를 조용히 여는 오매칭이 성립한다. 단일 레벨 스칼라
    /// (`cellIdx`/`cellParaIdx`/`outerTableControlIdx`)는 studio 의 by_path 폴백 조립과의
    /// 하위호환, `cellPath` 가 정본이다. 본문 직속(None)은 빈 문자열 — 기존 JSON 그대로.
    fn control_layout_context_json(ctx: Option<&crate::renderer::layout::CellContext>) -> String {
        let Some(ctx) = ctx else {
            return String::new();
        };
        let mut out = String::new();
        if let [entry] = ctx.path.as_slice() {
            out.push_str(&format!(
                ",\"cellIdx\":{},\"cellParaIdx\":{},\"outerTableControlIdx\":{}",
                entry.cell_index, entry.cell_para_index, entry.control_index
            ));
        }
        let entries: Vec<String> = ctx
            .path
            .iter()
            .map(|e| {
                format!(
                    "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                    e.control_index, e.cell_index, e.cell_para_index
                )
            })
            .collect();
        out.push_str(&format!(
            ",\"parentParaIdx\":{},\"cellPath\":[{}]",
            ctx.parent_para_index,
            entries.join(",")
        ));
        out
    }

    /// [#7005] 단일 레벨 셀 도형의 기존 좌표 JSON. 중첩 셀은 전체 편집 경로를 쓴다.
    fn shape_cell_context_json(
        cell_index: Option<usize>,
        cell_para_index: Option<usize>,
        outer_table_control_index: Option<usize>,
    ) -> String {
        let (Some(cei), Some(cpi), Some(otci)) =
            (cell_index, cell_para_index, outer_table_control_index)
        else {
            return String::new();
        };
        format!(
            ",\"cellIdx\":{cei},\"cellParaIdx\":{cpi},\"outerTableControlIdx\":{otci}\
             ,\"cellPath\":[{{\"controlIndex\":{otci},\"cellIndex\":{cei},\"cellParaIndex\":{cpi}}}]"
        )
    }

    /// 컨트롤(표, 이미지 등) 레이아웃 정보 (네이티브 에러 타입)
    pub fn get_page_control_layout_native(&self, page_num: u32) -> Result<String, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        // 렌더 트리에서 Table, Image 노드를 재귀적으로 수집
        fn collect_controls(
            node: &RenderNode,
            controls: &mut Vec<String>,
            doc: &crate::model::document::Document,
        ) {
            if node.cell_frame_paint {
                return;
            }
            // [Task #1280 v2] 컨트롤별 plane/zOrder/stableIndex 노출 — 렌더 정렬키
            // `paper_node_sort_key`(layout.rs)를 그대로 재사용해 프런트 히트테스트가
            // 겹침 시 "최상단 개체"를 선택할 수 있게 한다.
            // [#4334] stableIndex 는 더 이상 스칼라가 아니다 — next_id() 카운터/패킹된
            // u32 대신 문서 경로(정수 배열, `DocPath`)를 그대로 JSON 배열로 내보낸다.
            // TS `controlTopKey`/`isAboveControl`(input-handler-picture.ts)가 사전식
            // 배열 비교로 이미 갱신되어 있다.
            let (plane, z_order, doc_path) =
                crate::renderer::layout::LayoutEngine::paper_node_sort_key(node);
            let stable_index = format!(
                "[{}]",
                doc_path
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            );
            // wrap 은 이미지뿐 아니라 shape/line/group/path 에도 노출(히트테스트 plane/wrap 일관성).
            // 이미지는 자체 wrap_str(image_node.text_wrap)을 방출하므로 중복 방지로 제외한다.
            let wrap_extra = if matches!(node.node_type, RenderNodeType::Image(_)) {
                ""
            } else {
                match node.layer.and_then(|l| l.text_wrap) {
                    Some(crate::model::shape::TextWrap::BehindText) => ",\"wrap\":\"behindText\"",
                    Some(crate::model::shape::TextWrap::InFrontOfText) => {
                        ",\"wrap\":\"inFrontOfText\""
                    }
                    Some(crate::model::shape::TextWrap::Square) => ",\"wrap\":\"square\"",
                    Some(crate::model::shape::TextWrap::Tight) => ",\"wrap\":\"tight\"",
                    Some(crate::model::shape::TextWrap::Through) => ",\"wrap\":\"through\"",
                    Some(crate::model::shape::TextWrap::TopAndBottom) => {
                        ",\"wrap\":\"topAndBottom\""
                    }
                    None => "",
                }
            };
            let public_section = |section: Option<usize>| {
                node.header_footer_source
                    .as_ref()
                    .map(|(si, _)| *si)
                    .or(section)
            };
            let public_para = |pi: usize| {
                if node.header_footer_source.is_some() && pi >= usize::MAX - 1024 {
                    usize::MAX - pi
                } else {
                    pi
                }
            };
            let shape_source = |(si, pi, ci), (cell, cell_para, table_ci)| {
                if let Some(source) = node.cell_shape_edit_source.as_deref() {
                    (
                        public_section(Some(source.section_index)).unwrap_or(si),
                        public_para(source.context.parent_para_index),
                        source.control_index,
                        DocumentCore::control_layout_context_json(Some(&source.context)),
                    )
                } else {
                    (
                        si,
                        public_para(pi),
                        ci,
                        DocumentCore::shape_cell_context_json(cell, cell_para, table_ci),
                    )
                }
            };
            let hf_extra = match &node.header_footer_source {
                Some((_, hf)) if !matches!(node.node_type, RenderNodeType::Image(_)) => {
                    let kind = match hf.kind {
                        crate::renderer::render_tree::HeaderFooterKind::Header => "header",
                        crate::renderer::render_tree::HeaderFooterKind::Footer => "footer",
                    };
                    format!(
                        ",\"headerFooter\":{{\"kind\":\"{}\",\"outerParaIdx\":{},\"outerControlIdx\":{}}}",
                        kind, hf.outer_para_index, hf.outer_control_index
                    )
                }
                _ => String::new(),
            };
            let layer_str = format!(
                ",\"plane\":{},\"zOrder\":{},\"stableIndex\":{}{}{}",
                plane, z_order, stable_index, wrap_extra, hf_extra
            );
            match &node.node_type {
                RenderNodeType::Table(table_node) => {
                    // 문서 좌표
                    let doc_coords = match (
                        public_section(table_node.section_index),
                        table_node.para_index,
                        table_node.control_index,
                    ) {
                        (Some(si), Some(pi), Some(ci)) => {
                            format!(
                                ",\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}",
                                si,
                                public_para(pi),
                                ci
                            )
                        }
                        // A known section is still valid when a nested control
                        // lacks the complete paragraph/control address (#5551).
                        _ => public_section(table_node.section_index)
                            .map(|si| format!(",\"secIdx\":{si}"))
                            .unwrap_or_default(),
                    };

                    // 셀 정보 수집
                    let mut cells = Vec::new();
                    for (cell_idx, child) in node.children.iter().enumerate() {
                        if let RenderNodeType::TableCell(cell_node) = &child.node_type {
                            cells.push(format!(
                                "{{\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"row\":{},\"col\":{},\"rowSpan\":{},\"colSpan\":{},\"cellIdx\":{}}}",
                                child.bbox.x, child.bbox.y, child.bbox.width, child.bbox.height,
                                cell_node.row, cell_node.col, cell_node.row_span, cell_node.col_span,
                                cell_idx
                            ));
                        }
                    }

                    // 칸·글상자 안 표는 문단·컨트롤 번호가 그 안쪽 문단 기준이라 본문 주소와 겹친다.
                    // 표 노드의 경로는 마지막 마디가 표 자신(`nested_table_meta`)이므로 그 앞까지를
                    // 그림·도형처럼 표가 든 칸의 경로(parentParaIdx·cellPath)로 낸다.
                    let container = table_node
                        .cell_context
                        .as_ref()
                        .filter(|ctx| {
                            ctx.path.len() > 1
                                && ctx.path.last().map(|e| e.control_index)
                                    == table_node.control_index
                        })
                        .map(|ctx| {
                            let path = ctx.path[..ctx.path.len() - 1]
                                .iter()
                                .map(|e| {
                                    format!(
                                        "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                                        e.control_index, e.cell_index, e.cell_para_index
                                    )
                                })
                                .collect::<Vec<_>>()
                                .join(",");
                            format!(
                                ",\"parentParaIdx\":{},\"cellPath\":[{path}]",
                                public_para(ctx.parent_para_index)
                            )
                        })
                        .unwrap_or_default();
                    controls.push(format!(
                        "{{\"type\":\"table\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"rowCount\":{},\"colCount\":{}{}{}{},\"cells\":[{}]}}",
                        node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                        table_node.row_count, table_node.col_count,
                        doc_coords, container, layer_str,
                        cells.join(",")
                    ));
                    // Table 내부도 탐색 (셀 내 수식 등 수집)
                }
                RenderNodeType::Equation(eq_node) => {
                    let doc_coords = match (
                        public_section(eq_node.section_index),
                        eq_node.para_index,
                        eq_node.control_index,
                    ) {
                        (Some(si), Some(pi), Some(ci)) => {
                            format!(
                                ",\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}",
                                si,
                                public_para(pi),
                                ci
                            )
                        }
                        _ => public_section(eq_node.section_index)
                            .map(|si| format!(",\"secIdx\":{si}"))
                            .unwrap_or_default(),
                    };
                    let cell_coords = match (eq_node.cell_index, eq_node.cell_para_index) {
                        (Some(ci), Some(cpi)) => {
                            format!(",\"cellIdx\":{},\"cellParaIdx\":{}", ci, cpi)
                        }
                        _ => String::new(),
                    };
                    let note_ref = eq_node.note_ref.as_ref().map_or_else(String::new, |r| {
                        format!(
                            ",\"noteRef\":{{\"kind\":\"{}\",\"sectionIdx\":{},\"paraIdx\":{},\"controlIdx\":{},\"noteParaIdx\":{},\"innerControlIdx\":{}}}",
                            r.kind,
                            r.section_index,
                            r.para_index,
                            r.control_index,
                            r.note_para_index,
                            r.inner_control_index
                        )
                    });

                    // [#7105] 한/글 5.x·97 계열 수식은 `hwpeq5X` OLE 개체로 저장되지만
                    // `#5725` 경로가 수식 렌더러로 그려 `Equation` 노드가 된다. 그 노드를
                    // `equation` 으로 알리면 편집기가 삭제·속성을 수식 전용 명령
                    // (`deleteEquationControl` · 수식 속성)으로 보내고, 그 명령은 native
                    // `Control::Equation` 만 받아 거부한다 — 선택 핸들은 뜨는데 지워지지 않는다.
                    // 원본이 OLE 도형이면 `ole` 로 알려 도형 명령(삭제·속성은 코어에서 성공)을
                    // 쓰게 한다. 칸 안·주석 안 수식은 문단 좌표 체계가 달라 여기서 판정하지 않는다.
                    let source_is_ole = eq_node.cell_index.is_none()
                        && eq_node.note_ref.is_none()
                        && node.header_footer_source.is_none()
                        && matches!(
                            (eq_node.section_index, eq_node.para_index, eq_node.control_index),
                            (Some(si), Some(pi), Some(ci))
                                if matches!(
                                    doc.sections
                                        .get(si)
                                        .and_then(|section| section.paragraphs.get(pi))
                                        .and_then(|para| para.controls.get(ci)),
                                    Some(crate::model::control::Control::Shape(shape))
                                        if matches!(
                                            shape.as_ref(),
                                            crate::model::shape::ShapeObject::Ole(_)
                                        )
                                )
                        );
                    let control_type = if source_is_ole { "ole" } else { "equation" };
                    controls.push(format!(
                        "{{\"type\":\"{}\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1}{}{}{}{}}}",
                        control_type,
                        node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                        doc_coords, cell_coords, note_ref, layer_str
                    ));
                    return;
                }
                RenderNodeType::Image(image_node) => {
                    let doc_coords = match (
                        public_section(image_node.section_index),
                        image_node.para_index,
                        image_node.control_index,
                    ) {
                        (Some(si), Some(pi), Some(ci)) => {
                            format!(
                                ",\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}",
                                si,
                                public_para(pi),
                                ci
                            )
                        }
                        _ => public_section(image_node.section_index)
                            .map(|si| format!(",\"secIdx\":{si}"))
                            .unwrap_or_default(),
                    };
                    // Task #516 결함 3: hit-test 정합 (옵션 3-C) — wrap 모드 노출.
                    // BehindText 그림은 텍스트 영역 위에서는 hit-test 후순위 처리.
                    let wrap_str = match image_node.text_wrap {
                        Some(crate::model::shape::TextWrap::BehindText) => {
                            ",\"wrap\":\"behindText\""
                        }
                        Some(crate::model::shape::TextWrap::InFrontOfText) => {
                            ",\"wrap\":\"inFrontOfText\""
                        }
                        Some(crate::model::shape::TextWrap::Square) => ",\"wrap\":\"square\"",
                        Some(crate::model::shape::TextWrap::Tight) => ",\"wrap\":\"tight\"",
                        Some(crate::model::shape::TextWrap::Through) => ",\"wrap\":\"through\"",
                        Some(crate::model::shape::TextWrap::TopAndBottom) => {
                            ",\"wrap\":\"topAndBottom\""
                        }
                        None => "",
                    };
                    // [Task #825] 머리말/꼬리말 그림 marker — rhwp-studio findPictureAtClick
                    // 이 secIdx 부재로 필터링하지 않도록 hf 정보 포함.
                    let hf_str = match &image_node.header_footer_ref {
                        Some(r) => {
                            let kind = match r.kind {
                                crate::renderer::render_tree::HeaderFooterKind::Header => "header",
                                crate::renderer::render_tree::HeaderFooterKind::Footer => "footer",
                            };
                            format!(
                                ",\"headerFooter\":{{\"kind\":\"{}\",\"outerParaIdx\":{},\"outerControlIdx\":{}}}",
                                kind, r.outer_para_index, r.outer_control_index
                            )
                        }
                        None => String::new(),
                    };
                    // [Task #1151 v4] 셀 안 inline picture 의 cellIdx/cellParaIdx /
                    // outerTableControlIdx 전달. RectangleNode 처리 (라인 1533-1546)
                    // 와 동일 패턴. 셀 외부 picture 는 cell_index 등이 None → 빈 문자열
                    // → 기존 JSON 출력 그대로 (회귀 0).
                    let cell_str = match (image_node.cell_index, image_node.cell_para_index) {
                        (Some(cei), Some(cpi)) => {
                            format!(",\"cellIdx\":{},\"cellParaIdx\":{}", cei, cpi)
                        }
                        _ => String::new(),
                    };
                    let outer_table_str = match image_node.outer_table_control_index {
                        Some(otci) => format!(",\"outerTableControlIdx\":{}", otci),
                        None => String::new(),
                    };
                    // [Task #1161] 전체 다단계 cellPath (중첩 표/글상자). TextRun 방출
                    // (cell_coords, 라인 1313-1327) 과 동일 포맷. 단일 레벨 스칼라는 위
                    // cell_str/outer_table_str 로 하위호환 유지. 본문 picture 는 빈 문자열.
                    let cell_path_str = match &image_node.cell_context {
                        Some(ctx) => {
                            let entries: Vec<String> = ctx
                                .path
                                .iter()
                                .map(|e| {
                                    format!(
                                        "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                                        e.control_index, e.cell_index, e.cell_para_index
                                    )
                                })
                                .collect();
                            format!(
                                ",\"parentParaIdx\":{},\"cellPath\":[{}]",
                                ctx.parent_para_index,
                                entries.join(",")
                            )
                        }
                        None => String::new(),
                    };
                    controls.push(format!(
                        "{{\"type\":\"image\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1}{}{}{}{}{}{}{}}}",
                        node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                        doc_coords, wrap_str, hf_str, cell_str, outer_table_str, cell_path_str, layer_str
                    ));
                    return;
                }
                RenderNodeType::RawSvg(raw_node) => {
                    if let Some(control_ref) = raw_node
                        .control_ref
                        .as_ref()
                        .filter(|control_ref| control_ref.kind == "ole")
                    {
                        controls.push(format!(
                            "{{\"type\":\"ole\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            node.bbox.x,
                            node.bbox.y,
                            node.bbox.width,
                            node.bbox.height,
                            public_section(Some(control_ref.section_index)).unwrap_or(control_ref.section_index),
                            public_para(control_ref.para_index),
                            control_ref.control_index,
                            DocumentCore::control_layout_context_json(raw_node.cell_context.as_ref()),
                            layer_str
                        ));
                        return;
                    }
                }
                RenderNodeType::Placeholder(placeholder_node) => {
                    if let Some(control_ref) = placeholder_node
                        .control_ref
                        .as_ref()
                        .filter(|control_ref| control_ref.kind == "ole")
                    {
                        controls.push(format!(
                            "{{\"type\":\"ole\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            node.bbox.x,
                            node.bbox.y,
                            node.bbox.width,
                            node.bbox.height,
                            public_section(Some(control_ref.section_index)).unwrap_or(control_ref.section_index),
                            public_para(control_ref.para_index),
                            control_ref.control_index,
                            DocumentCore::control_layout_context_json(placeholder_node.cell_context.as_ref()),
                            layer_str
                        ));
                        return;
                    }
                    // [Task #2230] 그림 미지정 placeholder(kind="picture") 를
                    // image 컨트롤로 방출 — findPictureAtClick 가 기존 image
                    // 로직으로 hit 해 클릭 선택이 성립한다. missing 마커는
                    // studio 가 더블클릭 시 그림 지정 진입을 분기하는 근거.
                    // cellIdx/cellParaIdx/cellPath 는 Image 분기와 동일 포맷.
                    if let Some(control_ref) = placeholder_node
                        .control_ref
                        .as_ref()
                        .filter(|control_ref| control_ref.kind == "picture")
                    {
                        let (cell_str, cell_path_str) = match &placeholder_node.cell_context {
                            Some(ctx) => {
                                let (cei, cpi, _) = ctx.last_image_indices();
                                let cell_str = match (cei, cpi) {
                                    (Some(cei), Some(cpi)) => {
                                        format!(",\"cellIdx\":{},\"cellParaIdx\":{}", cei, cpi)
                                    }
                                    _ => String::new(),
                                };
                                let entries: Vec<String> = ctx
                                    .path
                                    .iter()
                                    .map(|e| {
                                        format!(
                                            "{{\"controlIndex\":{},\"cellIndex\":{},\"cellParaIndex\":{}}}",
                                            e.control_index, e.cell_index, e.cell_para_index
                                        )
                                    })
                                    .collect();
                                let cell_path_str = format!(
                                    ",\"parentParaIdx\":{},\"cellPath\":[{}]",
                                    ctx.parent_para_index,
                                    entries.join(",")
                                );
                                (cell_str, cell_path_str)
                            }
                            None => (String::new(), String::new()),
                        };
                        controls.push(format!(
                            "{{\"type\":\"image\",\"missing\":true,\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}{}}}",
                            node.bbox.x,
                            node.bbox.y,
                            node.bbox.width,
                            node.bbox.height,
                            public_section(Some(control_ref.section_index)).unwrap_or(control_ref.section_index),
                            public_para(control_ref.para_index),
                            control_ref.control_index,
                            cell_str,
                            cell_path_str,
                            layer_str
                        ));
                        return;
                    }
                }
                RenderNodeType::Group(group_node) => {
                    if let (Some(si), Some(pi), Some(ci)) = (
                        public_section(group_node.section_index),
                        group_node.para_index,
                        group_node.control_index,
                    ) {
                        // OLE 수식의 논리 좌표를 투영하는 묶음은 하나의 OLE 개체다.
                        // 편집 명령은 내부 수식/묶음이 아닌 원본 OLE에 연결한다.
                        let kind = if group_node.paint_transform.is_some()
                            && matches!(node.children.as_slice(), [child] if matches!(child.node_type, RenderNodeType::Equation(_)))
                        {
                            "ole"
                        } else {
                            "group"
                        };
                        controls.push(format!(
                            "{{\"type\":\"{}\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            kind, node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                            si, public_para(pi), ci,
                            DocumentCore::control_layout_context_json(group_node.cell_context.as_ref()), layer_str
                        ));
                        return; // 자식 개별 수집하지 않음 — 묶음 전체가 하나의 컨트롤
                    }
                }
                RenderNodeType::Rectangle(rect_node) => {
                    // 문서 좌표가 있는 Rectangle만 shape로 수집 (배경 사각형 제외)
                    if let (Some(si), Some(pi), Some(ci)) = (
                        public_section(rect_node.section_index),
                        rect_node.para_index,
                        rect_node.control_index,
                    ) {
                        let (si, pi, ci, cell_str) = shape_source(
                            (si, pi, ci),
                            (
                                rect_node.cell_index,
                                rect_node.cell_para_index,
                                rect_node.outer_table_control_index,
                            ),
                        );
                        controls.push(format!(
                            "{{\"type\":\"shape\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                            si, pi, ci, cell_str, layer_str
                        ));
                        // [Task #1171] return 하지 않고 자식으로 재귀 — 사각형 글상자(text_box)
                        // 안 중첩 picture/도형이 cellPath(cell_index=0 sentinel)로 수집되도록 한다.
                        // 장식 노드(테두리 등)는 section/para/control 좌표가 None 이라 컨트롤로
                        // 방출되지 않는다(좌표 가드). Table 핸들러와 동일하게 자식 탐색.
                    }
                }
                RenderNodeType::Line(line_node) => {
                    if let (Some(si), Some(pi), Some(ci)) = (
                        public_section(line_node.section_index),
                        line_node.para_index,
                        line_node.control_index,
                    ) {
                        let (si, pi, ci, cell_str) = shape_source(
                            (si, pi, ci),
                            (
                                line_node.cell_index,
                                line_node.cell_para_index,
                                line_node.outer_table_control_index,
                            ),
                        );
                        controls.push(format!(
                            "{{\"type\":\"line\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"x1\":{:.1},\"y1\":{:.1},\"x2\":{:.1},\"y2\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                            line_node.x1, line_node.y1, line_node.x2, line_node.y2,
                            si, pi, ci, cell_str, layer_str
                        ));
                        return;
                    }
                }
                RenderNodeType::Ellipse(ell_node) => {
                    if let (Some(si), Some(pi), Some(ci)) = (
                        public_section(ell_node.section_index),
                        ell_node.para_index,
                        ell_node.control_index,
                    ) {
                        let (si, pi, ci, cell_str) = shape_source(
                            (si, pi, ci),
                            (
                                ell_node.cell_index,
                                ell_node.cell_para_index,
                                ell_node.outer_table_control_index,
                            ),
                        );
                        controls.push(format!(
                            "{{\"type\":\"shape\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                            node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                            si, pi, ci, cell_str, layer_str
                        ));
                        return;
                    }
                }
                RenderNodeType::Path(path_node) => {
                    if let (Some(si), Some(pi), Some(ci)) = (
                        public_section(path_node.section_index),
                        path_node.para_index,
                        path_node.control_index,
                    ) {
                        let (si, pi, ci, cell_str) = shape_source(
                            (si, pi, ci),
                            (
                                path_node.cell_index,
                                path_node.cell_para_index,
                                path_node.outer_table_control_index,
                            ),
                        );
                        if let Some((x1, y1, x2, y2)) = path_node.connector_endpoints {
                            // 연결선: 선 선택 방식 (시작/끝 좌표 포함)
                            controls.push(format!(
                                "{{\"type\":\"line\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"x1\":{:.1},\"y1\":{:.1},\"x2\":{:.1},\"y2\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                                node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                                x1, y1, x2, y2,
                                si, pi, ci, cell_str, layer_str
                            ));
                        } else {
                            controls.push(format!(
                                "{{\"type\":\"shape\",\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"secIdx\":{},\"paraIdx\":{},\"controlIdx\":{}{}{}}}",
                                node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height,
                                si, pi, ci, cell_str, layer_str
                            ));
                        }
                        return;
                    }
                }
                _ => {}
            }
            for child in &node.children {
                collect_controls(child, controls, doc);
            }
        }

        let mut controls = Vec::new();
        self.with_page_tree_cached(page_num, |tree| {
            collect_controls(&tree.root, &mut controls, &self.document);
            Ok(())
        })?;

        Ok(format!("{{\"controls\":[{}]}}", controls.join(",")))
    }

    /// 구역의 문단들에서 초기 ColumnDef를 추출한다.
    pub(crate) fn find_initial_column_def(paragraphs: &[Paragraph]) -> ColumnDef {
        for para in paragraphs {
            for ctrl in &para.controls {
                if let Control::ColumnDef(cd) = ctrl {
                    return cd.clone();
                }
            }
        }
        ColumnDef::default()
    }

    /// 특정 문단에 적용되는 ColumnDef를 찾는다.
    /// 문단 순서대로 탐색하여 para_idx 이하에서 가장 마지막 ColumnDef를 반환한다.
    /// (한 구역 내에서 다단↔단일단 전환이 여러 번 일어날 수 있음)
    pub(crate) fn find_column_def_for_paragraph(
        paragraphs: &[Paragraph],
        para_idx: usize,
    ) -> ColumnDef {
        let mut last_cd = ColumnDef::default();
        for (i, para) in paragraphs.iter().enumerate() {
            if i > para_idx {
                break;
            }
            for ctrl in &para.controls {
                if let Control::ColumnDef(cd) = ctrl {
                    last_cd = cd.clone();
                }
            }
        }
        last_cd
    }

    /// 구역을 재조판하고 dirty로 표시한다.
    pub(crate) fn recompose_section(&mut self, section_idx: usize) {
        self.invalidate_page_tree_cache();
        if self.viewport_layout.is_some() {
            self.composed[section_idx].clear();
        } else {
            self.composed[section_idx] = compose_section_with_horizontal_shaping(
                &self.document.sections[section_idx],
                &self.styles,
            );
        }
        self.mark_section_dirty(section_idx);
        // 전체 문단 dirty (모두 재측정 필요)
        if section_idx < self.dirty_paragraphs.len() {
            self.dirty_paragraphs[section_idx] = None;
        }
    }

    /// Batch edits to known owners need only replace those composed paragraphs.
    /// Measure the whole section when the batch ends, as the previous section
    /// recomposition did. A viewport session keeps its existing invalidation path.
    pub(crate) fn recompose_edited_hosts(
        &mut self,
        section_idx: usize,
        hosts: impl IntoIterator<Item = usize>,
    ) {
        if !self.batch_mode || self.viewport_layout.is_some() {
            self.recompose_section(section_idx);
            return;
        }
        for para_idx in hosts {
            self.compose_edited_paragraph(section_idx, para_idx);
        }
        self.invalidate_page_tree_cache();
        self.mark_section_dirty(section_idx);
        if let Some(dirty) = self.dirty_paragraphs.get_mut(section_idx) {
            *dirty = None;
        }
    }

    /// A note insertion can change numbers on other paragraphs. Composition
    /// caches direct note markers; nested notes are consumed by measurement of
    /// their owning tables/shapes, which is invalidated for the entire section.
    pub(crate) fn recompose_note_hosts(&mut self, section_idx: usize, edited: Option<usize>) {
        if !self.batch_mode || self.viewport_layout.is_some() {
            self.recompose_section(section_idx);
            return;
        }
        let hosts: Vec<_> = self.document.sections[section_idx]
            .paragraphs
            .iter()
            .enumerate()
            .filter_map(|(index, paragraph)| {
                (edited == Some(index)
                    || paragraph.controls.iter().any(|control| {
                        matches!(control, Control::Footnote(_) | Control::Endnote(_))
                    }))
                .then_some(index)
            })
            .collect();
        self.recompose_edited_hosts(section_idx, hosts);
    }

    /// 구역을 dirty로 표시만 한다 (재조판 없이).
    /// 셀 내부 편집처럼 composed 데이터가 불변인 경우 사용.
    pub(crate) fn mark_section_dirty(&mut self, section_idx: usize) {
        self.mark_section_pagination_dirty(section_idx);
        self.invalidate_render_normalization_section(section_idx);
    }

    /// 구조가 안정적인 path edit에서 pagination만 dirty로 표시한다.
    ///
    /// 렌더 정규화의 section revision은 구조/기하 변경을 뜻하므로 여기서는 유지한다.
    /// 해당 path revision은 mutation 진입점에서 별도로 증가시킨다.
    pub(crate) fn mark_section_pagination_dirty(&mut self, section_idx: usize) {
        if section_idx < self.dirty_sections.len() {
            self.dirty_sections[section_idx] = true;
        }
        // 문단 dirty는 건드리지 않음 (셀 편집 시 문단 재측정 불필요)
    }

    /// section 구조·페이지 기하 변경으로 해당 normalization projection을 무효화한다.
    pub(crate) fn invalidate_render_normalization_section(&mut self, section_idx: usize) {
        if self.render_normalization.section_revisions.len() <= section_idx {
            self.render_normalization
                .section_revisions
                .resize(section_idx + 1, 0);
        }
        self.render_normalization.section_revisions[section_idx] =
            self.render_normalization.section_revisions[section_idx].wrapping_add(1);
    }

    /// 문단 dirty 비트 설정
    pub(crate) fn mark_paragraph_dirty(&mut self, section_idx: usize, para_idx: usize) {
        if section_idx >= self.dirty_paragraphs.len() {
            return;
        }
        let para_count = self.document.sections[section_idx].paragraphs.len();
        match &mut self.dirty_paragraphs[section_idx] {
            None => {
                // 전체 dirty 상태에서 선택적으로 전환:
                // 전체 dirty인데 특정 문단만 dirty로 설정하면 안 됨 → 이미 전체 dirty이므로 유지
                // (이 경우는 recompose_section 후 recompose_paragraph 호출 시 발생 불가)
            }
            Some(bits) => {
                bits.resize(para_count, false);
                if para_idx < bits.len() {
                    bits[para_idx] = true;
                }
            }
        }
    }

    /// 단일 문단만 재조판한다.
    pub(crate) fn recompose_paragraph(&mut self, section_idx: usize, para_idx: usize) {
        self.invalidate_page_tree_cache();
        self.compose_edited_paragraph(section_idx, para_idx);
        self.mark_section_dirty(section_idx);
        self.mark_paragraph_dirty(section_idx, para_idx);
    }

    /// 컨트롤 번호가 밀린 문단의 줄 구성을 새로 한다.
    ///
    /// 문서 모델에 문단을 직접 더해 줄 구성이 문단 수와 맞지 않으면 그 문단의 줄 구성이 없거나
    /// 다른 문단의 것이다. 그때는 구역 전체를 구성한다.
    pub(crate) fn recompose_moved_controls(&mut self, section_idx: usize, para_idx: usize) {
        let paragraphs = self.document.sections[section_idx].paragraphs.len();
        match self.composed.get(section_idx) {
            // 구역도 직접 더했다. 구성해 둔 것이 없으니 고칠 옛 번호도 없다.
            None => self.mark_section_dirty(section_idx),
            Some(composed) if self.viewport_layout.is_none() && composed.len() != paragraphs => {
                self.recompose_section(section_idx)
            }
            Some(_) => self.recompose_paragraph(section_idx, para_idx),
        }
    }

    pub(crate) fn recompose_body_paragraph_on_page(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        page: u32,
    ) {
        self.compose_edited_paragraph(section_idx, para_idx);
        self.refresh_render_normalized_body_paragraph_after_edit(section_idx, para_idx);
        self.mark_paragraph_dirty(section_idx, para_idx);
        self.invalidate_page_tree_cache_page(page);
    }

    fn compose_edited_paragraph(&mut self, section_idx: usize, para_idx: usize) {
        if self.viewport_layout.is_some() && para_idx >= self.composed[section_idx].len() {
            // The edited source will be composed when this paragraph is reached.
            return;
        }
        let _tabs = self.styles.section_tab_scope(
            self.document.sections[section_idx]
                .section_def
                .default_tab_spacing,
            self.dpi,
        );
        let para = &self.document.sections[section_idx].paragraphs[para_idx];
        self.composed[section_idx][para_idx] =
            compose_paragraph_with_horizontal_shaping(para, &self.styles);
    }

    /// composed 벡터에 새 문단 항목을 삽입한다 (문단 분할/붙여넣기 후).
    pub(crate) fn insert_composed_paragraph(&mut self, section_idx: usize, para_idx: usize) {
        self.invalidate_page_tree_cache();
        if self.viewport_layout.is_some() && para_idx > self.composed[section_idx].len() {
            self.mark_section_dirty(section_idx);
            return;
        }
        let _tabs = self.styles.section_tab_scope(
            self.document.sections[section_idx]
                .section_def
                .default_tab_spacing,
            self.dpi,
        );
        let para = &self.document.sections[section_idx].paragraphs[para_idx];
        let composed = compose_paragraph_with_horizontal_shaping(para, &self.styles);
        self.composed[section_idx].insert(para_idx, composed);
        self.mark_section_dirty(section_idx);
        // measured_sections: 인덱스 조정으로 기존 측정값 재사용 (전체 재측정 회피)
        if section_idx < self.measured_sections.len() {
            self.measured_sections[section_idx].shift_for_insert(para_idx);
        }
        // dirty_paragraphs: 삽입된 문단과 분할 원본만 dirty 표시
        if section_idx < self.dirty_paragraphs.len() {
            let para_count = self.document.sections[section_idx].paragraphs.len();
            let bits =
                self.dirty_paragraphs[section_idx].get_or_insert_with(|| vec![false; para_count]);
            // 기존 비트맵에 삽입 위치 추가 (후속 인덱스 shift)
            if para_idx <= bits.len() {
                bits.insert(para_idx, true);
            }
            // 비트맵 길이를 문단 수에 맞춤
            bits.resize(para_count, false);
            // 분할 원본 문단도 dirty
            if para_idx > 0 {
                bits[para_idx - 1] = true;
            }
        }
        // para_offset 누적 (수렴 감지용)
        while self.para_offset.len() <= section_idx {
            self.para_offset.push(0);
        }
        self.para_offset[section_idx] += 1;
    }

    /// composed 벡터에서 문단 항목을 제거한다 (문단 병합/삭제 후).
    pub(crate) fn remove_composed_paragraph(&mut self, section_idx: usize, para_idx: usize) {
        self.invalidate_page_tree_cache();
        if para_idx < self.composed[section_idx].len() {
            self.composed[section_idx].remove(para_idx);
        }
        self.mark_section_dirty(section_idx);
        // measured_sections: 인덱스 조정으로 기존 측정값 재사용
        if section_idx < self.measured_sections.len() {
            self.measured_sections[section_idx].shift_for_remove(para_idx);
        }
        // dirty_paragraphs: 병합 대상 문단만 dirty 표시
        if section_idx < self.dirty_paragraphs.len() {
            let para_count = self.document.sections[section_idx].paragraphs.len();
            let bits =
                self.dirty_paragraphs[section_idx].get_or_insert_with(|| vec![false; para_count]);
            if para_idx < bits.len() {
                bits.remove(para_idx);
            }
            bits.resize(para_count, false);
            // 병합 결과 문단 dirty
            if para_idx < bits.len() {
                bits[para_idx] = true;
            }
            if para_idx > 0 && para_idx - 1 < bits.len() {
                bits[para_idx - 1] = true;
            }
        }
        // para_offset 누적 (수렴 감지용)
        while self.para_offset.len() <= section_idx {
            self.para_offset.push(0);
        }
        self.para_offset[section_idx] -= 1;
    }

    pub(crate) fn table_text_reflowed_path_exists(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> bool {
        let Some(Control::Table(table)) = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(|paragraph| paragraph.controls.get(control_idx))
        else {
            return false;
        };
        self.render_normalization
            .text_reflowed_tables
            .contains(&super::super::TableTextReflowKey::from_table(table))
    }

    pub(crate) fn forget_text_reflowed_tables_in_paragraph_at(
        &mut self,
        section_idx: usize,
        paragraph_idx: usize,
    ) {
        let keys = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(paragraph_idx))
            .map(|paragraph| {
                paragraph
                    .controls
                    .iter()
                    .filter_map(|control| match control {
                        Control::Table(table) => {
                            Some(super::super::TableTextReflowKey::from_table(table))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        for key in keys {
            self.render_normalization.text_reflowed_tables.remove(&key);
        }
    }

    pub(crate) fn text_reflowed_table_control_indices_at(
        &self,
        section_idx: usize,
        paragraph_idx: usize,
    ) -> Vec<usize> {
        self.document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(paragraph_idx))
            .map(|paragraph| {
                paragraph
                    .controls
                    .iter()
                    .enumerate()
                    .filter_map(|(control_index, control)| match control {
                        Control::Table(table)
                            if self
                                .render_normalization
                                .text_reflowed_tables
                                .contains(&super::super::TableTextReflowKey::from_table(table)) =>
                        {
                            Some(control_index)
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(crate) fn inherit_text_reflowed_table_controls(
        &mut self,
        section_idx: usize,
        paragraph_idx: usize,
        control_offset: usize,
        source_control_indices: &[usize],
    ) -> Result<(), HwpError> {
        for &source_control_index in source_control_indices {
            self.mark_table_text_reflowed_after_edit(
                section_idx,
                paragraph_idx,
                control_offset.saturating_add(source_control_index),
            )?;
        }
        Ok(())
    }

    pub(crate) fn text_reflowed_table_paths_for_snapshot(
        &self,
    ) -> super::super::table_reflow_owners::TableReflowSnapshot {
        let mut paths = super::super::table_reflow_owners::TableReflowSnapshot::new();
        let owners = &self.render_normalization.text_reflowed_tables;
        for (section_index, section) in self.document.sections.iter().enumerate() {
            for (paragraph_index, paragraph) in section.paragraphs.iter().enumerate() {
                for (control_index, control) in paragraph.controls.iter().enumerate() {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    let key = super::super::TableTextReflowKey::from_table(table);
                    if owners.contains(&key) {
                        paths.insert(
                            crate::renderer::render_normalization::RenderPath {
                                section_index,
                                parent_paragraph_index: paragraph_index,
                                entries: Vec::new(),
                                target_control_index: Some(control_index),
                            },
                            owners.owns_body_shift(&key),
                        );
                    }
                }
            }
        }
        paths
    }

    pub(crate) fn restore_text_reflowed_tables_from_snapshot(
        &mut self,
        paths: &super::super::table_reflow_owners::TableReflowSnapshot,
    ) {
        self.render_normalization.text_reflowed_tables.clear();
        for (path, body_shift) in paths {
            let Some(control_index) = path.target_control_index else {
                continue;
            };
            if let Some(Control::Table(table)) = self
                .document
                .sections
                .get(path.section_index)
                .and_then(|section| section.paragraphs.get(path.parent_paragraph_index))
                .and_then(|paragraph| paragraph.controls.get(control_index))
            {
                let key = super::super::TableTextReflowKey::from_table(table);
                let owners = &mut self.render_normalization.text_reflowed_tables;
                if *body_shift {
                    owners.insert_body_shift(key);
                } else {
                    owners.insert(key);
                }
            }
        }
    }

    /// 모든 구역을 dirty로 표시한다.
    pub(crate) fn mark_all_sections_dirty(&mut self) {
        for d in &mut self.dirty_sections {
            *d = true;
        }
        self.render_normalization
            .section_revisions
            .resize(self.document.sections.len(), 0);
        for revision in &mut self.render_normalization.section_revisions {
            *revision = revision.wrapping_add(1);
        }
        self.render_normalization.document_epoch =
            self.render_normalization.document_epoch.wrapping_add(1);
        self.render_normalization.path_revisions.clear();
    }

    /// 원본 IR 은 그대로 두고, 거기서 파생된 렌더 상태를 전부 원본에서 다시 만든다.
    ///
    /// `document` 는 읽기만 한다 — 편집이 아니라 **메모된 파생본이 더는 원본과 대응하지
    /// 않게 된 순간**에 부르는 연산이다. 문서를 통째로 갈아끼운 직후(`set_document`,
    /// 스냅샷 복원), 그리고 파생본을 만든 코드 자체가 교체된 직후(핫패치)가 그 순간이다.
    ///
    /// 증분 게이트(`dirty_sections`·`section_revisions`·`dirty_paragraphs`·`measured_sections`)는
    /// 모두 "원본이 그대로면 파생본을 재사용한다"는 한 가지 규칙이라, 원본이 그대로인 채
    /// 파생본만 못 믿게 된 상황을 스스로 판별할 수 없다. 그래서 이 메서드가 게이트가 읽는
    /// 상태를 전부 비우고 재조판까지 한 번에 끝낸다 — 돌아온 뒤 "나중에 다시 계산해야
    /// 한다"고 남겨 두는 표식은 없다.
    ///
    /// 파생 순서는 소비 순서와 같다: 스타일 → exact source/context → 문단 구성 →
    /// (정규화·측정) → 페이지네이션 → 페이지 트리. 앞 단계를 뒤 단계보다 늦게
    /// 만들면 같은 패스 안에서 옛 값이 섞인다.
    pub(crate) fn rebuild_derived_state(&mut self) {
        self.pending_cell_format_vpos = false;
        crate::renderer::equation::document_alignment::prepare(&mut self.document);
        self.rebuild_resolved_styles();
        self.rebuild_embedded_exact_font_sources();
        self.refresh_legacy_symbol_rows_after_font_change();
        self.recompose_all_with_horizontal_shaping();
        self.mark_all_sections_dirty();
        self.measured_tables.clear();
        self.measured_sections.clear();
        self.dirty_paragraphs.clear();
        self.para_column_map.clear();
        self.invalidate_page_tree_cache();
        self.overflow_links_cache.borrow_mut().clear();
        self.paginate();
        self.sync_loaded_frame_text_balance();
    }

    /// Batch 모드가 아닐 때만 paginate를 실행한다.
    /// Command 메서드에서 self.paginate() 대신 호출한다.
    /// [#2424] 최신 deferred descriptor를 shadow pagination job으로 승격한다.
    /// 지원하지 않는 문서 형상은 공개 pagination을 건드리지 않고 Fallback을 반환한다.
    pub fn begin_deferred_pagination(
        &mut self,
        fragment_budget: usize,
    ) -> DeferredPaginationStepResult {
        self.pending_pagination_job = None;
        let Some(descriptor) = self.deferred_pagination_descriptor.clone() else {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::None,
                revision: self.deferred_pagination_revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        };
        if !descriptor.cell_flow_changed
            || self.deferred_pagination_target_status(&descriptor)
                != DeferredPaginationTargetStatus::Current
            || self.document.sections.len() != 1
        {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Fallback,
                revision: descriptor.revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        }

        self.compute_render_normalized();
        let section_index = descriptor.section_index;
        let Some(section) = self.document.sections.get(section_index) else {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Fallback,
                revision: descriptor.revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        };
        let source_revision = self.render_normalization.section_revisions[section_index];
        let normalized = self
            .render_normalization
            .sections
            .get(section_index)
            .and_then(|entry| entry.as_ref())
            .filter(|entry| entry.source_revision == source_revision);
        let paragraphs: &[Paragraph] = match normalized {
            Some(normalized) => &normalized.paragraphs[..],
            None => &section.paragraphs,
        };
        let composed: &[ComposedParagraph] = match normalized {
            Some(normalized) => &normalized.composed[..],
            None => match self.composed.get(section_index) {
                Some(composed) => composed,
                None => {
                    return DeferredPaginationStepResult {
                        state: DeferredPaginationJobState::Fallback,
                        revision: descriptor.revision,
                        fragments_processed: 0,
                        page_count: self.page_count(),
                    };
                }
            },
        };
        let profile = self.effective_layout_profile();
        let hwp3_origin_flow_spacing_before = uses_hwp3_origin_flow_spacing_before(&self.document);
        let measurer = HeightMeasurer::new(self.dpi)
            .with_hwp3_variant(profile.hwp3_layout())
            .with_stored_geometry_policy(profile.stored_geometry_policy())
            .with_native_hwp5(profile.hwp5_stored_pagination_layout())
            .with_hwpx_stored_layout(profile.hwpx_stored_layout())
            .with_hwp5_origin_hwpx(profile.hwp5_origin_hwpx())
            .with_session_edited(profile.session_edited())
            .with_hwp3_origin_flow_spacing_before(hwp3_origin_flow_spacing_before)
            .with_section_column_spacing_hu(i32::from(section.section_def.column_spacing));
        let column_def = Self::find_initial_column_def(paragraphs);
        let layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &column_def, self.dpi);
        let column_width = layout
            .column_areas
            .first()
            .map(|area| area.width)
            .unwrap_or(layout.body_area.width);
        let measured = if self
            .measured_sections
            .get(section_index)
            .is_some_and(|cached| !cached.fallback_paragraphs.is_empty())
        {
            measurer.measure_section_selective(
                paragraphs,
                composed,
                &self.styles,
                &self.measured_sections[section_index],
                self.dirty_paragraphs
                    .get(section_index)
                    .and_then(|dirty| dirty.as_deref()),
                Some(column_width),
            )
        } else {
            measurer.measure_section(paragraphs, composed, &self.styles, Some(column_width))
        };
        let typesetter = TypesetEngine::new(self.dpi)
            .with_section_column_spacing_hu(i32::from(section.section_def.column_spacing))
            .with_render_normalization(std::sync::Arc::clone(&self.render_normalization.overlay));
        let Some(renderer_job) = typesetter.begin_resumable_table_pagination(
            paragraphs,
            composed,
            &self.styles,
            &section.section_def.page_def,
            &column_def,
            section_index,
            &measured.tables,
            section.section_def.hide_empty_line,
            profile,
            hwp3_origin_flow_spacing_before,
            Some(&section.section_def.footnote_shape),
            descriptor.para_index,
            descriptor.control_index,
            fragment_budget,
        ) else {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Fallback,
                revision: descriptor.revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        };
        self.pending_pagination_job = Some(PendingPaginationJob {
            descriptor: descriptor.clone(),
            renderer_job,
            measured,
        });
        DeferredPaginationStepResult {
            state: DeferredPaginationJobState::Pending,
            revision: descriptor.revision,
            fragments_processed: 0,
            page_count: self.page_count(),
        }
    }

    /// [#2424] shadow job에서 fragment budget만큼 전진한다.
    /// 완료 전에는 기존 공개 pagination과 render tree cache를 유지한다.
    pub fn step_deferred_pagination(
        &mut self,
        fragment_budget: usize,
    ) -> DeferredPaginationStepResult {
        let Some(mut pending) = self.pending_pagination_job.take() else {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::None,
                revision: self.deferred_pagination_revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        };
        let revision = pending.descriptor.revision;
        if self.deferred_pagination_target_status(&pending.descriptor)
            != DeferredPaginationTargetStatus::Current
        {
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Stale,
                revision,
                fragments_processed: 0,
                page_count: self.page_count(),
            };
        }

        let (paragraph_index, control_index) =
            TypesetEngine::resumable_table_target(&pending.renderer_job);
        let step = {
            let Some(section) = self.document.sections.get(pending.descriptor.section_index) else {
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Stale,
                    revision,
                    fragments_processed: 0,
                    page_count: self.page_count(),
                };
            };
            // Continue in the same normalized IR used by begin/measurement.
            let paragraphs = self.section_render_paragraphs(pending.descriptor.section_index);
            let Some(paragraph) = paragraphs.get(paragraph_index) else {
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Stale,
                    revision,
                    fragments_processed: 0,
                    page_count: self.page_count(),
                };
            };
            let Some(Control::Table(table)) = paragraph.controls.get(control_index) else {
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Stale,
                    revision,
                    fragments_processed: 0,
                    page_count: self.page_count(),
                };
            };
            let Some(measured_table) = pending.measured.tables.iter().find(|measured| {
                measured.para_index == paragraph_index && measured.control_index == control_index
            }) else {
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Stale,
                    revision,
                    fragments_processed: 0,
                    page_count: self.page_count(),
                };
            };
            TypesetEngine::new(self.dpi)
                .with_section_column_spacing_hu(i32::from(section.section_def.column_spacing))
                .with_render_normalization(std::sync::Arc::clone(
                    &self.render_normalization.overlay,
                ))
                .step_resumable_table_pagination(
                    &mut pending.renderer_job,
                    paragraph,
                    paragraphs,
                    table,
                    measured_table,
                    &self.styles,
                    fragment_budget,
                )
        };
        if !step.complete {
            self.pending_pagination_job = Some(pending);
            return DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Pending,
                revision,
                fragments_processed: step.fragments_processed,
                page_count: self.page_count(),
            };
        }

        let section_index = pending.descriptor.section_index;
        let result = {
            let section = &self.document.sections[section_index];
            let Some(mut result) = TypesetEngine::new(self.dpi)
                .with_section_column_spacing_hu(i32::from(section.section_def.column_spacing))
                .with_render_normalization(std::sync::Arc::clone(
                    &self.render_normalization.overlay,
                ))
                .finish_resumable_table_pagination(
                    pending.renderer_job,
                    self.section_render_paragraphs(section_index),
                    section_index,
                )
            else {
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Fallback,
                    revision,
                    fragments_processed: step.fragments_processed,
                    page_count: self.page_count(),
                };
            };
            apply_page_number_layouts_for_section(&mut result, section);
            assign_master_pages_for_section(&mut result, section_index, section, &None, &None);
            result
        };
        if self.pagination.len() <= section_index {
            self.pagination
                .resize_with(section_index + 1, || PaginationResult {
                    pages: Vec::new(),
                    wrap_around_paras: Vec::new(),
                    hidden_empty_paras: std::collections::HashSet::new(),
                    pre_emitted_host_paras: std::collections::HashSet::new(),
                    offset_spent_hosts: std::collections::HashSet::new(),
                    pre_emitted_host_heights: std::collections::HashMap::new(),
                    pre_emitted_host_content_heights: std::collections::HashMap::new(),
                    endnotes: Vec::new(),
                    endnote_paragraphs: Vec::new(),
                    endnote_para_sources: Vec::new(),
                    endnote_measured_tables: Vec::new(),
                    endnote_between_notes_hu: 0,
                    endnote_separator_above_hu: 0,
                    endnote_separator_below_hu: 0,
                });
        }
        self.pagination[section_index] = result;
        if self.measured_tables.len() <= section_index {
            self.measured_tables
                .resize_with(section_index + 1, Vec::new);
        }
        if self.measured_sections.len() <= section_index {
            self.measured_sections
                .resize_with(section_index + 1, || MeasuredSection {
                    fallback_paragraphs: Vec::new(),
                    tables: Vec::new(),
                });
        }
        let tac_host_rows = self.tac_host_row_candidates();
        self.measured_tables[section_index] = pending.measured.tables.clone();
        self.measured_tables[section_index]
            .extend_from_slice(&self.pagination[section_index].endnote_measured_tables);
        self.measured_sections[section_index] = pending.measured;
        self.dirty_sections
            .resize(self.document.sections.len(), false);
        self.dirty_sections[section_index] = false;
        self.dirty_paragraphs
            .resize_with(self.document.sections.len(), || None);
        let paragraph_count = self.document.sections[section_index].paragraphs.len();
        self.dirty_paragraphs[section_index] = Some(vec![false; paragraph_count]);
        self.para_column_map
            .resize_with(self.document.sections.len(), Vec::new);
        self.para_column_map[section_index] = vec![0; paragraph_count];
        for offset in &mut self.para_offset {
            *offset = 0;
        }
        self.deferred_pagination_descriptor = None;
        self.invalidate_page_tree_cache();
        self.body_page_field_error = None;
        let field_breaks =
            vec![std::collections::HashSet::new(); self.document.sections.len().max(1)];
        self.settle_body_page_fields(&field_breaks);
        // 높이가 바뀐 글자처럼 취급 표의 저장 줄을 맞췄으면 그 줄로 다시 나눈다.
        if self.sync_tac_host_rows(&tac_host_rows)
            || self.join_displaced_page_origins(&mut Default::default())
        {
            self.paginate();
        }
        let completed_page_count = self.pagination[section_index].pages.len() as u32;
        DeferredPaginationStepResult {
            state: DeferredPaginationJobState::Complete,
            revision,
            fragments_processed: step.fragments_processed,
            page_count: completed_page_count.max(1),
        }
    }

    pub fn cancel_deferred_pagination(&mut self) -> bool {
        self.pending_pagination_job.take().is_some()
    }

    /// 저장/인쇄/명시 flush용 동기 barrier. resumable job을 끝까지 drain하고,
    /// 시작 불가 또는 stale이면 기존 full pagination으로 복구한다.
    pub fn flush_deferred_pagination(&mut self) -> DeferredPaginationStepResult {
        if self.pending_pagination_job.is_none() {
            let begin = self.begin_deferred_pagination(usize::MAX);
            if begin.state != DeferredPaginationJobState::Pending {
                self.paginate();
                return DeferredPaginationStepResult {
                    state: DeferredPaginationJobState::Fallback,
                    revision: self.deferred_pagination_revision,
                    fragments_processed: 0,
                    page_count: self.page_count(),
                };
            }
        }
        let step = self.step_deferred_pagination(usize::MAX);
        if step.state == DeferredPaginationJobState::Complete {
            step
        } else {
            self.paginate();
            DeferredPaginationStepResult {
                state: DeferredPaginationJobState::Fallback,
                revision: self.deferred_pagination_revision,
                fragments_processed: step.fragments_processed,
                page_count: self.page_count(),
            }
        }
    }

    pub(crate) fn paginate_if_needed(&mut self) {
        self.sync_inline_object();
        if !self.batch_mode {
            self.paginate();
        }
    }

    /// 편집 API(누름틀 채움·전체 치환 등)가 `recompose_section` 으로 남긴 dirty
    /// 구역을 즉시 재페이지네이션하는 공개 표면 — 같은 인스턴스에서 편집 직후
    /// 페이지 어휘(page_count·페이지 텍스트·렌더·grep 의 page 주소)를 읽는
    /// 세션형 소비자(mcp-serve 핸들)가 호출한다. 무상태 CLI 는 편집 후 곧바로
    /// 직렬화·종료하므로 부르지 않는다. batch 모드에서는 Command 흐름과 같은
    /// 규약으로 미룬다.
    pub fn repaginate_if_needed(&mut self) {
        self.paginate_if_needed();
    }

    /// 모든 구역을 페이지로 분할한다 (dirty 구역만 재처리, 증분 표 측정).
    ///
    /// [Task #1046] 사후 reflow(A) 접근은 페이지네이터↔렌더러 측정 드리프트로 인해
    /// overflow 를 줄이지 못함이 확인되어(stage3 findings) 단일 패스로 둔다. 근본 해소는
    /// 측정 통일(B). `paginate_pass` 의 `force_break_before` 훅과 `LayoutOverflow` 의
    /// section_index/is_first_in_column 계측은 측정 통일 작업의 진단·후속용으로 유지한다.
    pub(crate) fn paginate(&mut self) {
        if let Some(viewport) = &self.viewport_layout {
            let demand = viewport.demand;
            self.invalidate_viewport_after_edit();
            // Existing edit commands can query their caret immediately after this call.
            // Rebuild only enough of the dirty flow to make that viewport available.
            while self
                .viewport_layout
                .as_ref()
                .is_some_and(|layout| !layout.complete)
                && self.viewport_progress().ready_pages <= demand as usize
            {
                self.advance_viewport_layout(demand, 4);
            }
            return;
        }
        match self.paginate_with_storage(&crate::storage::Unbounded) {
            Ok(v) => v,
            Err(never) => match never {},
        }
    }

    pub(crate) fn paginate_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.paginate_with_clean_prefix(storage, 0)
    }

    /// A synchronous edit changes the cells of one section. Earlier body tables
    /// retain their owners. Deferred, batched or partial jobs have no such proof.
    pub(crate) fn paginate_after_cell_text_edit(&mut self, section: usize) {
        if section == 0
            || self.batch_mode
            || self.viewport_layout.is_some()
            || self.pending_pagination_job.is_some()
            || self.deferred_pagination_descriptor.is_some()
            || self.dirty_sections.len() != self.document.sections.len()
            || self
                .dirty_sections
                .iter()
                .enumerate()
                .any(|(i, &dirty)| dirty && i != section)
        {
            self.paginate_if_needed();
            return;
        }
        let Ok(()) = self.paginate_with_clean_prefix(&crate::storage::Unbounded, section);
    }

    fn paginate_with_clean_prefix<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
        clean_prefix: usize,
    ) -> Result<(), S::Error> {
        self.pending_pagination_job = None;
        let sec_count = self.document.sections.len().max(1);
        let empty_breaks: Vec<std::collections::HashSet<usize>> = {
            let mut out = storage.vec(sec_count)?;
            out.resize_with(sec_count, std::collections::HashSet::new);
            out
        };
        self.body_page_field_error = None;
        self.paginate_viewport_pass_with_storage(&empty_breaks, None, clean_prefix, storage)?;
        self.settle_body_page_fields(&empty_breaks);
        // [#2424] full path가 최신 dirty state를 반영했으므로 deferred target을 소비한다.
        // 이후 resumable job도 shadow result commit 성공 시 같은 수명 규칙을 적용한다.
        self.deferred_pagination_descriptor = None;

        Ok(())
    }

    pub(super) fn paginate_pass(&mut self, force_breaks: &[std::collections::HashSet<usize>]) {
        match self.paginate_pass_with_storage(force_breaks, &crate::storage::Unbounded) {
            Ok(v) => v,
            Err(never) => match never {},
        }
    }

    pub(crate) fn paginate_pass_with_storage<S: crate::storage::Storage>(
        &mut self,
        force_breaks: &[std::collections::HashSet<usize>],
        storage: &S,
    ) -> Result<(), S::Error> {
        self.paginate_viewport_pass_with_storage(force_breaks, None, 0, storage)
    }

    pub(crate) fn settle_viewport_fields(
        &mut self,
        force_breaks: &[std::collections::HashSet<usize>],
    ) {
        self.body_page_field_error = None;
        self.settle_body_page_fields(force_breaks);
    }

    pub(crate) fn paginate_viewport_pass_with_storage<S: crate::storage::Storage>(
        &mut self,
        force_breaks: &[std::collections::HashSet<usize>],
        mut viewport: Option<(
            &mut crate::document_core::ViewportLayout,
            std::num::NonZeroUsize,
        )>,
        clean_prefix: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 쪽을 넘겨 온 자리는 앞 쪽부터 차례로 드러나므로 긴 문서에서는 여러 번 되풀이한다.
        // 스스로를 다시 부르면 WASM 스택이 넘친다.
        let mut clean_prefix = clean_prefix;
        let mut opened = Default::default();
        while self.paginate_viewport_once(
            force_breaks,
            viewport
                .as_mut()
                .map(|(state, budget)| (&mut **state, *budget)),
            clean_prefix,
            &mut opened,
            storage,
        )? {
            clean_prefix = 0;
        }
        Ok(())
    }

    /// 쪽을 한 번 나눈다. 저장 줄을 맞춰 다시 나눠야 하면 `true`다.
    fn paginate_viewport_once<S: crate::storage::Storage>(
        &mut self,
        force_breaks: &[std::collections::HashSet<usize>],
        mut viewport: Option<(
            &mut crate::document_core::ViewportLayout,
            std::num::NonZeroUsize,
        )>,
        clean_prefix: usize,
        opened: &mut crate::document_core::tac_host_rows::OpenedPages,
        storage: &S,
    ) -> Result<bool, S::Error> {
        // [#4968 R4C-3] 이번 pass의 모든 fresh-layout 경로가 동일한 exact-source
        // generation을 읽는다. 등록 source가 없으면 None으로 K0 fast path를 고정한다.
        self.ensure_exact_font_measurement_contexts();
        // [#7436] 편집으로 문단이 늘거나 줄면 뒤 번호가 바뀐다. 측정·배치 전에 문서 순서로
        // 번호 문자열을 다시 정해 두 경로가 같은 값을 쓰게 한다.
        if viewport.as_ref().is_none_or(|(state, _)| !state.started) {
            crate::renderer::layout::assign_numbering_markers(
                &mut self.document.sections,
                &self.styles,
            );
        }
        if let Some((state, _)) = viewport.as_mut() {
            state.started = true;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let issue2424_profile_enabled =
            std::env::var("RHWP_2424_PROFILE").is_ok_and(|value| !value.is_empty() && value != "0");
        #[cfg(target_arch = "wasm32")]
        let issue2424_profile_enabled = false;
        let issue2424_pass_started = issue2424_profile_enabled.then(std::time::Instant::now);
        let issue2424_warm_sections = self
            .measured_sections
            .iter()
            .filter(|section| !section.fallback_paragraphs.is_empty())
            .count();
        let issue2424_dirty_sections = self
            .dirty_sections
            .iter()
            .copied()
            .filter(|dirty| *dirty)
            .count();
        let issue2424_invalidate_started = issue2424_profile_enabled.then(std::time::Instant::now);
        if viewport.is_none() {
            if clean_prefix == 0
                || !self.layout_engine.can_retain_cell_units(
                    self.effective_layout_profile(),
                    self.pagination
                        .iter()
                        .flat_map(|s| s.pages.iter().map(|p| p.layout.body_area.height)),
                )
            {
                self.invalidate_page_tree_cache();
            } else {
                // Only retain cells owned by the source IR. A projected copy,
                // temporary endnote, inherited header or unwrapped table can be
                // rebuilt independently, even if the host section is clean.
                let tables = self
                    .measured_tables
                    .iter()
                    .take(clean_prefix)
                    .enumerate()
                    .flat_map(|(idx, measured)| {
                        let paragraphs = &self.document.sections[idx].paragraphs;
                        measured.iter().filter_map(move |m| {
                            let control = paragraphs
                                .get(m.para_index)?
                                .controls
                                .get(m.control_index)?;
                            match control {
                                Control::Table(table) if m.unwrapped_table_depth == 0 => {
                                    Some(table.as_ref())
                                }
                                _ => None,
                            }
                        })
                    });
                self.page_generations.borrow_mut().invalidate_all();
                self.clear_page_tree_storage();
                self.layout_engine.retain_stable_cell_units(tables);
            }
        }
        let issue2424_invalidate_elapsed = issue2424_invalidate_started
            .map(|started| started.elapsed())
            .unwrap_or_default();
        // 이번에 바뀐 문단의 글자처럼 취급 표는 측정 뒤 저장 줄을 맞춘다(아래 끝).
        let tac_host_rows = self.tac_host_row_candidates();
        // [#2308] #2004 revision cache와 #2195 sparse overlay를 source IR에서 갱신한다.
        let issue2424_normalize_started = issue2424_profile_enabled.then(std::time::Instant::now);
        if let Some((state, _)) = viewport
            .as_ref()
            .filter(|(state, _)| state.active.is_some())
        {
            if let Some(section) = self.render_normalization.sections[state.section].as_mut() {
                let projected = Arc::make_mut(&mut section.composed);
                let base = &self.composed[state.section];
                for (index, source) in base.iter().enumerate().skip(projected.len()) {
                    let kind = section.viewport_composition[index];
                    let next = compose_normalized_line(
                        &section.paragraphs[index],
                        Some(source),
                        kind,
                        &self.styles,
                        storage,
                    )?;
                    storage.push(projected, next)?;
                }
            }
        } else {
            self.compute_render_normalized_range_with_storage(
                viewport.as_ref().map(|(state, _)| state.section),
                storage,
            )?;
        }
        let issue2424_normalize_elapsed = issue2424_normalize_started
            .map(|started| started.elapsed())
            .unwrap_or_default();
        let issue2424_setup_started = issue2424_profile_enabled.then(std::time::Instant::now);
        let paginator = Paginator::new(self.dpi);
        let hwp3_origin_flow_spacing_before = uses_hwp3_origin_flow_spacing_before(&self.document);
        // [#2403] 소스분기 파생 일원화 — HWPX 시멘틱/HWP5→HWPX 마커/HWP3 변환본
        // 판단은 Document::layout_profile 이 단일 소유 (Issue #1770 규칙 승계).
        // 세션 호환 모드(hangul2024)는 effective_layout_profile 이 합성한다.
        let profile = self.effective_layout_profile();
        let measurer = HeightMeasurer::new(self.dpi)
            .with_hwp3_variant(profile.hwp3_layout())
            .with_stored_geometry_policy(profile.stored_geometry_policy())
            .with_native_hwp5(profile.hwp5_stored_pagination_layout())
            .with_hwpx_stored_layout(profile.hwpx_stored_layout())
            .with_hwp5_origin_hwpx(profile.hwp5_origin_hwpx())
            .with_session_edited(profile.session_edited())
            .with_hwp3_origin_flow_spacing_before(hwp3_origin_flow_spacing_before)
            .with_render_normalization(std::sync::Arc::clone(&self.render_normalization.overlay));

        if self.document.sections.is_empty() {
            self.pagination.clear();
            self.measured_tables.clear();
            self.measured_sections.clear();
            let default_section = Section::default();
            let empty_composed: Vec<ComposedParagraph> = Vec::new();
            let measured = measurer.measure_section_with_storage(
                &default_section.paragraphs,
                &empty_composed,
                &self.styles,
                None,
                storage,
            )?;
            let result = paginator.paginate_with_measured_with_storage(
                &default_section.paragraphs,
                &measured,
                &default_section.section_def.page_def,
                &ColumnDef::default(),
                0,
                &self.styles.para_styles,
                storage,
            )?;
            storage.push(&mut self.pagination, result)?;
            storage.push(
                &mut self.measured_tables,
                crate::storage::try_clone(&measured.tables, storage)?,
            )?;
            storage.push(&mut self.measured_sections, measured)?;
            return Ok(false);
        }

        // 벡터 크기 동기화
        let sec_count = self.document.sections.len();
        while self.pagination.len() < sec_count {
            storage.push(
                &mut self.pagination,
                PaginationResult {
                    pages: Vec::new(),
                    wrap_around_paras: Vec::new(),
                    hidden_empty_paras: std::collections::HashSet::new(),
                    pre_emitted_host_paras: std::collections::HashSet::new(),
                    offset_spent_hosts: std::collections::HashSet::new(),
                    pre_emitted_host_heights: std::collections::HashMap::new(),
                    pre_emitted_host_content_heights: std::collections::HashMap::new(),
                    endnotes: Vec::new(),
                    endnote_paragraphs: Vec::new(),
                    endnote_para_sources: Vec::new(),
                    endnote_measured_tables: Vec::new(),
                    endnote_between_notes_hu: 0,
                    endnote_separator_above_hu: 0,
                    endnote_separator_below_hu: 0,
                },
            )?;
        }
        self.pagination.truncate(sec_count);
        while self.para_column_map.len() < sec_count {
            storage.push(&mut self.para_column_map, Vec::new())?;
        }
        self.para_column_map.truncate(sec_count);
        while self.measured_tables.len() < sec_count {
            storage.push(&mut self.measured_tables, Vec::new())?;
        }
        self.measured_tables.truncate(sec_count);
        let additional_dirty = sec_count.saturating_sub(self.dirty_sections.len());
        storage.reserve(&mut self.dirty_sections, additional_dirty)?;
        self.dirty_sections.resize(sec_count, true);
        self.dirty_sections.truncate(sec_count);
        // 앞 구역의 문서 끝 미주는 마지막 구역이 모아 그린다. 미주가 있거나 마지막 구역이
        // 그 미주를 그리고 있던 앞 구역이 바뀌면 마지막 구역도 다시 조판한다.
        if let Some(last) = sec_count.checked_sub(1) {
            let renders_notes_of_dirty_section = (0..last).any(|idx| {
                self.dirty_sections[idx]
                    && (self.document.sections[idx]
                        .paragraphs
                        .iter()
                        .enumerate()
                        .any(|(pi, para)| {
                            !crate::renderer::pagination::paragraph_endnote_refs(idx, pi, para)
                                .is_empty()
                        })
                        || self.pagination[last]
                            .endnote_para_sources
                            .iter()
                            .any(|src| src.section_index == idx))
            });
            if renders_notes_of_dirty_section {
                self.dirty_sections[last] = true;
            }
        }
        while self.measured_sections.len() < sec_count {
            storage.push(
                &mut self.measured_sections,
                MeasuredSection {
                    fallback_paragraphs: Vec::new(),
                    tables: Vec::new(),
                },
            )?;
        }
        self.measured_sections.truncate(sec_count);
        while self.dirty_paragraphs.len() < sec_count {
            storage.push(&mut self.dirty_paragraphs, None)?;
        }
        self.dirty_paragraphs.truncate(sec_count);
        // 구역 간 쪽번호 위치/번호 상속
        let mut carry_page_number_pos: Option<crate::model::control::PageNumberPos> = None;
        let mut carry_last_page_number: u32 = 0; // 이전 구역의 마지막 쪽번호

        // 구역 간 머리말/꼬리말 상속 (이전 구역의 홀수/짝수 페이지별 carry)
        use crate::renderer::pagination::HeaderFooterRef;
        let mut carry_header_odd: Option<HeaderFooterRef> = None;
        let mut carry_header_even: Option<HeaderFooterRef> = None;
        let mut carry_footer_odd: Option<HeaderFooterRef> = None;
        let mut carry_footer_even: Option<HeaderFooterRef> = None;
        let mut carry_master_odd: Option<MasterPageRef> = None;
        let mut carry_master_even: Option<MasterPageRef> = None;

        // [Task #1046] reflow force-break hint (구역별). reflow 루프(paginate)가 누적해 전달.
        let empty_breaks: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let issue2424_setup_elapsed = issue2424_setup_started
            .map(|started| started.elapsed())
            .unwrap_or_default();
        let mut issue2424_measure_elapsed = std::time::Duration::ZERO;
        let mut issue2424_typeset_elapsed = std::time::Duration::ZERO;
        let mut issue2424_postprocess_elapsed = std::time::Duration::ZERO;
        for (idx, section) in self.document.sections.iter().enumerate() {
            if viewport
                .as_ref()
                .is_some_and(|(state, _)| idx > state.section)
            {
                break;
            }
            let _tabs = self
                .styles
                .section_tab_scope(section.section_def.default_tab_spacing, self.dpi);
            if !self.dirty_sections[idx] {
                // dirty가 아닌 구역에서도 carry를 업데이트
                if let Some(pages) = self.pagination.get(idx) {
                    if let Some(last) = pages.pages.last() {
                        if last.page_number_pos.is_some() {
                            carry_page_number_pos =
                                crate::storage::try_clone(&last.page_number_pos, storage)?;
                        }
                        carry_last_page_number = last.page_number;
                    }
                }
                update_header_footer_carry_from_section(
                    idx,
                    section,
                    &mut carry_header_odd,
                    &mut carry_header_even,
                    &mut carry_footer_odd,
                    &mut carry_footer_even,
                    storage,
                )?;
                update_master_page_carry_from_section(
                    idx,
                    section,
                    &mut carry_master_odd,
                    &mut carry_master_even,
                );
                continue;
            }

            // [#2004] render-전용 정규화본(부동 이미지 스택 인라인 재분류) 우선. 원본 무손상.
            // 직접 필드 접근으로 disjoint-borrow 유지(이후 self.measured_* 가변 대입과 공존).
            let source_revision = self.render_normalization.section_revisions[idx];
            let norm = self
                .render_normalization
                .sections
                .get(idx)
                .and_then(|section| section.as_ref())
                .filter(|section| section.source_revision == source_revision);
            let para_src: &[Paragraph] = match norm {
                Some(normalized) => &normalized.paragraphs[..],
                None => &section.paragraphs[..],
            };
            let composed: &[ComposedParagraph] = match norm {
                Some(normalized) => &normalized.composed[..],
                None => {
                    if idx < self.composed.len() {
                        &self.composed[idx][..]
                    } else {
                        continue;
                    }
                }
            };

            measurer.set_section_column_spacing_hu(i32::from(section.section_def.column_spacing));
            // 증분 측정: 이전 측정 데이터가 있으면 문단/표 수준 선택적 캐싱
            let issue2424_measure_started = issue2424_profile_enabled.then(std::time::Instant::now);
            let measured = if viewport.is_some() {
                let columns = Self::find_initial_column_def(para_src);
                let frame =
                    crate::renderer::page_layout::PageLayoutInfo::from_page_def_with_storage(
                        &section.section_def.page_def,
                        &columns,
                        self.dpi,
                        storage,
                    )?;
                let width = frame
                    .column_areas
                    .first()
                    .map_or(frame.body_area.width, |column| column.width);
                let mut measured = std::mem::replace(
                    &mut self.measured_sections[idx],
                    MeasuredSection {
                        fallback_paragraphs: Vec::new(),
                        tables: Vec::new(),
                    },
                );
                if norm.is_some()
                    && viewport
                        .as_ref()
                        .is_some_and(|(state, _)| state.pending_restart.is_some())
                {
                    // A newly needed source projection changes the authority for
                    // earlier measurements as well as for the pagination cursor.
                    measured.fallback_paragraphs.clear();
                    measured.tables.clear();
                }
                measurer.extend_section_measurements_with_storage(
                    para_src,
                    composed,
                    &self.styles,
                    Some(width),
                    composed.len(),
                    &mut measured,
                    storage,
                )?;
                measured
            } else if !self.measured_sections[idx].fallback_paragraphs.is_empty() {
                let dirty_paras = self
                    .dirty_paragraphs
                    .get(idx)
                    .and_then(|opt| opt.as_deref());
                let column_def_sel = Self::find_initial_column_def(para_src);
                let layout_sel =
                    crate::renderer::page_layout::PageLayoutInfo::from_page_def_with_storage(
                        &section.section_def.page_def,
                        &column_def_sel,
                        self.dpi,
                        storage,
                    )?;
                let col_w_sel = layout_sel
                    .column_areas
                    .first()
                    .map(|a| a.width)
                    .unwrap_or(layout_sel.body_area.width);
                measurer.measure_section_selective_with_storage(
                    para_src,
                    composed,
                    &self.styles,
                    &self.measured_sections[idx],
                    dirty_paras,
                    Some(col_w_sel),
                    storage,
                )?
            } else {
                let column_def_pre = Self::find_initial_column_def(para_src);
                let layout_pre =
                    crate::renderer::page_layout::PageLayoutInfo::from_page_def_with_storage(
                        &section.section_def.page_def,
                        &column_def_pre,
                        self.dpi,
                        storage,
                    )?;
                let col_w_pre = layout_pre
                    .column_areas
                    .first()
                    .map(|a| a.width)
                    .unwrap_or(layout_pre.body_area.width);
                measurer.measure_section_with_storage(
                    para_src,
                    composed,
                    &self.styles,
                    Some(col_w_pre),
                    storage,
                )?
            };
            if let Some(started) = issue2424_measure_started {
                issue2424_measure_elapsed += started.elapsed();
            }

            let issue2424_typeset_started = issue2424_profile_enabled.then(std::time::Instant::now);
            let hwp3_origin_page_tolerance = self.document.layout_profile().hwp3_layout()
                || uses_hwp3_origin_page_tolerance(&self.document);
            let column_def = Self::find_initial_column_def(para_src);
            // TypesetEngine을 main pagination으로 사용. RHWP_USE_PAGINATOR=1 로 fallback 가능.
            let use_paginator = std::env::var("RHWP_USE_PAGINATOR")
                .map(|v| v == "1")
                .unwrap_or(false);
            let mut section_done = true;
            // Fully deleted review sections retain their raw source but have
            // no surviving body page. Leave the final section available to
            // receive deferred endnotes (and the empty-document page).
            let hidden_review_section = idx + 1 < sec_count
                && crate::parser::tracked_viewtext::section_body_fully_hidden(
                    section,
                    &self.document.doc_info,
                );
            let mut result = if hidden_review_section {
                crate::renderer::pagination::PaginationResult::default()
            } else if use_paginator && viewport.is_none() {
                let profile = self.document.layout_profile();
                paginator.paginate_with_measured_profile_with_storage(
                    para_src,
                    &measured,
                    &section.section_def.page_def,
                    &column_def,
                    idx,
                    &self.styles.para_styles,
                    crate::renderer::pagination::PaginationOpts {
                        hide_empty_line: section.section_def.hide_empty_line,
                        respect_vpos_reset: self.respect_vpos_reset,
                        is_hwp3_variant: profile.hwp3_layout(),
                        footnote_shape: Some(crate::storage::try_clone(
                            &section.section_def.footnote_shape,
                            storage,
                        )?),
                    },
                    profile,
                    storage,
                )?
            } else {
                use crate::renderer::pagination::{DeferredEndnote, EndnoteDeferral};
                use crate::renderer::typeset::TypesetEngine;
                // [미주 배치 — Hancom EndnoteEndOfSection vs EndnoteEndOfDocument]
                // rhwp 는 지금까지 구역마다 미주를 그 구역 끝에 렌더했으나(END_OF_SECTION),
                // 한컴 기본값은 END_OF_DOCUMENT(EACH_COLUMN)로 문서 끝에 모아 렌더한다.
                // END_OF_DOCUMENT 구역의 미주 본문은 마지막 구역 끝(=문서 끝)으로 미룬다.
                // (참조 표시 위첨자는 원래 위치에 남는다.) 단일 구역은 구역 끝 ≡ 문서 끝
                // 이라 동작 불변 — 회귀 없음.
                use crate::model::footnote::FootnotePlacement;
                let section_count = self.document.sections.len();
                let is_last_section = idx + 1 == section_count;
                let is_doc_end = matches!(
                    section.section_def.endnote_shape.placement,
                    FootnotePlacement::EachColumn
                );
                // 마지막 구역: 앞선 END_OF_DOCUMENT 구역들의 미주 본문을 문서 순서로 수집.
                let deferred: Vec<DeferredEndnote> = if is_last_section && section_count > 1 {
                    let mut acc = Vec::new();
                    for (sj, sec_j) in self.document.sections.iter().enumerate() {
                        if sj >= idx {
                            break;
                        }
                        if !matches!(
                            sec_j.section_def.endnote_shape.placement,
                            FootnotePlacement::EachColumn
                        ) {
                            continue;
                        }
                        for (pi, para) in sec_j.paragraphs.iter().enumerate() {
                            // [#7860] 표 셀 안 미주도 본문 수집과 같은 경로·순서로 모은다.
                            for (reff, en) in
                                crate::renderer::pagination::paragraph_endnote_refs_with_storage(
                                    sj, pi, para, storage,
                                )?
                            {
                                storage.push(
                                    &mut acc,
                                    DeferredEndnote {
                                        reff,
                                        endnote: crate::storage::try_clone(en, storage)?,
                                    },
                                )?;
                            }
                        }
                    }
                    acc
                } else {
                    Vec::new()
                };
                let endnote_deferral = if section_count <= 1 {
                    EndnoteDeferral::None
                } else if is_last_section {
                    if deferred.is_empty() {
                        EndnoteDeferral::None
                    } else {
                        EndnoteDeferral::RenderAll(&deferred)
                    }
                } else if is_doc_end {
                    EndnoteDeferral::Suppress
                } else {
                    EndnoteDeferral::None
                };
                let make_engine = || {
                    TypesetEngine::new_with_render_normalization(
                        self.dpi,
                        std::sync::Arc::clone(&self.render_normalization.overlay),
                    )
                    .with_section_column_spacing_hu(i32::from(section.section_def.column_spacing))
                };
                let input = crate::renderer::typeset::SectionLayoutInput {
                    paragraphs: para_src,
                    composed,
                    styles: &self.styles,
                    page_def: &section.section_def.page_def,
                    column_def: &column_def,
                    section_index: idx,
                    measured_tables: &measured.tables,
                    hide_empty_line: section.section_def.hide_empty_line,
                    profile,
                    skip_spacing_before_prededuct: hwp3_origin_flow_spacing_before,
                    hwp3_origin_page_tolerance,
                    footnote_shape: Some(&section.section_def.footnote_shape),
                    endnote_shape: Some(&section.section_def.endnote_shape),
                    force_break_before: force_breaks.get(idx).unwrap_or(&empty_breaks),
                };
                if let Some((state, budget)) = viewport.as_mut() {
                    let previous_closed = state
                        .active
                        .as_ref()
                        .map(|(_, cursor)| cursor.closed_page_count());
                    let (engine, mut cursor) = match state.active.take() {
                        Some(active) => active,
                        None => {
                            let engine = make_engine();
                            let cursor = engine.begin_section_layout(&input, storage)?;
                            let cursor = if let Some(point) = state.pending_restart.take() {
                                let history = &mut state.checkpoints[idx];
                                let restored = norm
                                    .is_none()
                                    .then(|| point.restore(&engine, &cursor, &history.raw_prefix))
                                    .flatten();
                                if let Some(resumed) = restored {
                                    state.resumed_at = point.next_paragraph();
                                    history.points.push(point);
                                    resumed
                                } else {
                                    *history = Default::default();
                                    cursor
                                }
                            } else {
                                cursor
                            };
                            (engine, cursor)
                        }
                    };
                    let previous_pages = self.pagination[..idx]
                        .iter()
                        .map(|part| part.pages.len())
                        .sum::<usize>();
                    section_done = engine.advance_section_layout_until(
                        &mut cursor,
                        &input,
                        *budget,
                        state.requested_page_count.saturating_sub(previous_pages),
                        storage,
                    )?;
                    if !section_done
                        && previous_closed == Some(cursor.closed_page_count())
                        && tac_host_rows.is_empty()
                    {
                        // Nothing published changed. Keep the live continuation and
                        // the new measurements without rebuilding earlier page trees.
                        state.active = Some((engine, cursor));
                        self.measured_sections[idx] = measured;
                        return Ok(false);
                    }
                    if section_done {
                        engine.finish_section_layout(cursor, &input, endnote_deferral, storage)?
                    } else {
                        if norm.is_none() {
                            let history = &mut state.checkpoints[idx];
                            if let Some(point) = cursor.checkpoint(&engine, &mut history.raw_prefix)
                            {
                                history.points.push(point);
                            }
                        }
                        let pages = cursor.preview(&input, storage)?;
                        state.active = Some((engine, cursor));
                        pages
                    }
                } else {
                    make_engine().run_layout_input_with_storage(
                        &input,
                        endnote_deferral,
                        storage,
                    )?
                }
            };
            if let Some(started) = issue2424_typeset_started {
                issue2424_typeset_elapsed += started.elapsed();
            }
            let issue2424_postprocess_started =
                issue2424_profile_enabled.then(std::time::Instant::now);

            // [Task #1086 Stage 3] HWP3 변환본의 표지성 구역은 한컴이 직전
            // 구역이 홀수 쪽에서 끝날 때 빈 쪽을 하나 삽입해 다음 구역 제목을
            // 홀수 쪽으로 맞춘다(hwpspec.hwp Part II). 본문 조판 규칙을 넓히지
            // 않도록 첫 문단의 표지/감추기/쪽나누기 패턴이 모두 맞는 경우만 보정한다.
            if should_insert_hwp3_title_filler_page(
                hwp3_origin_page_tolerance,
                idx,
                section,
                carry_last_page_number,
            ) {
                insert_hwp3_title_filler_page(&mut result, idx);
            }

            self.measured_tables[idx] = crate::storage::try_clone(&measured.tables, storage)?;
            storage.reserve(
                &mut self.measured_tables[idx],
                result.endnote_measured_tables.len(),
            )?;
            for table in &result.endnote_measured_tables {
                self.measured_tables[idx].push(crate::storage::try_clone(table, storage)?);
            }
            self.measured_sections[idx] = measured;

            // ── 수렴 감지: 이전 페이지네이션과 비교하여 변경 흡수 지점 탐색 ──
            // 판단 후 검증: 수렴으로 복사한 결과를 full pagination과 비교하여 정합성 확인
            let offset = self.para_offset.get(idx).copied().unwrap_or(0);
            if offset != 0 {
                let old_result = &self.pagination[idx];
                if let Some(converge_page) = result.find_convergence(old_result, offset) {
                    let new_page_count = result.pages.len();
                    let old_page_count = old_result.pages.len();
                    if converge_page > 0
                        && converge_page < new_page_count
                        && converge_page < old_page_count
                    {
                        // 검증: full pagination에서 수렴 이후 페이지가 old+offset와 일치하는지 확인
                        let mut verified = true;
                        let check_end = result.pages.len().min(old_page_count);
                        for pi in converge_page..check_end {
                            let new_page = &result.pages[pi];
                            let old_page = &old_result.pages[pi];
                            let new_items: Vec<usize> = storage.collect(
                                new_page
                                    .column_contents
                                    .iter()
                                    .flat_map(|cc| cc.items.iter().map(|it| it.para_index())),
                            )?;
                            let old_items: Vec<usize> = storage.collect(
                                old_page.column_contents.iter().flat_map(|cc| {
                                    cc.items
                                        .iter()
                                        .map(|it| (it.para_index() as i64 + offset as i64) as usize)
                                }),
                            )?;
                            if new_items != old_items {
                                eprintln!("CONVERGENCE_VERIFY_FAIL: sec{} page {} new={:?} old+offset={:?}",
                                    idx, pi + 1, new_items, old_items);
                                verified = false;
                                break;
                            }
                        }
                        if result.pages.len() != old_page_count {
                            verified = false;
                        }

                        if verified {
                            eprintln!(
                                "CONVERGENCE: sec{} page {} 수렴 확인 ({}페이지 재사용 가능)",
                                idx,
                                converge_page + 1,
                                old_page_count - converge_page
                            );
                        }
                    }
                }
            }

            // [#5802] 이 구역 정의가 반영되기 **전**의 carry 스냅샷 — 아래 재선택
            // 블록의 슬롯(종류×홀짝) 단위 상속 폴백이 쓴다. 현재 구역 정의까지 섞인
            // carry 로 폴백하면 정의 문단 앞 쪽들이 자기 구역의 (나중) 정의를 미리
            // 쓰게 되므로, 앞 구역까지의 상태를 따로 보관한다.
            let carry_hf_before_section = (
                crate::storage::try_clone(&carry_header_odd, storage)?,
                crate::storage::try_clone(&carry_header_even, storage)?,
                crate::storage::try_clone(&carry_footer_odd, storage)?,
                crate::storage::try_clone(&carry_footer_even, storage)?,
            );
            update_header_footer_carry_from_section(
                idx,
                section,
                &mut carry_header_odd,
                &mut carry_header_even,
                &mut carry_footer_odd,
                &mut carry_footer_even,
                storage,
            )?;

            // 새 구역의 첫 위치 선언이 실제로 적용되기 전까지는 앞 구역 설정을 잇는다.
            // 구역 뒤쪽에 선언이 있다는 이유로 그 앞 쪽들의 쪽번호를 지우지 않는다.
            // 명시적인 위치 0도 Some이므로, 첫 선언 이후의 표시/감추기는 그대로 보존한다.
            if let Some(ref prev_pnp) = carry_page_number_pos {
                for page in result
                    .pages
                    .iter_mut()
                    .take_while(|page| page.page_number_pos.is_none())
                {
                    page.page_number_pos = Some(crate::storage::try_clone(prev_pnp, storage)?);
                }
            }

            // 구역 시작 쪽 번호: 구역 정의의 시작 번호(한/글 [구역 설정]-[시작 쪽 번호]-사용자,
            // `page_num > 0`)가 있으면 구역 첫 쪽을 그 번호로 매기고, 없으면 앞 구역에서 이어 매긴다.
            // 구역 뒤쪽의 NewNumber(Page)는 자기 쪽부터 적용되므로 그 앞 쪽들은 이어 받는다
            // (문서 #885: 171로 시작하는 새 번호 앞의 99쪽이 1부터 매겨졌다).
            let start_page_num = u32::from(section.section_def.page_num);
            let page_number_offset = if start_page_num > 0 {
                start_page_num - 1
            } else {
                let carried = if idx > 0 { carry_last_page_number } else { 0 };
                // 시작 쪽 번호 홀수(1)·짝수(2): 한컴 12.30은 빈 쪽을 넣지 않고, 이어 받을 번호가
                // 그 홀짝이 아니면 번호를 하나 건너뛴다(첫 구역은 1에서 2로).
                let wants_odd = match section.section_def.page_num_type {
                    1 => Some(true),
                    2 => Some(false),
                    _ => None,
                };
                match wants_odd {
                    Some(odd) if ((carried + 1) % 2 == 1) != odd => carried + 1,
                    _ => carried,
                }
            };
            if page_number_offset > 0 {
                // [Issue #6206] 표 셀 안 `newNum` 은 위 최상위 스캔(`has_new_number`)에
                // 걸리지 않는다. 그런 구역에도 carry 를 더하되, 재시작이 발화한 쪽부터는
                // 멈춘다 — `새 번호로 시작` 값은 절대값이라 carry 를 얹으면 안 된다.
                // (재시작 앞 쪽들은 종전대로 앞 구역에서 이어져야 한다.)
                crate::renderer::page_number::continue_page_numbers(
                    &mut result.pages,
                    page_number_offset,
                );
            }

            // 맞쪽 편집 layout 은 구역 간 쪽번호 carry 이후 최종 page_number 기준으로 갱신한다.
            apply_page_number_layouts_for_section(&mut result, section);

            // 바탕쪽 선택은 구역 간 쪽번호 carry 보정 이후 최종 page_number 기준으로 수행한다.
            assign_master_pages_for_section(
                &mut result,
                idx,
                section,
                &carry_master_odd,
                &carry_master_even,
            );
            update_master_page_carry_from_section(
                idx,
                section,
                &mut carry_master_odd,
                &mut carry_master_even,
            );

            // 구역 간 머리말/꼬리말 상속 (쪽번호 보정 이후 실행)
            if idx > 0 {
                let section_has_header = result.pages.iter().any(|p| p.active_header.is_some());
                if !section_has_header {
                    for page in &mut result.pages {
                        let is_odd = page.page_number % 2 == 1;
                        page.active_header = if is_odd {
                            crate::storage::try_clone(&carry_header_odd, storage)?
                        } else {
                            crate::storage::try_clone(&carry_header_even, storage)?
                        };
                    }
                }
                let section_has_footer = result.pages.iter().any(|p| p.active_footer.is_some());
                if !section_has_footer {
                    for page in &mut result.pages {
                        let is_odd = page.page_number % 2 == 1;
                        page.active_footer = if is_odd {
                            crate::storage::try_clone(&carry_footer_odd, storage)?
                        } else {
                            crate::storage::try_clone(&carry_footer_even, storage)?
                        };
                    }
                }
            }
            // 첫 쪽 감추기: hide_header/hide_footer가 true이면 구역 첫 쪽의 머리말/꼬리말 제거
            if section.section_def.hide_header {
                if let Some(first_page) = result.pages.first_mut() {
                    first_page.active_header = None;
                }
            }
            if section.section_def.hide_footer {
                if let Some(first_page) = result.pages.first_mut() {
                    first_page.active_footer = None;
                }
            }

            // carry 업데이트
            if let Some(last) = result.pages.last() {
                if last.page_number_pos.is_some() {
                    carry_page_number_pos =
                        crate::storage::try_clone(&last.page_number_pos, storage)?;
                }
                carry_last_page_number = last.page_number;
            }

            // 같은 구역 내 머리말/꼬리말 재선택:
            // pagination 은 구역 **지역** 쪽번호로 골랐다. 구역 간 쪽번호 carry 가 홀수면
            // 그 구역 모든 쪽의 홀짝이 뒤집히므로, carry 가 반영된 최종 쪽번호로 다시 고른다.
            // 규칙은 pagination 과 같은 `ActiveHeaderFooter` 를 쓴다 — 같은 규칙의 사본을
            // 여기에 따로 두면 홀짝만 보고 구체성을 놓친다 (#3234).
            {
                use crate::model::header_footer::HeaderFooterApply as HFA;
                use crate::renderer::pagination::{ActiveHeaderFooter, PageItem};

                let mut entries: Vec<(usize, HeaderFooterRef, bool, HFA)> = Vec::new();
                for (pi, para) in section.paragraphs.iter().enumerate() {
                    for (ci, ctrl) in para.controls.iter().enumerate() {
                        match ctrl {
                            Control::Header(h) => {
                                storage.push(
                                    &mut entries,
                                    (
                                        pi,
                                        HeaderFooterRef {
                                            para_index: pi,
                                            control_index: ci,
                                            source_section_index: idx,
                                            table_path: Vec::new(),
                                        },
                                        true,
                                        h.apply_to,
                                    ),
                                )?;
                            }
                            Control::Footer(f) => {
                                storage.push(
                                    &mut entries,
                                    (
                                        pi,
                                        HeaderFooterRef {
                                            para_index: pi,
                                            control_index: ci,
                                            source_section_index: idx,
                                            table_path: Vec::new(),
                                        },
                                        false,
                                        f.apply_to,
                                    ),
                                )?;
                            }
                            // 표 셀 안에 중첩 정의된 머리말/꼬리말도 수집한다. (수능 수학
                            // 선택과목 소책자의 4쪽 머리말이 제목표 셀 안에 있는 사례 — 이게
                            // 없으면 4쪽 쪽번호가 2쪽 머리말로 대체돼 잘못 표시된다.)
                            Control::Table(table) => {
                                crate::renderer::pagination::collect_nested_header_footer_controls(
                                    table,
                                    pi,
                                    idx,
                                    ci,
                                    &[],
                                    &mut entries,
                                );
                            }
                            _ => {}
                        }
                    }
                }
                let has_header = entries.iter().any(|(_, _, is_header, _)| *is_header);
                let has_footer = entries.iter().any(|(_, _, is_header, _)| !*is_header);

                let mut active = ActiveHeaderFooter::default();
                let carried_hosts =
                    crate::renderer::pagination::header_footer_carried_hosts_with_storage(
                        &result.pages,
                        &section.paragraphs,
                        storage,
                    )?;
                for (page_index, page) in result.pages.iter_mut().enumerate() {
                    // 머리말은 정의된 문단이 나온 쪽부터 적용된다.
                    let page_last_para = page
                        .column_contents
                        .iter()
                        .flat_map(|col| col.items.iter())
                        .filter_map(|item| match item {
                            PageItem::FullParagraph { para_index } => Some(*para_index),
                            PageItem::PartialParagraph { para_index, .. } => Some(*para_index),
                            PageItem::Table { para_index, .. } => Some(*para_index),
                            PageItem::PartialTable { para_index, .. } => Some(*para_index),
                            PageItem::Shape { para_index, .. } => Some(*para_index),
                            PageItem::EndnoteSeparator { .. } => None,
                        })
                        .max()
                        .max(carried_hosts[page_index]);
                    if let Some(last_pi) = page_last_para {
                        active.accumulate_with_storage(&entries, last_pi, storage)?;
                    }
                    let (header, footer) = active.active_with_storage(page.page_number, storage)?;
                    // 이 구역에 없는 종류는 건드리지 않는다 — 앞 구역에서 상속받은 것이 살아 있다.
                    //
                    // [#5802] 종류는 있어도 **슬롯(홀짝)** 이 비면 앞 구역 carry 의 같은
                    // 홀짝 슬롯을 상속한다. 종전에는 종류 단위로 통째 덮어써, 홀수
                    // 머리말만 정의한 구역의 짝수 쪽(611쪽 보고서 ~300쪽)이 앞 구역의
                    // 짝수 정의를 잃고 빈 머리말이 됐다. 폴백은 홀짝 교차 없이 같은
                    // 슬롯만 본다 — 홀수 전용 정의가 짝수 쪽에 번지지 않게.
                    let is_odd = page.page_number % 2 == 1;
                    let (prev_h_odd, prev_h_even, prev_f_odd, prev_f_even) =
                        &carry_hf_before_section;
                    if has_header {
                        page.active_header = if header.is_some() {
                            header
                        } else {
                            if is_odd {
                                crate::storage::try_clone(prev_h_odd, storage)?
                            } else {
                                crate::storage::try_clone(prev_h_even, storage)?
                            }
                        };
                    }
                    if has_footer {
                        page.active_footer = if footer.is_some() {
                            footer
                        } else {
                            if is_odd {
                                crate::storage::try_clone(prev_f_odd, storage)?
                            } else {
                                crate::storage::try_clone(prev_f_even, storage)?
                            }
                        };
                    }
                }
            }
            // 같은 구역 머리말/꼬리말 보정이 첫쪽 감춤을 되돌리지 않도록 마지막에 재적용한다.
            if let Some(first_page) = result.pages.first_mut() {
                if section.section_def.hide_header {
                    first_page.active_header = None;
                }
                if section.section_def.hide_footer {
                    first_page.active_footer = None;
                }
            }
            if viewport.is_some() {
                self.invalidate_page_tree_cache();
            }
            self.pagination[idx] = result;
            self.dirty_sections[idx] = !section_done;
            // 문단 dirty 비트맵 초기화 (모든 문단 clean)
            let para_count = section.paragraphs.len();
            self.dirty_paragraphs[idx] = Some(storage.filled(para_count, false)?);

            // 문단→단 인덱스 매핑 구축
            {
                use crate::renderer::pagination::PageItem;
                let mut col_map = storage.filled(para_count, 0u16)?;
                for page in &self.pagination[idx].pages {
                    for col_content in &page.column_contents {
                        let ci = col_content.column_index;
                        for item in &col_content.items {
                            let pi = match item {
                                PageItem::FullParagraph { para_index } => *para_index,
                                PageItem::PartialParagraph { para_index, .. } => *para_index,
                                PageItem::Table { para_index, .. } => *para_index,
                                PageItem::PartialTable { para_index, .. } => *para_index,
                                PageItem::Shape { para_index, .. } => *para_index,
                                PageItem::EndnoteSeparator { .. } => usize::MAX,
                            };
                            if pi < col_map.len() {
                                col_map[pi] = ci;
                            }
                        }
                    }
                }
                self.para_column_map[idx] = col_map;
            }
            if let Some((state, _)) = viewport.as_mut() {
                if section_done {
                    state.section += 1;
                }
                break;
            }
            if let Some(started) = issue2424_postprocess_started {
                issue2424_postprocess_elapsed += started.elapsed();
            }
        }

        let issue2424_cleanup_started = issue2424_profile_enabled.then(std::time::Instant::now);
        // para_offset 리셋 (수렴 감지 완료)
        for off in &mut self.para_offset {
            *off = 0;
        }

        let issue2424_cleanup_elapsed = issue2424_cleanup_started
            .map(|started| started.elapsed())
            .unwrap_or_default();
        if let Some(pass_started) = issue2424_pass_started {
            let total = pass_started.elapsed();
            let accounted = issue2424_invalidate_elapsed
                + issue2424_normalize_elapsed
                + issue2424_setup_elapsed
                + issue2424_measure_elapsed
                + issue2424_typeset_elapsed
                + issue2424_postprocess_elapsed
                + issue2424_cleanup_elapsed;
            let other = total.saturating_sub(accounted);
            let page_count: usize = self
                .pagination
                .iter()
                .map(|section| section.pages.len())
                .sum();
            let mode = if issue2424_warm_sections == 0 {
                "initial"
            } else {
                "incremental"
            };
            eprintln!(
                "RHWP_2424_PAGINATION_PROFILE mode={mode} sections={} dirty_sections={} pages={} total_ms={:.3} invalidate_ms={:.3} normalize_ms={:.3} setup_ms={:.3} measure_ms={:.3} typeset_ms={:.3} postprocess_ms={:.3} cleanup_ms={:.3} other_ms={:.3}",
                self.document.sections.len(),
                issue2424_dirty_sections,
                page_count,
                total.as_secs_f64() * 1000.0,
                issue2424_invalidate_elapsed.as_secs_f64() * 1000.0,
                issue2424_normalize_elapsed.as_secs_f64() * 1000.0,
                issue2424_setup_elapsed.as_secs_f64() * 1000.0,
                issue2424_measure_elapsed.as_secs_f64() * 1000.0,
                issue2424_typeset_elapsed.as_secs_f64() * 1000.0,
                issue2424_postprocess_elapsed.as_secs_f64() * 1000.0,
                issue2424_cleanup_elapsed.as_secs_f64() * 1000.0,
                other.as_secs_f64() * 1000.0,
            );
        }

        // 편집으로 높이가 바뀐 글자처럼 취급 표의 저장 줄을 맞췄으면 그 줄로 다시 나눈다.
        // 표 높이는 다시 재도 그대로라 한 번이면 되고, 옛 쪽 원점은 남지 않을 때까지 되풀이한다.
        if self.sync_tac_host_rows(&tac_host_rows) || self.join_displaced_page_origins(opened) {
            if let Some((state, _)) = viewport.as_mut() {
                let first = tac_host_rows.iter().map(|c| c.0).min().unwrap_or(0);
                state.section = state.section.min(first);
                state.active = None;
                state.pending_restart = None;
                state.checkpoints.truncate(state.section);
                state.started = false;
                for result in self.pagination.iter_mut().skip(state.section) {
                    result.pages.clear();
                }
                self.dirty_sections[state.section..].fill(true);
                self.measured_sections.truncate(state.section);
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 글로벌 페이지 번호로 해당 페이지와 문단/구성 목록을 찾는다.
    /// [#2004] 섹션의 render-전용 문단 (부동 이미지 스택 재분류본, 없으면 원본).
    pub(crate) fn section_render_paragraphs(&self, sec_idx: usize) -> &[Paragraph] {
        let source_revision = self
            .render_normalization
            .section_revisions
            .get(sec_idx)
            .copied()
            .unwrap_or(0);
        match self
            .render_normalization
            .sections
            .get(sec_idx)
            .and_then(|section| section.as_ref())
            .filter(|section| section.source_revision == source_revision)
        {
            Some(section) => &section.paragraphs[..],
            None => self
                .document
                .sections
                .get(sec_idx)
                .map(|s| &s.paragraphs[..])
                .unwrap_or(&[]),
        }
    }

    /// [#2004] 섹션의 render-전용 구성 (재분류본, 없으면 원본).
    pub(crate) fn section_render_composed(&self, sec_idx: usize) -> &[ComposedParagraph] {
        let source_revision = self
            .render_normalization
            .section_revisions
            .get(sec_idx)
            .copied()
            .unwrap_or(0);
        match self
            .render_normalization
            .sections
            .get(sec_idx)
            .and_then(|section| section.as_ref())
            .filter(|section| section.source_revision == source_revision)
        {
            Some(section) => &section.composed[..],
            None => self.composed.get(sec_idx).map(|c| &c[..]).unwrap_or(&[]),
        }
    }

    /// 렌더링 정규화본(미배치 줄 캐시 제외, 부동 전면 이미지 스택 재분류)을 재계산.
    /// 원본 `document`/`composed` 는 무손상(save 무결). paginate 시작 시 호출.
    pub(crate) fn compute_render_normalized(&mut self) {
        match self.compute_render_normalized_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn compute_render_normalized_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.compute_render_normalized_range_with_storage(None, storage)
    }

    fn compute_render_normalized_range_with_storage<S: crate::storage::Storage>(
        &mut self,
        active: Option<usize>,
        storage: &S,
    ) -> Result<(), S::Error> {
        let sec_count = self.document.sections.len();
        let profile = self.effective_layout_profile();
        let normalize_widthless_rows =
            profile.hwpx_stored_layout() && !profile.legacy_hwp3_stored_geometry();
        let additional =
            sec_count.saturating_sub(self.render_normalization.section_revisions.len());
        storage.reserve(&mut self.render_normalization.section_revisions, additional)?;
        self.render_normalization
            .section_revisions
            .resize(sec_count, 0);
        let mut previous = std::mem::take(&mut self.render_normalization.sections);
        let additional = sec_count.saturating_sub(previous.len());
        storage.reserve(&mut previous, additional)?;
        previous.resize_with(sec_count, || None);
        let mut out = storage.vec(sec_count)?;
        for idx in 0..sec_count {
            if active.is_some_and(|section| section != idx) {
                storage.push(&mut out, previous[idx].take())?;
                continue;
            }
            let source_revision = self.render_normalization.section_revisions[idx];
            if previous[idx].as_ref().is_some_and(|section| {
                section.source_revision == source_revision
                    && (active.is_none() || section.composed.len() == self.composed[idx].len())
            }) {
                storage.push(&mut out, previous[idx].take())?;
                continue;
            }
            let section = &self.document.sections[idx];
            // 원고지 구역은 글 문단을 칸 격자로 짠다(렌더 사본에서만).
            let cell_grid = section.section_def.cell_grid();
            // 줄 격자만 쓰는 구역은 줄을 격자 자리로 옮긴다(역시 렌더 사본에서만).
            let line_grid = (cell_grid.is_none() && section.section_def.line_grid > 0)
                .then_some(i32::from(section.section_def.line_grid));
            let pd = &section.section_def.page_def;
            let relative_tables = crate::renderer::render_normalization::paper_relative_tables::normalize_with_storage(
                &section.paragraphs, pd, &self.styles, self.dpi, storage,
            )?;
            let relative_source = relative_tables.as_deref().unwrap_or(&section.paragraphs);
            let cached_frames =
                crate::renderer::render_normalization::cached_frame_owner::normalize_with_storage(
                    relative_source,
                    &self.styles,
                    self.dpi,
                    crate::renderer::style_resolver::missing_char_table(&self.document),
                    profile.hwpx_container() && !profile.legacy_hwp3_stored_geometry(),
                    storage,
                )?;
            use crate::renderer::render_normalization::stored_equation_ladder::EquationFlowSource;
            let equation_flow_source = if self.source_format == crate::parser::FileFormat::Hml {
                Some(EquationFlowSource::ShapeFreeHml)
            } else if profile.hwp5_stored_pagination_layout() && !profile.session_edited() {
                Some(EquationFlowSource::SavedHwp)
            } else if profile.hwpx_container()
                && profile.hwpx_stored_layout()
                && !profile.session_edited()
            {
                Some(EquationFlowSource::SavedHwpx)
            } else {
                None
            };
            let stored_equation_ladder = if let Some(source) = equation_flow_source {
                crate::renderer::render_normalization::stored_equation_ladder::normalize_with_storage(
                    cached_frames.as_deref().unwrap_or(relative_source),
                    &self.document.doc_info,
                    pd,
                    source,
                    storage,
                )?
            } else {
                None
            };
            let stored_tac_rows = if profile.hwpx_container() && !profile.session_edited() {
                crate::renderer::render_normalization::stored_tac_rows::normalize_with_storage(
                    stored_equation_ladder
                        .as_deref()
                        .or(cached_frames.as_deref())
                        .unwrap_or(relative_source),
                    storage,
                )?
            } else {
                None
            };
            let tac_source = stored_tac_rows
                .as_deref()
                .or(stored_equation_ladder.as_deref())
                .or(cached_frames.as_deref())
                .unwrap_or(relative_source);
            let tac_spacing = if profile.hwp5_stored_pagination_layout()
                && !profile.session_edited()
                && matches!(self.document.provenance.hancom_save_major, Some(7..=9))
            {
                crate::renderer::render_normalization::stored_tac_rows::normalize_caption_spacing_with_storage(
                    tac_source, &self.document.doc_info, storage,
                )?
            } else if profile.hwp5_container()
                && profile.hwpx_stored_layout()
                && !profile.session_edited()
            {
                // #10858 HWPX에서 변환한 HWP의 묶음이 차지하는 줄 간격만 복원한다.
                crate::renderer::render_normalization::stored_tac_rows::normalize_spacing_with_storage(
                    tac_source,
                    |_, p| crate::renderer::render_normalization::stored_tac_rows::inline_group_spacing(
                        p, &self.document.doc_info,
                    ),
                    storage,
                )?
            } else if profile.hwpx_container()
                && profile.hwpx_stored_layout()
                && !profile.session_edited()
                && !profile.legacy_hwp3_stored_geometry()
            {
                crate::renderer::render_normalization::stored_tac_rows::normalize_spacing_with_storage(
                    tac_source,
                    |index, paragraph| {
                        crate::renderer::height_measurer::omitted_inline_table_spacing_hu(
                            paragraph,
                            &self.styles,
                            self.dpi,
                        )
                        .or_else(|| {
                            crate::renderer::render_normalization::stored_tac_rows::excess_inline_shape_spacing_hu(
                                tac_source,
                                index,
                                &self.document.doc_info,
                            )
                        })
                    },
                    storage,
                )?
            } else {
                None
            };
            let source_paragraphs = tac_spacing.as_deref().unwrap_or(tac_source);
            let body_area = PageAreas::from_page_def(pd).body_area;
            let body_h_hu = body_area.height();
            let body_bottom_hu = body_area.bottom;
            let min_height_hu = (body_h_hu / 2).max(1);
            let matches: Vec<usize> = storage.collect(
                source_paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        para_is_floating_image_stack(p, min_height_hu)
                            && !body_pile_stays_on_anchor_page(p, min_height_hu, body_bottom_hu)
                    })
                    .map(|(i, _)| i),
            )?;
            // [#2004] 표 셀 내부 부동 이미지 스택 검출(본문 스택과 별개 경로).
            let has_cell_stack = source_paragraphs.iter().any(|p| {
                p.controls.iter().any(|ctrl| match ctrl {
                    Control::Table(table) => table.cells.iter().any(|cell| {
                        cell.paragraphs
                            .iter()
                            .any(|cp| para_is_floating_image_stack(cp, min_height_hu))
                    }),
                    _ => false,
                })
            });
            let math_tables =
                crate::renderer::render_normalization::math_table::normalize_with_storage(
                    source_paragraphs,
                    &self.styles,
                    storage,
                )?;
            let math_textboxes =
                crate::renderer::render_normalization::math_textbox::normalize_with_storage(
                    math_tables.as_deref().unwrap_or(source_paragraphs),
                    &self.styles,
                    storage,
                )?;
            let text_metrics = if !profile.hwp3_layout() {
                let owned_hwp5_cells = self.owns_section_line_cache(idx);
                crate::renderer::render_normalization::stored_text_metrics::normalize_with_storage(
                    math_textboxes
                        .as_deref()
                        .or(math_tables.as_deref())
                        .unwrap_or(source_paragraphs),
                    &self.styles,
                    self.dpi,
                    profile.hwpx_stored_layout() && !profile.hwp5_origin_hwpx(),
                    owned_hwp5_cells,
                    profile.hwp5_stored_pagination_layout() && !profile.session_edited(),
                    storage,
                )?
            } else {
                None
            };
            let text_metric_changes: Vec<usize> = text_metrics
                .as_deref()
                .map(|paragraphs| {
                    let source = math_textboxes
                        .as_deref()
                        .or(math_tables.as_deref())
                        .unwrap_or(source_paragraphs);
                    storage.collect(
                        paragraphs
                            .iter()
                            .zip(source)
                            .enumerate()
                            .filter(|(_, (projected, original))| {
                                projected.line_segs.iter().zip(&original.line_segs).any(
                                    |(projected, original)| {
                                        projected.line_height != original.line_height
                                            || projected.text_height != original.text_height
                                            || projected.baseline_distance
                                                != original.baseline_distance
                                    },
                                )
                            })
                            .map(|(index, _)| index),
                    )
                })
                .transpose()?
                .unwrap_or_default();
            // 프로그램 교체는 어느 형식에서도 현재 줄 메트릭을 바꿀 수 있다.
            // 기존 목록 캐시 갱신의 형식·저장 프레임 경계는 별도로 보존한다.
            let refresh_markers = (profile.hwp5_stored_pagination_layout()
                || profile.hwpx_stored_layout())
                && !profile.legacy_hwp3_stored_geometry();
            let stored_word_tails = if !profile.session_edited() {
                // 구판 자체 변환본은 원 HWP의 줄을 보존했지만 XML 1.2의
                // 여백 단위는 달라졌다. marker 2 이후와 한컴 원본은 제외한다.
                let previous_margins = if self
                    .document
                    .hwpx_aux_entry(crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH)
                    == Some(b"1")
                    && self.document.doc_info.hwpml_version.as_deref() == Some("1.2")
                {
                    crate::renderer::composer::stored_margin_context::previous_margin_styles_with_storage(
                        &self.document.doc_info,
                        &self.styles,
                        self.dpi, storage,
                    )?
                } else {
                    None
                };
                crate::renderer::render_normalization::stored_word_tail::normalize_with_storage(
                    text_metrics
                        .as_deref()
                        .or(math_textboxes.as_deref().or(math_tables.as_deref()))
                        .unwrap_or(source_paragraphs),
                    &self.styles,
                    pd,
                    &Self::find_initial_column_def(source_paragraphs),
                    refresh_markers,
                    self.dpi,
                    previous_margins.as_ref(),
                    storage,
                )?
            } else {
                None
            };
            let paragraph_geometry_changed = relative_tables.is_some()
                || cached_frames.is_some()
                || stored_equation_ladder.is_some()
                || stored_tac_rows.is_some()
                || tac_spacing.is_some()
                || stored_word_tails.is_some()
                || math_textboxes.is_some()
                || math_tables.is_some();
            let unplaced_rows =
                normalize_widthless_rows && section_has_unplaced_stored_rows(source_paragraphs);
            let widthless: Vec<usize> = storage.collect(
                source_paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, para)| unplaced_rows && has_widthless_stored_rows(para))
                    .map(|(index, _)| index),
            )?;
            // 저장 사다리가 host 줄을 표 바깥 상자 아래로 민 어울림 표는 자리차지 배치다.
            let pushed_square_hosts: Vec<usize> =
                if profile.hwp5_stored_pagination_layout() && !profile.session_edited() {
                    storage.collect(
                        crate::renderer::render_normalization::pushed_square_host::hosts(
                            source_paragraphs,
                            &self.styles,
                            self.dpi,
                        ),
                    )?
                } else {
                    Vec::new()
                };
            let page_top_pictures: Vec<usize> = if (profile.hwp5_stored_pagination_layout()
                || profile.hwpx_stored_layout())
                && !profile.session_edited()
            {
                storage.collect(
                    crate::renderer::render_normalization::page_top_picture::hosts(
                        source_paragraphs,
                    ),
                )?
            } else {
                Vec::new()
            };
            let mut inline_frames = storage.vec(0)?;
            if (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                && !profile.session_edited()
            {
                for (index, paragraph) in source_paragraphs.iter().enumerate() {
                    let mut projected = crate::renderer::layout::normalized_single_line_inline_textbox_host_with_storage(paragraph, &self.styles, self.dpi, storage)?;
                    if projected.is_none() && profile.hwpx_stored_layout() {
                        projected = crate::renderer::layout::normalized_multiline_inline_textbox_host_with_storage(
                            paragraph, &self.styles, self.dpi, profile.stored_geometry_policy(), storage,
                        )?;
                    }
                    if projected.is_none() {
                        projected = crate::renderer::render_normalization::negative_margin_line::projected_host_with_storage(
                            paragraph, storage,
                        )?;
                    }
                    if projected.is_none() {
                        projected = crate::renderer::composer::inline_box_rows::normalized_host_with_table_height_with_storage(paragraph, &self.styles, profile.hwp5_stored_pagination_layout(), |table, ci, _| {
                            let measured = crate::renderer::height_measurer::HeightMeasurer::new(self.dpi)
                                .with_stored_geometry_policy(profile.stored_geometry_policy())
                                .with_native_hwp5(profile.hwp5_stored_pagination_layout())
                                .with_hwpx_stored_layout(profile.hwpx_stored_layout())
                                .with_session_edited(profile.session_edited())
                                .measure_table_with_storage(table, 0, ci, &self.styles, storage)?;
                            Ok(crate::renderer::composer::inline_box_rows::InlineTableHeight::measured(&measured, self.dpi))
                        }, storage)?;
                    }
                    let mut extra = 0;
                    if projected.is_none() {
                        if let Some((copy, step)) =
                            crate::renderer::composer::inline_box_rows::project_wrapped_space(
                                paragraph,
                                &self.styles,
                                self.dpi,
                                storage,
                            )?
                        {
                            extra = step;
                            projected = Some(copy);
                        }
                    }
                    if let Some(projected) = projected {
                        storage.push(&mut inline_frames, (index, projected, extra))?;
                    }
                }
            }
            // 자기 자리차지 표 띠에 걸친 저장 줄은 한컴이 띠 끝으로 내리고 같은 저장
            // 프레임의 뒤 사다리를 함께 민다. 측정·배치가 같은 사다리를 소비하도록
            // 렌더 사본의 저장 위치를 그 결과로 바꾼다.
            let band_crossing = (profile.hwp5_stored_pagination_layout()
                || profile.hwpx_stored_layout())
                && !profile.session_edited()
                && source_paragraphs.iter().enumerate().any(|(index, paragraph)| {
                    crate::renderer::render_normalization::stored_band_crossing_line::band_crossing_line_shift(
                        paragraph,
                        next_frame_vpos(source_paragraphs, index),
                    )
                    .is_some()
                });
            if matches.is_empty()
                && pushed_square_hosts.is_empty()
                && page_top_pictures.is_empty()
                && !band_crossing
                && !has_cell_stack
                && widthless.is_empty()
                && inline_frames.is_empty()
                && !paragraph_geometry_changed
                && text_metrics.is_none()
                && cell_grid.is_none()
                && line_grid.is_none()
            {
                storage.push(&mut out, None)?;
                continue;
            }
            let mut np = match stored_word_tails
                .or(text_metrics)
                .or(math_textboxes)
                .or(math_tables)
            {
                Some(paragraphs) => paragraphs,
                None => storage.try_collect(
                    source_paragraphs
                        .iter()
                        .map(|paragraph| storage.clone_paragraph(paragraph)),
                )?,
            };
            let mut frame_changes = Vec::new();
            if !inline_frames.is_empty() {
                let mut frames = inline_frames.into_iter().peekable();
                let mut shift_hu = 0i32;
                let mut previous_source_end = None;
                for (index, paragraph) in np.iter_mut().enumerate() {
                    let source = &source_paragraphs[index];
                    let first = source.line_segs.first();
                    if !matches!(source.column_type, ColumnBreakType::None)
                        || first.is_some_and(|line| {
                            previous_source_end.is_some_and(|end| line.vertical_pos < end)
                        })
                    {
                        shift_hu = 0;
                    }
                    previous_source_end = source.line_segs.last().map(|line| line.vertical_pos);
                    let projected = frames
                        .peek()
                        .is_some_and(|(i, _, _)| *i == index)
                        .then(|| frames.next().unwrap());
                    if let Some((_, projected, extra)) = projected {
                        let old_height =
                            source.line_segs.first().map_or(0, |line| line.line_height);
                        let new_height = if extra > 0 {
                            old_height.saturating_add(extra)
                        } else {
                            projected
                                .line_segs
                                .first()
                                .map_or(old_height, |line| line.line_height)
                        };
                        *paragraph = projected;
                        if shift_hu != 0 {
                            for line in &mut paragraph.line_segs {
                                line.vertical_pos = line.vertical_pos.saturating_sub(shift_hu);
                            }
                        }
                        storage.push(&mut frame_changes, index)?;
                        shift_hu = shift_hu.saturating_add(old_height - new_height);
                    } else if shift_hu != 0 && !paragraph.line_segs.is_empty() {
                        // 원점 이동은 문자 경계·가로 폭·공백 메트릭을 다시 만든
                        // 것이 아니다. 원본 태그와 문자 축을 보존해야 조판·흡수·
                        // paint가 같은 외부 어울림 줄을 소비한다. 구현 태그를
                        // 붙이면 NO_LS 재조판과 접두 줄 끝점 누락이 함께 발생한다.
                        for line in &mut paragraph.line_segs {
                            line.vertical_pos = line.vertical_pos.saturating_sub(shift_hu);
                        }
                        paragraph.source_line_seg_vertical_pos = None;
                        storage.push(&mut frame_changes, index)?;
                    }
                }
            }
            if band_crossing {
                // 원점 이동만 하므로 문자 축과 원본 태그는 보존한다(위 이동과 같은 계약).
                // 쪽·단 리셋이나 단 나눔에서 저장 프레임이 끝나면 미는 양도 끝난다.
                let mut shift_hu = 0i32;
                let mut previous_source_end = None;
                for (index, paragraph) in np.iter_mut().enumerate() {
                    let source = &source_paragraphs[index];
                    if !matches!(source.column_type, ColumnBreakType::None)
                        || source.line_segs.first().is_some_and(|line| {
                            previous_source_end.is_some_and(|end| line.vertical_pos < end)
                        })
                    {
                        shift_hu = 0;
                    }
                    previous_source_end = source.line_segs.last().map(|line| line.vertical_pos);
                    // 판정은 원본 사다리로 한다. 앞 문단을 민 양은 이 문단과 다음 문단에 같게 더해진다.
                    let crossing = crate::renderer::render_normalization::stored_band_crossing_line::band_crossing_line_shift(
                        source,
                        next_frame_vpos(source_paragraphs, index),
                    );
                    if shift_hu == 0 && crossing.is_none() {
                        continue;
                    }
                    let (first_shifted, line_shift, frame_shift) =
                        crossing.map_or((0, 0, 0), |c| (c.first_line, c.line_shift, c.frame_shift));
                    for (line_index, line) in paragraph.line_segs.iter_mut().enumerate() {
                        let shift = if line_index >= first_shifted {
                            shift_hu.saturating_add(line_shift)
                        } else {
                            shift_hu
                        };
                        line.vertical_pos = line.vertical_pos.saturating_add(shift);
                    }
                    shift_hu = shift_hu.saturating_add(frame_shift);
                    paragraph.source_line_seg_vertical_pos = None;
                    storage.push(&mut frame_changes, index)?;
                }
                frame_changes.sort_unstable();
                frame_changes.dedup();
            }
            for &index in &widthless {
                discard_widthless_rows_for_render(&mut np[index]);
            }
            for &index in &pushed_square_hosts {
                crate::renderer::render_normalization::pushed_square_host::reclassify(
                    &mut np[index],
                );
            }
            for &index in &page_top_pictures {
                crate::renderer::render_normalization::page_top_picture::place_at_origin(
                    &mut np[index],
                );
            }
            let grid_rows = if let Some(grid) = cell_grid {
                crate::renderer::cell_grid::project_section_rows(
                    &mut np,
                    &self.document.doc_info.para_shapes,
                    grid,
                )
            } else if let Some(grid) = line_grid {
                crate::renderer::render_normalization::line_grid::project(
                    &mut np,
                    &self.document.doc_info.para_shapes,
                    &self.styles,
                    self.dpi,
                    grid,
                )
            } else {
                Vec::new()
            };
            if has_cell_stack {
                for p in np.iter_mut() {
                    reclassify_cell_floating_stacks(p, min_height_hu);
                }
            }
            for &i in &matches {
                reclassify_floating_pictures_inline(&mut np[i]);
            }
            use crate::document_core::NormalizedComposition;
            let kind = |i| {
                if matches.binary_search(&i).is_ok() {
                    NormalizedComposition::FloatingStack
                } else if widthless.binary_search(&i).is_ok()
                    || frame_changes.binary_search(&i).is_ok()
                    || text_metric_changes.binary_search(&i).is_ok()
                    || grid_rows.binary_search(&i).is_ok()
                    || paragraph_geometry_changed
                {
                    NormalizedComposition::Recompose
                } else {
                    NormalizedComposition::Source
                }
            };
            let viewport_composition = if active.is_some() {
                storage.collect((0..np.len()).map(kind))?
            } else {
                Vec::new()
            };
            let base = self.composed.get(idx);
            let count = if active.is_some() {
                self.composed[idx].len()
            } else {
                np.len()
            };
            let nc = storage.try_collect(np.iter().take(count).enumerate().map(|(i, p)| {
                compose_normalized_line(
                    p,
                    base.and_then(|c| c.get(i)),
                    kind(i),
                    &self.styles,
                    storage,
                )
            }))?;
            storage.bytes(
                std::mem::size_of::<Vec<Paragraph>>()
                    + std::mem::size_of::<Vec<ComposedParagraph>>(),
            )?;
            storage.push(
                &mut out,
                Some(super::super::RenderNormalizedSection {
                    source_revision,
                    paragraphs: std::sync::Arc::new(np),
                    composed: std::sync::Arc::new(nc),
                    viewport_composition,
                }),
            )?;
        }
        self.render_normalization.sections = out;
        let rendered_sections = self
            .render_normalization
            .sections
            .iter()
            .filter_map(|section| section.as_ref())
            .map(|section| section.paragraphs.as_slice());
        let mut overlay =
            crate::renderer::render_normalization::RenderNormalizationOverlay::from_document_reusing_with_storage(
                &self.document,
                &self.render_normalization.overlay,
                rendered_sections,
                storage,
            )?;
        for (source, rendered) in self
            .document
            .sections
            .iter()
            .zip(&self.render_normalization.sections)
        {
            if let Some(rendered) = rendered {
                overlay.register_rendered_text_partitions_with_storage(
                    &source.paragraphs,
                    &rendered.paragraphs,
                    &self.styles,
                    storage,
                )?;
            }
        }
        for (section_index, section) in self.document.sections.iter().enumerate() {
            for (paragraph_index, paragraph) in section.paragraphs.iter().enumerate() {
                for (control_index, control) in paragraph.controls.iter().enumerate() {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    let key = super::super::TableTextReflowKey::from_table(table);
                    if !self
                        .render_normalization
                        .text_reflowed_tables
                        .contains(&key)
                    {
                        continue;
                    }
                    let direct_cell_text = self
                        .render_normalization
                        .text_reflowed_tables
                        .owns_cell_text_reflow(&key);
                    overlay.register_text_reflowed_table_with_storage(table, storage)?;
                    if direct_cell_text {
                        overlay.register_cell_text_reflow_start(table, table, storage)?;
                    }
                    if let Some(Control::Table(normalized)) = self
                        .render_normalization
                        .sections
                        .get(section_index)
                        .and_then(|section| section.as_ref())
                        .and_then(|section| section.paragraphs.get(paragraph_index))
                        .and_then(|paragraph| paragraph.controls.get(control_index))
                    {
                        overlay.register_text_reflowed_table_with_storage(normalized, storage)?;
                        if direct_cell_text {
                            overlay.register_cell_text_reflow_start(table, normalized, storage)?;
                        }
                    }
                }
            }
        }
        storage.bytes(std::mem::size_of_val(&overlay))?;
        let overlay = std::sync::Arc::new(overlay);
        self.render_normalization.overlay = std::sync::Arc::clone(&overlay);
        self.layout_engine.set_render_normalization_overlay(overlay);

        Ok(())
    }

    pub(crate) fn refresh_render_normalized_body_paragraph_after_edit(
        &mut self,
        section_idx: usize,
        para_idx: usize,
    ) {
        let mut source_para = self.document.sections[section_idx].paragraphs[para_idx].clone();
        let profile = self.effective_layout_profile();
        let source_composed = if profile.hwpx_stored_layout()
            && !profile.legacy_hwp3_stored_geometry()
            && has_widthless_stored_rows(&source_para)
            && section_has_unplaced_stored_rows(&self.document.sections[section_idx].paragraphs)
        {
            discard_widthless_rows_for_render(&mut source_para);
            crate::renderer::composer::compose_paragraph_in_context(&source_para, &self.styles)
        } else {
            self.composed[section_idx][para_idx].clone()
        };
        let Some(Some(section)) = self.render_normalization.sections.get_mut(section_idx) else {
            return;
        };
        if let Some(target) = std::sync::Arc::make_mut(&mut section.paragraphs).get_mut(para_idx) {
            *target = source_para;
        }
        if let Some(target) = std::sync::Arc::make_mut(&mut section.composed).get_mut(para_idx) {
            *target = source_composed;
        }
    }

    /// [#2308] 구조가 안정적인 deferred 셀 편집의 logical path revision을 올린다.
    ///
    /// API 호환을 위해 입력의 table-caption sentinel은 여기서만 해석하고, derived-state
    /// cache에는 명시적인 `RenderPathEntry`만 저장한다. 경로 불일치는 stale cache를
    /// 조용히 유지하지 않고 오류로 표면화한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mark_render_normalization_path_dirty(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<(), HwpError> {
        use crate::renderer::render_normalization::{RenderPath, RenderPathEntry};

        let control = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(|paragraph| paragraph.controls.get(control_idx))
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "render normalization path mismatch: section={section_idx} para={parent_para_idx} control={control_idx}"
                ))
            })?;

        let entry = match control {
            Control::Table(table) if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL => {
                let valid = table
                    .caption
                    .as_ref()
                    .is_some_and(|caption| cell_para_idx < caption.paragraphs.len());
                if !valid {
                    return Err(HwpError::RenderError(format!(
                        "render normalization table-caption path mismatch: control={control_idx} para={cell_para_idx}"
                    )));
                }
                RenderPathEntry::TableCaption {
                    control_index: control_idx,
                    paragraph_index: cell_para_idx,
                }
            }
            Control::Table(table) => {
                let valid = table
                    .cells
                    .get(cell_idx)
                    .is_some_and(|cell| cell_para_idx < cell.paragraphs.len());
                if !valid {
                    return Err(HwpError::RenderError(format!(
                        "render normalization table-cell path mismatch: control={control_idx} cell={cell_idx} para={cell_para_idx}"
                    )));
                }
                RenderPathEntry::TableCell {
                    control_index: control_idx,
                    cell_index: cell_idx,
                    paragraph_index: cell_para_idx,
                }
            }
            Control::Shape(shape) if cell_idx == super::super::TABLE_CAPTION_CELL_SENTINEL => {
                let valid = Self::shape_caption_ref(shape)
                    .is_some_and(|caption| cell_para_idx < caption.paragraphs.len());
                if !valid {
                    return Err(HwpError::RenderError(format!(
                        "render normalization shape-caption path mismatch: control={control_idx} para={cell_para_idx}"
                    )));
                }
                RenderPathEntry::ShapeCaption {
                    control_index: control_idx,
                    paragraph_index: cell_para_idx,
                }
            }
            Control::Shape(shape) => {
                let valid = super::super::helpers::get_textbox_at(shape, cell_idx)
                    .is_some_and(|textbox| cell_para_idx < textbox.paragraphs.len());
                if !valid {
                    return Err(HwpError::RenderError(format!(
                        "render normalization shape-textbox path mismatch: control={control_idx} para={cell_para_idx}"
                    )));
                }
                RenderPathEntry::ShapeTextBox {
                    control_index: control_idx,
                    textbox_index: cell_idx,
                    paragraph_index: cell_para_idx,
                }
            }
            Control::Picture(picture) => {
                let valid = picture
                    .caption
                    .as_ref()
                    .is_some_and(|caption| cell_para_idx < caption.paragraphs.len());
                if !valid {
                    return Err(HwpError::RenderError(format!(
                        "render normalization picture-caption path mismatch: control={control_idx} para={cell_para_idx}"
                    )));
                }
                RenderPathEntry::PictureCaption {
                    control_index: control_idx,
                    paragraph_index: cell_para_idx,
                }
            }
            _ => {
                return Err(HwpError::RenderError(format!(
                    "render normalization unsupported path control: section={section_idx} para={parent_para_idx} control={control_idx}"
                )));
            }
        };

        let path = RenderPath {
            section_index: section_idx,
            parent_paragraph_index: parent_para_idx,
            entries: vec![entry],
            target_control_index: None,
        };
        let revision = self
            .render_normalization
            .path_revisions
            .entry(path)
            .or_insert(0);
        *revision = revision.wrapping_add(1);
        Ok(())
    }

    /// Record that live text reflow superseded a top-level table's stored
    /// pagination frame. The logical path survives renderer reconstruction;
    /// concrete source/normalized pointers are rebuilt in the overlay.
    pub(crate) fn mark_table_text_reflowed_after_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<(), HwpError> {
        self.mark_table_text_reflowed_owner(section_idx, parent_para_idx, control_idx, false)
    }

    pub(crate) fn mark_table_text_reflowed_after_cell_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<(), HwpError> {
        self.mark_table_text_reflowed_owner(section_idx, parent_para_idx, control_idx, true)
    }

    fn mark_table_text_reflowed_owner(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_text: bool,
    ) -> Result<(), HwpError> {
        let table = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(|paragraph| paragraph.controls.get(control_idx))
            .and_then(|control| match control {
                Control::Table(table) => Some(table.as_ref()),
                _ => None,
            });
        let Some(table) = table else {
            return Err(HwpError::RenderError(format!(
                "text-reflowed table path mismatch: section={section_idx} para={parent_para_idx} control={control_idx}"
            )));
        };
        let key = super::super::TableTextReflowKey::from_table(table);
        if cell_text {
            self.render_normalization
                .text_reflowed_tables
                .insert_cell_text(key);
        } else {
            self.render_normalization.text_reflowed_tables.insert(key);
        }
        Ok(())
    }

    pub(crate) fn find_page(
        &self,
        page_num: u32,
    ) -> Result<
        (
            &crate::renderer::pagination::PageContent,
            &[crate::model::paragraph::Paragraph],
            &[ComposedParagraph],
        ),
        HwpError,
    > {
        let mut offset = 0u32;
        for (sec_idx, pr) in self.pagination.iter().enumerate() {
            if (page_num as usize) < offset as usize + pr.pages.len() {
                let local_idx = (page_num - offset) as usize;
                // [#2004] render-전용 정규화본 우선(부동 이미지 스택 재분류). 없으면 원본.
                let paragraphs = self.section_render_paragraphs(sec_idx);
                let composed = self.section_render_composed(sec_idx);
                return Ok((&pr.pages[local_idx], paragraphs, composed));
            }
            offset += pr.pages.len() as u32;
        }
        Err(HwpError::PageOutOfRange(page_num))
    }

    /// [#3697] dump-pages 텍스트/JSON 두 출력이 공유하는 구역 전처리.
    ///
    /// 미주 문단 합침(#1082)과 items 밖 문단(어울림/빈 줄 감춤) 페이지 귀속
    /// (#1700·#1705·#1955)을 한 곳에 두어, 텍스트 덤프와 JSON 계약이 서로 다른
    /// 진단을 보고하는 드리프트를 구조적으로 차단한다.
    fn page_dump_section_ctx<'a>(
        &'a self,
        sec_idx: usize,
        pr: &'a PaginationResult,
        sec_start_page: u32,
    ) -> PageDumpSectionCtx<'a> {
        use crate::model::control::Control;
        use crate::renderer::hwpunit_to_px;
        use crate::renderer::pagination::PageItem;

        let dpi = self.dpi;
        let body_paragraphs = self.section_render_paragraphs(sec_idx);
        // [Task #1082] 미주 paragraphs 를 본문 뒤에 합쳐 인덱싱 정합.
        // 미주 PageItem 의 para_index = body_paragraphs.len() + 미주 로컬 인덱스
        // (typeset.rs en_para_idx 와 동일). 합치지 않으면 미주 항목이 out-of-bounds 로
        // 본문이 빈 것처럼 표시된다(시험지 다단 미주 디버깅 차단).
        let body_len = body_paragraphs.len();
        let paragraphs: std::borrow::Cow<'a, [Paragraph]> = if pr.endnote_paragraphs.is_empty() {
            std::borrow::Cow::Borrowed(body_paragraphs)
        } else {
            std::borrow::Cow::Owned(
                body_paragraphs
                    .iter()
                    .chain(pr.endnote_paragraphs.iter())
                    .cloned()
                    .collect(),
            )
        };

        // [Task #1700] cc.items 에 없는 문단(어울림 흡수 / 빈 줄 감춤)을 페이지 PI 로 표면화
        // 하기 위한 사전 패스. 한글(OLE)은 이들을 본문 문단으로 카운트하므로 문단→페이지
        // 매핑이 정합된다. 레이아웃/렌더 트리는 변경하지 않으므로 기하·페이지 수·시각 불변.
        // 1) items 문단 → 표시 페이지(global+1) 매핑 — **마지막** 출현 페이지(다중 페이지 표는
        //    끝 페이지에 빈 문단이 따라오므로 last-page 가 한글과 정합).
        let mut item_disp_page: std::collections::HashMap<usize, u32> =
            std::collections::HashMap::new();
        // [#1705] 표의 첫(앵커) 출현 페이지 — 어울림 빈 문단이 표 옆 wrap zone 에 있을 때 사용.
        let mut item_first_page: std::collections::HashMap<usize, u32> =
            std::collections::HashMap::new();
        for (li, page) in pr.pages.iter().enumerate() {
            let disp = sec_start_page + li as u32 + 1;
            for cc in &page.column_contents {
                for item in &cc.items {
                    let pidx = match item {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. }
                        | PageItem::Table { para_index, .. }
                        | PageItem::PartialTable { para_index, .. }
                        | PageItem::Shape { para_index, .. } => Some(*para_index),
                        _ => None,
                    };
                    if let Some(p) = pidx {
                        item_disp_page.insert(p, disp); // 마지막(끝) 페이지
                        item_first_page.entry(p).or_insert(disp); // 첫(앵커) 페이지
                    }
                }
            }
        }
        // 2) 표면화 대상을 페이지별로 그룹화: (para_index, is_wrap, table_pi).
        //    - 어울림(wrap-around): 앵커 표(table_para_index)의 페이지에 귀속.
        //    - 빈 줄 감춤(hidden_empty_paras): 직전 item 문단(대개 표)의 페이지에 귀속.
        let mut extra_by_page: std::collections::HashMap<u32, Vec<(usize, bool, usize)>> =
            std::collections::HashMap::new();
        let mut emitted_extra: std::collections::HashSet<usize> = std::collections::HashSet::new();
        for page in pr.pages.iter() {
            for cc in &page.column_contents {
                for wp in &cc.wrap_around_paras {
                    if !emitted_extra.insert(wp.para_index) {
                        continue;
                    }
                    // [#1705] 어울림(floating) 표의 트레일링 빈 문단 귀속:
                    //   line_seg 폭(sw)이 좁으면(표 옆 wrap zone) 표의 **첫(앵커) 페이지**,
                    //   전체 폭이면(표 아래로 흐름) 표의 **마지막 페이지**.
                    //   한글은 wrap zone 문단을 앵커 페이지에, 전체폭 문단을 표 끝 페이지에 둔다.
                    let sw_px = paragraphs
                        .get(wp.para_index)
                        .and_then(|p| p.line_segs.first())
                        .map(|s| hwpunit_to_px(s.segment_width as i32, dpi))
                        .unwrap_or(0.0);
                    let body_w = page.layout.body_area.width;
                    let is_wrap_zone = sw_px > 0.0 && sw_px < body_w * 0.9;
                    // [#1955] 글뒤로/글앞으로 anchor 표는 플로우를 소비하지 않으므로
                    // 후행 문단은 폭과 무관하게 **앵커 페이지** 귀속 (한글: stored
                    // LINE_SEG vpos 가 앵커 쪽 위치를 가리킴).
                    let anchor_behind = paragraphs
                        .get(wp.table_para_index)
                        .map(|p| {
                            p.controls.iter().any(|c| {
                                matches!(c, Control::Table(t)
                                    if !t.common.treat_as_char
                                        && matches!(t.common.text_wrap,
                                            crate::model::shape::TextWrap::BehindText
                                                | crate::model::shape::TextWrap::InFrontOfText))
                            })
                        })
                        .unwrap_or(false);
                    let disp = if is_wrap_zone || anchor_behind {
                        item_first_page.get(&wp.table_para_index)
                    } else {
                        item_disp_page.get(&wp.table_para_index)
                    }
                    .copied()
                    .unwrap_or(sec_start_page + 1);
                    extra_by_page.entry(disp).or_default().push((
                        wp.para_index,
                        true,
                        wp.table_para_index,
                    ));
                }
            }
        }
        let mut hidden_sorted: Vec<usize> = pr
            .hidden_empty_paras
            .iter()
            .copied()
            .filter(|p| !item_disp_page.contains_key(p) && !emitted_extra.contains(p))
            .collect();
        hidden_sorted.sort_unstable();
        for hidx in hidden_sorted {
            let mut disp = sec_start_page + 1;
            for j in (0..hidx).rev() {
                if let Some(d) = item_disp_page.get(&j) {
                    disp = *d;
                    break;
                }
            }
            extra_by_page
                .entry(disp)
                .or_default()
                .push((hidx, false, 0));
            emitted_extra.insert(hidx);
        }

        PageDumpSectionCtx {
            paragraphs,
            body_len,
            extra_by_page,
        }
    }

    /// 프로덕션 조판(`TypesetEngine::format_paragraph`)이 부여하는 문단 높이.
    /// dump-pages 가 fallback `MeasuredSection` 이 아니라 이 값을 말한다 (#4628).
    pub fn production_paragraph_height(
        &self,
        section_idx: usize,
        para_index: usize,
        column_width_px: Option<f64>,
    ) -> Option<f64> {
        let col_w =
            column_width_px.or_else(|| self.dump_paragraph_column_width(section_idx, para_index));
        self.dump_production_paragraph_height(section_idx, para_index, col_w)
            .map(|h| h.total)
    }

    /// HeightMeasurer fallback `total_height`. 프로덕션 페이지네이션은 읽지 않는다 (#4628).
    pub fn fallback_measured_paragraph_total_height(
        &self,
        section_idx: usize,
        para_index: usize,
    ) -> Option<f64> {
        self.measured_sections
            .get(section_idx)?
            .get_paragraph_height(para_index)
    }

    fn dump_section_typesetter(&self, sec_idx: usize) -> TypesetEngine {
        let typesetter = TypesetEngine::new(self.dpi)
            .with_section_column_spacing_hu(
                self.document
                    .sections
                    .get(sec_idx)
                    .map_or(0, |section| i32::from(section.section_def.column_spacing)),
            )
            .with_render_normalization(std::sync::Arc::clone(&self.render_normalization.overlay));
        typesetter.apply_section_format_context(
            self.section_render_paragraphs(sec_idx),
            &self.styles,
            self.effective_layout_profile(),
            self.document.sections.get(sec_idx).map_or(0, |section| {
                crate::model::page::PageAreas::from_page_def(&section.section_def.page_def)
                    .body_area
                    .top
            }),
        );
        typesetter
    }

    fn dump_paragraph_column_width(&self, sec_idx: usize, para_index: usize) -> Option<f64> {
        use crate::renderer::pagination::PageItem;
        let pr = self.pagination.get(sec_idx)?;
        for page in &pr.pages {
            for cc in &page.column_contents {
                let hit = cc.items.iter().any(|item| {
                    matches!(item, PageItem::FullParagraph { para_index: pi } if *pi == para_index)
                });
                if hit {
                    return Self::dump_column_width_px(page, cc);
                }
            }
        }
        pr.pages
            .first()?
            .layout
            .column_areas
            .first()
            .map(|area| area.width)
    }

    fn dump_production_paragraph_height(
        &self,
        sec_idx: usize,
        para_index: usize,
        column_width_px: Option<f64>,
    ) -> Option<crate::renderer::typeset::DumpFormattedParagraphHeight> {
        let typesetter = self.dump_section_typesetter(sec_idx);
        let body_len = self.section_render_paragraphs(sec_idx).len();
        let pr = self.pagination.get(sec_idx)?;
        let paragraphs: std::borrow::Cow<'_, [Paragraph]> = if pr.endnote_paragraphs.is_empty() {
            std::borrow::Cow::Borrowed(self.section_render_paragraphs(sec_idx))
        } else {
            std::borrow::Cow::Owned(
                self.section_render_paragraphs(sec_idx)
                    .iter()
                    .chain(pr.endnote_paragraphs.iter())
                    .cloned()
                    .collect(),
            )
        };
        self.dump_production_paragraph_height_with(
            &typesetter,
            sec_idx,
            para_index,
            body_len,
            paragraphs.as_ref(),
            column_width_px,
        )
    }

    fn dump_production_paragraph_height_with(
        &self,
        typesetter: &crate::renderer::typeset::TypesetEngine,
        sec_idx: usize,
        para_index: usize,
        body_len: usize,
        paragraphs: &[Paragraph],
        column_width_px: Option<f64>,
    ) -> Option<crate::renderer::typeset::DumpFormattedParagraphHeight> {
        let para = paragraphs.get(para_index)?;
        let composed = if para_index < body_len {
            self.section_render_composed(sec_idx).get(para_index)
        } else {
            None
        };
        let next_stored_vpos = (para_index + 1 < body_len)
            .then(|| paragraphs.get(para_index + 1))
            .flatten()
            .and_then(|next| {
                crate::renderer::typeset::next_paragraph_stored_origin(
                    para,
                    next,
                    &self.styles,
                    self.dpi,
                )
            });
        Some(typesetter.dump_formatted_paragraph_height(
            para,
            composed,
            &self.styles,
            column_width_px,
            para_index >= body_len,
            self.pagination.get(sec_idx).and_then(|pr| {
                pr.pages
                    .iter()
                    .flat_map(|page| &page.column_contents)
                    .find_map(|column| column.inline_flow_plans.get(&para_index))
            }),
            next_stored_vpos,
        ))
    }

    fn dump_column_width_px(
        page: &crate::renderer::pagination::PageContent,
        cc: &crate::renderer::pagination::ColumnContent,
    ) -> Option<f64> {
        cc.zone_layout
            .as_ref()
            .unwrap_or(&page.layout)
            .column_areas
            .get(cc.column_index as usize)
            .or(page.layout.column_areas.first())
            .map(|area| area.width)
    }

    /// [#3697] 페이지네이션 결과를 기계 계약 JSON 으로 덤프 (#3608 1-C).
    ///
    /// 텍스트 덤프(`dump_page_items`)와 같은 순회·같은 구역 전처리
    /// (`page_dump_section_ctx`)를 공유하고, 표현만 구조화 필드로 바꾼다.
    /// 반환값은 `pages` 배열 — 봉투(schemaVersion·source 등)는 CLI 가 감싼다.
    pub fn dump_page_items_json(&self, page_filter: Option<u32>) -> serde_json::Value {
        use crate::model::control::Control;
        use crate::renderer::pagination::PageItem;

        let dpi = self.dpi;
        let mut pages_out: Vec<serde_json::Value> = Vec::new();
        let mut global_page = 0u32;

        for (sec_idx, pr) in self.pagination.iter().enumerate() {
            let ctx = self.page_dump_section_ctx(sec_idx, pr, global_page);
            let paragraphs: &[Paragraph] = &ctx.paragraphs;
            let body_len = ctx.body_len;
            let typesetter = self.dump_section_typesetter(sec_idx);

            // 미주 항목(pi >= body_len)의 원본 위치 — 텍스트 덤프의 `src=...` 와 동일.
            let endnote_source_json = |para_index: usize| -> serde_json::Value {
                if para_index < body_len {
                    return serde_json::Value::Null;
                }
                pr.endnote_para_sources
                    .get(para_index - body_len)
                    .map(|src| {
                        serde_json::json!({
                            "section": src.section_index,
                            "para": src.para_index,
                            "controlIndex": src.control_index,
                            "noteParaIndex": src.note_para_index,
                        })
                    })
                    .unwrap_or(serde_json::Value::Null)
            };

            for page in pr.pages.iter() {
                if let Some(pf) = page_filter {
                    if global_page != pf {
                        global_page += 1;
                        continue;
                    }
                }

                let la = &page.layout;
                let mut columns_out: Vec<serde_json::Value> = Vec::new();
                for (col_idx, cc) in page.column_contents.iter().enumerate() {
                    let hwp_used_px = compute_hwp_used_height(cc, paragraphs, dpi);
                    let mut items_out: Vec<serde_json::Value> = Vec::new();
                    for item in &cc.items {
                        let v = match item {
                            PageItem::FullParagraph { para_index } => {
                                let col_w = Self::dump_column_width_px(page, cc);
                                let height = self
                                    .dump_production_paragraph_height_with(
                                        &typesetter,
                                        sec_idx,
                                        *para_index,
                                        body_len,
                                        paragraphs,
                                        col_w,
                                    )
                                    .map(|mp| {
                                        serde_json::json!({
                                            "total": mp.total,
                                            "spacingBefore": mp.spacing_before,
                                            "lineHeightSum": mp.line_height_sum,
                                            "lineSpacingSum": mp.line_spacing_sum,
                                            "spacingAfter": mp.spacing_after,
                                        })
                                    });
                                serde_json::json!({
                                    "kind": "fullParagraph",
                                    "paraIndex": para_index,
                                    "isEndnote": *para_index >= body_len,
                                    "endnoteSource": endnote_source_json(*para_index),
                                    "height": height,
                                    "vpos": vpos_range_json(paragraphs.get(*para_index), None, None),
                                    "lineSegs": line_seg_brief_json(paragraphs.get(*para_index)),
                                    "textPreview": para_text_preview(paragraphs.get(*para_index)),
                                })
                            }
                            PageItem::PartialParagraph {
                                para_index,
                                start_line,
                                end_line,
                            } => serde_json::json!({
                                "kind": "partialParagraph",
                                "paraIndex": para_index,
                                "startLine": start_line,
                                "endLine": end_line,
                                "isEndnote": *para_index >= body_len,
                                "endnoteSource": endnote_source_json(*para_index),
                                "vpos": vpos_range_json(
                                    paragraphs.get(*para_index),
                                    Some(*start_line),
                                    Some(*end_line),
                                ),
                                "lineSegs": line_seg_brief_json(paragraphs.get(*para_index)),
                            }),
                            PageItem::Table {
                                para_index,
                                control_index,
                            } => serde_json::json!({
                                "kind": "table",
                                "paraIndex": para_index,
                                "controlIndex": control_index,
                                "isEndnote": *para_index >= body_len,
                                "endnoteSource": endnote_source_json(*para_index),
                                "table": table_summary_json(
                                    paragraphs,
                                    *para_index,
                                    *control_index,
                                    dpi,
                                    true,
                                ),
                                "vpos": vpos_range_json(paragraphs.get(*para_index), None, None),
                                "lineSegs": line_seg_brief_json(paragraphs.get(*para_index)),
                            }),
                            PageItem::PartialTable {
                                para_index,
                                control_index,
                                start_row,
                                end_row,
                                is_continuation,
                                start_cut,
                                end_cut,
                                ..
                            } => serde_json::json!({
                                "kind": "partialTable",
                                "paraIndex": para_index,
                                "controlIndex": control_index,
                                "startRow": start_row,
                                "endRow": end_row,
                                "isContinuation": is_continuation,
                                "startCut": start_cut,
                                "endCut": end_cut,
                                "isEndnote": *para_index >= body_len,
                                "endnoteSource": endnote_source_json(*para_index),
                                "table": table_summary_json(
                                    paragraphs,
                                    *para_index,
                                    *control_index,
                                    dpi,
                                    false,
                                ),
                                "vpos": vpos_range_json(paragraphs.get(*para_index), None, None),
                                "lineSegs": line_seg_brief_json(paragraphs.get(*para_index)),
                            }),
                            PageItem::Shape {
                                para_index,
                                control_index,
                            } => {
                                let control = paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.controls.get(*control_index))
                                    .map(|c| match c {
                                        Control::Shape(s) => serde_json::json!({
                                            "type": "shape",
                                            "textWrap": format!("{:?}", s.common().text_wrap),
                                            "treatAsChar": s.common().treat_as_char,
                                        }),
                                        Control::Picture(p) => serde_json::json!({
                                            "type": "picture",
                                            "treatAsChar": p.common.treat_as_char,
                                        }),
                                        Control::Equation(_) => {
                                            serde_json::json!({ "type": "equation" })
                                        }
                                        _ => serde_json::json!({ "type": "other" }),
                                    });
                                serde_json::json!({
                                    "kind": "shape",
                                    "paraIndex": para_index,
                                    "controlIndex": control_index,
                                    "isEndnote": *para_index >= body_len,
                                    "endnoteSource": endnote_source_json(*para_index),
                                    "control": control,
                                    "vpos": vpos_range_json(paragraphs.get(*para_index), None, None),
                                    "lineSegs": line_seg_brief_json(paragraphs.get(*para_index)),
                                })
                            }
                            PageItem::EndnoteSeparator {
                                separator_length,
                                margin_above,
                                margin_below,
                                line_width,
                                color,
                                ..
                            } => serde_json::json!({
                                "kind": "endnoteSeparator",
                                "separatorLength": separator_length,
                                "marginAbove": margin_above,
                                "marginBelow": margin_below,
                                "lineWidth": line_width,
                                "color": format!("#{:06x}", color & 0x00ff_ffff),
                            }),
                        };
                        items_out.push(v);
                    }
                    columns_out.push(serde_json::json!({
                        "index": col_idx,
                        "itemCount": cc.items.len(),
                        "usedHeight": cc.used_height,
                        "hwpUsedHeight": hwp_used_px,
                        "usedDiff": hwp_used_px.map(|h| cc.used_height - h),
                        "zoneYOffset": cc.zone_y_offset,
                        "items": items_out,
                    }));
                }

                // [Task #1700] cc.items 에 없는 문단(어울림/빈 줄 감춤) — 텍스트 덤프와 동일 귀속.
                let disp_page = global_page + 1;
                let extras_out: Vec<serde_json::Value> = ctx
                    .extra_by_page
                    .get(&disp_page)
                    .map(|list| {
                        list.iter()
                            .map(|(pidx, is_wrap, tpi)| {
                                if *is_wrap {
                                    serde_json::json!({
                                        "kind": "wrapAroundPara",
                                        "paraIndex": pidx,
                                        "tableParaIndex": tpi,
                                        "textPreview": para_text_preview(paragraphs.get(*pidx)),
                                    })
                                } else {
                                    serde_json::json!({
                                        "kind": "hiddenEmptyPara",
                                        "paraIndex": pidx,
                                        "textPreview": para_text_preview(paragraphs.get(*pidx)),
                                    })
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                pages_out.push(serde_json::json!({
                    "pageIndex": global_page,
                    "displayPage": global_page + 1,
                    "section": sec_idx,
                    "pageNumber": page.page_number,
                    "bodyArea": {
                        "x": la.body_area.x,
                        "y": la.body_area.y,
                        "width": la.body_area.width,
                        "height": la.body_area.height,
                    },
                    "columns": columns_out,
                    "extras": extras_out,
                }));

                global_page += 1;
            }
        }
        serde_json::Value::Array(pages_out)
    }

    /// 페이지네이션 결과를 텍스트로 덤프 (디버깅용).
    /// page_filter: None이면 전체, Some(n)이면 해당 페이지만.
    pub fn dump_page_items(&self, page_filter: Option<u32>) -> String {
        use crate::model::control::Control;
        use crate::renderer::hwpunit_to_px;
        use crate::renderer::pagination::PageItem;

        let dpi = self.dpi;
        let mut out = String::new();
        let mut global_page = 0u32;

        for (sec_idx, pr) in self.pagination.iter().enumerate() {
            // [#3697] 구역 전처리(미주 합침 #1082 · items 밖 문단 귀속 #1700 계열)는
            // JSON 덤프(`dump_page_items_json`)와 공유한다 — 두 출력의 드리프트 차단.
            let ctx = self.page_dump_section_ctx(sec_idx, pr, global_page);
            let paragraphs: &[Paragraph] = &ctx.paragraphs;
            let body_len = ctx.body_len;
            let extra_by_page = &ctx.extra_by_page;
            let typesetter = self.dump_section_typesetter(sec_idx);

            for (local_idx, page) in pr.pages.iter().enumerate() {
                if let Some(pf) = page_filter {
                    if global_page != pf {
                        global_page += 1;
                        continue;
                    }
                }

                out.push_str(&format!(
                    "\n=== 페이지 {} (global_idx={}, section={}, page_num={}) ===\n",
                    global_page + 1,
                    global_page,
                    sec_idx,
                    page.page_number
                ));

                // 페이지 레이아웃 정보
                let la = &page.layout;
                out.push_str(&format!(
                    "  body_area: x={:.1} y={:.1} w={:.1} h={:.1}\n",
                    la.body_area.x, la.body_area.y, la.body_area.width, la.body_area.height
                ));

                for (col_idx, cc) in page.column_contents.iter().enumerate() {
                    let hwp_used_px = compute_hwp_used_height(cc, paragraphs, dpi);
                    let diff_str = match hwp_used_px {
                        Some(hwp) => format!(
                            ", hwp_used≈{:.1}px, diff={:+.1}px",
                            hwp,
                            cc.used_height - hwp
                        ),
                        None => String::new(),
                    };
                    out.push_str(&format!(
                        "  단 {} (items={}, used={:.1}px{}{})\n",
                        col_idx,
                        cc.items.len(),
                        cc.used_height,
                        diff_str,
                        if cc.zone_y_offset > 0.0 {
                            format!(", zone_y_offset={:.1}", cc.zone_y_offset)
                        } else {
                            String::new()
                        }
                    ));

                    for item in &cc.items {
                        let endnote_source_info = |para_index: usize| -> String {
                            if para_index < body_len {
                                return String::new();
                            }
                            let local = para_index - body_len;
                            pr.endnote_para_sources
                                .get(local)
                                .map(|src| {
                                    format!(
                                        " src=s{}:p{}:ci{}:note{}",
                                        src.section_index,
                                        src.para_index,
                                        src.control_index,
                                        src.note_para_index
                                    )
                                })
                                .unwrap_or_default()
                        };

                        match item {
                            PageItem::FullParagraph { para_index } => {
                                let text_preview = paragraphs
                                    .get(*para_index)
                                    .map(|p| {
                                        let t: String = p
                                            .text
                                            .chars()
                                            .filter(|c| *c > '\u{001F}')
                                            .take(40)
                                            .collect();
                                        if t.is_empty() {
                                            "(빈)".to_string()
                                        } else {
                                            t
                                        }
                                    })
                                    .unwrap_or_default();
                                let col_w = Self::dump_column_width_px(page, cc);
                                let height = self
                                    .dump_production_paragraph_height_with(
                                        &typesetter,
                                        sec_idx,
                                        *para_index,
                                        body_len,
                                        paragraphs,
                                        col_w,
                                    )
                                    .map(|mp| {
                                        let lines = mp.line_height_sum + mp.line_spacing_sum;
                                        format!(
                                            "h={:.1} (sb={:.1} lines={:.1} lh={:.1} ls={:.1} sa={:.1})",
                                            mp.total,
                                            mp.spacing_before,
                                            lines,
                                            mp.line_height_sum,
                                            mp.line_spacing_sum,
                                            mp.spacing_after,
                                        )
                                    })
                                    .unwrap_or_default();
                                let vpos_info =
                                    format_vpos_range(paragraphs.get(*para_index), None, None);
                                let line_seg_info =
                                    format_line_seg_brief(paragraphs.get(*para_index));
                                let source_info = endnote_source_info(*para_index);
                                let kind = if *para_index >= body_len {
                                    "FullParagraph[미주]"
                                } else {
                                    "FullParagraph"
                                };
                                out.push_str(&format!(
                                    "    {}  pi={}  {}  {}{}  {}  \"{}\"\n",
                                    kind,
                                    para_index,
                                    height,
                                    vpos_info,
                                    source_info,
                                    line_seg_info,
                                    text_preview
                                ));
                            }
                            PageItem::PartialParagraph {
                                para_index,
                                start_line,
                                end_line,
                            } => {
                                let vpos_info = format_vpos_range(
                                    paragraphs.get(*para_index),
                                    Some(*start_line),
                                    Some(*end_line),
                                );
                                let line_seg_info =
                                    format_line_seg_brief(paragraphs.get(*para_index));
                                let source_info = endnote_source_info(*para_index);
                                // [#2152] 미주 문단 항목은 모든 kind 에 [미주] 라벨 —
                                // per-pi 오라클이 본문 pi 만 세도록 하는 판별 신호.
                                let en = if *para_index >= body_len {
                                    "[미주]"
                                } else {
                                    ""
                                };
                                out.push_str(&format!(
                                    "    PartialParagraph{}  pi={}  lines={}..{}  {}{}  {}\n",
                                    en,
                                    para_index,
                                    start_line,
                                    end_line,
                                    vpos_info,
                                    source_info,
                                    line_seg_info
                                ));
                            }
                            PageItem::Table {
                                para_index,
                                control_index,
                            } => {
                                let table_info = paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.controls.get(*control_index))
                                    .map(|c| {
                                        if let Control::Table(t) = c {
                                            let h = hwpunit_to_px(t.common.height as i32, dpi);
                                            let w = hwpunit_to_px(t.common.width as i32, dpi);
                                            format!(
                                                "{}x{}  {:.1}x{:.1}px  wrap={:?} tac={}",
                                                t.row_count,
                                                t.col_count,
                                                w,
                                                h,
                                                t.common.text_wrap,
                                                t.common.treat_as_char
                                            )
                                        } else {
                                            String::new()
                                        }
                                    })
                                    .unwrap_or_default();
                                let vpos_info =
                                    format_vpos_range(paragraphs.get(*para_index), None, None);
                                let line_seg_info =
                                    format_line_seg_brief(paragraphs.get(*para_index));
                                let source_info = endnote_source_info(*para_index);
                                let en = if *para_index >= body_len {
                                    "[미주]"
                                } else {
                                    ""
                                };
                                out.push_str(&format!(
                                    "    Table{}          pi={} ci={}  {}  {}{}  {}\n",
                                    en,
                                    para_index,
                                    control_index,
                                    table_info,
                                    vpos_info,
                                    source_info,
                                    line_seg_info
                                ));
                            }
                            PageItem::PartialTable {
                                para_index,
                                control_index,
                                start_row,
                                end_row,
                                is_continuation,
                                start_cut,
                                end_cut,
                                ..
                            } => {
                                let table_info = paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.controls.get(*control_index))
                                    .map(|c| {
                                        if let Control::Table(t) = c {
                                            format!("{}x{}", t.row_count, t.col_count)
                                        } else {
                                            String::new()
                                        }
                                    })
                                    .unwrap_or_default();
                                let vpos_info =
                                    format_vpos_range(paragraphs.get(*para_index), None, None);
                                let line_seg_info =
                                    format_line_seg_brief(paragraphs.get(*para_index));
                                let source_info = endnote_source_info(*para_index);
                                // [Task #993] 분할 표 진단 정보 — 행 컷이 비어 있지
                                // 않으면 셀 내 분할(컷 = 셀별 소비 유닛 수).
                                let split_info = if !start_cut.is_empty() || !end_cut.is_empty() {
                                    format!("  start_cut={:?} end_cut={:?}", start_cut, end_cut)
                                } else {
                                    String::new()
                                };
                                let en = if *para_index >= body_len {
                                    "[미주]"
                                } else {
                                    ""
                                };
                                out.push_str(&format!("    PartialTable{}   pi={} ci={}  rows={}..{}  cont={}  {}  {}{}  {}{}\n",
                                    en, para_index, control_index, start_row, end_row, is_continuation, table_info, vpos_info, source_info, line_seg_info, split_info));
                            }
                            PageItem::Shape {
                                para_index,
                                control_index,
                            } => {
                                let shape_info = paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.controls.get(*control_index))
                                    .map(|c| match c {
                                        Control::Shape(s) => format!(
                                            "wrap={:?} tac={}",
                                            s.common().text_wrap,
                                            s.common().treat_as_char
                                        ),
                                        Control::Picture(p) => {
                                            format!("그림 tac={}", p.common.treat_as_char)
                                        }
                                        Control::Equation(_) => "수식".to_string(),
                                        _ => String::new(),
                                    })
                                    .unwrap_or_default();
                                let vpos_info =
                                    format_vpos_range(paragraphs.get(*para_index), None, None);
                                let line_seg_info =
                                    format_line_seg_brief(paragraphs.get(*para_index));
                                let source_info = endnote_source_info(*para_index);
                                let en = if *para_index >= body_len {
                                    "[미주]"
                                } else {
                                    ""
                                };
                                out.push_str(&format!(
                                    "    Shape{}          pi={} ci={}  {}  {}{}  {}\n",
                                    en,
                                    para_index,
                                    control_index,
                                    shape_info,
                                    vpos_info,
                                    source_info,
                                    line_seg_info
                                ));
                            }
                            PageItem::EndnoteSeparator {
                                separator_length,
                                margin_above,
                                margin_below,
                                line_width,
                                color,
                                ..
                            } => {
                                out.push_str(&format!(
                                    "    EndnoteSeparator len={} above={} below={} width={} color=#{:06x}\n",
                                    separator_length, margin_above, margin_below, line_width, color & 0x00ff_ffff
                                ));
                            }
                        }
                    }
                }

                // [Task #1700] cc.items 에 없는 문단(어울림 / 빈 줄 감춤) 표면화.
                let disp_page = global_page + 1;
                if let Some(list) = extra_by_page.get(&disp_page) {
                    for (pidx, is_wrap, tpi) in list {
                        let preview = paragraphs
                            .get(*pidx)
                            .map(|p| {
                                let t: String = p
                                    .text
                                    .chars()
                                    .filter(|c| *c > '\u{001F}')
                                    .take(40)
                                    .collect();
                                if t.is_empty() {
                                    "(빈)".to_string()
                                } else {
                                    t
                                }
                            })
                            .unwrap_or_default();
                        if *is_wrap {
                            out.push_str(&format!(
                                "    WrapAroundPara  pi={}  table_pi={}  \"{}\"\n",
                                pidx, tpi, preview
                            ));
                        } else {
                            out.push_str(&format!(
                                "    HiddenEmptyPara  pi={}  \"{}\"\n",
                                pidx, preview
                            ));
                        }
                    }
                }

                global_page += 1;
            }
        }

        out
    }

    /// 페이지 렌더 트리 캐시 무효화 (from_page 이상 페이지만 무효화).
    pub(crate) fn invalidate_page_tree_cache_from(&self, from_page: u32) {
        if from_page == 0 {
            self.page_generations.borrow_mut().invalidate_all();
        } else {
            let mut generations = self.page_generations.borrow_mut();
            let generation = generations.advance();
            generations
                .changed
                .extend((from_page..self.page_count()).map(|page| (page, generation)));
        }
        let mut cache = self.page_tree_cache.borrow_mut();
        let from = from_page as usize;
        self.print_alpha_prefix
            .borrow_mut()
            .truncate(from.saturating_add(1));
        self.invalidate_print_solid_fill_from(from_page);
        cache.remove_from(from);
        // 대표 HF tree는 일반 pagination tree와 다른 active target을 담는다. 부분
        // 무효화의 원인이 HF 자체가 아니더라도 body/쪽번호/페이지 기하가 바뀔 수 있어
        // 단일 entry를 보수적으로 비운다 (#6452).
        self.header_footer_preview_tree_cache.borrow_mut().take();
        self.invalidate_layer_trees_from(from);
    }

    /// 한 페이지의 렌더 트리와 그 파생 표현을 함께 무효화한다.
    pub(crate) fn invalidate_page_tree_cache_page(&self, page_num: u32) {
        self.page_generations.borrow_mut().invalidate_page(page_num);
        let idx = page_num as usize;
        // 앞쪽에 이미 채움이 있었거나 뒤쪽에서 이 쪽까지의 이력을 읽지 않았다면
        // 뒤쪽 Print 변형을 찾을 필요도 없다. 투명 PNG의 순번은 별도로 이어진다.
        let affects_print_suffix = match self.print_solid_fill_prefix.get() {
            PrintSolidFillPrefix::FirstFillOn(first) => first >= page_num,
            PrintSolidFillPrefix::NoFillBefore(next) => next > page_num,
        } || self.print_alpha_prefix.borrow().len()
            > idx.saturating_add(1);
        self.print_alpha_prefix
            .borrow_mut()
            .truncate(idx.saturating_add(1));
        self.invalidate_print_solid_fill_from(page_num);
        self.page_tree_cache.borrow_mut().remove(idx);
        // 대표 HF tree도 페이지 숨김 상태를 포함하므로 함께 무효화한다 (#6452).
        self.header_footer_preview_tree_cache.borrow_mut().take();
        self.invalidate_layer_trees_page(idx, affects_print_suffix);
    }

    fn invalidate_layer_trees_page(&self, page: usize, affects_print_suffix: bool) {
        fn invalidate<T: Clone>(
            cache: &mut crate::document_core::OutputCache<T>,
            page: usize,
            affects_print_suffix: bool,
        ) {
            cache.remove(page);
            // 앞쪽 인쇄 순서를 사용하는 Print만 뒤쪽의 좌표나 투명도에 영향을 받는다.
            if affects_print_suffix {
                cache.retain_from(page.saturating_add(1), |key| {
                    key & LAYER_PROFILE_MASK != layer_profile_bits(RenderProfile::Print)
                });
            }
        }

        self.print_page_tree_cache
            .borrow_mut()
            .take_if(|(cached, _)| *cached as usize == page);
        invalidate(
            &mut self.layer_tree_json_cache.borrow_mut(),
            page,
            affects_print_suffix,
        );
        invalidate(
            &mut self.page_layer_tree_cache.borrow_mut(),
            page,
            affects_print_suffix,
        );
    }

    fn invalidate_layer_trees_from(&self, page: usize) {
        self.print_page_tree_cache
            .borrow_mut()
            .take_if(|(cached, _)| *cached as usize >= page);
        self.layer_tree_json_cache.borrow_mut().remove_from(page);
        self.page_layer_tree_cache.borrow_mut().remove_from(page);
    }

    /// [#3137 Stage 4] same-line인 셀 문단 꼬리 편집을 캐시된 TextLine에 반영한다.
    ///
    /// 이 경로는 새 page tree를 만들지 않는다. 기존 캐시에 대상 마지막 줄이 정확히
    /// 하나 있고, 편집 후 문단도 컨트롤/번호/배경 없는 가로 plain text이며 자연 폭이
    /// 셀 너비 안에 있는 경우에만 TextRun 자식을 재생성한다. 하나라도 다르면 caller가
    /// 기존 `invalidate_page_tree_cache_from(0)`으로 폴백한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_patch_cached_focused_cell_tail_line(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        line_index: usize,
        line_start: usize,
        old_text_len: usize,
        new_text_len: usize,
        insertion_start: Option<usize>,
    ) -> Option<FocusedPageTreePatch> {
        // partial Canvas replay는 일반 화면 text만 대상으로 한다. 편집 표식/디버그
        // overlay는 bbox 밖에 별도 glyph를 그릴 수 있으므로 기존 full repaint를 유지한다.
        if self.show_paragraph_marks || self.show_control_codes || self.debug_overlay {
            return None;
        }
        let valid_table_cell = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(|paragraph| paragraph.controls.get(control_idx))
            .and_then(|control| match control {
                Control::Table(table) if cell_idx != super::super::TABLE_CAPTION_CELL_SENTINEL => {
                    // An evicted sibling may still have a live layer or raster. One
                    // cached line is not proof that a repeated header occurs once.
                    table.cells.get(cell_idx).filter(|cell| {
                        !table.repeat_header
                            || table.row_count <= 1
                            || cell.row as usize >= table.leading_header_rows().len()
                    })
                }
                _ => None,
            })
            .and_then(|cell| cell.paragraphs.get(cell_para_idx))
            .is_some();
        if !valid_table_cell {
            return None;
        }
        let paragraph = self.get_cell_paragraph_ref(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )?;
        if paragraph.text.chars().count() != new_text_len
            || paragraph.text.encode_utf16().count() != new_text_len
            || !paragraph.controls.is_empty()
            || !paragraph.range_tags.is_empty()
            || !paragraph.field_ranges.is_empty()
            || !paragraph.orphan_field_ends.is_empty()
            || !paragraph.tab_extended.is_empty()
            || paragraph
                .text
                .chars()
                .any(|character| matches!(character, '\r' | '\n' | '\t'))
        {
            return None;
        }

        let composed =
            crate::renderer::composer::compose_paragraph_in_context(paragraph, &self.styles);
        if composed.numbering_text.is_some()
            || !composed.inline_controls.is_empty()
            || !composed.tac_controls.is_empty()
            || !composed.footnote_positions.is_empty()
            || !composed.tab_extended.is_empty()
            || composed.lines.len() != paragraph.line_segs.len()
            || line_index + 1 != composed.lines.len()
        {
            return None;
        }
        let line = composed.lines.get(line_index)?;
        if line.char_start != line_start || line.has_line_break || line.runs.is_empty() {
            return None;
        }
        let alignment = self
            .styles
            .para_styles
            .get(paragraph.para_shape_id as usize)
            .map(|style| style.alignment)
            .unwrap_or(Alignment::Left);
        if !focused_partial_repaint_alignment_is_safe(
            alignment,
            line_index + 1 == composed.lines.len(),
            line.has_line_break,
        ) {
            return None;
        }

        let mut candidates = Vec::new();
        {
            let cache = self.page_tree_cache.borrow();
            for (page_index, tree) in cache.iter() {
                collect_cached_focused_tail_lines(
                    &tree.root,
                    None,
                    page_index,
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                    line_index,
                    line_start,
                    old_text_len,
                    &mut candidates,
                );
            }
        }
        if candidates.len() != 1 {
            return None;
        }
        let template = candidates.pop().expect("길이 1을 확인한 focused line");
        // HWPX 원본 LINE_SEG가 권위 폭을 담은 경우에는 cell layout이 다시 계산한 폭보다
        // 마지막 줄이 더 넓을 수 있다. same-line tail edit는 그 저장 폭까지 허용해야
        // #2214의 실제 61번째 boundary 전에도 #3137 cache patch를 유지한다. 이 값은
        // patch 허용 guard에만 사용하고, 기존 cached TextRun style은 바꾸지 않는다.
        let line_width_limit = if matches!(self.source_format, crate::parser::FileFormat::Hwpx) {
            paragraph
                .line_segs
                .get(line_index)
                .filter(|segment| {
                    segment.segment_width > 0
                        && segment.tag
                            & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                })
                .map(|segment| crate::renderer::hwpunit_to_px(segment.segment_width, self.dpi))
                .filter(|width| width.is_finite() && *width > 0.0)
                .unwrap_or(template.layout_style.available_width)
        } else {
            template.layout_style.available_width
        };
        if !template.line_bbox.x.is_finite()
            || !template.line_bbox.y.is_finite()
            || !template.line_bbox.width.is_finite()
            || !template.line_bbox.height.is_finite()
            || template.line_bbox.width <= 0.0
            || template.line_bbox.height <= 0.0
        {
            return None;
        }

        let mut char_start = line_start;
        let mut x = template.run_x;
        let mut prepared = Vec::with_capacity(line.runs.len());
        for (run_index, run) in line.runs.iter().enumerate() {
            let char_style = self.styles.char_styles.get(run.char_style_id as usize)?;
            let run_border_fill_id = char_style.border_fill_id;
            let run_has_background = run_border_fill_id > 0
                && self
                    .styles
                    .border_styles
                    .get((run_border_fill_id as usize).saturating_sub(1))
                    .is_some_and(|border| border.fill_color.is_some());
            if run.display_text.is_some()
                || run.char_overlap.is_some()
                || run.footnote_marker.is_some()
                || !(run.lang_index <= 3 || run.lang_index == 5)
                || run_has_background
            {
                return None;
            }

            let mut style = run.text_style(&self.styles);
            if !focused_partial_repaint_style_is_safe(&style) {
                return None;
            }
            style.default_tab_width = template.layout_style.default_tab_width;
            style.tab_stops = template.layout_style.tab_stops.clone();
            style.auto_tab_right = template.layout_style.auto_tab_right;
            style.available_width = template.layout_style.available_width;
            style.text_start_offset = template.layout_style.text_start_offset;
            style.line_x_offset = x - template.column_x;
            style.right_tab_block_width_override = None;
            style.tab_leaders.clear();
            style.inline_tabs.clear();
            style.extra_word_spacing = 0.0;
            style.extra_char_spacing = 0.0;
            style.extra_dash_advance = 0.0;

            // [#7254] 부분 재페인트도 전체 조판과 같은 폭을 쓴다 — 여기서만
            // 반올림하면 패치한 줄이 새로 만든 쪽과 달라진다(`#3137`·`#2214`).
            let width = estimate_text_width_exact(&run.text, &style);
            if !width.is_finite() || width < 0.0 {
                return None;
            }
            let run_len = run.text.chars().count();
            let is_last_run = run_index + 1 == line.runs.len();
            prepared.push((
                TextRunNode {
                    text: run.text.clone(),
                    style,
                    char_shape_id: Some(run.char_style_id),
                    para_shape_id: Some(composed.para_style_id),
                    section_index: Some(section_idx),
                    para_index: Some(cell_para_idx),
                    char_start: Some(char_start),
                    cell_context: Some(template.cell_context.clone()),
                    is_para_end: is_last_run,
                    is_line_break_end: false,
                    rotation: 0.0,
                    is_vertical: false,
                    char_overlap: None,
                    border_fill_id: run_border_fill_id,
                    baseline: template.baseline,
                    field_marker: FieldMarkerType::None,
                    layout_positions: None,
                    display_text: None,
                },
                BoundingBox::new(x, template.run_y, width, template.run_height),
            ));
            char_start += run_len;
            x += width;
        }
        if char_start != new_text_len || x - template.run_x > line_width_limit + 0.051 {
            return None;
        }

        let (print_fill_changed, start_rect_json) =
            self.page_tree_cache
                .borrow_mut()
                .edit(template.page_index, |tree| {
                    let tree = Arc::make_mut(tree);
                    let mut replacement_nodes = Vec::with_capacity(prepared.len());
                    for (run, bbox) in prepared {
                        let node_id = tree.next_id();
                        replacement_nodes.push(RenderNode::new(
                            node_id,
                            RenderNodeType::TextRun(run),
                            bbox,
                        ));
                    }
                    let line_node = find_render_node_mut(&mut tree.root, template.line_node_id)?;
                    if !matches!(line_node.node_type, RenderNodeType::TextLine(_)) {
                        return None;
                    }
                    let had_fill =
                        LayerBuilder::node_has_print_solid_fill(line_node, self.hangul2024_compat);
                    let before = descendants_bytes(line_node);
                    line_node.children = replacement_nodes;
                    // 두 줄의 경계는 앞줄 끝과 다음 줄 시작이 같은 offset이다.
                    // 기존 조회와 줄 affinity 보정이 두 줄을 보고 결정하게 둔다.
                    let start_rect = insertion_start
                        .filter(|&offset| line_index == 0 || offset > line_start)
                        .and_then(|offset| {
                            super::cursor_rect::focused_cell_start_rect_json(
                                line_node,
                                template.cell_bbox?,
                                section_idx,
                                &template.cell_context,
                                offset,
                                template.page_index as u32,
                            )
                        });
                    let after = descendants_bytes(line_node);
                    let changed = had_fill
                        != LayerBuilder::node_has_print_solid_fill(
                            line_node,
                            self.hangul2024_compat,
                        );
                    Some(((changed, start_rect), before, after))
                })?;

        self.page_generations
            .borrow_mut()
            .invalidate_page(template.page_index as u32);
        if print_fill_changed {
            self.invalidate_print_solid_fill_from(template.page_index as u32);
        }
        self.invalidate_layer_trees_page(template.page_index, print_fill_changed);
        self.header_footer_preview_tree_cache.borrow_mut().take();
        Some(FocusedPageTreePatch {
            page_index: template.page_index as u32,
            start_rect_json,
            dirty_rect: BoundingBox::new(
                template.line_bbox.x - FOCUSED_PAGE_REPAINT_PAD,
                template.line_bbox.y - FOCUSED_PAGE_REPAINT_PAD,
                template.line_bbox.width + FOCUSED_PAGE_REPAINT_PAD * 2.0,
                template.line_bbox.height + FOCUSED_PAGE_REPAINT_PAD * 2.0,
            ),
        })
    }

    /// 페이지 렌더 트리 캐시 전체 무효화.
    pub(crate) fn invalidate_page_tree_cache(&self) {
        self.page_generations.borrow_mut().invalidate_all();
        self.clear_page_tree_storage();
        self.layout_engine.clear_layout_caches();
    }

    /// 문서 내용과 화면 쪽 세대를 그대로 두고 렌더 트리와 셀 조판 캐시를 비운다.
    pub fn clear_render_caches(&self) {
        self.embedded_font_cache.entries.take();
        self.clear_page_tree_storage();
        self.layout_engine.clear_layout_caches();
    }

    /// Release cached representations of one page without changing its content generation.
    pub fn release_page_cache(&self, page_num: u32) {
        let page = page_num as usize;
        self.page_tree_cache.borrow_mut().remove(page);
        self.layer_tree_json_cache.borrow_mut().remove(page);
        self.page_layer_tree_cache.borrow_mut().remove(page);
        let mut print = self.print_page_tree_cache.borrow_mut();
        if print.as_ref().is_some_and(|(index, _)| *index == page_num) {
            print.take();
        }
        let mut preview = self.header_footer_preview_tree_cache.borrow_mut();
        if preview.as_ref().is_some_and(|(key, _)| key.0 == page_num) {
            preview.take();
        }
    }

    /// Limit the number of retained pages in each render cache. Zero removes
    /// the page-count limit; existing byte budgets still apply.
    pub fn set_render_cache_limit(&self, max_pages: usize) {
        self.page_tree_cache.borrow_mut().set_max_pages(max_pages);
        self.page_layer_tree_cache
            .borrow_mut()
            .set_max_pages(max_pages);
        self.layer_tree_json_cache
            .borrow_mut()
            .set_max_pages(max_pages);
    }

    fn clear_page_tree_storage(&self) {
        self.page_tree_cache.borrow_mut().clear();
        self.print_page_tree_cache.borrow_mut().take();
        self.print_alpha_prefix.borrow_mut().clear();
        self.print_solid_fill_prefix
            .set(PrintSolidFillPrefix::NoFillBefore(0));
        self.header_footer_preview_tree_cache.borrow_mut().take();
        self.layer_tree_json_cache.borrow_mut().clear();
        self.page_layer_tree_cache.borrow_mut().clear();
    }

    /// 읽는 쪽이 여러 쪽을 보유하거나 JS를 거쳐 재진입하더라도 캐시 자체를 빌려 두지 않는다.
    pub(crate) fn shared_page_tree_cached(
        &self,
        page_num: u32,
    ) -> Result<Arc<PageRenderTree>, HwpError> {
        let index = page_num as usize;
        if let Some(tree) = self.page_tree_cache.borrow().get(index) {
            return Ok(Arc::clone(tree));
        }

        // 잘못된 쪽 번호로 캐시를 늘리지 않도록 빌드 성공 뒤에만 슬롯을 만든다.
        let tree = Arc::new(self.build_page_tree(page_num)?);
        self.page_tree_cache
            .borrow_mut()
            .insert(index, Arc::clone(&tree), page_bytes(&tree));
        Ok(tree)
    }

    pub(crate) fn with_page_tree_cached<T>(
        &self,
        page_num: u32,
        read: impl FnOnce(&PageRenderTree) -> Result<T, HwpError>,
    ) -> Result<T, HwpError> {
        let tree = self.shared_page_tree_cached(page_num)?;
        read(&tree)
    }

    /// 머리말/꼬리말 정의가 속한 구역의 대표 편집 페이지를 반환한다.
    ///
    /// 대표 페이지는 구역 첫 페이지다. 물리 홀짝과 무관한 편집 표면일 뿐 pagination의
    /// active_header/active_footer나 문서 IR을 바꾸지 않는다.
    pub(crate) fn header_footer_preview_page_for_section(
        &self,
        section_idx: usize,
    ) -> Result<u32, HwpError> {
        let result = self
            .pagination
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 {} 범위 초과", section_idx)))?;
        if result.pages.is_empty() {
            return Err(HwpError::RenderError(format!(
                "구역 {}에 편집할 페이지가 없습니다",
                section_idx
            )));
        }
        // 공개 렌더 API의 쪽 번호는 문서 전체 기준이다.
        Ok(self.global_page_base_for_section(section_idx))
    }

    fn header_footer_ref_for_edit_target(
        &self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
    ) -> Result<HeaderFooterRef, HwpError> {
        let apply = header_footer_apply_from_u8(apply_to);
        let (para_index, control_index) = self
            .find_header_footer_control(section_idx, is_header, apply)
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "머리말/꼬리말 편집 target을 찾을 수 없습니다: sec={}, is_header={}, apply_to={}",
                    section_idx, is_header, apply_to
                ))
            })?;
        Ok(HeaderFooterRef {
            para_index,
            control_index,
            source_section_index: section_idx,
            table_path: Vec::new(),
        })
    }

    /// 구역 첫 페이지에 요청한 HF 정의를 임시로 투영한 렌더 트리.
    ///
    /// 실제 page tree cache와 섞지 않고 마지막 편집 target 한 건만 재사용한다. 선택
    /// 드래그는 hit-test와 selection geometry를 프레임마다 연속 조회하므로, 캐시가
    /// 없으면 같은 대표 페이지를 매번 full build하게 된다 (#6452).
    pub fn build_header_footer_edit_preview_tree(
        &self,
        page_num: u32,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
    ) -> Result<PageRenderTree, HwpError> {
        self.shared_header_footer_edit_preview_tree(page_num, section_idx, is_header, apply_to)
            .map(|tree| tree.as_ref().clone())
    }

    pub(crate) fn shared_header_footer_edit_preview_tree(
        &self,
        page_num: u32,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
    ) -> Result<Arc<PageRenderTree>, HwpError> {
        // 바탕쪽은 그 바탕쪽을 고치는 쪽 어디에서나 그 쪽 용지로 그린다.
        if crate::document_core::master_page_slot(apply_to).is_none()
            && self.header_footer_preview_page_for_section(section_idx)? != page_num
        {
            return Err(HwpError::RenderError(format!(
                "쪽 {}은 구역 {}의 대표 HF 편집 페이지가 아닙니다",
                page_num, section_idx
            )));
        }
        let key = (page_num, section_idx, is_header, apply_to);
        if let Some((cached_key, tree)) = self.header_footer_preview_tree_cache.borrow().as_ref() {
            if *cached_key == key {
                return Ok(Arc::clone(tree));
            }
        }

        let tree = Arc::new(self.build_page_tree_with_header_footer_override(
            page_num,
            Some((section_idx, is_header, apply_to)),
            true,
        )?);
        *self.header_footer_preview_tree_cache.borrow_mut() = Some((key, Arc::clone(&tree)));
        Ok(tree)
    }

    /// 페이지 렌더 트리를 빌드한다.
    pub(crate) fn build_page_tree(&self, page_num: u32) -> Result<PageRenderTree, HwpError> {
        self.build_page_tree_with_header_footer_override(page_num, None, true)
    }

    fn build_page_tree_with_header_footer_override(
        &self,
        page_num: u32,
        header_footer_override: Option<(usize, bool, u8)>,
        show_editor_visuals: bool,
    ) -> Result<PageRenderTree, HwpError> {
        if let Some(error) = &self.body_page_field_error {
            return Err(HwpError::RenderError(error.clone()));
        }
        use crate::model::style::HeadType;
        use crate::renderer::layout::resolve_numbering_id;
        use crate::renderer::pagination::PageItem;

        // [#4126/#4128 회귀 가드] 콜드 캐럿 질의의 O(pages) 빌드 폭증 판별용 작업량 카운터.
        crate::diagnostics::perf_counters::record_page_tree_build();

        self.layout_engine
            .set_show_transparent_borders(self.show_transparent_borders);
        self.layout_engine.set_clip_enabled(self.clip_enabled);
        self.layout_engine
            .set_show_editor_visuals(show_editor_visuals);
        self.layout_engine
            .set_show_control_codes(show_editor_visuals && self.show_control_codes);
        // [#2403] 소스분기 파생 일원화 — paginate_pass 와 동일하게 layout_profile
        // 단일 소유 (Issue #1770 규칙 승계). set_layout_profile 의 결합 부수효과
        // (variant → flow spacing_before)는 다음 줄이 종전 순서대로 덮어쓴다.
        self.layout_engine
            .set_layout_profile(self.effective_layout_profile());
        self.layout_engine.set_hwp3_origin_flow_spacing_before(
            uses_hwp3_origin_flow_spacing_before(&self.document),
        );
        self.layout_engine.set_hwpx_page_preview(
            self.document
                .hwpx_aux_entry("Preview/PrvImage.png")
                .filter(|_| matches!(self.source_format, crate::parser::FileFormat::Hwpx)),
        );
        // 활성 필드 정보를 레이아웃 엔진에 전달 (안내문 숨김용)
        self.layout_engine
            .set_active_field(self.active_field.as_ref().map(|af| {
                (
                    af.section_idx,
                    af.para_idx,
                    af.control_idx,
                    af.cell_path.clone(),
                )
            }));
        let (base_page_content, paragraphs, composed) = self.find_page(page_num)?;
        let master_override = header_footer_override.and_then(|(section_idx, _, apply_to)| {
            crate::document_core::master_page_slot(apply_to).map(|slot| (section_idx, slot))
        });
        let overridden_page_content = if let Some((section_idx, slot)) = master_override {
            // 바탕쪽 편집 화면: 그 쪽 용지에 고칠 바탕쪽 하나만 그린다(아래에서 본문·머리말 등을 뺀다).
            self.master_page_ref(section_idx, slot)?;
            let mut page_content = base_page_content.clone();
            page_content.active_master_page = Some(MasterPageRef {
                section_index: section_idx,
                master_page_index: slot,
            });
            page_content.extra_master_pages.clear();
            if let Some(hide) = page_content.page_hide.as_mut() {
                hide.hide_master_page = false;
            }
            Some(page_content)
        } else if let Some((section_idx, is_header, apply_to)) = header_footer_override {
            let mut page_content = base_page_content.clone();
            let target =
                self.header_footer_ref_for_edit_target(section_idx, is_header, apply_to)?;
            if is_header {
                page_content.active_header = Some(target);
            } else {
                page_content.active_footer = Some(target);
            }
            Some(page_content)
        } else {
            None
        };
        let page_content = overridden_page_content
            .as_ref()
            .unwrap_or(base_page_content);
        // 구역의 각주 모양 정보
        let footnote_shape = if page_content.section_index < self.document.sections.len() {
            &self.document.sections[page_content.section_index]
                .section_def
                .footnote_shape
        } else {
            &crate::model::footnote::FootnoteShape::default()
        };
        // 활성 바탕쪽 조회
        let active_mp = page_content.active_master_page.as_ref().and_then(|mp_ref| {
            self.document
                .sections
                .get(mp_ref.section_index)
                .and_then(|s| s.section_def.master_pages.get(mp_ref.master_page_index))
        });
        // 확장 바탕쪽 조회
        let extra_mps: Vec<&crate::model::header_footer::MasterPage> = page_content
            .extra_master_pages
            .iter()
            .filter_map(|mp_ref| {
                self.document
                    .sections
                    .get(mp_ref.section_index)
                    .and_then(|s| s.section_def.master_pages.get(mp_ref.master_page_index))
            })
            .collect();
        let sec_measured = self
            .measured_tables
            .get(page_content.section_index)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        // 쪽 테두리/배경 조회
        let page_border_fill = self
            .document
            .sections
            .get(page_content.section_index)
            .map(|s| &s.section_def.page_border_fill);
        let outline_num_id = self
            .document
            .sections
            .get(page_content.section_index)
            .map(|s| s.section_def.outline_numbering_id)
            .unwrap_or(0);

        // 번호 상태 리셋 후, 이 페이지 이전의 번호 문단을 재계산하여 카운터 복원
        // (이전 구역 + 현재 구역의 이전 페이지 모두 포함하여 구역 간 번호 연속 지원)
        self.layout_engine.reset_numbering_state();
        let sec_idx = page_content.section_index;
        let _tabs = self.styles.section_tab_scope(
            self.document
                .sections
                .get(sec_idx)
                .map_or(0, |section| section.section_def.default_tab_spacing),
            self.dpi,
        );
        self.layout_engine
            .set_section_tab_key(self.styles.section_tab_key());
        self.layout_engine.set_section_column_spacing_hu(
            self.document
                .sections
                .get(sec_idx)
                .map_or(0, |section| i32::from(section.section_def.column_spacing)),
        );
        let sec_page_offset: usize = self
            .pagination
            .iter()
            .take(sec_idx)
            .map(|p| p.pages.len())
            .sum();
        let local_idx = (page_num as usize).saturating_sub(sec_page_offset);
        {
            let mut replayed_partial: std::collections::HashSet<(usize, usize)> =
                std::collections::HashSet::new();
            // 이전 구역들의 모든 페이지 replay
            for prev_sec in 0..sec_idx {
                if let Some(pr) = self.pagination.get(prev_sec) {
                    let prev_paras = &self.document.sections[prev_sec].paragraphs;
                    let prev_outline_id = self.document.sections[prev_sec]
                        .section_def
                        .outline_numbering_id;
                    for pg in &pr.pages {
                        self.replay_numbering_page(
                            pg,
                            prev_paras,
                            prev_outline_id,
                            &mut replayed_partial,
                            prev_sec,
                        );
                    }
                }
            }
            // 현재 구역의 이전 페이지들 replay
            if let Some(pr) = self.pagination.get(sec_idx) {
                for prev_local in 0..local_idx {
                    if let Some(prev_page) = pr.pages.get(prev_local) {
                        self.replay_numbering_page(
                            prev_page,
                            paragraphs,
                            outline_num_id,
                            &mut replayed_partial,
                            sec_idx,
                        );
                    }
                }
            }
        }

        // 머리말/꼬리말이 상속된 경우 원본 구역의 문단을 조회 (source_section_index 기반)
        let header_paragraphs: &[crate::model::paragraph::Paragraph] = page_content
            .active_header
            .as_ref()
            .and_then(|hf| self.document.sections.get(hf.source_section_index))
            .map(|s| s.paragraphs.as_slice())
            .unwrap_or(paragraphs);
        let footer_paragraphs: &[crate::model::paragraph::Paragraph] = page_content
            .active_footer
            .as_ref()
            .and_then(|hf| self.document.sections.get(hf.source_section_index))
            .map(|s| s.paragraphs.as_slice())
            .unwrap_or(paragraphs);

        // 머리말/꼬리말 감추기 세트를 레이아웃 엔진에 전달
        self.layout_engine
            .set_hidden_header_footer(&self.hidden_header_footer);

        // 총 쪽수·파일 이름을 레이아웃 엔진에 전달 (머리말/꼬리말 필드 치환용)
        self.layout_engine
            .set_known_total_pages(self.final_page_count_for_fields());
        self.layout_engine.set_file_name(&self.file_name);

        // [Task #2102] 쪽 배경 이미지 채우기는 구역 첫 쪽에만 적용한다.
        // 현재 페이지가 소속 구역의 첫 글로벌 페이지인지 판정하여 엔진에 전달.
        let is_section_first_page = self
            .pagination
            .get(page_content.section_index)
            .and_then(|pr| pr.pages.first())
            .map(|first| first.page_index == page_content.page_index)
            .unwrap_or(true);
        self.layout_engine
            .set_current_page_is_section_first(is_section_first_page);

        // [#5717] 구역정의 "첫 쪽에만 테두리/배경 표시" (flags bit 8/9,
        // HWPX visibility SHOW_FIRST) — 켜진 구역은 첫 쪽 밖에서 억제한다.
        let (first_page_border, first_page_fill) = self
            .document
            .sections
            .get(page_content.section_index)
            .map(|s| {
                (
                    s.section_def.first_page_border,
                    s.section_def.first_page_fill,
                )
            })
            .unwrap_or((false, false));
        self.layout_engine
            .set_page_border_fill_first_page_only(first_page_border, first_page_fill);

        let wrap_around_paras = self
            .pagination
            .get(sec_idx)
            .map(|pr| pr.wrap_around_paras.as_slice())
            .unwrap_or(&[]);

        // 빈 줄 감추기 문단 집합을 레이아웃 엔진에 전달
        if let Some(pr) = self.pagination.get(sec_idx) {
            self.layout_engine
                .set_hidden_empty_paras(&pr.hidden_empty_paras);
            // [Task #1755] pre-emit 된 host 문단 → fragment 쪽 host 렌더 억제.
            self.layout_engine
                .set_pre_emitted_host_paras(&pr.pre_emitted_host_paras);
            self.layout_engine
                .set_offset_spent_hosts(&pr.offset_spent_hosts);
            // [#2015] pre-emit host 높이 → layout vert_offset 이중계상 보정.
            self.layout_engine.set_pre_emitted_host_heights(
                &pr.pre_emitted_host_heights,
                &pr.pre_emitted_host_content_heights,
            );
            self.layout_engine
                .set_endnote_para_sources(paragraphs.len(), &pr.endnote_para_sources);
            // 섹션 미주 모양의 정규화 여백 전달 → HeightCursor min-gap 및 renderer overflow 판정.
            self.layout_engine.set_endnote_shape_margins_hu(
                pr.endnote_separator_above_hu,
                pr.endnote_between_notes_hu,
                pr.endnote_separator_below_hu,
            );
        }

        // [Task #836] 미주 paragraphs를 본문 paragraphs 뒤에 합쳐서 전달
        // endnote para_index = paragraphs.len() + idx → combined에서 접근 가능
        let en_paras = self
            .pagination
            .get(sec_idx)
            .map(|pr| pr.endnote_paragraphs.as_slice())
            .unwrap_or(&[]);
        let combined_paragraphs: Vec<Paragraph>;
        let combined_composed: Vec<crate::renderer::composer::ComposedParagraph>;
        let (render_paragraphs, render_composed): (
            &[Paragraph],
            &[crate::renderer::composer::ComposedParagraph],
        ) = if en_paras.is_empty() {
            (paragraphs, composed)
        } else {
            combined_paragraphs = paragraphs.iter().chain(en_paras.iter()).cloned().collect();
            let en_composed: Vec<_> = en_paras
                .iter()
                .map(|p| crate::renderer::composer::compose_paragraph_in_context(p, &self.styles))
                .collect();
            combined_composed = composed
                .iter()
                .cloned()
                .chain(en_composed.into_iter())
                .collect();
            (&combined_paragraphs, &combined_composed)
        };

        let mut tree = self.layout_engine.build_render_tree(
            page_content,
            render_paragraphs,
            header_paragraphs,
            footer_paragraphs,
            render_composed,
            &self.styles,
            footnote_shape,
            &self.document.bin_data_content,
            active_mp,
            sec_measured,
            page_border_fill,
            outline_num_id,
            wrap_around_paras,
        );
        // 확장 바탕쪽 추가 렌더링
        for ext_mp in &extra_mps {
            self.layout_engine.build_master_page_into(
                &mut tree,
                Some(*ext_mp),
                &page_content.layout,
                composed,
                &self.styles,
                &self.document.bin_data_content,
                page_content.section_index,
                page_content.page_number,
            );
        }
        if master_override.is_some() {
            use crate::renderer::render_tree::RenderNodeType;
            tree.root.children.retain(|node| {
                matches!(
                    node.node_type,
                    RenderNodeType::PageBackground(_) | RenderNodeType::MasterPage
                )
            });
        }
        // Task #1154: 동일 bin_data_id Pic 컨트롤이 수직으로 인접 겹쳐 그려질 때
        // 두 그림의 미세한 세로 스케일 차이로 인한 잔상(이중 라인) 제거.
        // build 직후 1회만 적용 — 모든 렌더러(SVG/Canvas/Skia/HTML/Layer) 공통.
        tree.clip_overlapping_same_bin_images();
        if show_editor_visuals && !self.show_pictures {
            crate::renderer::hidden_pictures::hide_pictures(&mut tree);
        }
        Ok(tree)
    }

    /// 한 페이지의 번호 문단을 replay하여 카운터를 전진시킨다.
    fn replay_numbering_page(
        &self,
        page: &crate::renderer::pagination::PageContent,
        paras: &[crate::model::paragraph::Paragraph],
        outline_num_id: u16,
        replayed: &mut std::collections::HashSet<(usize, usize)>,
        sec_idx: usize,
    ) {
        use crate::model::style::HeadType;
        use crate::renderer::pagination::PageItem;
        for col in &page.column_contents {
            for item in &col.items {
                let pi = match item {
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph { para_index, .. }
                    | PageItem::Table { para_index, .. } => {
                        if replayed.insert((sec_idx, *para_index)) {
                            Some(*para_index)
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(pi) = pi {
                    if let Some(para) = paras.get(pi) {
                        if let Some(ps) = self.styles.para_styles.get(para.para_shape_id as usize) {
                            if ps.head_type == HeadType::Outline || ps.head_type == HeadType::Number
                            {
                                let nid = crate::renderer::layout::resolve_numbering_id(
                                    ps.head_type,
                                    ps.numbering_id,
                                    outline_num_id,
                                );
                                if nid > 0 {
                                    self.layout_engine.advance_numbering(
                                        nid,
                                        ps.para_level,
                                        crate::renderer::layout::NumberingChain::of(
                                            ps.head_type,
                                            self.styles.numberings.get(usize::from(nid) - 1),
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn rebuild_section(&mut self, section_idx: usize) {
        self.rebuild_resolved_styles();
        self.flush_cell_format_vpos();
        self.recompose_section(section_idx);
        self.paginate();
    }

    /// 페이지에 렌더된 텍스트를 줄 단위로 추출한다.
    ///
    /// 렌더 트리 순서로 TextLine과 독립 TextRun/수식/각주 마커/양식 텍스트를 합친다.
    pub fn extract_page_text_native(&self, page_num: u32) -> Result<String, HwpError> {
        let tree = self.build_page_tree(page_num)?;
        Ok(Self::extract_render_tree_text(&tree.root))
    }

    fn extract_render_tree_text(root: &crate::renderer::render_tree::RenderNode) -> String {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        fn collect_line_text(node: &RenderNode, out: &mut String, has_token: &mut bool) {
            match &node.node_type {
                RenderNodeType::TextRun(tr) => {
                    // 사람이 읽을 문자열이므로 표시 텍스트를 쓴다 — 머리말 필드는
                    // 모델에 제어문자 1자라 그대로 내보내면 값이 사라진다 (Task #3216).
                    // [#3385] 렌더가 폰트 정합을 위해 원문으로 흘리는 PUA 는 텍스트
                    // 표면에서만 읽을 수 있는 문자로 바꾼다 (렌더 결정은 불변).
                    out.push_str(&crate::renderer::composer::body_text_surface(
                        tr.display_or_text(),
                    ));
                    *has_token = true;
                }
                RenderNodeType::FootnoteMarker(marker) => {
                    out.push_str(&marker.text);
                    *has_token = true;
                }
                RenderNodeType::FormObject(form) => {
                    if !form.text.is_empty() {
                        out.push_str(&form.text);
                        *has_token = true;
                    } else if !form.caption.is_empty() {
                        out.push_str(&form.caption);
                        *has_token = true;
                    }
                }
                // [#3413] 수식은 렌더에만 존재하고 평문에서 조용히 사라졌다. 수학·과학
                // 문서에서는 선택지 값과 발문 수식이 통째로 비어(exit 0, 경고 없음)
                // RAG·검색 파이프라인이 의미 없는 텍스트를 받는다. 원본 스크립트를
                // 그대로 방출한다 — HWP 수식 문법은 사람이 읽을 수 있는 형식이다.
                RenderNodeType::Equation(eq) => {
                    let script = eq.script.trim();
                    if !script.is_empty() {
                        out.push_str(script);
                        *has_token = true;
                    }
                }
                _ => {}
            }

            for child in &node.children {
                collect_line_text(child, out, has_token);
            }
        }

        struct Fragment<'a> {
            node: &'a RenderNode,
            owner: (Option<usize>, Option<usize>),
            run: Option<&'a TextRunNode>,
        }

        impl<'a> Fragment<'a> {
            fn from_node(node: &'a RenderNode) -> Option<Self> {
                let (owner, run) = match &node.node_type {
                    RenderNodeType::TextRun(run) => {
                        ((run.section_index, run.para_index), Some(run))
                    }
                    RenderNodeType::FootnoteMarker(marker) => {
                        ((Some(marker.section_index), Some(marker.para_index)), None)
                    }
                    RenderNodeType::FormObject(form) => {
                        ((Some(form.section_index), Some(form.para_index)), None)
                    }
                    RenderNodeType::Equation(eq) => ((eq.section_index, eq.para_index), None),
                    _ => return None,
                };
                Some(Self { node, owner, run })
            }

            fn same_line(&self, next: &Self) -> bool {
                if self.owner != next.owner {
                    return false;
                }
                if let (Some(a), Some(b)) = (self.run, next.run) {
                    // 같은 줄의 런은 조판에서 공유한 원점·기준선을 보존한다.
                    return a.cell_context == b.cell_context
                        && a.is_vertical == b.is_vertical
                        && if a.is_vertical {
                            self.node.bbox.x == next.node.bbox.x
                        } else {
                            self.node.bbox.y + a.baseline == next.node.bbox.y + b.baseline
                        };
                }
                // 기준선이 다른 위첨자 참조와 수식·양식은 같은 줄 상자 안에서 이어진다.
                let a = self.node.bbox;
                let b = next.node.bbox;
                if self.run.or(next.run).is_some_and(|run| run.is_vertical) {
                    a.x.max(b.x) < (a.x + a.width).min(b.x + b.width)
                } else {
                    a.y.max(b.y) < (a.y + a.height).min(b.y + b.height)
                }
            }
        }

        fn collect_page_lines(node: &RenderNode, lines: &mut Vec<String>) {
            if matches!(
                node.node_type,
                RenderNodeType::TextLine(_)
                    | RenderNodeType::TextRun(_)
                    | RenderNodeType::Equation(_)
                    | RenderNodeType::FootnoteMarker(_)
                    | RenderNodeType::FormObject(_)
            ) {
                let mut line = String::new();
                let mut has_token = false;

                collect_line_text(node, &mut line, &mut has_token);

                if has_token {
                    lines.push(line);
                }
                return;
            }

            let mut line = String::new();
            let mut has_token = false;
            let mut anchor: Option<Fragment<'_>> = None;
            let mut ended = false;
            for child in &node.children {
                if let Some(fragment) = Fragment::from_node(child) {
                    let new_line = ended
                        || anchor
                            .as_ref()
                            .is_some_and(|prev| !prev.same_line(&fragment));
                    if new_line {
                        if has_token {
                            lines.push(std::mem::take(&mut line));
                            has_token = false;
                        }
                        anchor = None;
                    }
                    collect_line_text(child, &mut line, &mut has_token);
                    ended = fragment
                        .run
                        .is_some_and(|run| run.is_para_end || run.is_line_break_end);
                    // 첫 본문 런의 기준선을 유지해 큰 인라인 개체가 다음 줄까지 묶지 않게 한다.
                    if anchor
                        .as_ref()
                        .is_none_or(|prev| prev.run.is_none() && fragment.run.is_some())
                    {
                        anchor = Some(fragment);
                    }
                } else {
                    let mut child_lines = Vec::new();
                    collect_page_lines(child, &mut child_lines);
                    // 배경·테두리 같은 비텍스트 노드는 같은 줄의 런을 가르지 않는다.
                    if !child_lines.is_empty() {
                        if has_token {
                            lines.push(std::mem::take(&mut line));
                            has_token = false;
                        }
                        anchor = None;
                        ended = false;
                        lines.extend(child_lines);
                    }
                }
            }
            if has_token {
                lines.push(line);
            }
        }

        let mut lines = Vec::new();
        collect_page_lines(root, &mut lines);
        lines.join("\n")
    }

    /// 페이지를 Markdown으로 추출한다.
    ///
    /// - 일반 텍스트는 줄 단위로 추출
    /// - 표 컨트롤은 Markdown table(`| ... |`)로 변환
    /// - 표/이미지는 내부 텍스트 중복 추출을 방지하기 위해 하위 순회를 생략
    /// - 이미지는 `[[RHWP_IMAGE:n]]` 토큰으로 출력되며,
    ///   반환 벡터에 같은 순서로 `(sec_idx, para_idx, control_idx, bin_data_id)`가 담긴다.
    ///   (sec/para/ctrl은 없을 수 있으며, 이 경우 bin_data_id로 추출한다)
    pub fn extract_page_markdown_with_images_native(
        &self,
        page_num: u32,
    ) -> Result<
        (
            String,
            Vec<(Option<usize>, Option<usize>, Option<usize>, u16)>,
        ),
        HwpError,
    > {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        #[derive(Debug)]
        enum MarkdownItem {
            Line(String),
            Table(String),
            Image {
                sec_idx: Option<usize>,
                para_idx: Option<usize>,
                control_idx: Option<usize>,
                bin_data_id: u16,
            },
        }

        fn collect_line_text(
            node: &RenderNode,
            out: &mut String,
            has_token: &mut bool,
            items: &mut Vec<MarkdownItem>,
        ) {
            match &node.node_type {
                RenderNodeType::Image(image_node) => {
                    // Preserve text/image order within a rendered line.
                    if *has_token {
                        items.push(MarkdownItem::Line(std::mem::take(out)));
                        *has_token = false;
                    }
                    items.push(MarkdownItem::Image {
                        sec_idx: image_node.section_index,
                        para_idx: image_node.para_index,
                        control_idx: image_node.control_index,
                        bin_data_id: image_node.bin_data_id,
                    });
                    return;
                }
                RenderNodeType::TextRun(tr) => {
                    // 사람이 읽을 문자열이므로 표시 텍스트를 쓴다 — 머리말 필드는
                    // 모델에 제어문자 1자라 그대로 내보내면 값이 사라진다 (Task #3216).
                    out.push_str(tr.display_or_text());
                    *has_token = true;
                }
                RenderNodeType::FootnoteMarker(marker) => {
                    out.push_str(&marker.text);
                    *has_token = true;
                }
                RenderNodeType::FormObject(form) => {
                    if !form.text.is_empty() {
                        out.push_str(&form.text);
                        *has_token = true;
                    } else if !form.caption.is_empty() {
                        out.push_str(&form.caption);
                        *has_token = true;
                    }
                }
                // [#3413] 수식은 렌더에만 존재하고 평문에서 조용히 사라졌다. 수학·과학
                // 문서에서는 선택지 값과 발문 수식이 통째로 비어(exit 0, 경고 없음)
                // RAG·검색 파이프라인이 의미 없는 텍스트를 받는다. 원본 스크립트를
                // 그대로 방출한다 — HWP 수식 문법은 사람이 읽을 수 있는 형식이다.
                RenderNodeType::Equation(eq) => {
                    let script = eq.script.trim();
                    if !script.is_empty() {
                        out.push_str(script);
                        *has_token = true;
                    }
                }
                _ => {}
            }

            for child in &node.children {
                collect_line_text(child, out, has_token, items);
            }
        }

        fn markdown_escape_cell(s: &str) -> String {
            s.replace('|', "\\|")
                .replace('\r', "")
                .replace('\n', " ")
                .trim()
                .to_string()
        }

        fn table_cell_text(
            cell: &crate::model::table::Cell,
            table_id: &str,
            nested_tables: &mut Vec<String>,
        ) -> String {
            let mut parts: Vec<String> = Vec::new();
            for para in &cell.paragraphs {
                if para
                    .controls
                    .iter()
                    .any(|ctrl| matches!(ctrl, Control::Table(_)))
                {
                    let chars: Vec<char> = para.text.chars().collect();
                    let positions = para.control_text_positions();
                    let mut cursor = 0;
                    let mut content = String::new();
                    for (index, control) in para.controls.iter().enumerate() {
                        let insertion = match control {
                            Control::Table(table) => {
                                let child_id = format!("{}-{}", table_id, nested_tables.len() + 1);
                                let markdown = table_to_markdown(table, &child_id);
                                nested_tables.push(format!(
                                    "**하위 표 {} — 표 {}의 {}행 {}열**\n\n{}",
                                    child_id,
                                    table_id,
                                    usize::from(cell.row) + 1,
                                    usize::from(cell.col) + 1,
                                    markdown,
                                ));
                                format!("[하위 표 {} 참조]", child_id)
                            }
                            Control::Equation(equation) => markdown_escape_cell(&equation.script),
                            _ => continue,
                        };
                        let position = positions
                            .get(index)
                            .copied()
                            .unwrap_or(chars.len())
                            .min(chars.len())
                            .max(cursor);
                        let text: String = chars[cursor..position].iter().collect();
                        content.push_str(&markdown_escape_cell(&text));
                        if !content.is_empty() {
                            content.push(' ');
                        }
                        content.push_str(&insertion);
                        content.push(' ');
                        cursor = position;
                    }
                    let text: String = chars[cursor..].iter().collect();
                    content.push_str(&markdown_escape_cell(&text));
                    if !content.trim().is_empty() {
                        parts.push(content.trim().to_string());
                    }
                } else {
                    let text_with_equations = paragraph_text_with_equations(para);
                    let txt = text_with_equations.trim();
                    if !txt.is_empty() {
                        parts.push(markdown_escape_cell(txt));
                    }
                }
            }
            parts.join(" <br> ")
        }

        fn table_to_markdown(table: &crate::model::table::Table, table_id: &str) -> String {
            let rows = table.row_count as usize;
            let cols = table.col_count as usize;
            if rows == 0 || cols == 0 {
                return String::new();
            }

            let mut grid = vec![vec![String::new(); cols]; rows];
            let mut nested_tables = Vec::new();

            for cell in &table.cells {
                let r = cell.row as usize;
                let c = cell.col as usize;
                if r >= rows || c >= cols {
                    continue;
                }
                grid[r][c] = table_cell_text(cell, table_id, &mut nested_tables);
            }

            let make_row = |cells: &[String]| -> String { format!("| {} |", cells.join(" | ")) };

            let header = make_row(&grid[0]);
            let separator = format!(
                "| {} |",
                std::iter::repeat("---")
                    .take(cols)
                    .collect::<Vec<_>>()
                    .join(" | ")
            );

            let mut lines = vec![header, separator];
            for row in grid.iter().skip(1) {
                lines.push(make_row(row));
            }
            let mut markdown = lines.join("\n");
            for nested in nested_tables {
                markdown.push_str("\n\n");
                markdown.push_str(&nested);
            }
            markdown
        }

        fn lookup_table<'a>(
            doc: &'a crate::model::document::Document,
            sec_idx: usize,
            para_idx: usize,
            ctrl_idx: usize,
        ) -> Option<&'a crate::model::table::Table> {
            let para = doc.sections.get(sec_idx)?.paragraphs.get(para_idx)?;
            match para.controls.get(ctrl_idx)? {
                crate::model::control::Control::Table(table) => Some(table.as_ref()),
                _ => None,
            }
        }

        fn collect_markdown_items(
            node: &RenderNode,
            doc: &crate::model::document::Document,
            items: &mut Vec<MarkdownItem>,
        ) {
            fn collect_images_only(node: &RenderNode, items: &mut Vec<MarkdownItem>) {
                if let RenderNodeType::Image(image_node) = &node.node_type {
                    items.push(MarkdownItem::Image {
                        sec_idx: image_node.section_index,
                        para_idx: image_node.para_index,
                        control_idx: image_node.control_index,
                        bin_data_id: image_node.bin_data_id,
                    });
                    return;
                }
                for child in &node.children {
                    collect_images_only(child, items);
                }
            }

            match &node.node_type {
                RenderNodeType::Table(table_node) => {
                    if let (Some(si), Some(pi), Some(ci)) = (
                        table_node.section_index,
                        table_node.para_index,
                        table_node.control_index,
                    ) {
                        if let Some(table) = lookup_table(doc, si, pi, ci) {
                            let table_id = (items
                                .iter()
                                .filter(|item| matches!(item, MarkdownItem::Table(_)))
                                .count()
                                + 1)
                            .to_string();
                            let md = table_to_markdown(table, &table_id);
                            if !md.is_empty() {
                                items.push(MarkdownItem::Table(md));
                            }
                            // 표 텍스트는 table_to_markdown으로 처리하고,
                            // 표 내부 Image 노드만 별도로 수집한다.
                            for child in &node.children {
                                collect_images_only(child, items);
                            }
                            return;
                        }
                    }
                }
                RenderNodeType::Image(image_node) => {
                    items.push(MarkdownItem::Image {
                        sec_idx: image_node.section_index,
                        para_idx: image_node.para_index,
                        control_idx: image_node.control_index,
                        bin_data_id: image_node.bin_data_id,
                    });
                    return;
                }
                RenderNodeType::TextLine(_) => {
                    let mut line = String::new();
                    let mut has_token = false;
                    for child in &node.children {
                        collect_line_text(child, &mut line, &mut has_token, items);
                    }
                    if has_token {
                        items.push(MarkdownItem::Line(line));
                    }
                    return;
                }
                _ => {}
            }

            for child in &node.children {
                collect_markdown_items(child, doc, items);
            }
        }

        let tree = self.build_page_tree(page_num)?;
        let mut items: Vec<MarkdownItem> = Vec::new();
        collect_markdown_items(&tree.root, &self.document, &mut items);

        let mut out = String::new();
        let mut images: Vec<(Option<usize>, Option<usize>, Option<usize>, u16)> = Vec::new();
        for item in items {
            match item {
                MarkdownItem::Line(line) => {
                    out.push_str(&line);
                    out.push('\n');
                }
                MarkdownItem::Table(table_md) => {
                    if !out.is_empty() && !out.ends_with("\n\n") {
                        out.push('\n');
                    }
                    out.push_str(&table_md);
                    out.push_str("\n\n");
                }
                MarkdownItem::Image {
                    sec_idx,
                    para_idx,
                    control_idx,
                    bin_data_id,
                } => {
                    if !out.is_empty() && !out.ends_with("\n\n") {
                        out.push('\n');
                    }
                    let image_idx = images.len() + 1;
                    out.push_str(&format!("[[RHWP_IMAGE:{}]]\n\n", image_idx));
                    images.push((sec_idx, para_idx, control_idx, bin_data_id));
                }
            }
        }

        Ok((out.trim_end().to_string(), images))
    }

    /// 페이지를 Markdown으로 추출한다 (이미지 토큰 포함).
    pub fn extract_page_markdown_native(&self, page_num: u32) -> Result<String, HwpError> {
        self.extract_page_markdown_with_images_native(page_num)
            .map(|(md, _)| md)
    }

    // =====================================================================
    // 클립보드 API (내부)
    // =====================================================================
}

/// [#3697] dump-pages 텍스트/JSON 두 출력이 공유하는 구역 전처리 결과.
struct PageDumpSectionCtx<'a> {
    /// 본문(+미주 #1082) 문단. 미주가 없으면 원본 슬라이스 차용.
    paragraphs: std::borrow::Cow<'a, [Paragraph]>,
    /// 본문 문단 수 — 이 인덱스 이상은 미주 문단.
    body_len: usize,
    /// 표시 페이지(global+1) → (para_index, 어울림 여부, 앵커 표 para_index) — #1700 계열.
    extra_by_page: std::collections::HashMap<u32, Vec<(usize, bool, usize)>>,
}

/// [#3697] dump-pages JSON 의 문단 미리보기 — 텍스트 덤프와 같은 제어문자 제거 + 40자.
/// 기계 소비자용이므로 텍스트 덤프의 "(빈)" 대체 표기는 쓰지 않는다 (빈 문단 = "").
///
/// [세션 노드 경로 확장] `mcp_serve::session_doc_tree` 의 문단 노드 미리보기도 이 함수를
/// 그대로 쓴다 — 같은 문서에서 미리보기 규칙(제어문자 제거·40자 절단)이 갈리면 안 된다.
pub fn para_text_preview(para: Option<&Paragraph>) -> String {
    para.map(|p| {
        p.text
            .chars()
            .filter(|c| *c > '\u{001F}')
            .take(40)
            .collect()
    })
    .unwrap_or_default()
}

/// [#3697] dump-pages JSON 의 표 컨트롤 요약.
/// `with_geometry` 는 전체 표 항목에서만 true (텍스트 덤프와 같은 정보 범위).
fn table_summary_json(
    paragraphs: &[Paragraph],
    para_index: usize,
    control_index: usize,
    dpi: f64,
    with_geometry: bool,
) -> serde_json::Value {
    use crate::model::control::Control;
    use crate::renderer::hwpunit_to_px;

    paragraphs
        .get(para_index)
        .and_then(|p| p.controls.get(control_index))
        .and_then(|c| {
            if let Control::Table(t) = c {
                let mut v = serde_json::json!({
                    "rowCount": t.row_count,
                    "colCount": t.col_count,
                });
                if with_geometry {
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert(
                            "widthPx".into(),
                            serde_json::json!(hwpunit_to_px(t.common.width as i32, dpi)),
                        );
                        obj.insert(
                            "heightPx".into(),
                            serde_json::json!(hwpunit_to_px(t.common.height as i32, dpi)),
                        );
                        obj.insert(
                            "textWrap".into(),
                            serde_json::json!(format!("{:?}", t.common.text_wrap)),
                        );
                        obj.insert(
                            "treatAsChar".into(),
                            serde_json::json!(t.common.treat_as_char),
                        );
                    }
                }
                Some(v)
            } else {
                None
            }
        })
        .unwrap_or(serde_json::Value::Null)
}

/// 단이 HWP 원본 layout 에서 사용했을 높이를 LINE_SEG vpos 기준으로 추정 (px).
///
/// 알고리즘:
/// 1. 단의 항목들을 순회하며 첫 vpos-reset (line>0, vertical_pos==0) 발견 지점을 찾는다.
/// 2. reset 발견: reset 직전 줄의 vpos + line_height (HWP 가 단을 끊은 위치)
/// 3. reset 미발견: 단의 마지막 처리 줄 (FullParagraph: 마지막, PartialParagraph: end_line-1)
/// 4. Table/Shape 만 있는 항목은 추정 불가 (None)
/// 5. 단이 rhwp 임시 줄(bit 31, `TAG_IMPLEMENTATION_PROPERTY`)을 읽으면 한컴 근거가 아니므로 None
fn compute_hwp_used_height(
    cc: &crate::renderer::pagination::ColumnContent,
    paragraphs: &[Paragraph],
    dpi: f64,
) -> Option<f64> {
    use crate::renderer::hwpunit_to_px;
    use crate::renderer::pagination::PageItem;

    // [Task #9142] rhwp 가 계산해 넣은 임시 줄(bit 31)은 한컴이 저장한 값이 아니다. 그런 줄을 근거로
    // 추정하면 조판이 맞아도 가짜 diff 가 나오므로, 이 단은 추정 불가로 둔다.
    // #8939 이후 IR 의 bit 31 은 rhwp 합성 표지만 뜻한다(한/글 저장 비트는 파서가 지움).
    if column_reads_synthetic_lines(cc, paragraphs) {
        return None;
    }

    // [Task #1612] vpos 는 다페이지에서 누적값(예: page2 vpos≈66568~127587 HU)이므로, per-page
    // `used_height` 와 비교하려면 이 페이지 시작 오프셋을 빼야 한다. 차감하지 않으면 페이지마다
    // diff 가 ~수백px 누적 증가해 "대형 표 과소측정" 으로 오판된다(#1612). 페이지 첫 문단 항목의
    // top vpos 를 기준선으로 삼는다(문단 항목이 없으면 0).
    let base_top: i32 =
        cc.items
            .iter()
            .find_map(|item| {
                let (para_index, line) = match item {
                    PageItem::FullParagraph { para_index } => (*para_index, 0usize),
                    PageItem::PartialParagraph {
                        para_index,
                        start_line,
                        ..
                    } => (*para_index, *start_line),
                    PageItem::Table { para_index, .. }
                    | PageItem::PartialTable { para_index, .. } => (*para_index, 0usize),
                    _ => return None,
                };
                paragraphs
                    .get(para_index)?
                    .line_segs
                    .get(line)
                    .map(|s| s.vertical_pos)
            })
            .unwrap_or(0);

    // 1) 단 항목 내 첫 vpos-reset 검색
    for item in &cc.items {
        let (para_idx, range_start, range_end) = match item {
            PageItem::FullParagraph { para_index } => {
                let p = match paragraphs.get(*para_index) {
                    Some(p) => p,
                    None => continue,
                };
                (*para_index, 0usize, p.line_segs.len())
            }
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => {
                let p = match paragraphs.get(*para_index) {
                    Some(p) => p,
                    None => continue,
                };
                (*para_index, *start_line, (*end_line).min(p.line_segs.len()))
            }
            _ => continue,
        };
        let p = match paragraphs.get(para_idx) {
            Some(p) => p,
            None => continue,
        };
        // line>0 인 줄 중 vertical_pos==0 첫 줄 찾기
        for i in range_start.max(1)..range_end {
            if let Some(seg) = p.line_segs.get(i) {
                if seg.vertical_pos == 0 {
                    if let Some(prev) = p.line_segs.get(i.saturating_sub(1)) {
                        let bottom_hwpu = prev.vertical_pos + prev.line_height + prev.line_spacing;
                        return Some(hwpunit_to_px((bottom_hwpu - base_top).max(0), dpi));
                    }
                }
            }
        }
    }

    // 2) reset 미발견: 단 마지막 항목의 마지막 줄
    let last_item = cc.items.last()?;
    let (para_idx, line_idx) = match last_item {
        PageItem::FullParagraph { para_index } => {
            let p = paragraphs.get(*para_index)?;
            if p.line_segs.is_empty() {
                return None;
            }
            (*para_index, p.line_segs.len() - 1)
        }
        PageItem::PartialParagraph {
            para_index,
            end_line,
            ..
        } => {
            let p = paragraphs.get(*para_index)?;
            if p.line_segs.is_empty() {
                return None;
            }
            (
                *para_index,
                end_line.saturating_sub(1).min(p.line_segs.len() - 1),
            )
        }
        _ => return None,
    };
    let p = paragraphs.get(para_idx)?;
    let seg = p.line_segs.get(line_idx)?;
    let bottom_hwpu = seg.vertical_pos + seg.line_height + seg.line_spacing;
    Some(hwpunit_to_px((bottom_hwpu - base_top).max(0), dpi))
}

/// 단이 읽는 줄 가운데 rhwp 임시 줄(bit 31)이 하나라도 있는지.
fn column_reads_synthetic_lines(
    cc: &crate::renderer::pagination::ColumnContent,
    paragraphs: &[Paragraph],
) -> bool {
    use crate::model::paragraph::LineSeg;
    use crate::renderer::pagination::PageItem;

    cc.items.iter().any(|item| {
        let (para_index, lines) = match item {
            PageItem::FullParagraph { para_index } => (*para_index, 0..usize::MAX),
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => (*para_index, *start_line..*end_line),
            PageItem::Table { para_index, .. } | PageItem::PartialTable { para_index, .. } => {
                (*para_index, 0..1)
            }
            _ => return false,
        };
        paragraphs.get(para_index).is_some_and(|p| {
            p.line_segs.iter().enumerate().any(|(i, seg)| {
                lines.contains(&i) && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            })
        })
    })
}

/// [#3697] vpos 범위 분석 결과 — 텍스트(`format_vpos_range`)/JSON(`vpos_range_json`)
/// 두 표현이 같은 판정(리셋/되감기)을 공유하기 위한 중간 형태.
struct VposRange {
    first: i32,
    last: i32,
    /// 요청 범위가 한 줄이면 true (텍스트 표현이 단일값으로 축약).
    single: bool,
    resets: Vec<usize>,
    rewinds: Vec<usize>,
}

/// LINE_SEG vertical_pos 범위 분석.
///
/// `start_line..end_line` 가 None 이면 문단 전체 범위.
/// `vertical_pos == 0` 인 줄(문단 첫 줄 제외)을 vpos-reset 으로 마킹.
fn vpos_range(
    para: Option<&Paragraph>,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> Option<VposRange> {
    let p = para?;
    if p.line_segs.is_empty() {
        return None;
    }
    let total = p.line_segs.len();
    let s = start_line.unwrap_or(0).min(total.saturating_sub(1));
    let end_exclusive = end_line.unwrap_or(total).min(total);
    if s >= end_exclusive {
        return None;
    }
    let e = end_exclusive - 1;

    let mut resets: Vec<usize> = Vec::new();
    let mut rewinds: Vec<usize> = Vec::new();
    for i in s..=e {
        // 문단 첫 줄(line 0)의 vpos는 자연 시작점이므로 제외
        if i > 0 && p.line_segs[i].vertical_pos == 0 {
            resets.push(i);
        }
        if i > s && p.line_segs[i].vertical_pos < p.line_segs[i - 1].vertical_pos {
            rewinds.push(i);
        }
    }
    Some(VposRange {
        first: p.line_segs[s].vertical_pos,
        last: p.line_segs[e].vertical_pos,
        single: s == e,
        resets,
        rewinds,
    })
}

/// LINE_SEG vertical_pos 범위를 문자열로 포맷.
fn format_vpos_range(
    para: Option<&Paragraph>,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> String {
    let Some(r) = vpos_range(para, start_line, end_line) else {
        return String::new();
    };
    let mut s_out = if r.single {
        format!("vpos={}", r.first)
    } else {
        format!("vpos={}..{}", r.first, r.last)
    };
    for i in r.resets {
        s_out.push_str(&format!(" [vpos-reset@line{}]", i));
    }
    for i in r.rewinds {
        s_out.push_str(&format!(" [vpos-rewind@line{}]", i));
    }
    s_out
}

/// [#3697] `format_vpos_range` 와 같은 분석(`vpos_range`)의 JSON 표현.
fn vpos_range_json(
    para: Option<&Paragraph>,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> serde_json::Value {
    match vpos_range(para, start_line, end_line) {
        Some(r) => serde_json::json!({
            "first": r.first,
            "last": r.last,
            "resets": r.resets,
            "rewinds": r.rewinds,
        }),
        None => serde_json::Value::Null,
    }
}

/// [#3697] `format_line_seg_brief` 와 같은 요약(첫/마지막 줄)의 JSON 표현.
fn line_seg_brief_json(para: Option<&Paragraph>) -> serde_json::Value {
    fn seg_json(seg: &crate::model::paragraph::LineSeg) -> serde_json::Value {
        serde_json::json!({
            "textStart": seg.text_start,
            "lineHeight": seg.line_height,
            "textHeight": seg.text_height,
            "baselineDistance": seg.baseline_distance,
            "lineSpacing": seg.line_spacing,
            "columnStart": seg.column_start,
            "segmentWidth": seg.segment_width,
        })
    }
    let Some(p) = para else {
        return serde_json::Value::Null;
    };
    if p.line_segs.is_empty() {
        return serde_json::json!({ "count": 0 });
    }
    let first = &p.line_segs[0];
    let last = p.line_segs.last().unwrap_or(first);
    serde_json::json!({
        "count": p.line_segs.len(),
        "first": seg_json(first),
        "last": seg_json(last),
    })
}

/// dump-pages에서 line_seg 계약을 빠르게 대조하기 위한 한 줄 요약.
fn format_line_seg_brief(para: Option<&Paragraph>) -> String {
    let Some(p) = para else {
        return String::new();
    };
    if p.line_segs.is_empty() {
        return "ls=0".to_string();
    }
    let first = &p.line_segs[0];
    let last = p.line_segs.last().unwrap_or(first);
    if p.line_segs.len() == 1 {
        format!(
            "ls=1[ts={} lh={} th={} bl={} gap={} cs={} sw={}]",
            first.text_start,
            first.line_height,
            first.text_height,
            first.baseline_distance,
            first.line_spacing,
            first.column_start,
            first.segment_width
        )
    } else {
        format!(
            "ls={}[first ts={} lh={} th={} bl={} gap={} cs={} sw={}; last ts={} lh={} th={} bl={} gap={} cs={} sw={}]",
            p.line_segs.len(),
            first.text_start,
            first.line_height,
            first.text_height,
            first.baseline_distance,
            first.line_spacing,
            first.column_start,
            first.segment_width,
            last.text_start,
            last.line_height,
            last.text_height,
            last.baseline_distance,
            last.line_spacing,
            last.column_start,
            last.segment_width
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::bin_data::BinDataContent;
    use crate::renderer::render_tree::RenderNodeType;

    #[test]
    fn issue3137_focused_partial_repaint_rejects_unsafe_justify_and_extra_spacing() {
        assert!(focused_partial_repaint_alignment_is_safe(
            Alignment::Left,
            false,
            false
        ));
        assert!(focused_partial_repaint_alignment_is_safe(
            Alignment::Justify,
            true,
            false
        ));
        assert!(!focused_partial_repaint_alignment_is_safe(
            Alignment::Justify,
            false,
            false
        ));
        assert!(!focused_partial_repaint_alignment_is_safe(
            Alignment::Justify,
            true,
            true
        ));

        let plain = TextStyle::default();
        assert!(focused_partial_repaint_style_is_safe(&plain));

        for (label, style) in [
            (
                "word spacing",
                TextStyle {
                    extra_word_spacing: 1.0,
                    ..plain.clone()
                },
            ),
            (
                "character spacing",
                TextStyle {
                    extra_char_spacing: 1.0,
                    ..plain.clone()
                },
            ),
            (
                "dash advance",
                TextStyle {
                    extra_dash_advance: 1.0,
                    ..plain.clone()
                },
            ),
            (
                "negative letter spacing",
                TextStyle {
                    letter_spacing: -0.02,
                    ..plain.clone()
                },
            ),
        ] {
            assert!(
                !focused_partial_repaint_style_is_safe(&style),
                "{label} must use full repaint"
            );
        }
    }

    #[test]
    fn issue3137_focused_partial_repaint_rejects_extended_ink_styles() {
        let plain = TextStyle::default();
        let styled = [
            (
                "outline",
                TextStyle {
                    outline_type: 1,
                    ..plain.clone()
                },
            ),
            (
                "shadow",
                TextStyle {
                    shadow_type: 1,
                    shadow_offset_x: 8.0,
                    ..plain.clone()
                },
            ),
            (
                "emboss",
                TextStyle {
                    emboss: true,
                    ..plain.clone()
                },
            ),
            (
                "engrave",
                TextStyle {
                    engrave: true,
                    ..plain.clone()
                },
            ),
            (
                "emphasis",
                TextStyle {
                    emphasis_dot: 1,
                    ..plain.clone()
                },
            ),
            (
                "underline",
                TextStyle {
                    underline: crate::model::style::UnderlineType::Bottom,
                    ..plain.clone()
                },
            ),
            (
                "strike",
                TextStyle {
                    strikethrough: true,
                    ..plain.clone()
                },
            ),
            (
                "superscript",
                TextStyle {
                    superscript: true,
                    ..plain.clone()
                },
            ),
            (
                "subscript",
                TextStyle {
                    subscript: true,
                    ..plain.clone()
                },
            ),
        ];

        for (label, style) in styled {
            assert!(
                !focused_partial_repaint_style_is_safe(&style),
                "{label} must use full repaint"
            );
        }
    }

    #[test]
    fn markdown_table_paragraph_preserves_equation_script() {
        let mut paragraph = Paragraph {
            text: "앞뒤".to_string(),
            ..Default::default()
        };
        paragraph.controls.push(Control::Equation(Box::new(
            crate::model::control::Equation {
                script: "lim _{x rarrow 0}".to_string(),
                ..Default::default()
            },
        )));

        let text = paragraph_text_with_equations(&paragraph);
        assert!(text.contains("앞"));
        assert!(text.contains("lim _{x rarrow 0}"));
        assert!(text.contains("뒤"));
    }

    fn assert_send<T: Send>() {}

    #[test]
    fn issue_2308_document_core_remains_send() {
        assert_send::<DocumentCore>();
    }

    #[test]
    fn issue_2308_stable_compat_projection_reuses_arc_identity() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue2004_cell_image_stack.hwp");
        let bytes = std::fs::read(path).expect("read #2004 fixture");
        let mut document =
            crate::wasm_api::HwpDocument::from_bytes(&bytes).expect("parse #2004 fixture");
        let first = document
            .render_normalization
            .sections
            .iter()
            .flatten()
            .next()
            .map(|section| std::sync::Arc::clone(&section.paragraphs))
            .expect("#2004 compatibility projection");

        document.compute_render_normalized();

        let second = document
            .render_normalization
            .sections
            .iter()
            .flatten()
            .next()
            .map(|section| std::sync::Arc::clone(&section.paragraphs))
            .expect("stable #2004 compatibility projection");
        assert!(
            std::sync::Arc::ptr_eq(&first, &second),
            "same section revision must reuse the immutable compatibility projection"
        );
    }

    #[test]
    fn issue_2308_edit_paths_use_explicit_revision_keys() {
        use crate::model::control::Control;
        use crate::model::document::{Document, Section};
        use crate::model::image::Picture;
        use crate::model::paragraph::Paragraph;
        use crate::model::shape::{Caption, DrawingObjAttr, RectangleShape, ShapeObject, TextBox};
        use crate::model::table::{Cell, Table};
        use crate::renderer::render_normalization::RenderPathEntry;

        let caption = || Caption {
            paragraphs: vec![Paragraph::default()],
            ..Default::default()
        };
        let table = Table {
            cells: vec![Cell {
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            }],
            caption: Some(caption()),
            ..Default::default()
        };
        let shape = ShapeObject::Rectangle(RectangleShape {
            drawing: DrawingObjAttr {
                text_box: Some(TextBox {
                    paragraphs: vec![Paragraph::default()],
                    ..Default::default()
                }),
                // 글상자와 캡션을 함께 가진 도형: 셀 0은 글상자, 셀 65534는 캡션이다.
                caption: Some(caption()),
                ..Default::default()
            },
            ..Default::default()
        });
        let picture = Picture {
            caption: Some(caption()),
            ..Default::default()
        };
        let document = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![
                        Control::Table(Box::new(table)),
                        Control::Shape(Box::new(shape)),
                        Control::Picture(Box::new(picture)),
                    ],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut core = DocumentCore::new_empty();
        core.set_document(document);

        core.mark_render_normalization_path_dirty(0, 0, 0, 0, 0)
            .expect("table cell path");
        core.mark_render_normalization_path_dirty(
            0,
            0,
            0,
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            0,
        )
        .expect("table caption path");
        core.mark_render_normalization_path_dirty(0, 0, 1, 0, 0)
            .expect("shape textbox path");
        core.mark_render_normalization_path_dirty(0, 0, 2, 0, 0)
            .expect("picture caption path");
        core.mark_render_normalization_path_dirty(
            0,
            0,
            1,
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            0,
        )
        .expect("shape caption path");

        let entries = core
            .render_normalization
            .path_revisions
            .keys()
            .filter_map(|path| path.entries.first())
            .collect::<Vec<_>>();
        assert!(entries.iter().any(|entry| matches!(
            entry,
            RenderPathEntry::TableCell {
                control_index: 0,
                cell_index: 0,
                paragraph_index: 0
            }
        )));
        assert!(entries.iter().any(|entry| matches!(
            entry,
            RenderPathEntry::TableCaption {
                control_index: 0,
                paragraph_index: 0
            }
        )));
        assert!(entries.iter().any(|entry| matches!(
            entry,
            RenderPathEntry::ShapeTextBox {
                control_index: 1,
                textbox_index: 0,
                paragraph_index: 0
            }
        )));
        assert!(entries.iter().any(|entry| matches!(
            entry,
            RenderPathEntry::PictureCaption {
                control_index: 2,
                paragraph_index: 0
            }
        )));
        assert!(entries.iter().any(|entry| matches!(
            entry,
            RenderPathEntry::ShapeCaption {
                control_index: 1,
                paragraph_index: 0
            }
        )));
    }

    fn text_reflowed_table_provenance_lives_in_render_normalization() {
        use crate::model::control::Control;
        use crate::model::document::{Document, Section};
        use crate::model::paragraph::Paragraph;
        use crate::model::table::Table;

        let document = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::default())],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core.mark_table_text_reflowed_after_edit(0, 0, 0)
            .expect("table path");
        core.compute_render_normalized();

        let Control::Table(table) = &core.document.sections[0].paragraphs[0].controls[0] else {
            unreachable!()
        };
        assert!(core.render_normalization.overlay.table_text_reflowed(table));
        assert_eq!(core.render_normalization.text_reflowed_tables.len(), 1);
    }

    #[test]
    fn print_profile_suppresses_interactive_output_options_without_mutating_state() {
        text_reflowed_table_provenance_lives_in_render_normalization();

        let bytes = include_bytes!("../../../samples/render-p35-font-native-bitmap.hwpx");
        let mut core = DocumentCore::from_bytes(bytes).expect("fixture parses");
        core.show_paragraph_marks = true;
        core.show_control_codes = true;
        core.show_transparent_borders = true;
        core.debug_overlay = true;

        let screen = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
            .expect("screen layer tree");
        let print = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .expect("print layer tree");
        let info: serde_json::Value =
            serde_json::from_str(&core.get_page_info_native(0).expect("쪽 정보"))
                .expect("쪽 정보 JSON");
        assert_eq!(info["printSize"]["width"].as_f64(), Some(print.page_width));
        assert_eq!(
            info["printSize"]["height"].as_f64(),
            Some(print.page_height)
        );

        assert!(screen.output_options.show_paragraph_marks);
        assert!(screen.output_options.show_control_codes);
        assert!(screen.output_options.show_transparent_borders);
        assert!(screen.output_options.debug_overlay);
        assert!(!print.output_options.show_paragraph_marks);
        assert!(!print.output_options.show_control_codes);
        assert!(!print.output_options.show_transparent_borders);
        assert!(!print.output_options.debug_overlay);
        assert!(core.show_paragraph_marks);
        assert!(core.show_control_codes);
        assert!(core.show_transparent_borders);
        assert!(core.debug_overlay);

        print_solid_fill_prefix_is_reused_and_invalidated_after_edits();
    }

    fn print_solid_fill_prefix_is_reused_and_invalidated_after_edits() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        for paragraph in 0..3 {
            core.insert_page_break_native(0, paragraph, 0).unwrap();
        }
        for paragraph in 0..4 {
            core.insert_text_native(0, paragraph, 0, "X").unwrap();
        }
        assert_eq!(core.page_count(), 4);

        assert!(!core.print_solid_fill_before(3).unwrap());
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::NoFillBefore(3)
        );
        assert!(!core.print_solid_fill_before(1).unwrap());
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::NoFillBefore(3)
        );

        let shaded = r##"{"shadeColor":"#ffff00"}"##;
        let plain = r##"{"shadeColor":"#ffffff"}"##;
        core.apply_char_format_native(0, 2, 0, 1, shaded).unwrap();
        assert!(core.print_solid_fill_before(3).unwrap());
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::FirstFillOn(2)
        );
        assert!(!core.print_solid_fill_before(2).unwrap());

        // Invalidating only a later page keeps the known first fill.
        core.invalidate_page_tree_cache_page(3);
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::FirstFillOn(2)
        );
        core.apply_char_format_native(0, 0, 0, 1, shaded).unwrap();
        assert!(core.print_solid_fill_before(1).unwrap());
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::FirstFillOn(0)
        );

        core.apply_char_format_native(0, 0, 0, 1, plain).unwrap();
        assert!(!core.print_solid_fill_before(2).unwrap());
        assert!(core.print_solid_fill_before(3).unwrap());
        core.apply_char_format_native(0, 2, 0, 1, plain).unwrap();
        assert!(!core.print_solid_fill_before(3).unwrap());

        core.invalidate_page_tree_cache();
        assert_eq!(
            core.print_solid_fill_prefix.get(),
            PrintSolidFillPrefix::NoFillBefore(0)
        );
    }

    #[test]
    fn embedded_font_loading_enforces_per_page_cumulative_limit() {
        let contents = vec![
            BinDataContent {
                id: 1,
                data: vec![1; 4].into(),
                extension: "ttf".to_string(),
            },
            BinDataContent {
                id: 2,
                data: vec![2; 4].into(),
                extension: "ttf".to_string(),
            },
            BinDataContent {
                id: 3,
                data: vec![3; 2].into(),
                extension: "ttf".to_string(),
            },
        ];

        let loaded = EmbeddedFontCache::default().load_bounded(&contents, &[1, 2, 3, 1], 4, 6);

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded.get(&1).map(|data| data.len()), Some(4));
        assert!(!loaded.contains_key(&2));
        assert_eq!(loaded.get(&3).map(|data| data.len()), Some(2));
        assert_eq!(loaded.values().map(|data| data.len()).sum::<usize>(), 6);
    }

    #[test]
    fn embedded_font_loading_rejects_oversized_lazy_data_without_unbounded_load() {
        use crate::model::bin_data::{BinDataBytes, BinDataResolver};
        use std::sync::atomic::{AtomicUsize, Ordering};

        #[derive(Debug)]
        struct OversizedLazyFontResolver {
            bounded_limit: AtomicUsize,
        }

        impl BinDataResolver for OversizedLazyFontResolver {
            fn resolve(&self, key: &str) -> Vec<u8> {
                panic!("font loading must remain bounded: {key}")
            }

            fn resolve_limited(&self, _key: &str, max_bytes: usize) -> Option<Vec<u8>> {
                self.bounded_limit.store(max_bytes, Ordering::SeqCst);
                None
            }
        }

        let resolver = std::sync::Arc::new(OversizedLazyFontResolver {
            bounded_limit: AtomicUsize::new(0),
        });
        let contents = vec![BinDataContent {
            id: 1,
            data: BinDataBytes::Lazy {
                resolver: resolver.clone(),
                key: "compressed-oversized-font".to_string(),
            },
            extension: "ttf".to_string(),
        }];

        let loaded = EmbeddedFontCache::default().load_bounded(&contents, &[1, 1], 32, 24);

        assert!(loaded.is_empty());
        assert_eq!(resolver.bounded_limit.load(Ordering::SeqCst), 24);
    }

    /// [Task #1612] `compute_hwp_used_height` 는 per-page 높이를 내야 한다. vpos 는
    /// 다페이지에서 누적값이므로 페이지 시작 오프셋을 차감하지 않으면 page N>1 에서
    /// 누적값(수백~수천px)을 반환해 dump-pages diff 가 "대형 표 과소측정" 으로 오판된다.
    #[test]
    fn task1612_hwp_used_height_is_per_page_not_cumulative() {
        use crate::model::paragraph::{LineSeg, Paragraph};
        use crate::renderer::pagination::{ColumnContent, PageItem};

        let seg = |vpos: i32| LineSeg {
            vertical_pos: vpos,
            line_height: 1700,
            line_spacing: 0,
            ..Default::default()
        };
        // para 0 = page-1 콘텐츠(vpos 0..), para 1 = page-2 콘텐츠(vpos 누적값 66568..).
        let p0 = Paragraph {
            line_segs: vec![seg(0), seg(1700)],
            ..Default::default()
        };
        let p1 = Paragraph {
            line_segs: vec![seg(66568), seg(68268)],
            ..Default::default()
        };
        let paragraphs = vec![p0, p1];

        // "page 2" 단: para 1 만 포함.
        let cc = ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![PageItem::FullParagraph { para_index: 1 }],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: vec![],
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        };

        let h = compute_hwp_used_height(&cc, &paragraphs, 96.0).expect("값이 있어야 함");
        // per-page: (68268+1700) − 66568 = 3400 HU ≈ 45.3px. 누적이면 ≈ 933px.
        assert!(
            h < 100.0,
            "per-page 높이(누적 vpos 차감)여야 하는데 {h:.1}px (누적값 미차감 의심)"
        );
    }

    #[test]
    fn build_page_render_tree_exposes_public_page_tree() {
        let mut core = DocumentCore::new_empty();
        core.paginate();

        let tree = core
            .build_page_render_tree(0)
            .expect("empty document should expose page render tree");

        match tree.root.node_type {
            RenderNodeType::Page(page) => {
                assert_eq!(page.page_index, 0);
            }
            other => panic!("root should be Page node, got {:?}", other),
        }
    }

    #[test]
    fn normal_page_layer_export_selects_verified_embedded_bitmap_glyph_sidecar() {
        use crate::model::bin_data::{BinDataBytes, BinDataResolver};
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::page::PageDef;
        use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
        use crate::model::style::{CharShape, Font};
        use crate::renderer::canvaskit_policy::{
            analyze_canvaskit_replay_plan, CanvasKitReplayMode,
        };

        #[derive(Debug)]
        struct UnexpectedFontResolver;

        impl BinDataResolver for UnexpectedFontResolver {
            fn resolve(&self, key: &str) -> Vec<u8> {
                panic!("unused embedded font must remain lazy: {key}")
            }
        }

        let mut document = Document::default();
        document.doc_info.font_faces = vec![Vec::new(); 7];
        document.doc_info.font_faces[0].push(Font {
            name: "RHWP Bitmap SVG Glyph Smoke".to_string(),
            alt_type: 1,
            is_embedded: true,
            bin_item_id_ref: "font-smoke".to_string(),
            resolved_bin_data_id: Some(1),
            ..Default::default()
        });
        document.doc_info.font_faces[0].push(Font {
            name: "Unused embedded font".to_string(),
            alt_type: 1,
            is_embedded: true,
            bin_item_id_ref: "font-unused".to_string(),
            resolved_bin_data_id: Some(2),
            ..Default::default()
        });
        document.doc_info.char_shapes.push(CharShape {
            font_ids: [0; 7],
            ratios: [100; 7],
            relative_sizes: [100; 7],
            base_size: 1200,
            text_color: 0x0000_0000,
            shade_color: 0x00FF_FFFF,
            ..Default::default()
        });
        document.bin_data_content.push(BinDataContent {
            id: 1,
            data: include_bytes!("../../../tests/fixtures/fonts/RHWPBitmapSvgGlyphSmoke.ttf")
                .to_vec()
                .into(),
            extension: "ttf".to_string(),
        });
        document.bin_data_content.push(BinDataContent {
            id: 2,
            data: BinDataBytes::Lazy {
                resolver: std::sync::Arc::new(UnexpectedFontResolver),
                key: "font-unused".to_string(),
            },
            extension: "ttf".to_string(),
        });
        document.sections.push(Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59_528,
                    height: 84_188,
                    margin_left: 8_504,
                    margin_right: 8_504,
                    margin_top: 5_668,
                    margin_bottom: 4_252,
                    ..Default::default()
                },
                ..Default::default()
            },
            paragraphs: vec![Paragraph {
                char_count: 2,
                text: "\u{E100}".to_string(),
                char_offsets: vec![0],
                char_shapes: vec![CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 0,
                }],
                line_segs: vec![LineSeg {
                    text_start: 0,
                    line_height: 1_500,
                    text_height: 1_200,
                    baseline_distance: 1_200,
                    segment_width: 40_000,
                    ..Default::default()
                }],
                has_para_text: true,
                ..Default::default()
            }],
            trailing_lists: None,
            raw_stream: None,
            raw_provenance: None,
        });

        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        let tree = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
            .expect("normal page layer export succeeds");
        let json = tree.to_json();
        assert!(json.contains("\"type\":\"textRun\""));
        assert!(json.contains("\"payloadKind\":\"bitmapGlyph\""));
        assert!(json.contains("\"imageKeys\":[\"img:blake3:"));

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.text_variants.len(), 1);
        assert_eq!(
            plan.text_variants[0].selected_variant_kind,
            Some("glyphOutline")
        );
        assert!(!plan.text_variants[0].fallback_required);
    }

    #[test]
    fn hwpx_font_native_fixture_reaches_public_layer_export() {
        use crate::renderer::canvaskit_policy::{
            analyze_canvaskit_replay_plan, CanvasKitReplayMode,
        };

        let bytes = include_bytes!("../../../samples/render-p35-font-native-bitmap.hwpx");
        let mut core = DocumentCore::from_bytes(bytes).expect("font-native HWPX fixture parses");
        core.paginate();

        let tree = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
            .expect("public layer export succeeds");
        let json = tree.to_json();
        assert!(json.contains("\"payloadKind\":\"bitmapGlyph\""));
        assert!(json.contains("\"imageKeys\":[\"img:blake3:"));

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.text_variants.len(), 1);
        assert_eq!(
            plan.text_variants[0].selected_variant_kind,
            Some("glyphOutline")
        );
        assert!(!plan.text_variants[0].fallback_required);
    }

    /// [Task #1280 v2] 레이아웃 쿼리가 컨트롤별 plane/zOrder/stableIndex 를 노출하고,
    /// 렌더 정렬키(`paper_node_sort_key`)와 동일하게 한컴 권위 샘플
    /// (글상자=InFrontOfText plane 3, 이미지=Square plane 2)을 산출하는지 검증.
    /// 이미지가 글상자 뒤(plane 2 < 3)로 가는 한컴 정합의 근거.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn task1280_v2_control_layout_exposes_plane_z_order_stable_index() {
        // "type":"<name>" 다음 처음 나오는 "<key>": 정수값 추출(plane 은 컨트롤 객체 끝에 부착).
        fn field_after_type(json: &str, type_name: &str, key: &str) -> Option<i64> {
            let tstart = json.find(&format!("\"type\":\"{}\"", type_name))?;
            let needle = format!("\"{}\":", key);
            let kstart = json[tstart..].find(&needle)? + tstart + needle.len();
            let kend = json[kstart..].find(|c| c == ',' || c == '}')? + kstart;
            json[kstart..kend].trim().parse().ok()
        }

        let data = std::fs::read("samples/textbox-under-image.hwp")
            .expect("read samples/textbox-under-image.hwp");
        let mut core = DocumentCore::from_bytes(&data).expect("load textbox-under-image.hwp");
        core.paginate();
        let json = core
            .get_page_control_layout_native(0)
            .expect("control layout for page 0");

        // #5551: a partial control address must not discard its known section.
        // Exercise the production query with an incomplete cached render node;
        // this is a serialization boundary input, not a Hancom fixture claim.
        fn remove_image_control_index(
            node: &mut crate::renderer::render_tree::RenderNode,
        ) -> Option<usize> {
            if let crate::renderer::render_tree::RenderNodeType::Image(image) = &mut node.node_type
            {
                if let Some(section) = image.section_index {
                    image.control_index = None;
                    return Some(section);
                }
            }
            node.children
                .iter_mut()
                .find_map(remove_image_control_index)
        }
        let mut partial_tree = core.shared_page_tree_cached(0).unwrap().as_ref().clone();
        let expected_section = remove_image_control_index(&mut partial_tree.root)
            .expect("fixture has an image with source section");
        let bytes = crate::paint::input_cost::page_bytes(&partial_tree);
        core.page_tree_cache
            .borrow_mut()
            .insert(0, Arc::new(partial_tree), bytes);
        let partial: serde_json::Value =
            serde_json::from_str(&core.get_page_control_layout_native(0).unwrap()).unwrap();
        assert!(
            partial["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|control| {
                    control["type"] == "image"
                        && control["secIdx"] == expected_section
                        && control.get("controlIdx").is_none()
                }),
            "known section disappeared with a missing control index: {partial}"
        );

        // 신규 필드가 노출됨
        assert!(json.contains("\"plane\":"), "plane 필드 누락: {json}");
        assert!(json.contains("\"zOrder\":"), "zOrder 필드 누락: {json}");
        assert!(
            json.contains("\"stableIndex\":"),
            "stableIndex 필드 누락: {json}"
        );

        // 권위 샘플: 글상자(shape)=InFrontOfText plane 3, 이미지=Square plane 2.
        let shape_plane = field_after_type(&json, "shape", "plane")
            .unwrap_or_else(|| panic!("shape plane 추출 실패: {json}"));
        let image_plane = field_after_type(&json, "image", "plane")
            .unwrap_or_else(|| panic!("image plane 추출 실패: {json}"));
        assert_eq!(shape_plane, 3, "글상자는 InFrontOfText(plane 3): {json}");
        assert_eq!(image_plane, 2, "이미지는 Square(plane 2): {json}");
        // 핵심 불변식: 이미지가 글상자 뒤(plane 작음) — 한컴 동일.
        assert!(
            image_plane < shape_plane,
            "이미지가 글상자 뒤여야 함(plane {image_plane} < {shape_plane}): {json}"
        );
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    #[test]
    fn render_page_png_native_uses_document_core_skia_layer_path() {
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::page::PageDef;
        use crate::model::paragraph::Paragraph;

        let mut document = Document::default();
        document.sections.push(Section {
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
            paragraphs: vec![Paragraph::default()],
            trailing_lists: None,
            raw_stream: None,
            raw_provenance: None,
        });

        let mut core = DocumentCore::new_empty();
        core.set_document(document);

        let png = core
            .render_page_png_native(0)
            .expect("empty document should render through native Skia");

        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let decoded = image::load_from_memory(&png).expect("decode native Skia PNG");
        assert!(decoded.width() > 0);
        assert!(decoded.height() > 0);
    }

    #[test]
    fn get_bin_data_returns_zero_based_content_slice() {
        let mut core = DocumentCore::new_empty();
        core.document.bin_data_content.push(BinDataContent {
            id: 1,
            data: vec![0x01, 0x02, 0x03].into(),
            extension: "png".to_string(),
        });
        core.document.bin_data_content.push(BinDataContent {
            id: 2,
            data: vec![0xAA, 0xBB].into(),
            extension: "jpg".to_string(),
        });

        assert_eq!(core.get_bin_data(0), Some(vec![0x01, 0x02, 0x03]));
        assert_eq!(core.get_bin_data(1), Some(vec![0xAA, 0xBB]));
        assert_eq!(core.get_bin_data(2), None);
    }

    #[test]
    fn master_page_selection_uses_final_carried_page_number_parity() {
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::header_footer::{HeaderFooterApply, MasterPage};
        use crate::model::page::PageDef;
        use crate::model::paragraph::Paragraph;

        fn a4_section(section_def: SectionDef) -> Section {
            Section {
                section_def,
                paragraphs: vec![Paragraph::default()],
                trailing_lists: None,
                raw_stream: None,
                raw_provenance: None,
            }
        }

        let page_def = PageDef {
            width: 59528,
            height: 84188,
            margin_left: 8504,
            margin_right: 8504,
            margin_top: 5668,
            margin_bottom: 4252,
            margin_header: 4252,
            margin_footer: 4252,
            ..Default::default()
        };

        let mut document = Document::default();
        document.sections.push(a4_section(SectionDef {
            page_def: page_def.clone(),
            ..Default::default()
        }));
        document.sections.push(a4_section(SectionDef {
            page_def,
            master_pages: vec![
                MasterPage {
                    apply_to: HeaderFooterApply::Odd,
                    ..Default::default()
                },
                MasterPage {
                    apply_to: HeaderFooterApply::Even,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }));

        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core.paginate();

        let page = core
            .pagination
            .get(1)
            .and_then(|result| result.pages.first())
            .expect("section 1 first page");
        assert_eq!(
            page.page_number, 2,
            "section 1 first page should carry section 0 page number"
        );
        let active = page
            .active_master_page
            .as_ref()
            .expect("section 1 page should have an active master page");
        assert_eq!(
            active.master_page_index, 1,
            "final page_number=2 must select the Even master page, not the section-local Odd page"
        );
    }

    #[test]
    fn missing_even_master_page_inherits_previous_even_master() {
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::header_footer::{HeaderFooterApply, MasterPage};
        use crate::model::page::PageDef;
        use crate::model::paragraph::Paragraph;

        fn a4_section(section_def: SectionDef) -> Section {
            Section {
                section_def,
                paragraphs: vec![Paragraph::default()],
                trailing_lists: None,
                raw_stream: None,
                raw_provenance: None,
            }
        }

        let page_def = PageDef {
            width: 59528,
            height: 84188,
            margin_left: 8504,
            margin_right: 8504,
            margin_top: 5668,
            margin_bottom: 4252,
            margin_header: 4252,
            margin_footer: 4252,
            ..Default::default()
        };

        let mut document = Document::default();
        document.sections.push(a4_section(SectionDef {
            page_def: page_def.clone(),
            master_pages: vec![MasterPage {
                apply_to: HeaderFooterApply::Even,
                ..Default::default()
            }],
            ..Default::default()
        }));
        document.sections.push(a4_section(SectionDef {
            page_def,
            master_pages: vec![MasterPage {
                apply_to: HeaderFooterApply::Odd,
                ..Default::default()
            }],
            ..Default::default()
        }));

        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core.paginate();

        let page = core
            .pagination
            .get(1)
            .and_then(|result| result.pages.first())
            .expect("section 1 first page");
        assert_eq!(page.page_number, 2);
        let active = page
            .active_master_page
            .as_ref()
            .expect("section 1 even page should inherit previous even master page");
        assert_eq!(active.section_index, 0);
        assert_eq!(active.master_page_index, 0);
    }

    #[test]
    /// 종전 기대(`single_base_master_page_applies_when_matching_parity_is_absent`)는 바탕쪽이 하나뿐이면
    /// 홀짝이 맞지 않는 쪽에도 그렸다. 한컴 12.30은 앞 구역에 바탕쪽이 없고 이 구역에 홀수 쪽 바탕쪽만
    /// 있는 문서를 인쇄하면 짝수 쪽(구역 첫 쪽 2쪽·4쪽)에 바탕쪽을 그리지 않고 홀수 쪽에만 그린다.
    /// 짝수 쪽 바탕쪽 하나만 둔 한 구역 문서도 홀수 쪽에는 그리지 않는다.
    fn single_parity_master_page_does_not_fill_the_other_parity() {
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::header_footer::{HeaderFooterApply, MasterPage};
        use crate::model::page::PageDef;
        use crate::model::paragraph::Paragraph;

        fn a4_section(section_def: SectionDef) -> Section {
            Section {
                section_def,
                paragraphs: vec![Paragraph::default()],
                trailing_lists: None,
                raw_stream: None,
                raw_provenance: None,
            }
        }

        let page_def = PageDef {
            width: 59528,
            height: 84188,
            margin_left: 8504,
            margin_right: 8504,
            margin_top: 5668,
            margin_bottom: 4252,
            margin_header: 4252,
            margin_footer: 4252,
            ..Default::default()
        };

        let mut document = Document::default();
        document.sections.push(a4_section(SectionDef {
            page_def: page_def.clone(),
            ..Default::default()
        }));
        let mut section = a4_section(SectionDef {
            page_def,
            master_pages: vec![MasterPage {
                apply_to: HeaderFooterApply::Odd,
                ..Default::default()
            }],
            ..Default::default()
        });
        section.paragraphs.push(Paragraph {
            column_type: crate::model::paragraph::ColumnBreakType::Page,
            ..Default::default()
        });
        document.sections.push(section);

        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core.paginate();

        let page = core
            .pagination
            .get(1)
            .and_then(|result| result.pages.first())
            .expect("section 1 first page");
        assert_eq!(page.page_number, 2);
        assert!(
            page.active_master_page.is_none(),
            "홀수 쪽 바탕쪽은 짝수 쪽에 그리지 않는다"
        );
        let odd = core
            .pagination
            .get(1)
            .and_then(|result| result.pages.get(1))
            .expect("section 1 second page");
        assert_eq!(odd.page_number, 3);
        assert_eq!(
            odd.active_master_page
                .as_ref()
                .map(|active| (active.section_index, active.master_page_index)),
            Some((1, 0))
        );
    }

    #[test]
    fn page_border_fill_api_updates_basis_spacing_and_border() {
        use crate::model::document::{Document, Section, SectionDef};
        use crate::model::paragraph::Paragraph;

        let mut core = DocumentCore::new_empty();
        let mut document = Document::default();
        document.sections.push(Section {
            section_def: SectionDef::default(),
            paragraphs: vec![Paragraph::default()],
            trailing_lists: None,
            raw_stream: None,
            raw_provenance: None,
        });
        core.set_document(document);
        core.paginate();

        let result = core
            .set_page_border_fill_native(
                0,
                r##"{"basis":"page","spacingLeft":567,"spacingRight":567,"spacingTop":567,"spacingBottom":567,
                "borderLeft":{"type":1,"width":1,"color":"#000000"},
                "borderRight":{"type":1,"width":1,"color":"#000000"},
                "borderTop":{"type":1,"width":1,"color":"#000000"},
                "borderBottom":{"type":1,"width":1,"color":"#000000"},
                "fillType":"solid","fillColor":"#ffffff","patternColor":"#000000","patternType":-1,
                "fillArea":"paper","applyPage":"all"}"##,
            )
            .expect("page border fill should update");
        assert!(result.contains("\"ok\":true"));

        let json = core
            .get_page_border_fill_native(0)
            .expect("page border fill should be queryable");
        assert!(json.contains("\"basis\":\"page\""));
        assert!(json.contains("\"spacingTop\":567"));
        assert!(json.contains("\"borderFillId\":"));
        assert!(json.contains("\"borderTop\":{\"type\":1"));

        let info = core
            .get_page_info_native(0)
            .expect("page info should reflect updated page border");
        assert!(info.contains("\"pageBorderTop\":"));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn page_border_fill_reference_sources_keep_paper_and_page_basis() {
        use crate::model::page::PageBorderBasis;

        fn json_number(json: &str, key: &str) -> f64 {
            let needle = format!("\"{}\":", key);
            let start = json
                .find(&needle)
                .unwrap_or_else(|| panic!("{key} missing in {json}"))
                + needle.len();
            let end = json[start..]
                .find(|c| c == ',' || c == '}')
                .map(|idx| start + idx)
                .unwrap_or(json.len());
            json[start..end].trim().parse().unwrap()
        }

        fn assert_basis(path: &str, expected: &str, expected_render_basis: PageBorderBasis) -> f64 {
            let data = std::fs::read(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
            let core =
                DocumentCore::from_bytes(&data).unwrap_or_else(|e| panic!("load {path}: {e}"));
            let json = core
                .get_page_border_fill_native(0)
                .unwrap_or_else(|e| panic!("query {path}: {e}"));
            assert!(
                json.contains(&format!("\"basis\":\"{}\"", expected)),
                "{path} expected basis={expected}, got {json}"
            );
            assert_eq!(
                core.document.sections[0].section_def.page_border_fill.basis,
                expected_render_basis
            );
            let info = core
                .get_page_info_native(0)
                .unwrap_or_else(|e| panic!("page info {path}: {e}"));
            json_number(&info, "pageBorderTop")
        }

        let paper_hwp_top =
            assert_basis("samples/종이기준.hwp", "paper", PageBorderBasis::PaperBased);
        assert_basis(
            "samples/종이기준.hwpx",
            "paper",
            PageBorderBasis::PaperBased,
        );
        let page_hwp_top = assert_basis("samples/쪽기준.hwp", "page", PageBorderBasis::BodyBased);
        assert_basis("samples/쪽기준.hwpx", "page", PageBorderBasis::BodyBased);
        assert!(
            page_hwp_top > paper_hwp_top,
            "쪽 기준 border top should be inside paper 기준: paper={paper_hwp_top}, page={page_hwp_top}"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn inject_png_phys_inserts_after_ihdr() {
        // 최소 PNG: 8-byte signature + IHDR chunk (13 bytes data)
        let mut png = Vec::new();
        png.extend_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]); // signature
                                                                                  // IHDR: length=13
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&[0u8; 13]); // dummy IHDR data
        let ihdr_crc = super::png_crc32(&{
            let mut v = Vec::new();
            v.extend_from_slice(b"IHDR");
            v.extend_from_slice(&[0u8; 13]);
            v
        });
        png.extend_from_slice(&ihdr_crc.to_be_bytes());
        let ihdr_end = png.len(); // 8 + 4 + 4 + 13 + 4 = 33
                                  // IDAT dummy
        png.extend_from_slice(&4u32.to_be_bytes());
        png.extend_from_slice(b"IDAT");
        png.extend_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
        let idat_crc = super::png_crc32(&{
            let mut v = Vec::new();
            v.extend_from_slice(b"IDAT");
            v.extend_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
            v
        });
        png.extend_from_slice(&idat_crc.to_be_bytes());

        let result = super::inject_png_phys(png.clone(), 300.0);

        // pHYs chunk 삽입 확인: IHDR 직후에 pHYs 가 위치
        assert_eq!(&result[ihdr_end + 4..ihdr_end + 8], b"pHYs");
        // pHYs data length = 9
        let phys_len = u32::from_be_bytes([
            result[ihdr_end],
            result[ihdr_end + 1],
            result[ihdr_end + 2],
            result[ihdr_end + 3],
        ]);
        assert_eq!(phys_len, 9);
        // 300 DPI → 11811 ppm (300 / 0.0254 = 11811.02...)
        let ppm = u32::from_be_bytes([
            result[ihdr_end + 8],
            result[ihdr_end + 9],
            result[ihdr_end + 10],
            result[ihdr_end + 11],
        ]);
        assert_eq!(ppm, 11811);
        // unit = 1 (meter)
        assert_eq!(result[ihdr_end + 16], 1);
        // IDAT 는 pHYs 뒤에 보존
        let phys_chunk_size = 4 + 4 + 9 + 4; // 21
        let idat_pos = ihdr_end + phys_chunk_size;
        assert_eq!(&result[idat_pos + 4..idat_pos + 8], b"IDAT");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn png_crc32_known_value() {
        let crc = super::png_crc32(b"IHDR");
        assert_eq!(crc, 0xA8A1_AE0A);
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    #[test]
    fn vlm_target_from_str_all_variants() {
        use super::VlmTarget;
        assert_eq!(VlmTarget::from_str("claude"), Some(VlmTarget::Claude));
        assert_eq!(VlmTarget::from_str("gpt4v-low"), Some(VlmTarget::Gpt4vLow));
        assert_eq!(VlmTarget::from_str("gpt4v_low"), Some(VlmTarget::Gpt4vLow));
        assert_eq!(
            VlmTarget::from_str("gpt4v-high"),
            Some(VlmTarget::Gpt4vHigh)
        );
        assert_eq!(VlmTarget::from_str("gpt4v"), Some(VlmTarget::Gpt4vHigh));
        assert_eq!(VlmTarget::from_str("gemini"), Some(VlmTarget::Gemini));
        assert_eq!(VlmTarget::from_str("qwen-vl"), Some(VlmTarget::QwenVl));
        assert_eq!(VlmTarget::from_str("qwen_vl"), Some(VlmTarget::QwenVl));
        assert_eq!(VlmTarget::from_str("qwen"), Some(VlmTarget::QwenVl));
        assert_eq!(VlmTarget::from_str("llava"), Some(VlmTarget::Llava));
        assert_eq!(VlmTarget::from_str("CLAUDE"), Some(VlmTarget::Claude));
        assert_eq!(VlmTarget::from_str("unknown"), None);
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    #[test]
    fn vlm_target_constraints_are_sane() {
        use super::VlmTarget;
        let targets = [
            VlmTarget::Claude,
            VlmTarget::Gpt4vLow,
            VlmTarget::Gpt4vHigh,
            VlmTarget::Gemini,
            VlmTarget::QwenVl,
            VlmTarget::Llava,
        ];
        for t in &targets {
            let (edge, pixels) = t.constraints();
            assert!(edge > 0, "{:?} edge should be positive", t);
            assert!(pixels > 0, "{:?} pixels should be positive", t);
            assert!(
                (edge as u64) * (edge as u64) >= pixels,
                "{:?} max_pixels should be reachable within edge",
                t
            );
        }
    }
}
