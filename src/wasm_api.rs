//! WASM ↔ JavaScript 공개 API
//!
//! wasm-bindgen을 통해 JavaScript에서 호출 가능한 API를 정의한다.
//! 주요 API:
//! - `HwpDocument::new(data)` - HWP 파일 로드
//! - `HwpDocument::page_count()` - 페이지 수 조회
//! - `HwpDocument::render_page_svg(page_num)` - SVG로 렌더링
//! - `HwpDocument::render_page_html(page_num)` - HTML로 렌더링

// 하위 호환성: tests.rs에서 super::json_escape 등으로 접근 가능하도록 재내보내기
pub(crate) use crate::document_core::helpers::*;

use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlCanvasElement;

#[cfg(target_arch = "wasm32")]
mod canvas2d_outline_preview;

use crate::document_core::helpers::parse_removed_para_meta;
use crate::document_core::{
    DeferredPaginationJobState, DeferredPaginationStepResult, DocumentCore, DEFAULT_FALLBACK_FONT,
};
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::document::{Document, Section};
use crate::model::page::ColumnDef;
use crate::model::paragraph::Paragraph;
use crate::model::path::{path_from_flat, DocumentPath, PathSegment};
use crate::model::shape::ShapeObject;
use crate::renderer::canvas::CanvasRenderer;
use crate::renderer::composer::{
    compose_paragraph, compose_section, reflow_line_segs, restamp_indentation, ComposedParagraph,
};
use crate::renderer::height_measurer::{HeightMeasurer, MeasuredSection, MeasuredTable};
use crate::renderer::html::HtmlRenderer;
use crate::renderer::layout::LayoutEngine;
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::pagination::{PaginationResult, Paginator};
use crate::renderer::render_tree::PageRenderTree;
use crate::renderer::scheduler::{RenderEvent, RenderObserver, RenderScheduler, Viewport};
use crate::renderer::style_resolver::{
    resolve_font_substitution, resolve_styles, ResolvedStyleSet,
};
use crate::renderer::svg::SvgRenderer;
use crate::renderer::DEFAULT_DPI;

#[cfg(target_arch = "wasm32")]
mod bitmap_raster;
mod canvas_metrics;
mod footnote_shape;
mod form_action;
mod host_font_environment;
mod hyperlink;
mod layout_generation;
#[cfg(all(feature = "pdf-import", target_arch = "wasm32"))]
use crate::pdf_wasm::options as pdf_import;
#[cfg(all(feature = "pdf-import", target_arch = "wasm32"))]
mod pdf_request;
#[cfg(target_arch = "wasm32")]
mod print_image_sampling;
/// 어떤 렌더 export가 교체 가능한 경계 뒤에 있는지 선언하는 곳 (#4577, #4642).
mod render_patch_boundary;
#[cfg(target_arch = "wasm32")]
mod static_svg_raster;
mod table_cell_bboxes;
mod template_automation;

#[cfg(target_arch = "wasm32")]
mod layer_export;

// Preserve the Native facade's existing slice signature while passing a JS
// reference on WASM. No Native dependency on target-specific js-sys is added.
#[cfg(target_arch = "wasm32")]
type PdfImportInput = JsValue;
#[cfg(not(target_arch = "wasm32"))]
type PdfImportInput = [u8];

/// WASM 경계의 u32 행 인덱스를 u16 으로 변환한다. 묵시적 `as u16` 절단은
/// 65537 을 1 로 바꿔 요청 밖 행에서 표를 조작하게 되므로 명시적으로 거부한다.
fn row_index_from_u32(v: u32) -> Result<u16, HwpError> {
    u16::try_from(v)
        .map_err(|_| HwpError::RenderError(format!("행 인덱스 {} 가 최대치(65535)를 넘습니다", v)))
}

fn deferred_pagination_result_json(result: DeferredPaginationStepResult) -> String {
    let status = match result.state {
        DeferredPaginationJobState::None => "none",
        DeferredPaginationJobState::Pending => "pending",
        DeferredPaginationJobState::Complete => "complete",
        DeferredPaginationJobState::Fallback => "fallback",
        DeferredPaginationJobState::Stale => "stale",
    };
    serde_json::json!({
        "ok": true,
        "status": status,
        "revision": result.revision,
        "fragmentsProcessed": result.fragments_processed,
        "pageCount": result.page_count,
    })
    .to_string()
}

/// 셀 경로 덧말·글자 겹침 API의 문단 주소.
fn compose_cell(
    sec: u32,
    parent_para: u32,
    path: &[(usize, usize, usize)],
) -> crate::document_core::ComposeHost<'_> {
    crate::document_core::ComposeHost::Cell {
        sec: sec as usize,
        parent_para: parent_para as usize,
        path,
    }
}

/// 각주·미주 덧말·글자 겹침 API의 문단 주소.
fn compose_note(
    sec: u32,
    para: u32,
    control: u32,
    note_para: u32,
) -> crate::document_core::ComposeHost<'static> {
    crate::document_core::ComposeHost::Note {
        sec: sec as usize,
        para: para as usize,
        control: control as usize,
        note_para: note_para as usize,
    }
}

/// [Task #1161] 클립보드 API 의 cellPath JSON 인자 파싱.
/// 빈 문자열 또는 `"[]"` 면 본문(빈 경로), 그 외에는
/// `[{"controlIndex","cellIndex","cellParaIndex"}, ...]` 를 파싱한다.
fn parse_cell_path_arg(cell_path_json: &str) -> Result<Vec<(usize, usize, usize)>, JsValue> {
    if cell_path_json.is_empty() || cell_path_json == "[]" {
        Ok(Vec::new())
    } else {
        DocumentCore::parse_cell_path(cell_path_json).map_err(JsValue::from)
    }
}

/// `moveTableCellEdge[ByPath]`의 `axis` 인자: `"width"`(오른쪽 경계) 또는 `"height"`(아래 경계).
fn cell_edge_axis(axis: &str) -> Result<crate::model::table::CellSizeAxis, JsValue> {
    match axis {
        "width" => Ok(crate::model::table::CellSizeAxis::Width),
        "height" => Ok(crate::model::table::CellSizeAxis::Height),
        _ => Err(JsValue::from_str("axis는 width 또는 height입니다")),
    }
}

#[cfg(any(target_arch = "wasm32", test))]
const MAX_CANVAS_DIMENSION: f64 = 16_384.0;

#[cfg(any(target_arch = "wasm32", test))]
fn normalize_canvas_scale(
    page_width: f64,
    page_height: f64,
    requested_scale: f64,
) -> Result<f64, &'static str> {
    if !page_width.is_finite()
        || !page_height.is_finite()
        || page_width <= 0.0
        || page_height <= 0.0
    {
        return Err("invalid page dimensions");
    }

    let scale = if requested_scale <= 0.0 || !requested_scale.is_finite() {
        1.0
    } else {
        requested_scale.clamp(0.25, 12.0)
    };

    let scaled_width = page_width * scale;
    let scaled_height = page_height * scale;
    if !scaled_width.is_finite() || !scaled_height.is_finite() {
        return Ok((MAX_CANVAS_DIMENSION / page_width)
            .min(MAX_CANVAS_DIMENSION / page_height)
            .min(scale));
    }

    if scaled_width > MAX_CANVAS_DIMENSION || scaled_height > MAX_CANVAS_DIMENSION {
        Ok((MAX_CANVAS_DIMENSION / page_width)
            .min(MAX_CANVAS_DIMENSION / page_height)
            .min(scale))
    } else {
        Ok(scale)
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn scaled_canvas_extent(page_extent: f64, scale: f64) -> u32 {
    // Canvas의 bitmap 크기는 정수여야 한다. 절사하면 A4 같은 분수 CSS px 페이지를
    // 고배율로 그릴 때 우·하단 한 줄이 잘린다. 실제 콘텐츠의 scale은 그대로 두고
    // bitmap 경계만 올림해 페이지 전체를 담는다.
    (page_extent * scale)
        .ceil()
        .clamp(1.0, MAX_CANVAS_DIMENSION) as u32
}

#[cfg(target_arch = "wasm32")]
fn canvas_layer_filter(
    layer_kind: &str,
) -> Result<crate::renderer::web_canvas::LayerFilter, JsValue> {
    use crate::model::shape::TextWrap;
    use crate::renderer::web_canvas::LayerFilter;

    match layer_kind {
        "all" => Ok(LayerFilter::All),
        "background" => Ok(LayerFilter::BackgroundOnly),
        "flow" => Ok(LayerFilter::FlowOnly),
        "flow-dynamic" => Ok(LayerFilter::FlowDynamic),
        "flow-static" => Ok(LayerFilter::FlowStatic),
        "behind" => Ok(LayerFilter::WrapOnly(TextWrap::BehindText)),
        "front" => Ok(LayerFilter::WrapOnly(TextWrap::InFrontOfText)),
        _ => Err(JsValue::from_str(
            "invalid layer_kind: 'all' | 'background' | 'flow' | 'flow-dynamic' | 'flow-static' | 'behind' | 'front'",
        )),
    }
}

#[cfg(target_arch = "wasm32")]
fn render_page_to_canvas_filtered_with_profile_impl(
    document: &HwpDocument,
    page_num: u32,
    canvas: &HtmlCanvasElement,
    scale: f64,
    layer_kind: &str,
    profile: &str,
) -> Result<(), JsValue> {
    use crate::paint::RenderProfile;
    use crate::renderer::layer_renderer::LayerRenderer;
    use crate::renderer::web_canvas::WebCanvasRenderer;

    let filter = canvas_layer_filter(layer_kind)?;

    let profile = RenderProfile::parse(profile)
        .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
    // 레이어 트리의 회색 판정이 디코드한 픽셀을 이 쪽의 캔버스 그리기에 넘긴다.
    crate::renderer::image_resolver::with_decoded_handoff(|| {
        let tree = document
            .build_canvas_page_layer_tree_shared_with_profile(page_num, profile)
            .map_err(JsValue::from)?;

        let scale = normalize_canvas_scale(tree.page_width, tree.page_height, scale)
            .map_err(JsValue::from_str)?;

        canvas.set_width(scaled_canvas_extent(tree.page_width, scale));
        canvas.set_height(scaled_canvas_extent(tree.page_height, scale));

        let mut renderer = WebCanvasRenderer::new(canvas)?;
        renderer.set_hft_outline_fonts(&document.legacy_font_outlines);
        renderer.show_paragraph_marks = document.show_paragraph_marks;
        renderer.show_control_codes = document.show_control_codes;
        renderer.set_scale(scale);
        renderer.set_layer_filter(filter);
        renderer.render_page(&tree).map_err(JsValue::from)?;
        Ok(())
    })
}

/// 부분 재도색 본체.
///
/// `patch` 는 page-space 요청 사각형이다 — `x/y/width/height` 를 편 인자로 받으면 이 함수의
/// 인자가 10개가 되어 `subsecond::HotFn` 이 붙지 못한다(`HotFunction` 은 9개까지). 경계를
/// 유지하려면 사각형을 한 값으로 접어야 한다.
#[cfg(target_arch = "wasm32")]
fn render_page_patch_to_canvas_filtered_with_profile_impl(
    document: &HwpDocument,
    page_num: u32,
    canvas: &HtmlCanvasElement,
    scale: f64,
    layer_kind: &str,
    profile: &str,
    patch: crate::renderer::render_tree::BoundingBox,
) -> Result<(), JsValue> {
    use crate::paint::RenderProfile;
    use crate::renderer::layer_renderer::LayerRenderer;
    use crate::renderer::render_tree::BoundingBox;
    use crate::renderer::web_canvas::WebCanvasRenderer;

    if ![patch.x, patch.y, patch.width, patch.height]
        .into_iter()
        .all(f64::is_finite)
        || patch.width <= 0.0
        || patch.height <= 0.0
    {
        return Err(JsValue::from_str("invalid page patch rectangle"));
    }

    let filter = canvas_layer_filter(layer_kind)?;
    let profile = RenderProfile::parse(profile)
        .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
    let tree = document
        .build_canvas_page_layer_tree_shared_with_profile(page_num, profile)
        .map_err(JsValue::from)?;
    let scale = normalize_canvas_scale(tree.page_width, tree.page_height, scale)
        .map_err(JsValue::from_str)?;

    let expected_width = scaled_canvas_extent(tree.page_width, scale);
    let expected_height = scaled_canvas_extent(tree.page_height, scale);
    if canvas.width() != expected_width || canvas.height() != expected_height {
        return Err(JsValue::from_str(
            "page patch canvas extent does not match the current page render",
        ));
    }

    let left = patch.x.max(0.0).min(tree.page_width);
    let top = patch.y.max(0.0).min(tree.page_height);
    let right = (patch.x + patch.width).max(left).min(tree.page_width);
    let bottom = (patch.y + patch.height).max(top).min(tree.page_height);
    if right <= left || bottom <= top {
        return Err(JsValue::from_str(
            "page patch rectangle does not intersect the page",
        ));
    }

    let mut renderer = WebCanvasRenderer::new(canvas)?;
    renderer.set_hft_outline_fonts(&document.legacy_font_outlines);
    renderer.show_paragraph_marks = document.show_paragraph_marks;
    renderer.show_control_codes = document.show_control_codes;
    renderer.set_scale(scale);
    renderer.set_layer_filter(filter);
    renderer.set_partial_clip(BoundingBox::new(left, top, right - left, bottom - top));
    renderer.render_page(&tree).map_err(JsValue::from)?;
    Ok(())
}

fn get_page_layer_tree_with_profile_impl(
    document: &HwpDocument,
    page_num: u32,
    profile: &str,
    omit_image_bytes: bool,
    omit_font_bytes: bool,
) -> Result<String, JsValue> {
    let profile = crate::paint::RenderProfile::parse(profile)
        .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
    document
        .get_page_layer_tree_with_options_native(
            page_num,
            profile,
            crate::paint::LayerJsonOptions {
                omit_image_bytes,
                omit_font_bytes,
            },
        )
        .map_err(|error| error.into())
}

/// 레이어 평면 요약 본체. 합성 판정(`getLayerPlaneSummary`)이 이 결과로 정해지므로 페인트와
/// 같은 패치 세대를 봐야 한다.
fn get_page_overlay_images_impl(document: &HwpDocument, page_num: u32) -> Result<String, JsValue> {
    document
        .get_page_overlay_images_native(page_num)
        .map_err(|error| error.into())
}

fn get_canvas_page_overlay_images_impl(
    document: &HwpDocument,
    page_num: u32,
) -> Result<String, JsValue> {
    document
        .get_canvas_page_overlay_images_native(page_num)
        .map_err(|error| error.into())
}

/// 본문 그림 배치 본체. 경계 뒤에서 그린 캔버스 위에 DOM `<img>` 로 합성되는 값이다.
fn get_page_flow_image_ops_impl(document: &HwpDocument, page_num: u32) -> Result<String, JsValue> {
    document
        .get_page_flow_image_ops_native(page_num)
        .map_err(|error| error.into())
}

fn get_canvas_page_flow_image_ops_impl(
    document: &HwpDocument,
    page_num: u32,
) -> Result<String, JsValue> {
    document
        .get_canvas_page_flow_image_ops_native(page_num)
        .map_err(|error| error.into())
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ExternalImageReference {
    key: String,
    bin_data_id: u16,
    original_path: String,
    basename: String,
    extension: String,
    loaded: bool,
}

fn external_path_basename(path: &str) -> &str {
    path.rsplit(|c| c == '/' || c == '\\')
        .find(|part| !part.is_empty())
        .unwrap_or(path)
}

fn external_path_extension(basename: &str) -> String {
    std::path::Path::new(basename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_string()
}

fn parse_external_image_key(key: &str) -> Option<u16> {
    let bin_data_id = key.strip_prefix("binData:")?.parse::<u16>().ok()?;
    (bin_data_id != 0).then_some(bin_data_id)
}

fn collect_external_image_references(document: &Document) -> Vec<ExternalImageReference> {
    let mut references = std::collections::BTreeMap::new();

    for section in &document.sections {
        for para in &section.paragraphs {
            for ctrl in &para.controls {
                let pic = match ctrl {
                    Control::Picture(pic) => pic,
                    Control::Shape(shape) => match shape.as_ref() {
                        ShapeObject::Picture(pic) => pic,
                        _ => continue,
                    },
                    _ => continue,
                };

                let Some(original_path) = pic.image_attr.external_path.as_ref() else {
                    continue;
                };

                let bin_data_id = pic.image_attr.bin_data_id;
                references.entry(bin_data_id).or_insert_with(|| {
                    let basename = external_path_basename(original_path).to_string();
                    ExternalImageReference {
                        key: format!("binData:{bin_data_id}"),
                        bin_data_id,
                        extension: external_path_extension(&basename),
                        basename,
                        original_path: original_path.clone(),
                        loaded: document.external_image_loaded(bin_data_id),
                    }
                });
            }
        }
    }

    references.into_values().collect()
}

/// WASM에서 사용할 HWP 문서 래퍼
///
/// 도메인 로직은 `DocumentCore`에 구현되어 있으며,
/// `Deref`/`DerefMut`를 통해 투명하게 접근한다.
#[wasm_bindgen]
pub struct HwpDocument {
    core: DocumentCore,
}

/// 한 번의 문서 내보내기 결과.
///
/// 바이트와 content-loss 보고서가 같은 객체에 있어 다른 저장의 상태와 섞이지 않는다.
/// `takeBytes()`는 Rust 결과의 바이트 소유권을 한 번만 소비하며, 보고서는 그 전후 어느
/// 순서로든 읽을 수 있다. 바이트를 두 번 꺼내는 것은 명시적 오류다.
#[wasm_bindgen]
pub struct DocumentExport {
    bytes: Option<Vec<u8>>,
    content_loss_json: String,
}

impl From<crate::serializer::SerializedDocument> for DocumentExport {
    fn from(serialized: crate::serializer::SerializedDocument) -> Self {
        let (bytes, content_loss) = serialized.into_parts();
        Self {
            bytes: Some(bytes),
            content_loss_json: content_loss.to_json(),
        }
    }
}

#[wasm_bindgen]
impl DocumentExport {
    /// 이번 산출물의 content-loss 보고서(JSON). `takeBytes()` 뒤에도 읽을 수 있다.
    #[wasm_bindgen(js_name = contentLoss)]
    pub fn content_loss(&self) -> String {
        self.content_loss_json.clone()
    }

    /// 아직 JS로 옮기지 않은 바이트를 소유하는지 반환한다.
    #[wasm_bindgen(js_name = hasBytes)]
    pub fn has_bytes(&self) -> bool {
        self.bytes.is_some()
    }

    /// 산출 바이트 소유권을 한 번 꺼낸다.
    #[wasm_bindgen(js_name = takeBytes)]
    pub fn take_bytes(&mut self) -> Result<Vec<u8>, JsValue> {
        self.bytes
            .take()
            .ok_or_else(|| JsValue::from_str("이 내보내기 결과의 바이트를 이미 가져갔습니다"))
    }
}

impl std::ops::Deref for HwpDocument {
    type Target = DocumentCore;
    fn deref(&self) -> &DocumentCore {
        &self.core
    }
}

impl std::ops::DerefMut for HwpDocument {
    fn deref_mut(&mut self) -> &mut DocumentCore {
        &mut self.core
    }
}

impl From<DocumentCore> for HwpDocument {
    fn from(core: DocumentCore) -> Self {
        Self { core }
    }
}

/// Parse each cell options object once. An invalid address must never select index zero.
struct CellEditOptions(serde_json::Map<String, serde_json::Value>);

impl CellEditOptions {
    fn parse(json: &str) -> Result<Self, HwpError> {
        serde_json::from_str(json)
            .map(Self)
            .map_err(|error| HwpError::RenderError(format!("표 셀 옵션 오류: {error}")))
    }

    fn invalid(key: &str) -> HwpError {
        HwpError::RenderError(format!("표 셀 옵션 {key} 값이 없거나 올바르지 않습니다"))
    }

    fn unsigned(&self, key: &str) -> Option<u32> {
        self.0.get(key)?.as_u64()?.try_into().ok()
    }

    fn index(&self, key: &str) -> Result<usize, HwpError> {
        self.unsigned(key)
            .map(|value| value as usize)
            .ok_or_else(|| Self::invalid(key))
    }

    fn grid_index(&self, key: &str) -> Result<u16, HwpError> {
        let index = self.unsigned(key).ok_or_else(|| Self::invalid(key))?;
        u16::try_from(index).map_err(|_| Self::invalid(key))
    }

    fn offset(&self) -> Result<usize, HwpError> {
        if self.0.contains_key("charOffset") {
            self.index("charOffset")
        } else {
            Ok(0)
        }
    }

    fn flag(&self, key: &str) -> Result<bool, HwpError> {
        self.0.get(key).map_or(Ok(false), |value| {
            value.as_bool().ok_or_else(|| Self::invalid(key))
        })
    }

    fn text(&self, key: &str) -> Result<&str, HwpError> {
        self.0
            .get(key)
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| Self::invalid(key))
    }

    fn field_text(&self, key: &str) -> Result<&str, HwpError> {
        if self.0.contains_key(key) {
            self.text(key)
        } else {
            Ok("")
        }
    }

    fn field_position(&self) -> Result<[usize; 6], HwpError> {
        Ok([
            self.index("sectionIdx")?,
            self.index("parentParaIdx")?,
            self.index("controlIdx")?,
            self.index("cellIdx")?,
            self.index("cellParaIdx")?,
            self.offset()?,
        ])
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TableFormulaOptions {
    section_idx: u32,
    parent_para_idx: u32,
    control_idx: u32,
    target_row: u32,
    target_col: u32,
    formula: String,
    #[serde(default)]
    write_result: bool,
}

/// 네이티브(비-WASM) 환경용 래퍼 메서드.
/// 테스트 및 CLI 환경에서 `HwpDocument::from_bytes()` 등을 직접 호출할 수 있도록 한다.
impl HwpDocument {
    fn evaluate_table_formula_options(&mut self, options_json: &str) -> Result<String, HwpError> {
        if !options_json.trim_start().starts_with('{') {
            return Err(HwpError::RenderError(
                "표 계산식 옵션은 JSON 객체여야 함".into(),
            ));
        }
        let options: TableFormulaOptions = serde_json::from_str(options_json)
            .map_err(|e| HwpError::RenderError(format!("표 계산식 옵션 오류: {e}")))?;
        self.core.evaluate_table_formula(
            options.section_idx as usize,
            options.parent_para_idx as usize,
            options.control_idx as usize,
            options.target_row as usize,
            options.target_col as usize,
            &options.formula,
            options.write_result,
        )
    }

    pub fn from_bytes(data: &[u8]) -> Result<HwpDocument, HwpError> {
        DocumentCore::from_bytes(data).map(|core| HwpDocument { core })
    }

    pub fn from_bytes_with_password(data: &[u8], password: &[u8]) -> Result<HwpDocument, HwpError> {
        DocumentCore::from_bytes_with_password(data, password).map(|core| HwpDocument { core })
    }

    /// 인증 성공 뒤에만 문서를 교체하는 Native/Rust command. 기존 constructor는
    /// 호환용으로 유지하며, 암호 처리와 문서 조회를 분리할 때 이 경로를 사용한다.
    pub fn load_bytes(&mut self, data: &[u8], password: Option<&[u8]>) -> Result<(), HwpError> {
        self.core.load_bytes(data, password)
    }

    pub fn find_initial_column_def(paragraphs: &[Paragraph]) -> ColumnDef {
        DocumentCore::find_initial_column_def(paragraphs)
    }

    pub fn find_column_def_for_paragraph(paragraphs: &[Paragraph], para_idx: usize) -> ColumnDef {
        DocumentCore::find_column_def_for_paragraph(paragraphs, para_idx)
    }

    fn inject_external_image_by_bin_data_id(
        &mut self,
        bin_data_id: u16,
        data: &[u8],
        display_path: &str,
        fallback_basename: Option<&str>,
    ) -> u32 {
        let Some(reference) = collect_external_image_references(self.document())
            .into_iter()
            .find(|reference| reference.bin_data_id == bin_data_id)
        else {
            return 0;
        };

        if reference.loaded {
            return 0;
        }

        if !self.document_mut().inject_external_image_data(
            bin_data_id,
            data.to_vec(),
            reference.extension.clone(),
        ) {
            return 0;
        }

        let basename = fallback_basename.unwrap_or(&reference.basename);
        let resolved = if display_path.is_empty() {
            format!("/samples/{basename}")
        } else {
            display_path.to_string()
        };
        self.document_mut()
            .update_external_image_display_path(bin_data_id, &resolved);

        1
    }
}

fn hml_warning_code(code: crate::parser::hml::HmlWarningCode) -> &'static str {
    use crate::parser::hml::HmlWarningCode;

    match code {
        HmlWarningCode::UnsupportedElement => "UnsupportedElement",
        HmlWarningCode::UnsupportedAttribute => "UnsupportedAttribute",
        HmlWarningCode::UnsupportedEquationSemantics => "UnsupportedEquationSemantics",
        HmlWarningCode::MissingResource => "MissingResource",
        HmlWarningCode::ExternalResourceBlocked => "ExternalResourceBlocked",
        HmlWarningCode::InvalidReference => "InvalidReference",
        HmlWarningCode::LossyConversion => "LossyConversion",
    }
}

fn hml_warning_json(warning: &crate::parser::hml::HmlWarning) -> serde_json::Value {
    serde_json::json!({
        "code": hml_warning_code(warning.code),
        "xmlPath": warning.xml_path,
        "message": warning.message,
        "preserved": warning.preserved,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct HmlSaveState {
    source_format: &'static str,
    hml_savable: bool,
    blockers: Vec<HmlSaveBlockerDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct HmlSaveBlockerDto {
    code: String,
    xml_path: String,
    message: String,
    preserved: bool,
}

fn hml_save_state(core: &DocumentCore) -> HmlSaveState {
    let source_format = source_format_name(core.source_format);
    match core.hml_export_preflight() {
        Ok(()) => HmlSaveState {
            source_format,
            hml_savable: true,
            blockers: Vec::new(),
        },
        Err(error) => {
            let blockers = error
                .blockers()
                .iter()
                .map(|blocker| HmlSaveBlockerDto {
                    code: blocker.code.to_string(),
                    xml_path: blocker.xml_path.clone(),
                    message: blocker.message.clone(),
                    preserved: false,
                })
                .collect();
            HmlSaveState {
                source_format,
                hml_savable: false,
                blockers,
            }
        }
    }
}

fn source_format_name(format: crate::parser::FileFormat) -> &'static str {
    match format {
        crate::parser::FileFormat::Hwpx => "hwpx",
        crate::parser::FileFormat::Hml => "hml",
        crate::parser::FileFormat::Pdf => "pdf",
        _ => "hwp",
    }
}

fn format_hml_export_error(error: &crate::serializer::hml::HmlExportError) -> String {
    use std::fmt::Write;

    let mut message = error.to_string();
    for blocker in error.blockers() {
        let _ = write!(
            message,
            "\n[{}] {}: {}",
            blocker.code, blocker.xml_path, blocker.message
        );
    }
    message
}

#[wasm_bindgen]
impl HwpDocument {
    /// HWP 파일 바이트를 로드하여 문서 객체를 생성한다.
    #[wasm_bindgen(constructor)]
    pub fn new(data: &[u8]) -> Result<HwpDocument, JsValue> {
        DocumentCore::from_bytes(data)
            .map(|core| HwpDocument { core })
            .map_err(|e| e.into())
    }

    /// Studio worker entry point. The constructor above retains synchronous layout.
    #[wasm_bindgen(js_name = openForViewport)]
    pub fn open_for_viewport(
        data: &[u8],
        password: Option<Vec<u8>>,
    ) -> Result<HwpDocument, JsValue> {
        DocumentCore::from_bytes_for_viewport(data, password.as_deref())
            .map(|core| HwpDocument { core })
            .map_err(Into::into)
    }

    /// Advance at paragraph boundaries and expose only pages whose flow is closed.
    #[wasm_bindgen(js_name = advanceViewportLayout)]
    pub fn advance_viewport_layout(
        &mut self,
        through_page_index: u32,
        paragraph_budget: u32,
    ) -> String {
        serde_json::to_string(
            &self
                .core
                .advance_viewport_layout(through_page_index, paragraph_budget),
        )
        .expect("viewport progress contains only integers and a boolean")
    }

    #[wasm_bindgen(js_name = setViewportEditingPage)]
    pub fn set_viewport_editing_page(&mut self, page: u32) {
        self.core.set_viewport_editing_page(page);
    }

    /// Print and PDF require a final count and the settled page fields.
    #[wasm_bindgen(js_name = finishViewportLayout)]
    pub fn finish_viewport_layout(&mut self) {
        self.core.finish_viewport_layout();
    }

    /// 현재 WASM 빌드에서 PDF 입력을 직접 파싱할 수 있는지 문서 생성 전에 조회한다.
    /// 파서 export 표면(`pdf-import-wasm-surface`)이 빠진 본편 번들은 false 를 돌려주고,
    /// Studio 는 분리 변환 모듈(rhwp-pdf-wasm)을 lazy 로드한다(#11307 R1).
    #[wasm_bindgen(js_name = supportsPdfImport)]
    pub fn supports_pdf_import() -> bool {
        cfg!(target_arch = "wasm32")
            && cfg!(feature = "pdf-import-wasm-surface")
            && crate::pdf_support::pdf_import_support().enabled
    }

    /// Compile-time support of this artifact, queryable before opening a PDF.
    #[wasm_bindgen(js_name = getPdfImportSupport)]
    pub fn get_pdf_import_support() -> String {
        serde_json::to_string(&crate::pdf_support::pdf_import_support())
            .expect("compile-time PDF support is serializable")
    }

    /// Worker가 입력을 복사하기 전에 제품의 실제 요청 한도를 조회한다.
    #[wasm_bindgen(js_name = getPdfImportPolicy)]
    pub fn get_pdf_import_policy() -> String {
        #[cfg(feature = "pdf-import")]
        {
            serde_json::to_string(&crate::parser::pdf::PdfImportPolicy::default())
                .expect("PDF policy serialization cannot fail")
        }
        #[cfg(not(feature = "pdf-import"))]
        {
            "null".to_owned()
        }
    }

    /// Resolve the same strict options used by importPdf before copying input.
    /// The zero-argument getPdfImportPolicy() remains the standard profile.
    #[wasm_bindgen(js_name = getPdfImportPolicyWithOptions)]
    pub fn get_pdf_import_policy_with_options(options: JsValue) -> Result<String, JsValue> {
        #[cfg(all(feature = "pdf-import", target_arch = "wasm32"))]
        {
            let (_, policy, _) = pdf_import::options(options)?;
            Ok(serde_json::to_string(&policy).expect("PDF policy is serializable"))
        }
        #[cfg(not(all(feature = "pdf-import", target_arch = "wasm32")))]
        {
            let _ = options;
            Err(JsValue::from_str(
                "PDF_IMPORT_DISABLED: a PDF-enabled WASM runtime is required",
            ))
        }
    }

    /// Host execution requirements, distinct from parser request counters.
    #[wasm_bindgen(js_name = getPdfImportRuntimeCapabilities)]
    pub fn get_pdf_import_runtime_capabilities() -> String {
        serde_json::json!({
            "schemaVersion": 1,
            "executionModel": "synchronous",
            "preCopyPolicyValidation": cfg!(all(feature = "pdf-import", target_arch = "wasm32")),
            "interruption": "hostWorkerTermination",
            "requestTransportReservations": cfg!(all(feature = "pdf-import", target_arch = "wasm32")),
            "editorReopenRemainingCredit": cfg!(all(feature = "pdf-import", target_arch = "wasm32")),
            "editorReopenInterruption": "cooperativeChecksAndPublicationYield",
            "mainThreadPreemption": false,
            "processMemoryLimitEnforced": false,
            "filesystemNetworkSandbox": false,
        })
        .to_string()
    }

    /// PDF 전체 또는 선택 쪽을 공통 IR로 가져온다 (기본 포함 `pdf-import`).
    /// options.sourcePages는 0-based 증가 배열이며 생략하면 전체 쪽이다.
    /// 동기 실행이므로 브라우저에서 취소/시간 제한이 필요하면 Worker에서 호출한다.
    #[wasm_bindgen(js_name = importPdf)]
    pub fn import_pdf(
        #[wasm_bindgen(unchecked_param_type = "Uint8Array")] data: &PdfImportInput,
        options: JsValue,
    ) -> Result<HwpDocument, JsValue> {
        #[cfg(all(feature = "pdf-import-wasm-surface", target_arch = "wasm32"))]
        {
            let (options, policy, _) = pdf_import::options(options)?;
            let mut session = crate::PdfImportSession::new(policy)?;
            let data = pdf_import::copy_input(data, &policy, &mut session)?;
            session
                .open(&data, &options)
                .map(|core| HwpDocument { core })
                .map_err(JsValue::from)
        }
        #[cfg(not(all(feature = "pdf-import-wasm-surface", target_arch = "wasm32")))]
        {
            let _ = (data, options);
            Err(JsValue::from_str(if cfg!(feature = "pdf-import") {
                "PDF_IMPORT_OPTIONS: JS options require a WASM runtime; use DocumentCore::from_pdf_bytes in Rust"
            } else {
                "PDF_IMPORT_DISABLED: rebuild with --features pdf-import"
            }))
        }
    }

    /// 가져온 PDF의 원본 쪽/출력 구역 대응·경고·임시 문단 정책을 JSON으로 반환한다.
    /// 편집 후 현재 쪽수가 아닌 가져오기 시점의 진단이다. 다른 형식은 `null`이다.
    #[wasm_bindgen(js_name = getPdfImportDiagnostics)]
    pub fn get_pdf_import_diagnostics(&self) -> String {
        #[cfg(feature = "pdf-import")]
        {
            serde_json::to_string(&self.core.pdf_metadata())
                .expect("PDF import metadata serialization cannot fail")
        }
        #[cfg(not(feature = "pdf-import"))]
        {
            "null".to_string()
        }
    }

    /// 비밀번호로 보호된 HWP/HWPX 파일을 비밀번호와 함께 로드한다.
    ///
    /// HWP5 EncryptVersion 4, 압축 HWP3와 ODF AES-256-CBC HWPX를 지원한다.
    /// 구버전/비압축 HWP3 암호화와 DRM은 지원하지 않는다.
    /// 비밀번호가 틀린 경우 JS 측에서 잡을 수 있도록 에러 메시지에
    /// "비밀번호가 일치하지 않"이 포함된 `JsValue` 를 반환한다.
    /// 암호화되지 않은 일반 문서에 비밀번호를 전달해도 정상 로드된다.
    #[wasm_bindgen(js_name = openWithPassword)]
    pub fn open_with_password(data: &[u8], password: &str) -> Result<HwpDocument, JsValue> {
        let mut document = Self::from(DocumentCore::new_empty());
        document.load_bytes(data, Some(password.as_bytes()))?;
        Ok(document)
    }

    /// 빈 문서 생성 (테스트/미리보기용)
    ///
    /// 기본 A4 구역 1개 + 빈 문단 1개를 포함한다. 구역 0개 문서는 모든
    /// 편집/조회 API가 "구역 인덱스 0 범위 초과"로 실패해 사용 불가하므로
    /// 생성 직후 바로 편집 가능한 최소 구조를 보장한다 (#1386).
    ///
    /// 여기서 만든 문단은 **구역 정의·단 정의를 안 진다** — 실제 HWP 문서는 예외 없이 그
    /// 둘을 첫 문단에 지므로 이 문서는 그 점에서 실물과 다르다. 한글 호환이 필요한 자리
    /// (`Clear`)는 번들 템플릿을 쓰는 [`create_blank_document`](Self::create_blank_document)
    /// 를 쓴다. 여기에 그 둘을 넣으면 `char_shapes` 자리가 16칸씩 밀려 기존 호출부가 깨진다.
    #[wasm_bindgen(js_name = createEmpty)]
    pub fn create_empty() -> HwpDocument {
        let mut core = DocumentCore::new_empty();
        let mut section = Section::default();
        // set_document가 styles/composed 재구성 + paginate까지 수행한다.
        section.section_def.page_def = crate::model::page::PageDef::a4_default();
        section.paragraphs.push(Paragraph::new_empty());
        let mut document = Document::default();
        document.sections.push(section);
        core.set_document(document);
        HwpDocument { core }
    }

    /// 내장 템플릿에서 빈 문서를 생성한다.
    ///
    /// saved/blank2010.hwp를 WASM 바이너리에 포함하여 유효한 HWP 문서를 즉시 생성.
    /// DocInfo raw_stream이 온전하므로 FIX-4 워크어라운드와 호환됨.
    #[wasm_bindgen(js_name = createBlankDocument)]
    pub fn create_blank_document(&mut self) -> Result<String, JsValue> {
        self.create_blank_document_native().map_err(|e| e.into())
    }

    /// Browser/host font selection이 확정한 face bytes를 exact layout slot에 등록한다.
    /// family 이름 재탐색 없이 `(charShapeId, languageIndex)`에 직접 결합한다.
    #[wasm_bindgen(js_name = registerExactFontSource)]
    pub fn register_exact_font_source(
        &mut self,
        char_shape_id: u32,
        language_index: u32,
        font_bytes: &[u8],
        face_index: u32,
    ) -> Result<String, JsValue> {
        self.register_exact_font_source_native(
            char_shape_id,
            language_index as usize,
            font_bytes,
            face_index,
        )
        .map_err(JsValue::from)
    }

    /// 인쇄용 글꼴 윤곽을 연결할 때 사용하는 원본 글꼴 선언과 현재 환경.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = getHftOutlineFontContext)]
    pub fn get_hft_outline_font_context(&self) -> Result<String, JsValue> {
        let faces: Vec<Vec<_>> = self
            .document()
            .doc_info
            .font_faces
            .iter()
            .map(|language| {
                language
                    .iter()
                    .map(|face| (face.name.as_str(), face.alt_type == 2))
                    .collect()
            })
            .collect();
        serde_json::to_string(&(faces, self.resolved_font_environment()))
            .map_err(|error| JsValue::from_str(&error.to_string()))
    }

    /// FontFace에 적재한 글꼴을 인쇄용 윤곽으로 등록한다. 쪽 배치는 그대로 유지한다.
    #[wasm_bindgen(js_name = registerHftOutlineFont)]
    pub fn register_hft_outline_font(
        &mut self,
        family: &str,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_hft_outline_font_native(family, bytes, face_index)
            .map_err(JsValue::from)
    }

    /// FontFace에 적재된 SFNT 조각들을 같은 family의 실제 조회 순서로 등록한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = registerHftOutlineFontCandidates)]
    pub fn register_hft_outline_font_candidates(
        &mut self,
        family: &str,
        programs: js_sys::Array,
    ) -> Result<bool, JsValue> {
        use wasm_bindgen::JsCast;
        if programs.length() == 0 || programs.length() > 64 {
            return Err(JsValue::from_str("outline font candidate limit exceeded"));
        }
        let mut total = 0usize;
        let mut bytes = Vec::new();
        for program in programs.iter() {
            let array = program
                .dyn_into::<js_sys::Uint8Array>()
                .map_err(|_| JsValue::from_str("outline font candidate must be Uint8Array"))?;
            total = total.saturating_add(array.length() as usize);
            if array.length() == 0 || array.length() > 32 * 1024 * 1024 || total > 64 * 1024 * 1024
            {
                return Err(JsValue::from_str("outline font byte limit exceeded"));
            }
            bytes.push(array.to_vec());
        }
        let candidates: Vec<_> = bytes.iter().map(|bytes| (bytes.as_slice(), 0)).collect();
        self.register_hft_outline_font_candidates_native(family, &candidates)
            .map_err(JsValue::from)
    }

    /// 호스트가 실제 FontFace에 적재한 프로그램의 호환 글리프 지원을 등록한다.
    #[wasm_bindgen(js_name = clearTextFontFamily)]
    pub fn clear_text_font_family_wasm(&mut self, family: &str) {
        self.clear_text_font_family_native(family);
    }

    /// 쪽별 host paint 자원만 해제한다. 측정·coverage·문서 상태는 유지한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = clearTextFontOutline)]
    pub fn clear_text_font_outline_wasm(&mut self, family: &str) {
        self.legacy_font_outlines.clear_outline_family(family);
    }

    /// TTC 원본 신원을 보존한 paint 후보. FontFace용 정규화 사본과 구분한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = registerHftOutlineFontFaces)]
    pub fn register_hft_outline_font_faces(
        &mut self,
        family: &str,
        programs: js_sys::Array,
    ) -> Result<bool, JsValue> {
        use wasm_bindgen::JsCast;
        if programs.length() == 0 || programs.length() > 64 {
            return Err(JsValue::from_str("outline font candidate limit exceeded"));
        }
        let mut total = 0usize;
        let mut faces = Vec::new();
        for program in programs.iter() {
            let array = js_sys::Reflect::get(&program, &JsValue::from_str("bytes"))?
                .dyn_into::<js_sys::Uint8Array>()
                .map_err(|_| JsValue::from_str("outline font bytes must be Uint8Array"))?;
            let index = js_sys::Reflect::get(&program, &JsValue::from_str("faceIndex"))?
                .as_f64()
                .filter(|v| v.is_finite() && *v >= 0.0 && *v <= u32::MAX as f64 && v.fract() == 0.0)
                .ok_or_else(|| JsValue::from_str("invalid outline face index"))?;
            total = total.saturating_add(array.length() as usize);
            if array.length() == 0 || array.length() > 32 * 1024 * 1024 || total > 64 * 1024 * 1024
            {
                return Err(JsValue::from_str("outline font byte limit exceeded"));
            }
            faces.push((array.to_vec(), index as u32));
        }
        let candidates: Vec<_> = faces
            .iter()
            .map(|(bytes, index)| (bytes.as_slice(), *index))
            .collect();
        self.register_hft_outline_font_candidates_native(family, &candidates)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = registerTextFontGlyphCoverage)]
    pub fn register_text_font_glyph_coverage(
        &mut self,
        family: &str,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_text_font_glyph_coverage_native(family, bytes, face_index)
            .map_err(JsValue::from)
    }

    /// 일반 FontFace 전용 기본 윤곽 사본. 원본·컬러 자원·문서 상태는 변경하지 않는다.
    #[wasm_bindgen(js_name = ordinaryTextFontProgram)]
    pub fn ordinary_text_font_program(&self, bytes: &[u8], face_index: u32) -> Option<Vec<u8>> {
        crate::renderer::text_font_presentation::ordinary_text_font_program(bytes, face_index)
    }

    /// 문서 측정 slot과 별도로 SVG/WMF paint에 실제 선택한 font face를 공급한다.
    #[wasm_bindgen(js_name = registerMetafileFont)]
    pub fn register_metafile_font(
        &mut self,
        family: &str,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_metafile_font_native(family, bytes, face_index)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = clearMetafileFonts)]
    pub fn clear_metafile_fonts(&mut self) {
        self.clear_metafile_fonts_native();
    }

    #[wasm_bindgen(js_name = getMetafileFontRequests)]
    pub fn get_metafile_font_requests(&self) -> Result<String, JsValue> {
        self.get_metafile_font_requests_native()
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = getPagePaintFontRequests)]
    pub fn get_page_paint_font_requests(&self, page: u32) -> Result<String, JsValue> {
        self.get_page_paint_font_requests_native(page)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = getTextShadowFontRequests)]
    pub fn get_text_shadow_font_requests(&self) -> Result<String, JsValue> {
        self.get_text_shadow_font_requests_native()
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = getNativePuaFontRequests)]
    pub fn get_native_pua_font_requests(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.native_pua_font_requests())
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = getNativeOtfFontRequests)]
    pub fn get_native_otf_font_requests_wasm(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.native_otf_font_requests())
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 미리 준비한 실제 face만 동기 공급하고 모든 선택을 한 번에 조판한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = prepareNativeOtfFonts)]
    pub fn prepare_native_otf_fonts_wasm(
        &mut self,
        provider: &js_sys::Function,
    ) -> Result<bool, JsValue> {
        use wasm_bindgen::JsCast;
        let mut prepared = std::collections::BTreeMap::new();
        for request in self.native_otf_font_requests() {
            let key = serde_json::to_string(&request)
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            let value = provider.call1(&JsValue::NULL, &JsValue::from_str(&key))?;
            if value.is_null() || value.is_undefined() {
                continue;
            }
            let values: Vec<JsValue> = if js_sys::Array::is_array(&value) {
                let array = js_sys::Array::from(&value);
                if array.length() > 256 {
                    return Err(JsValue::from_str(
                        "OTF provider program count exceeds limit",
                    ));
                }
                array.iter().collect()
            } else {
                vec![value]
            };
            let mut programs = Vec::with_capacity(values.len());
            let mut total_bytes = 0usize;
            for value in values {
                let (source, face_index) = if value.is_instance_of::<js_sys::Uint8Array>() {
                    (value, 0)
                } else {
                    let source = js_sys::Reflect::get(&value, &JsValue::from_str("bytes"))?;
                    let index = js_sys::Reflect::get(&value, &JsValue::from_str("faceIndex"))?
                        .as_f64()
                        .filter(|index| {
                            index.is_finite()
                                && *index >= 0.0
                                && *index <= f64::from(u32::MAX)
                                && index.fract() == 0.0
                        })
                        .ok_or_else(|| JsValue::from_str("OTF provider faceIndex must be a u32"))?;
                    (source, index as u32)
                };
                if !source.is_instance_of::<js_sys::Uint8Array>() {
                    return Err(JsValue::from_str(
                        "OTF provider must return Uint8Array, an array of Uint8Array, or null",
                    ));
                }
                let array = js_sys::Uint8Array::new(&source);
                let length = array.length() as usize;
                total_bytes = total_bytes.saturating_add(length);
                if length > 32 * 1024 * 1024 || total_bytes > 64 * 1024 * 1024 {
                    return Err(JsValue::from_str("OTF provider program exceeds limit"));
                }
                programs.push((array.to_vec(), face_index));
            }
            prepared.insert(
                (
                    request.family,
                    request.bold,
                    request.italic,
                    request.source_ttf,
                ),
                programs,
            );
        }
        self.prepare_native_otf_fonts_multiple_with(|request| {
            prepared
                .remove(&(
                    request.family.clone(),
                    request.bold,
                    request.italic,
                    request.source_ttf,
                ))
                .unwrap_or_default()
        })
        .map_err(JsValue::from)
    }

    /// 원본 SFNT/TTC 바이트와 선택 face를 함께 받는 공급 계약의 기능 탐지 경계.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = prepareNativeOtfFontFaces)]
    pub fn prepare_native_otf_font_faces_wasm(
        &mut self,
        provider: &js_sys::Function,
    ) -> Result<bool, JsValue> {
        self.prepare_native_otf_fonts_wasm(provider)
    }

    #[wasm_bindgen(js_name = registerNativePuaFont)]
    pub fn register_native_pua_font_wasm(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_native_pua_font(family, bold, italic, bytes, face_index)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = registerNativePuaFontForSource)]
    pub fn register_native_pua_font_for_source_wasm(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_native_pua_font_for_source(
            family, bold, italic, source_ttf, bytes, face_index,
        )
        .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = registerLiteralFigureSpaceFont)]
    pub fn register_literal_figure_space_font_wasm(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_literal_figure_space_font(family, bold, italic, bytes, face_index)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = registerLiteralFigureSpaceFontForSource)]
    pub fn register_literal_figure_space_font_for_source_wasm(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, JsValue> {
        self.register_literal_figure_space_font_for_source(
            family, bold, italic, source_ttf, bytes, face_index,
        )
        .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = clearNativePuaFonts)]
    pub fn clear_native_pua_fonts_wasm(&mut self) {
        self.clear_native_pua_fonts();
    }

    /// 이미 등록된 exact font source slot에 명시 variable-font instance 요청을 설정한다.
    /// JSON DTO의 검증·canonicalization·mutation 권위는 native command 한 곳에만 둔다.
    #[wasm_bindgen(js_name = setExactFontInstance)]
    pub fn set_exact_font_instance(&mut self, options_json: &str) -> Result<String, JsValue> {
        self.set_exact_font_instance_native(options_json)
            .map_err(JsValue::from)
    }

    /// exact slot 하나의 명시 variable-font instance 요청을 제거한다.
    /// 없는 요청의 clear는 멱등이며 다른 slot의 요청을 건드리지 않는다.
    #[wasm_bindgen(js_name = clearExactFontInstance)]
    pub fn clear_exact_font_instance(&mut self, options_json: &str) -> Result<String, JsValue> {
        self.clear_exact_font_instance_native(options_json)
            .map_err(JsValue::from)
    }

    /// 문단부호(¶) 표시 여부를 설정한다.
    #[wasm_bindgen(js_name = setShowParagraphMarks)]
    pub fn set_show_paragraph_marks(&mut self, enabled: bool) {
        self.show_paragraph_marks = enabled;
        self.invalidate_page_tree_cache();
    }

    /// 문단부호(¶) 표시 여부를 반환한다.
    #[wasm_bindgen(js_name = getShowParagraphMarks)]
    pub fn get_show_paragraph_marks(&self) -> bool {
        self.show_paragraph_marks
    }

    /// [#4709] SVG 출력에 배치 메트릭 face 주석을 붙일지 설정한다 (기본 꺼짐).
    ///
    /// 켜면 `renderPageSvg` 계열 출력의 각 `<text>`에 `data-metric-font`,
    /// 루트 `<svg>`에 `data-rhwp-metric-fonts`(쉼표 구분 목록)가 붙는다.
    /// 임베드 호스트가 해당 폰트 설치 여부 확인·대체 폰트 자간 보정에 쓴다.
    /// 배치(레이아웃)에는 영향이 없는 뷰 전용 주석이다.
    #[wasm_bindgen(js_name = setAnnotateMetricFont)]
    pub fn set_annotate_metric_font(&mut self, enabled: bool) {
        self.annotate_metric_font = enabled;
    }

    /// [#4709] SVG 메트릭 face 주석 부착 여부를 반환한다.
    #[wasm_bindgen(js_name = getAnnotateMetricFont)]
    pub fn get_annotate_metric_font(&self) -> bool {
        self.annotate_metric_font
    }

    /// 조판부호 표시 여부를 반환한다.
    #[wasm_bindgen(js_name = getShowControlCodes)]
    pub fn get_show_control_codes(&self) -> bool {
        self.show_control_codes
    }

    /// 조판부호 표시 여부를 설정한다 (개체 마커 + 문단부호 포함).
    #[wasm_bindgen(js_name = setShowControlCodes)]
    pub fn set_show_control_codes(&mut self, enabled: bool) {
        self.show_control_codes = enabled;
        self.invalidate_page_tree_cache();
    }

    /// 투명선 표시 여부를 반환한다.
    #[wasm_bindgen(js_name = getShowTransparentBorders)]
    pub fn get_show_transparent_borders(&self) -> bool {
        self.show_transparent_borders
    }

    /// 투명선 표시 여부를 설정한다.
    #[wasm_bindgen(js_name = setShowTransparentBorders)]
    pub fn set_show_transparent_borders(&mut self, enabled: bool) {
        self.show_transparent_borders = enabled;
        self.invalidate_page_tree_cache();
    }

    /// 편집 화면에 그림을 그리는지 반환한다.
    #[wasm_bindgen(js_name = getShowPictures)]
    pub fn get_show_pictures(&self) -> bool {
        self.show_pictures
    }

    /// 한컴 보기 > 그림. 끄면 그림 개체는 회색 파선 자리 상자로, 쪽·셀 배경 그림은 빼고 그린다.
    /// 도형 면을 채운 그림·차트·수식은 그대로다. 인쇄할 때는 켜고 그린다.
    #[wasm_bindgen(js_name = setShowPictures)]
    pub fn set_show_pictures(&mut self, enabled: bool) {
        self.show_pictures = enabled;
        self.invalidate_page_tree_cache();
    }

    /// 편집 화면의 바탕쪽을 흐리게 그릴지 반환한다.
    #[wasm_bindgen(js_name = getDimMasterPages)]
    pub fn get_dim_master_pages(&self) -> bool {
        self.dim_master_pages
    }

    /// 편집 화면(`renderPageToCanvas`)에서 바탕쪽을 흐리게 그릴지 설정한다. 한컴은 편집 화면의
    /// 바탕쪽을 본문보다 흐리게 보이고 미리 보기·인쇄에서는 본래 모양으로 그린다.
    #[wasm_bindgen(js_name = setDimMasterPages)]
    pub fn set_dim_master_pages(&mut self, enabled: bool) {
        self.dim_master_pages = enabled;
    }

    #[wasm_bindgen(js_name = setClipEnabled)]
    pub fn set_clip_enabled(&mut self, enabled: bool) {
        self.clip_enabled = enabled;
        self.invalidate_page_tree_cache();
    }

    /// 디버그 오버레이 표시 여부를 설정한다.
    pub fn set_debug_overlay(&mut self, enabled: bool) {
        self.debug_overlay = enabled;
    }

    /// LINE_SEG vpos-reset 강제 분리 적용 여부를 설정한다.
    /// 변경 시 페이지네이션 결과가 달라지므로 모든 섹션을 재페이지네이션한다.
    pub fn set_respect_vpos_reset(&mut self, enabled: bool) {
        if self.respect_vpos_reset != enabled {
            self.respect_vpos_reset = enabled;
            // 모든 섹션 dirty 마킹 후 즉시 재페이지네이션
            for d in self.core.dirty_sections.iter_mut() {
                *d = true;
            }
            self.invalidate_page_tree_cache();
            self.core.paginate();
        }
    }

    /// 총 페이지 수를 반환한다.
    #[wasm_bindgen(js_name = pageCount)]
    pub fn page_count(&self) -> u32 {
        self.core.page_count()
    }

    /// Release one page's cached render representations without editing the document.
    #[wasm_bindgen(js_name = releasePageCache)]
    pub fn release_page_cache(&self, page_num: u32) {
        self.core.release_page_cache(page_num);
    }

    /// Release the document's render caches; the document remains loaded.
    #[wasm_bindgen(js_name = clearRenderCaches)]
    pub fn clear_render_caches(&self) {
        self.core.clear_render_caches();
    }

    /// Limit retained pages in the render caches. Zero keeps the existing byte budgets only.
    #[wasm_bindgen(js_name = setRenderCacheLimit)]
    pub fn set_render_cache_limit(&self, max_pages: u32) {
        self.core.set_render_cache_limit(max_pages as usize);
    }

    /// 특정 페이지를 SVG 문자열로 렌더링한다.
    #[wasm_bindgen(js_name = renderPageSvg)]
    pub fn render_page_svg(&self, page_num: u32) -> Result<String, JsValue> {
        self.render_page_svg_native(page_num).map_err(|e| e.into())
    }

    /// 명시적인 출력 profile로 특정 페이지를 SVG 문자열로 렌더링한다.
    #[wasm_bindgen(js_name = renderPageSvgWithProfile)]
    pub fn render_page_svg_with_profile(
        &self,
        page_num: u32,
        profile: &str,
    ) -> Result<String, JsValue> {
        let profile = crate::paint::RenderProfile::parse(profile)
            .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
        self.render_page_svg_layer_with_profile_native(page_num, profile)
            .map_err(Into::into)
    }

    /// 특정 페이지를 HTML 문자열로 렌더링한다.
    #[wasm_bindgen(js_name = renderPageHtml)]
    pub fn render_page_html(&self, page_num: u32) -> Result<String, JsValue> {
        self.render_page_html_native(page_num).map_err(|e| e.into())
    }

    /// 특정 페이지를 Canvas 명령 수로 반환한다.
    #[wasm_bindgen(js_name = renderPageCanvas)]
    pub fn render_page_canvas(&self, page_num: u32) -> Result<u32, JsValue> {
        self.render_page_canvas_native(page_num)
            .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = renderPageCanvasLegacy)]
    pub fn render_page_canvas_legacy(&self, page_num: u32) -> Result<u32, JsValue> {
        self.render_page_canvas_legacy_native(page_num)
            .map_err(|e| e.into())
    }

    /// 특정 페이지를 Canvas 2D에 직접 렌더링한다.
    ///
    /// WASM 환경에서만 사용 가능하다. Canvas 크기는 페이지 크기 × scale로 설정된다.
    /// scale이 0 이하이면 1.0으로 처리한다 (하위호환).
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPageToCanvas)]
    pub fn render_page_to_canvas(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
    ) -> Result<(), JsValue> {
        use crate::renderer::layer_renderer::LayerRenderer;
        use crate::renderer::web_canvas::WebCanvasRenderer;

        crate::renderer::image_resolver::with_decoded_handoff(|| {
            let tree = self
                .build_canvas_page_layer_tree_shared_with_profile(
                    page_num,
                    crate::paint::RenderProfile::Screen,
                )
                .map_err(JsValue::from)?;

            let scale = normalize_canvas_scale(tree.page_width, tree.page_height, scale)
                .map_err(JsValue::from_str)?;

            // 캔버스 크기 = 페이지 크기 × scale
            canvas.set_width(scaled_canvas_extent(tree.page_width, scale));
            canvas.set_height(scaled_canvas_extent(tree.page_height, scale));

            let mut renderer = WebCanvasRenderer::new(canvas)?;
            renderer.set_hft_outline_fonts(&self.legacy_font_outlines);
            renderer.show_paragraph_marks = self.show_paragraph_marks;
            renderer.show_control_codes = self.show_control_codes;
            renderer.dim_master_pages = self.dim_master_pages;
            renderer.set_scale(scale);
            if let Err(error) = renderer.render_page(&tree) {
                return Err(renderer
                    .take_browser_images()
                    .unwrap_or_else(|| error.into()));
            }
            Ok(())
        })
    }

    /// Replay the same screen layer tree and Canvas2D operations in a dedicated worker.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderViewportPageToCanvas)]
    pub fn render_viewport_page_to_canvas(
        &self,
        page_num: u32,
        canvas: &web_sys::OffscreenCanvas,
        scale: f64,
    ) -> Result<(), JsValue> {
        self.render_page_to_canvas(
            page_num,
            crate::renderer::web_canvas::shared_canvas_surface(canvas),
            scale,
        )
    }

    /// Supply a browser-decoded image for worker Canvas2D, or release its decoded storage.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = supplyViewportImage)]
    pub fn supply_viewport_image(
        &self,
        key: &str,
        canvas: Option<web_sys::OffscreenCanvas>,
    ) -> Result<(), JsValue> {
        crate::renderer::web_canvas::supply_viewport_image(key, canvas)
    }

    /// 같은 preview의 paint 자원 준비에 필요한 트리. 일반 쪽 캐시는 변경하지 않는다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = getHeaderFooterEditPreviewLayerTree)]
    pub fn get_header_footer_edit_preview_layer_tree(
        &self,
        page_num: u32,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
    ) -> Result<String, JsValue> {
        let tree = self
            .shared_header_footer_edit_preview_tree(
                page_num,
                section_idx as usize,
                is_header,
                apply_to,
            )
            .map_err(JsValue::from)?;
        let mut builder = crate::paint::LayerBuilder::new(crate::paint::RenderProfile::Screen);
        Ok(builder.build(&tree).to_json())
    }

    /// 구역 첫 페이지에 요청한 머리말/꼬리말 정의를 가상 투영해 Canvas 2D로 렌더링한다.
    ///
    /// 일반 page tree cache와 pagination active target은 바꾸지 않는다. Studio는 결과 canvas를
    /// 머리말/꼬리말 밴드에만 clip해 편집 중 비인쇄 overlay로 사용한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderHeaderFooterEditPreviewToCanvas)]
    pub fn render_header_footer_edit_preview_to_canvas(
        &self,
        page_num: u32,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        canvas: &HtmlCanvasElement,
        scale: f64,
    ) -> Result<(), JsValue> {
        use crate::renderer::web_canvas::WebCanvasRenderer;

        let tree = self
            .shared_header_footer_edit_preview_tree(
                page_num,
                section_idx as usize,
                is_header,
                apply_to,
            )
            .map_err(JsValue::from)?;
        let scale = normalize_canvas_scale(tree.root.bbox.width, tree.root.bbox.height, scale)
            .map_err(JsValue::from_str)?;

        canvas.set_width(scaled_canvas_extent(tree.root.bbox.width, scale));
        canvas.set_height(scaled_canvas_extent(tree.root.bbox.height, scale));

        let mut renderer = WebCanvasRenderer::new(canvas)?;
        renderer.set_hft_outline_fonts(&self.legacy_font_outlines);
        renderer.show_paragraph_marks = self.show_paragraph_marks;
        renderer.show_control_codes = self.show_control_codes;
        renderer.set_scale(scale);
        renderer.render_tree(&tree);
        Ok(())
    }

    /// 다층 레이어 필터를 적용한 Canvas 렌더링 (Task #516, Stage 5.2).
    ///
    /// `layer_kind`:
    /// - `"all"` → 모든 PaintOp 렌더 (기본 `renderPageToCanvas` 와 동일)
    /// - `"background"` → page background layer
    /// - `"flow"` → 본문 layer (BehindText / InFrontOfText plane 제외)
    /// - `"flow-dynamic"` → 본문 layer 중 Image/RawSvg 제외
    /// - `"flow-static"` → page background + 본문 Image/RawSvg layer
    /// - `"behind"` → BehindText overlay layer
    /// - `"front"` → InFrontOfText overlay layer
    ///
    /// 본문 Canvas 와 overlay 컨테이너를 분리하는 다층 layer 아키텍처에서 사용.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPageToCanvasFiltered)]
    pub fn render_page_to_canvas_filtered(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
        layer_kind: &str,
    ) -> Result<(), JsValue> {
        self.render_page_to_canvas_filtered_with_profile(
            page_num, canvas, scale, layer_kind, "screen",
        )
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPageToCanvasFilteredWithProfile)]
    pub fn render_page_to_canvas_filtered_with_profile(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
        layer_kind: &str,
        profile: &str,
    ) -> Result<(), JsValue> {
        render_patch_boundary::render_page_to_canvas_filtered_with_profile(
            self, page_num, canvas, scale, layer_kind, profile,
        )
    }

    /// Explicit Canvas2D outline preview with actual selection diagnostics.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPageToCanvasStrictOutlineWithProfile)]
    pub fn render_page_to_canvas_strict_outline_with_profile(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
        profile: &str,
    ) -> Result<String, JsValue> {
        render_patch_boundary::render_page_to_canvas_strict_outline_with_profile(
            self, page_num, canvas, scale, profile,
        )
    }

    /// [#3137 Stage 4] 기존 Canvas의 page-space 일부만 다시 재생한다.
    ///
    /// Canvas 크기와 나머지 픽셀은 유지한다. 호출 조건이나 크기가 맞지 않으면 오류를
    /// 반환하며 Studio는 기존 full-page repaint로 폴백한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPagePatchToCanvasFilteredWithProfile)]
    #[allow(clippy::too_many_arguments)]
    pub fn render_page_patch_to_canvas_filtered_with_profile(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
        layer_kind: &str,
        profile: &str,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<(), JsValue> {
        use crate::renderer::render_tree::BoundingBox;

        render_patch_boundary::render_page_patch_to_canvas_filtered_with_profile(
            self,
            page_num,
            canvas,
            scale,
            layer_kind,
            profile,
            BoundingBox::new(x, y, width, height),
        )
    }

    /// 특정 페이지를 기존 PageRenderTree 경로로 Canvas 2D에 직접 렌더링한다.
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen(js_name = renderPageToCanvasLegacy)]
    pub fn render_page_to_canvas_legacy(
        &self,
        page_num: u32,
        canvas: &HtmlCanvasElement,
        scale: f64,
    ) -> Result<(), JsValue> {
        use crate::renderer::web_canvas::WebCanvasRenderer;

        let tree = self
            .shared_page_tree_cached(page_num)
            .map_err(JsValue::from)?;

        let scale = normalize_canvas_scale(tree.root.bbox.width, tree.root.bbox.height, scale)
            .map_err(JsValue::from_str)?;

        // 캔버스 크기 = 페이지 크기 × scale
        canvas.set_width(scaled_canvas_extent(tree.root.bbox.width, scale));
        canvas.set_height(scaled_canvas_extent(tree.root.bbox.height, scale));

        let mut renderer = WebCanvasRenderer::new(canvas)?;
        renderer.set_hft_outline_fonts(&self.legacy_font_outlines);
        renderer.show_paragraph_marks = self.show_paragraph_marks;
        renderer.show_control_codes = self.show_control_codes;
        renderer.set_scale(scale);
        renderer.render_tree(&tree);
        Ok(())
    }

    /// 페이지 렌더 트리를 JSON 문자열로 반환한다.
    #[wasm_bindgen(js_name = getPageRenderTree)]
    pub fn get_page_render_tree(&self, page_num: u32) -> Result<String, JsValue> {
        self.with_page_tree_cached(page_num, |tree| Ok(tree.root.to_json()))
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 페이지 레이어 트리를 JSON 문자열로 반환한다.
    ///
    /// screen profile 기본값이므로 `getPageLayerTreeWithProfile` 로 위임한다 — 같은 핫패치
    /// 경계를 지나야 한다. PageRenderer 가 좁은 질의를 못 쓸 때 되돌아오는 경로다.
    #[wasm_bindgen(js_name = getPageLayerTree)]
    pub fn get_page_layer_tree(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_page_layer_tree_with_profile(page_num, "screen", Some(false), Some(false))
    }

    /// 페이지 레이어 트리를 profile 별로 반환한다.
    ///
    /// [Task #3315] `omit_image_bytes` 를 `true` 로 주면 `sourceImageKey`를 낼 수 있는 그림만
    /// base64를 생략하고, 바이트는 `getSourceImageBytes(key)`로 따로 받는다. 키 없는 합성 그림은
    /// 소비자가 되찾을 방법이 없으므로 같은 `byKey` 요청에서도 인라인 base64를 유지한다.
    /// [Task #4969] 네 번째 `omit_font_bytes`를 `true`로 주면 exact font metadata/key는
    /// 유지하고 `resources.fontBlobs` payload만 생략한다. 바이트는
    /// `getSourceFontBytes(key)`로 현재 document generation에서 따로 받는다.
    /// 인자를 생략하면(`undefined`) 그림 payload는 inline으로 유지하지만, schema minor 21과
    /// 최상위 `imageBytes:"inline"` 메타데이터가 있으므로 JSON 전체의 byte identity는 보장하지 않는다.
    #[wasm_bindgen(js_name = getPageLayerTreeWithProfile)]
    pub fn get_page_layer_tree_with_profile(
        &self,
        page_num: u32,
        profile: &str,
        omit_image_bytes: Option<bool>,
        omit_font_bytes: Option<bool>,
    ) -> Result<String, JsValue> {
        let omit_image_bytes = omit_image_bytes.unwrap_or(false);
        let omit_font_bytes = omit_font_bytes.unwrap_or(false);
        render_patch_boundary::get_page_layer_tree_with_profile(
            self,
            page_num,
            profile,
            omit_image_bytes,
            omit_font_bytes,
        )
    }

    /// 지금 컴파일되어 있는 렌더 코드의 식별자. 값이 바뀌면 코드가 교체된 것이다.
    ///
    /// 소비자는 이 문자열을 해석하지 않고 이전 값과 비교만 한다. 오늘 그 값을 바꾸는 것은
    /// Subsecond 핫패치뿐이지만, 이름은 그 사실이 아니라 소비자가 알아야 하는 것을 말한다 —
    /// 벤더가 바뀌어도 "렌더 코드의 리비전"이라는 질문은 그대로다 (#4580). 벤더를 아는 곳은
    /// 몸통이 부르는 `render_patch_boundary` 하나다.
    ///
    /// 값은 경계 목록(`render_patch_boundary`)에서 바로 나오므로 경계를 더할 때 여기를 같이 고칠
    /// 일이 없다 — 리비전이 경계 하나를 놓쳐 재도색이 안 도는 구멍이 생기지 않는다.
    ///
    /// 아래 재구성과 **한 쌍이다.** 리비전이 바뀐 것을 보고 재구성을 부르는 것이 TS 계약
    /// (`rhwp-studio/src/core/subsecond-runtime.ts`)이므로 한쪽만 있는 빌드는 그 계약을 반만
    /// 만족한다. 그래서 게이트도 둘이 같아야 한다 — 이 함수의 몸통이 wasm32 전용 경계를
    /// 가리키므로 `wasm32` 가 조건에 들어가고, 짝인 재구성도 같은 조건을 쓴다.
    #[cfg(all(feature = "subsecond-dev", target_arch = "wasm32"))]
    #[wasm_bindgen(js_name = getRenderCodeRevision)]
    pub fn get_render_code_revision(&self) -> String {
        render_patch_boundary::patch_revision()
    }

    /// 바이트는 그대로인데 화면용으로 파생해 둔 것이 더는 원본과 대응하지 않을 때 다시 만든다.
    ///
    /// 몸통에 벤더는 없다 — `DocumentCore::rebuild_derived_state` 를 그대로 위임하고, 그 연산
    /// 자체는 렌더 코드 교체 말고도 쓰일 수 있는 것이다. studio 가 같은 사건을 부르는 말도
    /// `document-view-changed`("바이트는 안 바뀌었고 화면용으로 파생한 것이 바뀌었다")다.
    /// 그래서 이름을 벤더가 아니라 그 어휘에 맞춘다 (#4580).
    ///
    /// `&mut self` 여야 한다. 페이지 트리 캐시만 비우면 다시 그리는 값은 새 코드가 내지만
    /// 그 값을 앉히는 페이지 박스와 문단 조합은 `pagination`·`composed`·측정 캐시에 남은
    /// 패치 이전 코드의 결과라, 소스의 어느 버전에도 대응하지 않는 화면이 나온다 (#4576).
    /// 그 셋은 모두 `&mut self` 를 요구하므로 `&self` 로는 계약 자체를 표현할 수 없다.
    ///
    /// 위 리비전 조회와 짝이라 게이트도 같다. 네이티브에는 호출부가 하나도 없다 — 몸통은
    /// 타깃과 무관하지만, 이 export 를 부르는 계약 자체가 브라우저의 것이다 (#4580).
    #[cfg(all(feature = "subsecond-dev", target_arch = "wasm32"))]
    #[wasm_bindgen(js_name = rebuildDerivedState)]
    pub fn rebuild_derived_state(&mut self) {
        self.core.rebuild_derived_state();
    }

    /// 문서가 선언한 실제 프로그램 후보와 현재 환경을 호스트에 전달한다.
    #[wasm_bindgen(js_name = getDocumentFontSelectionPlan)]
    pub fn get_document_font_selection_plan(&self) -> String {
        self.core.get_document_font_selection_plan()
    }

    /// 실제 공급된 프로그램으로 측정·표시의 공통 환경을 계산한다.
    #[wasm_bindgen(js_name = buildFontEnvironmentFromAvailablePrograms)]
    pub fn build_font_environment_from_available_programs(
        &self,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .build_font_environment_from_available_programs(json)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 명시적인 조판·표시 글꼴 환경을 설정한다. None이면 기본 환경으로 돌아간다.
    #[wasm_bindgen(js_name = setFontEnvironment)]
    pub fn set_font_environment_json(&mut self, json: Option<String>) -> Result<bool, JsValue> {
        let environment = json
            .as_deref()
            .map(crate::renderer::font_environment::FontEnvironment::from_json)
            .transpose()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.core
            .set_font_environment(environment)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 인쇄 작업 문맥을 선택한다. 일반 화면과 원본 문서에는 반영하지 않는다.
    #[wasm_bindgen(js_name = setPrintJobContext)]
    pub fn set_print_job_context_json(&mut self, json: Option<String>) -> Result<(), JsValue> {
        let context = json
            .as_deref()
            .map(crate::document_core::PrintJobContext::from_json)
            .transpose()
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.core.set_print_job_context(context);
        Ok(())
    }

    /// CanvasKit direct replay 정책 진단을 JSON 문자열로 반환한다.
    ///
    /// `mode` 는 `"default"` 또는 `"compat"` 를 받는다. 빈 문자열은 `"default"` 로 처리한다.
    /// 현재 두 mode 모두 hidden Canvas2D overlay 없이 direct replay required 정책을 따른다.
    /// `compat` 는 API/URL 호환성과 이후 보수적인 direct replay 튜닝을 위해 남겨 둔 선택지다.
    #[wasm_bindgen(js_name = getCanvasKitReplayPlan)]
    pub fn get_canvaskit_replay_plan(&self, page_num: u32, mode: &str) -> Result<String, JsValue> {
        self.get_canvaskit_replay_plan_native(page_num, mode)
            .map_err(|e| e.into())
    }

    /// 페이지의 bounded layout font decision trace를 JSON으로 반환한다 (#4961).
    #[wasm_bindgen(js_name = getFontDecisionTrace)]
    pub fn get_font_decision_trace(
        &self,
        page_num: u32,
        options_json: &str,
    ) -> Result<String, JsValue> {
        self.get_font_decision_trace_native(page_num, options_json)
            .map_err(Into::into)
    }

    /// 화면으로 보낼 한 쪽의 실제 paint가 소비하는 글꼴 목록.
    #[wasm_bindgen(js_name = getViewportPageFontFamilies)]
    pub fn get_viewport_page_font_families(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_viewport_page_font_families_native(page_num)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = getCanvasKitReplayPlanWithProfile)]
    pub fn get_canvaskit_replay_plan_with_profile(
        &self,
        page_num: u32,
        mode: &str,
        profile: &str,
    ) -> Result<String, JsValue> {
        let profile = crate::paint::RenderProfile::parse(profile)
            .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
        self.get_canvaskit_replay_plan_with_profile_native(page_num, mode, profile)
            .map_err(|error| error.into())
    }

    /// 문서 전체의 bounded CanvasKit direct replay capability를 compact JSON으로 반환한다.
    #[wasm_bindgen(js_name = getCanvasKitDocumentPreflight)]
    pub fn get_canvaskit_document_preflight(
        &self,
        mode: &str,
        profile: &str,
    ) -> Result<String, JsValue> {
        let profile = crate::paint::RenderProfile::parse(profile)
            .ok_or_else(|| JsValue::from_str(&format!("unsupported render profile: {profile}")))?;
        self.get_canvaskit_document_preflight_native(mode, profile)
            .map_err(|error| error.into())
    }

    /// 페이지 overlay 이미지 정보만 JSON 문자열로 반환한다.
    #[wasm_bindgen(js_name = getPageOverlayImages)]
    pub fn get_page_overlay_images(&self, page_num: u32) -> Result<String, JsValue> {
        render_patch_boundary::get_page_overlay_images(self, page_num)
    }

    #[wasm_bindgen(js_name = getCanvasPageOverlayImages)]
    pub fn get_canvas_page_overlay_images(&self, page_num: u32) -> Result<String, JsValue> {
        render_patch_boundary::get_canvas_page_overlay_images(self, page_num)
    }

    /// 페이지가 그리는 그림들의 신원 키만 작은 JSON 으로 반환한다 (Task #3315).
    #[wasm_bindgen(js_name = getPageSourceImageKeys)]
    pub fn get_page_source_image_keys(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_page_source_image_keys_native(page_num)
            .map_err(|e| e.into())
    }

    /// 본문(flow) 그림의 배치 정보만 작은 JSON 으로 반환한다 (Task #3315).
    ///
    /// 전체 레이어 트리를 받아 flow 그림을 걸러내던 studio 경로를 대체한다. 바이트는 빠져
    /// 있고 `sourceImageKey` 로 `getSourceImageBytes` 를 부르면 된다.
    #[wasm_bindgen(js_name = getPageFlowImageOps)]
    pub fn get_page_flow_image_ops(&self, page_num: u32) -> Result<String, JsValue> {
        render_patch_boundary::get_page_flow_image_ops(self, page_num)
    }

    #[wasm_bindgen(js_name = getCanvasPageFlowImageOps)]
    pub fn get_canvas_page_flow_image_ops(&self, page_num: u32) -> Result<String, JsValue> {
        render_patch_boundary::get_canvas_page_flow_image_ops(self, page_num)
    }

    /// 그림 신원 키로 바이트를 Uint8Array 로 반환한다 (Task #3315).
    ///
    /// `getPageLayerTreeWithProfile(page, profile, true)` 로 base64 를 생략했을 때 바이트를
    /// 받는 경로다. mime 은 레이어 트리의 그림 op 이 계속 싣고 있으므로 여기서 되풀이하지
    /// 않는다.
    ///
    /// 키를 풀 수 없으면 던진다 — 세대가 바뀐 낡은 키이거나 없는 그림이다. 호출부는 잡아서
    /// 레이어 트리를 다시 받는 쪽으로 되돌아가면 된다.
    #[wasm_bindgen(js_name = getSourceImageBytes)]
    pub fn get_source_image_bytes(&self, key: &str) -> Result<Vec<u8>, JsValue> {
        match self.get_source_image_bytes_native(key) {
            Some((_mime, bytes)) => Ok(bytes),
            None => Err(JsValue::from_str(&format!(
                "unresolvable source image key: {key}"
            ))),
        }
    }

    /// Portable font resource key로 exact source bytes를 Uint8Array로 반환한다 (Task #4969).
    ///
    /// `getPageLayerTreeWithProfile(page, profile, imageMode, true)`의 opt-in 경로다.
    /// key가 현재 document generation의 registry source와 정확히 일치하지 않으면 던진다.
    #[wasm_bindgen(js_name = getSourceFontBytes)]
    pub fn get_source_font_bytes(&self, key: &str) -> Result<Vec<u8>, JsValue> {
        self.get_source_font_bytes_native(key)
            .ok_or_else(|| JsValue::from_str(&format!("unresolvable source font key: {key}")))
    }

    /// 페이지 정보를 JSON 문자열로 반환한다.
    #[wasm_bindgen(js_name = getPageInfo)]
    pub fn get_page_info(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_page_info_native(page_num).map_err(|e| e.into())
    }

    /// 모든 쪽의 정보를 문서 순서의 JSON 배열로 반환한다.
    #[wasm_bindgen(js_name = getAllPageInfo)]
    pub fn get_all_page_info(&self) -> String {
        self.get_all_page_info_native()
    }

    /// 구역의 용지 설정(PageDef)을 HWPUNIT 원본값으로 반환한다.
    #[wasm_bindgen(js_name = getPageDef)]
    pub fn get_page_def(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_page_def_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 구역의 용지 설정(PageDef)을 변경하고 재페이지네이션한다.
    #[wasm_bindgen(js_name = setPageDef)]
    pub fn set_page_def(&mut self, section_idx: u32, json: &str) -> Result<String, JsValue> {
        self.set_page_def_native(section_idx as usize, json)
            .map_err(|e| e.into())
    }

    /// 구역 정의(SectionDef)를 JSON으로 반환한다.
    #[wasm_bindgen(js_name = getSectionDef)]
    pub fn get_section_def(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_section_def_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 구역 정의(SectionDef)를 변경하고 재페이지네이션한다.
    ///
    /// 원고지 키: `lineGrid`·`charGrid`(줄·글자 격자, HWPUNIT, 0은 끔), `wonggojiFormat`(원고지 정서법).
    /// 셋이 모두 켜진 구역은 글 문단을 칸에 맞춰 다시 짠다.
    #[wasm_bindgen(js_name = setSectionDef)]
    pub fn set_section_def(&mut self, section_idx: u32, json: &str) -> Result<String, JsValue> {
        self.set_section_def_native(section_idx as usize, json)
            .map_err(|e| e.into())
    }

    /// 모든 구역의 SectionDef를 일괄 변경하고 재페이지네이션한다.
    #[wasm_bindgen(js_name = setSectionDefAll)]
    pub fn set_section_def_all(&mut self, json: &str) -> Result<String, JsValue> {
        self.set_section_def_all_native(json).map_err(|e| e.into())
    }

    /// 구역의 쪽 테두리/배경 설정을 JSON으로 반환한다.
    #[wasm_bindgen(js_name = getPageBorderFill)]
    pub fn get_page_border_fill(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_page_border_fill_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 구역의 쪽 테두리/배경 설정을 변경하고 재페이지네이션한다.
    #[wasm_bindgen(js_name = setPageBorderFill)]
    pub fn set_page_border_fill(
        &mut self,
        section_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.set_page_border_fill_native(section_idx as usize, json)
            .map_err(|e| e.into())
    }

    /// 현재 구역의 다단 설정을 JSON으로 반환한다.
    #[wasm_bindgen(js_name = getColumnDef)]
    pub fn get_column_def(&self, section_idx: u32) -> Result<String, JsValue> {
        let sec = self
            .core
            .document
            .sections
            .get(section_idx as usize)
            .ok_or_else(|| JsValue::from_str("구역 인덱스 범위 초과"))?;
        let col_def = HwpDocument::find_initial_column_def(&sec.paragraphs);
        let col_type = match col_def.column_type {
            crate::model::page::ColumnType::Normal => 0,
            crate::model::page::ColumnType::Distribute => 1,
            crate::model::page::ColumnType::Parallel => 2,
        };
        Ok(format!(
            "{{\"columnCount\":{},\"columnType\":{},\"sameWidth\":{},\"spacing\":{}}}",
            col_def.column_count, col_type, col_def.same_width, col_def.spacing,
        ))
    }

    /// 문서 정보를 JSON 문자열로 반환한다.
    #[wasm_bindgen(js_name = getDocumentInfo)]
    pub fn get_document_info(&self) -> String {
        self.core.get_document_info()
    }

    /// 특정 페이지의 텍스트 레이아웃 정보를 JSON 문자열로 반환한다.
    ///
    /// 각 TextRun의 위치, 모델 `text`, 모델 경계 `charX`와 `charStart`를 포함한다.
    /// 표시 치환이 있는 런에는 `displayText`와 `displayCharX`가 추가된다.
    /// 두 X 배열은 런 원점 기준 Unicode scalar 경계(N+1개)이며,
    /// 표시 인덱스는 선택·커서·편집 오프셋으로 사용할 수 없다 (#7909).
    #[wasm_bindgen(js_name = getPageTextLayout)]
    pub fn get_page_text_layout(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_page_text_layout_native(page_num)
            .map_err(|e| e.into())
    }

    /// 컨트롤(표, 이미지 등) 레이아웃 정보를 반환한다.
    #[wasm_bindgen(js_name = getPageControlLayout)]
    pub fn get_page_control_layout(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_page_control_layout_native(page_num)
            .map_err(|e| e.into())
    }

    /// DPI를 설정한다.
    #[wasm_bindgen(js_name = setDpi)]
    pub fn set_dpi(&mut self, dpi: f64) {
        self.core.set_dpi(dpi);
    }

    /// 파일 이름을 설정한다 (머리말/꼬리말 필드 치환용).
    #[wasm_bindgen(js_name = setFileName)]
    pub fn set_file_name(&mut self, name: &str) {
        if self.core.file_name != name {
            self.core.file_name = name.to_string();
            self.core.invalidate_page_tree_cache();
        }
    }

    /// 현재 DPI를 반환한다.
    #[wasm_bindgen(js_name = getDpi)]
    pub fn get_dpi(&self) -> f64 {
        self.dpi
    }

    /// 대체 폰트 경로를 설정한다.
    #[wasm_bindgen(js_name = setFallbackFont)]
    pub fn set_fallback_font(&mut self, path: &str) {
        self.fallback_font = path.to_string();
    }

    /// 현재 대체 폰트 경로를 반환한다.
    #[wasm_bindgen(js_name = getFallbackFont)]
    pub fn get_fallback_font(&self) -> String {
        self.fallback_font.clone()
    }

    /// 문단에 텍스트를 삽입한다.
    ///
    /// 삽입 후 구역을 재구성하고 재페이지네이션한다.
    /// 반환값: JSON `{"ok":true,"charOffset":<new_offset>}`
    #[wasm_bindgen(js_name = insertText)]
    pub fn insert_text(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 논리적 오프셋으로 텍스트를 삽입한다.
    ///
    /// logical_offset: 텍스트 문자 + 인라인 컨트롤을 각각 1로 세는 위치.
    /// 예: "abc[표]XYZ" → a(0) b(1) c(2) [표](3) X(4) Y(5) Z(6)
    /// logical_offset=4이면 표 뒤의 X 앞에 삽입.
    /// 반환값: JSON `{"ok":true,"logicalOffset":<new_logical_offset>}`
    #[wasm_bindgen(js_name = insertTextLogical)]
    pub fn insert_text_logical(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        logical_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        let sec = section_idx as usize;
        let pi = para_idx as usize;
        if sec >= self.document.sections.len() || pi >= self.document.sections[sec].paragraphs.len()
        {
            return Err(JsValue::from_str("인덱스 범위 초과"));
        }
        let (text_offset, after_control) = crate::document_core::helpers::logical_to_text_offset(
            &self.document.sections[sec].paragraphs[pi],
            logical_offset as usize,
        );
        self.insert_text_at_caret_native(sec, pi, text_offset, after_control, text)?;
        // 삽입 후 논리적 오프셋 반환
        let new_text_offset = text_offset + text.chars().count();
        let new_logical = crate::document_core::helpers::text_to_logical_offset(
            &self.document.sections[sec].paragraphs[pi],
            new_text_offset,
        );
        Ok(format!("{{\"ok\":true,\"logicalOffset\":{}}}", new_logical))
    }

    /// 문단의 논리적 길이를 반환한다 (텍스트 문자 + 인라인 컨트롤 수).
    #[wasm_bindgen(js_name = getLogicalLength)]
    pub fn get_logical_length(&self, section_idx: u32, para_idx: u32) -> Result<u32, JsValue> {
        let sec = section_idx as usize;
        let pi = para_idx as usize;
        if sec >= self.document.sections.len() || pi >= self.document.sections[sec].paragraphs.len()
        {
            return Err(JsValue::from_str("인덱스 범위 초과"));
        }
        Ok(crate::document_core::helpers::logical_paragraph_length(
            &self.document.sections[sec].paragraphs[pi],
        ) as u32)
    }

    /// 논리적 오프셋 → 텍스트 오프셋 변환.
    #[wasm_bindgen(js_name = logicalToTextOffset)]
    pub fn logical_to_text_offset(
        &self,
        section_idx: u32,
        para_idx: u32,
        logical_offset: u32,
    ) -> Result<u32, JsValue> {
        let sec = section_idx as usize;
        let pi = para_idx as usize;
        if sec >= self.document.sections.len() || pi >= self.document.sections[sec].paragraphs.len()
        {
            return Err(JsValue::from_str("인덱스 범위 초과"));
        }
        let (text_offset, _) = crate::document_core::helpers::logical_to_text_offset(
            &self.document.sections[sec].paragraphs[pi],
            logical_offset as usize,
        );
        Ok(text_offset as u32)
    }

    /// 텍스트 오프셋 → 논리적 오프셋 변환.
    #[wasm_bindgen(js_name = textToLogicalOffset)]
    pub fn text_to_logical_offset(
        &self,
        section_idx: u32,
        para_idx: u32,
        text_offset: u32,
    ) -> Result<u32, JsValue> {
        let sec = section_idx as usize;
        let pi = para_idx as usize;
        if sec >= self.document.sections.len() || pi >= self.document.sections[sec].paragraphs.len()
        {
            return Err(JsValue::from_str("인덱스 범위 초과"));
        }
        Ok(crate::document_core::helpers::text_to_logical_offset(
            &self.document.sections[sec].paragraphs[pi],
            text_offset as usize,
        ) as u32)
    }

    /// 문단에서 텍스트를 삭제한다.
    ///
    /// 삭제 후 구역을 재구성하고 재페이지네이션한다.
    /// 반환값: JSON `{"ok":true,"charOffset":<offset_after_delete>}`
    #[wasm_bindgen(js_name = deleteText)]
    pub fn delete_text(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.delete_text_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = replaceBodyTextLocal)]
    pub fn replace_body_text_local(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        delete_count: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.replace_body_text_local_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            delete_count as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부 문단에 텍스트를 삽입한다.
    ///
    /// 반환값: JSON `{"ok":true,"charOffset":<new_offset>}`
    #[wasm_bindgen(js_name = insertTextInCell)]
    pub fn insert_text_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부 문단에 텍스트를 삽입하되 전체 페이지네이션은 호출자가 지연한다.
    ///
    /// Studio의 page-local 단일 입력처럼 현재 페이지를 먼저 갱신하고 idle 시점에
    /// 전체 페이지네이션을 한 번만 수행하는 경로에서 사용한다.
    /// 결과 JSON은 `charOffset`과 상대 cell-flow 변화 신호 `cellFlowChanged`를 포함한다.
    #[wasm_bindgen(js_name = insertTextInCellDeferredPagination)]
    pub fn insert_text_in_cell_deferred_pagination(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_in_cell_native_deferred_pagination(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부 문단에서 텍스트를 삭제하되 전체 페이지네이션은 호출자가 지연한다.
    ///
    /// 결과 JSON은 `charOffset`과 상대 cell-flow 변화 신호 `cellFlowChanged`를 포함한다.
    #[wasm_bindgen(js_name = deleteTextInCellDeferredPagination)]
    pub fn delete_text_in_cell_deferred_pagination(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.delete_text_in_cell_native_deferred_pagination(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부의 짧은 IME 조합 문자열을 원자적으로 교체하고 전체 페이지네이션은 지연한다.
    #[wasm_bindgen(js_name = replaceTextInCellDeferredPagination)]
    pub fn replace_text_in_cell_deferred_pagination(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        delete_count: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.replace_text_in_cell_native_deferred_pagination(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            delete_count as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 대형 표 continuation shadow job을 시작한다. 공개 페이지는 완료 전까지 유지된다.
    #[wasm_bindgen(js_name = beginDeferredPagination)]
    pub fn begin_deferred_pagination(&mut self, fragment_budget: u32) -> Result<String, JsValue> {
        Ok(deferred_pagination_result_json(
            self.core
                .begin_deferred_pagination((fragment_budget as usize).max(1)),
        ))
    }

    /// 대형 표 continuation을 fragment budget만큼 전진한다.
    #[wasm_bindgen(js_name = stepDeferredPagination)]
    pub fn step_deferred_pagination(&mut self, fragment_budget: u32) -> Result<String, JsValue> {
        Ok(deferred_pagination_result_json(
            self.core
                .step_deferred_pagination((fragment_budget as usize).max(1)),
        ))
    }

    #[wasm_bindgen(js_name = cancelDeferredPagination)]
    pub fn cancel_deferred_pagination(&mut self) -> bool {
        self.core.cancel_deferred_pagination()
    }

    /// 지연된 페이지네이션을 동기 barrier로 flush하고 최신 페이지 수를 반환한다.
    #[wasm_bindgen(js_name = flushDeferredPagination)]
    pub fn flush_deferred_pagination(&mut self) -> Result<String, JsValue> {
        Ok(deferred_pagination_result_json(
            self.core.flush_deferred_pagination(),
        ))
    }

    /// `insertTextInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, text: string }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = insertTextInCellEx)]
    pub fn insert_text_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.insert_text_in_cell_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.offset()?,
            options.text("text")?,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부 문단에서 텍스트를 삭제한다.
    ///
    /// 반환값: JSON `{"ok":true,"charOffset":<offset_after_delete>}`
    #[wasm_bindgen(js_name = deleteTextInCell)]
    pub fn delete_text_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.delete_text_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// `deleteTextInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, count }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = deleteTextInCellEx)]
    pub fn delete_text_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.delete_text_in_cell_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.offset()?,
            options.index("count")?,
        )
        .map_err(|e| e.into())
    }

    /// 셀 내부 문단을 분할한다 (셀 내 Enter 키).
    ///
    /// 반환값: JSON `{"ok":true,"cellParaIndex":<new_idx>,"charOffset":0}`
    ///
    /// `removed_para_meta` 는 병합 undo 가 되돌려주는 값이다 — 본문 `splitParagraph`
    /// 와 같은 규약이다 (Task #2342).
    #[wasm_bindgen(js_name = splitParagraphInCell)]
    pub fn split_paragraph_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        removed_para_meta: Option<String>,
    ) -> Result<String, JsValue> {
        self.split_paragraph_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            parse_removed_para_meta(removed_para_meta)?,
        )
        .map_err(|e| e.into())
    }

    /// 셀 내부 문단을 이전 문단에 병합한다 (셀 내 Backspace at start).
    ///
    /// 반환값: JSON `{"ok":true,"cellParaIndex":<prev_idx>,"charOffset":<merge_point>}`
    #[wasm_bindgen(js_name = mergeParagraphInCell)]
    pub fn merge_paragraph_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.merge_paragraph_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    // ─── 중첩 표 path 기반 편집 API ──────────────────────────

    #[wasm_bindgen(js_name = insertTextInCellByPath)]
    pub fn insert_text_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_text_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// Studio의 커서 좌표는 인라인 개체도 한 자리로 센다. 문자 범위 API와 구별한다.
    #[wasm_bindgen(js_name = replaceTextAtCellCaretByPath)]
    pub fn replace_text_at_cell_caret_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        offset: u32,
        count: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.replace_text_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            offset as usize,
            count as usize,
            text,
            true,
        )
        .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = getTextAtCellCaretByPath)]
    pub fn get_text_at_cell_caret_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        let (start, length, _) = self.cell_caret_text_range(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            offset as usize,
            count as usize,
        )?;
        self.get_text_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start,
            length,
        )
        .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = deleteTextInCellByPath)]
    pub fn delete_text_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.delete_text_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = deleteRangeInCellByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn delete_range_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_para: u32,
        start_offset: u32,
        end_para: u32,
        end_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.delete_range_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_para as usize,
            start_offset as usize,
            end_para as usize,
            end_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 선택 삭제의 논리 캐럿 축 (글자와 인라인 개체를 한 칸씩 센다).
    #[wasm_bindgen(js_name = deleteRangeInCellByPathLogical)]
    #[allow(clippy::too_many_arguments)]
    pub fn delete_range_in_cell_by_path_logical(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_para: u32,
        start_offset: u32,
        end_para: u32,
        end_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.delete_range_in_cell_by_path_logical_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_para as usize,
            start_offset as usize,
            end_para as usize,
            end_offset as usize,
        )
        .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = splitParagraphInCellByPath)]
    pub fn split_paragraph_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        removed_para_meta: Option<String>,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.split_paragraph_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            parse_removed_para_meta(removed_para_meta)?,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = mergeParagraphInCellByPath)]
    pub fn merge_paragraph_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.merge_paragraph_in_cell_by_path(section_idx as usize, parent_para_idx as usize, &path)
            .map_err(|e| e.into())
    }

    /// 경로 기반: 셀/글상자 문단의 글자를 반환한다 (중첩 표/글상자 지원).
    ///
    /// `path_json`: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]` — 본문 문단
    /// `parent_para_idx`에서 시작해 바깥부터 한 단계씩 적는다. 마지막 단계가 읽을 칸과 칸 문단이다.
    /// 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = getTextInCellByPath)]
    pub fn get_text_in_cell_by_path_api(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_text_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    // ─── 머리말/꼬리말 API ──────────────────────────────────

    /// 머리말/꼬리말 조회
    ///
    /// 반환: JSON `{"ok":true,"exists":true/false,...}`
    #[wasm_bindgen(js_name = getHeaderFooter)]
    pub fn get_header_footer(
        &self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
    ) -> Result<String, JsValue> {
        self.get_header_footer_native(section_idx as usize, is_header, apply_to)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 생성 (빈 문단 1개 포함)
    ///
    /// 반환: JSON `{"ok":true,"kind":"header/footer","applyTo":N,...}`
    #[wasm_bindgen(js_name = createHeaderFooter)]
    pub fn create_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
    ) -> Result<String, JsValue> {
        self.create_header_footer_native(section_idx as usize, is_header, apply_to)
            .map_err(|e| e.into())
    }

    /// 바탕쪽(양 쪽·짝수 쪽·홀수 쪽) 생성 — 빈 문단 1개 포함.
    ///
    /// options: `{"applyTo":0|1|2}`. 반환: `{"ok":true,"applyTo":16+n}`.
    /// 바탕쪽 문단은 머리말·꼬리말 편집 API에 그 `applyTo`(16 + 바탕쪽 번호)를 주어 편집한다.
    #[wasm_bindgen(js_name = createMasterPage)]
    pub fn create_master_page(
        &mut self,
        section_idx: u32,
        options_json: &str,
    ) -> Result<String, JsValue> {
        self.create_master_page_native(section_idx as usize, options_json)
            .map_err(|e| e.into())
    }

    /// 바탕쪽 삭제. `apply_to`는 16 + 바탕쪽 번호.
    #[wasm_bindgen(js_name = deleteMasterPage)]
    pub fn delete_master_page(
        &mut self,
        section_idx: u32,
        apply_to: u8,
    ) -> Result<String, JsValue> {
        self.delete_master_page_native(section_idx as usize, apply_to)
            .map_err(|e| e.into())
    }

    /// 구역의 바탕쪽 목록. 반환: `{"ok":true,"masterPages":[{index,applyTo,isExtension,overlap,replaceBase,pageNumber,paraCount}]}`
    #[wasm_bindgen(js_name = getMasterPages)]
    pub fn get_master_pages(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_master_pages_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 쪽에서 고칠 바탕쪽. 반환: `{"ok":true,"found":true,"sectionIndex":N,"applyTo":16+n}` 또는 `{"ok":true,"found":false}`
    #[wasm_bindgen(js_name = getMasterPageEditTarget)]
    pub fn get_master_page_edit_target(&self, page_num: u32) -> Result<String, JsValue> {
        self.get_master_page_edit_target_native(page_num)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내 텍스트 삽입
    ///
    /// 반환: JSON `{"ok":true,"charOffset":<new_offset>}`
    #[wasm_bindgen(js_name = insertTextInHeaderFooter)]
    pub fn insert_text_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내 텍스트 삭제
    ///
    /// 반환: JSON `{"ok":true,"charOffset":<offset>}`
    #[wasm_bindgen(js_name = deleteTextInHeaderFooter)]
    pub fn delete_text_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.delete_text_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내 문단 분할 (Enter 키)
    ///
    /// 반환: JSON `{"ok":true,"hfParaIndex":<new_idx>,"charOffset":0}`
    #[wasm_bindgen(js_name = splitParagraphInHeaderFooter)]
    pub fn split_paragraph_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
        char_offset: u32,
        removed_para_meta: Option<String>,
    ) -> Result<String, JsValue> {
        self.split_paragraph_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
            char_offset as usize,
            parse_removed_para_meta(removed_para_meta)?,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내 문단 병합 (Backspace at start)
    ///
    /// 반환: JSON `{"ok":true,"hfParaIndex":<prev_idx>,"charOffset":<merge_point>}`
    #[wasm_bindgen(js_name = mergeParagraphInHeaderFooter)]
    pub fn merge_paragraph_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.merge_paragraph_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 문단 정보 조회
    ///
    /// 반환: JSON `{"ok":true,"paraCount":N,"charCount":N,"text":"..."}`
    #[wasm_bindgen(js_name = getHeaderFooterParaInfo)]
    pub fn get_header_footer_para_info(
        &self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_header_footer_para_info_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 선택 범위를 평문으로 원자 치환한다.
    #[wasm_bindgen(js_name = replaceRangeInHeaderFooter)]
    #[allow(clippy::too_many_arguments)]
    pub fn replace_range_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        start_hf_para_idx: u32,
        start_char_offset: u32,
        end_hf_para_idx: u32,
        end_char_offset: u32,
        replacement_text: &str,
    ) -> Result<String, JsValue> {
        self.replace_range_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            start_hf_para_idx as usize,
            start_char_offset as usize,
            end_hf_para_idx as usize,
            end_char_offset as usize,
            replacement_text,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 선택 범위를 내부 클립보드에 복사한다.
    #[wasm_bindgen(js_name = copySelectionInHeaderFooter)]
    #[allow(clippy::too_many_arguments)]
    pub fn copy_selection_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        start_hf_para_idx: u32,
        start_char_offset: u32,
        end_hf_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.copy_selection_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            start_hf_para_idx as usize,
            start_char_offset as usize,
            end_hf_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 캐럿 위치의 글자 속성을 조회한다.
    #[wasm_bindgen(js_name = getCharPropertiesInHeaderFooter)]
    pub fn get_char_properties_in_header_footer(
        &self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_char_properties_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 선택 범위에 글자 서식을 적용한다.
    #[wasm_bindgen(js_name = applyCharFormatInHeaderFooter)]
    #[allow(clippy::too_many_arguments)]
    pub fn apply_char_format_in_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        start_hf_para_idx: u32,
        start_char_offset: u32,
        end_hf_para_idx: u32,
        end_char_offset: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_char_format_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            start_hf_para_idx as usize,
            start_char_offset as usize,
            end_hf_para_idx as usize,
            end_char_offset as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 표를 지정 행에서 두 개로 나눈다 (한컴 [표-표 나누기]).
    ///
    /// 반환값: JSON `{"ok":true,"frontRows":<N>,"backParaIdx":<P>}`
    #[wasm_bindgen(js_name = splitTable)]
    pub fn split_table(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        at_row: u32,
    ) -> Result<String, JsValue> {
        let at_row = row_index_from_u32(at_row)?;
        self.split_table_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            at_row,
        )
        .map_err(|e| e.into())
    }

    /// 현재 표에 다음 표를 이어 붙인다 (한컴 [표-표 붙이기]).
    ///
    /// 반환값: JSON `{"ok":true,"rowCount":<N>}`
    #[wasm_bindgen(js_name = mergeTableWithNext)]
    pub fn merge_table_with_next(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.merge_table_with_next_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표에 행을 삽입한다.
    ///
    /// 반환값: JSON `{"ok":true,"rowCount":<N>,"colCount":<M>}`
    #[wasm_bindgen(js_name = insertTableRow)]
    pub fn insert_table_row(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        row_idx: u32,
        below: bool,
    ) -> Result<String, JsValue> {
        self.insert_table_row_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_idx as u16,
            below,
        )
        .map_err(|e| e.into())
    }

    /// 표에 열을 삽입한다.
    ///
    /// 반환값: JSON `{"ok":true,"rowCount":<N>,"colCount":<M>}`
    #[wasm_bindgen(js_name = insertTableColumn)]
    pub fn insert_table_column(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        col_idx: u32,
        right: bool,
    ) -> Result<String, JsValue> {
        self.insert_table_column_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            col_idx as u16,
            right,
        )
        .map_err(|e| e.into())
    }

    /// 표에서 행을 삭제한다.
    ///
    /// 반환값: JSON `{"ok":true,"rowCount":<N>,"colCount":<M>}`
    #[wasm_bindgen(js_name = deleteTableRow)]
    pub fn delete_table_row(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        row_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_table_row_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_idx as u16,
        )
        .map_err(|e| e.into())
    }

    /// 표에서 열을 삭제한다.
    ///
    /// 반환값: JSON `{"ok":true,"rowCount":<N>,"colCount":<M>}`
    #[wasm_bindgen(js_name = deleteTableColumn)]
    pub fn delete_table_column(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        col_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_table_column_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            col_idx as u16,
        )
        .map_err(|e| e.into())
    }

    /// 표의 셀을 병합한다.
    ///
    /// 반환값: JSON `{"ok":true,"cellCount":<N>}`
    #[wasm_bindgen(js_name = mergeTableCells)]
    pub fn merge_table_cells(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
    ) -> Result<String, JsValue> {
        self.merge_table_cells_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_index_from_u32(start_row)?,
            row_index_from_u32(start_col)?,
            row_index_from_u32(end_row)?,
            row_index_from_u32(end_col)?,
        )
        .map_err(|e| e.into())
    }

    /// `mergeTableCells` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, startRow, startCol,
    /// endRow, endCol }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = mergeTableCellsEx)]
    pub fn merge_table_cells_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.merge_table_cells_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.grid_index("startRow")?,
            options.grid_index("startCol")?,
            options.grid_index("endRow")?,
            options.grid_index("endCol")?,
        )
        .map_err(|e| e.into())
    }

    /// 병합된 셀을 나눈다 (split).
    ///
    /// 반환값: JSON `{"ok":true,"cellCount":<N>}`
    #[wasm_bindgen(js_name = splitTableCell)]
    pub fn split_table_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        row: u32,
        col: u32,
    ) -> Result<String, JsValue> {
        self.split_table_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_index_from_u32(row)?,
            row_index_from_u32(col)?,
        )
        .map_err(|e| e.into())
    }

    /// 셀을 N줄 × M칸으로 분할한다.
    ///
    /// 반환값: JSON `{"ok":true,"cellCount":<N>}`
    #[wasm_bindgen(js_name = splitTableCellInto)]
    pub fn split_table_cell_into(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        row: u32,
        col: u32,
        n_rows: u32,
        m_cols: u32,
        equal_row_height: bool,
        merge_first: bool,
    ) -> Result<String, JsValue> {
        self.split_table_cell_into_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_index_from_u32(row)?,
            row_index_from_u32(col)?,
            row_index_from_u32(n_rows)?,
            row_index_from_u32(m_cols)?,
            equal_row_height,
            merge_first,
        )
        .map_err(|e| e.into())
    }

    /// `splitTableCellInto` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, row, col, nRows, mCols,
    /// equalRowHeight?, mergeFirst? }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = splitTableCellIntoEx)]
    pub fn split_table_cell_into_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.split_table_cell_into_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.grid_index("row")?,
            options.grid_index("col")?,
            options.grid_index("nRows")?,
            options.grid_index("mCols")?,
            options.flag("equalRowHeight")?,
            options.flag("mergeFirst")?,
        )
        .map_err(|e| e.into())
    }

    /// 범위 내 셀들을 각각 N줄 × M칸으로 분할한다.
    ///
    /// 반환값: JSON `{"ok":true,"cellCount":<N>}`
    #[wasm_bindgen(js_name = splitTableCellsInRange)]
    pub fn split_table_cells_in_range(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
        n_rows: u32,
        m_cols: u32,
        equal_row_height: bool,
    ) -> Result<String, JsValue> {
        self.split_table_cells_in_range_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            row_index_from_u32(start_row)?,
            row_index_from_u32(start_col)?,
            row_index_from_u32(end_row)?,
            row_index_from_u32(end_col)?,
            row_index_from_u32(n_rows)?,
            row_index_from_u32(m_cols)?,
            equal_row_height,
        )
        .map_err(|e| e.into())
    }

    /// `splitTableCellsInRange` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, startRow, startCol,
    /// endRow, endCol, nRows, mCols, equalRowHeight? }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = splitTableCellsInRangeEx)]
    pub fn split_table_cells_in_range_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.split_table_cells_in_range_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.grid_index("startRow")?,
            options.grid_index("startCol")?,
            options.grid_index("endRow")?,
            options.grid_index("endCol")?,
            options.grid_index("nRows")?,
            options.grid_index("mCols")?,
            options.flag("equalRowHeight")?,
        )
        .map_err(|e| e.into())
    }

    /// 선택된 직사각형 셀 블록을 일반 클립보드에 복사한다. 경로는 표의 셀 경로다.
    #[wasm_bindgen(js_name = copyTableCellRangeByPath)]
    pub fn copy_table_cell_range_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
    ) -> Result<String, JsValue> {
        let path = parse_cell_path_arg(cell_path_json)?;
        self.copy_table_cell_range_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            [start_row, start_col, end_row, end_col],
        )
        .map_err(|e| e.into())
    }

    /// 선택된 표 셀 범위를 행/열 바꿈 복사용 내부 버퍼에 저장한다.
    ///
    /// 반환값: JSON `{"ok":true,"sourceRows":N,"sourceCols":N,"targetRows":N,"targetCols":N}`
    #[wasm_bindgen(js_name = copyTableCellsTransposed)]
    pub fn copy_table_cells_transposed(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
    ) -> Result<String, JsValue> {
        self.copy_table_cells_transposed_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            start_row as u16,
            start_col as u16,
            end_row as u16,
            end_col as u16,
        )
        .map_err(|e| e.into())
    }

    /// 행/열 바꿈 복사 버퍼를 대상 시작 셀부터 붙여넣는다.
    ///
    /// 반환값: JSON `{"ok":true,"sourceRows":N,"sourceCols":N,"targetRows":N,"targetCols":N}`
    #[wasm_bindgen(js_name = pasteTableCellsTransposed)]
    pub fn paste_table_cells_transposed(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u32,
        start_col: u32,
    ) -> Result<String, JsValue> {
        self.paste_table_cells_transposed_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            start_row as u16,
            start_col as u16,
        )
        .map_err(|e| e.into())
    }

    /// 선택된 전체 표를 제자리에서 전치한다.
    ///
    /// 반환값: JSON `{"ok":true,"sourceRows":N,"sourceCols":N,"targetRows":N,"targetCols":N}`
    #[wasm_bindgen(js_name = transposeTableCellsInPlace)]
    pub fn transpose_table_cells_in_place(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.transpose_table_cells_in_place_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 행/열 바꿈 복사 버퍼를 커서 위치에 새 표로 생성해 붙여넣는다.
    ///
    /// 반환값: JSON `{"ok":true,"paraIdx":N,"controlIdx":N,"sourceRows":N,"sourceCols":N,"targetRows":N,"targetCols":N}`
    #[wasm_bindgen(js_name = pasteTableCellsTransposedAsTable)]
    pub fn paste_table_cells_transposed_as_table(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_table_cells_transposed_as_new_table_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 행/열 바꿈 복사 버퍼 보유 여부를 반환한다.
    #[wasm_bindgen(js_name = hasTableTransposeClipboard)]
    pub fn has_table_transpose_clipboard(&self) -> bool {
        self.has_table_transpose_clipboard_native()
    }

    /// 행/열 바꿈 복사 버퍼를 둘째 자리와 맞바꾼다.
    #[wasm_bindgen(js_name = swapTableTransposeClipboard)]
    pub fn swap_table_transpose_clipboard(&mut self) {
        self.swap_table_transpose_clipboard_native()
    }

    /// 캐럿 위치에서 문단을 분할한다 (Enter 키).
    ///
    /// char_offset 이후의 텍스트가 새 문단으로 이동한다.
    /// 반환값: JSON `{"ok":true,"paraIdx":<new_para_idx>,"charOffset":0}`
    #[wasm_bindgen(js_name = splitParagraph)]
    pub fn split_paragraph(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        removed_para_meta: Option<String>,
    ) -> Result<String, JsValue> {
        self.split_paragraph_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            parse_removed_para_meta(removed_para_meta)?,
        )
        .map_err(|e| e.into())
    }

    /// 강제 쪽 나누기 삽입 (Ctrl+Enter)
    #[wasm_bindgen(js_name = insertPageBreak)]
    pub fn insert_page_break(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.insert_page_break_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 문단의 명시적 쪽 나눔만 해제한다. 다른 나눔 속성은 보존하며,
    /// 변경할 명시적 쪽 나눔이 없으면 false를 반환한다.
    #[wasm_bindgen(js_name = clearPageBreakAtParagraphStart)]
    pub fn clear_page_break_at_paragraph_start(
        &mut self,
        section_idx: u32,
        para_idx: u32,
    ) -> Result<bool, JsValue> {
        self.clear_page_break_at_paragraph_start_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }

    /// 단 나누기 삽입 (Ctrl+Shift+Enter)
    #[wasm_bindgen(js_name = insertColumnBreak)]
    pub fn insert_column_break(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.insert_column_break_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀(중첩 표 포함) 문단에 단 나누기 삽입 (셀 안 Ctrl+Shift+Enter, #9747).
    /// `path_json`은 `...ByPath` API의 셀 경로다.
    #[wasm_bindgen(js_name = insertColumnBreakByPath)]
    pub fn insert_column_break_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_column_break_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 새 번호 지정 컨트롤 삽입 (쪽 > 새 번호로 시작)
    #[wasm_bindgen(js_name = insertNewNumber)]
    pub fn insert_new_number(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        start_num: u32,
    ) -> Result<String, JsValue> {
        if start_num == 0 || start_num > 65535 {
            return Err(JsValue::from_str("start_num must be 1~65535"));
        }
        self.insert_new_number_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            start_num as u16,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀(중첩 표 포함) 문단에 새 번호 지정 컨트롤 삽입 (#9747).
    /// `path_json`은 `...ByPath` API의 셀 경로이고 `start_num`은 `insertNewNumber`와 같다.
    /// `char_offset`은 Studio 캐럿 자리다(글자처럼 취급한 개체도 한 칸).
    #[wasm_bindgen(js_name = insertNewNumberByPath)]
    pub fn insert_new_number_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        start_num: u32,
    ) -> Result<String, JsValue> {
        if start_num == 0 || start_num > 65535 {
            return Err(JsValue::from_str("start_num must be 1~65535"));
        }
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_new_number_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            start_num as u16,
        )
        .map_err(|e| e.into())
    }

    /// 다단 설정 변경
    /// column_type: 0=일반, 1=배분, 2=평행
    /// same_width: 0=다른 너비, 1=같은 너비
    #[wasm_bindgen(js_name = setColumnDef)]
    pub fn set_column_def(
        &mut self,
        section_idx: u32,
        column_count: u32,
        column_type: u32,
        same_width: u32,
        spacing_hu: i32,
    ) -> Result<String, JsValue> {
        self.set_column_def_native(
            section_idx as usize,
            column_count as u16,
            column_type as u8,
            same_width != 0,
            spacing_hu as i16,
        )
        .map_err(|e| e.into())
    }

    /// 현재 문단을 이전 문단에 병합한다 (Backspace at start).
    ///
    /// para_idx의 텍스트가 para_idx-1에 결합되고 para_idx는 삭제된다.
    /// 반환값: JSON `{"ok":true,"paraIdx":<merged_para_idx>,"charOffset":<merge_point>}`
    #[wasm_bindgen(js_name = mergeParagraph)]
    pub fn merge_paragraph(&mut self, section_idx: u32, para_idx: u32) -> Result<String, JsValue> {
        self.merge_paragraph_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = deleteParagraph)]
    pub fn delete_paragraph(&mut self, section_idx: u32, para_idx: u32) -> Result<String, JsValue> {
        self.delete_paragraph_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = insertParagraph)]
    pub fn insert_paragraph(&mut self, section_idx: u32, para_idx: u32) -> Result<String, JsValue> {
        self.insert_paragraph_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }

    // ─── Phase 1: 기본 편집 보조 API ───────────────────────────

    /// 본문 캐럿 자리(`charOffset`은 논리 오프셋)에서 구역을 나눈다 — 한/글 [쪽-구역 나누기].
    /// 새 구역은 앞 구역의 구역 정의와 캐럿 자리의 단 정의를 잇고 새 쪽에서 시작한다.
    ///
    /// 반환: `{"ok":true,"section":<새 구역>,"para":0,"charOffset":0}`
    #[wasm_bindgen(js_name = splitSection)]
    pub fn split_section(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.split_section_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// `sectionIdx` 구역을 앞 구역에 합친다 — 한/글에서 구역 경계를 지울 때와 같다.
    /// 합친 문단은 앞 구역의 모양을 따른다. 두 문단을 잇는 일은 `mergeParagraph`가 한다.
    ///
    /// 반환: `{"ok":true,"section":<앞 구역>,"para":<옮겨 온 첫 문단>}`
    #[wasm_bindgen(js_name = mergeSection)]
    pub fn merge_section(&mut self, section_idx: u32) -> Result<String, JsValue> {
        self.merge_section_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 구역(Section) 수를 반환한다.
    #[wasm_bindgen(js_name = getSectionCount)]
    pub fn get_section_count(&self) -> u32 {
        self.document.sections.len() as u32
    }

    /// 구역 내 문단 수를 반환한다.
    #[wasm_bindgen(js_name = getParagraphCount)]
    pub fn get_paragraph_count(&self, section_idx: u32) -> Result<u32, JsValue> {
        self.get_paragraph_count_native(section_idx as usize)
            .map(|v| v as u32)
            .map_err(|e| e.into())
    }

    /// 문단의 글자 수(char 개수)를 반환한다.
    #[wasm_bindgen(js_name = getParagraphLength)]
    pub fn get_paragraph_length(&self, section_idx: u32, para_idx: u32) -> Result<u32, JsValue> {
        self.get_paragraph_length_native(section_idx as usize, para_idx as usize)
            .map(|v| v as u32)
            .map_err(|e| e.into())
    }

    /// 문단에 텍스트박스가 있는 Shape 컨트롤이 있으면 해당 control_index를 반환한다.
    /// 없으면 -1을 반환한다.
    #[wasm_bindgen(js_name = getTextBoxControlIndex)]
    pub fn get_textbox_control_index(&self, section_idx: u32, para_idx: u32) -> i32 {
        self.get_textbox_control_index_native(section_idx as usize, para_idx as usize)
    }

    /// 문서 트리에서 다음 편집 가능한 컨트롤/본문을 찾는다.
    /// delta=+1(앞), delta=-1(뒤). ctrl_idx=-1이면 본문 텍스트에서 출발.
    #[wasm_bindgen(js_name = findNextEditableControl)]
    pub fn find_next_editable_control(
        &self,
        section_idx: u32,
        para_idx: u32,
        ctrl_idx: i32,
        delta: i32,
    ) -> String {
        self.find_next_editable_control_native(
            section_idx as usize,
            para_idx as usize,
            ctrl_idx,
            delta,
        )
    }

    /// 커서에서 이전 방향으로 가장 가까운 선택 가능 컨트롤을 찾는다 (F11 키).
    #[wasm_bindgen(js_name = findNearestControlBackward)]
    pub fn find_nearest_control_backward(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> String {
        self.find_nearest_control_backward_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
    }

    /// 현재 위치 이후의 가장 가까운 선택 가능 컨트롤을 찾는다 (Shift+F11).
    #[wasm_bindgen(js_name = findNearestControlForward)]
    pub fn find_nearest_control_forward(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> String {
        self.find_nearest_control_forward_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
    }

    /// 주소 문단(`getBookmarks`의 `place` 꼴 JSON)의 글자 자리에서 앞(`forward`면 뒤)으로 가장 가까운
    /// 선택 가능 컨트롤을 찾는다. 표 셀·글상자·캡션·각주·미주·머리말·꼬리말 안이면 그 영역을 먼저 훑고
    /// 그 영역을 가진 컨트롤로 나온다. 결과의 `place`는 그 컨트롤이 든 문단 주소이고, 필드면 그 범위를 준다.
    /// `from_control`이 0 이상이면 글자 자리 대신 그 컨트롤 앞(뒤) 형제부터 찾는다.
    #[wasm_bindgen(js_name = findNearestControlAt)]
    pub fn find_nearest_control_at(
        &self,
        place_json: &str,
        char_offset: u32,
        from_control: i32,
        forward: bool,
    ) -> Result<String, JsValue> {
        self.core
            .find_nearest_control_at_native(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                char_offset as usize,
                usize::try_from(from_control).ok(),
                forward,
            )
            .map_err(|e| e.into())
    }

    /// 지정한 누름틀이 글자 위치를 포함하면 해당 필드 정보와 현재 범위를 반환한다.
    #[wasm_bindgen(js_name = getFieldInfoForControlAt)]
    pub fn get_field_info_for_control_at(
        &self,
        place_json: &str,
        control_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let place = crate::document_core::queries::parse_bookmark_place(place_json)?;
        Ok(self
            .core
            .field_info_for_control_at(&place, control_idx as usize, char_offset as usize))
    }

    /// 주소 문단(`place` 꼴 JSON)의 `control_idx` 누름틀을 활성 필드로 둔다. 같은 글자 자리의 여러 누름틀 가운데
    /// 고른 것에 입력이 들게 한다. 바뀌었으면 true다.
    #[wasm_bindgen(js_name = setActiveFieldAt)]
    pub fn set_active_field_at(
        &mut self,
        place_json: &str,
        control_idx: u32,
    ) -> Result<bool, JsValue> {
        self.core
            .set_active_field_at(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                control_idx as usize,
            )
            .map_err(|e| e.into())
    }

    /// 문단 내 컨트롤의 텍스트 위치 배열을 반환한다.
    #[wasm_bindgen(js_name = getControlTextPositions)]
    pub fn get_control_text_positions(&self, section_idx: u32, para_idx: u32) -> String {
        let sections = &self.document.sections;
        if let Some(sec) = sections.get(section_idx as usize) {
            if let Some(para) = sec.paragraphs.get(para_idx as usize) {
                let positions = crate::document_core::find_control_text_positions(para);
                return format!(
                    "[{}]",
                    positions
                        .iter()
                        .map(|p| p.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
            }
        }
        "[]".to_string()
    }

    /// 문단 내 컨트롤의 캐럿 논리 위치 배열을 반환한다.
    #[wasm_bindgen(js_name = getControlLogicalPositions)]
    pub fn get_control_logical_positions(&self, section_idx: u32, para_idx: u32) -> String {
        self.document
            .sections
            .get(section_idx as usize)
            .and_then(|section| section.paragraphs.get(para_idx as usize))
            .map(|para| {
                serde_json::to_string(&para.logical_control_positions())
                    .unwrap_or_else(|_| "[]".to_string())
            })
            .unwrap_or_else(|| "[]".to_string())
    }

    /// 문서 트리 DFS 기반 다음/이전 편집 가능 위치를 반환한다.
    /// context_json: NavContextEntry 배열의 JSON (빈 배열 "[]" = body)
    #[wasm_bindgen(js_name = navigateNextEditable)]
    pub fn navigate_next_editable_wasm(
        &self,
        sec: u32,
        para: u32,
        char_offset: u32,
        delta: i32,
        context_json: &str,
    ) -> String {
        let raw_context = DocumentCore::parse_nav_context(context_json);
        // TypeScript에서 ctrl_text_pos=0으로 전달되므로 실제 값으로 보정
        let context = DocumentCore::fix_context_text_positions(
            &self.core.document.sections,
            sec as usize,
            &raw_context,
        );

        // 오버플로우 링크 계산 (캐시됨)
        let overflow_links = self.core.get_overflow_links(sec as usize);

        // 컨텍스트가 있으면 (컨테이너 내부) 렌더링된 마지막 문단 인덱스를 조회
        let max_para = if !context.is_empty() {
            let last = &context[context.len() - 1];
            self.core.last_rendered_para_in_container(
                sec as usize,
                last.parent_para,
                last.ctrl_idx,
                last.cell_idx,
            )
        } else {
            None
        };

        let result = self.core.navigate_next_editable(
            sec as usize,
            para as usize,
            char_offset as usize,
            delta,
            &context,
            max_para,
            &overflow_links,
        );
        DocumentCore::nav_result_to_json(&result)
    }

    /// ←/→ 가 글자처럼 취급한 표를 지나는 자리면 옮겨 갈 캐럿 자리를 돌려준다 (#9748).
    ///
    /// `path_json` 이 `"[]"` 이면 본문 문단 `parent_para_idx`, 아니면 그 셀 경로 끝 칸 문단이 지금
    /// 자리다. `char_offset` 은 논리 자리, `delta` 는 `1`(→) 또는 `-1`(←). 조회만 하며 문서를
    /// 바꾸지 않는다. 해당 없으면 `{"ok":true,"moved":false}`, 옮기면
    /// `{"ok":true,"moved":true,"kind":"enter|exit|after","parentParaIndex":N,"cellPath":[…],"charOffset":N}`.
    #[wasm_bindgen(js_name = getHorizontalTableStep)]
    pub fn get_horizontal_table_step(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        delta: i32,
    ) -> Result<String, JsValue> {
        let path = parse_cell_path_arg(path_json)?;
        self.core
            .get_horizontal_table_step_native(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
                char_offset as usize,
                delta,
            )
            .map_err(|e| e.into())
    }

    /// 문단에서 텍스트 부분 문자열을 반환한다 (Undo용 텍스트 보존).
    #[wasm_bindgen(js_name = getTextRange)]
    pub fn get_text_range(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.get_text_range_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내 문단 수를 반환한다.
    #[wasm_bindgen(js_name = getCellParagraphCount)]
    pub fn get_cell_paragraph_count(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<u32, JsValue> {
        self.get_cell_paragraph_count_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
        )
        .map(|v| v as u32)
        .map_err(|e| e.into())
    }

    /// 표 셀 내 문단의 글자 수를 반환한다.
    #[wasm_bindgen(js_name = getCellParagraphLength)]
    pub fn get_cell_paragraph_length(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
    ) -> Result<u32, JsValue> {
        self.get_cell_paragraph_length_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
        )
        .map(|v| v as u32)
        .map_err(|e| e.into())
    }

    /// 경로 기반: 셀/글상자 내 문단 수를 반환한다 (중첩 표/글상자 지원).
    ///
    /// `path_json`: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`. 마지막 단계의
    /// `cellIndex`가 셀을 고른다. 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = getCellParagraphCountByPath)]
    pub fn get_cell_paragraph_count_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<u32, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        let count = self
            .resolve_container_para_count_by_path(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
            )
            .map_err(|e| -> JsValue { e.into() })?;
        Ok(count as u32)
    }

    /// 경로 기반: 셀 내 문단의 글자 수를 반환한다 (중첩 표 지원).
    ///
    /// `path_json`: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`. 마지막 단계가
    /// 셀과 그 셀의 문단을 고른다. 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = getCellParagraphLengthByPath)]
    pub fn get_cell_paragraph_length_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<u32, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        let para = self
            .resolve_paragraph_by_path(section_idx as usize, parent_para_idx as usize, &path)
            .map_err(|e| -> JsValue { e.into() })?;
        Ok(para.text.chars().count() as u32)
    }

    /// 셀 문단의 논리 캐럿 길이. 문자 수 조회는 기존 API를 사용한다.
    #[wasm_bindgen(js_name = getCellLogicalLengthByPath)]
    pub fn get_cell_logical_length_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<u32, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        let para = self
            .resolve_paragraph_by_path(section_idx as usize, parent_para_idx as usize, &path)
            .map_err(|e| -> JsValue { e.into() })?;
        Ok(crate::document_core::helpers::logical_paragraph_length(para) as u32)
    }

    /// 셀 문단 안 컨트롤들의 캐럿 논리 위치 배열. 본문용 `getControlLogicalPositions` 와 같은 값이다.
    #[wasm_bindgen(js_name = getControlLogicalPositionsByPath)]
    pub fn get_control_logical_positions_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        let para = self
            .resolve_paragraph_by_path(section_idx as usize, parent_para_idx as usize, &path)
            .map_err(|e| -> JsValue { e.into() })?;
        Ok(serde_json::to_string(&para.logical_control_positions())
            .unwrap_or_else(|_| "[]".to_string()))
    }

    /// 표 셀의 텍스트 방향을 반환한다 (0=가로, 1=세로/영문눕힘, 2=세로/영문세움).
    #[wasm_bindgen(js_name = getCellTextDirection)]
    pub fn get_cell_text_direction(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<u32, JsValue> {
        let para = self
            .document
            .sections
            .get(section_idx as usize)
            .ok_or_else(|| JsValue::from_str("구역 인덱스 범위 초과"))?
            .paragraphs
            .get(parent_para_idx as usize)
            .ok_or_else(|| JsValue::from_str("문단 인덱스 범위 초과"))?;
        match para.controls.get(control_idx as usize) {
            Some(Control::Table(table)) => {
                let cell = table
                    .cells
                    .get(cell_idx as usize)
                    .ok_or_else(|| JsValue::from_str("셀 인덱스 범위 초과"))?;
                Ok(cell.text_direction as u32)
            }
            _ => Ok(0), // 글상자 등은 가로쓰기
        }
    }

    /// 표 셀 내 문단에서 텍스트 부분 문자열을 반환한다.
    #[wasm_bindgen(js_name = getTextInCell)]
    pub fn get_text_in_cell(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.get_text_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// `getTextInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, count }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = getTextInCellEx)]
    pub fn get_text_in_cell_ex(&self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.get_text_in_cell_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.offset()?,
            options.index("count")?,
        )
        .map_err(|e| e.into())
    }

    // ─── Phase 1 끝 ─────────────────────────────────────────

    // ─── Phase 2: 커서/히트 테스트 API ──────────────────────────

    /// 커서 위치의 픽셀 좌표를 반환한다.
    ///
    /// 반환: JSON `{"pageIndex":N,"x":F,"y":F,"height":F}`
    #[wasm_bindgen(js_name = getCursorRect)]
    pub fn get_cursor_rect(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 줄 경계 offset을 특정 시각 줄 기준으로 해석한 커서 좌표를 반환한다.
    ///
    /// `at_end=false`이면 lineIndex 줄의 시작, `at_end=true`이면 lineIndex 줄의 끝을 반환한다.
    /// soft-wrap 경계에서는 같은 charOffset이 이전 줄 끝과 다음 줄 시작을 동시에 뜻할 수 있어
    /// Home/End가 이 API로 시각 줄 affinity를 명시한다.
    #[wasm_bindgen(js_name = getCursorRectOnLine)]
    pub fn get_cursor_rect_on_line(
        &self,
        section_idx: u32,
        para_idx: u32,
        line_index: u32,
        at_end: bool,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
    ) -> Result<String, JsValue> {
        let cell_ctx = if parent_para_idx == u32::MAX {
            None
        } else {
            Some((
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
                cell_para_idx as usize,
            ))
        };
        self.get_cursor_rect_on_line_native(
            section_idx as usize,
            para_idx as usize,
            line_index as usize,
            at_end,
            cell_ctx,
        )
        .map_err(|e| e.into())
    }

    /// `getCursorRectOnLine` 의 셀 경로판 (표 안의 표 칸).
    ///
    /// `at_end=false` 이면 lineIndex 줄의 시작, `at_end=true` 이면 그 줄의 끝을 반환한다.
    /// path_json 은 `getCursorRectByPath` 와 같다. 한 단계 경로는 `getCursorRectOnLine` 의 셀
    /// 호출과 같다.
    #[wasm_bindgen(js_name = getCursorRectOnLineByPath)]
    pub fn get_cursor_rect_on_line_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        line_index: u32,
        at_end: bool,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_on_line_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            line_index as usize,
            at_end,
        )
        .map_err(|e| e.into())
    }

    /// 페이지 좌표에서 문서 위치를 찾는다.
    ///
    /// 반환: JSON `{"sectionIndex":N,"paragraphIndex":N,"charOffset":N}`
    #[wasm_bindgen(js_name = hitTest)]
    pub fn hit_test(&self, page_num: u32, x: f64, y: f64) -> Result<String, JsValue> {
        self.hit_test_native(page_num, x, y).map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내 커서 위치의 픽셀 좌표를 반환한다.
    ///
    /// `preview_page_hint`: 편집 정의를 투영할 대표 페이지 힌트. Studio는 구역의 첫 페이지를
    /// 전달한다. 음수이면 호환 경로로 실제 적용 페이지를 앞에서부터 찾는다.
    /// 반환: JSON `{"pageIndex":N,"x":F,"y":F,"height":F}`
    #[wasm_bindgen(js_name = getCursorRectInHeaderFooter)]
    pub fn get_cursor_rect_in_header_footer(
        &self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: u32,
        char_offset: u32,
        preview_page_hint: i32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            hf_para_idx as usize,
            char_offset as usize,
            preview_page_hint,
        )
        .map_err(|e| e.into())
    }

    /// 요청한 한 페이지의 머리말/꼬리말 선택 사각형을 반환한다.
    #[wasm_bindgen(js_name = getSelectionRectsInHeaderFooter)]
    #[allow(clippy::too_many_arguments)]
    pub fn get_selection_rects_in_header_footer(
        &self,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        page_num: u32,
        start_hf_para_idx: u32,
        start_char_offset: u32,
        end_hf_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_selection_rects_in_header_footer_native(
            section_idx as usize,
            is_header,
            apply_to,
            page_num,
            start_hf_para_idx as usize,
            start_char_offset as usize,
            end_hf_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 페이지 좌표가 머리말/꼬리말 영역에 해당하는지 판별한다.
    ///
    /// 반환: JSON `{"hit":true/false,"isHeader":bool,"sectionIndex":N,"applyTo":N}`
    #[wasm_bindgen(js_name = hitTestHeaderFooter)]
    pub fn hit_test_header_footer(&self, page_num: u32, x: f64, y: f64) -> Result<String, JsValue> {
        self.hit_test_header_footer_native(page_num, x, y)
            .map_err(|e| e.into())
    }

    /// 이 쪽에서 머리말/꼬리말을 편집할 때 대상이 되는 (구역, applyTo) 를 반환한다.
    ///
    /// 좌표 없이 쪽만으로 묻는 경로(툴바 `머리말`/`꼬리말`)용 — 히트테스트와 같은 답을 쓴다.
    /// 반환: JSON `{"ok":true,"sectionIndex":N,"applyTo":N}`
    #[wasm_bindgen(js_name = getHeaderFooterEditTarget)]
    pub fn get_header_footer_edit_target(
        &self,
        page_num: u32,
        is_header: bool,
    ) -> Result<String, JsValue> {
        self.get_header_footer_edit_target_native(page_num, is_header)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 정의가 속한 구역의 대표 편집 페이지(구역 첫 페이지)를 반환한다.
    #[wasm_bindgen(js_name = getHeaderFooterPreviewPage)]
    pub fn get_header_footer_preview_page(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_header_footer_preview_page_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 내부 텍스트 히트테스트.
    ///
    /// 편집 모드에서 클릭한 좌표의 문단·문자 위치를 반환.
    /// 반환: JSON `{"hit":true,"paraIndex":N,"charOffset":N,"cursorRect":{...}}`
    #[wasm_bindgen(js_name = hitTestInHeaderFooter)]
    pub fn hit_test_in_header_footer(
        &self,
        page_num: u32,
        is_header: bool,
        x: f64,
        y: f64,
    ) -> Result<String, JsValue> {
        self.hit_test_in_header_footer_native(page_num, is_header, x, y)
            .map_err(|e| e.into())
    }

    /// 대표 편집 페이지에서 명시한 HF target으로 내부 텍스트를 히트테스트한다.
    #[wasm_bindgen(js_name = hitTestInHeaderFooterTarget)]
    pub fn hit_test_in_header_footer_target(
        &self,
        page_num: u32,
        section_idx: u32,
        is_header: bool,
        apply_to: u8,
        x: f64,
        y: f64,
    ) -> Result<String, JsValue> {
        self.hit_test_in_header_footer_target_native(
            page_num,
            section_idx as usize,
            is_header,
            apply_to,
            x,
            y,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 문단의 문단 속성을 조회한다.
    #[wasm_bindgen(js_name = getParaPropertiesInHf)]
    pub fn get_para_properties_in_hf(
        &self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: usize,
    ) -> Result<String, JsValue> {
        self.get_para_properties_in_hf_native(section_idx, is_header, apply_to, hf_para_idx)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 문단에 문단 서식을 적용한다.
    #[wasm_bindgen(js_name = applyParaFormatInHf)]
    pub fn apply_para_format_in_hf(
        &mut self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: usize,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_para_format_in_hf_native(
            section_idx,
            is_header,
            apply_to,
            hf_para_idx,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 문단에 필드 마커를 삽입한다.
    #[wasm_bindgen(js_name = insertFieldInHf)]
    pub fn insert_field_in_hf(
        &mut self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: usize,
        char_offset: usize,
        field_type: u8,
    ) -> Result<String, JsValue> {
        self.insert_field_in_hf_native(
            section_idx,
            is_header,
            apply_to,
            hf_para_idx,
            char_offset,
            field_type,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 날짜 코드를 삽입한다. options: {kind: "date" | "docDate", format?}.
    #[wasm_bindgen(js_name = insertDateFieldInHf)]
    pub fn insert_date_field_in_hf(
        &mut self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
        hf_para_idx: usize,
        char_offset: usize,
        options_json: &str,
    ) -> Result<String, JsValue> {
        self.insert_date_field_in_hf_native(
            section_idx,
            is_header,
            apply_to,
            hf_para_idx,
            char_offset,
            options_json,
        )
        .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 마당(템플릿)을 적용한다.
    #[wasm_bindgen(js_name = applyHfTemplate)]
    pub fn apply_hf_template(
        &mut self,
        section_idx: usize,
        is_header: bool,
        apply_to: u8,
        template_id: u8,
    ) -> Result<String, JsValue> {
        self.apply_hf_template_native(section_idx, is_header, apply_to, template_id)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말을 삭제한다 (컨트롤 자체 제거).
    #[wasm_bindgen(js_name = deleteHeaderFooter)]
    pub fn delete_header_footer(
        &mut self,
        section_idx: u32,
        is_header: bool,
        apply_to: u32,
    ) -> Result<String, JsValue> {
        self.delete_header_footer_native(section_idx as usize, is_header, apply_to as u8)
            .map_err(|e| e.into())
    }

    /// 문서 전체의 머리말/꼬리말 목록을 반환한다.
    #[wasm_bindgen(js_name = getHeaderFooterList)]
    pub fn get_header_footer_list(
        &self,
        current_section_idx: u32,
        current_is_header: bool,
        current_apply_to: u32,
    ) -> Result<String, JsValue> {
        self.get_header_footer_list_native(
            current_section_idx as usize,
            current_is_header,
            current_apply_to as u8,
        )
        .map_err(|e| e.into())
    }

    /// 페이지 단위로 이전/다음 머리말·꼬리말로 이동한다.
    ///
    /// 반환: JSON `{"ok":true,"pageIndex":N,"sectionIdx":N,"isHeader":bool,"applyTo":N}`
    /// 또는 더 이상 이동할 페이지가 없으면 `{"ok":false}`
    #[wasm_bindgen(js_name = navigateHeaderFooterByPage)]
    pub fn navigate_header_footer_by_page(
        &self,
        current_page: u32,
        is_header: bool,
        direction: i32,
    ) -> Result<String, JsValue> {
        self.navigate_header_footer_by_page_native(current_page, is_header, direction)
            .map_err(|e| e.into())
    }

    /// 머리말/꼬리말 감추기를 토글한다 (현재 쪽만).
    ///
    /// 반환: JSON `{"hidden":true/false}` — 토글 후 상태
    #[wasm_bindgen(js_name = toggleHideHeaderFooter)]
    pub fn toggle_hide_header_footer(
        &mut self,
        page_index: u32,
        is_header: bool,
    ) -> Result<String, JsValue> {
        self.toggle_hide_header_footer_native(page_index, is_header)
            .map_err(|e| e.into())
    }

    /// 표 셀 내부 커서 위치의 픽셀 좌표를 반환한다.
    ///
    /// 반환: JSON `{"pageIndex":N,"x":F,"y":F,"height":F}`
    #[wasm_bindgen(js_name = getCursorRectInCell)]
    pub fn get_cursor_rect_in_cell(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    // ─── Phase 3: 커서 이동 API ──────────────────────────────

    /// 문단 내 줄 정보를 반환한다 (커서 수직 이동/Home/End용).
    ///
    /// 반환: JSON `{"lineIndex":N,"lineCount":N,"charStart":N,"charEnd":N}`
    #[wasm_bindgen(js_name = getLineInfo)]
    pub fn get_line_info(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_line_info_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내 문단의 줄 정보를 반환한다.
    ///
    /// 반환: JSON `{"lineIndex":N,"lineCount":N,"charStart":N,"charEnd":N}`
    #[wasm_bindgen(js_name = getLineInfoInCell)]
    pub fn get_line_info_in_cell(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_line_info_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 경로가 가리키는 문단의 줄 정보를 반환한다 (표 안의 표 칸).
    ///
    /// path_json: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`
    /// 반환: JSON `{"lineIndex":N,"lineCount":N,"charStart":N,"charEnd":N}` — `getLineInfoInCell` 과
    /// 같은 모양. 한 단계 경로는 `getLineInfoInCell` 과 같다.
    #[wasm_bindgen(js_name = getLineInfoInCellByPath)]
    pub fn get_line_info_in_cell_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_line_info_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 문서에 저장된 캐럿 위치를 반환한다 (문서 로딩 시 캐럿 자동 배치용).
    ///
    /// 반환: JSON `{"sectionIndex":N,"paragraphIndex":N,"charOffset":N}`
    #[wasm_bindgen(js_name = getCaretPosition)]
    pub fn get_caret_position(&self) -> Result<String, JsValue> {
        self.get_caret_position_native().map_err(|e| e.into())
    }

    /// [#4180] 저장 직전 UI 캐럿을 문서 캐럿 메타데이터에 반영한다
    /// (한컴 의미론: 저장 시점 캐럿). 범위 밖 위치는 무시 — 저장을 막지 않는다.
    #[wasm_bindgen(js_name = setCaretPosition)]
    pub fn set_caret_position(&mut self, section_idx: u32, para_idx: u32, char_offset: u32) {
        self.set_caret_position_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        );
    }

    /// 표의 행/열/셀 수를 반환한다.
    ///
    /// 반환: JSON `{"rowCount":N,"colCount":N,"cellCount":N}`
    #[wasm_bindgen(js_name = getTableDimensions)]
    pub fn get_table_dimensions(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_table_dimensions_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀의 행/열/병합 정보를 반환한다.
    ///
    /// 반환: JSON `{"row":N,"col":N,"rowSpan":N,"colSpan":N}`
    #[wasm_bindgen(js_name = getCellInfo)]
    pub fn get_cell_info(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_cell_info_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 속성을 조회한다.
    ///
    /// 반환: JSON `{width, height, paddingLeft, paddingRight, paddingTop, paddingBottom, applyInnerMargin, verticalAlign, textDirection, isHeader, cellProtect, fieldName, editableInForm, ...borderFill}`
    #[wasm_bindgen(js_name = getCellPropertiesByPath)]
    pub fn get_cell_properties_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        let path = parse_cell_path_arg(cell_path_json)?;
        self.get_cell_properties_by_cell_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = getCellProperties)]
    pub fn get_cell_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_cell_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 고유 속성을 조회한다.
    ///
    /// cellzone overlay를 합성하지 않고 셀 자체의 borderFill만 반환한다.
    #[wasm_bindgen(js_name = getCellOwnProperties)]
    pub fn get_cell_own_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_cell_own_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 속성을 수정한다.
    ///
    /// 반환: JSON `{"ok":true,"changes":[{cellIdx,beforeId,afterId}...],
    /// "borderFillLenBefore":N,"docInfoDirtyBefore":bool}` — changes 는 [#5959]
    /// borderFillId 전환 기록(target+이웃)이다.
    #[wasm_bindgen(js_name = setCellProperties)]
    pub fn set_cell_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.set_cell_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 선택 영역을 하나의 셀처럼 취급하는 cellzone 테두리/배경 속성을 적용한다.
    ///
    /// 반환: JSON `{"ok":true,"startRow":...,"borderFillId":...,"zoneBeforeId":...,
    /// "borderFillLenBefore":...,"docInfoDirtyBefore":...}`
    #[wasm_bindgen(js_name = setCellZoneProperties)]
    pub fn set_cell_zone_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.set_cell_zone_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            start_row as u16,
            start_col as u16,
            end_row as u16,
            end_col as u16,
            json,
        )
        .map_err(|e| e.into())
    }

    /// [#5959] 셀/zone border_fill_id 직접 대입 (undo·redo 전용).
    ///
    /// 스타일 테이블을 건드리지 않고 execute 의 변경 기록을 되돌린다.
    /// json: `{"cells":[{"cellIdx":0,"id":3}],"zones":[{"startRow":..,"startCol":..,
    /// "endRow":..,"endCol":..,"id":5}]}` — zone `id` 가 null 이면 그 범위의 zone 을
    /// 제거한다. 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = applyCellBorderFillIds)]
    pub fn apply_cell_border_fill_ids(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.apply_cell_border_fill_ids_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// Discard source-border fragments owned by an evicted undo entry.
    #[wasm_bindgen(js_name = discardBorderPaintUndo)]
    pub fn discard_border_paint_undo(&mut self, id: u32) {
        self.discard_border_paint_undo_native(id);
    }

    /// [#5959] 이번 apply 가 push 한 BorderFill 꼬리 항목을 절단한다.
    ///
    /// json: `{"fromLen":12,"dirtyWas":false}` — `from_len` 위 항목을 모두 잘라내고,
    /// 원래 길이로 돌아왔으면 dirty 플래그를 `dirtyWas` 로 원복한다.
    /// 반환: JSON `{"ok":true,"discarded":N,"fullyDiscarded":bool}`
    #[wasm_bindgen(js_name = removeBorderFillTails)]
    pub fn remove_border_fill_tails(&mut self, json: &str) -> Result<String, JsValue> {
        self.remove_border_fill_tails_native(json)
            .map_err(|e| e.into())
    }

    /// 표 칸 배경을 그림으로 채운다 — 한/글 [표/셀 속성]→[테두리/배경]→[배경]→[그림]
    /// (크기에 맞추어).
    ///
    /// 칸의 테두리·대각선은 그대로 두고 채우기만 그림으로 바꾼 BorderFill 을 칸에 단다.
    /// 다른 칸 배경과 같은 그림(바이트·확장자)이면 그림 자원과 BorderFill 을 함께 쓴다.
    /// 반환: JSON `{"ok":true,"changes":[{cellIdx,beforeId,afterId}],"zones":[],
    /// "borderFillLenBefore":N,"docInfoDirtyBefore":bool,"binDataId":M}` — 되돌리기는
    /// `setCellProperties` 와 같이 `applyCellBorderFillIds` + `removeBorderFillTails` 로 한다.
    #[wasm_bindgen(js_name = setCellBackgroundImage)]
    pub fn set_cell_background_image(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        image_data: &[u8],
        extension: &str,
    ) -> Result<String, JsValue> {
        self.set_cell_background_image_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            image_data,
            extension,
        )
        .map_err(|e| e.into())
    }

    /// 표 칸 배경 그림을 지운다. 테두리·대각선은 그대로 두고 그림 채우기만 뺀다.
    /// 칸에 그림이 없으면 `changes` 가 비고 문서는 그대로다.
    /// 반환: JSON `{"ok":true,"changes":[...],"zones":[],"borderFillLenBefore":N,
    /// "docInfoDirtyBefore":bool}` (되돌리기는 `setCellBackgroundImage` 와 같다)
    #[wasm_bindgen(js_name = clearCellBackgroundImage)]
    pub fn clear_cell_background_image(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        self.clear_cell_background_image_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 여러 셀의 width/height를 한 번에 조절한다 (배치).
    ///
    /// json: `[{"cellIdx":0,"widthDelta":150},{"cellIdx":2,"heightDelta":-100}]`
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = resizeTableCells)]
    pub fn resize_table_cells(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.resize_table_cells_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 셀 블록의 너비 또는 높이를 같게 맞춘다 (한컴 [표 - 셀 너비를 같게 / 셀 높이를 같게]).
    ///
    /// 블록은 격자 행·열 범위(양 끝 포함)의 직사각형이고 `axis`는 `"width"` 또는 `"height"`다.
    /// 블록 밖 셀이 제자리를 지키도록 표 격자를 다시 나눈다. 블록의 셀이 이미 거의 같은 크기면
    /// (50HU 이내) 문서를 바꾸지 않는다.
    /// 반환: JSON `{"ok":true,"changed":B,"rowCount":N,"colCount":M,"cellMap":[..]}` —
    /// `cellMap[옛 셀 번호]`는 새 셀 번호다. `changed`가 `false`면 표를 그대로 두었다.
    #[wasm_bindgen(js_name = equalizeTableCellSizes)]
    #[allow(clippy::too_many_arguments)]
    pub fn equalize_table_cell_sizes(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        axis: &str,
    ) -> Result<String, JsValue> {
        let axis = match axis {
            "width" => crate::model::table::CellSizeAxis::Width,
            "height" => crate::model::table::CellSizeAxis::Height,
            _ => return Err(JsValue::from_str("axis는 width 또는 height입니다")),
        };
        self.equalize_table_cell_sizes_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            (start_row, start_col, end_row, end_col),
            axis,
        )
        .map_err(|e| e.into())
    }

    /// 셀 블록의 현재 칸 오른쪽(아래) 경계를 블록이 덮는 행(열)에서만 옮긴다 (한/글 셀 블록 +
    /// Shift+방향키: 고른 칸만 크기를 바꾸고 표 크기는 그대로).
    ///
    /// `axis`가 `"width"`면 `cell_idx` 칸의 오른쪽 경계를 `block_start..=block_end` 행에서,
    /// `"height"`면 아래 경계를 그 범위의 열에서 `delta`(HWPUNIT, 오른쪽·아래가 +)만큼 옮긴다.
    /// 경계에 닿은 이웃 칸이 그만큼 줄거나 늘고, 블록 밖 행(열)의 경계는 제자리에 남아 표 격자를
    /// 다시 나눈다. 줄어드는 칸은 내용 높이(너비는 최소 칸 크기)까지만 줄인다.
    /// 반환: JSON `{"ok":true,"changed":false}`(마지막 열·행이거나 더 옮길 수 없음, 문서 그대로) 또는
    /// `{"ok":true,"changed":true,"rowCount":N,"colCount":M,"cellMap":[..]}` —
    /// `cellMap[옛 칸 번호]`는 새 칸 번호다.
    #[wasm_bindgen(js_name = moveTableCellEdge)]
    #[allow(clippy::too_many_arguments)]
    pub fn move_table_cell_edge(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        block_start: u16,
        block_end: u16,
        axis: &str,
        delta: i32,
    ) -> Result<String, JsValue> {
        let axis = cell_edge_axis(axis)?;
        self.move_table_cell_edge_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            (block_start, block_end),
            axis,
            delta,
        )
        .map_err(|e| e.into())
    }

    /// [#7189] 중첩 표의 셀 크기를 셀 경로로 조절한다 (배치).
    ///
    /// `cell_path_json`: `[{"controlIndex":0,"cellIndex":0,"cellParaIndex":9},...]`
    /// 마지막 항목이 조절할 표를 가리킨다. 깊이 1 이면 평면 API 와 같은 경로로 처리한다.
    #[wasm_bindgen(js_name = resizeTableCellsByPath)]
    pub fn resize_table_cells_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = parse_cell_path_arg(cell_path_json)?;
        self.resize_table_cells_by_cell_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            json,
        )
        .map_err(|e| e.into())
    }

    // ── 표 구조·속성 호출의 셀 경로판 (#9146) ──
    //
    // `cell_path_json`은 `getTableDimensionsByPath`와 같은 표 경로 규약(`parse_table_path`)을
    // 따른다. 앞 단계는 `controlIndex`·`cellIndex`·`cellParaIndex` 세 필드가 모두 필요하고,
    // 마지막 단계는 대상 표를 고르므로 `controlIndex`만 필수다(`cellIndex`·`cellParaIndex`는
    // 생략할 수 있고 주어져도 쓰지 않는다). 깊이 1이면 평면 호출로 위임하고, 첫 단계만 글상자를
    // 허용한다. 잘못된 경로·개체 테두리 표·안쪽 표 캡션 변경은 문서를 바꾸지 않고 오류를 돌려준다.

    /// 경로가 가리키는 표에서 칸 경계를 옮긴다 (`moveTableCellEdge`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = moveTableCellEdgeByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn move_table_cell_edge_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
        block_start: u16,
        block_end: u16,
        axis: &str,
        delta: i32,
    ) -> Result<String, JsValue> {
        let axis = cell_edge_axis(axis)?;
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.move_table_cell_edge_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
            (block_start, block_end),
            axis,
            delta,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에서 셀 블록의 너비 또는 높이를 같게 맞춘다 (`equalizeTableCellSizes`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다. 응답은 평면과 같다.
    #[wasm_bindgen(js_name = equalizeTableCellSizesByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn equalize_table_cell_sizes_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        axis: &str,
    ) -> Result<String, JsValue> {
        let axis = cell_edge_axis(axis)?;
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.equalize_table_cell_sizes_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            (start_row, start_col, end_row, end_col),
            axis,
        )
        .map_err(|e| e.into())
    }

    /// [#10403] 표 개체 손잡이(e·s·se) 끌기 — 경로가 가리키는 표를 새 표 크기(HWPUNIT, 표 선언 크기 기준)로
    /// 비례 조절한다.
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다(깊이 1 이면 본문 표).
    /// 0 이하인 방향은 그대로 둔다. 응답: `{"ok":true,"changed":bool}`.
    #[wasm_bindgen(js_name = scaleTableByPath)]
    pub fn scale_table_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        new_width: i32,
        new_height: i32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        let size = |value: i32| u32::try_from(value).ok().filter(|&value| value > 0);
        self.scale_table_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            size(new_width),
            size(new_height),
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에 행을 삽입한다 (`insertTableRow`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = insertTableRowByPath)]
    pub fn insert_table_row_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        row_idx: u32,
        below: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.insert_table_row_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(row_idx)?,
            below,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에 열을 삽입한다 (`insertTableColumn`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = insertTableColumnByPath)]
    pub fn insert_table_column_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        col_idx: u32,
        right: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.insert_table_column_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(col_idx)?,
            right,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에서 행을 삭제한다 (`deleteTableRow`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = deleteTableRowByPath)]
    pub fn delete_table_row_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        row_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.delete_table_row_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(row_idx)?,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에서 열을 삭제한다 (`deleteTableColumn`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = deleteTableColumnByPath)]
    pub fn delete_table_column_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        col_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.delete_table_column_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(col_idx)?,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 셀을 병합한다 (`mergeTableCells`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = mergeTableCellsByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn merge_table_cells_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.merge_table_cells_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(start_row)?,
            row_index_from_u32(start_col)?,
            row_index_from_u32(end_row)?,
            row_index_from_u32(end_col)?,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 병합된 셀을 나눈다 (`splitTableCell`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = splitTableCellByPath)]
    pub fn split_table_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        row: u32,
        col: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.split_table_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(row)?,
            row_index_from_u32(col)?,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 셀을 N줄 × M칸으로 나눈다 (`splitTableCellInto`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = splitTableCellIntoByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn split_table_cell_into_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        row: u32,
        col: u32,
        n_rows: u32,
        m_cols: u32,
        equal_row_height: bool,
        merge_first: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.split_table_cell_into_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(row)?,
            row_index_from_u32(col)?,
            row_index_from_u32(n_rows)?,
            row_index_from_u32(m_cols)?,
            equal_row_height,
            merge_first,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 범위 셀을 N줄 × M칸으로 나눈다 (`splitTableCellsInRange`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = splitTableCellsInRangeByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn split_table_cells_in_range_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
        n_rows: u32,
        m_cols: u32,
        equal_row_height: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.split_table_cells_in_range_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(start_row)?,
            row_index_from_u32(start_col)?,
            row_index_from_u32(end_row)?,
            row_index_from_u32(end_col)?,
            row_index_from_u32(n_rows)?,
            row_index_from_u32(m_cols)?,
            equal_row_height,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 셀 속성을 수정한다 (`setCellProperties`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = setCellPropertiesByPath)]
    pub fn set_cell_properties_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.set_cell_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 셀 고유 속성(cellzone 제외)을 조회한다 (`getCellOwnProperties`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = getCellOwnPropertiesByPath)]
    pub fn get_cell_own_properties_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.get_cell_own_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에 cellzone 테두리·배경을 적용한다 (`setCellZoneProperties`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = setCellZonePropertiesByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_cell_zone_properties_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        start_row: u32,
        start_col: u32,
        end_row: u32,
        end_col: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.set_cell_zone_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(start_row)?,
            row_index_from_u32(start_col)?,
            row_index_from_u32(end_row)?,
            row_index_from_u32(end_col)?,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 셀·zone `borderFillId`를 직접 대입한다 (`applyCellBorderFillIds`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = applyCellBorderFillIdsByPath)]
    pub fn apply_cell_border_fill_ids_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.apply_cell_border_fill_ids_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 칸 배경을 그림으로 채운다 (`setCellBackgroundImage`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = setCellBackgroundImageByPath)]
    pub fn set_cell_background_image_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
        image_data: &[u8],
        extension: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.set_cell_background_image_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
            image_data,
            extension,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 칸 배경 그림을 지운다 (`clearCellBackgroundImage`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = clearCellBackgroundImageByPath)]
    pub fn clear_cell_background_image_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.clear_cell_background_image_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            cell_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 속성을 조회한다 (`getTableProperties`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = getTablePropertiesByPath)]
    pub fn get_table_properties_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.get_table_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표의 속성을 수정한다 (`setTableProperties`의 경로판).
    /// 안쪽 표의 캡션을 넣거나 빼거나 바꾸는 JSON은 거절한다.
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    #[wasm_bindgen(js_name = setTablePropertiesByPath)]
    pub fn set_table_properties_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.set_table_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표를 지정 행에서 두 개로 나눈다 (`splitTable`의 경로판).
    /// 두 표는 같은 칸(글상자) 안에 남는다.
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    /// 반환값: JSON `{"ok":true,"frontRows":<N>,"backCellParaIdx":<K>}` — `K`는 그 칸에서 뒤
    /// 표가 든 문단 번호다. 깊이 1이면 `splitTable`의 반환(`backParaIdx`)을 그대로 돌려준다.
    #[wasm_bindgen(js_name = splitTableByPath)]
    pub fn split_table_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        at_row: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.split_table_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            row_index_from_u32(at_row)?,
        )
        .map_err(|e| e.into())
    }

    /// 경로가 가리키는 표에 같은 칸(글상자)의 다음 표를 이어 붙인다
    /// (`mergeTableWithNext`의 경로판).
    ///
    /// `cell_path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다.
    /// 반환값: JSON `{"ok":true,"rowCount":<N>}`
    #[wasm_bindgen(js_name = mergeTableWithNextByPath)]
    pub fn merge_table_with_next_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(cell_path_json).map_err(JsValue::from)?;
        self.merge_table_with_next_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = canMoveStandaloneTable)]
    pub fn can_move_standalone_table(
        &self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> bool {
        self.can_move_standalone_table_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
    }

    #[wasm_bindgen(js_name = moveStandaloneTable)]
    pub fn move_standalone_table(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        before_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.move_standalone_table_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            before_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표의 위치 오프셋(vertical_offset, horizontal_offset)을 이동한다.
    ///
    /// delta_h, delta_v: HWPUNIT 단위 이동량 (양수=오른쪽/아래, 음수=왼쪽/위)
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = moveTableOffset)]
    pub fn move_table_offset(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        delta_h: i32,
        delta_v: i32,
    ) -> Result<String, JsValue> {
        self.move_table_offset_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            delta_h,
            delta_v,
        )
        .map_err(|e| e.into())
    }

    /// 표 속성을 조회한다.
    ///
    /// 반환: JSON `{cellSpacing, paddingLeft, paddingRight, paddingTop, paddingBottom, pageBreak, repeatHeader}`
    #[wasm_bindgen(js_name = getTableProperties)]
    pub fn get_table_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_table_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 속성을 수정한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = setTableProperties)]
    pub fn set_table_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.set_table_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 표의 모든 셀 bbox를 반환한다 (F5 셀 선택 모드용).
    ///
    /// 반환: JSON `[{cellIdx, row, col, rowSpan, colSpan, pageIndex, x, y, w, h}, ...]`
    #[wasm_bindgen(js_name = getTableCellBboxes)]
    pub fn get_table_cell_bboxes(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        page_hint: Option<u32>,
    ) -> Result<String, JsValue> {
        self.get_table_cell_bboxes_from_page(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            page_hint.unwrap_or(0) as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 전체의 바운딩박스를 반환한다.
    ///
    /// 반환: JSON `{"pageIndex":<N>,"x":<f>,"y":<f>,"width":<f>,"height":<f>}`
    #[wasm_bindgen(js_name = getTableBBox)]
    pub fn get_table_bbox(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_table_bbox_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 지정 page 에 배치된 표 fragment 의 바운딩박스를 반환한다 (#2400).
    ///
    /// 반환: JSON `{"pageIndex":<N>,"x":<f>,"y":<f>,"width":<f>,"height":<f>}`
    #[wasm_bindgen(js_name = getTableBBoxAtPage)]
    pub fn get_table_bbox_at_page(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        page_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_table_bbox_at_page_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            page_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [Task #919] 글상자/도형 컨트롤의 페이지 좌표 바운딩박스를 반환한다.
    ///
    /// 반환: JSON `{"pageIndex":<N>,"x":<f>,"y":<f>,"width":<f>,"height":<f>}`
    /// studio 의 `isShapeBorderClick` 헬퍼에서 외곽 경계선 클릭 판별에 사용.
    #[wasm_bindgen(js_name = getShapeBBox)]
    pub fn get_shape_bbox(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_shape_bbox_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 컨트롤을 문단에서 삭제한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = deleteTableControl)]
    pub fn delete_table_control(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_table_control_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 커서 위치에 새 표를 삽입한다.
    ///
    /// 반환: JSON `{"ok":true,"paraIdx":<N>,"controlIdx":0}`
    #[wasm_bindgen(js_name = createTable)]
    pub fn create_table(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        row_count: u32,
        col_count: u32,
    ) -> Result<String, JsValue> {
        self.create_table_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            row_count as u16,
            col_count as u16,
        )
        .map_err(|e| e.into())
    }

    /// 커서 위치에 표를 삽입한다 (확장, JSON 옵션).
    ///
    /// options JSON: { sectionIdx, paraIdx, charOffset, rowCount, colCount,
    ///                 treatAsChar?: bool, colWidths?: [u32, ...], rowHeights?: [u32, ...] }
    ///
    /// `colWidths`·`rowHeights` 는 HWPUNIT 이고 `treatAsChar` 와 상관없이 적용한다. 개수가
    /// 열·행 수와 다르면 무시하고 기본 크기로 만든다.
    #[wasm_bindgen(js_name = createTableEx)]
    pub fn create_table_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_bool, json_u32};
        let section_idx = json_u32(options_json, "sectionIdx").unwrap_or(0) as usize;
        let para_idx = json_u32(options_json, "paraIdx").unwrap_or(0) as usize;
        let char_offset = json_u32(options_json, "charOffset").unwrap_or(0) as usize;
        // 16비트를 넘는 행·열 수는 잘라 만들지 않고 0 으로 넘겨 범위 오류로 거부하게 한다.
        let table_size = |key| u16::try_from(json_u32(options_json, key).unwrap_or(2)).unwrap_or(0);
        let row_count = table_size("rowCount");
        let col_count = table_size("colCount");
        let treat_as_char = json_bool(options_json, "treatAsChar").unwrap_or(false);
        fn parse_u32_array(json: &str, key: &str) -> Option<Vec<u32>> {
            if let Some(start) = json.find(&format!("\"{}\"", key)) {
                let rest = &json[start..];
                if let Some(arr_start) = rest.find('[') {
                    if let Some(arr_end) = rest[arr_start..].find(']') {
                        let arr_str = &rest[arr_start + 1..arr_start + arr_end];
                        let nums: Vec<u32> = arr_str
                            .split(',')
                            .filter_map(|s| s.trim().parse::<u32>().ok())
                            .collect();
                        if !nums.is_empty() {
                            Some(nums)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        }
        let col_widths = parse_u32_array(options_json, "colWidths");
        let row_heights = parse_u32_array(options_json, "rowHeights");

        self.create_table_ex_native(
            section_idx,
            para_idx,
            char_offset,
            row_count,
            col_count,
            treat_as_char,
            col_widths.as_deref(),
            row_heights.as_deref(),
        )
        .map_err(|e| e.into())
    }

    /// [#8262] 표 칸 안 문단에 표를 만든다 — 셀 경로라 깊이에 상관없다.
    ///
    /// `cell_path_json`: 다른 by-path API 와 같은 `[{controlIndex, cellIndex, cellParaIndex}, ...]`.
    /// 마지막 마디의 `cellParaIndex` 가 캐럿이 있는 칸 문단, `char_offset` 은 그 문단의 캐럿 offset.
    ///
    /// options JSON: `{ rowCount, colCount, colWidths?: [u32, ...], rowHeights?: [u32, ...],
    ///                 treatAsChar?: bool }` — `treatAsChar` 기본값은 참(글자처럼 취급)이다.
    /// 거짓이면 한/글 12.30처럼 자리 차지 표를 만든다. 경로의 첫 마디가 머리말·꼬리말
    /// (`{controlIndex: 머리말 컨트롤, cellIndex: 0, cellParaIndex: 머리말 문단}`)이면 그 문단에 만든다.
    ///
    /// 반환: `{"ok":true,"cellParaIdx":N,"controlIdx":0,"cellPath":[..안쪽 표 첫 칸까지]}`
    #[wasm_bindgen(js_name = createTableInCellByPath)]
    pub fn create_table_in_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        char_offset: u32,
        options_json: &str,
    ) -> Result<String, JsValue> {
        let options: serde_json::Value = serde_json::from_str(options_json)
            .map_err(|e| JsValue::from_str(&format!("options JSON 파싱 실패: {}", e)))?;
        let treat_as_char = options
            .get("treatAsChar")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let count = |key: &str, default: u64| -> u16 {
            options.get(key).and_then(|v| v.as_u64()).unwrap_or(default) as u16
        };
        let hu_list = |key: &str| -> Option<Vec<u32>> {
            let list: Vec<u32> = options
                .get(key)?
                .as_array()?
                .iter()
                .filter_map(|v| v.as_u64().map(|n| n as u32))
                .collect();
            (!list.is_empty()).then_some(list)
        };
        let path = crate::document_core::DocumentCore::parse_cell_path(cell_path_json)
            .map_err(|e| -> JsValue { e.into() })?;
        let col_widths = hu_list("colWidths");
        let row_heights = hu_list("rowHeights");

        self.create_table_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            count("rowCount", 2),
            count("colCount", 2),
            col_widths.as_deref(),
            row_heights.as_deref(),
            treat_as_char,
        )
        .map_err(|e| e.into())
    }

    /// 커서 위치에 그림을 삽입한다.
    ///
    /// image_data: 이미지 바이너리 데이터 (PNG/JPG/GIF/BMP 등)
    /// width, height: HWPUNIT 단위 크기
    /// extension: 파일 확장자 (jpg, png 등)
    ///
    /// 반환:
    /// - 본문 inline: `{"ok":true,"paraIdx":<N>,"controlIdx":0}`
    /// - 셀 floating (#1151): `{"ok":true,"paraIdx":<table_para>,"controlIdx":<new_sibling_idx>}`
    ///
    /// `cell_path_json` 이 빈 문자열 또는 `"[]"` 면 본문 inline 삽입. 그 외에는
    /// 표 셀 영역에 floating picture (한컴 정합) 로 삽입한다.
    /// 예: `[{"controlIndex":0,"cellIndex":2,"cellParaIndex":0}]`
    /// [Task #1151 v8 결함 C] `paper_offset_x_hu / paper_offset_y_hu` 는 사용자가 셀 안에
    /// 클릭/드래그한 위치 (paper-relative HU). studio 의 finishImagePlacement 가 drag 좌표를
    /// 변환하여 전달. JS 측에서 `undefined` 전달 시 (또는 음수) wasm 이 셀 좌상단을 default 사용
    /// — 기존 동작 호환.
    #[wasm_bindgen(js_name = insertPicture)]
    #[allow(clippy::too_many_arguments)]
    pub fn insert_picture(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        cell_path_json: &str,
        image_data: &[u8],
        width: u32,
        height: u32,
        natural_width_px: u32,
        natural_height_px: u32,
        extension: &str,
        description: &str,
        paper_offset_x_hu: Option<i32>,
        paper_offset_y_hu: Option<i32>,
    ) -> Result<String, JsValue> {
        let cell_path: Vec<(usize, usize, usize)> =
            if cell_path_json.is_empty() || cell_path_json == "[]" {
                Vec::new()
            } else {
                DocumentCore::parse_cell_path(cell_path_json).map_err(JsValue::from)?
            };
        self.insert_picture_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            &cell_path,
            image_data,
            width,
            height,
            natural_width_px,
            natural_height_px,
            extension,
            description,
            paper_offset_x_hu,
            paper_offset_y_hu,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 안 문단에 그림을 넣는다 — 서명·도장처럼 셀과 함께 움직여야 하는 그림.
    ///
    /// `insertPicture` 의 셀 분기는 그림을 표 밖 본문 문단에 띄운다. 이 API 는 그림을
    /// `cell_path_json` 이 가리키는 셀 문단의 컨트롤로 넣는다(가로 기준 단, 세로 기준 문단,
    /// 한컴 저장본과 같은 구조). `offset_x_hu`/`offset_y_hu` 는 그 기준의 HWPUNIT(음수 허용).
    /// 반환 `controlIdx` 는 셀 문단 안 번호다 — 속성은 `setCellPicturePropertiesByPath` 로 바꾼다.
    #[wasm_bindgen(js_name = insertPictureInCell)]
    #[allow(clippy::too_many_arguments)]
    pub fn insert_picture_in_cell(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        cell_path_json: &str,
        image_data: &[u8],
        width: u32,
        height: u32,
        natural_width_px: u32,
        natural_height_px: u32,
        extension: &str,
        description: &str,
        offset_x_hu: Option<i32>,
        offset_y_hu: Option<i32>,
    ) -> Result<String, JsValue> {
        let cell_path = DocumentCore::parse_cell_path(cell_path_json).map_err(JsValue::from)?;
        self.insert_picture_in_cell_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            &cell_path,
            image_data,
            width,
            height,
            natural_width_px,
            natural_height_px,
            extension,
            description,
            offset_x_hu,
            offset_y_hu,
        )
        .map_err(|e| e.into())
    }

    /// 띄운 그림·표를 다른 문단으로 옮겨 붙인다 (다른 쪽으로 끌어 놓기).
    /// 인수와 반환은 `relocateFloatingPicture` 와 같다.
    #[wasm_bindgen(js_name = relocateFloatingControl)]
    #[allow(clippy::too_many_arguments)]
    pub fn relocate_floating_control(
        &mut self,
        src_section: u32,
        src_para: u32,
        src_cell_path_json: &str,
        src_control: u32,
        dst_section: u32,
        dst_para: u32,
        dst_char_offset: u32,
        dst_cell_path_json: &str,
        horz_offset: i32,
        vert_offset: i32,
    ) -> Result<String, JsValue> {
        let src_path = DocumentCore::parse_cell_path(src_cell_path_json).map_err(JsValue::from)?;
        let dst_path = DocumentCore::parse_cell_path(dst_cell_path_json).map_err(JsValue::from)?;
        self.relocate_floating_control_native(
            src_section as usize,
            src_para as usize,
            &src_path,
            src_control as usize,
            dst_section as usize,
            dst_para as usize,
            dst_char_offset as usize,
            &dst_path,
            horz_offset,
            vert_offset,
        )
        .map_err(|e| e.into())
    }

    /// 띄운 그림을 다른 문단·셀 문단으로 옮겨 붙인다 (다른 쪽으로 끌어 놓기).
    /// 셀 경로 JSON 이 `[]` 이면 본문 문단이다.
    #[wasm_bindgen(js_name = relocateFloatingPicture)]
    #[allow(clippy::too_many_arguments)]
    pub fn relocate_floating_picture(
        &mut self,
        src_section: u32,
        src_para: u32,
        src_cell_path_json: &str,
        src_control: u32,
        dst_section: u32,
        dst_para: u32,
        dst_char_offset: u32,
        dst_cell_path_json: &str,
        horz_offset: i32,
        vert_offset: i32,
    ) -> Result<String, JsValue> {
        let src_path = DocumentCore::parse_cell_path(src_cell_path_json).map_err(JsValue::from)?;
        let dst_path = DocumentCore::parse_cell_path(dst_cell_path_json).map_err(JsValue::from)?;
        self.relocate_floating_picture_native(
            src_section as usize,
            src_para as usize,
            &src_path,
            src_control as usize,
            dst_section as usize,
            dst_para as usize,
            dst_char_offset as usize,
            &dst_path,
            horz_offset,
            vert_offset,
        )
        .map_err(|e| e.into())
    }

    /// 커서 위치에 그림을 삽입한다 (확장, options object — #1413).
    ///
    /// positional `insertPicture` 와 동일 동작의 얇은 어댑터. 이미지 바이너리는 별도
    /// `image_data` 인자(Uint8Array)로 받고, 나머지는 JSON options 로 받는다. 필드 추가/
    /// 순서 변경 시 호출부 영향이 작다.
    ///
    /// options JSON 키 (positional 과 동일 의미, camelCase):
    /// `{ sectionIdx, paraIdx, charOffset?, cellPath?: string, width, height,
    ///    naturalWidthPx, naturalHeightPx, extension?, description?,
    ///    paperOffsetXHu?: number|null, paperOffsetYHu?: number|null }`
    /// - `cellPath` 는 cell_path_json 문자열(빈 문자열/`"[]"` 이면 본문 inline).
    /// - 반환값은 `insertPicture` 와 동일.
    #[wasm_bindgen(js_name = insertPictureEx)]
    pub fn insert_picture_ex(
        &mut self,
        options_json: &str,
        image_data: &[u8],
    ) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_i32, json_str, json_u32};
        let section_idx = json_u32(options_json, "sectionIdx").unwrap_or(0);
        let para_idx = json_u32(options_json, "paraIdx").unwrap_or(0);
        let char_offset = json_u32(options_json, "charOffset").unwrap_or(0);
        let cell_path_json = json_str(options_json, "cellPath").unwrap_or_default();
        let width = json_u32(options_json, "width").unwrap_or(0);
        let height = json_u32(options_json, "height").unwrap_or(0);
        let natural_width_px = json_u32(options_json, "naturalWidthPx").unwrap_or(0);
        let natural_height_px = json_u32(options_json, "naturalHeightPx").unwrap_or(0);
        let extension = json_str(options_json, "extension").unwrap_or_default();
        let description = json_str(options_json, "description").unwrap_or_default();
        // paperOffset 은 키 부재 시 None(셀 좌상단 default) — positional 의 Option 동작과 동일.
        let paper_offset_x_hu = json_i32(options_json, "paperOffsetXHu");
        let paper_offset_y_hu = json_i32(options_json, "paperOffsetYHu");

        let cell_path: Vec<(usize, usize, usize)> =
            if cell_path_json.is_empty() || cell_path_json == "[]" {
                Vec::new()
            } else {
                DocumentCore::parse_cell_path(&cell_path_json).map_err(JsValue::from)?
            };
        self.insert_picture_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            &cell_path,
            image_data,
            width,
            height,
            natural_width_px,
            natural_height_px,
            &extension,
            &description,
            paper_offset_x_hu,
            paper_offset_y_hu,
        )
        .map_err(|e| e.into())
    }

    /// [Task #2230] 기존 Picture 컨트롤에 이미지를 지정한다 — 그림 미지정
    /// placeholder(missing image 컨트롤)의 편집 뷰 그림 삽입.
    ///
    /// `cell_path_json` 이 빈 문자열 또는 `"[]"` 면 본문 문단의 컨트롤,
    /// 그 외에는 셀/글상자 안 문단의 컨트롤을 대상으로 한다. 개체 틀 크기는
    /// 유지되고(한컴 placeholder 는 틀에 그림을 맞춤) BinData 등록 규칙은
    /// insertPicture 와 공유한다.
    ///
    /// 반환: `{"ok":true,"binDataId":<N>}`
    #[wasm_bindgen(js_name = assignPictureImage)]
    #[allow(clippy::too_many_arguments)]
    pub fn assign_picture_image(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        control_idx: u32,
        image_data: &[u8],
        natural_width_px: u32,
        natural_height_px: u32,
        extension: &str,
    ) -> Result<String, JsValue> {
        let cell_path: Vec<(usize, usize, usize)> =
            if cell_path_json.is_empty() || cell_path_json == "[]" {
                Vec::new()
            } else {
                DocumentCore::parse_cell_path(cell_path_json).map_err(JsValue::from)?
            };
        self.assign_picture_image_native(
            section_idx as usize,
            parent_para_idx as usize,
            &cell_path,
            control_idx as usize,
            image_data,
            natural_width_px,
            natural_height_px,
            extension,
        )
        .map_err(|e| e.into())
    }

    /// [Task #1142] 외부 file path 그림 reference 목록을 구조화된 JSON 배열로 반환한다.
    ///
    /// 반환: JSON 배열 `[{ key, binDataId, originalPath, basename, extension, loaded }, ...]`
    #[wasm_bindgen(js_name = getExternalImageReferences)]
    pub fn get_external_image_references(&self) -> String {
        serde_json::to_string(&collect_external_image_references(self.document()))
            .unwrap_or_else(|_| "[]".to_string())
    }

    /// [Task #741 후속] 외부 file path 그림 영역 영역 영역 영역 basename 목록 영역 반환.
    ///
    /// HWP3 파일 영역 image 영역 영역 절대 경로 영역 저장 영역. WASM 환경 영역 영역 file
    /// system access 부재 영역, JS 영역 영역 영역 영역 fetch 영역 영역 영역 file 영역 load
    /// 영역 후 `injectExternalImage` 영역 영역 영역 inject 영역.
    ///
    /// 반환: JSON 배열 `["oracle.gif", "rdb02.gif", ...]` (중복 제거)
    #[wasm_bindgen(js_name = getExternalImageBasenames)]
    pub fn get_external_image_basenames(&self) -> String {
        use std::collections::BTreeSet;

        let mut names: BTreeSet<String> = BTreeSet::new();
        for reference in collect_external_image_references(self.document()) {
            if !reference.loaded {
                names.insert(reference.basename);
            }
        }
        let arr: Vec<String> = names.into_iter().collect();
        serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string())
    }

    /// [Task #741 후속] 외부 file path 그림 영역 영역 binary data 영역 inject.
    ///
    /// JS 영역 영역 영역 fetch 영역 영역 영역 file 영역 load 영역 후 본 메서드 영역 호출 영역
    /// IR 영역 영역 영역 image binary 영역 영역 → renderer 영역 영역 표시.
    ///
    /// `basename`: 영역 영역 file 영역 영역 (예: "oracle.gif")
    /// `data`: 영역 영역 binary 영역
    /// `display_path`: dialog 영역 영역 영역 영역 표시 영역 영역 path. 빈 문자열 ("") 영역
    ///                 영역 영역 fallback 영역 영역 `/samples/<basename>` 영역 사용. 한컴 viewer
    ///                 정합 영역 영역 OS 영역 절대 경로 영역 영역 (예: "/Users/.../samples/rdb02.gif")
    #[wasm_bindgen(js_name = injectExternalImage)]
    pub fn inject_external_image(
        &mut self,
        basename: &str,
        data: &[u8],
        display_path: &str,
    ) -> u32 {
        use crate::model::control::Control;
        use crate::model::shape::ShapeObject;
        use std::collections::BTreeSet;

        let mut injected: u32 = 0;
        // 영역 외부 image 영역 영역 영역 영역 basename 매칭 영역 영역 id 수집
        let mut targets: BTreeSet<u16> = BTreeSet::new();
        for section in &self.document().sections {
            for para in &section.paragraphs {
                for ctrl in &para.controls {
                    let pic = match ctrl {
                        Control::Picture(p) => p,
                        Control::Shape(s) => match s.as_ref() {
                            ShapeObject::Picture(p) => p,
                            _ => continue,
                        },
                        _ => continue,
                    };
                    if let Some(ref path) = pic.image_attr.external_path {
                        let path_basename = path
                            .rsplit(|c| c == '/' || c == '\\')
                            .next()
                            .unwrap_or(path);
                        if path_basename != basename {
                            continue;
                        }
                        let id = pic.image_attr.bin_data_id;
                        if self.document().external_image_loaded(id) {
                            continue;
                        }
                        targets.insert(id);
                    }
                }
            }
        }

        for id in targets {
            injected +=
                self.inject_external_image_by_bin_data_id(id, data, display_path, Some(basename));
        }

        if injected > 0 {
            self.invalidate_page_tree_cache();
        }

        injected
    }

    /// [Task #1143] `getExternalImageReferences()` 의 key로 외부 이미지 bytes를 주입한다.
    ///
    /// 지원 key: `binData:<bin_data_id>`.
    /// 잘못된 key, 존재하지 않는 key, 이미 loaded 상태인 reference는 0을 반환한다.
    #[wasm_bindgen(js_name = injectExternalImageByKey)]
    pub fn inject_external_image_by_key(
        &mut self,
        key: &str,
        data: &[u8],
        display_path: &str,
    ) -> u32 {
        let Some(bin_data_id) = parse_external_image_key(key) else {
            return 0;
        };

        let injected =
            self.inject_external_image_by_bin_data_id(bin_data_id, data, display_path, None);
        if injected > 0 {
            self.invalidate_page_tree_cache();
        }
        injected
    }

    /// 그림 컨트롤의 속성을 조회한다.
    ///
    /// 반환: JSON `{ width, height, treatAsChar, ... }`
    #[wasm_bindgen(js_name = getPictureProperties)]
    pub fn get_picture_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_picture_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [Task #825] 머리말/꼬리말 안 그림의 속성 조회.
    /// path: section[si].paragraphs[outer_para].controls[outer_ctrl] = Header/Footer
    ///       → .paragraphs[inner_para].controls[inner_ctrl] = Picture
    #[wasm_bindgen(js_name = getHeaderFooterPictureProperties)]
    pub fn get_header_footer_picture_properties(
        &self,
        section_idx: u32,
        outer_para_idx: u32,
        outer_control_idx: u32,
        inner_para_idx: u32,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_header_footer_picture_properties_native(
            section_idx as usize,
            outer_para_idx as usize,
            outer_control_idx as usize,
            inner_para_idx as usize,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 그림 컨트롤의 속성을 변경한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = setPictureProperties)]
    pub fn set_picture_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_picture_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// [Task #825] 머리말/꼬리말 안 그림 속성 변경.
    #[wasm_bindgen(js_name = setHeaderFooterPictureProperties)]
    pub fn set_header_footer_picture_properties(
        &mut self,
        section_idx: u32,
        outer_para_idx: u32,
        outer_control_idx: u32,
        inner_para_idx: u32,
        inner_control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_header_footer_picture_properties_native(
            section_idx as usize,
            outer_para_idx as usize,
            outer_control_idx as usize,
            inner_para_idx as usize,
            inner_control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 그림 컨트롤을 문단에서 삭제한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = deletePictureControl)]
    pub fn delete_picture_control(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_picture_control_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [Task #1171 / PR #1254] 표 셀/글상자 내부 Picture 삭제 (by_path).
    #[wasm_bindgen(js_name = deleteCellPictureControlByPath)]
    pub fn delete_cell_picture_control_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_cell_picture_control_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀·글상자 안의 도형 하나를 전체 소유 경로로 삭제한다.
    #[wasm_bindgen(js_name = deleteCellShapeControlByPath)]
    pub fn delete_cell_shape_control_by_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        cell_path_json: &str,
        inner_control_idx: usize,
    ) -> Result<String, JsValue> {
        self.delete_cell_shape_control_by_path_native(
            section_idx,
            parent_para_idx,
            cell_path_json,
            inner_control_idx,
        )
        .map_err(|e| e.into())
    }

    /// [#6771] 표 셀/글상자 내부 **표** 삭제 (by_path).
    ///
    /// 셀 안 1×1 안내 상자처럼 본문 리스트 밖에 있는 표를 지운다 — `deleteControlAt` 은
    /// 본문만, `deleteTableControl` 은 `(구역, 문단, 컨트롤)` 만 다뤄 짚지 못하던 자리다.
    #[wasm_bindgen(js_name = deleteCellTableControlByPath)]
    pub fn delete_cell_table_control_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_cell_table_control_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [#4694] 문서의 모든 차트를 문서 순서로 열거한다.
    ///
    /// 반환: JSON `[{ index, section, paragraph, control, container?, zipPart?, nestedCopy? }]`
    /// studio 는 이 목록을 선택 컨트롤과 대조해 정본 주소(문서 순번)를 얻는다.
    #[wasm_bindgen(js_name = listCharts)]
    pub fn list_charts(&self) -> Result<String, JsValue> {
        self.list_charts_native().map_err(|e| e.into())
    }

    /// [#4694] 본문 직속 차트의 숫자 데이터를 조회한다 (3인자 주소).
    ///
    /// 컨테이너(글상자·표 셀·머리말) 안 차트는 이 주소로 표현할 수 없다 —
    /// `getChartDataByIndex` 를 쓴다.
    #[wasm_bindgen(js_name = getChartData)]
    pub fn get_chart_data(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_chart_data_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [#4694] 문서 순번(0-based)으로 차트 데이터를 조회한다 — 정본 주소.
    #[wasm_bindgen(js_name = getChartDataByIndex)]
    pub fn get_chart_data_by_index(&self, index: u32) -> Result<String, JsValue> {
        self.get_chart_data_by_index_native(index as usize)
            .map_err(|e| e.into())
    }

    /// [#4694] 본문 직속 차트의 숫자 데이터를 바꾼다 (3인자 주소).
    ///
    /// 반환: `{ok, chart, changedCount, changed[], wrote[]}` 또는 `{ok:false, invalid[]}`.
    #[wasm_bindgen(js_name = setChartData)]
    pub fn set_chart_data(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        edits_json: &str,
    ) -> Result<String, JsValue> {
        self.set_chart_data_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            edits_json,
        )
        .map_err(|e| e.into())
    }

    /// [#4694] 문서 순번(0-based)으로 차트 데이터를 바꾼다 — 정본 주소.
    #[wasm_bindgen(js_name = setChartDataByIndex)]
    pub fn set_chart_data_by_index(
        &mut self,
        index: u32,
        edits_json: &str,
    ) -> Result<String, JsValue> {
        self.set_chart_data_by_index_native(index as usize, edits_json)
            .map_err(|e| e.into())
    }

    /// [Task #1138] 표 셀 내 Shape(글상자/사각형/도형) 속성 조회 (by_path).
    #[wasm_bindgen(js_name = getCellShapePropertiesByPath)]
    pub fn get_cell_shape_properties_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_cell_shape_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [Task #1151 v4] 표 셀 내 Picture 속성 조회 (by_path). Shape 패턴 정합.
    #[wasm_bindgen(js_name = getCellPicturePropertiesByPath)]
    pub fn get_cell_picture_properties_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_cell_picture_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// [Task #1138] 표 셀 내 Shape 속성 변경 (by_path).
    #[wasm_bindgen(js_name = setCellShapePropertiesByPath)]
    pub fn set_cell_shape_properties_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_cell_shape_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// [Task #1151 v4] 표 셀 내 Picture 속성 변경 (by_path). Shape 패턴 정합.
    #[wasm_bindgen(js_name = setCellPicturePropertiesByPath)]
    pub fn set_cell_picture_properties_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_cell_picture_properties_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    // ─── Equation(수식) API ──────────────────────────────

    /// 수식 컨트롤을 문단에서 삭제한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = deleteEquationControl)]
    pub fn delete_equation_control(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_equation_control_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 수식 컨트롤의 속성을 조회한다.
    ///
    /// 반환: JSON `{ script, fontSize, color, baseline, fontName }`
    #[wasm_bindgen(js_name = getEquationProperties)]
    pub fn get_equation_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: i32,
        cell_para_idx: i32,
    ) -> Result<String, JsValue> {
        let ci = if cell_idx >= 0 {
            Some(cell_idx as usize)
        } else {
            None
        };
        let cpi = if cell_para_idx >= 0 {
            Some(cell_para_idx as usize)
        } else {
            None
        };
        self.get_equation_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            ci,
            cpi,
        )
        .map_err(|e| e.into())
    }

    /// 수식 컨트롤의 속성을 변경한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = setEquationProperties)]
    pub fn set_equation_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: i32,
        cell_para_idx: i32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        let ci = if cell_idx >= 0 {
            Some(cell_idx as usize)
        } else {
            None
        };
        let cpi = if cell_para_idx >= 0 {
            Some(cell_para_idx as usize)
        } else {
            None
        };
        self.set_equation_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            ci,
            cpi,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 내부 수식 컨트롤의 속성을 조회한다.
    #[wasm_bindgen(js_name = getNoteEquationProperties)]
    pub fn get_note_equation_properties(
        &self,
        kind: &str,
        section_idx: u32,
        parent_para_idx: u32,
        note_control_idx: u32,
        note_para_idx: u32,
        inner_control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_note_equation_properties_native(
            kind,
            section_idx as usize,
            parent_para_idx as usize,
            note_control_idx as usize,
            note_para_idx as usize,
            inner_control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 내부 수식 컨트롤의 속성을 변경한다.
    #[wasm_bindgen(js_name = setNoteEquationProperties)]
    pub fn set_note_equation_properties(
        &mut self,
        kind: &str,
        section_idx: u32,
        parent_para_idx: u32,
        note_control_idx: u32,
        note_para_idx: u32,
        inner_control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_note_equation_properties_native(
            kind,
            section_idx as usize,
            parent_para_idx as usize,
            note_control_idx as usize,
            note_para_idx as usize,
            inner_control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// `setNoteEquationProperties` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ kind, sectionIdx, parentParaIdx, noteControlIdx, noteParaIdx,
    /// innerControlIdx, props: object }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = setNoteEquationPropertiesEx)]
    pub fn set_note_equation_properties_ex(
        &mut self,
        options_json: &str,
    ) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_object, json_str, json_u32};
        let props_json = json_object(options_json, "props").unwrap_or_else(|| "{}".to_string());
        self.set_note_equation_properties_native(
            &json_str(options_json, "kind").unwrap_or_default(),
            json_u32(options_json, "sectionIdx").unwrap_or(0) as usize,
            json_u32(options_json, "parentParaIdx").unwrap_or(0) as usize,
            json_u32(options_json, "noteControlIdx").unwrap_or(0) as usize,
            json_u32(options_json, "noteParaIdx").unwrap_or(0) as usize,
            json_u32(options_json, "innerControlIdx").unwrap_or(0) as usize,
            &props_json,
        )
        .map_err(|e| e.into())
    }

    /// 수식 스크립트를 SVG로 렌더링하여 반환한다 (미리보기 전용).
    ///
    /// 반환: 완전한 `<svg>` 문자열
    #[wasm_bindgen(js_name = renderEquationPreview)]
    pub fn render_equation_preview(
        &self,
        script: &str,
        font_size_hwpunit: u32,
        color: u32,
    ) -> Result<String, JsValue> {
        self.render_equation_preview_native(script, font_size_hwpunit, color)
            .map_err(|e| e.into())
    }

    /// JSON에서 polygonPoints 배열 파싱
    fn parse_polygon_points(json: &str) -> Vec<crate::model::Point> {
        // 간단한 파싱: "polygonPoints":[{"x":1,"y":2},{"x":3,"y":4}]
        let key = "\"polygonPoints\":[";
        if let Some(start) = json.find(key) {
            let rest = &json[start + key.len()..];
            if let Some(end) = rest.find(']') {
                let arr = &rest[..end];
                return arr
                    .split("},")
                    .filter_map(|item| {
                        let item = item.trim().trim_start_matches('{').trim_end_matches('}');
                        let x =
                            crate::document_core::helpers::json_i32(&format!("{{{}}}", item), "x")?;
                        let y =
                            crate::document_core::helpers::json_i32(&format!("{{{}}}", item), "y")?;
                        Some(crate::model::Point { x, y })
                    })
                    .collect();
            }
        }
        Vec::new()
    }

    // ─── Shape(글상자) API ───────────────────────────────

    /// 커서 위치에 글상자(Rectangle + TextBox)를 삽입한다.
    ///
    /// json: `{"sectionIdx":N,"paraIdx":N,"charOffset":N,"width":N,"height":N,
    ///         "horzOffset":N,"vertOffset":N,"treatAsChar":bool,"textWrap":"Square"}`
    /// 반환: JSON `{"ok":true,"paraIdx":<N>,"controlIdx":0}`
    #[wasm_bindgen(js_name = createShapeControl)]
    pub fn create_shape_control(&mut self, json: &str) -> Result<String, JsValue> {
        let sec = json_u32(json, "sectionIdx").unwrap_or(0) as usize;
        let para = json_u32(json, "paraIdx").unwrap_or(0) as usize;
        let offset = json_u32(json, "charOffset").unwrap_or(0) as usize;
        let width = json_u32(json, "width").unwrap_or(8504);
        let height = json_u32(json, "height").unwrap_or(8504);
        let horz_offset = json_u32(json, "horzOffset").unwrap_or(0);
        let vert_offset = json_u32(json, "vertOffset").unwrap_or(0);
        let shape_type = json_str(json, "shapeType").unwrap_or_else(|| "rectangle".to_string());
        // 글상자는 기본적으로 treat_as_char=true (한컴 기본값)
        let default_tac = shape_type == "textbox";
        let treat_as_char = json_bool(json, "treatAsChar").unwrap_or(default_tac);
        let text_wrap = json_str(json, "textWrap").unwrap_or_else(|| "Square".to_string());
        let line_flip_x = json_bool(json, "lineFlipX").unwrap_or(false);
        let line_flip_y = json_bool(json, "lineFlipY").unwrap_or(false);
        // 다각형 꼭짓점: "polygonPoints":[{"x":N,"y":N},...]
        let polygon_points: Vec<crate::model::Point> = if shape_type == "polygon" {
            Self::parse_polygon_points(json)
        } else {
            Vec::new()
        };
        let result = self.create_shape_control_native(
            sec,
            para,
            offset,
            width,
            height,
            horz_offset,
            vert_offset,
            treat_as_char,
            &text_wrap,
            &shape_type,
            line_flip_x,
            line_flip_y,
            &polygon_points,
        )?;

        // 연결선: SubjectID + 제어점 라우팅 설정 (생성 후)
        if shape_type.starts_with("connector-") {
            let ssid = json_u32(json, "startSubjectID").unwrap_or(0);
            let ssidx = json_u32(json, "startSubjectIndex").unwrap_or(0);
            let esid = json_u32(json, "endSubjectID").unwrap_or(0);
            let esidx = json_u32(json, "endSubjectIndex").unwrap_or(0);
            let pi = json_u32(&result, "paraIdx");
            let ci = json_u32(&result, "controlIdx");
            if let (Some(pi), Some(ci)) = (pi, ci) {
                self.update_connector_subject_ids(
                    sec,
                    pi as usize,
                    ci as usize,
                    ssid,
                    ssidx,
                    esid,
                    esidx,
                );
                self.recalculate_connector_routing(sec, pi as usize, ci as usize, ssidx, esidx);
            }
        }

        Ok(result)
    }

    /// Shape(글상자) 속성을 조회한다.
    ///
    /// 반환: JSON `{ width, height, treatAsChar, tbMarginLeft, ... }`
    #[wasm_bindgen(js_name = getShapeProperties)]
    pub fn get_shape_properties(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_shape_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// Shape(글상자) 속성을 변경한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = setShapeProperties)]
    pub fn set_shape_properties(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.set_shape_properties_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// Shape(글상자) 컨트롤을 문단에서 삭제한다.
    ///
    /// 반환: JSON `{"ok":true}`
    #[wasm_bindgen(js_name = deleteShapeControl)]
    pub fn delete_shape_control(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_shape_control_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// Shape z-order 변경
    /// operation: "front" | "back" | "forward" | "backward"
    /// 반환: `{"ok":true,"zOrder":N,"moves":[{"ppi","ci","before","after"}...]}`
    /// [#5769 후속] moves 는 실제로 대입된 (대상+교환 이웃) before/after 쌍이다 —
    /// SetZOrderCommand 가 undo/redo 절대 복원 쌍으로 소비한다.
    #[wasm_bindgen(js_name = changeShapeZOrder)]
    pub fn change_shape_z_order(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        operation: &str,
    ) -> Result<String, JsValue> {
        self.change_shape_z_order_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            operation,
        )
        .map_err(|e| e.into())
    }

    /// Shape z 순서 절대 대입(#5769 후속) — 속성쌍 커맨드의 undo/redo 경로.
    /// pairs_json: `[{"ppi":N,"ci":N,"z":N},...]`
    /// 반환: JSON `{"ok":true,"applied":N}`
    #[wasm_bindgen(js_name = applyShapeZOrderPairs)]
    pub fn apply_shape_z_order_pairs(
        &mut self,
        section_idx: u32,
        pairs_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_shape_z_order_pairs_native(section_idx as usize, pairs_json)
            .map_err(|e| e.into())
    }

    /// 선택된 개체들을 하나의 GroupShape로 묶는다.
    /// json: `{"sectionIdx":N, "targets":[{"paraIdx":N,"controlIdx":N},...]}`
    /// 반환: JSON `{"ok":true, "paraIdx":N, "controlIdx":N}`
    #[wasm_bindgen(js_name = groupShapes)]
    pub fn group_shapes(&mut self, json: &str) -> Result<String, JsValue> {
        // serde's derived structs also accept positional arrays by default.
        struct JsonObject<T>(T);

        impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for JsonObject<T> {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct ObjectVisitor<T>(std::marker::PhantomData<T>);

                impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for ObjectVisitor<T> {
                    type Value = JsonObject<T>;

                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        formatter.write_str("a JSON object")
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        map: A,
                    ) -> Result<Self::Value, A::Error> {
                        T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                            .map(JsonObject)
                    }
                }

                deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
            }
        }

        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Target {
            para_idx: u32,
            control_idx: u32,
        }

        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Options {
            section_idx: u32,
            targets: Vec<JsonObject<Target>>,
        }

        let JsonObject(options): JsonObject<Options> =
            serde_json::from_str(json).map_err(|error| {
                HwpError::RenderError(format!("도형 묶기 대상 JSON이 올바르지 않습니다: {error}"))
            })?;
        let targets: Vec<_> = options
            .targets
            .into_iter()
            .map(|JsonObject(target)| (target.para_idx as usize, target.control_idx as usize))
            .collect();
        self.group_shapes_native(options.section_idx as usize, &targets)
            .map_err(|error| error.into())
    }

    /// GroupShape를 풀어 자식 개체들을 개별로 복원한다.
    #[wasm_bindgen(js_name = ungroupShape)]
    pub fn ungroup_shape(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.ungroup_shape_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 직선 끝점 이동 (글로벌 HWPUNIT 좌표)
    #[wasm_bindgen(js_name = moveLineEndpoint)]
    pub fn move_line_endpoint(
        &mut self,
        sec: u32,
        para: u32,
        ci: u32,
        sx: i32,
        sy: i32,
        ex: i32,
        ey: i32,
    ) -> Result<String, JsValue> {
        self.move_line_endpoint_native(sec as usize, para as usize, ci as usize, sx, sy, ex, ey)
            .map_err(|e| e.into())
    }

    /// 직선 끝점 이동의 경로 변형: 표 셀·글상자·머리말/꼬리말 안 직선 (글로벌 HWPUNIT 좌표).
    /// `cell_path_json`은 `setCellShapePropertiesByPath`와 같은 경로다.
    #[wasm_bindgen(js_name = moveLineEndpointByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn move_line_endpoint_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        cell_path_json: &str,
        ci: u32,
        sx: i32,
        sy: i32,
        ex: i32,
        ey: i32,
    ) -> Result<String, JsValue> {
        self.move_line_endpoint_by_path_native(
            sec as usize,
            parent_para as usize,
            cell_path_json,
            ci as usize,
            sx,
            sy,
            ex,
            ey,
        )
        .map_err(|e| e.into())
    }

    /// `moveLineEndpoint` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sec, para, ci, sx, sy, ex, ey }` (좌표는 i32). positional 과 동일 동작.
    #[wasm_bindgen(js_name = moveLineEndpointEx)]
    pub fn move_line_endpoint_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_i32, json_u32};
        self.move_line_endpoint_native(
            json_u32(options_json, "sec").unwrap_or(0) as usize,
            json_u32(options_json, "para").unwrap_or(0) as usize,
            json_u32(options_json, "ci").unwrap_or(0) as usize,
            json_i32(options_json, "sx").unwrap_or(0),
            json_i32(options_json, "sy").unwrap_or(0),
            json_i32(options_json, "ex").unwrap_or(0),
            json_i32(options_json, "ey").unwrap_or(0),
        )
        .map_err(|e| e.into())
    }

    /// 꺾인·곡선 연결선의 가운데 점(안쪽 제어점 둘)을 그 축으로 옮긴다 (HWPUNIT 거리).
    /// 축은 `getShapeProperties`의 `connectorMidAxis`("x"·"y")이며, 그 축의 거리만 쓴다.
    #[wasm_bindgen(js_name = moveConnectorMidpoint)]
    pub fn move_connector_midpoint(
        &mut self,
        sec: u32,
        para: u32,
        ci: u32,
        dx: i32,
        dy: i32,
    ) -> Result<String, JsValue> {
        self.move_connector_midpoint_native(sec as usize, para as usize, ci as usize, dx, dy)
            .map_err(|e| e.into())
    }

    /// 가운데 점 이동의 경로 변형: 표 셀·글상자·머리말/꼬리말 안 연결선.
    /// `cell_path_json`은 `setCellShapePropertiesByPath`와 같은 경로다.
    #[wasm_bindgen(js_name = moveConnectorMidpointByPath)]
    pub fn move_connector_midpoint_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        cell_path_json: &str,
        ci: u32,
        dx: i32,
        dy: i32,
    ) -> Result<String, JsValue> {
        self.move_connector_midpoint_by_path_native(
            sec as usize,
            parent_para as usize,
            cell_path_json,
            ci as usize,
            dx,
            dy,
        )
        .map_err(|e| e.into())
    }

    /// 본문 개체와 연결선을 함께 이동한다. 연결이 없으면 변경 없이 undefined를 반환한다.
    #[wasm_bindgen(js_name = moveConnectedObject)]
    pub fn move_connected_object(
        &mut self,
        sec: u32,
        para: u32,
        ci: u32,
        x: u32,
        y: u32,
    ) -> Result<Option<u32>, JsValue> {
        self.move_connected_object_native(sec as usize, para as usize, ci as usize, x, y)
            .map_err(|e| e.into())
    }

    /// 구역 내 모든 연결선의 좌표를 연결된 도형 위치에 맞게 갱신한다.
    #[wasm_bindgen(js_name = updateConnectorsInSection)]
    pub fn update_connectors_in_section_wasm(&mut self, section_idx: u32) {
        self.update_connectors_in_section(section_idx as usize);
    }

    /// 각주를 삽입한다.
    #[wasm_bindgen(js_name = insertFootnote)]
    pub fn insert_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.insert_footnote_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀·글상자(중첩 포함) 문단에 각주를 넣는다. `path_json`은 `...ByPath` API의 셀 경로이고
    /// 마지막 단계 문단이 각주 번호를 둘 문단, `char_offset`은 그 문단의 글자 자리다.
    /// 반환: `{"ok":true,"controlIdx":N,"footnoteNumber":N}`
    #[wasm_bindgen(js_name = insertFootnoteByPath)]
    pub fn insert_footnote_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_footnote_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 미주를 삽입한다.
    #[wasm_bindgen(js_name = insertEndnote)]
    pub fn insert_endnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.insert_endnote_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀·글상자(중첩 포함) 문단에 미주를 넣는다. `path_json`은 `...ByPath` API의 셀 경로이고
    /// 마지막 단계 문단이 미주 번호를 둘 문단, `char_offset`은 그 문단의 글자 자리다.
    /// 반환: `{"ok":true,"controlIdx":N,"endnoteNumber":N}`
    #[wasm_bindgen(js_name = insertEndnoteByPath)]
    pub fn insert_endnote_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_endnote_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 미주 모양을 조회한다.
    #[wasm_bindgen(js_name = getEndnoteShape)]
    pub fn get_endnote_shape(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_endnote_shape_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 미주 모양을 적용한다.
    #[wasm_bindgen(js_name = applyEndnoteShape)]
    pub fn apply_endnote_shape(
        &mut self,
        section_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_endnote_shape_native(section_idx as usize, props_json)
            .map_err(|e| e.into())
    }

    /// 수식을 삽입한다.
    #[wasm_bindgen(js_name = insertEquation)]
    pub fn insert_equation(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        script: &str,
        font_size: u32,
        color: u32,
    ) -> Result<String, JsValue> {
        self.insert_equation_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            script,
            font_size,
            color,
        )
        .map_err(|e| e.into())
    }

    /// 한/글 5.x/97 OLE 수식을 편집 가능한 native equation으로 변환한다.
    #[wasm_bindgen(js_name = promoteOleEquation)]
    pub fn promote_ole_equation(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.promote_ole_equation_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 셀 경로로 표 셀·글상자(중첩 포함) 안 각주·미주 정보를 조회한다. `path_json`의 마지막 단계
    /// 문단이 주석 번호가 든 문단이고, `control_idx`는 그 문단의 주석 컨트롤이다.
    #[wasm_bindgen(js_name = getFootnoteInfoByPath)]
    pub fn get_footnote_info_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_footnote_info_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주 정보를 조회한다.
    #[wasm_bindgen(js_name = getFootnoteInfo)]
    pub fn get_footnote_info(
        &self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_footnote_info_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 본문 커서 위치의 각주 마커를 조회한다.
    ///
    /// direction: "backward" 또는 "forward"
    #[wasm_bindgen(js_name = getFootnoteAtCursor)]
    pub fn get_footnote_at_cursor(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        direction: &str,
    ) -> Result<String, JsValue> {
        self.get_footnote_at_cursor_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            direction,
        )
        .map_err(|e| e.into())
    }

    /// 본문 각주 컨트롤을 삭제한다.
    #[wasm_bindgen(js_name = deleteFootnote)]
    pub fn delete_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.delete_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주 내 텍스트를 삽입한다.
    #[wasm_bindgen(js_name = insertTextInFootnote)]
    pub fn insert_text_in_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
        char_offset: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
            char_offset as usize,
            text,
        )
        .map_err(|e| e.into())
    }

    /// 각주 내 텍스트를 삭제한다.
    #[wasm_bindgen(js_name = deleteTextInFootnote)]
    pub fn delete_text_in_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
        char_offset: u32,
        count: u32,
    ) -> Result<String, JsValue> {
        self.delete_text_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
            char_offset as usize,
            count as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주 내 문단을 분할한다 (Enter).
    #[wasm_bindgen(js_name = splitParagraphInFootnote)]
    pub fn split_paragraph_in_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
        char_offset: u32,
        removed_para_meta: Option<String>,
    ) -> Result<String, JsValue> {
        self.split_paragraph_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
            char_offset as usize,
            parse_removed_para_meta(removed_para_meta)?,
        )
        .map_err(|e| e.into())
    }

    /// 각주 내 문단을 병합한다 (Backspace at start).
    #[wasm_bindgen(js_name = mergeParagraphInFootnote)]
    pub fn merge_paragraph_in_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.merge_paragraph_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 페이지에 각주 영역이 있는지 빠르게 확인 (hitTestFootnote fast-reject).
    /// 페이지네이션 메타데이터만 조회하므로 render tree build가 필요 없다 (#2428).
    #[wasm_bindgen(js_name = pageHasFootnoteFootholds)]
    pub fn page_has_footnote_footholds(&self, page_num: u32) -> bool {
        self.page_has_footnote_footholds_native(page_num)
    }

    /// 각주 영역 히트테스트
    #[wasm_bindgen(js_name = hitTestFootnote)]
    pub fn hit_test_footnote(&self, page_num: u32, x: f64, y: f64) -> Result<String, JsValue> {
        self.hit_test_footnote_native(page_num, x, y)
            .map_err(|e| e.into())
    }

    /// 각주 내부 텍스트 히트테스트
    #[wasm_bindgen(js_name = hitTestInFootnote)]
    pub fn hit_test_in_footnote(&self, page_num: u32, x: f64, y: f64) -> Result<String, JsValue> {
        self.hit_test_in_footnote_native(page_num, x, y)
            .map_err(|e| e.into())
    }

    /// 페이지의 각주 참조 정보
    #[wasm_bindgen(js_name = getPageFootnoteInfo)]
    pub fn get_page_footnote_info(
        &self,
        page_num: u32,
        footnote_index: u32,
    ) -> Result<String, JsValue> {
        self.get_page_footnote_info_native(page_num, footnote_index as usize)
            .map_err(|e| e.into())
    }

    /// 각주 내 커서 렉트 계산
    #[wasm_bindgen(js_name = getCursorRectInFootnote)]
    pub fn get_cursor_rect_in_footnote(
        &self,
        page_num: u32,
        footnote_index: u32,
        fn_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_in_footnote_native(
            page_num,
            footnote_index as usize,
            fn_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 편집 모드 진입 대상 조회
    #[wasm_bindgen(js_name = getNoteEditInfo)]
    pub fn get_note_edit_info(
        &self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_note_edit_info_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 내부 커서 렉트 계산
    #[wasm_bindgen(js_name = getCursorRectInNote)]
    pub fn get_cursor_rect_in_note(
        &self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        note_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_in_note_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            note_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀·글상자(중첩 포함) 안 미주 안의 커서 렉트. `path_json`은 미주 번호가 든 문단까지의
    /// 셀 경로(`...ByPath` API 꼴), `control_idx`는 그 문단의 미주 컨트롤이다.
    #[wasm_bindgen(js_name = getCursorRectInNoteByPath)]
    pub fn get_cursor_rect_in_note_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        control_idx: u32,
        note_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_cursor_rect_in_note_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            control_idx as usize,
            note_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 구역 끝·문서 끝에 모아 그린 미주 가상 문단(히트 테스트의 문단 번호)의 원본 미주 주소.
    /// 반환: `{"ok":true,"sectionIdx","paraIdx","notePath","noteControlIdx","noteParaIdx"}`, 아니면 `{"ok":false}`.
    #[wasm_bindgen(js_name = getEndnoteSourceAt)]
    pub fn get_endnote_source_at(
        &self,
        section_idx: u32,
        virtual_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_endnote_source_at_native(section_idx as usize, virtual_para_idx as usize)
            .map_err(|e| e.into())
    }

    /// 각주/미주 내부 문단 속성 조회
    #[wasm_bindgen(js_name = getParaPropertiesInFootnote)]
    pub fn get_para_properties_in_footnote(
        &self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
    ) -> Result<String, JsValue> {
        self.get_para_properties_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 내부 문단 속성 적용
    #[wasm_bindgen(js_name = applyParaFormatInFootnote)]
    pub fn apply_para_format_in_footnote(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        control_idx: u32,
        fn_para_idx: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_para_format_in_footnote_native(
            section_idx as usize,
            para_idx as usize,
            control_idx as usize,
            fn_para_idx as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 본문 인라인 각주 마커 히트테스트
    #[wasm_bindgen(js_name = hitTestBodyFootnoteMarker)]
    pub fn hit_test_body_footnote_marker(
        &self,
        page_num: u32,
        x: f64,
        y: f64,
    ) -> Result<String, JsValue> {
        self.hit_test_body_footnote_marker_native(page_num, x, y)
            .map_err(|e| e.into())
    }

    /// 수직 커서 이동 (ArrowUp/Down) — 단일 호출로 줄/문단/표/구역 경계를 모두 처리한다.
    ///
    /// delta: -1=위, +1=아래
    /// preferred_x: 이전 반환값의 preferredX (최초 이동 시 -1.0 전달)
    /// 셀 컨텍스트: 본문이면 모두 0xFFFFFFFF 전달
    ///
    /// 반환: JSON `{DocumentPosition + CursorRect + preferredX}`
    #[wasm_bindgen(js_name = moveVertical)]
    pub fn move_vertical(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        delta: i32,
        preferred_x: f64,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
    ) -> Result<String, JsValue> {
        let cell_ctx = if parent_para_idx == u32::MAX {
            None
        } else {
            Some((
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
                cell_para_idx as usize,
            ))
        };
        self.move_vertical_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            delta,
            preferred_x,
            cell_ctx,
        )
        .map_err(|e| e.into())
    }

    /// `moveVertical` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, paraIdx, charOffset?, delta, preferredX,
    /// parentParaIdx?, controlIdx?, cellIdx?, cellParaIdx? }`. cell 컨텍스트 키가 모두
    /// 생략되면 본문 이동(parentParaIdx=MAX 동작과 동일). positional 과 동일 동작.
    #[wasm_bindgen(js_name = moveVerticalEx)]
    pub fn move_vertical_ex(&self, options_json: &str) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_f64, json_i32, json_u32};
        // parentParaIdx 부재 시 u32::MAX(본문) — positional 분기와 동일.
        let parent_para_idx = json_u32(options_json, "parentParaIdx").unwrap_or(u32::MAX);
        let cell_ctx = if parent_para_idx == u32::MAX {
            None
        } else {
            Some((
                parent_para_idx as usize,
                json_u32(options_json, "controlIdx").unwrap_or(0) as usize,
                json_u32(options_json, "cellIdx").unwrap_or(0) as usize,
                json_u32(options_json, "cellParaIdx").unwrap_or(0) as usize,
            ))
        };
        self.move_vertical_native(
            json_u32(options_json, "sectionIdx").unwrap_or(0) as usize,
            json_u32(options_json, "paraIdx").unwrap_or(0) as usize,
            json_u32(options_json, "charOffset").unwrap_or(0) as usize,
            json_i32(options_json, "delta").unwrap_or(0),
            json_f64(options_json, "preferredX").unwrap_or(0.0),
            cell_ctx,
        )
        .map_err(|e| e.into())
    }

    // ─── 필드 API (Task 230) ─────────────────────────────────
    /// 한컴 날짜/시간 코드 또는 만든 날짜를 본문에 삽입한다.
    /// options: {kind: "date" | "docDate", format?}.
    #[wasm_bindgen(js_name = insertDateField)]
    pub fn insert_date_field(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        options_json: &str,
    ) -> Result<String, JsValue> {
        self.insert_date_field_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            options_json,
        )
        .map_err(|e| e.into())
    }

    /// 중첩 표/글상자 날짜 코드를 삽입한다.
    #[wasm_bindgen(js_name = insertDateFieldByPath)]
    pub fn insert_date_field_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        options_json: &str,
    ) -> Result<String, JsValue> {
        let path = parse_cell_path_arg(path_json)?;
        self.insert_date_field_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            options_json,
        )
        .map_err(|e| e.into())
    }

    /// 문서 내 모든 필드 목록을 JSON 배열로 반환한다.
    ///
    /// 반환: `[{fieldId, fieldType, name, guide, command, value, location}]`
    #[wasm_bindgen(js_name = getFieldList)]
    pub fn get_field_list(&self) -> String {
        self.get_field_list_json()
    }

    /// HwpCtrl 커서와 같은 스트림 위치로 필드 목록을 조회한다.
    #[wasm_bindgen(js_name = getFieldListForCursor)]
    pub fn get_field_list_for_cursor(&self) -> String {
        self.get_field_list_for_cursor_json()
    }

    /// field_id로 필드 값을 조회한다.
    ///
    /// 반환: `{ok, value}`
    #[wasm_bindgen(js_name = getFieldValue)]
    pub fn get_field_value(&self, field_id: u32) -> Result<String, JsValue> {
        self.get_field_value_by_id(field_id).map_err(|e| e.into())
    }

    /// 필드 이름으로 값을 조회한다.
    ///
    /// 반환: `{ok, fieldId, value}`
    #[wasm_bindgen(js_name = getFieldValueByName)]
    pub fn get_field_value_by_name_api(&self, name: &str) -> Result<String, JsValue> {
        self.get_field_value_by_name(name).map_err(|e| e.into())
    }

    /// field_id로 필드 값을 설정한다.
    ///
    /// 반환: `{ok, fieldId, oldValue, newValue}`
    #[wasm_bindgen(js_name = setFieldValue)]
    pub fn set_field_value(&mut self, field_id: u32, value: &str) -> Result<String, JsValue> {
        self.set_field_value_by_id(field_id, value)
            .map_err(|e| e.into())
    }

    /// 필드 이름으로 값을 설정한다.
    ///
    /// 반환: `{ok, fieldId, oldValue, newValue}`
    #[wasm_bindgen(js_name = setFieldValueByName)]
    pub fn set_field_value_by_name_api(
        &mut self,
        name: &str,
        value: &str,
    ) -> Result<String, JsValue> {
        self.set_field_value_by_name(name, value)
            .map_err(|e| e.into())
    }

    /// 현재 본문 위치에 ClickHere 누름틀 필드를 삽입한다.
    #[wasm_bindgen(js_name = insertClickHereField)]
    pub fn insert_click_here_field_api(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        guide: &str,
        memo: &str,
        name: &str,
        editable: bool,
    ) -> Result<String, JsValue> {
        self.insert_click_here_field_at(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            guide,
            memo,
            name,
            editable,
        )
        .map_err(|e| e.into())
    }

    /// `insertClickHereField` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, paraIdx, charOffset?, guide?, memo?, name?, editable? }`.
    /// positional 과 동일 동작.
    #[wasm_bindgen(js_name = insertClickHereFieldEx)]
    pub fn insert_click_here_field_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_bool, json_str, json_u32};
        self.insert_click_here_field_at(
            json_u32(options_json, "sectionIdx").unwrap_or(0) as usize,
            json_u32(options_json, "paraIdx").unwrap_or(0) as usize,
            json_u32(options_json, "charOffset").unwrap_or(0) as usize,
            &json_str(options_json, "guide").unwrap_or_default(),
            &json_str(options_json, "memo").unwrap_or_default(),
            &json_str(options_json, "name").unwrap_or_default(),
            json_bool(options_json, "editable").unwrap_or(false),
        )
        .map_err(|e| e.into())
    }

    /// 현재 셀/글상자 위치에 ClickHere 누름틀 필드를 삽입한다.
    #[wasm_bindgen(js_name = insertClickHereFieldInCell)]
    pub fn insert_click_here_field_in_cell_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        is_textbox: bool,
        guide: &str,
        memo: &str,
        name: &str,
        editable: bool,
    ) -> Result<String, JsValue> {
        self.insert_click_here_field_at_in_cell(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            is_textbox,
            guide,
            memo,
            name,
            editable,
        )
        .map_err(|e| e.into())
    }

    /// `insertClickHereFieldInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, isTextbox?, guide?, memo?, name?, editable? }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = insertClickHereFieldInCellEx)]
    pub fn insert_click_here_field_in_cell_ex(
        &mut self,
        options_json: &str,
    ) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.insert_click_here_field_at_in_cell(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.offset()?,
            options.flag("isTextbox")?,
            options.field_text("guide")?,
            options.field_text("memo")?,
            options.field_text("name")?,
            options.flag("editable")?,
        )
        .map_err(|e| e.into())
    }

    /// 현재 중첩 표 cellPath 위치에 ClickHere 누름틀 필드를 삽입한다.
    #[wasm_bindgen(js_name = insertClickHereFieldByPath)]
    pub fn insert_click_here_field_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        guide: &str,
        memo: &str,
        name: &str,
        editable: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.insert_click_here_field_at_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            guide,
            memo,
            name,
            editable,
        )
        .map_err(|e| e.into())
    }

    /// `insertClickHereFieldByPath` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, path: string, charOffset?, guide?,
    /// memo?, name?, editable? }`. `path` 는 cell_path JSON 문자열. positional 과 동일 동작.
    #[wasm_bindgen(js_name = insertClickHereFieldByPathEx)]
    pub fn insert_click_here_field_by_path_ex(
        &mut self,
        options_json: &str,
    ) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        let path = DocumentCore::parse_cell_path(options.text("path")?)?;
        self.insert_click_here_field_at_by_path(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            &path,
            options.offset()?,
            options.field_text("guide")?,
            options.field_text("memo")?,
            options.field_text("name")?,
            options.flag("editable")?,
        )
        .map_err(|e| e.into())
    }

    // ─────────────────────────────────────────────
    // 메모 API
    // ─────────────────────────────────────────────

    /// 문서의 메모를 문서 순서대로 반환한다.
    ///
    /// 반환: `[{id,index,parentId,author,date,text,place,sectionIndex,paraIndex,
    /// startCharIdx,endCharIdx,path,page,editable,readOnlyReason}]`. parentId는 댓글의 부모 메모 번호다.
    #[wasm_bindgen(js_name = getMemoList)]
    pub fn get_memo_list(&self) -> String {
        self.get_memo_list_json()
    }

    /// 한 문단의 범위에 메모를 넣는다. `json` = `{author,text}`.
    ///
    /// 반환: `{"ok":true,"id":N,"index":N}`. 실패는 `{ok:false,code,message}`.
    #[wasm_bindgen(js_name = insertMemo)]
    pub fn insert_memo(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        start_char_idx: u32,
        end_char_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_memo_json_native(
                section_idx as usize,
                para_idx as usize,
                start_char_idx as usize,
                end_char_idx as usize,
                json,
            )
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 표 칸·글상자 안의 범위에 메모를 넣는다.
    ///
    /// `path_json` = `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, …]`.
    #[wasm_bindgen(js_name = insertMemoByPath)]
    pub fn insert_memo_by_path(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        path_json: &str,
        start_char_idx: u32,
        end_char_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_memo_by_path_json_native(
                section_idx as usize,
                para_idx as usize,
                path_json,
                start_char_idx as usize,
                end_char_idx as usize,
                json,
            )
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 메모 본문을 바꾼다. 작성자·날짜·서식은 그대로다.
    #[wasm_bindgen(js_name = setMemoText)]
    pub fn set_memo_text(&mut self, id: u32, text: &str) -> Result<String, JsValue> {
        self.core
            .set_memo_text(id, text)
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 메모를 지운다. 기준 글자는 남긴다.
    #[wasm_bindgen(js_name = removeMemo)]
    pub fn remove_memo(&mut self, id: u32) -> Result<String, JsValue> {
        self.core
            .remove_memo(id)
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 메모에 댓글을 단다(한컴 12.30 메모 풍선의 댓글). 부모와 같은 기준 글에 메모를 달고 관계를 적는다.
    /// 댓글의 댓글은 맨 위 메모의 댓글이 된다. `json` = insertMemo와 같다. 지운 부모의 댓글은 함께 지운다.
    ///
    /// 반환: `{"ok":true,"id":N,"index":N}`. getMemoList의 `parentId`가 부모 메모 번호다.
    #[wasm_bindgen(js_name = insertMemoReply)]
    pub fn insert_memo_reply(&mut self, parent_id: u32, json: &str) -> Result<String, JsValue> {
        self.core
            .insert_memo_reply_json_native(parent_id, json)
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 구역이 쓰는 메모 모양(한컴 입력 > 메모 > 메모 모양).
    ///
    /// 반환: `{width,lineType,lineWidth,lineColor,fillColor,activeColor}`. 너비는 HWPUNIT,
    /// 선 종류는 0(선 없음)~11(삼중선), 선 굵기는 한컴 굵기 목록(0.1~5.0mm, 0.5mm 없음) 순번이다.
    #[wasm_bindgen(js_name = getMemoShape)]
    pub fn get_memo_shape(&self, section_idx: u32) -> Result<String, JsValue> {
        self.core
            .get_memo_shape_json(section_idx as usize)
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    /// 메모 모양을 한 구역(`section_idx`) 또는 모든 구역(`-1`)에 준다. `json`은 getMemoShape 형식이다.
    #[wasm_bindgen(js_name = setMemoShape)]
    pub fn set_memo_shape(&mut self, section_idx: i32, json: &str) -> Result<String, JsValue> {
        self.core
            .set_memo_shape_json(usize::try_from(section_idx).ok(), json)
            .map_err(|e| JsValue::from_str(&e.to_json()))
    }

    // ─────────────────────────────────────────────
    // 양식 개체(Form Object) API
    // ─────────────────────────────────────────────

    /// 페이지 좌표에서 양식 개체를 찾는다.
    ///
    /// 반환: `{found, sec, para, ci, formType, name, value, caption, text, bbox}`
    #[wasm_bindgen(js_name = getFormObjectAt)]
    pub fn get_form_object_at(&self, page_num: u32, x: f64, y: f64) -> Result<String, JsValue> {
        self.core
            .get_form_object_at_native(page_num, x, y)
            .map_err(|e| e.into())
    }

    /// 양식 개체 값을 조회한다.
    ///
    /// 반환: `{ok, formType, name, value, text, caption, enabled}`
    #[wasm_bindgen(js_name = getFormValue)]
    pub fn get_form_value(&self, sec: u32, para: u32, ci: u32) -> Result<String, JsValue> {
        self.core
            .get_form_value_native(sec as usize, para as usize, ci as usize)
            .map_err(|e| e.into())
    }

    /// 양식 개체 값을 설정한다.
    ///
    /// value_json: `{"value":1}` 또는 `{"text":"입력값"}`
    /// 반환: `{ok}`
    #[wasm_bindgen(js_name = setFormValue)]
    pub fn set_form_value(
        &mut self,
        sec: u32,
        para: u32,
        ci: u32,
        value_json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .set_form_value_native(sec as usize, para as usize, ci as usize, value_json)
            .map_err(|e| e.into())
    }

    /// 셀 내부 양식 개체 값을 설정한다.
    ///
    /// table_para: 표를 포함한 최상위 문단 인덱스
    /// table_ci: 표 컨트롤 인덱스
    /// cell_idx: 셀 인덱스
    /// cell_para: 셀 내 문단 인덱스
    /// form_ci: 셀 내 양식 컨트롤 인덱스
    /// value_json: `{"value":1}` 또는 `{"text":"입력값"}`
    /// 반환: `{ok}`
    #[wasm_bindgen(js_name = setFormValueInCell)]
    pub fn set_form_value_in_cell(
        &mut self,
        sec: u32,
        table_para: u32,
        table_ci: u32,
        cell_idx: u32,
        cell_para: u32,
        form_ci: u32,
        value_json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .set_form_value_in_cell_native(
                sec as usize,
                table_para as usize,
                table_ci as usize,
                cell_idx as usize,
                cell_para as usize,
                form_ci as usize,
                value_json,
            )
            .map_err(|e| e.into())
    }

    /// `setFormValueInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sec, tablePara, tableCi, cellIdx, cellPara, formCi, value: object }`.
    /// positional 과 동일 동작.
    /// 여섯 주소는 모두 필수 u32 정수이며, value는 JSON 객체여야 한다.
    #[wasm_bindgen(js_name = setFormValueInCellEx)]
    pub fn set_form_value_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Options {
            sec: u32,
            table_para: u32,
            table_ci: u32,
            cell_idx: u32,
            cell_para: u32,
            form_ci: u32,
            value: serde_json::Map<String, serde_json::Value>,
        }

        if !options_json.trim_start().starts_with('{') {
            return Err(HwpError::RenderError("표 셀 양식 옵션은 JSON 객체여야 함".into()).into());
        }
        let options: Options = serde_json::from_str(options_json)
            .map_err(|error| HwpError::RenderError(format!("표 셀 양식 옵션 오류: {error}")))?;
        let value_json = serde_json::Value::Object(options.value).to_string();
        self.core
            .set_form_value_in_cell_native(
                options.sec as usize,
                options.table_para as usize,
                options.table_ci as usize,
                options.cell_idx as usize,
                options.cell_para as usize,
                options.form_ci as usize,
                &value_json,
            )
            .map_err(|e| e.into())
    }

    /// 양식 개체 상세 정보를 반환한다 (properties 포함).
    ///
    /// 반환: `{ok, formType, name, value, text, caption, enabled, width, height, foreColor, backColor, properties}`
    #[wasm_bindgen(js_name = getFormObjectInfo)]
    pub fn get_form_object_info(&self, sec: u32, para: u32, ci: u32) -> Result<String, JsValue> {
        self.core
            .get_form_object_info_native(sec as usize, para as usize, ci as usize)
            .map_err(|e| e.into())
    }

    // ── 검색/치환 API ──

    /// 문서 텍스트 검색
    ///
    /// [#3865] `include_cells` 를 참으로 주면 표 셀 안의 일반 텍스트 매치도 돌려준다. 그 경우
    /// 결과에 `cellContext`(parentPara·ctrlIdx·cellIdx·cellPara)가 실리므로, 호출자는
    /// 그 좌표로 커서를 옮길 수 있어야 한다. 생략하면 종전대로 본문만 본다.
    #[wasm_bindgen(js_name = searchText)]
    pub fn search_text(
        &self,
        query: &str,
        from_sec: u32,
        from_para: u32,
        from_char: u32,
        forward: bool,
        case_sensitive: bool,
        include_cells: Option<bool>,
    ) -> Result<String, JsValue> {
        self.core
            .search_text_native(
                query,
                from_sec as usize,
                from_para as usize,
                from_char as usize,
                forward,
                case_sensitive,
                // [#3865] 미지정이면 종전 동작(본문만) — 인자를 6개만 넘기던 기존 호출자 무회귀.
                include_cells.unwrap_or(false),
            )
            .map_err(|e| e.into())
    }

    /// 문서 전체 검색 (모든 매치 반환)
    #[wasm_bindgen(js_name = searchAllText)]
    pub fn search_all_text(
        &self,
        query: &str,
        case_sensitive: bool,
        include_cells: bool,
    ) -> Result<String, JsValue> {
        self.core
            .search_all_text_native(query, case_sensitive, include_cells)
            .map_err(|e| e.into())
    }

    /// 텍스트 치환 (단일)
    #[wasm_bindgen(js_name = replaceText)]
    pub fn replace_text(
        &mut self,
        sec: u32,
        para: u32,
        char_offset: u32,
        length: u32,
        new_text: &str,
    ) -> Result<String, JsValue> {
        self.core
            .replace_text_native(
                sec as usize,
                para as usize,
                char_offset as usize,
                length as usize,
                new_text,
            )
            .map_err(|e| e.into())
    }

    /// 단일 치환 (검색어 기반) — 첫 번째 매치만 교체
    #[wasm_bindgen(js_name = replaceOne)]
    pub fn replace_one(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, JsValue> {
        self.core
            .replace_one_native(query, new_text, case_sensitive)
            .map_err(|e| e.into())
    }

    /// 전체 치환
    #[wasm_bindgen(js_name = replaceAll)]
    pub fn replace_all(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, JsValue> {
        self.core
            .replace_all_native(query, new_text, case_sensitive)
            .map_err(|e| e.into())
    }

    /// 각주·미주·머리말·꼬리말에서 글을 모두 찾는다. 본문은 `searchAllText` 가 찾는다.
    ///
    /// 반환: `[{"area":"footnote"|"endnote"|"header"|"footer","applyTo"?,"sec","para",
    /// "cellPath":[{"controlIndex","cellIndex","cellParaIndex"}],"charOffset","length"}]`
    /// `applyTo` 는 머리말·꼬리말에만 있다.
    #[wasm_bindgen(js_name = searchNoteHeaderText)]
    pub fn search_note_header_text(&self, query: &str, case_sensitive: bool) -> String {
        self.core
            .search_note_header_text_native(query, case_sensitive)
    }

    /// 각주·미주·머리말·꼬리말의 글을 모두 바꾼다. 본문은 `replaceAll` 이 바꾼다.
    ///
    /// 반환: `{"ok":true,"count":N}`
    #[wasm_bindgen(js_name = replaceAllInNotesHeaders)]
    pub fn replace_all_in_notes_headers(
        &mut self,
        query: &str,
        new_text: &str,
        case_sensitive: bool,
    ) -> Result<String, JsValue> {
        self.core
            .replace_all_in_notes_headers_native(query, new_text, case_sensitive)
            .map_err(|e| e.into())
    }

    /// 글로벌 쪽 번호에 해당하는 첫 문단 위치 반환
    #[wasm_bindgen(js_name = getPositionOfPage)]
    pub fn get_position_of_page(&self, global_page: u32) -> Result<String, JsValue> {
        self.core
            .get_position_of_page_native(global_page as usize)
            .map_err(|e| e.into())
    }

    /// 위치에 해당하는 글로벌 쪽 번호 반환
    #[wasm_bindgen(js_name = getPageOfPosition)]
    pub fn get_page_of_position(&self, section_idx: u32, para_idx: u32) -> Result<String, JsValue> {
        self.core
            .get_page_of_position_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }

    /// 커서 위치의 필드 범위 정보를 조회한다 (본문 문단).
    ///
    /// 반환: `{inField, fieldId?, startCharIdx?, endCharIdx?, isGuide?, guideName?, editableInForm?}`
    #[wasm_bindgen(js_name = getFieldInfoAt)]
    pub fn get_field_info_at_api(
        &self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> String {
        self.get_field_info_at(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
    }

    /// 커서 위치의 필드 범위 정보를 조회한다 (셀/글상자 내 문단).
    #[wasm_bindgen(js_name = getFieldInfoAtInCell)]
    pub fn get_field_info_at_in_cell_api(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        is_textbox: bool,
    ) -> String {
        self.get_field_info_at_in_cell(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            is_textbox,
        )
    }

    /// `getFieldInfoAtInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, isTextbox? }`. positional 과 동일 동작(String 반환).
    #[wasm_bindgen(js_name = getFieldInfoAtInCellEx)]
    pub fn get_field_info_at_in_cell_ex(&self, options_json: &str) -> String {
        let position = CellEditOptions::parse(options_json)
            .and_then(|options| Ok((options.field_position()?, options.flag("isTextbox")?)));
        let Ok(([section, paragraph, control, cell, cell_paragraph, offset], is_textbox)) =
            position
        else {
            return r#"{"inField":false}"#.to_string();
        };
        self.get_field_info_at_in_cell(
            section,
            paragraph,
            control,
            cell,
            cell_paragraph,
            offset,
            is_textbox,
        )
    }

    /// 커서 위치의 누름틀 필드를 제거한다 (본문 문단).
    #[wasm_bindgen(js_name = removeFieldAt)]
    pub fn remove_field_at_api(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> String {
        match self.remove_field_at(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        ) {
            Ok(s) => s,
            Err(e) => {
                let escaped = e.to_string().replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{\"ok\":false,\"error\":\"{}\"}}", escaped)
            }
        }
    }

    /// 커서 위치의 누름틀 필드를 제거한다 (셀/글상자 내 문단).
    #[wasm_bindgen(js_name = removeFieldAtInCell)]
    pub fn remove_field_at_in_cell_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        is_textbox: bool,
    ) -> String {
        match self.remove_field_at_in_cell(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            is_textbox,
        ) {
            Ok(s) => s,
            Err(e) => {
                let escaped = e.to_string().replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{\"ok\":false,\"error\":\"{}\"}}", escaped)
            }
        }
    }

    /// `removeFieldAtInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, isTextbox? }`. positional 과 동일 동작(String 반환).
    #[wasm_bindgen(js_name = removeFieldAtInCellEx)]
    pub fn remove_field_at_in_cell_ex(&mut self, options_json: &str) -> String {
        let position = CellEditOptions::parse(options_json)
            .and_then(|options| Ok((options.field_position()?, options.flag("isTextbox")?)));
        let Ok(([section, paragraph, control, cell, cell_paragraph, offset], is_textbox)) =
            position
        else {
            return r#"{"ok":false,"error":"invalid cell options"}"#.to_string();
        };
        match self.remove_field_at_in_cell(
            section,
            paragraph,
            control,
            cell,
            cell_paragraph,
            offset,
            is_textbox,
        ) {
            Ok(s) => s,
            Err(e) => {
                let escaped = e.to_string().replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{\"ok\":false,\"error\":\"{}\"}}", escaped)
            }
        }
    }

    /// 커서 위치의 누름틀 필드를 제거한다 (중첩 표까지 cellPath 로 가리킨 문단).
    ///
    /// `pathJson` 은 `insertClickHereFieldByPath` 와 같다.
    #[wasm_bindgen(js_name = removeFieldAtByPath)]
    pub fn remove_field_at_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> String {
        let result = DocumentCore::parse_cell_path(path_json).and_then(|path| {
            self.remove_field_at_by_path(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
                char_offset as usize,
            )
        });
        match result {
            Ok(s) => s,
            Err(e) => {
                let escaped = e.to_string().replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{\"ok\":false,\"error\":\"{}\"}}", escaped)
            }
        }
    }

    /// 활성 필드를 설정한다 (본문 문단 — 안내문 숨김용).
    #[wasm_bindgen(js_name = setActiveField)]
    pub fn set_active_field_api(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> bool {
        self.set_active_field(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
    }

    /// 활성 필드를 설정한다 (셀/글상자 내 문단 — 안내문 숨김용).
    /// 변경이 발생하면 true를 반환한다.
    #[wasm_bindgen(js_name = setActiveFieldInCell)]
    pub fn set_active_field_in_cell_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        is_textbox: bool,
    ) -> bool {
        self.set_active_field_in_cell(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            is_textbox,
        )
    }

    /// `setActiveFieldInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, isTextbox? }`. positional 과 동일 동작(bool 반환).
    #[wasm_bindgen(js_name = setActiveFieldInCellEx)]
    pub fn set_active_field_in_cell_ex(&mut self, options_json: &str) -> bool {
        let position = CellEditOptions::parse(options_json)
            .and_then(|options| Ok((options.field_position()?, options.flag("isTextbox")?)));
        let Ok(([section, paragraph, control, cell, cell_paragraph, offset], is_textbox)) =
            position
        else {
            return false;
        };
        self.set_active_field_in_cell(
            section,
            paragraph,
            control,
            cell,
            cell_paragraph,
            offset,
            is_textbox,
        )
    }

    /// path 기반: 중첩 표 셀의 필드 범위 정보를 조회한다.
    #[wasm_bindgen(js_name = getFieldInfoAtByPath)]
    pub fn get_field_info_at_by_path_api(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> String {
        match DocumentCore::parse_cell_path(path_json) {
            Ok(path) => self.get_field_info_at_by_path(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
                char_offset as usize,
            ),
            Err(_) => r#"{"inField":false}"#.to_string(),
        }
    }

    /// path 기반: 중첩 표 셀 내 활성 필드를 설정한다.
    #[wasm_bindgen(js_name = setActiveFieldByPath)]
    pub fn set_active_field_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> bool {
        match DocumentCore::parse_cell_path(path_json) {
            Ok(path) => self.set_active_field_by_path(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
                char_offset as usize,
            ),
            Err(_) => false,
        }
    }

    /// 활성 필드를 해제한다 (안내문 다시 표시).
    #[wasm_bindgen(js_name = clearActiveField)]
    pub fn clear_active_field_api(&mut self) {
        self.clear_active_field();
    }

    // ─── 누름틀 속성 조회/수정 API ──────────────────────────────

    /// 누름틀 필드의 속성을 조회한다.
    ///
    /// 반환: JSON `{"ok":true,"guide":"안내문","memo":"메모","name":"이름","editable":true}`
    #[wasm_bindgen(js_name = getClickHereProps)]
    pub fn get_click_here_props(&self, field_id: u32) -> String {
        use crate::document_core::queries::field_query::find_click_here;
        self.document
            .sections
            .iter()
            .flat_map(|section| &section.paragraphs)
            .find_map(|para| find_click_here(para, field_id))
            .map_or_else(
                || r#"{"ok":false}"#.to_string(),
                |field| self.format_click_here_props(field),
            )
    }

    /// ClickHere 필드 속성을 JSON으로 포맷한다.
    fn format_click_here_props(&self, f: &crate::model::control::Field) -> String {
        let guide = f.guide_text().unwrap_or("");
        let memo = f.memo_text().unwrap_or("");
        // 필드 이름: ctrl_data_name → command Name: 키 순서
        let name = f
            .ctrl_data_name
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| f.extract_wstring_value("Name:"))
            .unwrap_or("");
        let editable = f.is_editable_in_form();
        format!(
            "{{\"ok\":true,\"guide\":\"{}\",\"memo\":\"{}\",\"name\":\"{}\",\"editable\":{}}}",
            json_escape(guide),
            json_escape(memo),
            json_escape(name),
            editable,
        )
    }

    /// 누름틀 필드의 속성을 수정한다.
    ///
    /// 반환: JSON `{"ok":true}` 또는 `{"ok":false}`
    #[wasm_bindgen(js_name = updateClickHereProps)]
    pub fn update_click_here_props(
        &mut self,
        field_id: u32,
        guide: &str,
        memo: &str,
        name: &str,
        editable: bool,
    ) -> String {
        use crate::document_core::queries::field_query::{
            find_click_here_mut, write_ctrl_data_name,
        };
        use crate::model::control::{Control, Field};

        for section in &mut self.document.sections {
            let Some((para, control_idx)) = section
                .paragraphs
                .iter_mut()
                .find_map(|para| find_click_here_mut(para, field_id))
            else {
                continue;
            };
            if let Some(Control::Field(field)) = para.controls.get_mut(control_idx) {
                // guide/memo가 원본과 같으면 command 문자열을 보존한다. 원본 command에는
                // trailing space 등이 있을 수 있어 다시 만들지 않아야 한컴 호환성이 유지된다.
                if guide != field.guide_text().unwrap_or("")
                    || memo != field.memo_text().unwrap_or("")
                {
                    field.command = Field::build_clickhere_command(guide, memo);
                }
                field.properties = (field.properties & !1) | u32::from(editable);
                field.ctrl_data_name = (!name.is_empty()).then(|| name.to_string());
            }
            write_ctrl_data_name(&mut para.ctrl_data_records, control_idx, name);
            section.raw_stream = None;
            self.invalidate_page_tree_cache();
            return r#"{"ok":true}"#.to_string();
        }
        r#"{"ok":false}"#.to_string()
    }

    /// 커서 좌표(list/para/pos)로 글자 서식을 건다 — 웹한글컨트롤 `Run("CharShape*")`.
    ///
    /// `endPos` 가 문단 길이를 넘으면 끝까지로 자른다. `pos` 는 코드 유닛이다.
    #[wasm_bindgen(js_name = applyCharFormatAtCursor)]
    pub fn apply_char_format_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        start_pos: u32,
        end_pos: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_char_format_at_cursor(
            list_id,
            para_in_list as usize,
            start_pos as usize,
            end_pos as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// 커서 좌표(list/para/pos)로 글자를 지운다 — 웹한글컨트롤 `Run("Delete*")`.
    ///
    /// `pos` 는 코드 유닛이고, 빈 범위면 아무 일도 하지 않는다.
    #[wasm_bindgen(js_name = deleteAtCursor)]
    pub fn delete_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        start_pos: u32,
        end_pos: u32,
    ) -> Result<String, JsValue> {
        self.delete_at_cursor(
            list_id,
            para_in_list as usize,
            start_pos as usize,
            end_pos as usize,
        )
        .map_err(|e| e.into())
    }

    /// 커서가 든 셀을 기준으로 표를 고친다 — 웹한글컨트롤 `Run("TableInsert*"·"TableDelete*")`.
    ///
    /// `op` 는 `insertRowAbove`·`insertRowBelow`·`insertColLeft`·`insertColRight`·
    /// `deleteRow`·`deleteCol`.
    #[wasm_bindgen(js_name = tableEditAtCursor)]
    pub fn table_edit_at_cursor_api(&mut self, list_id: u32, op: &str) -> Result<String, JsValue> {
        self.table_edit_at_cursor(list_id, op).map_err(|e| e.into())
    }

    /// 문서 요약(제목·주제·지은이·날짜·키워드·기타·마지막 저장한 사람·만든 날짜·마지막 저장한 날짜) —
    /// 한컴 파일 > 문서 정보의 문서 요약·문서 통계 탭.
    #[wasm_bindgen(js_name = getDocumentSummary)]
    pub fn get_document_summary(&self) -> String {
        self.core.document_summary_json()
    }

    /// 문서 요약을 고친다. JSON 에 든 칸만 바꾸고 HWP·HWPX 저장 자리를 함께 쓴다.
    #[wasm_bindgen(js_name = setDocumentSummary)]
    pub fn set_document_summary(&mut self, json: &str) -> Result<String, JsValue> {
        self.core
            .set_document_summary_json(json)
            .map_err(|e| e.into())
    }

    /// 문서에 든 그림 파일(BinData) — 삽입·연결, 경로, 처음 그리는 쪽. 문서 정보 > 그림 정보.
    #[wasm_bindgen(js_name = getBinDataList)]
    pub fn get_bin_data_list(&self) -> String {
        self.core.bin_data_infos_json()
    }

    /// 문서의 저작권 표시(`{type, flag, lang}` 또는 `null`). 문서 정보 > 저작권.
    #[wasm_bindgen(js_name = getLicenseMark)]
    pub fn get_license_mark(&self) -> String {
        self.core.license_mark_json()
    }

    /// 표·그림·글상자 수(본문·머리말·꼬리말·바탕쪽). 문서 정보 > 문서 통계.
    #[wasm_bindgen(js_name = getObjectCount)]
    pub fn get_object_count(&self) -> String {
        self.core.object_count_json()
    }

    /// 문서가 담은 컨트롤 사슬 — `HeadCtrl`·`LastCtrl` 과 `Next`·`Prev` 가 딛는다.
    #[wasm_bindgen(js_name = getControls)]
    pub fn get_controls(&self) -> String {
        self.controls_json()
    }

    /// 한컴 조판 부호 지우기·찾아가기의 자리 — `kinds_json`(한컴 목록 이름 배열) 갈래를
    /// 본문·표 셀·글상자·캡션·머리말·꼬리말·각주·미주까지 문서 차례로 준다.
    #[wasm_bindgen(js_name = getControlCodes)]
    pub fn get_control_codes(&self, kinds_json: &str) -> Result<String, JsValue> {
        let kinds: Vec<String> =
            serde_json::from_str(kinds_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        serde_json::to_string(&self.core.control_codes_native(&kinds))
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 한컴 조판 부호 지우기. `indices_json` 이 `null` 이면 갈래의 자리를 모두, 배열이면
    /// `getControlCodes` 가 준 차례 번호의 것만 지운다. `{"ok":true,"count":n}`.
    #[wasm_bindgen(js_name = eraseControlCodes)]
    pub fn erase_control_codes(
        &mut self,
        kinds_json: &str,
        indices_json: &str,
    ) -> Result<String, JsValue> {
        let kinds: Vec<String> =
            serde_json::from_str(kinds_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let indices: Option<Vec<usize>> =
            serde_json::from_str(indices_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let count = self
            .core
            .erase_control_codes_native(&kinds, indices.as_deref())
            .map_err(JsValue::from)?;
        Ok(format!("{{\"ok\":true,\"count\":{count}}}"))
    }

    /// 컨트롤 하나를 지운다 — 웹한글컨트롤 `DeleteCtrl`.
    #[wasm_bindgen(js_name = deleteControlAt)]
    pub fn delete_control_at_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        control_index: u32,
    ) -> Result<String, JsValue> {
        self.delete_control_at(list_id, para_in_list as usize, control_index as usize)
            .map_err(|e| e.into())
    }

    /// 자동 번호 끼우기 — `InsertPageNum`·`InsertCpNo`·`InsertTpNo`. `kind` 는
    /// `page`·`current`·`total`.
    #[wasm_bindgen(js_name = insertAutoNumberAtCursor)]
    pub fn insert_auto_number_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
        kind: &str,
    ) -> Result<String, JsValue> {
        self.insert_auto_number_at_cursor(list_id, para_in_list as usize, pos as usize, kind)
            .map_err(|e| e.into())
    }

    /// 문서 글 전체 — `GetTextFile("TEXT")`. CP949 수치 참조를 적용한 JSON 문자열이다.
    #[wasm_bindgen(js_name = getTextFileText)]
    pub fn get_text_file_text(&self) -> String {
        self.text_file_json()
    }

    /// 문서 글 전체 — `GetTextFile("UNICODE")`. 원문 Unicode JSON 문자열이다.
    #[wasm_bindgen(js_name = getTextFileUnicode)]
    pub fn get_text_file_unicode(&self) -> String {
        self.text_file_unicode_json()
    }

    /// 문서 글을 한글 스캔 차례로 — `InitScan`·`GetText`·`ReleaseScan` 이 쓴다.
    #[wasm_bindgen(js_name = getScanItems)]
    pub fn get_scan_items(&self) -> String {
        self.scan_items_json()
    }

    /// 구역마다 첫 본문 문단 번호 — `MoveSectionUp`·`MoveSectionDown` 이 딛는다.
    #[wasm_bindgen(js_name = getSectionStarts)]
    pub fn get_section_starts(&self) -> String {
        self.section_starts_json()
    }

    /// 나누기 — 웹한글컨트롤 `Run("BreakPage"·"BreakColumn"·"BreakColDef"·"BreakSection")`.
    ///
    /// `kind` 는 `page`·`column`·`colDef`·`section`.
    #[wasm_bindgen(js_name = breakAtCursor)]
    pub fn break_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
        kind: &str,
    ) -> Result<String, JsValue> {
        self.break_at_cursor(list_id, para_in_list as usize, pos as usize, kind)
            .map_err(|e| e.into())
    }

    /// 인라인 개체를 논리적 캐럿 위치로 원자적으로 옮긴다.
    #[wasm_bindgen(js_name = moveInlineControl)]
    pub fn move_inline_control_api(
        &mut self,
        source_json: &str,
        destination_json: &str,
    ) -> Result<String, JsValue> {
        let source =
            serde_json::from_str(source_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let destination = serde_json::from_str(destination_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let result = self
            .move_inline_control_native(&source, &destination)
            .map_err(JsValue::from)?;
        serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 인라인 개체와 같은 개체를 논리적 캐럿 위치에 하나 더 넣는다. 반환 형식은 `moveInlineControl` 과 같다.
    #[wasm_bindgen(js_name = copyInlineControl)]
    pub fn copy_inline_control_api(
        &mut self,
        source_json: &str,
        destination_json: &str,
    ) -> Result<String, JsValue> {
        let source =
            serde_json::from_str(source_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let destination = serde_json::from_str(destination_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let result = self
            .copy_inline_control_native(&source, &destination)
            .map_err(JsValue::from)?;
        serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// 개체를 한 걸음 옮긴다 — 웹한글컨트롤 `ShapeObjMove*`(걸음 56 HWPUNIT).
    #[wasm_bindgen(js_name = moveControlAt)]
    pub fn move_control_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        dx: i32,
        dy: i32,
    ) -> Result<String, JsValue> {
        self.move_control_at(para_in_list as usize, control_index as usize, dx, dy)
            .map_err(|e| e.into())
    }

    /// 개체의 앞뒤 순서를 바꾼다 — 웹한글컨트롤 `Run("ShapeObjBringToFront")` 계열.
    ///
    /// `mode` 는 `front`·`back`·`forward`·`backward`·`inFrontOfText`·`behindText`.
    #[wasm_bindgen(js_name = setControlZOrderAt)]
    pub fn set_control_z_order_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        mode: &str,
    ) -> Result<String, JsValue> {
        self.set_control_z_order_at(para_in_list as usize, control_index as usize, mode)
            .map_err(|e| e.into())
    }

    /// 개체를 뒤집는다 — 웹한글컨트롤 `Run("ShapeObjHorzFlip")` 계열.
    #[wasm_bindgen(js_name = setControlFlipAt)]
    pub fn set_control_flip_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        vertical: bool,
        org_state: bool,
    ) -> Result<String, JsValue> {
        self.set_control_flip_at(
            para_in_list as usize,
            control_index as usize,
            vertical,
            org_state,
        )
        .map_err(|e| e.into())
    }

    /// 쪽 하나의 글 — 웹한글컨트롤 `GetPageText`.
    #[wasm_bindgen(js_name = getPageText)]
    pub fn page_text_api(&self, page_index: u32) -> Result<String, JsValue> {
        self.page_text(page_index as usize).map_err(|e| e.into())
    }

    /// 개체 사이를 도는 차례(쪽·z) — 웹한글컨트롤 `Run("ShapeObjNext/PrevObject")` 용.
    #[wasm_bindgen(js_name = getObjectCycle)]
    pub fn object_cycle_api(&self) -> Result<String, JsValue> {
        self.object_cycle_json().map_err(|e| e.into())
    }

    /// 스트림 자리를 글자 번호로 옮긴다 — 글자 번호를 받는 코어 API 에 넘길 때 쓴다.
    #[wasm_bindgen(js_name = getCharIndexAtStreamPos)]
    pub fn char_index_at_api(
        &self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
    ) -> Result<String, JsValue> {
        self.char_index_at(list_id, para_in_list as usize, pos as usize)
            .map_err(|e| e.into())
    }

    /// 쪽마다 캐럿이 설 수 있는 첫 자리 — 웹한글컨트롤 `Run("MovePage*")` 용.
    #[wasm_bindgen(js_name = getPageCaretStarts)]
    pub fn page_caret_starts_api(&self) -> Result<String, JsValue> {
        self.page_caret_starts().map_err(|e| e.into())
    }

    /// 개체에 글상자를 붙이거나 뗀다 — 웹한글컨트롤 `Run("ShapeObjAttach/DetachTextBox")`.
    #[wasm_bindgen(js_name = setTextBoxAt)]
    pub fn set_text_box_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        attach: bool,
    ) -> Result<String, JsValue> {
        self.set_text_box_at(para_in_list as usize, control_index as usize, attach)
            .map_err(|e| e.into())
    }

    /// 표 셀·글상자·머리말/꼬리말 안 도형에 글상자를 붙이거나 뗀다(경로는 `setCellShapePropertiesByPath`와 같다).
    #[wasm_bindgen(js_name = setTextBoxAtByPath)]
    pub fn set_text_box_at_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        cell_path_json: &str,
        inner_control_idx: u32,
        attach: bool,
    ) -> Result<String, JsValue> {
        self.set_text_box_at_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            cell_path_json,
            inner_control_idx as usize,
            attach,
        )
        .map_err(|e| e.into())
    }

    /// 개체에 캡션을 붙인다 — 웹한글컨트롤 `Run("ShapeObjAttachCaption")`.
    #[wasm_bindgen(js_name = attachCaptionAt)]
    pub fn attach_caption_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
    ) -> Result<String, JsValue> {
        self.attach_caption_at(para_in_list as usize, control_index as usize)
            .map_err(|e| e.into())
    }

    /// 개체에서 캡션을 뗀다 — 웹한글컨트롤 `Run("ShapeObjDetachCaption")`.
    #[wasm_bindgen(js_name = detachCaptionAt)]
    pub fn detach_caption_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
    ) -> Result<String, JsValue> {
        self.detach_caption_at(para_in_list as usize, control_index as usize)
            .map_err(|e| e.into())
    }

    /// 개체 크기를 한 걸음 바꾼다 — 웹한글컨트롤 `ShapeObjResize*`(걸음 283 HWPUNIT).
    #[wasm_bindgen(js_name = resizeControlAt)]
    pub fn resize_control_at_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        d_width: i32,
        d_height: i32,
    ) -> Result<String, JsValue> {
        self.resize_control_at(
            para_in_list as usize,
            control_index as usize,
            d_width,
            d_height,
        )
        .map_err(|e| e.into())
    }

    /// 개체의 잠금을 켜고 끈다 — 웹한글컨트롤 `ShapeObjLock`·`ShapeObjUnlockAll`.
    ///
    /// 문단·컨트롤 번호에 `u32::MAX` 를 주면 "모두"라는 뜻이다(모두 풀기가 쓴다).
    #[wasm_bindgen(js_name = setControlLock)]
    pub fn set_control_lock_api(
        &mut self,
        para_in_list: u32,
        control_index: u32,
        locked: bool,
    ) -> Result<String, JsValue> {
        let some = |v: u32| (v != u32::MAX).then_some(v as usize);
        self.set_control_lock(some(para_in_list), some(control_index), locked)
            .map_err(|e| e.into())
    }

    /// 커서가 든 필드의 상태 — 웹한글컨트롤 `CurFieldState`.
    #[wasm_bindgen(js_name = getCurFieldState)]
    pub fn get_cur_field_state(&self, list_id: u32, para_in_list: u32, pos: u32) -> u32 {
        self.cur_field_state(list_id, para_in_list as usize, pos as usize)
    }

    /// 커서가 든 셀의 모양 — 웹한글컨트롤 `CellShape` 파라미터셋.
    #[wasm_bindgen(js_name = getCellShapeSet)]
    pub fn get_cell_shape_set(&self, list_id: u32) -> String {
        self.cell_shape_set_json(list_id)
    }

    /// 본문에 놓인 개체 목록 — `Run("ShapeObjNextObject")` 따위가 딛는다.
    #[wasm_bindgen(js_name = getObjects)]
    pub fn get_objects(&self) -> String {
        self.objects_json()
    }

    /// 커서 자리에서 문단을 가른다 — 웹한글컨트롤 `Run("BreakPara")`.
    #[wasm_bindgen(js_name = splitParaAtCursor)]
    pub fn split_para_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
    ) -> Result<String, JsValue> {
        self.split_para_at_cursor(list_id, para_in_list as usize, pos as usize)
            .map_err(|e| e.into())
    }

    /// 커서 좌표(list/para/pos)에 글자를 끼운다 — 웹한글컨트롤 `Run("Insert*Space")`.
    #[wasm_bindgen(js_name = insertTextAtCursor)]
    pub fn insert_text_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
        text: &str,
    ) -> Result<String, JsValue> {
        self.insert_text_at_cursor(list_id, para_in_list as usize, pos as usize, text)
            .map_err(|e| e.into())
    }

    /// 커서가 든 셀에서 `(endRow, endCol)` 까지를 하나로 합친다 — `Run("TableMergeCell")`.
    #[wasm_bindgen(js_name = tableMergeAtCursor)]
    pub fn table_merge_at_cursor_api(
        &mut self,
        list_id: u32,
        end_row: u32,
        end_col: u32,
    ) -> Result<String, JsValue> {
        self.table_merge_at_cursor(list_id, end_row as u16, end_col as u16)
            .map_err(|e| e.into())
    }

    /// 셀 블록이 덮은 칸들의 글을 비운다 — `Run("TableDeleteCell")`. 규약은 merge 와 같다.
    #[wasm_bindgen(js_name = clearTableCellsAtCursor)]
    pub fn clear_table_cells_at_cursor_api(
        &mut self,
        list_id: u32,
        end_row: u32,
        end_col: u32,
    ) -> Result<String, JsValue> {
        self.clear_table_cells_at_cursor(list_id, end_row as u16, end_col as u16)
            .map_err(|e| e.into())
    }

    /// 커서 좌표(list/para)로 문단 서식을 건다 — 웹한글컨트롤 `Run("ParagraphShape*")`.
    #[wasm_bindgen(js_name = applyParaFormatAtCursor)]
    pub fn apply_para_format_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_para_format_at_cursor(list_id, para_in_list as usize, props_json)
            .map_err(|e| e.into())
    }

    /// 지금 단어의 끝 — `MoveWordEnd` 가 가는 자리(다음 공백 글자의 자리).
    #[wasm_bindgen(js_name = getWordEnd)]
    pub fn get_word_end(&self, list_id: u32, para_in_list: u32, pos: u32) -> String {
        self.word_end_json(list_id, para_in_list as usize, pos as usize)
    }

    /// 단어가 시작하는 자리들 — `MoveNextWord` 류가 딛는 눈금(코드 유닛).
    #[wasm_bindgen(js_name = getWordStarts)]
    pub fn get_word_starts(&self, list_id: u32, para_in_list: u32) -> String {
        self.word_starts_json(list_id, para_in_list as usize)
    }

    /// 줄이 시작하는 자리들 — `MoveLineBegin`·`MoveLineEnd` 가 딛는 값(코드 유닛).
    #[wasm_bindgen(js_name = getLineStarts)]
    pub fn get_line_starts(&self, list_id: u32, para_in_list: u32) -> String {
        self.line_starts_json(list_id, para_in_list as usize)
    }

    /// 캐럿이 설 수 있는 자리들 — 한 글자 이동(`MoveNextChar` 류)이 딛는 눈금.
    #[wasm_bindgen(js_name = getCaretStops)]
    pub fn get_caret_stops(&self, list_id: u32, para_in_list: u32) -> String {
        self.caret_stops_json(list_id, para_in_list as usize)
    }

    /// 문단 하나의 캐럿 경계 — `MoveParaBegin`·`MoveParaEnd`·`MoveListBegin/End` 가 딛는 값.
    #[wasm_bindgen(js_name = getParaBounds)]
    pub fn get_para_bounds(&self, list_id: u32, para_in_list: u32) -> String {
        self.para_bounds_json(list_id, para_in_list as usize)
    }

    /// 커서 자리의 글자 모양 — 웹한글컨트롤 `CharShape` 파라미터셋 값(§8.2.2).
    ///
    /// 항목 이름과 단위는 한글 것이다(`Height` 는 HWPUNIT, `AlignType` 은 코드값).
    #[wasm_bindgen(js_name = getCharShapeSet)]
    pub fn get_char_shape_set(&self, list_id: u32, para_in_list: u32, pos: u32) -> String {
        self.char_shape_set_json(list_id, para_in_list as usize, pos as usize)
    }

    /// 커서 자리의 문단 모양 — 웹한글컨트롤 `ParaShape` 파라미터셋 값(§8.2.11).
    #[wasm_bindgen(js_name = getParaShapeSet)]
    pub fn get_para_shape_set(&self, list_id: u32, para_in_list: u32) -> String {
        self.para_shape_set_json(list_id, para_in_list as usize)
    }

    /// 아무 내용도 없는 빈 문서인가 — 웹한글컨트롤 `IsEmpty`(§8.2.7).
    #[wasm_bindgen(js_name = isEmptyDocument)]
    pub fn is_empty_document_api(&self) -> bool {
        self.is_empty_document()
    }

    /// 한글 커서 좌표(list/para/pos)에 누름틀을 넣는다 — 웹한글컨트롤 `CreateField`.
    ///
    /// `pos` 는 코드 유닛이다(확장 컨트롤 하나가 8칸). 글자 번호를 받는
    /// `insertClickHereField` 와 좌표계가 다르다.
    #[wasm_bindgen(js_name = insertClickHereFieldAtCursor)]
    pub fn insert_click_here_field_at_cursor_api(
        &mut self,
        list_id: u32,
        para_in_list: u32,
        pos: u32,
        guide: &str,
        memo: &str,
        name: &str,
        editable: bool,
    ) -> Result<String, JsValue> {
        self.insert_click_here_field_at_cursor(
            list_id,
            para_in_list as usize,
            pos as usize,
            guide,
            memo,
            name,
            editable,
        )
        .map_err(|e| e.into())
    }

    /// 한글 커서 좌표계(`list`/`para`/`pos`)를 쓰는 데 필요한 문서 사실.
    ///
    /// 리스트 표와 루트 리스트의 시작·끝 위치를 함께 준다. 자세한 계약은
    /// `DocumentCore::get_cursor_model_json`.
    #[wasm_bindgen(js_name = getCursorModel)]
    pub fn get_cursor_model(&self) -> String {
        self.get_cursor_model_json()
    }

    /// 문서에 저장된 캐럿 위치를 **원본 값 그대로** 돌려준다.
    ///
    /// 한글은 문서를 열면 이 자리에 캐럿을 놓는다(`GetPos` 첫 답과 일치). studio 의
    /// `getCaretPosition` 은 이 값을 구역/문단으로 해석하지만, 여기서는 해석하지 않는다 —
    /// `list` 는 구역 번호가 아니라 리스트 아이디다.
    #[wasm_bindgen(js_name = getStoredCaret)]
    pub fn get_stored_caret(&self) -> String {
        let props = &self.document.doc_properties;
        format!(
            "{{\"list\":{},\"para\":{},\"pos\":{}}}",
            props.caret_list_id, props.caret_para_id, props.caret_char_pos,
        )
    }

    /// 필드 이름을 바꾼다 — 누름틀과 셀 필드를 모두 다룬다.
    ///
    /// `updateClickHereProps` 는 누름틀 전용이라 셀 필드에서 `{"ok":false}` 를 돌려준다.
    /// 웹한글컨트롤 `RenameField`(§8.3.36)의 계약은 두 갈래를 가리지 않는다.
    ///
    /// 반환: JSON `{"ok":true,"renamed":N}` / `{"ok":false,"renamed":0}`
    #[wasm_bindgen(js_name = renameField)]
    pub fn rename_field_api(&mut self, oldname: &str, newname: &str) -> String {
        match self.rename_field_by_name(oldname, newname) {
            Ok(json) => json,
            Err(_) => r#"{"ok":false,"renamed":0}"#.to_string(),
        }
    }

    // ─── 경로 기반 중첩 표 API ───────────────────────────────

    /// 경로 기반 커서 좌표 조회 (중첩 표용).
    ///
    /// path_json: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`
    /// 반환: JSON `{"pageIndex":N,"x":F,"y":F,"height":F}`
    #[wasm_bindgen(js_name = getCursorRectByPath)]
    pub fn get_cursor_rect_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// [#2021] 경로 기반 커서 좌표 조회 + 페이지 힌트 — 직전 캐럿 페이지를 전달하면
    /// 해당 페이지(±1)를 먼저 탐색해, 거대 표 문서에서 캐시 무효화 직후의 선형 페이지
    /// 재빌드 비용을 피한다. 힌트가 틀려도 종전 전체 탐색으로 fallback (좌표 불변).
    #[wasm_bindgen(js_name = getCursorRectByPathNear)]
    pub fn get_cursor_rect_by_path_near(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        hint_page: u32,
    ) -> Result<String, JsValue> {
        self.get_cursor_rect_by_path_with_hint(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            char_offset as usize,
            Some(hint_page),
        )
        .map_err(|e| e.into())
    }

    /// 경로 기반 셀 정보 조회 (중첩 표용).
    ///
    /// `path_json`: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`. 마지막 단계의
    /// `controlIndex`가 표, `cellIndex`가 조회할 칸이며 세 필드가 모두 필요하다. 형식과 중첩
    /// 예시는 `getTableDimensionsByPath` 설명을 본다.
    ///
    /// 반환: JSON `{"row":N,"col":N,"rowSpan":N,"colSpan":N}`
    #[wasm_bindgen(js_name = getCellInfoByPath)]
    pub fn get_cell_info_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        self.get_cell_info_by_path_native(section_idx as usize, parent_para_idx as usize, path_json)
            .map_err(|e| e.into())
    }

    /// 경로 기반 표 차원 조회 (중첩 표용).
    ///
    /// `path_json`은 본문 문단 `parent_para_idx`에서 시작해 표까지 내려가는 단계의 배열이다.
    /// `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`
    /// - `controlIndex`: 현재 문단의 컨트롤 번호(표·글상자 등).
    /// - `cellIndex`: 그 표의 칸 번호(행 우선, 0부터). 글상자는 글상자 번호(독립 글상자는 0).
    /// - `cellParaIndex`: 그 칸(글상자) 안 문단 번호.
    ///
    /// 이 API는 표 자체를 가리키므로 **마지막 단계에는 `controlIndex`만 필요**하다. 마지막 단계의
    /// `cellIndex`·`cellParaIndex`는 생략할 수 있고, 주어져도 쓰지 않는다. 앞 단계(바깥 표의 칸을
    /// 지나는 단계)는 세 필드가 모두 필요하다.
    ///
    /// 예: 본문 문단 3의 컨트롤 1(바깥 표) → 그 표 칸 2의 문단 0에 든 컨트롤 0(안쪽 표)
    /// `getTableDimensionsByPath(0, 3, '[{"controlIndex":1,"cellIndex":2,"cellParaIndex":0},{"controlIndex":0}]')`
    ///
    /// 반환: JSON `{"rowCount":N,"colCount":N,"cellCount":N}`
    #[wasm_bindgen(js_name = getTableDimensionsByPath)]
    pub fn get_table_dimensions_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        self.get_table_dimensions_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
        )
        .map_err(|e| e.into())
    }

    /// 경로 기반 표 셀 바운딩박스 조회 (중첩 표용).
    ///
    /// `path_json` 형식은 `getTableDimensionsByPath`와 같다. 표 자체를 가리키므로 마지막 단계에는
    /// `controlIndex`만 필요하고 `cellIndex`·`cellParaIndex`는 생략할 수 있다(주어져도 쓰지 않음).
    ///
    /// 반환: JSON 배열 `[{"cellIdx":N,"row":N,"col":N,...,"x":F,"y":F,"w":F,"h":F}, ...]`
    #[wasm_bindgen(js_name = getTableCellBboxesByPath)]
    pub fn get_table_cell_bboxes_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        self.get_table_cell_bboxes_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
        )
        .map_err(|e| e.into())
    }

    /// 경로 기반 수직 커서 이동 (중첩 표용).
    ///
    /// 반환: JSON `{DocumentPosition + CursorRect + preferredX}`
    #[wasm_bindgen(js_name = moveVerticalByPath)]
    pub fn move_vertical_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        delta: i32,
        preferred_x: f64,
    ) -> Result<String, JsValue> {
        self.move_vertical_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            char_offset as usize,
            delta,
            preferred_x,
        )
        .map_err(|e| e.into())
    }

    // ─── Phase 4: Selection API ──────────────────────────────

    /// 본문 선택 영역의 줄별 사각형을 반환한다.
    ///
    /// 반환: JSON 배열 `[{"pageIndex":N,"x":F,"y":F,"width":F,"height":F}, ...]`
    #[wasm_bindgen(js_name = getSelectionRects)]
    pub fn get_selection_rects(
        &self,
        section_idx: u32,
        start_para_idx: u32,
        start_char_offset: u32,
        end_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_selection_rects_native(
            section_idx as usize,
            start_para_idx as usize,
            start_char_offset as usize,
            end_para_idx as usize,
            end_char_offset as usize,
            None,
            None,
        )
        .map_err(|e| e.into())
    }

    /// 셀 내 선택 영역의 줄별 사각형을 반환한다.
    ///
    /// 반환: JSON 배열 `[{"pageIndex":N,"x":F,"y":F,"width":F,"height":F}, ...]`
    #[wasm_bindgen(js_name = getSelectionRectsInCell)]
    pub fn get_selection_rects_in_cell(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_selection_rects_native(
            section_idx as usize,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
            Some((
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
            )),
            None,
        )
        .map_err(|e| e.into())
    }

    /// `getSelectionRectsInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, startCellParaIdx,
    /// startCharOffset, endCellParaIdx, endCharOffset, startPageHint?, endPageHint? }`.
    /// page hint가 누락되거나 유효하지 않으면 positional 과 동일한 전체 탐색을 사용한다.
    #[wasm_bindgen(js_name = getSelectionRectsInCellEx)]
    pub fn get_selection_rects_in_cell_ex(&self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.get_selection_rects_native(
            options.index("sectionIdx")?,
            options.index("startCellParaIdx")?,
            options.index("startCharOffset")?,
            options.index("endCellParaIdx")?,
            options.index("endCharOffset")?,
            Some((
                options.index("parentParaIdx")?,
                options.index("controlIdx")?,
                options.index("cellIdx")?,
            )),
            options
                .unsigned("startPageHint")
                .zip(options.unsigned("endPageHint")),
        )
        .map_err(|e| e.into())
    }

    /// 전체 cellPath로 중첩 셀 선택 영역의 줄별 사각형을 반환한다(#4272).
    ///
    /// `path_json`의 마지막 엔트리는 선택 대상 셀을 지정하며, 시작·끝 문단 인덱스는
    /// 별도 인자로 받아 여러 문단 선택도 같은 컨테이너 경로에서 처리한다.
    #[wasm_bindgen(js_name = getSelectionRectsInCellByPath)]
    pub fn get_selection_rects_in_cell_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_selection_rects_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            path_json,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
            None,
        )
        .map_err(|e| e.into())
    }

    /// `getSelectionRectsInCellByPath`의 page hint options 변형(#4272).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, path, startCellParaIdx,
    /// startCharOffset, endCellParaIdx, endCharOffset, startPageHint?, endPageHint? }`.
    /// `path`는 cellPath JSON 문자열이다.
    #[wasm_bindgen(js_name = getSelectionRectsInCellByPathEx)]
    pub fn get_selection_rects_in_cell_by_path_ex(
        &self,
        options_json: &str,
    ) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        let path_json = options.text("path")?;
        self.get_selection_rects_in_cell_by_path_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            path_json,
            options.index("startCellParaIdx")?,
            options.index("startCharOffset")?,
            options.index("endCellParaIdx")?,
            options.index("endCharOffset")?,
            options
                .unsigned("startPageHint")
                .zip(options.unsigned("endPageHint")),
        )
        .map_err(|e| e.into())
    }

    /// 각주/미주 내부 선택 영역의 줄별 사각형을 반환한다.
    #[wasm_bindgen(js_name = getSelectionRectsInFootnote)]
    pub fn get_selection_rects_in_footnote(
        &self,
        page_num: u32,
        footnote_index: u32,
        start_fn_para_idx: u32,
        start_char_offset: u32,
        end_fn_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.get_selection_rects_in_footnote_native(
            page_num,
            footnote_index as usize,
            start_fn_para_idx as usize,
            start_char_offset as usize,
            end_fn_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 본문 선택 영역을 삭제한다.
    ///
    /// 본문 선택을 개체·각주 칸을 포함한 캐럿 위치로 지운다.
    #[wasm_bindgen(js_name = deleteRangeLogical)]
    pub fn delete_range_logical(
        &mut self,
        section_idx: u32,
        start_para_idx: u32,
        start_logical: u32,
        end_para_idx: u32,
        end_logical: u32,
    ) -> Result<String, JsValue> {
        self.delete_range_logical_native(
            section_idx as usize,
            start_para_idx as usize,
            start_logical as usize,
            end_para_idx as usize,
            end_logical as usize,
        )
        .map_err(|e| e.into())
    }

    /// 반환: JSON `{"ok":true,"paraIdx":N,"charOffset":N}`
    #[wasm_bindgen(js_name = deleteRange)]
    pub fn delete_range(
        &mut self,
        section_idx: u32,
        start_para_idx: u32,
        start_char_offset: u32,
        end_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.delete_range_native(
            section_idx as usize,
            start_para_idx as usize,
            start_char_offset as usize,
            end_para_idx as usize,
            end_char_offset as usize,
            None,
        )
        .map_err(|e| e.into())
    }

    /// 셀 내 선택 영역을 삭제한다.
    ///
    /// 반환: JSON `{"ok":true,"paraIdx":N,"charOffset":N}`
    #[wasm_bindgen(js_name = deleteRangeInCell)]
    pub fn delete_range_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.delete_range_native(
            section_idx as usize,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
            Some((
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
            )),
        )
        .map_err(|e| e.into())
    }

    /// `deleteRangeInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, startCellParaIdx,
    /// startCharOffset, endCellParaIdx, endCharOffset }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = deleteRangeInCellEx)]
    pub fn delete_range_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.delete_range_native(
            options.index("sectionIdx")?,
            options.index("startCellParaIdx")?,
            options.index("startCharOffset")?,
            options.index("endCellParaIdx")?,
            options.index("endCharOffset")?,
            Some((
                options.index("parentParaIdx")?,
                options.index("controlIdx")?,
                options.index("cellIdx")?,
            )),
        )
        .map_err(|e| e.into())
    }

    // ─── Phase 4 끝 ─────────────────────────────────────────

    // ─── Phase 3 끝 ─────────────────────────────────────────

    // ─── Phase 2 끝 ─────────────────────────────────────────

    /// 문서를 HWP 바이너리로 내보낸다.
    ///
    /// Document IR을 HWP 5.0 CFB 바이너리로 직렬화하여 반환한다.
    /// HWPX 출처 문서는 `export_hwp_with_adapter` 를 통해 HWPX→HWP IR 매핑 어댑터를
    /// 자동 적용하여 한컴 호환성과 자기 재로드 페이지 보존을 보장한다 (#178).
    /// HWP 출처는 어댑터가 no-op 이므로 기존 동작과 동일.
    #[wasm_bindgen(js_name = exportHwp)]
    pub fn export_hwp(&self) -> Result<Vec<u8>, JsValue> {
        self.export_hwp_with_adapter_snapshot()
            .map_err(|e| e.into())
    }

    /// HWP 바이트와 이번 산출물의 내용 손실을 같은 결과로 반환한다 (#4430).
    ///
    /// 명시적 Studio 저장은 이 API를 사용한다. 기존 `exportHwp()`는 호환성을 위해
    /// byte-only로 유지되며, autosave/embed/history/compare/hwpctl/digest 등 별도
    /// 소비자는 아직 보고서를 받지 않는다.
    #[wasm_bindgen(js_name = exportHwpWithReport)]
    pub fn export_hwp_with_report(&self) -> Result<DocumentExport, JsValue> {
        self.export_hwp_with_adapter_snapshot_with_report()
            .map(DocumentExport::from)
            .map_err(JsValue::from)
    }

    /// 문서를 HWP5 EncryptVersion 4 비밀번호 문서로 내보낸다.
    ///
    /// browser UI는 암호를 저장하지 않고 저장 시점에만 전달한다. HWPX 출처 문서는 일반
    /// HWP 저장과 동일하게 HWPX-to-HWP adapter를 먼저 적용한다.
    #[wasm_bindgen(js_name = exportHwpWithPassword)]
    pub fn export_hwp_with_password_wasm(&self, password: &str) -> Result<Vec<u8>, JsValue> {
        self.export_hwp_with_adapter_with_password(password.as_bytes())
            .map_err(|e| e.into())
    }

    /// 비밀번호 HWP 바이트 + 내용 손실 보고 (#4430).
    #[wasm_bindgen(js_name = exportHwpWithPasswordAndReport)]
    pub fn export_hwp_with_password_and_report_wasm(
        &self,
        password: &str,
    ) -> Result<DocumentExport, JsValue> {
        self.export_hwp_with_adapter_snapshot_with_password_and_report(password.as_bytes())
            .map(DocumentExport::from)
            .map_err(JsValue::from)
    }

    /// Document IR을 HWPX(ZIP+XML)로 직렬화하여 반환한다.
    #[wasm_bindgen(js_name = exportHwpx)]
    pub fn export_hwpx(&self) -> Result<Vec<u8>, JsValue> {
        self.export_hwpx_native().map_err(|e| e.into())
    }

    /// HWPX 바이트와 이번 산출물의 내용 손실을 같은 결과로 반환한다 (#4430).
    #[wasm_bindgen(js_name = exportHwpxWithReport)]
    pub fn export_hwpx_with_report(&self) -> Result<DocumentExport, JsValue> {
        self.export_hwpx_native_with_report()
            .map(DocumentExport::from)
            .map_err(JsValue::from)
    }

    /// 문서를 ODF AES-256-CBC/PBKDF2 비밀번호 보호 HWPX로 내보낸다.
    #[wasm_bindgen(js_name = exportHwpxWithPassword)]
    pub fn export_hwpx_with_password_wasm(&self, password: &str) -> Result<Vec<u8>, JsValue> {
        self.export_hwpx_native_with_password(password.as_bytes())
            .map_err(|e| e.into())
    }

    /// 비밀번호 HWPX 바이트 + 내용 손실 보고 (#4430).
    #[wasm_bindgen(js_name = exportHwpxWithPasswordAndReport)]
    pub fn export_hwpx_with_password_and_report_wasm(
        &self,
        password: &str,
    ) -> Result<DocumentExport, JsValue> {
        self.export_hwpx_native_with_password_and_report(password.as_bytes())
            .map(DocumentExport::from)
            .map_err(JsValue::from)
    }

    /// HML 원본의 공통 IR을 HWPML 2.91 XML로 직렬화하여 반환한다.
    #[wasm_bindgen(js_name = exportHml)]
    pub fn export_hml(&self) -> Result<Vec<u8>, JsValue> {
        self.export_hml_native()
            .map_err(|error| JsValue::from_str(&format_hml_export_error(&error)))
    }

    /// 어댑터 적용 + HWP 직렬화 + 자기 재로드 검증을 수행하고 결과를 JSON 으로 반환한다 (#178).
    ///
    /// 반환 JSON:
    /// ```json
    /// {
    ///   "bytesLen": 678912,
    ///   "pageCountBefore": 9,
    ///   "pageCountAfter": 9,
    ///   "recovered": true
    /// }
    /// ```
    ///
    /// 본 함수는 검증 메타데이터만 반환하며 bytes 자체는 별도 호출 (`exportHwp`) 로 받아야 한다.
    /// 검증과 실제 사용을 분리하여 호출자가 결과에 따라 다른 동작을 취할 수 있도록 한다.
    #[wasm_bindgen(js_name = exportHwpVerify)]
    pub fn export_hwp_verify(&self) -> Result<String, JsValue> {
        let v = self.serialize_hwp_with_verify().map_err(JsValue::from)?;
        Ok(format!(
            "{{\"bytesLen\":{},\"pageCountBefore\":{},\"pageCountAfter\":{},\"recovered\":{}}}",
            v.bytes_len, v.page_count_before, v.page_count_after, v.recovered
        ))
    }

    /// 원본 파일 형식을 반환한다 ("hwp", "hwpx", "hml", 또는 "pdf").
    #[wasm_bindgen(js_name = getSourceFormat)]
    pub fn get_source_format(&self) -> String {
        source_format_name(self.core.source_format).to_string()
    }

    /// HML 열기 메타데이터와 손실 진단을 JSON으로 반환한다.
    /// 다른 입력 포맷에서는 `null`을 반환한다.
    #[wasm_bindgen(js_name = getHmlOpenMetadata)]
    pub fn get_hml_open_metadata(&self) -> String {
        let Some(metadata) = self.core.hml_metadata() else {
            return "null".to_string();
        };
        let encoding = match metadata.encoding {
            crate::parser::hml::HmlEncoding::Utf8 => "utf-8",
            crate::parser::hml::HmlEncoding::Utf16Le => "utf-16le",
            crate::parser::hml::HmlEncoding::Utf16Be => "utf-16be",
        };
        let warnings = metadata
            .warnings
            .iter()
            .map(hml_warning_json)
            .collect::<Vec<_>>();
        let save_state = hml_save_state(&self.core);
        serde_json::json!({
            "format": "hml",
            "hwpmlVersion": metadata.hwpml_version,
            "encoding": encoding,
            "resourceCount": metadata.resource_count,
            "warnings": warnings,
            "hmlSavable": save_state.hml_savable,
            "saveBlockers": save_state.blockers,
        })
        .to_string()
    }

    /// HML 저장 가능 여부와 모든 차단 진단을 canonical JSON DTO로 반환한다.
    #[wasm_bindgen(js_name = getHmlSaveState)]
    pub fn get_hml_save_state(&self) -> String {
        serde_json::to_string(&hml_save_state(&self.core))
            .expect("HML save-state DTO serialization cannot fail")
    }

    /// HWPX 비표준 감지 경고를 JSON 문자열로 반환한다 (#177).
    ///
    /// ## 반환 형식
    ///
    /// ```json
    /// {
    ///   "count": 3,
    ///   "summary": {
    ///     "lineseg 배열이 비어있음": 1,
    ///     "lineseg 가 미계산 상태 (line_height=0)": 2
    ///   },
    ///   "warnings": [
    ///     {
    ///       "section": 0,
    ///       "paragraph": 5,
    ///       "kind": "LinesegArrayEmpty",
    ///       "cell": null
    ///     },
    ///     {
    ///       "section": 0,
    ///       "paragraph": 10,
    ///       "kind": "LinesegUncomputed",
    ///       "cell": {"ctrl": 0, "row": 0, "col": 1, "innerPara": 0}
    ///     }
    ///   ]
    /// }
    /// ```
    #[wasm_bindgen(js_name = getValidationWarnings)]
    pub fn get_validation_warnings(&self) -> String {
        let report = self.core.validation_report();

        // summary 직렬화 (HashMap 순서 안정화를 위해 키 정렬)
        let mut summary_parts: Vec<String> = Vec::new();
        let mut entries: Vec<(String, usize)> = report.summary().into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (k, v) in &entries {
            // 경고 메시지는 한국어 고정 문자열이므로 `"` / `\` 만 escape.
            let escaped = k.replace('\\', "\\\\").replace('"', "\\\"");
            summary_parts.push(format!("\"{}\":{}", escaped, v));
        }

        // warnings 직렬화
        let mut warning_parts: Vec<String> = Vec::new();
        for w in &report.warnings {
            let cell_part = match &w.cell_path {
                Some(cp) => format!(
                    r#"{{"ctrl":{},"row":{},"col":{},"innerPara":{}}}"#,
                    cp.table_ctrl_idx, cp.row, cp.col, cp.inner_para_idx,
                ),
                None => "null".to_string(),
            };
            let kind_name = match &w.kind {
                crate::document_core::validation::WarningKind::LinesegArrayEmpty => {
                    "LinesegArrayEmpty"
                }
                crate::document_core::validation::WarningKind::LinesegUncomputed => {
                    "LinesegUncomputed"
                }
                crate::document_core::validation::WarningKind::LinesegTextRunReflow => {
                    "LinesegTextRunReflow"
                }
            };
            warning_parts.push(format!(
                r#"{{"section":{},"paragraph":{},"kind":"{}","cell":{}}}"#,
                w.section_idx, w.paragraph_idx, kind_name, cell_part,
            ));
        }

        format!(
            r#"{{"count":{},"summary":{{{}}},"warnings":[{}]}}"#,
            report.len(),
            summary_parts.join(","),
            warning_parts.join(","),
        )
    }

    /// 사용자 명시 요청에 의한 lineseg 전체 reflow (#177).
    ///
    /// `reflow_zero_height_paragraphs` 의 자동 경로와 달리, "빈 line_segs + text 존재"
    /// 케이스까지 포함해 재계산한다. 반환값은 실제로 reflow 된 문단 개수.
    ///
    /// 호출 이후 렌더 캐시·페이지네이션이 갱신되므로 즉시 렌더링하면 보정된 결과가 보인다.
    #[wasm_bindgen(js_name = reflowLinesegs)]
    pub fn reflow_linesegs(&mut self) -> usize {
        self.core.reflow_linesegs_on_demand()
    }

    /// 배포용(읽기전용) 문서를 편집 가능한 일반 문서로 변환한다.
    ///
    /// 반환값: JSON `{"ok":true,"converted":true}` 또는 `{"ok":true,"converted":false}`
    #[wasm_bindgen(js_name = convertToEditable)]
    pub fn convert_to_editable(&mut self) -> Result<String, JsValue> {
        self.convert_to_editable_native().map_err(|e| e.into())
    }

    /// Batch 모드를 시작한다. 이후 Command 호출 시 paginate()를 건너뛴다.
    #[wasm_bindgen(js_name = beginBatch)]
    pub fn begin_batch(&mut self) -> Result<String, JsValue> {
        self.begin_batch_native().map_err(|e| e.into())
    }

    /// Batch 모드를 종료하고 누적된 이벤트를 반환한다.
    #[wasm_bindgen(js_name = endBatch)]
    pub fn end_batch(&mut self) -> Result<String, JsValue> {
        self.end_batch_native().map_err(|e| e.into())
    }

    /// 현재 이벤트 로그를 JSON으로 반환한다.
    #[wasm_bindgen(js_name = getEventLog)]
    pub fn get_event_log(&self) -> String {
        self.serialize_event_log()
    }

    // ─── Undo/Redo 스냅샷 API ──────────────────────────

    /// Document 스냅샷을 저장하고 ID를 반환한다.
    #[wasm_bindgen(js_name = saveSnapshot)]
    pub fn save_snapshot(&mut self) -> u32 {
        self.save_snapshot_native()
    }

    /// 지정 ID의 스냅샷으로 Document를 복원한다.
    #[wasm_bindgen(js_name = restoreSnapshot)]
    pub fn restore_snapshot(&mut self, id: u32) -> Result<String, JsValue> {
        self.restore_snapshot_native(id).map_err(|e| e.into())
    }

    /// 지정 ID의 스냅샷을 제거하여 메모리를 해제한다.
    #[wasm_bindgen(js_name = discardSnapshot)]
    pub fn discard_snapshot(&mut self, id: u32) {
        self.discard_snapshot_native(id)
    }

    /// undo 스냅샷 저장소의 축출 상한. studio 예산의 유일한 출처다 (#7002 후속).
    ///
    /// studio 는 이 값에서 예산(`상한 - 2`)을 계산한다. 상수를 양쪽에 두면 순 Rust
    /// 변경에서 frontend 레인이 skip 되어 드리프트가 CI 를 통과했다 — 값을 내보내
    /// 사본을 없앤다.
    #[wasm_bindgen(js_name = snapshotCapacity)]
    pub fn snapshot_capacity(&self) -> u32 {
        DocumentCore::MAX_SNAPSHOTS as u32
    }

    /// 삭제 직전 문단 범위 원본을 조각으로 보관한다 (#5769).
    ///
    /// 반드시 `deleteRangeNative` 호출 **전**에 불린다. 반환 조각 ID 는
    /// `restoreDeleteFragment`/`discardDeleteFragment` 에 쓴다.
    #[wasm_bindgen(js_name = captureDeleteRange)]
    pub fn capture_delete_range(
        &mut self,
        section_idx: usize,
        start_para: usize,
        end_para: usize,
    ) -> Result<u32, JsValue> {
        self.capture_delete_range_native(section_idx, start_para, end_para)
            .map_err(|e| e.into())
    }

    /// 삭제 조각을 원래 자리에 되돌려 끼운다 — 삭제의 참 역연산 (#5769).
    ///
    /// 스냅샷 복원과 달리 문서 전체가 아니라 삭제 범위+꼬리 줄 좌표만 되돌린다.
    /// 성공 시 조각은 소비(제거)된다.
    #[wasm_bindgen(js_name = restoreDeleteFragment)]
    pub fn restore_delete_fragment(&mut self, id: u32) -> Result<String, JsValue> {
        self.restore_delete_fragment_native(id)
            .map_err(|e| e.into())
    }

    /// 삭제 조각을 제거하여 메모리를 해제한다 — 히스토리 축출·클리어 시 스냅샷
    /// `discardSnapshot` 과 짝으로 호출한다(#5769).
    #[wasm_bindgen(js_name = discardDeleteFragment)]
    pub fn discard_delete_fragment(&mut self, id: u32) {
        self.discard_delete_fragment_native(id)
    }

    /// 속성 변경 직전 구역 raw 스트림+봉인을 보관한다 (#5769 Stage 4).
    ///
    /// 반드시 `setSectionDef` 호출 **전**에 불린다. 반환 ID 는
    /// `restoreSectionRaw`/`discardSectionRaw` 에 쓴다.
    #[wasm_bindgen(js_name = captureSectionRaw)]
    pub fn capture_section_raw(&mut self, section_idx: usize) -> Result<u32, JsValue> {
        self.capture_section_raw_native(section_idx)
            .map_err(|e| e.into())
    }

    /// 그림 리사이즈 전에 원본 변환과 필요한 본문 줄 상태를 보관한다.
    #[wasm_bindgen(js_name = capturePictureTransform)]
    pub fn capture_picture_transform(&mut self, target_json: &str) -> Result<u32, JsValue> {
        self.capture_picture_transform_native(target_json)
            .map_err(|e| e.into())
    }

    /// 리사이즈가 발행한 줄의 차이만 저널에 남긴다.
    #[wasm_bindgen(js_name = sealPictureTransform)]
    pub fn seal_picture_transform(&mut self, id: u32) -> Result<(), JsValue> {
        self.seal_picture_transform_native(id).map_err(|e| e.into())
    }

    /// 저장 상태와 현재 상태를 교환한다. 같은 ID로 Undo/Redo를 수행한다.
    #[wasm_bindgen(js_name = swapPictureTransform)]
    pub fn swap_picture_transform(&mut self, id: u32) -> Result<(), JsValue> {
        self.swap_picture_transform_native(id).map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = discardPictureTransform)]
    pub fn discard_picture_transform(&mut self, id: u32) {
        self.discard_picture_transform_native(id);
    }

    /// 캡처한 구역 raw 를 되돌린다 — old 속성 재적용(재무효화) **뒤** 에 불린다 (#5769 Stage 4).
    #[wasm_bindgen(js_name = restoreSectionRaw)]
    pub fn restore_section_raw(&mut self, id: u32) -> Result<String, JsValue> {
        self.restore_section_raw_native(id).map_err(|e| e.into())
    }

    /// 구역 raw 캡처를 제거하여 메모리를 해제한다 — 히스토리 축출·클리어 계약 (#5769 Stage 4).
    #[wasm_bindgen(js_name = discardSectionRaw)]
    pub fn discard_section_raw(&mut self, id: u32) {
        self.discard_section_raw_native(id)
    }

    /// 캐럿 위치의 글자 속성을 조회한다.
    ///
    /// 반환값: JSON 객체 (fontFamily, fontSize, bold, italic, underline, strikethrough, textColor 등)
    #[wasm_bindgen(js_name = getCharPropertiesAt)]
    pub fn get_char_properties_at(
        &self,
        sec_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, JsValue> {
        self.get_char_properties_at_native(sec_idx, para_idx, char_offset)
            .map_err(|e| e.into())
    }

    /// 셀 내부 문단의 글자 속성을 조회한다.
    #[wasm_bindgen(js_name = getCellCharPropertiesAt)]
    pub fn get_cell_char_properties_at(
        &self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        char_offset: usize,
    ) -> Result<String, JsValue> {
        self.get_cell_char_properties_at_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            char_offset,
        )
        .map_err(|e| e.into())
    }

    /// 캐럿 위치의 문단 속성을 조회한다.
    ///
    /// 반환값: JSON 객체 (alignment, lineSpacing, marginLeft, marginRight, indent 등)
    #[wasm_bindgen(js_name = getParaPropertiesAt)]
    pub fn get_para_properties_at(
        &self,
        sec_idx: usize,
        para_idx: usize,
    ) -> Result<String, JsValue> {
        self.get_para_properties_at_native(sec_idx, para_idx)
            .map_err(|e| e.into())
    }

    /// 셀 내부 문단의 문단 속성을 조회한다.
    #[wasm_bindgen(js_name = getCellParaPropertiesAt)]
    pub fn get_cell_para_properties_at(
        &self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
    ) -> Result<String, JsValue> {
        self.get_cell_para_properties_at_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
        )
        .map_err(|e| e.into())
    }

    /// 문서에 정의된 스타일 목록을 조회한다.
    ///
    /// 반환값: JSON 배열 [{ id, name, englishName, type, paraShapeId, charShapeId }, ...]
    #[wasm_bindgen(js_name = getStyleList)]
    pub fn get_style_list(&self) -> String {
        let styles = &self.core.document.doc_info.styles;
        let mut items = Vec::new();
        for (i, s) in styles.iter().enumerate() {
            items.push(format!(
                "{{\"id\":{},\"name\":\"{}\",\"englishName\":\"{}\",\"type\":{},\"nextStyleId\":{},\"paraShapeId\":{},\"charShapeId\":{}}}",
                i,
                json_escape(&s.local_name),
                json_escape(&s.english_name),
                s.style_type,
                s.next_style_id,
                s.para_shape_id,
                s.char_shape_id
            ));
        }
        format!("[{}]", items.join(","))
    }

    /// 특정 스타일의 CharShape/ParaShape 속성을 상세 조회한다.
    ///
    /// 반환값: JSON { charProps: {...}, paraProps: {...} }
    #[wasm_bindgen(js_name = getStyleDetail)]
    pub fn get_style_detail(&self, style_id: u32) -> String {
        let styles = &self.core.document.doc_info.styles;
        let style = match styles.get(style_id as usize) {
            Some(s) => s,
            None => return "{}".to_string(),
        };
        let char_json = self
            .core
            .build_char_properties_json_by_id(style.char_shape_id);

        // 스타일의 기본 ParaShape에 번호 정보가 없으면,
        // 이 스타일을 사용하는 실제 문단의 ParaShape에서 조회
        let effective_psid =
            self.find_effective_para_shape_for_style(style_id, style.para_shape_id);
        let para_json = self.core.build_para_properties_json(effective_psid, 0);
        format!(
            "{{\"charProps\":{},\"paraProps\":{}}}",
            char_json, para_json
        )
    }

    /// 스타일의 실효 ParaShape ID를 찾는다.
    /// 스타일 정의의 ParaShape에 번호 정보가 없으면, 이 스타일을 사용하는 문단에서 조회한다.
    fn find_effective_para_shape_for_style(&self, style_id: u32, base_psid: u16) -> u16 {
        use crate::model::style::HeadType;
        // 기본 ParaShape에 이미 번호 정보가 있으면 그대로 사용
        if let Some(ps) = self
            .core
            .document
            .doc_info
            .para_shapes
            .get(base_psid as usize)
        {
            if ps.head_type != HeadType::None {
                return base_psid;
            }
        }
        // 이 스타일을 사용하는 첫 번째 문단의 para_shape_id에서 번호 정보 탐색
        let sid = style_id as u8;
        for section in &self.core.document.sections {
            for para in &section.paragraphs {
                if para.style_id == sid {
                    if let Some(ps) = self
                        .core
                        .document
                        .doc_info
                        .para_shapes
                        .get(para.para_shape_id as usize)
                    {
                        if ps.head_type != HeadType::None {
                            return para.para_shape_id;
                        }
                    }
                }
            }
        }
        base_psid
    }

    /// 스타일의 메타 정보(이름/영문이름/nextStyleId)를 수정한다.
    ///
    /// json: {"name":"...", "englishName":"...", "nextStyleId":0}
    #[wasm_bindgen(js_name = updateStyle)]
    pub fn update_style(&mut self, style_id: u32, json: &str) -> bool {
        use crate::document_core::helpers::json_i32;
        let styles = &mut self.core.document.doc_info.styles;
        let style = match styles.get_mut(style_id as usize) {
            Some(s) => s,
            None => return false,
        };
        // 이름 파싱
        if let Some(name) = crate::document_core::helpers::json_str(json, "name") {
            style.local_name = name;
        }
        if let Some(en) = crate::document_core::helpers::json_str(json, "englishName") {
            style.english_name = en;
        }
        if let Some(v) = crate::document_core::helpers::json_u8(json, "nextStyleId") {
            style.next_style_id = v;
        }
        // raw_data 무효화 (수정됨)
        style.raw_data = None;
        // DocInfo 스트림 무효화. serialize_doc_info 는 raw_stream_dirty 가 false 이면
        // 원본 스트림을 그대로 반환하고(레코드 raw_data 는 그 이전에 단락됨), 이름/nextStyleId
        // 변경이 .hwp 저장에서 유실된다. 형제 update_style_shapes 는 이미 이 플래그를 세운다.
        self.core.document.doc_info.raw_stream_dirty = true;
        true
    }

    /// 스타일의 CharShape/ParaShape를 수정한다.
    ///
    /// charMods/paraMods는 기존 parse_char_shape_mods/parse_para_shape_mods와 동일한 JSON 형식
    #[wasm_bindgen(js_name = updateStyleShapes)]
    pub fn update_style_shapes(
        &mut self,
        style_id: u32,
        char_mods_json: &str,
        para_mods_json: &str,
    ) -> bool {
        use crate::document_core::helpers::{
            build_tab_def_from_json, json_has_border_keys, json_has_tab_keys,
            parse_char_shape_mods, parse_json_i16_array, parse_para_shape_mods,
        };

        let styles = &self.core.document.doc_info.styles;
        let style = match styles.get(style_id as usize) {
            Some(s) => s.clone(),
            None => return false,
        };
        let old_csid = style.char_shape_id as u32;
        let old_psid = style.para_shape_id;
        let style_type = style.style_type;

        // CharShape 수정
        if !char_mods_json.is_empty() && char_mods_json != "{}" {
            let mut char_mods = parse_char_shape_mods(char_mods_json);
            // 테두리/배경은 글자 모양 적용 경로처럼 BorderFill 을 찾거나 만들어 단다.
            if json_has_border_keys(char_mods_json) {
                char_mods.border_fill_id =
                    Some(self.core.create_border_fill_from_json(char_mods_json));
            }
            if let Some(cs) = self
                .core
                .document
                .doc_info
                .char_shapes
                .get(style.char_shape_id as usize)
            {
                let new_cs = char_mods.apply_to(cs);
                // 새 CharShape를 추가하고 스타일에 연결
                self.core.document.doc_info.char_shapes.push(new_cs);
                let new_id = (self.core.document.doc_info.char_shapes.len() - 1) as u16;
                self.core.document.doc_info.styles[style_id as usize].char_shape_id = new_id;
            }
        }

        // ParaShape 수정
        if !para_mods_json.is_empty() && para_mods_json != "{}" {
            let mut para_mods = parse_para_shape_mods(para_mods_json);
            // 탭 정의와 테두리/배경은 문단 모양 적용 경로처럼 찾거나 만들어 달고, 테두리 간격도
            // 넣는다. 탭은 스타일의 지금 탭 정의에서 바뀐 항목만 덮어쓴다.
            if json_has_tab_keys(para_mods_json) {
                let doc_info = &self.core.document.doc_info;
                let base_tab_def_id = doc_info
                    .para_shapes
                    .get(old_psid as usize)
                    .map_or(0, |ps| ps.tab_def_id);
                let tab_def =
                    build_tab_def_from_json(para_mods_json, base_tab_def_id, &doc_info.tab_defs);
                para_mods.tab_def_id = Some(self.core.document.find_or_create_tab_def(tab_def));
            }
            if json_has_border_keys(para_mods_json) {
                para_mods.border_fill_id =
                    Some(self.core.create_border_fill_from_json(para_mods_json));
            }
            if let Some(spacing) = parse_json_i16_array(para_mods_json, "borderSpacing", 4) {
                para_mods.border_spacing = Some([spacing[0], spacing[1], spacing[2], spacing[3]]);
            }
            if let Some(ps) = self
                .core
                .document
                .doc_info
                .para_shapes
                .get(style.para_shape_id as usize)
            {
                let new_ps = para_mods.apply_to(ps);
                self.core.document.doc_info.para_shapes.push(new_ps);
                let new_id = (self.core.document.doc_info.para_shapes.len() - 1) as u16;
                self.core.document.doc_info.styles[style_id as usize].para_shape_id = new_id;
            }
        }

        // raw_data 무효화
        self.core.document.doc_info.styles[style_id as usize].raw_data = None;
        self.core.document.doc_info.raw_stream_dirty = true;

        let sid = style_id as u8;
        let mut body_targets = Vec::new();
        let mut cell_targets = Vec::new();
        for (sec_idx, section) in self.core.document.sections.iter().enumerate() {
            for (para_idx, para) in section.paragraphs.iter().enumerate() {
                if para.style_id == sid {
                    body_targets.push((sec_idx, para_idx));
                }
                for (control_idx, ctrl) in para.controls.iter().enumerate() {
                    if let Control::Table(table) = ctrl {
                        for (cell_idx, cell) in table.cells.iter().enumerate() {
                            for (cell_para_idx, cpara) in cell.paragraphs.iter().enumerate() {
                                if cpara.style_id == sid {
                                    cell_targets.push((
                                        sec_idx,
                                        para_idx,
                                        control_idx,
                                        cell_idx,
                                        cell_para_idx,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        // ── 스타일 변경을 해당 스타일을 사용하는 모든 문단에 전파 ──
        let updated_style = self.core.document.doc_info.styles[style_id as usize].clone();
        let new_csid = updated_style.char_shape_id as u32;
        let new_psid = updated_style.para_shape_id;
        // [#7490] 셀 문단은 저장 줄 기록을 두고 재조판하므로 bit 20 도 새 들여쓰기로 단다.
        // 본문 문단은 저장 원점을 유지하고 뒤 문단의 세로 위치까지 다시 잇는다.
        let (old_indent, new_indent) = self.core.para_shape_indents(old_psid, new_psid);

        for (sec_idx, para_idx) in body_targets {
            let mut previous_shape = new_psid;
            if let Some(para) = self
                .core
                .document
                .sections
                .get_mut(sec_idx)
                .and_then(|s| s.paragraphs.get_mut(para_idx))
            {
                previous_shape = para.para_shape_id;
                if style_type == 0 && para.para_shape_id == old_psid {
                    para.para_shape_id = new_psid;
                    restamp_indentation(&mut para.line_segs, old_indent, new_indent);
                }
                para.replace_style_char_shape_preserving_overrides(old_csid, new_csid);
            }
            self.core
                .reflow_body_paragraph(sec_idx, para_idx, previous_shape);
            if let Some(section) = self.core.document.sections.get_mut(sec_idx) {
                section.raw_stream = None;
            }
        }

        for (sec_idx, para_idx, control_idx, cell_idx, cell_para_idx) in cell_targets {
            if let Ok(cpara) = self.core.get_cell_paragraph_mut(
                sec_idx,
                para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            ) {
                if style_type == 0 && cpara.para_shape_id == old_psid {
                    cpara.para_shape_id = new_psid;
                    restamp_indentation(&mut cpara.line_segs, old_indent, new_indent);
                }
                cpara.replace_style_char_shape_preserving_overrides(old_csid, new_csid);
            }
            self.core.reflow_cell_paragraph(
                sec_idx,
                para_idx,
                control_idx,
                cell_idx,
                cell_para_idx,
            );
            self.core
                .mark_cell_control_dirty(sec_idx, para_idx, control_idx);
            if let Some(section) = self.core.document.sections.get_mut(sec_idx) {
                section.raw_stream = None;
            }
        }

        // 스타일 캐시 무효화 + 전체 리빌드
        let num_sections = self.core.document.sections.len();
        for sec_idx in 0..num_sections {
            self.core.rebuild_section(sec_idx);
        }
        true
    }

    /// 새 스타일을 생성한다.
    ///
    /// json: {"name":"...", "englishName":"...", "type":0, "nextStyleId":0, "index":3}
    /// `index`를 주면 그 자리에 끼워 넣고, 그 자리부터 뒤 스타일을 가리키던 모든 참조(문단·덧말·
    /// 바탕쪽·메모·다른 스타일의 다음 스타일)를 한 칸씩 민다. 한컴은 고른 스타일 바로 뒤에 새 스타일을 둔다.
    /// `nextStyleId`는 끼워 넣은 뒤의 번호다. 없으면 목록 끝에 붙인다.
    /// 반환값: 새 스타일 ID (0-based). `index`가 목록 길이보다 크거나, 문단이 스타일 번호를 1바이트로
    /// 저장하므로 256개를 채운 목록 가운데에 끼우면 -1이다.
    #[wasm_bindgen(js_name = createStyle)]
    pub fn create_style(&mut self, json: &str) -> i32 {
        use crate::document_core::helpers::{json_i32, json_str, json_u16, json_u8};
        use crate::model::style::Style;

        let count = self.core.document.doc_info.styles.len();
        let index = match json_i32(json, "index") {
            None => count,
            Some(index) => match usize::try_from(index) {
                Ok(index) if index <= count => index,
                _ => return -1,
            },
        };
        // 문단은 스타일 번호를 1바이트로 저장한다. 256개를 채운 목록 가운데에 끼우면 마지막 스타일이
        // 가리킬 수 없는 256번으로 밀리므로 끼우지 않는다. 끝에 붙이기는 예전처럼 막지 않는다.
        if index < count && count > usize::from(u8::MAX) {
            return -1;
        }
        let name = json_str(json, "name").unwrap_or_default();
        let english_name = json_str(json, "englishName").unwrap_or_default();
        let style_type = json_u8(json, "type").unwrap_or(0);
        let next_style_id = json_u8(json, "nextStyleId").unwrap_or(0);

        // 한컴 스타일 추가 흐름은 현재 문단의 모양을 기본값으로 삼는다.
        // 호출자가 base ID를 넘기지 않으면 기존 호환성을 위해 바탕글을 사용한다.
        let base_style = self.core.document.doc_info.styles.first();
        let (fallback_char_shape_id, fallback_para_shape_id) = match base_style {
            Some(s) => (s.char_shape_id, s.para_shape_id),
            None => (0, 0),
        };
        let char_shape_id = json_u16(json, "baseCharShapeId")
            .filter(|id| (*id as usize) < self.core.document.doc_info.char_shapes.len())
            .unwrap_or(fallback_char_shape_id);
        let para_shape_id = json_u16(json, "baseParaShapeId")
            .filter(|id| (*id as usize) < self.core.document.doc_info.para_shapes.len())
            .unwrap_or(fallback_para_shape_id);

        let new_style = Style {
            raw_data: None,
            local_name: name,
            english_name,
            style_type,
            next_style_id,
            lang_id: 1042, // 한국어 default (HWP5 spec 표 47)
            para_shape_id,
            char_shape_id,
            lock_form: false,
        };
        if index < count {
            self.remap_style_ids(|id| if id >= index as u16 { id + 1 } else { id });
        }
        self.core.document.doc_info.styles.insert(index, new_style);
        self.core.document.doc_info.raw_stream_dirty = true;
        // 스타일 캐시 갱신
        self.core.rebuild_resolved_styles();
        index as i32
    }

    /// 스타일을 삭제한다.
    ///
    /// 바탕글(ID 0)은 삭제할 수 없다.
    /// 삭제된 스타일을 사용 중인 문단은 바탕글(ID 0)로 변경된다.
    #[wasm_bindgen(js_name = deleteStyle)]
    pub fn delete_style(&mut self, style_id: u32) -> bool {
        if style_id == 0 {
            return false; // 바탕글은 삭제 불가
        }
        let styles = &self.core.document.doc_info.styles;
        if style_id as usize >= styles.len() {
            return false;
        }
        let sid = style_id as u16;
        self.remap_style_ids(|id| {
            if id == sid {
                0
            } else if id > sid {
                id - 1
            } else {
                id
            }
        });
        // 스타일 삭제 (인덱스 기반이므로 뒤의 ID가 변경됨에 주의)
        self.core.document.doc_info.styles.remove(style_id as usize);
        // 스타일 캐시 갱신
        self.core.rebuild_resolved_styles();
        true
    }

    /// 스타일 번호를 가리키는 모든 참조를 `remap`으로 바꾼다. 스타일 목록 자체는 바꾸지 않는다.
    ///
    /// 문단(본문·표·글상자·머리말·주석·메모·바탕쪽·복사해 둔 문단), 덧말, 다른 스타일의 다음 스타일,
    /// 그리고 원본 레코드로 다시 쓰는 바탕쪽·구역 끝 목록(확장 바탕쪽·메모)의 문단 머리를 함께 고친다.
    fn remap_style_ids(&mut self, remap: impl Fn(u16) -> u16) {
        use crate::model::identity::walk::{walk, Node};

        let remap_records = |records: &mut [crate::model::document::RawRecord]| {
            // 저장된 바탕쪽은 원본 레코드를 다시 쓴다. 문단 머리의 스타일 번호(PARA_HEADER 10번째
            // 바이트)도 옮겨야 저장본이 모델과 같다.
            for record in records {
                if record.tag_id == crate::parser::tags::HWPTAG_PARA_HEADER {
                    if let Some(id) = record.data.get_mut(10) {
                        *id = remap(u16::from(*id)) as u8;
                    }
                }
            }
        };
        let remap_paragraphs = |paragraphs: &mut [Paragraph]| {
            walk(paragraphs, |node| {
                match node {
                    Node::Paragraph(para) => para.style_id = remap(u16::from(para.style_id)) as u8,
                    Node::Control(Control::Ruby(ruby)) => {
                        ruby.style_id_ref = remap(ruby.style_id_ref);
                    }
                    Node::Control(Control::SectionDef(section_def)) => {
                        remap_records(&mut section_def.extra_child_records);
                    }
                    _ => {}
                }
                Ok(())
            })
            .expect("style reference traversal is infallible");
        };
        // 구역 끝 목록은 원본 레코드와 모델 투영이 같을 때만 저장한다. 둘을 함께 고쳤으면 다시 봉인한다.
        let tail_sealed =
            crate::model::section_tail::validate_preservation(&self.core.document).is_ok();
        // 표·글상자·머리말·주석도 같은 스타일 풀을 참조한다. 모양과 원문은 바꾸지 않는다.
        for section in &mut self.core.document.sections {
            remap_paragraphs(&mut section.paragraphs);
            remap_records(&mut section.section_def.extra_child_records);
            for master in &mut section.section_def.master_pages {
                remap_paragraphs(&mut master.paragraphs);
            }
            if let Some(tail) = &mut section.trailing_lists {
                remap_records(&mut tail.records);
            }
            // 본문 원본 스트림을 다시 쓰지 않게 해 문단 스타일 번호 변경이 HWP 저장에 남게 한다.
            section.raw_stream = None;
        }
        if tail_sealed {
            self.core.document.seal_section_tail_provenance();
        }
        // 복사해 둔 문단도 같은 스타일 표를 가리킨다. 붙이면 옮기지 않은 번호의 다른 스타일이 된다.
        if let Some(clipboard) = &mut self.core.clipboard {
            remap_paragraphs(&mut clipboard.paragraphs);
        }
        for transpose in [
            &mut self.core.table_transpose_clipboard,
            &mut self.core.aside_table_transpose_clipboard,
        ]
        .into_iter()
        .flatten()
        {
            for paragraphs in transpose.data.cells.iter_mut().flatten() {
                remap_paragraphs(paragraphs);
            }
        }
        for s in &mut self.core.document.doc_info.styles {
            let next = remap(u16::from(s.next_style_id)) as u8;
            if next != s.next_style_id {
                s.next_style_id = next;
                // 원본 레코드 봉인이 없는 기본 문서에서도 이전 연결을 다시 쓰지 않는다.
                s.raw_data = None;
            }
        }
        // 스타일 목록과 문단 스타일 번호가 함께 바뀌므로 DocInfo 원본 스트림도 다시 쓴다.
        self.core.document.doc_info.raw_stream_dirty = true;
    }

    /// 문서에 정의된 문단 번호(Numbering) 목록을 조회한다.
    ///
    /// 반환값: JSON 배열 [{ id, levelFormats: [...] }, ...]
    /// id는 1-based (ParaShape.numbering_id와 동일)
    #[wasm_bindgen(js_name = getNumberingList)]
    pub fn get_numbering_list(&self) -> String {
        let numberings = &self.core.document.doc_info.numberings;
        let mut items = Vec::new();
        for (i, n) in numberings.iter().enumerate() {
            let formats: Vec<String> = n
                .level_formats
                .iter()
                .map(|f| format!("\"{}\"", json_escape(f)))
                .collect();
            items.push(format!(
                "{{\"id\":{},\"levelFormats\":[{}],\"startNumber\":{}}}",
                i + 1,
                formats.join(","),
                n.start_number
            ));
        }
        format!("[{}]", items.join(","))
    }

    /// 문서에 정의된 글머리표(Bullet) 목록을 조회한다.
    ///
    /// 반환값: JSON 배열 [{ id, char }, ...]
    /// id는 1-based (ParaShape.numbering_id와 동일)
    #[wasm_bindgen(js_name = getBulletList)]
    pub fn get_bullet_list(&self) -> String {
        let bullets = &self.core.document.doc_info.bullets;
        let mut items = Vec::new();
        for (i, b) in bullets.iter().enumerate() {
            let mapped = crate::renderer::layout::map_pua_bullet_char(b.bullet_char);
            let raw_code = b.bullet_char as u32;
            items.push(format!(
                "{{\"id\":{},\"char\":\"{}\",\"rawCode\":{}}}",
                i + 1,
                json_escape(&mapped.to_string()),
                raw_code
            ));
        }
        format!("[{}]", items.join(","))
    }

    /// 문서에 기본 문단 번호 정의가 없으면 생성한다.
    ///
    /// 반환값: Numbering ID (1-based)
    #[wasm_bindgen(js_name = ensureDefaultNumbering)]
    pub fn ensure_default_numbering(&mut self) -> u16 {
        let numberings = &self.core.document.doc_info.numberings;
        if !numberings.is_empty() {
            return 1; // 이미 있으면 첫 번째 반환
        }
        // 기본 7수준 번호 형식 생성 (한컴 기본 패턴)
        use crate::model::style::{Numbering, NumberingHead};
        let mut n = Numbering::default();
        // 1. 가) (1) (가) ① ㄱ) a) — 8~10수준은 비워 둔다.
        let texts = ["^1.", "^2)", "^3)", "^4)", "^5)", "^6)", "^7)"];
        for (format, text) in n.level_formats.iter_mut().zip(texts) {
            *format = text.to_string();
        }
        n.start_number = 1;
        n.level_start_numbers = [1; crate::model::style::NUMBERING_LEVELS];
        // 수준별 번호 형식 코드 설정
        // [#7418] 한/글 기본 머리 모양은 자동 내어쓰기(속성 bit3)다 — 둘째 줄부터 본문 시작에 맞춘다.
        n.heads[0] = NumberingHead {
            number_format: 0,
            attr: 1 << 3,
            ..Default::default()
        }; // 1,2,3
        n.heads[1] = NumberingHead {
            number_format: 8,
            attr: 1 << 3,
            ..Default::default()
        }; // 가,나,다
        n.heads[2] = NumberingHead {
            number_format: 0,
            attr: 1 << 3,
            ..Default::default()
        }; // 1,2,3
        n.heads[3] = NumberingHead {
            number_format: 8,
            attr: 1 << 3,
            ..Default::default()
        }; // 가,나,다
        n.heads[4] = NumberingHead {
            number_format: 1,
            attr: 1 << 3,
            ..Default::default()
        }; // ①②③
        n.heads[5] = NumberingHead {
            number_format: 10,
            attr: 1 << 3,
            ..Default::default()
        }; // ㄱ,ㄴ,ㄷ
        n.heads[6] = NumberingHead {
            number_format: 5,
            attr: 1 << 3,
            ..Default::default()
        }; // a,b,c

        // 합성 기본 목록은 문서의 0번 모양을 참조하지 않고 본문을 따른다.
        for head in &mut n.heads {
            head.char_shape_id = u32::MAX;
        }
        self.core.document.doc_info.numberings.push(n);
        // 새 번호 정의는 DocInfo 원본 스트림에 없어 HWP 저장이 모델에서 다시 쓰게 한다.
        self.core.document.doc_info.raw_stream_dirty = true;
        1
    }

    /// JSON으로 지정된 번호 형식으로 Numbering 정의를 생성한다.
    ///
    /// json: {"levelFormats":["^1.","^2)",...],"numberFormats":[0,8,...],"startNumber":1}
    /// 반환값: Numbering ID (1-based)
    #[wasm_bindgen(js_name = createNumbering)]
    pub fn create_numbering(&mut self, json: &str) -> u16 {
        use crate::document_core::helpers::json_u16;
        use crate::model::style::{Numbering, NumberingHead};

        let mut n = Numbering::default();

        // levelFormats 배열 파싱
        if let Some(arr_start) = json.find("\"levelFormats\"") {
            let rest = &json[arr_start..];
            if let Some(bracket_start) = rest.find('[') {
                if let Some(bracket_end) = rest[bracket_start..].find(']') {
                    let arr_str = &rest[bracket_start + 1..bracket_start + bracket_end];
                    let mut level = 0;
                    for part in arr_str.split(',') {
                        if level >= crate::model::style::NUMBERING_LEVELS {
                            break;
                        }
                        let trimmed = part.trim().trim_matches('"');
                        if !trimmed.is_empty() {
                            n.level_formats[level] = trimmed.to_string();
                            level += 1;
                        }
                    }
                }
            }
        }

        // numberFormats 배열 파싱
        if let Some(arr_start) = json.find("\"numberFormats\"") {
            let rest = &json[arr_start..];
            if let Some(bracket_start) = rest.find('[') {
                if let Some(bracket_end) = rest[bracket_start..].find(']') {
                    let arr_str = &rest[bracket_start + 1..bracket_start + bracket_end];
                    let mut level = 0;
                    for part in arr_str.split(',') {
                        if level >= crate::model::style::NUMBERING_LEVELS {
                            break;
                        }
                        if let Ok(code) = part.trim().parse::<u8>() {
                            n.heads[level] = NumberingHead {
                                number_format: code,
                                attr: 1 << 3, // 자동 내어쓰기 (한/글 기본 머리 모양)
                                ..Default::default()
                            };
                            level += 1;
                        }
                    }
                }
            }
        }

        n.start_number = json_u16(json, "startNumber").unwrap_or(1);
        n.level_start_numbers = [n.start_number as u32; crate::model::style::NUMBERING_LEVELS];
        for head in &mut n.heads {
            head.char_shape_id = u32::MAX;
        }
        self.core.document.doc_info.numberings.push(n);
        // 새 번호 정의는 DocInfo 원본 스트림에 없어 HWP 저장이 모델에서 다시 쓰게 한다.
        self.core.document.doc_info.raw_stream_dirty = true;
        self.core.document.doc_info.numberings.len() as u16
    }

    /// 문단 번호 정의의 한 수준에 번호 글자 모양을 단다(한/글 '문단 번호 사용자 정의 모양'의 글자 모양 지정).
    ///
    /// numberingId는 1부터, level은 0부터다. json은 applyCharFormat의 글자 속성과 바탕 글자 모양
    /// `baseCharShapeId`이고, `fontSize` 0은 '본문 글자 크기 따름'이다. null이면 글자 모양을 뗀다.
    /// 반환값: 단 글자 모양 ID(뗐으면 4294967295)
    #[wasm_bindgen(js_name = setNumberingCharShape)]
    pub fn set_numbering_char_shape(
        &mut self,
        numbering_id: u16,
        level: u32,
        json: Option<String>,
    ) -> Result<u32, JsValue> {
        self.core
            .set_numbering_char_shape_native(numbering_id, level as usize, json.as_deref())
            .map_err(|e| e.into())
    }

    /// 문단 번호 정의의 10수준 값을 통째로 바꾼다(한/글 '문단 번호/개요 번호 사용자 정의 모양').
    ///
    /// numberingId는 1부터이고 0이면 새로 만든다. 고친 정의는 번호가 그대로라 그 번호를 가리키는
    /// 문단 모양·구역 개요 번호가 함께 바뀐다(한/글 개요 번호 모양처럼). json은
    /// `{"levels":[{"format":"^1.","numberFormat":0,"start":1,"align":0,"useInstWidth":true,
    /// "autoIndent":true,"widthAdjust":0,"textOffset":50,"charShape":null}, …]}`(수준 10개 또는 7개).
    /// 반환값: Numbering ID (1-based)
    #[wasm_bindgen(js_name = setNumbering)]
    pub fn set_numbering(&mut self, numbering_id: u16, json: &str) -> Result<u16, JsValue> {
        self.core
            .set_numbering_native(numbering_id, json)
            .map_err(|e| e.into())
    }

    /// 글머리표 정의를 새로 만든다(한/글 '글머리표/그림 글머리표 사용자 정의 모양').
    ///
    /// json: {"char":"❏","align":1,"useInstWidth":false,"autoIndent":false,"widthAdjust":1000,
    /// "textOffset":70,"charShape":{"fontSize":0,"bold":true,"baseCharShapeId":0}}. 빠진 값은 한/글
    /// 기본 머리 모양(왼쪽·자동 내어쓰기·본문과의 간격 50%)이고, charShape가 없으면 본문 글자 모양을
    /// 따른다. imageData(와 extension, 예: "png")를 주면 그 그림을 넣어 그림 글머리표로 만든다.
    /// 반환값: Bullet ID (1-based)
    #[wasm_bindgen(js_name = createBullet)]
    pub fn create_bullet(
        &mut self,
        json: &str,
        image_data: Option<Vec<u8>>,
        extension: Option<String>,
    ) -> Result<u16, JsValue> {
        let image = match (&image_data, &extension) {
            (Some(bytes), Some(extension)) => Some((bytes.as_slice(), extension.as_str())),
            (None, None) => None,
            _ => return Err(JsValue::from_str("그림과 확장자를 함께 주어야 함")),
        };
        self.core
            .create_bullet_native(json, image)
            .map_err(|e| e.into())
    }

    /// 특정 문자의 글머리표 정의가 없으면 생성한다.
    ///
    /// 반환값: Bullet ID (1-based)
    #[wasm_bindgen(js_name = ensureDefaultBullet)]
    pub fn ensure_default_bullet(&mut self, bullet_char_str: &str) -> u16 {
        let bullet_ch = bullet_char_str.chars().next().unwrap_or('●');
        // 이미 해당 문자의 Bullet이 있는지 검색
        let bullets = &self.core.document.doc_info.bullets;
        for (i, b) in bullets.iter().enumerate() {
            let mapped = crate::renderer::layout::map_pua_bullet_char(b.bullet_char);
            if mapped == bullet_ch {
                return (i + 1) as u16;
            }
        }
        // 없으면 새로 생성
        use crate::model::style::Bullet;
        let b = Bullet {
            bullet_char: bullet_ch,
            attr: 1 << 3, // 자동 내어쓰기 (한/글 기본 머리 모양)
            text_distance: 50,
            char_shape_id: u32::MAX,
            ..Default::default()
        };
        self.core.document.doc_info.bullets.push(b);
        self.core.document.doc_info.bullets.len() as u16
    }

    /// 특정 문단의 스타일을 조회한다.
    ///
    /// 반환값: JSON { id, name }
    #[wasm_bindgen(js_name = getStyleAt)]
    pub fn get_style_at(&self, sec_idx: u32, para_idx: u32) -> String {
        let sec = sec_idx as usize;
        let para = para_idx as usize;
        let style_id = self
            .core
            .document
            .sections
            .get(sec)
            .and_then(|s| s.paragraphs.get(para))
            .map(|p| p.style_id as usize)
            .unwrap_or(0);
        let name = self
            .core
            .document
            .doc_info
            .styles
            .get(style_id)
            .map(|s| s.local_name.as_str())
            .unwrap_or("");
        format!("{{\"id\":{},\"name\":\"{}\"}}", style_id, json_escape(name))
    }

    /// 셀 내부 문단의 스타일을 조회한다.
    #[wasm_bindgen(js_name = getCellStyleAt)]
    pub fn get_cell_style_at(
        &self,
        sec_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
    ) -> String {
        let style_id = self
            .core
            .get_cell_paragraph_ref(
                sec_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
                cell_para_idx as usize,
            )
            .map(|p| p.style_id as usize)
            .unwrap_or(0);
        let name = self
            .core
            .document
            .doc_info
            .styles
            .get(style_id)
            .map(|s| s.local_name.as_str())
            .unwrap_or("");
        format!("{{\"id\":{},\"name\":\"{}\"}}", style_id, json_escape(name))
    }

    /// 스타일을 적용한다 (본문 문단).
    #[wasm_bindgen(js_name = applyStyle)]
    pub fn apply_style(
        &mut self,
        sec_idx: u32,
        para_idx: u32,
        style_id: u32,
    ) -> Result<String, JsValue> {
        self.core
            .apply_style_native(sec_idx as usize, para_idx as usize, style_id as usize)
            .map_err(|e| e.into())
    }

    /// 스타일을 적용한다 (셀 내 문단).
    #[wasm_bindgen(js_name = applyCellStyle)]
    pub fn apply_cell_style(
        &mut self,
        sec_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        style_id: u32,
    ) -> Result<String, JsValue> {
        self.core
            .apply_cell_style_native(
                sec_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
                cell_para_idx as usize,
                style_id as usize,
            )
            .map_err(|e| e.into())
    }

    /// 셀 경로가 가리키는 문단의 스타일을 조회한다 (표 안의 표 칸).
    ///
    /// path_json: `[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]`
    /// 반환: JSON `{"id":N,"name":"..."}` — `getCellStyleAt` 과 같은 모양.
    #[wasm_bindgen(js_name = getCellStyleAtByPath)]
    pub fn get_cell_style_at_by_path(
        &self,
        sec_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .get_cell_style_at_by_path_native(sec_idx as usize, parent_para_idx as usize, &path)
            .map_err(|e| e.into())
    }

    /// 스타일을 적용한다 (셀 경로의 문단, 표 안의 표 칸).
    ///
    /// 한 단계 경로는 `applyCellStyle` 과 같다.
    #[wasm_bindgen(js_name = applyCellStyleByPath)]
    pub fn apply_cell_style_by_path(
        &mut self,
        sec_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        style_id: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .apply_cell_style_by_path_native(
                sec_idx as usize,
                parent_para_idx as usize,
                &path,
                style_id as usize,
            )
            .map_err(|e| e.into())
    }

    /// 표 셀에서 계산식을 실행한다.
    ///
    /// formula: "=SUM(A1:A5)", "=A1+B2*3" 등
    /// write_result: true이면 결과를 셀에 기록
    #[wasm_bindgen(js_name = evaluateTableFormula)]
    pub fn evaluate_table_formula(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        target_row: u32,
        target_col: u32,
        formula: &str,
        write_result: bool,
    ) -> Result<String, JsValue> {
        self.core
            .evaluate_table_formula(
                section_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                target_row as usize,
                target_col as usize,
                formula,
                write_result,
            )
            .map_err(|e| e.into())
    }

    /// `evaluateTableFormula` 의 경로판. 표 안의 표에서 쓴다.
    ///
    /// `path_json` 형식과 중첩 예시는 `getTableDimensionsByPath` 설명을 본다. 결과 셀은
    /// target_row·target_col 로 정한다.
    #[wasm_bindgen(js_name = evaluateTableFormulaByPath)]
    pub fn evaluate_table_formula_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        target_row: u32,
        target_col: u32,
        formula: &str,
        write_result: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_table_path(path_json).map_err(JsValue::from)?;
        self.core
            .evaluate_table_formula_by_path_native(
                section_idx as usize,
                parent_para_idx as usize,
                &path,
                target_row as usize,
                target_col as usize,
                formula,
                write_result,
            )
            .map_err(|e| e.into())
    }

    /// `evaluateTableFormula` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, targetRow, targetCol,
    /// formula: string, writeResult? }`. `writeResult`를 생략하면 읽기 전용이다.
    /// 필수 주소는 0 이상의 u32 정수이며, 누락되거나 잘못된 옵션은 계산 전에 거절한다.
    #[wasm_bindgen(js_name = evaluateTableFormulaEx)]
    pub fn evaluate_table_formula_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        self.evaluate_table_formula_options(options_json)
            .map_err(|e| e.into())
    }

    /// 셀에 계산식 필드를 넣거나 그 셀 계산식을 바꾼다(한/글 표 > 계산식·쉬운 계산식·블록 계산식).
    ///
    /// result_format: `%g`(기본)·`%.Nf`(소수 N자리), 세 자리 쉼표면 끝에 `,`.
    /// 결과: `{"ok":true,"result":number|null,"text":"…","formula":"…","cells":[{row,col}…]}`.
    #[wasm_bindgen(js_name = setTableCellFormula)]
    pub fn set_table_cell_formula(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        formula: &str,
        result_format: &str,
    ) -> Result<String, JsValue> {
        self.core
            .set_table_cell_formula(
                section_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
                formula,
                result_format,
            )
            .map_err(|e| e.into())
    }

    /// 셀의 계산식 필드를 지우고 결과 글은 일반 글로 남긴다(한/글 계산식 지우기).
    #[wasm_bindgen(js_name = removeTableCellFormulas)]
    pub fn remove_table_cell_formulas(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
    ) -> Result<String, JsValue> {
        self.core
            .remove_table_cell_formulas(
                section_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                cell_idx as usize,
            )
            .map_err(|e| e.into())
    }

    /// 표의 계산식 필드를 다시 계산한다. `edited_cell`은 고친 셀이고 음수면 모두 다시 계산한다
    /// (손으로 고친 결과는 그 식이 고친 셀을 쓸 때만 다시 계산한다). `paginate`가 거짓이면 셀 쪽
    /// 나눔을 미룬다. 결과: `{"ok":true,"changed":[셀 번호…],"cellFlowChanged":bool}`.
    #[wasm_bindgen(js_name = recalculateTableFormulas)]
    pub fn recalculate_table_formulas(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        edited_cell: i32,
        paginate: bool,
    ) -> Result<String, JsValue> {
        self.core
            .recalculate_table_formulas(
                section_idx as usize,
                parent_para_idx as usize,
                control_idx as usize,
                usize::try_from(edited_cell).ok(),
                paginate,
            )
            .map_err(|e| e.into())
    }

    /// 글꼴 이름으로 font_id를 조회하거나 새로 생성한다.
    ///
    /// 한글(0번) 카테고리에서 이름 검색 → 없으면 7개 전체 카테고리에 신규 등록.
    /// 반환값: font_id (u16), 실패 시 -1
    #[wasm_bindgen(js_name = findOrCreateFontId)]
    pub fn find_or_create_font_id(&mut self, name: &str) -> i32 {
        self.find_or_create_font_id_native(name)
    }

    /// 특정 언어 카테고리에서 글꼴 이름으로 ID를 찾거나 등록한다.
    #[wasm_bindgen(js_name = findOrCreateFontIdForLang)]
    pub fn wasm_find_or_create_font_id_for_lang(&mut self, lang: u32, name: &str) -> i32 {
        self.core
            .find_or_create_font_id_for_lang(lang as usize, name)
    }

    /// 글자 서식을 적용한다 (본문 문단).
    #[wasm_bindgen(js_name = applyCharFormat)]
    pub fn apply_char_format(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_char_format_native(sec_idx, para_idx, start_offset, end_offset, props_json)
            .map_err(|e| e.into())
    }

    /// 문자 offset 범위의 모양 구간 목록을 조회한다.
    #[wasm_bindgen(js_name = getCharShapeRuns)]
    pub fn get_char_shape_runs(
        &self,
        sec: usize,
        para: usize,
        start: usize,
        end: usize,
    ) -> Result<String, JsValue> {
        self.get_char_shape_runs_native(sec, para, start, end)
            .map_err(Into::into)
    }

    /// 구간 목록 전체를 검사한 뒤 본문 모양을 복원한다.
    #[wasm_bindgen(js_name = setCharShapeRuns)]
    pub fn set_char_shape_runs(
        &mut self,
        sec: usize,
        para: usize,
        start: usize,
        end: usize,
        runs_json: &str,
    ) -> Result<String, JsValue> {
        self.set_char_shape_runs_native(sec, para, start, end, runs_json)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = getCharShapeRunsInCellByPath)]
    pub fn get_char_shape_runs_in_cell_by_path(
        &mut self,
        sec: usize,
        para: usize,
        path_json: &str,
        start: usize,
        end: usize,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_char_shape_runs_in_cell_by_path_native(sec, para, &path, start, end)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = setCharShapeRunsInCellByPath)]
    pub fn set_char_shape_runs_in_cell_by_path(
        &mut self,
        sec: usize,
        para: usize,
        path_json: &str,
        start: usize,
        end: usize,
        runs_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.set_char_shape_runs_in_cell_by_path_native(sec, para, &path, start, end, runs_json)
            .map_err(Into::into)
    }

    /// 글자 서식 ID를 직접 복원한다 (본문 문단).
    #[wasm_bindgen(js_name = setCharShapeId)]
    pub fn set_char_shape_id(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        char_shape_id: u32,
    ) -> Result<String, JsValue> {
        self.set_char_shape_id_native(sec_idx, para_idx, start_offset, end_offset, char_shape_id)
            .map_err(|e| e.into())
    }

    /// 글자 서식을 적용한다 (셀 내 문단).
    #[wasm_bindgen(js_name = applyCharFormatInCell)]
    pub fn apply_char_format_in_cell(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_char_format_in_cell_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            start_offset,
            end_offset,
            props_json,
        )
        .map_err(|e| e.into())
    }

    /// `applyCharFormatInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ secIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// startOffset, endOffset, props: object }`. `props` 는 글자 서식 JSON 객체(positional
    /// 의 props_json 과 동일). positional 과 동일 동작.
    #[wasm_bindgen(js_name = applyCharFormatInCellEx)]
    pub fn apply_char_format_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        let props = options
            .0
            .get("props")
            .filter(|value| value.is_object())
            .ok_or_else(|| CellEditOptions::invalid("props"))?;
        self.apply_char_format_in_cell_native(
            options.index("secIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.index("startOffset")?,
            options.index("endOffset")?,
            &props.to_string(),
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = applyCharFormatInCellByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn apply_char_format_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_offset: u32,
        end_offset: u32,
        props_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.apply_char_format_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_offset as usize,
            end_offset as usize,
            props_json,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = getCellCharPropertiesAtByPath)]
    pub fn get_cell_char_properties_at_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_cell_char_properties_at_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = setCharShapeIdInCellByPath)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_char_shape_id_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_offset: u32,
        end_offset: u32,
        char_shape_id: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.set_char_shape_id_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_offset as usize,
            end_offset as usize,
            char_shape_id,
        )
        .map_err(|e| e.into())
    }

    /// 글자 서식 ID를 직접 복원한다 (셀 내 문단).
    #[wasm_bindgen(js_name = setCharShapeIdInCell)]
    pub fn set_char_shape_id_in_cell(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        start_offset: usize,
        end_offset: usize,
        char_shape_id: u32,
    ) -> Result<String, JsValue> {
        self.set_char_shape_id_in_cell_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            start_offset,
            end_offset,
            char_shape_id,
        )
        .map_err(|e| e.into())
    }

    /// `setCharShapeIdInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ secIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// startOffset, endOffset, charShapeId }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = setCharShapeIdInCellEx)]
    pub fn set_char_shape_id_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.set_char_shape_id_in_cell_native(
            options.index("secIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.index("startOffset")?,
            options.index("endOffset")?,
            options
                .unsigned("charShapeId")
                .ok_or_else(|| CellEditOptions::invalid("charShapeId"))?,
        )
        .map_err(|e| e.into())
    }

    /// 감추기 설정
    #[wasm_bindgen(js_name = setPageHide)]
    pub fn set_page_hide(
        &mut self,
        sec: u32,
        para: u32,
        hide_header: bool,
        hide_footer: bool,
        hide_master: bool,
        hide_border: bool,
        hide_fill: bool,
        hide_page_num: bool,
    ) -> Result<String, JsValue> {
        self.set_page_hide_native(
            sec as usize,
            para as usize,
            hide_header,
            hide_footer,
            hide_master,
            hide_border,
            hide_fill,
            hide_page_num,
        )
        .map_err(|e| e.into())
    }

    /// `setPageHide` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sec, para, hideHeader?, hideFooter?, hideMaster?, hideBorder?,
    /// hideFill?, hidePageNum? }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = setPageHideEx)]
    pub fn set_page_hide_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        use crate::document_core::helpers::{json_bool, json_u32};
        self.set_page_hide_native(
            json_u32(options_json, "sec").unwrap_or(0) as usize,
            json_u32(options_json, "para").unwrap_or(0) as usize,
            json_bool(options_json, "hideHeader").unwrap_or(false),
            json_bool(options_json, "hideFooter").unwrap_or(false),
            json_bool(options_json, "hideMaster").unwrap_or(false),
            json_bool(options_json, "hideBorder").unwrap_or(false),
            json_bool(options_json, "hideFill").unwrap_or(false),
            json_bool(options_json, "hidePageNum").unwrap_or(false),
        )
        .map_err(|e| e.into())
    }

    /// 쪽(문서 전체 쪽 번호)에 적용되는 감추기 조판 부호 목록.
    /// `{ok, section, hides:[{para, cellPath, controlIdx, hideHeader, …}]}` — 마지막 것이 그 쪽을 정한다.
    #[wasm_bindgen(js_name = getPageHidesOnPage)]
    pub fn get_page_hides_on_page(&self, page: u32) -> Result<String, JsValue> {
        self.get_page_hides_on_page_native(page)
            .map_err(|e| e.into())
    }

    /// 한/글 쪽 > 감추기: 쪽의 감추기 조판 부호 하나를 고치거나, 없으면 캐럿 자리(본문 문단
    /// `para` 또는 그 문단 표의 `cell_path_json` 셀 문단, `char_offset`)에 넣는다. 모두 끄면 지운다.
    #[wasm_bindgen(js_name = setPageHideOnPage)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_page_hide_on_page(
        &mut self,
        page: u32,
        para: u32,
        cell_path_json: &str,
        char_offset: u32,
        hide_header: bool,
        hide_footer: bool,
        hide_master: bool,
        hide_border: bool,
        hide_fill: bool,
        hide_page_num: bool,
    ) -> Result<String, JsValue> {
        let path = if cell_path_json.trim().is_empty() {
            Vec::new()
        } else {
            DocumentCore::parse_cell_path(cell_path_json).map_err(JsValue::from)?
        };
        self.set_page_hide_on_page_native(
            page,
            para as usize,
            &path,
            char_offset as usize,
            crate::model::control::PageHide {
                hide_header,
                hide_footer,
                hide_master_page: hide_master,
                hide_border,
                hide_fill,
                hide_page_num,
            },
        )
        .map_err(|e| e.into())
    }

    /// 감추기 조회
    #[wasm_bindgen(js_name = getPageHide)]
    pub fn get_page_hide(&self, sec: u32, para: u32) -> Result<String, JsValue> {
        self.get_page_hide_native(sec as usize, para as usize)
            .map_err(|e| e.into())
    }

    /// 구역의 쪽 번호 매기기를 정한다 (쪽 > 쪽 번호 매기기, #7635).
    ///
    /// position: 0 없음, 1~3 위 왼쪽·가운데·오른쪽, 4~6 아래, 7·8 바깥쪽 위·아래, 9·10 안쪽 위·아래.
    /// format: 번호 모양(0 = 1,2,3). dash: 줄표(`- 1 -`).
    /// 결과: `{ok, controlIdx, removed}` — 첫 문단에 넣은 컨트롤 차례와 지운 (문단, 컨트롤 차례)를 지운 차례대로.
    #[wasm_bindgen(js_name = setPageNumberPosition)]
    pub fn set_page_number_position(
        &mut self,
        section_idx: u32,
        position: u32,
        format: u32,
        dash: bool,
    ) -> Result<String, JsValue> {
        self.set_page_number_position_native(
            section_idx as usize,
            u8::try_from(position).unwrap_or(u8::MAX),
            u8::try_from(format).unwrap_or(u8::MAX),
            dash,
        )
        .map_err(|e| e.into())
    }

    /// 구역의 쪽 번호 매기기를 읽는다: `{ok, exists, position?, format?, dash?}` (#7635).
    #[wasm_bindgen(js_name = getPageNumberPosition)]
    pub fn get_page_number_position(&self, section_idx: u32) -> Result<String, JsValue> {
        self.get_page_number_position_native(section_idx as usize)
            .map_err(|e| e.into())
    }

    /// 문단 서식을 적용한다 (본문 문단).
    /// 문단 번호 시작 방식 설정
    #[wasm_bindgen(js_name = setNumberingRestart)]
    pub fn set_numbering_restart(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        mode: u8,
        start_num: u32,
    ) -> Result<String, JsValue> {
        self.set_numbering_restart_native(section_idx as usize, para_idx as usize, mode, start_num)
            .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = applyParaFormat)]
    pub fn apply_para_format(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_para_format_native(sec_idx, para_idx, props_json)
            .map_err(|e| e.into())
    }

    /// 문단의 paraShapeId를 직접 설정한다.
    #[wasm_bindgen(js_name = setParaShapeId)]
    pub fn set_para_shape_id(
        &mut self,
        sec_idx: usize,
        para_idx: usize,
        para_shape_id: u16,
    ) -> Result<String, JsValue> {
        self.set_para_shape_id_native(sec_idx, para_idx, para_shape_id)
            .map_err(|e| e.into())
    }

    /// 문단 서식을 적용한다 (셀 내 문단).
    #[wasm_bindgen(js_name = applyParaFormatInCell)]
    pub fn apply_para_format_in_cell(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        props_json: &str,
    ) -> Result<String, JsValue> {
        self.apply_para_format_in_cell_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            props_json,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = getCellParaPropertiesAtByPath)]
    pub fn get_cell_para_properties_at_by_path_api(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.get_cell_para_properties_at_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = applyParaFormatInCellByPath)]
    pub fn apply_para_format_in_cell_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        props_json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.apply_para_format_in_cell_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            props_json,
        )
        .map_err(|e| e.into())
    }

    #[wasm_bindgen(js_name = setCellParaShapeIdByPath)]
    pub fn set_cell_para_shape_id_by_path_api(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        para_shape_id: u16,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.set_cell_para_shape_id_by_path(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            para_shape_id,
        )
        .map_err(|e| e.into())
    }

    /// 셀 내 문단의 paraShapeId를 직접 설정한다.
    #[wasm_bindgen(js_name = setCellParaShapeId)]
    pub fn set_cell_para_shape_id(
        &mut self,
        sec_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        cell_para_idx: usize,
        para_shape_id: u16,
    ) -> Result<String, JsValue> {
        self.set_cell_para_shape_id_native(
            sec_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            cell_para_idx,
            para_shape_id,
        )
        .map_err(|e| e.into())
    }

    // =====================================================================
    // 클립보드 API (WASM 바인딩)
    // =====================================================================

    /// 내부 클립보드에 데이터가 있는지 확인한다.
    #[wasm_bindgen(js_name = hasInternalClipboard)]
    pub fn has_internal_clipboard(&self) -> bool {
        self.has_internal_clipboard_native()
    }

    /// 실제 내부 클립보드가 글자 모양만 가진 한 문단 조각인지 읽는다.
    #[wasm_bindgen(js_name = clipboardIsSingleText)]
    pub fn clipboard_is_single_text(&self) -> bool {
        self.clipboard_is_single_text_native()
    }

    /// 내부 클립보드의 플레인 텍스트를 반환한다.
    #[wasm_bindgen(js_name = getClipboardText)]
    pub fn get_clipboard_text(&self) -> String {
        self.get_clipboard_text_native()
    }

    /// Export HTML from the same selection fragment as getClipboardText.
    #[wasm_bindgen(js_name = getClipboardHtml)]
    pub fn get_clipboard_html(&self) -> String {
        self.get_clipboard_html_native()
    }

    /// 내부 클립보드를 초기화한다.
    #[wasm_bindgen(js_name = clearClipboard)]
    pub fn clear_clipboard(&mut self) {
        self.clear_clipboard_native()
    }

    /// 선택 영역을 내부 클립보드에 복사한다.
    ///
    /// 반환값: JSON `{"ok":true,"text":"<plain_text>"}`
    #[wasm_bindgen(js_name = copySelection)]
    pub fn copy_selection(
        &mut self,
        section_idx: u32,
        start_para_idx: u32,
        start_char_offset: u32,
        end_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.copy_selection_native(
            section_idx as usize,
            start_para_idx as usize,
            start_char_offset as usize,
            end_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 선택 영역을 논리적 오프셋(`insertTextLogical` 과 같은 축)으로 받아 내부 클립보드에 복사한다.
    ///
    /// 각주·글자처럼 취급 개체 바로 뒤에서 시작한 선택은 그 개체를 담지 않는다 (#7444).
    /// 반환값: JSON `{"ok":true,"text":"<plain_text>"}`
    #[wasm_bindgen(js_name = copySelectionLogical)]
    pub fn copy_selection_logical(
        &mut self,
        section_idx: u32,
        start_para_idx: u32,
        start_logical_offset: u32,
        end_para_idx: u32,
        end_logical_offset: u32,
    ) -> Result<String, JsValue> {
        self.copy_selection_logical_native(
            section_idx as usize,
            start_para_idx as usize,
            start_logical_offset as usize,
            end_para_idx as usize,
            end_logical_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 표 셀 내부 선택 영역을 내부 클립보드에 복사한다.
    #[wasm_bindgen(js_name = copySelectionInCell)]
    pub fn copy_selection_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.copy_selection_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// `copySelectionInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, startCellParaIdx,
    /// startCharOffset, endCellParaIdx, endCharOffset }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = copySelectionInCellEx)]
    pub fn copy_selection_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.copy_selection_in_cell_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("startCellParaIdx")?,
            options.index("startCharOffset")?,
            options.index("endCellParaIdx")?,
            options.index("endCharOffset")?,
        )
        .map_err(|e| e.into())
    }

    /// 전체 cellPath가 가리키는 중첩 셀의 선택 영역을 내부 클립보드에 복사한다(#4272).
    #[wasm_bindgen(js_name = copySelectionInCellByPath)]
    pub fn copy_selection_in_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.copy_selection_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// cellPath가 가리키는 셀의 논리 캐럿 범위(글자와 글자처럼 취급한 개체가 한 칸씩)를 내부
    /// 클립보드에 복사한다. 수식 같은 개체 바로 뒤에서 시작한 선택은 그 개체를 담지 않는다.
    #[wasm_bindgen(js_name = copySelectionInCellByPathLogical)]
    pub fn copy_selection_in_cell_by_path_logical(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_cell_para_idx: u32,
        start_logical: u32,
        end_cell_para_idx: u32,
        end_logical: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.copy_selection_in_cell_by_path_logical_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_cell_para_idx as usize,
            start_logical as usize,
            end_cell_para_idx as usize,
            end_logical as usize,
        )
        .map_err(|e| e.into())
    }

    /// 컨트롤 객체(표, 이미지, 도형)를 내부 클립보드에 복사한다.
    ///
    /// [Task #1161] `cell_path_json` 이 빈 문자열/`"[]"` 면 본문, 그 외에는 셀/글상자
    /// 경로(`[{"controlIndex","cellIndex","cellParaIndex"}, ...]`)의 컨트롤을 복사한다.
    #[wasm_bindgen(js_name = copyControl)]
    pub fn copy_control(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        cell_path_json: &str,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        let cell_path = parse_cell_path_arg(cell_path_json)?;
        self.copy_control_native(
            section_idx as usize,
            para_idx as usize,
            &cell_path,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 내부 클립보드에 컨트롤(표/그림/도형)이 포함되어 있는지 확인한다.
    #[wasm_bindgen(js_name = clipboardHasControl)]
    pub fn clipboard_has_control(&self) -> bool {
        self.clipboard_has_control_native()
    }

    /// 내부 클립보드의 컨트롤 객체를 캐럿 위치에 붙여넣는다.
    ///
    /// 반환값: JSON `{"ok":true,"paraIdx":<idx>,"controlIdx":0}`
    #[wasm_bindgen(js_name = pasteControl)]
    pub fn paste_control(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_control_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 내부 클립보드의 내용을 캐럿 위치에 붙여넣는다 (본문 문단).
    ///
    /// 반환값: JSON `{"ok":true,"paraIdx":<idx>,"charOffset":<offset>}`
    #[wasm_bindgen(js_name = pasteInternal)]
    pub fn paste_internal(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_internal_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 내부 클립보드를 본문 논리 캐럿(`insertTextLogical` 과 같은 축)에 붙인다.
    ///
    /// 각주·글자처럼 취급한 개체 바로 뒤에서도 그 뒤에 붙인다. 반환값은 `pasteInternal` 과 같다.
    #[wasm_bindgen(js_name = pasteInternalLogical)]
    pub fn paste_internal_logical(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        logical_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_internal_logical_native(
            section_idx as usize,
            para_idx as usize,
            logical_offset as usize,
        )
        .map_err(|error| error.into())
    }

    /// 순수 서식 글 조각을 본문 논리 캐럿의 누름틀 안팎 소속으로 붙인다.
    #[wasm_bindgen(js_name = pasteInternalTextLogical)]
    pub fn paste_internal_text_logical(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        logical_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_internal_text_logical_native(
            section_idx as usize,
            para_idx as usize,
            logical_offset as usize,
        )
        .map_err(|error| error.into())
    }

    /// 내부 클립보드의 내용을 표 셀 내부에 붙여넣는다.
    ///
    /// 반환값: JSON `{"ok":true,"cellParaIdx":<idx>,"charOffset":<offset>}`
    #[wasm_bindgen(js_name = pasteInternalInCell)]
    pub fn paste_internal_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        self.paste_internal_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 내부 클립보드의 내용을 cellPath가 가리키는 중첩 표 셀에 붙여넣는다.
    ///
    /// 반환값: JSON `{"ok":true,"cellParaIdx":<idx>,"charOffset":<offset>}`
    #[wasm_bindgen(js_name = pasteInternalInCellByPath)]
    pub fn paste_internal_in_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.paste_internal_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 내부 클립보드를 cellPath가 가리키는 셀 문단의 논리 캐럿에 붙인다. 반환값은
    /// `pasteInternalInCellByPath` 와 같다(`charOffset`은 글자 자리).
    #[wasm_bindgen(js_name = pasteInternalInCellByPathLogical)]
    pub fn paste_internal_in_cell_by_path_logical(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        logical_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.paste_internal_in_cell_by_path_logical_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            logical_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 선택 영역을 HTML 문자열로 변환한다 (본문).
    #[wasm_bindgen(js_name = exportSelectionHtml)]
    pub fn export_selection_html(
        &self,
        section_idx: u32,
        start_para_idx: u32,
        start_char_offset: u32,
        end_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.export_selection_html_native(
            section_idx as usize,
            start_para_idx as usize,
            start_char_offset as usize,
            end_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 선택 영역을 HTML 문자열로 변환한다 (셀 내부).
    #[wasm_bindgen(js_name = exportSelectionInCellHtml)]
    pub fn export_selection_in_cell_html(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        self.export_selection_in_cell_html_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// `exportSelectionInCellHtml` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, startCellParaIdx,
    /// startCharOffset, endCellParaIdx, endCharOffset }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = exportSelectionInCellHtmlEx)]
    pub fn export_selection_in_cell_html_ex(&self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.export_selection_in_cell_html_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("startCellParaIdx")?,
            options.index("startCharOffset")?,
            options.index("endCellParaIdx")?,
            options.index("endCharOffset")?,
        )
        .map_err(|e| e.into())
    }

    /// 전체 cellPath가 가리키는 중첩 셀 선택을 HTML로 변환한다(#4272).
    #[wasm_bindgen(js_name = exportSelectionInCellHtmlByPath)]
    pub fn export_selection_in_cell_html_by_path(
        &self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        start_cell_para_idx: u32,
        start_char_offset: u32,
        end_cell_para_idx: u32,
        end_char_offset: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.export_selection_in_cell_html_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            start_cell_para_idx as usize,
            start_char_offset as usize,
            end_cell_para_idx as usize,
            end_char_offset as usize,
        )
        .map_err(|e| e.into())
    }

    /// 컨트롤 객체를 HTML 문자열로 변환한다.
    #[wasm_bindgen(js_name = exportControlHtml)]
    pub fn export_control_html(
        &self,
        section_idx: u32,
        para_idx: u32,
        cell_path_json: &str,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        let cell_path = parse_cell_path_arg(cell_path_json)?;
        self.export_control_html_native(
            section_idx as usize,
            para_idx as usize,
            &cell_path,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 컨트롤의 이미지 바이너리 데이터를 반환한다 (Uint8Array).
    #[wasm_bindgen(js_name = getControlImageData)]
    pub fn get_control_image_data(
        &self,
        section_idx: u32,
        para_idx: u32,
        cell_path_json: &str,
        control_idx: u32,
    ) -> Result<Vec<u8>, JsValue> {
        let cell_path = parse_cell_path_arg(cell_path_json)?;
        self.get_control_image_data_native(
            section_idx as usize,
            para_idx as usize,
            &cell_path,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 컨트롤의 이미지 MIME 타입을 반환한다.
    #[wasm_bindgen(js_name = getControlImageMime)]
    pub fn get_control_image_mime(
        &self,
        section_idx: u32,
        para_idx: u32,
        cell_path_json: &str,
        control_idx: u32,
    ) -> Result<String, JsValue> {
        let cell_path = parse_cell_path_arg(cell_path_json)?;
        self.get_control_image_mime_native(
            section_idx as usize,
            para_idx as usize,
            &cell_path,
            control_idx as usize,
        )
        .map_err(|e| e.into())
    }

    /// 한글 클립보드 문서모델(hwpjson)을 캐럿 위치에 삽입한다 (본문).
    ///
    /// 한글은 Ctrl+C 시 클립보드 HTML 끝 주석에 문서 모델 전체를 싣는다. HTML 에는 없는
    /// 글꼴 등록·문단모양·쪽 설정·셀 속성·그림 원본이 여기 있어, 이 경로라야 원본과 같은
    /// 조판이 나온다. 실패하면 호출한 쪽이 종전 `pasteHtml` 로 되돌아가면 된다.
    #[wasm_bindgen(js_name = pasteHwpJson)]
    pub fn paste_hwp_json(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.paste_hwp_json_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// 한글 클립보드 문서모델(hwpjson)을 cellPath 가 가리키는 셀 문단의 논리 캐럿에 서식째 붙인다.
    ///
    /// 반환: `{"ok":true,"cellParaIdx":N,"charOffset":M}`(M 도 논리 캐럿). 붙일 내용이 표 하나뿐이면
    /// 문서를 바꾸지 않고 `{"ok":false,"error":"table only"}`.
    #[wasm_bindgen(js_name = pasteHwpJsonInCellByPath)]
    pub fn paste_hwp_json_in_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        logical_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.paste_hwp_json_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            logical_offset as usize,
            json,
        )
        .map_err(|e| e.into())
    }

    /// HTML 문자열을 파싱하여 캐럿 위치에 삽입한다 (본문).
    ///
    /// `char_offset` 과 반환 `charOffset` 은 논리 위치(`insertTextLogical` 과 같은 축)다.
    #[wasm_bindgen(js_name = pasteHtml)]
    pub fn paste_html(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        char_offset: u32,
        html: &str,
    ) -> Result<String, JsValue> {
        self.paste_html_native(
            section_idx as usize,
            para_idx as usize,
            char_offset as usize,
            html,
        )
        .map_err(|e| e.into())
    }

    /// 순수 HTML 글을 본문 논리 캐럿의 누름틀 안팎 소속으로 붙인다.
    #[wasm_bindgen(js_name = pasteHtmlTextLogical)]
    pub fn paste_html_text_logical(
        &mut self,
        section_idx: u32,
        para_idx: u32,
        logical_offset: u32,
        html: &str,
    ) -> Result<String, JsValue> {
        self.paste_html_text_logical_native(
            section_idx as usize,
            para_idx as usize,
            logical_offset as usize,
            html,
        )
        .map_err(|error| error.into())
    }

    /// HTML 문자열을 파싱하여 셀 내부 캐럿 위치에 삽입한다.
    #[wasm_bindgen(js_name = pasteHtmlInCell)]
    pub fn paste_html_in_cell(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        control_idx: u32,
        cell_idx: u32,
        cell_para_idx: u32,
        char_offset: u32,
        html: &str,
    ) -> Result<String, JsValue> {
        self.paste_html_in_cell_native(
            section_idx as usize,
            parent_para_idx as usize,
            control_idx as usize,
            cell_idx as usize,
            cell_para_idx as usize,
            char_offset as usize,
            html,
        )
        .map_err(|e| e.into())
    }

    /// `pasteHtmlInCell` 의 options object 변형 (#1413).
    ///
    /// options JSON 키: `{ sectionIdx, parentParaIdx, controlIdx, cellIdx, cellParaIdx,
    /// charOffset?, html: string }`. positional 과 동일 동작.
    #[wasm_bindgen(js_name = pasteHtmlInCellEx)]
    pub fn paste_html_in_cell_ex(&mut self, options_json: &str) -> Result<String, JsValue> {
        let options = CellEditOptions::parse(options_json)?;
        self.paste_html_in_cell_native(
            options.index("sectionIdx")?,
            options.index("parentParaIdx")?,
            options.index("controlIdx")?,
            options.index("cellIdx")?,
            options.index("cellParaIdx")?,
            options.offset()?,
            options.text("html")?,
        )
        .map_err(|e| e.into())
    }

    /// HTML 문자열을 파싱하여 cellPath가 가리키는 중첩 표 셀에 삽입한다.
    #[wasm_bindgen(js_name = pasteHtmlInCellByPath)]
    pub fn paste_html_in_cell_by_path(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        char_offset: u32,
        html: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.paste_html_in_cell_by_path_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            char_offset as usize,
            html,
        )
        .map_err(|e| e.into())
    }

    /// HTML을 cellPath가 가리키는 셀 문단의 논리 캐럿에 붙인다. 반환값은
    /// `pasteHtmlInCellByPath` 와 같다(`charOffset`은 글자 자리).
    #[wasm_bindgen(js_name = pasteHtmlInCellByPathLogical)]
    pub fn paste_html_in_cell_by_path_logical(
        &mut self,
        section_idx: u32,
        parent_para_idx: u32,
        path_json: &str,
        logical_offset: u32,
        html: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.paste_html_in_cell_by_path_logical_native(
            section_idx as usize,
            parent_para_idx as usize,
            &path,
            logical_offset as usize,
            html,
        )
        .map_err(|e| e.into())
    }

    /// 문단별 줄 폭 측정 진단 (WASM)
    #[wasm_bindgen(js_name = measureWidthDiagnostic)]
    pub fn measure_width_diagnostic(
        &self,
        section_idx: u32,
        para_idx: u32,
    ) -> Result<String, JsValue> {
        self.measure_width_diagnostic_native(section_idx as usize, para_idx as usize)
            .map_err(|e| e.into())
    }
}

pub(crate) mod event;

/// WASM 뷰어 컨트롤러 (뷰포트 관리 + 스케줄링)
#[wasm_bindgen]
pub struct HwpViewer {
    /// 문서 참조 (소유)
    document: HwpDocument,
    /// 렌더링 스케줄러
    scheduler: RenderScheduler,
}

#[wasm_bindgen]
impl HwpViewer {
    /// 뷰어 생성
    #[wasm_bindgen(constructor)]
    pub fn new(document: HwpDocument) -> Self {
        let page_count = document.page_count();
        let mut scheduler = RenderScheduler::new(page_count);
        let heights: Vec<f64> = document
            .core
            .pagination
            .iter()
            .flat_map(|result| &result.pages)
            .map(|page| page.layout.page_height)
            .collect();
        scheduler.set_page_heights(&heights);
        Self {
            document,
            scheduler,
        }
    }

    /// 확대된 문서의 CSS px 단위로 뷰포트를 업데이트한다 (쪽 간격은 기준 배율에서 10px).
    #[wasm_bindgen(js_name = updateViewport)]
    pub fn update_viewport(&mut self, scroll_x: f64, scroll_y: f64, width: f64, height: f64) {
        let event = RenderEvent::ViewportChanged(Viewport {
            scroll_x,
            scroll_y,
            width,
            height,
            zoom: self.scheduler.zoom(),
        });
        self.scheduler.on_event(&event);
    }

    /// 줌 변경
    #[wasm_bindgen(js_name = setZoom)]
    pub fn set_zoom(&mut self, zoom: f64) {
        let event = RenderEvent::ZoomChanged(zoom);
        self.scheduler.on_event(&event);
    }

    /// 현재 보이는 페이지 목록 반환
    #[wasm_bindgen(js_name = visiblePages)]
    pub fn visible_pages(&self) -> Vec<u32> {
        self.scheduler.visible_pages()
    }

    /// 대기 중인 렌더링 작업 수
    #[wasm_bindgen(js_name = pendingTaskCount)]
    pub fn pending_task_count(&self) -> u32 {
        self.scheduler.pending_count() as u32
    }

    /// 총 페이지 수
    #[wasm_bindgen(js_name = pageCount)]
    pub fn page_count(&self) -> u32 {
        self.document.page_count()
    }

    #[wasm_bindgen(js_name = releasePageCache)]
    pub fn release_page_cache(&self, page_num: u32) {
        self.document.release_page_cache(page_num);
    }

    #[wasm_bindgen(js_name = clearRenderCaches)]
    pub fn clear_render_caches(&self) {
        self.document.clear_render_caches();
    }

    #[wasm_bindgen(js_name = setRenderCacheLimit)]
    pub fn set_render_cache_limit(&self, max_pages: u32) {
        self.document.set_render_cache_limit(max_pages);
    }

    /// 특정 페이지 SVG 렌더링
    #[wasm_bindgen(js_name = renderPageSvg)]
    pub fn render_page_svg(&self, page_num: u32) -> Result<String, JsValue> {
        self.document.render_page_svg(page_num)
    }

    /// [#4709] SVG 출력에 배치 메트릭 face 주석을 붙일지 설정한다 (기본 꺼짐).
    #[wasm_bindgen(js_name = setAnnotateMetricFont)]
    pub fn set_annotate_metric_font(&mut self, enabled: bool) {
        self.document.set_annotate_metric_font(enabled);
    }

    /// 명시적인 출력 profile로 특정 페이지 SVG 렌더링
    #[wasm_bindgen(js_name = renderPageSvgWithProfile)]
    pub fn render_page_svg_with_profile(
        &self,
        page_num: u32,
        profile: &str,
    ) -> Result<String, JsValue> {
        self.document
            .render_page_svg_with_profile(page_num, profile)
    }

    /// 특정 페이지 HTML 렌더링
    #[wasm_bindgen(js_name = renderPageHtml)]
    pub fn render_page_html(&self, page_num: u32) -> Result<String, JsValue> {
        self.document.render_page_html(page_num)
    }
}

#[wasm_bindgen]
impl HwpDocument {
    // ── 책갈피 API ──

    /// 문서 내 모든 책갈피 목록 반환
    #[wasm_bindgen(js_name = getBookmarks)]
    pub fn get_bookmarks(&self) -> Result<String, JsValue> {
        self.core.get_bookmarks_native().map_err(|e| e.into())
    }

    /// 문서의 색인 표시를 나열한다. page는 0 기반이며 반복 영역에는 null을 반환한다.
    #[wasm_bindgen(js_name = getIndexMarks)]
    pub fn get_index_marks(&self) -> Result<String, JsValue> {
        self.core.get_index_marks_native().map_err(Into::into)
    }

    #[wasm_bindgen(js_name = insertIndexMark)]
    pub fn insert_index_mark(
        &mut self,
        sec: usize,
        para: usize,
        offset: usize,
        first_key: &str,
        second_key: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_index_mark_native(sec, para, offset, first_key, second_key)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = insertIndexMarkByPath)]
    pub fn insert_index_mark_by_path(
        &mut self,
        sec: usize,
        para: usize,
        path_json: &str,
        offset: usize,
        first_key: &str,
        second_key: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .insert_index_mark_by_path_native(sec, para, &path, offset, first_key, second_key)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = removeIndexMark)]
    pub fn remove_index_mark(
        &mut self,
        sec: usize,
        para: usize,
        offset: usize,
    ) -> Result<String, JsValue> {
        self.core
            .remove_index_mark_native(sec, para, offset)
            .map_err(Into::into)
    }

    #[wasm_bindgen(js_name = removeIndexMarkByPath)]
    pub fn remove_index_mark_by_path(
        &mut self,
        sec: usize,
        para: usize,
        path_json: &str,
        offset: usize,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .remove_index_mark_by_path_native(sec, para, &path, offset)
            .map_err(Into::into)
    }

    /// 문서 구조(개요/조문) 트리를 JSON으로 반환 (사이드바 목차 네비게이션용)
    ///
    /// `mode`: `"auto"` | `"outline"` | `"clause"` (인식 불가 시 `auto`).
    #[wasm_bindgen(js_name = getStructure)]
    pub fn get_structure(&self, mode: &str) -> Result<String, JsValue> {
        self.core.get_structure_native(mode).map_err(|e| e.into())
    }

    /// 문단 모양의 개요 번호만 탐색 정보로 반환한다.
    ///
    /// 일반 문단의 `1.` 같은 텍스트는 분석하지 않는다.
    #[wasm_bindgen(js_name = getOutlineNavigation)]
    pub fn get_outline_navigation(&self) -> Result<String, JsValue> {
        self.core
            .get_outline_navigation_native()
            .map_err(|e| e.into())
    }

    /// 덧말 넣기. `char_offset`은 원문 축 글자 자리다.
    /// `json`: `{"mainText","rubyText","below":bool,"styleId":number|null}`.
    #[wasm_bindgen(js_name = insertRuby)]
    pub fn insert_ruby(
        &mut self,
        sec: u32,
        para: u32,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_ruby_native(sec as usize, para as usize, char_offset as usize, json)
            .map_err(|e| e.into())
    }

    /// 글자 겹치기 넣기. `char_offset`은 원문 축 글자 자리다.
    /// `json`: `{"text","shape":0~13,"innerSize":-8~2,"overlap":bool}`.
    #[wasm_bindgen(js_name = insertCharOverlap)]
    pub fn insert_char_overlap(
        &mut self,
        sec: u32,
        para: u32,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_char_overlap_native(sec as usize, para as usize, char_offset as usize, json)
            .map_err(|e| e.into())
    }

    /// 덧말·글자 겹침 하나의 값(겹칠 글자는 친 글 그대로).
    #[wasm_bindgen(js_name = getComposeControl)]
    pub fn get_compose_control(
        &self,
        sec: u32,
        para: u32,
        ctrl_idx: u32,
    ) -> Result<String, JsValue> {
        self.core
            .get_compose_control_native(sec as usize, para as usize, ctrl_idx as usize)
            .map_err(|e| e.into())
    }

    /// 덧말·글자 겹침 하나를 고친다. 입력은 넣을 때와 같다.
    #[wasm_bindgen(js_name = setComposeControl)]
    pub fn set_compose_control(
        &mut self,
        sec: u32,
        para: u32,
        ctrl_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .set_compose_control_native(sec as usize, para as usize, ctrl_idx as usize, json)
            .map_err(|e| e.into())
    }

    /// 덧말·글자 겹침 하나를 지운다. `keep_main_text`면 덧말만 지우고 본말을 글로 남긴다.
    #[wasm_bindgen(js_name = deleteComposeControl)]
    pub fn delete_compose_control(
        &mut self,
        sec: u32,
        para: u32,
        ctrl_idx: u32,
        keep_main_text: bool,
    ) -> Result<String, JsValue> {
        self.core
            .delete_compose_control_native(
                sec as usize,
                para as usize,
                ctrl_idx as usize,
                keep_main_text,
            )
            .map_err(|e| e.into())
    }

    /// 셀 경로(표 셀·중첩 셀·글상자, 머리말·꼬리말 뿌리)의 문단에 덧말을 넣는다. 입력은 `insertRuby`와 같다.
    #[wasm_bindgen(js_name = insertRubyByPath)]
    pub fn insert_ruby_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        path_json: &str,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .insert_ruby_at(
                compose_cell(sec, parent_para, &path),
                char_offset as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 셀 경로의 문단에 글자 겹침을 넣는다. 입력은 `insertCharOverlap`과 같다.
    #[wasm_bindgen(js_name = insertCharOverlapByPath)]
    pub fn insert_char_overlap_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        path_json: &str,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .insert_char_overlap_at(
                compose_cell(sec, parent_para, &path),
                char_offset as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 셀 경로 문단의 덧말·글자 겹침 하나의 값.
    #[wasm_bindgen(js_name = getComposeControlByPath)]
    pub fn get_compose_control_by_path(
        &self,
        sec: u32,
        parent_para: u32,
        path_json: &str,
        ctrl_idx: u32,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .get_compose_control_at(compose_cell(sec, parent_para, &path), ctrl_idx as usize)
            .map_err(|e| e.into())
    }

    /// 셀 경로 문단의 덧말·글자 겹침 하나를 고친다.
    #[wasm_bindgen(js_name = setComposeControlByPath)]
    pub fn set_compose_control_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        path_json: &str,
        ctrl_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .set_compose_control_at(
                compose_cell(sec, parent_para, &path),
                ctrl_idx as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 셀 경로 문단의 덧말·글자 겹침 하나를 지운다. `keep_main_text`면 본말을 글로 남긴다.
    #[wasm_bindgen(js_name = deleteComposeControlByPath)]
    pub fn delete_compose_control_by_path(
        &mut self,
        sec: u32,
        parent_para: u32,
        path_json: &str,
        ctrl_idx: u32,
        keep_main_text: bool,
    ) -> Result<String, JsValue> {
        let path = DocumentCore::parse_cell_path(path_json)?;
        self.core
            .delete_compose_control_at(
                compose_cell(sec, parent_para, &path),
                ctrl_idx as usize,
                keep_main_text,
            )
            .map_err(|e| e.into())
    }

    /// 각주·미주 문단에 덧말을 넣는다. 주소는 `insertTextInFootnote`와 같다.
    #[wasm_bindgen(js_name = insertRubyInFootnote)]
    pub fn insert_ruby_in_footnote(
        &mut self,
        sec: u32,
        para: u32,
        control_idx: u32,
        fn_para: u32,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_ruby_at(
                compose_note(sec, para, control_idx, fn_para),
                char_offset as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 각주·미주 문단에 글자 겹침을 넣는다.
    #[wasm_bindgen(js_name = insertCharOverlapInFootnote)]
    pub fn insert_char_overlap_in_footnote(
        &mut self,
        sec: u32,
        para: u32,
        control_idx: u32,
        fn_para: u32,
        char_offset: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .insert_char_overlap_at(
                compose_note(sec, para, control_idx, fn_para),
                char_offset as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 각주·미주 문단의 덧말·글자 겹침 하나의 값.
    #[wasm_bindgen(js_name = getComposeControlInFootnote)]
    pub fn get_compose_control_in_footnote(
        &self,
        sec: u32,
        para: u32,
        control_idx: u32,
        fn_para: u32,
        ctrl_idx: u32,
    ) -> Result<String, JsValue> {
        self.core
            .get_compose_control_at(
                compose_note(sec, para, control_idx, fn_para),
                ctrl_idx as usize,
            )
            .map_err(|e| e.into())
    }

    /// 각주·미주 문단의 덧말·글자 겹침 하나를 고친다.
    #[wasm_bindgen(js_name = setComposeControlInFootnote)]
    pub fn set_compose_control_in_footnote(
        &mut self,
        sec: u32,
        para: u32,
        control_idx: u32,
        fn_para: u32,
        ctrl_idx: u32,
        json: &str,
    ) -> Result<String, JsValue> {
        self.core
            .set_compose_control_at(
                compose_note(sec, para, control_idx, fn_para),
                ctrl_idx as usize,
                json,
            )
            .map_err(|e| e.into())
    }

    /// 각주·미주 문단의 덧말·글자 겹침 하나를 지운다. `keep_main_text`면 본말을 글로 남긴다.
    #[wasm_bindgen(js_name = deleteComposeControlInFootnote)]
    pub fn delete_compose_control_in_footnote(
        &mut self,
        sec: u32,
        para: u32,
        control_idx: u32,
        fn_para: u32,
        ctrl_idx: u32,
        keep_main_text: bool,
    ) -> Result<String, JsValue> {
        self.core
            .delete_compose_control_at(
                compose_note(sec, para, control_idx, fn_para),
                ctrl_idx as usize,
                keep_main_text,
            )
            .map_err(|e| e.into())
    }

    /// 책갈피 추가
    #[wasm_bindgen(js_name = addBookmark)]
    pub fn add_bookmark(
        &mut self,
        sec: u32,
        para: u32,
        char_offset: u32,
        name: &str,
    ) -> Result<String, JsValue> {
        self.core
            .add_bookmark_native(sec as usize, para as usize, char_offset as usize, name)
            .map_err(|e| e.into())
    }

    /// 책갈피 삭제
    #[wasm_bindgen(js_name = deleteBookmark)]
    pub fn delete_bookmark(
        &mut self,
        sec: u32,
        para: u32,
        ctrl_idx: u32,
    ) -> Result<String, JsValue> {
        self.core
            .delete_bookmark_native(sec as usize, para as usize, ctrl_idx as usize)
            .map_err(|e| e.into())
    }

    /// 책갈피 이름 변경
    #[wasm_bindgen(js_name = renameBookmark)]
    pub fn rename_bookmark(
        &mut self,
        sec: u32,
        para: u32,
        ctrl_idx: u32,
        new_name: &str,
    ) -> Result<String, JsValue> {
        self.core
            .rename_bookmark_native(sec as usize, para as usize, ctrl_idx as usize, new_name)
            .map_err(|e| e.into())
    }

    /// 주소 문단(`getBookmarks`의 `place` 꼴 JSON: 본문·표 셀·글상자·캡션·각주·미주·머리말·꼬리말·바탕쪽)의
    /// 글자 자리에 보통 책갈피를 넣는다.
    #[wasm_bindgen(js_name = addBookmarkAt)]
    pub fn add_bookmark_at(
        &mut self,
        place_json: &str,
        char_offset: u32,
        name: &str,
    ) -> Result<String, JsValue> {
        self.core
            .add_bookmark_at_native(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                char_offset as usize,
                name,
            )
            .map_err(|e| e.into())
    }

    /// 주소 문단의 `start`부터 같은 문단 목록 `end_para` 문단의 `end`까지를 블록 책갈피로 감싼다.
    #[wasm_bindgen(js_name = addBlockBookmark)]
    pub fn add_block_bookmark(
        &mut self,
        place_json: &str,
        start: u32,
        end_para: u32,
        end: u32,
        name: &str,
    ) -> Result<String, JsValue> {
        self.core
            .add_block_bookmark_native(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                start as usize,
                end_para as usize,
                end as usize,
                name,
            )
            .map_err(|e| e.into())
    }

    /// 주소 문단의 보통·블록 책갈피 이름을 바꾼다.
    #[wasm_bindgen(js_name = renameBookmarkAt)]
    pub fn rename_bookmark_at(
        &mut self,
        place_json: &str,
        ctrl_idx: u32,
        new_name: &str,
    ) -> Result<String, JsValue> {
        self.core
            .rename_bookmark_at_native(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                ctrl_idx as usize,
                new_name,
            )
            .map_err(|e| e.into())
    }

    /// 주소 문단의 보통·블록 책갈피를 지운다. 블록은 감싼 글을 남긴다.
    #[wasm_bindgen(js_name = deleteBookmarkAt)]
    pub fn delete_bookmark_at(
        &mut self,
        place_json: &str,
        ctrl_idx: u32,
    ) -> Result<String, JsValue> {
        self.core
            .delete_bookmark_at_native(
                &crate::document_core::queries::parse_bookmark_place(place_json)?,
                ctrl_idx as usize,
            )
            .map_err(|e| e.into())
    }
}

// ─── 독립 함수 (문서 로드 없이 사용 가능) ───────────────

/// HWP 파일에서 썸네일 이미지만 경량 추출 (전체 파싱 없이)
///
/// 반환: JSON `{ "format": "png"|"gif", "base64": "...", "width": N, "height": N }`
/// PrvImage가 없으면 `null` 반환
#[wasm_bindgen(js_name = extractThumbnail)]
pub fn extract_thumbnail(data: &[u8]) -> JsValue {
    match crate::parser::extract_thumbnail_only(data) {
        Some(result) => {
            let base64 = base64_encode(&result.data);
            let mime = match result.format.as_str() {
                "png" => "image/png",
                "bmp" => "image/bmp",
                "gif" => "image/gif",
                _ => "application/octet-stream",
            };
            let json = format!(
                r#"{{"format":"{}","base64":"{}","dataUri":"data:{};base64,{}","width":{},"height":{}}}"#,
                result.format, base64, mime, base64, result.width, result.height
            );
            JsValue::from_str(&json)
        }
        None => JsValue::NULL,
    }
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

#[cfg(test)]
mod tests;
