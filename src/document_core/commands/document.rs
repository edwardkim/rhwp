//! 문서 생성/로딩/저장/설정 관련 native 메서드

mod cell_line_frame;
mod font_line_height;
mod grown_table_heights;
mod initial_fields;
mod legacy_font_outlines;
mod metafile_fonts;
mod nested_row_page_starts;
mod published_cell_origins;
mod reflowed_table_frames;
mod section_activation;
mod stale_table_heights;
mod word_compatibility_cache;

use crate::diagnostics::open_timings::NativeOpenTimings;
use crate::document_core::validation::{
    CellPath, ValidationReport, ValidationWarning, WarningKind,
};
use crate::document_core::{
    DocumentCore, PageCache, PrintSolidFillPrefix, DEFAULT_FALLBACK_FONT, LAYER_JSON_BUDGET,
    LAYER_TREE_BUDGET, PAGE_TREE_BUDGET,
};
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{Caption, DrawingObjAttr, ShapeObject};
use crate::renderer::composer::{
    compose_section, control_owns_body_band, layout_picture_band, reflow_line_segs,
    reflow_line_segs_in_stored_section, ParagraphBox,
};
use crate::renderer::layout::LayoutEngine;
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::style_resolver::{resolve_styles_for_document, ResolvedStyleSet};
use crate::renderer::{px_to_hwpunit, DEFAULT_DPI};
use serde::Deserialize;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

type ManagedLineCachePlan = Vec<(usize, Vec<Paragraph>)>;

mod renumbered_outline_flow;
mod reparsed_split_cache;
#[path = "stored_body_frames.rs"]
mod stored_body_frames;
mod stored_table_gap;
mod stored_table_tail;
mod tac_cache_repair;
mod tac_host_line_table_heights;

/// HWP 내보내기 + 자기 재로드 검증 결과 (#178 Stage 6).
///
/// `serialize_hwp_with_verify` 의 반환값. 호출자가 페이지 회복 여부를 확인하고
/// 실패 시 사용자에게 경고하거나 다른 동작을 취할 수 있게 한다.
#[derive(Debug, Clone)]
pub struct HwpExportVerification {
    /// 직렬화된 HWP 바이트
    pub bytes: Vec<u8>,
    /// 바이트 길이 (편의)
    pub bytes_len: usize,
    /// 어댑터 적용 직전 페이지 수
    pub page_count_before: u32,
    /// 직렬화 → 재로드 후 페이지 수
    pub page_count_after: u32,
    /// `page_count_before == page_count_after` 여부
    pub recovered: bool,
}

/// One immutable HWP-lowered document shared by serialization and verification.
///
/// Callers may inspect the exact IR that produces the bytes, but cannot run a
/// second partial lowering pipeline or mutate this adapter-owned snapshot.
pub struct HwpExportSnapshot {
    document: Document,
}

impl HwpExportSnapshot {
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Native saves may stamp the current caret on this disposable projection.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn into_document(self) -> Document {
        self.document
    }

    fn serialize_with<T>(
        &self,
        serialize: impl FnOnce(&Document) -> Result<T, crate::serializer::SerializeError>,
    ) -> Result<T, HwpError> {
        serialize(&self.document).map_err(|error| HwpError::RenderError(error.to_string()))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, HwpError> {
        self.serialize_with(crate::serializer::serialize_document)
    }

    pub fn serialize_with_password(&self, password: &[u8]) -> Result<Vec<u8>, HwpError> {
        self.serialize_with(|document| {
            crate::serializer::serialize_hwp_with_password(document, password)
        })
    }
}

const MAX_EXACT_FONT_INSTANCE_OPTIONS_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, Deserialize)]
enum ExactFontInstanceMode {
    #[serde(rename = "boundedHorizontalLtrV1")]
    BoundedHorizontalLtrV1,
}

impl ExactFontInstanceMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::BoundedHorizontalLtrV1 => "boundedHorizontalLtrV1",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExactFontInstanceAxisOptions {
    tag: String,
    value: f32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetExactFontInstanceOptions {
    char_shape_id: u32,
    language_index: usize,
    mode: ExactFontInstanceMode,
    axes: Vec<ExactFontInstanceAxisOptions>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClearExactFontInstanceOptions {
    char_shape_id: u32,
    language_index: usize,
    mode: ExactFontInstanceMode,
}

fn parse_exact_font_instance_options<T>(options_json: &str, command: &str) -> Result<T, HwpError>
where
    T: serde::de::DeserializeOwned,
{
    if options_json.len() > MAX_EXACT_FONT_INSTANCE_OPTIONS_BYTES {
        return Err(HwpError::RenderError(format!(
            "{command} options exceed {MAX_EXACT_FONT_INSTANCE_OPTIONS_BYTES} bytes"
        )));
    }
    serde_json::from_str(options_json)
        .map_err(|error| HwpError::RenderError(format!("{command} options: {error}")))
}

fn validate_exact_font_instance_language_index(
    language_index: usize,
    command: &str,
) -> Result<(), HwpError> {
    if language_index >= 7 {
        return Err(HwpError::RenderError(format!(
            "{command} languageIndex must be in 0..=6"
        )));
    }
    Ok(())
}

impl DocumentCore {
    /// [Task #741 후속] 외부 file path 그림 영역 의 binary 영역 영역 base_dir 영역 영역 자동 load.
    ///
    /// HWP3 파일 영역 image 영역 영역 영역 영역 절대 경로 (예: "D:\\Work\\...\\rdb02.gif") 영역
    /// 저장 영역. 본 환경 영역 영역 영역 path 영역 영역 access 부재 영역 영역 영역, basename
    /// 영역 영역 추출 → `base_dir` 영역 영역 영역 file 영역 load → renderer 영역 영역 표시.
    ///
    /// 반환: load 영역 image 영역.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn populate_external_images_from_dir(&mut self, base_dir: &std::path::Path) -> usize {
        let loaded = self.document.populate_external_images_from_dir(base_dir);
        if loaded > 0 {
            self.invalidate_page_tree_cache();
        }
        loaded
    }

    pub fn from_bytes(data: &[u8]) -> Result<DocumentCore, HwpError> {
        Self::from_bytes_inner(data, None)
    }

    /// 구형 rhwp에서 저장한 HWPX의 무표지 채움 투명도 1을 완전 투명으로 복원한다.
    /// 일반 HWPX는 같은 숫자를 1/255로 쓰므로 사용자가 출처를 확인한 경우에만 호출한다.
    pub fn from_legacy_rhwp_hwpx(data: &[u8], password: Option<&[u8]>) -> Result<Self, HwpError> {
        let format = crate::parser::FileFormat::Hwpx;
        if crate::parser::detect_format(data) != format {
            return Err(HwpError::InvalidFile(
                "구버전 투명도 복원에는 HWPX 입력이 필요합니다".into(),
            ));
        }
        let parsed = crate::parser::parse_document_for_core(data, password, true)
            .map_err(|e| HwpError::InvalidFile(e.to_string()))?;
        Self::from_parsed_document(parsed, format)
    }

    /// 문서를 열어 현재 Core를 원자적으로 교체한다.
    ///
    /// 성공 결과에는 문서·암호·metadata를 싣지 않는다. 암호의 보관 수명은
    /// 각 파서의 계약을 따른다(HWP5 지연 이미지 복호화 등).
    /// 성공 뒤 기존 조회 API로 완성된 문서를 사용한다. 인증·파싱에 실패하면 현재
    /// 문서와 편집 상태를 그대로 유지한다. 성공하면 새 문서의 초기 상태로 교체한다.
    pub fn load_bytes(&mut self, data: &[u8], password: Option<&[u8]>) -> Result<(), HwpError> {
        let mut replacement = Self::from_bytes_inner(data, password)?;
        replacement.last_canvas_metric_ticket = self.last_canvas_metric_ticket;
        // 같은 코어에 문서를 다시 열어도 이전 문서의 래스터 키를 재사용하지 않는다.
        let generations = replacement.page_generations.get_mut();
        generations.sequence = self.page_generations.get_mut().sequence;
        generations.invalidate_all();
        *self = replacement;
        Ok(())
    }

    /// 비밀번호로 보호된 HWP/HWPX 파일을 비밀번호와 함께 로드한다.
    ///
    /// HWP5 EncryptVersion 4, 압축 HWP3 및 ODF AES-256-CBC HWPX 비밀번호 암호 문서를 연다.
    /// 비밀번호가 틀리면 `HwpError::InvalidFile`로 래핑된 암호 불일치/손상 오류가
    /// 반환된다. 암호화되지 않은 HWPX는 기존 파서 경로로 열린다.
    pub fn from_bytes_with_password(
        data: &[u8],
        password: &[u8],
    ) -> Result<DocumentCore, HwpError> {
        Self::from_bytes_inner(data, Some(password))
    }

    /// PDF의 전체 또는 선택한 원본 쪽을 직접 IR로 가져와 공통 Core를 초기화한다.
    #[cfg(feature = "pdf-import")]
    pub fn from_pdf_bytes(
        data: &[u8],
        options: &crate::parser::pdf::PdfImportOptions,
    ) -> Result<DocumentCore, HwpError> {
        Self::from_pdf_bytes_with_policy(
            data,
            options,
            crate::parser::pdf::PdfImportPolicy::default(),
        )
    }

    /// Import using an explicit request policy through the shared parser. Core
    /// layout/serialization still require the host's process-level supervision.
    #[cfg(feature = "pdf-import")]
    pub fn from_pdf_bytes_with_policy(
        data: &[u8],
        options: &crate::parser::pdf::PdfImportOptions,
        policy: crate::parser::pdf::PdfImportPolicy,
    ) -> Result<DocumentCore, HwpError> {
        crate::document_core::PdfImportSession::new(policy)?.open(data, options)
    }

    fn from_bytes_inner(data: &[u8], password: Option<&[u8]>) -> Result<DocumentCore, HwpError> {
        let source_format = crate::parser::detect_format(data);
        // wasm 본편 번들은 파서 export 표면(pdf-import-wasm-surface)이 없으면 PDF 를
        // 직접 파싱하지 않는다 — 이 자동 감지 분기가 PDF 파서의 링커 DCE 잔존
        // 루트가 되지 않게 한다(#11307 R1). native 는 pdf-import 만으로 유지된다.
        #[cfg(all(
            feature = "pdf-import",
            any(not(target_arch = "wasm32"), feature = "pdf-import-wasm-surface")
        ))]
        if source_format == crate::parser::FileFormat::Pdf {
            let options = crate::parser::pdf::PdfImportOptions::with_password(password)
                .map_err(|e| HwpError::InvalidFile(format!("PDF 오류: {e}")))?;
            return Self::from_pdf_bytes(data, &options);
        }
        let parsed = NativeOpenTimings::measure(
            |t| &mut t.parse,
            || crate::parser::parse_document_for_core(data, password, false),
        )
        .map_err(|e| HwpError::InvalidFile(e.to_string()))?;
        Self::from_parsed_document(parsed, source_format)
    }

    /// Open an editable HWP/HWPX without eagerly composing and paginating every
    /// section. The full parsed document remains the owner of all source data.
    pub fn from_bytes_for_viewport(
        data: &[u8],
        password: Option<&[u8]>,
    ) -> Result<DocumentCore, HwpError> {
        use crate::parser::{FileFormat, ParseError};
        const STANDARD: &str = "VIEWPORT_STANDARD_EDITOR_REQUIRED: ";
        let format = crate::parser::detect_format(data);
        if !matches!(
            format,
            FileFormat::Hwp | FileFormat::Hwpx | FileFormat::Hwp3
        ) {
            return Err(HwpError::InvalidFile(format!("{STANDARD}format")));
        }
        let parsed = NativeOpenTimings::measure(
            |t| &mut t.parse,
            || crate::parser::parse_document_for_core(data, password, false),
        )
        .map_err(|error| match error {
            ParseError::EncryptedDocument | ParseError::CryptoError(_) => {
                HwpError::InvalidFile(format!("{STANDARD}password"))
            }
            ParseError::UnsupportedFormat {
                code: crate::parser::HWPX_DISTRIBUTION_CODE,
                ..
            } => HwpError::InvalidFile(format!("{STANDARD}distribution")),
            other => HwpError::InvalidFile(other.to_string()),
        })?;
        if parsed.document.header.distribution {
            return Err(HwpError::InvalidFile(format!("{STANDARD}distribution")));
        }
        if parsed.document.header.encrypted {
            return Err(HwpError::InvalidFile(format!("{STANDARD}password")));
        }
        Self::initialize_parsed_document(parsed, format, true, &crate::storage::Unbounded)
    }

    fn from_parsed_document(
        parsed: crate::parser::ParsedDocument,
        source_format: crate::parser::FileFormat,
    ) -> Result<DocumentCore, HwpError> {
        Self::from_parsed_document_with_storage(
            parsed,
            source_format,
            &crate::renderer::style_resolver::storage::Unbounded,
        )
    }

    pub(crate) fn from_parsed_document_with_storage<
        S: crate::renderer::style_resolver::storage::Storage,
    >(
        parsed: crate::parser::ParsedDocument,
        source_format: crate::parser::FileFormat,
        storage: &S,
    ) -> Result<DocumentCore, HwpError>
    where
        S::Error: std::fmt::Display,
    {
        Self::initialize_parsed_document(parsed, source_format, false, storage)
    }

    fn initialize_parsed_document<S: crate::storage::Storage>(
        parsed: crate::parser::ParsedDocument,
        source_format: crate::parser::FileFormat,
        viewport: bool,
        storage: &S,
    ) -> Result<DocumentCore, HwpError>
    where
        S::Error: std::fmt::Display,
    {
        let storage_error = |error| HwpError::InvalidFile(format!("PDF 오류: {error}"));
        storage.bytes(0).map_err(storage_error)?;
        let mut document = parsed.document;
        let hml_metadata = parsed.hml_metadata;
        #[cfg(feature = "pdf-import")]
        let pdf_metadata = parsed.pdf_metadata;

        // [#4813] 손상 입력 DoS 방어 — 파싱 직후, compose/pagination/layout 이 저장
        // line_seg 를 소비하기 전에 물리적으로 불가능한 과다 line_seg 배열을 제거한다.
        Self::drop_corrupt_oversized_linesegs(&mut document);
        crate::document_core::queries::field_query::refresh_current_date_fields(&mut document)?;
        crate::renderer::equation::document_alignment::prepare(&mut document);

        // 저장 줄을 재조판하기 전에 물리 셀 프레임을 공통 모델에 복구한다.
        // 이미 닫힌 표와 입증되지 않은 후보는 원본 폭을 유지한다.
        let rounding_hu = px_to_hwpunit(0.5, DEFAULT_DPI) as u32;
        let para_shapes = &document.doc_info.para_shapes;
        for section in &mut document.sections {
            let restore = |node: &mut crate::model::identity::walk::Node<'_>| {
                if let crate::model::identity::walk::Node::Control(Control::Table(table)) = node {
                    table.restore_stored_cell_frame_widths(rounding_hu, para_shapes);
                }
                Ok(())
            };
            crate::model::identity::walk::walk(&mut section.paragraphs, restore)?;
            for master in &mut section.section_def.master_pages {
                crate::model::identity::walk::walk(&mut master.paragraphs, restore)?;
            }
        }

        // [#2279 실험 전용] 본문 저장 lineseg 전면 무시 → fresh 재계산.
        // 기계생성 결재문서의 부분-사다리 불신 실험 계측용 (기본 no-op).
        // 주의: 92셋 전수 실측(2026-07-18)에서 전면 fresh 는 88→76 광역 회귀 —
        // 부분 사다리의 정합을 fresh 가 아직 대체하지 못함. 판별-자동화 금지.
        if std::env::var("RHWP_EXP_BODY_FRESH").is_ok() {
            for sec in document.sections.iter_mut() {
                for para in sec.paragraphs.iter_mut() {
                    para.line_segs.clear();
                }
            }
        }

        // [#7702] 저장 줄을 만든 제품 세대. 컨테이너가 기록한 마지막 저장만 본다 — HWPX 가
        // 원본 HWP5 요약 정보를 그대로 싣고 있어도(`36388711…청년오피스.hwpx`: 요약 8.0, 저장
        // 11.0) 그 줄은 HWPX 를 저장한 제품의 것이다. 메타데이터가 없으면 판정하지 않는다.
        let last_saved = match document.provenance.format {
            crate::model::provenance::SourceFormat::Hwp5 => {
                crate::parser::hwp_summary::last_saved_with(&document.extra_streams)
            }
            crate::model::provenance::SourceFormat::Hwpx => {
                crate::parser::hwp_summary::hwpx_last_saved_with(&document.hwpx_aux_entries)
            }
            _ => None,
        };
        document.provenance.hancom_save_major =
            last_saved.and_then(|saved| saved.version.split('.').next()?.parse().ok());
        document.provenance.stored_rows_before_hancom_2020 = document
            .provenance
            .hancom_save_major
            .is_some_and(|major| (1..11).contains(&major));

        // [Task #1001] HWP3 변환본의 ParaShape 단위 1/2 추가 보정
        let activated_sections =
            section_activation::activate_page_geometry(&mut document, source_format);
        let mut styles = NativeOpenTimings::measure(
            |t| &mut t.styles,
            || {
                crate::renderer::style_resolver::try_resolve_styles_for_document(
                    &document,
                    DEFAULT_DPI,
                    None,
                    storage,
                )
            },
        )
        .map_err(storage_error)?;
        crate::renderer::style_resolver::apply_original_hft_spaces(&document, &mut styles);
        // [#7051] 계보 신호가 없는 저장본은 저장 줄 사다리로 HFT ASCII 반각 조판을 판정한다.
        // 편집 중 판정이 흔들리지 않도록 로드 시 한 번만 내린다.
        if !styles.hft_ascii_halfwidth {
            let witnesses = crate::renderer::legacy_ascii_evidence::count_hft_ascii_witnesses(
                &document,
                &styles,
                DEFAULT_DPI,
            );
            if std::env::var_os("RHWP_DIAG_HFT_EVIDENCE").is_some() {
                eprintln!(
                    "[HFT_EVIDENCE] halfwidth={} proportional={} proves={}",
                    witnesses.halfwidth,
                    witnesses.proportional,
                    witnesses.proves_halfwidth()
                );
            }
            if witnesses.proves_halfwidth() {
                document.provenance.hft_ascii_halfwidth_witnessed = true;
                styles.hft_ascii_halfwidth = true;
            }
        }

        let hwp5_origin_hwpx = matches!(source_format, crate::parser::FileFormat::Hwpx)
            && document
                .hwpx_aux_entry(crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH)
                .is_some();
        // [#8310] 한컴 HWPX 에서 만든 HWP(`/RhwpHwpxOrigin` = 2)는 원본 HWPX 의 저장 줄
        // 계약을 지닌다 — 원본 좌표와 "저장 줄 없음". 같은 문서가 같은 조판 입력이 되도록
        // HWPX 와 같은 XML import 규칙으로 연다.
        // [#9039] `/RhwpHwpxOrigin` = 1 계약을 옮겨 실은 HWPX 는 원래의 HWP 처럼 저장 줄을
        // HWP 규칙으로 읽는다. XML 파서가 비워 두는 문단 필드 정규화는 그대로 한다.
        let hwpx_with_hwp_line_rules = matches!(source_format, crate::parser::FileFormat::Hwpx)
            && document.hwpx_origin_hwp_line_rules().is_some();
        let use_xml_import_semantics = !hwpx_with_hwp_line_rules
            && (matches!(
                source_format,
                crate::parser::FileFormat::Hwpx | crate::parser::FileFormat::Hml
            ) || (matches!(source_format, crate::parser::FileFormat::Hwp)
                && document.hwpx_origin_keeps_source_lines()))
            && !hwp5_origin_hwpx
            && !document.layout_profile().hwp3_native_layout();

        // 비표준 lineseg 감지 — reflow 이전 시점에 IR을 그대로 검증.
        // 경고는 사용자에게 고지되며, 자동 reflow 는 `needs_line_seg_reflow` 조건에만 한정.
        // 사용자 명시 reflow 는 `reflow_linesegs_on_demand()` 를 통해서만 수행 (#177).
        // LinesegTextRunReflow는 HWPX textRun 전용 패턴. HWP3/HWP5/HML에는 확대 적용하지 않는다.
        let check_textrun_reflow = matches!(source_format, crate::parser::FileFormat::Hwpx)
            && !hwp5_origin_hwpx
            && !hwpx_with_hwp_line_rules
            && !document.layout_profile().hwp3_native_layout();
        let validation_report = Self::validate_linesegs(&document, check_textrun_reflow);

        // lineSegArray가 없는 문단에 대해 합성 LineSeg 생성.
        // XML 파서는 linesegarray 부재 문단의 line_segs 를 빈 채 보존하므로(#1380)
        // XML import 에서 빈 line_segs 를 합성 대상에 포함한다 — compose 전에 올바른
        // line_height/line_spacing 을 계산해야 줄바꿈·높이가 정상 동작한다.
        // HWP5/HWP3 의 빈 line_segs 는 종전대로 reflow 하지 않는다 (페이지 수 보존).
        // 원본 HWP3→HWPX 도 같은 계약이다 — XML 이라 해서 빈 줄을 합성하면
        // sample16 이 64→65, sample11 이 151→152로 갈라진다 (#3518, #3737).
        let include_empty =
            use_xml_import_semantics && !document.layout_profile().hwp3_native_layout();
        // [#2195] HWP5 native 확장은 **셀 내부의 컨트롤 없는 순수 빈 문단** 한정
        // (86712 1pt 빈 문단 오라클). 본문 문단 확장은 기각(stage68): 본문 빈
        // 문단은 typeset 의 em 폴백(#2070 축3)이 담당하고(80168 pi=424 오라클),
        // 본문 텍스트 문단 합성은 흐름 소비 팽창으로 sijang 밀도 핀 -5쪽(#2070v2).
        // HWP3 변환본은 #998 게이트(sample16-hwp5=64) 정합상 종전 유지.
        let include_cell_empty = !document.layout_profile().hwp3_layout();
        // [#7436] 저장 줄 없는 번호 문단도 번호 폭을 뺀 상자로 줄을 나눈다 — 재조판 전에
        // 문서 순서로 번호 문자열을 정해 둔다.
        crate::renderer::layout::assign_numbering_markers(&mut document.sections, &styles);
        // [#9379] 글꼴에 어울리는 줄 높이를 적용하지 않고 저장된 줄의 세로 치수를 먼저 고친다.
        font_line_height::refresh_stale_font_line_heights(&mut document);
        renumbered_outline_flow::refresh(&mut document, &styles, DEFAULT_DPI);
        Self::reflow_zero_height_paragraphs(
            &mut document,
            &styles,
            DEFAULT_DPI,
            include_empty,
            include_cell_empty,
        );
        // 캡션의 표시 여부·문서 계보와 별개로 글자모양은 실제 줄 상자를 정의한다.
        // 예약과 배치가 같은 구성 결과를 쓰도록 없는 캡션 줄만 보완한다.
        for section in &mut document.sections {
            Self::reflow_unstored_caption_paragraphs(
                &mut section.paragraphs,
                &styles,
                DEFAULT_DPI,
                0,
            );
        }
        Self::clear_missing_lineseg_placeholders(&mut document);
        tac_cache_repair::repair_legacy_cell_shape_ladders(&mut document, &styles, DEFAULT_DPI)?;
        if !document.layout_profile().hwp3_native_layout() {
            Self::project_unstored_float_bands(&mut document, &styles, DEFAULT_DPI);
        }
        section_activation::rebase_body_frames(
            &mut document,
            &activated_sections,
            &styles,
            DEFAULT_DPI,
        );

        // XML import → HWP 라운드트립 일관성 normalize (#314):
        // XML 파서가 채우지 않는 paragraph 필드를 HWP 직렬화/파싱 라운드트립 결과와 일치시킨다.
        // 1) char_shapes 빈 paragraph 에 default [(0,0)] 추가 (HWP 스펙상 최소 1개 요구)
        // 2) control_mask 를 controls 기반으로 재계산
        if use_xml_import_semantics || hwpx_with_hwp_line_rules {
            Self::normalize_xml_import_paragraphs(&mut document);
        }

        // 초기 상태(properties bit 15 == 0) 누름틀의 안내문 텍스트를 삭제하여 빈 필드로 정규화
        // (한컴에서 메모 추가 시 안내문 텍스트가 필드 값으로 삽입됨 — compose 전에 제거해야 정합성 유지)
        Self::clear_initial_field_texts(&mut document);

        let sec_count = document.sections.len();
        let mut doc = DocumentCore {
            native_pua_fonts: Default::default(),
            document,
            pagination: Vec::new(),
            styles,
            canvas_metrics: None,
            last_canvas_metric_ticket: 0,
            legacy_font_outlines: Default::default(),
            metafile_fonts: Default::default(),
            font_environment: None,
            host_font_environment: None,
            composed: Vec::new(),
            body_page_field_error: None,
            render_normalization: super::super::RenderNormalizationState::default(),
            dpi: DEFAULT_DPI,
            fallback_font: storage
                .string(DEFAULT_FALLBACK_FONT)
                .map_err(storage_error)?,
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
            dirty_sections: storage
                .collect(std::iter::repeat_n(true, sec_count))
                .map_err(storage_error)?,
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
            source_format,
            hml_metadata,
            #[cfg(feature = "pdf-import")]
            pdf_metadata,
            validation_report,
        };

        tac_cache_repair::repair(&mut doc.document, &doc.styles, DEFAULT_DPI);
        doc.refresh_stale_table_heights();
        doc.refresh_tac_heights_from_host_line();
        doc.rebuild_embedded_exact_font_sources();
        doc.repair_reparsed_split_cell_cache();
        if viewport {
            doc.viewport_layout = Some(crate::document_core::ViewportLayout::default());
            doc.composed.resize_with(sec_count, Vec::new);
        } else {
            NativeOpenTimings::measure(
                |t| &mut t.recompose,
                || doc.try_recompose_all_with_horizontal_shaping(storage),
            )
            .map_err(|error| {
                HwpError::InvalidFile(format!("PDF 오류: PDF composition: {error}"))
            })?;
            NativeOpenTimings::measure(
                |t| &mut t.pagination,
                || doc.paginate_with_storage(storage),
            )
            .map_err(|error| HwpError::InvalidFile(format!("PDF 오류: PDF pagination: {error}")))?;
        }

        // [#4488/#4495] 로드 픽스업(손상 lineseg 제거·빈 문단 reflow·안내문 제거)과
        // 첫 paginate 의 materialization(그림 img_dim 등)까지 끝난 뒤 본문을 다시
        // 봉인한다 — 파서 말미 봉인 그대로면 무변경 문서의 원본 바이트 통과가
        // 로드 경로의 모델 보정 차이로 죽는다(honbo-save imgDim 실측). 이 지점
        // 이후 본문 변경은 편집 명령(raw_stream 무효화 동반) 또는 공개 모델 직접
        // 변경(봉인이 잡아야 할 대상)뿐이다.
        grown_table_heights::mark_loaded_cell_lines(&mut doc.document);
        doc.document.seal_body_raw_provenance();
        doc.capture_loaded_source_frames_with_storage(storage)
            .map_err(storage_error)?;
        storage.bytes(0).map_err(storage_error)?;
        Ok(doc)
    }

    /// 비표준 lineseg 감지 (#177).
    ///
    /// `reflow_zero_height_paragraphs` 호출 **이전** 상태의 IR을 기준으로 검증한다.
    /// reflow 이후에 호출하면 이미 line_height 가 채워져 감지 불가.
    ///
    /// 감지 규칙:
    /// - 텍스트가 있는데 `line_segs` 가 비어있음 → `LinesegArrayEmpty`
    /// - `line_segs.len() == 1 && line_height == 0` → `LinesegUncomputed`
    /// - `check_textrun_reflow=true` 일 때만: 긴 텍스트 + lineseg 1개 → `LinesegTextRunReflow`
    ///   (HWPX 전용 패턴. HWP3/HWP5/HML에는 확대 적용하지 않음.)
    ///
    /// 표 셀 내부 문단도 재귀 검사한다.
    pub(crate) fn validate_linesegs(
        document: &Document,
        check_textrun_reflow: bool,
    ) -> ValidationReport {
        let mut report = ValidationReport::new();
        for (si, section) in document.sections.iter().enumerate() {
            for (pi, para) in section.paragraphs.iter().enumerate() {
                Self::check_paragraph_linesegs(
                    para,
                    si,
                    pi,
                    None,
                    check_textrun_reflow,
                    &mut report,
                );

                // 표 셀 내부 문단도 재귀 검사
                for (ci, ctrl) in para.controls.iter().enumerate() {
                    if let Control::Table(table) = ctrl {
                        for cell in &table.cells {
                            for (inner_pi, cell_para) in cell.paragraphs.iter().enumerate() {
                                let cell_path = CellPath {
                                    table_ctrl_idx: ci,
                                    row: cell.row,
                                    col: cell.col,
                                    inner_para_idx: inner_pi,
                                };
                                Self::check_paragraph_linesegs(
                                    cell_para,
                                    si,
                                    pi,
                                    Some(cell_path),
                                    check_textrun_reflow,
                                    &mut report,
                                );
                            }
                        }
                    }
                }
            }
        }
        report
    }

    fn check_paragraph_linesegs(
        para: &Paragraph,
        section_idx: usize,
        paragraph_idx: usize,
        cell_path: Option<CellPath>,
        check_textrun_reflow: bool,
        report: &mut ValidationReport,
    ) {
        // 규칙 1: 텍스트가 있는데 lineseg 배열이 비어있음
        if para.line_segs.is_empty() && !para.text.is_empty() {
            report.push(ValidationWarning {
                section_idx,
                paragraph_idx,
                cell_path,
                kind: WarningKind::LinesegArrayEmpty,
            });
            return; // 후속 규칙 건너뜀
        }
        // 규칙 2: 미계산 상태 (기존 needs_line_seg_reflow 와 동일 조건)
        if para.line_segs.len() == 1 && para.line_segs[0].line_height == 0 {
            report.push(ValidationWarning {
                section_idx,
                paragraph_idx,
                cell_path,
                kind: WarningKind::LinesegUncomputed,
            });
            return;
        }
        // 규칙 3: lineseg 1개인데 텍스트가 길고 '\n' 이 없음 — 한컴이 textRun reflow 에
        // 의존하는 패턴 (Discussion #188). HWPX 전용. HWP3/HWP5는 1 line_info → 1 lineseg가
        // 정상이므로 check_textrun_reflow=false 로 호출하면 건너뜀.
        //
        // 휴리스틱 threshold = 40자 (한글 한 줄 ~30자 안팎을 기준으로 보수적).
        const LONG_TEXT_THRESHOLD: usize = 40;
        if check_textrun_reflow
            && para.line_segs.len() == 1
            && !para.text.contains('\n')
            && para.text.chars().count() > LONG_TEXT_THRESHOLD
        {
            report.push(ValidationWarning {
                section_idx,
                paragraph_idx,
                cell_path,
                kind: WarningKind::LinesegTextRunReflow,
            });
        }
    }

    /// [#4813] 손상 입력 DoS 방어 — 저장된 line_seg(줄 배열) 수가 문단의 문자 수를
    /// 크게 초과하는 문단은 line_seg 를 비운다.
    ///
    /// line_seg 하나는 화면상 한 줄이고 한 줄은 문자를 최소 1개 담으므로, 정상
    /// 문서에서는 언제나 `line_segs.len() ≤ 문자 수 + 1` 이다. 손상된 HWP/HWPX 는
    /// 길이·개수 필드 훼손으로 이 배열을 수만 개까지 부풀릴 수 있고(퍼징 실측
    /// `samples/hwp3-sample14.hwp` 10% 바이트 플립본: 한 문단의 line_seg 25,856 개 >
    /// 문자 21,454 개), 그러면 `compose_lines`·layout 이 line_seg 마다 문단 전체
    /// 텍스트를 다시 슬라이싱·배치해 O(line_seg 수 × 문단 길이) 로 폭주한다 —
    /// `info`·`export-text` 가 유한 시간에 끝나지 않는 서비스 거부(DoS)다.
    ///
    /// 이런 배열은 신뢰할 수 없으므로 비운다. 이후 리플로우/합성 경로(`compose_lines`
    /// 의 line_seg 부재 폴백 등)가 문단을 텍스트로부터 정상 재구성한다. 상한을
    /// `문자 수 + 64` 로 넉넉히 잡아 정상 문서(줄바꿈만 있는 문단 포함)는 절대 걸리지
    /// 않으므로 동작이 완전히 동일하다. 포맷 무관 가드다.
    fn drop_corrupt_oversized_linesegs(document: &mut Document) {
        for section in &mut document.sections {
            for para in &mut section.paragraphs {
                let seg_count = para.line_segs.len();
                if seg_count > 64 && seg_count > para.text.chars().count() + 64 {
                    para.line_segs.clear();
                }
            }
        }
    }

    /// 저장 줄이 없는 캡션을 실제 프레임 너비와 원본 글자모양으로 구성한다.
    /// 기존 저장 줄과 컨트롤 호스트는 별도 계약이므로 재조판하지 않는다.
    fn reflow_unstored_caption_paragraphs(
        paragraphs: &mut [crate::model::paragraph::Paragraph],
        styles: &ResolvedStyleSet,
        dpi: f64,
        depth: usize,
    ) {
        use crate::model::control::Control;
        use crate::model::shape::ShapeObject;
        if depth >= 32 {
            return;
        }
        for para in paragraphs {
            for control in &mut para.controls {
                let (caption, frame_width_hu) = match control {
                    Control::Table(table) => (
                        &mut table.caption,
                        crate::renderer::float_placement::signed_hwpunit(table.common.width),
                    ),
                    Control::Picture(picture) => {
                        let (width, _) =
                            crate::renderer::layout::picture_flow_frame_size_hu(picture);
                        (&mut picture.caption, width)
                    }
                    Control::Shape(shape) => {
                        let width =
                            crate::renderer::float_placement::signed_hwpunit(shape.common().width);
                        // 차트·OLE 는 자기 캡션이 없으면 그리기 개체의 캡션을 쓴다(배치와 같은 선택).
                        let caption = match shape.as_mut() {
                            ShapeObject::Line(s) => &mut s.drawing.caption,
                            ShapeObject::Rectangle(s) => &mut s.drawing.caption,
                            ShapeObject::Ellipse(s) => &mut s.drawing.caption,
                            ShapeObject::Arc(s) => &mut s.drawing.caption,
                            ShapeObject::Polygon(s) => &mut s.drawing.caption,
                            ShapeObject::Curve(s) => &mut s.drawing.caption,
                            ShapeObject::Group(s) => &mut s.caption,
                            ShapeObject::Picture(s) => &mut s.caption,
                            ShapeObject::Chart(s) => {
                                if s.caption.is_some() {
                                    &mut s.caption
                                } else {
                                    &mut s.drawing.caption
                                }
                            }
                            ShapeObject::Ole(s) => {
                                if s.caption.is_some() {
                                    &mut s.caption
                                } else {
                                    &mut s.drawing.caption
                                }
                            }
                        };
                        (caption, width)
                    }
                    _ => continue,
                };
                if let Some(caption) = caption {
                    let width_hu = match caption.direction {
                        crate::model::shape::CaptionDirection::Top
                        | crate::model::shape::CaptionDirection::Bottom => frame_width_hu,
                        crate::model::shape::CaptionDirection::Left
                        | crate::model::shape::CaptionDirection::Right => caption.width as i32,
                    };
                    let width = crate::renderer::hwpunit_to_px(width_hu, dpi);
                    for caption_para in &mut caption.paragraphs {
                        if caption_para.line_segs.is_empty()
                            && width > 0.0
                            && caption_para
                                .controls
                                .iter()
                                .all(|c| matches!(c, Control::AutoNumber(_)))
                            && caption_para.char_count > 0
                            && caption_para.char_shapes.iter().any(|shape| {
                                styles
                                    .char_styles
                                    .get(shape.char_shape_id as usize)
                                    .is_some()
                            })
                        {
                            reflow_line_segs(
                                caption_para,
                                ParagraphBox::content_for_style(
                                    width,
                                    styles.para_styles.get(caption_para.para_shape_id as usize),
                                    dpi,
                                ),
                                styles,
                                dpi,
                            );
                        }
                    }
                    Self::reflow_unstored_caption_paragraphs(
                        &mut caption.paragraphs,
                        styles,
                        dpi,
                        depth + 1,
                    );
                }
                if let Control::Table(table) = control {
                    for cell in &mut table.cells {
                        Self::reflow_unstored_caption_paragraphs(
                            &mut cell.paragraphs,
                            styles,
                            dpi,
                            depth + 1,
                        );
                    }
                }
            }
        }
    }

    /// 로드 뒤 호환 세대를 바꾸면 본문 글자의 전진폭도 바뀐다.
    /// 이전 세대의 줄 경계를 새 글꼴 폭에 그대로 적용하지 않는다.
    pub(crate) fn refresh_inline_rows_after_compat_change(&mut self) -> bool {
        self.refresh_opened_rows(|para, styles| {
            para.controls
                .iter()
                .any(|ctrl| matches!(ctrl, Control::Table(_)))
                || crate::renderer::composer::converts_legacy_body_symbol(para, styles)
        })
    }

    /// 글꼴 공급이 바뀌면 옛 기호 때문에 열 때 다시 나눈 줄도 새 폭으로 확인한다.
    /// 표가 든 문단은 조판 투영이 줄을 다시 채우므로 저장한 경계를 그대로 둔다(#6181).
    pub(crate) fn refresh_legacy_symbol_rows_after_font_change(&mut self) -> bool {
        self.refresh_opened_rows(crate::renderer::composer::converts_legacy_body_symbol)
    }

    fn refresh_opened_rows(
        &mut self,
        reopens: impl Fn(&Paragraph, &ResolvedStyleSet) -> bool,
    ) -> bool {
        let profile = self.document.layout_profile();
        if profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
        {
            return false;
        }
        let mut changed = false;
        for section in &mut self.document.sections {
            if section.section_def.cell_grid().is_some() {
                continue;
            }
            let mut columns = crate::model::page::ColumnDef::default();
            for para in &mut section.paragraphs {
                for control in &para.controls {
                    if let Control::ColumnDef(def) = control {
                        columns = def.clone();
                    }
                }
                if columns.column_count > 1
                    || para.line_segs.len() < 2
                    || !reopens(para, &self.styles)
                {
                    continue;
                }
                let layout = PageLayoutInfo::from_page_def(
                    &section.section_def.page_def,
                    &columns,
                    self.dpi,
                );
                let width = layout
                    .column_areas
                    .first()
                    .map_or(layout.body_area.width, |c| c.width);
                let frame = ParagraphBox::body_for_style(
                    width,
                    self.styles.para_styles.get(para.para_shape_id as usize),
                    self.dpi,
                );
                changed |= crate::renderer::composer::refresh_inline_table_row_boundaries(
                    para,
                    &frame,
                    &self.styles,
                    self.dpi,
                );
            }
        }
        changed
    }

    /// lineSegArray가 없는(line_height=0) 문단에 대해 합성 LineSeg를 생성한다.
    ///
    /// HWPX 파일에서 `<hp:lineSegArray>`가 누락된 문단은 모든 LineSeg 필드가 0으로
    /// 설정되어 줄바꿈·문단 높이 계산이 불가능하다. 이 함수는 문서 로드 직후
    /// CharPr/ParaPr 기반으로 올바른 line_height/line_spacing을 계산한다.
    /// 본문 문단뿐 아니라 표 셀 내부 문단도 처리한다.
    /// `include_empty`: 빈 `line_segs` 도 합성 대상으로 포함 (HWPX 전용 — #1380).
    /// `include_cell_empty`: [#2195] HWP5 native 확장 — 셀 내부의 **컨트롤 없는
    /// 순수 빈 문단**만 CharPr 크기 기반 줄박스 합성(86712 1pt 빈 문단 오라클).
    /// 본문 문단·셀 텍스트 문단·컨트롤 호스트 문단은 각각 em 폴백(#2070 축3)·
    /// composer recompose·typeset 표 줄 계산이 담당하므로 제외한다(stage68).
    fn reflow_zero_height_paragraphs(
        document: &mut Document,
        styles: &ResolvedStyleSet,
        dpi: f64,
        include_empty: bool,
        include_cell_empty: bool,
    ) {
        use crate::model::control::Control;

        let profile = document.layout_profile();
        let source_table_frames = !profile.session_edited()
            && (profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout());
        let is_hwp3_variant = document.is_hwp3_variant;
        let check_cell_text_height = include_empty && document.layout_profile().hwpx_container();
        let source_doc_info = &document.doc_info;
        for section in &mut document.sections {
            // [#4898] 이 구역의 저장 lineseg 가 배치 권위를 갖는지 먼저 판정한다 —
            // 권위가 있으면 0높이 lineseg(한컴이 접어 둔 숨은 블록)를 재조판하지 않는다.
            let section_sized = Self::section_has_sized_lineseg(section);
            let unpositioned_body = include_empty
                && super::source_line_ladder::body_ladder_is_unpositioned(&section.paragraphs);
            let retain_declared_equation_frames = (include_empty || profile.hwp5_container())
                && !profile.session_edited()
                && ((unpositioned_body
                    && super::source_line_ladder::body_ladder_has_original_source(
                        &section.paragraphs,
                    ))
                    || section
                        .paragraphs
                        .iter()
                        .all(|para| para.line_segs.is_empty()));
            let page_def = &section.section_def.page_def;
            let column_def = Self::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);

            // 합성/캐시 보정 전에 원본 TAC 상자가 소유한 내부 쪽 경계를 고정한다.
            let body_height_hu = (layout.body_area.height * 7200.0 / dpi).round() as i32;
            let source_tac_frames: Vec<_> = section
                .paragraphs
                .iter()
                .map(|para| {
                    source_table_frames
                        .then(|| {
                            crate::renderer::stored_control_frame::following_first_tac_frame(
                                para,
                                body_height_hu,
                            )
                        })
                        .flatten()
                })
                .collect();

            // 원고지 구역: 저장 줄이 없어 새로 짠 글 문단은 칸 수로 다시 나눈다.
            let cell_grid = section.section_def.cell_grid();
            let mut changed_body_lines = vec![false; section.paragraphs.len()];
            // [Issue #1920] vpos 재계산(아래) 시 저장 vpos 의 새 쪽 시작 신호를 보존하기
            // 위해, 이번 패스에서 LINE_SEG 가 합성(reflow)된 문단 — 저장 vpos 신뢰 불가 —
            // 을 기록한다.
            let mut reflowed_paras: std::collections::HashSet<usize> =
                std::collections::HashSet::new();
            let section_has_beside_text_object =
                Self::section_has_beside_text_object(&section.paragraphs);
            // 문단마다 적용되는 단 정의가 한 단일 때만 그 본문 폭을 문단 상자의 기준으로 쓴다.
            // 여러 단이면 문단이 놓일 단(과 그 폭)은 쪽 나눔 뒤에야 정해진다.
            let single_column_widths: Vec<Option<f64>> = {
                let mut column_def = crate::model::page::ColumnDef::default();
                section
                    .paragraphs
                    .iter()
                    .map(|para| {
                        for control in &para.controls {
                            if let Control::ColumnDef(definition) = control {
                                column_def = definition.clone();
                            }
                        }
                        (column_def.column_count <= 1).then(|| {
                            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, dpi);
                            layout
                                .column_areas
                                .first()
                                .map(|area| area.width)
                                .unwrap_or(layout.body_area.width)
                        })
                    })
                    .collect()
            };
            // 앞 문단이 저장한 흐름의 끝(마지막 줄의 줄간격과 아래 간격 포함).
            let stored_flow_ends: Vec<i32> = section
                .paragraphs
                .iter()
                .map(|para| {
                    let after = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map_or(0, |style| {
                            crate::renderer::px_to_hwpunit(style.spacing_after, dpi)
                        });
                    para.line_segs.last().map_or(0, |line| {
                        line.vertical_pos
                            .saturating_add(line.line_height)
                            .saturating_add(line.line_spacing)
                            .saturating_add(after)
                    })
                })
                .collect();
            // 문단이 저장한 첫 줄 위의 자리(위 간격 제외). 앞 문단의 흐름이 끝난 곳이다.
            let stored_flow_starts: Vec<Option<i32>> = section
                .paragraphs
                .iter()
                .map(|para| {
                    let before = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map_or(0, |style| {
                            crate::renderer::px_to_hwpunit(style.spacing_before, dpi)
                        });
                    para.line_segs
                        .first()
                        .map(|line| line.vertical_pos.saturating_sub(before))
                })
                .collect();
            // 바로 뒤 문단의 단 정의가 단 구역을 닫는가.
            let closes_column_zone: Vec<bool> = (1..=section.paragraphs.len())
                .map(|next| {
                    section.paragraphs.get(next).is_some_and(|para| {
                        use crate::model::paragraph::ColumnBreakType;
                        matches!(
                            para.column_type,
                            ColumnBreakType::Column | ColumnBreakType::MultiColumn
                        ) && para
                            .controls
                            .iter()
                            .any(|control| matches!(control, Control::ColumnDef(_)))
                    })
                })
                .collect();
            // 새로 나눈 개체 줄 가운데 다음 쪽 맨 위에서 다시 시작하는 줄: 문단 → 줄 번호.
            let mut object_row_restarts = std::collections::HashMap::new();
            let mut after_unstored_table = false;
            for (pi, para) in section.paragraphs.iter_mut().enumerate() {
                if retain_declared_equation_frames {
                    super::source_line_ladder::retain_declared_equation_frames(
                        para,
                        profile.hwp5_container(),
                    );
                }
                if unpositioned_body {
                    // 미계산 원점의 캐시를 일부만 재사용하면 낡은 높이·간격이 새
                    // vpos 체인에 섞인다. 원본 파일은 보존하고 본문 캐시만 무효화한다.
                    para.replace_line_segs(Vec::new());
                }
                // 본문 문단 reflow
                // [#2195 stage68] 본문 텍스트 NO_LS 확장(stage1)은 기각 — 후속 축
                // (전각 폴백·pad 규칙·스트레치·after_for_fit)이 게이트 정합을 대체했고,
                // 본문 합성 lineseg 는 흐름 소비를 문단당 ~2.7px 팽창시켜 sijang
                // 밀도 핀 -5쪽(302 vs 307, #2070v2)만 남기는 잉여 축으로 판정.
                // 본문 NO_LS 텍스트 문단의 실폭 래핑은 composer recompose 가 담당한다.
                // 원고지 구역의 글 문단은 저장 줄이 없으면(HWP5 계보 HWPX는 줄 없이 저장한다) 칸으로 짓는다.
                let unlined_grid_paragraph = cell_grid.is_some()
                    && (para.line_segs.is_empty()
                        || (para.line_segs.len() == 1
                            && para.line_segs[0].is_missing_lineseg_placeholder()))
                    && crate::renderer::cell_grid::shape_takes_grid(
                        para,
                        &source_doc_info.para_shapes,
                    );
                // An HWP5 export omits temporary lines but writes a distinct
                // placeholder for paragraphs that actually had no lines.
                // Rebuild omitted body rows for paper-anchored wrap shapes so
                // pagination can place them at the text anchor's page.
                let unlined_paper_shape_host = profile.hwp5_origin_hwpx()
                    && !profile.hwp3_layout()
                    && para.line_segs.is_empty()
                    && !para.text.trim().is_empty()
                    && para
                        .controls
                        .iter()
                        .any(|control| matches!(control, Control::Shape(_)))
                    && para.controls.iter().all(|control| match control {
                        Control::Shape(shape) => {
                            crate::renderer::composer::control_is_square_float_object(control)
                                && shape.common().vert_rel_to
                                    == crate::model::shape::VertRelTo::Paper
                                && crate::renderer::composer::shape_caption_for_layout(shape)
                                    .is_none()
                        }
                        Control::SectionDef(_) | Control::ColumnDef(_) => true,
                        _ => false,
                    });
                let current_single_column =
                    single_column_widths[pi].is_some_and(|width| (width - col_width).abs() < 0.5);
                // 문서 #523: 글자 없이 글자처럼 취급한 개체만 여럿 든 문단에 저장 줄이 없고
                // 개체 폭의 합이 줄 폭을 넘으면, 한/글은 개체마다 줄을 나눠 쪽 끝에서
                // 뒤 줄만 다음 쪽으로 넘긴다. 한 줄로 두면 뒤 개체가 본문 밖에 겹친다.
                let unlined_object_rows = (profile.hwp5_container() || profile.hwp5_origin_hwpx())
                    && !profile.hwp3_layout()
                    && !profile.session_edited()
                    && current_single_column
                    && Self::unlined_inline_objects_need_rows(
                        para,
                        styles,
                        ParagraphBox::body_for_style(
                            col_width,
                            styles.para_styles.get(para.para_shape_id as usize),
                            dpi,
                        )
                        .effective(),
                        dpi,
                    );
                // #11139 줄 기록이 없는 자리차지 표를 넣으면 그 뒤의 본문도 새 좌표로
                // 쌓인다. 옛 글자 크기로 만든 단일 줄만 셀과 같은 기준으로 다시 잰다.
                // 표에 딸린 빈 문단을 지나 정상 저장 줄이나 다른 개체를 만나면 멈춘다.
                if include_empty
                    && !profile.session_edited()
                    && current_single_column
                    && cell_grid.is_none()
                {
                    if after_unstored_table
                        && Self::stored_plain_line_has_stale_text_height(para, source_doc_info)
                    {
                        para.replace_line_segs(Vec::new());
                    } else if !para.line_segs.is_empty() || !para.text.trim().is_empty() {
                        after_unstored_table = false;
                    } else if !para.controls.is_empty() {
                        after_unstored_table = matches!(para.controls.as_slice(), [Control::Table(table)]
                            if crate::renderer::float_placement::is_para_topbottom_float(&table.common));
                    }
                } else {
                    after_unstored_table = false;
                }
                let stored_for_other_width = !section_has_beside_text_object
                        && !profile.session_edited()
                        // 다시 나누는 상자(`col_width`)가 이 문단의 실제 한 단 폭일 때만 판정한다.
                        && current_single_column
                        && Self::stored_lines_use_other_body_width(
                            para,
                            styles.para_styles.get(para.para_shape_id as usize),
                            col_width,
                            dpi,
                        )
                        && {
                            // 다른 본문 폭에서 짠 저장 줄을 현재 상자로 다시 나눠 본다. 나눔이 같으면
                            // 저장 줄(세로 치수·쪽 경계 포함)이 현재 배치에도 그대로 유효하다.
                            let mut trial = para.clone();
                            trial.replace_line_segs(Vec::new());
                            let paragraph_box = ParagraphBox::body_for_style(
                                col_width,
                                styles.para_styles.get(para.para_shape_id as usize),
                                dpi,
                            );
                            if section_sized {
                                reflow_line_segs_in_stored_section(
                                    &mut trial,
                                    paragraph_box,
                                    styles,
                                    dpi,
                                );
                            } else {
                                reflow_line_segs(&mut trial, paragraph_box, styles, dpi);
                            }
                            trial.line_segs.len() != para.line_segs.len()
                                || trial.line_segs.iter().zip(&para.line_segs).any(
                                    |(rebuilt, stored)| rebuilt.text_start != stored.text_start,
                                )
                        };
                let para_style = styles.para_styles.get(para.para_shape_id as usize);
                let paragraph_box = ParagraphBox::body_for_style(col_width, para_style, dpi);
                // 글자처럼 취급한 표가 든 문단의 줄을 새로 만들면 그 전의 줄 기록을 남긴다.
                let mut lines_before_rebuild = None;
                if source_table_frames
                    && current_single_column
                    && !stored_for_other_width
                    && cell_grid.is_none()
                    && (crate::renderer::composer::reflow_overfull_leading_inline_shape(
                        para,
                        &paragraph_box,
                        styles,
                        dpi,
                    ) || crate::renderer::composer::reflow_overfull_terminal_inline_shape(
                        para,
                        &paragraph_box,
                        styles,
                        dpi,
                    ) || crate::renderer::composer::reflow_overfull_terminal_inline_table(
                        para,
                        &paragraph_box,
                        styles,
                        dpi,
                    ))
                {
                    changed_body_lines[pi] = true;
                    reflowed_paras.insert(pi);
                } else if unlined_grid_paragraph
                    || unlined_paper_shape_host
                    || unlined_object_rows
                    || stored_for_other_width
                    || Self::needs_line_seg_reflow_in_scope(
                        para,
                        include_empty,
                        section_sized || styles.declares_zero_height_lines(para.para_shape_id),
                    )
                {
                    if stored_for_other_width || unlined_object_rows {
                        // 줄 나눔·쪽 경계가 모두 옛 폭의 것이므로 저장 줄을 버린다.
                        para.replace_line_segs(Vec::new());
                    }
                    if cell_grid.is_none()
                        && para.controls.iter().any(|control| {
                            matches!(control, Control::Table(table) if table.common.treat_as_char)
                        })
                    {
                        lines_before_rebuild = Some(para.line_segs.clone());
                    }
                    // 본문: 열 상자를 그대로 넘긴다 — 렌더가 깎는 상자와 같아야 한다.
                    // 개체 여백은 공통으로 계상하고, 저장 구역의 간격 호환은 전용 진입점에 둔다.
                    if section_sized {
                        reflow_line_segs_in_stored_section(para, paragraph_box, styles, dpi);
                    } else {
                        reflow_line_segs(para, paragraph_box, styles, dpi);
                    }
                    if let (Some(grid), Some(style)) = (cell_grid, para_style) {
                        if crate::renderer::cell_grid::paragraph_takes_grid(
                            para,
                            &source_doc_info.para_shapes,
                        ) {
                            crate::renderer::cell_grid::rebreak_paragraph(
                                para,
                                grid,
                                crate::renderer::px_to_hwpunit(
                                    col_width - style.margin_left - style.margin_right,
                                    dpi,
                                ),
                                crate::renderer::px_to_hwpunit(style.indent, dpi),
                                styles,
                                dpi,
                            );
                        }
                    }
                    changed_body_lines[pi] |= !unlined_object_rows;
                    reflowed_paras.insert(pi);
                } else if source_table_frames
                    && current_single_column
                    && cell_grid.is_none()
                    && (para
                        .controls
                        .iter()
                        .any(|control| matches!(control, Control::Table(_)))
                        || crate::renderer::composer::converts_legacy_body_symbol(para, styles))
                {
                    // 글머리 도형 문단은 굵은 휴먼명조가 좁아진 경우에만 조판 투영에서 다시 구한다.
                    // 그 밖의 도형 문단은 저장한 줄 경계가 정본이다(문서 #268 20쪽).
                    // 가로 경계만 바뀌면 같은 쪽의 저장 세로 원점을 다시 계산하지 않는다.
                    crate::renderer::composer::refresh_inline_table_row_boundaries(
                        para,
                        &paragraph_box,
                        styles,
                        dpi,
                    );
                }

                styles.settle_zero_height_line(para, closes_column_zone[pi]);

                // HWPX: TAC 표가 있는 문단의 LINE_SEG lh 보정
                // HWPX에서 linesegarray가 없으면 기본 lh=100이 생성되지만,
                // HWP에서는 TAC 표 높이가 lh에 포함됨 → HWPX에서도 동일하게 확대
                {
                    let mut max_tac_h: i32 = 0;
                    for ctrl in para.controls.iter() {
                        if let Control::Table(t) = ctrl {
                            if t.common.treat_as_char
                                && t.raw_ctrl_data.is_empty()
                                && t.common.height > 0
                            {
                                max_tac_h = max_tac_h.max(t.common.height as i32);
                            }
                        }
                    }
                    if max_tac_h > 0
                        && !matches!(
                            para.line_segs.as_slice(),
                            [seg] if seg.is_missing_lineseg_placeholder()
                        )
                    {
                        // [Task #1068] 이미 표 높이를 담은 LINE_SEG 가 있으면(한컴이
                        // 저장한 실제 linesegarray 보유 — 표 줄 seg 의 vertsize 가 표
                        // 높이) 보정 불필요. 무조건 first_mut() 을 확대하면 표가 두 번째
                        // 이후 줄에 있는 문단(제목줄 + 표줄)의 제목줄 lh 까지 표 높이로
                        // 오염되어, 렌더러의 lh 기반 표 줄 탐지(place_table_with_text)가
                        // 첫 줄을 오매칭 → 표 줄 이중 그리기 overflow (#1068 제안요청서
                        // para 567: 제목줄 vertsize=2200 → 63234 오염, 839px overflow).
                        // linesegarray 가 없어 기본 lh=100 단일 seg 만 있는 경우에만
                        // 첫 seg 를 표 높이로 확대한다.
                        // HWP5-origin HWPX export marker 는 "원본 LineSeg 부재"를 보존하기
                        // 위한 임시 표식이므로 여기서 표 높이로 오염시키면 안 된다.
                        // 이 marker 는 reflow gate 후 clear_missing_lineseg_placeholders 에서
                        // 제거되어 HWP5 원본과 같은 line_segs.is_empty() 경로를 타야 한다.
                        let already_covered =
                            para.line_segs.iter().any(|s| s.line_height >= max_tac_h);
                        if !already_covered {
                            if let Some(seg) = para.line_segs.first_mut() {
                                // 주석 계약: linesegarray 가 없어 기본 lh=100 단일
                                // seg 만 있는 경우에만 확대한다. HWP3 빈 셀 문단은
                                // 저장 vertsize=1000 을 갖는데 (#5184
                                // hwp3-empty-cell), 여기까지 확대하면 HWPX 재파싱
                                // IR 이 표 높이(23476/29096)로 바뀐다.
                                if seg.line_height > 0
                                    && seg.line_height <= 100
                                    && seg.line_height < max_tac_h
                                {
                                    seg.line_height = max_tac_h;
                                    changed_body_lines[pi] = true;
                                }
                            }
                        }
                    }
                }

                // 표 셀 내부 문단 reflow
                for ctrl in &mut para.controls {
                    if let Control::Table(ref mut table) = ctrl {
                        let is_rowbreak_table = matches!(
                            table.layout_page_break(),
                            crate::model::table::TablePageBreak::RowBreak
                        );
                        let owner_widths = table.paragraph_frame_owner_widths();
                        let table_padding = table.padding;
                        for (cell, owner_width) in table.cells.iter_mut().zip(owner_widths) {
                            let Some(cell_inner_width) = cell_line_frame::inline_extent_px(
                                cell,
                                owner_width,
                                &table_padding,
                                dpi,
                            ) else {
                                continue;
                            };
                            // [#2195/#2146] 사선(대각선) 셀의 빈 문단은 코너 라벨의
                            // 짝 — 한글은 흐름 배치하지 않으므로 합성 제외 (21761835
                            // r0 라벨 셀 선언 52.4px 유지, 합성 시 +2.4 팽창).
                            let bf_has_diagonal = |bf_id: u16| {
                                bf_id != 0
                                    && styles
                                        .border_styles
                                        .get((bf_id as usize).saturating_sub(1))
                                        .is_some_and(
                                            crate::renderer::layout::border_style_has_diagonal,
                                        )
                            };
                            let cell_diagonal = bf_has_diagonal(cell.border_fill_id)
                                || table.zones.iter().any(|z| {
                                    z.start_row <= cell.row
                                        && cell.row <= z.end_row
                                        && z.start_col <= cell.col
                                        && cell.col <= z.end_col
                                        && bf_has_diagonal(z.border_fill_id)
                                });
                            for cell_para in &mut cell.paragraphs {
                                // [#2195] 셀 NO_LS 확장은 **컨트롤 없는 순수 빈 문단**
                                // 한정 — CharPr 크기 기반 줄박스 합성(86712 1pt 빈
                                // 문단 오라클). 텍스트 셀 문단은 렌더러 recompose,
                                // 컨트롤(중첩 표 등) 호스트 문단은 typeset 표 줄
                                // 계산이 담당한다 — 합성 시 중첩 표 높이와 이중
                                // 계상(80168 pi=1243 행6 264→467px, 158 회귀).
                                // 단 정의처럼 크기 없는 컨트롤만 든 빈 문단은 순수 빈
                                // 문단과 같이 합성한다. 줄 없이 두면 칸 높이 계산이 그
                                // 문단을 400HU 로 세어 행이 줄 하나만큼 짧아진다.
                                let inc = include_empty
                                    || (include_cell_empty
                                        && Self::cell_paragraph_is_sizeless_empty(cell_para)
                                        && !cell_diagonal);
                                // [#4898] 본문과 셀은 같은 구역의 저장 lineseg
                                // 좌표계를 공유한다. 셀만 구역 권위를 무시하면 한컴이
                                // 0 높이로 접어 둔 셀 내부 블록을 다시 조판해 표 높이와
                                // 뒤쪽 페이지가 변한다.
                                // 일반 글자 크기를 초과하는 옛 글자 높이는 현재 캐시가 아니다.
                                // 같은 내용 상자에서 한 번 재구성해 측정과 paint에 공유한다.
                                if check_cell_text_height
                                    && Self::stored_plain_line_has_stale_text_height(
                                        cell_para,
                                        source_doc_info,
                                    )
                                {
                                    cell_para.replace_line_segs(Vec::new());
                                }
                                let short_picture_row = !profile.session_edited()
                                    && !profile.hwp3_layout()
                                    && !cell_diagonal
                                    && cell.text_direction == 0
                                    && Self::stored_cell_picture_line_is_too_short(cell_para);
                                let stale_equation_split = !profile.session_edited()
                                    && !profile.hwp3_layout()
                                    && cell.text_direction == 0
                                    && Self::stored_equation_split_is_stale(cell_para);
                                if short_picture_row
                                    || stale_equation_split
                                    || Self::needs_line_seg_reflow_in_scope(
                                        cell_para,
                                        inc,
                                        section_sized,
                                    )
                                {
                                    // 셀 내용 상자 — 열이 없으므로 원점은 셀 왼쪽
                                    // 끝이고 기하 피치를 적용하지 않는다. 스냅하면
                                    // 표 소유자가 이미 확정한 셀 폭을 흔든다.
                                    // [#7407] 칸 내용 상자도 본문과 같은 문단 여백 계약을 쓴다.
                                    let frame = ParagraphBox::content_for_style(
                                        cell_inner_width,
                                        styles.para_styles.get(cell_para.para_shape_id as usize),
                                        dpi,
                                    )
                                    .with_line_wrap_squeeze(
                                        cell.line_wrap
                                            == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                                    );
                                    if !short_picture_row
                                        || !Self::reflow_terminal_cell_picture(
                                            cell_para, &frame, styles, dpi,
                                        )
                                    {
                                        reflow_line_segs(cell_para, frame, styles, dpi);
                                    }
                                }
                                if include_cell_empty && !include_empty {
                                    Self::reflow_nested_native_empty_cell_paragraphs(
                                        cell_para,
                                        styles,
                                        dpi,
                                        section_sized,
                                    );
                                }
                            }
                            if include_empty && is_rowbreak_table {
                                Self::fit_hwpx_rowbreak_synthetic_cell_lines(cell, styles, dpi);
                            }
                        }
                    }
                }

                // 위에서 새로 만든 본문 줄은 칸의 빈 문단에 줄이 생기기 전의 표 높이를 실었다.
                // 칸 줄이 채워져 표가 자랐을 수 있으므로 그 문단만 같은 출발점에서 다시 짠다.
                if let Some(lines) = lines_before_rebuild {
                    para.line_segs = lines;
                    let paragraph_box = ParagraphBox::body_for_style(col_width, para_style, dpi);
                    if section_sized {
                        reflow_line_segs_in_stored_section(para, paragraph_box, styles, dpi);
                    } else {
                        reflow_line_segs(para, paragraph_box, styles, dpi);
                    }
                }
                if unlined_object_rows {
                    // 뒤 문단은 이 개체 줄 아래의 자리를 이미 저장했다. 사다리를 다시 세우면
                    // 저장된 쪽 되감김과 문단 간격이 사라지므로 이 문단의 줄만 자리를 정한다.
                    let before = para_style.map_or(0, |style| {
                        crate::renderer::px_to_hwpunit(style.spacing_before, dpi)
                    });
                    let origin = pi
                        .checked_sub(1)
                        .map_or(0, |previous| stored_flow_ends[previous])
                        .saturating_add(before);
                    let after = para_style.map_or(0, |style| {
                        crate::renderer::px_to_hwpunit(style.spacing_after, dpi)
                    });
                    let end = stored_flow_starts
                        .get(pi + 1)
                        .copied()
                        .flatten()
                        .map(|start| start.saturating_sub(after));
                    if let Some(row) =
                        Self::stack_object_rows(&mut para.line_segs, origin, end, body_height_hu)
                    {
                        object_row_restarts.insert(pi, row);
                    }
                }
            }

            let body_line_seg_changed = changed_body_lines.contains(&true);
            if let (Some(grid), true) = (cell_grid, body_line_seg_changed) {
                crate::renderer::cell_grid::fit_section_spacing(
                    &mut section.paragraphs,
                    &source_doc_info.para_shapes,
                    grid,
                );
            }

            // HWPX: LINE_SEG를 실제로 합성/보정한 경우에만 문단 간 vpos를 재계산한다.
            //
            // 명시적인 lineSegArray가 이미 계산 완료 상태인 문서는 source의 vertpos를 보존해야 한다.
            // 비-TAC TopAndBottom 표/그림이 있다는 이유만으로 section vpos를 다시 계산하면, 한컴이
            // 저장한 HWPX의 vertpos까지 덮어써 page sequence가 어긋난다 (#949 Stage 32).
            if body_line_seg_changed {
                if profile.hwpx_stored_layout() && !profile.session_edited() && cell_grid.is_none()
                {
                    stored_body_frames::include_dependent_page_frames(
                        &section.paragraphs,
                        body_height_hu,
                        &mut changed_body_lines,
                    );
                } else {
                    changed_body_lines.fill(true);
                }
                let mut running_vpos: i32 = 0;
                // [Issue #1920] 직전까지 본 "원본(비합성) lineseg 보유 문단"의 마지막 저장
                // vpos. 결재문서류 생성기는 새 쪽 시작 문단(발신명의 틀 host)에 vpos=0 을
                // 저장하는데, 이 재계산이 연속 좌표로 덮어쓰면 typeset 의 vpos-reset 쪽나눔
                // (#321, paragraph_saved_vpos_reset_starts_new_page_after)이 무력화되어
                // 한글이 다음 쪽에 두는 틀이 이전 쪽에 흡수된다(36417450 pi8, 1쪽 vs 2쪽).
                // 원본 first vpos=0 + 직전 저장 vpos>5000(동일 임계) + 쪽 하단 고정 틀
                // (vert=쪽·valign=Bottom, 발신명의 서명란·직인 틀) host 문단에서만
                // running_vpos 를 0 으로 되돌려 리셋 신호를 재계산 좌표계에 보존한다.
                // 틀 host 한정인 이유: 일반 문단의 mid-doc vpos=0 은 생성기 노이즈일 수
                // 있어(task1749 pi2/47) 전면 보존 시 무관 문서의 배치가 흔들린다.
                // wrap 은 불문 — 자리차지(발신명의)와 글뒤로(직인 도장, 36408321 pi12)
                // 모두 같은 새 쪽 시그니처다.
                let mut prev_stored_last_vpos: i32 = 0;
                // [#2279 성분②] 원본(비합성) 문단의 저장 (first vpos, last end)
                // 스냅샷 — TopAndBottom 개체 host 의 저장 관례(개체-선행 vs
                // lh-포함)를 lead = host_first − prev_last_end 로 판별하기 위한
                // 사전 수집 (재구성 루프가 vpos 를 덮어쓰기 전).
                // 문단마다 바로 앞 문단의 자리차지 표가 파일 좌표에서 끝나는 자리.
                let previous_float_band_bottoms: Vec<Option<i32>> = (0..section.paragraphs.len())
                    .map(|index| {
                        crate::renderer::stored_float_anchor::float_table_band_bottom(
                            section.paragraphs.get(index.checked_sub(1)?)?,
                        )
                    })
                    .collect();
                let orig_span: Vec<Option<(i32, i32)>> = section
                    .paragraphs
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        if reflowed_paras.contains(&i) {
                            return None;
                        }
                        let first = p.line_segs.first()?;
                        let last = p.line_segs.last()?;
                        let synthetic = |s: &crate::model::paragraph::LineSeg| {
                            s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                != 0
                        };
                        if synthetic(first) || synthetic(last) {
                            return None;
                        }
                        Some((
                            first.vertical_pos,
                            last.vertical_pos + last.line_height + last.line_spacing,
                        ))
                    })
                    .collect();
                // 번호·책갈피 등의 표지와 비자리차지 부동 개체는 호스트의
                // 저장 글줄을 없애지 않는다. 폭·높이 소유는 기존 공통 분류를 따른다.
                // 자리차지 개체·각주 슬롯은 제외하고 별도 머리말/꼬리말의 부모 표지는 보존한다.
                let has_only_text_controls =
                    |para: &Paragraph| crate::renderer::empty_host_controls_are_flow_neutral(para);
                // 합성 텍스트 줄의 전진에는 문단 앞뒤 간격도 한 번씩 포함된다.
                // 물리 개체의 별도 높이는 이 텍스트 브리지로 추측하지 않는다.
                let reflowed_text_advances: Vec<Option<i32>> = section
                    .paragraphs
                    .iter()
                    .enumerate()
                    .map(|(i, para)| {
                        if !reflowed_paras.contains(&i)
                            || !para
                                .controls
                                .iter()
                                .all(crate::renderer::control_is_body_flow_neutral_marker)
                        {
                            return None;
                        }
                        let style = styles.para_styles.get(para.para_shape_id as usize);
                        let outer = style.map_or(0, |style| {
                            ((style.spacing_before + style.spacing_after) * 7200.0 / dpi).round()
                                as i32
                        });
                        Some(para.line_segs.iter().fold(outer, |advance, line| {
                            advance
                                .saturating_add(line.line_height)
                                .saturating_add(line.line_spacing)
                        }))
                    })
                    .collect();
                // 재구성 전에 실제 글줄 끝과 다음 줄 전진 끝을 함께 고정한다.
                let orig_plain_tail: Vec<Option<(i32, i32)>> = section
                    .paragraphs
                    .iter()
                    .enumerate()
                    .map(|(i, para)| {
                        if reflowed_paras.contains(&i)
                            || para.stored_text_partition_dirty
                            || para.line_segs.iter().any(|line| {
                                line.tag
                                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    != 0
                            })
                        {
                            return None;
                        }
                        // 표 하나가 저장 줄을 차지하고, 남은 자리에 다음 문단의 첫 줄이 들어가지
                        // 않는 경우다. 그 뒤의 0은 다음 쪽의 원점이다. 자리가 남으면 0만으로
                        // 쪽을 나누지 않는다.
                        let next_line = section
                            .paragraphs
                            .get(i + 1)
                            .and_then(|next| next.line_segs.first())
                            .filter(|line| line.vertical_pos == 0)
                            .map_or(0, |line| line.line_height.max(0));
                        let table_fills_page = stored_body_frames::owns_saved_object_line(para)
                            && para
                                .controls
                                .iter()
                                .any(|control| matches!(control, Control::Table(_)))
                            && para.line_segs.last().is_some_and(|line| {
                                line.vertical_pos
                                    .saturating_add(line.line_height)
                                    .saturating_add(line.line_spacing.max(0))
                                    .saturating_add(next_line)
                                    > body_height_hu
                            });
                        if !has_only_text_controls(para) && !table_fills_page {
                            return source_table_frames
                                .then(|| stored_table_tail::source_frame_tail(para))
                                .flatten();
                        }
                        let last = para.line_segs.last()?;
                        let painted_end = last.vertical_pos.saturating_add(last.line_height);
                        Some((
                            painted_end,
                            painted_end.saturating_add(last.line_spacing.max(0)),
                        ))
                    })
                    .collect();
                // 원본 줄 사이의 빈 물리 공간도 저장 조판의 일부다. 합성 줄을
                // 끼워 넣더라도 뒤의 원본 앵커가 확보한 공간을 삭제하지 않는다.
                // 합성 내용이 자랐으면 이미 소비한 끝점을 유지하여 되감지 않는다.
                let mut source_anchor_end: Option<(i32, i32)> = None;
                // [#7824] 앞 문단(줄 보유)의 아래 간격(HWPUNIT). 재구성 사다리는 줄 전진만
                // 쌓으므로, 저장 좌표가 원점을 정하지 않은 문단 경계에서는 편집 경로
                // (`recalculate_section_vpos`)와 같은 문단 간격 `앞 아래 + 뒤 위` 를 더한다.
                let mut previous_spacing_after_hu: Option<(i32, bool)> = None;
                // 문단 기준 위아래 배치 개체가 아직 밀지 않은 띠: (띠 위끝, 띠 아래끝,
                // 저장 좌표계의 띠 아래끝). 한컴은 개체의 세로 띠와 겹치는 줄만 띠 아래로
                // 보낸다. 오프셋만큼 아래에 놓인 개체 위 빈 공간에 들어가는 후속 줄은
                // 제자리에 두되, 한컴이 띠 아래에 저장한 줄은 저장대로 띠 아래에 둔다.
                let mut pending_float_band: Option<(i32, i32, Option<i32>)> = None;

                // 앞 문단의 뒤 여백도 다음 개체의 저장 경계를 소유할 수 있다.
                let orig_spacing_after_hu: Vec<i32> = section
                    .paragraphs
                    .iter()
                    .map(|para| {
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map(|ps| (ps.spacing_after * 7200.0 / dpi).round() as i32)
                            .unwrap_or(0)
                    })
                    .collect();
                let mut previous_table = None;
                let mut skipped_frame = false;
                for (pi, para) in section.paragraphs.iter_mut().enumerate() {
                    let was_reflowed = reflowed_paras.contains(&pi);
                    // [#5847] 구역에 원본 쪽 좌표와 합성 줄이 섞이면 저장기는 원본
                    // 좌표의 출처를 확인한다. 이번에 재계산하지 않는 독립 쪽에도
                    // 출처를 기록해 유효한 캐시가 저장에서 빠지지 않도록 한다.
                    if !was_reflowed
                        && para.source_line_seg_vertical_pos.is_none()
                        && !para.line_segs.is_empty()
                        && para.line_segs.iter().all(|s| {
                            s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                    {
                        para.source_line_seg_vertical_pos =
                            Some(para.line_segs.iter().map(|s| s.vertical_pos).collect());
                    }
                    if !changed_body_lines[pi] {
                        previous_table = None;
                        skipped_frame = true;
                        continue;
                    }
                    if std::mem::take(&mut skipped_frame) {
                        running_vpos = 0;
                        prev_stored_last_vpos = 0;
                        source_anchor_end = None;
                        previous_spacing_after_hu = None;
                        pending_float_band = None;
                    }
                    let text_only_controls = has_only_text_controls(para)
                        || stored_body_frames::inline_graphics_fit_saved_text_line(
                            para,
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0, |style| style.vertical_alignment),
                        );
                    // 개체 높이가 저장 줄 전체에 들어 있으면 높이와 후속 간격의
                    // 소유를 구분한다. 간격 보존이 개체 높이를 다시 더하지 않는다.
                    let saved_object_line =
                        !was_reflowed && stored_body_frames::owns_saved_object_line(para);
                    // 저장 줄이 없는 글자취급 그림의 높이는 재구성 사다리가 이미
                    // 소비한다. 직전 저장 글줄의 앵커를 유지해야 그림 뒤 원본 줄의
                    // 저장 간격과 재구성된 그림 높이 중 큰 쪽을 사용할 수 있다.
                    // 별도 부동 배치나 저장 줄을 지닌 개체는 좌표계가 달라 끊는다.
                    let inline_reflowed_picture = was_reflowed
                        && orig_span[pi].is_none()
                        && !para.controls.is_empty()
                        && para.controls.iter().all(|control| {
                            matches!(control, Control::Picture(picture) if picture.common.treat_as_char)
                        });
                    // 저장된 표 문단의 첫 줄이 앞 본문 끝보다 문단 간격만큼 뒤에 있으면 그 차이는
                    // 원본 간격이다. 현 문단의 개체 때문에 앞 앵커를 먼저 끊으면 이 간격이 재계산에서
                    // 사라진다. 첫 줄 아래에 놓이는 자리차지 개체도 첫 줄을 밀지 않으므로 같다.
                    let hosts_only_inline_tables = para.controls.iter().all(|control| {
                        matches!(control, Control::Table(table) if table.common.treat_as_char)
                    });
                    // 책갈피나 쪽 기준 개체가 함께 달려 있어도 첫 줄의 자리는 달라지지 않는다.
                    let floats_below_text = |control: &Control| {
                        let common = match control {
                            Control::Table(table) => &table.common,
                            Control::Picture(picture) => &picture.common,
                            Control::Shape(shape) => shape.common(),
                            _ => return false,
                        };
                        crate::renderer::float_placement::is_para_topbottom_float(common)
                    };
                    // 글이 없으면 다음 글줄은 저장 간격이 아니라 다시 잰 개체 높이를 따른다.
                    let hosts_only_floats_below_text = !para.text.trim().is_empty()
                        && para.controls.iter().any(floats_below_text)
                        && para.controls.iter().all(|control| {
                            floats_below_text(control)
                                || crate::renderer::float_placement::control_leaves_table_anchor_empty(
                                    control,
                                )
                        });
                    let saved_boundary_spacing = !was_reflowed
                        && orig_span[pi].is_some()
                        && !para.controls.is_empty()
                        && (hosts_only_inline_tables || hosts_only_floats_below_text)
                        && pi
                            .checked_sub(1)
                            .and_then(|prev| {
                                orig_span[prev].map(|span| (span, orig_spacing_after_hu[prev]))
                            })
                            .zip(orig_span[pi])
                            .is_some_and(|(((_, prev_end), after), (first, _))| {
                                let before = styles
                                    .para_styles
                                    .get(para.para_shape_id as usize)
                                    .map(|ps| (ps.spacing_before * 7200.0 / dpi).round() as i32)
                                    .unwrap_or(0);
                                let boundary_spacing = after.saturating_add(before);
                                boundary_spacing > 0
                                    && prev_end > 0
                                    && first <= body_height_hu
                                    && first == prev_end.saturating_add(boundary_spacing)
                            });
                    if !text_only_controls
                        && !saved_object_line
                        && !inline_reflowed_picture
                        && !saved_boundary_spacing
                    {
                        source_anchor_end = None;
                    }
                    let hosts_bottom_fixed_frame = para.controls.iter().any(|c| {
                        matches!(c, Control::Table(t)
                        if !t.common.treat_as_char
                            && matches!(
                                t.common.vert_rel_to,
                                crate::model::shape::VertRelTo::Page
                            )
                            && matches!(
                                t.common.vert_align,
                                crate::model::shape::VertAlign::Bottom
                            ))
                    });
                    let first_source = para.line_segs.first();
                    // 구역의 첫 문단에 붙은 Section 표지는 새 쪽으로 이월할
                    // 이전 문단이 없으므로 저장 양수 vpos의 재기준 근거가 아니다.
                    let source_page_break = pi > 0
                        && !was_reflowed
                        && orig_span[pi].is_some()
                        // 명시적 쪽나눔은 조판기가 처리한다. 양수 프레임 원점만
                        // 위 간격을 담으며, 0은 누적 축의 생성본에서도 쓰인다.
                        && first_source.is_some_and(|line| {
                            line.vertical_pos > 0 && line.vertical_pos < body_height_hu
                        })
                        && matches!(
                            para.column_type,
                            crate::model::paragraph::ColumnBreakType::Page
                                | crate::model::paragraph::ColumnBreakType::Section
                        );
                    // 저장 TAC 줄 전체가 다음 프레임을 소유하고, 직전 끝의 간격까지
                    // 이어서는 본문에 들어가지 않으면 원래 0 원점을 보존한다.
                    // 단순한 생성기 0 좌표나 같은 프레임에 들어가는 표에는 적용하지 않는다.
                    let source_tac_reset = !was_reflowed
                        && crate::renderer::composer::stored_first_tac_line(para)
                            .is_some_and(|line| line.vertical_pos == 0)
                        && pi
                            .checked_sub(1)
                            .and_then(|prev| orig_span[prev])
                            .zip(first_source)
                            .is_some_and(|((_, end), line)| {
                                end > 0 && end.saturating_add(line.line_height) > body_height_hu
                            });
                    // 일반 저장 글줄도 앞 프레임의 실제 끝은 본문 안에 있으나
                    // 다음 글줄을 이어 담을 공간이 없으면 0은 다음 쪽의 원점이다.
                    // 누적 축·개체·합성/편집 줄의 0을 물리 경계로 추측하지 않는다.
                    let source_plain_reset = !was_reflowed
                        && !para.stored_text_partition_dirty
                        && text_only_controls
                        && orig_span[pi].is_some()
                        && orig_plain_tail[pi].is_some()
                        && first_source
                            .is_some_and(|line| line.vertical_pos == 0 && line.line_height > 0)
                        // 이 구역에 앞서 실제 0 원점을 기록한 저장 줄이 있어야
                        // 현재 0을 쪽-상대 프레임 리셋으로 읽을 수 있다. 시작부터
                        // 누적 좌표만 가진 구역은 뒤의 0을 독립 쪽 근거로 삼지 않는다.
                        && orig_span[..pi]
                            .iter()
                            .any(|span| span.is_some_and(|(first, _)| first == 0))
                        && pi
                            .checked_sub(1)
                            .and_then(|prev| orig_plain_tail[prev])
                            .is_some_and(|(painted_end, advance_end)| {
                                painted_end > 0
                                    && painted_end <= body_height_hu
                                    && advance_end.saturating_add(
                                        first_source.expect("저장 첫 줄").line_height,
                                    ) > body_height_hu
                            });
                    let accumulated_vpos = running_vpos;
                    let source_positive_reset = !was_reflowed
                        && !para.stored_text_partition_dirty
                        && orig_span[pi].is_some()
                        && first_source.is_some_and(|first| {
                            stored_body_frames::saved_positive_frame_reset(
                                stored_body_frames::preceding_saved_span(
                                    &orig_span,
                                    &reflowed_text_advances,
                                    pi,
                                ),
                                first,
                                body_height_hu,
                            )
                        });
                    if source_page_break
                        || source_tac_reset
                        || source_plain_reset
                        || source_positive_reset
                    {
                        running_vpos = first_source.expect("저장 프레임 원점").vertical_pos;
                    } else if !was_reflowed
                        && hosts_bottom_fixed_frame
                        && prev_stored_last_vpos > 5000
                        && para.line_segs.first().map(|s| s.vertical_pos) == Some(0)
                    {
                        running_vpos = 0;
                    } else if let (false, Some(first)) =
                        (was_reflowed, para.line_segs.first().map(|s| s.vertical_pos))
                    {
                        // 유효한 원본 줄의 양수 감소는 저장 프레임의 경계다.
                        // 직전 저장 줄 뒤에 누락 본문이 있으면60000HU 임계는 그
                        // 내용의 점유를 보지 못하므로 실제 쪽·단 리셋까지 덮는다.
                        // 원본 축을 보존하고 실제 쪽·단 수용은 typeset에 맡긴다.
                        // 합성 줄과 생성기 노이즈일 수 있는0원점은 이 갈래에 넣지 않는다.
                        if first > 0 && first < prev_stored_last_vpos {
                            running_vpos = first;
                        } else if first == 0
                            && running_vpos > 60000
                            && pi.checked_sub(1).is_some_and(|prev| {
                                orig_span.get(prev).copied().flatten().is_none()
                            })
                        {
                            // [#6342] 저장 사다리는 쪽마다 0 에서 다시 시작한다. 위
                            // 규칙은 그 리셋을 "직전 저장 vpos 가 크고 지금 저장
                            // vpos 가 작다" 로 잡는데, 직전 문단이 reflow 된
                            // TopAndBottom 개체 host 면 저장 좌표 스냅샷이 없어
                            // (`orig_span=None`) prev_stored_last_vpos 가 0 에
                            // 머문다. 그래서 표가 한 쪽을 다 채운 뒤의 리셋이 임계에
                            // 걸리지 않고 연속 좌표로 덮여, 붙임 목록이 앞 쪽으로
                            // 흡수됐다(36385445: 한글 2쪽 vs rhwp 1쪽).
                            //
                            // 그래서 **직전 문단의 저장 스냅샷이 없을 때만**
                            // (`orig_span[pi-1] == None`) 대체 근거로 재계산 사다리
                            // 자신의 위치를 본다. 위 규칙이 판단을 내릴 근거를
                            // 가졌던 자리는 그대로 위 규칙에 맡긴다 — 거기서
                            // first==0 을 제외한 것은 의도된 결정이다.
                            //
                            // 사다리는 쪽 리셋을 만나면 위 규칙들이 0 으로
                            // 되돌리므로, 60000HU(#1921 near-top 임계와 동일)를
                            // 넘었다는 것은 "지금 쪽을 이미 다 채웠다" 는 뜻이다.
                            // 거기서 만난 저장 0 은 이어붙일 좌표가 아니라 다음 쪽
                            // 상단 좌표다.
                            //
                            // 두 조건을 모두 요구하지 않으면 mid-doc vpos=0
                            // 노이즈까지 리셋으로 받아 회귀한다 — 스냅샷 조건 없이
                            // 사다리 위치만 봤을 때 실측으로 6건이 깨졌다
                            // (issue_1811 pi52 rowbreak 컷, issue_6031 tail,
                            // issue_2470 masking 핀, issue_4179 cursor rect,
                            // 암호 fixture 2건).
                            //
                            // 기존 #1920 규칙은 쪽 하단 고정 틀 host 문단만 봐서
                            // 일반 본문 문단인 이 형상을 잡지 못한다.
                            running_vpos = 0;
                        }
                    }
                    // [#7824] 저장 쪽 리셋이 원점을 정하지 않았으면 문단 간격을 더한다.
                    // 원본 앵커(아래)는 저장 간격을 그대로 옮기므로 큰 쪽을 쓴다.
                    let restarted = running_vpos != accumulated_vpos;
                    if restarted {
                        // 저장 쪽·단 리셋 뒤에는 앞 프레임의 개체 띠가 없다.
                        pending_float_band = None;
                    }
                    let mut boundary_spacing_in_ladder = false;
                    if running_vpos == accumulated_vpos && !para.line_segs.is_empty() {
                        if let Some((spacing_after, _)) =
                            previous_spacing_after_hu.filter(|(_, previous_has_source_span)| {
                                // 양쪽의 저장 줄이 있으면 그 원점 차이가 문단 간격을 이미
                                // 소유한다. 스타일 간격은 합성 줄이 경계에 참여할 때만
                                // 재구성하며 저장 간격에 다시 더하지 않는다.
                                !*previous_has_source_span || orig_span[pi].is_none()
                            })
                        {
                            let spacing_before = styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map(|style| {
                                    crate::renderer::hwp3_variant_flow_spacing_before(
                                        style.spacing_before,
                                        is_hwp3_variant,
                                    )
                                })
                                .unwrap_or(0.0);
                            running_vpos =
                                running_vpos.saturating_add(spacing_after).saturating_add(
                                    crate::renderer::px_to_hwpunit(spacing_before, dpi),
                                );
                            boundary_spacing_in_ladder = true;
                        }
                    }
                    // 문단 경계에서 더한 간격(띠 아래로 옮길 때도 유지한다).
                    // 저장 앵커가 옮긴 양은 띠 아래로 옮길 때 다시 더하지 않는다.
                    let boundary_spacing = running_vpos.saturating_sub(accumulated_vpos).max(0);
                    if let (Some((original_first, _)), Some((source_end, rebuilt_end))) =
                        (orig_span[pi], source_anchor_end)
                    {
                        // 저장 쪽·단 리셋은 위 경계 처리의 소유다. 같은 축의
                        // 후속 앵커만 변환하며 원본 높이로 합성 내용의 성장을 덮지 않는다.
                        if original_first >= source_end {
                            let anchored = rebuilt_end
                                .saturating_add(original_first.saturating_sub(source_end));
                            running_vpos = running_vpos.max(anchored);
                        }
                    }
                    let original_last_vpos = if was_reflowed {
                        None
                    } else {
                        para.line_segs.last().map(|s| s.vertical_pos)
                    };
                    let source_positions: Vec<_> = para
                        .line_segs
                        .iter()
                        .map(|line| line.vertical_pos)
                        .collect();
                    let owns_float_bands = !was_reflowed
                        && crate::renderer::float_placement::owns_embedded_float_bands(para, dpi);
                    // 앞 TAC 줄 다음 줄을 밀어낸 도형의 상자는 저장 줄 사이 간격에만 남아 있다.
                    let owns_pushed_shape_line = !was_reflowed
                        && para.controls.iter().enumerate().any(|(index, control)| {
                            matches!(control, Control::Shape(shape) if matches!(
                                crate::renderer::layout::tac_next_line_shape_origin_hu(
                                    para,
                                    shape,
                                    index,
                                ),
                                Some(crate::renderer::layout::TacNextLineShapeOrigin::PushedLine(_))
                            ))
                        });
                    let preserve_source_frames = !was_reflowed
                        && (text_only_controls || source_tac_frames[pi].is_some())
                        && !para.stored_text_partition_dirty
                        && para.line_segs.iter().all(|line| {
                            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        });
                    // 앞 문단의 자리차지 표가 저장 쪽에서 차지한 아래끝. 표 아래에 남은 자리가 없으면 그 표를
                    // 비킨 줄은 쪽 가운데의 줄 뒤에서도 다음 쪽 원점에 적힌다.
                    let previous_float_bottom = pi
                        .checked_sub(1)
                        .filter(|_| {
                            !was_reflowed
                                && !para.stored_text_partition_dirty
                                && para.line_segs.iter().all(|line| {
                                    line.tag
                                        & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                        == 0
                                })
                        })
                        .and_then(|_| previous_float_band_bottoms[pi]);
                    // [#8894] 위 경계 간격이 이 문단의 앞 간격을 이미 담았으면 다시 더하지 않는다.
                    if reflowed_text_advances[pi].is_some() && !boundary_spacing_in_ladder {
                        running_vpos = running_vpos.saturating_add(
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0, |style| {
                                    (style.spacing_before * 7200.0 / dpi).round() as i32
                                }),
                        );
                    }
                    // 문단의 첫 LINE_SEG vpos를 running_vpos로 갱신
                    if let Some(first_seg) = para.line_segs.first_mut() {
                        first_seg.vertical_pos = running_vpos;
                    }
                    // 문단 내 LINE_SEG vpos 재계산 (문단 내 누적)
                    // TAC 표가 lh에 포함된 경우: 다음 줄 vpos = th + ls (HWP 동작)
                    let mut inner_vpos = running_vpos;
                    let mut previous_source_end = None;
                    // 개체를 피해 한 줄이 여러 세그먼트로 나뉘면(LineSeg tag bit 17 첫
                    // 세그먼트·bit 18 마지막 세그먼트) 뒤 세그먼트는 같은 저장 vpos에 나란히
                    // 놓인 같은 줄이다. 세그먼트마다 전진하면 그 줄이 세로로 쌓여 뒤 본문이
                    // 줄 높이만큼 밀린다(#1030). 줄의 전진은 세그먼트 중 가장 큰 값으로 한 번.
                    let mut row: Option<(i32, i32, i32)> = None; // (저장 vpos, 새 vpos, 전진)
                    for (line_index, seg) in para.line_segs.iter_mut().enumerate() {
                        let source_vpos = source_positions[line_index];
                        if owns_float_bands || owns_pushed_shape_line {
                            inner_vpos = running_vpos
                                .saturating_add(source_vpos.saturating_sub(source_positions[0]));
                        }
                        let advance = crate::renderer::composer::line_flow_advance_hu(
                            seg,
                            para.controls.is_empty(),
                        );
                        if let Some((row_source, row_top, row_advance)) = row {
                            if !seg.is_first_segment() && source_vpos == row_source {
                                let row_advance = row_advance.max(advance);
                                seg.vertical_pos = row_top;
                                inner_vpos = row_top + row_advance;
                                row = Some((row_source, row_top, row_advance));
                                continue;
                            }
                        }
                        if preserve_source_frames
                            && line_index > 0
                            && (para.controls.is_empty()
                                || source_tac_frames[pi]
                                    .is_some_and(|frame| frame.line == line_index))
                            && source_vpos == 0
                            && previous_source_end.is_some_and(|end: i32| {
                                end > 0 && end.saturating_add(seg.line_height) > body_height_hu
                            })
                        {
                            // 정상 저장 줄의 물리 경계를 합성 줄의 연속 축으로 지우지 않는다.
                            inner_vpos = source_vpos;
                            pending_float_band = None;
                        }
                        let passes_float_to_next_page = line_index > 0
                            && source_vpos == 0
                            && previous_float_bottom.is_some_and(|bottom| {
                                previous_source_end.is_some_and(|end: i32| {
                                    end > 0 && end.saturating_add(seg.line_height) <= bottom
                                }) && bottom.saturating_add(seg.line_height) > body_height_hu
                            });
                        if passes_float_to_next_page {
                            inner_vpos = source_vpos;
                            pending_float_band = None;
                        }
                        if let Some((band_top, band_bottom, source_band_bottom)) =
                            pending_float_band
                        {
                            let stored_below_band = orig_span[pi].is_some()
                                && source_band_bottom.is_some_and(|bottom| source_vpos >= bottom);
                            if stored_below_band
                                || inner_vpos.saturating_add(seg.line_height) > band_top
                            {
                                // 띠와 겹치는 첫 줄부터 띠 아래끝으로 옮긴다. 문단 첫 줄이면
                                // 이 경계에서 더한 문단 간격을 띠 아래에 그대로 둔다.
                                let boundary_gap =
                                    if line_index == 0 { boundary_spacing } else { 0 };
                                inner_vpos =
                                    inner_vpos.max(band_bottom.saturating_add(boundary_gap));
                                pending_float_band = None;
                            }
                        } else if include_empty
                            && line_index > 0
                            && !(owns_float_bands || owns_pushed_shape_line)
                        {
                            // 파일에서 앞 문단의 표를 비켜 표 아래로 내려간 줄은 다시 쌓아도 그만큼
                            // 내려간 자리에 둔다.
                            let skipped = previous_source_end
                                .map_or(0, |end| source_vpos.saturating_sub(end).max(0));
                            inner_vpos = inner_vpos.saturating_add(skipped);
                        }
                        previous_source_end = Some(
                            source_vpos
                                .saturating_add(seg.line_height)
                                .saturating_add(seg.line_spacing),
                        );
                        seg.vertical_pos = inner_vpos;
                        row = Some((source_vpos, inner_vpos, advance));
                        inner_vpos = inner_vpos + advance;
                    }
                    // 비-TAC TopAndBottom Picture/Table: 개체 높이를 vpos에 반영
                    let host_first_vpos = running_vpos;
                    let previous_stored_end = pi
                        .checked_sub(1)
                        .map_or(Some(0), |prev| orig_span[prev].map(|(_, end)| end));
                    let uses_laid_out_height = include_empty
                        && stored_table_gap::uses_laid_out_height(
                            para,
                            previous_table,
                            &orig_span,
                            pi,
                            body_height_hu,
                            dpi,
                        );
                    // 개체를 더하기 전의 마지막 글줄 끝. 저장 간격의 다음 기준점이다.
                    let mut text_end = Some(inner_vpos);
                    for ctrl in para.controls.iter() {
                        if owns_float_bands || uses_laid_out_height {
                            // 저장 줄 사이나 실제 조판에서 예약한 높이를 중복해서 더하지 않는다.
                            continue;
                        }
                        let (
                            obj_height,
                            obj_v_offset,
                            obj_margin_top,
                            obj_margin_bottom,
                            obj_vert_rel,
                        ) = match ctrl {
                            Control::Picture(p)
                                if !p.common.treat_as_char
                                    && matches!(
                                        p.common.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    )
                                    && p.common.height > 0 =>
                            {
                                (
                                    p.common.height as i32,
                                    p.common.vertical_offset as i32,
                                    0,
                                    0,
                                    p.common.vert_rel_to,
                                )
                            }
                            Control::Table(t)
                                if !t.common.treat_as_char
                                    && matches!(
                                        t.common.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    )
                                    && t.common.height > 0
                                    // HWPX에서 만든 HWP는 표에 HWP 원본 데이터가 있어도 HWPX와
                                    // 같은 규칙으로 줄을 쌓으므로 표 높이를 똑같이 더한다.
                                    && (t.raw_ctrl_data.is_empty()
                                        || (include_empty
                                            && !stored_table_gap::next_line_sits_above_table(
                                                t,
                                                previous_stored_end,
                                                orig_span[pi].map(|(first, _)| first),
                                                orig_span.get(pi + 1..).unwrap_or(&[]),
                                            ))) =>
                            {
                                (
                                    t.common.height as i32,
                                    t.common.vertical_offset as i32,
                                    t.outer_margin_top as i32,
                                    t.outer_margin_bottom as i32,
                                    t.common.vert_rel_to,
                                )
                            }
                            _ => continue,
                        };
                        let obj_total =
                            obj_height + obj_v_offset + obj_margin_top + obj_margin_bottom;
                        let seg_lh_total: i32 = para
                            .line_segs
                            .iter()
                            .map(|s| s.line_height + s.line_spacing)
                            .sum();
                        // [#2279 성분②] 한글 저장 관례는 두 가지가 혼재한다
                        // (같은 문서 안에서도, 36372309 실측):
                        //   (a) 개체-선행: host_first = prev_end + obj_total,
                        //       host 줄박스는 개체 **아래** 별도 (결재 코호트:
                        //       host_v 17640 = 표+om, gap 1920 = lh+ls)
                        //   (b) lh-포함: host lh 가 개체를 포함 (TAC/#2243 앵커)
                        // 종전 max 모델(초과분만 가산)은 (a)의 host 줄박스를
                        // 흡수해 사다리를 -lh-ls 압축, 후속 vpos-snap 이 그만큼
                        // 과소 좌표로 고착됐다(footer 오차 성분②). 판별은
                        // lead = 저장 host_first − 직전 원본 문단의 저장 last_end:
                        // lead ≈ obj_total → (a) → obj_total 별도 가산 / 그 외
                        // (판별 불가·합성 이웃 포함) → 종전 max 모델(보수).
                        let lead = if !was_reflowed {
                            let host_first = orig_span.get(pi).copied().flatten().map(|s| s.0);
                            let prev_end = if pi == 0 {
                                Some(0)
                            } else {
                                orig_span.get(pi - 1).copied().flatten().map(|s| s.1)
                            };
                            match (host_first, prev_end) {
                                (Some(h), Some(p)) => Some(h - p),
                                _ => None,
                            }
                        } else {
                            None
                        };
                        let object_precedes_host_line =
                            lead.is_some_and(|l| (l - obj_total).abs() <= 60);
                        // 원본의 다음 문단이 표를 건너뛰고 표가 든 줄이나 앞 개체의 띠에 바로
                        // 이어지면, 표만 다음 쪽으로 가고 글은 남는 배치다. 높이를 더하면 뒤 글이
                        // 밀린다. 쪽에 걸쳐 나뉜 표는 다음 문단이 뒤쪽 좌표라 여기에 들지 않는다.
                        let table_does_not_push_text = include_empty
                            && matches!(ctrl, Control::Table(_))
                            && matches!(obj_vert_rel, crate::model::shape::VertRelTo::Para)
                            && obj_v_offset == 0
                            && orig_span[pi]
                                .zip(orig_span.get(pi + 1).copied().flatten())
                                .is_some_and(|((_, host_end), (next, _))| {
                                    let band_end = pending_float_band
                                        .and_then(|(_, _, source_bottom)| source_bottom);
                                    [Some(host_end), band_end]
                                        .into_iter()
                                        .flatten()
                                        .any(|end| (next - end).abs() <= 60)
                                });
                        if object_precedes_host_line {
                            text_end = None;
                            // 원본에서 표 아래에 있던 글줄은 다시 쌓아도 표 아래에 둔다.
                            // 표 앞 자리에 두면 뒤 표의 줄로 읽혀 글이 그 표와 겹친다.
                            // 글이 없는 문단의 줄은 그려지지 않으므로 옮기지 않는다.
                            if matches!(ctrl, Control::Table(_)) && !para.text.trim().is_empty() {
                                for seg in para.line_segs.iter_mut() {
                                    seg.vertical_pos = seg.vertical_pos.saturating_add(obj_total);
                                }
                            }
                            inner_vpos += obj_total;
                        } else if table_does_not_push_text {
                            continue;
                        } else if obj_total > seg_lh_total {
                            if matches!(obj_vert_rel, crate::model::shape::VertRelTo::Para)
                                && obj_v_offset > 0
                            {
                                // 문단 기준 개체의 띠는 host 첫 줄에서 오프셋만큼 아래에서
                                // 시작해 종전 가산과 같은 아래끝(host 첫 줄 + 오프셋 + 높이 +
                                // 바깥 여백)에서 끝난다. 밀기는 그 띠와 겹치는 후속 줄로 미룬다.
                                // 오프셋은 문단 위 간격 앞에서 잰다. 저장 첫 줄에 그 간격이 들어
                                // 있거나, 앞 문단에 저장 줄이 없어 간격을 새로 더했으면 뺀다. 쪽
                                // 맨 위에 저장된 첫 줄의 위치는 그 간격 자체다.
                                let spacing_before = if saved_boundary_spacing
                                    || (hosts_only_floats_below_text
                                        && (boundary_spacing_in_ladder || restarted))
                                {
                                    let spacing = styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map_or(0, |style| {
                                            (style.spacing_before * 7200.0 / dpi).round() as i32
                                        });
                                    if restarted {
                                        spacing.min(host_first_vpos.max(0))
                                    } else {
                                        spacing
                                    }
                                } else {
                                    0
                                };
                                let object_origin = host_first_vpos.saturating_sub(spacing_before);
                                let band_top = object_origin.saturating_add(obj_v_offset);
                                let band_bottom = object_origin.saturating_add(obj_total);
                                // 저장 줄이 없는 host 는 앞 문단의 저장 끝에서 시작한다.
                                let source_band_bottom = orig_span[pi]
                                    .map(|(first, _)| first.saturating_sub(spacing_before))
                                    .or_else(|| {
                                        pi.checked_sub(1)
                                            .and_then(|prev| orig_span[prev])
                                            .map(|(_, end)| end)
                                    })
                                    .map(|object_top| object_top.saturating_add(obj_total));
                                pending_float_band = Some(match pending_float_band {
                                    Some((top, bottom, source_bottom)) => (
                                        top.min(band_top),
                                        bottom.max(band_bottom),
                                        source_bottom.max(source_band_bottom),
                                    ),
                                    None => (band_top, band_bottom, source_band_bottom),
                                });
                            } else {
                                inner_vpos += obj_total - seg_lh_total;
                            }
                        }
                    }
                    running_vpos = inner_vpos;
                    // 다른 문단 때문에 사다리를 다시 세워도 다음 쪽으로 넘어간 개체 줄은 그 쪽
                    // 맨 위에서 시작한다(문서 #523 11쪽: 그림 아래 표 줄).
                    if let Some(lines) = object_row_restarts
                        .get(&pi)
                        .and_then(|&row| para.line_segs.get_mut(row..))
                    {
                        let top = lines.first().map_or(0, |line| line.vertical_pos);
                        for line in lines {
                            line.vertical_pos = line.vertical_pos.saturating_sub(top);
                        }
                        running_vpos = running_vpos.saturating_sub(top);
                    }
                    if reflowed_text_advances[pi].is_some() {
                        running_vpos = running_vpos.saturating_add(
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0, |style| {
                                    (style.spacing_after * 7200.0 / dpi).round() as i32
                                }),
                        );
                    }
                    if let Some((_, original_end)) =
                        orig_span[pi].filter(|_| text_only_controls || saved_object_line)
                    {
                        source_anchor_end = Some((original_end, running_vpos));
                    } else if hosts_only_floats_below_text {
                        // 다음 글줄의 저장 간격은 표를 더하기 전의 줄 끝에서 잰다. 그 간격에 표
                        // 높이가 이미 들어 있어도 아래 재계산은 둘 중 큰 쪽만 쓴다.
                        source_anchor_end = orig_span[pi]
                            .zip(text_end)
                            .map(|((_, original_end), rebuilt_end)| (original_end, rebuilt_end));
                    } else if saved_boundary_spacing {
                        // 표 높이는 다음 일반 글줄의 저장 간격으로 재가산하지 않는다.
                        source_anchor_end = None;
                    }
                    if let Some(v) = original_last_vpos {
                        prev_stored_last_vpos = v;
                    }
                    previous_table = match para.controls.as_slice() {
                        [Control::Table(table)] => Some(table.as_ref()),
                        _ => None,
                    };
                    if !para.line_segs.is_empty() {
                        // [#8894] 합성 글 문단은 위에서 자기 아래 간격을 이미 사다리에 넣었다.
                        previous_spacing_after_hu = Some((
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .filter(|_| reflowed_text_advances[pi].is_none())
                                .map(|style| {
                                    crate::renderer::px_to_hwpunit(style.spacing_after, dpi)
                                })
                                .unwrap_or(0),
                            orig_span[pi].is_some(),
                        ));
                    }
                }
            }
        }
    }

    /// 문단의 LineSeg가 합성(reflow)이 필요한지 판단한다.
    /// line_segs가 1개이고 line_height가 0이면 lineSegArray 누락 상태.
    ///
    /// `include_empty`: 빈 `line_segs` 도 누락으로 취급할지 여부. **HWPX 전용** —
    /// HWPX 파서는 linesegarray 부재 문단을 빈 채 보존하므로(#1380) 로드 시 합성이
    /// 필요하다. HWP5/HWP3 는 빈 line_segs 를 reflow 하지 않던 종전 동작을 유지한다
    /// (확장 시 sample16-hwp5 페이지 수 64→over-split 회귀 확인).
    /// 저장 줄 없는 칸 문단 가운데 글자 크기로 줄을 합성할 빈 문단인가.
    ///
    /// 글자가 없고 컨트롤이 없거나, 단 정의처럼 크기 없는 컨트롤만 든 문단이다. 한/글은 단 정의만
    /// 든 빈 칸 문단도 빈 문단과 같은 줄 하나로 센다. 표·그림·도형 같은 크기 있는 컨트롤을 든
    /// 문단은 그 개체의 높이 회계가 따로 있으므로 여기서 줄을 합성하지 않는다.
    fn cell_paragraph_is_sizeless_empty(para: &Paragraph) -> bool {
        use crate::model::control::Control;

        para.text.is_empty()
            && para
                .controls
                .iter()
                .all(|control| matches!(control, Control::ColumnDef(_)))
    }

    /// 글 옆에 배치되는(어울림·자리 차지 없이 글을 깎는) 개체가 구역 본문에 있는가.
    /// 그런 개체가 없으면 본문 줄의 저장 폭은 문단 상자 폭 하나뿐이다.
    fn section_has_beside_text_object(paragraphs: &[Paragraph]) -> bool {
        use crate::model::shape::TextWrap;
        paragraphs.iter().any(|para| {
            para.controls.iter().any(|control| {
                let common = match control {
                    Control::Picture(picture) => &picture.common,
                    Control::Shape(shape) => shape.common(),
                    Control::Table(table) => &table.common,
                    Control::Equation(equation) => &equation.common,
                    _ => return false,
                };
                !common.treat_as_char
                    && matches!(
                        common.text_wrap,
                        TextWrap::Square | TextWrap::Tight | TextWrap::Through
                    )
            })
        })
    }

    /// 개체 없는 본문 문단의 모든 저장 줄이 현재 문단 상자와 다른 한 폭으로 짜였는가.
    ///
    /// 한컴은 쪽 여백을 바꾼 뒤 화면에 나오지 않은 문단의 줄 캐시를 옛 폭 그대로 저장한다.
    /// 글 옆 개체가 없는 구역에서 줄 폭을 바꾸는 것은 문단 상자뿐이므로, 모든 줄이 같은
    /// 다른 폭이면 그 줄 나눔과 쪽 경계는 현재 배치의 것이 아니다.
    fn stored_lines_use_other_body_width(
        para: &Paragraph,
        para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
        col_width: f64,
        dpi: f64,
    ) -> bool {
        const BOX_TOLERANCE_HU: u32 = 200;
        let Some(style) = para_style else {
            return false;
        };
        let Some(first) = para.line_segs.first() else {
            return false;
        };
        if !para.controls.is_empty() || first.segment_width <= 0 {
            return false;
        }
        if para
            .line_segs
            .iter()
            .any(|line| line.column_start != 0 || line.segment_width != first.segment_width)
        {
            return false;
        }
        let box_width =
            crate::renderer::px_to_hwpunit(col_width - style.margin_left - style.margin_right, dpi);
        first.segment_width.abs_diff(box_width) > BOX_TOLERANCE_HU
    }

    /// 새로 나눈 개체 줄을 `origin`부터 쌓는다. 뒤 문단이 저장한 자리 `end`가 끝 줄 몇 개의
    /// 높이 합과 같으면 그 줄들이 다음 쪽 맨 위(0)에서 시작한 것이다. 그 기록이 없으면
    /// 본문에 들지 않는 줄이 다음 쪽 맨 위에서 다시 시작한다. 다시 시작한 마지막 줄 번호를
    /// 돌려준다.
    fn stack_object_rows(
        lines: &mut [crate::model::paragraph::LineSeg],
        origin: i32,
        end: Option<i32>,
        body_height: i32,
    ) -> Option<usize> {
        const STORED_ROUNDING_HU: u32 = 2;
        let advance = |line: &crate::model::paragraph::LineSeg| {
            line.line_height.saturating_add(line.line_spacing)
        };
        let restart = end.and_then(|end| {
            let mut tail = 0i32;
            (1..lines.len()).rev().find(|&index| {
                tail = tail.saturating_add(advance(&lines[index]));
                tail.abs_diff(end) <= STORED_ROUNDING_HU
            })
        });
        let mut top = origin;
        let mut restarted = None;
        for (index, line) in lines.iter_mut().enumerate() {
            let restarts = restart.map_or(
                top > 0 && top.saturating_add(line.line_height) > body_height,
                |restart| index == restart,
            );
            if restarts {
                top = 0;
                restarted = Some(index);
            }
            line.vertical_pos = top;
            top = top.saturating_add(advance(line));
        }
        restarted
    }

    /// 저장 줄이 없고 글자도 없는 문단의 글자처럼 취급한 그림·표가 한 줄에 다 들지 않는가.
    fn unlined_inline_objects_need_rows(
        para: &Paragraph,
        styles: &ResolvedStyleSet,
        line: std::ops::Range<i32>,
        dpi: f64,
    ) -> bool {
        let unlined = para.line_segs.is_empty()
            || matches!(para.line_segs.as_slice(), [line] if line.is_missing_lineseg_placeholder());
        if !unlined || !para.text.is_empty() || para.controls.len() < 2 {
            return false;
        }
        let mut width = 0i32;
        for control in &para.controls {
            let inline = match control {
                Control::Picture(picture) => picture.common.treat_as_char,
                Control::Table(table) => table.common.treat_as_char,
                _ => false,
            };
            let Some((object_width, _)) = inline
                .then(|| {
                    crate::renderer::composer::inline_control_occupied_size_hwp(
                        control, styles, dpi,
                    )
                })
                .flatten()
            else {
                return false;
            };
            width = width.saturating_add(object_width);
        }
        width > line.end - line.start
    }

    fn needs_line_seg_reflow(
        para: &crate::model::paragraph::Paragraph,
        include_empty: bool,
    ) -> bool {
        Self::needs_line_seg_reflow_in_scope(para, include_empty, false)
    }

    /// #10789. 그림을 인라인으로 바꾸기 전의 글줄이 HWP에 남으면 그림을 담을 높이가 없다.
    /// 그림이 소유한 줄의 높이가 실제 점유 높이보다 작을 때만 기존 줄을 다시 채운다.
    fn stored_cell_picture_line_is_too_short(para: &Paragraph) -> bool {
        let [Control::Picture(picture)] = para.controls.as_slice() else {
            return false;
        };
        if !picture.common.treat_as_char || picture.caption.is_some() || para.line_segs.len() < 2 {
            return false;
        }
        let Some(index) = crate::renderer::composer::control_slot_line_index(para, 0) else {
            return false;
        };
        let line = &para.line_segs[index];
        // 편집 직전의 합성 줄도 HWP에 보존되므로 출처 대신 실제 점유 높이를 비교한다.
        line.line_height > 0
            && crate::renderer::composer::inline_picture_occupied_size_hu(picture).1
                > line.line_height
    }

    /// 문서 #1230. 글 뒤의 글자처럼 취급한 수식 하나가 다음 줄로 넘어간 저장 줄 가운데, 앞줄이
    /// 이미 수식 높이를 담고 있으면서 다음 줄은 글자 높이만큼만 내려간 것은 수식 크기를 고치기
    /// 전의 줄 나눔이다. 정상 저장 줄은 다음 줄이 앞줄의 높이와 간격을 모두 지난 자리에 있다.
    /// 42쪽 칸 문단 9: 앞줄 높이 2295·간격 604, 다음 줄은 1704 만 아래. 한/글은 줄을 다시
    /// 나누어 `- ` 와 수식을 한 줄에 놓는다.
    fn stored_equation_split_is_stale(para: &Paragraph) -> bool {
        let ([Control::Equation(equation)], [first, second]) =
            (para.controls.as_slice(), para.line_segs.as_slice())
        else {
            return false;
        };
        let pitch = second.vertical_pos - first.vertical_pos;
        equation.common.treat_as_char
            && !para.stored_text_partition_is_dirty()
            && first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && second.text_start == para.control_utf16_positions()[0]
            && i64::from(first.line_height) >= i64::from(equation.common.height)
            && pitch > 0
            && pitch < first.line_height + first.line_spacing
    }

    /// #10789. 맨 끝의 그림은 앞줄과의 경계부터 다시 채운다. 이미 같은 상자로
    /// 조판된 앞부분까지 다시 나누면 그림과 무관한 글자의 줄 소속도 달라진다.
    fn reflow_terminal_cell_picture(
        para: &mut Paragraph,
        frame: &ParagraphBox,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> bool {
        let Some(index) = crate::renderer::composer::control_slot_line_index(para, 0) else {
            return false;
        };
        let extent = frame.effective();
        if index < 2
            || index + 1 != para.line_segs.len()
            || para.control_text_positions()[0] != para.text.chars().count()
            || para.line_segs.iter().any(|line| {
                line.column_start != extent.start || line.segment_width != extent.end - extent.start
            })
        {
            return false;
        }
        let kept = index - 1;
        let start = para.line_segs[kept].text_start;
        crate::renderer::composer::reflow_line_segs_from(
            para,
            kept,
            start,
            frame.clone(),
            styles,
            dpi,
        )
    }

    /// 새 자리차지 표 뒤의 본문은 재열기와 같은 글자 높이로 쌓는다.
    /// 옛 글자 크기가 남은 연속 단일 줄만 다시 재고, 저장된 쪽 경계와
    /// 여러 줄 문단의 되감김은 기존 세로 위치 계산에 맡긴다.
    pub(super) fn reflow_stale_lines_after_block_table(
        &mut self,
        section_idx: usize,
        start: usize,
    ) {
        let profile = self.document.layout_profile();
        if !profile.hwpx_container() || !profile.hwpx_stored_layout() {
            return;
        }
        let info = &self.document.doc_info;
        let section = &mut self.document.sections[section_idx];
        if section.section_def.cell_grid().is_some()
            || !section
                .paragraphs
                .get(start)
                .is_some_and(|para| Self::stored_plain_line_has_stale_text_height(para, info))
        {
            return;
        }
        let columns = Self::find_column_def_for_paragraph(&section.paragraphs, start);
        if columns.column_count > 1 {
            return;
        }
        let layout =
            PageLayoutInfo::from_page_def(&section.section_def.page_def, &columns, self.dpi);
        let width = layout
            .column_areas
            .first()
            .map_or(layout.body_area.width, |area| area.width);
        for para in &mut section.paragraphs[start..] {
            if para.column_type != crate::model::paragraph::ColumnBreakType::None
                || !Self::stored_plain_line_has_stale_text_height(para, info)
            {
                break;
            }
            let style = self.styles.para_styles.get(para.para_shape_id as usize);
            let frame = ParagraphBox::body_for_style(width, style, self.dpi);
            let mut trial = para.clone();
            trial.replace_line_segs(Vec::new());
            reflow_line_segs_in_stored_section(&mut trial, frame, &self.styles, self.dpi);
            let [line] = trial.line_segs.as_mut_slice() else {
                break;
            };
            line.vertical_pos = para.line_segs[0].vertical_pos;
            para.replace_line_segs(trial.line_segs);
        }
    }

    /// 단일 일반 글자모양보다 큰 옛 글자 상자가 줄·텍스트 높이에 함께 남은 경우만 재구성한다.
    /// 텍스트 부분 높이는 실제 글꼴 테두리를 포함해 em보다 클 수 있으므로,
    /// 그 값만으로 정상 저장 줄을 무효화하지 않는다.
    fn stored_plain_line_has_stale_text_height(
        para: &Paragraph,
        doc_info: &crate::model::document::DocInfo,
    ) -> bool {
        let ([line], [run]) = (para.line_segs.as_slice(), para.char_shapes.as_slice()) else {
            return false;
        };
        if line.text_start != 0
            || run.start_pos != 0
            || line.line_height <= 0
            || line.text_height <= 0
            || line.tag & (LineSeg::TAG_IMPLEMENTATION_PROPERTY | LineSeg::TAG_EMPTY_SEGMENT) != 0
            || para.text.is_empty()
            || para.text.chars().any(char::is_control)
            || !para.controls.is_empty()
            || para.stored_text_partition_is_dirty()
        {
            return false;
        }
        let Some(shape) = doc_info.char_shapes.get(run.char_shape_id as usize) else {
            return false;
        };
        let Some(paragraph_shape) = doc_info.para_shapes.get(para.para_shape_id as usize) else {
            return false;
        };
        let relative = shape.relative_sizes[0];
        if paragraph_shape.attr1 & (1 << 22) != 0
            || shape.layout_base_size() <= 0
            || relative == 0
            || shape.relative_sizes.iter().any(|size| *size != relative)
            || shape.char_offsets.iter().any(|offset| *offset != 0)
            || shape.superscript
            || shape.subscript
        {
            return false;
        }
        // 한/글은 상대크기가 100보다 작아도 줄 높이에 기준 크기를 적는다(16pt·94% 글의 줄은 1600).
        let base = i64::from(shape.layout_base_size());
        let height = base.max(base * i64::from(relative) / 100);
        let line_height = i64::from(line.line_height);
        // 정수 HWPUNIT 변환의 반올림 한 단위만 허용한다.
        line.is_em_box() && line.text_height == line.line_height && line_height > height + 1
    }

    /// [#4898] `section_has_sized_lineseg` 는 **이 구역의 lineseg 가 배치 권위를 갖는가**다.
    ///
    /// 높이 0 짜리 단일 lineseg 는 보통 "아직 계산 안 됨"이지만, 한컴은 숨긴 블록
    /// (CLIPDATA 등)을 **일부러** 0높이로 접어서 저장한다. 구역에 0 아닌 lineseg 가 있으면
    /// 그 구역의 저장 lineseg 는 믿을 수 있는 값이므로 0높이도 그대로 두어야 한다 — 새로
    /// 조판하면 숨은 내용이 펼쳐져 뒤가 밀리고 쪽수가 는다(08852 실측: 한글 1쪽 → 2쪽,
    /// 최대 vertpos 40,525 → 77,965).
    fn needs_line_seg_reflow_in_scope(
        para: &crate::model::paragraph::Paragraph,
        include_empty: bool,
        section_has_sized_lineseg: bool,
    ) -> bool {
        if para.line_segs.len() == 1 && para.line_segs[0].is_missing_lineseg_placeholder() {
            return false;
        }
        if include_empty && para.line_segs.is_empty() {
            return true;
        }
        para.line_segs.len() == 1
            && para.line_segs[0].line_height == 0
            && !section_has_sized_lineseg
    }

    /// 구역 본문·중첩 표 셀에 높이가 0 이 아닌 lineseg 가 하나라도 있는가.
    fn section_has_sized_lineseg(section: &crate::model::document::Section) -> bool {
        section
            .paragraphs
            .iter()
            .any(Self::paragraph_or_nested_table_has_sized_lineseg)
    }

    /// 표 셀은 section의 저장 좌표계를 공유하므로, 중첩 표까지 재귀해 lineseg 권위를
    /// 판정한다. 글상자 문단은 이 자동 reflow 경로의 대상이 아니므로 포함하지 않는다.
    fn paragraph_or_nested_table_has_sized_lineseg(
        para: &crate::model::paragraph::Paragraph,
    ) -> bool {
        para.line_segs.iter().any(|s| s.line_height != 0)
            || para.controls.iter().any(|control| match control {
                Control::Table(table) => table.cells.iter().any(|cell| {
                    cell.paragraphs
                        .iter()
                        .any(Self::paragraph_or_nested_table_has_sized_lineseg)
                }),
                _ => false,
            })
    }

    /// 저장 줄이 하나도 없는 칸에서 문단 기준 어울림(Square) 그림 한 장을 든 host 와 뒤 글.
    ///
    /// 한/글은 그림 옆에 남은 폭(최소 줄 폭 이상)으로 뒤 문단 글을 글자 단위로 흘려 쓴다.
    /// 저장 줄이 없으면 이 줄을 만들 소유자가 밴드 프레임뿐이다. 저장 줄이 있는 칸은 그 줄이
    /// 권위이므로 기존 소유자에 둔다.
    fn unstored_local_square_picture_band(paragraphs: &[Paragraph], host: usize) -> bool {
        use crate::model::shape::{HorzRelTo, TextWrap, VertRelTo};
        let Some(p) = paragraphs.get(host) else {
            return false;
        };
        let mut band = p.controls.iter().filter(|c| control_owns_body_band(c));
        let single_square_picture = matches!(
            (band.next(), band.next()),
            (Some(Control::Picture(picture)), None)
                if picture.common.text_wrap == TextWrap::Square
                    && picture.common.horz_rel_to == HorzRelTo::Para
                    && picture.common.vert_rel_to == VertRelTo::Para
        );
        // 다른 문단의 어울림 개체와 쌓이는 칸(겹침 허용 안 함 쌓기)은 그림 원점이 밴드 밖에서
        // 정해지므로 기존 소유자에 둔다.
        single_square_picture
            && paragraphs
                .iter()
                .filter(|paragraph| paragraph.controls.iter().any(control_owns_body_band))
                .count()
                == 1
            && paragraphs
                .iter()
                .all(crate::renderer::para_has_no_stored_line_segs)
            && paragraphs[host + 1..]
                .iter()
                .any(|paragraph| paragraph.text.chars().any(|ch| !ch.is_whitespace()))
    }

    /// #10788. 칸 안의 어울림 그림은 본문과 같은 배제 상자로 글줄을 나눈다.
    /// 저장된 줄이 이미 그림 옆으로 좁아진 경우에는 그 줄의 배치를 보존한다.
    pub(super) fn project_cell_square_picture_band(
        paragraphs: &mut [Paragraph],
        width: f64,
        edited: Option<usize>,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> bool {
        use crate::model::shape::{HorzRelTo, TextWrap, VertRelTo};
        let mut floats = paragraphs.iter().enumerate().flat_map(|(index, para)| {
            para.controls
                .iter()
                .filter(|c| control_owns_body_band(c))
                .map(move |c| (index, c))
        });
        let Some((host, Control::Picture(picture))) = floats.next() else {
            return false;
        };
        let common = &picture.common;
        if floats.next().is_some()
            || common.text_wrap != TextWrap::Square
            || common.vert_rel_to != VertRelTo::Para
            || !matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
            || picture.caption.is_some()
            || edited.is_some_and(|index| index < host)
            || !paragraphs[host..]
                .iter()
                .any(|para| !para.text.trim().is_empty())
        {
            return false;
        }
        let Some(band) = crate::renderer::composer::layout_container_picture_band(
            paragraphs, host, width, styles, dpi, false,
        ) else {
            return false;
        };
        let range = band.paragraph_range;
        if edited.is_some_and(|index| !range.contains(&index))
            || !Self::picture_band_flows_text_beside(
                &paragraphs[range.clone()],
                &band.line_segs,
                width,
                styles,
                dpi,
            )
        {
            return false;
        }
        if edited.is_none()
            && paragraphs[range.clone()].iter().any(|para| {
                let frame = ParagraphBox::body_for_style(
                    width,
                    styles.para_styles.get(para.para_shape_id as usize),
                    dpi,
                )
                .effective();
                !crate::renderer::para_has_no_stored_line_segs(para)
                    && para.line_segs.iter().any(|line| {
                        crate::renderer::composer::row_is_carved_from_box(
                            line.column_start,
                            line.segment_width,
                            &frame,
                        )
                    })
            })
        {
            return false;
        }
        for (para, (rows, spaces)) in paragraphs[range]
            .iter_mut()
            .zip(band.line_segs.into_iter().zip(band.space_metrics))
        {
            para.publish_float_band_rows(rows, spaces);
            para.cell_lines_edited |= edited.is_some();
        }
        true
    }

    /// 그림 밴드가 실제로 그림 옆에 글을 흘리는가.
    ///
    /// host 빈 줄이 그림 옆(밴드 원점)에 남고, 뒤 문단의 글줄 하나 이상이 그림 옆 좁은 폭으로
    /// 깎여야 한다. 그림이 칸 폭을 거의 덮어 옆에 최소 줄 폭이 없으면 밴드는 host 빈 줄을 그림
    /// 아래로 내리는데, 한/글은 그 빈 줄로 칸을 키우지 않는다. 그런 칸은 기존 소유자
    /// (`CellSquareStackTextFloor`)가 뒤 글을 그림 아래에 놓는다.
    fn picture_band_flows_text_beside(
        band_paragraphs: &[Paragraph],
        rows: &[Vec<crate::model::paragraph::LineSeg>],
        width: f64,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> bool {
        let host_stays_at_origin = rows
            .first()
            .and_then(|host_rows| host_rows.first())
            .is_some_and(|row| row.vertical_pos == 0);
        // 같은 높이에 놓인 두 조각은 LineSeg의 첫 조각·끝 조각 플래그를 유지한다.
        // 칸 높이 측정과 실제 배치에서 두 조각이 같은 물리 줄을 차지한다.
        // host 와 글 사이의 빈 문단은 기존 소유자가 자리 줄(400HU)로 세는 계약이 따로 있다.
        // 밴드가 그 빈 줄을 다시 세면 칸 높이가 바뀌므로 뒤 문단이 모두 글일 때만 소유한다.
        let successors_have_text = band_paragraphs
            .iter()
            .skip(1)
            .all(|paragraph| paragraph.text.chars().any(|ch| !ch.is_whitespace()));
        host_stays_at_origin
            && successors_have_text
            && band_paragraphs
                .iter()
                .zip(rows)
                .any(|(paragraph, paragraph_rows)| {
                    let paragraph_box = crate::renderer::composer::ParagraphBox::body_for_style(
                        width,
                        styles.para_styles.get(paragraph.para_shape_id as usize),
                        dpi,
                    )
                    .effective();
                    paragraph.text.chars().any(|ch| !ch.is_whitespace())
                        && paragraph_rows.iter().any(|row| {
                            crate::renderer::composer::row_is_carved_from_box(
                                row.column_start,
                                row.segment_width,
                                &paragraph_box,
                            )
                        })
                })
    }

    /// 셀·글상자·머리말/꼬리말의 문단 기준 어울림 개체는 본문과 같은 밴드 프레임을 쓴다.
    /// 실제 배제 영역을 함께 가진 프레임에서 원본 저장 줄을 수용하고, 맞지 않는 줄만
    /// 다시 발행한다. 쪽/용지 기준 개체와 저장 좌표를 보존하는 형식은 기존 소유자에 둔다.
    fn project_container_float_bands(
        paragraphs: &mut [Paragraph],
        width: f64,
        project_here: bool,
        admit_stored: bool,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) {
        use crate::model::shape::{HorzRelTo, VertRelTo};
        if project_here && width > 0.0 {
            let mut host = 0;
            while host < paragraphs.len() {
                let p = &paragraphs[host];
                let local_shapes =
                    p.controls
                        .iter()
                        .filter(|c| control_owns_body_band(c))
                        .all(|c| {
                            matches!(c, Control::Shape(shape)
                        if shape.common().horz_rel_to == HorzRelTo::Para
                            && shape.common().vert_rel_to == VertRelTo::Para)
                        });
                let picture_band =
                    !local_shapes && Self::unstored_local_square_picture_band(paragraphs, host);
                if !(local_shapes || picture_band)
                    || !p.controls.iter().any(control_owns_body_band)
                    || (!admit_stored && !crate::renderer::para_has_no_stored_line_segs(p))
                {
                    host += 1;
                    continue;
                }
                if let Some(band) = crate::renderer::composer::layout_container_picture_band(
                    paragraphs,
                    host,
                    width,
                    styles,
                    dpi,
                    admit_stored,
                ) {
                    let range = band.paragraph_range.clone();
                    if range.start == host
                        && (!picture_band
                            || Self::picture_band_flows_text_beside(
                                &paragraphs[range.clone()],
                                &band.line_segs,
                                width,
                                styles,
                                dpi,
                            ))
                    {
                        for ((paragraph, (rows, spaces)), preserved) in paragraphs[range.clone()]
                            .iter_mut()
                            .zip(band.line_segs.into_iter().zip(band.space_metrics))
                            .zip(band.preserved_stored)
                        {
                            if !preserved {
                                paragraph.publish_float_band_rows(rows, spaces);
                            }
                        }
                        host = range.end.max(host + 1);
                        continue;
                    }
                }
                host += 1;
            }
        }
        for paragraph in paragraphs {
            for control in &mut paragraph.controls {
                match control {
                    Control::Table(table) => {
                        for cell in &mut table.cells {
                            let padding = cell.effective_padding(&table.padding);
                            let content_width = (f64::from(cell.width)
                                - f64::from(padding.left)
                                - f64::from(padding.right))
                            .max(0.0)
                                * dpi
                                / 7200.0;
                            if admit_stored {
                                Self::project_cell_square_picture_band(
                                    &mut cell.paragraphs,
                                    content_width,
                                    None,
                                    styles,
                                    dpi,
                                );
                            }
                            Self::project_container_float_bands(
                                &mut cell.paragraphs,
                                content_width,
                                true,
                                admit_stored,
                                styles,
                                dpi,
                            );
                        }
                    }
                    Control::Header(header) => Self::project_container_float_bands(
                        &mut header.paragraphs,
                        width,
                        true,
                        admit_stored,
                        styles,
                        dpi,
                    ),
                    Control::Footer(footer) => Self::project_container_float_bands(
                        &mut footer.paragraphs,
                        width,
                        true,
                        admit_stored,
                        styles,
                        dpi,
                    ),
                    Control::Shape(shape) => {
                        let shape_width = shape.common().width;
                        if let Some(text) = shape.drawing_mut().and_then(|d| d.text_box.as_mut()) {
                            let content_width = (f64::from(shape_width)
                                - f64::from(text.margin_left)
                                - f64::from(text.margin_right))
                            .max(0.0)
                                * dpi
                                / 7200.0;
                            Self::project_container_float_bands(
                                &mut text.paragraphs,
                                content_width,
                                true,
                                admit_stored,
                                styles,
                                dpi,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// [#8399] rhwp 가 계산한 줄뿐인(또는 줄이 없는) 문단에 어울림 개체 밴드가 걸리면 그 밴드를
    /// 줄로 발행한다.
    ///
    /// 렌더 프레임은 그런 문단을 밴드 없이 전폭으로 채운다. HWPX 저장은 rhwp 가 계산한 줄(구현
    /// 태그)을 싣지 않고, HWP 저장본에는 밴드 줄의 출처 표지가 실리지 않는다. 그래서 편집 직후
    /// 밴드로 깎인 줄이 다시 열면 전폭이 되어 글이 개체 밑에 깔렸다. 한/글은 같은 파일을 열어
    /// 밴드로 줄을 깎는다. 편집 경로와 같은 소유자([`layout_picture_band`])가 밴드 범위의 **모든
    /// 문단이 원본 저장 줄을 갖지 않을 때만** 줄을 만든다 — 원본 저장 줄이 있는 문단은 그 줄이
    /// 권위다. 만든 줄은 구현 태그라 HWPX 로 다시 저장해도 실리지 않는다.
    fn project_unstored_float_bands(document: &mut Document, styles: &ResolvedStyleSet, dpi: f64) {
        let hwp3_layout = document.layout_profile().hwp3_layout();
        let hwpx_body = document.layout_profile().hwpx_container()
            && document.layout_profile().hwpx_stored_layout();
        for section in &mut document.sections {
            let page_def = section.section_def.page_def.clone();
            let initial_columns = Self::find_initial_column_def(&section.paragraphs);
            let container_layout = PageLayoutInfo::from_page_def(&page_def, &initial_columns, dpi);
            Self::project_container_float_bands(
                &mut section.paragraphs,
                container_layout.body_area.width,
                false,
                !hwp3_layout,
                styles,
                dpi,
            );
            let mut min_projected = None;
            let mut host_index = 0usize;
            while host_index < section.paragraphs.len() {
                let host = &section.paragraphs[host_index];
                if !crate::renderer::para_has_no_stored_line_segs(host)
                    || !host.controls.iter().any(control_owns_body_band)
                {
                    host_index += 1;
                    continue;
                }
                let column_def =
                    Self::find_column_def_for_paragraph(&section.paragraphs, host_index);
                let layout = PageLayoutInfo::from_page_def(&page_def, &column_def, dpi);
                let column_width = layout
                    .column_areas
                    .first()
                    .map(|area| area.width)
                    .unwrap_or(layout.body_area.width);
                let Some(band) = layout_picture_band(
                    &section.paragraphs,
                    host_index,
                    column_width,
                    styles,
                    dpi,
                    (layout.body_area.x, layout.body_area.y),
                ) else {
                    host_index += 1;
                    continue;
                };
                let range = band.paragraph_range.clone();
                if range.start != host_index {
                    host_index += 1;
                    continue;
                }
                let band_paragraphs = &section.paragraphs[range.clone()];
                // #7666 HWPX를 열 때 만든 전폭 줄에는 아직 그림의 위치가 없다.
                // 단 기준 어울림 그림은 문단 안과 다음 문단의 교차 줄까지 같은
                // 배제 영역에서 계산한다. HWP의 다단 그림은 기존 조판 경로에 둔다.
                // 단을 배정하기 전이라 첫 단 폭으로 투영한다. 단별 폭이 다르면
                // 다음 단에 첫 단의 줄 구분을 고정하지 않는다.
                let column_picture = hwpx_body
                    && layout
                        .column_areas
                        .iter()
                        .all(|area| area.width == column_width)
                    && host.controls.iter().any(|control| {
                        use crate::model::shape::{HorzRelTo, TextWrap, VertRelTo};
                        matches!(control, Control::Picture(picture)
                        if !picture.common.treat_as_char
                            && picture.common.text_wrap == TextWrap::Square
                            && picture.common.horz_rel_to == HorzRelTo::Column
                            && picture.common.vert_rel_to == VertRelTo::Para)
                    });
                let host_has_band_shape =
                    section.paragraphs[host_index]
                        .controls
                        .iter()
                        .any(|control| {
                            matches!(control, Control::Shape(_)) && control_owns_body_band(control)
                        });
                let host_has_block_picture = !host.text.trim().is_empty()
                    && host.controls.iter().any(|control| {
                        matches!(control, Control::Picture(picture)
                            if crate::renderer::float_placement::is_para_topbottom_float(&picture.common))
                    });
                if (host_has_band_shape
                    && band_paragraphs
                        .iter()
                        .all(|paragraph| paragraph.line_segs.is_empty()))
                    || ((host_has_block_picture || column_picture)
                        && band_paragraphs
                            .iter()
                            .all(crate::renderer::para_has_no_stored_line_segs))
                {
                    // 줄이 하나도 없다(HWPX) — 렌더 프레임 대신 밴드 소유자가 줄을 낸다.
                    for (paragraph, (line_segs, space_metrics)) in section.paragraphs[range.clone()]
                        .iter_mut()
                        .zip(band.line_segs.into_iter().zip(band.space_metrics))
                    {
                        paragraph.publish_float_band_rows(line_segs, space_metrics);
                    }
                    if host_has_block_picture || column_picture {
                        crate::renderer::composer::recalculate_section_vpos_with_start(
                            &mut section.paragraphs,
                            range.start,
                            Some(range.clone()),
                            crate::renderer::composer::SectionReflowStart {
                                stored_end: None,
                                retained_origin: None,
                                edited: false,
                                successor_lead: None,
                                split_lead: None,
                                previous_shape: None,
                            },
                            styles,
                            dpi,
                            hwp3_layout,
                        );
                    } else {
                        min_projected.get_or_insert(range.start);
                    }
                } else if band_paragraphs
                    .iter()
                    .all(crate::renderer::para_has_no_stored_line_segs)
                    && band_paragraphs
                        .iter()
                        .zip(&band.line_segs)
                        .all(|(paragraph, rows)| {
                            Self::same_row_partition(&paragraph.line_segs, rows)
                        })
                {
                    // rhwp 가 계산해 저장한 줄(HWP)을 밴드가 그대로 재현한다 — 그 줄이 밴드 줄이다.
                    // 줄은 바꾸지 않고 출처 표지만 되살린다. 재현하지 못하면 다른 소유자의 줄이다.
                    for paragraph in &mut section.paragraphs[range.clone()] {
                        paragraph.layout_float_band = true;
                    }
                } else {
                    host_index += 1;
                    continue;
                }
                host_index = range.end.max(host_index + 1);
            }
            if let Some(start) = min_projected {
                crate::renderer::composer::recalculate_section_vpos(
                    &mut section.paragraphs,
                    start,
                    None,
                    None,
                    styles,
                    dpi,
                    hwp3_layout,
                );
            }
        }
    }

    /// 두 줄 사다리가 같은 글자 분할·줄 조각을 갖는가 — 세로 위치는 구역 사다리가 정한다.
    fn same_row_partition(
        stored: &[crate::model::paragraph::LineSeg],
        projected: &[crate::model::paragraph::LineSeg],
    ) -> bool {
        stored.len() == projected.len()
            && stored.iter().zip(projected).all(|(a, b)| {
                a.text_start == b.text_start
                    && a.column_start == b.column_start
                    && a.segment_width == b.segment_width
                    && a.line_height == b.line_height
            })
    }

    /// HWP5 -> HWPX export가 넣은 LineSeg 부재 marker는 reflow gate에서만 사용한다.
    /// 레이아웃은 HWP5 원본과 같은 `line_segs.is_empty()` 경로를 타야 하므로 로드 직후 제거한다.
    fn clear_missing_lineseg_placeholders(document: &mut Document) {
        for section in &mut document.sections {
            for para in &mut section.paragraphs {
                Self::clear_missing_lineseg_placeholder_in_paragraph(para);
            }
            for master_page in &mut section.section_def.master_pages {
                for para in &mut master_page.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
        }
    }

    fn clear_missing_lineseg_placeholder_in_paragraph(para: &mut Paragraph) {
        for ctrl in &mut para.controls {
            Self::clear_missing_lineseg_placeholders_in_control(ctrl);
        }
        if para.line_segs.len() == 1 && para.line_segs[0].is_missing_lineseg_placeholder() {
            para.line_segs.clear();
        }
    }

    fn clear_missing_lineseg_placeholders_in_control(ctrl: &mut Control) {
        match ctrl {
            Control::Table(table) => {
                for cell in &mut table.cells {
                    for para in &mut cell.paragraphs {
                        Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                    }
                }
                if let Some(caption) = &mut table.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            Control::Shape(shape) => Self::clear_missing_lineseg_placeholders_in_shape(shape),
            Control::Picture(picture) => {
                if let Some(caption) = &mut picture.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            Control::Equation(eq) => {
                if let Some(caption) = &mut eq.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            Control::Header(header) => {
                for para in &mut header.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            Control::Footer(footer) => {
                for para in &mut footer.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            Control::Footnote(footnote) => {
                for para in &mut footnote.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            Control::Endnote(endnote) => {
                for para in &mut endnote.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            Control::HiddenComment(comment) => {
                for para in &mut comment.paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            Control::Field(field) => {
                for para in &mut field.memo_paragraphs {
                    Self::clear_missing_lineseg_placeholder_in_paragraph(para);
                }
            }
            _ => {}
        }
    }

    fn clear_missing_lineseg_placeholders_in_shape(shape: &mut ShapeObject) {
        match shape {
            ShapeObject::Line(line) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut line.drawing)
            }
            ShapeObject::Rectangle(rect) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut rect.drawing)
            }
            ShapeObject::Ellipse(ellipse) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut ellipse.drawing)
            }
            ShapeObject::Arc(arc) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut arc.drawing)
            }
            ShapeObject::Polygon(polygon) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut polygon.drawing)
            }
            ShapeObject::Curve(curve) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut curve.drawing)
            }
            ShapeObject::Group(group) => {
                for child in &mut group.children {
                    Self::clear_missing_lineseg_placeholders_in_shape(child);
                }
                if let Some(caption) = &mut group.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            ShapeObject::Picture(picture) => {
                if let Some(caption) = &mut picture.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            ShapeObject::Chart(chart) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut chart.drawing);
                if let Some(caption) = &mut chart.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
            ShapeObject::Ole(ole) => {
                Self::clear_missing_lineseg_placeholders_in_drawing(&mut ole.drawing);
                if let Some(caption) = &mut ole.caption {
                    Self::clear_missing_lineseg_placeholders_in_caption(caption);
                }
            }
        }
    }

    fn clear_missing_lineseg_placeholders_in_drawing(drawing: &mut DrawingObjAttr) {
        if let Some(text_box) = &mut drawing.text_box {
            for para in &mut text_box.paragraphs {
                Self::clear_missing_lineseg_placeholder_in_paragraph(para);
            }
        }
        if let Some(caption) = &mut drawing.caption {
            Self::clear_missing_lineseg_placeholders_in_caption(caption);
        }
    }

    fn clear_missing_lineseg_placeholders_in_caption(caption: &mut Caption) {
        for para in &mut caption.paragraphs {
            Self::clear_missing_lineseg_placeholder_in_paragraph(para);
        }
    }

    /// Native HWP의 순수 빈 셀 문단 복원을 중첩 표에도 적용한다.
    ///
    /// 바깥 표만 처리하면 중첩 셀의 NO_LS 빈 문단이 높이 0으로 남아,
    /// 뒤따르는 TAC 그림이 앞쪽 페이지의 잔여 공간에 잘못 들어간다(#6776).
    /// 기존 #2195와 동일하게 텍스트/컨트롤 호스트와 대각선 셀은 제외하고,
    /// 저장 줄 및 구역의 0높이 줄 권위도 그대로 보존한다.
    fn reflow_nested_native_empty_cell_paragraphs(
        para: &mut Paragraph,
        styles: &ResolvedStyleSet,
        dpi: f64,
        section_sized: bool,
    ) {
        for control in &mut para.controls {
            let Control::Table(table) = control else {
                continue;
            };
            let owner_widths = table.paragraph_frame_owner_widths();
            let table_padding = table.padding;
            let bf_has_diagonal = |id: u16| {
                id != 0
                    && styles
                        .border_styles
                        .get((id as usize).saturating_sub(1))
                        .is_some_and(crate::renderer::layout::border_style_has_diagonal)
            };
            for (cell, owner_width) in table.cells.iter_mut().zip(owner_widths) {
                let Some(inner_width) =
                    cell_line_frame::inline_extent_px(cell, owner_width, &table_padding, dpi)
                else {
                    continue;
                };
                let diagonal = bf_has_diagonal(cell.border_fill_id)
                    || table.zones.iter().any(|zone| {
                        zone.start_row <= cell.row
                            && cell.row <= zone.end_row
                            && zone.start_col <= cell.col
                            && cell.col <= zone.end_col
                            && bf_has_diagonal(zone.border_fill_id)
                    });
                for child_para in &mut cell.paragraphs {
                    if !diagonal
                        && Self::cell_paragraph_is_sizeless_empty(child_para)
                        && Self::needs_line_seg_reflow_in_scope(child_para, true, section_sized)
                    {
                        reflow_line_segs(
                            child_para,
                            // [#7407] 칸 내용 상자도 본문과 **같은** 문단 여백 계약을 쓴다. 여백을 빼지
                            // 않으면 같은 문단이 본문일 때와 칸일 때 다른 상자를 받는다 — 칸 31 에서
                            // 줄 폭이 한/글의 39208 대신 40808 이 되어 줄마다 한 글자를 더 먹었다.
                            ParagraphBox::content_for_style(
                                inner_width,
                                styles.para_styles.get(child_para.para_shape_id as usize),
                                dpi,
                            )
                            .with_line_wrap_squeeze(
                                cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                            ),
                            styles,
                            dpi,
                        );
                    }
                    Self::reflow_nested_native_empty_cell_paragraphs(
                        child_para,
                        styles,
                        dpi,
                        section_sized,
                    );
                }
            }
        }
    }

    /// HWPX RowBreak 표 셀의 합성 lineSeg를 셀에 저장된 세로 정보와 맞춘다.
    ///
    /// HWPX는 표 셀 안의 문단별 `<hp:linesegarray>`를 생략하면서도, 셀 높이와 마지막
    /// 빈 anchor 문단에는 한컴이 계산한 세로 기준선을 남기는 경우가 있다. 셀의 명시
    /// 높이에 비해 합성 lineSeg가 부족하면 쪽 나눔 후 다음 페이지 표 조각의 줄 수가
    /// 모자라므로, 다음 문서 속성만 근거로 부족한 줄을 보강한다.
    ///
    /// - RowBreak 표 셀의 `height`
    /// - 문단 `ParaShape.spacing_before`
    /// - 합성 lineSeg의 `line_height + line_spacing`
    /// - 셀 끝의 저장 anchor lineSeg (`vertical_pos > 0`, implementation tag 없음)
    fn fit_hwpx_rowbreak_synthetic_cell_lines(
        cell: &mut crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) {
        if cell.height == 0 || cell.paragraphs.len() < 2 {
            return;
        }

        let is_synthetic = |seg: &LineSeg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
        let para_is_synthetic = |para: &Paragraph| {
            !para.text.is_empty()
                && !para.line_segs.is_empty()
                && para.line_segs.iter().all(is_synthetic)
        };
        let has_stored_anchor = cell.paragraphs.last().is_some_and(|para| {
            para.text.is_empty()
                && para.controls.is_empty()
                && para.line_segs.len() == 1
                && !is_synthetic(&para.line_segs[0])
                && para.line_segs[0].vertical_pos > 0
                && para.line_segs[0].segment_width > 0
        });
        // 선언 셀 높이의 빈 공간은 추가 글줄의 증거가 아니다. 실제 저장
        // anchor가 없는 셀은 재조판한 줄 경계를 그대로 사용한다.
        // 칸 중간의 빈 문단은 그 앞 줄까지만 증언하고 칸 끝까지 줄이 찼다고 말하지 않는다.
        if !has_stored_anchor {
            return;
        }
        if !cell.paragraphs.iter().any(para_is_synthetic) {
            return;
        }

        let spacing_before_hu = |para: &Paragraph| -> i32 {
            styles
                .para_styles
                .get(para.para_shape_id as usize)
                .map(|ps| px_to_hwpunit(ps.spacing_before, dpi).max(0))
                .unwrap_or(0)
        };

        let paragraph_height = |para: &Paragraph| -> i32 {
            if para.line_segs.is_empty() {
                return 0;
            }
            let spacing_before = spacing_before_hu(para);
            if para.text.is_empty() && para.controls.is_empty() {
                return spacing_before + para.line_segs[0].line_height.max(0);
            }
            spacing_before
                + para
                    .line_segs
                    .iter()
                    .map(|seg| (seg.line_height + seg.line_spacing).max(0))
                    .sum::<i32>()
        };

        let mut current_height: i32 = cell.paragraphs.iter().map(paragraph_height).sum();
        let target_height = cell.height.min(i32::MAX as u32) as i32;
        if current_height >= target_height {
            return;
        }

        let nominal_advance = cell
            .paragraphs
            .iter()
            .filter(|para| para_is_synthetic(para))
            .flat_map(|para| para.line_segs.iter())
            .map(|seg| seg.line_height + seg.line_spacing)
            .filter(|advance| *advance > 0)
            .min()
            .unwrap_or(0);
        if nominal_advance <= 0 {
            return;
        }

        let capacity_hint = cell
            .paragraphs
            .iter()
            .filter(|para| para_is_synthetic(para) && para.line_segs.len() >= 2)
            .filter_map(|para| para.line_segs.get(1).map(|seg| seg.text_start))
            .filter(|text_start| *text_start > 0)
            .min();

        // 앞뒤 문단의 저장 줄이 이 문단에 꼭 한 줄을 남겨 두었으면 한컴도 한 줄로 조판한
        // 것이다. 셀 높이가 남아도 그 문단에는 줄을 더하지 않는다.
        let neighbours_leave_one_line = |idx: usize| {
            let stored_line = |line: &&LineSeg| !is_synthetic(line);
            let before = idx
                .checked_sub(1)
                .and_then(|before| cell.paragraphs[before].line_segs.last())
                .filter(stored_line);
            let after = cell
                .paragraphs
                .get(idx + 1)
                .and_then(|after| after.line_segs.first().map(|line| (after, line)))
                .filter(|(_, line)| !is_synthetic(line));
            let (Some(before), Some((after_para, after))) = (before, after) else {
                return false;
            };
            let room = i64::from(after.vertical_pos)
                - i64::from(before.vertical_pos)
                - i64::from(before.line_height)
                - i64::from(before.line_spacing);
            let own = i64::from(paragraph_height(&cell.paragraphs[idx]))
                + i64::from(spacing_before_hu(after_para));
            (room - own).abs() <= 1
        };

        let mut candidates: Vec<usize> = cell
            .paragraphs
            .iter()
            .enumerate()
            .filter_map(|(idx, para)| {
                if para_is_synthetic(para)
                    && para.line_segs.len() == 1
                    && !neighbours_leave_one_line(idx)
                {
                    Some((idx, para.text.chars().count()))
                } else {
                    None
                }
            })
            .filter(|(_, text_len)| *text_len > 1)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|(idx, _)| idx)
            .collect();
        candidates.sort_by(|a, b| {
            let len_a = cell.paragraphs[*a].text.chars().count();
            let len_b = cell.paragraphs[*b].text.chars().count();
            len_b.cmp(&len_a).then_with(|| a.cmp(b))
        });

        for para_idx in candidates {
            if current_height + nominal_advance > target_height {
                break;
            }
            if Self::append_synthetic_cell_line(&mut cell.paragraphs[para_idx], capacity_hint) {
                current_height += nominal_advance;
            }
        }
    }

    fn append_synthetic_cell_line(para: &mut Paragraph, capacity_hint: Option<u32>) -> bool {
        if para.line_segs.len() != 1 {
            return false;
        }
        let first = para.line_segs[0].clone();
        if first.line_height + first.line_spacing <= 0 {
            return false;
        }
        let text_unit_len = para.char_count.saturating_sub(1);
        if text_unit_len <= 1 {
            return false;
        }
        let split_start = capacity_hint
            .unwrap_or(text_unit_len.saturating_sub(1))
            .min(text_unit_len.saturating_sub(1))
            .max(1);
        if split_start <= first.text_start {
            return false;
        }
        let mut second = first.clone();
        second.text_start = split_start;
        second.vertical_pos = first.vertical_pos + first.line_height + first.line_spacing;
        para.line_segs.push(second);
        // [#4677] 조판 전용 보강 줄 — HWP5 저장에는 나가지 않는다.
        para.layout_only_fill_lines += 1;
        true
    }

    /// 사용자 명시 요청에 의한 더 넓은 reflow 판정 (#177).
    ///
    /// `needs_line_seg_reflow` (명백한 미계산) + 다음 케이스 포함:
    /// - 텍스트가 있는데 line_segs 가 비어있음 (LinesegArrayEmpty)
    ///
    /// 이 함수는 `reflow_linesegs_on_demand` 에서만 사용되며, 자동 파싱 경로에는 영향 없음.
    fn needs_reflow_broadly(para: &crate::model::paragraph::Paragraph) -> bool {
        if !para.text.is_empty() && para.line_segs.is_empty() {
            return true;
        }
        if Self::needs_line_seg_reflow(para, false) {
            return true;
        }
        false
    }

    /// 사용자 명시 요청에 의한 전체 lineseg reflow (#177).
    ///
    /// `validate_linesegs` 에 기록된 경고 대상 문단들 중 명백히 reflow 가능한 것을 처리한다.
    /// 기본 파싱 경로의 `reflow_zero_height_paragraphs` 와 달리 이 메서드는
    /// 사용자가 UI에서 "자동 보정" 을 명시적으로 선택했을 때만 호출되어야 한다.
    /// `LinesegTextRunReflow` 는 한컴이 계산한 1개 lineseg 를 강제로 다시 풀면
    /// 페이지 수가 바뀔 수 있으므로 경고만 남기고 자동 보정 대상에서 제외한다.
    ///
    /// 반환값: 실제로 reflow 된 문단 개수 (본문 + 셀 내부 합계).
    pub fn reflow_linesegs_on_demand(&mut self) -> usize {
        if self.validation_report.is_empty() {
            return 0;
        }

        // 스타일은 재해소해도 동일 결과이므로 재계산하여 borrow 충돌 회피.
        let styles = self.resolve_render_styles();
        let dpi = self.dpi;
        let mut reflowed = 0usize;
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();

        for section in &mut self.document.sections {
            let page_def = &section.section_def.page_def;
            let column_def = Self::find_initial_column_def(&section.paragraphs);
            let layout = PageLayoutInfo::from_page_def(page_def, &column_def, dpi);
            let col_width = layout
                .column_areas
                .first()
                .map(|a| a.width)
                .unwrap_or(layout.body_area.width);

            let mut min_reflowed_idx: Option<usize> = None;
            let mut latest_non_tac_picture_host = None;
            let mut pi = 0usize;
            while pi < section.paragraphs.len() {
                if section.paragraphs[pi]
                    .controls
                    .iter()
                    .any(control_owns_body_band)
                {
                    latest_non_tac_picture_host = Some(pi);
                }
                if Self::needs_reflow_broadly(&section.paragraphs[pi]) {
                    // A damaged successor can still belong to a stored
                    // Picture host. The forward walk records the latest
                    // possible owner, resolves its own physical column, and
                    // only claims this row when the completed projection
                    // contains it.
                    let mut tracked_picture_band_rejected = false;
                    let picture_band = if let Some(host_index) = latest_non_tac_picture_host {
                        let picture_column_def =
                            Self::find_column_def_for_paragraph(&section.paragraphs, host_index);
                        let picture_layout =
                            PageLayoutInfo::from_page_def(page_def, &picture_column_def, dpi);
                        let picture_col_width = picture_layout
                            .column_areas
                            .first()
                            .map(|area| area.width)
                            .unwrap_or(picture_layout.body_area.width);
                        let picture_band = layout_picture_band(
                            &section.paragraphs,
                            host_index,
                            picture_col_width,
                            &styles,
                            dpi,
                            (layout.body_area.x, layout.body_area.y),
                        );
                        // A tracked host keeps ownership until a complete
                        // projection proves that its band already ended.
                        match picture_band {
                            Some(band) if band.paragraph_range.contains(&pi) => Some(band),
                            Some(band) if band.paragraph_range.end <= pi => {
                                latest_non_tac_picture_host = None;
                                None
                            }
                            _ => {
                                tracked_picture_band_rejected = true;
                                None
                            }
                        }
                    } else {
                        None
                    };
                    if let Some(band) = picture_band {
                        let paragraph_range = band.paragraph_range;
                        let band_len = paragraph_range.len();
                        debug_assert_eq!(band.line_segs.len(), band_len);
                        for (paragraph, (line_segs, space_metrics)) in section.paragraphs
                            [paragraph_range.clone()]
                        .iter_mut()
                        .zip(band.line_segs.into_iter().zip(band.space_metrics))
                        {
                            paragraph.publish_float_band_rows(line_segs, space_metrics);
                        }
                        reflowed += band_len;
                        min_reflowed_idx =
                            Some(min_reflowed_idx.map_or(paragraph_range.start, |start| {
                                start.min(paragraph_range.start)
                            }));
                        pi = paragraph_range.end;
                        continue;
                    }
                    if tracked_picture_band_rejected {
                        break;
                    }

                    // A non-TAC Picture host owns a possible multi-paragraph
                    // exclusion. If its complete band cannot be represented,
                    // do not publish a scalar host row and leave the source
                    // geometry intact for the caller's existing path.
                    if section.paragraphs[pi]
                        .controls
                        .iter()
                        .any(control_owns_body_band)
                    {
                        break;
                    }

                    let para = &mut section.paragraphs[pi];
                    let para_style = styles.para_styles.get(para.para_shape_id as usize);
                    // 본문: 열 상자.
                    reflow_line_segs(
                        para,
                        ParagraphBox::body_for_style(col_width, para_style, dpi),
                        &styles,
                        dpi,
                    );
                    reflowed += 1;
                    min_reflowed_idx.get_or_insert(pi);
                }
                // 표 셀 내부 문단도 동일 처리
                for ctrl in &mut section.paragraphs[pi].controls {
                    if let Control::Table(ref mut table) = ctrl {
                        let owner_widths = table.paragraph_frame_owner_widths();
                        let table_padding = table.padding;
                        for (cell, owner_width) in table.cells.iter_mut().zip(owner_widths) {
                            let Some(cell_inner_width) = cell_line_frame::inline_extent_px(
                                cell,
                                owner_width,
                                &table_padding,
                                dpi,
                            ) else {
                                continue;
                            };
                            for cell_para in &mut cell.paragraphs {
                                if Self::needs_reflow_broadly(cell_para) {
                                    // 셀 내용 상자 — 위와 같은 이유로 미스냅.
                                    reflow_line_segs(
                                        cell_para,
                                        // [#7407] 칸 내용 상자도 본문과 **같은** 문단 여백 계약을 쓴다. 여백을 빼지
                                        // 않으면 같은 문단이 본문일 때와 칸일 때 다른 상자를 받는다 — 칸 31 에서
                                        // 줄 폭이 한/글의 39208 대신 40808 이 되어 줄마다 한 글자를 더 먹었다.
                                        ParagraphBox::content_for_style(
                                            cell_inner_width,
                                            styles
                                                .para_styles
                                                .get(cell_para.para_shape_id as usize),
                                            dpi,
                                        )
                                        .with_line_wrap_squeeze(
                                            cell.line_wrap
                                                == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                                        ),
                                        &styles,
                                        dpi,
                                    );
                                    reflowed += 1;
                                }
                            }
                        }
                    }
                }
                pi += 1;
            }

            // [Task #927] reflow 후 vpos 일관성 재계산 — 본문 paragraphs 만.
            // 빈 lineseg 였던 문단들은 reflow 시 vpos_start=0 으로 시작하여 후속 문단
            // 의 vpos 연속성이 깨짐. paginator 의 vpos_h 기반 current_height 조정이
            // 잘못된 값으로 적용되어 페이지가 과다 분할되는 회귀의 원인.
            if let Some(start) = min_reflowed_idx {
                crate::renderer::composer::recalculate_section_vpos(
                    &mut section.paragraphs,
                    start,
                    None,
                    None,
                    &self.styles,
                    self.dpi,
                    doc_hwp3_layout,
                );
            }
        }

        if reflowed > 0 {
            // 재구성 · 페이지네이션 재실행 필요
            self.rebuild_resolved_styles();
            self.rebuild_embedded_exact_font_sources();
            self.recompose_all_with_horizontal_shaping();
            let sec_count = self.document.sections.len();
            self.dirty_sections = vec![true; sec_count];
            self.paginate();
        }

        reflowed
    }

    /// 내장 템플릿에서 빈 문서 생성 (네이티브)
    pub fn create_blank_document_native(&mut self) -> Result<String, HwpError> {
        const BLANK_TEMPLATE: &[u8] = include_bytes!("../../../saved/blank2010.hwp");

        let document = crate::parser::parse_hwp(BLANK_TEMPLATE)
            .map_err(|e| HwpError::InvalidFile(e.to_string()))?;

        let composed = document
            .sections
            .iter()
            .map(|s| compose_section(s))
            .collect();
        let sec_count = document.sections.len();

        self.document = document;
        self.pending_cell_format_vpos = false;
        self.canvas_metrics = None;
        self.render_normalization.text_reflowed_tables.clear();
        self.bump_bin_data_epoch();
        self.rebuild_resolved_styles();
        self.composed = composed;
        self.clipboard = None;
        self.table_transpose_clipboard = None;
        self.aside_table_transpose_clipboard = None;
        self.dirty_sections = vec![true; sec_count];
        self.measured_tables = Vec::new();
        self.measured_sections = Vec::new();
        self.dirty_paragraphs = Vec::new();
        self.para_column_map = Vec::new();
        self.invalidate_page_tree_cache();
        self.snapshot_store.clear();
        self.next_snapshot_id = 0;
        self.source_format = crate::parser::FileFormat::Hwp;
        self.hml_metadata = None;
        #[cfg(feature = "pdf-import")]
        {
            self.pdf_metadata = None;
        }
        self.validation_report = ValidationReport::new();

        self.convert_to_editable_native()?;
        self.rebuild_embedded_exact_font_sources();
        self.recompose_all_with_horizontal_shaping();
        self.paginate();

        self.capture_loaded_source_frames();
        Ok(self.get_document_info())
    }

    pub(crate) fn owns_section_line_cache(&self, index: usize) -> bool {
        self.effective_layout_profile()
            .hwp5_stored_pagination_layout()
            && self
                .document
                .sections
                .get(index)
                .and_then(|section| section.raw_stream.as_deref())
                .is_some_and(|body| {
                    crate::model::line_seg_tags::owns_managed_cache(&self.document, body)
                })
    }

    fn managed_line_cache_updates(&self) -> ManagedLineCachePlan {
        match self.managed_line_cache_updates_with_storage(&crate::storage::Unbounded) {
            Ok(plan) => plan,
            Err(never) => match never {},
        }
    }

    /// 첫 유효 셀 편집은 표시 중인 관리 캐시를 같은 편집 메트릭으로 인계한다.
    /// 원본 raw의 해제·Undo 복원 판정은 기존 편집 종료 지점이 계속 소유한다.
    pub(crate) fn materialize_managed_cell_metrics_for_edit(&mut self, section_index: usize) {
        let revision = self
            .render_normalization
            .section_revisions
            .get(section_index)
            .copied()
            .unwrap_or(0);
        if !self
            .render_normalization
            .sections
            .get(section_index)
            .and_then(Option::as_ref)
            .is_some_and(|section| section.source_revision == revision)
        {
            return;
        }
        if !self.owns_section_line_cache(section_index) {
            return;
        }
        // 같은 첫 편집의 여러 mutable 접근에서 구역 전체를 반복 스캔하지 않는다.
        // 기존 호환 투영도 편집 종료 시 현재 revision으로 다시 파생한다.
        self.invalidate_render_normalization_section(section_index);
        let paragraphs = match crate::renderer::render_normalization::stored_text_metrics::managed_cells_for_export_with_storage(
            &self.document.sections[section_index].paragraphs,
            &self.styles,
            self.dpi,
            &crate::storage::Unbounded,
        ) {
            Ok(Some(paragraphs)) => paragraphs,
            Ok(None) => return,
            Err(never) => match never {},
        };
        self.document.sections[section_index].paragraphs = paragraphs;
        self.layout_engine.clear_layout_caches();
        if let Some(dirty) = self.dirty_paragraphs.get_mut(section_index) {
            *dirty = None;
        }
        self.mark_section_dirty(section_index);
        self.invalidate_page_tree_cache();
    }

    fn managed_line_cache_updates_with_storage<S: crate::storage::Storage>(
        &self,
        storage: &S,
    ) -> Result<ManagedLineCachePlan, S::Error> {
        let mut plan = Vec::new();
        for (index, section) in self.document.sections.iter().enumerate() {
            if self.owns_section_line_cache(index) {
                if let Some(paragraphs) = crate::renderer::render_normalization::stored_text_metrics::managed_cells_for_export_with_storage(
                    &section.paragraphs, &self.styles, self.dpi, storage,
                )? {
                    storage.push(&mut plan, (index, paragraphs))?;
                }
            }
        }
        Ok(plan)
    }

    /// 같은 메트릭 생산자의 캐시만 저장 사본에 발행한다. 편집 IR과 다른 렌더
    /// 호환 투영은 보존하고, 뒤의 포맷 lowering·쪽 경계 갱신은 이 사본을 소비한다.
    fn apply_managed_line_cache_updates(snapshot: &mut Document, plan: ManagedLineCachePlan) {
        for (index, paragraphs) in plan {
            let section = &mut snapshot.sections[index];
            section.paragraphs = paragraphs;
            section.raw_stream = None;
        }
    }

    /// Document IR을 HWP 5.0 CFB 바이너리로 직렬화 (네이티브 에러 타입)
    pub fn export_hwp_native(&self) -> Result<Vec<u8>, HwpError> {
        // PDF has no original HWP wire metadata to preserve. Both public save
        // entry points must use the same format-lowered, disposable snapshot.
        if self.source_format == crate::parser::FileFormat::Pdf {
            return self.export_hwp_with_adapter();
        }
        // [#7114] 어댑터 없는 경로도 같은 저장 프레임을 낸다 — 두 진입점이 다른 조판을
        // 저장하면 «저장본을 다시 열면 배치가 달라진다» 가 경로마다 갈린다.
        // 재래핑된 표가 없으면 복제 없이 live IR 을 그대로 쓴다.
        let grown_tables = self.grown_table_heights();
        let grows_tables = grown_tables.iter().any(Option::is_some);
        let page_starts = self.shifted_page_starts();
        let nested_starts = self.nested_row_page_starts();
        let cache_updates = self.managed_line_cache_updates();
        let has_hf_field_markers =
            super::header_footer_ops::has_header_footer_field_markers(&self.document);
        if !grows_tables
            && page_starts.is_empty()
            && nested_starts.is_empty()
            && self.render_normalization.text_reflowed_tables.is_empty()
            && cache_updates.is_empty()
            && !has_hf_field_markers
        {
            return self
                .with_edit_orphaned_bin_data_pruned(
                    &self.document,
                    true,
                    crate::serializer::serialize_document,
                )
                .map_err(|e| HwpError::RenderError(e.to_string()));
        }
        let mut snapshot = self.document.clone();
        Self::apply_managed_line_cache_updates(&mut snapshot, cache_updates);
        // [#9878] 줄 캐시 갱신은 문단을 live IR 사본으로 바꾸므로 그 뒤에 정리해야 옮긴
        // 그림 참조 번호가 남는다. 뒤의 단계는 줄·높이만 고친다.
        self.prune_edit_orphaned_bin_data(&mut snapshot, true);
        grown_table_heights::apply_grown_table_heights(&mut snapshot, &grown_tables);
        self.write_page_starts(&mut snapshot, &page_starts);
        Self::write_nested_row_page_starts(&mut snapshot, &nested_starts);
        self.writeback_reflowed_table_frames(&mut snapshot);
        // [#9871] 머리말/꼬리말 필드 마커도 adapter 저장(`try_prepare_hwp_export_snapshot`)과
        // 같은 컨트롤로 바꾼다. 마커를 그대로 쓰면 HWP 문단이 깨진다(#7528).
        super::header_footer_ops::lower_header_footer_field_markers(
            &mut snapshot,
            &self.file_name,
            false,
        );
        crate::serializer::serialize_document(&snapshot)
            .map_err(|e| HwpError::RenderError(e.to_string()))
    }

    /// Run format lowering and serialization against one disposable snapshot.
    ///
    /// The adapter may insert controls, rewrite image tone values, and rebuild
    /// raw DocInfo caches. None of those output-format decisions are allowed to
    /// become the editable document after save.
    /// [#7114] 재래핑된 표의 저장 `LINE_SEG` 프레임을 **실제 조판 컷**으로 되쓴다.
    ///
    /// 셀 텍스트를 편집하면 그 셀의 줄 구성이 바뀌지만, 저장 사다리가 적어 둔 쪽 경계는
    /// 편집 전 줄 자리에 그대로 남는다. 조판은 이 사실을 이미 알고 있어 — 편집 관문이
    /// 남긴 `render_normalization.table_text_reflowed` 가 그 표의 저장 프레임 꼬리 흡수를
    /// 막는다 — 편집 직후 화면은 옳다. 그러나 그 판단은 메모리에만 있고 파일에는 실리지
    /// 않아, 저장본을 다시 열면 **조판기 자신이 기각한 프레임**을 근거로 꼬리를 흡수한다.
    /// 첫 조각이 한 유닛 더 차면서 표가 통째로 다음 쪽으로 밀린다(115 → 116쪽).
    ///
    /// 여기서 pagination 이 확정한 조각 시작(`PageItem::PartialTable::start_cut`)을 저장
    /// 사다리의 되감김 위치로 옮긴다. 컷 판정과 저장이 같은 `cell_units` 결과를 소비하므로
    /// 재열기 배치가 편집 직후 배치와 **구성적으로** 같아진다 — 값을 맞추는 게 아니라 같은
    /// 결과를 쓰는 것이다.
    ///
    /// 되쓰기는 저장 스냅숏에서만 일어나며 live IR 은 건드리지 않는다. 컷 서수 공간이 행
    /// 공간이 아닌 조각(rowspan 블록 분할·중첩 행 커서)은 이 매핑으로 줄 자리를 정할 수
    /// 없으므로 그 표의 사다리를 그대로 둔다 — 종전 동작이다.
    fn writeback_reflowed_table_frames(&self, snapshot: &mut Document) {
        match self.writeback_reflowed_table_frames_with_storage(
            snapshot,
            true,
            &crate::storage::Unbounded,
        ) {
            Ok(v) => v,
            Err(never) => match never {},
        }
    }

    pub(crate) fn writeback_reflowed_table_frames_with_storage<S: crate::storage::Storage>(
        &self,
        snapshot: &mut Document,
        write_parent_frames: bool,
        storage: &S,
    ) -> Result<(), S::Error> {
        use self::reflowed_table_frames::{
            generated_block_host_lines_with_storage, mark_generated_host_lines,
            write_reflowed_nested_source_frames, CellFrameWriteback,
        };
        use crate::document_core::tac_host_rows::SplitAt;
        use crate::model::control::Control;
        use crate::renderer::layout::{table_layout::CellUnitLineAnchor, LayoutEngine};
        use crate::renderer::pagination::PageItem;
        use std::collections::{BTreeMap, BTreeSet};

        // 줄 구성은 그대로인데 편집으로 밀려 나뉘는 자리가 바뀐 표도 새 자리를 적는다.
        let moved_tables = self.moved_split_tables();
        if self.render_normalization.text_reflowed_tables.is_empty() && moved_tables.is_empty() {
            return Ok(());
        }

        // 1단계 — 고칠 자리를 live IR 에서 정한다. 유닛 캐시가 live 셀 포인터로 메모이즈
        // 돼 있으므로 스냅숏 포인터를 캐시에 넣지 않는다.
        let mut plans: Vec<CellFrameWriteback> = Vec::new();
        let mut first_pieces: Vec<((usize, usize, usize), i32)> = Vec::new();
        for (section_idx, section) in self.document.sections.iter().enumerate() {
            let Some(pagination) = self.pagination.get(section_idx) else {
                continue;
            };
            let _tabs = self
                .styles
                .section_tab_scope(section.section_def.default_tab_spacing, self.dpi);
            for (para_idx, paragraph) in section.paragraphs.iter().enumerate() {
                for (control_idx, control) in paragraph.controls.iter().enumerate() {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    let split_at = moved_tables
                        .get(&(section_idx, para_idx, control_idx))
                        .copied();
                    let moved = split_at.is_some();
                    let reflowed =
                        self.table_text_reflowed_path_exists(section_idx, para_idx, control_idx);
                    if !reflowed && !moved {
                        continue;
                    }
                    let writes_height_only = !reflowed && split_at == Some(SplitAt::RowEnd);
                    let mut first_piece = None;
                    let mut per_cell: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
                    let mut unmappable = false;
                    let mut opening_layout = None;
                    let mut cut_engine = None;
                    let open_engine = |layout| {
                        let engine = LayoutEngine::new(self.dpi);
                        engine.set_layout_profile(self.effective_layout_profile());
                        engine.set_section_column_spacing_hu(i32::from(
                            section.section_def.column_spacing,
                        ));
                        engine.prime_column_layout_env(layout);
                        engine.set_render_normalization_overlay(std::sync::Arc::clone(
                            &self.render_normalization.overlay,
                        ));
                        engine
                    };
                    for page in &pagination.pages {
                        for column in &page.column_contents {
                            for item in &column.items {
                                let PageItem::PartialTable {
                                    para_index,
                                    control_index,
                                    start_row,
                                    end_row,
                                    is_continuation,
                                    start_cut,
                                    end_cut,
                                    start_cut_is_block,
                                    row_cursor_is_nested,
                                    end_row_height_override,
                                    ..
                                } = item
                                else {
                                    continue;
                                };
                                if *para_index != para_idx || *control_index != control_idx {
                                    continue;
                                }
                                if moved && !*is_continuation {
                                    first_piece = Some((
                                        *end_row,
                                        end_cut.as_slice(),
                                        *end_row_height_override,
                                    ));
                                }
                                let layout = *opening_layout.get_or_insert(
                                    column.zone_layout.as_ref().unwrap_or(&page.layout),
                                );
                                if start_cut.is_empty() || writes_height_only {
                                    continue;
                                }
                                if *start_cut_is_block || *row_cursor_is_nested {
                                    unmappable = true;
                                    continue;
                                }
                                let row_cells = LayoutEngine::row_cut_cell_order_with_storage(
                                    table, *start_row, storage,
                                )?;
                                if row_cells.len() != start_cut.len() {
                                    unmappable = true;
                                    continue;
                                }
                                // 소스 소유 컷은 연속으로 남겨 두고, 실제 배치와 같은
                                // 물리 시작점에 저장 사다리의 프레임 재시작을 기록한다.
                                // The cut ordinals belong to the active profile and the
                                // opening layout used by the table scanner. The paint
                                // engine may have never rendered a page, or may hold a
                                // different section's geometry and cached units.
                                let engine = cut_engine.get_or_insert_with(|| open_engine(layout));
                                let physical_start_cut = engine
                                    .skip_leading_free_spacers_in_row_cut_with_storage(
                                        table,
                                        *start_row,
                                        start_cut,
                                        &self.styles,
                                        storage,
                                    )?;
                                for (slot, consumed) in physical_start_cut.iter().enumerate() {
                                    if *consumed > 0 {
                                        let key = row_cells[slot];
                                        if !per_cell.contains_key(&key) {
                                            storage.tree_entry::<usize, BTreeSet<usize>>()?;
                                        }
                                        storage.insert_tree_set(
                                            per_cell.entry(key).or_default(),
                                            *consumed,
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                    if unmappable {
                        continue;
                    }
                    let Some(cut_engine) = cut_engine.or_else(|| {
                        opening_layout
                            .filter(|_| writes_height_only)
                            .map(open_engine)
                    }) else {
                        continue;
                    };
                    let first_piece_height = first_piece.map(|(end_row, end_cut, last_height)| {
                        let last = end_row.saturating_sub(1);
                        // 행 끝에서 나뉜 조각은 조판이 잰 행 높이로 적는다. 내용만 센 높이는 그보다
                        // 작을 수 있어 다시 열 때 마지막 행이 다음 쪽으로 넘어간다.
                        let measured_rows = self
                            .measured_tables
                            .get(section_idx)
                            .and_then(|tables| {
                                tables.iter().find(|measured| {
                                    measured.para_index == para_idx
                                        && measured.control_index == control_idx
                                })
                            })
                            .filter(|_| split_at == Some(SplitAt::RowEnd))
                            .map(|measured| measured.row_heights.as_slice());
                        let row_height = |row: usize, end_cut: &[usize]| {
                            let content = cut_engine.row_cut_content_height(
                                table,
                                row,
                                &[],
                                end_cut,
                                &self.styles,
                            );
                            measured_rows
                                .and_then(|rows| rows.get(row))
                                .map_or(content, |measured| measured.max(content))
                        };
                        let rows: f64 = (0..last).map(|row| row_height(row, &[])).sum();
                        let last_height = last_height.unwrap_or_else(|| row_height(last, end_cut));
                        crate::renderer::px_to_hwpunit(rows + last_height, self.dpi)
                            + i32::from(table.cell_spacing) * last as i32
                    });
                    let mut cells_show_the_cut = false;
                    for (cell_idx, units) in per_cell {
                        let Some(cell) = table.cells.get(cell_idx) else {
                            continue;
                        };
                        let anchors = cut_engine.cell_unit_line_anchors_with_storage(
                            cell,
                            table,
                            &self.styles,
                            storage,
                        )?;
                        if std::env::var_os("RHWP_DIAG_WRITEBACK").is_some() {
                            let normalized_table = self
                                .section_render_paragraphs(section_idx)
                                .get(para_idx)
                                .and_then(|p| p.controls.get(control_idx))
                                .and_then(|c| {
                                    if let Control::Table(t) = c {
                                        Some(t)
                                    } else {
                                        None
                                    }
                                });
                            if let Some(t) = normalized_table {
                                if let Some(normalized_cell) = t.cells.get(cell_idx) {
                                    let normalized_anchors = cut_engine
                                        .cell_unit_line_anchors_with_storage(
                                            normalized_cell,
                                            t,
                                            &self.styles,
                                            storage,
                                        )?;
                                    eprintln!("WRITEBACK_UNITS section={section_idx} para={para_idx} control={control_idx} cell={cell_idx} live_paras={} render_paras={} live_units={} render_units={} anchors_equal={} cuts={units:?}", cell.paragraphs.len(), normalized_cell.paragraphs.len(), anchors.len(), normalized_anchors.len(), anchors == normalized_anchors);
                                    for &unit in &units {
                                        let lo = unit.saturating_sub(1);
                                        let hi = (unit + 2).min(anchors.len());
                                        eprintln!("WRITEBACK_CUT cell={cell_idx} cut={unit} live={:?} render={:?}", anchors.get(lo..hi), normalized_anchors.get(lo..hi));
                                    }
                                }
                            }
                        }
                        let keep_source_before = self
                            .render_normalization
                            .overlay
                            .cell_text_reflow_start(table, cell)
                            .unwrap_or(0);
                        let nested_frames = cut_engine.reflowed_nested_source_frames_with_storage(
                            cell,
                            table,
                            &self.styles,
                            keep_source_before,
                            &units,
                            storage,
                        )?;
                        let mut preserved_frames = Vec::new();
                        let generated_host_lines =
                            generated_block_host_lines_with_storage(cell, &anchors, storage)?;
                        let mut resets: Vec<(usize, usize)> = storage.vec(units.len())?;
                        for unit in units.iter() {
                            match anchors.get(*unit) {
                                // 조각이 이 줄에서 시작한다.
                                Some(CellUnitLineAnchor::Opens(para, line)) => {
                                    storage.push(&mut resets, (*para, *line))?
                                }
                                // 줄을 차지하지 않는 유닛(자리차지 개체)에서 시작하면 첫 줄은
                                // 뒤의 첫 `Opens` 다.
                                Some(CellUnitLineAnchor::NoLineOfItsOwn) => {
                                    if let Some((para, line)) =
                                        anchors.get(*unit..).and_then(|tail| {
                                            tail.iter().find_map(|anchor| match anchor {
                                                CellUnitLineAnchor::Opens(para, line) => {
                                                    Some((*para, *line))
                                                }
                                                _ => None,
                                            })
                                        })
                                    {
                                        storage.push(&mut resets, (para, line))?;
                                    }
                                }
                                // 이미 열린 줄 안(중첩 표 행)은 host 사다리가 가리킬 수 없다.
                                // 뒤 줄을 대신 적으면 그 구조를 통째로 앞 쪽에 넣으라는 거짓이
                                // 되므로 이 경계는 **쓰지 않는다** — 읽는 쪽이 제 용량 컷을
                                // 쓰게 두는 것이 편집 직후 배치와 같다.
                                Some(CellUnitLineAnchor::InsideAnOpenLine) => {
                                    let preceding =
                                        anchors[..*unit].iter().rev().find_map(|a| match a {
                                            CellUnitLineAnchor::Opens(p, l) => Some((*p, *l)),
                                            _ => None,
                                        });
                                    let following = anchors[*unit..].iter().find_map(|a| match a {
                                        CellUnitLineAnchor::Opens(p, l) => Some((*p, *l)),
                                        _ => None,
                                    });
                                    if let (Some(start), Some(end)) = (preceding, following) {
                                        // A recursive cut has no host line at its physical
                                        // start. Preserve the successor's source rewind;
                                        // erasing it also changes the nested frame's extent.
                                        if start < end {
                                            storage.push(&mut preserved_frames, (start, end))?;
                                        }
                                    }
                                }
                                None => {}
                            }
                        }
                        storage.extend(
                            &mut preserved_frames,
                            cut_engine
                                .cell_deferred_picture_source_frames_with_storage(
                                    cell,
                                    table,
                                    &self.styles,
                                    storage,
                                )?
                                .into_iter()
                                .map(|(start, end)| ((start, 0), (end, 0))),
                        )?;
                        resets.retain(|line| {
                            line.0 >= keep_source_before
                                && !preserved_frames
                                    .iter()
                                    .any(|(start, end)| start <= line && line <= end)
                        });
                        resets.sort_unstable();
                        resets.dedup();
                        cells_show_the_cut |= !nested_frames.is_empty()
                            || !preserved_frames.is_empty()
                            || resets.iter().any(|&line| line != (0, 0));
                        if resets.is_empty() && nested_frames.is_empty() {
                            continue;
                        }
                        // 줄간격을 계상하지 않은 중첩 표 host — 뒤의 되감김을 없앨 때
                        // 사다리 등식(`lh + ls`)을 새로 만들지 않도록 채울 간격을 줄인다.
                        let uncharged_hosts = cut_engine.cell_uncharged_nested_hosts_with_storage(
                            cell,
                            table,
                            &self.styles,
                            storage,
                        )?;
                        storage.push(
                            &mut plans,
                            CellFrameWriteback {
                                section_idx,
                                para_idx,
                                control_idx,
                                cell_idx,
                                keep_source_before,
                                nested_frames,
                                resets,
                                uncharged_hosts,
                                generated_host_lines,
                                preserved_frames,
                            },
                        )?;
                    }
                    // 행 중간에서 나뉜 표는 다음 쪽으로 넘어간 칸 줄이 나뉜 자리를 알려 준다. 줄이 없는 그림만 넘어가
                    // 그 자리를 적을 수 없으면 높이도 그대로 둔다. 첫 조각 높이만 적으면 다시 열 때 그 높이의
                    // 나뉘지 않은 표로 읽는다.
                    if let Some(height) = first_piece_height
                        .filter(|_| split_at == Some(SplitAt::RowEnd) || cells_show_the_cut)
                    {
                        storage.push(
                            &mut first_pieces,
                            ((section_idx, para_idx, control_idx), height),
                        )?;
                    }
                }
            }
        }

        // 한컴은 나뉜 표의 높이에 첫 쪽에 놓인 조각의 높이를 적는다. 옛 높이가 남으면 다시 열 때 새 첫
        // 조각이 그 쪽에 들지 않는다고 읽는다.
        for ((section_idx, para_idx, control_idx), height) in first_pieces {
            let Some(section) = snapshot.sections.get_mut(section_idx) else {
                continue;
            };
            let line = |index: usize| section.paragraphs.get(index)?.line_segs.first();
            let follower_rewinds = line(para_idx)
                .zip(line(para_idx + 1))
                .is_none_or(|(host, next)| next.vertical_pos < host.vertical_pos);
            if let Some(Control::Table(table)) = section
                .paragraphs
                .get_mut(para_idx)
                .and_then(|paragraph| paragraph.controls.get_mut(control_idx))
            {
                // 계산의 끝자리만 다르면 파일의 높이가 맞다. 1HU만 작아져도 다시 열 때 다른 행에서 나뉜다.
                let height = height.max(0) as u32;
                if table.common.height.abs_diff(height) <= 1 {
                    continue;
                }
                let file_height = table.common.height;
                table.sync_ctrl_height(height);
                // 뒤 문단의 위치가 표가 달린 줄보다 위로 돌아가면 표가 나뉜 것을 안다. 돌아가지 않는데 다시 열 때
                // 행을 이 높이에 맞춰 줄이면 나뉘지 않은 표가 되므로 높이를 그대로 둔다.
                let shrinks = |measured: &crate::renderer::height_measurer::MeasuredTable| {
                    let fitted =
                        crate::renderer::height_measurer::fit_measured_table_to_declared_height(
                            measured, table, self.dpi,
                        );
                    fitted.total_height + 1.0 < measured.total_height
                };
                if !follower_rewinds
                    && self
                        .measured_tables
                        .get(section_idx)
                        .and_then(|tables| {
                            tables.iter().find(|measured| {
                                measured.para_index == para_idx
                                    && measured.control_index == control_idx
                            })
                        })
                        .is_some_and(shrinks)
                {
                    table.sync_ctrl_height(file_height);
                }
            }
        }

        // 2단계 — 되감김 위치만 옮긴다.
        //
        // 사다리를 통째로 다시 깔면 안 된다. 저장 vpos 는 조각 경계 말고도 **줄 사이 간격**을
        // 나르고(조판의 `vpos_gap_before` 등이 읽는다), 촘촘한 사다리로 덮으면 그 신호가
        // 사라져 읽는 쪽이 더 채운다(실측: 문단 2276 편집에서 103쪽이 11낱말 더 먹었다).
        // 그래서 줄 사이 **원래 간격을 그대로 이어 붙이고**, 되감김만 실제 컷 자리로 옮긴다.
        for CellFrameWriteback {
            section_idx,
            para_idx,
            control_idx,
            cell_idx,
            keep_source_before,
            nested_frames,
            resets,
            uncharged_hosts,
            generated_host_lines,
            preserved_frames,
        } in plans
        {
            let Some(Control::Table(table)) = snapshot
                .sections
                .get_mut(section_idx)
                .and_then(|section| section.paragraphs.get_mut(para_idx))
                .and_then(|paragraph| paragraph.controls.get_mut(control_idx))
            else {
                continue;
            };
            let Some(cell) = table.cells.get_mut(cell_idx) else {
                continue;
            };
            write_reflowed_nested_source_frames(cell, &nested_frames);
            let body_shift = self.document.sections[section_idx].paragraphs[para_idx]
                .controls
                .get(control_idx)
                .is_some_and(|control| match control {
                    Control::Table(table) => self
                        .render_normalization
                        .text_reflowed_tables
                        .owns_body_shift(&super::super::TableTextReflowKey::from_table(table)),
                    _ => false,
                })
                || moved_tables.get(&(section_idx, para_idx, control_idx))
                    == Some(&SplitAt::InsideRow);
            if (!write_parent_frames && !body_shift) || resets.is_empty() {
                continue;
            }
            let resets: BTreeSet<(usize, usize)> = storage.set_from(resets)?;
            let mut previous: Option<(i32, i32, i32)> = None; // (원래 vpos, 새 vpos, 줄 점유 높이)
            for (cell_para_idx, cell_para) in cell.paragraphs.iter_mut().enumerate() {
                for (line_idx, seg) in cell_para.line_segs.iter_mut().enumerate() {
                    let stored = seg.vertical_pos;
                    // 되감김이 사라진 자리를 채울 이 줄의 점유 높이. 중첩 표 host 의 줄간격은
                    // 조판이 저장 사다리의 `lh + ls` 등식을 증거로만 계상한다(#6126). 편집 직후
                    // 조판이 계상하지 않은 host 뒤를 `lh + ls` 로 채우면 재열기에서 없던 증거가
                    // 생겨 그 줄간격이 조각에 더해진다 — 이 경우 줄 높이만 채운다.
                    let occupied = if uncharged_hosts.contains(&cell_para_idx) {
                        seg.line_height
                    } else {
                        seg.line_height.saturating_add(seg.line_spacing)
                    };
                    if cell_para_idx < keep_source_before {
                        previous = Some((stored, stored, occupied));
                        continue;
                    }
                    let next = match previous {
                        None => stored,
                        Some((previous_stored, previous_new, previous_occupied)) => {
                            if resets.contains(&(cell_para_idx, line_idx))
                                || (preserved_frames
                                    .iter()
                                    .any(|(_, end)| *end == (cell_para_idx, line_idx))
                                    && stored < previous_stored)
                            {
                                // 조각 시작 — 원래도 여기서 되감겼으면 그 원점을 그대로 쓰고,
                                // 아니면 셀-로컬 원점 0 을 쓴다(이 문서의 조각 원점 관행).
                                if stored < previous_stored {
                                    stored
                                } else {
                                    0
                                }
                            } else {
                                // 같은 조각 안 — 원래 간격을 그대로 잇는다. 원래 여기서
                                // 되감겼다면(조각 경계가 옮겨갔다) 이을 간격이 없으므로 앞
                                // 줄의 점유 높이를 쓴다.
                                let advance = stored - previous_stored;
                                previous_new
                                    + if advance > 0 {
                                        advance
                                    } else {
                                        previous_occupied
                                    }
                            }
                        }
                    };
                    seg.vertical_pos = next;
                    if body_shift {
                        if let Some(origin) = cell_para
                            .source_line_seg_vertical_pos
                            .as_mut()
                            .and_then(|origins| origins.get_mut(line_idx))
                        {
                            *origin = next;
                        }
                    }
                    previous = Some((stored, next, occupied));
                }
            }
            let Some(Control::Table(original_table)) = self.document.sections[section_idx]
                .paragraphs[para_idx]
                .controls
                .get(control_idx)
            else {
                continue;
            };
            let Some(original_cell) = original_table.cells.get(cell_idx) else {
                continue;
            };
            mark_generated_host_lines(cell, original_cell, &generated_host_lines);
        }

        Ok(())
    }

    pub fn prepare_hwp_export_snapshot(&self) -> HwpExportSnapshot {
        match self.try_prepare_hwp_export_snapshot(&crate::storage::Unbounded) {
            Ok(snapshot) => snapshot,
            Err(never) => match never {},
        }
    }

    pub(crate) fn try_prepare_hwp_export_snapshot<S: crate::storage::Storage>(
        &self,
        storage: &S,
    ) -> Result<HwpExportSnapshot, S::Error> {
        use crate::document_core::converters::hwpx_to_hwp::try_convert_if_hwpx_source;

        let grown_tables = self.grown_table_heights_with_storage(storage)?;
        let mut snapshot = storage.clone_document(&self.document)?;
        let cache_updates = self.managed_line_cache_updates_with_storage(storage)?;
        Self::apply_managed_line_cache_updates(&mut snapshot, cache_updates);
        grown_table_heights::apply_grown_table_heights(&mut snapshot, &grown_tables);
        let page_starts = self.shifted_page_starts();
        self.write_page_starts(&mut snapshot, &page_starts);
        Self::write_nested_row_page_starts(
            &mut snapshot,
            &self.nested_row_page_starts_with_storage(storage)?,
        );
        self.writeback_reflowed_table_frames_with_storage(&mut snapshot, true, storage)?;
        let _report = try_convert_if_hwpx_source(&mut snapshot, self.source_format, storage)?;
        super::header_footer_ops::lower_header_footer_field_markers(
            &mut snapshot,
            &self.file_name,
            false,
        );
        // [#9878] 정리로 바뀐 BIN_DATA 목록은 아래 DocInfo 재구성에 실린다.
        self.prune_edit_orphaned_bin_data(&mut snapshot, true);
        Self::refresh_doc_info_raw_cache(&mut snapshot, storage)?;
        Ok(HwpExportSnapshot { document: snapshot })
    }
    /// HWPX 출처 IR 을 HWP 호환 형태로 변환 후 HWP 5.0 CFB 바이너리로 직렬화한다 (#178).
    ///
    /// HWP 출처는 어댑터가 no-op 이므로 `export_hwp_native` 와 동일 결과.
    /// 사용자 시나리오: HWPX 로 연 문서를 편집 후 HWP 로 저장하는 모든 경로의 단일 진입점.
    ///
    /// HWPX 원본의 단일 BOTH pageBorderFill은 HWP 저장에는 세 record로 materialize하고,
    /// live IR에는 반영하지 않는다.
    pub fn export_hwp_with_adapter(&self) -> Result<Vec<u8>, HwpError> {
        self.prepare_hwp_export_snapshot().serialize()
    }

    /// [#4432] DocInfo raw 캐시 재밀봉 — dirty(또는 봉인 불일치) 상태로 저장에
    /// 들어가면 매 저장마다 DocInfo 를 처음부터 재구성한다. 여기서 한 번 재구성해
    /// raw 캐시를 그 결과로 갱신하고 dirty 를 내리면, 이번 저장은 방금 만든
    /// 바이트를 그대로 쓰고 이후 저장은 원본 바이트 통과로 돌아간다 —
    /// "직렬화 성공 지점에서 되돌리는 것이 자연스러운 자리" 를 &mut 저장
    /// 진입점에서 구현한 것이다. raw 캐시가 없던 문서(HWPX/HWP3 출처)는 건드리지
    /// 않는다(raw_stream 유무가 출처 판별에 쓰이는 경로를 오염시키지 않기 위함).
    fn refresh_doc_info_raw_cache<S: crate::storage::Storage>(
        doc: &mut Document,
        storage: &S,
    ) -> Result<(), S::Error> {
        if doc.doc_info.raw_stream.is_none() {
            return Ok(());
        }
        let dirty = doc.doc_info.raw_stream_dirty
            || !doc
                .doc_info
                .raw_provenance_permits_reuse(&doc.doc_properties);
        if !dirty {
            return Ok(());
        }
        // 재구성 강제: dirty 를 세운 채 한 번 직렬화한다(통과 게이트 우회).
        doc.doc_info.raw_stream_dirty = true;
        let rebuilt = crate::serializer::doc_info::try_serialize_doc_info(
            &doc.doc_info,
            &doc.doc_properties,
            Some(&doc.header.version),
            storage,
        )?;
        doc.doc_info.raw_stream = Some(rebuilt);
        doc.doc_info.raw_stream_dirty = false;
        // 방금 만든 바이트와 현재 모델을 재밀봉 — 이후 무변경 저장은 통과.
        doc.doc_info.seal_raw_provenance(&doc.doc_properties);
        Ok(())
    }

    /// 어댑터를 **복제본에 적용해** HWP5 를 낸다 — 호출자의 IR 은 그대로다.
    ///
    /// 모든 HWP lowering entrypoint가 같은 snapshot helper로 수렴한다.
    pub fn export_hwp_with_adapter_snapshot(&self) -> Result<Vec<u8>, HwpError> {
        self.prepare_hwp_export_snapshot().serialize()
    }

    /// 스냅숏 HWP 저장 바이트와 바로 그 산출물의 내용 손실을 함께 반환한다 (#4430).
    ///
    /// 명시적 WASM 저장은 이 경로를 사용한다. 어댑터와 직렬화가 복제본에서 실행되므로
    /// 성공/실패와 무관하게 live Document IR은 바뀌지 않는다. MCP 등 byte-only 보조
    /// 소비자는 이 이슈의 보고서 전달 범위 밖이다.
    pub fn export_hwp_with_adapter_snapshot_with_report(
        &self,
    ) -> Result<crate::serializer::SerializedDocument, HwpError> {
        self.prepare_hwp_export_snapshot()
            .serialize_with(crate::serializer::serialize_document_with_report)
    }

    /// 비밀번호 HWP 스냅숏 저장 + 내용 손실 보고 (#4430).
    pub fn export_hwp_with_adapter_snapshot_with_password_and_report(
        &self,
        password: &[u8],
    ) -> Result<crate::serializer::SerializedDocument, HwpError> {
        self.prepare_hwp_export_snapshot()
            .serialize_with(|document| {
                crate::serializer::serialize_hwp_with_password_and_report(document, password)
            })
    }

    /// HWPX 출처 어댑터를 적용한 뒤 HWP5 EncryptVersion 4 비밀번호 문서로 저장한다.
    ///
    /// 일반 HWP 저장과 마찬가지로 HWPX 출처는 반드시 adapter를 먼저 통과한다. 암호화만
    /// 별도 serializer로 우회하면 차트·그림 HWPX IR이 HWP5 계약으로 정규화되지 않는다.
    pub fn export_hwp_with_adapter_with_password(
        &self,
        password: &[u8],
    ) -> Result<Vec<u8>, HwpError> {
        self.prepare_hwp_export_snapshot()
            .serialize_with_password(password)
    }

    /// 어댑터 적용 + 직렬화 + 자기 재로드 검증을 한 번에 수행한다 (#178 Stage 6).
    ///
    /// 명시 호출 전용. 운영 경로 (`export_hwp_with_adapter`) 는 검증 비용을 부담하지 않으며,
    /// 진단·테스트·사용자 경고가 필요한 경우에만 본 함수 사용.
    ///
    /// ## 검증 항목
    ///
    /// - `page_count_before`: 어댑터 적용 직전 페이지 수
    /// - `page_count_after`: 직렬화 → 재로드 후 페이지 수
    /// - `bytes_len`: HWP 바이트 길이
    /// - `recovered`: `before == after` 면 true
    ///
    /// ## 비용
    ///
    /// 1회 paginate + 1회 직렬화 + 1회 from_bytes (paginate 포함). 작은 문서 ~수 ms,
    /// 큰 문서 수백 ms 가능.
    pub fn serialize_hwp_with_verify(&self) -> Result<HwpExportVerification, HwpError> {
        let page_count_before = self.page_count();
        let bytes = self.export_hwp_with_adapter()?;
        let bytes_len = bytes.len();
        let reloaded = DocumentCore::from_bytes(&bytes)?;
        let page_count_after = reloaded.page_count();

        Ok(HwpExportVerification {
            bytes,
            bytes_len,
            page_count_before,
            page_count_after,
            recovered: page_count_before == page_count_after,
        })
    }

    /// Document IR을 HWPX(ZIP+XML)로 직렬화 (네이티브 에러 타입)
    pub fn export_hwpx_native(&self) -> Result<Vec<u8>, HwpError> {
        self.hwpx_document_for_export(|document| crate::serializer::serialize_hwpx(document))
    }

    /// HWPX 저장 바이트와 바로 그 산출물의 내용 손실을 함께 반환한다 (#4430).
    pub fn export_hwpx_native_with_report(
        &self,
    ) -> Result<crate::serializer::SerializedDocument, HwpError> {
        self.hwpx_document_for_export(crate::serializer::serialize_hwpx_with_report)
    }

    /// Document IR을 ODF AES-256-CBC 비밀번호 보호 HWPX로 직렬화한다.
    pub fn export_hwpx_native_with_password(&self, password: &[u8]) -> Result<Vec<u8>, HwpError> {
        self.hwpx_document_for_export(|document| {
            crate::serializer::serialize_hwpx_with_password(document, password)
        })
    }

    /// 비밀번호 HWPX 저장 바이트 + 내용 손실 보고 (#4430).
    pub fn export_hwpx_native_with_password_and_report(
        &self,
        password: &[u8],
    ) -> Result<crate::serializer::SerializedDocument, HwpError> {
        self.hwpx_document_for_export(|document| {
            crate::serializer::serialize_hwpx_with_password_and_report(document, password)
        })
    }

    pub(crate) fn hwpx_document_for_export<T>(
        &self,
        serialize: impl FnOnce(&Document) -> Result<T, crate::serializer::SerializeError>,
    ) -> Result<T, HwpError> {
        serialize(&self.hwpx_export_document()).map_err(|e| HwpError::RenderError(e.to_string()))
    }

    /// 저장 검증은 live IR이 아니라 실제 저장기가 소비한 같은 투영을 비교한다.
    /// 캐시 차이를 일괄 무시하지 않으며 내용·속성·줄의 나머지 엄격 비교는 유지한다.
    pub fn hwpx_export_expected_document(&self) -> Document {
        self.hwpx_export_document().into_owned()
    }

    /// [#8941][#9878] 편집으로 참조가 끊긴 `BinData` 를 저장 사본에서 뺀다.
    /// live IR과 불러올 때부터 참조가 없던 자원은 원래 계약대로 보존한다.
    fn prune_edit_orphaned_bin_data(&self, document: &mut Document, preserve_hwp_raw: bool) {
        super::bin_data_prune::prune_unreferenced_bin_data_except(
            document,
            &self.loaded_unreferenced_bin_data,
            preserve_hwp_raw,
        );
    }

    fn needs_bin_data_pruning(&self, document: &Document) -> bool {
        let keep = &self.loaded_unreferenced_bin_data;
        (0..document.bin_data_content.len())
            .any(|index| !keep.contains(&super::bin_data_prune::retention_key(document, index)))
    }

    /// 처음부터 보존하기로 한 자원만 있으면 복제 없이 문서를 그대로 넘긴다.
    fn with_edit_orphaned_bin_data_pruned<T>(
        &self,
        document: &Document,
        preserve_hwp_raw: bool,
        consume: impl FnOnce(&Document) -> T,
    ) -> T {
        if !self.needs_bin_data_pruning(document) {
            return consume(document);
        }
        let mut pruned = document.clone();
        self.prune_edit_orphaned_bin_data(&mut pruned, preserve_hwp_raw);
        consume(&pruned)
    }

    /// 동기 저장은 원본을 빌릴 수 있고, 별도 스레드의 저장은 투영 사본을 그대로 옮긴다.
    pub(crate) fn hwpx_export_document(&self) -> Cow<'_, Document> {
        let hwp3_origin = matches!(self.source_format, crate::parser::FileFormat::Hwp3)
            || self.document.provenance.hwp3_lineage;
        let lower_markers = |doc: &mut Document| {
            super::header_footer_ops::lower_header_footer_field_markers(doc, &self.file_name, true)
        };
        let grown_tables = self.grown_table_heights();
        let grows_tables = grown_tables.iter().any(Option::is_some);
        let page_starts = self.shifted_page_starts();
        let nested_starts = self.nested_row_page_starts();
        let cache_updates = self.managed_line_cache_updates();
        // [#8302] rhwp 가 HWPX 에서 만든 HWP(`/RhwpHwpxOrigin`, `hwpx_lineage`)는 HWP5 계보가
        // 아니다. 그 IR 은 HWPX 저장 계약(줄 축·저장 줄 유무)을 그대로 지니므로 HWP5-origin
        // 마커를 붙이지 않고 HWPX 출처와 같은 경로로 내보낸다. 마커를 붙이면 다시 연 HWPX 가
        // HWP5-origin 호환 계약으로 조판돼 원본 HWPX 와 쪽수가 갈린다(36376848: 1쪽 → 2쪽).
        let mut projected = if matches!(self.source_format, crate::parser::FileFormat::Hwp)
            && !self.document.provenance.hwpx_lineage
        {
            let mut doc = self.document.clone();
            Self::apply_managed_line_cache_updates(&mut doc, cache_updates);
            grown_table_heights::apply_grown_table_heights(&mut doc, &grown_tables);
            self.write_page_starts(&mut doc, &page_starts);
            Self::write_nested_row_page_starts(&mut doc, &nested_starts);
            let Ok(()) = self.writeback_reflowed_table_frames_with_storage(
                &mut doc,
                false,
                &crate::storage::Unbounded,
            );
            if let Some((_, value)) = doc
                .hwpx_aux_entries
                .iter_mut()
                .find(|(path, _)| path == crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH)
            {
                *value = crate::model::document::HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS.to_vec();
            } else {
                doc.hwpx_aux_entries.push((
                    crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH.to_string(),
                    crate::model::document::HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS.to_vec(),
                ));
            }
            // HWP3→HWP5 변환본의 HWPX export 도 hwp3 계보를 이어 준다.
            if hwp3_origin {
                Self::push_hwp3_origin_marker(&mut doc);
            }
            self.write_word_compatibility_rows(&mut doc);
            Self::materialize_hwp5_missing_linesegs_for_hwpx_export(&mut doc);
            lower_markers(&mut doc);
            Cow::Owned(doc)
        } else if hwp3_origin
            || self
                .document
                .hwpx_aux_entry(crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH)
                .is_some()
            || super::header_footer_ops::has_header_footer_field_markers(&self.document)
        {
            let mut doc = self.document.clone();
            Self::apply_managed_line_cache_updates(&mut doc, cache_updates);
            grown_table_heights::apply_grown_table_heights(&mut doc, &grown_tables);
            self.write_page_starts(&mut doc, &page_starts);
            Self::write_nested_row_page_starts(&mut doc, &nested_starts);
            let Ok(()) = self.writeback_reflowed_table_frames_with_storage(
                &mut doc,
                false,
                &crate::storage::Unbounded,
            );
            if let Some((_, value)) = doc
                .hwpx_aux_entries
                .iter_mut()
                .find(|(path, _)| path == crate::model::document::HWP5_ORIGIN_HWPX_MARKER_PATH)
            {
                *value = crate::model::document::HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS.to_vec();
            }
            if hwp3_origin {
                Self::push_hwp3_origin_marker(&mut doc);
            }
            lower_markers(&mut doc);
            Cow::Owned(doc)
        } else if grows_tables
            || !page_starts.is_empty()
            || !nested_starts.is_empty()
            || !cache_updates.is_empty()
            || !self.render_normalization.text_reflowed_tables.is_empty()
        {
            let mut doc = self.document.clone();
            Self::apply_managed_line_cache_updates(&mut doc, cache_updates);
            grown_table_heights::apply_grown_table_heights(&mut doc, &grown_tables);
            self.write_page_starts(&mut doc, &page_starts);
            Self::write_nested_row_page_starts(&mut doc, &nested_starts);
            let Ok(()) = self.writeback_reflowed_table_frames_with_storage(
                &mut doc,
                false,
                &crate::storage::Unbounded,
            );
            Cow::Owned(doc)
        } else {
            Cow::Borrowed(&self.document)
        };
        if self.needs_published_cell_origins(&projected) {
            self.write_published_cell_origins(projected.to_mut());
        }
        // [#8941] 실제 저장과 검증 기대값이 같은 사본에서 삭제된 그림만 제거한다.
        if self.needs_bin_data_pruning(&projected) {
            self.prune_edit_orphaned_bin_data(projected.to_mut(), false);
        }
        projected
    }

    /// HWP3 계보 마커를 export 사본에 심는다(중복 방지).
    fn push_hwp3_origin_marker(doc: &mut crate::model::document::Document) {
        if !doc
            .hwpx_aux_entries
            .iter()
            .any(|(path, _)| path == crate::model::document::HWP3_ORIGIN_HWPX_MARKER_PATH)
        {
            doc.hwpx_aux_entries.push((
                crate::model::document::HWP3_ORIGIN_HWPX_MARKER_PATH.to_string(),
                b"1".to_vec(),
            ));
        }
    }

    /// HML 원본의 공통 IR을 HWPML 2.91 UTF-8 XML로 직렬화한다.
    pub fn export_hml_native(&self) -> Result<Vec<u8>, crate::serializer::hml::HmlExportError> {
        self.hml_export_preflight()?;
        let metadata = self
            .hml_metadata
            .as_ref()
            .ok_or_else(Self::hml_metadata_missing_error)?;
        crate::serializer::hml::serialize_hml(&self.document, metadata)
    }

    /// HML 저장 가능 여부를 직렬화 없이 검사하고 동일한 차단 진단을 반환한다.
    pub fn hml_export_preflight(&self) -> Result<(), crate::serializer::hml::HmlExportError> {
        use crate::serializer::hml::{HmlExportError, HmlSaveBlocker};

        if self.source_format != crate::parser::FileFormat::Hml {
            return Err(HmlExportError::UnsupportedSourceFormat {
                actual: self.source_format,
                blockers: vec![HmlSaveBlocker {
                    code: "HML_SOURCE_REQUIRED",
                    xml_path: "/HWPML".to_string(),
                    message: "HML 원본 문서만 HML로 저장할 수 있습니다".to_string(),
                }],
            });
        }
        let metadata = self
            .hml_metadata
            .as_ref()
            .ok_or_else(Self::hml_metadata_missing_error)?;
        let mut import_blockers = Self::hml_import_blockers(metadata);
        let ir_blockers = crate::serializer::hml::collect_blockers(&self.document, metadata);
        match (import_blockers.is_empty(), ir_blockers.is_empty()) {
            (false, false) => {
                import_blockers.extend(ir_blockers);
                Err(HmlExportError::LossyImportAndUnsupportedIr {
                    blockers: import_blockers,
                })
            }
            (false, true) => Err(HmlExportError::LossyImport {
                blockers: import_blockers,
            }),
            (true, false) => Err(HmlExportError::UnsupportedIr {
                blockers: ir_blockers,
            }),
            (true, true) => Ok(()),
        }
    }

    fn hml_metadata_missing_error() -> crate::serializer::hml::HmlExportError {
        crate::serializer::hml::HmlExportError::UnsupportedIr {
            blockers: vec![crate::serializer::hml::HmlSaveBlocker {
                code: "HML_METADATA_MISSING",
                xml_path: "/HWPML".to_string(),
                message: "HML 가져오기 메타데이터가 없습니다".to_string(),
            }],
        }
    }

    fn hml_import_blockers(
        metadata: &crate::parser::HmlImportMetadata,
    ) -> Vec<crate::serializer::hml::HmlSaveBlocker> {
        metadata
            .warnings
            .iter()
            .filter(|warning| !warning.preserved)
            .map(Self::hml_warning_blocker)
            .collect()
    }

    fn hml_warning_blocker(
        warning: &crate::parser::hml::HmlWarning,
    ) -> crate::serializer::hml::HmlSaveBlocker {
        use crate::parser::hml::HmlWarningCode;

        let code = match warning.code {
            HmlWarningCode::UnsupportedElement => "UNSUPPORTED_ELEMENT",
            HmlWarningCode::UnsupportedAttribute => "UNSUPPORTED_ATTRIBUTE",
            HmlWarningCode::UnsupportedEquationSemantics => "HML_UNSUPPORTED_EQUATION_SEMANTICS",
            HmlWarningCode::MissingResource => "MISSING_RESOURCE",
            HmlWarningCode::ExternalResourceBlocked => "EXTERNAL_RESOURCE_BLOCKED",
            HmlWarningCode::InvalidReference => "INVALID_REFERENCE",
            HmlWarningCode::LossyConversion => "LOSSY_CONVERSION",
        };
        crate::serializer::hml::HmlSaveBlocker {
            code,
            xml_path: warning.xml_path.clone(),
            message: warning.message.clone(),
        }
    }

    /// HWP5 원본에서 LineSeg가 없던 문단을 HWPX 재파스에서도 일반 HWPX 누락 문단으로
    /// reflow하지 않도록 명시 LineSeg marker로 materialize한다.
    fn materialize_hwp5_missing_linesegs_for_hwpx_export(document: &mut Document) {
        for section in &mut document.sections {
            for para in &mut section.paragraphs {
                Self::materialize_missing_lineseg_paragraph(para);
            }
            for master_page in &mut section.section_def.master_pages {
                for para in &mut master_page.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
        }
    }

    fn materialize_missing_lineseg_paragraph(para: &mut Paragraph) {
        for ctrl in &mut para.controls {
            Self::materialize_missing_lineseg_paragraphs_in_control(ctrl);
        }

        if para.line_segs.is_empty() {
            para.line_segs.push(LineSeg::missing_lineseg_placeholder());
        }
    }

    fn materialize_missing_lineseg_paragraphs_in_control(ctrl: &mut Control) {
        match ctrl {
            Control::Table(table) => {
                for cell in &mut table.cells {
                    for para in &mut cell.paragraphs {
                        Self::materialize_missing_lineseg_paragraph(para);
                    }
                }
                if let Some(caption) = &mut table.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            Control::Shape(shape) => {
                Self::materialize_missing_lineseg_paragraphs_in_shape(shape);
            }
            Control::Picture(picture) => {
                if let Some(caption) = &mut picture.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            Control::Equation(eq) => {
                if let Some(caption) = &mut eq.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            Control::Header(header) => {
                for para in &mut header.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            Control::Footer(footer) => {
                for para in &mut footer.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            Control::Footnote(footnote) => {
                for para in &mut footnote.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            Control::Endnote(endnote) => {
                for para in &mut endnote.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            Control::HiddenComment(comment) => {
                for para in &mut comment.paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            Control::Field(field) => {
                for para in &mut field.memo_paragraphs {
                    Self::materialize_missing_lineseg_paragraph(para);
                }
            }
            _ => {}
        }
    }

    fn materialize_missing_lineseg_paragraphs_in_shape(shape: &mut ShapeObject) {
        match shape {
            ShapeObject::Line(line) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut line.drawing)
            }
            ShapeObject::Rectangle(rect) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut rect.drawing)
            }
            ShapeObject::Ellipse(ellipse) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut ellipse.drawing)
            }
            ShapeObject::Arc(arc) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut arc.drawing)
            }
            ShapeObject::Polygon(polygon) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut polygon.drawing)
            }
            ShapeObject::Curve(curve) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut curve.drawing)
            }
            ShapeObject::Group(group) => {
                for child in &mut group.children {
                    Self::materialize_missing_lineseg_paragraphs_in_shape(child);
                }
                if let Some(caption) = &mut group.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            ShapeObject::Picture(picture) => {
                if let Some(caption) = &mut picture.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            ShapeObject::Chart(chart) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut chart.drawing);
                if let Some(caption) = &mut chart.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
            ShapeObject::Ole(ole) => {
                Self::materialize_missing_lineseg_paragraphs_in_drawing(&mut ole.drawing);
                if let Some(caption) = &mut ole.caption {
                    Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
                }
            }
        }
    }

    fn materialize_missing_lineseg_paragraphs_in_drawing(drawing: &mut DrawingObjAttr) {
        if let Some(text_box) = &mut drawing.text_box {
            for para in &mut text_box.paragraphs {
                Self::materialize_missing_lineseg_paragraph(para);
            }
        }
        if let Some(caption) = &mut drawing.caption {
            Self::materialize_missing_lineseg_paragraphs_in_caption(caption);
        }
    }

    fn materialize_missing_lineseg_paragraphs_in_caption(caption: &mut Caption) {
        for para in &mut caption.paragraphs {
            Self::materialize_missing_lineseg_paragraph(para);
        }
    }

    /// 배포용(읽기전용) 문서를 편집 가능한 일반 문서로 변환한다 (네이티브 에러 타입).
    pub fn convert_to_editable_native(&mut self) -> Result<String, HwpError> {
        let converted = self.document.convert_to_editable();
        Ok(format!("{{\"ok\":true,\"converted\":{}}}", converted))
    }

    /// 문서의 IR 참조를 반환한다 (네이티브 전용).
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// [Task #741 후속] 문서의 IR mutable 참조를 반환한다.
    /// WASM 영역 영역 외부 image inject 영역 의 영역 영역 영역.
    pub fn document_mut(&mut self) -> &mut Document {
        self.flush_cell_format_vpos();
        self.embedded_font_cache = Default::default();
        &mut self.document
    }

    /// 문서 IR을 직접 설정한다 (테스트/네이티브 전용).
    ///
    /// [#4582] 이미 문서가 들어 있던 core 에도 쓸 수 있으므로 파생 상태는 손으로 고르지 않고
    /// [`DocumentCore::rebuild_derived_state`] 에 통째로 맡긴다. 종전에는 스타일·문단 구성·
    /// dirty 표시만 다시 만들고 측정 캐시를 그대로 둬 새 문서의 문단이 **이전 문서의
    /// 측정값**을 재사용했다.
    pub fn set_document(&mut self, doc: Document) {
        self.border_paint_store.clear();
        self.document = doc;
        self.host_font_environment = None;
        self.canvas_metrics = None;
        self.render_normalization.text_reflowed_tables.clear();
        self.bump_bin_data_epoch();
        self.rebuild_derived_state();
        self.capture_loaded_source_frames();
    }

    /// Host font selection이 확정한 exact face를 글자모양·언어 slot에 등록한다.
    ///
    /// family 이름으로 source를 재탐색하지 않는다. 동일 slot/source 재등록은 멱등이고,
    /// 다른 source로의 암묵적 덮어쓰기는 fail-closed한다. 실제 위치 반영은 후속 kerning
    /// measurement 단계가 담당하며, 여기서는 다음 layout session을 위해 파생 캐시만
    /// 무효화한다.
    pub fn register_exact_font_source_native(
        &mut self,
        char_shape_id: u32,
        language_index: usize,
        font_bytes: &[u8],
        face_index: u32,
    ) -> Result<String, HwpError> {
        use crate::renderer::kerning::{ExactFontRegistryRegistration, ExactFontSlot};

        let slot = ExactFontSlot::new(char_shape_id, language_index);
        let registration = self
            .layout_engine
            .register_exact_font_source(slot, font_bytes, face_index)
            .map_err(|reason| {
                HwpError::RenderError(format!(
                    "exact font source registration failed: {}",
                    reason.as_str()
                ))
            })?;
        // Batch mode에서는 paginate가 지연되더라도 뒤따르는 edit reflow가 방금
        // 등록한 generation을 즉시 읽어야 한다.
        self.refresh_exact_font_measurement_contexts();
        let handle = self
            .layout_engine
            .exact_font_source_handle(slot)
            .cloned()
            .ok_or_else(|| {
                HwpError::RenderError("exact font source registration lost its handle".to_string())
            })?;

        if registration == ExactFontRegistryRegistration::Registered {
            self.recompose_all_with_horizontal_shaping();
            self.mark_all_sections_dirty();
            self.measured_tables.clear();
            self.measured_sections.clear();
            self.dirty_paragraphs.clear();
            self.para_column_map.clear();
            self.invalidate_page_tree_cache();
            self.paginate_if_needed();
        }

        let status = match registration {
            ExactFontRegistryRegistration::Registered => "registered",
            ExactFontRegistryRegistration::AlreadyRegistered => "already-registered",
        };
        let (slot_count, source_count, total_source_bytes, generation) =
            self.layout_engine.exact_font_source_registry_counts();
        Ok(serde_json::json!({
            "ok": true,
            "status": status,
            "slot": slot,
            "handle": handle,
            "registry": {
                "slotCount": slot_count,
                "sourceCount": source_count,
                "totalSourceBytes": total_source_bytes,
                "generation": generation,
            }
        })
        .to_string())
    }

    /// Register or update one explicit variable-font instance request.
    ///
    /// The strict JSON DTO is the native authority consumed by the later WASM
    /// adapter. It accepts no font bytes and mutates the request snapshot only
    /// after the exact source and every variation axis have been validated.
    pub fn set_exact_font_instance_native(
        &mut self,
        options_json: &str,
    ) -> Result<String, HwpError> {
        use crate::renderer::kerning::ExactFontSlot;
        use crate::renderer::shaping::ShapingVariation;
        use crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistration;

        let options: SetExactFontInstanceOptions =
            parse_exact_font_instance_options(options_json, "set exact font instance")?;
        validate_exact_font_instance_language_index(
            options.language_index,
            "set exact font instance",
        )?;
        let slot = ExactFontSlot::new(options.char_shape_id, options.language_index);
        let variations = options
            .axes
            .into_iter()
            .map(|axis| ShapingVariation {
                tag: axis.tag,
                value: axis.value,
            })
            .collect::<Vec<_>>();
        let registration = self.set_horizontal_shaping_instance_request_dormant(
            slot.char_shape_id,
            slot.language_index,
            &variations,
        )?;
        let canonical_axes = self
            .layout_engine
            .horizontal_shaping_instance_request(slot)
            .ok_or_else(|| {
                HwpError::RenderError(
                    "set exact font instance lost its canonical request".to_string(),
                )
            })?
            .iter()
            .map(|axis| serde_json::json!({ "tag": axis.tag, "value": axis.value }))
            .collect::<Vec<_>>();
        let status = match registration {
            HorizontalShapingInstanceRequestRegistration::Registered => "registered",
            HorizontalShapingInstanceRequestRegistration::Updated => "updated",
            HorizontalShapingInstanceRequestRegistration::AlreadyRegistered => "already-registered",
        };
        let source_generation = self.layout_engine.exact_font_source_registry_counts().3;
        let (request_count, request_generation) = self
            .layout_engine
            .horizontal_shaping_instance_request_counts();
        Ok(serde_json::json!({
            "ok": true,
            "status": status,
            "mode": options.mode.as_str(),
            "slot": slot,
            "axes": canonical_axes,
            "sourceGeneration": source_generation,
            "requestGeneration": request_generation,
            "requestCount": request_count,
        })
        .to_string())
    }

    /// Remove one exact-slot instance request without clearing other slots.
    /// Missing requests are a no-op and do not invalidate layout or advance
    /// request generation.
    pub fn clear_exact_font_instance_native(
        &mut self,
        options_json: &str,
    ) -> Result<String, HwpError> {
        use crate::renderer::kerning::ExactFontSlot;

        let options: ClearExactFontInstanceOptions =
            parse_exact_font_instance_options(options_json, "clear exact font instance")?;
        validate_exact_font_instance_language_index(
            options.language_index,
            "clear exact font instance",
        )?;
        let slot = ExactFontSlot::new(options.char_shape_id, options.language_index);
        let removed = self
            .layout_engine
            .clear_horizontal_shaping_instance_request(slot);
        if removed {
            self.invalidate_horizontal_shaping_instance_change();
        }
        let source_generation = self.layout_engine.exact_font_source_registry_counts().3;
        let (request_count, request_generation) = self
            .layout_engine
            .horizontal_shaping_instance_request_counts();
        Ok(serde_json::json!({
            "ok": true,
            "status": if removed { "cleared" } else { "already-cleared" },
            "mode": options.mode.as_str(),
            "slot": slot,
            "axes": [],
            "sourceGeneration": source_generation,
            "requestGeneration": request_generation,
            "requestCount": request_count,
        })
        .to_string())
    }

    /// Q3-D internal CQRS command for one explicit variable-font instance.
    ///
    /// This method deliberately has no native/WASM adapter yet. It validates
    /// against the exact registered slot, advances the request generation, and
    /// invalidates every derived layout cache atomically. The existing
    /// composer still uses the default transaction, so product publication
    /// remains dormant until Q3-E activation is separately approved.
    #[allow(dead_code)]
    pub(crate) fn set_horizontal_shaping_instance_request_dormant(
        &mut self,
        char_shape_id: u32,
        language_index: usize,
        variations: &[crate::renderer::shaping::ShapingVariation],
    ) -> Result<
        crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistration,
        HwpError,
    > {
        use crate::renderer::kerning::ExactFontSlot;
        use crate::renderer::shaping_context::HorizontalShapingInstanceRequestRegistration;

        let registration = self
            .layout_engine
            .set_horizontal_shaping_instance_request_dormant(
                ExactFontSlot::new(char_shape_id, language_index),
                variations,
            )
            .map_err(|reason| {
                HwpError::RenderError(format!(
                    "horizontal shaping instance request failed: {}",
                    reason.as_str()
                ))
            })?;
        if registration != HorizontalShapingInstanceRequestRegistration::AlreadyRegistered {
            self.invalidate_horizontal_shaping_instance_change();
        }
        Ok(registration)
    }

    fn invalidate_horizontal_shaping_instance_change(&mut self) {
        self.refresh_exact_font_measurement_contexts();
        self.recompose_all_with_horizontal_shaping();
        self.mark_all_sections_dirty();
        self.measured_tables.clear();
        self.measured_sections.clear();
        self.dirty_paragraphs.clear();
        self.para_column_map.clear();
        self.invalidate_page_tree_cache();
        self.paginate_if_needed();
    }

    /// Batch 모드를 시작한다. 이후 Command 호출 시 paginate()를 건너뛴다.
    pub fn begin_batch_native(&mut self) -> Result<String, HwpError> {
        self.batch_mode = true;
        self.event_log.clear();
        Ok(super::super::helpers::json_ok())
    }

    /// Batch 모드를 종료하고 누적된 이벤트를 반환한다.
    /// 종료 시 paginate()를 1회 실행하여 모든 dirty 구역을 처리한다.
    pub fn end_batch_native(&mut self) -> Result<String, HwpError> {
        self.batch_mode = false;
        self.flush_cell_format_vpos();
        self.paginate();
        let result = self.serialize_event_log();
        self.event_log.clear();
        Ok(result)
    }

    // ─── Undo/Redo 스냅샷 API ──────────────────────────

    /// 현재 Document를 클론하여 스냅샷 저장소에 보관한다.
    /// 반환값: 스냅샷 ID (u32)
    /// undo 스냅샷 저장소의 축출 상한 — **이 값이 유일한 출처다**.
    ///
    /// [Task #2328] studio 히스토리(`rhwp-studio/src/engine/history.ts`)의 예산은
    /// 이 상한에서 파생된다(`상한 - 2`). 종전에는 studio 가 같은 숫자를 따로 들고
    /// 있어 주석으로만 결합돼 있었고, 순 Rust 변경은 frontend 두 레인이 모두 skip
    /// 되므로 상한을 낮추고 studio 를 잊어도 CI 가 그린이었다(#6332 가 그 사각을
    /// 양 레인 소스 대조로 막았다). 값을 브리지로 내보내 사본 자체를 없앤다.
    ///
    /// 상한이 studio 의 피크 동시 참조 밑으로 내려가면 참조 중인 스냅샷이 무통보
    /// 축출돼 undo 예외가 재발한다(#2328).
    pub const MAX_SNAPSHOTS: usize = 100;

    pub fn save_snapshot_native(&mut self) -> u32 {
        self.flush_cell_format_vpos();
        let id = self.next_snapshot_id;
        self.next_snapshot_id += 1;
        self.snapshot_store.push(super::super::DocumentSnapshot {
            id,
            document: self.document.clone(),
            text_reflowed_tables: self.text_reflowed_table_paths_for_snapshot(),
            loaded_unreferenced_bin_data: self.loaded_unreferenced_bin_data.clone(),
        });
        crate::diagnostics::perf_counters::record_document_snapshot();
        // 초과 시 가장 오래된 스냅샷 제거. 상한은 `Self::MAX_SNAPSHOTS` 하나뿐이고
        // studio 는 `snapshotCapacity()` 로 그 값을 받아 예산을 계산한다(#7002 후속).
        while self.snapshot_store.len() > Self::MAX_SNAPSHOTS {
            self.snapshot_store.remove(0);
        }
        id
    }

    /// 그림 신원 키의 세대를 올린다 (Task #3315).
    ///
    /// `bin_data_id` 등록은 append-only 라 세션 중 id→바이트가 안정하다. 그 안정성을 깨는
    /// 것은 **문서를 통째로 갈아끼우는 연산**뿐이므로 — 스냅샷 복원, 새 문서 생성,
    /// `set_document` — 그 세 곳에서만 올린다. 그림 추가에서 올리면 바이트가 그대로인
    /// 다른 그림의 키까지 바뀌어, 키를 두는 이유(편집 사이 안정성)가 사라진다.
    ///
    /// [#4100] **네 번째 자리가 생겼다 — 차트 데이터 편집**(`set_chart_data_native`).
    /// 그것은 문서를 갈아끼우지 않으면서 **기존 id 의 바이트를 제자리에서 바꾸는 첫
    /// 연산**이라 위 전제를 정면으로 깬다. 대가로 바이트가 그대로인 다른 그림의 캐시
    /// 키도 함께 무효화되지만, 그것은 성능이고 이쪽은 정확성이다.
    ///
    /// [#4603 리뷰] 단, epoch 이 담당하는 것은 그림 키(`sourceImageKey`) 안정성뿐이다.
    /// RawSvg 로 렌더되는 차트의 재렌더 최신화는 이것으로 해결되지 않는다 — 그쪽은
    /// `apply_chart_edits`(object_ops/chart.rs)가 `invalidate_page_tree_cache` 로 닫는다.
    pub(crate) fn bump_bin_data_epoch(&mut self) {
        self.embedded_font_cache = Default::default();
        self.bin_data_epoch = self.bin_data_epoch.wrapping_add(1);
    }

    /// 지정 ID의 스냅샷으로 Document를 복원한다.
    /// 스타일 재해소 + 문단 구성 + 페이지네이션까지 수행.
    pub fn restore_snapshot_native(&mut self, id: u32) -> Result<String, HwpError> {
        let idx = self
            .snapshot_store
            .iter()
            .position(|snapshot| snapshot.id == id)
            .ok_or_else(|| HwpError::RenderError(format!("스냅샷 {} 없음", id)))?;
        let snapshot = self.snapshot_store[idx].clone();
        self.document = snapshot.document;
        self.loaded_unreferenced_bin_data = snapshot.loaded_unreferenced_bin_data;
        self.restore_text_reflowed_tables_from_snapshot(&snapshot.text_reflowed_tables);
        self.bump_bin_data_epoch();
        // 문서를 통째로 갈아끼웠으므로 파생 상태는 전부 새 원본에서 다시 만든다.
        self.rebuild_derived_state();
        Ok(super::super::helpers::json_ok())
    }

    /// 스냅샷을 복원하되 `sections` 밖의 파생 상태(조판·측정)는 재사용한다.
    ///
    /// 호출자는 스냅샷과 현재 문서가 `sections` 본문에서만 다르고 DocInfo·그림 데이터·
    /// 구역 구성은 같음을 보장해야 한다(본문 텍스트 입력의 되돌리기). 그 밖의 경우에는
    /// [`Self::restore_snapshot_native`]가 모든 파생 상태를 다시 만든다.
    pub(crate) fn restore_snapshot_sections_native(
        &mut self,
        id: u32,
        sections: &[usize],
    ) -> Result<(), HwpError> {
        let idx = self
            .snapshot_store
            .iter()
            .position(|snapshot| snapshot.id == id)
            .ok_or_else(|| HwpError::RenderError(format!("스냅샷 {} 없음", id)))?;
        let snapshot = &self.snapshot_store[idx];
        if snapshot.document.sections.len() != self.document.sections.len()
            || !self.can_restore_text_sections(sections)
        {
            self.restore_snapshot_native(id)?;
            return Ok(());
        }
        let snapshot = snapshot.clone();
        self.document = snapshot.document;
        self.loaded_unreferenced_bin_data = snapshot.loaded_unreferenced_bin_data;
        self.restore_text_reflowed_tables_from_snapshot(&snapshot.text_reflowed_tables);
        self.rebuild_restored_text_sections(sections);
        Ok(())
    }

    /// Both whole-document and range history must refresh embedded font slots
    /// when their text changes. Callers also verify the section structure.
    pub(crate) fn can_restore_text_sections(&self, sections: &[usize]) -> bool {
        let section_count = self.document.sections.len();
        let embedded_fonts = self
            .document
            .doc_info
            .font_faces
            .iter()
            .flatten()
            .any(|font| {
                font.is_embedded
                    || font
                        .subst_font
                        .as_ref()
                        .is_some_and(|font| font.is_embedded)
            });
        !self.batch_mode
            && !embedded_fonts
            && sections.iter().all(|&section| section < section_count)
            && self.composed.len() == section_count
            && self.dirty_sections.len() == section_count
    }

    pub(crate) fn rebuild_restored_text_sections(&mut self, sections: &[usize]) {
        self.pending_cell_format_vpos = false;
        crate::renderer::equation::document_alignment::prepare(&mut self.document);
        for &section in sections {
            self.recompose_section(section);
            if let Some(tables) = self.measured_tables.get_mut(section) {
                tables.clear();
            }
            if let Some(columns) = self.para_column_map.get_mut(section) {
                columns.clear();
            }
        }
        // Page numbers and inherited headers/footers carry into later sections.
        if let Some(&first) = sections.iter().min() {
            self.dirty_sections[first..].fill(true);
        }
        self.invalidate_page_tree_cache();
        self.overflow_links_cache.borrow_mut().clear();
        self.paginate();
        self.sync_loaded_frame_text_balance();
    }

    pub(crate) fn snapshot_count(&self) -> usize {
        self.snapshot_store.len()
    }

    /// 지정 ID의 스냅샷을 저장소에서 제거하여 메모리를 해제한다.
    pub fn discard_snapshot_native(&mut self, id: u32) {
        self.snapshot_store.retain(|snapshot| snapshot.id != id);
    }

    pub fn measure_width_diagnostic_native(
        &self,
        section_idx: usize,
        para_idx: usize,
    ) -> Result<String, HwpError> {
        use crate::renderer::composer::estimate_composed_line_width;
        use crate::renderer::hwpunit_to_px;

        let section =
            self.document.sections.get(section_idx).ok_or_else(|| {
                HwpError::InvalidFile(format!("section {} not found", section_idx))
            })?;
        let para = section
            .paragraphs
            .get(para_idx)
            .ok_or_else(|| HwpError::InvalidFile(format!("para {} not found", para_idx)))?;
        let composed = self
            .composed
            .get(section_idx)
            .and_then(|s| s.get(para_idx))
            .ok_or_else(|| HwpError::InvalidFile("composed paragraph not found".into()))?;

        let text_preview: String = para.text.chars().take(30).collect();

        let mut lines_json = Vec::new();

        for (line_idx, composed_line) in composed.lines.iter().enumerate() {
            let our_width_px = estimate_composed_line_width(composed_line, &self.styles);

            let stored_hwpunit = composed_line.segment_width;
            let stored_width_px = hwpunit_to_px(stored_hwpunit, self.dpi);

            let error_px = our_width_px - stored_width_px;
            let error_hwpunit = (error_px * 7200.0 / self.dpi).round() as i32;

            // run별 상세
            let mut runs_json = Vec::new();
            for run in &composed_line.runs {
                let ts = crate::renderer::layout::resolved_to_text_style(
                    &self.styles,
                    run.char_style_id,
                    run.lang_index,
                );
                let run_width = crate::renderer::layout::estimate_text_width(&run.text, &ts);
                runs_json.push(format!(
                    r#"{{"text":"{}","lang":{},"font":"{}","width_px":{:.2}}}"#,
                    super::super::helpers::json_escape(&run.text),
                    run.lang_index,
                    super::super::helpers::json_escape(&ts.font_family),
                    run_width,
                ));
            }

            let line_text: String = composed_line.runs.iter().map(|r| r.text.as_str()).collect();

            lines_json.push(format!(
                r#"{{"line_index":{},"text":"{}","runs":[{}],"our_width_px":{:.2},"stored_segment_width_hwpunit":{},"stored_width_px":{:.2},"error_px":{:.2},"error_hwpunit":{}}}"#,
                line_idx,
                super::super::helpers::json_escape(&line_text),
                runs_json.join(","),
                our_width_px,
                stored_hwpunit,
                stored_width_px,
                error_px,
                error_hwpunit,
            ));
        }

        Ok(format!(
            r#"{{"paragraph":{{"section":{},"para":{},"text_preview":"{}"}},"lines":[{}]}}"#,
            section_idx,
            para_idx,
            super::super::helpers::json_escape(&text_preview),
            lines_json.join(","),
        ))
    }

    /// XML import → HWP 라운드트립 일관성 normalize.
    ///
    /// XML 파서가 채우지 않는 paragraph 필드를 HWP 직렬화/파싱 라운드트립 결과와 일치시킨다.
    /// - char_shapes 빈 paragraph 에 default `[(0, 0)]` 추가 (HWP 스펙: 최소 1개 PARA_CHAR_SHAPE 요구)
    /// - control_mask 를 controls + field_ranges + text 기반으로 재계산 (HWP 직렬화기와 동일 로직)
    fn normalize_xml_import_paragraphs(document: &mut Document) {
        use crate::model::control::Control;
        use crate::model::paragraph::{CharShapeRef, Paragraph};

        fn compute_mask(para: &Paragraph) -> u32 {
            let mut mask: u32 = 0;
            for ctrl in &para.controls {
                let bit = match ctrl {
                    Control::SectionDef(_) | Control::ColumnDef(_) => 0x0002,
                    Control::Field(_) => 0x0003,
                    Control::Table(_)
                    | Control::Shape(_)
                    | Control::Picture(_)
                    | Control::Hyperlink(_)
                    | Control::Ruby(_)
                    | Control::Equation(_)
                    | Control::Form(_)
                    | Control::Unknown(_) => 0x000B,
                    Control::HiddenComment(_) => 0x000F,
                    Control::Header(_) | Control::Footer(_) => 0x0010,
                    Control::Footnote(_) | Control::Endnote(_) => 0x0011,
                    Control::AutoNumber(_) | Control::NewNumber(_) => 0x0012,
                    Control::PageNumberPos(_) | Control::PageHide(_) => 0x0015,
                    Control::Bookmark(_) | Control::IndexMark(_) => 0x0016,
                    Control::PageNumCtrl(_) => 0x0015,
                    Control::CharOverlap(_) => 0x0017,
                };
                mask |= 1u32 << bit;
            }
            if !para.field_ranges.is_empty() {
                mask |= 1u32 << 0x0004;
            }
            if para.text.contains('\t') {
                mask |= 1u32 << 0x0009;
            }
            if para.text.contains('\n') {
                mask |= 1u32 << 0x000A;
            }
            // [#5174] **표기 출처 비트는 이 재계산의 소관이 아니다.** 위 규칙들은 controls·
            // field_ranges·탭·개행처럼 IR 에서 되살릴 수 있는 것만 다루는데, 묶음 빈칸이
            // 요소(`<hp:nbSpace/>`)였는지 리터럴이었는지는 IR 의 다른 어디에도 남지 않는다.
            // 여기서 통째로 덮으면 파서가 원본에서 읽어 둔 신호가 사라져, 저장본이 늘
            // 리터럴로 나간다(한글 2022 오라클 실측: x2x 26 · x2h 27 경로).
            //
            // 같은 함정이 소프트 하이픈(비트 24)·고정폭 빈칸(비트 31)에도 있다 —
            // 고정폭 빈칸 비트(0x1F)까지 함께 보존해야 HWPX 재열기 후 내부 복사·붙여넣기에서도
            // `<hp:fwSpace/>` 제어 출처가 리터럴 U+2007로 강등되지 않는다.
            mask | (para.control_mask & REPRESENTATION_ORIGIN_MASK)
        }

        /// 파서만 알 수 있는 **표기 출처** 비트 — 재계산으로 되살릴 수 없으므로 보존한다.
        /// 고정폭 빈칸 요소(0x1F, #4675), 묶음 빈칸(0x1E, #5174), 소프트 하이픈 요소(0x18, #7993)를 파서가 세운다.
        const REPRESENTATION_ORIGIN_MASK: u32 =
            (1u32 << 0x001F) | (1u32 << 0x001E) | (1u32 << 0x0018);

        fn process_para(para: &mut Paragraph) {
            if para.char_shapes.is_empty() {
                para.char_shapes.push(CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 0,
                });
            }
            para.control_mask = compute_mask(para);
            // 셀 내부 paragraphs 도 재귀
            for ctrl in &mut para.controls {
                if let Control::Table(t) = ctrl {
                    for cell in &mut t.cells {
                        for cp in &mut cell.paragraphs {
                            process_para(cp);
                        }
                    }
                }
                // Shape의 text box paragraphs도 재귀해야 하나 정확한 API 미식별 → skip
                // (현재 회귀 케이스 hwpx-h-02 는 cell paragraphs로 충분)
            }
        }

        for section in &mut document.sections {
            for p in &mut section.paragraphs {
                process_para(p);
            }
        }
    }

    /// 초기 상태(properties bit 15 == 0) ClickHere 필드의 안내문 텍스트를 삭제한다.
    ///
    /// 한컴에서 메모 추가 등의 동작 시 안내문 텍스트가 필드 값으로 삽입되어,
    /// start_char_idx != end_char_idx 상태가 된다.
    /// compose 전에 이 텍스트를 제거하여 빈 필드(start==end)로 정규화한다.
    fn clear_initial_field_texts(document: &mut Document) {
        initial_fields::clear(document);
    }
}

#[cfg(test)]
mod validate_linesegs_tests {
    use super::*;
    use crate::model::document::{Document, Section};
    use crate::model::paragraph::{ColumnBreakType, LineSeg, Paragraph};

    #[test]
    fn from_bytes_retains_hml_import_metadata_outside_document_ir() {
        let core =
            DocumentCore::from_bytes(include_bytes!("../../../samples/hml/formatting_table.hml"))
                .expect("real HML fixture should open");
        let metadata = core
            .hml_metadata()
            .expect("HML metadata should survive document normalization");

        assert_eq!(metadata.hwpml_version.as_deref(), Some("2.91"));
        assert_eq!(metadata.resource_count, 0);
        assert!(!metadata.warnings.is_empty());
    }

    /// [Task #1620] `clear_initial_field_texts`: 같은 텍스트 범위를 가리키는 다중 ClickHere
    /// field_range 처리 시, 첫 removal 이 `para.text` 를 비우면 이후 removal 이 stale 인덱스로
    /// 슬라이스해 패닉(36396650, `document.rs:927` range out of range). 범위 가드 추가로
    /// 패닉 없이 정규화돼야 함.
    #[test]
    fn clear_initial_field_texts_no_panic_on_overlapping_removals() {
        use crate::model::control::{Control, Field, FieldType};
        use crate::model::paragraph::FieldRange;

        let field = Field {
            field_type: FieldType::ClickHere,
            command: "Clickhere:set:48:Direction:wstring:6:여기에 입력 HelpState:wstring:0:  "
                .to_string(),
            properties: 0, // bit15 == 0 (초기 상태 → 안내문 제거 대상)
            ..Default::default()
        };
        // 같은 텍스트 범위 [0,6) 를 가리키는 field_range 2개(중첩) → 다중 removal.
        let para = Paragraph {
            text: "여기에 입력".to_string(),
            controls: vec![Control::Field(field)],
            field_ranges: vec![
                FieldRange {
                    start_char_idx: 0,
                    end_char_idx: 6,
                    control_idx: 0,
                    ..Default::default()
                },
                FieldRange {
                    start_char_idx: 0,
                    end_char_idx: 6,
                    control_idx: 0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut doc = Document::default();
        let mut section = Section::default();
        section.paragraphs.push(para);
        doc.sections.push(section);

        // 수정 전: document.rs 제거 루프에서 stale 인덱스 슬라이스 패닉.
        // 수정 후: 패닉 없이 안내문 제거(빈 텍스트).
        DocumentCore::clear_initial_field_texts(&mut doc);
        assert!(
            doc.sections[0].paragraphs[0].text.is_empty(),
            "안내문이 제거돼 빈 텍스트여야 함"
        );
    }

    /// 텍스트는 있는데 line_segs 가 비어있는 문단 — LinesegArrayEmpty 감지
    #[test]
    fn validate_detects_empty_linesegs() {
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        // line_segs 비워둠
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert_eq!(report.len(), 1);
        assert_eq!(report.warnings[0].kind, WarningKind::LinesegArrayEmpty);
        assert_eq!(report.warnings[0].section_idx, 0);
        assert_eq!(report.warnings[0].paragraph_idx, 0);
        assert!(report.warnings[0].cell_path.is_none());
    }

    /// line_segs 가 1개, line_height=0 — LinesegUncomputed 감지
    #[test]
    fn validate_detects_uncomputed_lineseg() {
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        para.line_segs.push(LineSeg::default()); // line_height=0 상태
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert_eq!(report.len(), 1);
        assert_eq!(report.warnings[0].kind, WarningKind::LinesegUncomputed);
    }

    /// 정상 lineseg (line_height > 0) — 경고 없음
    #[test]
    fn validate_skips_healthy_lineseg() {
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000;
        para.line_segs.push(seg);
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert!(
            report.is_empty(),
            "healthy paragraph should not warn: {:?}",
            report.warnings
        );
    }

    /// 빈 문단 (텍스트도 line_segs 도 없음) — 경고 없음 (빈 문단은 허용)
    #[test]
    fn validate_skips_empty_paragraph() {
        let mut doc = Document::default();
        let mut section = Section::default();
        section.paragraphs.push(Paragraph::default());
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert!(report.is_empty());
    }

    fn doc_with_para(text: &str, seg_count: usize) -> Document {
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = text.to_string();
        para.line_segs = (0..seg_count).map(|_| LineSeg::default()).collect();
        section.paragraphs.push(para);
        doc.sections.push(section);
        doc
    }

    /// [#4813] 문자 수를 크게 초과하는 손상 line_seg 배열(퍼징 실측 hwp3-sample14
    /// 손상본: 문자 21,454 개인데 line_seg 25,856 개)은 비워져야 한다 —
    /// compose/layout 이 line_seg 마다 문단 전체를 재슬라이싱하는 O(n²) 폭주(DoS)
    /// 방지. 비우면 이후 폴백 경로가 문단을 정상 재구성한다.
    #[test]
    fn drop_corrupt_oversized_linesegs_clears_impossible_array() {
        let mut doc = doc_with_para("가나다", 25_856); // 문자 3, line_seg 25,856
        DocumentCore::drop_corrupt_oversized_linesegs(&mut doc);
        assert!(
            doc.sections[0].paragraphs[0].line_segs.is_empty(),
            "문자 수를 크게 초과하는 손상 line_seg 배열은 비워져야 한다"
        );
    }

    /// [#4813] 정상 문단은 절대 건드리지 않는다 — line_seg 수 ≤ 문자 수 + 64.
    #[test]
    fn drop_corrupt_oversized_linesegs_keeps_valid_paragraphs() {
        // 일반 문단: 문자보다 line_seg 가 훨씬 적다.
        let mut doc = doc_with_para("hello world", 3);
        DocumentCore::drop_corrupt_oversized_linesegs(&mut doc);
        assert_eq!(doc.sections[0].paragraphs[0].line_segs.len(), 3);

        // 경계: 줄바꿈만 있는 문단은 line_seg 수가 문자 수와 비슷해도 상한(+64) 안이라 보존.
        let text: String = "\n".repeat(300);
        let mut doc2 = doc_with_para(&text, 301);
        DocumentCore::drop_corrupt_oversized_linesegs(&mut doc2);
        assert_eq!(
            doc2.sections[0].paragraphs[0].line_segs.len(),
            301,
            "line_seg 수가 문자 수를 넘지 않는 정상 문단은 보존되어야 한다"
        );

        // 작은 배열은 상한(64) 아래라 문자 수와 무관하게 보존한다.
        let mut doc3 = doc_with_para("", 40);
        DocumentCore::drop_corrupt_oversized_linesegs(&mut doc3);
        assert_eq!(doc3.sections[0].paragraphs[0].line_segs.len(), 40);
    }

    /// 표 셀 내부 문단도 검증 — cell_path 가 기록됨
    #[test]
    fn validate_recurses_into_table_cells() {
        use crate::model::table::{Cell, Table};

        let mut doc = Document::default();
        let mut section = Section::default();
        let mut outer_para = Paragraph::default();

        // 셀 내부에 문제가 있는 문단
        let mut cell_para = Paragraph::default();
        cell_para.text = "in-cell".to_string();
        // line_segs 비워둠 → LinesegArrayEmpty 감지 대상

        let mut cell = Cell::default();
        cell.row = 0;
        cell.col = 0;
        cell.paragraphs.push(cell_para);

        let mut table = Table::default();
        table.row_count = 1;
        table.col_count = 1;
        table.cells.push(cell);

        outer_para.controls.push(Control::Table(Box::new(table)));
        section.paragraphs.push(outer_para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert_eq!(report.len(), 1);
        assert_eq!(report.warnings[0].kind, WarningKind::LinesegArrayEmpty);
        let cp = report.warnings[0]
            .cell_path
            .expect("cell_path should be set");
        assert_eq!(cp.table_ctrl_idx, 0);
        assert_eq!(cp.row, 0);
        assert_eq!(cp.col, 0);
        assert_eq!(cp.inner_para_idx, 0);
    }

    fn short_table_frame_document() -> Document {
        use crate::model::table::{Cell, Table};
        use crate::model::Padding;

        const RAW_TRACK_WIDTH: u32 = 4_998;
        let mut cells = Vec::new();
        for row in 0..2 {
            for col in 0..2 {
                let paragraph = if (row, col) == (0, 1) {
                    Paragraph {
                        text: "reflow this cell".to_string(),
                        char_offsets: "reflow this cell"
                            .chars()
                            .scan(0u32, |offset, character| {
                                let current = *offset;
                                *offset += character.len_utf16() as u32;
                                Some(current)
                            })
                            .collect(),
                        char_count: "reflow this cell".encode_utf16().count() as u32 + 1,
                        ..Default::default()
                    }
                } else {
                    Paragraph::default()
                };
                cells.push(Cell {
                    row,
                    col,
                    row_span: 1,
                    col_span: 1,
                    width: RAW_TRACK_WIDTH,
                    // 저장 칸 안 여백은 표의 저장 안 여백이 모두 0일 때만
                    // 페인트 fallback으로 남으며 재조판 폭에서는 중복 차감하지 않는다.
                    padding: Padding {
                        left: 141,
                        right: 141,
                        top: 141,
                        bottom: 141,
                    },
                    paragraphs: vec![paragraph],
                    ..Default::default()
                });
            }
        }
        let mut table = Table {
            row_count: 2,
            col_count: 2,
            cells,
            ..Default::default()
        };
        // 원시 행의 합은 표 폭보다 4 HWPUNIT 작다. 마지막 열은
        // 표의 나머지 폭을 소유하므로 원시 칸 폭만 사용해서는 안 된다.
        table.common.width = 10_000;

        Document {
            sections: vec![Section {
                section_def: crate::model::document::SectionDef {
                    page_def: crate::model::page::PageDef::a4_default(),
                    ..Default::default()
                },
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(table))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    /// 표 선언 폭에서 앞 열 원시 폭을 뺀 나머지가 마지막 칸 문단의 독립 폭이다.
    fn short_table_frame_target_width(document: &Document) -> i32 {
        let Control::Table(table) = &document.sections[0].paragraphs[0].controls[0] else {
            panic!("표 제어");
        };
        i32::try_from(table.common.width - table.cells[0].width).expect("표 폭 범위")
    }

    fn short_table_frame_target_line(document: &Document) -> &LineSeg {
        let Control::Table(table) = &document.sections[0].paragraphs[0].controls[0] else {
            panic!("table control");
        };
        &table.cells[1].paragraphs[0].line_segs[0]
    }

    #[test]
    fn eager_reflow_uses_table_frame_owner_width_and_padding() {
        let mut document = short_table_frame_document();
        let owner_width = short_table_frame_target_width(&document);
        let styles = resolve_styles_for_document(&document, DEFAULT_DPI, None);

        DocumentCore::reflow_zero_height_paragraphs(
            &mut document,
            &styles,
            DEFAULT_DPI,
            true,
            false,
        );

        let line = short_table_frame_target_line(&document);
        // 소유자 폭은 5002 HU지만 저장 줄 폭은 #7412의 독립 한컴 줄 메트릭처럼
        // 4 HU 격자로 내려 5000 HU다. 원시 칸 폭(4998→4996)·중복 패딩은 배제한다.
        let segment_width = owner_width - owner_width.rem_euclid(4);
        assert_eq!(
            line.segment_width, segment_width,
            "표가 소유한 폭과 저장 안 여백을 보존해야 한다: 줄 폭 {}, 원본 폭 {owner_width}",
            line.segment_width
        );
    }

    #[test]
    fn on_demand_reflow_uses_table_frame_owner_width_and_padding() {
        let document = short_table_frame_document();
        let owner_width = short_table_frame_target_width(&document);
        let Control::Table(table) = &document.sections[0].paragraphs[0].controls[0] else {
            panic!("table control");
        };
        assert_eq!(table.paragraph_frame_owner_widths()[1], owner_width);
        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core.validation_report = DocumentCore::validate_linesegs(core.document(), false);

        assert_eq!(core.reflow_linesegs_on_demand(), 1);
        let line = short_table_frame_target_line(core.document());
        // 초기 조판과 편집 모두 같은 소유자 폭을 같은 저장 줄 격자로 발행한다.
        // 실제 소유자 폭 5002 HU와 원시 칸 폭 4998 HU의 차이는 여전히 보호한다.
        let segment_width = owner_width - owner_width.rem_euclid(4);
        assert_eq!(
            line.segment_width, segment_width,
            "표가 소유한 폭과 저장 안 여백을 보존해야 한다: 줄 폭 {}, 원본 폭 {owner_width}",
            line.segment_width
        );
    }

    /// 다중 경고 — 각각 기록됨
    #[test]
    fn validate_records_multiple_warnings() {
        let mut doc = Document::default();
        let mut section = Section::default();

        let mut p1 = Paragraph::default();
        p1.text = "a".to_string();
        // line_segs 비움

        let mut p2 = Paragraph::default();
        p2.text = "b".to_string();
        p2.line_segs.push(LineSeg::default()); // line_height=0

        section.paragraphs.push(p1);
        section.paragraphs.push(p2);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert_eq!(report.len(), 2);
        let summary = report.summary();
        assert_eq!(summary.get("lineseg 배열이 비어있음").copied(), Some(1));
        assert_eq!(
            summary
                .get("lineseg 가 미계산 상태 (line_height=0)")
                .copied(),
            Some(1)
        );
    }

    /// needs_reflow_broadly: 빈 line_segs + text → true
    #[test]
    fn needs_reflow_broadly_covers_empty_linesegs() {
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        // line_segs 비움
        assert!(DocumentCore::needs_reflow_broadly(&para));
    }

    /// needs_reflow_broadly: 기존 조건 (line_segs=1, line_height=0) → true
    #[test]
    fn needs_reflow_broadly_covers_uncomputed_lineseg() {
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        para.line_segs.push(LineSeg::default());
        assert!(DocumentCore::needs_reflow_broadly(&para));
    }

    /// needs_reflow_broadly: 정상 line_segs → false
    #[test]
    fn needs_reflow_broadly_skips_healthy_paragraph() {
        let mut para = Paragraph::default();
        para.text = "hello".to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000;
        para.line_segs.push(seg);
        assert!(!DocumentCore::needs_reflow_broadly(&para));
    }

    /// needs_reflow_broadly: 빈 문단 (text 없음) → false
    #[test]
    fn needs_reflow_broadly_skips_empty_paragraph() {
        let para = Paragraph::default();
        assert!(!DocumentCore::needs_reflow_broadly(&para));
    }

    // ---------- R3: LinesegTextRunReflow ----------

    #[test]
    fn validate_detects_textrun_reflow_pattern() {
        // 긴 텍스트(40자 초과) + lineseg 1개 + '\n' 없음 → R3 경고
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = "이것은 충분히 길어서 한 줄로 표시하기 어려운 한국어 문장입니다. 한컴은 textRun으로 reflow하지만 rhwp는 그대로 그립니다.".to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000; // line_height 는 0 아님 → R2 는 해당 안 됨
        para.line_segs.push(seg);
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert_eq!(report.len(), 1);
        assert_eq!(report.warnings[0].kind, WarningKind::LinesegTextRunReflow);
    }

    #[test]
    fn validate_skips_textrun_reflow_for_short_text() {
        // 짧은 텍스트(40자 이하) → R3 해당 안 됨
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text = "짧은 문장입니다.".to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000;
        para.line_segs.push(seg);
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert!(report.is_empty(), "짧은 문장은 경고 대상이 아님");
    }

    #[test]
    fn validate_skips_textrun_reflow_when_has_newline() {
        // 긴 텍스트라도 '\n' 이 있으면 이미 분할된 것으로 간주 → R3 해당 안 됨
        let mut doc = Document::default();
        let mut section = Section::default();
        let mut para = Paragraph::default();
        para.text =
            "충분히 긴 텍스트이지만 줄바꿈이 있습니다.\n그래서 R3은 해당하지 않아야 합니다."
                .to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000;
        para.line_segs.push(seg);
        section.paragraphs.push(para);
        doc.sections.push(section);

        let report = DocumentCore::validate_linesegs(&doc, true);
        assert!(report.is_empty(), "\\n 있는 문단은 R3 해당 안 됨");
    }

    #[test]
    fn needs_reflow_broadly_skips_textrun_reflow() {
        let mut para = Paragraph::default();
        para.text = "이것은 충분히 길어서 한 줄로 표시하기 어려운 한국어 문장입니다. 한컴은 textRun으로 reflow하지만 rhwp는 그대로 그립니다.".to_string();
        let mut seg = LineSeg::default();
        seg.line_height = 1000;
        para.line_segs.push(seg);
        assert!(!DocumentCore::needs_reflow_broadly(&para));
    }

    #[test]
    fn issue4898_section_authority_includes_nested_table_cells() {
        let zero_height_para = Paragraph {
            line_segs: vec![LineSeg {
                line_height: 0,
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut cell = crate::model::table::Cell::default();
        cell.paragraphs.push(Paragraph {
            line_segs: vec![LineSeg {
                line_height: 100,
                ..Default::default()
            }],
            ..Default::default()
        });
        let mut table = crate::model::table::Table::default();
        table.cells.push(cell);
        let section = Section {
            paragraphs: vec![Paragraph {
                controls: vec![Control::Table(Box::new(table))],
                ..Default::default()
            }],
            ..Default::default()
        };

        assert!(DocumentCore::section_has_sized_lineseg(&section));
        assert!(
            !DocumentCore::needs_line_seg_reflow_in_scope(&zero_height_para, false, true),
            "셀의 저장 lineseg가 있는 구역에서는 0 높이 lineseg를 재조판하면 안 된다"
        );
    }
}

#[cfg(test)]
mod set_document_tests {
    use super::*;
    use crate::model::document::Section;
    use crate::model::table::{Cell, Table};

    /// 지정한 행 수만큼 세로로 쌓인 1열 표 하나를 가진 1구역 문서.
    fn doc_with_table_rows(row_count: u16) -> Document {
        let cells = (0..row_count)
            .map(|row| Cell {
                row,
                col: 0,
                row_span: 1,
                col_span: 1,
                height: 2000,
                width: 30000,
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            })
            .collect();
        let table = Table {
            row_count,
            col_count: 1,
            cells,
            ..Default::default()
        };
        Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(table))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn first_table_height(core: &DocumentCore) -> f64 {
        core.measured_tables[0][0].total_height
    }

    /// [#4582] 이미 문서가 들어 있던 core 에 새 문서를 넣으면, 증분 측정이 clean 문단의
    /// 표에 대해 **이전 문서의 `MeasuredTable`** 을 재사용한다. `set_document` 가
    /// 측정 캐시를 비우지 않기 때문이다.
    ///
    /// 판정 기준은 "빈 core 에 같은 문서를 넣었을 때의 측정값" 이다 — 문서가 같으면
    /// core 이력과 무관하게 같은 높이가 나와야 한다.
    #[test]
    fn set_document_does_not_reuse_previous_documents_measured_table() {
        let mut reused = DocumentCore::new_empty();
        reused.set_document(doc_with_table_rows(6));
        let six_row_height = first_table_height(&reused);
        reused.set_document(doc_with_table_rows(2));
        let after_swap = first_table_height(&reused);

        let mut fresh = DocumentCore::new_empty();
        fresh.set_document(doc_with_table_rows(2));
        let expected = first_table_height(&fresh);

        assert!(
            six_row_height > expected,
            "표본 전제: 6행 표가 2행 표보다 높아야 한다 (6행={six_row_height}, 2행={expected})"
        );
        assert_eq!(
            after_swap, expected,
            "set_document 뒤 표 높이가 이전 문서의 측정값({six_row_height})을 재사용했다"
        );
    }

    /// 표뿐 아니라 문단 측정값도 이전 문서 것이 남는다 — 같은 누락의 다른 얼굴이다.
    #[test]
    fn set_document_does_not_reuse_previous_documents_measured_paragraph() {
        let long_text = "이 문단은 여러 줄로 접히도록 충분히 길게 만든 한국어 문장이다. \
                         줄 수가 달라지면 측정 높이도 달라진다."
            .repeat(4);
        fn doc_with_text(text: &str) -> Document {
            Document {
                sections: vec![Section {
                    paragraphs: vec![Paragraph {
                        text: text.to_string(),
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            }
        }

        let mut reused = DocumentCore::new_empty();
        reused.set_document(doc_with_text(&long_text));
        let long_height = reused.measured_sections[0]
            .get_paragraph_height(0)
            .expect("문단 측정값");
        reused.set_document(doc_with_text(""));
        let after_swap = reused.measured_sections[0]
            .get_paragraph_height(0)
            .expect("문단 측정값");

        let mut fresh = DocumentCore::new_empty();
        fresh.set_document(doc_with_text(""));
        let expected = fresh.measured_sections[0]
            .get_paragraph_height(0)
            .expect("문단 측정값");

        assert!(
            long_height > expected,
            "표본 전제: 긴 문단이 빈 문단보다 높아야 한다 (긴={long_height}, 빈={expected})"
        );
        assert_eq!(
            after_swap, expected,
            "set_document 뒤 문단 높이가 이전 문서의 측정값({long_height})을 재사용했다"
        );
    }
}
