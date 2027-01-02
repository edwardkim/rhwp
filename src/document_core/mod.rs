//! 문서 핵심 도메인 모델
//!
//! HWP 문서의 도메인 상태와 로직을 캡슐화한다.
//! WASM/PyO3/MCP 등 어떤 어댑터에서도 독립적으로 사용할 수 있다.

mod viewport_layout;
pub(crate) use viewport_layout::ViewportLayout;
pub use viewport_layout::ViewportLayoutProgress;
pub(crate) mod helpers;
pub(crate) use helpers::*;

/// 문단 서식 JSON(`--props` 등)이 바꿀 속성을 하나라도 담는지 (#8439). 어댑터가 아무 키도
/// 읽지 못한 입력을 성공으로 처리하지 않도록 미리 확인할 때 쓴다.
pub fn para_format_props_have_effect(props_json: &str) -> bool {
    helpers::para_format_props_have_effect(props_json)
}

/// 글자 서식 JSON 이 바꿀 속성을 하나라도 담는지 (#8439).
pub fn char_format_props_have_effect(props_json: &str) -> bool {
    helpers::char_format_props_have_effect(props_json)
}

#[cfg(feature = "pdf-import")]
mod pdf_import_session;
#[cfg(feature = "pdf-import")]
pub use pdf_import_session::PdfImportSession;

pub mod builders;
mod canvas_metric_requests;
mod canvas_metrics;
mod page_cache;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod range_history;
use page_cache::{OutputCache, PageCache};

// 문서별 보유 입력 상한. 레이어 트리에는 Native 스냅샷 한 건까지 담을 수 있다.
const PAGE_TREE_BUDGET: usize = 64 << 20;
const LAYER_JSON_BUDGET: usize = 64 << 20;
const LAYER_TREE_BUDGET: usize = crate::paint::input_cost::MAX_SNAPSHOT_PAYLOAD_BYTES;

mod native_pua_fonts;
pub use native_pua_fonts::NativePuaFontRequest;
mod font_environment;
mod host_font_environment;
mod print_job;
pub use print_job::PrintJobContext;
mod loaded_frame_restore;
mod table_reflow_owners;
mod tac_host_rows;
pub use canvas_metric_requests::{CanvasMetricBatch, CanvasMetricReply, CanvasMetricRequest};
pub use host_font_environment::{
    DeclaredFontFallbackRequest, ObservedFontFallback, ObservedFontSource,
};
mod commands;
pub use commands::paragraph_block::{
    FillTemplateRequest, FillTemplateResult, ImportParagraphBlockLimits,
    ImportParagraphBlockPreview, ImportParagraphBlockRequest, ImportParagraphBlockResult,
    ImportResourceCounts, ParagraphBlockBudget, ParagraphBlockCopy, ParagraphBlockLimits,
    ParagraphBlockMapping, ParagraphBlockPathStep, ParagraphBlockValidationError,
    RepeatParagraphBlockRequest, RepeatParagraphBlockResult, RepeatTableRowsRequest,
    RepeatTableRowsResult, TemplateBinding, TemplateFillPreview, TemplateFillRequest,
    TemplateFillTarget, TemplateOperation, TemplateOperationResult, TemplateScope,
    TEMPLATE_REQUEST_MAX_BYTES,
};
pub use commands::{
    check_picture_props, check_shape_props, ComposeHost, ControlCode, TableColumnWidths,
    TableCreationOptions,
};
pub mod converters;
mod docx;
pub(crate) mod html_table_import;
mod html_table_width;
/// 한글 클립보드 문서모델(hwpjson) → HWPX 변환
pub mod hwpjson;
pub mod hyperlink;
pub mod inline_control;
pub mod native_interaction;
pub mod queries;
pub mod table_calc;
pub mod text_security;
pub mod validation;

use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::event::DocumentEvent;
use crate::model::header_footer::HeaderFooterApply;
use crate::model::paragraph::Paragraph;
use crate::model::table::TableTransposeData;
use crate::paint::PageLayerTree;
use crate::renderer::composer::ComposedParagraph;
use crate::renderer::height_measurer::{MeasuredSection, MeasuredTable};
use crate::renderer::layout::LayoutEngine;
use crate::renderer::pagination::PaginationResult;
use crate::renderer::render_normalization::{RenderNormalizationOverlay, RenderPath};
use crate::renderer::render_tree::PageRenderTree;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::typeset::ResumableTablePaginationJob;
use crate::renderer::DEFAULT_DPI;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// 기본 폰트 fallback 경로
pub const DEFAULT_FALLBACK_FONT: &str = "/usr/share/fonts/truetype/nanum/NanumGothic.ttf";
pub(crate) const TABLE_CAPTION_CELL_SENTINEL: usize = 65_534;

/// Studio/WASM의 `applyTo` 숫자를 core 열거형으로 변환한다.
///
/// 공개 API의 기존 호환 규칙대로 1=짝수, 2=홀수, 나머지는 양쪽이다.
pub(crate) fn header_footer_apply_from_u8(value: u8) -> HeaderFooterApply {
    match value {
        1 => HeaderFooterApply::Even,
        2 => HeaderFooterApply::Odd,
        _ => HeaderFooterApply::Both,
    }
}

/// 머리말·꼬리말 편집 API의 `applyTo`가 이 값 이상이면 구역의 `applyTo - 16`번째 바탕쪽을 가리킨다.
///
/// 바탕쪽 문단도 머리말처럼 쪽 하나에 그리는 독립 문단 목록이라, 글 입력·지우기·문단 나누기·
/// 서식·캐럿·선택 질의를 같은 API로 편집한다.
pub const MASTER_PAGE_APPLY_BASE: u8 = 16;

/// `applyTo`가 바탕쪽을 가리키면 그 바탕쪽 번호.
pub(crate) fn master_page_slot(apply_to: u8) -> Option<usize> {
    apply_to
        .checked_sub(MASTER_PAGE_APPLY_BASE)
        .map(usize::from)
}

/// core 열거형을 Studio/WASM의 `applyTo` 숫자로 변환한다.
pub(crate) fn header_footer_apply_to_u8(value: HeaderFooterApply) -> u8 {
    match value {
        HeaderFooterApply::Both => 0,
        HeaderFooterApply::Even => 1,
        HeaderFooterApply::Odd => 2,
    }
}

/// 내부 클립보드 데이터
pub(crate) struct ClipboardData {
    /// 복사된 문단들 (서식 정보 포함)
    pub(crate) paragraphs: Vec<Paragraph>,
    /// 플레인 텍스트
    pub(crate) plain_text: String,
    /// The copied control owns renderer text-reflow provenance that must be
    /// inherited by a pasted table clone.
    pub(crate) copied_table_text_reflowed: bool,
}

/// 표 셀 행/열 바꿈 전용 내부 버퍼
pub(crate) struct TableTransposeClipboard {
    pub(crate) data: TableTransposeData,
}

/// [#2424] deferred cell edit가 이후 pagination job에 넘기는 최소 target descriptor.
///
/// resumable engine이 붙기 전까지 실제 flush는 기존 동기 `paginate()`를 사용하며,
/// 성공한 pagination은 이 descriptor를 소비한다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeferredPaginationDescriptor {
    pub(crate) revision: u64,
    pub(crate) section_index: usize,
    pub(crate) para_index: usize,
    pub(crate) control_index: usize,
    pub(crate) cell_index: usize,
    pub(crate) cell_para_index: usize,
    pub(crate) cell_flow_changed: bool,
    /// 기존 pagination에서 target table의 첫 fragment가 있던 global page.
    /// 실제 최초 changed fragment는 synchronous oracle 비교 뒤 더 좁힌다.
    pub(crate) target_first_page: Option<u32>,
    pub(crate) table_structure_fingerprint: u64,
}

/// [#2424] pending pagination job이 descriptor 좌표를 다시 조회한 결과.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeferredPaginationTargetStatus {
    Current,
    Superseded,
    TargetMissing,
    StructureChanged,
}

pub(crate) struct PendingPaginationJob {
    pub(crate) descriptor: DeferredPaginationDescriptor,
    pub(crate) renderer_job: ResumableTablePaginationJob,
    pub(crate) measured: MeasuredSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredPaginationJobState {
    None,
    Pending,
    Complete,
    Fallback,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeferredPaginationStepResult {
    pub state: DeferredPaginationJobState,
    pub revision: u64,
    pub fragments_processed: usize,
    pub page_count: u32,
}

#[derive(Clone, Copy)]
pub(crate) enum NormalizedComposition {
    Source,
    Recompose,
    FloatingStack,
}

pub(crate) struct RenderNormalizedSection {
    pub(crate) source_revision: u64,
    pub(crate) paragraphs: Arc<Vec<Paragraph>>,
    pub(crate) composed: Arc<Vec<ComposedParagraph>>,
    viewport_composition: Vec<NormalizedComposition>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct TableTextReflowKey(usize);

impl TableTextReflowKey {
    pub(crate) fn from_table(table: &crate::model::table::Table) -> Self {
        Self(table as *const crate::model::table::Table as usize)
    }
}

/// 편집할 때마다 달라지는 번호 묶음: 문서, 구역별, 표 경로별.
pub(crate) type EditGeneration = (u64, Vec<u64>, u64);

#[derive(Default)]
pub(crate) struct RenderNormalizationState {
    pub(crate) document_epoch: u64,
    pub(crate) section_revisions: Vec<u64>,
    pub(crate) sections: Vec<Option<RenderNormalizedSection>>,
    pub(crate) path_revisions: HashMap<RenderPath, u64>,
    /// Stable live Box identities whose stored frame was superseded by text
    /// reflow. Box pointees survive paragraph/control-vector moves; clones are
    /// admitted only by explicit split/clipboard inheritance.
    pub(crate) text_reflowed_tables: table_reflow_owners::TableReflowOwners,
    pub(crate) loaded_frames: Option<loaded_frame_restore::LoadedFrames>,
    /// 연 뒤로 책갈피·색인 표시만 넣거나 지웠으면 그때의 편집 상태.
    pub(crate) markers_only: Option<EditGeneration>,
    pub(crate) overlay: Arc<RenderNormalizationOverlay>,
}

type BinDataRetention =
    Arc<std::collections::BTreeSet<commands::bin_data_prune::BinDataRetentionKey>>;

#[derive(Clone)]
struct DocumentSnapshot {
    id: u32,
    document: Document,
    text_reflowed_tables: table_reflow_owners::TableReflowSnapshot,
    loaded_unreferenced_bin_data: BinDataRetention,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrintSolidFillPrefix {
    NoFillBefore(u32),
    FirstFillOn(u32),
}

/// 마지막 전체 무효화 이후 내용이 달라질 수 있는 쪽만 별도로 기록한다.
/// 캐시에서 트리가 축출돼도 이전 쪽의 래스터가 유효할 수 있어 슬롯과 수명을 분리한다.
#[derive(Default)]
struct PageGenerations {
    sequence: u64,
    baseline: u64,
    changed: HashMap<u32, u64>,
}

#[cfg(feature = "wasm-api")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScreenPageChanges {
    revision: String,
    page_count: u32,
    full: bool,
    pages: Vec<u32>,
}

impl PageGenerations {
    fn advance(&mut self) -> u64 {
        self.sequence = self
            .sequence
            .checked_add(1)
            .expect("page generation exhausted");
        self.sequence
    }

    fn invalidate_all(&mut self) {
        self.baseline = self.advance();
        self.changed.clear();
    }

    fn invalidate_page(&mut self, page: u32) {
        let generation = self.advance();
        self.changed.insert(page, generation);
    }
}

/// HWP 문서 핵심 도메인 모델
///
/// 문서 데이터, 레이아웃 상태, 설정, 캐시를 포함한다.
/// WASM 바인딩 없이 순수 Rust 타입만 사용한다.
pub struct DocumentCore {
    /// IR 문서
    pub(crate) document: Document,
    /// 페이지 분할 결과
    pub(crate) pagination: Vec<PaginationResult>,
    pub(crate) viewport_layout: Option<ViewportLayout>,
    /// 고치는 중인 글자처럼 취급 그림·도형이 글줄에서 차지하던 크기.
    pub(crate) inline_object: Option<tac_host_rows::InlineObject>,
    /// 해소된 스타일 세트
    pub(crate) styles: ResolvedStyleSet,
    native_pua_fonts: std::sync::Arc<crate::renderer::native_pua_fonts::NativePuaFonts>,
    pub(crate) canvas_metrics: Option<canvas_metrics::CanvasMetricSession>,
    // Preserve request identity across document and font-session replacement.
    last_canvas_metric_ticket: u64,
    pub(crate) legacy_font_outlines: crate::renderer::legacy_font_outline::HftOutlineFonts,
    pub(crate) metafile_fonts: crate::paint::metafile_fonts::MetafileFonts,
    pub(crate) font_environment: Option<crate::renderer::font_environment::FontEnvironment>,
    pub(crate) host_font_environment: Option<host_font_environment::HostFontEnvironment>,
    /// 구역별 구성된 문단 목록
    pub(crate) composed: Vec<Vec<ComposedParagraph>>,
    /// 본문 동적 필드의 쪽 소속/표시값이 수렴하지 않으면 출력을 명시적으로 거부한다.
    pub(crate) body_page_field_error: Option<String>,
    /// [#2308] source IR로부터 재생성되는 revision 기반 render normalization state.
    /// #2004 immutable compatibility projection과 #2195 sparse width overlay를 소유하며,
    /// **원본 `document`는 무손상**이고 deferred edit은 projection을 직접 mirror하지 않는다.
    pub(crate) render_normalization: RenderNormalizationState,
    /// DPI
    pub(crate) dpi: f64,
    /// 대체 폰트 경로
    pub(crate) fallback_font: String,
    /// 레이아웃 엔진 (자동 번호 카운터 포함)
    pub(crate) layout_engine: LayoutEngine,
    /// 내부 클립보드
    pub(crate) clipboard: Option<ClipboardData>,
    /// 표 셀 행/열 바꿈 복사 버퍼
    pub(crate) table_transpose_clipboard: Option<TableTransposeClipboard>,
    /// 행/열 바꿈 복사 버퍼의 둘째 자리. `swap_table_transpose_clipboard_native`로 맞바꿔
    /// 자동화처럼 다른 주체가 사용자의 버퍼를 덮지 않고 자기 복사를 따로 둔다.
    pub(crate) aside_table_transpose_clipboard: Option<TableTransposeClipboard>,
    /// [Task #1161] 떠 있는 개체(treat_as_char=false) 반복 붙여넣기 cascade 카운터.
    /// 새 컨트롤 복사 시 0 으로 리셋, 붙여넣기마다 +1 하여 위치 오프셋 누적(한컴 정합).
    pub(crate) paste_cascade_count: u32,
    /// 문단부호(¶) 표시 여부
    pub(crate) show_paragraph_marks: bool,
    /// [#4709] SVG 출력에 배치 메트릭 face 주석(data-metric-font) 부착 여부 (옵트인)
    pub(crate) annotate_metric_font: bool,
    /// 조판부호 표시 여부 (개체 마커 [표]/[그림] 등, 문단부호 포함)
    pub(crate) show_control_codes: bool,
    /// 투명선 표시 여부
    pub(crate) show_transparent_borders: bool,
    /// 편집 화면에 그림을 그릴지(한컴 보기 > 그림). 끄면 그림 자리만 표시한다.
    pub(crate) show_pictures: bool,
    /// 편집 화면의 바탕쪽을 흐리게 그릴지(한컴: 편집 화면에서는 본문보다 흐리게, 인쇄는 본래 모양)
    pub(crate) dim_master_pages: bool,
    /// 잘림 보기 (body/셀 클리핑 활성화 여부)
    pub(crate) clip_enabled: bool,
    /// 디버그 오버레이 표시 여부 (문단/표 경계 + pi/ci 라벨)
    pub(crate) debug_overlay: bool,
    /// LINE_SEG vpos-reset 강제 분리 적용 여부 (페이지네이션 옵션)
    pub(crate) respect_vpos_reset: bool,
    /// 한글 2024 계열 조판 에뮬레이션 opt-in (세션 설정, CLI `--compat 2024`).
    /// 문서 출처가 아니므로 provenance 가 아닌 여기서 들고,
    /// [`Self::effective_layout_profile`] 이 profile 에 합성한다.
    pub(crate) hangul2024_compat: bool,
    pub(crate) print_png_rgb555: Option<bool>,
    pub(crate) print_bmp_full_color: bool,
    pub(crate) print_jpeg_full_color: bool,
    print_job_context: Option<PrintJobContext>,
    /// 구역별 표 측정 데이터 (페이지네이션 결과 보존)
    pub(crate) measured_tables: Vec<Vec<MeasuredTable>>,
    /// 구역별 dirty 플래그 (true = 재페이지네이션 필요)
    pub(crate) dirty_sections: Vec<bool>,
    /// 구역별 측정 캐시 (증분 측정용)
    pub(crate) measured_sections: Vec<MeasuredSection>,
    /// 구역별 문단 dirty 비트맵.
    /// None = 전체 dirty (초기 로드 또는 전체 재구성 시).
    /// Some(vec) = vec[para_idx] = true이면 해당 문단만 재측정.
    pub(crate) dirty_paragraphs: Vec<Option<Vec<bool>>>,
    /// 구역별 문단→단 인덱스 매핑 (페이지네이션에서 결정)
    /// para_column_map[section_idx][para_idx] = column_index
    pub(crate) para_column_map: Vec<Vec<u16>>,
    /// [#2424] 마지막 deferred cell edit revision. 새 edit가 기존 pagination job을 대체한다.
    pub(crate) deferred_pagination_revision: u64,
    /// [#2424] 아직 full pagination에 반영되지 않은 target descriptor.
    pub(crate) deferred_pagination_descriptor: Option<DeferredPaginationDescriptor>,
    /// [#2424] 공개 pagination과 분리된 shadow continuation job.
    pub(crate) pending_pagination_job: Option<PendingPaginationJob>,
    page_generations: RefCell<PageGenerations>,
    /// 페이지별 렌더 트리 캐시 (지연 구축, 부분 무효화)
    pub(crate) page_tree_cache: RefCell<PageCache<Arc<PageRenderTree>>>,
    /// 화면에 조판부호나 그림 자리표시자가 있을 때만 편집 표시 없는 마지막 한 쪽을 보존한다.
    print_page_tree_cache: RefCell<Option<(u32, Arc<PageRenderTree>)>>,
    /// [#6452] 구역 첫 페이지에 임시 투영한 머리말/꼬리말 편집 tree의 단일-entry 캐시.
    ///
    /// Studio는 한 번에 한 HF 정의만 편집하므로 마지막 `(page, section, header,
    /// apply_to)`만 보존한다. 일반 page cache와 분리해 pagination의 실제 active
    /// header/footer tree를 오염시키지 않는다.
    pub(crate) header_footer_preview_tree_cache:
        RefCell<Option<((u32, usize, bool, u8), Arc<PageRenderTree>)>>,
    /// [Task #2222] 페이지 레이어 트리 JSON 캐시 — (출력옵션 지문, 직렬화 결과).
    /// 이미지 base64 인라인으로 페이지당 1MB 급이라 재직렬화(실측 15ms/회)가
    /// 렌더 자체와 맞먹는다. 편집 무효화는 page_tree_cache 와 동일 지점에서.
    pub(crate) layer_tree_json_cache: RefCell<OutputCache<String>>,
    pub(crate) embedded_font_cache: queries::rendering::EmbeddedFontCache,
    /// 문서의 살아 있는 쪽들이 비트맵 글리프 자원을 재사용한다.
    pub(crate) image_resource_pool: crate::paint::resources::ImageResourcePool,
    /// [#4969 Q3-E5] 페이지 레이어 트리 캐시 — (출력옵션 지문, immutable tree).
    /// page render tree와 같은 세대에서 무효화하며, 페이지당 최근 변형 4개로 제한한다.
    /// Native의 공유 조회는 node·text·image payload를 깊게 복제하지 않는다.
    /// 기존 소유값 조회는 호출자가 독립적으로 수정할 수 있는 clone을 반환한다.
    pub(crate) page_layer_tree_cache: RefCell<OutputCache<Arc<PageLayerTree>>>,
    /// 페이지 시작 전까지 인쇄된 투명 PNG의 순번. 의미 트리와 함께 무효화한다.
    pub(crate) print_alpha_prefix: RefCell<Vec<u8>>,
    /// 인쇄 순서에서 처음 칠하는 쪽, 또는 아직 채우기가 없다고 확인한 쪽 범위.
    print_solid_fill_prefix: Cell<PrintSolidFillPrefix>,
    /// 그림 신원 키(`imageKey`)의 문서 단위 세대 번호 (Task #3315).
    ///
    /// `bin_data_id` 는 append-only 라 세션 중 id→바이트가 안정하지만, undo 스냅샷
    /// 복원은 문서를 통째로 갈아끼워 같은 id 가 다른 바이트를 가리키게 만들 수 있다.
    /// 그래서 그림을 새로 등록할 때와 스냅샷을 되돌릴 때 세대를 올린다.
    pub(crate) bin_data_epoch: u32,
    /// [#8941] 불러온 원본이 처음부터 참조 없이 지니고 있던 `BinData` 의 보존 키.
    ///
    /// HWPX 저장은 편집으로 참조가 끊긴 그림만 버리고, 이 항목들은 원본 그대로 옮긴다.
    pub(crate) loaded_unreferenced_bin_data: BinDataRetention,
    /// Batch 모드 플래그 — true이면 paginate() 스킵
    pub(crate) batch_mode: bool,
    /// 셀 문단 서식으로 무효화된 vpos. RowBreak 조각별 첫 변경부터 한 번만 갱신한다.
    pub(crate) pending_cell_format_vpos: bool,
    /// 이벤트 로그 (Command 실행 시 누적)
    pub(crate) event_log: Vec<DocumentEvent>,
    /// 글상자 오버플로우 연결 캐시 (섹션별, 지연 계산)
    pub(crate) overflow_links_cache:
        RefCell<HashMap<usize, Vec<queries::doc_tree_nav::OverflowLink>>>,
    /// Undo/Redo용 Document 스냅샷 저장소 (ID → Document 클론)
    snapshot_store: Vec<DocumentSnapshot>,
    /// 다음 스냅샷 ID
    pub(crate) next_snapshot_id: u32,
    /// [#5769] Undo/Redo용 삭제 조각 저장소 (ID → DeleteFragment).
    /// 스냅샷과 달리 코어가 자동 축출하지 않는다 — TS 히스토리의 discard 계약 참조.
    pub(crate) fragment_store: Vec<(u32, commands::delete_fragment::DeleteFragment)>,
    /// 다음 삭제 조각 ID
    pub(crate) next_fragment_id: u32,
    /// [#5769] Stage 4 구역 raw 저널 (ID → SectionRawCapture).
    /// 조각 저장소와 ID 계열을 나눈다. 자동 축출 없음 — discardSectionRaw 계약.
    pub(crate) section_raw_store: Vec<(u32, commands::section_raw_journal::SectionRawCapture)>,
    /// 다음 구역 raw 캡처 ID
    pub(crate) next_section_raw_id: u32,
    pub(crate) border_paint_store: Vec<(u32, commands::border_paint_edit::BorderPaintUndo)>,
    pub(crate) next_border_paint_id: u32,
    /// 그림 크기 변경의 원본 변환 상태. 문서/이미지 전체는 복제하지 않는다.
    pub(crate) picture_transform_store: Vec<(
        u32,
        commands::picture_transform_journal::PictureTransformCapture,
    )>,
    pub(crate) next_picture_transform_id: u32,
    /// 머리말/꼬리말 감추기: (global_page_index, is_header) 조합
    pub(crate) hidden_header_footer: std::collections::HashSet<(u32, bool)>,
    /// 파일 이름 (머리말/꼬리말 필드 치환용)
    pub(crate) file_name: String,
    /// 현재 활성 필드 위치 (커서가 진입한 누름틀 — 안내문 렌더링 스킵용)
    /// (section_idx, para_idx, field_control_idx)
    pub(crate) active_field: Option<ActiveFieldInfo>,
    /// 구역별 문단 인덱스 오프셋 (삽입=+N, 삭제=-N, 페이지네이션 수렴 감지용)
    /// paginate() 후 리셋.
    pub(crate) para_offset: Vec<i32>,
    /// 원본 파일 형식 — 저장 시 형식 분기용
    pub(crate) source_format: crate::parser::FileFormat,
    /// HML 입력에서만 유지되는 버전·인코딩·손실 진단.
    pub(crate) hml_metadata: Option<crate::parser::HmlImportMetadata>,
    /// PDF 가져오기 당시의 원본 쪽 대응·미지원 진단. 편집 후 현재 페이지 번호와 구분한다.
    #[cfg(feature = "pdf-import")]
    pub(crate) pdf_metadata: Option<crate::parser::pdf::PdfImportMetadata>,
    /// HWPX 비표준 감지 등 문서 검증 경고.
    /// `from_bytes` 에서 자동 생성되며, 사용자 고지·선택적 reflow 에 사용 (#177).
    pub(crate) validation_report: validation::ValidationReport,
}

impl DocumentCore {
    /// 구역에서 지정한 머리말/꼬리말 정의의 원본 control 위치를 찾는다.
    ///
    /// 편집 command와 대표 페이지 renderer가 반드시 이 resolver를 공유해야 한다
    /// (#6453). 먼저 발견된 동일 종류·적용 범위 control이 canonical target이다.
    pub(crate) fn find_header_footer_control(
        &self,
        section_idx: usize,
        is_header: bool,
        apply_to: HeaderFooterApply,
    ) -> Option<(usize, usize)> {
        let section = self.document.sections.get(section_idx)?;
        for (para_index, para) in section.paragraphs.iter().enumerate() {
            for (control_index, control) in para.controls.iter().enumerate() {
                let matches = match control {
                    Control::Header(header) => is_header && header.apply_to == apply_to,
                    Control::Footer(footer) => !is_header && footer.apply_to == apply_to,
                    _ => false,
                };
                if matches {
                    return Some((para_index, control_index));
                }
            }
        }
        None
    }
}

/// `DocumentCore` 는 스레드 경계 너머로 소유될 수 있어야 한다 — native 소비자(MCP 서버,
/// 워커 풀)가 `Mutex<DocumentCore>` 를 다른 스레드로 보낸다. 내부 캐시 어딘가에 `Rc` 나
/// 다른 `!Send` 타입이 들어오면 이 단언이 컴파일 타임에 깨진다.
/// 내부 가변성(`Cell`/`RefCell`)은 `!Sync` 만 만들 뿐 `Send` 는 유지하므로 여기서 의도대로 통과한다.
#[cfg(not(target_arch = "wasm32"))]
const _: () = {
    const fn assert_send<T: Send>() {}
    assert_send::<DocumentCore>();
};

/// 활성 필드 위치 정보
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveFieldInfo {
    pub section_idx: usize,
    /// 본문 문단 번호. 셀 내부이면 최상위 표/글상자를 담은 본문 부모 문단이다.
    pub para_idx: usize,
    /// field_ranges의 control_idx (controls[] 내 Field 컨트롤 인덱스)
    pub control_idx: usize,
    /// 셀 내부 필드이면 (컨트롤, 셀, 셀 문단) 번호로 이루어진 전체 경로.
    /// 본문 부모 문단은 para_idx, 마지막 셀 문단은 경로의 마지막 요소가 구분한다.
    pub cell_path: Option<Vec<(usize, usize, usize)>>,
}

impl DocumentCore {
    /// 쪽을 그리는 조판 엔진의 주소 키 메모가 쥔 키 가운데 문서 원본과 정규화 사본
    /// 밖의 주소 수. 복제본의 주소가 키로 남으면 해제 뒤 다른 개체가 그 값을 읽는다.
    pub fn layout_memo_keys_outside_source(&self) -> usize {
        self.layout_engine.memo_keys_outside_source()
    }

    /// 총 페이지 수를 반환한다.
    pub fn page_count(&self) -> u32 {
        self.pagination
            .iter()
            .map(|pr| pr.pages.len() as u32)
            .sum::<u32>()
            .max(1)
    }

    /// 같은 코어의 화면 쪽을 다시 그려야 하는지 판정하는 세대다.
    /// 쪽 이동 등 영향 범위가 불확실하면 모든 쪽이 전진한다. 조회는 쪽을 만들지
    /// 않으며 유효한 쪽 번호, 문서 세션과 글꼴 세대는 호출자가 별도로 확인한다.
    pub fn page_generation(&self, page: u32) -> u64 {
        let generations = self.page_generations.borrow();
        generations
            .changed
            .get(&page)
            .copied()
            .unwrap_or(generations.baseline)
    }

    /// 같은 문서의 화면 쪽 무효화를 조회한다. 쪽마다 마지막 세대만 필요하므로
    /// 조회해도 다른 소비자나 이전 토큰의 변경 내역은 소모되지 않는다.
    #[cfg(feature = "wasm-api")]
    pub(crate) fn screen_page_changes(&self, since: Option<u64>) -> ScreenPageChanges {
        let page_count = self.page_count();
        let generations = self.page_generations.borrow();
        let since = since.filter(|rev| (generations.baseline..=generations.sequence).contains(rev));
        let mut pages = Vec::new();
        if let Some(rev) = since.filter(|&rev| rev < generations.sequence) {
            for (&page, &generation) in &generations.changed {
                if generation > rev && page < page_count {
                    pages.push(page);
                }
            }
            pages.sort_unstable();
        }
        ScreenPageChanges {
            revision: generations.sequence.to_string(),
            page_count,
            full: since.is_none(),
            pages,
        }
    }

    /// 문서 정보를 JSON 문자열로 반환한다.
    pub fn get_document_info(&self) -> String {
        use crate::renderer::style_resolver::lookup_font_name_in_environment;

        let mut fonts = std::collections::BTreeSet::new();
        if let Some(default) =
            crate::renderer::style_resolver::missing_latin_default(&self.document)
        {
            // 표시·측정에 쓰는 기본 face도 같은 브라우저 준비 경로로 공급한다.
            fonts.insert(default.to_string());
        }
        let mut font_substitutions = std::collections::BTreeSet::new();
        let environment = self.resolved_font_environment();
        for (lang_idx, lang_fonts) in self.document.doc_info.font_faces.iter().enumerate() {
            for (font_idx, _) in lang_fonts.iter().enumerate() {
                let decision = lookup_font_name_in_environment(
                    &self.document.doc_info,
                    lang_idx,
                    font_idx as u16,
                    environment,
                );
                // 실제 paint가 소비하는 glyph 공급자도 Studio가 준비해야 한다.
                // primary만 노출하면 측정한 대체 face를 브라우저가 로드하지 못한다.
                fonts.extend(decision.css_family_chain.iter().cloned());
                if let Some(resolved) = decision.normalized_face {
                    fonts.insert(resolved.clone());
                    if decision.environment_profile_id.is_none() {
                        if let Some(substitute) = decision.subst_font {
                            font_substitutions.insert((resolved, substitute));
                        }
                    }
                }
            }
        }
        let legacy_symbols = self.document.uses_legacy_body_symbols();
        for section in &self.document.sections {
            queries::content_fonts::collect(&section.paragraphs, &mut fonts, legacy_symbols);
            for master in &section.section_def.master_pages {
                queries::content_fonts::collect(&master.paragraphs, &mut fonts, legacy_symbols);
            }
        }
        let fonts_json: Vec<String> = fonts
            .iter()
            .map(|f| {
                // 폰트 이름의 특수문자를 JSON 이스케이프 처리
                let escaped: String = f
                    .chars()
                    .flat_map(|c| match c {
                        '"' => vec!['\\', '"'],
                        '\\' => vec!['\\', '\\'],
                        '\n' => vec!['\\', 'n'],
                        '\r' => vec!['\\', 'r'],
                        '\t' => vec!['\\', 't'],
                        c if c < '\x20' => vec![],
                        c => vec![c],
                    })
                    .collect();
                format!("\"{}\"", escaped)
            })
            .collect();

        let escaped_fallback: String = self
            .fallback_font
            .chars()
            .flat_map(|c| match c {
                '"' => vec!['\\', '"'],
                '\\' => vec!['\\', '\\'],
                c => vec![c],
            })
            .collect();
        let font_substitutions_json =
            serde_json::to_string(&font_substitutions).unwrap_or_else(|_| "[]".to_string());
        format!(
            "{{\"version\":\"{}.{}.{}.{}\",\"sectionCount\":{},\"pageCount\":{},\"encrypted\":{},\"hwp3Variant\":{},\"fallbackFont\":\"{}\",\"fontsUsed\":[{}],\"fontSubstitutions\":{}}}",
            self.document.header.version.major,
            self.document.header.version.minor,
            self.document.header.version.build,
            self.document.header.version.revision,
            self.document.sections.len(),
            self.page_count(),
            self.document.header.encrypted,
            self.document.layout_profile().hwp3_layout(),
            escaped_fallback,
            fonts_json.join(","),
            font_substitutions_json,
        )
    }

    /// 이벤트 로그를 JSON 배열로 직렬화한다.
    pub fn serialize_event_log(&self) -> String {
        crate::model::event::serialize_event_log(&self.event_log)
    }

    /// 세션 설정(호환 모드)을 합성한 유효 레이아웃 프로필.
    ///
    /// 조판·레이아웃에 profile 을 공급하는 지점은 `document.layout_profile()`
    /// 직접 호출 대신 이것을 쓴다. 출처 유도는 여전히
    /// `Document::layout_profile` 이 단일 소유한다.
    pub(crate) fn effective_layout_profile(
        &self,
    ) -> crate::model::provenance::LayoutCompatibilityProfile {
        self.document
            .layout_profile()
            .with_hangul2024_layout(self.hangul2024_compat)
    }

    /// Rebuild the resolved-style aggregate with the document format's style
    /// normalization. Layout provenance remains in `Document::layout_profile`
    /// and is passed separately to cache-admission consumers.
    pub(crate) fn resolve_render_styles(&self) -> ResolvedStyleSet {
        let mut styles = crate::renderer::style_resolver::resolve_styles_with_environment(
            &self.document,
            self.dpi,
            self.resolved_font_environment(),
            self.effective_layout_profile(),
        );
        styles.native_pua_fonts = self.native_pua_fonts.clone();
        styles
    }

    pub(crate) fn rebuild_resolved_styles(&mut self) -> bool {
        let equation_sections = crate::renderer::equation::declared_frame::set_generation(
            &mut self.document,
            self.hangul2024_compat,
        );
        // 줄을 다시 구성해도 선택 측정에 이전 세대의 셀 높이가 남을 수 있다.
        // 수식 소유 구역만 문단과 표를 함께 다시 측정한다.
        for &index in &equation_sections {
            if let Some(bits) = self.dirty_paragraphs.get_mut(index) {
                *bits = None;
            }
        }
        // 정규화한 줄과 인라인 프레임은 현재 글꼴 메트릭·DPI에서 파생된다.
        // source revision이 같아도 스타일 재해소 뒤에는 이전 투영을 재사용하지 않는다.
        self.render_normalization.sections.fill_with(|| None);
        self.styles = self.resolve_render_styles();
        self.styles.supplemental_metrics = self
            .canvas_metrics
            .as_ref()
            .and_then(canvas_metrics::CanvasMetricSession::active_snapshot);
        // [#7436] 번호 문자열은 문단 모양·번호 정의에서 정해지므로 스타일과 함께 다시 계산한다.
        // 문서를 열 때의 재조판(저장 줄 없는 문단)도 번호 폭을 알고 줄을 나눈다.
        crate::renderer::layout::assign_numbering_markers(
            &mut self.document.sections,
            &self.styles,
        );
        !equation_sections.is_empty()
    }

    /// 호환 전환 양방향 모두 2024 쪽의 글꼴 선택으로 저장 줄 변경 대상을 찾는다.
    /// 다른 구역의 저장 문단 위치와 편집용 정규화 이력은 보존한다.
    fn invalidate_inline_table_advances(&mut self) {
        if !self.styles.stored_rows_before_hancom_2024 {
            return;
        }
        for index in 0..self.document.sections.len() {
            let affected = self.document.sections[index]
                .paragraphs
                .iter()
                .flat_map(|para| &para.controls)
                .any(|control| {
                    matches!(control, Control::Table(table) if
                        crate::renderer::composer::inline_table_advances_changed(
                            table, &self.styles, &crate::storage::Unbounded,
                        ).unwrap())
                });
            if affected {
                self.invalidate_render_normalization_section(index);
                if let Some(bits) = self.dirty_paragraphs.get_mut(index) {
                    *bits = None;
                }
            }
        }
    }

    /// 한글 2024 계열 조판 에뮬레이션을 켜거나 끈다.
    /// 변경 시 페이지네이션 결과가 달라지므로 모든 섹션을 재페이지네이션한다.
    pub fn set_hangul2024_compat(&mut self, enabled: bool) {
        if self.hangul2024_compat != enabled {
            let previous_script_metrics = self.styles.script_metrics;
            if !enabled {
                self.invalidate_inline_table_advances();
            }
            self.hangul2024_compat = enabled;
            let equation_frames_changed = self.rebuild_resolved_styles();
            let inline_rows_changed = self.refresh_inline_rows_after_compat_change();
            if equation_frames_changed
                || previous_script_metrics != self.styles.script_metrics
                || inline_rows_changed
            {
                self.recompose_all_with_horizontal_shaping();
            }
            // 조판 세대가 바뀌면 저장 줄의 재사용 여부도 달라진다. 구역만
            // 갱신하면 선택 측정이 이전 세대의 문단과 표 높이를 다시 쓴다.
            self.dirty_sections.fill(true);
            if enabled {
                self.invalidate_inline_table_advances();
            }
            self.invalidate_page_tree_cache();
            self.paginate();
        }
    }

    /// Print JPEG 변환에 원본 24·32비트 BI_RGB DIB의 색을 사용한다.
    pub fn set_print_bmp_full_color(&mut self, enabled: bool) {
        if self.print_bmp_full_color != enabled {
            self.print_bmp_full_color = enabled;
            self.invalidate_page_tree_cache();
        }
    }

    /// 2024 Print의 RGB555 대신 원본 JPEG의 색을 사용한다.
    pub fn set_print_jpeg_full_color(&mut self, enabled: bool) {
        if self.print_jpeg_full_color != enabled {
            self.print_jpeg_full_color = enabled;
            self.invalidate_page_tree_cache();
        }
    }

    /// 한컴 Print 장치의 PNG 압축 전 색상 변환을 조판 세대와 별도로 지정한다.
    pub fn set_print_png_rgb555(&mut self, enabled: bool) {
        self.set_print_png_color_policy(enabled.then_some(true));
    }

    /// Print JPEG 전달 시 불투명 PNG의 원본 RGB를 유지한다.
    pub fn set_print_png_full_color(&mut self, enabled: bool) {
        self.set_print_png_color_policy(enabled.then_some(false));
    }

    fn set_print_png_color_policy(&mut self, rgb555: Option<bool>) {
        if self.print_png_rgb555 != rgb555 {
            self.print_png_rgb555 = rgb555;
            self.invalidate_page_tree_cache();
        }
    }

    /// 같은 인쇄 작업에서 사용할 파일명·현지 시각을 전달한다.
    pub fn set_print_job_context(&mut self, context: Option<PrintJobContext>) {
        if self.print_job_context != context {
            self.print_job_context = context;
            self.layer_tree_json_cache.borrow_mut().clear();
            self.page_layer_tree_cache.borrow_mut().clear();
        }
    }

    /// DPI를 설정하고 스타일을 재해소한 후 재페이지네이션한다.
    pub fn set_dpi(&mut self, dpi: f64) {
        self.dpi = dpi;
        self.rebuild_resolved_styles();
        self.paginate();
    }

    /// 빈 문서를 생성한다 (테스트/미리보기용).
    pub fn new_empty() -> Self {
        DocumentCore {
            document: Document::default(),
            pagination: Vec::new(),
            styles: ResolvedStyleSet::default(),
            native_pua_fonts: Default::default(),
            canvas_metrics: None,
            last_canvas_metric_ticket: 0,
            legacy_font_outlines: Default::default(),
            metafile_fonts: Default::default(),
            font_environment: None,
            host_font_environment: None,
            composed: Vec::new(),
            body_page_field_error: None,
            render_normalization: RenderNormalizationState::default(),
            dpi: DEFAULT_DPI,
            fallback_font: DEFAULT_FALLBACK_FONT.to_string(),
            layout_engine: LayoutEngine::new(DEFAULT_DPI),
            clipboard: None,
            table_transpose_clipboard: None,
            aside_table_transpose_clipboard: None,
            paste_cascade_count: 0,
            show_paragraph_marks: false,
            annotate_metric_font: false,
            show_control_codes: false,
            show_transparent_borders: false,
            show_pictures: true,
            dim_master_pages: false,
            clip_enabled: true,
            debug_overlay: false,
            respect_vpos_reset: false,
            hangul2024_compat: false,
            print_png_rgb555: None,
            print_bmp_full_color: false,
            print_jpeg_full_color: false,
            print_job_context: None,
            measured_tables: Vec::new(),
            dirty_sections: Vec::new(),
            measured_sections: Vec::new(),
            dirty_paragraphs: Vec::new(),
            para_column_map: Vec::new(),
            deferred_pagination_revision: 0,
            deferred_pagination_descriptor: None,
            pending_pagination_job: None,
            viewport_layout: None,
            inline_object: None,
            page_generations: Default::default(),
            page_tree_cache: RefCell::new(PageCache::new(PAGE_TREE_BUDGET)),
            print_page_tree_cache: RefCell::new(None),
            header_footer_preview_tree_cache: RefCell::new(None),
            layer_tree_json_cache: RefCell::new(PageCache::new(LAYER_JSON_BUDGET)),
            page_layer_tree_cache: RefCell::new(PageCache::new(LAYER_TREE_BUDGET)),
            embedded_font_cache: Default::default(),
            image_resource_pool: Default::default(),
            print_alpha_prefix: RefCell::new(Vec::new()),
            print_solid_fill_prefix: Cell::new(PrintSolidFillPrefix::NoFillBefore(0)),
            bin_data_epoch: 0,
            loaded_unreferenced_bin_data: Default::default(),
            batch_mode: false,
            pending_cell_format_vpos: false,
            event_log: Vec::new(),
            overflow_links_cache: RefCell::new(HashMap::new()),
            snapshot_store: Vec::new(),
            next_snapshot_id: 0,
            fragment_store: Vec::new(),
            next_fragment_id: 0,
            section_raw_store: Vec::new(),
            next_section_raw_id: 0,
            border_paint_store: Vec::new(),
            next_border_paint_id: 0,
            picture_transform_store: Vec::new(),
            next_picture_transform_id: 0,
            hidden_header_footer: std::collections::HashSet::new(),
            file_name: String::new(),
            active_field: None,
            para_offset: Vec::new(),
            source_format: crate::parser::FileFormat::Hwp,
            hml_metadata: None,
            #[cfg(feature = "pdf-import")]
            pdf_metadata: None,
            validation_report: validation::ValidationReport::new(),
        }
    }

    /// HML 열기 메타데이터. 다른 입력 포맷은 `None`이다.
    pub fn hml_metadata(&self) -> Option<&crate::parser::HmlImportMetadata> {
        self.hml_metadata.as_ref()
    }

    /// PDF를 가져온 시점의 진단. HWP/HWPX 저장본 재열기에서는 `None`이다.
    #[cfg(feature = "pdf-import")]
    pub fn pdf_metadata(&self) -> Option<&crate::parser::pdf::PdfImportMetadata> {
        self.pdf_metadata.as_ref()
    }

    /// 문서 검증 리포트에 대한 참조를 반환한다.
    ///
    /// `from_bytes` 시점에 HWPX 비표준 lineseg 감지가 수행되며, 경고가 있으면
    /// 사용자에게 고지되어야 한다. 자동 reflow 는 적용되지 않고 사용자가
    /// 명시적으로 `reflow_linesegs_on_demand()` 를 호출해야 보정된다.
    pub fn validation_report(&self) -> &validation::ValidationReport {
        &self.validation_report
    }
}
